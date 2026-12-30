"""The lines and halls of the cities' subways (tools/bakers/bake_city_subways.py)."""

import sys
from dataclasses import replace
from pathlib import Path

import numpy as np
import pytest

shapely = pytest.importorskip("shapely")
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "bakers"))
import bake_city_subways as bake  # noqa: E402
from city_subways import CITIES, City, Line  # noqa: E402


CITY = City(
    division="Town",
    table="town_subway.json",
    box=(0, 0, 1, 1),
    origin=(0, 0),
    lines=[],
    signs=("zh", "en"),
    latin="en",
    named={"X": ("Y", "Why")},
)


def line(ends, **more):
    return Line("T0", "0", ["Q1"], tuple(ends.split()), **more)


def stops(**opened):
    def one(k, years):
        names = {"zh": f"{k}站", "en": f"{k} station"}
        return bake.Stop(names, np.zeros(2), years if isinstance(years, list) else [years], CITY)

    return {k: one(k, years) for k, years in opened.items()}


def beside(*pairs):
    return [{"s": a, "to": b, "line": "Q1"} for a, b in pairs]


def test_a_line_runs_from_one_end_to_the_other():
    all_stops = stops(A=2000, B=2000, C=9999, D=2000, E=2000, depot=2000)
    pairs = beside(("A", "B"), ("B", "C"), ("C", "D"), ("D", "E"), ("B", "depot"))
    # Trains go through a station that is not open yet, and through one they skip.
    assert bake.way(line("A E"), all_stops, pairs) == ["A", "B", "D", "E"]
    assert bake.way(line("A E"), all_stops, pairs, {"B"}) == ["A", "D", "E"]
    with pytest.raises(ValueError, match="T0"):
        bake.way(line("A F"), all_stops, pairs)


def test_a_line_goes_by_the_station_it_is_told_to():
    all_stops = stops(A=1, B=1, C=1, D=1, E=1)
    pairs = beside(("A", "B"), ("B", "D"), ("A", "C"), ("C", "E"), ("E", "D"))
    assert bake.way(line("A D"), all_stops, pairs) == ["A", "C", "E", "D"]
    assert bake.way(line("A D", via="B"), all_stops, pairs) == ["A", "B", "D"]


def test_a_line_can_be_given_its_order():
    all_stops = stops(A=1, B=1, C=9999, D=1)
    assert bake.way(line("A D", order="A B C D"), all_stops, []) == ["A", "B", "D"]
    with pytest.raises(ValueError, match="no E on T0"):
        bake.way(line("A D", order="A E D"), all_stops, [])


def test_a_ring_is_gone_round_once():
    pairs = beside(("A", "B"), ("B", "C"), ("C", "D"), ("D", "A"))
    path = bake.way(line("A A"), stops(A=1, B=1, C=1, D=1), pairs)
    assert path[0] == "A" and sorted(path) == ["A", "B", "C", "D"]


def test_a_shared_station_opens_with_its_own_part_of_the_line():
    all_stops = stops(A=2012, B=[1971, 2015], C=2012, D=2020)
    path = ["A", "B", "C", "D"]
    assert bake.years(path, {"B"}, all_stops) == [2012, 2015, 2012, 2020]
    assert bake.years(path, {"B"}, all_stops, {"D": 1999}) == [2012, 2015, 2012, 1999]
    # No later year is known: it opened with its neighbours.
    assert bake.years(path, {"B"}, stops(A=2012, B=1971, C=2012, D=2020))[1] == 2012


def test_a_wrong_label_gets_the_name_on_the_sign():
    assert stops(X=1)["X"].sign == "Y" and stops(X=1)["X"].name == "Why"
    assert stops(A=1)["A"].sign == stops(A=1)["A"].name == "A"
    assert stops(A=[])["A"].first == 9999


@pytest.mark.parametrize(
    ("label", "name"),
    [
        ("Gangnam station", "Gangnam"),
        ("Express Bus Terminal Station, Seoul", "Express Bus Terminal"),
        ("Seongnam Station (Gyeonggi)", "Seongnam"),
        ("Dunchon–Oryun station", "Dunchon-Oryun"),
        ("Stationers' Hall", "Stationers' Hall"),
    ],
)
def test_a_name_is_what_its_signs_have(label, name):
    assert bake.Stop({"zh": "강남역", "en": label}, np.zeros(2), [1], CITY).name == name


