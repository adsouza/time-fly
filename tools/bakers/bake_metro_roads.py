# /// script
# requires-python = ">=3.11"
# dependencies = ["osmium==4.4.0","shapely==2.2.0","numpy==2.5.5","zstandard==0.25.0","mapbox-vector-tile==2.3.0","requests>=2.32"]
# ///
"""Bake the pinned OpenFreeMap transportation tiles around metro approaches and skyline districts."""

import argparse
import hashlib
import json
import math
import tempfile
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from functools import cache
from pathlib import Path
import mapbox_vector_tile
from mapbox_vector_tile.Mapbox import vector_tile_pb2
import requests
from shapely.geometry import box, shape
import modern_road_codec
import aisle_links
import metro_flyovers
from bake_ohm_roads import PROJECT, RoadWriter, _road_style
from timefly_bake.log import traced

SOURCE = "https://tiles.openfreemap.org/planet/20261122_124456_pt/14"
DATA = PROJECT / "data/roads/modern"
ASSETS = PROJECT / "crates/timefly/assets/modern-roads"
EXTRA = [
    (48.8738, 2.295),
    (28.63281, 77.21971),
    (35.6595, 139.70045),
    (55.7652, 37.60565),
    (59.9343, 30.334),
    (41.39378, 2.1606),
    (40.75655, -73.98035),
    (37.7916, -122.4048),
    (37.78185, -122.40085),
]

HERITAGE = sorted(
    p.name for p in (PROJECT / "data/buildings/modern").glob("heritage-*.json")
)
# The middles of old cities, for their streets alone. No buildings are surveyed there, and the
# ways between buildings would keep the game's own houses off: its packs hold only the streets,
# unless the row says `every_way` (a building survey is planned there).
OLD_CITIES = DATA / "old-cities.json"
WAYS_BETWEEN_BUILDINGS = {
    "service",
    "path",
    "track",
    "footway",
    "steps",
    "cycleway",
    "bridleway",
    "raceway",
}
# The last heritage group whose packs come before the old cities'.
OLD_CITIES_AFTER = "heritage-40.json"
# The last heritage group whose packs come before the Arctic cities' and the escalator towns'.
LATER_TOWNS_AFTER = "heritage-43b-mines.json"
# The last heritage group whose packs come before the second list of metro downtowns.
SECOND_DOWNTOWNS_AFTER = "heritage-44-pools.json"
# The last heritage group whose packs come before Jersey City's.
JERSEY_CITY_AFTER = "heritage-9zk-tazunu.json"

MODEL_FILES = (
    "models.json",
    "model-edges.json",
    "travel.json",
    "natural.json",
    "neighbourhoods.json",
    "city-gaps.json",
    "historic-cities.json",
    "model-additions.json",
    "rock-art.json",
    "rock-art-2.json",
    "rock-art-3.json",
    "rock-art-4.json",
    "waterloo.json",
    "pisa.json",
    "mines.json",
    "sedlec.json",
    "mines-2.json",
    "yogini.json",
    # One file per group of World Heritage sites, so a new group never renumbers an older pack.
    *(name for name in HERITAGE if name <= OLD_CITIES_AFTER),
    # An absolute path stands for itself beside the building survey's names.
    OLD_CITIES,
    *(name for name in HERITAGE if OLD_CITIES_AFTER < name <= LATER_TOWNS_AFTER),
    "arctic.json",
    "escalator-towns.json",
    "metro-downtowns.json",
    *(name for name in HERITAGE if LATER_TOWNS_AFTER < name <= SECOND_DOWNTOWNS_AFTER),
    "metro-downtowns-2.json",
    *(name for name in HERITAGE if SECOND_DOWNTOWNS_AFTER < name <= JERSEY_CITY_AFTER),
    "jersey-city.json",
    *(name for name in HERITAGE if name > JERSEY_CITY_AFTER),
)


def _window_tiles(windows):
    """The tiles that touch the squares `((lat, lon), half-width in metres)`."""

    def tile(lat, lon):
        return int((lon + 180) / 360 * 16384), int(
            (1 - math.asinh(math.tan(math.radians(lat))) / math.pi) / 2 * 16384
        )

    result = set()
    for (lat, lon), margin in windows:
        dy = math.degrees(margin / 6371000)
        dx = dy / math.cos(math.radians(lat))
        a, b = tile(lat + dy, lon - dx)
        c, d = tile(lat - dy, lon + dx)
        result.update((x, y) for x in range(a, c + 1) for y in range(b, d + 1))
    return result


@cache
def _streets_only(*, first_baked=False):
    """The tiles the old cities bring that hold only their streets: no building survey covers them.
    With `first_baked`, as the old cities' own packs were baked, before the surveys that came after
    them in `MODEL_FILES` (`restore_ways_between.py` adds what those need)."""
    at = MODEL_FILES.index(OLD_CITIES)
    surveys = MODEL_FILES[:at] + (() if first_baked else MODEL_FILES[at + 1 :])
    rows = json.loads(OLD_CITIES.read_bytes())
    every_way = _window_tiles(
        (r["center"], r["half_width_m"]) for r in rows if r.get("every_way")
    )
    return set(_tiles((OLD_CITIES,))) - set(_tiles(surveys)) - every_way


