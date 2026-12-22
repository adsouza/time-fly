#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "shapely>=2", "pyarrow", "fsspec", "aiohttp", "requests", "zstandard"]
# ///
"""Trace New Orleans' lakefront and canals by date into made land
(`data/hydrology/made_land.json`). The game draws made land as water before its year and dug
pieces as ground before theirs (`timefly_core::hydrology::made_land`). The `new-orleans` harbour
box draws today's shore at every stop, so without these the Industrial Canal and the lakefront
fill were there in 1776 (2026-12-11, the owner asked how New Orleans looks).

**The lakefront.** Until 1926 the lake's south shore was a smooth bight, and its tides reached
what are now Robert E. Lee Boulevard (since 2021 Allen Toussaint Boulevard) and Leon C. Simon
Drive. The Orleans Levee Board pumped lake-bottom slurry behind a bulkhead 3,000 to 4,000 feet
out, from West End (the 17th Street Canal) to the Industrial Canal. The stepped seawall was
finished in 1930, and Shushan Airport (now Lakefront Airport) was built out on fill east of the
canal by 1933 (Campanella, "The Lakefront Project", Times-Picayune 2018). The old shore is
OpenStreetMap's line of those two streets, the northernmost carriageway at each step, run on
flat to the 17th Street Canal and the Industrial Canal. Its seaward side is drawn out into the
lake. The airport is a hand-drawn box over its peninsula, approximate.

**Dug.** Each canal is the harbour grid's water (`harbours.bin`) inside its own OpenStreetMap
water polygons, BUFFER_M out over their banks and within CORRIDOR_M of its centreline: the
canal polygons the centreline meets, and other water it runs through for OWN_M or more (the
Outlet's channel, widened by erosion), not the natural water it only crosses (Bayou Bienvenue,
Chef Menteur Pass) or the marsh beside it. Dug pieces leave out the lakefront piece, so before
1930 the lake runs over the canal's mouth:

- The Industrial Canal (Inner Harbor Navigation Canal), dredged from 6 June 1918 and first used
  5 May 1923.
- The Intracoastal Waterway from the Industrial Canal east to the Rigolets, rerouted through the
  swamp during the Second World War.
- The Mississippi River-Gulf Outlet, completed 1965 and closed to shipping in 2009, its channel
  still water.
- The Harvey Canal, which Nicholas Noël Destréhan began digging in 1839.
- The Algiers Canal, the Intracoastal's alternative route, open by spring 1956 (its polygon,
  which has no name, found by a point in it).

The outfall canals (the 17th Street, Orleans Avenue and London Avenue canals) are 30 to 60 m
wide, under the harbour grid's narrowest water, so the box draws none of them to date.

Rewrites only the pieces it traces, keeping every other piece of `made_land.json` as it is.

    TRACE_CACHE=<dir> uv run --script tools/bakers/trace_new_orleans.py data/hydrology/harbours.bin data/hydrology/made_land.json
"""

import math
import sys
from pathlib import Path

import numpy as np
import shapely
from shapely.geometry import LineString, Polygon
from shapely.ops import unary_union

sys.path.insert(0, str(Path(__file__).resolve().parent))
_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
import trace_made_land as made
from timefly_bake.log import configure, traced

HARBOUR = "new-orleans"
# [west, south, east, north]: the city, the lakefront and the canals east to the Rigolets.
BBOX = (-90.20, 29.80, -89.60, 30.16)
SIMPLIFY_M = 20.0
# How far (m) a dug piece reaches out over its banks, and how far from a canal's centreline its
# water is taken.
BUFFER_M = 20.0
CORRIDOR_M = 250.0
# Water other than a canal that the centreline runs through for this far (m) is the canal's own,
# however wide (the Outlet's channel, widened by erosion), not natural water it crosses.
OWN_M = 2_000.0
OSM = f"OpenStreetMap via Overture Maps {made.RELEASE}"

LAKEFRONT_SOURCE = (
    "Campanella, 'Cityscapes: The Lakefront Project', Times-Picayune, 13 April 2018 (the Orleans "
    "Levee Board's reclamation, 1926 to 1934: slurry pumped behind a bulkhead 3,000 to 4,000 feet "
    "offshore, the stepped seawall finished in 1930; tides had reached Robert E. Lee Boulevard and "
    "Leon C. Simon Drive); old shore along those streets"
)
AIRPORT_SOURCE = (
    "Campanella, 'Cityscapes: The Lakefront Project', Times-Picayune, 13 April 2018 (Shushan "
    "Airport, now Lakefront Airport, added to the scheme and finished in 1933 behind a vertical "
    "seawall); outline drawn by hand over its peninsula, approximate"
)
# The old shore's streets, west to east, and where it runs on flat to: the 17th Street Canal at
# West End and the Industrial Canal's west bank.
SHORE_STREETS = {"Allen Toussaint Boulevard", "Leon C. Simon Drive"}
SHORE_WEST, SHORE_EAST = -90.1235, -90.0335
LAKE_NORTH = 30.075
# Shushan Airport's peninsula (lon, lat), from the Industrial Canal's east bank.
AIRPORT = [(-90.0325, 30.0315), (-90.0120, 30.0315), (-90.0120, LAKE_NORTH), (-90.0325, LAKE_NORTH)]

