"""The lines and halls of Beijing's subway (tools/bakers/bake_beijing_subway.py)."""

import sys
from pathlib import Path

import numpy as np
import pytest

shapely = pytest.importorskip("shapely")
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "bakers"))
import bake_beijing_subway as bake  # noqa: E402


def stops(**opened):
    return {k: bake.Stop({"zh": f"{k}站", "en": f"{k} station"}, np.zeros(2), y) for k, y in opened.items()}


def beside(*pairs):
    return [{"s": a, "to": b, "line": "Q1"} for a, b in pairs]


def test_a_line_runs_from_one_end_to_the_other():
    line = bake.Line("BJ0", "0", "Q1", "A E")
    all_stops = stops(A=2000, B=2000, C=9999, D=2000, E=2000, depot=2000)
    pairs = beside(("A", "B"), ("B", "C"), ("C", "D"), ("D", "E"), ("B", "depot"))
    # Trains go through a station that is not open yet.
    assert bake.way(line, all_stops, pairs) == ["A", "B", "D", "E"]


def test_a_ring_is_gone_round_once():
    line = bake.Line("BJ0", "0", "Q1", "A A")
    pairs = beside(("A", "B"), ("B", "C"), ("C", "D"), ("D", "A"))
    path = bake.way(line, stops(A=1, B=1, C=1, D=1), pairs)
    assert path[0] == "A" and sorted(path) == ["A", "B", "C", "D"]


def test_a_shared_station_opens_with_its_own_part_of_the_line():
    all_stops = stops(A=2012, B=1971, C=2012, D=2020)
    assert bake.years(["A", "B", "C", "D"], {"B"}, all_stops) == [2012, 2012, 2012, 2020]


@pytest.mark.parametrize(("apart", "platforms"), [(12.0, 1), (7.0, 1), (4.0, 2), (0.3, 1)])
def test_a_platform_lies_between_tracks_that_leave_room(apart, platforms):
    first = shapely.LineString([(0, -400), (0, 400)])
    second = shapely.LineString([(apart, -400), (apart, 400)])
    for on in (0, 60):
        hall = bake.lay_hall(np.zeros(2), first, second, 120, -2, on)
        assert len(hall.platforms) == platforms and len(hall.tracks) == 2
        assert hall.length == pytest.approx(120, abs=1)
        assert hall.at(hall.length / 2, 0)[1] == pytest.approx(on, abs=1)


def test_stations_near_one_another_are_laid_out_together():
    at = [(0, 0), (600, 0), (1_200, 0), (5_000, 0)]
    found = bake.groups([{"stop": i, "lie": (np.array(p, float),)} for i, p in enumerate(at)])
    assert [[s["stop"] for s in g] for g in found] == [[0, 1, 2], [3]]
