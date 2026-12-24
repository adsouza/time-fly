#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "scipy", "shapely>=2", "rasterio", "pyarrow", "fsspec", "aiohttp", "zstandard"]
# ///
"""Bake what the world's sea shores are made of (`data/terrain/shore_ground.bin`).

The source is OpenStreetMap through Overture Maps' base land (`theme=base/type=land`): bare rock,
rocks, scree, shingle, sand and beaches, a beach by the surface its mappers gave it (pebbles,
gravel and cobbles are shingle; anything else, or nothing, is sand). ODbL 1.0.

The land theme is about 31 GB. The bake reads every row group's `class` column and fetches the
geometry only of the row groups that hold one of the classes above, one pickle per file under
CACHE_DIR, so a re-bake from the cache needs no network.

Each polygon is rasterised on 1 degree tiles at CELL_ARCSEC / SUPER, for each kind of ground
apart. A beach is a thin strip beside whatever stands behind it, so its samples count
BEACH_WEIGHT times. The counts are spread a little (SPREAD_CELLS), as a mapped stretch speaks for
the shore just past its ends, and a cell keeps the shares of rock and of shingle in what is mapped
round it and how far that is known (KNOWN_SHARE of a cell counts as wholly known). Only cells near
the sea are kept (SEA_REACH_NODES of ETOPO's 1 arcminute nodes from one at or under 0 m): rock
inland says nothing of a shore.

    uv run --script tools/bakers/bake_shore_ground.py data/terrain/shore_ground.bin CACHE_DIR ETOPO_TIF

Layout of `shore_ground.bin` (little-endian): the magic b"TFS1", u32 cell (arcseconds), u32 tile
count, then per tile, sorted by (south, west): i16 south and i16 west (whole degrees), u32 byte
count, and that many bytes of a zstd stream of the tile's three layers in turn (rock, shingle,
known), each u8 levels 0 to 15, rows south to north, each west to east. Rock and shingle are
shares of what is mapped; the rest of it is sand.
"""

import os
import pickle
import struct
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
import shapely

_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake import overture
from timefly_bake.log import configure, traced

MAGIC = b"TFS1"
RELEASE = "2026-11-18.0"
# The cell (arcseconds), the rasterising samples per cell side, and the levels' steps.
CELL_ARCSEC = 15
SUPER = 8
LEVELS = 15
ROCK, SHINGLE, SAND = 0, 1, 2
CLASSES = {
    "bare_rock": ROCK,
    "rock": ROCK,
    "scree": ROCK,
    "shingle": SHINGLE,
    "beach": SAND,
    "sand": SAND,
}
# The surfaces (OpenStreetMap's `surface`) that make a beach or a sand a shingle one.
STONY = {"pebblestone", "gravel", "fine_gravel", "cobblestone"}
# How many times a beach's or shingle's samples count beside those of the ground behind it.
BEACH_WEIGHT = 6.0
# The spread's standard deviation (cells).
SPREAD_CELLS = 0.8
# The weighted share of a cell that has to be mapped for the cell to be wholly known.
KNOWN_SHARE = 0.03
# How near the sea a cell has to be (ETOPO nodes, 1 arcminute).
SEA_REACH_NODES = 2


def _kind_of(cls, surface):
    """The kind of ground a feature shows and its samples' weight."""
    kind = CLASSES[cls]
    if kind == SAND and surface in STONY:
        kind = SHINGLE
    return kind, BEACH_WEIGHT if cls in ("beach", "shingle") else 1.0


def _open(key):
    import fsspec
    import pyarrow.parquet as pq

    fs = fsspec.filesystem("https", client_kwargs={"trust_env": True})
    return pq.ParquetFile(fs.open(f"{overture.HOST}/{key}", block_size=6 << 20, cache_type="readahead"))


@traced
def fetch_file(job):
    """One file's features of the wanted classes, `(id, class, surface, WKB)`, pickled."""
    import pyarrow as pa
    import pyarrow.compute as pc

    key, path = job
    if os.path.exists(path):
        return path
    wanted = pa.array(sorted(CLASSES))
    names = ("id", "class", "surface", "geometry")
    f = _open(key)
    rows = []
    for g in range(f.metadata.num_row_groups):
        for attempt in range(4):
            try:
                found = pc.is_in(f.read_row_group(g, columns=["class"]).column("class"), value_set=wanted)
                if pc.any(found).as_py():
                    t = f.read_row_group(g, columns=list(names)).filter(found)
                    rows += zip(*(t.column(n).to_pylist() for n in names))
                break
            except OSError:
                if attempt == 3:
                    raise
                f = _open(key)
    with open(path + ".tmp", "wb") as out:
        pickle.dump(rows, out)
    os.rename(path + ".tmp", path)
    return path


@traced
def features(cache, release=RELEASE, workers=8):
    """The polygons, kinds and weights of every wanted feature with an area."""
    os.makedirs(os.path.join(cache, "raw"), exist_ok=True)
    jobs = [
        (key, os.path.join(cache, "raw", f"{key.split('/')[-1][:10]}.pkl"))
        for key in sorted(overture.keys(release, "base", "land"))
    ]
    with ProcessPoolExecutor(workers) as ex:
        paths = list(ex.map(fetch_file, jobs))
    polys, kinds, weights = [], [], []
    for path in paths:
        with open(path, "rb") as f:
            rows = [r for r in pickle.load(f) if r[1] in CLASSES]
        shapes = shapely.from_wkb([r[3] for r in rows])
        areal = np.isin(shapely.get_type_id(shapes), (3, 6))
        for i in np.flatnonzero(areal):
            kind, weight = _kind_of(rows[i][1], rows[i][2])
            polys.append(shapes[i])
            kinds.append(kind)
            weights.append(weight)
    return np.array(polys), np.array(kinds), np.array(weights)


