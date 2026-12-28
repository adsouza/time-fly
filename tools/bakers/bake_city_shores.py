#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "scipy", "shapely>=2", "rasterio", "pyarrow", "fsspec", "aiohttp", "zstandard"]
# ///
"""Bake fine shores for the coastal cities (`data/hydrology/city_shores.bin`).

The coast mask (Natural Earth 1:10m at one arcminute, `coast_mask.bin`) lies up to a kilometre
off a city's quays, and the tide ran over what is built there: of the 640 coastal cities on the
GHSL maps, 2,700 km2 of built-up cells lay in its water outside the harbour boxes (2026-12-27).
The harbours (`bake_harbours.py`) are chosen by hand, and join narrow water.
The boxes of `data/hydrology/city_shores.json` move the shore to where OpenStreetMap has it, and
end the rivers there, so they can be laid by the hundred.

Each box gets a signed distance in metres, positive on land, on a grid `cell_arcsec` apart, from
OpenStreetMap's shore in Overture Maps' base theme. The game takes it in place of the coast mask
inside the box, under the island and harbour boxes (`timefly_core::hydrology::coastmask::cities`).

Water is OSM's sea (everything outside its coastline's land), and its river, canal, dock and bay
areas (`bake_harbours.WATER`) and lakes up to MASK_SLACK_M from the coast mask's water, where they join the
sea or the mask's water: a dock is water, a pond behind the quay is not, and a river the mask
fills in stays land, for the game's rivers to draw. The named seas, straits and oceans are left
out of the areas, as in `bake_islands.py`: their outlines have no holes for the islands.
Water narrower than MIN_WATER_M and land narrower than MIN_LAND_M are left out, as in the
harbours. In a box with `"entrances": true` (the marinas', `pick_marina_shores.py`) a short narrow
way between two wide waters is widened instead: a yacht basin's entrance is often 30 m across.

    uv run --script tools/bakers/bake_city_shores.py data/hydrology/city_shores.json data/hydrology/city_shores.bin [CACHE_DIR]

The features of all the boxes are read in one sweep over the release's files (some 90 seconds)
and kept in CACHE_DIR, if given, between runs.

Layout of `city_shores.bin`: the harbour shores' (`tools/bakers/bake_harbours.py`) under the magic
b"TFC1".
"""

import json
import math
import os
import struct
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from pathlib import Path

import numpy as np
import shapely
from scipy import ndimage

sys.path.insert(0, str(Path(__file__).resolve().parent))
from bake_harbours import EARTH_RADIUS_M, LAND_CLASSES, MARGIN_CELLS, STEP_M, SUPER, WATER, files, polygons  # noqa: E402
from bake_islands import OPEN_SEA, CoastMask, open_narrow, raster_frame  # noqa: E402
from timefly_bake.log import configure, traced  # noqa: E402

MAGIC = b"TFC1"
MIN_WATER_M = 60.0
MIN_LAND_M = 60.0
# How far (m) from the coast mask's water OSM's river and dock areas still count: the two surveys
# draw one river up to two kilometres apart (the Babahoyo at Guayaquil).
MASK_SLACK_M = 2_500.0
# An entrance is a narrow way at most this long (m), and is widened to this (m): enough for some
# point of the grid to lie in it at every step.
ENTRANCE_M, ENTRANCE_WIDTH_M = 250.0, 140.0
# Inshore waters OSM calls lakes: Lac Saint-Louis is part of the St
# Lawrence.
LAKES = {"lake", "reservoir"}
READERS = 12
CORNERS = ("xmin", "ymin", "xmax", "ymax")


@traced
def frame_of(box, cell):
    """The bounds of the box's raster: what its bake reads."""
    _, _, w0, s0, r, nx, ny = raster_frame(box["bbox"], cell)
    return w0 - r, s0 - r, w0 + nx * r, s0 + ny * r


