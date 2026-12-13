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


def _tiles():
    root = PROJECT / "docs/testing/metros"
    metros = json.loads((root / "approaches.json").read_bytes()) + [
        json.loads((root / "atlas/historical/london-approach.json").read_bytes())
    ]
    coords = [
        c[k] for m in metros for c in m["centres"] for k in ("target", "eye", "core")
    ] + EXTRA

    def tile(lat, lon):
        return int((lon + 180) / 360 * 16384), int(
            (1 - math.asinh(math.tan(math.radians(lat))) / math.pi) / 2 * 16384
        )

    result = set()
    districts = json.loads(
        (PROJECT / "data/buildings/modern/districts.json").read_bytes()
    )
    # Whole source tiles are the unit of coverage and historical-road masking.
    # Match the 3 km square of each district, retaining the original flight margins.
    windows = [(point, 2500) for point in coords]
    windows.extend((d["center"], 1500) for d in districts)
    for (lat, lon), margin in windows:
        dy = math.degrees(margin / 6371000)
        dx = dy / math.cos(math.radians(lat))
        a, b = tile(lat + dy, lon - dx)
        c, d = tile(lat - dy, lon + dx)
        result.update((x, y) for x in range(a, c + 1) for y in range(b, d + 1))
    return sorted(result)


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


@traced
def bake(directory):
    directory.mkdir(exist_ok=True, parents=True)
    coords = _tiles()

    def fetch(k):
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
        hashes = list(pool.map(fetch, coords))
    manifest = DATA / "tiles.json"
    source = [[x, y, h] for (x, y), h in zip(coords, hashes)]
    if manifest.exists() and json.loads(manifest.read_bytes()) != source:
        raise ValueError("pinned transportation tile digest mismatch")
    counts = Counter()
    with tempfile.TemporaryDirectory() as temp:
        writer = RoadWriter(Path(temp) / "chunks.sqlite")
        for x, y in coords:
            tile = vector_tile_pb2.tile.FromString(
                (directory / f"{x}-{y}.pbf").read_bytes()
            )
            layer = next(
                (layer for layer in tile.layers if layer.name == "transportation"), None
            )
            if layer is None:
                continue
            t = vector_tile_pb2.tile()
            t.layers.add().CopyFrom(layer)
            roads = mapbox_vector_tile.decode(
                t.SerializeToString(), default_options={"y_coord_down": True}
            )["transportation"]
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
                    writer.line(f.get("id", 0), [2026, 2027], style, geo)
                    counts[kind] += 1
        frames = writer.finish(ASSETS, DATA, encode=modern_road_codec.encode)
    levels = metro_flyovers.enrich(directory, ASSETS, source)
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


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("cache", type=Path)
    bake(p.parse_args().cache)
