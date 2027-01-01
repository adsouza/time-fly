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

Water is everything outside that land (a lake inside an island stays land, as in Natural Earth),
and OSM's river, canal and bay areas (`bake_harbours.WATER`) where the coast mask holds water
too. OSM's coastline crosses a river at its mouth, so the Ems below Emden, the Mississippi's
passes and Kvarken's river mouths are land in OSM's coastline land but water in the coast mask:
they stay water. A river the coast mask fills in stays land, for the game's rivers to draw; no
estuary is pushed further inland than either survey draws it. A named sea's, strait's or ocean's area is
left out of these: OSM draws the Aegean as one outline with no holes for its islands, and every
island the coast mask had lost (Delos, 5 km long) went under it.

A box with `wetland_land` counts OSM's wetland areas as land too. In the Indus delta OSM's
coastline runs along the landward edge of the tidal mangroves, and the mangrove islands between
the creeks are mapped outside it as natural=wetland: as water they flooded the delta tens of
kilometres inland, and as land they leave the creeks between them open.

    uv run --script tools/bakers/bake_islands.py data/hydrology/islands.json data/hydrology/islands.bin [CACHE_DIR]

Water narrower than MIN_WATER_M (or the box's `min_water_m`: a mangrove creek) is left out, and
land narrower than MIN_LAND_M (or the box's `min_land_m`): the region's texels are about 293 m
apart, and an islet a third of that across would land on a texel only here and there, a speck
of land the size of a texel. A creek a texel or less wide breaks into a string of pools on the
region's grid, so the Indus delta leaves out creeks narrower than 250 m. Islands from there
up are kept at their true size; nothing is widened, so the water between islets in a maze stays
open.

A box wider or taller than MAX_TILE_DEG is baked as overlapping tiles `<id>-1`, `<id>-2`, ...
(row by row from the south-west), each reaching TILE_OVERLAP_DEG into the next, so the bake's
rasters stay a few hundred megabytes and the game's blend across a tile's edge falls inside its
neighbour (where boxes overlap, the game takes the one a point lies deepest inside). The box's
features are fetched once.

Layout of `islands.bin`: the harbour shores' layout (`tools/bakers/bake_harbours.py`) under the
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
_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from bake_harbours import EARTH_RADIUS_M, LAND_CLASSES, MARGIN_CELLS, STEP_M, SUPER, WATER, _disk, fetch, polygons
from timefly_bake.log import configure, traced

MAGIC = b"TFI1"
# Water narrower than this (m) is left out.
MIN_WATER_M = 60.0
# Land narrower than this (m) is left out, unless a box says otherwise.
MIN_LAND_M = 100.0
# The largest tile (degrees a side) baked at once, and how far tiles overlap (degrees): more than
# twice the game's 1.5 km blend.
MAX_TILE_DEG = 1.5
TILE_OVERLAP_DEG = 0.05


# Water areas that hold islands without leaving them out (see above).
OPEN_SEA = {("ocean", "ocean"), ("physical", "sea"), ("physical", "strait")}

COAST_MASK = Path(__file__).resolve().parents[2] / "data" / "hydrology" / "coast_mask.bin"


@traced
def land_rows_for(box_id, release, w, s, e, n, cache, kind="land"):
    import pickle

    tag = "island" if kind == "land" else f"island-{kind}"
    path = cache and os.path.join(cache, f"{tag}-{box_id}-{release}-{w:.5f}-{s:.5f}-{e:.5f}-{n:.5f}.pkl")
    if path and os.path.exists(path):
        with open(path, "rb") as fh:
            return pickle.load(fh)
    rows = fetch(release, kind, w, s, e, n)
    if path:
        os.makedirs(cache, exist_ok=True)
        with open(path, "wb") as fh:
            pickle.dump(rows, fh)
    return rows


class CoastMask:
    """`timefly_core::hydrology::coastmask`'s land function, vectorised along a parallel: its
    sign is all the bake needs. The table (`coast_mask.bin`): 8 header bytes, HEIGHT + 1 u32 run
    offsets, then (start, end) u16 pairs in thirds of an arcminute of longitude."""

    WIDTH, HEIGHT, UNITS = 21600, 10800, 3.0

    def __init__(self, path=COAST_MASK):
        b = Path(path).read_bytes()
        self.offsets = np.frombuffer(b, "<u4", self.HEIGHT + 1, 8).astype(np.int64)
        self.runs = np.frombuffer(b, "<u2", offset=8 + 4 * (self.HEIGHT + 1)).reshape(-1, 2).astype(float)
        self.world = self.WIDTH * self.UNITS

    def _edge(self, row, x):
        limit = 4.0 * self.UNITS
        first, stop = self.offsets[row], self.offsets[row + 1]
        if first == stop:
            return np.full_like(x, -limit)
        starts, ends = self.runs[first:stop, 0], self.runs[first:stop, 1]
        k = np.searchsorted(ends, x, side="right")
        past = k == len(ends)
        kk = np.where(past, 0, k)
        start = np.where(past, starts[0] + self.world, starts[kk])
        end = np.where(past, ends[0] + self.world, ends[kk])
        prev = np.where(k == 0, ends[-1] - self.world, ends[np.maximum(k - 1, 0)])
        outside = -np.minimum(np.minimum(x - prev, start - x), limit)
        inside = np.minimum(np.minimum(x - start, end - x), limit)
        return np.where(x < start, outside, inside)

    def water(self, lat, lons):
        """Whether the coast mask holds water at `lat` along `lons` (degrees)."""
        y = min(max((90.0 - lat) * 60.0 - 0.5, 0.0), self.HEIGHT - 1)
        row = int(math.floor(y))
        x = np.mod((np.asarray(lons) + 180.0) * 60.0 * self.UNITS, self.world)
        a = self._edge(row, x)
        b = self._edge(min(row + 1, self.HEIGHT - 1), x)
        return a + (b - a) * (y - row) <= 0.0


@traced
def open_narrow(land, dx, dy, land_m, water_m=MIN_WATER_M):
    """Leave out water narrower than `water_m`, then land narrower than `land_m`."""
    land = ndimage.binary_closing(land, structure=_disk(water_m, dx, dy), border_value=0)
    return ndimage.binary_opening(land, structure=_disk(land_m, dx, dy))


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
def tiles(box):
    """The box, or its overlapping tiles if it is larger than MAX_TILE_DEG a side."""
    w, s, e, n = box["bbox"]
    kx = max(1, math.ceil((e - w) / MAX_TILE_DEG))
    ky = max(1, math.ceil((n - s) / MAX_TILE_DEG))
    if kx == ky == 1:
        return [box]
    out = []
    for j in range(ky):
        for i in range(kx):
            tw = w + (e - w) * i / kx - (TILE_OVERLAP_DEG / 2 if i else 0)
            te = w + (e - w) * (i + 1) / kx + (TILE_OVERLAP_DEG / 2 if i < kx - 1 else 0)
            ts = s + (n - s) * j / ky - (TILE_OVERLAP_DEG / 2 if j else 0)
            tn = s + (n - s) * (j + 1) / ky + (TILE_OVERLAP_DEG / 2 if j < ky - 1 else 0)
            out.append({**box, "id": f"{box['id']}-{len(out) + 1}", "bbox": [tw, ts, te, tn]})
    return out


@traced
def box_land(box, release, cell, cache=None):
    """OSM's land and its river, canal and bay areas over the whole box and its margin, each
    fetched once."""
    _, _, w0, s0, r, nx, ny = raster_frame(box["bbox"], cell)
    e0, n0 = w0 + (nx - 1) * r, s0 + (ny - 1) * r
    land_rows = land_rows_for(box["id"], release, w0, s0, e0, n0, cache)
    water_rows = land_rows_for(box["id"], release, w0, s0, e0, n0, cache, kind="water")
    wetland = box.get("wetland_land", False)
    land = shapely.unary_union(
        polygons(
            land_rows,
            lambda q: (q["subtype"] == "land" and q["class"] in LAND_CLASSES)
            or (wetland and q["subtype"] == "wetland"),
        )
    )
    inshore = WATER - OPEN_SEA
    areas = shapely.unary_union(polygons(water_rows, lambda q: (q["subtype"], q["class"]) in inshore))
    return land, areas


@traced
def bake_box(box, cell, all_land, coast=None):
    from rasterio import features
    from rasterio.transform import Affine

    w, s, e, n = box["bbox"]
    cols, rows, w0, s0, r, nx, ny = raster_frame(box["bbox"], cell)
    e0 = w0 + (nx - 1) * r
    n0 = s0 + (ny - 1) * r
    frame = shapely.box(w0 - r, s0 - r, e0 + r, n0 + r)
    all_dry, all_areas = all_land
    land = all_dry.intersection(frame)
    areas = all_areas.intersection(frame)
    # Pixel centres at (w0 + k r, s0 + j r), rows south to north.
    transform = Affine(r, 0, w0 - r / 2, 0, r, s0 - r / 2)

    def burn(g):
        return features.rasterize(
            [(g, 1)] if not g.is_empty else [], out_shape=(ny, nx), transform=transform,
            fill=0, all_touched=False, dtype="uint8",
        ).astype(bool)

    dry = burn(land)
    # A river, canal or bay area inside the coastline's land is water where the coast mask's is.
    coast = coast or CoastMask()
    wet_area = burn(areas) & dry
    lons = w0 + np.arange(nx) * r
    for j in np.flatnonzero(wet_area.any(axis=1)):
        cols_j = np.flatnonzero(wet_area[j])
        dry[j, cols_j] &= ~coast.water(s0 + j * r, lons[cols_j])
    lat = math.radians((s + n) / 2)
    dy = r * math.pi / 180 * EARTH_RADIUS_M
    dx = dy * math.cos(lat)
    dry = open_narrow(
        dry, dx, dy, box.get("min_land_m", MIN_LAND_M), box.get("min_water_m", MIN_WATER_M)
    )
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
    baked = []
    coast = CoastMask()
    for box in config["boxes"]:
        cell = box.get("cell_arcsec", config["cell_arcsec"]) / 3600.0
        all_land = box_land(box, config["release"], cell, cache)
        for tile in tiles(box):
            w, s, cols, rows, q = bake_box(tile, cell, all_land, coast)
            packed = zstandard.ZstdCompressor(level=19).compress(q.tobytes())
            ident = tile["id"].encode()
            entry = struct.pack("<B", len(ident)) + ident
            entry += struct.pack("<dddIII", w, s, cell, cols, rows, len(packed)) + packed
            baked.append(entry)
            dry = float((q > 0).mean())
            print(f"{tile['id']}: {cols}x{rows}, {dry:.0%} land, {len(packed)} bytes", file=sys.stderr)
    blob += struct.pack("<I", len(baked)) + b"".join(baked)
    open(out_path, "wb").write(bytes(blob))


if __name__ == "__main__":
    if len(sys.argv) not in (3, 4):
        sys.exit(__doc__)
    configure(None)
    main(*sys.argv[1:])
