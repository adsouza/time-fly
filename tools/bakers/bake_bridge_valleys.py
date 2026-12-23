#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "tifffile", "imagecodecs", "h5py", "netCDF4", "zstandard", "shapely>=2"]
# ///
"""Local relief for crossings. See bake_dam_valleys.py for sources and pixel encoding.
Run with uv run tools/bakers/bake_bridge_valleys.py. Each 81 by 81 grid is in bridge
coordinates (positive x along the deck, positive z to its right), row-major.
"""
import json
import math
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np

from bake_dam_valleys import _height, _is_water, _source, _tile
from timefly_bake.log import configure, traced

ROOT = Path(__file__).resolve().parents[2] / "data/landmarks"
SIDE = 81


@traced
def sample(entry):
    name = entry["id"].removeprefix("crossing-")
    step = 155 if name == "oresund" else 100 if name in ("akashi", "maputo", "huajiang") else 60
    lat, lon = entry["anchor"]
    a = math.radians(entry["yaw_deg"])
    c, s = math.cos(a), math.sin(a)
    assert len(name) <= 24
    grid = np.empty((SIDE, SIDE), dtype="<i2")
    _tile.cache_clear()
    _source.cache_clear()
    for row, col in np.ndindex(grid.shape):
        x, z = (col - SIDE // 2) * step, (row - SIDE // 2) * step
        u = lat + (c * x - s * z) / 111195
        v = lon + (s * x + c * z) / (111195 * math.cos(math.radians(lat)))
        h = max(0, _height(u, v))
        grid[row, col] = ~h if _is_water(u, v) else h
    return name.encode().ljust(24, b"\0") + step.to_bytes(2, "little") + bytes(grid)


if __name__ == "__main__":
    configure(None, "INFO")
    sites = json.loads((ROOT / "landmarks.json").read_text())["entries"]
    with ProcessPoolExecutor(4) as pool:
        bridges = [e for e in sites if e["id"].startswith("crossing-")]
        bridges.extend(e for e in sites if e["id"] in ("pont-du-gard", "millau-viaduct"))
        blocks = pool.map(sample, bridges)
        (ROOT / "sites/bridge-valleys.bin").write_bytes(b"".join(blocks))
