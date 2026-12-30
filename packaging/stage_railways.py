# /// script
# requires-python = ">=3.11"
# dependencies = ["zstandard==0.26.0"]
# ///
"""Stage one Zstandard frame per occupied tile, leaving the shared raw bake intact.

The full Linux package ships them. The browser reads the ones that Time Fly Data keeps in
`railways-web/`, which this script made (data/README.md, "Railway tracks").
"""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import argparse
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import zstandard

from check_railways import check


@traced
def stage(source: Path, target: Path) -> None:
    check(source)
    target.mkdir(parents=True, exist_ok=False)

    def pack(tile):
        raw = tile.read_bytes()
        packed = target / tile.name
        packed.write_bytes(zstandard.ZstdCompressor(level=19).compress(raw))
        if zstandard.ZstdDecompressor().decompress(packed.read_bytes(), allow_extra_data=False) != raw:
            raise ValueError(f"railway round trip failed for {tile.name}")
        return len(raw), packed.stat().st_size

    with ThreadPoolExecutor() as pool:
        sizes = list(pool.map(pack, sorted(source.glob("*.rail"))))
    raw_size, packed_size = map(sum, zip(*sizes, strict=True))
    (target / "index.bin").write_bytes((source / "index.bin").read_bytes())
    print(f"Railway tiles: {raw_size:,} bytes -> {packed_size:,} bytes")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("target", type=Path)
    args = parser.parse_args()
    stage(args.source, args.target)
