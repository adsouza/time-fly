"""The recorded-city table bake (city fabric, step 1)."""

import json
from pathlib import Path

import pytest

from timefly_bake import cities
from timefly_bake.cities import CitiesError

ROOT = Path(__file__).resolve().parents[3]
COMMITTED = ROOT / "data" / "culture" / "cities" / "cities.json"
POINTS = COMMITTED.parent / "points.json"
RAW = ROOT / "data" / "raw" / "cities"
HEAD = "City,OtherName,Country,Latitude,Longitude,Certainty"


def table(years, *rows):
    return "\n".join([f"{HEAD},{','.join(years)}", *rows]) + "\n"


def test_years_are_astronomical():
    assert cities.year_of("BC_1") == 0
    assert cities.year_of("BC_2250") == -2249
    assert cities.year_of("AD_1750") == 1750
    with pytest.raises(CitiesError):
        cities.year_of("CE_5")


def test_a_row_reads_its_figures_in_year_order_and_skips_blank_years():
    out = cities.read_table(
        table(
            ["BC_100", "AD_1", "AD_1750"],
            'Somewhere,"Elsewhere, Thither",Land,10,20,2,,5000,0',
        ),
        "chandlerV2.csv",
    )
    assert out == [
        {
            "name": "Somewhere",
            "other": ["Elsewhere", "Thither"],
            "country": "Land",
            "lat": 10.0,
            "lon": 20.0,
            "certainty": 2,
            "pop": [[1, 5000], [1750, 0]],
            "source": ["chandler1987"],
        }
    ]


def test_a_row_with_no_figure_is_left_out():
    assert cities.read_table(table(["AD_1"], "Nowhere,,Land,10,20,1,"), "x.csv") == []


@pytest.mark.parametrize(
    "row, why",
    [
        ("A,,L,91,20,1,5", "coordinates out of range"),
        ("A,,L,x,20,1,5", "coordinates"),
        ("A,,L,10,20,1,-5", "population"),
        ("A,,L,10,20,1,many", "population"),
        (",,L,10,20,1,5", "no name"),
    ],
)
def test_bad_rows_are_refused_by_row(row, why):
    with pytest.raises(CitiesError, match=why):
        cities.read_table(table(["AD_1"], row), "x.csv")


def test_a_wrong_header_is_refused():
    with pytest.raises(CitiesError, match="header"):
        cities.read_table("Name,Lat,Lon\n", "x.csv")


def city(name, lat, lon, pop, other=(), source="chandler1987", country=""):
    return {
        "name": name,
        "other": list(other),
        "country": country,
        "lat": lat,
        "lon": lon,
        "certainty": 1,
        "pop": [list(p) for p in pop],
        "source": [source],
    }


def test_the_earlier_table_wins_a_shared_year_and_the_later_fills_the_rest():
    chandler = [city("Alexandria", 31.2, 29.9, [(-299, 300_000), (900, 175_000)])]
    modelski = [
        city(
            "Alexandria",
            31.2,
            29.9,
            [(-299, 1), (-199, 250_000)],
            source="modelski2003",
        )
    ]
    [out] = cities.merge([chandler, modelski])
    assert out["pop"] == [[-299, 300_000], [-199, 250_000], [900, 175_000]]
    assert out["source"] == ["chandler1987", "modelski2003"]


def test_rows_join_by_name_nearby_or_by_point_whatever_the_name():
    base = [
        city("Al-Hasa", 25.38, 49.59, [(1000, 1)]),
        city("Peking", 39.9, 116.4, [(1500, 1)]),
    ]
    later = [
        city("Al Ahsa", 25.38, 49.59, [(900, 1)]),
        city("Beijing", 39.95, 116.4, [(1400, 1)], other=["Peking"]),
        city("Fua", 31.2, 30.55, [(900, 1)]),
    ]
    out = cities.merge([base, later])
    assert [c["name"] for c in out] == ["Al-Hasa", "Fua", "Peking"]
    assert next(c for c in out if c["name"] == "Peking")["other"] == ["Beijing"]


def test_two_rows_of_one_table_stay_two_cities():
    one = [
        city("London", 51.5, -0.12, [(1750, 676_000)]),
        city("London", 51.5, -0.12, [(1, 1)]),
    ]
    assert len(cities.merge([one])) == 2


