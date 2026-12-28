# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "zstandard==0.25.0"]
# ///
"""Bake New York's double-ended ferries: the Staten Island Ferry, and the steam ferries of the
harbour's older dates.

    python3 tools/bakers/bake_double_enders.py WATER

writes `data/culture/double_enders.json`, in the shape of `ferries.json` (`bake_ferries.py`).

- **Lines** (`LINES`) and where they landed (`FEET`, the foot of a street) are read off maps of
  the time and lists of the lines (`SOURCES`).
- **Slips** are fitted to the shore the game draws at each date, which lies up to 100 m from the
  mapped one: near the foot of the street, boats lie side by side with their bows at the shore, in
  water clear of the mapped piers and waterside buildings. Folder WATER holds that shore: the
  ignored test `write_new_yorks_water` (`timefly_worldgen`) writes it to `TIMEFLY_WATER`. The historical packs must be
  there (`packaging/fetch_historical.py`).
- **Courses** go the shortest way that keeps off the shore.
- **Times** come from the ignored test `rewrite_the_ferry_times`, as for `ferries.json`.
"""

import argparse
import heapq
import json
import math
import struct
import sys
from concurrent.futures import ProcessPoolExecutor
from functools import partial
from itertools import chain, pairwise
from pathlib import Path

import numpy as np
import zstandard

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/bake"))
from timefly_bake.log import configure, traced

OUT = ROOT / "data/culture/double_enders.json"
PACKS = ROOT / "crates/timefly/assets"

# The water's grid: its south-west corner, its spacing (m) and its size.
SOUTH, WEST, CELL_M, ROWS, COLS = 40.60, -74.10, 8.0, 3200, 1900
M_PER_LAT = 111_195.0
M_PER_LON = M_PER_LAT * math.cos(math.radians(40.7))

# The foot of a street: latitude, longitude, and the way out over the water (degrees clockwise
# from north).
FEET = {
    # Manhattan, on the Hudson.
    "liberty": ("Liberty Street", 40.7108, -74.0149, 283),
    "cortlandt": ("Cortlandt Street", 40.7122, -74.0143, 283),
    "barclay": ("Barclay Street", 40.7145, -74.0137, 283),
    "chambers": ("Chambers Street", 40.7172, -74.0132, 283),
    "franklin": ("Franklin Street", 40.7197, -74.0124, 281),
    "desbrosses": ("Desbrosses Street", 40.7235, -74.0109, 279),
    "canal": ("Canal Street", 40.7258, -74.0110, 280),
    "christopher": ("Christopher Street", 40.7325, -74.0103, 272),
    "west-14th": ("West 14th Street", 40.7423, -74.0094, 285),
    "west-23rd": ("West 23rd Street", 40.7488, -74.0083, 295),
    "west-42nd": ("West 42nd Street", 40.7613, -74.0004, 299),
    # Manhattan, on the harbor and the East River.
    "whitehall": ("Whitehall Street", 40.7010, -74.0125, 175),
    "wall": ("Wall Street", 40.7046, -74.0058, 130),
    "fulton": ("Fulton Street", 40.7058, -74.0018, 128),
    "peck": ("Peck Slip", 40.7078, -73.9998, 138),
    "roosevelt": ("Roosevelt Street", 40.7093, -73.9975, 145),
    "james": ("James Slip", 40.7097, -73.9962, 150),
    "catherine": ("Catherine Street", 40.7098, -73.9947, 160),
    "grand": ("Grand Street", 40.7128, -73.9765, 100),
    "houston": ("Houston Street", 40.7195, -73.9735, 105),
    "east-10th": ("East 10th Street", 40.7265, -73.9718, 110),
    "east-23rd": ("East 23rd Street", 40.7361, -73.9740, 105),
    "east-34th": ("East 34th Street", 40.7437, -73.9713, 110),
    "east-92nd": ("East 92nd Street", 40.7805, -73.9430, 85),
    # Brooklyn and Queens.
    "fulton-brooklyn": ("Fulton Street, Brooklyn", 40.7033, -73.9957, 310),
    "main": ("Main Street, Brooklyn", 40.7044, -73.9907, 345),
    "bridge": ("Bridge Street, Brooklyn", 40.7053, -73.9850, 345),
    "montague": ("Montague Street, Brooklyn", 40.6965, -73.9990, 300),
    "atlantic": ("Atlantic Avenue, Brooklyn", 40.6930, -74.0010, 295),
    "hamilton": ("Hamilton Avenue, Brooklyn", 40.6842, -74.0085, 305),
    "39th": ("39th Street, Brooklyn", 40.6570, -74.0170, 300),
    "69th": ("69th Street, Bay Ridge", 40.6390, -74.0375, 290),
    "broadway": ("Broadway, Williamsburg", 40.7107, -73.9690, 285),
    "grand-williamsburg": ("Grand Street, Williamsburg", 40.7162, -73.9667, 285),
    "greenpoint": ("Greenpoint Avenue", 40.7304, -73.9620, 270),
    "hunters-point": ("Hunters Point", 40.7430, -73.9605, 285),
    "astoria": ("Astoria", 40.7725, -73.9345, 280),
    # New Jersey.
    "exchange-place": ("Exchange Place, Jersey City", 40.7163, -74.0325, 100),
    "communipaw": ("Communipaw Terminal", 40.7076, -74.0335, 80),
    "pavonia": ("Pavonia Terminal", 40.7260, -74.0300, 100),
    "hoboken": ("Hoboken Terminal", 40.7345, -74.0270, 110),
    "hoboken-14th": ("14th Street, Hoboken", 40.7530, -74.0240, 100),
    "weehawken": ("Weehawken Terminal", 40.7640, -74.0200, 118),
    # Staten Island.
    "st-george": ("St. George", 40.6438, -74.0720, 50),
    "tompkinsville": ("Tompkinsville", 40.6380, -74.0735, 75),
    "stapleton": ("Stapleton", 40.6275, -74.0720, 70),
    "vanderbilts-landing": ("Vanderbilt's Landing", 40.6200, -74.0700, 70),
}

