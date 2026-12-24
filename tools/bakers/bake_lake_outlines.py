#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "scipy", "shapely>=2", "rasterio", "pyarrow", "fsspec", "aiohttp", "requests", "zstandard", "structlog", "netCDF4"]
# ///
"""Bake the shoreline of every lake on the lake map (`data/hydrology/lake_outlines.bin`).

The hydrology holds a lake as nodes 10 km apart, so the shore of a lake drawn from its nodes fell
wherever bumpy ground crossed the lake's level: Qinghai Lake's flat shore was all ponds, shoals and
right-angled teeth (Tony, 2026-12-24). For each lake of `lake_map.bin` this bakes OpenStreetMap's
shore (the water areas of Overture Maps' base theme) as a signed distance in metres, positive on
land, on a grid CELL_ARCSEC apart. The game draws the lake's shore from it
(`timefly_core::hydrology::lake_outlines`).

A lake's water is every OSM lake, reservoir or plain water area lying mostly on Natural Earth's
outline of it, or covering a good part of that outline. Where OSM has too little of the lake
(unmapped lakes in northern Canada, salt lakes that come and go), its water is Natural Earth's
outline. Lakes at one level (the bays Natural Earth splits off Lake Superior) share their water, so
that where their boxes overlap they agree. A box reaches MARGIN_KM past its lake: further than the
lake's nodes can lay water.

    uv run --script tools/bakers/bake_lake_outlines.py LAKES_ZIP OUT [CACHE_DIR]

LAKES_ZIP is `data/raw/naturalearth/ne_10m_lakes.zip` (`timefly-fetch`), which must be the file
`lake_map.bin` was baked from. The fetch reads about 9 GB in two minutes and keeps 0.5 GB in
CACHE_DIR; the bake then takes about two minutes on four cores.

Layout: the harbour shores' (`tools/bakers/bake_harbours.py`) under the magic b"TFO1". Box k is
lake k + 1 of the lake map, and its id is that number.
"""

import math
import os
import pickle
import struct
import sys
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from pathlib import Path

import numpy as np
import shapely
from scipy import ndimage

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from bake_harbours import EARTH_RADIUS_M, STEP_M, files
from timefly_bake import lakemap
from timefly_bake.log import configure, traced

MAGIC = b"TFO1"
RELEASE = "2026-11-18.0"
CELL_ARCSEC = 15
# Raster cells per grid cell: the shore is traced this much finer than the grid stores it.
SUPER = 3
MARGIN_KM = 22.0
# OSM areas that can be a lake's water (its rivers are the hydrology's).
WATER_SUBTYPES = ("lake", "reservoir", "water")
# Areas narrower than this (degrees) both ways are ponds: not read.
MIN_EXTENT_DEG = 0.01
SIMPLIFY_DEG = 0.0003
# An area is a lake's when this share of it lies on Natural Earth's outline, or when it covers
# this share of the outline.
SHARE_OF_AREA = 0.5
SHARE_OF_OUTLINE = 0.1
# OSM has the lake when its areas cover this share of the outline and hold this share of its area.
MIN_COVERED = 0.3
MIN_AREA = 0.5
# Lakes whose levels lie this close (m) are one water where their boxes overlap.
SAME_LEVEL_M = 0.5
LAKE_MAP = Path(__file__).resolve().parents[2] / "data" / "hydrology" / "lake_map.bin"


@traced
def outlines(lakes_zip):
    """Natural Earth's outline of each lake of the lake map, in its order, and their levels."""
    features = lakemap.lake_features(lakes_zip)
    ids = lakemap.rasterise(features)
    present = np.unique(ids[ids > 0])
    shipped, levels = lakemap.decode(LAKE_MAP.read_bytes())
    if len(present) != len(levels) or not np.array_equal(ids > 0, shipped > 0):
        raise ValueError(f"{lakes_zip} is not the file lake_map.bin was baked from")
    out = []
    for i in present:
        shape = shapely.Polygon()
        for ring in features[i - 1][1]:
            shape = shape.symmetric_difference(shapely.make_valid(shapely.Polygon(ring)))
        out.append(shape)
    return out, levels


