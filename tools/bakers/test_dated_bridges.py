"""The table of bridges with a known opening year."""

import csv
import json
from pathlib import Path

import numpy as np

from bake_dated_bridges import FIRST_ID, MOST_LIFT, TODAY, Net, _every_15m, _spans, _without

DATA = Path(__file__).resolve().parents[2] / "data/roads"


def row(way, points, crossing=0, foot=0):
    """A road by its points in metres round 0° N, 0° E, a metre being about 90 map units there."""
    return way, 8.0, 0, crossing, foot, [(x * 90, y * 90) for x, y in points], 0.0


# A road over a river: its deck in two pieces, with 300 m of road before it and two roads after it,
# one straight on. A footbridge runs beside it, and another road passes under it.
ROADS = [
    row(1, [(-450, 0), (-150, 0)]),
    row(2, [(-150, 0), (0, 0)], crossing=1),
    row(3, [(150, 2), (0, 0)], crossing=1),
    row(4, [(150, 2), (400, 5)]),
    row(5, [(150, 2), (160, 300)]),
    row(6, [(-150, 12), (150, 12)], crossing=1, foot=1),
    row(7, [(0, -200), (0, 200)]),
]


def test_a_deck_is_followed_from_bank_to_bank_with_its_approaches():
    net = Net(ROADS)
    bridge = {"lat": 0.0, "lon": -0.0001, "foot": False, "length": 300.0}
    assert net.decks_at(bridge) == [1]
    points, used, approaches = net.deck(1, 400, {})
    assert used == {1, 2}
    assert {points[0], points[-1]} == {(-150 * 90, 0), (150 * 90, 180)}
    ends = sorted(a[-1][0] / 90 for a in approaches)
    assert len(approaches) == 2 and abs(ends[0] + 270) < 2 and abs(ends[1] - 270) < 2
    assert net.decks_at(bridge | {"foot": True}) == [5]


def test_a_bridge_far_from_its_place_has_no_deck():
    far = {"lat": 0.0, "lon": 0.0045, "foot": False, "length": 300.0}
    assert Net(ROADS).decks_at(far) == []
    assert Net(ROADS).decks_at(far | {"length": 2_000.0}) != []


def test_a_very_long_bridge_is_not_taken_for_a_slip_road_by_its_place():
    roads = [row(1, [(-90, 0), (90, 0)], crossing=1), row(2, [(-3000, 30), (3000, 30)], crossing=1)]
    place = {"lat": 0.0, "lon": 0.0, "foot": False}
    assert Net(roads).decks_at(place | {"length": 200.0})[0] == 0
    assert Net(roads).decks_at(place | {"length": 20_000.0})[0] == 1


def test_the_years_leave_out_what_stands_there_already():
    first = {"start": 1900, "end": 1931}
    second = {"start": 1933, "end": None}
    assert _spans([second, first], set()) == [(1900, 2027)]
    assert _spans([{"start": 1900, "end": None}], {1929}) == [(1900, 1929), (1930, 2027)]
    assert _without([(1900, 2027)], [(1930, 1950), (1950, 1960)]) == [(1900, 1930), (1960, 2027)]
    assert _without([(1900, 1950)], [(1880, 2027)]) == []


def test_places_along_a_deck_are_close():
    import shapely

    points = [(0, 0), (900 * 90, 0)]
    flat = lambda p: np.asarray(p, float) / 90  # noqa: E731
    spots = _every_15m(points, shapely.LineString(flat(points)), flat)
    assert np.linalg.norm(np.diff(spots, axis=0), axis=1).max() < 16


def test_each_row_can_be_drawn():
    table = json.loads((DATA / "bridges.json").read_bytes())
    named = {r["wikidata"] for r in csv.DictReader((DATA / "bridges.csv").open())}
    today = {r["wikidata"] for r in csv.DictReader((DATA / "bridges.csv").open()) if r["years"] == "today"}
    # Of an unknown year, so at the Present only: Khabarovsk's bridge and Kitakyushu's Wakato Bridge.
    assert {"Q996167", "Q7960851"} <= today
    seen = set()
    for way, start, end, width, _, crossing, _, _, points, *rise in table["rows"]:
        assert start < end <= 2027 and width > 0 and crossing in (0, 1)
        assert len(points) >= 2 and all(p != [0, 0] for p in points[1:])
        assert all(0 < r <= MOST_LIFT and crossing == 1 for r in rise)
        seen.add(f"Q{way - FIRST_ID}")
        assert (start == TODAY) == (f"Q{way - FIRST_ID}" in today)
    assert seen == named
    assert all(step > 0 for step in table["pieces"][1:])
