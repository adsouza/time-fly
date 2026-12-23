#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "rasterio", "zstandard"]
# ///
"""Bake how tall the world's trees stand (`data/vegetation/tree_heights.bin`).

The source is Meta and the World Resources Institute's global 1 m canopy height map (Tolan et
al. 2024, "Very high resolution canopy height maps from RGB imagery using self-supervised vision
transformer and convolutional decoder trained on aerial lidar", Remote Sensing of Environment
300, doi:10.1016/j.rse.2023.113888; imagery mostly 2018-2020), CC BY 4.0, on AWS open data
(https://registry.opendata.aws/dataforgood-fb-forests/). Its 10 degree aggregate tiles
(`forests/v1/alsgedi_global_v6_float_epsg4326_v3_10deg/`, 365 of them, 40000 x 40000 pixels of
0.9 arcseconds, about 28 m) hold per pixel statistics of the 1 m heights inside it, in
centimetres (65535 where there is no data); this bake reads the `p95` layer, each pixel's 95th
percentile height, which sees the crowns rather than the gaps between them.

`--reduce` finds, for each 60 arcsecond cell (the forest map's lattice, about 1.85 km), of its
sampled pixels of TREE_CM or more, the PERCENTILE-th percentile height, or nothing where fewer
than MIN_TREE_PIXELS are trees: the height of the stand's taller trees. Only SAMPLE_ROWS of each
cell's 67 rows of pixels are read, across its middle (about 530 of its 4,400 pixels), over HTTP
ranges, so the 189 GB of tiles never land on disk. `--pack` keeps one byte per 120 arcsecond cell
(about 3.7 km; heights vary slowly, and the 60 arcsecond cells would take four times the bytes):
the mean of its 60 arcsecond cells with trees, in whole metres (at least 1), 0 where none has:

    uv run --script tools/bakers/bake_tree_heights.py --reduce CELLS_DIR [WORKERS]
    uv run --script tools/bakers/bake_tree_heights.py --pack CELLS_DIR data/vegetation/tree_heights.bin

`--reduce` writes one .npy of 600 x 600 cells (rows north to south, half metres) per source
tile into CELLS_DIR and skips tiles already there, so it can be rerun after an interruption.

Layout of `tree_heights.bin` (little-endian): the magic b"TFH1", u32 cell (arcseconds), u32 tile
count, then per tile, sorted by (south, west): i16 south and i16 west (whole degrees), u32 byte
count, and that many bytes of a zstd stream of the tile's cells (whole metres, 0 for no trees),
rows south to north, each west to east. Cell (i, j) of the tile at (south, west) is centred at
latitude south + (j + 0.5) * cell and longitude west + (i + 0.5) * cell. Tiles without a tree
are left out.
"""
import os
import re
import struct
import sys
import time
import urllib.parse
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import configure, traced

BUCKET = "https://dataforgood-fb-data.s3.amazonaws.com/"
PREFIX = "forests/v1/alsgedi_global_v6_float_epsg4326_v3_10deg/"
LAYER = "p95"
NO_DATA = 65535
TREE_CM = 300
PERCENTILE = 90
SAMPLE_ROWS = 8
MIN_TREE_PIXELS = 20
CELL_ARCSEC = 120
SOURCE_CELLS = 600  # 60" cells across a 10 degree source tile
MAGIC = b"TFH1"


@traced
def source_keys():
    keys, token = [], None
    while True:
        url = f"{BUCKET}?list-type=2&prefix={PREFIX}"
        if token:
            url += "&continuation-token=" + urllib.parse.quote(token)
        page = urllib.request.urlopen(url).read().decode()
        keys += re.findall(r"<Key>([^<]*_" + LAYER + r"\.tif)</Key>", page)
        more = re.search(r"<NextContinuationToken>([^<]*)</NextContinuationToken>", page)
        if not more:
            return keys
        token = more.group(1)


