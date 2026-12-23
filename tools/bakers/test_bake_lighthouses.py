"""Checks for the lighthouse bake: names, styles, joined stations and what still stands."""

import json
import math
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bake_lighthouses as bake  # noqa: E402


def row(name, at, lights, **more):
    return {"name": name, "at": at, "lights": lights, "range": [None] * 3, "feet": None, "built": None, **more}


def survey(*extra):
    """Every row a correction names, far apart, and `extra`."""
    names = {*bake.DROPPED, *bake.MOVED, *bake.JOINED, *bake.JOINED.values(), *bake.RELIEVED}
    names |= {tower for tower, _, _ in bake.RELIEVED.values()}
    rows = [row(n, [50 + k * 0.05, 1.0], [0, 0, 0, 1, 1, 1]) for k, n in enumerate(sorted(names))]
    return [*rows, *extra]


def test_names_make_ids_and_words():
    assert [bake.slug(n) for n in ("Spurn_LV", "StAnthony", "NorthSunderlandNWPier")] == [
        "spurn-lv",
        "st-anthony",
        "north-sunderland-nw-pier",
    ]
    assert bake.title("Spurn_LV") == "Spurn lightship"


@pytest.mark.parametrize(
    ("name", "since", "reach", "style"),
    [
        ("Nab_LV", 3, 8, "lightship"),
        ("RokerPier", 5, 15, "harbour"),
        ("Portland", 3, 18, "tower"),
        ("StTudwall", 5, 18, "tower"),
        ("Avon7", 5, None, "harbour"),
        ("Naze_Beacon", 1, None, "tower"),
    ],
)
def test_style_follows_name_age_and_range(name, since, reach, style):
    counts = [int(k >= since) for k in range(6)]
    assert bake.style(name, counts, [None, None, reach]) == style


def test_close_rows_are_one_station_but_a_ship_is_its_own():
    rows = survey(
        row("Quay", [53.0, 0.5], [0, 0, 0, 1, 0, 0], built=1790),
        row("QuayHead", [53.0001, 0.5], [0, 0, 0, 0, 1, 2], built=1860),
        row("Quay_LV", [53.0001, 0.5], [0, 0, 0, 0, 1, 1]),
        row("Dark", [53.5, 0.5], [0] * 6),
    )
    got = {r["name"]: r for r in bake.corrected(rows)}
    assert got["Quay"]["lights"] == [0, 0, 0, 1, 1, 2]
    assert got["Quay"]["built"] == 1790
    assert "Quay_LV" in got and not {"QuayHead", "Dark", *bake.DROPPED} & got.keys()
    # The breakwater's tower takes its lightship's place from the list of 1851.
    assert got["PlymouthBreakwater_LV"]["lights"] == [0, 0, 0, 1, 0, 0]
    assert got["Nab_LV"]["at"][1] < 0


def test_a_correction_must_name_a_row():
    with pytest.raises(ValueError, match="AyrePoint"):
        bake.corrected([r for r in survey() if r["name"] != "AyrePoint"])


def test_only_lights_near_a_station_count_as_standing():
    lights = [
        {"style": "tower", "anchor": [50.0, -5.0]},
        {"style": "lightship", "anchor": [51.0, 1.0]},
    ]

    def node(k, lat, lon, **tags):
        return {"type": "node", "id": k, "lat": lat, "lon": lon, "tags": tags}

    mapped = [
        node(1, 50.0005, -5.0, man_made="lighthouse"),
        node(2, 50.0005, -5.0001, man_made="lighthouse"),
        node(3, 50.1, -5.0, man_made="lighthouse"),
        node(4, 51.05, 1.0, **{"seamark:type": "light_vessel", "seamark:name": "Varne"}),
        node(5, 51.0, 1.0, **{"seamark:type": "light_float", "seamark:name": "No.7"}),
        node(6, 50.0, -5.0, **{"seamark:type": "landmark"}),
    ]
    got = bake.standing(mapped, lights)
    assert [o["osm"] for o in got["towers"]] == ["node/1"]
    assert [o["osm"] for o in got["vessels"]] == ["node/4"]


def test_the_shipped_tables_keep_their_licences():
    for name, licence in (("lights", "CC BY-NC-SA 4.0"), ("standing", "ODbL")):
        assert json.loads((bake.OUT / f"{name}.json").read_text())["licence"].startswith(licence)


def test_a_station_is_ashore_on_land_the_terrain_can_draw():
    shapely = pytest.importorskip("shapely")
    # Metres east and north of a station at 50 N, 1 E, as polygons in degrees.
    east, north = bake.M_PER_DEG * math.cos(math.radians(50)), bake.M_PER_DEG

    def land(*boxes):
        return [shapely.box(1 + w / east, 50 + s / north, 1 + e / east, 50 + n / north) for w, s, e, n in boxes]

    at = [50.0, 1.0]
    assert bake.ashore(at, land((-900, -20, 900, 900))), "20 m inside a cliff's edge"
    assert not bake.ashore(at, land((-900, 100, 900, 900))), "below the cliff"
    assert not bake.ashore(at, land((-900, 100, 900, 900), (-20, -50, 20, 150))), "on its pier"
    assert not bake.ashore(at, land((-200, -200, 200, 200))), "on a rock"
    assert not bake.ashore(at, [])
