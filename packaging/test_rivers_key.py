"""What the key of the site's ready rivers counts, and what it leaves out."""

import re
import subprocess
import sys

import pytest

import rivers_key


@pytest.fixture(scope="module")
def counted():
    return rivers_key.inputs()


def names(lines):
    """The files and tables among a key's lines."""
    return {line.split("\t")[1] if "\t" in line else line.split(" ")[0] for line in lines}


def test_the_key_counts_the_pass_its_data_and_the_bakes(counted):
    assert {
        "crates/timefly_core/src/hydrology/pass.rs",
        "crates/timefly_core/src/region/coarse/recent.rs",
        "crates/timefly_core/src/deep_time.rs",
        "crates/timefly_worldgen/src/pass.rs",
        "crates/timefly_shell/src/hydro/job.rs",
        "crates/timefly_shell/src/hydro/climate.rs",
        "crates/timefly_shell/src/region/tiles.rs",
        "crates/timefly/examples/stop_passes/mod.rs",
        "data/hydrology/rivers_past.json",
        "data/hydrology/rivers_hybrid.json",  # kept in Time Fly Data
        "Cargo.lock",
    } <= names(counted)
    assert [line.rsplit("-", 1)[0] for line in counted[-3:]] == [
        "baked-globe", "baked-tiles", "baked-climate"]


def test_the_key_leaves_out_what_the_pass_never_sees(counted):
    apart = ("landmarks", "settlement", "fauna", "culture", "vegetation")
    for name in names(counted):
        assert not name.startswith(tuple(f"crates/timefly_core/src/{m}" for m in apart)), name
        assert not name.startswith(tuple(f"data/{m}/" for m in (*apart, "buildings"))), name
        assert not name.endswith(".md"), name


def test_every_table_the_pass_may_read_is_counted(counted):
    """Each one its sources name, so that none is read from a place the key doesn't know."""
    here = names(counted)
    production = rivers_key._architecture().production
    core = [rivers_key.ROOT / name for name in here if name.endswith(".rs")]
    tables = {
        f"data/{path}"
        for source in core
        for path in re.findall(
            r'packed_(?:bytes|text)!\s*\(\s*"([^"]+)"', production(source))
    }
    assert tables and tables <= here


def test_a_change_to_a_file_or_a_pin_makes_another_key(counted):
    key = rivers_key.key(counted)
    for i in (0, len(counted) // 2, -1):
        changed = [*counted]
        changed[i] += "0"
        assert rivers_key.key(changed) != key
    assert rivers_key.key([*counted]) == key


def test_modules_are_followed_through_each_other():
    rules = {"hydrology": {"region"}, "region": {"geo"}, "geo": set(), "works": {"hydrology"}}
    assert rivers_key.reached(rules) == ["geo", "hydrology", "region"]


def test_a_named_module_that_is_no_file_is_refused(tmp_path):
    source = tmp_path / "a.rs"
    source.write_text("use timefly::hydro::job::{HydroInputs, run_parallel};\n")
    assert rivers_key.named_modules("timefly", [source]) == ["crates/timefly_shell/src/hydro/job"]
    source.write_text("use timefly::nowhere::thing;\n")
    with pytest.raises(ValueError, match="nowhere"):
        rivers_key.named_modules("timefly", [source])


def test_a_path_that_git_does_not_know_is_refused():
    with pytest.raises(FileNotFoundError, match="not committed"):
        rivers_key.committed(["Cargo.lock", "data/nothing-here"])


def test_the_key_is_what_the_site_build_asks_for():
    script = rivers_key.ROOT / "packaging/rivers_key.py"
    out = subprocess.run([sys.executable, script], check=True, capture_output=True,
                         text=True).stdout
    assert out == rivers_key.key(rivers_key.inputs()) + "\n"
