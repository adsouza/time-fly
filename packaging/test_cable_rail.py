"""Cable railway import checks with synthetic OSM ways."""

import pytest

import bake_cable_rail as cable


def way(key, nodes, **tags):
    return {
        "id": key,
        "tags": {"railway": "funicular", **tags},
        "nodes": nodes,
        "geometry": [
            {"lat": 0.0001 if n == 5 else 0, "lon": (2 if n == 5 else n) * 0.001}
            for n in nodes
        ],
    }


@pytest.mark.parametrize(
    "tags",
    [
        {"railway": "tram"},
        {"access": "private"},
        {"passenger": "no"},
        {"usage": "industrial"},
        {"service": "siding"},
        {"disused:railway": "funicular"},
        {"construction": "yes"},
        {"start_date": "2030-05-19"},
        {"tunnel": "yes"},
    ],
)
def test_no_car_on_excluded_lines(tags):
    assert not list(cable._funiculars([way(10, [0, 1], **tags)]))


def test_connected_ways_join_in_either_direction_and_keep_tunnel_flags():
    ways = [
        way(10, [0, 1], start_date="1904-01-01"),
        way(11, [2, 1], tunnel="yes"),
        way(12, [2, 3], bridge="yes"),
    ]
    (row,) = cable._funiculars(ways)
    assert list(cable._funiculars(ways[::-1])) == [row]
    key, year, kind, path, back = row
    assert (key, year, kind, back) == (10, 1904, 0, [])
    assert sorted(p[2] for p in path[1:]) == [0, 1, 255]
    assert path[2][2] == 255


def test_passing_loop_keeps_both_branches_and_single_track_ends():
    ways = [way(10, [0, 1, 2, 3, 4]), way(11, [1, 5, 3])]
    ((_, year, _, out, back),) = cable._funiculars(ways)
    assert year == 0
    assert out[:2] == back[-2:][::-1]
    assert out[-2:] == back[:2][::-1]
    assert out[2] != back[2]


def test_street_service_never_jumps_a_gap_or_uses_an_electric_tram():
    tags = dict(railway="tram", gauge="1067", electrified="no")
    ways = {1: way(1, [0, 1], **tags), 2: way(2, [1, 2], **tags)}
    assert len(cable._street(ways, [1, 2])) == 3
    with pytest.raises(ValueError, match="Disconnected"):
        cable._street(ways, [2, 1])
    ways[1]["tags"]["electrified"] = "contact_line"
    with pytest.raises(ValueError, match="Unexpected"):
        cable._street(ways, [1])
