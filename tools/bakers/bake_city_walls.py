#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "scipy", "scikit-image", "shapely>=2", "rasterio", "pyarrow", "fsspec", "aiohttp", "requests", "zstandard"]
# ///
"""Bake the traced city walls (`data/culture/cities/walls.tfl`) from OpenStreetMap.

For each wall of `data/culture/cities/walls.json` this reads OSM's `barrier=city_wall` ways and
areas in its box (Overture Maps' base theme, type `infrastructure`, class `city_wall`) and
reduces them to the wall's centre lines: everything is drawn onto a grid of CELL_M cells (ways
widened to WAY_WIDTH_M, wall areas filled), thinned to a one-cell skeleton, and traced into
lines. Spurs shorter than SPUR_M (towers and bastions drawn as areas, stubs at a gate) are cut
off, again and again as cutting one leaves another, and links shorter than KNOT_M between two
junctions (the knots a skeleton ties where thick walls and bastions meet) are pulled to a point,
so a bastioned front is a few long lines rather than hundreds of stubs. Lines are simplified to
SIMPLIFY_M, and wall systems shorter than MIN_LINE_M dropped. An area wider than
MAX_AREA_WIDTH_M (a precinct mapped round its wall) keeps only its outline. An entry's
`exclude` boxes (`[south, west, north, east]` degrees) are cut out: walls in its box that are
not the city's, such as a palace's.

A wall that came down (`until`) and left a ring road on its line (Vienna's Ringstraße, Cologne's
Ringe, Milan's Bastioni, Moscow's Garden Ring, Beijing's Second Ring Road) lists those roads by
name in `roads` instead: their segments (Overture's transportation theme) are widened to
`width_m`, wide enough to merge a dual carriageway's two ways, and reduced to one centre line
the same way.

    uv run --script tools/bakers/bake_city_walls.py data/culture/cities/walls.json data/culture/cities/walls.tfl [CACHE_DIR]

Output: the TFL1 layout `timefly_core::landmarks::lines::Sections::parse` reads, every section
of era City (8) with the wall's build and its year built. The game matches sections to entries
by their box (`timefly_core::settlement::city::walls`).
"""

import json
import math
import os
import pickle
import struct
import sys
from pathlib import Path

import numpy as np
import shapely

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from bake_harbours import fetch
from timefly_bake.log import configure, traced

CELL_M = 3.0
WAY_WIDTH_M = 8.0
SPUR_M = 45.0
KNOT_M = 20.0
SIMPLIFY_M = 3.0
MIN_LINE_M = 50.0
MAX_AREA_WIDTH_M = 60.0
ERA_CITY = 8
BUILDS = {
    "masonry": 0,
    "earth": 1,
    "trench": 2,
    "rampart": 3,
    "pale-stone": 6,
    "red-stone": 7,
}
M_PER_DEG = 111_195.0


def _frame(lat, lon):
    k = math.cos(math.radians(lat))
    to_m = lambda la, lo: ((lo - lon) * k * M_PER_DEG, (la - lat) * M_PER_DEG)
    to_deg = lambda x, y: (lat + y / M_PER_DEG, lon + x / (k * M_PER_DEG))
    return to_m, to_deg


def _project(g, to_m):
    return shapely.transform(g, lambda c: np.array([to_m(la, lo) for lo, la in c]))


def _halves(entry):
    """The box's half sides (m), east-west and north-south: `half_km` is one number or two."""
    h = entry["half_km"]
    hx, hy = (h, h) if isinstance(h, (int, float)) else h
    return hx * 1000.0, hy * 1000.0


@traced
def rows_for(entry, release, cache):
    lat, lon = entry["at"]
    hx, hy = _halves(entry)
    dlat = hy / M_PER_DEG
    dlon = hx / (M_PER_DEG * math.cos(math.radians(lat)))
    path = cache and os.path.join(cache, f"{entry['id']}.pkl")
    if path and os.path.exists(path):
        with open(path, "rb") as fh:
            return pickle.load(fh)
    if "roads" in entry:
        rows = road_rows(
            entry["roads"], (lon - dlon, lat - dlat, lon + dlon, lat + dlat)
        )
    else:
        rows = [
            r
            for r in fetch(
                release,
                "infrastructure",
                lon - dlon,
                lat - dlat,
                lon + dlon,
                lat + dlat,
            )
            if r["class"] == "city_wall"
        ]
    if path:
        os.makedirs(cache, exist_ok=True)
        with open(path, "wb") as fh:
            pickle.dump(rows, fh)
    return rows


