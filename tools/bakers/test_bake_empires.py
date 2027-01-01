"""Checks Cliopatria empire baking on synthetic GeoJSON fixtures."""

import json
import zipfile

import pytest

import bake_empires as bake


def _feature(name, from_year, to_year, coords):
    return {
        "type": "Feature",
        "properties": {"Name": name, "FromYear": from_year, "ToYear": to_year},
        "geometry": {"type": "Polygon", "coordinates": [coords]},
    }


def _box(w, s, e, n):
    return [[w, s], [e, s], [e, n], [w, n], [w, s]]


def test_merged_coalesces_touching_and_overlapping_ranges():
    assert bake.merged([(100, 120), (121, 140), (110, 115), (200, 210)]) == [
        [100, 140],
        [200, 210],
    ]
    assert bake.merged([]) == []


def test_polity_maps_alexander_conquests_from_ptolemaic_rows():
    assert bake.polity({"Name": "Ptolemaic Kingdom", "ToYear": -324}) == "Macedonian Empire"
    assert bake.polity({"Name": "Ptolemaic Kingdom", "ToYear": -323}) == "Ptolemaic Kingdom"
    assert bake.polity({"Name": "Roman Empire", "ToYear": 100}) == "Roman Empire"


def test_load_features_reads_geojson_and_zip(tmp_path):
    features = [_feature("Test Empire", 100, 200, _box(0.0, 0.0, 0.2, 0.2))]
    payload = json.dumps({"type": "FeatureCollection", "features": features})

    raw = tmp_path / "sample.geojson"
    raw.write_text(payload, encoding="utf-8")
    assert bake.load_features(raw) == features

    archive = tmp_path / "sample.geojson.zip"
    with zipfile.ZipFile(archive, "w") as z:
        z.writestr("cliopatria.geojson", payload)
    assert bake.load_features(archive) == features

    bad_archive = tmp_path / "bad.geojson.zip"
    with zipfile.ZipFile(bad_archive, "w") as z:
        z.writestr("readme.txt", "none")
    with pytest.raises(ValueError, match="expected one .geojson"):
        bake.load_features(bad_archive)


def test_bake_rle_determinism_and_occupies_serialization():
    features = [
        _feature("Alpha", 100, 150, _box(1.0, 2.0, 1.3, 2.2)),
        _feature("Alpha", 151, 200, _box(1.1, 2.0, 1.3, 2.2)),
    ]
    conquering = bake.bake(features, "Alpha", ["Alpha"], state="Alpha Empire", occupies=True)
    regional = bake.bake(features, "Alpha", ["Alpha"], state="Alpha Kingdom", occupies=False)
    repeat = bake.bake(features, "Alpha", ["Alpha"], state="Alpha Kingdom", occupies=False)

    assert regional == repeat
    assert conquering["state"] == "Alpha Empire"
    assert "occupies" not in conquering
    assert regional["state"] == "Alpha Kingdom"
    assert regional["occupies"] is False

    # Grid is 3 x 2 cells at 0.1 degree spacing.
    assert conquering["x0"] == 10
    assert conquering["y0"] == 20
    assert conquering["width"] == 3
    assert sum(conquering["rle"][1::2]) == 3 * 2
    assert conquering["runs"][0] == []
    # Cells at x=1.05 span 100..150; cells at x=1.15 and 1.25 merge to 100..200.
    assert [[100, 150]] in conquering["runs"]
    assert [[100, 200]] in conquering["runs"]


def test_specs_have_unique_names_and_state_for_regional_polities():
    names = [occupier for occupier, _, _, _ in bake.SPECS]
    assert len(names) == len(set(names))
    for occupier, state, occupies, cliopatria_names in bake.SPECS:
        assert cliopatria_names, occupier
        if not occupies:
            assert state, occupier
