"""Fetch only the pinned modern survey directories for offline installs and tests."""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import argparse
import json
from pathlib import Path

from check_survey_bundles import DATA, LAYERS
import survey_packs

SOURCE = DATA / "modern"
PINS = SOURCE / "packs.json"
MODERN = {
    name: (index_dir, ext, count)
    for name, index_dir, ext, count in LAYERS
    if name.startswith("modern-")
}


@traced
def paths():
    for directory, (index_dir, extension, per_pack) in MODERN.items():
        index = json.loads((DATA / index_dir / "index.json").read_bytes())
        for i in range((len(index) + per_pack - 1) // per_pack):
            yield f"{directory}/{i}.{extension}"


@traced
def revision():
    return survey_packs.revision(SOURCE)


@traced
def load_pins():
    return survey_packs.load_pins(PINS, paths())


@traced
def check(assets):
    survey_packs.check(assets, load_pins())


@traced
def fetch(assets):
    survey_packs.fetch(revision(), MODERN, {"": (assets, load_pins())})


@traced
def fetch_exactly(assets):
    """As `fetch`, and then deletes every other pack, which another version of the map left."""
    fetch(assets)
    survey_packs.remove_unpinned(assets, load_pins())


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("assets", type=Path)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--check", action="store_true")
    modes.add_argument("--write-pins", action="store_true")
    modes.add_argument(
        "--exact", action="store_true", help="fetch, and delete packs that the pins don't name"
    )
    args = parser.parse_args()
    if args.write_pins:
        survey_packs.write_pins(PINS, args.assets, paths())
    elif args.check:
        check(args.assets)
    elif args.exact:
        fetch_exactly(args.assets)
    else:
        fetch(args.assets)