def test_same_name_far_apart_stays_apart():
    out = cities.merge(
        [
            [city("Memphis", 29.85, 31.25, [(-2000, 1)])],
            [city("Memphis", 35.1, -90.0, [(1900, 1)])],
        ]
    )
    assert len(out) == 2


def test_ancient_town_revisions_preserve_later_observations_and_move_the_early_one():
    history = json.loads(
        POINTS.with_name("ancient_towns.json").read_text(encoding="utf-8")
    )
    rows = [
        city(
            "Dienne",
            15.03337,
            -16.35012,
            [(800, 10000), (1500, 20000)],
            country="Senegal",
        ),
        city("Monte Alban", 17.04399, -96.76747, [(800, 30000)], country="Mexico"),
    ]
    cities._dated_towns(rows, history)
    places = {c["name"]: c for c in rows}
    assert places["Djenné"]["pop"] == [[1500, 20000]]
    assert places["Djenné-Djeno"]["pop"] == [[800, 10000]]
    for name in ("Djenné", "Djenné-Djeno"):
        assert places[name]["country"] == "Mali"
    assert places["Djenné-Djeno"]["lat"] < places["Djenné"]["lat"]
    assert [-299, 5000] in places["Monte Alban"]["pop"]
    assert places["Monte Alban"]["pop"][-1] == [800, 30000]


def test_the_committed_table_holds_the_big_cities_of_1750():
    data = json.loads(COMMITTED.read_text(encoding="utf-8"))
    assert data["version"] == cities.CITIES_VERSION
    rows = data["cities"]
    assert len(rows) > 1_500
    london = next(c for c in rows if c["name"] == "London" and c["lon"] > -10)
    assert [1750, 676_000] in london["pop"]
    beijing = next(c for c in rows if c["name"] == "Beijing")
    assert [1750, 900_000] in beijing["pop"]
    for c in rows:
        years = [y for y, _ in c["pop"]]
        assert years == sorted(set(years)), c["name"]


@pytest.mark.skipif(not RAW.is_dir(), reason="raw city tables not fetched")
def test_a_fresh_bake_reproduces_the_committed_table(tmp_path):
    out = tmp_path / "cities.json"
    cities.bake_cities(RAW, out, POINTS)
    assert out.read_bytes() == COMMITTED.read_bytes()


def move(name, country, frm, to, **extra):
    return {
        "name": name,
        "country": country,
        "from": list(frm),
        "to": list(to),
        "why": "t",
        **extra,
    }


def test_a_point_move_moves_the_matching_rows_of_every_table():
    chandler = [city("Richmond", 37.53, 77.47, [(1900, 85_000)], country="USA")]
    modelski = [
        city(
            "Richmond", 37.53, 77.47, [(2000, 1)], country="USA", source="modelski2003"
        )
    ]
    other = [city("Richmond", 37.53, 77.47, [(1900, 1)], country="Australia")]
    cities.move_points(
        [chandler, modelski, other],
        [move("Richmond", "USA", (37.53, 77.47), (37.54, -77.44))],
    )
    assert (chandler[0]["lat"], chandler[0]["lon"]) == (37.54, -77.44)
    assert (modelski[0]["lat"], modelski[0]["lon"]) == (37.54, -77.44)
    assert other[0]["lon"] == 77.47


def test_a_point_move_to_a_namesake_takes_its_country_and_other_names():
    table = [city("Lawrence", 38.97, -95.24, [(1900, 1)], country="USA", other=["Kansas"])]
    namesake = {"country_to": "United States", "other_to": []}
    moved = move("Lawrence", "USA", (38.97, -95.24), (42.71, -71.16), **namesake)
    cities.move_points([table], [moved])
    assert (table[0]["lat"], table[0]["lon"]) == (42.71, -71.16)
    assert (table[0]["country"], table[0]["other"]) == ("United States", [])


def test_a_point_move_that_matches_nothing_is_refused():
    with pytest.raises(CitiesError, match="matches no row"):
        cities.move_points(
            [[city("Lima", -12.05, -77.04, [(1900, 1)])]],
            [move("Lima", "Peru", (0, 0), (1, 1))],
        )


