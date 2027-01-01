#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "scipy", "rasterio>=1.5.2", "pyproj==3.7.2", "zstandard"]
# ///
"""Bake the world's glaciers (`data/terrain/glaciers.bin`).

The outlines are the Randolph Glacier Inventory's, version 7.0 (RGI Consortium 2023, NSIDC-0770,
doi:10.5067/f6jmovy5navz, CC BY 4.0): every glacier and ice cap on Earth but the two ice sheets, as
it stood about the year 2000. NSIDC hands them out behind a login, so the bake reads them from the
glacier masks of IceBoost v2.0 (Maffezzoli et al. 2026, doi:10.5281/zenodo.20463551, CC BY 4.0),
which are those outlines on 100 m rasters beside each glacier's surface elevation (TanDEM-X):

    curl -L -o IceBoostv20_complexes_RGI_7.zip \\
        https://zenodo.org/api/records/20463551/files/IceBoostv20_complexes_RGI_7.zip/content
    unzip IceBoostv20_complexes_RGI_7.zip -d RASTERS
    uv run --script tools/bakers/bake_glaciers.py data/terrain/glaciers.bin RASTERS ZIP

The zip (1.4 GB) is pinned below by size and SHA-256; give its path as ZIP to have it checked.

Two things are kept of each 15 arcsecond cell within EDGE_M of a glacier, on 1 degree tiles:

- The signed distance to the glacier's edge (m, positive on the ice), averaged over the cell and
  held to +-EDGE_M. Bilinear between cells it draws an edge far finer than the cell, and moving the
  level it is cut at grows or shrinks every glacier, which the game does by year.
- The ice's height over the median height of the glacier ice round it (25 km bins, each with its
  neighbours). A glacier's median height is close to its equilibrium line (Braithwaite & Raper
  2009, doi:10.3189/172756410790595930), where its old snow gives out: bare ice lies below it.
  Off the ice a cell takes the nearest ice's.

Tiles south of MIN_LAT are left out: all of that ground is under the ice sheet's own white.

Layout of `glaciers.bin` (little-endian): the magic b"TFI1", u32 cell (arcseconds), u32 tile count,
then per tile, sorted by (south, west): i16 south and i16 west (whole degrees), u32 byte count, and
that many bytes of a zstd stream of the tile's two layers as u8, rows south to north, each west to
east. Layer 0: 0 farther than EDGE_M from any glacier, else 1 + (distance + EDGE_M) / EDGE_STEP_M,
rounded. Layer 1: 1 + HEIGHT_STEPS + height / HEIGHT_STEP_M, rounded and held to HEIGHT_STEPS
either way, the same for every two by two cells; 0 where layer 0 is in all four.
"""

import hashlib
import math
import os
import struct
import sys
from multiprocessing import Pool
from pathlib import Path

import numpy as np

_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import configure, traced

MAGIC = b"TFI1"
ZIP_BYTES = 1_416_406_331
ZIP_SHA256 = "78a2f381816877e56aa65504e3930534632c0a7caa9c26f9be30d708c2517b9d"
CELL_ARCSEC = 15
CELLS = 3600 // CELL_ARCSEC
# Samples along a cell's north-south side; fewer along its east-west side where meridians close.
SUPER = 4
EDGE_M = 480.0
EDGE_STEP_M = 80.0
HEIGHT_STEP_M = 60.0
HEIGHT_STEPS = 4
MIN_LAT = -60
# The rasters' bands, their pixels to a bin of the median heights, and every how many pixels the
# survey of a raster looks.
SURFACE, GEOID = 4, 5
BIN_PX = 250
STRIDE = 3
METRES_PER_DEGREE = 6_371_000.0 * math.pi / 180.0


@traced
def edge_levels(distance_m):
    """Layer 0 of signed distances (m)."""
    near = distance_m > -EDGE_M + 0.5 * EDGE_STEP_M
    level = 1 + np.rint((np.clip(distance_m, -EDGE_M, EDGE_M) + EDGE_M) / EDGE_STEP_M)
    return np.where(near, level, 0).astype(np.uint8)


