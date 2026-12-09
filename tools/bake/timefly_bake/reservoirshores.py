"""Fine shores for the reservoir lakes beside landmarks (M6 Task 20): boxes listed under a
reservoir's ``shores`` in ``data/hydrology/reservoir_lakes.json``, baked from Copernicus GLO-30
to ``data/hydrology/reservoir_shores.bin``.

A reservoir lake's nodes lie on the lake map's 3 arc-minute grid, and the game's terrain is
ETOPO 2022, which smooths the shore's bluffs below the lake's surface: Lake Nasser covered the
promontory under Abu Simbel's new site, so the temples stood in open water a kilometre out. The
DEM holds the reservoir's surface flat at its table level, so its water is every cell at exactly
that level. Inside a box the game draws the shore from it (``timefly_core::hydrology::lakemap``).

Specks of water or land a cell or two across (a flat patch of desert at the level, a rock in a
bay) are dropped by an opening and a closing. The stored value is the signed distance (m,
positive on land) to the nearest cell of the other kind, measured between cell centres and
less half a cell, in units of STEP_M, clamped to +-127.

A box whose ``source`` is ``outline`` (the generated walls' boxes, M6 Task 21) takes its water
from the Global Dam Watch outlines instead: every listed reservoir within ``LEVEL_TOL_M`` of the
box's level, rasterised at the box's ``cell_arcsec`` (cell centres inside a ring), and the
Copernicus GLO-90 cells within ``FLAT_TOL_M`` of the level near them (GDW's outlines date from
about 2000, the elevation, like the game's terrain, from about 2013: Mangla was raised in 2009).
Water narrower than three cells is widened by two (a gorge narrower than the game's texels
would draw no water: Kariba). Below the box's ``wall`` ([lat, lon, yaw, length]: the reservoir
lies at yaw + 90°) nothing within ``WALL_CLEAR_M`` of its ends is water, and only water joined
to the wall's upstream face is kept. It needs the GDW zip
(``--gdw-zip``) and the GLO-90 tiles (``--glo90-dir``). Its ``blend_m`` (optional, both
sources) is read by the game, not here.

Tiles are GLO-30 COGs named as on ``copernicus-dem-30m.s3.amazonaws.com``
(``Copernicus_DSM_COG_10_N22_00_E031_00_DEM.tif``): 3600 rows of pixels whose centres lie on
whole arc-seconds, the first row on the tile's northern edge.

Layout of ``reservoir_shores.bin`` (little-endian), the harbour shores' (``harbours.bin``) with
its own magic: b"TFR1", u32 box count, then per box in the table's order: u8 id length, the id
(UTF-8), f64 west and south (degrees), f64 cell (degrees), u32 columns and rows, u32 byte
length, then that many bytes of zstd holding columns x rows i8, rows south to north, each west
to east: the signed distance at (west + i cell, south + j cell) in units of STEP_M.
"""

from __future__ import annotations

import logging
import math
import struct
from pathlib import Path

import numpy as np

from timefly_bake.log import traced
from timefly_bake.reservoirlakes import TABLE, read_table

_log = logging.getLogger(__name__)

MAGIC = b"TFR1"
STEP_M = 8.0
CELL_DEG = 1.0 / 3600.0
EARTH_RADIUS_M = 6_371_000.0
# How far (m) the distances reach: 127 steps.
REACH_M = 127 * STEP_M


def tile_name(lat: int, lon: int) -> str:
    """The GLO-30 tile whose south-west corner is (lat, lon)."""
    ns = f"{'N' if lat >= 0 else 'S'}{abs(lat):02d}"
    ew = f"{'E' if lon >= 0 else 'W'}{abs(lon):03d}"
    return f"Copernicus_DSM_COG_10_{ns}_00_{ew}_00_DEM.tif"


def _arcsec(deg: float) -> int:
    s = deg * 3600.0
    # Boxes are written to six decimals of a degree (0.0036 arc-seconds).
    if abs(s - round(s)) > 5e-3:
        raise ValueError(f"{deg} is not on a whole arc-second")
    return round(s)