def test_a_point_move_into_another_row_joins_them():
    table = [
        city(
            "Sverdlovs'k",
            48.08,
            39.65,
            [(1950, 610_000)],
            other=["Sverdlovsk"],
            country="X",
        ),
        city("Yekaterinburg", 56.83, 60.6, [(1900, 54_000)]),
    ]
    cities.move_points(
        [table],
        [move("Sverdlovs'k", "X", (48.08, 39.65), (56.83, 60.6), into="Yekaterinburg")],
    )
    [out] = table
    assert out["name"] == "Yekaterinburg"
    assert out["pop"] == [[1900, 54_000], [1950, 610_000]]
    assert out["other"] == ["Sverdlovs'k"]


def test_the_committed_moves_all_give_a_reason_and_put_cordoba_on_its_river():
    moves = cities.read_points(POINTS.read_text(encoding="utf-8"))
    assert len(moves) == 33
    rows = json.loads(COMMITTED.read_text(encoding="utf-8"))["cities"]
    cordoba = next(
        c for c in rows if c["name"] == "Cordoba" and c["country"] == "Spain"
    )
    assert cities.distance_km((cordoba["lat"], cordoba["lon"]), (37.879, -4.779)) < 1.0


def test_beiruts_misspelled_observation_belongs_to_the_same_city():
    moves = cities.read_points(POINTS.read_text(encoding="utf-8"))
    assert any(m["name"] == "Beruit" and m.get("into") == "Beirut" for m in moves)
    rows = json.loads(COMMITTED.read_text(encoding="utf-8"))["cities"]
    assert not any(c["name"] == "Beruit" for c in rows)
    [modern] = [c for c in rows if c["name"] == "Beirut"]
    observed = dict(modern["pop"])
    assert [observed[year] for year in (1900, 1950, 1975)] == [118000, 203000, 800000]


def test_historical_municipal_series_leave_satellite_anchors_to_the_modern_city():
    rows = [{"pop": [[1930, 10000]], "years": [1852, 1950]},
            {"pop": [[1975, 20000]], "years": [1950, None]},
            {"pop": [[1200, 7000]]}]
    assert [cities.modern_footprint_anchor(row) for row in rows] == [False, True, False]


def test_a_slipped_digit_is_refused_and_a_sack_must_be_explained():
    town = {"name": "A", "country": "L", "pop": [[1100, 90000], [1150, 125], [1200, 150000]]}
    assert cities.swings([town]) == [("A", "L", 1150)]
    with pytest.raises(CitiesError, match="unexplained"):
        cities.check_swings([town], [])
    why = {"city": "A", "country": "L", "year": 1150, "why": "sacked"}
    cities.check_swings([town], [why])
    with pytest.raises(CitiesError, match="unexplained"):
        cities.check_swings([town], [{**why, "why": ""}])
    with pytest.raises(CitiesError, match="absent"):
        cities.check_swings([], [why])
    # An abandoned town's zero and a steady climb are no swings.
    for pop in ([[1, 5000], [2, 0], [3, 5000]], [[1, 100], [2, 1000], [3, 10000]]):
        assert cities.swings([{**town, "pop": pop}]) == []


def test_the_committed_swings_are_all_explained():
    committed = json.loads(COMMITTED.read_text("utf-8"))["cities"]
    corrections = json.loads(
        (COMMITTED.parent / "corrections.json").read_text("utf-8")
    )
    cities.check_swings(committed, corrections["swings"])


def test_a_revision_names_one_row_by_its_point_and_can_drop_it():
    rows = [
        {"name": "B", "country": "L", "lat": 1.0, "lon": 2.0, "pop": [[1, 5]], "source": []},
        {"name": "B", "country": "L", "lat": 1.1, "lon": 2.0, "pop": [[1, 6]], "source": []},
    ]
    drop = {"match": ["B", "L"], "drop": True, "why": "twice"}
    with pytest.raises(CitiesError, match="expected one city"):
        cities._dated_towns(rows, {"revisions": [drop], "towns": []})
    cities._dated_towns(rows, {"revisions": [{**drop, "at": [1.0, 2.0]}], "towns": []})
    assert [r["lat"] for r in rows] == [1.1]
    bare = {"match": ["B", "L"], "drop": True}
    with pytest.raises(CitiesError, match="no source or reason"):
        cities._dated_towns(rows, {"revisions": [bare], "towns": []})