@traced
def height_levels(height_m, edge):
    """Layer 1 of heights over the median (m) where layer 0 is `edge`."""

    def blocks(a):
        return a.reshape(CELLS // 2, 2, CELLS // 2, 2)

    mean = blocks(height_m).mean(axis=(1, 3))
    level = 1 + HEIGHT_STEPS + np.clip(np.rint(mean / HEIGHT_STEP_M), -HEIGHT_STEPS, HEIGHT_STEPS)
    level = np.where(blocks(edge).any(axis=(1, 3)), level, 0)
    return level.repeat(2, axis=0).repeat(2, axis=1).astype(np.uint8)


@traced
def signed_distance(ice, step):
    """The distance (m) of every sample of the mask `ice` from its edge, positive inside, and the
    indices of the nearest ice; `step` is the samples' (row, column) spacing (m)."""
    from scipy.ndimage import distance_transform_edt

    outside, nearest = distance_transform_edt(~ice, sampling=step, return_indices=True)
    inside = distance_transform_edt(np.pad(ice, 1, mode="edge"), sampling=step)[1:-1, 1:-1]
    half = 0.5 * min(step)
    return np.where(ice, inside - half, half - outside), nearest


@traced
def medians(rows, cols, heights, shape):
    """The median height of the samples in each BIN_PX bin and the eight round it, on the bins'
    grid; empty ones take the nearest filled one's."""
    from scipy.ndimage import distance_transform_edt

    grid = (shape[0] // BIN_PX + 1, shape[1] // BIN_PX + 1)
    at = (rows // BIN_PX) * grid[1] + cols // BIN_PX
    order = np.argsort(at, kind="stable")
    at, heights = at[order], heights[order]
    bins, starts = np.unique(at, return_index=True)
    held = dict(zip(bins.tolist(), np.split(heights, starts[1:])))
    out = np.full(grid, np.nan)
    for b in held:
        r, c = divmod(b, grid[1])
        round_it = [
            held[q * grid[1] + p]
            for q in range(max(r - 1, 0), min(r + 2, grid[0]))
            for p in range(max(c - 1, 0), min(c + 2, grid[1]))
            if q * grid[1] + p in held
        ]
        out[r, c] = np.median(np.concatenate(round_it))
    nearest = distance_transform_edt(np.isnan(out), return_distances=False, return_indices=True)
    return out[tuple(nearest)]


@traced
def survey(path):
    """One raster's median heights and the tiles its ice comes near."""
    import rasterio
    from pyproj import Transformer

    rows, cols, heights = [], [], []
    with rasterio.open(path) as src:
        # The Antarctic mainland's raster, all of it south of MIN_LAT, is 2.5 billion pixels.
        if src.crs.to_epsg() == 3031:
            return None, []
        for top in range(0, src.height, 1500):
            tall = min(1500, src.height - top)
            window = rasterio.windows.Window(0, top, src.width, tall)
            z = src.read(SURFACE, window=window)[::STRIDE, ::STRIDE]
            r, c = np.nonzero(np.isfinite(z))
            if len(r):
                geoid = src.read(GEOID, window=window)[::STRIDE, ::STRIDE]
                rows.append(top + r * STRIDE)
                cols.append(c * STRIDE)
                heights.append((z - geoid)[r, c])
        if not rows:
            return None, []
        rows, cols, heights = map(np.concatenate, (rows, cols, heights))
        known = np.isfinite(heights)
        middle = medians(rows[known], cols[known], heights[known].astype(np.float64), src.shape)
        x = src.transform.c + (cols + 0.5) * src.transform.a
        y = src.transform.f + (rows + 0.5) * src.transform.e
        lon, lat = Transformer.from_crs(src.crs, 4326, always_xy=True).transform(x, y)
    # A glacier by a tile's edge reaches into the next tile.
    margin = (EDGE_M + 100.0 * STRIDE) / METRES_PER_DEGREE
    tiles = set()
    for north in (-margin, margin):
        for east in (-margin, margin):
            south = np.floor(lat + north).astype(int)
            west = np.floor(lon + east / np.cos(np.radians(lat))).astype(int)
            west = (west + 180) % 360 - 180
            tiles |= set(zip(south.tolist(), west.tolist()))
    return middle, sorted(t for t in tiles if t[0] >= MIN_LAT)


@traced
def tile(path, middle, south, west):
    """One raster's mean signed distance and height over the median (m) in each cell of a tile;
    `None` where none of its ice comes near."""
    import rasterio
    from pyproj import Transformer
    from scipy.ndimage import map_coordinates

    shrink = math.cos(math.radians(south + 0.5))
    across = max(1, round(SUPER * shrink))
    step = (
        METRES_PER_DEGREE / (CELLS * SUPER),
        METRES_PER_DEGREE * shrink / (CELLS * across),
    )
    pad = [math.ceil((EDGE_M + 200.0) / s) for s in step]
    lat = south + (np.arange(-pad[0], CELLS * SUPER + pad[0]) + 0.5) / (CELLS * SUPER)
    lon = west + (np.arange(-pad[1], CELLS * across + pad[1]) + 0.5) / (CELLS * across)
    lon, lat = np.meshgrid(lon, lat)
    with rasterio.open(path) as src:
        x, y = Transformer.from_crs(4326, src.crs, always_xy=True).transform(lon, lat)
        col = np.floor((x - src.transform.c) / src.transform.a).astype(np.int64)
        row = np.floor((y - src.transform.f) / src.transform.e).astype(np.int64)
        within = (col >= 0) & (col < src.width) & (row >= 0) & (row < src.height)
        if not within.any():
            return None
        top, left = row[within].min(), col[within].min()
        window = rasterio.windows.Window(
            left, top, col[within].max() - left + 1, row[within].max() - top + 1
        )
        surface = src.read(SURFACE, window=window)
        geoid = src.read(GEOID, window=window)
    at = (row[within] - top, col[within] - left)
    ice = np.zeros(lon.shape, bool)
    ice[within] = np.isfinite(surface[at])
    if not ice.any():
        return None
    height = np.zeros(lon.shape)
    bins = [row[within] / BIN_PX - 0.5, col[within] / BIN_PX - 0.5]
    over = surface[at] - geoid[at] - map_coordinates(middle, bins, order=1, mode="nearest")
    height[within] = np.nan_to_num(over)
    distance, nearest = signed_distance(ice, step)
    height = height[tuple(nearest)]
    inner = (slice(pad[0], -pad[0]), slice(pad[1], -pad[1]))

    def cells(a):
        return a[inner].reshape(CELLS, SUPER, CELLS, across).mean(axis=(1, 3))

    return cells(np.clip(distance, -EDGE_M, EDGE_M)), cells(height)


def _survey(path):
    return path, *survey(path)


def _tile(job):
    path, middle, at = job
    return at, tile(path, middle, *at)


@traced
def bake(paths, workers):
    """`{(south, west): (2, CELLS, CELLS) levels}` for every tile with a glacier near."""
    with Pool(workers) as pool:
        jobs = [
            (path, middle, at)
            for path, middle, tiles in pool.imap(_survey, paths)
            for at in tiles
        ]
        met = {}
        for at, found in pool.imap(_tile, jobs, chunksize=4):
            if found is None:
                continue
            # Where two rasters meet, the one whose ice is nearer.
            if at in met:
                nearer = found[0] > met[at][0]
                found = tuple(np.where(nearer, new, old) for new, old in zip(found, met[at]))
            met[at] = found
    out = {}
    for at, (distance, height) in met.items():
        edge = edge_levels(distance)
        if edge.any():
            out[at] = np.stack([edge, height_levels(height, edge)])
    return out


@traced
def write(tiles, path):
    """`glaciers.bin` (module docs) from `bake`'s tiles."""
    import zstandard

    z = zstandard.ZstdCompressor(level=19)
    parts = [MAGIC, struct.pack("<II", CELL_ARCSEC, len(tiles))]
    for (south, west), levels in sorted(tiles.items()):
        packed = z.compress(np.ascontiguousarray(levels).tobytes())
        parts += [struct.pack("<hhI", south, west, len(packed)), packed]
    Path(path).write_bytes(b"".join(parts))


@traced
def check_zip(path):
    """Stops the bake on a zip that is not the pinned one."""
    with open(path, "rb") as f:
        digest = hashlib.file_digest(f, "sha256").hexdigest()
    if (os.path.getsize(path), digest) != (ZIP_BYTES, ZIP_SHA256):
        raise SystemExit(f"{path} is not the pinned archive: sha256 {digest}")


@traced
def main(argv):
    configure(None)
    out, rasters = argv[1], argv[2]
    if len(argv) > 3:
        check_zip(argv[3])
    paths = sorted(str(p) for p in Path(rasters).rglob("iceboost_*_v70G_epsg_*.tif"))
    tiles = bake(paths, os.cpu_count() or 1)
    write(tiles, out)
    cells = sum(int((t[0] > 1 + EDGE_M / EDGE_STEP_M).sum()) for t in tiles.values())
    print(f"{len(paths)} rasters, {len(tiles)} tiles, {cells} cells of ice, {os.path.getsize(out)} bytes")


if __name__ == "__main__":
    main(sys.argv)
