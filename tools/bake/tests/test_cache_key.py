"""The baked-tiles cache key hashes the tile bake's own code and inputs, and nothing else."""

import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

import pytest

from timefly_bake import cache_key, tile_bake

PACKAGE_DIR = Path(cache_key.__file__).parent
TILE_MODULES = ["__init__", "etopo", "formats", "koppen", "log", "tile_bake", "tiles"]


def test_tile_bake_closure_is_the_tile_modules():
    assert cache_key.closure("tile_bake") == TILE_MODULES


def test_closure_covers_every_module_the_tile_bake_loads():
    # Runtime imports must be a subset of the source scan; a miss would let stale tiles through.
    code = (
        "import sys, timefly_bake.tile_bake\n"
        "print(' '.join(sorted(m.split('.', 1)[1] for m in sys.modules"
        " if m.startswith('timefly_bake.'))))"
    )
    loaded = subprocess.run([sys.executable, "-c", code], check=True, capture_output=True, text=True)
    assert set(loaded.stdout.split()) <= set(cache_key.closure("tile_bake"))


def test_tiles_preset_names_the_raw_files_the_bake_reads():
    prefix, module, raw = cache_key.PRESETS["tiles"]
    assert (prefix, module) == ("baked-tiles", "tile_bake")
    assert raw == (tile_bake.ETOPO_RAW, tile_bake.KOPPEN_RAW)


def test_globe_and_climate_presets_skip_the_scripts_beside_the_package():
    # tools/bake/airports.py edits rebaked the globe from raw data (2026-12-17).
    for preset in ("globe", "climate"):
        prefix, module, _ = cache_key.PRESETS[preset]
        assert (prefix, module) == (f"baked-{preset}", "cli")
        assert "airports" not in cache_key.closure(module)


def test_globe_preset_hashes_every_raw_file_but_the_tiles(tree):
    pkg, sources = tree
    extra = (pkg.parent / "pyproject.toml",)
    raw = cache_key.PRESETS["globe"][2]
    lines = cache_key.digest("cli", raw, pkg, sources, extra)[1]
    assert any("sources.json[other/o.zip]" in line for line in lines)
    data = json.loads(sources.read_text())
    data["files"].append({"path": tile_bake.ETOPO_RAW, "url": "u", "sha256": "f" * 64, "bytes": 4})
    sources.write_text(json.dumps(data))
    before = cache_key.digest("cli", raw, pkg, sources, extra)[0]
    data["files"][-1]["sha256"] = "0" * 64
    sources.write_text(json.dumps(data))
    assert cache_key.digest("cli", raw, pkg, sources, extra)[0] == before


def test_climate_preset_follows_its_range_read_entry(tree):
    pkg, sources = tree
    data = json.loads(sources.read_text())
    data["range_read"] = [{"name": "beyer2020", "url": "u", "variables_sha256": {"t": "1"}}]
    sources.write_text(json.dumps(data))
    def key():
        return cache_key.digest("cli", (), pkg, sources, (), ("beyer2020",))[0]

    before = key()
    data["range_read"][0]["variables_sha256"]["t"] = "2"
    sources.write_text(json.dumps(data))
    assert key() != before
    with pytest.raises(KeyError, match="range_read"):
        cache_key.digest("cli", (), pkg, sources, (), ("missing",))


@pytest.mark.parametrize("preset", ["globe", "climate"])
def test_script_prints_the_globe_and_climate_keys(preset):
    script = PACKAGE_DIR / "cache_key.py"
    out = subprocess.run(
        [sys.executable, "-I", str(script), preset], check=True, capture_output=True, text=True, cwd="/"
    )
    assert re.fullmatch(rf"baked-{preset}-[0-9a-f]{{64}}\n", out.stdout)
    assert "timefly_bake/cli.py" in out.stderr and "airports" not in out.stderr


def test_cli_dispatches_tiles_to_tile_bake(monkeypatch):
    from timefly_bake import cli

    seen = []
    monkeypatch.setattr(tile_bake, "main", lambda argv: seen.append(argv) or 0)
    assert cli.main(["tiles", "--raw", "r", "--out", "o"]) == 0
    assert seen == [["--raw", "r", "--out", "o"]]


