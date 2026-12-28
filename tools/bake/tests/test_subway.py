"""The layout of New York's underground stations (tools/bakers/subway_hall.py, subway_plan.py)."""

import sys
from pathlib import Path

import numpy as np
import pytest

shapely = pytest.importorskip("shapely")
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "bakers"))
import subway_joined  # noqa: E402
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


def row(stop, at, turn, level):
    """A table row of one line's station at `at`, its axis turned by `turn`, with one stair."""
    d = np.array([np.sin(turn), np.cos(turn)])
    left = np.array([-d[1], d[0]])
    stair = d * 5 + left * 30
    return {
        "stop": stop,
        "name": "Test",
        "at": [ORIGIN[0] + at[1] / NORTH_M, ORIGIN[1] + at[0] / EAST_M],
        "opened": 1904 + int(stop[-1]),
        "routes": [stop],
        "direct": False,
        "halls": [
            {
                "depth": 9.0 if level == -1 else 19.0,
                "axis": [(d * -80).tolist(), (d * 80).tolist()],
                "walls": [-7.8, 7.8],
                "platforms": [[-4.0, 4.0]],
                "tracks": [-5.8, 5.8],
            }
        ],
        "rooms": [],
        "stairs": [{"at": stair.tolist(), "dir": (-d).tolist(), "run": 8.0}],
        "flights": [],
    }


def test_a_great_station_keeps_its_lines_and_their_stairs():
    cross = np.radians(120)
    rows = [
        row("631", (0, 0), 0.0, -1),
        row("723", (110, -63), cross + np.pi, -2),
        row("901", (-180, 104), cross + np.pi, -1),
        row("999", (900, 900), 0.0, -1),
    ]
    only = {"GrandCentral": subway_joined.JOINED["GrandCentral"]}
    with pytest.MonkeyPatch.context() as patch:
        patch.setattr(subway_joined, "JOINED", only)
        joined, other = subway_joined.join(rows, lambda p: 12.0)
    assert other == rows[3]
    assert joined["design"] == "GrandCentral"
    assert joined["routes"] == ["631", "723", "901"]
    assert [h["routes"] for h in joined["halls"]] == [["631"], ["723"], ["901"]]
    assert joined["opened"] == 1905
    # Every line can be reached from a concourse.
    assert {f["hall"] for f in joined["flights"]} == {0, 1, 2}
    assert joined["chambers"] and not joined["rooms"]
