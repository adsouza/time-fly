"""The railway tiles kept in Time Fly Data: their pins, and what a fetch leaves in place."""

import json
from pathlib import Path
import subprocess

import pytest

from fetch_osm_history import digest
import fetch_railways
import survey_packs

ROOT = Path(__file__).resolve().parents[1]
TILES = ROOT / "crates/timefly/assets/railways"


def test_the_pins_are_the_compiled_index_s_tiles_and_git_ignores_them():
    pins = survey_packs.load_pins(fetch_railways.PINS, fetch_railways.paths(TILES))
    survey_packs.revision(fetch_railways.SOURCE)
    paths = [f"{TILES.relative_to(ROOT)}/{name}" for name in pins]
    ignored = subprocess.run(["git", "check-ignore", "--no-index", *paths], cwd=ROOT,
                             capture_output=True, text=True, check=False).stdout.split()
    assert ignored == paths


@pytest.fixture
def place(tmp_path, monkeypatch):
    """A `data/railways/` that pins tiles 1 and 3, and their folder with an older bake in it."""
    source, tiles = tmp_path / "data", tmp_path / "tiles"
    source.mkdir()
    tiles.mkdir()
    (source / "revision.txt").write_text("0" * 40 + "\n")
    pins = {"1.rail": digest(b"one"), "3.rail": digest(b"three")}
    (source / "packs.json").write_text(json.dumps(pins))
    (tiles / "index.bin").write_bytes(bytes([0, 1, 0, 1]))
    for name in ("1.rail", "2.rail", "notes.rail"):
        (tiles / name).write_bytes(b"old")
    monkeypatch.setattr(fetch_railways, "SOURCE", source)
    monkeypatch.setattr(fetch_railways, "PINS", source / "packs.json")
    return tiles, pins


def test_a_fetch_replaces_an_older_bake_and_removes_the_tiles_it_lacks(place, monkeypatch):
    tiles, pins = place

    def download(commit, folders, targets):
        assert (commit, folders) == ("0" * 40, ["railways"])
        assert targets == {"railways": (tiles, pins)}
        (tiles / "1.rail").write_bytes(b"one")
        (tiles / "3.rail").write_bytes(b"three")

    monkeypatch.setattr(survey_packs, "fetch", download)
    fetch_railways.fetch(tiles)
    left = {path.name for path in tiles.iterdir()}
    assert left == {"index.bin", "1.rail", "3.rail", "notes.rail"}
    survey_packs.check(tiles, pins)


def test_a_failed_download_leaves_the_older_bake_alone(place, monkeypatch):
    tiles, _ = place

    def download(*_):
        raise ValueError("Pack differs from its pin")

    monkeypatch.setattr(survey_packs, "fetch", download)
    with pytest.raises(ValueError, match="differs"):
        fetch_railways.fetch(tiles)
    assert (tiles / "2.rail").read_bytes() == b"old"


def test_pins_for_other_tiles_than_the_index_s_are_refused(place):
    tiles, _ = place
    (tiles / "index.bin").write_bytes(bytes([1, 1, 0, 1]))
    with pytest.raises(ValueError, match="do not match"):
        fetch_railways.fetch(tiles)


def web_copies(tmp_path, monkeypatch, files):
    """Have the data repository's `railways-web/` hold `files`."""
    def download(work, commit, folders, targets):
        assert (commit, folders, targets) == ("0" * 40, ["railways-web"], {})
        copies = work / "railways-web"
        copies.mkdir()
        for name, data in files.items():
            (copies / name).write_bytes(data)
        return work

    monkeypatch.setattr(survey_packs, "download", download)
    return tmp_path / "web"


def test_the_browser_s_copies_are_all_fetched(place, tmp_path, monkeypatch):
    tiles, _ = place
    files = {"index.bin": bytes([0, 1, 0, 1]), "1.rail": b"1", "3.rail": b"3"}
    target = web_copies(tmp_path, monkeypatch, files)
    fetch_railways.fetch_web(tiles, target)
    assert {path.name: path.read_bytes() for path in target.iterdir()} == files


@pytest.mark.parametrize("files", [
    {},
    {"index.bin": bytes([0, 1, 0, 1]), "1.rail": b"1"},
    {"index.bin": bytes([0, 1, 0, 2]), "1.rail": b"1", "3.rail": b"3"},
])
def test_the_browser_s_copies_of_another_bake_are_refused(place, tmp_path, monkeypatch, files):
    tiles, _ = place
    target = web_copies(tmp_path, monkeypatch, files)
    with pytest.raises(ValueError, match="railways-web"):
        fetch_railways.fetch_web(tiles, target)
    assert not target.exists()
