"""Checks how the ferry bake follows OpenStreetMap's ways between two landings."""

import json
import math

import bake_ferries as bake
import pytest

M = 1 / bake.M_PER_LAT
HOME = (0.0, 0.0)


def _at(east, north):
    """The point this many metres from the equator's zero."""
    return (north * M, east * M)


def _metres(line):
    return [tuple(round(v) for v in bake._metres(HOME, p)) for p in line]


def test_a_course_joins_ways_that_end_at_two_sides_of_a_stop():
    ways = [
        [_at(0, 0), _at(500, 0)],
        [_at(520, 10), _at(1000, 0)],
        [_at(0, 0), _at(0, 900), _at(1000, 0)],
    ]
    course = bake._course(ways, _at(3, 0), _at(998, 0))
    assert _metres(course) == [(0, 0), (500, 0), (520, 10), (1000, 0)]


def test_a_course_needs_a_way():
    with pytest.raises(SystemExit, match="no way"):
        bake._course(
            [[_at(0, 0), _at(9, 0)], [_at(900, 0), _at(990, 0)]], _at(0, 0), _at(990, 0)
        )


def test_a_course_stops_short_of_both_landings():
    line = bake._trimmed([_at(0, 0), _at(1000, 0)], _at(0, 0), _at(1000, 0))
    (first, _), (last, _) = _metres([line[0], line[-1]])
    assert 110 <= first <= 120 and 880 <= last <= 890
    # Landings close together leave at least one point between them.
    short = bake._trimmed([_at(0, 0), _at(100, 0)], _at(0, 0), _at(100, 0))
    assert short and all(40 <= x <= 60 for x, _ in _metres(short))


def test_a_course_keeps_the_bends_that_show():
    line = [_at(0, 0), _at(100, 1), _at(200, 60), _at(300, 0)]
    assert _metres(bake._simplified(line)) == [(0, 0), (100, 1), (200, 60), (300, 0)]
    assert len(bake._simplified([_at(0, 0), _at(100, 1), _at(200, 0)])) == 2


def test_the_file_is_what_the_tables_say():
    """The landings come from the script alone, and each route's calls from its row."""
    table = json.loads(bake.OUT.read_text())
    assert table["landings"] == [bake._landing_row(k) for k in bake.LANDINGS]
    assert bake.written(table) == bake.OUT.read_text()
    assert [r["id"] for r in table["routes"]] == list(bake.ROUTES)
    for route in table["routes"]:
        network, name, _, per_hour, out = bake.ROUTES[route["id"]]
        assert (route["network"], route["name"], 3600 // route["headway_s"]) == (
            network,
            name,
            per_hour,
        )
        calls = [(c["landing"], c["berth"]) for c in route["calls"]]
        there = len(out)
        assert calls[:there] == [(c[0], c[1]) for c in out]
        assert calls[there:] == [(c[0], c[-1]) for c in out[-2:0:-1]]
        assert all(c["then"] for c in route["calls"])


def test_every_berth_lies_at_its_stop():
    for key, (_, _, _, _, _, berths) in bake.LANDINGS.items():
        for name, (bow, _) in berths.items():
            assert math.hypot(*bow) < 130, f"{key} {name}"
