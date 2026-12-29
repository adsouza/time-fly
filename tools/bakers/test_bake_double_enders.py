"""Checks how the double-enders' bake finds slips and courses on a date's drawn water."""

import json
import math
from itertools import pairwise

import bake_double_enders as bake
import numpy as np
import pytest
from bake_ferries import written

BOAT = (60.0, 19.0)


@pytest.fixture
def harbour(tmp_path):
    """Deep water with the land south of a shore 400 m up the grid, and a tongue of land off it."""
    depth = np.full((bake.ROWS, bake.COLS), 60, np.int8)
    depth[:50] = -20
    depth[50:200, 300:305] = -20
    depth.tofile(tmp_path / "1900.bin")

    def build(mapped=()):
        return bake.Harbour(tmp_path, 1900, mapped)

    return build


def _foot(monkeypatch, east, north=400.0):
    row = ("A Street", *bake._latlon(np.array([east, north])), 0)
    monkeypatch.setitem(bake.FEET, "here", row)


def test_slips_lie_side_by_side_at_the_shore(harbour, monkeypatch):
    _foot(monkeypatch, 1000.0)
    rows = harbour().slips("here", [BOAT, BOAT])
    (a, _, gap), (b, _, _) = rows
    assert math.dist(a, b) == pytest.approx(
        BOAT[1] + 2 * bake.RACK_ROOM_M + bake.RACK_M
    )
    assert all(heading == 0 for _, heading, _ in rows)
    assert 395 <= a[1] <= 430 and gap <= 30


def test_a_slip_keeps_off_a_mapped_pier(harbour, monkeypatch):
    _foot(monkeypatch, 1000.0)
    pier = np.array([[985.0, 380.0], [1015.0, 380.0], [1015.0, 600.0], [985.0, 600.0]])
    ((bow, _, _),) = harbour([(1880, 1920, pier)]).slips("here", [BOAT])
    assert abs(bow[0] - 1000.0) > 15 + BOAT[1] / 2
    # One long gone is in nobody's way.
    ((bow, _, _),) = harbour([(1800, 1850, pier)]).slips("here", [BOAT])
    assert abs(bow[0] - 1000.0) < 1


def test_no_slip_is_put_inland(harbour, monkeypatch):
    _foot(monkeypatch, 1000.0, north=100.0)
    with pytest.raises(SystemExit, match="no room"):
        harbour().slips("here", [BOAT])


def test_a_course_goes_round_the_land(harbour):
    here = harbour()
    a, b = np.array([2000.0, 800.0]), np.array([2900.0, 800.0])
    course = here.course(a, b)
    assert len(course) > 2
    for p, q in pairwise(course):
        for t in np.linspace(0, 1, 50):
            x, y = ((p + (q - p) * t) / bake.CELL_M).astype(int)
            assert here.wet[y, x]
    # Straight where nothing is in the way.
    assert len(here.course(np.array([4000.0, 3000.0]), np.array([6000.0, 5000.0]))) == 2


def test_the_file_is_what_the_tables_say():
    table = json.loads(bake.OUT.read_text())
    assert written(table) == bake.OUT.read_text()
    wanted = [
        (f"{feet[0]}-{feet[-1]}-{date}", network, per_hour)
        for date, (_, _, _, lines) in bake.DATES.items()
        for network, per_hour, *feet in lines
    ]
    assert [
        (r["id"], r["network"], 3600 // r["headway_s"]) for r in table["routes"]
    ] == wanted
    for route in table["routes"]:
        # Out by its landings and back.
        calls = [c["landing"] for c in route["calls"]]
        assert calls[1:] == calls[1:][::-1]
