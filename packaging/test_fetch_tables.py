"""The world tables kept in Time Fly Data: their pins, and fetching without losing a bake."""

import json
from pathlib import Path
import subprocess

import pytest

import fetch_tables
from fetch_osm_history import digest
import survey_packs

ROOT = Path(__file__).resolve().parents[1]


@pytest.fixture
def place(tmp_path):
    """A small `data/` with one table and one record, both at a first version."""
    data, source, cache = (tmp_path / d for d in ("data", "data/tables", "cache"))
    source.mkdir(parents=True)
    for name, text in (("sea/a.bin", b"one"), ("sea/log.gz", b"log")):
        fetch_tables.put(text, data / name)
    (source / "revision.txt").write_text("0" * 40 + "\n")
    (source / "packs.json").write_text(json.dumps({"sea/a.bin": digest(b"one")}))
    log = {**digest(b"log"), "source": "sources/sea/log.gz"}
    (source / "records.json").write_text(json.dumps({"sea/log.gz": log}))
    return data, source, cache


def pin(source, text):
    (source / "packs.json").write_text(json.dumps({"sea/a.bin": digest(text)}))


def test_every_pinned_file_is_ignored_by_git_and_each_table_is_loaded_by_the_game():
    names = [name for name, _, _ in fetch_tables.pinned(True)]
    assert len(names) == len(set(names))
    paths = [f"data/{name}" for name in names]
    ignored = subprocess.run(["git", "check-ignore", "--no-index", *paths], cwd=ROOT,
                             capture_output=True, text=True, check=False).stdout.split()
    assert ignored == paths
    tracked = subprocess.run(["git", "ls-files", *paths], cwd=ROOT,
                             capture_output=True, text=True, check=True).stdout
    assert tracked == ""
    listed = (fetch_tables.DATA / "fetched_tables.txt").read_text().splitlines()
    tables = {name for name, _, _ in fetch_tables.pinned(False)}
    assert tables <= set(listed)


def test_the_local_files_match_their_pins():
    survey_packs.revision(fetch_tables.SOURCE)
    fetch_tables.check(with_records=True)


def test_a_fetch_takes_the_cache_first_and_saves_what_it_replaces(place, monkeypatch):
    data, source, cache = place
    monkeypatch.setattr(survey_packs, "fetch", lambda *_: pytest.fail("nothing to download"))
    fetch_tables.fetch(True, data, source, cache)
    assert not cache.exists()
    pin(source, b"two")
    fetch_tables.put(b"two", cache / digest(b"two")["sha256"])
    fetch_tables.fetch(False, data, source, cache)
    assert (data / "sea/a.bin").read_bytes() == b"two"
    assert (cache / digest(b"one")["sha256"]).read_bytes() == b"one"


def test_a_damaged_cache_entry_is_downloaded_again(place, monkeypatch):
    data, source, cache = place
    pin(source, b"two")
    (data / "sea/log.gz").unlink()
    fetch_tables.put(b"tw", cache / digest(b"two")["sha256"])

    def download(commit, folders, targets):
        assert (commit, folders) == ("0" * 40, None)
        [(prefix, (local, pins))] = targets.items()
        assert prefix == "" and set(pins) == {"tables/sea/a.bin", "sources/sea/log.gz"}
        fetch_tables.put(b"two", local / "tables/sea/a.bin")
        fetch_tables.put(b"log", local / "sources/sea/log.gz")

    monkeypatch.setattr(survey_packs, "fetch", download)
    fetch_tables.fetch(True, data, source, cache)
    fetch_tables.check(True, data, source)
    assert (cache / digest(b"two")["sha256"]).read_bytes() == b"two"


def test_a_failed_download_leaves_the_files_alone(place, monkeypatch):
    data, source, cache = place
    pin(source, b"two")

    def download(*_):
        raise ValueError("Pack differs from its pin")

    monkeypatch.setattr(survey_packs, "fetch", download)
    with pytest.raises(ValueError, match="differs"):
        fetch_tables.fetch(False, data, source, cache)
    assert (data / "sea/a.bin").read_bytes() == b"one"


def test_a_new_bake_is_pinned_and_copied_to_the_data_repository(place, tmp_path):
    data, source, _ = place
    (data / "sea/a.bin").write_bytes(b"new bake")
    (data / "sea/log.gz").unlink()
    with pytest.raises(ValueError, match="sea/a.bin"):
        fetch_tables.check(False, data, source)
    before = json.loads((source / "records.json").read_bytes())
    fetch_tables.write_pins(data, source)
    fetch_tables.check(False, data, source)
    assert json.loads((source / "records.json").read_bytes()) == before
    clone = tmp_path / "clone"
    with pytest.raises(ValueError, match="not a checkout"):
        fetch_tables.copy_to(clone, data, source)
    (clone / ".git").mkdir(parents=True)
    fetch_tables.copy_to(clone, data, source)
    assert (clone / "tables/sea/a.bin").read_bytes() == b"new bake"
    assert not (clone / "sources").exists()
