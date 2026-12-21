"""Source identity must agree between download, streamed reads and the CI key."""
import json
from pathlib import Path

import pytest

from timefly_bake import beyer, cache_key, cli, fetch
from timefly_bake.source_manifest import SourceManifest, SourcesError

SOURCES = Path(__file__).resolve().parents[3] / "data/sources.json"


@pytest.mark.parametrize("text, reason", [
    ('{"files": [{"path":"a", "path":"b"}]}', "duplicate JSON field"),
    ('{"files": [{"path":"A"}, {"path":"a"}]}', "duplicate files path"),
    ('{"files": [{"path":"dir/a"}, {"path":"DIR"}]}', "as a directory"),
    ('{"range_read": [null]}', r"range_read\[0\]"),
    ('{"range_read": {}}', "must be a list"),
    ('{"files": [{"path":"../input"}]}', "raw directory"),
])
def test_manifest_rejects_ambiguous_or_invalid_inputs(text, reason):
    with pytest.raises(SourcesError, match=reason):
        SourceManifest.parse(text)


def test_cli_cache_and_fetch_reject_the_same_duplicate_stream(tmp_path, monkeypatch):
    doc = json.loads(SOURCES.read_bytes())
    doc["range_read"].append(dict(doc["range_read"][0], bytes=1))
    path = tmp_path / "sources.json"
    path.write_text(json.dumps(doc))
    with pytest.raises(SourcesError, match="beyer2020"):
        fetch.load_sources(path)
    with pytest.raises(SourcesError, match="beyer2020"):
        cache_key.digest("cli", (), sources=path, range_read=("beyer2020",))
    monkeypatch.setattr(beyer, "bake_climate", lambda *a, **kw: pytest.fail("started bake"))
    assert cli.main(["climate", "--sources", str(path), "--out", str(tmp_path)]) == 1


@pytest.mark.parametrize("invalid, reason", [
    ({"bytes": True}, "bytes"),
    ({"md5": "abc"}, "md5"),
    ({"variables": {}}, "BIO1"),
    ({"figshare_article": None}, "figshare_article"),
    ({"url": "file:///tmp/data"}, "URL"),
    ({"url": "https://example.org:invalid/data"}, "URL"),
])
def test_bad_climate_pins_fail_before_metadata_request(invalid, reason, tmp_path, monkeypatch):
    entry = SourceManifest.parse(SOURCES.read_text()).range_read["beyer2020"]
    monkeypatch.setattr(beyer, "figshare_file_meta", lambda *a: pytest.fail("requested metadata"))
    with pytest.raises(ValueError, match=reason):
        beyer.bake_climate(entry | invalid, tmp_path)
    assert not list(tmp_path.iterdir())


def test_source_plan_and_manifest_keep_all_pins_in_order():
    data = SOURCES.read_text()
    manifest = SourceManifest.parse(data)
    assert [s.path for s in fetch.parse_sources(data)] == list(manifest.files)
    assert list(manifest.files.values()) == json.loads(data)["files"]
    assert list(manifest.range_read.values()) == json.loads(data)["range_read"]
