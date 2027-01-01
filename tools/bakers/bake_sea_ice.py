#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "scipy", "netCDF4", "tifffile", "imagecodecs", "pyproj==3.7.2", "zstandard"]
# ///
"""Bake the summer sea ice of the last two centuries (`data/terrain/sea_ice.bin`).

The north is "Gridded Monthly Sea Ice Extent and Concentration, 1850 Onward, Version 2" (Walsh,
Chapman, Fetterer & Stewart 2019, NSIDC G10010, doi:10.7265/jj4s-tq79): ships' logs, whalers'
records and ice charts until 1978 and satellites since, on a quarter-degree grid. The south is the
"Sea Ice Index, Version 4" (Fetterer, Knowles, Meier, Savoie, Windnagel & Stafford 2025, NSIDC
G02135, doi:10.7265/a98x-0f50): the satellites' monthly means from 1979 on, on a 25 km grid. Both
are NOAA@NSIDC's, free to use with their citation.

    base=https://noaadata.apps.nsidc.org/NOAA
    curl -O $base/G10010_V2/G10010_SIBT1850_V2.zip
    curl -O $base/G02135/south/monthly/geotiff/01_Jan/S_197901_concentration_v4.0.tif  # and so on:
    # January to March (01_Jan, 02_Feb, 03_Mar) of every year in SOUTH
    uv run --script tools/bakers/bake_sea_ice.py data/terrain/sea_ice.bin ZIP SOUTH_DIR

Both downloads are pinned below. The server drops many connections: have curl retry.

The game has no seasons, and its land is drawn in summer, so each hemisphere keeps the mean of its
own summer's three months: July to September in the north, January to March in the south. NORTH and
SOUTH list the spans of years averaged, each about a year the game interpolates between. Coasts are
filled from the nearest sea, so that a fjord the sources call land has its neighbours' ice.

Layout of `sea_ice.bin` (little-endian): the magic b"TFS1", then for the north and for the south:
i16 south edge (degrees), u16 rows and u16 columns of cells half a degree tall and one wide, from
the south edge up and from 180 W eastward, u16 count of years and that many i16 years; then the u32
byte count and the bytes of one zstd stream of the cells' ice cover in percent, u8, a year at a time.
"""

import hashlib
import struct
import sys
import tempfile
import zipfile
from pathlib import Path

import numpy as np

_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import configure, traced

MAGIC = b"TFS1"
ZIP_SHA256 = "8b5c779a440b6f69bff1f2e6148d253a7df4c36d49a36d1b0cece4a20840a092"
ZIP_MEMBER = "G10010_sibt1850_v2.0.nc"
# The digest of the southern files' names and digests, one "<name> <sha256>" a line, sorted.
SOUTH_SHA256 = "c102183d85fdacdcc42c5924278e4524e95124f44175bb2becc0d03d3c5003a0"
# (the year the mean stands for, its first and last summers).
NORTH = ((1857, 1850, 1869), (1900, 1890, 1909), (1930, 1920, 1939), (1960, 1950, 1969),
         (1991, 1984, 1998), (2013, 2008, 2017))
SOUTH = ((1985, 1979, 1991), (1998, 1992, 2004), (2010, 2005, 2015), (2021, 2016, 2026))
NORTH_MONTHS = (7, 8, 9)
SOUTH_MONTHS = ((1, "01_Jan"), (2, "02_Feb"), (3, "03_Mar"))
NORTH_ROWS = (38, 104)  # the south edge (degrees) and the rows of half a degree
SOUTH_ROWS = (-80, 60)
COLS = 360
# Cover under this (percent) is the sources' noise, much of it along coasts.
LEAST = 8


@traced
def fill_land(cover, south):
    """`cover` with its unknown (NaN) cells taken from the nearest known one on the ground."""
    from scipy.spatial import cKDTree

    rows, cols = cover.shape
    lat = np.radians(south + (np.arange(rows) + 0.5) * 0.5)[:, None]
    lon = np.radians(-180 + np.arange(cols) + 0.5)[None, :]
    at = np.stack(
        np.broadcast_arrays(np.cos(lat) * np.cos(lon), np.cos(lat) * np.sin(lon), np.sin(lat)), -1
    )
    known = np.isfinite(cover)
    _, nearest = cKDTree(at[known]).query(at[~known])
    out = cover.copy()
    out[~known] = cover[known][nearest]
    return out


@traced
def percent(cover):
    """The baked bytes of a mean cover in percent."""
    return np.where(cover < LEAST, 0, np.rint(np.clip(cover, 0, 100))).astype(np.uint8)


def _mean(stack):
    """The mean over the first axis of what is known there; NaN where nothing is."""
    known = np.isfinite(stack).sum(axis=0)
    return np.where(known > 0, np.nansum(stack, axis=0) / np.maximum(known, 1), np.nan)


