#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "scipy", "tifffile", "imagecodecs", "zstandard"]
# ///
"""Bake the surveyed ground of hilly cities (`data/terrain/city_ground.bin`,
`timefly_core::city_ground`).

A region's inner field has a height every 293 m, so a hill a few blocks wide is averaged with the
streets below it: Telegraph Hill, 84 m high and 500 m across, stood 19 m over the bay. For each
city of CITIES this:

1. Reads the USGS 3D Elevation Program's 1/3 arc-second bare-earth tile (no buildings or trees),
   fetched into CACHE_DIR, and smooths it over SMOOTH_PX pixels, about a street's width: the
   tile's own noise and its road cuts are finer than the grid can hold.
2. Reads it at nodes STEP_M apart on the plane that touches the globe at the city's middle,
   columns to the east and rows to the south, as a region lays its own ground out.
3. Raises what lies lower than FLOOR_M to it: the survey reads the water round a pier or a dock,
   and the game keeps the shore itself.
4. Stores the heights in tenths of a metre, each less what its left, upper and upper-left
   neighbours foretell.

    uv run --script tools/bakers/bake_city_ground.py data/terrain/city_ground.bin [CACHE_DIR]

The file: `TFCG`, the length of a JSON header (u32, little-endian), the header, then one zstd frame
per city: the zigzag differences' low bytes, then their high ones. The same tiles and table give
the same bytes. Prints each city's highest nodes.
"""

from __future__ import annotations

import json
import math
import os
import struct
import sys
import tempfile
import urllib.request

from pathlib import Path

import numpy as np
import tifffile
import zstandard

from scipy.ndimage import gaussian_filter, map_coordinates

_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import configure, traced  # noqa: E402

EARTH_RADIUS_M = 6_371_000.0
STEP_M = 24.0
HEIGHT_STEP_M = 0.1
FLOOR_M = 1.5
SMOOTH_PX = 0.8
NED_URL = (
    "https://prd-tnm.s3.amazonaws.com/StagedProducts/Elevation/13/TIFF/current/{t}/USGS_13_{t}.tif"
)
USGS = "U.S. Geological Survey, 3D Elevation Program, 1/3 arc-second DEM (public domain)"

# id, name, middle (lat, lon), half its extent to the east and to the south (m), the band inside
# its edge over which it takes the ground over (m), and the survey's tile.
CITIES = [
    # The city to its county line, and Yerba Buena Island.
    ("san-francisco", "San Francisco", 37.7580, -122.4360, 7200.0, 6900.0, 500.0, "n38w123"),
    # West Seattle and Beacon Hill through downtown, First Hill, Capitol Hill, Queen Anne,
    # Magnolia, Ballard, Wallingford and the University District.
    ("seattle", "Seattle", 47.6100, -122.3380, 7500.0, 9000.0, 500.0, "n48w123"),
]


@traced
def survey(tile: str, cache: str) -> tuple[np.ndarray, float, float, float]:
    """The tile's heights (m), its pixels' size (degrees), and its first pixel's west and north edge."""
    path = os.path.join(cache, f"USGS_13_{tile}.tif")
    if not os.path.exists(path):
        urllib.request.urlretrieve(NED_URL.format(t=tile), path + ".part")
        os.replace(path + ".part", path)
    page = tifffile.TiffFile(path).pages[0]
    size = page.tags["ModelPixelScaleTag"].value[0]
    tie = page.tags["ModelTiepointTag"].value
    return page.asarray(), size, tie[3], tie[4]


@traced
def nodes_latlon(lat: float, lon: float, half_e: float, half_s: float):
    """The latitude and longitude (degrees) of every node: straight from the middle, as far along
    the globe as on the plane."""
    east = np.arange(-half_e, half_e + 1.0, STEP_M)
    south = np.arange(-half_s, half_s + 1.0, STEP_M)
    e, s = np.meshgrid(east, south)
    away = np.hypot(e, s)
    angle = away / EARTH_RADIUS_M
    unit = np.maximum(away, 1e-9)
    p = math.radians(lat)
    sin_lat = np.cos(angle) * math.sin(p) - np.sin(angle) * math.cos(p) * s / unit
    turn = np.arctan2(
        np.sin(angle) * math.cos(p) * e / unit, np.cos(angle) - math.sin(p) * sin_lat
    )
    return np.degrees(np.arcsin(sin_lat)), lon + np.degrees(turn)


@traced
def heights(city, cache: str) -> np.ndarray:
    _, _, lat, lon, half_e, half_s, _, tile = city
    z, size, west, north = survey(tile, cache)
    lats, lons = nodes_latlon(lat, lon, half_e, half_s)
    # A pixel's height is its middle's.
    i, j = (north - lats) / size - 0.5, (lons - west) / size - 0.5
    pad = 16
    i0, j0 = int(i.min()) - pad, int(j.min()) - pad
    part = z[i0 : int(i.max()) + pad, j0 : int(j.max()) + pad].astype(np.float64)
    if (part < -1000).any():
        raise SystemExit(f"{city[0]}: the survey has no-data pixels here")
    smooth = gaussian_filter(part, SMOOTH_PX)
    return np.maximum(map_coordinates(smooth, [i - i0, j - j0], order=1), FLOOR_M)


@traced
def frame(h: np.ndarray) -> bytes:
    steps = np.round(h / HEIGHT_STEP_M).astype(np.int64)
    if steps.max() > 0xFFFF:
        raise SystemExit("a height past what 16 bits hold")
    q = np.pad(steps, ((1, 0), (1, 0)))
    d = steps - q[:-1, 1:] - q[1:, :-1] + q[:-1, :-1]
    zig = np.where(d >= 0, 2 * d, -2 * d - 1) & 0xFFFF
    raw = (zig & 255).astype("u1").tobytes() + (zig >> 8).astype("u1").tobytes()
    return zstandard.ZstdCompressor(level=19).compress(raw)


@traced
def main(out: str, cache: str) -> None:
    rows, frames, at = [], [], 0
    for city in CITIES:
        cid, name, lat, lon, _, _, shoulder, tile = city
        h = heights(city, cache)
        data = frame(h)
        top = np.unravel_index(h.argmax(), h.shape)
        print(f"{cid}: {h.shape[1]} x {h.shape[0]} nodes, {len(data)} bytes, "
              f"{h.min():.1f} to {h.max():.1f} m (row {top[0]}, column {top[1]})")
        rows.append(
            dict(
                id=cid,
                name=name,
                sources=f"{USGS}, tile {tile}",
                patch=dict(
                    lat=lat, lon=lon, yaw_deg=0.0, step_m=STEP_M, shoulder_m=shoulder,
                    base_m=0.0, columns=h.shape[1], rows=h.shape[0],
                ),
                frame=[at, len(data)],
            )
        )
        frames.append(data)
        at += len(data)
    head = json.dumps(dict(height_step_m=HEIGHT_STEP_M, cities=rows), separators=(",", ":")).encode()
    Path(out).write_bytes(b"TFCG" + struct.pack("<I", len(head)) + head + b"".join(frames))


if __name__ == "__main__":
    configure(None)
    if len(sys.argv) not in (2, 3):
        raise SystemExit(__doc__)
    main(sys.argv[1], sys.argv[2] if len(sys.argv) == 3 else tempfile.mkdtemp())
