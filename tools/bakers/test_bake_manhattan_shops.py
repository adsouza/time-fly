"""Checks for the Manhattan shop bake: street names, fronts and the side of the street."""

import math
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bake_manhattan_shops as bake  # noqa: E402


def at(x, y):
    """The latitude and longitude `x` m east and `y` m north of the box's corner."""
    return bake.BOX[0] + y / bake.METRES_LAT, bake.BOX[1] + x / bake.METRES_LON


def test_each_table_spells_a_street_its_own_way():
    assert {bake._street_name(n) for n in ("West 95th Street", "W 95 ST", "W  95TH ST.")} == {"W 95 ST"}
    assert bake._street_name("Avenue of the Americas") == bake._street_name("SIXTH AVENUE")
    assert bake._address_street("2541-2547 BROADWAY") == "BROADWAY"
    assert bake._address_street("12 1/2 EAST 78 STREET") == "E 78 ST"


def test_fronts_that_touch_join():
    assert bake._join([(20, 30), (0, 10), (11, 18), (50, 52)]) == [(0, 30)]


def test_shops_stand_on_their_side_of_the_street():
    lat, lon = zip(at(0, 0), at(0, 100))
    line = [[lon[0], lat[0]], [lon[1], lat[1]]]
    street = {"physicalid": "1", "full_street_name": "3 AVE", "the_geom": {"coordinates": [line]}}

    def lot(bbl, x, y, address):
        lat, lon = at(x, y)
        return {"bbl": bbl, "address": address, "lotfront": "50", "latitude": lat, "longitude": lon}

    lots = [lot("1", 30, 40, "10 THIRD AVENUE"), lot("2", 30, 70, "1 LOST LANE")]
    west = lot("3", -15, 80, "")
    shop = {
        "borough_block_lot": "3",
        "property_street": "3rd Avenue",
        "latitude": west["latitude"],
        "longitude": west["longitude"],
    }
    found = sorted(bake._runs([shop], lots, [street]), key=lambda run: run[0][1])
    # The lot in the east has its 50 feet, from south to north. The shop in the west has 10 m.
    (a, b), (c, d) = found
    assert (a[1], b[1]) == pytest.approx((32.38, 47.62))
    assert (c[1], d[1]) == pytest.approx((85, 75))
    assert math.isclose(a[0], 0, abs_tol=1e-6)


def test_manhattan_ends_at_its_rivers():
    for place in ((40.7580, -73.9855), (40.8680, -73.9200), (40.7050, -74.0130)):
        assert bake.in_manhattan(*place)
    # Brooklyn, Long Island City, Hoboken and the Bronx.
    for place in ((40.6930, -73.9900), (40.7470, -73.9450), (40.7440, -74.0300), (40.8280, -73.9250)):
        assert not bake.in_manhattan(*place)
