"""Fetch only the pinned modern survey directories for offline installs and tests."""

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


def paths():
    for directory, (index_dir, extension, per_pack) in MODERN.items():
        index = json.loads((DATA / index_dir / "index.json").read_bytes())
        for i in range((len(index) + per_pack - 1) // per_pack):
            yield f"{directory}/{i}.{extension}"


def revision():
    return survey_packs.revision(SOURCE)


def load_pins():
    return survey_packs.load_pins(PINS, paths())


def check(assets):
    survey_packs.check(assets, load_pins())


def fetch(assets):
    survey_packs.fetch(revision(), MODERN, {"": (assets, load_pins())})


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("assets", type=Path)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--check", action="store_true")
    modes.add_argument("--write-pins", action="store_true")
    args = parser.parse_args()
    if args.write_pins:
        survey_packs.write_pins(PINS, args.assets, paths())
    elif args.check:
        check(args.assets)
    else:
        fetch(args.assets)
