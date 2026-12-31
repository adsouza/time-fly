"""Fine shores for the reservoir lakes beside landmarks (M6 Task 20): boxes listed under a
reservoir's ``shores`` in ``data/hydrology/reservoir_lakes.json``, baked from Copernicus GLO-30
to ``data/hydrology/reservoir_shores.bin``.

A reservoir lake's nodes lie on the lake map's 3 arc-minute grid, and the game's terrain is
ETOPO 2022, which smooths the shore's bluffs below the lake's surface: Lake Nasser covered the
promontory under Abu Simbel's new site, so the temples stood in open water a kilometre out. The
DEM holds the reservoir's surface flat at its table level, so its water is every cell at exactly
that level, or at the box's ``mask_level_m`` where the survey flattened the water there to
another level than most of the outline (Three Gorges: 155 m at the dam, 157.5 m over the outline
at 3 arc-seconds). Inside a box the game draws the shore from it
(``timefly_core::hydrology::lakemap``).

Specks of water or land a cell or two across (a flat patch of desert at the level, a rock in a
bay) are dropped by an opening and a closing. The stored value is the signed distance (m,
positive on land) to the nearest cell of the other kind, measured between cell centres and
less half a cell, in units of STEP_M, clamped to +-127.

Tiles are GLO-30 COGs named as on ``copernicus-dem-30m.s3.amazonaws.com``
(``Copernicus_DSM_COG_10_N22_00_E031_00_DEM.tif``): 3600 rows of pixels whose centres lie on
whole arc-seconds, the first row on the tile's northern edge. North of 50 degrees a row holds
fewer pixels (2400 to 60 degrees north), wider apart: each arc-second takes the nearest.

A box with ``cell_arcsec`` keeps every that many arc-seconds of its shore: a whole reservoir's, for
one marked ``perched`` (the West Forebay, held up by dikes over the gorge of Churchill Falls).

Layout of ``reservoir_shores.bin`` (little-endian), the harbour shores' (``harbours.bin``) with
its own magic: b"TFR1", u32 box count, then per box in the table's order: u8 id length, the id
(UTF-8), f64 west and south (degrees), f64 cell (degrees), u32 columns and rows, u32 byte
length, then that many bytes of zstd holding columns x rows i8, rows south to north, each west
to east: the signed distance at (west + i cell, south + j cell) in units of STEP_M.
"""

from __future__ import annotations

import json
import logging
import math
import struct
from pathlib import Path

import numpy as np

from timefly_bake.lakemap import _cells_inside
from timefly_bake.log import traced
from timefly_bake.reservoirlakes import TABLE, read_table

_log = logging.getLogger(__name__)

MAGIC = b"TFR1"
STEP_M = 8.0
CELL_DEG = 1.0 / 3600.0
EARTH_RADIUS_M = 6_371_000.0
# How far (m) the distances reach: 127 steps.
REACH_M = 127 * STEP_M


@traced
def tile_name(lat: int, lon: int) -> str:
    """The GLO-30 tile whose south-west corner is (lat, lon)."""
    ns = f"{'N' if lat >= 0 else 'S'}{abs(lat):02d}"
    ew = f"{'E' if lon >= 0 else 'W'}{abs(lon):03d}"
    return f"Copernicus_DSM_COG_10_{ns}_00_{ew}_00_DEM.tif"


def _arcsec(deg: float) -> int:
    s = deg * 3600.0
    if abs(s - round(s)) > 1e-6:
        raise ValueError(f"{deg} is not on a whole arc-second")
    return round(s)


