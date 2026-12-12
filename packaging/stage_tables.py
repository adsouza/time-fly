"""Stage the mandatory world tables for Pages or an offline desktop install.

Usage: stage_tables.py DATA DEST

Copies every table `DATA/fetched_tables.txt` lists (paths under DATA) to the same path under
DEST, which the game serves as `assets/tables/` (crates/timefly/src/tables.rs). The game checks
each against the size and SHA-256 it was built with (crates/timefly_core/build.rs), so staging
from the same checkout as the build is all it takes. Fails, copying nothing, when the list is
missing or names a missing file or a path outside DATA. Prints the count and total size staged.
"""

import argparse
from pathlib import Path
import shutil
import sys

p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
p.add_argument("data", type=Path)
p.add_argument("dest", type=Path)
args = p.parse_args()


def die(message):
    sys.exit(f"stage_tables.py: {message}")


def listed(data):
    try:
        text = (data / "fetched_tables.txt").read_text(encoding="utf-8")
    except OSError as e:
        die(f"reading the table list: {e}")
    paths = [line.strip() for line in text.splitlines()]
    paths = [p for p in paths if p and not p.startswith("#")]
    root = data.resolve()
    for path in paths:
        source = (data / path).resolve()
        if root not in source.parents:
            die(f"{path} is outside {data}")
        if not source.is_file():
            die(f"{path} is missing")
    if len(set(paths)) != len(paths):
        die("a table is listed twice")
    return paths


paths = listed(args.data)
total = 0
for path in paths:
    target = args.dest / path
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(args.data / path, target)
    total += target.stat().st_size
print(f"staged {len(paths)} tables, {total / 1e6:.1f} MB")
