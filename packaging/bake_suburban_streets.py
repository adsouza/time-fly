# /// script
# requires-python = ">=3.11"
# dependencies = ["zstandard==0.25.0"]
# ///
"""Measure orthogonal street grids on the outer edge of the modern road survey."""

import json
import math
import struct
import sys
from pathlib import Path

import zstandard
from modern_road_codec import decode

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools/bake"))
from timefly_bake.log import traced  # noqa: E402

ROADS = ROOT / "data/roads/modern"


def _segments():
    decoder = zstandard.ZstdDecompressor()
    for i in range(len(json.loads((ROADS / "index.json").read_bytes()))):
        data = (ROOT / f"crates/timefly/assets/modern-roads/{i}.rds").read_bytes()
        assert data[:4] == b"TRD1"
        n = struct.unpack_from("<I", data, 4)[0]
        pos = 8 + n * 4
        for size in struct.unpack_from(f"<{n}I", data, 8):
            rows = decode(decoder.decompress(data[pos + 32 : pos + size]))
            pos += size
            for _, _, _, _, _, crossing, _, path, points in rows:
                if not crossing and not path:
                    yield from zip(points, points[1:])
        assert pos == len(data)


def _profile(bins):
    """Dominant axis in degrees east of north, share within 10° of either axis."""
    total = sum(bins)
    if total < 5000:
        return None

    def support(i):
        return sum(bins[j % 180] for j in range(i - 10, i + 11))

    def score(i):
        a, b = support(i), support(i + 90)
        return a + b, min(a, b)

    # Prefer the centre of a plateau (e.g. a perfectly rectilinear grid).
    axis = max(range(90), key=lambda i: (*score(i), bins[i] + bins[i + 90]))
    aligned, weaker = score(axis)
    # Parallel roads alone don't imply a street grid.
    return axis, round(100 * aligned / total), round(100 * weaker / total)


@traced
def bake():
    tiles = {(x, y) for x, y, _ in json.loads((ROADS / "tiles.json").read_bytes())}
    hist = {
        (x, y): [0.0] * 180
        for x, y in tiles
        if any(p not in tiles for p in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)])
    }
    for (a, b), (c, d) in _segments():
        lat = math.radians((b + d) / 2e7)
        x = int(((a + c) / 2e7 + 180) / 360 * 16384)
        y = int((1 - math.asinh(math.tan(lat)) / math.pi) * 8192)
        if (x, y) in hist:
            east, north = (c - a) * math.cos(lat), d - b
            angle = round(math.degrees(math.atan2(east, north))) % 180
            hist[x, y][angle] += math.hypot(east, north) * 0.0111195
    rows = [
        [x, y, *result]
        for (x, y), bins in sorted(hist.items())
        if (result := _profile(bins)) is not None
    ]
    (ROADS / "fringe.json").write_text("[\n" + ",\n".join(map(str, rows)) + "\n]\n")
    print(f"{len(rows)} surveyed edge tiles with at least 5 km of surface streets")


if __name__ == "__main__":
    bake()
