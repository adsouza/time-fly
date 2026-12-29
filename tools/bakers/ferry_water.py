# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "zstandard==0.25.0"]
# ///
"""The water that the game draws in a harbour, as a grid, and the ways that ferries find through it
(`bake_double_enders.py`, `bake_world_ferries.py`). Points are metres east and north of the grid's
south-west corner."""

import heapq
import json
import math
import struct
import sys
from itertools import pairwise
from pathlib import Path

import numpy as np
import zstandard

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "bake"))
from timefly_bake.log import traced

# Water this deep (m) floats a boat's outline in its slip and on its way.
AFLOAT_M = 0.5
# A course's cells, each this many of the grid's, and the room from the shore in them beyond which
# more makes no odds.
COURSE_CELL = 3
ROOM_CELLS = 9
# This much is ample to cut a corner with.
AMPLE_CELLS = 3
# What a cell to be shunned costs, in cells of open water.
SHUN_COST = 12.0
# Mapped outlines that are no deck or building: joined marinas, breakwaters.
OUTLINES = {19, 20, 21}


@traced
def frames(path):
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


def _filled(clear, ring, cell_m):
    """Marks the cells of `clear` in and right beside `ring` False."""
    low = np.floor((ring.min(0) - cell_m) / cell_m).astype(int)
    high = np.ceil((ring.max(0) + cell_m) / cell_m).astype(int)
    low, high = (
        np.maximum(low, 0),
        np.minimum(high, [clear.shape[1] - 1, clear.shape[0] - 1]),
    )
    if (high < low).any():
        return
    xs = (np.arange(low[0], high[0] + 1)) * cell_m
    ys = (np.arange(low[1], high[1] + 1)) * cell_m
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
        inside | (near < cell_m * 0.8)
    )


class Water:
    """A harbour's drawn water of a date, and what stands in it."""

    def __init__(self, depth_dm, cell_m, rings):
        """`depth_dm` is row by row north, and `rings` the outlines of the piers and buildings that
        stand in it."""
        depth = depth_dm / 10.0
        self.cell_m = cell_m
        self.last = np.array([depth.shape[1] - 1, depth.shape[0] - 1])
        self.wet = depth > 0.0
        self.clear = depth > AFLOAT_M
        self.afloat = self.clear.copy()
        for ring in rings:
            at = np.clip((ring / cell_m).astype(int), 0, self.last)
            if self.wet[at[:, 1], at[:, 0]].any():
                self.fill(ring)
        self.free = np.ones(self.clear.shape, bool)
        self.survey()

    def fill(self, ring):
        """Marks the water in and right beside the outline `ring` as taken."""
        _filled(self.clear, ring, self.cell_m)

    def keep_free(self, ring):
        """Marks the water in `ring` as no place for another landing, but boats may cross it."""
        _filled(self.free, ring, self.cell_m)

    def survey(self):
        """Works out the courses' cells again after a change to what is clear."""
        rows, cols = self.clear.shape
        n = COURSE_CELL
        coarse = self.clear[: rows // n * n, : cols // n * n]
        open_ = coarse.reshape(rows // n, n, cols // n, n).all((1, 3))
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
        """The coarse cells that a boat can sail to: the largest water that hangs together."""
        left, best = self.room > 0, []
        for start in np.argwhere(left):
            if not left[tuple(start)]:
                continue
            left[tuple(start)] = False
            found = [tuple(start)]
            for y, x in found:
                for n in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
                    inside = 0 <= n[0] < left.shape[0] and 0 <= n[1] < left.shape[1]
                    if inside and left[n]:
                        left[n] = False
                        found.append(n)
            best = max(best, found, key=len)
        reached = np.zeros(self.room.shape, bool)
        reached[tuple(np.transpose(best))] = True
        return reached

    def cell(self, p):
        """The course's cell that `p` is in."""
        each = self.cell_m * COURSE_CELL
        return int(p[1] / each), int(p[0] / each)

    def at(self, grid, points):
        """What `grid` holds at each of `points`."""
        at = np.round(points / self.cell_m).astype(int)
        at = np.clip(at, 0, self.last)
        return grid[at[..., 1], at[..., 0]]

    def course(self, a, b, keep=1, near=0, shun=()):
        """The way from `a` to `b` that keeps off the shore, as few points as will do;
        `None` where none has a room of `keep` cells all along, but for the `near` cells round
        its ends. It keeps clear of the points of `shun` where it can."""
        unit = self.cell_m * COURSE_CELL
        cell = self.cell
        start, goal = cell(a), cell(b)
        costs = 1.0 + 0.35 * (ROOM_CELLS - self.room) ** 1.5 / 3.0
        for y, x in {cell(p) for p in shun}:
            costs[max(y - 1, 0) : y + 2, max(x - 1, 0) : x + 2] += SHUN_COST
        room = self.room.copy()
        for y, x in (start, goal) if near else ():
            ends = (
                slice(max(y - near, 0), y + near + 1),
                slice(max(x - near, 0), x + near + 1),
            )
            room[ends] = np.maximum(room[ends], keep)
        rooms, prices = room.tolist(), costs.tolist()
        cost = lambda c: prices[c[0]][c[1]]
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
                    if rooms[n[0]][n[1]] < keep:
                        continue
                    far = best[c] + math.hypot(dx, dy) * cost(n)
                    if far < best.get(n, math.inf):
                        best[n], came[n] = far, c
                        ahead = math.hypot(n[0] - goal[0], n[1] - goal[1])
                        heapq.heappush(queue, (far + ahead, n))
        if goal not in best:
            return None
        cells = [goal]
        while cells[-1] != start:
            cells.append(came[cells[-1]])
        cells = cells[::-1]
        points = [
            a,
            *(np.array([(c[1] + 0.5), (c[0] + 0.5)]) * unit for c in cells[1:-1]),
            b,
        ]

        def spent(p, q, least):
            t = np.linspace(0, 1, max(2, int(math.dist(p, q) / unit)))[:, None]
            at = ((p + (q - p) * t) / unit).astype(int)
            if room[at[:, 1], at[:, 0]].min() < least:
                return math.inf
            return costs[at[:, 1], at[:, 0]].sum()

        steps = [0.0]
        for p, q in pairwise(points):
            steps.append(steps[-1] + math.dist(p, q) / unit * cost(cell(q)))
        # A short cut comes no nearer the shore than the way it leaves, but where that has room.
        rooms_by = np.array([min(room[cell(p)], AMPLE_CELLS) for p in points])
        out, k = [a], 0
        while k < len(points) - 1:
            least = np.minimum.accumulate(rooms_by[k:])
            far = next(
                j
                for j in range(len(points) - 1, k, -1)
                if j == k + 1
                or spent(points[k], points[j], least[j - k])
                <= 1.04 * (steps[j] - steps[k]) + 1.0
            )
            out.append(points[far])
            k = far
        return out
