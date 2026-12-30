"""Today's line over the railway bridges of the past."""

import itertools

import numpy as np
import rail_bridges
from rail_bridges import _older, _without, before, read, routes


def line(*points, start=0, end=0, kind=1):
    """Tracks through points in units of a hundred-thousandth of a degree, about 1.1 m."""
    return [[*a, *b, start, end, kind] for a, b in itertools.pairwise(points)]


# Today's line runs 40 km east along the equator, past a siding that leaves at a right angle.
TODAY = line(*((x, 0) for x in range(0, 36_001, 500))) + line(
    (19_000, 0), (19_000, 900)
)
BRIDGE = (18_000, 10, 200.0, 1880)


def lay(past, *bridges):
    past = np.array(past or line((0, 90_000), (500, 90_000), start=1850, end=9999))
    return before(np.array(TODAY), past, list(bridges)).tolist()


def years_by_place(rows):
    return {r[0]: (r[4], r[5]) for r in rows}


def test_a_bridge_without_a_track_gets_today_s_from_its_opening_year_on():
    rows = lay([], BRIDGE)
    assert {(r[4], r[5]) for r in rows} == {(1880, 9999)}
    # 10 km to either side, and nothing up the siding.
    assert all(r[1] == r[3] == 0 for r in rows)
    west, east = min(r[0] for r in rows), max(r[2] for r in rows)
    assert (
        10_000 <= (18_000 - west) * 1.112 < 11_200
        and 10_000 <= (east - 18_000) * 1.112 < 11_200
    )


def test_a_dated_track_over_the_bridge_leaves_it_alone():
    assert lay(line((0, 20), (36_000, 20), start=1870, end=9999), BRIDGE) == []
    # A line that crosses under it is another one.
    assert lay(line((18_100, -900), (18_100, 900), start=1870, end=9999), BRIDGE)


def test_only_the_missing_years_are_laid():
    rows = lay(line((0, 20), (36_000, 20), start=1930, end=9999), BRIDGE)
    assert {(r[4], r[5]) for r in rows} == {(1880, 1930)}


def test_the_line_ends_where_a_dated_one_takes_over():
    rows = lay(line((21_000, 20), (36_000, 20), start=1870, end=9999), BRIDGE)
    assert max(r[2] for r in rows) == 21_000 and min(r[0] for r in rows) < 10_000


def test_two_bridges_on_a_line_give_it_the_earlier_year():
    rows = lay([], BRIDGE, (20_000, 0, 100.0, 1900))
    years = years_by_place(rows)
    assert years[18_000] == years[20_000] == (1880, 9999)
    assert max(years) > 27_000 and years[max(years)] == (1900, 9999)


def test_a_bridge_far_from_today_s_tracks_gets_none():
    assert lay([], (18_300, 900, 80.0, 1880)) == []
    # Wikidata's point for a long one can be farther off.
    assert lay([], (18_300, 300, 1500.0, 1880))


def test_the_longest_gap_counts():
    assert _without((1880, 9999), []) == (1880, 9999)
    assert _without((1880, 9999), [(1870, 1900), (1950, 9999)]) == (1900, 1950)
    assert _without((1880, 9999), [(1882, 9999)]) is None
    assert _without((1880, 9999), [(1900, 1960)]) == (1960, 9999)


def test_no_high_speed_train_runs_before_there_were_any():
    assert _older(2, 1880) == _older(5, 1880) == _older(1, 1880) == 1
    assert _older(2, 1981) == 2 and _older(2 | 64, 1880) == 1 | 64
    assert _older(0, 1880) == 0


def test_the_table_of_bridges():
    bridges = read()
    assert all(1825 <= year < 2026 and length >= 0 for *_, length, year in bridges)
    names = rail_bridges.BRIDGES.read_text()
    for known in (
        "Q275,Forth Bridge",
        "Q257027,Müngsten Bridge",
        "Q3536163,Cap-Rouge trestle",
    ):
        assert f"\n{known}," in names


def test_the_game_s_own_tracks_are_where_their_bridges_are():
    tracks = routes()
    # The Landwasser Viaduct in the Alps.
    near = np.hypot(*(tracks[:, :2] - (967_500, 4_668_100)).T) < 3_000
    assert near.any() and (tracks[near, 4] == 1902).all()