def _tiles(model_files=MODEL_FILES):
    root = PROJECT / "docs/testing/metros"
    metros = json.loads((root / "approaches.json").read_bytes()) + [
        json.loads((root / "atlas/historical/london-approach.json").read_bytes())
    ]
    coords = [
        c[k] for m in metros for c in m["centres"] for k in ("target", "eye", "core")
    ] + EXTRA

    districts = json.loads(
        (PROJECT / "data/buildings/modern/districts.json").read_bytes()
    )
    # Whole source tiles are the unit of coverage and historical-road masking.
    # Use the same half-widths as the building survey.
    windows = [(point, 2500) for point in coords]
    windows.extend((d["center"], d["half_width_m"]) for d in districts)
    for filename in model_files:
        models = json.loads((PROJECT / "data/buildings/modern" / filename).read_bytes())
        windows.extend((m["center"], m["half_width_m"]) for m in models)
    return sorted(_window_tiles(windows))


def _groups():
    """Preserve the original packs and keep contiguous new tiles together."""
    original = _tiles(())
    yield original
    covered = set(original)
    for filename in MODEL_FILES:
        tiles = set(_tiles((filename,)))
        yield from _batches(tiles - covered)
        covered.update(tiles)


def _batches(remaining):
    group = []
    for start in sorted(remaining):
        if start not in remaining:
            continue
        todo = [start]
        remaining.remove(start)
        while todo:
            x, y = todo.pop()
            group.append((x, y))
            for i in range(x - 1, x + 2):
                for j in range(y - 1, y + 2):
                    if (i, j) in remaining:
                        remaining.remove((i, j))
                        todo.append((i, j))
        if len(group) >= 750:
            yield sorted(group)
            group = []
    if group:
        yield sorted(group)


def _lines(geom):
    if geom.is_empty:
        return
    if geom.geom_type == "LineString":
        yield geom
    elif hasattr(geom, "geoms"):
        for g in geom.geoms:
            yield from _lines(g)


@cache
def _latitude(y):
    return round(
        math.degrees(math.atan(math.sinh(math.pi * (1 - 2 * y / 16384)))) * 1e7
    )


def _fetch(directory, coords):
    """Each tile's column, row and digest, once it is in `directory`."""
    directory.mkdir(exist_ok=True, parents=True)

    def digest(k):
        x, y = k
        p = directory / f"{x}-{y}.pbf"
        if not p.exists():
            r = requests.get(f"{SOURCE}/{x}/{y}.pbf", timeout=45)
            r.raise_for_status()
            tmp = p.with_suffix(".part")
            tmp.write_bytes(r.content)
            tmp.replace(p)
        return hashlib.sha256(p.read_bytes()).hexdigest()

    with ThreadPoolExecutor(4) as pool:
        return [[x, y, h] for (x, y), h in zip(coords, pool.map(digest, coords))]


def _transportation(directory, x, y):
    """The tile's layer of roads, or none."""
    tile = vector_tile_pb2.tile.FromString(
        (directory / f"{x}-{y}.pbf").read_bytes()
    )
    layer = next(
        (layer for layer in tile.layers if layer.name == "transportation"), None
    )
    if layer is None:
        return None
    t = vector_tile_pb2.tile()
    t.layers.add().CopyFrom(layer)
    return mapbox_vector_tile.decode(
        t.SerializeToString(), default_options={"y_coord_down": True}
    )["transportation"]


def _tile_lines(roads, x, y):
    """Each line of the tile's roads the game can draw: its class, way, style and points."""
    ext = roads["extent"]
    clip = box(0, 0, ext, ext)
    for f in roads["features"]:
        if f["geometry"]["type"] not in ("LineString", "MultiLineString"):
            continue
        props = f["properties"]
        kind = props.get("class", "")
        if kind in (
            "rail",
            "transit",
            "ferry",
            "aerialway",
            "pier",
            "platform",
        ) or props.get("indoor"):
            continue
        # The lanes between a parking lot's rows (Tony, 2026-12-22: "dispense with
        # those in the game"), but for the short pieces that join two roads, below.
        if props.get("service") == "parking_aisle":
            continue
        kind = (
            props.get("subclass", kind) if kind in ("path", "minor") else kind
        )
        if kind not in {
            "motorway",
            "trunk",
            "primary",
            "secondary",
            "tertiary",
            "minor",
            "residential",
            "unclassified",
            "living_street",
            "service",
            "path",
            "track",
            "footway",
            "pedestrian",
            "steps",
            "cycleway",
            "bridleway",
            "busway",
            "raceway",
        }:
            continue
        tags = dict(props)
        if props.get("brunnel") in ("bridge", "tunnel", "ford"):
            tags[props["brunnel"]] = "yes"
        if "surface" not in tags and kind not in (
            "path",
            "track",
            "footway",
            "steps",
            "bridleway",
        ):
            tags["surface"] = "paved"
        style = _road_style(kind, tags)
        for line in _lines(shape(f["geometry"]).intersection(clip)):
            pts = list(line.coords)
            if all(u == ext for u, v in pts) or all(v == ext for u, v in pts):
                continue
            geo = [
                [
                    round(((x + u / ext) / 16384 * 360 - 180) * 1e7),
                    _latitude(y + v / ext),
                ]
                for u, v in pts
            ]
            yield kind, f.get("id", 0), style, geo


