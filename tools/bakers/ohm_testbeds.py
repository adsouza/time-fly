"""Source identities of reviewed synthetic features in the pinned OHM snapshots."""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import subprocess
from pathlib import Path

TEST_IDS = Path(__file__).resolve().parents[2] / "data/ohm-test-features.ids"
_REVIEWED = frozenset(TEST_IDS.read_text().splitlines())


@traced
def is_test_feature(source_id, tags):
    return source_id in _REVIEWED or tags.get("testbed") == "yes"


@traced
def historical_extract(planet, filters, out, *, references=True):
    """Drop test objects before any layer resolves relations, dates or geometry."""
    raw = out.with_suffix(".raw.pbf")
    options = [] if references else ["-R"]
    subprocess.run(
        ["osmium", "tags-filter", *options, planet, *filters, "-o", raw], check=True
    )
    tagged = out.with_suffix(".testbed.pbf")
    subprocess.run(
        ["osmium", "tags-filter", "-R", raw, "nwr/testbed=yes", "-o", tagged],
        check=True,
    )
    subprocess.run(
        ["osmium", "removeid", raw, "-i", TEST_IDS, "-I", tagged, "-o", out],
        check=True,
    )
    raw.unlink()
    tagged.unlink()
