"""Offline unit tests for tools/bakers/bake_dplace.py."""

from __future__ import annotations

import json
import sys
from pathlib import Path

import numpy as np
import pytest

_BAKERS = str(Path(__file__).resolve().parent)
if _BAKERS not in sys.path:
    sys.path.insert(0, _BAKERS)

import bake_dplace  # noqa: E402


def test_biome_from_koppen_matches_rust_enum():
    assert bake_dplace.biome_from_koppen(0) is None
    assert bake_dplace.biome_from_koppen(31) is None
    assert bake_dplace.biome_from_koppen(1) == "TropicalRainforest"
    assert bake_dplace.biome_from_koppen(2) == "TropicalRainforest"
    assert bake_dplace.biome_from_koppen(3) == "MonsoonSavanna"
    assert bake_dplace.biome_from_koppen(4) == "HotDesert"
    assert bake_dplace.biome_from_koppen(5) == "ColdDesert"
    assert bake_dplace.biome_from_koppen(6) == "Steppe"
    assert bake_dplace.biome_from_koppen(7) == "Steppe"
    for c in (8, 9, 10):
        assert bake_dplace.biome_from_koppen(c) == "Mediterranean"
    for c in (11, 12, 13, 14, 17, 18, 21, 22, 25, 26):
        assert bake_dplace.biome_from_koppen(c) == "TemperateBroadleaf"
    for c in (15, 16):
        assert bake_dplace.biome_from_koppen(c) == "TemperateRainforest"
    for c in (19, 20, 23, 24, 27, 28):
        assert bake_dplace.biome_from_koppen(c) == "Boreal"
    assert bake_dplace.biome_from_koppen(29) == "Tundra"
    assert bake_dplace.biome_from_koppen(30) == "IceCap"


def test_ea_plan_and_roof_grouping():
    assert bake_dplace.ea_plan_group(None) is None
    for c in (1, 2, 3, 4):
        assert bake_dplace.ea_plan_group(c) == "round"
    for c in (5, 6):
        assert bake_dplace.ea_plan_group(c) == "rect"

    assert bake_dplace.ea_roof_group(None) is None
    for c in (1, 2, 3, 4, 5):
        assert bake_dplace.ea_roof_group(c) == "curved_cone"
    assert bake_dplace.ea_roof_group(7) == "flat"
    for c in (6, 8, 9):
        assert bake_dplace.ea_roof_group(c) == "pitched"


def test_respectful_name_normalizes_outdated_terms():
    assert bake_dplace.respectful_name("!Kung") == "Ju/'hoansi (San)"
    assert bake_dplace.respectful_name("Yurak-Samoyeds") == "Nenets"
    assert bake_dplace.respectful_name("Ob Ostyak") == "Khanty"
    assert bake_dplace.respectful_name("Kung Bushmen") == "Ju/'hoansi (San)"
    assert "Eskimo" not in bake_dplace.respectful_name("Central Eskimo")
    assert "Lapp" not in bake_dplace.respectful_name("Mountain Lapps")
    assert "Pygm" not in bake_dplace.respectful_name("Ituri Pygmies")


def test_koppen_at_snaps_coastal_ocean_cell():
    grid = np.zeros((180, 360), dtype=np.uint8)
    grid[45, 180] = 29  # tundra one cell east of ocean cell
    assert bake_dplace.koppen_at(grid, 44.5, -0.5) == 29


