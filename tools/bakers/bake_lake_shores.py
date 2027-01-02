#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "scipy", "shapely>=2", "rasterio", "pyarrow", "fsspec", "aiohttp", "requests", "zstandard", "structlog"]
# ///
"""Bake fine shores for natural lakes and the rivers they run into (`data/hydrology/lake_shores.bin`).

The lake map (`lake_map.bin`) draws Natural Earth's lakes on a 3 arc-minute grid (about 5.5 km),
so the islands in a lake or in the river leaving it cannot show: the St Lawrence's Thousand
Islands, a hundred metres to a few kilometres across, are all water or all land. For each box of
`data/hydrology/lake_shores.json` this bakes OpenStreetMap's shore of the box's lake (from
Overture Maps' base theme) as a signed distance in metres, positive on land, on a grid
`cell_arcsec` apart. The game takes it as the lake's shore inside the box, at the box's level
(`timefly_core::hydrology::lakemap::lake_shores`), the way the reservoirs' shore boxes work.

The lake's water is OSM's water areas (lakes, rivers, canals, reservoirs and plain water, less
the island and islet areas on them) that join one of the box's seeds and whose Copernicus GLO-30
surface stands at most LEVEL_SLACK_M above the box's level. The DEM test cuts the water off at
the first lock or dam: above Kingston Mills the Rideau Canal stands 13 m higher, and drawing it
at Lake Ontario's level would sink the canal into a trench. Every other cell is land, ponds on
the islands included: they lie above the lake, and the game's own lakes draw them.

    uv run --script tools/bakers/bake_lake_shores.py data/hydrology/lake_shores.json data/hydrology/lake_shores.bin DEM_DIR [CACHE_DIR]

DEM_DIR holds the GLO-30 tiles under the box, named as on copernicus-dem-30m.s3.amazonaws.com
(`Copernicus_DSM_COG_10_N44_00_W077_00_DEM.tif`). Water narrower than MIN_WATER_M is left out,
then land narrower than MIN_LAND_M (or the box's `min_land_m`), as for the island boxes
(`tools/bakers/bake_islands.py`): the region's texels are about 293 m apart.

A box's `kept_land` lists circles, [lon, lat, radius in m], that stay land whatever the survey
says: with texels 293 m apart, a landmark on a cliff at the water's edge stood in the lake or on
the shore by turns, depending on where the region's grid fell.

Layout of `lake_shores.bin`: the harbour shores' layout (`tools/bakers/bake_harbours.py`) under the
magic b"TFS1", the boxes in the table's order, each with its own cell.
"""

import json
import math
import os
import struct
import sys
from pathlib import Path

import numpy as np
import shapely
from scipy import ndimage

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from bake_harbours import EARTH_RADIUS_M, LAND_CLASSES, MARGIN_CELLS, STEP_M, SUPER, _disk, fetch, polygons
from timefly_bake.log import configure, traced

MAGIC = b"TFS1"
# Water narrower than this (m) is left out.
MIN_WATER_M = 60.0
# Land narrower than this (m) is left out, unless a box says otherwise.
MIN_LAND_M = 100.0
# How far (m) above the box's level the DEM may stand under the lake's water, unless a box says
# otherwise (`level_slack_m`), as where the lake map's level is a few metres low.
LEVEL_SLACK_M = 3.0
# OSM's water areas that can belong to a lake or its river (not ponds, pools or basins).
WATER_SUBTYPES = {"lake", "river", "canal", "reservoir", "water"}
# Pixels per arc-second of the GLO-30 tiles (one pixel per arc-second below 50 degrees).
DEM_PER_ARCSEC = 1


@traced
def rows_for(box_id, release, w, s, e, n, cache, kind):
    """Overture features of `kind` (land or water) over the box, cached as tagged JSON."""
    from timefly_bake.cache import load_cache, save_cache

    path = cache and os.path.join(cache, f"lake-{kind}-{box_id}-{release}-{w:.5f}-{s:.5f}-{e:.5f}-{n:.5f}.json")
    if path and os.path.exists(path):
        return load_cache(path)
    rows = fetch(release, kind, w, s, e, n)
    if path:
        save_cache(path, rows)
    return rows


