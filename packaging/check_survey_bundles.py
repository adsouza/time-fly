"""Verify the staged road, building and industry filenames against the native game's indexes."""

import json
import sys
from pathlib import Path

DATA = Path(__file__).resolve().parents[1] / "data"
# Roads index one bundle per entry. Building and industry bundles hold up to 32 frames
# (FRAMES_PER_PACK in crates/timefly/src/settlement/survey.rs).
LAYERS = (
    ("historical-roads", "roads/historical", "rds", 1),
    ("modern-roads", "roads/modern", "rds", 1),
    ("ohm-buildings", "landmarks/ohm", "ohb", 32),
    ("ohm-industry", "industry/ohm", "ohb", 32),
)


def check(assets):
    for directory, index_dir, extension, per_bundle in LAYERS:
        index = json.loads((DATA / index_dir / "index.json").read_bytes())
        count = (len(index) + per_bundle - 1) // per_bundle
        expected = {f"{number}.{extension}" for number in range(count)}
        actual = {p.name for p in (assets / directory).glob(f"*.{extension}") if p.is_file()}
        if actual != expected:
            missing = sorted(expected - actual)
            extra = sorted(actual - expected)
            raise ValueError(f"{directory}: missing {missing}, unexpected {extra}")


if __name__ == "__main__":
    check(Path(sys.argv[1]))
