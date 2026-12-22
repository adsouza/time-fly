#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "shapely>=2", "pyarrow", "fsspec", "aiohttp", "requests", "zstandard"]
# ///
"""Trace water dug out of the land into made land (`data/hydrology/made_land.json`) as dug
pieces (`"dug": true`), which the game draws as ground before the year each was flooded
(`timefly_core::hydrology::made_land::undug_m`): Dubai Creek's Business Bay reach (2007) and the
Dubai Water Canal on to the sea (2016).

Each piece is a named OpenStreetMap water polygon (via Overture Maps), cut on a line (a road
that marks where one dig ended and the next began, its side named by a point), drawn BUFFER_M
out over its banks so the harbour grid's water cells along it lie well inside.

Rewrites only the pieces it traces, keeping every other piece of `made_land.json` as it is.

    uv run --script tools/bakers/trace_canals.py data/hydrology/made_land.json
"""

import math
import sys
from pathlib import Path

import shapely
from shapely.geometry import LineString, Point, Polygon, box
from shapely.ops import split, unary_union

sys.path.insert(0, str(Path(__file__).resolve().parent))
_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
import trace_made_land as made
from timefly_bake.log import configure, traced

BUFFER_M = 20.0
SIMPLIFY_M = 8.0

DUBAI = (
    "Wikipedia, Dubai Creek: the Business Bay extension of the creek from Ras Al Khor was finished "
    "in September 2007 and ends at Shaikh Zayed Road; the Dubai Water Canal carried it on to the "
    "sea, inaugurated 9 November 2016 (Gulf News, 'Dubai Creek now reaches Shaikh Zayed Road'); "
    "outline OpenStreetMap's water 'Dubai Canal' via Overture Maps "
    f"{made.RELEASE}"
)
DUBAI_BOX = (55.225, 25.175, 55.340, 25.210)
# Shaikh Zayed Road where it crosses the canal (55.2548 E, 25.1859 N), along its bearing; the
# cut runs on straight past these two points.
SHAIKH_ZAYED_ROAD = [(55.2480, 25.1787), (55.2620, 25.1936)]

# id, name, made_ce, note, Overture water name, box, cut line, a point on the piece's side.
CANALS = [
    ("dubai-water-canal", "The Dubai Water Canal", 2016, "", "قناة دبي", DUBAI_BOX,
     SHAIKH_ZAYED_ROAD, (55.2326, 25.1969)),
    ("business-bay-creek", "Dubai Creek's Business Bay reach", 2007,
     "Any year between the 1991 stop and Present draws the same.", "قناة دبي",
     DUBAI_BOX, SHAIKH_ZAYED_ROAD, (55.3000, 25.1980)),
]


@traced
def water(name, bbox):
    """The union of Overture's water polygons named `name` meeting `bbox`, (lon, lat)."""
    rows = made.cached(
        "canal-water-" + "-".join(f"{v:.3f}" for v in bbox),
        lambda: made.overture("base", "water", ["names", "subtype", "geometry"], bbox),
    )
    polys = []
    for row in rows:
        if ((row["names"] or {}).get("primary")) != name:
            continue
        g = shapely.from_wkb(row["geometry"])
        if g.geom_type in ("Polygon", "MultiPolygon"):
            polys.append(g)
    assert polys, f"no water named {name} in {bbox}"
    return unary_union(polys)


@traced
def trace(piece):
    pid, name, made_ce, note, water_name, bbox, cut, side_point = piece
    lon0, lat0 = (bbox[0] + bbox[2]) / 2, (bbox[1] + bbox[3]) / 2
    kx = math.cos(math.radians(lat0)) * made.METRES_PER_DEG
    metres = lambda lon, lat: ((lon - lon0) * kx, (lat - lat0) * made.METRES_PER_DEG)
    degrees = lambda x, y: (lon0 + x / kx, lat0 + y / made.METRES_PER_DEG)
    wet = shapely.transform(water(water_name, bbox), lambda c: (c - (lon0, lat0)) * (kx, made.METRES_PER_DEG))
    frame = box(*metres(bbox[0], bbox[1]), *metres(bbox[2], bbox[3]))
    # The cut, drawn on past the frame both ways so it parts it.
    (ax, ay), (bx, by) = metres(*cut[0]), metres(*cut[-1])
    far = 4 * frame.length / math.hypot(bx - ax, by - ay)
    line = LineString([(ax - (bx - ax) * far, ay - (by - ay) * far), (bx + (bx - ax) * far, by + (by - ay) * far)])
    mine = Point(metres(*side_point))
    halves = [h for h in split(frame, line).geoms if h.buffer(1.0).contains(mine)]
    assert len(halves) == 1, f"{pid}: its point names no one side of the cut"
    shape = wet.buffer(BUFFER_M).intersection(halves[0])
    shape = max(getattr(shape, "geoms", [shape]), key=lambda q: q.area).simplify(SIMPLIFY_M)
    # A hole (an islet, the land in a tight bend) is ground before the dig and after it alike,
    # so the outline may hold it.
    shape = Polygon(shape.exterior)
    ring = [[round(degrees(x, y)[1], 6), round(degrees(x, y)[0], 6)] for x, y in list(shape.exterior.coords)[:-1]]
    print(f"{pid}: {len(ring)} points, {wet.intersection(halves[0]).area / 1e4:.1f} ha of water", file=sys.stderr)
    source = (note + " " if note else "") + DUBAI
    return {"id": pid, "name": name, "made_ce": made_ce, "source": source, "dug": True, "ring": ring}


@traced
def main(out_path):
    made.update(out_path, [trace(p) for p in CANALS])


if __name__ == "__main__":
    configure(None)
    main(sys.argv[1])
