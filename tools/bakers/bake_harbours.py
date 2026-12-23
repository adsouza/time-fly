#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "scipy", "scikit-image", "shapely>=2", "rasterio", "pyarrow", "fsspec", "aiohttp", "zstandard"]
# ///
"""Bake fine shores for harbours and straits (`data/hydrology/harbours.bin`).

The coast mask (Natural Earth 1:10m at one arcminute, `coast_mask.bin`) samples the shore on
rows 1.85 km apart, so a harbour or strait narrower than that is land: Port Jackson under the
Sydney Harbour Bridge, the East River under the Brooklyn Bridge, the Golden Horn. For each box
of `data/hydrology/harbours.json` this bakes OpenStreetMap's shore (from Overture Maps' base
theme, which carries OSM's coastline land and water areas) as a signed distance in metres,
positive on land, on a grid `cell_arcsec` apart. The game blends it over the coast mask
(`timefly_core::hydrology::coastmask`).

Water is OSM's sea (outside the coastline's land) and every river, canal, dock or other water
area joined to it inside the box, or to one of the box's `seeds`. Lakes and ponds that touch
no sea stay land, as in Natural Earth's land, unless a seed lies in one (the IJsselmeer). A water
area holding one of the box's `exclude` points is left out: a river the region draws as a river
(the Mississippi through New Orleans), whose own course would otherwise end where it met the
box's water and leave the river below it undrawn. The box's `exclude_clear_m` leaves out its
water within that distance of the excluded areas too: canals that meet the river (the Harvey and
Algiers canals) drew the region's course of the Mississippi down them.

    uv run --script tools/bakers/bake_harbours.py data/hydrology/harbours.json data/hydrology/harbours.bin [CACHE_DIR]

Water narrower than MIN_WIDTH_M, and land narrower (a pier, a breakwater, an islet), are left
out: the region's texels are about 293 m apart, and a creek a texel never lands on would only
speckle the land with the sea's colour where one does. Water from there up to DRAWN_WIDTH_M
wide (the Thames through London, 250 to 300 m) is widened toward it about its middle, by at most
WIDEN_M: narrower, the texels fall on it only here and there and draw it as a string of pools. Set
`widen_channels` to false to retain the surveyed banks beside dense waterfront buildings. A
box's `min_water_m` leaves out more of its narrow water: Venice's canals (the Grand Canal 30 to
90 m) are drawn at their true width as canals (`tools/bakers/bake_venice.py`), not widened into a
string of round pools over the islands. A box's `painted_canals` (a reach id prefix) leaves out
the water along those canal reaches in `data/landmarks/canal_sources`, out
to PAINTED_CLEAR_M past their banks, where it is narrower than PAINTED_WIDE_M: the terrain paints
them at their true width (Amsterdam's canals and the Amstel, `tools/bakers/bake_amsterdam.py`), and
the grid drew the Amstel three times too wide. CACHE_DIR, if given, keeps each box's Overture
features between runs.

Layout of `harbours.bin` (little-endian), read by `timefly_core::hydrology::coastmask`:
b"TFH1", u32 box count, then per box: u8 id length, the id (UTF-8), f64 west and south
(degrees), f64 cell (degrees), u32 columns and rows, u32 byte length, then that many bytes of
zstd holding columns x rows i8, rows south to north, each west to east: the signed distance at
(west + i cell, south + j cell) in units of STEP_M, clamped to +-127.
"""

import json
import math
import struct
import sys
from pathlib import Path

import numpy as np
import shapely
from scipy import ndimage

_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake import overture  # noqa: E402
from timefly_bake.log import configure, traced  # noqa: E402

STEP_M = 8.0
# Water and land narrower than this (m) are left out.
MIN_WIDTH_M = 60.0
# Water narrower than this (m) is widened toward it, by at most WIDEN_M: about a region texel's
# diagonal, less a little.
DRAWN_WIDTH_M = 350.0
WIDEN_M = 100.0
# Water along a painted canal (`painted_canals`) is left out this far (m) past its banks, unless
# it is part of water at least PAINTED_WIDE_M wide (the IJ at the Amstel's mouth).
PAINTED_CLEAR_M = 40.0
PAINTED_WIDE_M = 150.0
REPO = Path(__file__).resolve().parents[2]
# Fetched and rasterised this far past each box, so distances at its edge see the shore beyond.
MARGIN_CELLS = 60
# Raster cells per grid cell: the shore is traced this much finer than the grid stores it.
SUPER = 4
EARTH_RADIUS_M = 6_371_000.0

