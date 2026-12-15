#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "shapely>=2", "rasterio", "pyarrow", "fsspec", "aiohttp", "requests", "zstandard"]
# ///
"""Bake the world's mangrove forests (`data/vegetation/mangroves.bin`).

The source is Overture Maps' base land cover (`theme=base/type=land_cover`, subtype `mangrove`),
the ESA WorldCover 10 m map's mangrove class (CC BY 4.0) traced as polygons. OpenStreetMap
cannot serve here: it maps the Indus delta's mangroves as plain wetland, and mangroves
elsewhere as wood, wetland or nothing.

The land-cover theme is about 110 GB, and mangroves are a few rows in a thousand. The bake reads
every file's row-group statistics, skips the row groups whose latitudes miss the tropics and
subtropics (-40 to 33 degrees), reads the `subtype` column of the rest, and fetches the geometry
only of the row groups that hold a mangrove (about 670 of them, 5.6 GB). Both steps cache under
CACHE_DIR, so a re-bake from the cache needs no network.

Each polygon is rasterised on 1 degree tiles at CELL_ARCSEC / SUPER, and each block of SUPER x
SUPER samples becomes one cell's cover: the share of the cell under mangroves, in LEVELS steps
(0 none, 15 all). The region's texels are about 293 m apart and the game reads the cover
bilinearly, so a 15 arcsecond cell (about 460 m) draws a forest's edge to within a texel or two
and the file stays small. Tiles without a mangrove are left out.

    uv run --script packaging/bake_mangroves.py data/vegetation/mangroves.bin CACHE_DIR

Layout of `mangroves.bin` (little-endian): the magic b"TFM1", u32 cell (arcseconds), u32 tile
count, then per tile, sorted by (south, west): i16 south and i16 west (whole degrees), u32 byte
count, and that many bytes of a zstd stream of the tile's cells as u8 levels, rows south to
north, each west to east. Cell (i, j) of the tile at (south, west) is centred at latitude south
+ (j + 0.5) * cell and longitude west + (i + 0.5) * cell.
"""

import json
import os
import pickle
import re
import struct
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
import shapely

