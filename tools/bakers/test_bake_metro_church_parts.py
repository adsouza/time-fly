"""Tests for the parts of churches (`bake_metro_church_parts.py`)."""

import pytest
import shapely

import bake_metro_church_parts as church

UNKNOWN = (None, None, 0.0)


def part(half, base, top, x=0.0):
    return (shapely.box(x - half, -half, x + half, half), base, top)


@pytest.mark.parametrize(
    ("row", "roof", "kind"),
    [
        # An unmapped roof: a thin part is a spire on its tower, a wide one a hall, a low one a
        # wall. Grace Cathedral's towers have flat tops.
        (part(2.0, 0.0, 40.0), UNKNOWN, church.TOWER),
        (part(5.0, 0.0, 53.0), UNKNOWN, church.WALL),
        (part(10.0, 0.0, 15.0), UNKNOWN, church.HALL),
        (part(10.0, 0.0, 4.0), UNKNOWN, church.WALL),
        (part(10.0, 8.0, 20.0), UNKNOWN, church.WALL),
        # A mapped one wins.
        (part(3.0, 0.0, 40.0), ("flat", None, 1.0), church.WALL),
        (part(10.0, 0.0, 15.0), ("dome", None, 1.0), church.DOME),
        (part(3.0, 30.0, 40.0), ("pyramidal", 10.0, 1.0), church.SPIRE),
        (part(3.0, 0.0, 40.0), ("pyramidal", 10.0, 1.0), church.TOWER),
        # One of the many boxes a round drum is cut into isn't a dome of its own.
        (part(2.0, 0.0, 15.0), ("dome", None, 0.2), church.WALL),
    ],
)
def test_a_part_takes_its_mapped_roof_or_its_shapes(row, roof, kind):
    assert church.kind_of(row, [], roof) == kind


def test_a_part_under_a_higher_one_is_walls():
    tower, spire = part(2.4, 0.0, 30.0), part(2.0, 0.0, 60.0)
    assert church.kind_of(tower, [spire], UNKNOWN) == church.WALL
    assert church.kind_of(spire, [tower], UNKNOWN) == church.TOWER
    # One beside it changes nothing.
    assert church.kind_of(tower, [part(3.0, 0.0, 60.0, 20.0)], UNKNOWN) == church.TOWER


def test_only_churches_are_named_churches():
    for name in ("Grace Cathedral", "Berliner Dom", "Marienkirche", "San Giorgio", "Храм Христа Спасителя"):
        assert church.NAMED.search(name), name
    for name in ("Temple Emanu-El", "Islamic Center", "Freedom Hall", "Kingdom Hall"):
        assert not church.NAMED.search(name), name


def test_other_uses_win_but_a_schools():
    held = [(1, 1, church.HALL), (2, 2, church.civic.HOSPITAL), (3, 3, church.civic.SCHOOL)]
    new = {(2, 2): church.WALL, (3, 3): church.WALL, (4, 4): church.TOWER}
    assert church.merge(held, new) == [
        (2, 2, church.civic.HOSPITAL),
        (3, 3, church.WALL),
        (4, 4, church.TOWER),
    ]