LAND_CLASSES = {"land", "island", "islet"}
# Water areas that may join the sea. Lakes, reservoirs, ponds and pools never do.
WATER = {
    ("river", "river"),
    ("canal", "canal"),
    ("water", "water"),
    ("water", "dock"),
    ("water", "basin"),
    ("water", "lagoon"),
    ("lake", "lagoon"),
    ("ocean", "ocean"),
    ("physical", "bay"),
    ("physical", "strait"),
    ("physical", "sea"),
}


@traced
def files(release, kind):
    return [f"{overture.HOST}/{k}" for k in overture.keys(release, "base", kind)]


@traced
def fetch(release, kind, w, s, e, n):
    """Overture features of `kind` whose bbox meets the box, reading only row groups whose
    statistics meet it."""
    import fsspec
    import pyarrow.compute as pc
    import pyarrow.parquet as pq

    fs = fsspec.filesystem("https", client_kwargs={"trust_env": True})
    rows = []
    for url in files(release, kind):
        f = pq.ParquetFile(fs.open(url, block_size=4 << 20))
        md = f.metadata
        names = [md.row_group(0).column(i).path_in_schema for i in range(md.num_columns)]
        ix = {k: names.index(f"bbox.{k}") for k in ("xmin", "xmax", "ymin", "ymax")}
        groups = []
        for g in range(md.num_row_groups):
            rg = md.row_group(g)
            st = {k: rg.column(i).statistics for k, i in ix.items()}
            if st["xmin"].min < e and st["xmax"].max > w and st["ymin"].min < n and st["ymax"].max > s:
                groups.append(g)
        if not groups:
            continue
        t = f.read_row_groups(groups, columns=["subtype", "class", "geometry", "bbox"])
        b = t.column("bbox")
        keep = pc.and_(
            pc.and_(pc.less(pc.struct_field(b, "xmin"), e), pc.greater(pc.struct_field(b, "xmax"), w)),
            pc.and_(pc.less(pc.struct_field(b, "ymin"), n), pc.greater(pc.struct_field(b, "ymax"), s)),
        )
        rows += t.filter(keep).select(["subtype", "class", "geometry"]).to_pylist()
    return rows


@traced
def polygons(rows, accept):
    out = []
    for r in rows:
        if not accept(r):
            continue
        g = shapely.from_wkb(r["geometry"])
        if g.geom_type in ("Polygon", "MultiPolygon"):
            out.append(shapely.make_valid(g))
    return out


@traced
def water_area(land_rows, water_rows, frame, seeds, exclude=(), clear_m=0.0):
    """The box's water: the sea outside the coastline's land, and the water areas joined to it
    or to a seed, less the areas holding an `exclude` point and anything within `clear_m` of
    them."""
    land = shapely.unary_union(polygons(land_rows, lambda r: r["subtype"] == "land" and r["class"] in LAND_CLASSES))
    sea = frame.difference(land)
    left_out = [shapely.Point(p) for p in exclude]
    areas, excluded = [], []
    for g in polygons(water_rows, lambda r: (r["subtype"], r["class"]) in WATER):
        (excluded if any(g.contains(q) for q in left_out) else areas).append(g)
    # A lake holding a seed is water too: the IJsselmeer, the Zuiderzee closed off in 1932.
    seed_points = [shapely.Point(p) for p in seeds]
    areas += [
        g
        for g in polygons(water_rows, lambda r: r["subtype"] == "lake")
        if any(g.contains(q) for q in seed_points)
    ]
    joined = shapely.unary_union([sea, *areas]).intersection(frame)
    if clear_m > 0 and excluded:
        # Degrees: the box's latitude makes a degree of longitude shorter, so clear the wider.
        lat = math.radians(frame.centroid.y)
        joined = joined.difference(shapely.unary_union(excluded).buffer(clear_m / (EARTH_RADIUS_M * math.pi / 180 * math.cos(lat))))
    parts = getattr(joined, "geoms", [joined])
    # A part is sea where the coastline's sea fills more than a sliver of it.
    keep = [
        p
        for p in parts
        if p.geom_type == "Polygon"
        and (p.intersection(sea).area > 1e-9 or any(p.contains(q) for q in seed_points))
    ]
    return shapely.unary_union(keep) if keep else shapely.Polygon()