# id, name, made_ce, source, and its parts: an Overture water centreline's name and, if only part
# of it, a lon range; the name of water polygons that are the canal (the outfall canals have no
# centrelines); or None and a (lon, lat) point in the polygon (the Algiers Canal's has no name).
DUG = [
    ("industrial-canal", "The Industrial Canal (Inner Harbor Navigation Canal)", 1923,
     "Wikipedia, Industrial Canal (dredging began 6 June 1918; first used 5 May 1923)",
     [("Inner Harbor Navigation Canal", None)]),
    ("intracoastal-new-orleans", "The Intracoastal Waterway from the Industrial Canal to the Rigolets", 1944,
     "Any year between the 1929 and 1991 stops draws the same. Wikipedia, Industrial Canal (during "
     "the Second World War the Intracoastal Waterway was rerouted through a new segment from the "
     "Rigolets west through the swamp to the canal)",
     [("Gulf Intracoastal Waterway", None), ("Mississippi River-Gulf Outlet", (-90.03, -89.925))]),
    ("mississippi-river-gulf-outlet", "The Mississippi River-Gulf Outlet", 1965,
     "Any year between the 1929 and 1991 stops draws the same. Wikipedia, Mississippi River-Gulf "
     "Outlet Canal (authorised 1956, completed 1965; closed to shipping on 22 April 2009 by a dam "
     "at Bayou La Loutre, its channel still water)",
     [("Mississippi River-Gulf Outlet", (-89.925, -89.60))]),
    ("harvey-canal", "The Harvey Canal", 1839,
     "Any year between the 1776 and 1857 stops draws the same. Campanella, 'Tunnels and the "
     "Intracoastal Waterway', Geographies of New Orleans, 2024 (Nicholas Noël Destréhan began "
     "digging it in 1839; the federal government bought it in 1924 and locked it in 1934)",
     [("Harvey Canal No. 1", None)]),
    ("algiers-canal", "The Algiers Canal", 1956,
     "Any year between the 1929 and 1991 stops draws the same. Campanella, 'Tunnels and the "
     "Intracoastal Waterway', Geographies of New Orleans, 2024 (the Intracoastal's alternative "
     "route, dug from the early 1950s and open by spring 1956)",
     [(None, (-90.0091, 29.8716))]),
]


@traced
def water_rows():
    return made.cached(
        "new-orleans-water",
        lambda: made.overture("base", "water", ["names", "subtype", "class", "geometry"], BBOX),
    )


@traced
def shore_roads():
    return made.cached("new-orleans-shore-roads", lambda: made.segments((-90.14, 30.00, -89.98, 30.06), SHORE_STREETS))