def read_box(dem_dir, box) -> np.ndarray:
    """The DEM over ``box`` = [west, south, east, north] (whole arc-seconds), rows south to
    north, each west to east, edges included."""
    import tifffile

    w, s, e, n = (_arcsec(v) for v in box)
    if not (w < e and s < n):
        raise ValueError(f"empty box {box}")
    out = np.full((n - s + 1, e - w + 1), np.nan, dtype=np.float32)
    for lat in range(math.floor(s / 3600), math.floor(n / 3600) + 1):
        for lon in range(math.floor(w / 3600), math.floor(e / 3600) + 1):
            path = Path(dem_dir) / tile_name(lat, lon)
            tile = tifffile.imread(path)
            if tile.shape != (3600, 3600):
                raise ValueError(f"{path.name}: shape {tile.shape}")
            # Row r's centre lies at lat + 1 - r/3600; column c's at lon + c/3600.
            top = (lat + 1) * 3600
            for j in range(s, n + 1):
                r = top - j
                if not 0 <= r < 3600:
                    continue
                c0, c1 = max(w, lon * 3600), min(e, lon * 3600 + 3599)
                if c0 > c1:
                    continue
                out[j - s, c0 - w : c1 - w + 1] = tile[
                    r, c0 - lon * 3600 : c1 - lon * 3600 + 1
                ]
    if np.isnan(out).any():
        raise ValueError(f"box {box}: tiles missing")
    return out


# How far (m) a GLO-90 cell may stand from the level to count as the reservoir's flat surface,
# and how far (m) from the outlines it may lie.
FLAT_TOL_M = 0.5
FLAT_REACH_M = 1000.0
# How far (m) past a wall's ends the water below it is cleared.
WALL_CLEAR_M = 300.0
# How far (m) above a wall its water must reach: only water joined to it is kept (a pond the
# GLO-90 flat or another reservoir's outline holds elsewhere in the box drew a triangle beside
# Lake Volta's gorge, round 3).
FACE_M = 600.0


def glo90_name(lat: int, lon: int) -> str:
    """The GLO-90 tile whose south-west corner is (lat, lon)."""
    ns = f"{'N' if lat >= 0 else 'S'}{abs(lat):02d}"
    ew = f"{'E' if lon >= 0 else 'W'}{abs(lon):03d}"
    return f"Copernicus_DSM_COG_30_{ns}_00_{ew}_00_DEM.tif"


def read_glo90(dem_dir, box, cell_arcsec: int) -> np.ndarray:
    """GLO-90 heights (nearest pixel; NaN where a tile is missing) on ``box``'s points
    ``cell_arcsec`` apart, rows south to north, each west to east."""
    import tifffile

    w, s, e, n = (_arcsec(v) for v in box)
    lats = np.arange(s, n + 1, cell_arcsec) / 3600.0
    lons = np.arange(w, e + 1, cell_arcsec) / 3600.0
    out = np.full((len(lats), len(lons)), np.nan, dtype=np.float32)
    for la in range(math.floor(lats[0]), math.floor(lats[-1]) + 1):
        for lo in range(math.floor(lons[0]), math.floor(lons[-1]) + 1):
            path = Path(dem_dir) / glo90_name(la, lo)
            if not path.exists():
                continue
            tile = tifffile.imread(path)
            h, wd = tile.shape
            rows = np.flatnonzero((np.floor(lats) == la))
            cols = np.flatnonzero((np.floor(lons) == lo))
            r = np.clip(np.rint((la + 1 - lats[rows]) * h).astype(int), 0, h - 1)
            c = np.clip(np.rint((lons[cols] - lo) * wd).astype(int), 0, wd - 1)
            out[np.ix_(rows, cols)] = tile[np.ix_(r, c)]
    return out


def _grow(a: np.ndarray, times: int) -> np.ndarray:
    for _ in range(times):
        a = _dilate(a)
    return a


