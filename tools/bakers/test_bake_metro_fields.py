"""Fitting mapped pitches as soccer fields and cricket grounds (`bake_metro_fields.py`)."""

import math

import shapely
from shapely import affinity

import bake_metro_fields as fields

LONDON = (51.5, -0.1)


def placed(shape, turn=0.0):
    """`shape` (m about a spot in London), turned by `turn` degrees, in lon/lat."""
    lat, lon = LONDON
    return fields.degrees(affinity.rotate(shape, turn, origin=(0, 0)), lon, lat)


def pitch(length, width, turn=0.0, x=0.0, y=0.0):
    return placed(shapely.box(x - length / 2, y - width / 2, x + length / 2, y + width / 2), turn)


def rows(pitches, table=()):
    """The table after the bake: `(half long, half short, bearing in degrees, kind)` a row."""
    _, out = fields.laid(pitches, list(table))
    return [(r[2] / 100, r[3] / 100, r[4] / 65536 * 180, r[5]) for r in out]


SOCCER, CRICKET = {"sport": "soccer"}, {"sport": "cricket"}


def test_a_soccer_field_fills_its_outline_along_its_long_side():
    ((long, short, turn, kind),) = rows([(pitch(64, 100, 20), SOCCER)])
    assert kind == fields.SOCCER
    assert abs(long - 50) < 0.1 and abs(short - 32) < 0.1 and abs(turn - 110) < 0.1


def test_a_cricket_ground_keeps_the_whole_of_its_oval():
    oval = placed(affinity.scale(shapely.Point(0, 0).buffer(1), 70, 60), 30)
    ((long, short, turn, kind),) = rows([(oval, CRICKET)])
    assert kind == fields.CRICKET
    assert abs(long - 70) < 0.5 and abs(short - 60) < 0.5 and abs(turn - 30) < 3


def test_a_cricket_pitch_mapped_alone_is_a_strip():
    ((long, short, turn, _),) = rows([(pitch(20, 3, 80), CRICKET)])
    assert (long, short) == (12.0, 2.5) and abs(turn - 80) < 0.1


def test_the_first_of_its_sports_marks_a_pitch_but_a_court_stays_one():
    assert rows([(pitch(90, 60), {"sport": "rugby; cricket;soccer"})])[0][3] == fields.CRICKET
    assert rows([(pitch(28, 15), {"sport": "soccer;basketball"})]) == []
    assert rows([(pitch(90, 60), {"sport": "soccer;basketball", "surface": "grass"})])[0][3] == fields.SOCCER
    assert rows([(pitch(90, 60), {"sport": "multi"})]) == rows([(pitch(90, 60), {"sport": "soccer", "indoor": "yes"})]) == []


def test_an_outline_round_several_fields_is_not_one():
    two = [(pitch(60, 40, x=x), SOCCER) for x in (-32, 32)]
    assert len(rows([*two, (pitch(130, 50), SOCCER)])) == 2
    # Small fields across a full one give way to it.
    assert [r[0] for r in rows([(pitch(100, 64), SOCCER), (pitch(20, 40, x=-20), SOCCER)])] == [50.0]


def test_a_field_takes_the_place_of_its_plain_pitch_unless_the_ground_is_larger():
    plain = fields.field(pitch(100, 64), fields.SOCCER).row[:5] + (fields.PITCH,)
    assert [r[3] for r in rows([(pitch(100, 64), SOCCER)], [plain])] == [fields.SOCCER]
    assert [r[3] for r in rows([(pitch(200, 150), SOCCER)], [plain])] == [fields.PITCH, fields.SOCCER]
    assert rows([(pitch(200, 150), SOCCER)])[0][:2] == (60.0, 45.0)


def test_a_second_run_changes_nothing():
    pitches = [(pitch(100, 64), SOCCER), (pitch(90, 80, x=200), CRICKET)]
    _, once = fields.laid(pitches, [])
    assert fields.laid(pitches, once)[1] == once


def test_ball_fields_and_wickets_are_kept_clear():
    ball = fields.field(pitch(100, 90), fields.SOCCER).row[:5] + (7,)
    assert [r[3] for r in rows([(pitch(80, 50), SOCCER)], [ball])] == [7]
    assert len(rows([(pitch(80, 50, x=85), SOCCER)], [ball])) == 2
    ground = placed(shapely.Point(0, 0).buffer(70))
    assert [r[3] for r in rows([(ground, CRICKET), (pitch(60, 40), SOCCER)])] == [fields.CRICKET]
    assert len(rows([(ground, CRICKET), (pitch(50, 30, y=40), SOCCER)])) == 2


def test_bearings_stay_within_a_half_turn():
    for turn in range(0, 180, 15):
        ((_, _, got, _),) = rows([(pitch(100, 60, turn), SOCCER)])
        assert math.isclose((got - turn + 90) % 180, 90, abs_tol=0.1)