@traced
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
            rows, cols = tile.shape
            if rows != 3600 or not 0 < cols <= 3600:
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
                at = np.arange(c0 - lon * 3600, c1 - lon * 3600 + 1)
                nearest = np.minimum((at * cols + 1800) // 3600, cols - 1)
                out[j - s, c0 - w : c1 - w + 1] = tile[r, nearest]
    if np.isnan(out).any():
        raise ValueError(f"box {box}: tiles missing")
    return out


def _shift(a: np.ndarray, dy: int, dx: int, fill: bool) -> np.ndarray:
    out = np.full_like(a, fill)
    h, w = a.shape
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


@traced
def water_mask(dem: np.ndarray, level: float) -> np.ndarray:
    """The reservoir's water: cells at exactly ``level``, opened then closed (3 x 3)."""
    water = dem == np.float32(level)
    water = _dilate(_erode(water))
    return _erode(_dilate(water))


@traced
def outline_mask(outline, box, step):
    """Rasterise WGS84 water rings at the shore samples, ordered south to north."""
    west, south, east, north = box
    rows = round((north - south) / step) + 1
    cols = round((east - west) / step) + 1
    mask = np.zeros((rows, cols), dtype=bool)
    rings = [np.asarray(ring, dtype=float) for ring in outline["rings"]]
    for row, start, end in _cells_inside(
        rings, north + step / 2, west - step / 2, step, rows, cols
    ):
        mask[rows - row - 1, start:end] = True
    return mask


@traced
def signed_distance(water: np.ndarray, lat_deg: float, step=CELL_DEG) -> np.ndarray:
    """The distance (m, positive on land) from each cell's centre to the nearest cell of the
    other kind, less half a cell, clamped to +-REACH_M; cells ``step`` degrees apart at
    ``lat_deg``."""
    dy_m = math.radians(step) * EARTH_RADIUS_M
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
def bake_reservoir_shores(dem_dir, out_path, table_path=TABLE) -> dict:
    """Bakes every listed shore box to ``out_path`` and returns a summary. Each box must hold
    both water and land."""
    import zstandard

    rows = read_table(table_path)
    boxes = [(r, s) for r in rows for s in r.get("shores", [])]
    ids = [s["id"] for _, s in boxes]
    if len(set(ids)) != len(ids):
        raise ValueError(f"shore ids listed twice: {ids}")
    out = bytearray(MAGIC + struct.pack("<I", len(boxes)))
    summary = {}
    for r, s in boxes:
        west, south, _east, north = s["box"]
        every = s.get("cell_arcsec", 1)
        step = every * CELL_DEG
        if "outline_file" in s:
            path = Path(table_path).parent / s["outline_file"]
            outline = json.loads(path.read_text(encoding="utf-8"))[s["id"]]
            water = outline_mask(outline, s["box"], step)
        else:
            dem = read_box(dem_dir, s["box"])
            water = water_mask(dem, s.get("mask_level_m", r["level_m"]))[::every, ::every]
        share = float(water.mean())
        if not 0.0 < share < 1.0:
            raise ValueError(f"{s['id']}: water share {share}")
        dist = signed_distance(water, 0.5 * (south + north), step)
        steps = np.clip(np.round(dist / STEP_M), -127, 127).astype(np.int8)
        packed = zstandard.ZstdCompressor(level=19).compress(steps.tobytes())
        rows_n, cols = steps.shape
        name = s["id"].encode()
        out += struct.pack("<B", len(name)) + name
        out += struct.pack("<ddd", west, south, step)
        out += struct.pack("<III", cols, rows_n, len(packed)) + packed
        summary[s["id"]] = {"cells": cols * rows_n, "water": round(share, 3)}
    Path(out_path).write_bytes(bytes(out))
    summary["bytes"] = len(out)
    _log.info("reservoir shores: %s", summary)
    return summary


@traced
def main(argv=None) -> int:
    """``timefly-bake reservoir-shores --dem-dir DIR --out FILE``."""
    import argparse

    from timefly_bake import log

    p = argparse.ArgumentParser(
        prog="timefly-bake reservoir-shores",
        description="Bake reservoir lakes' fine shores from Copernicus GLO-30 (M6 Task 20).",
    )
    p.add_argument("--dem-dir", type=Path, required=True, help="GLO-30 tiles")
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
        bake_reservoir_shores(args.dem_dir, args.out, args.table)
    except Exception as exc:  # already logged with its traceback by @traced
        _log.error("reservoir shore bake failed: %s", exc)
        return 1
    return 0


__all__ = ["bake_reservoir_shores", "read_box", "signed_distance", "water_mask"]
