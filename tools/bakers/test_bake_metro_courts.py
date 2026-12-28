"""Fitting mapped pitches with courts (`bake_metro_courts.py`)."""

import math

import shapely
from shapely import affinity

import bake_metro_courts as courts

NEW_YORK = (40.73, -73.99)
METRES = courts.grounds.METRES


def pitch(x, y, length, width, turn=0.0):
    """A pitch in New York, `x` and `y` metres from a corner of it, `turn`ed (degrees)."""
    r = affinity.rotate(shapely.box(-length / 2, -width / 2, length / 2, width / 2), turn, origin=(0, 0))
    lat, lon = NEW_YORK
    sx = METRES * math.cos(math.radians(lat))
    return affinity.translate(affinity.scale(affinity.translate(r, x, y), 1 / sx, 1 / METRES, origin=(0, 0)), lon, lat)


def laid(shapes, tags, walls=()):
    """The table's rows for one place: `(half u, half v, bearing in degrees, layout, look, nu, nv, fenced)`."""
    rows, _ = courts.place_rows(shapes, tags, list(walls))
    out = []
    for r in rows:
        _, _, u, v, turn, kind, count = courts.ROW.unpack(r)
        out.append((u / 100, v / 100, turn / 65536 * 360, kind & 15, kind >> 4, count & 7, count >> 4, bool(count & 8)))
    return out


def test_a_pitch_is_one_court_or_a_grid_of_them():
    assert courts.grid(courts.TENNIS, 23.8, 11.0, 0) == (courts.TENNIS, 1, 1, True)
    assert courts.grid(courts.TENNIS, 36.0, 54.0, 0) == (courts.TENNIS, 1, 3, True)
    assert courts.grid(courts.BASKETBALL, 15.0, 26.0, 0) == (courts.BASKETBALL, 1, 1, False)
    assert courts.grid(courts.BASKETBALL, 12.0, 13.0, 0)[0] == courts.HALF_COURT
    assert courts.grid(courts.TENNIS, 5.0, 5.0, 0) is None


def test_courts_mapped_one_by_one_become_one_block():
    row = [pitch(k * 16.0, 0, 11, 23.8) for k in range(4)]
    tags = [{"sport": "tennis", "surface": "clay"}] * 3 + [{"sport": "tennis", "surface": "clay", "barrier": "fence"}]
    (block,) = laid(row, tags)
    u, v, _, layout, look, nu, nv, fenced = block
    assert (layout, look, nu, nv, fenced) == (courts.TENNIS, courts.GREEN_CLAY, 1, 4, True)
    assert abs(u - 17.5) < 0.1 and abs(v - 32.0) < 0.2


def test_an_outline_round_mapped_courts_is_not_a_court_itself():
    row = [pitch(k * 16.0, 0, 11, 23.8) for k in range(2)] + [pitch(8, 0, 34, 36)]
    (block,) = laid(row, [{"sport": "tennis"}] * 3)
    assert block[5:7] == (1, 2)


def test_a_handball_wall_stands_where_it_is_mapped():
    south = pitch(0, -5.4, 7, 0.4)
    ((*_, turn, layout, _, _, _, _),) = laid([pitch(0, 0, 6.1, 10.4)], [{"sport": "american_handball"}], [south])
    # The bearing runs north from the wall.
    assert layout == courts.HANDBALL and abs(turn - 90) < 1
    ((*_, turn, _, _, _, _, _),) = laid([pitch(0, 0, 6.1, 10.4)], [{"sport": "american_handball"}])
    assert abs(turn - 270) < 1


def test_indoor_and_rooftop_courts_are_left_out():
    for tags in ({"indoor": "yes"}, {"location": "roof"}, {"building": "yes"}, {"level": "3"}):
        assert courts.sport_of({"sport": "basketball", **tags}, *NEW_YORK) is None
    assert courts.sport_of({"sport": "handball"}, *NEW_YORK) == courts.HANDBALL
    assert courts.sport_of({"sport": "handball"}, 52.5, 13.4) == courts.TEAM_HANDBALL
