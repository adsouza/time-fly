"""Copy the recorded sounds (crates/timefly/assets/sounds) into a Linux package.

Usage: stage_sounds.py LEDGER SOURCE DEST

LEDGER is data/sounds/manifest.json, which names every file the game plays; anything else in
SOURCE is left out. Fails, copying nothing, when the ledger is unreadable or empty, or a file in
it is missing or not Ogg. A game without its sounds still runs, silently, so this is the check that
every package carries them. Prints the number of files staged.
"""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import argparse
import json
from pathlib import Path, PurePosixPath
import shutil
import sys

OGG = b"OggS"

p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
p.add_argument("ledger", type=Path)
p.add_argument("source", type=Path)
p.add_argument("dest", type=Path)
args = p.parse_args()


@traced
def die(message):
    sys.exit(f"stage_sounds.py: {message}")


try:
    files = [entry["file"] for entry in json.loads(args.ledger.read_bytes())["sounds"]]
except (OSError, ValueError, KeyError, TypeError) as exc:
    die(f"no usable ledger of sounds in {args.ledger}: {exc!r}")
if not files:
    die(f"{args.ledger} lists no sounds")
for name in files:
    path = PurePosixPath(name)
    if path.is_absolute() or ".." in path.parts:
        die(f"bad file name in the ledger: {name!r}")
    try:
        with (args.source / path).open("rb") as f:
            magic = f.read(len(OGG))
    except OSError as exc:
        die(f"a sound is missing: {exc}")
    if magic != OGG:
        die(f"not an Ogg file: {args.source / path}")

for name in files:
    out = args.dest / name
    out.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(args.source / name, out)
print(len(files))
