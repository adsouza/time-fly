"""Copy the active tile bake into a Linux package or Pages build."""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import hashlib
import json
from pathlib import Path
import re
import sys

source, dest = map(Path, sys.argv[1:])
manifest = (source / "manifest.json").read_bytes()
data = json.loads(manifest)
dest.mkdir(parents=True, exist_ok=True)
manifest_dest = dest / "manifest.json"
if data["version"] == 2:
    generation = data["generation"]
    if not re.fullmatch(r"[0-9a-f]{64}", generation):
        sys.exit("invalid tile generation")
    source, dest = source / generation, dest / generation
    dest.mkdir(exist_ok=True)
elif data["version"] != 1:
    sys.exit("unsupported tile manifest version")


@traced
def copy(name, entry):
    payload = (source / name).read_bytes()
    if len(payload) != entry["bytes"]:
        sys.exit(f"{name}: size differs from the tile manifest")
    if hashlib.sha256(payload).hexdigest() != entry["sha256"]:
        sys.exit(f"{name}: sha256 differs from the tile manifest")
    (dest / name).write_bytes(payload)
    (dest / name).chmod(0o644)


if not data.get("tiles"):
    sys.exit("tile manifest lists no tiles")
if not data.get("overview"):
    sys.exit("tile manifest lists no overview")
copy("overview.tfgrid", data["overview"])
for tile in data["tiles"]:
    row, col = int(tile["row"]), int(tile["col"])
    if not (0 <= row < 36 and 0 <= col < 72):
        sys.exit(f"tile outside the tile map: {row}, {col}")
    copy(f"r{row:02}c{col:02}.tfgrid", tile)
manifest_dest.write_bytes(manifest)
print(len(data["tiles"]))
