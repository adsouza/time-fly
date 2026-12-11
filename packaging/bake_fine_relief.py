#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "tifffile", "imagecodecs", "zstandard"]
# ///
"""Bake the fine relief boxes (`data/terrain/fine_relief.bin`, `timefly_core::region::fine_relief`).

A region's ground is ETOPO 2022 at one arc-minute, each node the mean of the four cells round
it (`tools/bake/timefly_bake/etopo.py`), read bilinearly. A canyon narrower than a few
kilometres loses most of its depth to that: the Colorado at Phantom Ranch drew 330 m over its
bed, the rims 200 m under theirs, and no wall steeper than 14 degrees (the survey's: 45 and
more). For each box of BOXES below this:

1. Reads Copernicus GLO-30 (pixel centres on whole arc-seconds, first row on the north edge;
   fetched from copernicus-dem-30m.s3.amazonaws.com into CACHE_DIR) and takes its mean over each
   STEP_AS cell, centred on whole multiples of STEP_AS (a 7-pixel box, the edge pixels at half
   weight): the survey.
2. Reads the ETOPO 60″ cells round the box (a local copy of the global netCDF when ETOPO_NC is
   given, else NCEI's OPeNDAP server) and builds the game's coarse ground at the same points:
   node means, bilinear.
3. Stores the survey less the coarse ground, whole metres (i16), rows from the south, as one
   zstd frame per box.

    uv run --script packaging/bake_fine_relief.py data/terrain/fine_relief.bin [CACHE_DIR] [ETOPO_NC]

Format, little-endian: `"TFRELIEF"`, `version: u32` (1), `count: u32`; per box `id_len: u8`,
the id (UTF-8), `south_as: i32`, `west_as: i32` (arc-seconds, the first sample's), `step_as:
u16`, `rows: u16`, `cols: u16`, `feather_m: f32`, `bytes: u32`, then that many bytes: a zstd
frame of `rows × cols` i16, row 0 the southernmost. Deterministic: the same tiles, ETOPO and
table give the same bytes. The shipped file was baked from the local netCDF; the OPeNDAP
server's ASCII rounds a few cells, which moves about one sample in 200,000 by a metre. Prints, per box, the residual's range and the coarse ground's RMS
error before (the residual) and after (its rounding).
"""

from __future__ import annotations

import math
import os
import re
import struct
import sys
import tempfile
import urllib.request

from pathlib import Path

import numpy as np
import tifffile
import zstandard

