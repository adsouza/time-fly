"""Streets cut, strung and kept so that a bus can drive on for ever, the right way round."""

import struct

import pytest
import zstandard

import bake_buses as buses

buses.bake_city("london")

# A corner of the bake's grid, in 1e-7 degree, and steps of about a metre.
WEST, SOUTH = -1_000_000, 515_000_000
EAST_M, NORTH_M = 1 / buses.SCALE[0], 1 / buses.SCALE[1]


def at(east, north):
    return round(WEST + east * EAST_M), round(SOUTH + north * NORTH_M)


def row(points, key=10, width=8, crossing=0):
    return key, width, crossing, points


def test_a_one_way_street_runs_as_the_tiles_draw_it():
    a, b, c = at(0, 0), at(50, 0), at(90, 10)
    # The pack's row runs against the traffic.
    found = buses.segments([row([c, b, a])], [(a, b, True), (b, c, True)], {})
    assert found == {(a, b): (8, True, True), (b, c): (8, True, True)}


def test_a_street_cut_elsewhere_takes_the_direction_of_the_one_it_lies_on():
    a, b = at(0, 0), at(100, 0)
    near = [at(80, 0.5), at(20, 0.5)]
    found = buses.segments([row(near)], [(a, b, True)], {})
    assert list(found) == [tuple(reversed(near))]


def test_a_street_the_tiles_lost_goes_by_its_own_tag_or_is_left_out():
    line = [at(0, 0), at(50, 0)]
    # A tag belongs to a row whose id names one way: it ends in 2.
    assert list(buses.segments([row(line, key=72)], [], {7: 2})) == [tuple(line[::-1])]
    assert buses.segments([row(line, key=70)], [], {7: 2}) == {}


def test_streets_that_cross_on_the_ground_meet_and_a_bridge_does_not():
    along = at(0, 0), at(100, 0)
    for ground in (True, False):
        over = at(50, -40), at(50, 40)
        parts = {along: (8, False, True), over: (8, False, ground)}
        assert len(buses.crossed(parts)) == (4 if ground else 2)


def test_ends_a_little_apart_are_joined():
    a, b, c, d = at(0, 0), at(50, 0), at(50.8, 0.3), at(90, 0)
    found = buses.joined({(a, b): 1, (c, d): 2})
    assert len({p for pair in found for p in pair}) == 3


def test_a_chain_runs_through_bends_and_stops_where_streets_meet_or_change():
    a, b, c, d = at(0, 0), at(50, 0), at(90, 20), at(150, 20)
    parts = {(a, b): (8, False), (c, b): (8, False), (c, d): (9, False)}
    lines = sorted(len(line) for line, _, _ in buses.chains(parts))
    assert lines == [2, 3]


def square():
    """A ring of one-way streets with a dead end off one corner."""
    corners = [at(0, 0), at(200, 0), at(200, 200), at(0, 200)]
    ring = [([p, q], 8, True) for p, q in zip(corners, corners[1:] + corners[:1])]
    return ring + [([corners[0], at(-200, 0)], 8, False)]


def test_only_streets_that_lead_on_for_ever_are_kept():
    assert sorted(buses.rounds(square())) == [0, 1, 2, 3]


def test_a_two_way_ring_is_driven_both_ways():
    ring = [(line, width, False) for line, width, _ in square()[:4]]
    kept = buses.rounds(ring)
    assert len(kept) == 4
    # All one way round, or the other: a bus never turns back in the street.
    assert all(len(ways) == 1 for ways in kept.values())


@pytest.mark.parametrize(
    "city, least", [("london", (5_000, 3_000, 5_000)), ("karachi", (4_000, 40, 400)), ("new_york", (2_000, 1_000, 6_000))]
)
def test_the_shipped_streets_read_back_whole(city, least, monkeypatch):
    monkeypatch.setattr(buses, "BOX", buses.CITIES[city])
    raw = (buses.ROOT / f"data/buses/{city}.bin").read_bytes()
    assert raw[:4] == b"BUS1"
    data = zstandard.ZstdDecompressor().decompress(raw[4:])
    chains, points, stops, lights = struct.unpack_from("<4I", data)
    assert len(data) == 16 + 10 * chains + points + 7 * (stops + lights)
    assert all(n > low for n, low in zip((chains, stops, lights), least, strict=True))
    offset, first = 16 + 10 * chains, []
    for _ in range(chains):
        count, lon, lat = struct.unpack_from("<Hii", data, offset)
        assert count >= 2 and buses.inside((lon, lat), 0.05)
        first.append(count)
        offset += 10 + 4 * (count - 1)
    assert offset == 16 + 10 * chains + points
    for _ in range(stops + lights):
        chain, _, flags = struct.unpack_from("<IHB", data, offset)
        assert chain < chains and flags in (0, 1)
        offset += 7


@pytest.mark.parametrize("inside", [True, False])
def test_the_box_ends_where_it_says(inside):
    west = buses.BOX[0] + (0.001 if inside else -0.001)
    assert buses.inside((west * 1e7, 51.5e7)) == inside


def test_every_city_has_a_box_of_its_own():
    for west, south, east, north in buses.CITIES.values():
        assert west < east and south < north
