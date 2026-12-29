"""Write the list by which an installed game takes newer map data than its package's.

    python3 packaging/map_data_list.py PACKAGE NEWER OUT [--published LIST]

PACKAGE and NEWER are checkouts of this repository with their tables fetched: at the package's
commit, and at a later one that the data is to come from, which must be on GitHub and stay there.
Writes OUT/list.json, which the game reads as `downloads::map_data::List`, and
OUT/changed-packs.txt, the names of the packs to try with the package's code. For that the changed
tables and their pins are also copied into PACKAGE's data. Writes nothing if the data is the same as in LIST, the
last one published for this package, or without one the same as in the package.

What the game's surveyed streets, railways, buildings, industry, golf courses and power lines are made of comes
from the newer checkout (`NEWER_TABLES`, `PACKS`). Everything else stays as in the package, because
its code or its other files go with it: the borders and districts have their cells, dates and names
compiled in, and the ground, the water and the coasts have to agree with each other.
"""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import argparse
import json
import shutil
import subprocess
from pathlib import Path

from fetch_osm_history import digest

NEWER_TABLES = (
    "buildings/",
    "golf/",
    "industry/",
    "landmarks/ohm/",
    "osm/history/",
    "power/",
    "railways/",
    "roads/",
)
RAILWAYS = "railways"
PACKS = ("historical", "modern", "osm/history", RAILWAYS)
# In `historical`, but the game keeps its package's (BORDERS in downloads/map_data.rs).
BORDERS = ("ohm-political/", "today-districts/")


@traced
def tables(checkout):
    """The pin of each table that the game of `checkout` loads."""
    data = checkout / "data"
    kept_elsewhere = json.loads((data / "tables/packs.json").read_bytes())
    pins = {}
    for line in (data / "fetched_tables.txt").read_text().splitlines():
        path = line.strip()
        if not path or path.startswith("#"):
            continue
        if path in kept_elsewhere:
            pin = kept_elsewhere[path]
            pins[path] = {"bytes": pin["bytes"], "sha256": pin["sha256"], "data_repo": True}
        else:
            pins[path] = {**digest((data / path).read_bytes()), "data_repo": False}
    return pins


@traced
def revision(folder):
    return (folder / "revision.txt").read_text().strip()


@traced
def packs(checkout, folder):
    """The pin of the file that holds the pins of `folder`'s packs, and their commit."""
    source = checkout / "data" / folder
    return {"revision": revision(source), **digest((source / "packs.json").read_bytes())}


@traced
def build(package, newer, commit, date):
    """The list for the game of the checkout `package`. ValueError if `newer` lacks a table."""
    old, new = tables(package), tables(newer)
    chosen = {}
    for path, pin in old.items():
        if path.startswith(NEWER_TABLES):
            if path not in new:
                raise ValueError(f"the newer data has no {path}")
            pin = new[path]
        chosen[path] = pin
    return {
        "commit": commit,
        "date": date,
        "tables_revision": revision(newer / "data/tables"),
        "tables": chosen,
        "packs": {
            folder: packs(newer, folder) for folder in PACKS
        },
    }


@traced
def pins(made):
    """What a game with the list `made` draws, wherever it comes from."""
    return made["tables"], {folder: pin["sha256"] for folder, pin in made["packs"].items()}


@traced
def changed_packs(package, newer):
    """The packs whose content the package doesn't have under their name."""
    for folder in PACKS:
        old, new = (
            json.loads((c / "data" / folder / "packs.json").read_bytes()) for c in (package, newer)
        )
        for name, pin in new.items():
            if old.get(name) != pin and not name.startswith(BORDERS):
                yield f"{RAILWAYS}/{name}" if folder == RAILWAYS else name


@traced
def give_tables(package, newer, paths):
    """Put the tables `paths` of `newer` in `package`, with their pins, which its build checks."""
    pinned = package / "data/tables/packs.json"
    old, new = (json.loads((c / "data/tables/packs.json").read_bytes()) for c in (package, newer))
    for path in paths:
        shutil.copyfile(newer / "data" / path, package / "data" / path)
        old.pop(path, None)
        if path in new:
            old[path] = new[path]
    pinned.write_text(json.dumps(old, indent=1, sort_keys=True) + "\n")


@traced
def write(package, newer, out, commit, date, published=None):
    """Whether there was anything to write."""
    made, own = (build(package, checkout, commit, date) for checkout in (newer, package))
    if pins(made) == pins(published or own):
        return False
    out.mkdir(parents=True, exist_ok=True)
    (out / "list.json").write_text(json.dumps(made, indent=1) + "\n")
    names = sorted(changed_packs(package, newer))
    (out / "changed-packs.txt").write_text("".join(f"{name}\n" for name in names))
    changed = [path for path, pin in made["tables"].items() if pin != own["tables"][path]]
    give_tables(package, newer, changed)
    return True


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("package", type=Path)
    parser.add_argument("newer", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--published", type=Path)
    args = parser.parse_args()
    head = ["git", "-C", args.newer, "show", "-s", "--format=%H%n%cd", "--date=format:%d %B %Y"]
    shown = subprocess.run(head, check=True, capture_output=True, text=True).stdout
    commit, date = shown.splitlines()
    published = args.published and json.loads(args.published.read_bytes())
    written = write(args.package, args.newer, args.out, commit, date.lstrip("0"), published)
    print("wrote a list" if written else "no newer data")


if __name__ == "__main__":
    main()