# Lines whose ways cross have headways that divide each other, or their boats would meet.
# A date of the game: the years its rows hold for, each network's boat (length and beam, m) and
# the ferry houses' look; then the lines: (network, boats an hour, the feet called at going out).
DATES = {
    1820: (
        (1814, 1835),
        {"east-river": (24, 9), "hudson": (24, 9)},
        "shed",
        [
            ("east-river", 4, "fulton", "fulton-brooklyn"),
            ("hudson", 3, "cortlandt", "exchange-place"),
        ],
    ),
    1857: (
        (1851, 1860),
        {n: (52, 16.5) for n in ("east-river", "hudson", "staten-island")},
        "timber",
        [
            (
                "staten-island",
                1,
                "whitehall",
                "tompkinsville",
                "stapleton",
                "vanderbilts-landing",
            ),
            ("east-river", 5, "whitehall", "atlantic"),
            ("east-river", 4, "whitehall", "hamilton"),
            ("east-river", 5, "wall", "montague"),
            ("east-river", 8, "fulton", "fulton-brooklyn"),
            ("east-river", 4, "roosevelt", "bridge"),
            ("east-river", 5, "catherine", "main"),
            ("east-river", 3, "peck", "broadway"),
            ("east-river", 5, "grand", "broadway"),
            ("east-river", 4, "grand", "grand-williamsburg"),
            ("east-river", 5, "houston", "grand-williamsburg"),
            ("east-river", 3, "east-10th", "greenpoint"),
            ("east-river", 3, "east-23rd", "greenpoint"),
            ("hudson", 5, "cortlandt", "exchange-place"),
            ("hudson", 4, "barclay", "hoboken"),
            ("hudson", 3, "canal", "hoboken"),
            ("hudson", 3, "christopher", "hoboken"),
        ],
    ),
    1900: (
        (1897, 1904),
        {
            "east-river": (52, 16.5),
            "hudson": (62, 19),
            "staten-island": (68, 18.6),
        },
        "terminal",
        [
            ("staten-island", 2, "whitehall", "st-george"),
            ("east-river", 4, "whitehall", "atlantic"),
            ("east-river", 4, "whitehall", "hamilton"),
            ("east-river", 2, "whitehall", "39th"),
            ("hudson", 2, "whitehall", "communipaw"),
            ("east-river", 4, "wall", "montague"),
            ("east-river", 6, "fulton", "fulton-brooklyn"),
            ("east-river", 2, "roosevelt", "broadway"),
            ("east-river", 4, "catherine", "main"),
            ("east-river", 2, "james", "hunters-point"),
            ("east-river", 4, "grand", "broadway"),
            ("east-river", 4, "grand", "grand-williamsburg"),
            ("east-river", 4, "houston", "grand-williamsburg"),
            ("east-river", 2, "east-10th", "greenpoint"),
            ("east-river", 2, "east-23rd", "greenpoint"),
            ("east-river", 2, "east-23rd", "broadway"),
            ("east-river", 4, "east-34th", "hunters-point"),
            ("east-river", 2, "east-92nd", "astoria"),
            ("hudson", 4, "liberty", "communipaw"),
            ("hudson", 4, "cortlandt", "exchange-place"),
            ("hudson", 4, "desbrosses", "exchange-place"),
            ("hudson", 2, "west-23rd", "exchange-place"),
            ("hudson", 4, "chambers", "pavonia"),
            ("hudson", 2, "west-23rd", "pavonia"),
            ("hudson", 4, "barclay", "hoboken"),
            ("hudson", 4, "christopher", "hoboken"),
            ("hudson", 4, "west-14th", "hoboken-14th"),
            ("hudson", 2, "franklin", "weehawken"),
            ("hudson", 4, "west-42nd", "weehawken"),
        ],
    ),
    1950: (
        (1947, 1954),
        {"hudson": (62, 19), "narrows": (62, 19), "staten-island": (77, 20)},
        "terminal",
        [
            ("staten-island", 4, "whitehall", "st-george"),
            ("narrows", 4, "69th", "st-george"),
            ("hudson", 4, "liberty", "communipaw"),
            ("hudson", 2, "cortlandt", "weehawken"),
            ("hudson", 4, "barclay", "hoboken"),
            ("hudson", 4, "christopher", "hoboken"),
            ("hudson", 4, "chambers", "pavonia"),
            ("hudson", 4, "west-42nd", "weehawken"),
        ],
    ),
    1991: (
        (1965, 2004),
        {"staten-island": (90.5, 21.3)},
        None,
        [("staten-island", 3, "whitehall", "st-george")],
    ),
    2026: (
        (2005, None),
        {"staten-island": (94.5, 21.3)},
        None,
        [("staten-island", 4, "whitehall", "st-george")],
    ),
}

