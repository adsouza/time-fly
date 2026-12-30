"""Stage the mandatory world tables for Pages or an offline desktop install.

Usage: stage_tables.py [--web] DATA DEST

Copies every table `DATA/fetched_tables.txt` lists (paths under DATA) to the same path under
DEST, which the game reads as `assets/tables/` (crates/timefly_shell/src/tables.rs). With --web
each is compressed to PATH.z, a zlib stream, as the browser asks for it: Pages counts a site's files
as they lie there, and the JSON ones shrink to a quarter. The game checks
each against the size and SHA-256 it was built with (crates/timefly_core/build.rs), so staging
from the same checkout as the build is all it takes. Fails, copying nothing, when the list is
missing or names a missing file or a path outside DATA. Prints the count and total size staged.
"""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import argparse
from pathlib import Path
import shutil
import sys
import zlib
from concurrent.futures import ThreadPoolExecutor

p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
p.add_argument("--web", action="store_true", help="compress each table for the browser")
p.add_argument("data", type=Path)
p.add_argument("dest", type=Path)
args = p.parse_args()


@traced
def die(message):
    sys.exit(f"stage_tables.py: {message}")


@traced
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


@traced
def stage(path):
    """Puts one table in its place; its size there."""
    target = args.dest / (f"{path}.z" if args.web else path)
    target.parent.mkdir(parents=True, exist_ok=True)
    if args.web:
        target.write_bytes(zlib.compress((args.data / path).read_bytes(), 9))
    else:
        shutil.copyfile(args.data / path, target)
    return target.stat().st_size


paths = listed(args.data)
with ThreadPoolExecutor() as pool:
    total = sum(pool.map(stage, paths))
print(f"staged {len(paths)} tables, {total / 1e6:.1f} MB")