@traced
def features_for(box_id, release, w, s, e, n, cache):
    import os
    import pickle

    path = cache and os.path.join(cache, f"{box_id}-{release}-{w:.5f}-{s:.5f}-{e:.5f}-{n:.5f}.pkl")
    if path and os.path.exists(path):
        return pickle.load(open(path, "rb"))
    got = fetch(release, "land", w, s, e, n), fetch(release, "water", w, s, e, n)
    if not any(got):
        raise ValueError(f"{box_id}: Overture {release} has neither land nor water in the box")
    if path:
        os.makedirs(cache, exist_ok=True)
        pickle.dump(got, open(path, "wb"))
    return got


def _disk(width_m, dx, dy):
    rx, ry = width_m / 2 / dx, width_m / 2 / dy
    kx, ky = math.ceil(rx), math.ceil(ry)
    yy, xx = np.mgrid[-ky : ky + 1, -kx : kx + 1]
    return (xx / rx) ** 2 + (yy / ry) ** 2 <= 1.0


@traced
def open_narrow(wet, dx, dy, water_m=MIN_WIDTH_M):
    """Leave out water narrower than `water_m` (MIN_WIDTH_M unless the box says), then land
    narrower than MIN_WIDTH_M."""
    wet = ndimage.binary_opening(wet, structure=_disk(water_m, dx, dy))
    return ~ndimage.binary_opening(~wet, structure=_disk(MIN_WIDTH_M, dx, dy))


@traced
def widen_narrow(wet, dx, dy):
    """Widen water narrower than DRAWN_WIDTH_M toward it about its medial axis, by at most
    WIDEN_M, so the land between two bays keeps most of its width."""
    from skimage.morphology import skeletonize

    to_land = ndimage.distance_transform_edt(wet, sampling=(dy, dx))
    axis = skeletonize(wet) & (to_land < DRAWN_WIDTH_M / 2)
    if not axis.any():
        return wet
    # Each pixel's distance to the nearest narrow axis pixel, and that pixel's new half-width.
    dist, (iy, ix) = ndimage.distance_transform_edt(~axis, sampling=(dy, dx), return_indices=True)
    half = np.minimum(DRAWN_WIDTH_M / 2, to_land[iy, ix] + WIDEN_M / 2)
    return wet | (dist <= half)


@traced
def painted_corridor(prefix, frame):
    """The canal reaches whose ids start with `prefix`, each buffered to its width's half plus
    PAINTED_CLEAR_M, inside `frame` (degrees)."""
    from timefly_bake import canal_sources

    surveys = [canal_sources.source(name) for name in canal_sources.SURVEYS]

    widths = {
        r["id"]: r["width_m"]
        for survey in surveys
        for r in survey["canal"]["reaches"]
        if r["id"].startswith(prefix)
    }
    lat0 = frame.centroid.y
    k = (math.cos(math.radians(lat0)) * math.pi / 180 * EARTH_RADIUS_M, math.pi / 180 * EARTH_RADIUS_M)
    parts = []
    for rid, pts in (course for survey in surveys for course in survey["courses"]):
        if rid in widths:
            line = shapely.LineString([(lon * 1e-6 * k[0], lat * 1e-6 * k[1]) for lat, lon in pts])
            parts.append(line.buffer(widths[rid] / 2 + PAINTED_CLEAR_M))
    assert parts, f"no canal reaches named {prefix}*"
    corridor = shapely.transform(shapely.unary_union(parts), lambda c: c / k)
    return corridor.intersection(frame)