SOURCES = [
    "Colton, G. W. (1855). Map of New York and the Adjacent Cities. New York: J. H. Colton & Co. (The ferry lines and their slips.) https://commons.wikimedia.org/wiki/File:1855_Colton_Map_of_New_York_City,_Manhattan,_Brooklyn,_Hoboken_(first_edition)_-_Geographicus_-_NewYorkCity-colton-1855.jpg",
    "New Map of New York City from the latest surveys, showing all the ferries and steamship docks (1890s). Library of Congress 2003630444. https://commons.wikimedia.org/wiki/File:New_map_of_New_York_City_-_from_the_latest_surveys_showing_all_the_ferries_and_steamship_docks,_elevated,_cable,_and_cross_town_car_lines_LOC_2003630444.jpg",
    "Wikipedia, List of ferries across the East River (the lines' years). https://en.wikipedia.org/wiki/List_of_ferries_across_the_East_River",
    "Wikipedia, List of ferries across the Hudson River to New York City (the lines' years). https://en.wikipedia.org/wiki/List_of_ferries_across_the_Hudson_River_to_New_York_City",
    "Wikipedia, Staten Island Ferry (its landings, boats and years). https://en.wikipedia.org/wiki/Staten_Island_Ferry",
    "New York City Department of Transportation, Staten Island Ferry Facts (five boats, 15 minutes apart in the rush hours). https://www.nyc.gov/html/dot/html/ferrybus/ferry-facts.shtml",
]