def _synthetic_binford():
    # Map latitudes onto distinct rows in an 180x360 synthetic Koppen grid.
    grid = np.full((180, 360), 29, dtype=np.uint8)
    # Row = int((90 - lat))
    code_by_lat = {
        0.0: 1,   # TropicalRainforest
        10.0: 3,  # MonsoonSavanna
        20.0: 4,  # HotDesert
        30.0: 5,  # ColdDesert
        35.0: 6,  # Steppe
        40.0: 8,  # Mediterranean
        45.0: 14, # TemperateBroadleaf
        50.0: 15, # TemperateRainforest
        60.0: 27, # Boreal
        70.0: 29, # Tundra
    }
    for lat, code in code_by_lat.items():
        grid[int(90 - lat), :] = code
    socs = {}
    vals = {}
    for idx, (lat, code) in enumerate(code_by_lat.items()):
        sid = f"S{idx}"
        socs[sid] = {"id": sid, "name": f"Grp{idx}", "lat": lat, "lon": 0.5, "region": "Test"}
        dens = 0.01 if code == 29 else (0.02 if code == 4 else (0.5 if code == 5 else 0.2))
        vals[sid] = {
            "B008": dens,
            "B009": "Mobile",
            "B010": 16.0,
            "B011": 36.0,
            "B015": 5.0,
            "B022": 2.4,
            "B024": 6.2,
        }
    # Add a sedentary society in Mediterranean with huge density; mobile filter must exclude it.
    socs["SED"] = {"id": "SED", "name": "Sed", "lat": 40.0, "lon": 1.5, "region": "Test"}
    vals["SED"] = {
        "B008": 99.0,
        "B009": "Sedentary",
        "B010": 100.0,
        "B011": 500.0,
        "B015": 10.0,
        "B022": 10.0,
        "B024": 50.0,
    }
    return grid, socs, vals


def test_build_forager_table_filters_mobile_and_pools_deserts():
    grid, socs, vals = _synthetic_binford()
    table = bake_dplace.build_forager_table(socs, vals, grid)
    assert table["licence"] == "CC BY-NC 4.0"
    assert set(table["biomes"].keys()) == set(bake_dplace.BIOME_ORDER)
    # Sedentary outlier (99.0) must not move Mediterranean density (0.2).
    assert table["biomes"]["Mediterranean"]["density_per_km2"] == pytest.approx(0.2)
    assert table["biomes"]["Mediterranean"]["n_mobile"] == 1
    assert table["biomes"]["Mediterranean"]["n_all"] == 2
    # HotDesert (0.02) and ColdDesert (0.5) are pooled -> median is 0.26.
    assert table["biomes"]["ColdDesert"]["density_per_km2"] == pytest.approx(0.26)
    assert "Pooled" in table["biomes"]["ColdDesert"]["note"]
    # Alpine and IceCap inherit Tundra (0.01).
    for empty in ("Alpine", "IceCap"):
        assert table["biomes"][empty]["density_per_km2"] == pytest.approx(0.01)
        assert "Tundra" in table["biomes"][empty]["note"]
    # Geometric mean of 16 and 36 is 24.0; shelters 2.4 -> 2, 6.2 -> 6.
    assert table["default"]["camp_people"] == pytest.approx(24.0)
    assert table["default"]["shelters_min"] == 2
    assert table["default"]["shelters_max"] == 6
    json.dumps(table)  # strictly JSON-serializable


def test_render_audit_markdown_includes_attribution_and_tables():
    grid, socs, vals = _synthetic_binford()
    foragers = bake_dplace.build_forager_table(socs, vals, grid)
    audit = {
        "total_plan": (8, 10),
        "total_roof": (7, 10),
        "by_family": {
            "african-homestead": {
                "n": 10,
                "p_ok": 8,
                "p_bad": 2,
                "r_ok": 7,
                "r_bad": 3,
                "plans": {"round": 8, "rect": 2},
                "roofs": {"curved_cone": 7, "pitched": 3},
            }
        },
        "by_region": {
            ("Test Region", "african-homestead"): {
                "n": 6,
                "p_bad": 3,
                "r_bad": 3,
                "plans": {"round": 3, "rect": 3},
                "roofs": {"curved_cone": 3, "pitched": 3},
                "examples": ["Sample (1.0, 2.0): rect/pitched, wood/thatch"],
            }
        },
    }
    md = bake_dplace.render_audit_markdown(audit, foragers)
    assert "CC BY-NC 4.0" in md
    assert "8 / 10 (80.0%)" in md
    assert "7 / 10 (70.0%)" in md
    assert "`african-homestead`" in md
    assert "Sample (1.0, 2.0)" in md
