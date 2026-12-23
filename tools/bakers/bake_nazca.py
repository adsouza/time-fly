#!/usr/bin/env python3
"""Bake the Nazca lines (landmark plan Task 12, rank 7) into `data/landmarks/nazca.json`.

The figures and the few mapped trapezoid fields come from OpenStreetMap (ODbL): closed ways in
the pampa tagged `historic=archaeological_site` whose names match the geoglyph list in
data/README.md ("Nazca lines"). Each kind is kept as the ground paint draws it:

- a figure (`man_made=geoglyph`, at least FIGURE_MIN_NODES nodes, under FIGURE_MAX_M across) is
  the line its outline traces, simplified to SIMPLIFY_M;
- a cleared field (a name with "trapez", or a thin outline over AREA_MIN_M across, under
  AREA_MAX_WIDTH_M wide on average) is filled,
  cut into triangles;
- a site's bounds, and the square markers some sites carry, are left out.

The long straight lines and most trapezoids are not mapped. The shipped table has only what is
mapped (Tony, 2026-12-08: "Mapped geoglyphs only"), baked with --mapped-only. Without it, the
script draws them by rule (a builder's estimate, seeded): RAY_CENTRES centres on the pampa,
each with a few lines out to a few kilometres (Aveni's ray centres), and TRAPEZOIDS
trapezoids, all clipped to PAMPA.

    python3 tools/bakers/bake_nazca.py nazca_overpass.json data/landmarks/nazca.json --mapped-only

Coordinates are `[lat, lon]` degrees, rounded to a millionth.
"""

import json
import math
import random
import sys
from pathlib import Path

_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import configure, traced

SIMPLIFY_M = 0.3
FIGURE_MIN_NODES = 20
FIGURE_MAX_M = 400.0
AREA_MIN_M = 300.0
AREA_MAX_M2 = 1.0e6
# A cleared field's mean width (twice its area over its perimeter, m) at most: wider outlines
# enclose a group of lines rather than trace cleared ground.
AREA_MAX_WIDTH_M = 60.0
FIGURE_WIDTH_M = 1.2
# Figures whose turns lie closer than a line's width (OSM way: width m): the Spiral's coil is a
# median 0.77 m apart, so at 1.2 m it filled in to a pale disc.
FIGURE_WIDTHS = {916798455: 0.45}

# The Pampa de Nazca and Pampa de San José between the Ingenio valley (north) and the Nazca and
# Aja valleys (south), traced by hand to within a few hundred metres from the figures' and
# trapezoid fields' positions and the valleys' edges.
PAMPA = [
    (-14.630, -75.230),
    (-14.640, -75.080),
    (-14.680, -74.990),
    (-14.760, -74.960),
    (-14.815, -75.010),
    (-14.805, -75.120),
    (-14.760, -75.220),
    (-14.700, -75.260),
]
SEED = 0x4E415A43
RAY_CENTRES = 48
RAYS = (4, 10)
RAY_LENGTH_M = (600.0, 8000.0)
RAY_WIDTH_M = (0.6, 3.0)
TRAPEZOIDS = 60
TRAPEZOID_LENGTH_M = (150.0, 900.0)
TRAPEZOID_WIDE_M = (15.0, 70.0)
TRAPEZOID_NARROW_M = (3.0, 15.0)

M_PER_DEG = 111_195.0


def _local(origin):
    k = math.cos(math.radians(origin[0]))

    def to(p):
        return ((p[1] - origin[1]) * k * M_PER_DEG, (p[0] - origin[0]) * M_PER_DEG)

    def back(q):
        return (origin[0] + q[1] / M_PER_DEG, origin[1] + q[0] / (k * M_PER_DEG))

    return to, back


def _simplify(points, tol):
    if len(points) < 3:
        return points
    a, b = points[0], points[-1]
    dx, dy = b[0] - a[0], b[1] - a[1]
    n = math.hypot(dx, dy)
    best, at = -1.0, 0
    for i in range(1, len(points) - 1):
        p = points[i]
        if n < 1e-9:
            d = math.hypot(p[0] - a[0], p[1] - a[1])
        else:
            d = abs(dx * (a[1] - p[1]) - dy * (a[0] - p[0])) / n
        if d > best:
            best, at = d, i
    if best <= tol:
        return [a, b]
    return _simplify(points[: at + 1], tol)[:-1] + _simplify(points[at:], tol)