def test_a_station_keeps_both_its_old_names():
    city = replace(CITY, was={"B": (2016, "A", "가"), "C": (1998, "D")})
    station = {"name": "B", "sign": "나", "listed": False}
    assert bake._also(station, city) == {"zh": "나", "was": [2016, "A"], "was_zh": "가"}
    assert bake._also({**station, "name": "C"}, city) == {"zh": "나", "was": [1998, "D"]}


@pytest.mark.parametrize(("apart", "platforms"), [(12.0, 1), (7.0, 1), (4.0, 2), (0.3, 1)])
def test_a_platform_lies_between_tracks_that_leave_room(apart, platforms):
    first = shapely.LineString([(0, -400), (0, 400)])
    second = shapely.LineString([(apart, -400), (apart, 400)])
    for on in (0, 60):
        hall = bake.lay_hall(np.zeros(2), first, second, 120, -2, on)
        assert len(hall.platforms) == platforms and len(hall.tracks) == 2
        assert hall.length == pytest.approx(120, abs=1)
        assert hall.at(hall.length / 2, 0)[1] == pytest.approx(on, abs=1)


def test_stations_near_one_another_are_laid_out_together():
    at = [(0, 0), (600, 0), (1_200, 0), (5_000, 0)]
    found = bake.groups([{"stop": i, "lie": (np.array(p, float),)} for i, p in enumerate(at)])
    assert [[s["stop"] for s in g] for g in found] == [[0, 1, 2], [3]]


def test_a_city_can_have_a_platform_either_side_wherever_its_tracks_are_mapped():
    first = shapely.LineString([(0, -400), (0, 400)])
    for second in (None, shapely.LineString([(3.4, -400), (3.4, 400)])):
        hall = bake.lay_hall(np.zeros(2), first, second, 75, -2, sides_m=4)
        assert len(hall.platforms) == 2
        assert all(high - low == pytest.approx(4, abs=0.1) for low, high in hall.platforms)


def test_a_platform_without_a_stair_is_missed():
    first = shapely.LineString([(0, -400), (0, 400)])
    hall = bake.lay_hall(np.zeros(2), first, None, 75, -2, sides_m=4)
    low, high = hall.platforms[0]
    down = hall.at(hall.length / 2, 0) - hall.at(hall.length / 2 - 1, 0)
    flight = {"top": hall.at(20, (low + high) / 2), "d": down, "drop": 5}
    station = {"halls": [hall], "stairs": [1], "flights": [flight]}
    assert bake._lacks(station) == 1
    assert bake._lacks({**station, "stairs": []}) == 1000


@pytest.mark.parametrize("name", CITIES)
def test_every_citys_lines_have_ends_and_branches_of_lines(name):
    city = CITIES[name]
    routes = [ln.route for ln in city.lines]
    assert len(set(routes)) == len(routes)
    assert all(not ln.branch_of or ln.branch_of in routes for ln in city.lines)
    assert set(city.opened) <= set(routes) and set(city.skip) - {"*"} <= set(routes)


def test_no_stair_stands_in_another_stations():
    def station(east, *stairs):
        at = [39.9, 116.4 + east / (111_195 * np.cos(np.radians(39.9)))]
        return {"at": at, "stairs": [{"at": list(p), "dir": [0.0, 1.0]} for p in stairs]}

    # The second's stair lies across the first's, which has another one.
    rows = [station(0, (0, 0), (30, 0)), station(1, (1, 2))]
    assert bake.part_stairs(rows) == 1
    assert [s["at"] for s in rows[0]["stairs"]] == [[30, 0]] and len(rows[1]["stairs"]) == 1
    # Beside each other they stay, and so does the last way in.
    rows = [station(0, (0, 0)), station(4, (0, 0)), station(4, (0, 1))]
    assert bake.part_stairs(rows) == 0
