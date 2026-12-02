import numpy as np

from timefly_bake.coastmask import intervals


def rectangle(west, south, east, north):
    return np.array([(west, south), (east, south), (east, north),
                     (west, north), (west, south)], dtype=float)


def test_shoreline_union_preserves_a_hole_and_a_separate_island():
    mainland = rectangle(-150, -60, 60, 60)
    lake = rectangle(-90, -30, -30, 30)
    island = rectangle(-90, -30, -60, 0)
    neighbour = rectangle(30, -60, 120, 60)
    rows = list(intervals([[mainland, lake], [island], [neighbour]], 12, 6))
    assert rows == [[], [(1, 10)], [(1, 3), (5, 10)], [(1, 4), (5, 10)], [(1, 10)], []]