# Water this deep (m) floats a boat's outline in its slip and on its way.
AFLOAT_M = 0.5
# The room (m) each side of a boat between the racks of its slip, and from slip to slip.
RACK_ROOM_M = 1.6
RACK_M = 2.4
# A slip is looked for this far (m) along the shore from the foot of its street, and turned by
# this much (degrees) from the street's line.
ALONG_M = 220
TURNED = 24
# Water in the middle of the harbour.
OFFSHORE = 40.690, -74.035
# Open water (m) off the mouth of a slip.
OFFING_M = 70.0
# A course's cells, its room from the shore in cells beyond which more makes no odds.
COURSE_CELL = 3
ROOM_CELLS = 9
# A course leaves and meets its slip's line this many boat's lengths off its bow.
RUN_LENGTHS = 2.3
# Mapped outlines that are no deck or building: joined marinas, breakwaters.
OUTLINES = {19, 20, 21}


def _xy(lat, lon):
    return np.array([(lon - WEST) * M_PER_LON, (lat - SOUTH) * M_PER_LAT])


def _latlon(p, digits=6):
    return [
        round(float(SOUTH + p[1] / M_PER_LAT), digits),
        round(float(WEST + p[0] / M_PER_LON), digits),
    ]


def _way(degrees):
    a = math.radians(degrees)
    return np.array([math.sin(a), math.cos(a)])


def _frames(path):
    """The rows of each frame of a survey pack (`bake_ohm_buildings._write_bundle`)."""
    raw = path.read_bytes()
    (n,) = struct.unpack_from("<I", raw)
    at = 4 + 4 * n
    for size in struct.unpack_from(f"<{n}I", raw, 4):
        frame = zstandard.ZstdDecompressor().decompress(
            raw[at : at + size], max_output_size=1 << 29
        )
        at += size
        yield json.loads(frame)


def _outlines_in(path):
    far = np.array([COLS, ROWS]) * CELL_M
    found = []
    for rows in _frames(path):
        for r in rows:
            at = _xy(r[4] / 1e7, r[3] / 1e7)
            if r[9] in OUTLINES or (at < 0).any() or (at > far).any():
                continue
            for polygon in r[5]:
                ring = np.array(polygon[0], float) / 1e7 * [M_PER_LON, M_PER_LAT]
                found.append((r[1], r[2], at + ring))
    return found


@traced
def outlines():
    """(first year, last year, points) of every mapped pier and building of the harbour."""
    layers = ("ohm-buildings", "ohm-industry", "modern-piers")
    packs = [sorted((PACKS / layer).glob("*.ohb")) for layer in layers]
    if not all(packs):
        raise SystemExit(f"fetch the packs of {layers} first")
    with ProcessPoolExecutor() as pool:
        found = pool.map(_outlines_in, list(chain.from_iterable(packs)), chunksize=8)
        return [row for rows in found for row in rows]


def _filled(clear, ring):
    """Marks the cells of `clear` in and right beside `ring` False."""
    low = np.floor((ring.min(0) - CELL_M) / CELL_M).astype(int)
    high = np.ceil((ring.max(0) + CELL_M) / CELL_M).astype(int)
    low, high = np.maximum(low, 0), np.minimum(high, [COLS - 1, ROWS - 1])
    if (high < low).any():
        return
    xs = (np.arange(low[0], high[0] + 1)) * CELL_M
    ys = (np.arange(low[1], high[1] + 1)) * CELL_M
    x, y = np.meshgrid(xs, ys)
    inside, near = np.zeros(x.shape, bool), np.full(x.shape, np.inf)
    for a, b in zip(ring, np.roll(ring, -1, 0)):
        dx, dy = b - a
        t = np.clip(
            ((x - a[0]) * dx + (y - a[1]) * dy) / max(dx * dx + dy * dy, 1e-9), 0, 1
        )
        near = np.minimum(near, np.hypot(x - a[0] - t * dx, y - a[1] - t * dy))
        crosses = (a[1] > y) != (b[1] > y)
        with np.errstate(divide="ignore", invalid="ignore"):
            inside ^= crosses & (x < dx * (y - a[1]) / dy + a[0])
    clear[low[1] : high[1] + 1, low[0] : high[0] + 1] &= ~(
        inside | (near < CELL_M * 0.8)
    )