def wall_clear(box, cell_arcsec: int, wall) -> np.ndarray:
    """The points of ``box`` below ``wall`` = [lat, lon, yaw, length] and within
    :data:`WALL_CLEAR_M` of its ends, rows south to north."""
    lat0, lon0, yaw, length = wall
    w, s, e, n = (_arcsec(v) for v in box)
    lats = np.arange(s, n + 1, cell_arcsec) / 3600.0
    lons = np.arange(w, e + 1, cell_arcsec) / 3600.0
    north = np.radians(lats - lat0)[:, None] * EARTH_RADIUS_M
    east = np.radians(lons - lon0)[None, :] * EARTH_RADIUS_M * math.cos(math.radians(lat0))
    up = math.radians(yaw + 90.0)
    along = east * math.sin(math.radians(yaw)) + north * math.cos(math.radians(yaw))
    across = east * math.sin(up) + north * math.cos(up)
    return (across < 0) & (np.abs(along) <= length / 2 + WALL_CLEAR_M)


def outline_water(box, cell_arcsec: int, rings_list, heights, level, wall) -> np.ndarray:
    """A generated wall's box water (see the module doc), rows south to north."""
    water = outline_mask(box, cell_arcsec, rings_list)
    cell_m = math.radians(cell_arcsec / 3600.0) * EARTH_RADIUS_M
    if heights is not None:
        flat = np.abs(heights - np.float32(level)) <= FLAT_TOL_M
        flat = _dilate(_erode(flat))
        water |= flat & _grow(water, math.ceil(FLAT_REACH_M / cell_m))
    thin = water & ~_dilate(_erode(water))
    water |= _grow(thin, 2)
    if wall is not None:
        water &= ~wall_clear(box, cell_arcsec, wall)
        seed = water & wall_face(box, cell_arcsec, wall)
        if seed.any():
            water = _reach(seed, water)
    return water


def wall_face(box, cell_arcsec: int, wall) -> np.ndarray:
    """The points of ``box`` within :data:`FACE_M` above ``wall`` and between its ends."""
    lat0, lon0, yaw, length = wall
    w, s, e, n = (_arcsec(v) for v in box)
    lats = np.arange(s, n + 1, cell_arcsec) / 3600.0
    lons = np.arange(w, e + 1, cell_arcsec) / 3600.0
    north = np.radians(lats - lat0)[:, None] * EARTH_RADIUS_M
    east = np.radians(lons - lon0)[None, :] * EARTH_RADIUS_M * math.cos(math.radians(lat0))
    up = math.radians(yaw + 90.0)
    along = east * math.sin(math.radians(yaw)) + north * math.cos(math.radians(yaw))
    across = east * math.sin(up) + north * math.cos(up)
    return (across >= 0) & (across <= FACE_M) & (np.abs(along) <= length / 2)


def _reach(seed: np.ndarray, within: np.ndarray) -> np.ndarray:
    """The cells of ``within`` joined (8-connected) to ``seed``."""
    cur = seed & within
    while True:
        nxt = _dilate(cur) & within
        if (nxt == cur).all():
            return cur
        cur = nxt


# How far (m) another reservoir's level may stand from a box's for its outline to count as the
# box's water: the game's own tolerance (lakemap::reservoir_shores::LEVEL_TOL_M).
LEVEL_TOL_M = 5.0


def outline_mask(box, cell_arcsec: int, rings_list) -> np.ndarray:
    """Water from outlines over ``box`` = [west, south, east, north] (whole multiples of
    ``cell_arcsec`` arc-seconds), on points ``cell_arcsec`` apart, rows south to north, each
    west to east, edges included: the points inside any of ``rings_list``'s polygons."""
    from timefly_bake.lakemap import _cells_inside

    w, s, e, n = (_arcsec(v) for v in box)
    if not (w < e and s < n) or any(v % cell_arcsec for v in (w, s, e, n)):
        raise ValueError(f"box {box} is not on the {cell_arcsec}\" grid")
    cols, rows = (e - w) // cell_arcsec + 1, (n - s) // cell_arcsec + 1
    step = cell_arcsec / 3600.0
    north_edge, west_edge = n / 3600.0 + step / 2, w / 3600.0 - step / 2
    water = np.zeros((rows, cols), dtype=bool)
    for rings in rings_list:
        for row, c0, c1 in _cells_inside(rings, north_edge, west_edge, step, rows, cols):
            water[rows - 1 - row, c0:c1] = True
    return water


