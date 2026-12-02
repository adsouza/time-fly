"""Bake Natural Earth 1:10m land into a north-up, one-arcminute coastline mask."""

import argparse
import struct
import zipfile
from pathlib import Path

import numpy as np

from timefly_bake.lakemap import _read_shp
from timefly_bake.log import traced

WIDTH, HEIGHT = 21600, 10800


@traced
def intervals(features, width=WIDTH, height=HEIGHT, longitude_units=1):
    """Intersect all rings of each feature with cell-centre parallels, then union features.

    Returns one sorted list of ``(start, end)`` land spans per row, north to south.
    """
    rows = [[] for _ in range(height)]
    step = 360.0 / width
    if height * step != 180:
        raise ValueError("expected equal latitude and longitude spacing")
    width *= longitude_units
    for rings in features:
        if not rings:
            continue
        # Coordinate system in which integer (x,y) are grid cell centres.
        crossings = []
        for ring in rings:
            x = (ring[:, 0] + 180.0) / step * longitude_units - 0.5
            y = (90.0 - ring[:, 1]) / step - 0.5
            a, b = np.minimum(y[:-1], y[1:]), np.maximum(y[:-1], y[1:])
            lo, hi = (np.clip(np.ceil(v), 0, height).astype(int) for v in (a, b))
            count = hi - lo
            edge = np.repeat(np.arange(len(count)), count)
            if not len(edge):
                continue
            offset = np.arange(len(edge)) - np.repeat(np.cumsum(count) - count, count)
            row = lo[edge] + offset
            t = (row - y[edge]) / (y[edge + 1] - y[edge])
            col = np.clip(np.ceil(x[edge] + t * (x[edge + 1] - x[edge])), 0, width)
            crossings.append(row * (width + 1) + col.astype(int))
        if not crossings:
            continue
        edges = np.sort(np.concatenate(crossings)).reshape(-1, 2)
        for left, right in edges:
            row, first = divmod(int(left), width + 1)
            other, end = divmod(int(right), width + 1)
            if row != other:
                raise ValueError("odd crossing count in a polygon")
            if first < end:
                rows[row].append((first, end))
    merged_rows = []
    for row in rows:
        merged = []
        for start, end in sorted(row):
            if merged and start <= merged[-1][1]:
                merged[-1] = (merged[-1][0], max(end, merged[-1][1]))
            else:
                merged.append((start, end))
        merged_rows.append(merged)
    return merged_rows


@traced
def bake(source, output):
    with zipfile.ZipFile(source) as z:
        features = _read_shp(z.read("ne_10m_land.shp"))
    offsets = [0]
    runs = bytearray()
    for row in intervals(features, longitude_units=3):
        for start, end in row:
            runs.extend(struct.pack("<HH", start, end))
        offsets.append(len(runs) // 4)
    blob = struct.pack("<4sHH", b"TFC2", WIDTH, HEIGHT)
    Path(output).write_bytes(blob + np.asarray(offsets, dtype="<u4").tobytes() + runs)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    bake(args.source, args.output)