def _lines_of_tile(directory, x, y):
    """Each line of a fetched tile's roads the game can draw: its class, way, style and points."""
    roads = _transportation(directory, x, y)
    return () if roads is None else _tile_lines(roads, x, y)


@traced
def _bake_group(directory, coords, output, pins, repin=False, *, between_only=False):
    """With `between_only`, only the ways between buildings and the aisles' links."""
    source = _fetch(directory, coords)
    changed = [f"{x}-{y}" for x, y, h in source if pins and pins.get((x, y), h) != h]
    if changed and not repin:
        raise ValueError(
            f"{len(changed)} transportation tiles differ from their pins ({', '.join(changed[:5])}…): "
            "OpenFreeMap has written them again since. Bake from the cache that holds the pinned "
            "tiles, or take the new ones with --repin and check the packs' changes"
        )
    if changed:
        print(f"pinning {len(changed)} tiles again: {' '.join(changed)}")
    counts = Counter()
    with tempfile.TemporaryDirectory() as temp:
        writer = RoadWriter(Path(temp) / "chunks.sqlite")
        for x, y in coords:
            roads = _transportation(directory, x, y)
            if roads is None:
                continue
            for kind, way, style, geo in _tile_lines(roads, x, y):
                between = kind in WAYS_BETWEEN_BUILDINGS
                if between and (x, y) in _streets_only() or between_only and not between:
                    continue
                writer.line(way, [2026, 2027], style, geo)
                counts[kind] += 1
            if (x, y) not in _streets_only():
                for link in aisle_links.rows(roads, x, y):
                    writer.line(*link)
        frames = writer.finish(output, output, encode=modern_road_codec.encode)
    return source, frames, counts


def _publish(directory, groups, staging):
    source, index = [], []
    frames = 0
    counts = Counter()
    for folder, (tiles, length, lines) in groups:
        source.extend(tiles)
        frames += length
        counts.update(lines)
        for i, bounds in enumerate(json.loads((folder / "index.json").read_bytes())):
            (folder / f"{i}.rds").replace(staging / f"{len(index)}.rds")
            index.append(bounds)
    source.sort()
    coords = [(x, y) for x, y, _ in source]
    if coords != _tiles():
        raise ValueError("incomplete or duplicate transportation tiles")

    # Crossings can reach across a batch boundary. Solve grades and joins
    # on the combined network before replacing any shipped packs.
    levels = metro_flyovers.enrich(directory, staging, source)
    ASSETS.mkdir(exist_ok=True, parents=True)
    for pack in staging.glob("*.rds"):
        (ASSETS / pack.name).write_bytes(pack.read_bytes())
    for path in ASSETS.glob("*.rds"):
        if path.stem.isdecimal() and int(path.stem) >= len(index):
            path.unlink()
    (DATA / "index.json").write_text(json.dumps(index, separators=(",", ":")) + "\n")
    manifest = DATA / "tiles.json"
    (DATA / "coverage.bin").write_bytes(
        b"".join(((x << 16) | y).to_bytes(4, "little") for x, y in coords)
    )
    manifest.write_text(json.dumps(source, separators=(",", ":")) + "\n")
    (DATA / "audit.json").write_text(
        json.dumps(
            dict(
                source=SOURCE,
                tiles=len(coords),
                frames=frames,
                lines=counts,
                freeway_rows_by_layer=levels,
            ),
            indent=2,
            sort_keys=True,
        )
        + "\n"
    )


@traced
def bake(directory, repin=False):
    manifest = DATA / "tiles.json"
    pins = None
    if manifest.exists():
        rows = json.loads(manifest.read_bytes())
        pins = {(x, y): h for x, y, h in rows}
        # A new survey adds tiles: they are pinned by this bake. Every pinned
        # tile must still be wanted and must still match its digest.
        if not set(pins) <= set(_tiles()) or len(pins) != len(rows):
            raise ValueError("pinned transportation tile set mismatch")
    with tempfile.TemporaryDirectory() as temp:
        groups = []
        for i, coords in enumerate(_groups()):
            output = Path(temp) / str(i)
            groups.append((output, _bake_group(directory, coords, output, pins, repin)))
        _publish(directory, groups, Path(temp))


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("cache", type=Path)
    p.add_argument(
        "--repin",
        action="store_true",
        help="take the tiles OpenFreeMap serves now where they differ from the pinned ones",
    )
    args = p.parse_args()
    bake(args.cache, args.repin)