@traced
def simplify(points, tol):
    """Douglas-Peucker over local metres."""
    return _simplify(points, tol)


def _area2(poly):
    """Twice the signed area: positive counter-clockwise."""
    return sum(poly[i - 1][0] * poly[i][1] - poly[i][0] * poly[i - 1][1] for i in range(len(poly)))


def _inside_tri(p, a, b, c):
    def s(p1, p2, p3):
        return (p1[0] - p3[0]) * (p2[1] - p3[1]) - (p2[0] - p3[0]) * (p1[1] - p3[1])

    d1, d2, d3 = s(p, a, b), s(p, b, c), s(p, c, a)
    neg = d1 < 0 or d2 < 0 or d3 < 0
    pos = d1 > 0 or d2 > 0 or d3 > 0
    return not (neg and pos)


@traced
def triangulate(poly):
    """Ear clipping of a simple polygon (local metres), counter-clockwise or not."""
    pts = list(poly)
    if _area2(pts) < 0:
        pts.reverse()
    idx = list(range(len(pts)))
    out = []
    guard = 0
    while len(idx) > 3 and guard < 10 * len(pts) * len(pts):
        guard += 1
        n = len(idx)
        for k in range(n):
            i0, i1, i2 = idx[k - 1], idx[k], idx[(k + 1) % n]
            a, b, c = pts[i0], pts[i1], pts[i2]
            if (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) <= 0:
                continue
            if any(_inside_tri(pts[j], a, b, c) for j in idx if j not in (i0, i1, i2)):
                continue
            out.append((a, b, c))
            del idx[k]
            break
        else:
            break
    if len(idx) == 3:
        out.append(tuple(pts[i] for i in idx))
    return out


def _in_poly(p, poly):
    x, y = p
    hit = False
    for i in range(len(poly)):
        (x1, y1), (x2, y2) = poly[i - 1], poly[i]
        if (y1 > y) != (y2 > y) and x < x1 + (y - y1) * (x2 - x1) / (y2 - y1):
            hit = not hit
    return hit


def _clip(a, b, poly, steps=200):
    """The longest run of segment a-b inside poly, sampled."""
    best, run = None, None
    for i in range(steps + 1):
        t = i / steps
        p = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
        if _in_poly(p, poly):
            run = (run[0], p) if run else (p, p)
            if best is None or _dist(*run) > _dist(*best):
                best = run
        else:
            run = None
    return best


def _dist(a, b):
    return math.hypot(b[0] - a[0], b[1] - a[1])


def _rounded(p):
    return [round(p[0], 6), round(p[1], 6)]


@traced
def mapped(osm):
    figures, fields = [], []
    for e in osm["elements"]:
        if e["type"] != "way" or "geometry" not in e:
            continue
        tags = e.get("tags", {})
        name = tags.get("name:en") or tags.get("name", "")
        geo = [(g["lat"], g["lon"]) for g in e["geometry"]]
        to, back = _local(geo[0])
        pts = [to(p) for p in geo]
        xs, ys = [p[0] for p in pts], [p[1] for p in pts]
        extent = max(max(xs) - min(xs), max(ys) - min(ys))
        area = abs(_area2(pts[:-1] if pts[0] == pts[-1] else pts)) / 2.0
        perimeter = sum(_dist(pts[i - 1], pts[i]) for i in range(1, len(pts)))
        thin = 2.0 * area / max(perimeter, 1e-9) <= AREA_MAX_WIDTH_M
        trapez = "trapez" in name.lower()
        if tags.get("man_made") == "geoglyph" and len(pts) >= FIGURE_MIN_NODES and extent < FIGURE_MAX_M:
            line = simplify(pts, SIMPLIFY_M)
            figures.append(
                {
                    "name": name,
                    "osm_way": e["id"],
                    "width_m": FIGURE_WIDTHS.get(e["id"], FIGURE_WIDTH_M),
                    "points": [_rounded(back(p)) for p in line],
                }
            )
        elif area < AREA_MAX_M2 and len(pts) >= 5 and (trapez or (extent > AREA_MIN_M and thin)):
            ring = pts[:-1] if pts[0] == pts[-1] else pts
            tris = triangulate(simplify(ring + [ring[0]], SIMPLIFY_M)[:-1])
            fields.append(
                {
                    "name": name or "Nazca lines",
                    "osm_way": e["id"],
                    "triangles": [[_rounded(back(p)) for p in t] for t in tris],
                }
            )
    return figures, fields


