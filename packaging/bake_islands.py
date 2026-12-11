#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "scipy", "scikit-image", "shapely>=2", "rasterio", "pyarrow", "fsspec", "aiohttp", "requests", "zstandard"]
# ///
"""Bake fine shores for small-island coasts (`data/hydrology/islands.bin`).

The coast mask (Natural Earth 1:10m at one arcminute, `coast_mask.bin`) loses small islands
twice over: Natural Earth merges an archipelago of islets into a few lumps (the Ten Thousand
Islands' 1,200 mangrove islands are six blobs), and its rows lie 1.85 km apart, so a key a few
hundred metres wide between two rows breaks up or vanishes (the Florida Keys from Long Key to
Marathon, Key West in specks). For each box of `data/hydrology/islands.json` this bakes
OpenStreetMap's shore (from Overture Maps' base theme: the coastline's land and OSM's island and
islet areas) as a signed distance in metres, positive on land, on a grid `cell_arcsec` apart
(the file's, or the box's own). The game takes it in place of the coast mask inside the box
(`timefly_core::hydrology::coastmask::islands`).

Water is everything outside that land: a lake inside an island stays land, as in Natural Earth.
Unlike a harbour's shore (`packaging/bake_harbours.py`), no river or canal area is joined to the
sea: the boxes are for islands, and the coast mask's estuaries stay as they are.

    uv run --script packaging/bake_islands.py data/hydrology/islands.json data/hydrology/islands.bin [CACHE_DIR]

Water narrower than MIN_WATER_M (a mangrove creek) is left out, and land narrower than
MIN_LAND_M (or the box's `min_land_m`): the region's texels are about 293 m apart, and an islet a
third of that across would land on a texel only here and there, a speck of land the size of a
texel. Islands from there up are kept at their true size; nothing is widened, so the water
between islets in a maze stays open.

Layout of `islands.bin`: the harbour shores' layout (`packaging/bake_harbours.py`) under the
magic b"TFI1", each box with its own cell.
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
_BAKE = str(Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from bake_harbours import EARTH_RADIUS_M, LAND_CLASSES, MARGIN_CELLS, STEP_M, SUPER, _disk, fetch, polygons
from timefly_bake.log import configure, traced

MAGIC = b"TFI1"
# Water narrower than this (m) is left out.
MIN_WATER_M = 60.0
# Land narrower than this (m) is left out, unless a box says otherwise.
MIN_LAND_M = 100.0


@traced
def land_rows_for(box_id, release, w, s, e, n, cache):
    import pickle

    path = cache and os.path.join(cache, f"island-{box_id}-{release}-{w:.5f}-{s:.5f}-{e:.5f}-{n:.5f}.pkl")
    if path and os.path.exists(path):
        return pickle.load(open(path, "rb"))
    rows = fetch(release, "land", w, s, e, n)
    if path:
        os.makedirs(cache, exist_ok=True)
        pickle.dump(rows, open(path, "wb"))
    return rows


@traced
def open_narrow(land, dx, dy, land_m):
    """Leave out water narrower than MIN_WATER_M, then land narrower than `land_m`."""
    land = ndimage.binary_closing(land, structure=_disk(MIN_WATER_M, dx, dy), border_value=0)
    return ndimage.binary_opening(land, structure=_disk(land_m, dx, dy))


@traced
def bake_box(box, release, cell, cache=None):
    from rasterio import features
    from rasterio.transform import Affine

    w, s, e, n = box["bbox"]
    cols = round((e - w) / cell) + 1
    rows = round((n - s) / cell) + 1
    w0 = w - MARGIN_CELLS * cell
    s0 = s - MARGIN_CELLS * cell
    r = cell / SUPER
    nx = (cols - 1 + 2 * MARGIN_CELLS) * SUPER + 1
    ny = (rows - 1 + 2 * MARGIN_CELLS) * SUPER + 1
    e0 = w0 + (nx - 1) * r
    n0 = s0 + (ny - 1) * r
    frame = shapely.box(w0 - r, s0 - r, e0 + r, n0 + r)
    rows_in = land_rows_for(box["id"], release, w0, s0, e0, n0, cache)
    land = shapely.unary_union(
        polygons(rows_in, lambda q: q["subtype"] == "land" and q["class"] in LAND_CLASSES)
    ).intersection(frame)
    # Pixel centres at (w0 + k r, s0 + j r), rows south to north.
    transform = Affine(r, 0, w0 - r / 2, 0, r, s0 - r / 2)
    dry = features.rasterize(
        [(land, 1)] if not land.is_empty else [], out_shape=(ny, nx), transform=transform,
        fill=0, all_touched=False, dtype="uint8",
    ).astype(bool)
    lat = math.radians((s + n) / 2)
    dy = r * math.pi / 180 * EARTH_RADIUS_M
    dx = dy * math.cos(lat)
    dry = open_narrow(dry, dx, dy, box.get("min_land_m", MIN_LAND_M))
    to_water = ndimage.distance_transform_edt(dry, sampling=(dy, dx))
    to_land = ndimage.distance_transform_edt(~dry, sampling=(dy, dx))
    half = 0.5 * min(dx, dy)
    sdf = np.where(dry, to_water - half, -(to_land - half))
    grid = sdf[MARGIN_CELLS * SUPER :: SUPER, MARGIN_CELLS * SUPER :: SUPER][:rows, :cols]
    assert grid.shape == (rows, cols), grid.shape
    q = np.clip(np.round(grid / STEP_M), -127, 127).astype(np.int8)
    return w, s, cols, rows, q


@traced
def main(config_path, out_path, cache=None):
    import zstandard

    config = json.load(open(config_path))
    blob = bytearray(MAGIC)
    blob += struct.pack("<I", len(config["boxes"]))
    for box in config["boxes"]:
        cell = box.get("cell_arcsec", config["cell_arcsec"]) / 3600.0
        w, s, cols, rows, q = bake_box(box, config["release"], cell, cache)
        packed = zstandard.ZstdCompressor(level=19).compress(q.tobytes())
        ident = box["id"].encode()
        blob += struct.pack("<B", len(ident)) + ident
        blob += struct.pack("<dddIII", w, s, cell, cols, rows, len(packed))
        blob += packed
        dry = float((q > 0).mean())
        print(f"{box['id']}: {cols}x{rows}, {dry:.0%} land, {len(packed)} bytes", file=sys.stderr)
    open(out_path, "wb").write(bytes(blob))


if __name__ == "__main__":
    if len(sys.argv) not in (3, 4):
        sys.exit(__doc__)
    configure(None)
    main(*sys.argv[1:])
