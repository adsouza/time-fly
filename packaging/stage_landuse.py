"""Copy the land-use bake (`timefly-bake landuse`, committed in crates/timefly/assets/landuse)
into a Linux package or Pages build.

Usage: stage_landuse.py SOURCE DEST [--expect-steps N]

Copies the manifest and every step it lists, each checked against the manifest's size and
SHA-256 and its header (a 0.25-degree lat-lon grid of four u8 channels); anything else in SOURCE
is left out. Fails, copying nothing, when the manifest is missing or unreadable, a listed step is
missing or differs from its entry, or the manifest lists other than N steps (default: the 33
steps baked from HYDE 3.3, ruling R21). A build without them would still run with every region
natural (`LandUse::fetch`), so this is the check that every shipped build carries them. Prints
the number of steps staged.
"""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import argparse
import hashlib
import json
import math
from pathlib import Path
import shutil
import struct
import sys

# The HYDE 3.3 steps baked: D6's 33 less 2000 CE, plus 1850 CE. (Without 2000 the 1991 stop reads
# 56% of the way from 1950 to 2023, a straight line where HYDE has a step of its own; 1800 and 1850 CE
# for the 1857 stop, 1200-1400 CE for the medieval stops, 1700 CE for the 1655 stop, 2026-12-22;
# ruling R21). tools/bake/tests/test_stage_landuse.py ties them to the committed bake.
SHIPPED_STEPS = 33
CHANNELS = ["density", "cropland", "grazing", "built"]
CELLS_PER_DEG = 4
GRID_HEADER = struct.Struct("<8sBBBBIII")
LATLON, U8 = 1, 3

p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
p.add_argument("source", type=Path)
p.add_argument("dest", type=Path)
p.add_argument("--expect-steps", type=int, default=SHIPPED_STEPS)
args = p.parse_args()
source, dest = args.source, args.dest


@traced
def die(message):
    sys.exit(f"stage_landuse.py: {message}")


try:
    manifest = (source / "manifest.json").read_bytes()
    data = json.loads(manifest)
except (OSError, ValueError) as exc:
    die(f"no usable land-use manifest in {source} (run timefly-bake landuse): {exc}")
if type(data.get("version")) is not int or data["version"] != 1:
    die(f"unsupported land-use manifest version {data.get('version')!r}")
if data.get("cells_per_deg") != CELLS_PER_DEG or data.get("channels") != CHANNELS:
    die("unsupported land-use grid resolution or channels")
steps = data.get("steps") or []
if args.expect_steps < 1 or len(steps) != args.expect_steps:
    die(f"land-use manifest lists {len(steps)} steps, expected {args.expect_steps}")

ages = [s.get("age_years") for s in steps]
if any(type(a) not in (int, float) or not math.isfinite(a) or a < 0 for a in ages):
    die("invalid land-use ages")
if len(set(ages)) != len(ages):
    die("land-use ages repeat")

width, height = 360 * CELLS_PER_DEG, 180 * CELLS_PER_DEG
for entry in steps:
    name, size, sha = entry.get("file"), entry.get("bytes"), entry.get("sha256")
    if not isinstance(name, str) or not name or "/" in name or "\\" in name or name[0] == ".":
        die(f"invalid land-use step name {name!r}")
    if not isinstance(sha, str) or len(sha) != 64 or any(c not in "0123456789abcdef" for c in sha):
        die(f"{name}: invalid sha256")
    try:
        blob = (source / name).read_bytes()
    except OSError as exc:
        die(f"{name}: {exc}")
    if type(size) is not int or len(blob) != size:
        die(f"{name}: {len(blob)} bytes, the manifest says {size}")
    if hashlib.sha256(blob).hexdigest() != sha:
        die(f"{name}: sha256 differs from the land-use manifest")
    if len(blob) <= GRID_HEADER.size or GRID_HEADER.unpack_from(blob) != (
        b"TFGRID01",
        LATLON,
        U8,
        4,
        0,
        width,
        height,
        len(blob) - GRID_HEADER.size,
    ):
        die(f"{name}: not a {width} x {height} four-channel u8 land-use grid")

dest.mkdir(parents=True, exist_ok=True)
for entry in steps:
    shutil.copyfile(source / entry["file"], dest / entry["file"])
    (dest / entry["file"]).chmod(0o644)
(dest / "manifest.json").write_bytes(manifest)
(dest / "manifest.json").chmod(0o644)
print(len(steps))
