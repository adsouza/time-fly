from pathlib import Path

import pytest

from check_survey_bundles import LAYERS, check, check_modern_buildings
from native_downloads import BUILDING_PINS, pins
from fetch_osm_history import load_pins

ASSETS = Path(__file__).resolve().parents[1] / "crates/timefly/assets"


def test_shipped_survey_bundles_match_their_indexes():
    check(ASSETS, remote_osm=True)
    assert load_pins()


def test_bundled_buildings_match_the_native_download_pins():
    assert pins(ASSETS, buildings=True) == BUILDING_PINS.read_text()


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
