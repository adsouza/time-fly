#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "scipy", "pyproj==3.7.2", "zstandard"]
# ///
"""Bake the Antarctic Peninsula's lost ice shelves (`data/terrain/ice_shelves.bin`).

The game's ground (ETOPO 2022) has today's ice shelves as land; this table has the parts that have
broken up since they were first surveyed, and when. The fronts are those of "Coastal change data
for the Antarctic Peninsula region, 1843 to 2008" (Cook, Fox & Thomson 2021, UK Polar Data Centre,
doi:10.5285/07727663-9b94-4069-a486-67e4d82177d3, Open Government Licence v3.0), drawn from maps,
air photographs and satellite images and described by Cook & Vaughan (2010,
doi:10.5194/tc-4-77-2010):

    curl -L -o Coastal_change_line.gpkg "https://ramadda.data.bas.ac.uk/repository/entry/get/\\
Coastal_change_line.gpkg?entryid=synth%3A07727663-9b94-4069-a486-67e4d82177d3%3AL0NvYXN0YWxfY2hhbmdlX2xpbmUuZ3BrZw%3D%3D"
    uv run --script tools/bakers/bake_ice_shelves.py data/terrain/ice_shelves.bin Coastal_change_line.gpkg

The file (31 MB) is pinned below. SHELVES names, for each shelf, the surveys whose front runs from
coast to coast, loose ends within LINK_M of it joined. What a front and the coast and fronts of 2008
close off is the ice lost since. Between two surveys a front is taken to have moved evenly from the
one line to the other, so each cell holds the year its ice went, and cutting the map at a year
draws the front of that year. Ice older than the first survey is given the first survey's front.

Out to sea of the first front the years run on down, SEAWARD_M_PER_YEAR, so that the cut stays a
smooth line. Behind the fronts of 2008 ice that has gone since, such as more of Wilkins and the
bays Larsen B's glaciers filled, is given that last year, as far inland as SHELVES says; and
landward of the lost ice its years run on for LANDWARD_M, over the gaps between this source's coast
and the game's. The game never touches ground that stands over the sea.

Layout of `ice_shelves.bin` (little-endian): the magic b"TFS2", u32 cell (arcseconds), u32 tile
count, then per tile, sorted by (south, west): i16 south and i16 west (whole degrees), u32 byte
count, and that many bytes of a zstd stream of u8 cells, rows south to north, each west to east: 0
for none, else 1 + (the year the ice went - FIRST_YEAR) / YEAR_STEP, rounded.
"""

import hashlib
import math
import sqlite3
import struct
import sys
from pathlib import Path

import numpy as np

_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import configure, traced