def _group_waters(fs, url, group, tree):
    """The water areas of one row group that meet a lake's outline (box to outline), as WKB."""
    import pyarrow as pa
    import pyarrow.compute as pc
    import pyarrow.parquet as pq

    f = pq.ParquetFile(fs.open(url, block_size=1 << 20))
    t = f.read_row_group(group, columns=["id", "subtype", "bbox"])
    box = t.column("bbox")
    x0, y0, x1, y1 = (np.asarray(pc.struct_field(box, k)) for k in ("xmin", "ymin", "xmax", "ymax"))
    kept = np.maximum(x1 - x0, y1 - y0) > MIN_EXTENT_DEG
    kept &= np.asarray(pc.is_in(t.column("subtype"), value_set=pa.array(WATER_SUBTYPES)))
    at = np.flatnonzero(kept)
    if len(at):
        hit = tree.query(shapely.box(x0[at], y0[at], x1[at], y1[at]), predicate="intersects")[0]
        at = at[np.unique(hit)]
    if not len(at):
        return []
    rows = pa.array(at)
    ids = t.column("id").take(rows).to_pylist()
    shapes = f.read_row_group(group, columns=["geometry"]).column("geometry").take(rows).to_pylist()
    return list(zip(ids, shapes))


@traced
def waters(shapes, cache):
    """OSM's water areas that meet the outlines `shapes`, by id."""
    path = cache and Path(cache) / f"lake-waters-{RELEASE}.pkl"
    if path and path.exists():
        return pickle.loads(path.read_bytes())
    import fsspec
    import pyarrow.parquet as pq

    fs = fsspec.filesystem("https", client_kwargs={"trust_env": True})
    bounds = shapely.bounds(shapes)
    tree = shapely.STRtree(shapes)

    def groups(url):
        md = pq.ParquetFile(fs.open(url, block_size=1 << 20)).metadata
        names = [md.row_group(0).column(i).path_in_schema for i in range(md.num_columns)]
        at = [names.index(f"bbox.{k}") for k in ("xmin", "ymin", "xmax", "ymax")]
        for g in range(md.num_row_groups):
            s = [md.row_group(g).column(i).statistics for i in at]
            w, south, e, n = s[0].min, s[1].min, s[2].max, s[3].max
            if ((bounds[:, 0] < e) & (bounds[:, 2] > w) & (bounds[:, 1] < n) & (bounds[:, 3] > south)).any():
                yield url, g

    with ThreadPoolExecutor(12) as pool:
        wanted = [g for found in pool.map(lambda u: list(groups(u)), files(RELEASE, "water")) for g in found]
        found = pool.map(lambda g: _group_waters(fs, *g, tree), wanted)
        out = sorted({i: shape for rows in found for i, shape in rows}.items())
    if path:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(pickle.dumps(out))
    return out


def _simple(wkb):
    shape = shapely.simplify(shapely.make_valid(shapely.from_wkb(wkb)), SIMPLIFY_DEG)
    return shapely.make_valid(shape)


def _lake_water(outline, areas):
    """A lake's water from the OSM `areas` that meet its outline, or None where OSM has too little."""
    own = []
    for a in areas:
        shared = shapely.intersection(a, outline).area
        if shared >= SHARE_OF_AREA * a.area or shared >= SHARE_OF_OUTLINE * outline.area:
            own.append(a)
    if not own:
        return None
    covered = sum(shapely.intersection(a, outline).area for a in own)
    if covered < MIN_COVERED * outline.area or sum(a.area for a in own) < MIN_AREA * outline.area:
        return None
    return shapely.GeometryCollection([p for a in own for p in shapely.get_parts(a) if p.geom_type == "Polygon"])


def _with_margin(bounds):
    """`bounds` (degrees) grown by MARGIN_KM."""
    w, s, e, n = bounds
    up = math.degrees(MARGIN_KM * 1000.0 / EARTH_RADIUS_M)
    side = up / math.cos(math.radians(max(abs(s), abs(n))))
    return max(w - side, -180.0), max(s - up, -90.0), min(e + side, 180.0), min(n + up, 90.0)


