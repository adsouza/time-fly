"""Eligibility and service codes shared with the runtime dispatcher."""

import pytest

from bake_railways import RAISED, _raised, _traffic, elevated_ways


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
        ("京沪高速铁路", {}, 2),
        ("", {"highspeed": "yes", "electrified": "yes"}, 2),
        ("", {"railway:traffic_mode": "freight"}, 3),
        ("", {"electrified": "contact_line"}, 4),
        ("東海道新幹線", {"highspeed": "yes"}, 5),
    ],
)
def test_traffic_classes(name, tags, code):
    assert _traffic("rail", name, tags) == code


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
