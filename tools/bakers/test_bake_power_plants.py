"""Tests of `bake_power_plants.py`."""

from __future__ import annotations

import json
import math
import sys
from collections import Counter
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bake_power_plants as bake

shapely = pytest.importorskip("shapely")
pytest.importorskip("shapely.affinity")


def plant(**given) -> bake.Plant:
    """A 400 by 300 m plant on the equator."""
    half = [200 / bake.DEG_M, 150 / bake.DEG_M]
    outline = shapely.box(-half[0], -half[1], half[0], half[1])
    return bake.Plant(**({"name": "P", "fuel": "coal", "mw": 600.0, "outline": outline} | given))


@pytest.mark.parametrize(
    ("text", "mw"),
    [("1,200 MW", 1200), ("48,5 MW", 48.5), ("2.1 GW", 2100), ("900 kW", 0.9), ("yes", 0)],
)
def test_reads_a_capacity(text, mw):
    assert bake.megawatts(text) == pytest.approx(mw)


def test_reads_years_and_fuels():
    assert bake.year_of("1957-04-01") == 1957
    assert bake.year_of("~1750") == 0 and bake.year_of(None) == 0
    assert bake.fuel_of("gas;coal") == "coal"
    assert bake.fuel_of("diesel;gas") == "oil"
    assert bake.fuel_of("solar") is None


def test_the_works_stay_inside_and_clear_of_the_cooling_towers():
    tower = (-120 / bake.DEG_M, 60 / bake.DEG_M, 90.0)
    p = plant(towers=[tower], generators=[(100 / bake.DEG_M, -40 / bake.DEG_M)])
    lat, lon, yaw, length, width, towers, whole = bake.place(p, "coal", 2)
    x, y = lon * bake.DEG_M, lat * bake.DEG_M
    along = (math.sin(math.radians(yaw)), math.cos(math.radians(yaw)))
    across = (along[1], -along[0])
    corners = [
        (x + i * length / 2 * along[0] + j * width / 2 * across[0],
         y + i * length / 2 * along[1] + j * width / 2 * across[1])
        for i, j in ((1, 1), (1, -1), (-1, -1), (-1, 1))
    ]
    works = shapely.Polygon(corners)
    assert shapely.box(-207, -157, 207, 157).contains(works)
    assert works.distance(shapely.Point(-120, 60)) > 45
    (a, c, across_m),  = towers
    assert across_m == 90
    # The tower's offsets lead back to it.
    east = x + a * along[0] + c * across[0]
    north = y + a * along[1] + c * across[1]
    assert (east, north) == (pytest.approx(-120, abs=1.5), pytest.approx(60, abs=1.5))
    # The site is the whole plant's, within a step and the slack.
    east = x + whole[0] * along[0] + whole[1] * across[0]
    north = y + whole[0] * along[1] + whole[1] * across[1]
    assert abs(east) < 20 and abs(north) < 20
    assert 380 < max(whole[2:]) < 450 and 280 < min(whole[2:]) < 350


def test_the_site_turns_with_the_works_and_leaves_the_neighbours():
    # An L: the works stand in its long arm, 30 degrees east of north.
    arm = shapely.union_all([shapely.box(0, 0, 100, 600), shapely.box(100, 0, 400, 100)])
    yaw = math.radians(30)
    ground = shapely.affinity.rotate(arm, -30, origin=(0, 0))
    at = (50 * math.cos(yaw) + 300 * math.sin(yaw), 300 * math.cos(yaw) - 50 * math.sin(yaw))
    along, across, length, width = bake.site(ground, at, yaw, (200, 60))
    assert abs(along) < 15 and abs(across) < 15
    assert 580 < length < 650 and 90 < width < 150


def test_old_plants_were_built_anew():
    old = plant(years={"osm": 1926, "wri": 1958})
    assert bake.stages(old) == (1926, 1958)
    gas = plant(fuel="gas", years={"osm": 1958}, kinds=Counter(combined_cycle=2))
    assert bake.stages(gas) == (1958, bake.TURBINES_FROM)
    assert bake.stages(plant(years={"osm": 1974})) == (1974, 0)
    assert bake.stages(plant()) == (bake.UNDATED, 0)


def test_reactors_stand_under_domes_or_in_boxes():
    def style(name="", **kinds):
        return bake.style_of(plant(name=name, fuel="nuclear", kinds=Counter(kinds)), 1980)

    assert style(PWR=2) == style() == "nuclear"
    assert style(BWR=2) == style("Hamaoka Nuclear Power Plant") == "boxed"
    assert style("Dresden Generating Station", PWR=1) == "nuclear"


def test_only_a_powerhouse_of_its_own_gets_one():
    assert bake.powerhouse(shapely.box(0, 0, 120, 30))[3:] == (120, 30)
    assert bake.powerhouse(shapely.box(0, 0, 900, 700)) is None


def test_a_station_outdoes_its_units():
    unit = plant(name="unit", mw=300.0, outline=plant().outline.buffer(-0.0002))
    assert [p.name for p in bake.drop_nested([unit, plant(name="station")])] == ["station"]


def test_a_lost_plant_needs_its_years():
    lost = {"name": "L", "lat": 50.0, "lon": 8.0, "mw": 0.0, "fuel": "nuclear"}
    assert bake.lost_row(lost | {"start": 1972, "gone": 1994})[11] == 1994 + bake.REACTOR_STANDS
    assert bake.lost_row(lost | {"start": 1972, "gone": 2015})[11] == 0
    assert bake.lost_row(lost | {"start": 2022, "gone": 0}) is None
    coal = bake.lost_row(lost | {"fuel": None, "start": 1925, "gone": 1970})
    assert (bake.STYLES[coal[1]], coal[11]) == ("brick", 1970)


def test_the_shipped_table_keeps_to_its_rules():
    rows = json.loads((bake.ROOT / "data/landmarks/power_plants/plants.json").read_text())["plants"]
    assert len(rows) > 7_500
    for r in rows:
        style, lat, lon, yaw, length, width, mw, units, built, rebuilt, gone, cells, towers, whole = r[1:]
        assert 0 <= style < len(bake.STYLES) and abs(lat) < 80 and abs(lon) <= 180
        assert 0 <= yaw < 360 and length > 20 and width > 10 and mw > 0 and units > 0
        assert 1880 <= built <= bake.PRESENT
        assert not rebuilt or built < rebuilt
        assert not gone or max(built, rebuilt) < gone <= bake.PRESENT
        assert cells <= 20 and len(towers) % 3 == 0 and len(towers) <= 3 * bake.MOST_TOWERS
        assert not whole or (whole[2] >= length and whole[3] >= width)
