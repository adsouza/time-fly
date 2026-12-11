#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "shapely>=2", "pyarrow", "fsspec", "aiohttp", "requests", "zstandard", "pyproj"]
# ///
"""Bake the Rideau Canal, Ottawa to Kingston, into `canals.tfc` and its dated reaches into
`data/landmarks/canals.json` (the canal `rideau-canal`), replacing any `rideau-` reaches.

The canal (opened 1832) is a chain of rivers and lakes joined by short cuts and raised by dams:
the Rideau River from Ottawa to the Rideau Lakes, the Cataraqui River from them to Kingston, and
the cuts (`waterway=canal` "Rideau Canal": the Ottawa cut from the locks beside Parliament Hill
through Dow's Lake to Hog's Back, and the short cuts up the route). The rivers are 20 to 300 m
wide and the region's texels 293 m apart, and they carry too little water for the hydrology to
draw, so every reach is `painted`: the terrain paints its water at its true width
(`timefly_core::landmarks::canals::water_marks`) and the works index keeps houses off it, as
Amsterdam's grachten are (`bake_amsterdam.py`). The large lakes come from the lake data.

**Courses.** OpenStreetMap's centrelines named "Rideau Canal" (`waterway=canal`), "Rideau River"
and "Cataraqui River" (`waterway=river`) as Overture Maps' base theme carries them (release
RELEASE, type `water`, lines inside BOX), merged per name, and split where the water across them
is WIDE_M or wider (the lakes the route crosses).

**Widths.** The median, every SAMPLE_M along a run, of OpenStreetMap's water across it (the piece
of a cross-section ACROSS_M long that holds the centreline), as `bake_venice_rii.py` measures.

**Dates.** The cuts stand from 1832, when the canal opened (Parks Canada; UNESCO World Heritage
listing, 2007). The rivers stand at every stop, captioned as the canal's from 1832, when its
dams raised them to the levels OpenStreetMap maps (their widths are today's at every stop).

    TRACE_CACHE=<dir> uv run --script packaging/bake_rideau.py crates/timefly/assets/landmarks/canals.tfc data/landmarks/canals.json
"""

import json
import math
import re
import statistics
import sys
from pathlib import Path

import shapely
import shapely.ops
from shapely.geometry import LineString
from shapely.ops import linemerge, unary_union