@traced
def clear_painted(wet, corridor, transform, dx, dy):
    """`wet` without the water inside `corridor` narrower than PAINTED_WIDE_M."""
    from rasterio import features

    # Only the window round the corridor, with room for the opening's disk.
    w, s_, e, n = corridor.bounds
    pad = 2 * math.ceil(PAINTED_WIDE_M / min(dx, dy))
    cols = sorted(int((x - transform.c) / transform.a) for x in (w, e))
    rows = sorted(int((y - transform.f) / transform.e) for y in (s_, n))
    i0, i1 = max(cols[0] - pad, 0), min(cols[1] + pad + 1, wet.shape[1])
    j0, j1 = max(rows[0] - pad, 0), min(rows[1] + pad + 1, wet.shape[0])
    sub = wet[j0:j1, i0:i1]
    along = features.rasterize(
        [(corridor, 1)], out_shape=sub.shape, transform=transform * transform.translation(i0, j0),
        fill=0, dtype="uint8",
    ).astype(bool)
    wide = ndimage.binary_opening(sub, structure=_disk(PAINTED_WIDE_M, dx, dy))
    out = wet.copy()
    out[j0:j1, i0:i1] = sub & ~(along & ~wide)
    return out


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
    land_rows, water_rows = features_for(box["id"], release, w0, s0, e0, n0, cache)
    if not box.get("named_seas", True):
        water_rows = [r for r in water_rows if (r["subtype"], r["class"]) != ("physical", "sea")]
    frame = shapely.box(w0 - r, s0 - r, e0 + r, n0 + r)
    water = water_area(land_rows, water_rows, frame, box.get("seeds", []), box.get("exclude", []), box.get("exclude_clear_m", 0.0))
    # Pixel centres at (w0 + k r, s0 + j r), rows south to north.
    transform = Affine(r, 0, w0 - r / 2, 0, r, s0 - r / 2)
    wet = features.rasterize(
        [(water, 1)] if not water.is_empty else [], out_shape=(ny, nx), transform=transform,
        fill=0, all_touched=False, dtype="uint8",
    ).astype(bool)
    lat = math.radians((s + n) / 2)
    dy = r * math.pi / 180 * EARTH_RADIUS_M
    dx = dy * math.cos(lat)
    if "painted_canals" in box:
        wet = clear_painted(wet, painted_corridor(box["painted_canals"], frame), transform, dx, dy)
    wet = open_narrow(wet, dx, dy, box.get("min_water_m", MIN_WIDTH_M))
    if box.get("widen_channels", True):
        wet = widen_narrow(wet, dx, dy)
    to_water = ndimage.distance_transform_edt(~wet, sampling=(dy, dx))
    to_land = ndimage.distance_transform_edt(wet, sampling=(dy, dx))
    half = 0.5 * min(dx, dy)
    sdf = np.where(wet, -(to_land - half), to_water - half)
    grid = sdf[MARGIN_CELLS * SUPER :: SUPER, MARGIN_CELLS * SUPER :: SUPER][:rows, :cols]
    assert grid.shape == (rows, cols), grid.shape
    q = np.clip(np.round(grid / STEP_M), -127, 127).astype(np.int8)
    if "water_outline" in box:
        survey = json.loads((REPO / "data" / "hydrology" / box["water_outline"]).read_text())
        q = include_mapped_water(q, w, s, cell, survey["rings"])
    return w, s, cols, rows, q


@traced
def include_mapped_water(grid, west, south, cell, rings):
    """Add surveyed water disconnected from the sea by a barrage; retain other shores."""
    rows, cols = grid.shape
    north = south + (rows - 1) * cell
    xs = west + np.arange(cols)[None, :] * cell
    ys = south + np.arange(rows)[:, None] * cell
    wet = np.zeros((rows, cols), dtype=bool)
    for ring in rings:
        wet ^= shapely.contains_xy(shapely.Polygon(ring), xs, ys)
    dy = math.radians(cell) * EARTH_RADIUS_M
    dx = dy * math.cos(math.radians((south + north) / 2))
    outside = ndimage.distance_transform_edt(~wet, sampling=(dy, dx))
    inside = ndimage.distance_transform_edt(wet, sampling=(dy, dx))
    half = min(dx, dy) / 2
    signed = np.where(wet, half - inside, outside - half)
    shore = np.clip(np.round(signed / STEP_M), -127, 127).astype(np.int8)
    return np.minimum(grid, shore)


@traced
def main(config_path, out_path, cache=None):
    import zstandard

    config = json.load(open(config_path))
    cell = config["cell_arcsec"] / 3600.0
    blob = bytearray(b"TFH1")
    blob += struct.pack("<I", len(config["boxes"]))
    for box in config["boxes"]:
        w, s, cols, rows, q = bake_box(box, config["release"], cell, cache)
        packed = zstandard.ZstdCompressor(level=19).compress(q.tobytes())
        ident = box["id"].encode()
        blob += struct.pack("<B", len(ident)) + ident
        blob += struct.pack("<dddIII", w, s, cell, cols, rows, len(packed))
        blob += packed
        wet = float((q < 0).mean())
        print(f"{box['id']}: {cols}x{rows}, {wet:.0%} water, {len(packed)} bytes", file=sys.stderr)
    open(out_path, "wb").write(bytes(blob))


if __name__ == "__main__":
    if len(sys.argv) not in (3, 4):
        sys.exit(__doc__)
    configure(None)
    main(*sys.argv[1:])