_BAKE = str(Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import configure, traced  # noqa: E402

STEP_AS = 6
# The band (m) inside a box's edge over which its relief fades in.
FEATHER_M = 3000.0
GLO_URL = "https://copernicus-dem-30m.s3.amazonaws.com/{n}/{n}.tif"
ETOPO_URL = (
    "https://www.ngdc.noaa.gov/thredds/dodsC/global/ETOPO2022/60s/60s_surface_elev_netcdf/"
    "ETOPO_2022_v1_60s_N90W180_surface.nc"
)

# id, name, south, west, north, east (degrees; edges on whole multiples of STEP_AS)
BOXES = [
    # Lees Ferry and Marble Canyon to the Grand Wash Cliffs, with the Little Colorado's gorge,
    # Havasu Canyon and Peach Springs Canyon down to Diamond Creek.
    ("grand-canyon", "Grand Canyon", 35.70, -113.98, 36.95, -111.55),
]


@traced
def tile_name(a: int, o: int) -> str:
    ns = f"N{a:02d}" if a >= 0 else f"S{-a:02d}"
    ew = f"E{o:03d}" if o >= 0 else f"W{-o:03d}"
    return f"Copernicus_DSM_COG_10_{ns}_00_{ew}_00_DEM"


class Glo:
    def __init__(self, cache: str):
        self.cache, self.tiles, self.used = cache, {}, []

    def tile(self, a: int, o: int):
        if (a, o) not in self.tiles:
            name = tile_name(a, o)
            path = os.path.join(self.cache, name + ".tif")
            if not os.path.exists(path):
                urllib.request.urlretrieve(GLO_URL.format(n=name), path + ".part")
                os.replace(path + ".part", path)
            self.tiles[(a, o)] = tifffile.imread(path).astype(np.float64)
            self.used.append(name)
        return self.tiles[(a, o)]

    def pixels(self, lat_as: np.ndarray, lon_as: np.ndarray) -> np.ndarray:
        """GLO-30 at whole arc-second points (rows `lat_as`, columns `lon_as`), tiles 3600 wide
        (all boxes lie within 50 degrees of the equator)."""
        out = np.empty((lat_as.size, lon_as.size))
        # A tile's rows run from its north edge (row 0) down to one arc-second over its south
        # edge, which is the row 0 of the tile below.
        for a in range(math.floor((lat_as.min() - 1) / 3600), math.floor((lat_as.max() - 1) / 3600) + 1):
            for o in range(math.floor(lon_as.min() / 3600), math.floor(lon_as.max() / 3600) + 1):
                mi = (lat_as > a * 3600) & (lat_as <= (a + 1) * 3600)
                mj = (lon_as >= o * 3600) & (lon_as < (o + 1) * 3600)
                if not (mi.any() and mj.any()):
                    continue
                t = self.tile(a, o)
                if t.shape != (3600, 3600):
                    raise SystemExit(f"{tile_name(a, o)}: {t.shape} is not 3600 x 3600")
                r = (a + 1) * 3600 - lat_as[mi]
                c = lon_as[mj] - o * 3600
                out[np.ix_(mi, mj)] = t[np.ix_(r, c)]
        return out


@traced
def survey(glo: Glo, lat_as: np.ndarray, lon_as: np.ndarray) -> np.ndarray:
    """The mean of GLO-30 over each STEP_AS cell centred on the points."""
    h = STEP_AS // 2
    lat_px = np.arange(lat_as.min() - h, lat_as.max() + h + 1)
    lon_px = np.arange(lon_as.min() - h, lon_as.max() + h + 1)
    px = glo.pixels(lat_px, lon_px)
    if (px < -1000).any():
        raise SystemExit("GLO-30 has no-data pixels in the box")
    k = np.ones(STEP_AS + 1)
    k[0] = k[-1] = 0.5
    k /= k.sum()
    rows = np.apply_along_axis(lambda v: np.convolve(v, k, mode="valid"), 0, px)
    both = np.apply_along_axis(lambda v: np.convolve(v, k, mode="valid"), 1, rows)
    return both[:: STEP_AS, :: STEP_AS]


@traced
def etopo_cells(i0: int, i1: int, j0: int, j1: int, cache: str, nc: str | None) -> np.ndarray:
    """ETOPO 60″ cells [i0, i1) x [j0, j1) (cell i centred at -90 + (i + 0.5)/60)."""
    if nc:
        import netCDF4

        with netCDF4.Dataset(nc) as ds:
            return np.asarray(ds["z"][i0:i1, j0:j1], dtype=np.float64)
    path = os.path.join(cache, f"etopo_{i0}_{i1}_{j0}_{j1}.txt")
    if not os.path.exists(path):
        url = f"{ETOPO_URL}.ascii?z%5B{i0}:1:{i1 - 1}%5D%5B{j0}:1:{j1 - 1}%5D"
        with urllib.request.urlopen(url, timeout=300) as r, open(path + ".part", "w") as f:
            f.write(r.read().decode())
        os.replace(path + ".part", path)
    rows = []
    for line in open(path):
        m = re.match(r"^\[(\d+)\], (.*)", line)
        if m:
            rows.append([float(x) for x in m.group(2).split(",")])
    return np.array(rows, np.float64)


@traced
def coarse(lat_as, lon_as, cache, nc):
    """The game's coarse ground at the points: ETOPO node means, bilinear."""
    i0 = (int(lat_as.min()) + 90 * 3600) // 60 - 2
    i1 = (int(lat_as.max()) + 90 * 3600) // 60 + 3
    j0 = (int(lon_as.min()) + 180 * 3600) // 60 - 2
    j1 = (int(lon_as.max()) + 180 * 3600) // 60 + 3
    z = etopo_cells(i0, i1, j0, j1, cache, nc)
    nodes = (z[:-1, :-1] + z[1:, :-1] + z[:-1, 1:] + z[1:, 1:]) / 4
    # node (0, 0) sits between cells i0 and i0 + 1: at -90 + (i0 + 1)/60
    u = (lat_as[:, None] / 60.0 + 90 * 60) - (i0 + 1)
    v = (lon_as[None, :] / 60.0 + 180 * 60) - (j0 + 1)
    i, j = np.floor(u).astype(int), np.floor(v).astype(int)
    fu, fv = u - i, v - j
    a = nodes[i, j] * (1 - fv) + nodes[i, j + 1] * fv
    b = nodes[i + 1, j] * (1 - fv) + nodes[i + 1, j + 1] * fv
    return a * (1 - fu) + b * fu


@traced
def bake_box(box, glo, cache, nc):
    bid, name, s, w, n, e = box
    s_as, w_as, n_as, e_as = (round(x * 3600) for x in (s, w, n, e))
    for x in (s_as, w_as, n_as, e_as):
        if x % STEP_AS:
            raise SystemExit(f"{bid}: edge {x}″ is not on the {STEP_AS}″ lattice")
    lat_as = np.arange(s_as, n_as + 1, STEP_AS)
    lon_as = np.arange(w_as, e_as + 1, STEP_AS)
    resid = survey(glo, lat_as, lon_as) - coarse(lat_as, lon_as, cache, nc)
    q = np.round(resid).astype("<i2")
    frame = zstandard.ZstdCompressor(level=19).compress(q.tobytes())
    print(
        f"{bid}: {q.shape[0]} x {q.shape[1]} at {STEP_AS}″, residual {q.min()}..{q.max()} m, "
        f"coarse RMS error {math.sqrt(float((resid**2).mean())):.0f} m, "
        f"{len(frame) / 1e6:.2f} MB"
    )
    ident = bid.encode()
    head = struct.pack("<B", len(ident)) + ident
    head += struct.pack("<iiHHHfI", s_as, w_as, STEP_AS, q.shape[0], q.shape[1], FEATHER_M, len(frame))
    return head + frame


@traced
def main():
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    out = sys.argv[1]
    cache = sys.argv[2] if len(sys.argv) > 2 else tempfile.mkdtemp()
    nc = sys.argv[3] if len(sys.argv) > 3 else None
    configure(None)
    glo = Glo(cache)
    body = b"".join(bake_box(b, glo, cache, nc) for b in BOXES)
    with open(out, "wb") as f:
        f.write(b"TFRELIEF" + struct.pack("<II", 1, len(BOXES)) + body)
    print("GLO-30 tiles:", ", ".join(sorted(glo.used)))


if __name__ == "__main__":
    main()
