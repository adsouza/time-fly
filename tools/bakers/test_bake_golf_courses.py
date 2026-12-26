"""Golf shapes to strokes, holes laid in a bare outline, opening years and packing."""

import struct

import numpy as np
import pytest
import shapely
import shapely.affinity
import zstandard

import bake_golf_courses as golf


def test_a_compact_shape_is_one_stroke_of_its_area():
    green = shapely.affinity.rotate(
        shapely.affinity.scale(shapely.Point(40, 9).buffer(1), 16, 11), 30
    )
    a, b, p, q = golf._capsule(green)
    assert p == q
    assert np.hypot(*((a + b) / 2 - [40, 9])) < 0.5
    drawn = golf._outline([(a, b, p, q)])
    assert drawn.area == pytest.approx(green.area, rel=0.06)
    assert golf._overlap(green, [(a, b, p, q)]) > 0.85


def test_a_sliver_is_no_stroke():
    assert golf._capsule(shapely.Polygon([(0, 0), (9, 0), (5, 0.1)])) is None


@pytest.mark.parametrize("bend", [0, 40, 110])
def test_a_fairway_follows_its_dogleg(bend):
    line = shapely.LineString([(0, 0), (170, 0), (330, bend)])
    fairway = line.buffer(17)
    strokes = golf._strokes_of(fairway)
    assert golf._overlap(fairway, strokes) > 0.75
    assert len(strokes) <= 8


def test_a_straight_fairway_needs_one_stroke():
    assert len(golf._strokes_of(shapely.box(0, 0, 300, 30))) == 1


def test_a_bare_outline_gets_holes_inside_it():
    course = shapely.box(0, 0, 700, 800)
    laid = golf._lay_out(course, 7)
    kinds = [s[0] for s in laid]
    assert 12 <= kinds.count(golf.GREEN) <= 18
    assert kinds.count(golf.GREEN) == kinds.count(golf.TEE)
    drawn = golf._outline([s[1:] for s in laid])
    assert drawn.difference(course).area < 1
    # The same course is laid out the same way every time.
    again = golf._lay_out(course, 7)
    assert all(
        np.allclose(np.hstack(s[1:]), np.hstack(t[1:])) for s, t in zip(laid, again)
    )
    assert golf._lay_out(shapely.box(0, 0, 90, 90), 7) == []


def test_names_match_on_their_own_words():
    assert golf._likeness("Royal Birkdale Golf Club", "Birkdale") == 1
    assert golf._likeness("The Golf Club", "Royal Golf Links") == 0
    assert golf._likeness("Pebble Beach Golf Links", "Spyglass Hill") == 0


def _course(name, x, **tags):
    return (name, shapely.box(x, 0, x + 0.01, 0.01), name, tags, tags.pop("item", None))


def test_a_club_dates_the_one_course_it_names():
    courses = [
        _course("Eden Course", 0, item="Q1"),
        _course("Old Course", 0.02, item="Q1"),
        _course("Hill Golf Club", 1, start_date="1921-05"),
        _course("Lake Golf Club", 2),
        _course("Moor Golf Club", 3),
    ]
    items = {
        "Q1": ("The Old Course", None, 1552, None),
        "Q2": ("Lake Country Club", (2.005, 0.005), 1964, 2010),
        "Q3": ("Castle", (3.005, 0.005), 1450, None),
    }
    years = golf.course_years(courses, items, [])
    assert years == {1: (1552, 0), 2: (1921, 0), 3: (1964, 2010)}
    reviewed = [{"name": "old course", "lat": 0.005, "lon": 0.025, "start": None}]
    assert golf.course_years(courses, items, reviewed)[1] == (0, 0)
    with pytest.raises(SystemExit):
        golf.course_years(
            courses, items, [{"name": "None", "lat": 0, "lon": 0, "start": 1}]
        )


def test_a_frame_holds_its_courses_and_bounds_them():
    outline = shapely.box(-2.82, 56.35, -2.81, 56.36)
    fairway = shapely.box(-2.818, 56.354, -2.813, 56.3543)
    job = (
        shapely.to_wkb(outline),
        shapely.to_wkb(np.array([fairway])),
        np.array([golf.FAIRWAY], np.uint8),
        1895,
        0,
        0,
        1,
        True,
    )
    row = golf._bake_course(job)
    (west, south, east, north, start, end), raw = golf._frame([row])
    assert (start, end) == (1895, golf.END_OPEN)
    # To a few metres: a stroke's round ends stop short of the shape's corners.
    want = [-2.818e7, 56.354e7, -2.813e7, 56.3543e7]
    assert [west, south, east, north] == pytest.approx(want, abs=500)
    assert struct.unpack_from("<4i2d", raw) == (west, south, east, north, start, end)
    body = zstandard.ZstdDecompressor().decompress(raw[32:])
    courses, strokes = struct.unpack_from("<II", body, 3)
    assert (body[:3], courses, strokes) == (b"GC1", 1, 1)
    assert len(body) == 11 + golf.COURSE.size + 11
    lat, lon, first, last, cohort, flags, count = golf.COURSE.unpack_from(body, 11)
    assert (lat, lon) == (563550000, -28150000)
    assert (first, last, cohort, flags, count) == (1895, 0, 0, 0, 1)


def test_neighbouring_courses_share_a_frame():
    at = lambda x: (b"", None, np.array([x, 0, x + 0.01, 0.01]), 0, 0)
    items = [at(x) for x in (0, 50, 0.1, 50.1, 0.2, 50.2)]
    groups = golf._spread(items, 3)
    assert sorted(len(g) for g in groups) == [3, 3]
    for g in groups:
        assert np.ptp([c[2][0] for c in g]) < 1