@traced
def raster_frame(bbox, cell):
    """The grid's columns and rows, and the bake's raster: its south-west pixel centre, pixel
    size and pixel counts, reaching MARGIN_CELLS past the box."""
    w, s, e, n = bbox
    cols = round((e - w) / cell) + 1
    rows = round((n - s) / cell) + 1
    r = cell / SUPER
    nx = (cols - 1 + 2 * MARGIN_CELLS) * SUPER + 1
    ny = (rows - 1 + 2 * MARGIN_CELLS) * SUPER + 1
    return cols, rows, w - MARGIN_CELLS * cell, s - MARGIN_CELLS * cell, r, nx, ny


@traced
def tile_name(lat, lon):
    """The GLO-30 tile whose south-west corner is (lat, lon) (whole degrees)."""
    ns = f"{'N' if lat >= 0 else 'S'}{abs(lat):02d}"
    ew = f"{'E' if lon >= 0 else 'W'}{abs(lon):03d}"
    return f"Copernicus_DSM_COG_10_{ns}_00_{ew}_00_DEM.tif"


@traced
def dem_at(dem_dir, lats, lons):
    """GLO-30 heights (m) at the grid of pixel centres `lats` x `lons` (degrees, on whole
    arc-seconds), rows as `lats`; NaN where no tile covers a pixel."""
    import rasterio

    out = np.full((len(lats), len(lons)), np.nan, dtype=np.float32)
    ys = np.round(np.asarray(lats) * 3600).astype(np.int64)
    xs = np.round(np.asarray(lons) * 3600).astype(np.int64)
    for lat in range(math.floor(ys.min() / 3600), math.floor(ys.max() / 3600) + 1):
        for lon in range(math.floor(xs.min() / 3600), math.floor(xs.max() / 3600) + 1):
            path = Path(dem_dir) / tile_name(lat, lon)
            if not path.exists():
                continue
            with rasterio.open(path) as src:
                tile = src.read(1)
            # Row 0 is the tile's northern edge (lat + 1); pixel centres on whole arc-seconds.
            in_y = (ys >= lat * 3600) & (ys < (lat + 1) * 3600)
            in_x = (xs >= lon * 3600) & (xs < (lon + 1) * 3600)
            ty = ((lat + 1) * 3600 - ys[in_y]) * DEM_PER_ARCSEC
            # Tiles from 50 degrees on hold fewer columns to a degree.
            tx = (xs[in_x] - lon * 3600) * tile.shape[1] // 3600
            ty = np.clip(ty, 0, tile.shape[0] - 1)
            tx = np.clip(tx, 0, tile.shape[1] - 1)
            out[np.ix_(np.flatnonzero(in_y), np.flatnonzero(in_x))] = tile[np.ix_(ty, tx)]
    return out


@traced
def open_narrow(land, dx, dy, land_m):
    """Leave out water narrower than MIN_WATER_M, then land narrower than `land_m`."""
    land = ndimage.binary_closing(land, structure=_disk(MIN_WATER_M, dx, dy), border_value=0)
    return ndimage.binary_opening(land, structure=_disk(land_m, dx, dy))


