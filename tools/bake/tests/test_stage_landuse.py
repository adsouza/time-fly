"""packaging/stage_landuse.py: copies the committed land-use bake into a Pages site or a Linux
package.

The packaged builds must carry every baked HYDE step, or every region stays natural
(``LandUse::fetch``). The stage script is the packaging check: it fails on a missing manifest, on
a step count other than the shipped one, and on a file that doesn't match its manifest entry or
isn't a 0.25° four-channel ``u8`` grid, and it copies only what the manifest lists.
"""

from __future__ import annotations

import hashlib
import json
import subprocess
import sys
from pathlib import Path

import numpy as np

from timefly_bake import formats, landuse

REPO = Path(__file__).resolve().parents[3]
SCRIPT = REPO / "packaging" / "stage_landuse.py"
SHIPPED = REPO / "crates" / "timefly" / "assets" / "landuse"


def stage(source, dest, *extra):
    return subprocess.run(
        [sys.executable, "-I", str(SCRIPT), str(source), str(dest), *extra],
        capture_output=True,
        text=True,
    )


def fake_bake(root: Path, labels, shape=(720, 1440, 4)) -> Path:
    """A land-use folder shaped like `timefly-bake landuse`'s output, with blank grids."""
    root.mkdir(parents=True)
    blob = formats.encode_tfgrid("latlon", np.full(shape, 255, np.uint8))
    steps = []
    for label in labels:
        name = f"l{label}.tfgrid"
        (root / name).write_bytes(blob)
        steps.append(
            {
                "label": label,
                "age_years": landuse.step_age_years(label),
                "file": name,
                "sha256": hashlib.sha256(blob).hexdigest(),
                "bytes": len(blob),
            }
        )
    manifest = {
        "version": 1,
        "cells_per_deg": 4,
        "density_scale": 40.0,
        "channels": ["density", "cropland", "grazing", "built"],
        "steps": steps,
    }
    (root / "manifest.json").write_text(json.dumps(manifest, indent=1) + "\n")
    (root / "notes.txt").write_text("not shipped\n")
    return root


LABELS = ["2000BC", "1000BC", "0AD"]


def test_stages_every_listed_step_and_nothing_else(tmp_path):
    source = fake_bake(tmp_path / "landuse", LABELS)
    out = stage(source, tmp_path / "site" / "landuse", "--expect-steps", "3")
    assert out.returncode == 0, out.stderr
    assert out.stdout.strip() == "3"
    staged = sorted(p.name for p in (tmp_path / "site" / "landuse").iterdir())
    assert staged == ["l0AD.tfgrid", "l1000BC.tfgrid", "l2000BC.tfgrid", "manifest.json"]


def test_fails_without_a_bake(tmp_path):
    out = stage(tmp_path / "missing", tmp_path / "site" / "landuse")
    assert out.returncode != 0
    assert "land-use manifest" in out.stderr
    assert not (tmp_path / "site" / "landuse").exists()


def test_fails_on_another_step_count(tmp_path):
    source = fake_bake(tmp_path / "landuse", LABELS)
    out = stage(source, tmp_path / "site" / "landuse")
    assert out.returncode != 0
    assert "lists 3 steps, expected 33" in out.stderr


def test_fails_on_a_missing_or_altered_step(tmp_path):
    source = fake_bake(tmp_path / "landuse", LABELS)
    (source / "l0AD.tfgrid").unlink()
    out = stage(source, tmp_path / "site" / "landuse", "--expect-steps", "3")
    assert out.returncode != 0 and "l0AD.tfgrid" in out.stderr
    assert not (tmp_path / "site" / "landuse").exists()

    source = fake_bake(tmp_path / "landuse2", LABELS)
    (source / "l0AD.tfgrid").write_bytes((source / "l0AD.tfgrid").read_bytes()[:-1] + b"\0")
    out = stage(source, tmp_path / "site" / "landuse", "--expect-steps", "3")
    assert out.returncode != 0 and "sha256" in out.stderr


def test_fails_on_a_grid_of_the_wrong_shape(tmp_path):
    source = fake_bake(tmp_path / "landuse", LABELS, shape=(8, 16, 4))
    out = stage(source, tmp_path / "site" / "landuse", "--expect-steps", "3")
    assert out.returncode != 0
    assert "1440 x 720" in out.stderr


def test_the_committed_bake_stages(tmp_path):
    """The bake in the repository passes the packaging check, and holds the steps the stops need:
    all the baker knows but 2000 CE. The 1991 stop would read 1950 and 2000; it reads 1950 and 2023
    until HYDE's 2000 files (which only a browser can fetch) are baked."""
    out = stage(SHIPPED, tmp_path / "landuse")
    assert out.returncode == 0, out.stderr
    manifest = json.loads((SHIPPED / "manifest.json").read_text())
    labels = [s["label"] for s in manifest["steps"]]
    missing = {"2000AD"}
    assert labels == [s for s in landuse.STEPS if s not in missing]


def test_the_committed_bake_carries_the_kk09_floor():
    """Every step KK09 covers (1000 BCE to 1850 CE) is floored with its upper-bound scenario, and
    the 1700, 1800 and 1850 steps are then held between 1600 and 1900."""
    manifest = json.loads((SHIPPED / "manifest.json").read_text())
    floor = manifest["clearing_floor"]
    assert floor["scenario"] == "land_use_high"
    assert "PANGAEA.893758" in floor["source"]
    covered = [
        s["label"]
        for s in manifest["steps"]
        if landuse.KK09_FIRST_YEAR - 5 <= landuse.step_year(s["label"]) <= landuse.KK09_LAST_YEAR
    ]
    assert floor["steps"] == covered
    assert covered[0] == "1000BC" and covered[-1] == "1850AD"
    assert manifest["bridge"]["steps"] == ["1700AD", "1800AD", "1850AD"]
    assert manifest["bridge"]["between"] == ["1600AD", "1900AD"]


def test_the_committed_bridge_steps_lie_between_their_neighbours():
    """The 1700, 1800 and 1850 CE steps' cropland and grazing lie between 1600's and 1900's in every
    cell where all three are known, so clearing never dips or overshoots on the way to 1900."""
    manifest = json.loads((SHIPPED / "manifest.json").read_text())
    files = {s["label"]: SHIPPED / s["file"] for s in manifest["steps"]}
    older, younger = (formats.read_tfgrid(files[label])[1] for label in ("1600AD", "1900AD"))
    for label in ("1700AD", "1800AD", "1850AD"):
        _, grid = formats.read_tfgrid(files[label])
        assert (landuse.clamp_between(grid, older, younger) == grid).all(), label
