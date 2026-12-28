"""The layout of New York's underground stations (tools/bakers/subway_hall.py, subway_plan.py)."""

import sys
from pathlib import Path

import numpy as np
import pytest

shapely = pytest.importorskip("shapely")
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "bakers"))
from subway_hall import EAST_M, NORTH_M, ORIGIN, PLATFORM_M, TRACK_M, Hall  # noqa: E402
from subway_plan import OPEN_M, SLOPE, Streets, plan  # noqa: E402


def platform(low, high, length=160):
    """A platform north of the origin, between two offsets to the left of its axis."""
    return shapely.box(-high, 0, -low, length)


def two_sided(level=-1):
    tracks = [(shapely.LineString([(x, -50), (x, 210)]), [(level, None)]) for x in (-1.8, 1.8)]
    return Hall([platform(3.6, 7.6), platform(-7.6, -3.6)], tracks, level)


def test_a_hall_has_room_for_its_platforms_and_tracks():
    narrow = Hall([platform(1, 3.5), platform(-3.5, -1)], [], -2)
    for hall, count in ((two_sided(), 2), (narrow, 1)):
        assert len(hall.tracks) == count
        assert all(b - a >= PLATFORM_M - 1e-6 for a, b in hall.platforms)
        gap = hall.platforms[1][0] - hall.platforms[0][1]
        assert gap >= count * TRACK_M - 1e-6
        assert hall.walls == [hall.platforms[0][0], hall.platforms[1][1]]
    # Tracks run on both sides of a platform in the middle.
    island = Hall([platform(-2.5, 2.5)], [], -2)
    assert len(island.tracks) == 2
    assert island.walls[0] < island.tracks[0] < island.platforms[0][0]


def test_places_along_a_hall_and_back():
    hall = two_sided()
    s, t = hall.place(hall.at(40, 2.5))
    assert (s, t) == pytest.approx((40, 2.5), abs=1e-6)


def lonlat(points):
    return shapely.LineString([(x / EAST_M + ORIGIN[1], y / NORTH_M + ORIGIN[0]) for x, y in points])


def station(stop, level):
    entrances = [
        {"p": np.array([x, y]), "kind": "Stair", "exit": False}
        for x in (-10.0, 10.0)
        for y in (30.0, 130.0)
    ]
    return {"stop": stop, "halls": [two_sided(level)], "entrances": entrances}


@pytest.mark.parametrize("level", [-1, -2])
def test_every_platform_can_be_reached_from_the_sidewalk(level):
    road = lonlat([(0, -100), (0, 300)])
    streets = Streets([shapely.box(16, -100, 30, 300)], [(road, "secondary")], [])
    here = station("1", level)
    log = plan([here], lambda p: 10.0, streets)
    assert log["stairs"] == 4
    assert log["stairs with no way in"] == 0
    assert here["direct"] == (level == -1)
    for stair in here["stairs"]:
        # On the sidewalk: off the road and out of the building.
        assert 4 < abs(stair["top"][0]) < 16
        assert stair["length"] >= OPEN_M
        assert (stair["street"] - here["floor"]) / stair["length"] <= SLOPE + 1e-6
    if level == -2:
        hall = here["halls"][0]
        assert here["rooms"]
        ends = [hall.place(f["top"] + f["d"] * f["drop"] / SLOPE) for f in here["flights"]]
        for low, high in hall.platforms:
            assert any(low < t < high for _, t in ends)


def test_a_station_under_another_keeps_clear_of_it():
    streets = Streets([], [(lonlat([(0, -100), (0, 300)]), "secondary")], [])
    upper, lower = station("1", -1), station("2", -2)
    plan([upper, lower], lambda p: 10.0, streets)
    assert upper["halls"][0].y - lower["halls"][0].y > 4.8
