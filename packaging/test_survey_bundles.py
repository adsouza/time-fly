from pathlib import Path

import pytest

from check_survey_bundles import LAYERS, check

ASSETS = Path(__file__).resolve().parents[1] / "crates/timefly/assets"


def test_shipped_survey_bundles_match_their_indexes():
    check(ASSETS)


def test_one_missing_industry_bundle_fails_staging(tmp_path):
    for directory, _, _, _ in LAYERS:
        if directory != "ohm-industry":
            (tmp_path / directory).symlink_to(ASSETS / directory, target_is_directory=True)

    industry = tmp_path / "ohm-industry"
    industry.mkdir()
    for bundle in (ASSETS / industry.name).glob("*.ohb"):
        if bundle.name != "0.ohb":
            (industry / bundle.name).touch()
    with pytest.raises(ValueError, match=r"ohm-industry: missing \['0\.ohb'\]"):
        check(tmp_path)
