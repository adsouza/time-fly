"""The documented site table bake (M5 plan Task 10, Step 0; D7, O15)."""

import json
from pathlib import Path

import pytest
from hypothesis import given, settings
from hypothesis import strategies as st

from timefly_bake import sites
from timefly_bake.sites import SitesError

ROOT = Path(__file__).resolve().parents[3]
SITES = ROOT / "data" / "culture" / "sites"
HEADER = "name,lat,lon,area_ha,phases_bce,culture,source"


def table(*rows):
    return "\n".join([HEADER, *rows]) + "\n"


def test_a_row_compiles_with_named_and_dated_phases():
    out = sites.read_table(table("Somewhere,27.5,68.25,12.5,EH;2600-2000,Harappan,possehl2002"))
    assert out == [
        {
            "name": "Somewhere",
            "lat": 27.5,
            "lon": 68.25,
            "area_ha": 12.5,
            "phases": [[3200.0, 2600.0], [2600.0, 2000.0]],
            "culture": "Harappan",
            "source": "possehl2002",
        }
    ]


@pytest.mark.parametrize(
    "row, why",
    [
        ("A,91,68,5,MH,Harappan,s", "coordinates out of range"),
        ("A,27,181,5,MH,Harappan,s", "coordinates out of range"),
        ("A,north,68,5,MH,Harappan,s", "coordinates"),
        ("A,27,68,0,MH,Harappan,s", "area"),
        ("A,27,68,,MH,Harappan,s", "area"),
        ("A,27,68,5,,Harappan,s", "no phase"),
        ("A,27,68,5,1900-2600,Harappan,s", "ends before it starts"),
        ("A,27,68,5,2600,Harappan,s", "not start-end"),
        ("A,27,68,5,MH,Harappan,", "no source"),
        (",27,68,5,MH,Harappan,s", "no name"),
    ],
)
def test_bad_rows_are_refused_by_name(row, why):
    with pytest.raises(SitesError, match=why):
        sites.read_table(table(row))


def test_names_are_unique_and_columns_fixed():
    with pytest.raises(SitesError, match="second row"):
        sites.read_table(table("A,27,68,5,MH,H,s", "A,28,69,5,MH,H,s"))
    with pytest.raises(SitesError, match="columns"):
        sites.read_table("name,lat,lon\nA,27,68\n")


@settings(max_examples=50, deadline=None)
@given(
    lat=st.floats(-90, 90),
    lon=st.floats(-180, 180),
    area=st.floats(0.01, 500),
    start=st.integers(1300, 7000),
    span=st.integers(0, 1500),
)
def test_the_json_round_trips(lat, lon, area, start, span):
    # The earliest start is 1300 BCE, so the longest span would end after year 0: stop at 1 BCE.
    end = max(start - span, 1)
    row = f"P,{lat!r},{lon!r},{area!r},{start}-{end},Harappan,k"
    parsed = sites.read_table(table(row))
    text = sites.sites_json(parsed)
    assert json.loads(text) == {"version": sites.SITES_VERSION, "sites": parsed}


def test_the_shipped_table_is_checked_and_compiled(tmp_path):
    """Every shipped row has coordinates, an area, a phase and a source, and the committed JSON
    is what the bake writes from the table."""
    csv_path = SITES / "indus.csv"
    out = tmp_path / "indus.json"
    rows = sites.bake_sites(csv_path, out)
    assert len(rows) >= 15
    assert out.read_text(encoding="utf-8") == (SITES / "indus.json").read_text(encoding="utf-8")
    readme = (SITES / "README.md").read_text(encoding="utf-8")
    for row in rows:
        for key in row["source"].split(";"):
            assert f"`{key.strip()}`" in readme, f"{row['name']}: source {key} not in README"


def test_main_reports_a_bad_table(tmp_path):
    bad = tmp_path / "bad.csv"
    bad.write_text(table("A,27,68,0,MH,Harappan,s"), encoding="utf-8")
    assert sites.main(["--csv", str(bad), "--out", str(tmp_path / "o.json")]) == 1
    good = tmp_path / "good.csv"
    good.write_text(table("A,27,68,5,MH,Harappan,s"), encoding="utf-8")
    assert sites.main(["--csv", str(good), "--out", str(tmp_path / "o.json")]) == 0
    assert json.loads((tmp_path / "o.json").read_text(encoding="utf-8"))["sites"][0]["name"] == "A"
