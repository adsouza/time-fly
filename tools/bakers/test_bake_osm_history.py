"""Focused regressions for the historical OSM supplement."""

from collections import Counter
import json
import struct
import subprocess
import zstandard

from bake_osm_history import OSM, _placeholder, bake
from select_dated_osm import _candidate, _lifetime, _selection, select


def test_occupancy_uses_only_feature_dates_and_stops_before_present():
    assert _lifetime({"start_date": "1931"}) == (1931, 2026)
    assert _lifetime({"source:date": "1888"}) == "undated"
    assert _lifetime({"start_date": "2026"}) == "present-or-future"
    assert (
        _lifetime({"start_date": "1900", "demolished:building": "yes"})
        == "missing-removal"
    )
    assert _lifetime({"start_date": "1950", "end_date": "1929"}) == "empty-or-reversed"
    assert _lifetime({"start_date": "1929-12-31"})[0] > 1929
    assert _lifetime({"start_date": "1920s", "end_date": "1970..1990"}) == (1929, 1970)
    assert _lifetime({"start_date": "C17", "end_date": "C19"}) == (1700, 1801)
    assert _lifetime({"start_date": "480 BC"}) == (-479, 2026)
    assert _lifetime({"start_date:edtf": "1800/1820"}) == (1820, 2026)


def test_placeholder_years_do_not_put_modern_homes_in_antiquity():
    for value in ["0", "0000", "1", "1005", "+50"]:
        assert _placeholder({"start_date": value})
    for value in ["0001", "0050", "1 BC", "C1", "1006", "1930"]:
        assert not _placeholder({"start_date": value})


def test_geographic_exclusions_respect_borders_and_keep_the_five_centres():
    for name, x, y in [
        ("Amsterdam", 4.895, 52.369),
        ("Rotterdam", 4.483, 51.917),
        ("Utrecht", 5.121, 52.091),
        ("Nijmegen", 5.865, 51.846),
        ("Los Angeles", -118.2542, 34.051),
    ]:
        assert _selection(x, y, {}, 1980) == name
    assert _selection(5.48, 51.44, {}, 1920) is None
    assert _selection(-118.15, 34.15, {}, 1920) is None
    assert _selection(5.48, 51.44, {}, 1750) == "NL-early"
    assert _selection(-118.15, 34.15, {"historic": "monument"}, 1920) == "LA-landmark"
    # Antwerp and Anaheim both lie in the bounding boxes but outside the polygons.
    assert _selection(4.40, 51.22, {}, 1980) == "world"
    assert _selection(-117.91, 33.84, {}, 1980) == "world"


def test_no_route_or_survey_date_implies_a_construction_year():
    t = {"@type": "way", "@id": 5, "highway": "path", "survey:date": "1911"}
    geom = {"type": "LineString", "coordinates": [[0, 0], [0, 1]]}
    assert _candidate({"properties": t, "geometry": geom}, Counter(), {}) is None


def _rows(path):
    data = path.read_bytes()
    assert data[:4] == b"TRD1"
    (count,) = struct.unpack_from("<I", data, 4)
    pos = 8 + count * 4
    for length in struct.unpack_from(f"<{count}I", data, 8):
        payload = data[pos + 32 : pos + length]
        yield from json.loads(zstandard.ZstdDecompressor().decompress(payload))
        pos += length
    assert pos == len(data)


def test_export_both_streams_and_resolve_outer_lifetimes(tmp_path):
    xml = tmp_path / "fixture.osm"
    xml.write_text("""<osm version="0.6" generator="test">
    <node id="1" lat="42.0" lon="0.0"/>
    <node id="2" lat="42.0" lon="0.001"/>
    <node id="3" lat="42.001" lon="0.001"/>
    <node id="4" lat="42.001" lon="0.0"/>
    <way id="10"><nd ref="1"/><nd ref="2"/><nd ref="3"/><nd ref="4"/><nd ref="1"/>
    <tag k="building" v="house"/><tag k="start_date" v="1700"/></way>
    <way id="11"><nd ref="1"/><nd ref="2"/><tag k="highway" v="residential"/>
    <tag k="start_date" v="1880"/><tag k="end_date" v="1950"/></way>
    <relation id="20"><member type="way" ref="10" role="outer"/>
    <tag k="type" v="multipolygon"/><tag k="start_date" v="1800"/><tag k="building" v="house"/>
    </relation></osm>""")
    path = tmp_path / "sample.osm.pbf"
    subprocess.run(["osmium", "cat", xml, "-o", path], check=True)
    select(path, tmp_path)
    for kind in ("buildings", "roads"):
        bake(kind, tmp_path, tmp_path, tmp_path)
    assets = tmp_path / "crates/timefly/assets"
    buildings = list(_rows(assets / "osm-buildings/0.ohb"))
    roads = list(_rows(assets / "osm-roads/0.rds"))
    assert [r[:3] for r in buildings] == [
        [OSM + 41, 1700, 1800],
        [OSM + 82, 1800, 2026],
    ]
    assert len(roads) == 1 and roads[0][:3] == [OSM + 45, 1880, 1950]
    assert all(len(row[6][0]) == 2 for row in buildings)
