# /// script
# requires-python = ">=3.12"
# dependencies = ["osmium==4.4.0", "pyogrio==0.13.0", "duckdb==2.0.1", "shapely==2.2.0"]
# ///
"""Prepare the modern survey for bake_railways.py. See data/README.md."""

import argparse
import hashlib
import heapq
import itertools
import json
import math
import struct
import subprocess
import sys
import tempfile
import zlib
from collections import Counter, defaultdict
from pathlib import Path

import numpy as np
import osmium
import shapely

from bake_railways import _inactive, _traffic
from rail_viaducts import city_windows, graded_edges, write_grades

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/bake"))
from timefly_bake.log import configure, traced  # noqa: E402

DATA = ROOT / "data/railways"
# Inside these rectangles use detailed OSM ways in place of generalized tracks.
# Leave a margin inside each BBBike extract so the ways have complete geometry.
BOXES = json.loads((DATA / "boxes.json").read_text())
GROUND, STEEL, BRICK, CONCRETE, EARTH, MONORAIL = range(1, 7)
METRO = ("subway", "light_rail", "monorail", "tram")
TYPES = (*METRO, "rail", "narrow_gauge", "disused")
SUBWAY, LIGHT_RAIL, STRADDLE, SUSPENDED = range(6, 10)
# The regional layer omits monorail:type. Only match mapped monorail
# segments within these systems' footprints (west, south, east, north).
# See data/README.md for system types.
SUSPENDED_SYSTEMS = {
    "Wuppertal": (7.06, 51.22, 7.23, 51.28),
    "Dortmund": (7.40, 51.48, 7.43, 51.50),
    "Düsseldorf": (6.76, 51.27, 6.79, 51.30),
    "Chiba": (140.10, 35.60, 140.20, 35.65),
    "Shonan": (139.48, 35.30, 139.54, 35.36),
    "Wuhan": (114.48, 30.41, 114.51, 30.51),
}


def _service(tags):
    kind = tags["railway"]
    if kind not in METRO:
        return _traffic(kind, tags.get("name", ""), tags), False
    # Use ground links for grading, but omit flat street tram and monorail edges.
    elevated_only = kind in ("tram", "monorail")
    if _inactive(tags) or tags.get("access") in ("no", "private"):
        return 0, elevated_only
    if kind == "monorail":
        return STRADDLE, True
    return SUBWAY if kind == "subway" else LIGHT_RAIL, elevated_only


def _suspended(a, b):
    lon, lat = ((x + y) / 200_000 for x, y in zip(a, b))
    return any(
        w <= lon <= e and s <= lat <= n for w, s, e, n in SUSPENDED_SYSTEMS.values()
    )


def _style(tags, city):
    if tags.get("tunnel", "no") != "no" or tags.get("location") == "underground":
        return None
    bridge = tags.get("bridge", "no")
    mono = tags.get("railway") == "monorail"
    layer = tags.get("layer", "0")
    if bridge == "proposed" or (
        bridge == "no" and not (mono and layer.isdecimal() and int(layer) > 0)
    ):
        if mono:
            return MONORAIL, 0.0
        if tags.get("embankment", "no") != "no":
            return EARTH, 4.0
        return GROUND, 0.0
    material = tags.get("bridge:material")
    form = tags.get("bridge:structure")
    kind = CONCRETE
    if material in ("brick", "stone", "masonry") or (
        bridge == "viaduct" and tags.get("name") == "Berliner Stadtbahn"
    ):
        kind = BRICK
    elif (
        material in ("steel", "iron")
        or form == "truss"
        or (
            not material
            and city in ("NewYork", "Chicago")
            and tags.get("railway") == "subway"
        )
    ):
        kind = STEEL
    # min_height is the underside. Allow a metre for the deck and ballast.
    # layer describes stacking order, never a measured height.
    try:
        height = float(tags.get("min_height", "").removesuffix(" m")) + 1
    except ValueError:
        height = 0
    return MONORAIL if mono else kind, height if 3 <= height <= 31 else 8.0


