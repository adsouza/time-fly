"""Dated surface tracks, junctions, direction and packing."""

from collections import Counter

import pytest

from bake_streetcars import DIRECTED, SCALE, _cell, _dates, _edges


def _way(**tags):
    return {"id": 1, "tags": {"railway": "tram", **tags}}


@pytest.mark.parametrize(
    "tags",
    [
        {"railway": "rail"},
        {"railway": "light_rail"},
        {"tunnel": "yes"},
        {"service": "siding"},
        {"service": "crossover"},
        {"service": "yard"},
        {"usage": "test"},
        {"electrified": "no"},
        {"traction": "horse"},
        {"disused": "yes"},
        {"construction": "tram"},
        {"location": "underground"},
    ],
)
def test_exclude_non_passenger_and_non_electric_lines(tags):
    assert _dates(_way(**tags), False) is None


def test_dates_and_traction():
    way = _way(start_date="1878-07-12", end_date="1954")
    assert _dates(way, False) == (0, 0)
    assert _dates(way, True) == (1900, 1954)
    way["tags"].update(electrified="contact_line", start_date="1898")
    assert _dates(way, True) == (1898, 1954)
    way["tags"]["license"] = "restricted"
    assert _dates(way, True) is None
    assert _dates(_way(start_date="1890", end_date="1899"), True) is None


def test_backward_tram_keeps_shared_node_and_crosses_cell_boundary():
    way = _way(**{"railway:preferred_direction": "backward"})
    way["geometry"] = [
        {"lat": 43.65, "lon": x} for x in (-79.402, -79.401, -79.4, -79.399)
    ]
    edges = list(_edges(way, Counter({(-79.4, 43.65): 2})))
    assert len(edges) == 2
    (a, b, c), (d, e, f) = edges
    assert a[0] > b[0] == d[0] > e[0]
    assert c == f == 7 | DIRECTED
    assert _cell(a, b)[0] != _cell(d, e)[0]
    assert _cell(a, b)[1][2] == 0
    assert _cell(d, e)[1][0] == SCALE // 10