@traced
def near_sea(etopo_tif):
    """Whether each 1 arcminute cell (rows south to north from -90, columns from -180) lies
    within SEA_REACH_NODES of one at or under 0 m."""
    import rasterio
    from scipy import ndimage

    with rasterio.open(etopo_tif) as f:
        sea = f.read(1)[::-1] <= 0.0
    assert sea.shape == (180 * 60, 360 * 60), sea.shape
    size = 2 * SEA_REACH_NODES + 1
    return ndimage.maximum_filter(sea, size=size, mode=("nearest", "wrap"))


@traced
def levels(counts):
    """The three layers from a padded tile's weighted samples per cell, `counts[kind]`, each a
    share of the cell."""
    from scipy import ndimage

    rock, shingle, sand = (ndimage.gaussian_filter(c, SPREAD_CELLS, truncate=2.5) for c in counts)
    total = rock + shingle + sand
    known = np.clip(total / KNOWN_SHARE, 0.0, 1.0)
    share = np.maximum(total, 1e-9)
    return np.stack([np.rint(LEVELS * a).astype(np.uint8) for a in (rock / share, shingle / share, known)])


# The features and the sea's neighbourhood, for the forked tile workers to inherit.
_WORLD = {}
_PAD = 2


def _tile(job):
    from rasterio import features as rf
    from rasterio.transform import from_origin

    (south, west), meet = job
    n = 3600 // CELL_ARCSEC
    side = n + 2 * _PAD
    cell = 1.0 / n
    to = from_origin(west - _PAD * cell, south + 1.0 + _PAD * cell, cell / SUPER, cell / SUPER)
    polys, kinds, weights = (_WORLD[k] for k in ("polys", "kinds", "weights"))
    counts = np.zeros((3, side, side), np.float32)
    for kind in (ROCK, SHINGLE, SAND):
        for weight in np.unique(weights[meet]):
            pick = meet[(kinds[meet] == kind) & (weights[meet] == weight)]
            if len(pick) == 0:
                continue
            # Every sample a shape touches: a beach is often thinner than a sample.
            raster = rf.rasterize(
                ((polys[i], 1) for i in pick),
                out_shape=(side * SUPER, side * SUPER),
                transform=to,
                all_touched=True,
                dtype="uint8",
            )[::-1]
            counts[kind] += weight * raster.reshape(side, SUPER, side, SUPER).mean(axis=(1, 3))
    own = slice(_PAD, _PAD + n)
    out = levels(counts)[:, own, own]
    row, col = (south + 90) * 60, (west + 180) * 60
    coast = np.kron(_WORLD["sea"][row : row + 60, col : col + 60], np.ones((n // 60, n // 60), bool))
    out[:, ~coast | (out[2] == 0)] = 0
    return (south, west), out


@traced
def bake(polys, kinds, weights, sea, workers=4):
    """`{(south, west): levels}` for every tile with a known cell near the sea."""
    import multiprocessing

    _WORLD.update(polys=polys, kinds=kinds, weights=weights, sea=sea)
    tree = shapely.STRtree(polys)
    margin = _PAD * CELL_ARCSEC / 3600
    jobs = []
    for south in range(-90, 90):
        for west in range(-180, 180):
            row, col = (south + 90) * 60, (west + 180) * 60
            if not sea[row : row + 60, col : col + 60].any():
                continue
            meet = tree.query(shapely.box(west - margin, south - margin, west + 1 + margin, south + 1 + margin))
            if len(meet):
                jobs.append(((south, west), np.sort(meet)))
    out = {}
    with multiprocessing.get_context("fork").Pool(workers) as pool:
        for at, tile in pool.imap_unordered(_tile, jobs, chunksize=4):
            if tile.any():
                out[at] = tile
    return out


@traced
def write(tiles, path):
    """`shore_ground.bin` (module docs) from `bake`'s tiles."""
    import zstandard

    z = zstandard.ZstdCompressor(level=19)
    parts = [MAGIC, struct.pack("<II", CELL_ARCSEC, len(tiles))]
    for (south, west), tile in sorted(tiles.items()):
        packed = z.compress(np.ascontiguousarray(tile).tobytes())
        parts += [struct.pack("<hhI", south, west, len(packed)), packed]
    Path(path).write_bytes(b"".join(parts))


@traced
def main(argv):
    configure(None)
    out, cache, etopo_tif = argv[1:4]
    polys, kinds, weights = features(cache)
    tiles = bake(polys, kinds, weights, near_sea(etopo_tif))
    write(tiles, out)
    known = sum(int((t[2] > 0).sum()) for t in tiles.values())
    print(f"{len(polys)} polygons, {len(tiles)} tiles, {known} known cells, {os.path.getsize(out)} bytes")


if __name__ == "__main__":
    main(sys.argv)
