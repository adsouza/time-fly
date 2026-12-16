# /// script
# requires-python = ">=3.11"
# dependencies = ["zstandard==0.26.0"]
# ///
"""Stage one Zstandard frame per occupied tile, leaving the shared raw bake intact."""

import argparse
from pathlib import Path

import zstandard

from check_railways import check


def stage(source: Path, target: Path) -> None:
    check(source)
    target.mkdir(parents=True, exist_ok=False)
    compressor = zstandard.ZstdCompressor(level=10)
    decoder = zstandard.ZstdDecompressor()
    raw_size = packed_size = 0
    for tile in sorted(source.glob("*.rail")):
        raw = tile.read_bytes()
        packed = target / tile.name
        packed_size += packed.write_bytes(compressor.compress(raw))
        raw_size += len(raw)
        if decoder.decompress(packed.read_bytes(), allow_extra_data=False) != raw:
            raise ValueError(f"railway round trip failed for {tile.name}")
    (target / "index.bin").write_bytes((source / "index.bin").read_bytes())
    print(f"Railway tiles: {raw_size:,} bytes -> {packed_size:,} bytes")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("target", type=Path)
    args = parser.parse_args()
    stage(args.source, args.target)