def _city_ways(folder, city, digest):
    source = folder / f"{city}.osm.pbf"
    with source.open("rb") as f:
        if hashlib.file_digest(f, "sha256").hexdigest() != digest:
            raise ValueError(f"unexpected snapshot: {source}")
    for tags, line in _pbf_ways(source):
        style = _style(tags, city)
        if style:
            yield style, shapely.clip_by_rect(line, *BOXES[city]), _service(tags)


def _pbf_ways(source):
    with tempfile.TemporaryDirectory() as tmp:
        rails = Path(tmp) / "rail.osm.pbf"
        subprocess.run(
            [
                "osmium",
                "tags-filter",
                source,
                "w/railway=" + ",".join(TYPES),
                "-o",
                rails,
            ],
            check=True,
        )
        for w in (
            osmium.FileProcessor(rails)
            .with_locations()
            .with_filter(osmium.filter.EntityFilter(osmium.osm.WAY))
        ):
            tags = dict(w.tags)
            if tags.get("area") == "yes" or tags.get("service") in (
                "yard",
                "siding",
                "spur",
            ):
                continue
            if len(w.nodes) >= 2 and all(n.location.valid() for n in w.nodes):
                yield tags, shapely.LineString([(n.lon, n.lat) for n in w.nodes])


def _shapes(path):
    import pyogrio

    # The regional layer has flags but lacks detailed tag values.
    _, _, wkb, (kinds, layers, raised, tunnel) = pyogrio.raw.read(
        path, columns=["fclass", "layer", "bridge", "tunnel"]
    )
    transit = np.isin(kinds, METRO)
    rail = np.isin(kinds, ["rail", "narrow_gauge"]) & (raised == "T")
    for i in np.flatnonzero((tunnel != "T") & (rail | transit)):
        tags = {"railway": kinds[i], "layer": str(layers[i])}
        if raised[i] == "T":
            tags["bridge"] = "yes"
        yield tags, shapely.from_wkb(wkb[i])


def _regional_ways(folder, sources, bridges):
    cities = city_windows()

    # RailGlobe already supplies conventional track outside the detailed boxes.
    masks = shapely.union_all([shapely.box(*box) for box in BOXES.values()])
    shapely.prepare(masks)
    seen = set()
    for region, (url, hashes) in sorted(sources.items()):
        path = folder / "extracts" / region
        for ext, digest in hashes.items():
            with path.with_suffix(ext).open("rb") as f:
                if hashlib.file_digest(f, "sha256").hexdigest() != digest:
                    raise ValueError(f"unexpected snapshot: {url}")
        ways = (
            _pbf_ways(path.with_suffix(".osm.pbf"))
            if ".osm.pbf" in hashes
            else _shapes(path.with_suffix(".shp"))
        )
        for tags, line in ways:
            style = _style(tags, None)
            if not style or line in seen:
                continue
            kind = tags["railway"]
            if kind not in METRO and (
                kind not in ("rail", "narrow_gauge")
                or not style[1]
                or not cities.intersects(line)
            ):
                continue
            seen.add(line)
            if masks.intersects(line):
                line = line.difference(masks)
            if kind in METRO:
                yield style, line, _service(tags)
            else:
                for part in shapely.get_parts(line):
                    if part.geom_type == "LineString":
                        points = list(part.simplify(0.00001).coords)
                        bridges.extend(zip(points, points[1:]))


def _edges(ways):
    for (style, height), geom, service in ways:
        for line in shapely.get_parts(geom):
            if line.geom_type != "LineString":
                continue
            # Keep intersections at way endpoints and simplify sub-metre detail.
            points = [
                (round(x * 1e5), round(y * 1e5))
                for x, y in line.simplify(0.000008).coords
            ]
            for a, b in zip(points, points[1:]):
                if a != b:
                    yield (a, b, style, height), service


def _distance(a, b):
    return 1.112 * math.hypot(
        (a[0] - b[0]) * math.cos(math.radians(a[1] * 1e-5)), a[1] - b[1]
    )