def _bounds(rings) -> tuple[float, float, float, float]:
    pts = np.concatenate(rings)
    (w, s), (e, n) = pts.min(0), pts.max(0)
    return float(w), float(s), float(e), float(n)


def _shift(a: np.ndarray, dy: int, dx: int, fill: bool) -> np.ndarray:
    out = np.full_like(a, fill)
    h, w = a.shape
    if abs(dy) >= h or abs(dx) >= w:
        return out
    ys, yd = (slice(0, h - dy), slice(dy, h)) if dy >= 0 else (slice(-dy, h), slice(0, h + dy))
    xs, xd = (slice(0, w - dx), slice(dx, w)) if dx >= 0 else (slice(-dx, w), slice(0, w + dx))
    out[yd, xd] = a[ys, xs]
    return out


def _erode(a: np.ndarray) -> np.ndarray:
    out = a.copy()
    for dy in (-1, 0, 1):
        for dx in (-1, 0, 1):
            out &= _shift(a, dy, dx, True)
    return out


def _dilate(a: np.ndarray) -> np.ndarray:
    out = a.copy()
    for dy in (-1, 0, 1):
        for dx in (-1, 0, 1):
            out |= _shift(a, dy, dx, False)
    return out


def water_mask(dem: np.ndarray, level: float) -> np.ndarray:
    """The reservoir's water: cells at exactly ``level``, opened then closed (3 x 3)."""
    water = dem == np.float32(level)
    water = _dilate(_erode(water))
    return _erode(_dilate(water))


def signed_distance(water: np.ndarray, lat_deg: float, cell_deg: float = CELL_DEG) -> np.ndarray:
    """The distance (m, positive on land) from each cell's centre to the nearest cell of the
    other kind, less half a cell, clamped to +-REACH_M; cells ``cell_deg`` apart at
    ``lat_deg``."""
    dy_m = math.radians(cell_deg) * EARTH_RADIUS_M
    dx_m = dy_m * math.cos(math.radians(lat_deg))
    reach = REACH_M + dy_m
    best = np.full(water.shape, np.inf)
    ny, nx = math.ceil(reach / dy_m), math.ceil(reach / dx_m)
    for dy in range(-ny, ny + 1):
        for dx in range(-nx, nx + 1):
            d = math.hypot(dy * dy_m, dx * dx_m)
            if d == 0 or d > reach:
                continue
            # Cells whose neighbour at (dy, dx) is of the other kind; past the box, none.
            other = _shift(water, -dy, -dx, False) != water
            inside = _shift(np.ones_like(water), -dy, -dx, False)
            hit = other & inside
            best[hit] = np.minimum(best[hit], d)
    half = 0.5 * min(dx_m, dy_m)
    dist = np.minimum(best - half, REACH_M)
    return np.where(water, -dist, dist)


