"""packaging/stage_sounds.py: copies the recorded sounds into a Linux package.

A game without its sounds runs on in silence, so nothing but these checks tells that a package
lacks them, or that its sandbox keeps it from the speakers.
"""

from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

import pytest

REPO = Path(__file__).resolve().parents[3]
SCRIPT = REPO / "packaging" / "stage_sounds.py"
ASSETS = REPO / "crates" / "timefly" / "assets"
LEDGER = REPO / "data" / "sounds" / "manifest.json"


def stage(ledger, source, dest):
    return subprocess.run(
        [sys.executable, "-I", str(SCRIPT), str(ledger), str(source), str(dest)],
        capture_output=True,
        text=True,
    )


def fake(root: Path, files: dict[str, bytes], listed) -> tuple[Path, Path]:
    source = root / "sounds"
    for name, blob in files.items():
        (source / name).parent.mkdir(parents=True, exist_ok=True)
        (source / name).write_bytes(blob)
    ledger = root / "manifest.json"
    ledger.write_text(json.dumps({"sounds": [{"file": name} for name in listed]}))
    return ledger, source


def test_stages_every_shipped_sound(tmp_path):
    out = stage(LEDGER, ASSETS / "sounds", tmp_path / "sounds")
    assert out.returncode == 0, out.stderr
    shipped = {p.relative_to(ASSETS / "sounds") for p in (ASSETS / "sounds").rglob("*.ogg")}
    staged = {p.relative_to(tmp_path / "sounds") for p in (tmp_path / "sounds").rglob("*.*")}
    assert staged == shipped
    assert int(out.stdout) == len(shipped)


def test_leaves_out_what_the_ledger_does_not_list(tmp_path):
    ledger, source = fake(tmp_path, {"a/b.ogg": b"OggS1", "a/draft.wav": b"RIFF"}, ["a/b.ogg"])
    out = stage(ledger, source, tmp_path / "out")
    assert out.returncode == 0, out.stderr
    assert [p.name for p in (tmp_path / "out").rglob("*.*")] == ["b.ogg"]


@pytest.mark.parametrize(
    ("files", "listed", "message"),
    [
        ({"a.ogg": b"OggS"}, ["a.ogg", "b.ogg"], "missing"),
        ({"a.ogg": b"RIFF"}, ["a.ogg"], "not an Ogg file"),
        ({"a.ogg": b"OggS"}, [], "lists no sounds"),
        ({"a.ogg": b"OggS"}, ["../a.ogg"], "bad file name"),
    ],
)
def test_a_bad_set_of_sounds_fails_and_copies_nothing(tmp_path, files, listed, message):
    ledger, source = fake(tmp_path, files, listed)
    out = stage(ledger, source, tmp_path / "out")
    assert out.returncode != 0
    assert message in out.stderr
    assert not (tmp_path / "out").exists()


def test_the_linux_packages_carry_every_folder_of_assets_the_game_loads():
    script = (REPO / "packaging" / "linux" / "stage.sh").read_text()
    tracked = subprocess.run(
        ["git", "ls-files", "."], cwd=ASSETS, capture_output=True, text=True, check=True
    ).stdout.splitlines()
    folders = {name.split("/")[0] for name in tracked if "/" in name}
    assert {"sounds", "landmarks", "landuse", "railways"} <= folders
    # The shaders are compiled into the game.
    missing = {f for f in folders - {"shaders"} if f"$assets/{f}" not in script}
    assert not missing, f"stage.sh leaves out assets/{sorted(missing)}"


def test_the_flatpak_may_play_sound():
    manifest = REPO / "packaging" / "flatpak" / "io.github.adsouza.TimeFly.yml"
    assert "\n  - --socket=pulseaudio\n" in manifest.read_text()
