"""Fetch only the pinned modern survey directories for offline installs and tests."""

import argparse
import json
from pathlib import Path
import re
import subprocess
import tempfile

from check_survey_bundles import DATA, LAYERS
from fetch_osm_history import digest

SOURCE = DATA / "modern"
PINS = SOURCE / "packs.json"
REPO = "https://github.com/adsouza/time-fly-data.git"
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
    value = (SOURCE / "revision.txt").read_text().strip()
    if not re.fullmatch("[0-9a-f]{40}", value):
        raise ValueError("Expected a full Git commit for modern surveys")
    return value


def load_pins():
    pins = json.loads(PINS.read_bytes())
    if set(paths()) != pins.keys():
        raise ValueError("Modern download pins do not match the pack indexes")
    return pins


def check(assets):
    pins = load_pins()
    for name in paths():
        path = assets / name
        if path.is_symlink() or not path.is_file():
            raise ValueError(f"Missing or invalid modern pack: {name}")
        if digest(path.read_bytes()) != pins[name]:
            raise ValueError(f"Modern pack differs from its pin: {name}")


def fetch(assets):
    commit = revision()
    assets.mkdir(parents=True, exist_ok=True)
    # A full archive would also download all the historical OSM packs. Fetch only
    # the three modern directories, then verify the entire set before installing.
    with tempfile.TemporaryDirectory(dir=assets) as work:
        root = Path(work)

        def git(*args):
            subprocess.run(["git", *args], cwd=root, check=True, timeout=300)

        git("init", "-q")
        git("remote", "add", "origin", REPO)
        git("fetch", "--no-tags", "--depth=1", "--filter=blob:none", "origin", commit)
        # Switching the tree with sparse checkout batches the missing blobs.
        # A path checkout can issue a separate request for each individual file.
        git("sparse-checkout", "set", "--cone", *MODERN)
        git("checkout", "-q", "--detach", commit)
        check(root)
        for name in paths():
            path = assets / name
            path.parent.mkdir(exist_ok=True)
            (root / name).replace(path)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("assets", type=Path)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--check", action="store_true")
    modes.add_argument("--write-pins", action="store_true")
    args = parser.parse_args()
    if args.write_pins:
        entries = [
            f'  "{p}": {json.dumps(digest((args.assets / p).read_bytes()))}'
            for p in paths()
        ]
        PINS.write_text("{\n" + ",\n".join(entries) + "\n}\n")
    elif args.check:
        check(args.assets)
    else:
        fetch(args.assets)
