"""Checks for the world city sizes bake: UN figures, growth by country, names and doubles."""

import hashlib
import json
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bake_world_cities as bake  # noqa: E402

UN = {f"POP{y}": 1000 + i * 1000 for i, y in enumerate((1950, 1960, 1970, 1980, 1990, 2000, 2005, 2010, 2025))}


def place(name, at, people=100_000, **more):
    return {
        "NAME": name,
        "NAME_EN": None,
        "FEATURECLA": "Populated place",
        "ADM0_A3": "AAA",
        "LATITUDE": at[0],
        "LONGITUDE": at[1],
        "POP_MIN": people,
        **more,
    }


@pytest.fixture
def baked(tmp_path, monkeypatch):
    def run(places, cities=(), **fixed):
        raw = json.dumps({"features": [{"properties": p} for p in places]}).encode()
        monkeypatch.setattr(bake, "SHA256", hashlib.sha256(raw).hexdigest())
        (tmp_path / "places").write_bytes(raw)
        (tmp_path / "cities").write_text(json.dumps({"cities": list(cities)}))
        fixed = {"shown": {}, "former": {}, "founded": {}, "recorded": {}, "people": [], **fixed}
        (tmp_path / "names").write_text(json.dumps(fixed))
        bake.main(*(tmp_path / n for n in ("places", "cities", "names", "out")))
        table = json.loads((tmp_path / "out").read_text())
        return {row[0]: row for row in table["cities"]}

    return run


def test_a_listed_city_keeps_its_figures_and_others_grow_as_its_country_does(baked):
    rows = baked([place("Big", (0, 0), **UN), place("Small", (5, 5)), place("Suburb", (0, 1), 3_000_000)])
    assert rows["Big"][3] == [1000e3, 2000e3, 3000e3, 4000e3, 5000e3, 6000e3, 8000e3, 9000e3]
    # The country's listed city had 7 million people in 2005, when the small one had 100,000.
    assert rows["Small"][3][0] == pytest.approx(100_000 / 7, rel=0.01)
    assert rows["Suburb"][3][5] == pytest.approx(750_000 * 6 / 7, rel=0.01)


def test_stations_and_doubles_are_left_out(baked):
    station = place("Base", (-80, 0), FEATURECLA="Scientific station")
    twins = [place("Natal", (-5.7, -35.2)), place("Natal", (-5.8, -35.3)), place("Natal", (9, 9))]
    rows = baked([place("Big", (0, 0), **UN), station, *twins])
    assert "Base" not in rows and rows["Natal"][1] in (-5.7, 9)


@pytest.mark.parametrize(
    ("own", "english", "shown"),
    [
        ("Ōsaka", "Osaka", "Osaka"),
        ("Medellín", "Medellin", "Medellín"),
        ("Xian", "Xi'an", "Xi'an"),
        ("Al Fallujah", "Fallujah", "Fallujah"),
        ("Cuttack", "Pochinki", "Cuttack"),
        ("Puebla", "Puebla City", "Puebla"),
        ("Al Kharj", "Al-Kharj governorate", "Al Kharj"),
        ("Fixed", "Fixd", "By hand"),
    ],
)
def test_the_name_shown(own, english, shown):
    assert bake.shown(place(own, (0, 0), NAME_EN=english), {"Fixed": "By hand"}) == shown


def test_names_change_on_their_dates(baked):
    cities = [{"name": "Calcutta", "other": ["Kolkata"], "lat": 0.1, "lon": 0.0}]
    rows = baked(
        [place("Kolkata", (0, 0), **UN), place("Allahabad", (9, 9)), place("Newtown", (20, 20))],
        cities,
        former={"Allahabad": [["Allahabad", 2018], ["Prayagraj", None]]},
        founded={"Newtown": 1960},
    )
    assert rows["Kolkata"][4] == ["Calcutta"]
    assert rows["Prayagraj"][4:] == [["Allahabad"], [["Allahabad", 2018]], None]
    assert rows["Newtown"][6] == 1960


def test_a_village_does_not_take_its_namesakes_people(baked):
    village = {"name": "Port", "at": [68.0, 77.52], "people": 7_000}
    twins = [place("Port", (42.0, 132.0), 150_000), place("Port", (68.001, 77.5199), 150_000)]
    rows = baked([place("Big", (0, 0), **UN), twins[1]], people=[village])
    assert rows["Port"][3][0] == 1_000
    # The namesake itself keeps its own.
    rows = baked([place("Big", (0, 0), **UN), *twins], people=[village])
    assert rows["Port"][1] == 68.001
    with pytest.raises(SystemExit, match="Port"):
        baked([place("Big", (0, 0), **UN), twins[0]], people=[village])


def test_a_correction_for_no_place_is_refused(baked):
    with pytest.raises(SystemExit, match="Atlantis"):
        baked([place("Big", (0, 0), **UN)], shown={"Atlantis": "Atlantis"})
    with pytest.raises(SystemExit, match="Atlantis"):
        baked([place("Big", (0, 0), **UN)], recorded={"Atlantis": [["Atlantis", None]]})


@pytest.mark.parametrize(
    ("name", "drawn"),
    [
        ("São Paulo", "São Paulo"),
        ("Łódź", "Łódź"),
        ("Xi'an", "Xi'an"),
        ("Kōbe", "Kobe"),
        ("Đồng Hới", "Dong Hoi"),
        ("Chișinău", "Chisinau"),
        ("Līhuʻe", "Lihue"),
        ("Délı̨nę", "Deline"),
    ],
)
def test_a_name_the_ui_face_cannot_draw_loses_its_marks(name, drawn):
    assert bake.plain(name) == drawn
