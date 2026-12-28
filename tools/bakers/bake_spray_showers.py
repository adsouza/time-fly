# /// script
# requires-python = ">=3.12"
# dependencies = ["zstandard==0.25.0"]
# ///
"""New York City's playground sprinklers (`data/buildings/modern/spray_showers.bin`).

NYC Parks' own map of its spray showers, one point to each
(https://data.cityofnewyork.us/d/ckaz-6gaa). Points within `SAME_M` of one another are one
sprinkler: the parts of a set that runs together. The game stands a sprinkler in the mapped
playground each one belongs to, at the Present stop
(`crates/timefly_core/src/settlement/city/spray_showers.rs`).

Layout (little-endian): `b"TSP1"`, `u32` count, then the zstd-compressed rows sorted by latitude,
8 bytes each: `i32` latitude and `i32` longitude (1e-7 degree).

    uv run --script tools/bakers/bake_spray_showers.py data/buildings/modern/spray_showers.bin
"""

import argparse
import json
import math
from pathlib import Path
import struct
import sys
import urllib.request

import zstandard

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "bake"))
from timefly_bake.log import traced  # noqa: E402

SOURCE = "https://data.cityofnewyork.us/resource/ckaz-6gaa.json?$select=point&$order=:id&$limit=50000"
METRES = math.pi * 6371000 / 180
SAME_M = 6.0
MAGIC = b"TSP1"
ROW = struct.Struct("<ii")


@traced
def fetched():
    with urllib.request.urlopen(SOURCE, timeout=60) as reply:
        rows = json.load(reply)
    points = [r["point"]["coordinates"] for r in rows if r.get("point")]
    return [(lat, lon) for lon, lat in points]


@traced
def merged(points):
    """`points` (latitude, longitude), sorted, less each that has another kept within `SAME_M`."""
    kept = []
    for lat, lon in sorted(points):
        across = METRES * math.cos(math.radians(lat))
        near = (
            (a, b)
            for a, b in reversed(kept)
            if math.hypot((lat - a) * METRES, (lon - b) * across) < SAME_M
        )
        if next(near, None) is None:
            kept.append((lat, lon))
    return kept


@traced
def encode(points):
    rows = sorted((round(lat * 1e7), round(lon * 1e7)) for lat, lon in points)
    body = b"".join(ROW.pack(*r) for r in rows)
    return MAGIC + struct.pack("<I", len(rows)) + zstandard.compress(body, 19)


@traced
def main():
    args = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    args.add_argument("output", type=Path)
    out = args.parse_args().output
    points = merged(fetched())
    out.write_bytes(encode(points))
    print(f"{len(points)} sprinklers, {out.stat().st_size} bytes")


if __name__ == "__main__":
    main()