@traced
def reduce_tile(key, out_dir):
    import rasterio
    from rasterio.windows import Window

    name = key.rsplit("/", 1)[-1].replace(f"_{LAYER}.tif", "")
    dest = os.path.join(out_dir, name + ".npy")
    if os.path.exists(dest):
        return name, "kept"
    started = time.time()
    env = dict(
        GDAL_DISABLE_READDIR_ON_OPEN="EMPTY_DIR",
        CPL_VSIL_CURL_ALLOWED_EXTENSIONS=".tif",
        GDAL_HTTP_MERGE_CONSECUTIVE_RANGES="YES",
        VSI_CACHE="FALSE",
        GDAL_HTTP_MAX_RETRY="5",
        GDAL_HTTP_RETRY_DELAY="2",
    )
    grid = np.zeros((SOURCE_CELLS, SOURCE_CELLS), np.uint8)
    with rasterio.Env(**env), rasterio.open("/vsicurl/" + BUCKET + key) as src:
        rows_per_cell = src.height / SOURCE_CELLS
        edges = np.round(np.arange(SOURCE_CELLS + 1) * src.width / SOURCE_CELLS).astype(int)
        for j in range(SOURCE_CELLS):
            top = int((j + 0.5) * rows_per_cell) - SAMPLE_ROWS // 2
            rows = src.read(1, window=Window(0, top, src.width, SAMPLE_ROWS))
            for i in range(SOURCE_CELLS):
                v = rows[:, edges[i] : edges[i + 1]].ravel()
                v = v[(v != NO_DATA) & (v >= TREE_CM)]
                if v.size >= MIN_TREE_PIXELS:
                    half_m = np.percentile(v, PERCENTILE) / 50.0
                    grid[j, i] = min(255, max(1, int(round(half_m))))
        bounds = src.bounds
    np.save(dest + ".part.npy", grid)
    os.replace(dest + ".part.npy", dest)
    with open(os.path.join(out_dir, name + ".bounds"), "w") as f:
        f.write(f"{bounds.left} {bounds.bottom} {bounds.right} {bounds.top}\n")
    return name, f"{time.time() - started:.0f} s, {np.count_nonzero(grid)} cells with trees"


@traced
def reduce(out_dir, workers):
    os.makedirs(out_dir, exist_ok=True)
    keys = source_keys()
    print(f"{len(keys)} source tiles", flush=True)
    with ThreadPoolExecutor(workers) as pool:
        for name, note in pool.map(lambda k: reduce_tile(k, out_dir), keys):
            print(name, note, flush=True)


@traced
def pack(cells_dir, path):
    import zstandard

    per_deg = 3600 // CELL_ARCSEC
    tiles = {}
    for f in sorted(os.listdir(cells_dir)):
        if not f.endswith(".npy"):
            continue
        name = f[: -len(".npy")]
        left, bottom, right, top = map(float, open(os.path.join(cells_dir, name + ".bounds")).read().split())
        assert (right - left, top - bottom) == (10.0, 10.0), name
        half_m = np.load(os.path.join(cells_dir, f)).astype(np.float64)
        k = SOURCE_CELLS // (10 * per_deg)  # source cells across a packed cell
        blocks = half_m.reshape(SOURCE_CELLS // k, k, SOURCE_CELLS // k, k)
        treed = (blocks > 0).sum(axis=(1, 3))
        mean_m = blocks.sum(axis=(1, 3)) / np.maximum(treed, 1) / 2.0
        metres = np.where(treed > 0, np.maximum(1, np.round(mean_m)), 0).astype(np.uint8)
        south_up = metres[::-1]  # rows south to north
        for dj in range(10):
            for di in range(10):
                cells = south_up[dj * per_deg : (dj + 1) * per_deg, di * per_deg : (di + 1) * per_deg]
                if cells.any():
                    key = (int(round(bottom)) + dj, int(round(left)) + di)
                    assert key not in tiles, key
                    tiles[key] = np.ascontiguousarray(cells).tobytes()
    compressor = zstandard.ZstdCompressor(level=19)
    with open(path, "wb") as out:
        out.write(MAGIC + struct.pack("<II", CELL_ARCSEC, len(tiles)))
        for (south, west) in sorted(tiles):
            blob = compressor.compress(tiles[(south, west)])
            out.write(struct.pack("<hhI", south, west, len(blob)) + blob)
    print(f"{path}: {len(tiles)} tiles, {os.path.getsize(path):,} bytes")


if __name__ == "__main__":
    configure(None)
    if len(sys.argv) >= 3 and sys.argv[1] == "--reduce":
        reduce(sys.argv[2], int(sys.argv[3]) if len(sys.argv) > 3 else 8)
    elif len(sys.argv) == 4 and sys.argv[1] == "--pack":
        pack(sys.argv[2], sys.argv[3])
    else:
        sys.exit(__doc__)
