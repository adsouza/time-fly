"""Pin native on-demand downloads.

Run on a staged Pages or full Linux assets tree after stage_railways.py.
Only the terrain manifest needs a pin: it authenticates every grid.
Survey packs have independent pins in the data repository.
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
from pathlib import Path

PINS = Path(__file__).resolve().parents[1] / "data/native_downloads.json"


@traced
def pins(assets: Path) -> str:
    index = (assets / "railways/index.bin").read_bytes()
    paths = ["data/tiles/manifest.json"]
    paths.extend(f"railways/{i}.rail" for i, used in enumerate(index) if used)
    lines = []
    for path in paths:
        data = (assets / path).read_bytes()
        entry = {"bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}
        lines.append(f'  "{path}": {json.dumps(entry)}')
    return "{\n" + ",\n".join(lines) + "\n}\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("assets", type=Path)
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    expected = pins(args.assets)
    if args.write:
        PINS.write_text(expected)
    elif PINS.read_text() != expected:
        parser.error("Native download pins differ. Verify the bake and rerun with --write.")