@traced
def road_rows(names, bbox):
    """The road segments named in `names` meeting `bbox` (west, south, east, north), as rows
    like the walls' (a `width_m` on each, the geometry as WKB)."""
    from trace_made_land import segments

    return [
        {"class": "road", "geometry": shapely.to_wkb(shapely.LineString(coords))}
        for _, coords in segments(bbox, set(names))
        if len(coords) >= 2
    ]


@traced
def wall_shapes(rows, to_m, hx, hy, road_width_m=None):
    """The walls as shapes in metres, clipped to the box: ways widened, wall areas as they
    are, wide areas as their outline widened; roads widened to `road_width_m`."""
    box = shapely.box(-hx, -hy, hx, hy)
    out = []
    for r in rows:
        g = _project(shapely.from_wkb(r["geometry"]), to_m)
        if r["class"] == "road":
            out.append(g.buffer(road_width_m / 2.0))
            continue
        polys = [p for p in getattr(g, "geoms", [g]) if p.geom_type == "Polygon"]
        if polys:
            for p in polys:
                width = 2.0 * p.area / max(p.exterior.length, 1e-9)
                if width > MAX_AREA_WIDTH_M:
                    out.append(p.exterior.buffer(WAY_WIDTH_M / 2.0))
                else:
                    out.append(p.buffer(WAY_WIDTH_M / 4.0))
        else:
            out.append(g.buffer(WAY_WIDTH_M / 2.0, cap_style="flat"))
    return [s.intersection(box) for s in out if not s.is_empty]


@traced
def raster(shapes, half):
    from rasterio import features
    from rasterio.transform import from_origin

    n = int(math.ceil(2 * half / CELL_M))
    t = from_origin(-half, half, CELL_M, CELL_M)
    grid = features.rasterize(
        [(s, 1) for s in shapes], out_shape=(n, n), transform=t, fill=0, dtype="uint8"
    )
    return grid.astype(bool), n


NEIGH = [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)]


@traced
def trace(skel):
    """The skeleton's lines as lists of (row, col), split at junctions and ends."""
    on = set(zip(*np.nonzero(skel)))

    def neigh(p):
        # m-adjacency: a diagonal neighbour counts only where no orthogonal pixel joins the
        # two already, so a staircase is one line, not a chain of little triangles.
        out = []
        for a, b in NEIGH:
            q = (p[0] + a, p[1] + b)
            if q not in on:
                continue
            if a and b and ((p[0] + a, p[1]) in on or (p[0], p[1] + b) in on):
                continue
            out.append(q)
        return out

    degree = {p: len(neigh(p)) for p in on}
    nodes = {p for p, d in degree.items() if d != 2}
    seen = set()
    lines = []
    for start in sorted(nodes):
        for nb in neigh(start):
            if (start, nb) in seen:
                continue
            line = [start, nb]
            seen.add((start, nb))
            seen.add((nb, start))
            prev, cur = start, nb
            while cur not in nodes:
                nxt = [q for q in neigh(cur) if q != prev and (cur, q) not in seen]
                if not nxt:
                    break
                prev, cur = cur, nxt[0]
                seen.add((prev, cur))
                seen.add((cur, prev))
                line.append(cur)
            lines.append(line)
    # Closed loops with no junction.
    rest = {
        p for p in on if p not in nodes and not any((p, q) in seen for q in neigh(p))
    }
    while rest:
        start = min(rest)
        line, prev, cur = [start], None, start
        while True:
            nxt = [
                q for q in neigh(cur) if q != prev and q in rest and q not in line[-3:]
            ]
            rest.discard(cur)
            if not nxt:
                break
            prev, cur = cur, nxt[0]
            line.append(cur)
        line.append(start)
        lines.append(line)
    return lines, degree


@traced
def to_lines(cells, half):
    return [
        shapely.LineString(
            [(-half + (c + 0.5) * CELL_M, half - (r + 0.5) * CELL_M) for r, c in line]
        )
        for line in cells
        if len(line) >= 2 and _length(line) > 0
    ]


def _length(cells):
    return CELL_M * sum(
        math.hypot(a[0] - b[0], a[1] - b[1]) for a, b in zip(cells, cells[1:])
    )


