"""Which mapped pools are public, and how they are laid (`bake_metro_pools.py`)."""

import math

import shapely
from shapely import affinity

import bake_metro_pools as pools

LAT, LON = 52.5, 13.4
METRES = pools.grounds.METRES


def mapped(shape):
    """A shape in metres round a corner of Berlin, in degrees."""
    sx = METRES * math.cos(math.radians(LAT))
    return affinity.translate(affinity.scale(shape, 1 / sx, 1 / METRES, origin=(0, 0)), LON, LAT)


def laid(shapes, tags, chosen):
    """The rows of one place: `(length and width of the water, bearing in degrees, layout)`."""
    out = []
    for r in pools.place_rows([mapped(s) for s in shapes], tags, chosen):
        _, _, u, v, turn, kind, count = pools.courts.ROW.unpack(r)
        assert count == 0x11
        out.append((u / 50 - 2 * pools.DECK_M, v / 50 - 2 * pools.DECK_M, turn / 65536 * 360, kind & 15))
    return out


def test_only_the_publics_own_pools_are_kept():
    assert pools.open_air({"location": "outdoor", "covered": "no"})
    for tags in ({"access": "private"}, {"indoor": "yes"}, {"location": "roof"}, {"level": "5"}, {"disused": "yes"}):
        assert not pools.open_air(tags)
    # A hotel's guests are customers too.
    assert pools.public({"access": "customers"}, 200.0, False, False)
    assert not pools.public({"access": "customers"}, 200.0, False, True)
    assert pools.public({"access": "yes"}, 200.0, False, True)
    # A park's pool needs no tag; one that nothing tells of has to be large.
    assert pools.public({}, 200.0, True, False)
    assert not pools.public({}, 400.0, False, False)
    assert pools.public({"sport": "swimming"}, 400.0, False, False)
    assert pools.public({}, 600.0, False, False) and not pools.public({}, 600.0, False, True)


def test_the_land_says_whose_a_pool_is():
    assert pools.land_of({"leisure": "park"}) is True
    assert pools.land_of({"landuse": "residential", "tourism": "hotel"}) is False
    assert pools.land_of({"leisure": "water_park", "tourism": "resort"}) is True
    assert pools.land_of({"amenity": "university"}) is None


def test_a_pool_keeps_its_size_and_bearing():
    shape = affinity.rotate(shapely.box(-25, -10.5, 25, 10.5), 30, origin=(0, 0))
    [(long, wide, turn, kind)] = laid([shape], [{}], [True])
    assert abs(long - 50) < 0.05 and abs(wide - 21) < 0.05 and abs(turn - 30) < 0.1
    assert kind == pools.POOL


def test_a_paddling_pool_comes_with_its_pool():
    big, small, far = shapely.box(0, 0, 25, 12), shapely.box(35, 0, 45, 8), shapely.box(200, 0, 210, 8)
    rows = laid([big, small, far], [{}, {}, {}], [True, False, False])
    assert sorted(r[3] for r in rows) == [pools.POOL, pools.PADDLING]


def test_no_deck_lies_in_another_pool():
    big, close = shapely.box(0, 0, 50, 20), shapely.box(0, 21.5, 20, 31)
    assert len(laid([big, close], [{}, {}], [True, True])) == 1
    clear = affinity.translate(close, 0, 2)
    assert len(laid([big, clear], [{}, {}], [True, True])) == 2


def test_a_ring_is_no_rectangle():
    ring = shapely.Point(0, 0).buffer(20).difference(shapely.Point(0, 0).buffer(15))
    assert laid([ring], [{}], [True]) == []
