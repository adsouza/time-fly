"""The avenues of old towns, and the streets each year opened."""

import json
from pathlib import Path

from shapely.geometry import LineString

from bake_street_openings import second_carriageways

DATA = Path(__file__).resolve().parents[2] / "data/roads/modern"


def test_of_two_carriageways_the_longer_is_the_old_street():
    street = [
        (1, LineString([(0, 0), (300, 0)])),
        (2, LineString([(10, 20), (290, 20)])),
        # A crossing street, the street's next stretch, and a parallel street a block away.
        (3, LineString([(150, -100), (150, 100)])),
        (4, LineString([(300, 0), (500, 5)])),
        (5, LineString([(0, 90), (280, 90)])),
    ]
    assert second_carriageways(street) == [2]


def test_each_opening_has_a_dated_and_sourced_avenue():
    towns = json.loads((DATA / "avenues.json").read_bytes())["towns"]
    years = {t[k] for t in towns for k in ("unnamed_wide", "second_carriageway")}
    for town in towns:
        for avenue in town["avenues"]:
            assert avenue["source"] and avenue["names"], avenue
            years.add(avenue["year"])
    openings = json.loads((DATA / "openings.json").read_bytes())
    streets, pieces = openings["streets"], openings["pieces"]
    assert {int(y) for y in streets} | {int(y) for y in pieces} == years
    ids = [i for of in streets.values() for i in of]
    keys = [tuple(k) for of in pieces.values() for k in of]
    assert len(ids) == len(set(ids)) and len(keys) == len(set(keys))