@traced
def prune(cells):
    """The skeleton's lines with spurs cut and knots pulled tight, as lists of (row, col)
    points (floats where a knot was pulled to its middle).

    Repeats until nothing changes: drops lines shorter than SPUR_M with a free end, then
    contracts lines shorter than KNOT_M whose both ends are junctions into one point."""
    lines = [[tuple(map(float, c)) for c in line] for line in cells if len(line) >= 2]
    while True:
        ends = {}
        for line in lines:
            for e in (line[0], line[-1]):
                ends[e] = ends.get(e, 0) + 1
        kept = [
            line
            for line in lines
            if not (
                (ends[line[0]] == 1 or ends[line[-1]] == 1)
                and line[0] != line[-1]
                and _length(line) < SPUR_M
            )
            # A little ring hung on a junction (a knot pulled round a tower).
            and not (
                line[0] == line[-1] and ends[line[0]] > 2 and _length(line) < SPUR_M
            )
        ]
        if len(kept) < len(lines):
            lines = kept
            continue
        # Knots: one short link at a time, so links sharing a junction move together.
        knot = next(
            (
                k
                for k, line in enumerate(lines)
                if line[0] != line[-1]
                and ends[line[0]] >= 3
                and ends[line[-1]] >= 3
                and _length(line) < KNOT_M
            ),
            None,
        )
        if knot is None:
            return lines
        a, b = lines[knot][0], lines[knot][-1]
        mid = ((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0)
        moved = lambda e: mid if e in (a, b) else e
        lines = [
            [moved(line[0]), *line[1:-1], moved(line[-1])]
            for k, line in enumerate(lines)
            if k != knot
        ]


@traced
def centre_lines(rows, to_m, hx, hy, exclude=(), road_width_m=None):
    from skimage.morphology import skeletonize

    half = max(hx, hy)
    shapes = wall_shapes(rows, to_m, hx, hy, road_width_m)
    if not shapes:
        return []
    grid, _ = raster(shapes, half)
    skel = skeletonize(grid)
    cells, _ = trace(skel)
    kept = to_lines(prune(cells), half)
    if exclude:
        cut = shapely.union_all(list(exclude))
        kept = [p for g in kept for p in _parts(g.difference(cut))]
    merged = shapely.line_merge(shapely.union_all(kept)) if kept else None
    if merged is None or merged.is_empty:
        return []
    parts = list(getattr(merged, "geoms", [merged]))
    # Keep whole connected wall systems of MIN_LINE_M or more, short joins and all.
    groups = shapely.union_all([p.buffer(CELL_M) for p in parts])
    out = []
    for g in getattr(groups, "geoms", [groups]):
        members = [p for p in parts if g.covers(p)]
        if sum(p.length for p in members) >= MIN_LINE_M:
            out += [p.simplify(SIMPLIFY_M) for p in members]
    return out


def _parts(g):
    return [
        p
        for p in getattr(g, "geoms", [g])
        if p.geom_type == "LineString" and not p.is_empty
    ]


def _excluded(entry, to_m):
    """The entry's `exclude` boxes as shapes in metres."""
    out = []
    for s, w, n, e in entry.get("exclude", []):
        (x0, y0), (x1, y1) = to_m(s, w), to_m(n, e)
        out.append(shapely.box(x0, y0, x1, y1))
    return out


@traced
def bake(config, release, cache=None):
    sections = []
    for entry in config["walls"]:
        if "courses" in entry:
            sections.extend(
                (ERA_CITY, BUILDS[entry["build"]], entry["built"], points)
                for points in entry["courses"]
            )
            continue
        lat, lon = entry["at"]
        to_m, to_deg = _frame(lat, lon)
        rows = rows_for(entry, release, cache)
        lines = centre_lines(
            rows, to_m, *_halves(entry), _excluded(entry, to_m), entry.get("width_m")
        )
        total = sum(l.length for l in lines)
        print(
            f"{entry['id']:12} {len(rows):4} ways/areas -> {len(lines):3} lines, {total / 1000:.1f} km",
            flush=True,
        )
        for l in lines:
            pts = [to_deg(x, y) for x, y in l.coords]
            sections.append((ERA_CITY, BUILDS[entry["build"]], entry["built"], pts))
    return sections


@traced
def to_bytes(sections):
    out = bytearray(b"TFL1")
    out += struct.pack("<I", len(sections))
    for era, build, built, points in sections:
        out += struct.pack("<BBhI", era, build, built, len(points))
        for lat, lon in points:
            out += struct.pack("<ii", round(lat * 1e6), round(lon * 1e6))
    return bytes(out)


@traced
def main(config_path, out_path, cache=None):
    config = json.load(open(config_path, encoding="utf-8"))
    sections = bake(config, config["release"], cache)
    data = to_bytes(sections)
    open(out_path, "wb").write(data)
    print(f"{len(sections)} sections, {len(data)} bytes -> {out_path}")


if __name__ == "__main__":
    configure(None)
    main(*sys.argv[1:])