@traced
def gather(url, kind, frames, path):
    """Writes the features of one file of the release that reach into some frame to `path`."""
    import fsspec
    import pyarrow as pa
    import pyarrow.parquet as pq

    def reach(w, s, e, n):
        return (frames[:, 0] < e) & (frames[:, 2] > w) & (frames[:, 1] < n) & (frames[:, 3] > s)

    fs = fsspec.filesystem("https", client_kwargs={"trust_env": True})
    f = pq.ParquetFile(fs.open(url, block_size=8 << 20))
    md = f.metadata
    names = [md.row_group(0).column(i).path_in_schema for i in range(md.num_columns)]
    columns = [names.index(f"bbox.{c}") for c in CORNERS]
    parts = []
    for g in range(md.num_row_groups):
        w, s, e, n = (md.row_group(g).column(i).statistics for i in columns)
        near = np.flatnonzero(reach(w.min, s.min, e.max, n.max))
        if not len(near):
            continue
        rows = f.read_row_group(g, columns=["subtype", "class", "geometry", "bbox"])
        bbox = rows.column("bbox").combine_chunks()
        w, s, e, n = (bbox.field(c).to_numpy(zero_copy_only=False) for c in CORNERS)
        keep = np.zeros(len(rows), bool)
        for fw, fs_, fe, fn in frames[near]:
            keep |= (w < fe) & (e > fw) & (s < fn) & (n > fs_)
        if kind == "land":
            keep &= rows.column("subtype").to_numpy(zero_copy_only=False) == "land"
        parts.append(rows.filter(pa.array(keep)))
    schema = None if parts else pa.schema([("subtype", pa.string()), ("class", pa.string()), ("geometry", pa.binary())])
    table = pa.concat_tables(parts) if parts else schema.empty_table()
    pq.write_table(table.select(["subtype", "class", "geometry"]), f"{path}.part")
    os.replace(f"{path}.part", path)


@traced
def features(release, frames, cache):
    """OSM's land and its inshore water areas near the frames, each kind as polygons."""
    import hashlib

    import pyarrow.parquet as pq

    os.makedirs(cache, exist_ok=True)
    tag = hashlib.sha256(frames.tobytes()).hexdigest()[:12]
    jobs = [
        (url, kind, frames, os.path.join(cache, f"city-{release}-{tag}-{kind}-{k}.parquet"))
        for kind in ("land", "water")
        for k, url in enumerate(files(release, kind))
    ]
    with ThreadPoolExecutor(READERS) as pool:
        list(pool.map(lambda job: os.path.exists(job[3]) or gather(*job), jobs))
    inshore = WATER - OPEN_SEA
    accept = {
        "land": lambda q: q["subtype"] == "land" and q["class"] in LAND_CLASSES,
        "water": lambda q: (q["subtype"], q["class"]) in inshore or q["subtype"] in LAKES,
    }
    out = {"land": [], "water": []}
    for _, kind, _, path in jobs:
        out[kind] += polygons(pq.read_table(path).to_pylist(), accept[kind])
    if not out["land"]:
        raise ValueError(f"Overture {release} has no land in the boxes")
    return out["land"], out["water"]


@traced
def near_mask_water(coast, w0, s0, r, nx, ny, dx, dy):
    """Where the raster lies in the coast mask's water, and where within MASK_SLACK_M of it."""
    lons = w0 + np.arange(nx) * r
    water = np.array([coast.water(s0 + j * r, lons) for j in range(ny)])
    if not water.any():
        return water, water
    return water, ndimage.distance_transform_edt(~water, sampling=(dy, dx)) <= MASK_SLACK_M


@traced
def dry_land(land, areas, in_mask, near_mask):
    """The land raster less the water areas near the mask's water that join it or the sea."""
    sea = ~land
    inner = areas & land & near_mask
    joined, _ = ndimage.label(sea | inner, structure=np.ones((3, 3)))
    open_water = np.unique(joined[sea | (inner & in_mask)])
    return land & ~(inner & np.isin(joined, open_water[open_water > 0]))


@traced
def widen_entrances(dry, wide_dry, dx, dy):
    """`wide_dry`, the land of `dry` with its narrow water filled in, less the entrances."""
    wide, _ = ndimage.label(~wide_dry, structure=np.ones((3, 3)))
    ways, _ = ndimage.label(~dry & wide_dry, structure=np.ones((3, 3)))
    out = wide_dry.copy()
    for number, (rows, cols) in enumerate(ndimage.find_objects(ways), 1):
        if math.hypot((rows.stop - rows.start) * dy, (cols.stop - cols.start) * dx) > ENTRANCE_M:
            continue
        reach_y, reach_x = (math.ceil(ENTRANCE_WIDTH_M / 2 / d) for d in (dy, dx))
        near = (
            slice(max(rows.start - reach_y, 0), rows.stop + reach_y),
            slice(max(cols.start - reach_x, 0), cols.stop + reach_x),
        )
        way = ways[near] == number
        beside = wide[near][ndimage.binary_dilation(way, structure=np.ones((3, 3)))]
        if len(np.unique(beside[beside > 0])) > 1:
            off = ndimage.distance_transform_edt(~way, sampling=(dy, dx))
            out[near] &= off > ENTRANCE_WIDTH_M / 2
    return out