def _bake_box(job):
    """One lake's box: (west, south, columns, rows, i8 distances in STEP_M, rows south to north)."""
    from rasterio import features
    from rasterio.transform import Affine

    (w, s, e, n), shapes = job
    cell = CELL_ARCSEC / 3600.0
    lat = math.radians((s + n) / 2)
    # Grid lines on whole cells, so that overlapping boxes hold the same distances.
    west, south = math.floor(w / cell) * cell, math.floor(s / cell) * cell
    cols, rows = math.ceil((e - west) / cell) + 1, math.ceil((n - south) / cell) + 1
    r = cell / SUPER
    nx, ny = (cols - 1) * SUPER + 1, (rows - 1) * SUPER + 1
    wet = features.rasterize(
        [(shape, 1) for shape in shapes if not shape.is_empty],
        out_shape=(ny, nx),
        transform=Affine(r, 0, west - r / 2, 0, r, south - r / 2),
        dtype="uint8",
    ).astype(bool)
    dy = math.radians(r) * EARTH_RADIUS_M
    dx = dy * math.cos(lat)
    half = 0.5 * min(dx, dy)
    take = (slice(None, None, SUPER), slice(None, None, SUPER))
    to_water = ndimage.distance_transform_edt(~wet, sampling=(dy, dx))[take].astype(np.float32)
    to_land = ndimage.distance_transform_edt(wet, sampling=(dy, dx))[take].astype(np.float32)
    distance = np.where(wet[take], half - to_land, to_water - half)
    return west, south, cols, rows, np.clip(np.round(distance / STEP_M), -127, 127).astype(np.int8)


def _pack(job):
    import zstandard

    west, south, cols, rows, q = _bake_box(job)
    return west, south, cols, rows, zstandard.ZstdCompressor(level=19).compress(q.tobytes()), bool((q < 0).any())


@traced
def main(lakes_zip, out_path, cache=None):
    shapes, levels = outlines(lakes_zip)
    found = waters(shapes, cache)
    with ProcessPoolExecutor() as pool:
        areas = np.array(list(pool.map(_simple, [w for _, w in found], chunksize=64)), dtype=object)
        near = shapely.STRtree(areas).query(shapes, predicate="intersects")
        of = [areas[near[1][near[0] == k]].tolist() for k in range(len(shapes))]
        water = list(pool.map(_lake_water, shapes, of, chunksize=8))
        unmapped = sum(w is None for w in water)
        water = [shape if w is None else w for w, shape in zip(water, shapes)]
        bounds = shapely.bounds(np.array([shapely.GeometryCollection([a, b]) for a, b in zip(water, shapes)]))
        jobs = []
        for k, level in enumerate(levels):
            w, s, e, n = _with_margin(bounds[k])
            meets = (bounds[:, 0] < e) & (bounds[:, 2] > w) & (bounds[:, 1] < n) & (bounds[:, 3] > s)
            one = np.flatnonzero(meets & (np.abs(levels - level) <= SAME_LEVEL_M))
            jobs.append(((w, s, e, n), [water[j] for j in one]))
        boxes = list(pool.map(_pack, jobs, chunksize=4))
    blob = bytearray(MAGIC + struct.pack("<I", len(boxes)))
    for k, (west, south, cols, rows, packed, wet) in enumerate(boxes, 1):
        if not wet:
            raise ValueError(f"lake {k} has no water")
        ident = str(k).encode()
        blob += struct.pack("<B", len(ident)) + ident
        blob += struct.pack("<dddIII", west, south, CELL_ARCSEC / 3600.0, cols, rows, len(packed)) + packed
    Path(out_path).write_bytes(bytes(blob))
    print(f"{len(boxes)} lakes, {unmapped} from Natural Earth's outline, {len(blob)} bytes", file=sys.stderr)


if __name__ == "__main__":
    if len(sys.argv) not in (3, 4):
        sys.exit(__doc__)
    configure(None)
    main(*sys.argv[1:])
