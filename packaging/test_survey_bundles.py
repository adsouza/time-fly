from pathlib import Path

import pytest

from check_survey_bundles import LAYERS, check, check_modern_buildings
import fetch_historical
from fetch_osm_history import load_pins

ASSETS = Path(__file__).resolve().parents[1] / "crates/timefly/assets"


def test_shipped_survey_bundles_match_their_indexes():
    check(ASSETS, remote_osm=True)
    assert load_pins()


def test_historical_packs_match_the_indexes_and_pins():
    fetch_historical.check(ASSETS, with_inputs=True)


@pytest.mark.parametrize("name", ["ohm-political/globe.opg", "ohm-political/19-14.opm",
                                  "ohm-buildings/0.ohb", "ohm-industry/0.ohb",
                                  "historical-roads/0.rds"])
def test_pages_rejects_bundled_historical_geometry(tmp_path, name):
    def verify():
        check(tmp_path, remote_osm=True, remote_modern=True, remote_historical=True)

    path = tmp_path / name
    path.parent.mkdir()
    (path.parent / "audit.json").write_text("{}")
    verify()
    path.touch()
    with pytest.raises(ValueError, match="Unexpected local packs"):
        verify()


def test_modern_buildings_reject_wrong_layer_truncated_or_misindexed_packs(tmp_path):
    bounds = [0, 0, 0, 0, 2026, 2027]
    with pytest.raises(ValueError, match="invalid building pack header"):
        check_modern_buildings(ASSETS / "modern-roads" / "0.rds", bounds)
    source = ASSETS / "modern-buildings" / "0.ohb"
    with pytest.raises(ValueError, match="bounds disagree"):
        check_modern_buildings(source, bounds)
    truncated = tmp_path / "0.ohb"
    truncated.write_bytes(source.read_bytes()[:-1])
    with pytest.raises(ValueError, match="invalid building pack lengths"):
        check_modern_buildings(truncated, bounds)


@pytest.mark.parametrize(
    "layer", ["ohm-industry", "modern-buildings", "modern-piers"]
)
def test_one_missing_bundle_fails_staging(tmp_path, layer):
    for directory, _, _, _ in LAYERS:
        if directory != layer:
            (tmp_path / directory).symlink_to(ASSETS / directory, target_is_directory=True)

    staged = tmp_path / layer
    staged.mkdir()
    for bundle in (ASSETS / layer).glob("*.ohb"):
        if bundle.name != "0.ohb":
            (staged / bundle.name).symlink_to(bundle)
    with pytest.raises(ValueError, match=rf"{layer}: missing \['0\.ohb'\]"):
        check(tmp_path, remote_osm=True)


def test_modern_pins_match_offline_packs_and_reject_damage(tmp_path):
    import fetch_modern

    fetch_modern.revision()
    fetch_modern.check(ASSETS)
    broken = tmp_path / next(fetch_modern.paths())
    broken.parent.mkdir()
    broken.write_bytes(b"truncated")
    with pytest.raises(ValueError, match="differs from its pin"):
        fetch_modern.check(tmp_path)


def test_pages_keeps_audits_without_shipping_modern_geometry(tmp_path):
    for directory, _, _, _ in LAYERS:
        if directory.startswith("modern-"):
            (tmp_path / directory).mkdir()
            (tmp_path / directory / "audit.json").write_text("{}")
        elif not directory.startswith("osm-"):
            (tmp_path / directory).symlink_to(ASSETS / directory, target_is_directory=True)
    check(tmp_path, remote_osm=True, remote_modern=True)
    (tmp_path / "modern-roads/0.rds").touch()
    with pytest.raises(ValueError, match="Unexpected local packs"):
        check(tmp_path, remote_osm=True, remote_modern=True)
