# /// script
# requires-python = ">=3.12"
# dependencies = ["osmium==4.4.0", "pyshp==3.1.14", "shapely==2.2.0"]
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

import osmium
import shapely
import shapely.geometry

from bake_railways import _traffic

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools/bake"))
from timefly_bake.log import configure, traced  # noqa: E402

DATA = ROOT / "data/railways"
# Inside these rectangles use detailed OSM ways in place of generalized tracks.
# Leave a margin inside each BBBike extract so the ways have complete geometry.
BOXES = json.loads((DATA / "boxes.json").read_text())
GROUND, STEEL, BRICK, CONCRETE, EARTH = range(1, 6)
METRO = ("subway", "light_rail")
TYPES = (*METRO, "rail", "narrow_gauge", "disused")


def _style(tags, city):
    if tags.get("tunnel", "no") != "no" or tags.get("location") == "underground":
        return None
    bridge = tags.get("bridge", "no")
    if bridge in ("no", "proposed"):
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
    return kind, height if 3 <= height <= 31 else 8.0


def _city_ways(folder, city, digest):
    source = folder / f"{city}.osm.pbf"
    with source.open("rb") as f:
        if hashlib.file_digest(f, "sha256").hexdigest() != digest:
            raise ValueError(f"unexpected snapshot: {source}")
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
            style = _style(tags, city)
            if style and len(w.nodes) >= 2 and all(n.location.valid() for n in w.nodes):
                line = shapely.LineString([(n.lon, n.lat) for n in w.nodes])
                service = _traffic(tags["railway"], tags.get("name", ""), tags)
                yield style, shapely.clip_by_rect(line, *BOXES[city]), service


def _regional_ways(folder, sources):
    # Only the standalone survey bake needs the shapefile reader.
    import shapefile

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
        with shapefile.Reader(str(path)) as r:
            for rec in r.iterRecords():
                if rec.fclass not in METRO or rec.tunnel == "T":
                    continue
                style = (CONCRETE, 8.0) if rec.bridge == "T" else (GROUND, 0.0)
                shape = r.shape(rec.oid)
                line = shapely.geometry.shape(shape.__geo_interface__)
                # Neighbouring files can contain the same complete way.
                key = (rec.osm_id, line.bounds)
                if key in seen:
                    continue
                seen.add(key)
                if masks.intersects(line):
                    line = line.difference(masks)
                yield style, line, 0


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
    # Keep one copy of coincident ways. Prefer a tagged service to an
    # unclassified duplicate, independently of source order.
    edges = {}
    for edge, service in _edges(itertools.chain(ways, _regional_ways(folder, sources))):
        edges[edge] = max(edges.get(edge, 0), service)
    stats = Counter()
    data = bytearray()
    for a, b, code, service in _profiles(sorted(edges.items())):
        stats[code >> 12] += 1
        data += struct.pack("<iiiiHB", *a, *b, code, service)
    print(stats)
    out.write_bytes(zlib.compress(data, 9))


if __name__ == "__main__":
    configure(None)
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--out", type=Path, default=DATA / "survey.zlib")
    args = parser.parse_args()
    bake(args.folder, args.out)