@traced
def bake_box(box, cell, land, areas, coast):
    from rasterio import features as raster
    from rasterio.transform import Affine

    cols, rows, w0, s0, r, nx, ny = raster_frame(box["bbox"], cell)
    # Pixel centres at (w0 + k r, s0 + j r), rows south to north.
    transform = Affine(r, 0, w0 - r / 2, 0, r, s0 - r / 2)

    def burn(shapes):
        if not len(shapes):
            return np.zeros((ny, nx), bool)
        burnt = raster.rasterize(
            [(g, 1) for g in shapes], out_shape=(ny, nx), transform=transform, fill=0, dtype="uint8"
        )
        return burnt.astype(bool)

    w, s, _, n = box["bbox"]
    dy = r * math.pi / 180 * EARTH_RADIUS_M
    dx = dy * math.cos(math.radians((s + n) / 2))
    dry = dry_land(burn(land), burn(areas), *near_mask_water(coast, w0, s0, r, nx, ny, dx, dy))
    narrow, dry = dry, open_narrow(dry, dx, dy, MIN_LAND_M, MIN_WATER_M)
    if box.get("entrances"):
        dry = widen_entrances(narrow, dry, dx, dy)
    half = 0.5 * min(dx, dy)
    to_water = ndimage.distance_transform_edt(dry, sampling=(dy, dx)) if not dry.all() else np.full(dry.shape, 1e6)
    to_land = ndimage.distance_transform_edt(~dry, sampling=(dy, dx)) if dry.any() else np.full(dry.shape, 1e6)
    metres = np.where(dry, to_water - half, half - to_land)
    grid = metres[MARGIN_CELLS * SUPER :: SUPER, MARGIN_CELLS * SUPER :: SUPER][:rows, :cols]
    return w, s, cols, rows, np.clip(np.round(grid / STEP_M), -127, 127).astype(np.int8)


@traced
def entry(job):
    """One box of the table, and what to say of it."""
    import zstandard

    box, cell, land, areas = job
    w, s, cols, rows, grid = bake_box(box, cell, shapely.from_wkb(land), shapely.from_wkb(areas), CoastMask())
    packed = zstandard.ZstdCompressor(level=19).compress(grid.tobytes())
    ident = box["id"].encode()
    head = struct.pack("<B", len(ident)) + ident + struct.pack("<dddIII", w, s, cell, cols, rows, len(packed))
    return head + packed, f"{box['id']}: {cols}x{rows}, {(grid > 0).mean():.0%} land, {len(packed)} bytes"


@traced
def main(config_path, out_path, cache=None):
    config = json.loads(Path(config_path).read_text())
    cell = config["cell_arcsec"] / 3600.0
    boxes = config["boxes"]
    frames = np.array([frame_of(b, cell) for b in boxes])
    with tempfile.TemporaryDirectory() as scratch:
        land, water = features(config["release"], frames, cache or scratch)
    trees = [(np.array(g, dtype=object), shapely.STRtree(g)) for g in (land, water)]

    def jobs():
        for box, frame in zip(boxes, frames, strict=True):
            near = [shapely.to_wkb(g[np.sort(tree.query(shapely.box(*frame)))]) for g, tree in trees]
            yield box, cell, *near

    blob = bytearray(MAGIC + struct.pack("<I", len(boxes)))
    with ProcessPoolExecutor(max_workers=max(1, (os.cpu_count() or 2) - 1)) as pool:
        for part, said in pool.map(entry, jobs()):
            blob += part
            print(said, file=sys.stderr)
    Path(out_path).write_bytes(bytes(blob))


if __name__ == "__main__":
    if len(sys.argv) not in (3, 4):
        sys.exit(__doc__)
    configure(None)
    main(*sys.argv[1:])