@traced
def by_rule():
    rng = random.Random(SEED)
    origin = PAMPA[0]
    to, back = _local(origin)
    pampa = [to(p) for p in PAMPA]
    xs, ys = [p[0] for p in pampa], [p[1] for p in pampa]

    def somewhere():
        while True:
            p = (rng.uniform(min(xs), max(xs)), rng.uniform(min(ys), max(ys)))
            if _in_poly(p, pampa):
                return p

    lines, traps = [], []
    for _ in range(RAY_CENTRES):
        c = somewhere()
        for _ in range(rng.randint(*RAYS)):
            bearing = rng.uniform(0.0, 2.0 * math.pi)
            # Mostly short, a few running for kilometres.
            length = RAY_LENGTH_M[0] * (RAY_LENGTH_M[1] / RAY_LENGTH_M[0]) ** (rng.random() ** 1.6)
            end = (c[0] + math.sin(bearing) * length, c[1] + math.cos(bearing) * length)
            run = _clip(c, end, pampa)
            if run is None or _dist(*run) < RAY_LENGTH_M[0] / 2:
                continue
            width = RAY_WIDTH_M[0] + (RAY_WIDTH_M[1] - RAY_WIDTH_M[0]) * rng.random() ** 2
            lines.append({"width_m": [round(width, 2)] * 2, "points": [_rounded(back(p)) for p in run]})
    for _ in range(TRAPEZOIDS):
        c = somewhere()
        bearing = rng.uniform(0.0, 2.0 * math.pi)
        length = rng.uniform(*TRAPEZOID_LENGTH_M)
        half = (math.sin(bearing) * length / 2, math.cos(bearing) * length / 2)
        a, b = (c[0] - half[0], c[1] - half[1]), (c[0] + half[0], c[1] + half[1])
        if not (_in_poly(a, pampa) and _in_poly(b, pampa)):
            continue
        wide, narrow = rng.uniform(*TRAPEZOID_WIDE_M), rng.uniform(*TRAPEZOID_NARROW_M)
        traps.append(
            {"width_m": [round(wide, 1), round(narrow, 1)], "points": [_rounded(back(a)), _rounded(back(b))]}
        )
    return lines, traps


@traced
def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    mapped_only = "--mapped-only" in sys.argv
    osm = json.load(open(args[0], encoding="utf-8"))
    figures, fields = mapped(osm)
    lines, traps = ([], []) if mapped_only else by_rule()
    out = {
        "version": 1,
        "sites": [
            {
                "id": "nazca",
                "name": "Nazca lines",
                "rank": 7,
                "from": -400,
                "caption": "drawn from about 400 BCE",
                "sources": [
                    "Figures and trapezoid fields: OpenStreetMap contributors (ODbL), base "
                    + osm.get("osm3s", {}).get("timestamp_osm_base", "unknown"),
                    "Dates: https://en.wikipedia.org/wiki/Nazca_Lines (about 500 BCE-500 CE)",
                ]
                + (
                    []
                    if mapped_only
                    else [
                        "Long lines and trapezoids beyond the mapped fields: drawn by rule (builder's "
                        "estimate) after Aveni, Between the Lines (2000)"
                    ]
                ),
                "figures": figures,
                "fields": fields,
                "lines": lines,
                "trapezoids": traps,
            }
        ],
    }
    with open(args[1], "w", encoding="utf-8") as f:
        json.dump(out, f, indent=1, ensure_ascii=False)
        f.write("\n")
    segs = sum(len(f["points"]) - 1 for f in figures)
    tris = sum(len(f["triangles"]) for f in fields)
    print(
        f"{len(figures)} figures ({segs} segments), {len(fields)} fields ({tris} triangles), "
        f"{len(lines)} lines, {len(traps)} trapezoids",
        file=sys.stderr,
    )


if __name__ == "__main__":
    configure(None)
    main()