MAGIC = b"TFS2"
GPKG_SHA256 = "47d0ca2c1cdcf9cfea147cb465f455464edb2f0e5f18eeef184158da0b50ac68"
# The source's code for the front of floating ice, and the last survey of them all.
FRONT = 22050
LAST = 2008
CELL_ARCSEC = 30
CELLS = 3600 // CELL_ARCSEC
FIRST_YEAR = 1930.0
YEAR_STEP = 0.32
# The surveys are worked out on a grid of this (m), south polar stereographic.
GRID_M = 200.0
LINK_M = 6_000.0
SEAWARD_M_PER_YEAR = 150.0
LANDWARD_M = 3_000.0
# Lost ice in smaller patches than this is left out.
LEAST_KM2 = 50.0
# The year the first survey's front stands for, and every year before it.
BEFORE = 1940.0
# Each shelf's middle (latitude, longitude), half the width of the square round it (m), how far
# behind the last front ice may have gone since (m), the surveys whose fronts bound that year's
# coast beside LAST's, and its fronts: (from this year on, the surveys
# whose fronts, together, stood then). Larsen A and Prince Gustav's shelf broke up in January 1995,
# and Larsen B between 31 January and early March 2002 (Cook & Vaughan 2010).
SHELVES = {
    "Prince Gustav Channel": (-64.2, -58.6, 60e3, 12e3, (), [
        (BEFORE, (1957,)), (1959.0, (1959,)), (1986.0, (1986,)), (1989.0, (1989,)),
        (1993.0, (1993,)), (1995.0, (1993,)), (1995.1, (1995,)), (2000.0, (2000,)),
    ]),
    "Larsen A": (-64.85, -60.2, 85e3, 15e3, (2002,), [
        (BEFORE, (1961,)), (1975.0, (1975,)), (1986.0, (1986,)), (1995.0, (1986,)),
        (1995.1, (1995,)), (1997.0, (1997,)), (2000.0, (2000,)),
    ]),
    "Larsen B": (-65.4, -60.9, 110e3, 40e3, (2002,), [
        (BEFORE, (1968,)), (1986.0, (1986,)), (1995.0, (1986,)), (1999.0, (1999,)),
        (2000.0, (2000,)), (2002.1, (2000,)), (2002.2, ()),
    ]),
    "Wordie": (-69.2, -67.5, 80e3, 15e3, (), [
        (BEFORE, (1966,)), (1974.0, (1974,)), (1979.0, (1979,)), (1989.0, (1989,)),
        (1997.0, (1997,)), (2001.0, (2001,)),
    ]),
    "George VI north": (-70.0, -68.5, 70e3, 15e3, (), [
        (BEFORE, (1989,)), (1989.0, (1989,)), (1997.0, (1997,)), (2001.0, (2001,)),
    ]),
    "Wilkins": (-70.25, -73.5, 75e3, 70e3, (), [
        (BEFORE, (1947, 1990)), (1990.0, (1990,)), (1997.0, (1997,)), (2000.0, (2000,)),
        (2002.0, (2002,)),
    ]),
    "Alexander Island's inlets": (-70.6, -72.0, 170e3, 8e3, (), [
        (BEFORE, (1947, 1990)), (1990.0, (1990,)), (1997.0, (1997,)), (2000.0, (2000,)),
        (2002.0, (2002,)),
    ]),
    "George VI south": (-73.0, -72.0, 160e3, 15e3, (), [
        (BEFORE, (1947, 1973)), (1973.0, (1973,)), (1986.0, (1986,)), (1991.0, (1991,)),
        (1997.0, (1997,)),
    ]),
    "Bach": (-72.0, -72.0, 90e3, 15e3, (), [
        (BEFORE, (1947, 1973)), (1973.0, (1973,)), (1986.0, (1986,)), (1997.0, (1997,)),
        (2001.0, (2001,)),
    ]),
}


