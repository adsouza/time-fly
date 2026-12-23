#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "shapely>=2", "pyarrow", "fsspec", "aiohttp", "requests", "zstandard"]
# ///
"""Trace islands built out at sea into made land (`data/hydrology/made_land.json`): the Palms,
The World and the Deira Islands off Dubai, and the like, which the game draws as sea before the year each was
finished (`timefly_core::hydrology::made_land`).

Each piece is the land of a harbour box (`harbours.bin`, OpenStreetMap's shore) inside a box
of its own and seaward of the old beach (a line, its land side named by a point on the beach's
landward side), wrapped in its convex hull and drawn REACH_M out over the water. The hull holds
the water between an island's fronds or between its islets, which is sea at every stop anyway.

Rewrites only the pieces it traces, keeping every other piece of `made_land.json` as it is.

    uv run --script tools/bakers/trace_islands.py data/hydrology/harbours.bin data/hydrology/made_land.json
"""

import math
import sys
from pathlib import Path

from shapely.geometry import LineString, Point, box
from shapely.ops import split

sys.path.insert(0, str(Path(__file__).resolve().parent))
_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
import trace_made_land as made
from timefly_bake.log import configure, traced

REACH_M = made.REACH_M
SIMPLIFY_M = 40.0

NAKHEEL = (
    "Wikipedia, Palm Islands and The World (Dubai): Palm Jumeirah's first residents moved in "
    "in 2006 (reclaimed 2001-2006); Palm Jebel Ali's reclamation finished in 2008 and The "
    "World's in January 2008; Bluewaters Island and Dubai Harbour opened in 2018; Wikipedia, Dubai "
    "Islands (the Palm Deira, begun 2005, re-branded and scaled down as the Deira Islands in "
    "October 2013, renamed Dubai Islands in 2022); outlines from "
    "OpenStreetMap's shore via Overture Maps "
    f"{made.RELEASE}"
)
# Dubai's beach from Jebel Ali to Umm Suqeim, (lon, lat): the Jumeirah coast runs straight
# north-east (55.103 E at 25.05 N, 55.191 E at 25.15 N in OpenStreetMap's shore).
JUMEIRAH_BEACH = [(54.947, 24.873), (55.297, 25.271)]
INLAND = (55.30, 25.00)
# Deira's shore from Dubai Creek's mouth to Al Mamzar, along the channel that parts it from the
# Deira Islands (25.286 N at 55.30 E, 25.31 N at 55.345 E in OpenStreetMap's shore).
DEIRA_BEACH = [(55.270, 25.272), (55.370, 25.318)]
DEIRA_INLAND = (55.33, 25.27)

# id, name, made_ce, note, harbour, box [west, south, east, north], beach line, a point inland.
ISLANDS = [
    ("palm-jumeirah", "The Palm Jumeirah", 2006, "", "dubai",
     (55.095, 25.090, 55.175, 25.145), JUMEIRAH_BEACH, INLAND),
    ("bluewaters-dubai-harbour", "Bluewaters Island and Dubai Harbour's breakwater", 2018, "", "dubai",
     (55.110, 25.070, 55.150, 25.095), JUMEIRAH_BEACH, INLAND),
    ("palm-jebel-ali", "The Palm Jebel Ali", 2008, "", "dubai",
     (54.957, 24.962, 55.030, 25.035), JUMEIRAH_BEACH, INLAND),
    ("the-world", "The World islands", 2008, "", "dubai",
     (55.120, 25.190, 55.200, 25.260), JUMEIRAH_BEACH, INLAND),
    ("deira-islands", "The Deira Islands (Dubai Islands)", 2015,
     "Begun as the Palm Deira in 2005 and scaled down to four islands as the Deira Islands in 2013; "
     "any year between the 1991 stop and Present draws the same.", "dubai",
     (55.282, 25.280, 55.355, 25.351), DEIRA_BEACH, DEIRA_INLAND),
]


@traced
def trace(harbours_path, piece):
    pid, name, made_ce, note, harbour, bbox, beach, inland = piece
    lon0, lat0 = (bbox[0] + bbox[2]) / 2, (bbox[1] + bbox[3]) / 2
    kx = math.cos(math.radians(lat0)) * made.METRES_PER_DEG
    metres = lambda lon, lat: ((lon - lon0) * kx, (lat - lat0) * made.METRES_PER_DEG)
    degrees = lambda x, y: (lon0 + x / kx, lat0 + y / made.METRES_PER_DEG)
    land = made.harbour_land(harbours_path, harbour, bbox, metres)
    frame = box(*metres(bbox[0], bbox[1]), *metres(bbox[2], bbox[3]))
    line = LineString([metres(*p) for p in beach])
    halves = split(frame, line).geoms
    inland_point = Point(metres(*inland))
    # Seaward of the beach: the half away from the inland point's side of the line.
    (ax, ay), (bx, by) = line.coords[0], line.coords[-1]
    side = lambda q: (bx - ax) * (q.y - ay) - (by - ay) * (q.x - ax) > 0
    sea = [q for q in halves if side(q.representative_point()) != side(inland_point)]
    assert sea, f"{pid}: its box lies wholly inland of the beach"
    at_sea = land.intersection(sea[0] if len(sea) == 1 else sea[0].union(sea[1]))
    hull = at_sea.convex_hull.buffer(REACH_M).intersection(sea[0] if len(sea) == 1 else sea[0].union(sea[1]))
    hull = max(getattr(hull, "geoms", [hull]), key=lambda q: q.area).simplify(SIMPLIFY_M)
    ring = [[round(degrees(x, y)[1], 6), round(degrees(x, y)[0], 6)] for x, y in list(hull.exterior.coords)[:-1]]
    print(f"{pid}: {len(ring)} points, {at_sea.area / 1e6:.1f} km² of land, hull {hull.area / 1e6:.1f} km²", file=sys.stderr)
    source = (note + " " if note else "") + NAKHEEL
    return {"id": pid, "name": name, "made_ce": made_ce, "source": source, "ring": ring}


@traced
def main(harbours_path, out_path):
    made.update(out_path, [trace(harbours_path, p) for p in ISLANDS])


if __name__ == "__main__":
    configure(None)
    main(*sys.argv[1:3])