@traced
def bake_box(box, release, cell, dem_dir, cache=None):
    """One box's grid: (west, south, columns, rows, i8 distances in STEP_M, rows south to north)."""
    from rasterio import features
    from rasterio.transform import Affine

    w, s, e, n = box["bbox"]
    cols, rows, w0, s0, r, nx, ny = raster_frame(box["bbox"], cell)
    e0 = w0 + (nx - 1) * r
    n0 = s0 + (ny - 1) * r
    frame = shapely.box(w0 - r, s0 - r, e0 + r, n0 + r)
    land_rows = rows_for(box["id"], release, w0, s0, e0, n0, cache, "land")
    water_rows = rows_for(box["id"], release, w0, s0, e0, n0, cache, "water")
    water = shapely.unary_union(polygons(water_rows, lambda q: q["subtype"] in WATER_SUBTYPES)).intersection(frame)
    islands = shapely.unary_union(
        polygons(land_rows, lambda q: q["subtype"] == "land" and q["class"] in LAND_CLASSES - {"land"})
    ).intersection(frame)
    # Pixel centres at (w0 + k r, s0 + j r), rows south to north.
    transform = Affine(r, 0, w0 - r / 2, 0, r, s0 - r / 2)

    def burn(g):
        return features.rasterize(
            [(g, 1)] if not g.is_empty else [], out_shape=(ny, nx), transform=transform,
            fill=0, all_touched=False, dtype="uint8",
        ).astype(bool)

    wet = burn(water) & ~burn(islands)
    lats = s0 + np.arange(ny) * r
    lons = w0 + np.arange(nx) * r
    dem = dem_at(dem_dir, lats, lons)
    wet &= ~(dem > box["level_m"] + box.get("level_slack_m", LEVEL_SLACK_M))
    labels, _ = ndimage.label(wet)
    keep = set()
    for lon, lat in box["seeds"]:
        j, k = round((lat - s0) / r), round((lon - w0) / r)
        if not labels[j, k]:
            raise ValueError(f"{box['id']}: seed ({lon}, {lat}) is not on the lake's water")
        keep.add(labels[j, k])
    dry = ~np.isin(labels, sorted(keep))
    lat = math.radians((s + n) / 2)
    dy = r * math.pi / 180 * EARTH_RADIUS_M
    dx = dy * math.cos(lat)
    dry = open_narrow(dry, dx, dy, box.get("min_land_m", MIN_LAND_M))
    for lon, lat, radius_m in box.get("kept_land", []):
        east = (lons - lon) * math.pi / 180 * EARTH_RADIUS_M * math.cos(math.radians(lat))
        north = (lats - lat) * math.pi / 180 * EARTH_RADIUS_M
        dry |= np.hypot(east[None, :], north[:, None]) <= radius_m
    to_water = ndimage.distance_transform_edt(dry, sampling=(dy, dx))
    to_land = ndimage.distance_transform_edt(~dry, sampling=(dy, dx))
    half = 0.5 * min(dx, dy)
    sdf = np.where(dry, to_water - half, -(to_land - half))
    grid = sdf[MARGIN_CELLS * SUPER :: SUPER, MARGIN_CELLS * SUPER :: SUPER][:rows, :cols]
    assert grid.shape == (rows, cols), grid.shape
    q = np.clip(np.round(grid / STEP_M), -127, 127).astype(np.int8)
    return w, s, cols, rows, q


@traced
def read_existing_boxes(path):
    """Read raw TFS1 box records from an existing lake_shores.bin by box id."""
    data = Path(path).read_bytes()
    if data[:4] != MAGIC:
        raise SystemExit(f"{path}: bad magic {data[:4]!r}")
    (count,) = struct.unpack_from("<I", data, 4)
    pos = 8
    out = {}
    for _ in range(count):
        start = pos
        (id_len,) = struct.unpack_from("<B", data, pos)
        pos += 1
        ident = data[pos : pos + id_len].decode("utf-8")
        pos += id_len
        _, _, _, _, _, size = struct.unpack_from("<dddIII", data, pos)
        pos += 36 + size
        out[ident] = data[start:pos]
    if pos != len(data):
        raise SystemExit(f"{path}: trailing bytes ({pos} != {len(data)})")
    return out


@traced
def main(config_path, out_path, dem_dir, cache=None, patch_from=None):
    import zstandard

    existing = read_existing_boxes(patch_from) if patch_from else {}
    config = json.load(open(config_path))
    blob = bytearray(MAGIC)
    baked = []
    for box in config["boxes"]:
        if box["id"] in existing:
            baked.append(existing[box["id"]])
            continue
        cell = box.get("cell_arcsec", config["cell_arcsec"]) / 3600.0
        w, s, cols, rows, q = bake_box(box, config["release"], cell, dem_dir, cache)
        packed = zstandard.ZstdCompressor(level=19).compress(q.tobytes())
        ident = box["id"].encode()
        entry = struct.pack("<B", len(ident)) + ident
        entry += struct.pack("<dddIII", w, s, cell, cols, rows, len(packed)) + packed
        baked.append(entry)
        dry = float((q > 0).mean())
        print(f"{box['id']}: {cols}x{rows}, {dry:.0%} land, {len(packed)} bytes", file=sys.stderr)
    blob += struct.pack("<I", len(baked)) + b"".join(baked)
    open(out_path, "wb").write(bytes(blob))


if __name__ == "__main__":
    import argparse

    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--patch-from", default=None, help="Copy unchanged boxes verbatim from this file")
    ap.add_argument("config_path")
    ap.add_argument("out_path")
    ap.add_argument("dem_dir")
    ap.add_argument("cache", nargs="?", default=None)
    args = ap.parse_args()
    configure(None)
    main(args.config_path, args.out_path, args.dem_dir, args.cache, args.patch_from)
