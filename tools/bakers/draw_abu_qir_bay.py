#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "shapely>=2", "pyarrow", "fsspec", "aiohttp", "requests", "zstandard"]
# ///
"""Draw the delta plain that sank into Abu Qir Bay, with Canopus and Thonis-Heracleion on it, into
made land (`data/hydrology/made_land.json`) as dug pieces: ground before the year each was lost,
sea after (`timefly_core::hydrology::made_land::undug_m`).

The shapes are drawn by hand, in kilometres east and north of Thonis, from the maps SOURCE names
(read off by eye, to about 300 m), rounded into beaches and given a natural wander of WANDER_M.
The pieces nest: the whole plain out to the shore of 500 BCE, what was left of it when Canopus
went, and Thonis's ground. All keep the lagoon round Thonis and the river's mouth as water.

Rewrites only the pieces it draws, keeping every other piece of `made_land.json` as it is.

    uv run --script tools/bakers/draw_abu_qir_bay.py data/hydrology/made_land.json
"""

import math
import sys
from pathlib import Path

import numpy as np
import shapely
from shapely.geometry import LineString, Polygon

sys.path.insert(0, str(Path(__file__).resolve().parent))
_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
import trace_made_land as made
from timefly_bake.log import configure, traced

SOURCE = (
    "Brocard et al. 2024, 'Fate of two cities built on sinking ground' (figs 1 and 3: the shore of "
    "500 BCE after Chen et al. 1992, the ridge to Canopus Island, the Canopic branch's old channels; "
    "the last coins, Canopus 729-730 CE and Thonis 775-785 CE); Stanley et al. 2004, 'Submergence of "
    "Ancient Greek Cities Off Egypt's Nile Delta', Journal of Coastal Research 20, 920 (the cities' "
    "places; Canopus lost after the great flood of 741-742 CE). Drawn by hand."
)

# Thonis-Heracleion (Stanley et al. 2004), the shapes' origin.
THONIS = (31.3129, 30.1278)
# The cities stood about 2 m over the sea when they were founded (Brocard et al. 2024).
LAND_TOP_M = 2.2
ROUND_KM = 0.35
WANDER_M = 90.0
STEP_KM = 0.2

# Along the south, 0.5 km or more inland of today's shore, west to east; it holds the banks of the
# Canopic branch between the lagoons of Abu Qir and Idku, which the coast mask has as one bay.
INLAND = [(-7.6, -0.4), (-6.2, -0.6), (-4.6, -3.0), (-0.6, -4.8), (1.0, -6.0), (1.6, -10.6),
          (4.6, -11.2), (7.6, -11.2), (6.4, -8.4), (5.2, -5.6), (8.0, -4.95), (13.0, -3.4),
          (18.5, 2.0), (22.6, 9.0)]
# The shore of 500 BCE, east to west, round the ridge's end at Nelson Island.
SHORE_500_BCE = [(22.4, 10.2), (16.6, 6.6), (11.8, 4.2), (6.5, 3.5), (5.0, 3.5), (2.0, 4.1),
                 (-0.6, 4.8), (-1.6, 5.6), (-2.6, 5.5), (-4.4, 3.6), (-6.2, 2.0), (-7.4, 1.4)]
# What was left of the plain in the eighth century, the towns on its last spit.
SHORE_742_CE = [(7.0, -3.6), (5.0, -1.8), (3.4, 0.6), (2.6, 2.4), (0.8, 2.7), (-1.6, 3.0),
                (-3.0, 3.9), (-4.4, 3.4), (-6.2, 2.0), (-7.4, 1.4)]
# Thonis's own ground, joined to today's shore.
SHORE_786_CE = [(6.0, -4.0), (4.4, -2.2), (2.8, 0.4), (2.1, 1.7), (0.4, 1.95), (-1.5, 1.6),
                (-2.0, 0.0), (-1.7, -1.8), (-1.4, -4.4)]

# The lagoon the city's islands stand in, its western lake, and the river's way through it: in from
# where the branch's drawn course ends, and out to the sea by the channel east of the city.
LAGOON = [(-1.25, -0.35), (-1.3, 0.35), (-0.75, 0.8), (0.3, 1.0), (1.15, 1.1), (1.5, 0.5),
          (1.45, -0.5), (0.95, -1.1), (0.6, -1.75), (0.0, -1.75), (-0.35, -0.9)]
MOUTH = [(1.1, 0.5), (1.25, 1.6), (1.35, 3.0), (1.6, 5.4)]
MOUTH_WIDE_KM = 0.55


@traced
def rounded(shape):
    """`shape` with its corners rounded, as beaches run."""
    return shape.buffer(ROUND_KM).buffer(-2 * ROUND_KM).buffer(ROUND_KM)


@traced
def wandering(shape, amount_km):
    """`shape` with its outline moved by a slow, fixed wander, so no shore is a ruled line."""
    ring = shape.exterior.segmentize(STEP_KM)
    points = shapely.get_coordinates(ring)[:-1]
    x, y = points.T
    shift = lambda a, b, c: np.sin(a * x + c) * np.cos(b * y - c) + 0.5 * np.sin(2.3 * b * x + 1.9 * a * y + 2 * c)
    moved = points + amount_km * np.column_stack([shift(2.1, 1.7, 0.4), shift(1.6, 2.4, 2.2)])
    return Polygon(moved).buffer(0)


@traced
def degrees(ring):
    """A ring in km about Thonis as `[lat, lon]` degrees, not closed."""
    per_lat = made.METRES_PER_DEG / 1000.0
    per_lon = per_lat * math.cos(math.radians(THONIS[0]))
    return [[THONIS[0] + y / per_lat, THONIS[1] + x / per_lon] for x, y in list(ring.coords)[:-1]]


@traced
def draw(pid, name, lost_ce, inland, shore, note):
    water = Polygon(LAGOON).union(LineString(MOUTH).buffer(MOUTH_WIDE_KM / 2))
    water = wandering(water.buffer(0.1).buffer(-0.1), WANDER_M / 2000.0)
    plain = wandering(rounded(Polygon(inland + shore)), WANDER_M / 1000.0)
    ground = plain.difference(water)
    parts = sorted(getattr(ground, "geoms", [ground]), key=lambda g: -g.area)
    pieces = []
    for k, part in enumerate(p for p in parts if p.area > 0.2):
        part = part.simplify(0.02)
        pieces.append({
            "id": pid if k == 0 else f"{pid}-{k + 1}", "name": name, "made_ce": lost_ce, "dug": True, "land_top_m": LAND_TOP_M,
            "source": f"{note} {SOURCE}", "ring": degrees(part.exterior),
            "holes": [degrees(h) for h in part.interiors],
        })
    return pieces


@traced
def main(out_path):
    to_thonis = [(-1.4, -4.4), (-0.6, -4.8)] + INLAND[4:11]
    made.update(out_path, [
        *draw("abu-qir-plain", "Abu Qir Bay's lost delta plain", 500, INLAND, SHORE_500_BCE,
              "Its loss was slow and no source dates it: the year is a guess between the branch's "
              "dwindling (the 5th century) and the cities' end."),
        *draw("canopus-ground", "The ground of Canopus", 742, INLAND[:11], SHORE_742_CE,
              "Canopus ended after the flood of 741-742."),
        *draw("thonis-ground", "The ground of Thonis-Heracleion", 786, to_thonis, SHORE_786_CE,
              "Its last coin is of 785 at the latest."),
    ])


if __name__ == "__main__":
    configure(None)
    main(sys.argv[1])