@traced
def north(nc_path):
    """The northern cells' mean summer cover (percent) in each span of NORTH."""
    import netCDF4

    south, rows = NORTH_ROWS
    with netCDF4.Dataset(nc_path) as src:
        conc = src["seaice_conc"]
        conc.set_auto_mask(False)
        lat = np.asarray(src["latitude"][:], np.float64)
        keep = np.flatnonzero((lat > south) & (lat < south + rows / 2))
        out = []
        for _, first, last in NORTH:
            total = []
            for year in range(first, last + 1):
                for month in NORTH_MONTHS:
                    a = conc[(year - 1850) * 12 + month - 1, keep[0] : keep[-1] + 1].astype(float)
                    total.append(np.where(a <= 100, a, np.nan))
            # Rows from the south, columns from 180 W, two by four quarter degrees a cell.
            mean = np.roll(_mean(np.stack(total))[::-1], 720, axis=1)
            cells = mean.reshape(rows, 2, COLS, 4).transpose(1, 3, 0, 2).reshape(8, rows, COLS)
            out.append(percent(fill_land(_mean(cells), south)))
    return np.stack(out)


@traced
def south(folder):
    """The southern cells' mean summer cover (percent) in each span of SOUTH."""
    import tifffile
    from pyproj import Transformer

    edge, rows = SOUTH_ROWS
    # Nine samples a cell, each from the 25 km pixel it falls in.
    lat = edge + (np.arange(rows * 3) + 0.5) / 6
    lon = -180 + (np.arange(COLS * 3) + 0.5) / 3
    lon, lat = np.meshgrid(lon, lat)
    x, y = Transformer.from_crs(4326, 3412, always_xy=True).transform(lon, lat)
    col = np.floor((x + 3_950_000.0) / 25_000.0).astype(int)
    row = np.floor((4_350_000.0 - y) / 25_000.0).astype(int)
    out = []
    for _, first, last in SOUTH:
        total = []
        for year in range(first, last + 1):
            for month, _ in SOUTH_MONTHS:
                path = Path(folder) / south_name(year, month)
                if path.exists():
                    a = tifffile.imread(path).astype(float)
                    total.append(np.where(a <= 1000, a / 10, np.nan))
        mean = _mean(np.stack(total))
        within = (row >= 0) & (row < mean.shape[0]) & (col >= 0) & (col < mean.shape[1])
        # Off the grid's corners is open ocean.
        fine = np.zeros(lon.shape)
        fine[within] = mean[row[within], col[within]]
        cells = fine.reshape(rows, 3, COLS, 3).transpose(1, 3, 0, 2).reshape(9, rows, COLS)
        out.append(percent(fill_land(_mean(cells), edge)))
    return np.stack(out)


@traced
def south_name(year, month):
    return f"S_{year}{month:02}_concentration_v4.0.tif"


@traced
def write(maps, path):
    """`sea_ice.bin` (module docs) from `(south edge, years, cells)` of each hemisphere."""
    import zstandard

    z = zstandard.ZstdCompressor(level=19)
    parts = [MAGIC]
    for edge, years, cells in maps:
        packed = z.compress(np.ascontiguousarray(cells).tobytes())
        parts += [
            struct.pack("<hHHH", edge, cells.shape[1], cells.shape[2], len(years)),
            struct.pack(f"<{len(years)}hI", *years, len(packed)),
            packed,
        ]
    Path(path).write_bytes(b"".join(parts))


def _sha256(path):
    with open(path, "rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


@traced
def check(zip_path, folder):
    """Stops the bake on downloads that are not the pinned ones."""
    found = _sha256(zip_path)
    if found != ZIP_SHA256:
        raise SystemExit(f"{zip_path} is not the pinned archive: sha256 {found}")
    names = sorted(p.name for p in Path(folder).glob("S_*_concentration_v4.0.tif"))
    lines = "".join(f"{name} {_sha256(Path(folder) / name)}\n" for name in names)
    found = hashlib.sha256(lines.encode()).hexdigest()
    if found != SOUTH_SHA256:
        raise SystemExit(f"{folder} holds {len(names)} files, not the pinned ones: {found}")


@traced
def main(argv):
    configure(None)
    out, zip_path, folder = argv[1:4]
    check(zip_path, folder)
    with tempfile.TemporaryDirectory() as tmp, zipfile.ZipFile(zip_path) as z:
        z.extract(ZIP_MEMBER, tmp)
        above = north(Path(tmp) / ZIP_MEMBER)
    below = south(folder)
    write(
        [
            (NORTH_ROWS[0], [y for y, _, _ in NORTH], above),
            (SOUTH_ROWS[0], [y for y, _, _ in SOUTH], below),
        ],
        out,
    )
    for name, spans, cells in (("north", NORTH, above), ("south", SOUTH, below)):
        print(name, *(f"{y}: {(c >= 15).sum()}" for (y, _, _), c in zip(spans, cells)))
    print(f"{Path(out).stat().st_size} bytes")


if __name__ == "__main__":
    main(sys.argv)