class Harbour:
    """The drawn water of a date, and what stands in it."""

    def __init__(self, folder, date, mapped):
        depth = np.fromfile(folder / f"{date}.bin", np.int8).reshape(ROWS, COLS) / 10.0
        self.wet = depth > 0.0
        self.clear = depth > AFLOAT_M
        for first, last, ring in mapped:
            if first <= date + 0.5 < last:
                at = (ring / CELL_M).astype(int)
                at = np.clip(at, 0, [COLS - 1, ROWS - 1])
                if self.wet[at[:, 1], at[:, 0]].any():
                    _filled(self.clear, ring)
        n = COURSE_CELL
        coarse = self.clear[: ROWS // n * n, : COLS // n * n]
        open_ = coarse.reshape(ROWS // n, n, COLS // n, n).all((1, 3))
        self.room = np.zeros(open_.shape, int)
        for k in range(1, ROOM_CELLS + 1):
            self.room[open_] = k
            padded = np.pad(open_, 1)
            open_ = padded[1:-1, 1:-1].copy()
            for dy in (-1, 0, 1):
                for dx in (-1, 0, 1):
                    open_ &= padded[
                        1 + dy : padded.shape[0] - 1 + dy,
                        1 + dx : padded.shape[1] - 1 + dx,
                    ]

        self.reached = self._reached()

    def _reached(self):
        """The coarse cells that a boat can sail to from the middle of the harbour."""
        reached, edge = np.zeros(self.room.shape, bool), [self._cell(_xy(*OFFSHORE))]
        reached[edge[0]] = True
        while edge:
            y, x = edge.pop()
            for n in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
                inside = 0 <= n[0] < reached.shape[0] and 0 <= n[1] < reached.shape[1]
                if inside and not reached[n] and self.room[n]:
                    reached[n] = True
                    edge.append(n)
        return reached

    @staticmethod
    def _cell(p):
        return int(p[1] / CELL_M / COURSE_CELL), int(p[0] / CELL_M / COURSE_CELL)

    def _all(self, grid, points):
        at = np.round(points / CELL_M).astype(int)
        at = np.clip(at, 0, [COLS - 1, ROWS - 1])
        return grid[at[..., 1], at[..., 0]]

    def bow(self, at, out, length, beam):
        """How far (m) along `out` from `at` a boat's bow lies nearest the shore, its slip and its
        offing clear; `None` where there is no such water."""
        side = np.array([out[1], -out[0]])
        across = np.linspace(-1, 1, 5) * (beam / 2 + RACK_ROOM_M + RACK_M)
        ahead = np.arange(-150.0, 260.0, 4.0)
        points = at + ahead[:, None, None] * out + across[:, None] * side
        clear = self._all(self.clear, points).all(1)
        wet = self._all(self.wet, points[:, 2])
        need = int((length + OFFING_M) / 4)
        for k in range(1, len(ahead) - need):
            off = at + out * (ahead[k] + RUN_LENGTHS * length)
            if clear[k : k + need].all() and self.reached[self._cell(off)]:
                dry = k - 1
                while dry > 0 and wet[dry] and clear[dry]:
                    dry -= 1
                gap = ahead[k] - ahead[dry]
                return None if gap > 60 else (ahead[k], gap)
        return None

    def slips(self, foot, boats):
        """Slips side by side for `boats` near `foot`: the bow and the way out of each, and how far
        behind it the shore is."""
        _, lat, lon, heading = FEET[foot]
        at, best = _xy(lat, lon), None
        wides = [b[1] + 2 * RACK_ROOM_M + RACK_M for b in boats]
        middles = np.cumsum(wides) - np.array(wides) / 2 - sum(wides) / 2
        for turn in range(-TURNED, TURNED + 1, 4):
            out = _way(heading + turn)
            side = np.array([out[1], -out[0]])
            for along in range(-ALONG_M, ALONG_M + 1, 10):
                fits = [
                    self.bow(at + side * (along + m), out, *b)
                    for m, b in zip(middles, boats)
                ]
                if None in fits:
                    continue
                offs = [f[0] for f in fits]
                cost = abs(along) + 1.5 * abs(turn) + 2.0 * (max(offs) - min(offs))
                cost += sum(f[1] for f in fits) / len(fits) + 0.2 * abs(offs[0])
                if best is None or cost < best[0]:
                    rows = [
                        (at + side * (along + m) + out * f[0], heading + turn, f[1])
                        for m, f in zip(middles, fits)
                    ]
                    best = (cost, rows)
        if best is None:
            raise SystemExit(f"no room for {len(boats)} slips at {foot}")
        print(f"  {foot}: {len(boats)} slips, cost {best[0]:.0f}")
        return best[1]

    def course(self, a, b):
        """The way from `a` to `b` that keeps off the shore, as few points as will do."""
        unit = CELL_M * COURSE_CELL
        cell = self._cell
        start, goal = cell(a), cell(b)
        cost = lambda c: 1.0 + 0.35 * (ROOM_CELLS - self.room[c]) ** 1.5 / 3.0
        best, came, queue = {start: 0.0}, {}, [(0.0, start)]
        while queue:
            _, c = heapq.heappop(queue)
            if c == goal:
                break
            for dy in (-1, 0, 1):
                for dx in (-1, 0, 1):
                    n = (c[0] + dy, c[1] + dx)
                    if n == c or not (
                        0 <= n[0] < self.room.shape[0]
                        and 0 <= n[1] < self.room.shape[1]
                    ):
                        continue
                    if self.room[n] == 0:
                        continue
                    far = best[c] + math.hypot(dx, dy) * cost(n)
                    if far < best.get(n, math.inf):
                        best[n], came[n] = far, c
                        ahead = math.hypot(n[0] - goal[0], n[1] - goal[1])
                        heapq.heappush(queue, (far + ahead, n))
        if goal not in best:
            raise SystemExit(f"no way from {_latlon(a)} to {_latlon(b)}")
        cells = [goal]
        while cells[-1] != start:
            cells.append(came[cells[-1]])
        cells = cells[::-1]
        points = [
            a,
            *(np.array([(c[1] + 0.5), (c[0] + 0.5)]) * unit for c in cells[1:-1]),
            b,
        ]
        spent = lambda p, q: sum(
            cost(cell(p + (q - p) * t))
            if self.room[cell(p + (q - p) * t)]
            else math.inf
            for t in np.linspace(0, 1, max(2, int(math.dist(p, q) / unit)))
        )
        steps = [0.0]
        for p, q in pairwise(points):
            steps.append(steps[-1] + math.dist(p, q) / unit * cost(cell(q)))
        out, k = [a], 0
        while k < len(points) - 1:
            far = next(
                j
                for j in range(len(points) - 1, k, -1)
                if j == k + 1
                or spent(points[k], points[j]) <= 1.04 * (steps[j] - steps[k]) + 1.0
            )
            out.append(points[far])
            k = far
        return out


def _house(rows, boats, look):
    """The ferry house over the slips' bridges: its middle, heading and size."""
    if look is None:
        return None
    out = _way(rows[0][1])
    side = np.array([out[1], -out[0]])
    deep = {"shed": 8.0, "timber": 13.0, "terminal": 20.0}[look]
    edges = [
        float(r[0] @ side) + s * (b[1] / 2 + RACK_ROOM_M + 1.0)
        for r, b in zip(rows, boats)
        for s in (-1, 1)
    ]
    # Its front stands at the shore, or as near the bows as the bridges leave room.
    front = min(float(r[0] @ out) - max(min(r[2], 20.0), 9.0) for r in rows)
    middle = side * (min(edges) + max(edges)) / 2 + out * (front - deep / 2)
    return {
        "at": _latlon(middle, 7),
        "heading_deg": round(rows[0][1] % 360.0, 1),
        "size_m": [round(max(edges) - min(edges), 1), deep],
        "look": look,
    }


def _bound(foot, feet):
    """The way (radians) to the side of its foot's that a line calling at `feet` is bound from `foot`."""
    k = feet.index(foot)
    to = FEET[feet[k + 1] if k + 1 < len(feet) else feet[k - 1]]
    _, lat, lon, heading = FEET[foot]
    off, out = _xy(*to[1:3]) - _xy(lat, lon), _way(heading)
    return math.atan2(off @ [out[1], -out[0]], off @ out)


def _date_rows(folder, mapped, times, date):
    years, boats, look, lines = DATES[date]
    print(date)
    harbour = Harbour(folder, date, mapped)
    users = {}
    for k, (network, _, *feet) in enumerate(lines):
        for foot in feet:
            users.setdefault(foot, []).append((k, network))
    landings, slips = [], {}
    for foot, lines_here in users.items():
        lines_here.sort(key=lambda user: _bound(foot, lines[user[0]][2:]))
        sizes = [boats[n] for _, n in lines_here]
        rows = harbour.slips(foot, sizes)
        berths = []
        for (k, _), size, (bow, heading, gap) in zip(lines_here, sizes, rows):
            slips[foot, k] = (bow, _way(heading), size[0])
            berths.append(
                {
                    "id": f"slip-{len(berths) + 1}",
                    "bow": _latlon(bow, 7),
                    "heading_deg": round((heading + 180.0) % 360.0, 1),
                    "slip": {
                        "clear_m": round(size[1] + 2 * RACK_ROOM_M, 1),
                        "racks_m": round(size[0] * 0.62, 1),
                        "bridge_m": round(max(min(gap, 60.0), 9.0) + 3.0, 1),
                    },
                }
            )
            slips[foot, k] += (berths[-1]["id"],)
        landings.append(
            {
                "id": f"{foot}-{date}",
                "name": FEET[foot][0],
                "barges": [],
                "gangways": [],
                "piles": [],
                "berths": berths,
                "house": _house(rows, sizes, look),
            }
        )
    routes = []
    for k, (network, per_hour, *feet) in enumerate(lines):
        key = f"{feet[0]}-{feet[-1]}-{date}"
        out_legs = []
        for a, b in pairwise(feet):
            ends = [
                slips[f, k][0] + slips[f, k][1] * slips[f, k][2] * RUN_LENGTHS
                for f in (a, b)
            ]
            if (
                math.dist(*ends) < slips[a, k][2]
                or (ends[1] - ends[0]) @ (slips[b, k][0] - slips[a, k][0]) < 0
            ):
                middle = (slips[a, k][0] + slips[b, k][0]) / 2
                out_legs.append([middle])
                continue
            out_legs.append(harbour.course(*ends))
        calls = []
        legs = out_legs + [leg[::-1] for leg in out_legs[::-1]]
        order = [*feet, *feet[-2:0:-1]]
        for foot, leg in zip(order, legs):
            calls.append(
                {
                    "landing": f"{foot}-{date}",
                    "berth": slips[foot, k][3],
                    "then": [_latlon(p) for p in leg],
                }
            )
        start, layover = times.get(key, (0, 0))
        routes.append(
            {
                "id": key,
                "network": network,
                "name": f"{FEET[feet[0]][0]} to {FEET[feet[-1]][0]}",
                "era": [
                    f"{years[0]} CE",
                    "present" if years[1] is None else f"{years[1]} CE",
                ],
                "double_ended": True,
                "per_hour": per_hour,
                "start_s": start,
                "layover_s": layover,
                "calls": calls,
            }
        )
    return landings, routes


@traced
def bake(folder, times):
    mapped = outlines()
    table = {"sources": SOURCES, "landings": [], "routes": []}
    with ProcessPoolExecutor() as pool:
        rows = pool.map(partial(_date_rows, folder, mapped, times), DATES)
    for landings, routes in rows:
        table["landings"] += landings
        table["routes"] += routes
    return table


@traced
def main():
    from bake_ferries import written

    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("water", type=Path)
    folder = parser.parse_args().water
    configure(folder)
    times = {}
    if OUT.exists():
        routes = json.loads(OUT.read_text())["routes"]
        times = {r["id"]: (r["start_s"], r["layover_s"]) for r in routes}
    OUT.write_text(written(bake(folder, times)))
    print(f"wrote {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
