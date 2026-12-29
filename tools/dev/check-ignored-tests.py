#!/usr/bin/env python3
"""Fail on an `#[ignore]`d Rust test that nothing runs and nothing explains.

A test that no workflow runs can break without anyone noticing. Each must be one of these:

- a real-data test on a list of tools/dev/real-data-tests.sh (its own `check` keeps those);
- a GPU test ("needs a GPU adapter"), which ci.yml runs on software Vulkan;
- a tool whose reason says so: it times, prints, or writes files;
- on RUN_BY below, with where it runs.

    python3 tools/dev/check-ignored-tests.py [ROOT]
"""

import re
import sys
from pathlib import Path

# (file under crates/, test): where it runs.
RUN_BY = {
    ("timefly_shell/src/downloads/ahead/tests.rs", "every_pack_downloads_in_one_go"): "by hand, as it downloads about 152 MB",
    ("timefly_shell/src/downloads/tests.rs", "buildings_then_offline"): "ci.yml, when a survey changes",
    ("timefly_shell/src/downloads/tests.rs", "pages_then_offline"): "proptest.yml, nightly",
    ("timefly_shell/src/tables/native.rs", "cold_start_then_offline"): "proptest.yml, nightly",
    ("timefly_shell/src/tables/native.rs", "the_data_repository_has_every_table_it_keeps"): "proptest.yml, nightly",
    ("timefly_shell/src/updates/tests.rs", "github_answers"): "proptest.yml, nightly",
    ("timefly/tests/region_bench.rs", "the_plants_line_survives_a_busy_compute_pool"): "proptest.yml, nightly",
    ("timefly_shell/src/railways.rs", "shipped_network_spans_six_continents_and_both_eras"): "ci.yml, with the railway bake",
    ("timefly_settlement/src/survey.rs", "dated_osm_adds_a_chapel_and_a_road_only_during_their_intervals"): "ci.yml, when a survey changes",
    ("timefly_railways/src/newer_tiles_tests.rs", "installed_games_can_read_newer_railways"): "map-data.yml, on data for installed games",
    ("timefly_settlement/src/survey/newer_packs_tests.rs", "installed_games_can_read_newer_packs"): "map-data.yml, on data for installed games",
    ("timefly/tests/shader_compile.rs", "dump_composed_wgsl"): "tools/dev/tint-check.sh",
    ("timefly_core/src/globe/plate_lod/tests.rs", "patch_counts_on_the_real_plates"): "by hand, on a bake's plates",
}
EXPLAINED = re.compile(r"timing|prints |writes |regenerates |needs a GPU adapter")
IGNORE = re.compile(r'^\s*#\[ignore(?:\s*=\s*"((?:[^"\\]|\\.)*)")?\s*\]', re.M | re.S)
FN = re.compile(r"\bfn (\w+)")


def ignored(root):
    """Each ignored test: its file under crates/, its name and its reason."""
    for path in sorted((root / "crates").glob("*/*/**/*.rs")):
        text = path.read_text(encoding="utf-8")
        for m in IGNORE.finditer(text):
            name = FN.search(text, m.end()).group(1)
            yield path.relative_to(root / "crates").as_posix(), name, m.group(1) or ""


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[2]
    lists = (root / "tools/dev/real-data-tests.sh").read_text(encoding="utf-8")
    real_data = set(re.findall(r'^  "\w+ \w+ (\w+)"$', lists, re.M))
    tests = list(ignored(root))
    bad = [
        f"{file}: {name} is ignored, and nothing says where it runs ({reason or 'no reason given'})"
        for file, name, reason in tests
        if (file, name) not in RUN_BY and name not in real_data and not EXPLAINED.search(reason)
    ]
    found = {(file, name) for file, name, _ in tests}
    bad += [f"{file}: RUN_BY names {name}, not an ignored test there" for file, name in RUN_BY if (file, name) not in found]
    print("\n".join(bad) or f"{len(tests)} ignored tests, each accounted for")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
