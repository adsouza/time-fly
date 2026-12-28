import json

import numpy as np
import pytest
import shapely

import bake_skylines
import skyline_sections
from skyline_sections import JOINED, RECORD, join, measure, unpack

# A 45 m by 20 m tower with a wing 20 m wide and 60 m long along the avenue, round a yard.
OUTLINE = shapely.Polygon([(0, 0), (65, 0), (65, 60), (45, 60), (45, 20), (0, 20)])


def roof(wing, tower=88.0):
    def at(x, y):
        return np.where((x < 45) & (y < 20), tower, wing)

    return at


def fit(part):
    return (r for p in bake_skylines._pieces(part) for r in bake_skylines._inscribed(p))


def old():
    return list(bake_skylines._inscribed(OUTLINE))


def near(pieces, x, y):
    return next(p for p in pieces if abs(p[0] - x) < p[2] and abs(p[1] - y) < p[3])


def test_a_towers_lower_wing_stands_at_its_own_height():
    pieces = measure(OUTLINE, 88.0, old(), roof(38.0), fit)
    assert near(pieces, 20, 10)[4] == 88.0
    for y in (5, 30, 55):
        assert near(pieces, 55, y)[4] == pytest.approx(38.0)
    # The pieces meet, and leave the yard open.
    assert sum(4 * p[2] * p[3] for p in pieces) == pytest.approx(OUTLINE.area, rel=0.03)
    assert all(p[0] - p[2] >= 44 or p[1] + p[3] <= 21 for p in pieces)


def test_the_tallest_section_keeps_the_recorded_height():
    pieces = measure(OUTLINE, 85.0, old(), roof(38.0), fit)
    assert max(p[4] for p in pieces) == 85.0


@pytest.mark.parametrize("tower", [20.0, 150.0])
def test_a_building_newer_than_the_survey_keeps_its_pieces(tower):
    assert measure(OUTLINE, 88.0, old(), roof(12.0, tower), fit) is None


def test_a_building_the_survey_hardly_saw_keeps_its_pieces():
    def hidden(x, y):
        return np.where(y < 40, np.nan, 38.0)

    assert measure(OUTLINE, 38.0, old(), hidden, fit) is None


def test_a_plain_block_keeps_its_piece():
    block = shapely.box(0, 0, 30, 20)
    pieces = list(bake_skylines._inscribed(block))
    assert measure(block, 30.0, pieces, lambda x, y: np.full(x.shape, 30.0), fit) is None


def test_join_marks_a_buildings_pieces_and_keeps_every_other_row():
    single, low, high = (0, 5, 10, 10, 90, 120), (9, 9, 20, 10, 1799, 80), (-7, 3, 10, 10, 1799, 300)
    rows = np.array(sorted([single, single, low, high]), RECORD)
    out = join(rows, [([low, high], [low, high]), ([single, (1, 1, 1, 1, 1, 1)], [low])])
    joined = (*low[:4], low[4] | JOINED, low[5])
    assert out.tolist() == [high, joined, single, single]


def test_only_a_joined_piece_carries_the_mark_in_the_shipped_plans():
    data = bake_skylines.pathlib.Path(__file__).resolve().parents[2] / "data/culture"
    for plan in json.loads((data / "skylines.json").read_text())["skylines"]:
        baked = json.loads((data / f"skylines/{plan['id']}.json").read_text())
        rows = unpack(baked["footprints"])
        later = rows["yaw"] >= JOINED
        assert not later[0] and later.any(), plan["id"]
        # A run's pieces stand no taller than its first.
        first = rows["height"][np.maximum.accumulate(np.where(later, 0, np.arange(len(rows))))]
        assert (rows["height"] <= first).all(), plan["id"]
        assert ("lidar" in plan) == ("measured" in baked["footprints"]), plan["id"]


def test_a_missing_ground_is_nan():
    surface = skyline_sections.Surface(np.array([0.0, 0.0]), (40, 40))
    surface.add(np.array([[5.5, 5.5], [5.2, 5.7], [30.5, 5.5]]), np.array([10.0, 12.0, 3.0]), np.array([False, False, True]))
    surface.finish()
    assert surface.roof(np.array([5.9, 6.9, 99.0]), np.array([5.1, 5.1, 5.1])).tolist()[0] == 12.0
    assert np.isnan(surface.roof(np.array([6.9, 99.0]), np.array([5.1, 5.1]))).all()
    assert surface.ground_near(20.0, 5.0, 1.0) == 3.0
