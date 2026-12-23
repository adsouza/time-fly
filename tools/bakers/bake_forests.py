#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "h5py", "zstandard"]
# ///
"""Bake the world's forests at the 1991 and Present stops (`data/vegetation/forests.bin`).

The source is ESA CCI Land Cover's plant functional type maps (Land_Cover_cci PFT v2.0.81,
Harper et al. 2023, https://catalogue.ceda.ac.uk/uuid/313854aedcb04a5eb56f711401a87396): one
NetCDF a year, giving every 300 m pixel's percent cover of broadleaved evergreen (TREES-BE),
broadleaved deciduous (TREES-BD), needleleaved evergreen (TREES-NE) and needleleaved deciduous
(TREES-ND) trees, among other layers. The 1992 map stands for the 1991 stop and the 2020 map for
Present. Download them (1.77 GB each, no account) from
https://dap.ceda.ac.uk/neodc/esacci/land_cover/data/pft/v2.0.81/.

Licence: free for educational and scientific use, crediting "© ESA Climate Change Initiative -
Land Cover led by UCLouvain (2017)" (the ESA CCI Land Cover terms and conditions).

Each 60 arcsecond cell (6 x 6 pixels, about 1.85 km, the climate tiles' lattice) becomes one
byte: the tree cover's square root in LEVELS steps in its high nibble (level l is a cover of
(l / 15)^2, so the steps are finest where trees are few: 0.4 % at level 1), then the
needleleaved share of the trees and their deciduous share, each in SHARE_STEPS steps of two
bits. Tiles where neither year
has a tree are left out.

    uv run --script tools/bakers/bake_forests.py data/vegetation/forests.bin PFT_1992.nc PFT_2020.nc

Short of disk, bake one year at a time into its cells (233 MB each) and join them; each
argument of the join may be a year's NetCDF or its cells:

    uv run --script tools/bakers/bake_forests.py --cells PFT_1992.nc cells_1992.npy
    uv run --script tools/bakers/bake_forests.py data/vegetation/forests.bin cells_1992.npy cells_2020.npy

Layout of `forests.bin` (little-endian): the magic b"TFF1", u32 cell (arcseconds), u32 year
count, that many i32 calendar years (the maps' years, oldest first), u32 tile count, then per
tile, sorted by (south, west): i16 south and i16 west (whole degrees), u32 byte count, and that
many bytes of a zstd stream of the tile's cells for each year in turn, as above, rows south to
north, each west to east. Cell (i, j) of the tile at (south, west) is centred at latitude
south + (j + 0.5) * cell and longitude west + (i + 0.5) * cell.
"""

import struct
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np

_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import configure, traced

MAGIC = b"TFF1"
YEARS = (1992, 2020)
# The source's pixels per degree, the cell (arcseconds) and the pixels per cell side.
PIXELS_PER_DEG = 360
CELL_ARCSEC = 60
PIXELS_PER_CELL = PIXELS_PER_DEG * CELL_ARCSEC // 3600
CELLS_PER_DEG = 3600 // CELL_ARCSEC
# The tree cover's steps (high nibble) and the two shares' steps (two bits each).
LEVELS = 15
SHARE_STEPS = 3
TREES = ("TREES-BE", "TREES-BD", "TREES-NE", "TREES-ND")
# Pixels read at once: a block a multiple of both the cell and the source's 2025-pixel chunks,
# BLOCK rows by 3 * BLOCK columns (200 MB a layer as float).
BLOCK = 2 * 2025


@traced
def encode(be, bd, ne, nd):
    """The cell bytes (module docs) of the four tree layers' percent covers (float arrays)."""
    trees = be + bd + ne + nd
    level = np.clip(np.round(np.sqrt(trees / 100.0) * LEVELS), 0, LEVELS).astype(np.uint8)
    some = np.maximum(trees, 1e-6)
    needle = np.clip(np.round((ne + nd) / some * SHARE_STEPS), 0, SHARE_STEPS).astype(np.uint8)
    deciduous = np.clip(np.round((bd + nd) / some * SHARE_STEPS), 0, SHARE_STEPS).astype(np.uint8)
    return np.where(level > 0, (level << 4) | (needle << 2) | deciduous, 0).astype(np.uint8)


@traced
def cells(path):
    """One year's map as cell bytes, rows north to south (the NetCDF's order), 180 x 360 degrees."""
    import h5py

    with h5py.File(path, "r") as f:
        height, width = f[TREES[0]].shape[1:]
        assert (height, width) == (180 * PIXELS_PER_DEG, 360 * PIXELS_PER_DEG), (height, width)
        assert f["lat"][0] > f["lat"][1], "rows run north to south"
        out = np.zeros((height // PIXELS_PER_CELL, width // PIXELS_PER_CELL), np.uint8)
        k = PIXELS_PER_CELL
        for r0 in range(0, height, BLOCK):
            for c0 in range(0, width, 3 * BLOCK):
                layers = []
                for name in TREES:
                    a = f[name][0, r0:r0 + BLOCK, c0:c0 + 3 * BLOCK].astype(np.int32)
                    rows = a.shape[0] // k
                    # Fill values (negative as int8) and anything over 100 count as no trees.
                    a[(a < 0) | (a > 100)] = 0
                    # Integer sums, then one division: the same bytes on every machine.
                    total = a.reshape(rows, k, a.shape[1] // k, k).sum((1, 3))
                    layers.append(total.astype(np.float64) / (k * k))
                cols = layers[0].shape[1]
                out[r0 // k:r0 // k + rows, c0 // k:c0 // k + cols] = encode(*layers)
    return out


@traced
def year_cells(path):
    """A year's cells: baked from its NetCDF, or loaded from `--cells`' `.npy`."""
    return np.load(path) if str(path).endswith(".npy") else cells(path)


@traced
def tiles(maps):
    """`{(south, west): [year bytes, ...]}` for every 1 degree tile with a tree in any year."""
    n = CELLS_PER_DEG
    out = {}
    for south in range(-90, 90):
        r1 = (90 - south) * n
        for west in range(-180, 180):
            c0 = (west + 180) * n
            parts = [m[r1 - n:r1, c0:c0 + n][::-1] for m in maps]
            if any(p.any() for p in parts):
                out[(south, west)] = [np.ascontiguousarray(p) for p in parts]
    return out


@traced
def write(tiled, path, years=YEARS):
    """`forests.bin` (module docs) from `tiles`'s tiles."""
    import zstandard

    z = zstandard.ZstdCompressor(level=19)
    with open(path, "wb") as out:
        out.write(MAGIC + struct.pack("<II", CELL_ARCSEC, len(years)))
        out.write(struct.pack(f"<{len(years)}i", *years))
        out.write(struct.pack("<I", len(tiled)))
        for (south, west), parts in sorted(tiled.items()):
            blob = z.compress(b"".join(p.tobytes() for p in parts))
            out.write(struct.pack("<hhI", south, west, len(blob)) + blob)


@traced
def main(argv):
    configure(None)
    if argv[1:2] == ["--cells"]:
        _, _, source, target = argv
        np.save(target, cells(source))
        return
    out, *paths = argv[1:]
    if len(paths) != len(YEARS):
        sys.exit(f"usage: bake_forests.py OUT {' '.join(f'PFT_{y}.nc' for y in YEARS)}")
    with ProcessPoolExecutor(len(paths)) as pool:
        maps = list(pool.map(year_cells, paths))
    tiled = tiles(maps)
    write(tiled, out)
    print(f"{len(tiled)} tiles, {Path(out).stat().st_size} bytes")


if __name__ == "__main__":
    main(sys.argv)
