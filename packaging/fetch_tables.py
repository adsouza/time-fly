"""Fetch the baked world tables the game loads at startup, from Time Fly Data.

The large tables in `data/fetched_tables.txt` that a script bakes are kept in the data
repository, so a new bake doesn't grow this one's history. This puts each at its usual path
under `data/`, where Git ignores it. `data/tables/packs.json` pins their sizes and hashes at the
commit in `data/tables/revision.txt`. `--with-records` adds the bakes' source records
(`data/tables/records.json`), which the bake tests and the full packages read.

Only missing or outdated files are fetched, from the game's own cache when it has them. A file
that is replaced is kept in that cache under its SHA-256, so an unpublished bake isn't lost.
"""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import argparse
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile

from fetch_osm_history import digest
import survey_packs

DATA = Path(__file__).resolve().parents[1] / "data"
SOURCE = DATA / "tables"
# The tables are at the same paths under `tables/` in the data repository. A record's pin names
# its path there as "source".
TABLES = "packs.json"
RECORDS = "records.json"


@traced
def cache_dir():
    """The game's cache of downloaded tables (`tables::native`), whose files are named by hash."""
    if sys.platform == "darwin":
        base = Path.home() / "Library/Caches"
    elif sys.platform == "win32":
        base = Path(os.environ["LOCALAPPDATA"])
    else:
        base = Path(os.environ.get("XDG_CACHE_HOME") or Path.home() / ".cache")
    return base / "time-fly/tables"


@traced
def manifests(with_records):
    return [TABLES, RECORDS] if with_records else [TABLES]


@traced
def pinned(with_records, source=SOURCE):
    """Each file's path under `data/`, its path in the data repository, and its size and hash."""
    for manifest in manifests(with_records):
        for name, entry in json.loads((source / manifest).read_bytes()).items():
            pin = {"bytes": entry["bytes"], "sha256": entry["sha256"]}
            yield name, entry.get("source", f"tables/{name}"), pin


@traced
def matches(path, pin):
    return (
        path.is_file()
        and path.stat().st_size == pin["bytes"]
        and digest(path.read_bytes()) == pin
    )


@traced
def put(data, path):
    """Write `path` whole or not at all."""
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as tmp:
        tmp.write(data)
    Path(tmp.name).chmod(0o644)
    Path(tmp.name).replace(path)


@traced
def install(new, path, cache):
    """Put `new` at `path`, first saving in the cache a different file that is there."""
    if path.is_file():
        old = path.read_bytes()
        saved = cache / digest(old)["sha256"]
        if not saved.is_file():
            put(old, saved)
        print(f"{path}: replaced; the old file is {saved}")
    put(new, path)


@traced
def fetch(with_records=False, data=DATA, source=SOURCE, cache=None):
    cache = cache or cache_dir()
    wanted = {}
    for name, remote, pin in pinned(with_records, source):
        if matches(data / name, pin):
            continue
        cached = cache / pin["sha256"]
        if matches(cached, pin):
            install(cached.read_bytes(), data / name, cache)
        else:
            wanted[remote] = (name, pin)
    if not wanted:
        return
    size = sum(pin["bytes"] for _, pin in wanted.values())
    print(f"Fetching {size / 1e6:.0f} MB of world tables from Time Fly Data", flush=True)
    # Everything arrives and is verified in the scratch folder before any file is replaced.
    with tempfile.TemporaryDirectory() as work:
        pins = {remote: pin for remote, (_, pin) in wanted.items()}
        survey_packs.fetch(survey_packs.revision(source), None, {"": (Path(work), pins)})
        for remote, (name, pin) in wanted.items():
            new = (Path(work) / remote).read_bytes()
            put(new, cache / pin["sha256"])
            install(new, data / name, cache)


@traced
def check(with_records=False, data=DATA, source=SOURCE):
    survey_packs.check(data, {name: pin for name, _, pin in pinned(with_records, source)})


@traced
def write_pins(data=DATA, source=SOURCE):
    """Pin the files in `data/` as they are now. One that isn't there keeps its pin."""
    for manifest in manifests(True):
        pins = json.loads((source / manifest).read_bytes())
        for name, pin in pins.items():
            path = data / name
            if path.is_file() and not matches(path, {k: pin[k] for k in ("bytes", "sha256")}):
                pin.update(digest(path.read_bytes()))
                print(f"{name}: new pin")
        lines = [f"  {json.dumps(name)}: {json.dumps(pin)}" for name, pin in pins.items()]
        (source / manifest).write_text("{\n" + ",\n".join(lines) + "\n}\n")


@traced
def copy_to(clone, data=DATA, source=SOURCE):
    """Copy the pinned files that differ into a checkout of the data repository."""
    if not (clone / ".git").exists():
        raise ValueError(f"{clone} is not a checkout of the data repository")
    for name, remote, pin in pinned(True, source):
        path, dest = data / name, clone / remote
        if matches(path, pin) and not matches(dest, pin):
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, dest)
            print(dest)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--with-records",
        action="store_true",
        help="also fetch or check the bakes' source records",
    )
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--check", action="store_true", help="only verify the local files")
    modes.add_argument(
        "--write-pins", action="store_true", help="pin the local files after a bake"
    )
    modes.add_argument(
        "--copy-to",
        type=Path,
        metavar="DATA_REPO",
        help="copy newly pinned files into a checkout of time-fly-data",
    )
    args = parser.parse_args()
    if args.write_pins:
        write_pins()
    elif args.copy_to:
        copy_to(args.copy_to)
    elif args.check:
        check(args.with_records)
    else:
        fetch(args.with_records)