_BAKE = str(Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import configure, traced

MAGIC = b"TFM1"
HOST = "https://overturemaps-us-west-2.s3.amazonaws.com"
RELEASE = "2026-11-18.0"
# The cell (arcseconds), the rasterising samples per cell side, and the cover's steps.
CELL_ARCSEC = 15
SUPER = 4
LEVELS = 15
# Row groups whose latitudes miss this band hold no mangrove (the poleward limits are about
# 32.5 N in Japan's Kagoshima and the Red Sea's Sinai, and 38.8 S in Victoria).
LAT_BAND = (-40.0, 33.0)


def _fs():
    import fsspec

    return fsspec.filesystem("https", client_kwargs={"trust_env": True})


@traced
def files(release):
    """The land-cover theme's parquet files."""
    import requests

    listing = requests.get(
        f"{HOST}/?list-type=2&prefix=release/{release}/theme=base/type=land_cover/", timeout=60
    ).text
    return re.findall(r"<Key>([^<]*)</Key>", listing)


@traced
def scan_file(key):
    """The row groups of one file that hold a mangrove polygon: `[group, count]` pairs."""
    import pyarrow.compute as pc
    import pyarrow.parquet as pq

    f = pq.ParquetFile(_fs().open(f"{HOST}/{key}", block_size=1 << 20))
    md = f.metadata
    names = [md.row_group(0).column(i).path_in_schema for i in range(md.num_columns)]
    south, north = names.index("bbox.ymin"), names.index("bbox.ymax")
    out = []
    for g in range(md.num_row_groups):
        rg = md.row_group(g)
        if rg.column(south).statistics.min > LAT_BAND[1] or rg.column(north).statistics.max < LAT_BAND[0]:
            continue
        t = f.read_row_group(g, columns=["subtype"])
        n = pc.sum(pc.equal(t.column("subtype"), "mangrove")).as_py() or 0
        if n:
            out.append([g, n])
    return out


@traced
def fetch_group(key, group, path):
    """One row group's mangrove polygons as WKB, pickled at `path`."""
    import pyarrow.compute as pc
    import pyarrow.parquet as pq

    if os.path.exists(path):
        return path
    f = pq.ParquetFile(_fs().open(f"{HOST}/{key}", block_size=8 << 20))
    t = f.read_row_group(group, columns=["subtype", "geometry"])
    t = t.filter(pc.equal(t.column("subtype"), "mangrove"))
    rows = t.column("geometry").to_pylist()
    with open(path + ".tmp", "wb") as out:
        pickle.dump(rows, out)
    os.rename(path + ".tmp", path)
    return path


@traced
def mangrove_polygons(cache, release=RELEASE, workers=8):
    """Every mangrove polygon of the release (shapely), scanning and fetching into `cache`."""
    os.makedirs(os.path.join(cache, "raw"), exist_ok=True)
    scan_path = os.path.join(cache, f"scan-{release}.json")
    if os.path.exists(scan_path):
        with open(scan_path) as f:
            scan = json.load(f)
    else:
        keys = files(release)
        with ThreadPoolExecutor(workers) as ex:
            scan = dict(zip(keys, ex.map(scan_file, keys)))
        with open(scan_path, "w") as f:
            json.dump(scan, f)
    jobs = [
        (key, g, os.path.join(cache, "raw", f"{key.split('/')[-1][:10]}-{g:04d}.pkl"))
        for key, groups in sorted(scan.items())
        for g, *_ in groups
    ]
    with ThreadPoolExecutor(workers) as ex:
        paths = list(ex.map(lambda j: fetch_group(*j), jobs))
    out = []
    for path in paths:
        with open(path, "rb") as f:
            rows = pickle.load(f)
        for wkb in rows:
            # The fetch of a first draft kept the sources beside the geometry.
            g = shapely.from_wkb(wkb[0] if isinstance(wkb, tuple) else wkb)
            if g.geom_type in ("Polygon", "MultiPolygon"):
                out.append(g)
    return out


@traced
def tile_levels(polys, south, west):
    """The cover levels of the 1 degree tile at (south, west) from the polygons that meet it."""
    from rasterio import features
    from rasterio.transform import from_origin

    n = 3600 // CELL_ARCSEC
    fine = n * SUPER
    step = 1.0 / fine
    raster = features.rasterize(
        ((p, 1) for p in polys),
        out_shape=(fine, fine),
        transform=from_origin(west, south + 1.0, step, step),
        fill=0,
        dtype="uint8",
    )
    # Rows north to south from the rasteriser: flip to south to north, then average the blocks.
    share = raster[::-1].reshape(n, SUPER, n, SUPER).mean(axis=(1, 3))
    return np.rint(share * LEVELS).astype(np.uint8)


# The polygons, for the forked tile workers to inherit.
_POLYS = []


def _tile(job):
    (south, west), meet = job
    return (south, west), tile_levels([_POLYS[i] for i in meet], south, west)


@traced
def bake(polys, workers=4):
    """`{(south, west): levels}` for every tile with a mangrove cell, `workers` tiles at once."""
    import multiprocessing

    global _POLYS
    _POLYS = polys
    tree = shapely.STRtree(polys)
    bounds = shapely.bounds(np.array(polys))
    tiles = set()
    for w, s, e, n in bounds:
        for lat in range(int(np.floor(s)), int(np.floor(n)) + 1):
            for lon in range(int(np.floor(w)), int(np.floor(e)) + 1):
                tiles.add((lat, lon))
    jobs = []
    for south, west in sorted(tiles):
        meet = tree.query(shapely.box(west, south, west + 1, south + 1), predicate="intersects")
        if len(meet):
            jobs.append(((south, west), meet.tolist()))
    out = {}
    with multiprocessing.get_context("fork").Pool(workers) as pool:
        for at, levels in pool.imap_unordered(_tile, jobs, chunksize=4):
            if levels.any():
                out[at] = levels
    return out


@traced
def write(tiles, path):
    """`mangroves.bin` (module docs) from `bake`'s tiles."""
    import zstandard

    z = zstandard.ZstdCompressor(level=19)
    parts = [MAGIC, struct.pack("<II", CELL_ARCSEC, len(tiles))]
    for (south, west), levels in sorted(tiles.items()):
        packed = z.compress(np.ascontiguousarray(levels).tobytes())
        parts += [struct.pack("<hhI", south, west, len(packed)), packed]
    Path(path).write_bytes(b"".join(parts))


@traced
def main(argv):
    configure(None)
    out, cache = argv[1], argv[2]
    polys = mangrove_polygons(cache)
    tiles = bake(polys)
    write(tiles, out)
    cells = sum(int((t > 0).sum()) for t in tiles.values())
    print(f"{len(polys)} polygons, {len(tiles)} tiles, {cells} cells with mangroves, {os.path.getsize(out)} bytes")


if __name__ == "__main__":
    main(sys.argv)