def _points(blob, at=None):
    """The lines of a GeoPackage geometry, each an (n, 2) array."""
    if at is None:
        at = 8 + (0, 32, 48, 48, 64)[(blob[3] >> 1) & 7]
    order = "<" if blob[at] == 1 else ">"
    (kind, count) = struct.unpack_from(order + "II", blob, at + 1)
    at += 9
    if kind % 1000 == 2:
        width = 2 + {0: 0, 1: 1, 2: 1, 3: 2}[kind // 1000]
        line = np.frombuffer(blob, order + "f8", count * width, at).reshape(count, width)
        return [line[:, :2]], at + 8 * count * width
    lines = []
    for _ in range(count):
        more, at = _points(blob, at)
        lines += more
    return lines, at


@traced
def read(path):
    """`[(type, year, line)]` of the source, in metres, south polar stereographic."""
    with sqlite3.connect(f"{Path(path).resolve().as_uri()}?mode=ro", uri=True) as db:
        rows = db.execute("select coast_type, year, geom from Coastal_change_line order by fid")
        return [(kind, year, line) for kind, year, blob in rows for line in _points(blob)[0]]


@traced
def to_metres(lat, lon):
    from pyproj import Transformer

    return Transformer.from_crs(4326, 3031, always_xy=True).transform(lon, lat)


class Square:
    """The grid round one shelf, rows northward in the projection."""

    def __init__(self, lat, lon, half_m):
        x, y = to_metres(lat, lon)
        self.n = int(2 * half_m / GRID_M)
        self.x0, self.y0 = x - half_m, y - half_m

    def cells(self, x, y):
        return (y - self.y0) / GRID_M - 0.5, (x - self.x0) / GRID_M - 0.5

    def draw(self, lines):
        """The cells the lines cross."""
        out = np.zeros((self.n, self.n), bool)
        side = self.n * GRID_M
        for line in lines:
            x, y = line[:, 0] - self.x0, line[:, 1] - self.y0
            if x.max() < 0 or y.max() < 0 or x.min() > side or y.min() > side:
                continue
            steps = np.hypot(np.diff(x), np.diff(y))
            along = np.concatenate([[0], np.cumsum(steps)])
            t = np.linspace(0, along[-1], int(along[-1] / GRID_M * 3) + 2)
            row = np.floor(np.interp(t, along, y) / GRID_M).astype(int)
            col = np.floor(np.interp(t, along, x) / GRID_M).astype(int)
            on = (row >= 0) & (row < self.n) & (col >= 0) & (col < self.n)
            out[row[on], col[on]] = True
        return out


@traced
def linked(front, coast):
    """`front` with its loose ends joined to the nearest `coast` within LINK_M."""
    from scipy.ndimage import convolve, distance_transform_edt

    out = front.copy()
    ends = front & (convolve(front.astype(int), np.ones((3, 3), int), mode="constant") <= 2)
    far, (rows, cols) = distance_transform_edt(~coast, return_indices=True)
    for r, c in zip(*np.nonzero(ends & (far > 0) & (far <= LINK_M / GRID_M))):
        t = np.linspace(0, 1, int(far[r, c]) * 2 + 2)
        row = np.rint(r + (rows[r, c] - r) * t).astype(int)
        col = np.rint(c + (cols[r, c] - c) * t).astype(int)
        out[row, col] = True
    return out


def _closed(walls):
    """The cells `walls` cut off from the square's edge."""
    from scipy.ndimage import label

    parts, _ = label(~walls)
    edge = np.unique(np.concatenate([parts[0], parts[-1], parts[:, 0], parts[:, -1]]))
    return ~np.isin(parts, np.union1d(edge, [0]))


def _large(cells):
    """`cells` without their patches under LEAST_KM2: islets, and glaciers' own fronts."""
    from scipy.ndimage import label

    parts, _ = label(cells)
    large = np.bincount(parts.ravel()) * GRID_M**2 >= LEAST_KM2 * 1e6
    large[0] = False
    return large[parts]


@traced
def lost(front, coast):
    """The cells `front` and `coast` close off, the lines' own among them. What the coast closes off
    alone is an island, or ice that went between two of its surveys."""
    from scipy.ndimage import binary_dilation, generate_binary_structure

    cross = generate_binary_structure(2, 1)
    shore = binary_dilation(coast, cross)
    walls = shore | binary_dilation(linked(front, coast), cross)
    inside = _large(_closed(walls))
    return binary_dilation(inside, cross, iterations=2, mask=walls | inside)


@traced
def years(masks, lines, coast):
    """Each cell's year its ice went, from `[(year, lost since then)]` and the fronts of those
    years; 0 far from any."""
    from scipy.ndimage import distance_transform_edt

    out = np.zeros(coast.shape)
    # A survey that misses ice a later one has is a front that advanced: the later holds.
    ever = [mask.copy() for _, mask in masks]
    for i in range(len(ever) - 2, -1, -1):
        ever[i] |= ever[i + 1]
    for i, (year, _) in enumerate(masks):
        last = i + 1 == len(masks)
        following = np.zeros_like(coast) if last else ever[i + 1]
        went = ever[i] & ~following
        if not went.any():
            continue
        until = LAST if last else masks[i + 1][0]
        # From the front of this survey (away from what it closed off) to the next's.
        behind = following if following.any() else coast
        outer = distance_transform_edt(~lines[i])
        inner = distance_transform_edt(~behind)
        out[went] = (year + (until - year) * outer / np.maximum(outer + inner, 1e-9))[went]
    first = ever[0]
    away, (rows, cols) = distance_transform_edt(~first, return_indices=True)
    # Landward is where the nearest lost ice lies on the coast and clear of the first front.
    to_coast, to_front = (distance_transform_edt(~a)[rows, cols] * GRID_M for a in (coast, lines[0]))
    landward = (to_coast <= 3 * GRID_M) & (to_front > LANDWARD_M) & (away * GRID_M <= LANDWARD_M)
    beyond = np.maximum(out[rows, cols], 0) if first.any() else out
    seaward = np.maximum(BEFORE - away * GRID_M / SEAWARD_M_PER_YEAR, 0)
    return np.where(first, out, np.where(landward, beyond, seaward))


@traced
def gone_since(first, walls, last, reach_m):
    """The cells up to `reach_m` from the lost ice `first` by a way that crosses none of `walls`,
    the coast and every front before LAST's, and the fronts of LAST only from `first` and clear of
    the corners where its own front meets them: land, ice, and the sea that ice has left since."""
    from scipy.ndimage import binary_dilation, generate_binary_structure

    cross = generate_binary_structure(2, 1)
    way_in = binary_dilation(first, cross, iterations=3) & ~binary_dilation(walls, cross, 8)
    walls = walls | last & ~way_in
    free = ~binary_dilation(walls, cross)
    steps = int(reach_m / GRID_M)
    return binary_dilation(first & free, cross, iterations=steps, mask=free)


@traced
def levels(year):
    """The baked bytes of the years."""
    level = 1 + np.rint((year - FIRST_YEAR) / YEAR_STEP)
    return np.where(year < FIRST_YEAR, 0, np.clip(level, 1, 255)).astype(np.uint8)


@traced
def bake(lines):
    """`{(south, west): (CELLS, CELLS) levels}` and each shelf's lost area (km2) by year."""
    from scipy.ndimage import map_coordinates

    tiles, areas = {}, {}
    at = (np.arange(CELLS) + 0.5) / CELLS
    for name, (lat, lon, half_m, behind_m, today, fronts) in SHELVES.items():
        square = Square(lat, lon, half_m)

        def front(*surveys):
            return square.draw([l for kind, y, l in lines if kind == FRONT and y in surveys])

        ground = square.draw([l for kind, y, l in lines if kind != FRONT and y and y >= 1999])
        last = front(LAST, *today)
        coast = ground | last
        drawn = [front(*surveys) for _, surveys in fronts]
        masks = [(year, lost(line, coast)) for (year, _), line in zip(fronts, drawn)]
        areas[name] = [(year, float(mask.sum()) * GRID_M**2 / 1e6) for year, mask in masks]
        went = years(masks, drawn, coast)
        older = {y for kind, y, _ in lines if kind == FRONT} - {LAST, *today}
        walls = ground | linked(front(*older), coast)
        since = gone_since(masks[0][1], walls, last, behind_m)
        went = np.where(since & (went < BEFORE), LAST, went)
        reach = half_m * math.sqrt(2) / 111e3
        wide = reach / math.cos(math.radians(lat))
        for south in range(math.floor(lat - reach), math.ceil(lat + reach)):
            for west in range(math.floor(lon - wide), math.ceil(lon + wide)):
                lons, lats = np.meshgrid(west + at, south + at)
                spot = square.cells(*to_metres(lats, lons))
                found = levels(map_coordinates(went, spot, order=1, cval=0.0))
                if found.any():
                    old = tiles.get((south, west), np.zeros_like(found))
                    tiles[south, west] = np.maximum(old, found)
    return tiles, areas


@traced
def write(tiles, path):
    """`ice_shelves.bin` (module docs) from `bake`'s tiles."""
    import zstandard

    z = zstandard.ZstdCompressor(level=19)
    parts = [MAGIC, struct.pack("<II", CELL_ARCSEC, len(tiles))]
    for (south, west), cells in sorted(tiles.items()):
        packed = z.compress(np.ascontiguousarray(cells).tobytes())
        parts += [struct.pack("<hhI", south, west, len(packed)), packed]
    Path(path).write_bytes(b"".join(parts))


@traced
def main(argv):
    configure(None)
    out, source = argv[1:3]
    with open(source, "rb") as f:
        digest = hashlib.file_digest(f, "sha256").hexdigest()
    if digest != GPKG_SHA256:
        raise SystemExit(f"{source} is not the pinned file: sha256 {digest}")
    tiles, areas = bake(read(source))
    write(tiles, out)
    for name, by_year in areas.items():
        print(name, *(f"{year:.0f}: {area:.0f}" for year, area in by_year))
    print(f"{len(tiles)} tiles, {Path(out).stat().st_size} bytes")


if __name__ == "__main__":
    main(sys.argv)