@pytest.fixture
def tree(tmp_path):
    """A copy of the package, pyproject, lock and a two-entry sources.json."""
    pkg = tmp_path / "bake" / "timefly_bake"
    shutil.copytree(PACKAGE_DIR, pkg, ignore=shutil.ignore_patterns("__pycache__"))
    (tmp_path / "bake" / "pyproject.toml").write_text("[project]\n")
    (tmp_path / "bake" / "uv.lock").write_text("lock\n")
    sources = tmp_path / "sources.json"
    files = [
        {"path": "etopo/e.nc", "url": "u1", "sha256": "a" * 64, "bytes": 1},
        {"path": "other/o.zip", "url": "u2", "sha256": "b" * 64, "bytes": 2},
    ]
    sources.write_text(json.dumps({"files": files}))
    return pkg, sources


def _key(pkg, sources):
    extra = (pkg.parent / "pyproject.toml", pkg.parent / "uv.lock")
    return cache_key.digest("tile_bake", ("etopo/e.nc",), pkg, sources, extra)[0]


def test_key_ignores_other_bakers_and_other_sources(tree):
    pkg, sources = tree
    before = _key(pkg, sources)
    (pkg / "landuse.py").write_text((pkg / "landuse.py").read_text() + "\n# changed\n")
    (pkg / "cli.py").write_text((pkg / "cli.py").read_text() + "\n# changed\n")
    data = json.loads(sources.read_text())
    data["files"][1]["sha256"] = "c" * 64
    data["files"].append({"path": "new/n.zip", "url": "u3", "sha256": "d" * 64, "bytes": 3})
    sources.write_text(json.dumps(data))
    assert _key(pkg, sources) == before


@pytest.mark.parametrize("module", ["tile_bake", "tiles", "etopo", "koppen", "formats", "log"])
def test_key_follows_the_tile_modules(tree, module):
    pkg, sources = tree
    before = _key(pkg, sources)
    path = pkg / f"{module}.py"
    path.write_text(path.read_text() + "\n# changed\n")
    assert _key(pkg, sources) != before


def test_key_follows_the_lock_and_the_pinned_raw_files(tree):
    pkg, sources = tree
    before = _key(pkg, sources)
    (pkg.parent / "uv.lock").write_text("lock 2\n")
    after_lock = _key(pkg, sources)
    assert after_lock != before
    data = json.loads(sources.read_text())
    data["files"][0]["sha256"] = "e" * 64
    sources.write_text(json.dumps(data))
    assert _key(pkg, sources) != after_lock


def test_key_follows_a_new_import_even_inside_a_function(tree):
    pkg, sources = tree
    before = _key(pkg, sources)
    tiles = pkg / "tiles.py"
    tiles.write_text(tiles.read_text() + "\n\ndef _late():\n    from timefly_bake import sealevel\n")
    assert "sealevel" in cache_key.closure("tile_bake", pkg)
    after = _key(pkg, sources)
    assert after != before
    sealevel = pkg / "sealevel.py"
    sealevel.write_text(sealevel.read_text() + "\n# changed\n")
    assert _key(pkg, sources) != after


def test_missing_raw_entry_is_an_error(tree):
    pkg, sources = tree
    with pytest.raises(KeyError, match="koppen"):
        cache_key.digest("tile_bake", ("koppen/k.zip",), pkg, sources, ())


def test_script_prints_the_key_with_the_system_python_rules():
    # As CI runs it: isolated mode, from another directory, standard library only.
    script = PACKAGE_DIR / "cache_key.py"
    out = subprocess.run(
        [sys.executable, "-I", str(script), "tiles"], check=True, capture_output=True, text=True, cwd="/"
    )
    assert re.fullmatch(r"baked-tiles-[0-9a-f]{64}\n", out.stdout)
    assert "timefly_bake/tiles.py" in out.stderr and "sources.json[koppen/" in out.stderr
    assert "cli.py" not in out.stderr
