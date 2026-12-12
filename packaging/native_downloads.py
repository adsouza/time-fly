"""Pin native on-demand downloads.

Run on a staged Pages or full Linux assets tree after stage_railways.py.
Only the terrain manifest needs a pin: it authenticates every grid.
Use --buildings on the source assets or a full Linux stage for the modern
and OHM building surveys. The separate OSM repository has its own pins.
"""

import argparse
import hashlib
import json
from pathlib import Path

PINS = Path(__file__).resolve().parents[1] / "data/native_downloads.json"
BUILDING_PINS = PINS.with_name("native_buildings.json")


def pins(assets: Path, *, buildings=False) -> str:
    if buildings:
        paths = []
        for layer in ("modern-buildings", "ohm-buildings"):
            count = len(list((assets / layer).glob("*.ohb")))
            if not count:
                raise ValueError(f"Missing building packs in {layer}")
            paths.extend(f"{layer}/{i}.ohb" for i in range(count))
    else:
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
    parser.add_argument("--buildings", action="store_true")
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    target = BUILDING_PINS if args.buildings else PINS
    expected = pins(args.assets, buildings=args.buildings)
    if args.write:
        target.write_text(expected)
    elif target.read_text() != expected:
        parser.error("Native download pins differ. Verify the bake and rerun with --write.")