def _profiles(edges):
    # Propagate a 5% approach over connected ways, even across cell boundaries.
    # Crossings without a shared node do not connect. A surveyed deck takes
    # precedence over a lower embankment at their joint.
    links = defaultdict(list)
    levels = defaultdict(float)
    for (a, b, _, height), _ in edges:
        d = _distance(a, b)
        links[a].append((b, d))
        links[b].append((a, d))
        if height:
            for p in (a, b):
                levels[p] = max(levels[p], height)
    queue = [(-h, p) for p, h in levels.items()]
    heapq.heapify(queue)
    while queue:
        neg, p = heapq.heappop(queue)
        if -neg < levels[p]:
            continue
        for q, d in links[p]:
            new = -neg - d * 0.05
            if new > levels.get(q, 0.0):
                levels[q] = new
                heapq.heappush(queue, (-new, q))
    for (a, b, style, height), service in edges:
        left, right = levels.get(a, 0.0), levels.get(b, 0.0)
        if style == GROUND and max(left, right) > 0:
            style = EARTH
        # A long untagged way can have two ramps with a flat middle.
        d = _distance(a, b)
        knots = [0.0, 1.0]
        if max(left, right) > height:
            knots.extend(
                [
                    min(0.5 + (left - right) / (0.1 * d), (left - height) / (0.05 * d)),
                    max(
                        0.5 + (left - right) / (0.1 * d),
                        1 - (right - height) / (0.05 * d),
                    ),
                ]
            )
        prev, old = None, 0
        for t in sorted(set(knots)):
            if not 0 <= t <= 1:
                continue
            p = tuple(round(x + (y - x) * t) for x, y in zip(a, b))
            h = round(2 * max(height, left - t * d * 0.05, right - (1 - t) * d * 0.05))
            if prev and prev != p:
                # The unused modern end-year holds style and two half-metre rises.
                code = style if old or h else GROUND
                yield prev, p, code << 12 | old << 6 | h, service
            prev, old = p, h


def _transit_profiles(ways):
    # Prefer a tagged service to an unclassified duplicate, independently
    # of source order.
    edges = {}
    for edge, (service, elevated_only) in _edges(ways):
        # A tram and a light rail way can share a surface section. Keep it
        # whenever either source carries the line all the way down to grade.
        previous, raised_only = edges.get(edge, (0, True))
        edges[edge] = max(previous, service), raised_only and elevated_only
    ordered = sorted(edges.items())
    del edges
    for a, b, code, (service, elevated_only) in _profiles(ordered):
        if elevated_only and code >> 12 == GROUND:
            continue
        if service == STRADDLE and _suspended(a, b):
            service = SUSPENDED
        yield a, b, code, service


@traced
def bake(folder, out):
    cities = {}
    for line in (DATA / "cities.sha256").read_text().splitlines():
        digest, name = line.split()
        cities[name.split(".")[0]] = digest
    if cities.keys() != BOXES.keys():
        raise ValueError("missing city survey")
    sources = json.loads((DATA / "regions.json").read_text())
    ways = itertools.chain.from_iterable(
        _city_ways(folder, c, h) for c, h in cities.items()
    )
    bridges = []
    profiles = _transit_profiles(
        itertools.chain(ways, _regional_ways(folder, sources, bridges))
    )
    stats = Counter()
    data = bytearray()
    for a, b, code, service in profiles:
        stats[code >> 12] += 1
        data += struct.pack("<iiiiHB", *a, *b, code, service)
    print(stats)
    out.write_bytes(zlib.compress(data, 9))
    spans = np.rint(np.array(bridges) * 1e5)
    del bridges
    selected = graded_edges(folder / "railroads.parquet", DATA, spans, GROUND, CONCRETE)
    write_grades(out.with_name("grades.zlib"), _profiles(list(selected)))


if __name__ == "__main__":
    configure(None)
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--out", type=Path, default=DATA / "survey.zlib")
    args = parser.parse_args()
    bake(args.folder, args.out)
