"""Eligibility and service codes shared with the runtime dispatcher."""

import re
import struct

import pytest
from bake_railways import (
    CARRIERS,
    RAISED,
    ROOT,
    _array,
    _edges,
    _mouths,
    _raised,
    _traffic,
    cells,
    elevated_ways,
    exact_sites,
)
from rail_joins import MOUTH


@pytest.mark.parametrize(
    "kind", ["ng", "du", "narrow_gauge", "light_rail", "disused", "preserved"]
)
def test_only_heavy_rail_can_dispatch(kind):
    assert _traffic(kind, "LGV Sud-Est") == 0


@pytest.mark.parametrize(
    "tags",
    [
        {"service": "yard"},
        {"service": "siding"},
        {"service": "spur"},
        {"service": "crossover"},
        {"usage": "test"},
        {"abandoned": "yes"},
        {"disused": "yes"},
    ],
)
def test_exclusions_win_even_on_named_express_lines(tags):
    assert _traffic("rail", "東海道新幹線", tags) == 0


@pytest.mark.parametrize(
    "name,tags,code",
    [
        ("Main", {}, 1),
        ("LGV Sud-Est", {}, 2),
        ("High Speed 1", {}, 2),
        ("California High Speed Rail; Lead to Extension Project", {}, 1),
        ("京沪高速铁路", {}, 2),
        ("", {"highspeed": "yes", "electrified": "yes"}, 2),
        ("", {"railway:traffic_mode": "freight"}, 3),
        ("", {"electrified": "contact_line"}, 4),
        ("東海道新幹線", {"highspeed": "yes"}, 5),
    ],
)
def test_traffic_classes(name, tags, code):
    assert _traffic("rail", name, tags) == code


def _decode(tile, cell, record):
    """An edge's ends in whole units, as the game reads them, and its class."""
    west = (tile % 72 * 50 + cell % 50 - 1800) * 10000
    south = (tile // 72 * 50 + cell // 50 - 900) * 10000
    x, y, u, v, _, _, kind = struct.unpack("<hhhhHHB", bytes(record))
    return (x + west, y + south), (u + west, v + south), kind


def test_a_long_edge_is_cut_to_fit_its_cells_and_keeps_its_mouths_outside():
    line = [(-0.31, 51.0), (0.02, 51.13)]
    edges = _array(_edges(line, 0, 0, 6 | MOUTH.sum()), 7)
    pieces = sorted(_decode(*row) for row in zip(*cells(edges)))
    assert [p[0] for p in pieces[1:]] == [p[1] for p in pieces[:-1]]
    assert (pieces[0][0], pieces[-1][1]) == ((-31000, 5100000), (2000, 5113000))
    marks = [kind & MOUTH.sum() for *_, kind in pieces]
    assert marks == [MOUTH[0], *[0] * (len(pieces) - 2), MOUTH[1]]
    assert all(abs(b[0] - a[0]) <= 10000 for a, b, _ in pieces)


def test_an_edge_over_the_date_line_stays_short():
    edges = _array(_edges([(179.99, 65.0), (-179.98, 65.0)], 0, 0, 1), 7)
    (tile,), _, (record,) = cells(edges)
    assert tile % 72 == 0
    assert struct.unpack("<hhhhHHB", bytes(record))[:4] == (-1000, 0, 2000, 0)


def test_records_come_by_tile_cell_and_then_bytes_with_the_class_last():
    line = [(10.0, 50.0), (10.01, 50.0), (10.02, 50.01), (11.0, 50.0), (31.0, 12.0)]
    edges = _array((e for k in (4, 1) for e in _edges(line, 1900, 1950, k)), 7)
    tiles, spots, records = cells(edges)
    keys = [(t, c, bytes(r)) for t, c, r in zip(tiles, spots, records)]
    assert keys == sorted(keys)


def test_a_tunnel_has_a_mouth_at_each_end_that_leads_inward():
    first, last = _mouths([(0.0, 60.0), (0.1, 60.0), (0.1, 60.1)], (1900, 9999))
    assert first == pytest.approx([0, 6000000, 1, 0, 1900, 9999])
    assert last == pytest.approx([10000, 6010000, 0, -1, 1900, 9999])


def test_the_landmarks_that_carry_tracks_match_the_game():
    source = (ROOT / "crates/timefly_railways/src/lib.rs").read_text()
    body = source.split("pub fn carries_tracks")[1].split("&& p.stage")[0]
    assert re.findall('"([a-z-]+)"', body) == CARRIERS
    assert len(exact_sites()) > len(CARRIERS)


def test_elevated_ways_are_listed_once_and_marked_clear_of_the_classes(tmp_path):
    ways = elevated_ways()
    assert len(ways) > 40
    assert set(ways.values()) == set(RAISED.values())
    assert min(RAISED.values()) > max(range(10))
    twice = tmp_path / "elevated.json"
    twice.write_text(
        '{"columns": {"New York": {"A": [1, 2]}}, "arches": {"Berlin": {"B": [2]}}}'
    )
    with pytest.raises(ValueError, match="twice"):
        elevated_ways(twice)


@pytest.mark.parametrize(
    ("tags", "raised"),
    [
        ({"bridge": "viaduct"}, True),
        ({"layer": "1"}, True),
        ({"layer": "-1"}, False),
        ({"bridge": "no"}, False),
        ({}, False),
    ],
)
def test_only_ways_above_the_ground_can_be_listed_as_elevated(tags, raised):
    assert _raised(tags) == raised