@traced
def bake_reservoir_shores(
    dem_dir, out_path, table_path=TABLE, gdw_zip=None, glo90_dir=None
) -> dict:
    """Bakes every listed shore box to ``out_path`` and returns a summary. Each box must hold
    both water and land. Boxes from ``outline`` need ``gdw_zip`` and ``glo90_dir``; the
    others ``dem_dir``."""
    import zstandard

    rows = read_table(table_path)
    boxes = [(r, s) for r in rows for s in r.get("shores", [])]
    ids = [s["id"] for _, s in boxes]
    if len(set(ids)) != len(ids):
        raise ValueError(f"shore ids listed twice: {ids}")
    outlines = []
    if any(s.get("source") == "outline" for _, s in boxes):
        if gdw_zip is None or glo90_dir is None:
            raise ValueError("outline shore boxes need --gdw-zip and --glo90-dir")
        from timefly_bake.reservoirlakes import gdw_features

        feats = gdw_features(gdw_zip, [r["gdw_id"] for r in rows])
        outlines = [(r["level_m"], feats[r["gdw_id"]][1]) for r in rows]
        outlines = [(level, rings, _bounds(rings)) for level, rings in outlines]
    out = bytearray(MAGIC + struct.pack("<I", len(boxes)))
    summary = {}
    for r, s in boxes:
        west, south, east, north = s["box"]
        cell = CELL_DEG
        if s.get("source") == "outline":
            cell_arcsec = int(s["cell_arcsec"])
            cell = cell_arcsec / 3600.0
            near = [
                rings
                for level, rings, (w, so, e, n) in outlines
                if abs(level - r["level_m"]) <= LEVEL_TOL_M
                and w <= east and e >= west and so <= north and n >= south
            ]
            heights = read_glo90(glo90_dir, s["box"], cell_arcsec)
            water = outline_water(
                s["box"], cell_arcsec, near, heights, r["level_m"], s.get("wall")
            )
        elif s.get("source", "dem") == "dem":
            dem = read_box(dem_dir, s["box"])
            water = water_mask(dem, r["level_m"])
        else:
            raise ValueError(f"{s['id']}: unknown source {s['source']!r}")
        share = float(water.mean())
        if not 0.0 < share < 1.0:
            raise ValueError(f"{s['id']}: water share {share}")
        dist = signed_distance(water, 0.5 * (south + north), cell)
        steps = np.clip(np.round(dist / STEP_M), -127, 127).astype(np.int8)
        packed = zstandard.ZstdCompressor(level=19).compress(steps.tobytes())
        rows_n, cols = steps.shape
        name = s["id"].encode()
        out += struct.pack("<B", len(name)) + name
        # West and south as the exact multiple of the cell, so the grid sits on it.
        out += struct.pack("<ddd", _arcsec(west) / 3600.0, _arcsec(south) / 3600.0, cell)
        out += struct.pack("<III", cols, rows_n, len(packed)) + packed
        summary[s["id"]] = {"cells": cols * rows_n, "water": round(share, 3)}
    Path(out_path).write_bytes(bytes(out))
    summary["bytes"] = len(out)
    _log.info("reservoir shores: %s", summary)
    return summary


@traced
def main(argv=None) -> int:
    """``timefly-bake reservoir-shores --dem-dir DIR --gdw-zip ZIP --glo90-dir DIR --out FILE``."""
    import argparse

    from timefly_bake import log

    p = argparse.ArgumentParser(
        prog="timefly-bake reservoir-shores",
        description="Bake reservoir lakes' fine shores from Copernicus GLO-30 (M6 Task 20).",
    )
    p.add_argument("--dem-dir", type=Path, help="GLO-30 tiles (boxes from the DEM)")
    p.add_argument(
        "--gdw-zip", type=Path, help="the GDW v1.0 shapefile zip (boxes from outlines)"
    )
    p.add_argument(
        "--glo90-dir", type=Path, help="GLO-90 tiles round the walls (boxes from outlines)"
    )
    p.add_argument(
        "--out", type=Path, required=True, help="output file (reservoir_shores.bin)"
    )
    p.add_argument(
        "--table", type=Path, default=TABLE, help="the reservoir table (JSON)"
    )
    p.add_argument("--log-level", default="INFO", help="stderr log level")
    args = p.parse_args(argv)
    log.configure(None, args.log_level)
    try:
        bake_reservoir_shores(
            args.dem_dir, args.out, args.table, args.gdw_zip, args.glo90_dir
        )
    except Exception as exc:  # already logged with its traceback by @traced
        _log.error("reservoir shore bake failed: %s", exc)
        return 1
    return 0


__all__ = [
    "bake_reservoir_shores",
    "outline_mask",
    "outline_water",
    "wall_clear",
    "read_box",
    "signed_distance",
    "water_mask",
]