sys.path.insert(0, str(Path(__file__).resolve().parent))
_BAKE = str(Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
import bake_venice as venice
import trace_made_land as made
from timefly_bake.log import configure, traced

RELEASE = made.RELEASE
# [west, south, east, north]: Ottawa to Kingston.
BOX = (-76.60, 44.20, -75.60, 45.45)
SIMPLIFY_M = 8.0
# Runs shorter than this (m) are left out.
MIN_LENGTH_M = 150.0
# A course lying wholly within this (m) of a longer one of the same name is left out.
BESIDE_M = 40.0
# The cross-sections: one every SAMPLE_M (m) along a course, ACROSS_M (m) long.
SAMPLE_M = 20.0
ACROSS_M = 1_200.0
# Water this wide (m) or wider across is a lake: the course is split there.
WIDE_M = 450.0
# A run of narrow water may bridge this many wide samples (a bay, a basin below a lock).
BRIDGE_SAMPLES = 3
# Widths are kept within this (m).
WIDTH_M = (10.0, 400.0)
# A cut's run wider than this (m) is a lock's basin or a bay the cut crosses: left out.
CUT_WIDE_M = 120.0
DEPTH_M = 2.0
OPENED = 1832
# (OpenStreetMap name, kind): the cuts are dug, the rivers natural.
NAMES = [("Rideau Canal", "cut"), ("Rideau River", "river"), ("Cataraqui River", "river")]

PARKS = (
    "Parks Canada, Rideau Canal National Historic Site (parks.canada.ca/lhn-nhs/on/rideau): built "
    "1826 to 1832 under Lieutenant-Colonel John By, opened in 1832, 202 km from Ottawa to "
    "Kingston through the Rideau and Cataraqui rivers and lakes; UNESCO World Heritage, 2007"
)
OSM = (
    f"OpenStreetMap contributors (ODbL), surveyed through Overture Maps release {RELEASE}: the "
    "course (packaging/bake_rideau.py)"
)
WIDTH = "its width the median of OpenStreetMap's water across it"


def _slug(name):
    return re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-")


@traced
def overture_rows():
    columns = ["names", "class", "subtype", "geometry"]
    return made.cached("rideau-base-water", lambda: made.overture("base", "water", columns, BOX))


# Local metres east and north (the box's middle latitude's scale).
SCALE = (math.cos(math.radians((BOX[1] + BOX[3]) / 2)) * made.METRES_PER_DEG, made.METRES_PER_DEG)


def _metres(g):
    return shapely.transform(g, lambda c: c * SCALE)


def _degrees(g):
    return shapely.transform(g, lambda c: c / SCALE)


def _parts(lines):
    u = unary_union(lines)
    if u.geom_type == "MultiLineString":
        u = linemerge(u)
    return [g for g in (u.geoms if hasattr(u, "geoms") else [u]) if g.geom_type == "LineString"]


@traced
def surveyed():
    """The route's centrelines by name, and today's water near them (local metres)."""
    wanted = {name for name, _ in NAMES}
    lines, polys = {}, []
    box = _metres(shapely.box(*BOX))
    rows = overture_rows()
    for r in rows:
        name = (r["names"] or {}).get("primary")
        if name in wanted and r["class"] in ("canal", "river"):
            g = _metres(shapely.from_wkb(r["geometry"]))
            if g.geom_type == "LineString" and g.intersects(box):
                lines.setdefault(name, []).append(g.intersection(box))
    near = unary_union([g for ls in lines.values() for g in ls]).buffer(ACROSS_M)
    for r in rows:
        if r["class"] in ("swimming_pool", "pond"):
            continue
        g = _metres(shapely.from_wkb(r["geometry"]))
        if g.geom_type in ("Polygon", "MultiPolygon") and g.intersects(near):
            polys.append(g)
    return lines, unary_union(polys)


@traced
def runs(line, water):
    """`line` split into its runs across water narrower than WIDE_M, each with that water's
    median width (m)."""
    samples = []
    n = max(1, int(line.length // SAMPLE_M))
    for k in range(n):
        d = (k + 0.5) * line.length / n
        p = line.interpolate(d)
        q = line.interpolate(min(line.length, d + 1.0))
        r = line.interpolate(max(0.0, d - 1.0))
        tx, ty = q.x - r.x, q.y - r.y
        t = math.hypot(tx, ty)
        if t == 0:
            samples.append((d, 0.0))
            continue
        nx, ny = -ty / t * ACROSS_M / 2, tx / t * ACROSS_M / 2
        cut = LineString([(p.x - nx, p.y - ny), (p.x + nx, p.y + ny)]).intersection(water)
        pieces = cut.geoms if hasattr(cut, "geoms") else [cut]
        held = [g for g in pieces if not g.is_empty and g.distance(p) < 1.0]
        samples.append((d, max((g.length for g in held), default=0.0)))
    out, run, wide = [], [], 0
    for d, w in samples + [(line.length, math.inf)]:
        if w < WIDE_M:
            run.append((d, w))
            wide = 0
            continue
        wide += 1
        if wide <= BRIDGE_SAMPLES and w != math.inf:
            continue
        kept = [x for x in run if x[1] > 0.0]
        if kept:
            lo = max(0.0, run[0][0] - SAMPLE_M / 2)
            hi = min(line.length, run[-1][0] + SAMPLE_M / 2)
            if hi - lo >= MIN_LENGTH_M:
                out.append((shapely.ops.substring(line, lo, hi), statistics.median(w for _, w in kept)))
        run = []
    return out


def _course(line):
    pts = [(lat, lon) for lon, lat in _degrees(line).coords]
    return venice.simplify(pts)


def _stage(year, caption, sources):
    return {"from": year, "state": "water", "caption": caption, "sources": list(sources)}


@traced
def reaches():
    lines, water = surveyed()
    out = []
    for name, kind in NAMES:
        if name not in lines:
            sys.exit(f"no line named {name!r} in {BOX}")
        parts = []
        for p in sorted(_parts(lines[name]), key=lambda p: -p.length):
            if p.length >= MIN_LENGTH_M and not any(p.within(q.buffer(BESIDE_M)) for q in parts):
                parts.append(p)
        k = 0
        for p in parts:
            for run, w in runs(p, water):
                if kind == "cut" and w > CUT_WIDE_M:
                    continue
                w = min(max(w, WIDTH_M[0]), WIDTH_M[1])
                k += 1
                osm = [OSM, f"{WIDTH}: {w:.0f} m"]
                if kind == "cut":
                    stages = [_stage(OPENED, "the Rideau Canal, opened 1832", [PARKS, *osm])]
                else:
                    stages = [
                        _stage(-4000, f"the {name}", osm),
                        _stage(OPENED, "the Rideau Canal, opened 1832", [PARKS]),
                    ]
                out.append((f"rideau-{_slug(name)}-{k}", name, round(w), stages, _course(run)))
    return out


@traced
def main(tfc_path, json_path):
    venice.SIMPLIFY_M = SIMPLIFY_M
    new = reaches()
    kept = [(rid, pts) for rid, pts in venice.read_tfc(tfc_path) if not rid.startswith("rideau-")]
    venice.write_tfc(tfc_path, kept + [(rid, pts) for rid, _, _, _, pts in new])
    table = json.loads(Path(json_path).read_text())
    canal = {
        "id": "rideau-canal",
        "name": "Rideau Canal",
        "reaches": [
            {"id": rid, "name": name, "width_m": float(w), "depth_m": DEPTH_M, "painted": True, "stages": stages}
            for rid, name, w, stages, _ in new
        ],
    }
    table["canals"] = [c for c in table["canals"] if c["id"] != "rideau-canal"] + [canal]
    Path(json_path).write_text(json.dumps(table, indent=2, ensure_ascii=False) + "\n")
    points = sum(len(pts) for *_, pts in new)
    km = sum(sum(venice._dist(a, b) for a, b in zip(pts, pts[1:])) for *_, pts in new) / 1000
    print(f"{len(new)} reaches, {points} points, {km:.1f} km", file=sys.stderr)


if __name__ == "__main__":
    configure(None)
    main(*sys.argv[1:3])