@traced
def trace(harbours_path):
    lon0, lat0 = (BBOX[0] + BBOX[2]) / 2, (BBOX[1] + BBOX[3]) / 2
    kx = math.cos(math.radians(lat0)) * made.METRES_PER_DEG
    metres = lambda lon, lat: ((lon - lon0) * kx, (lat - lat0) * made.METRES_PER_DEG)
    degrees = lambda x, y: (lon0 + x / kx, lat0 + y / made.METRES_PER_DEG)

    def local(g):
        return shapely.transform(g, lambda c: np.column_stack(metres(c[:, 0], c[:, 1])))

    def hand(points):
        return Polygon([metres(*p) for p in points])

    def piece(pid, name, made_ce, source, shape, dug=False):
        parts = sorted((q for q in getattr(shape, "geoms", [shape]) if q.area > 0.01e6), key=lambda q: -q.area)
        out = []
        for k, part in enumerate(parts):
            part = shapely.geometry.polygon.orient(part.simplify(SIMPLIFY_M), 1.0)
            ll = lambda ring: [[round(degrees(x, y)[1], 6), round(degrees(x, y)[0], 6)] for x, y in list(ring.coords)[:-1]]
            p = {"id": pid + (f"-{k + 1}" if len(parts) > 1 else ""), "name": name, "made_ce": made_ce, "source": source, "ring": ll(part.exterior)}
            if dug:
                p["dug"] = True
            if part.interiors:
                p["holes"] = [ll(h) for h in part.interiors]
            print(f"{p['id']}: {len(p['ring'])} points, {part.area / 1e6:.2f} km²", file=sys.stderr)
            out.append(p)
        assert out, f"{pid}: nothing traced"
        return out

    out = []
    # The lakefront: north of the old shore, from the 17th Street Canal to the Industrial Canal.
    roads = unary_union([local(LineString(c)) for _, c in shore_roads()])
    assert not roads.is_empty, "no shore streets"
    x_west, _ = metres(SHORE_WEST, lat0)
    x_east, _ = metres(SHORE_EAST, lat0)
    _, y_north = metres(lon0, LAKE_NORTH)
    shore = []
    for x in np.arange(x_west, x_east + 1.0, 25.0):
        cut = roads.intersection(LineString([(x, -1e6), (x, 1e6)]))
        ys = [p.y for p in getattr(cut, "geoms", [cut]) if not cut.is_empty and p.geom_type == "Point"]
        if ys:
            shore.append((x, max(ys)))
    assert len(shore) > 100, f"the old shore has {len(shore)} steps"
    shore = [(x_west, shore[0][1])] + shore + [(x_east, shore[-1][1])]
    lakefront = Polygon(shore + [(x_east, y_north), (x_west, y_north)])
    out += piece("new-orleans-lakefront", "New Orleans' lakefront, filled out into Lake Pontchartrain", 1930,
                 f"Any year between the 1929 and 1991 stops draws the same. {LAKEFRONT_SOURCE} ({OSM}).", lakefront)
    airport = hand(AIRPORT)
    out += piece("shushan-airport", "Shushan Airport (Lakefront Airport), built out into the lake", 1933,
                 f"Any year between the 1929 and 1991 stops draws the same. {AIRPORT_SOURCE}.", airport)
    made_land = lakefront.union(airport)

    # Dug: the harbour grid's water in each canal's polygons.
    lines, areas, named = {}, [], {}
    for row in water_rows():
        name = (row["names"] or {}).get("primary")
        g = shapely.from_wkb(row["geometry"])
        if g.geom_type in ("LineString", "MultiLineString") and name:
            lines.setdefault(name, []).append(g)
        elif g.geom_type in ("Polygon", "MultiPolygon") and row["subtype"] in ("canal", "river", "water", "lake"):
            areas.append((row["subtype"], local(shapely.make_valid(g))))
            if name:
                named.setdefault(name, []).append(areas[-1][1])
    for pid, name, made_ce, source, parts in DUG:
        centre, held = [], []
        for what, span in parts:
            if what is None:
                at = shapely.Point(metres(*span))
                held += [a for _, a in areas if a.contains(at)]
                continue
            if what not in lines:
                held += named[what]
                continue
            line = unary_union(lines[what])
            if span:
                line = line.intersection(shapely.box(span[0], BBOX[1], span[1], BBOX[3]))
            centre.append(local(line))
        corridor = unary_union([g.buffer(CORRIDOR_M) for g in centre] + [h.buffer(BUFFER_M) for h in held])
        # The canal's own polygons: canals its centreline meets, and any other water it runs
        # through for OWN_M or more (the Outlet's channel, widened by erosion). Natural water it
        # only crosses (Bayou Bienvenue, Chef Menteur Pass) and the marsh beside it are left out.
        line = unary_union(centre)
        own = held + [
            a for kind, a in areas
            if a.intersects(line) and (kind == "canal" or line.intersection(a).length >= OWN_M)
        ]
        assert own, f"{pid}: no water polygons along it"
        frame = unary_union(own).buffer(BUFFER_M).intersection(corridor).difference(made_land)
        bw, bs = degrees(*frame.bounds[:2])
        be, bn = degrees(*frame.bounds[2:])
        land = made.harbour_land(harbours_path, HARBOUR, (bw, bs, be, bn), metres)
        wet = frame.difference(land)
        wet = [q for q in getattr(wet, "geoms", [wet]) if q.area > 0.005e6]
        shape = unary_union(wet).buffer(BUFFER_M).intersection(frame)
        shape = unary_union([Polygon(q.exterior) for q in getattr(shape, "geoms", [shape]) if q.geom_type == "Polygon"])
        out += piece(pid, name, made_ce, f"{source}; outline the harbour grid's water ({OSM}).", shape, dug=True)
    return out


@traced
def main(harbours_path, out_path):
    made.update(out_path, trace(harbours_path))


if __name__ == "__main__":
    configure(None)
    main(*sys.argv[1:3])
