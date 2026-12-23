#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "tifffile", "imagecodecs", "h5py", "netCDF4", "zstandard", "shapely>=2"]
# ///
"""Run with uv run tools/bakers/bake_geyser_basins.py. See data/volcanoes/README.md."""
import math
from pathlib import Path

import numpy as np

from bake_dam_valleys import _cover, _height
from timefly_bake.log import configure, traced

BASINS = {
    "upper": (44.4635, -110.833),
    "norris": (44.72368, -110.7032),
    "haukadalur": (64.3132, -20.3002),
    "whakarewarewa": (-38.16353, 176.25397),
    "tatio": (-22.33, -68.01),
    "velikan": (54.43915, 160.14283),
}


def _sample_grid(lat, lon, side, step, read, dtype):
    # Row-major from the northwest, in local east / south metres.
    east = step / (111195 * math.cos(math.radians(lat)))
    offsets = np.arange(side) - side // 2
    return np.array([[read(a, b) for b in lon + east * offsets]
                     for a in lat - step * offsets / 111195], dtype=dtype)


@traced
def main():
    dest = Path(__file__).resolve().parents[2] / "data" / "volcanoes" / "basins"
    dest.mkdir(exist_ok=True)
    for name, anchor in BASINS.items():
        print(name, flush=True)
        cover = _sample_grid(*anchor, 256, 10, _cover, "u1")
        # Bare, low vegetation, woodland, or preserve the existing ground (water,
        # buildings, etc.). Four samples per byte in increasing bit order.
        classes = np.select(
            [cover == 60, np.isin(cover, [20, 30, 40, 90, 100]), cover == 10],
            [0, 1, 2], default=3,
        ).astype("u1")
        packed = np.bitwise_or.reduce(classes.reshape(-1, 4) << np.arange(0, 8, 2, dtype="u1"), axis=1)
        # Survey::sample reads elevations from the southwest.
        heights = _sample_grid(*anchor, 65, 100, _height, "<i2")[::-1]
        with (dest / f"{name}.bin").open("wb") as f:
            np.array(anchor, dtype="<f8").tofile(f)
            heights.tofile(f)
            packed.tofile(f)


if __name__ == "__main__":
    configure(None, "INFO")
    main()
