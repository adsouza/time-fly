# /// script
# requires-python = ">=3.12"
# dependencies = ["osmium==4.4.0","numpy","pyarrow","fsspec","aiohttp","requests","shapely==2.2.0","zstandard==0.25.0"]
# ///
"""The docks of the world's marinas outside the surveyed cities (`modern-piers/N.ohb`).

Tony, 2026-12-27: "Other harbours should also have boats." `bake_metro_piers.py` surveys the
piers of the cities; this adds every other mapped marina's, frame after frame behind the cities',
one for each tenth of a degree. The shapes are the Overture base theme's infrastructure, class
`pier`, and its land use, class `marina`; a pier belongs to a marina it comes within about 15 m
of. Centrelines are widened to 4 m as the cities' are.

A frame holds its docks (form 15) and its marinas' outlines (form 19), which say where boats lie.
No shore or buildings are added.

The game's shore is Natural Earth's, up to a kilometre from the real one, so many a harbour basin
lies on what the game draws as dry land. Such a marina moves as a whole to the nearest open water,
at most `REACH_M` away (`afloat`). Where a finer shore is baked (`FINE_SHORES`)
it stays where it is, as does one far from the sea, on a lake or a river.

    uv run --script tools/bakers/bake_marina_docks.py /tmp/marina-cache

Run it after `bake_metro_piers.py`, whose frames it keeps as they are. The cache is the one
`bake_marinas.py` fills.
"""

import argparse
import json
import math
import struct
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
import shapely as sh
from bake_marinas import MODERN, PROJECT, RELEASE, areas_of, fetch, widen
from bake_ohm_buildings import _record, _write_bundle, _write_pack
from bake_ohm_industry import _geometry
from shapely.affinity import translate
from shapely.geometry import mapping

from timefly_bake.log import configure, traced

HYDROLOGY = PROJECT / "data/hydrology"
# The tables of finer shores than the coast mask's, each with its boxes; `city_shores` when baked.
FINE_SHORES = ("harbours", "islands", "city_shores")
PACKS = PROJECT / "crates/timefly/assets/modern-piers"
FRAMES_PER_PACK = 32
YEAR = int(RELEASE[:4])
DOCK, MARINA = 15, 19
# A frame's docks lie in one square of this size (degrees).
CELL_DEG = 0.1
# How far (degrees, about 15 m) from a marina's outline its piers may lie.
NEAR_DEG = 1.5e-4
# How far a marina on the drawn land moves at most, in steps of how much, and how far from the
# shore all its docks then lie (m): the game's ground is drawn in squares about 300 m wide.
REACH_M, STEP_M, CLEAR_M = 1_500.0, 100.0, 100.0
BEARINGS = np.arange(16) * math.tau / 16
M_PER_DEG = 111_195.0


class Coast:
    """The game's present-day shore, `coast_mask.bin`: rows of land runs a minute apart."""

    ROWS, UNITS_PER_DEG, LIMIT = 10_800, 180.0, 12.0

    def __init__(self, data):
        self.first = np.frombuffer(data, "<u4", self.ROWS + 1, 8).astype(int)
        self.edges = np.frombuffer(data, "<u2", offset=8 + 4 * (self.ROWS + 1))

    def _row_units(self, rows, x):
        """How far east or west the nearest shore is, less than 0 in the sea."""
        out = np.full(len(x), -self.LIMIT)
        for row in np.unique(rows):
            here = rows == row
            ends = self.edges[2 * self.first[row] : 2 * self.first[row + 1]]
            ends = np.r_[-np.inf, ends, np.inf]
            i = np.searchsorted(ends, x[here], "right")
            near = np.minimum(x[here] - ends[i - 1], ends[i] - x[here])
            out[here] = np.minimum(near, self.LIMIT) * np.where(i % 2 == 0, 1, -1)
        return out

    def land_m(self, lon, lat):
        """About how far (m) each place is from the shore, less than 0 in the sea: the game's
        `coastmask::land_metres` without its finer shores."""
        y = np.clip((90 - lat) * 60 - 0.5, 0, self.ROWS - 1)
        row, x = np.floor(y).astype(int), (lon + 180) * self.UNITS_PER_DEG
        a = self._row_units(row, x)
        b = self._row_units(np.minimum(row + 1, self.ROWS - 1), x)
        units = a + (b - a) * (y - row)
        return units * M_PER_DEG / self.UNITS_PER_DEG * np.cos(np.radians(lat))


def _moves(lat):
    """Every move (degrees) a marina may make, the nearest first."""
    far = np.arange(STEP_M, REACH_M + STEP_M / 2, STEP_M)[:, None]
    east = far * np.sin(BEARINGS) / math.cos(math.radians(lat))
    return np.c_[east.ravel(), (far * np.cos(BEARINGS)).ravel()] / M_PER_DEG


@traced
def afloat(coast, docks, taken):
    """How far (degrees) to move a marina's `docks` so that they lie in drawn water, clear of the
    places in `taken`; `None` where they stay as they are."""
    at = sh.get_coordinates(docks)
    if (coast.land_m(*at.T) < 0).mean() > 0.5:
        return None
    moves = _moves(at[:, 1].mean())
    moved = (at + moves[:, None]).reshape(-1, 2)
    wet = (coast.land_m(*moved.T) < -CLEAR_M).reshape(len(moves), -1).all(1)
    hull = sh.convex_hull(sh.union_all(docks))
    for move in moves[wet]:
        there = translate(hull, *move)
        if not any(there.intersects(other) for other in taken):
            return move
    return None


def _groups(of_pier):
    """The marinas that share piers, each with its piers, in order."""
    parent = {}

    def root(m):
        while parent.setdefault(m, m) != m:
            m = parent[m]
        return m

    for marinas in of_pier.values():
        for m in marinas[1:]:
            parent[root(m)] = root(marinas[0])
    groups = {}
    for pier in sorted(of_pier):
        groups.setdefault(root(of_pier[pier][0]), []).append(pier)
    return groups.values()


@traced
def launch(coast, fine, piers, marinas, of_pier):
    """Moves the marinas that the game's shore leaves on dry land (`afloat`), all but those in the
    `fine` boxes; says how many."""
    groups, hulls = list(_groups(of_pier)), {}
    for number, group in enumerate(groups):
        hull = sh.convex_hull(sh.union_all(piers[group]))
        hulls[number] = hull.buffer(NEAR_DEG)
    placed = sh.STRtree(list(hulls.values()))
    boxes = sh.union_all([sh.box(*b) for b in fine])
    sh.prepare(boxes)
    moved = 0
    for number, group in enumerate(groups):
        if boxes.intersects(hulls[number]):
            continue
        reach = hulls[number].buffer(4 * REACH_M / M_PER_DEG)
        others = [hulls[i] for i in placed.query(reach) if i != number]
        move = afloat(coast, piers[group], others)
        if move is None:
            continue
        for shapes, mine in (
            (piers, group),
            (marinas, sorted({m for p in group for m in of_pier[p]})),
        ):
            shapes[mine] = sh.transform(shapes[mine], lambda at, by=move: at + by)
        hulls[number] = translate(hulls[number], *move)
        moved += 1
    return moved


def _polygon(pier):
    """A mapped pier's outline: its own, or its centreline's at the usual width."""
    if sh.get_dimensions(pier) == 2:
        return sh.make_valid(pier)
    return sh.union_all([_geometry(line, "pier", {}) for line in sh.get_parts(pier)])


@traced
def records(piers, outlines):
    """A frame's rows: merged docks, west to east, and then the marinas round them."""
    docks = sh.union_all([_polygon(p) for p in piers], grid_size=1e-7)
    shapes = [
        (form, part)
        for form, shape in [(DOCK, docks), *((MARINA, o) for o in outlines)]
        for part in sorted(sh.get_parts(shape), key=lambda p: p.bounds)
        if part.geom_type == "Polygon"
    ]
    rows = []
    for form, part in shapes:
        if record := _record(mapping(part)):
            rows.append([len(rows), YEAR, YEAR + 1, *record, 0, 0, form, 0, 0, 0, 0])
    return rows if any(r[9] == DOCK for r in rows) else []


@traced
def cells(piers):
    """The piers' places in the list by the square their middles lie in, in a winding order that
    keeps each pack's squares together."""
    middles = sh.centroid(piers)
    at = np.floor(np.c_[sh.get_x(middles), sh.get_y(middles)] / CELL_DEG).astype(int)
    groups = {}
    for i, cell in enumerate(map(tuple, at.tolist())):
        groups.setdefault(cell, []).append(i)
    return [groups[cell] for cell in sorted(groups, key=_winding)]


def _winding(cell):
    """A square's place along a Hilbert curve over the world."""
    x, y, place = cell[0] + 2048, cell[1] + 2048, 0
    for bit in reversed(range(12)):
        s = 1 << bit
        rx, ry = int(x & s > 0), int(y & s > 0)
        place += s * s * ((3 * rx) ^ ry)
        if ry == 0:
            if rx == 1:
                x, y = 4095 - x, 4095 - y
            x, y = y, x
    return place


def _frame(job):
    piers, outlines = (sh.from_wkb(shapes) for shapes in job)
    rows, index = records(piers, outlines), []
    return (_write_pack(rows, None, index), index[0]) if rows else None


@traced
def surveyed_frames(count):
    """The first `count` frames of the packs, as they are."""
    frames = []
    for pack in range(math.ceil(count / FRAMES_PER_PACK)):
        data = (PACKS / f"{pack}.ohb").read_bytes()
        held = struct.unpack_from("<I", data)[0]
        at = 4 + 4 * held
        for size in struct.unpack_from(f"<{held}I", data, 4):
            frames.append(data[at : at + size])
            at += size
    return frames[:count]


@traced
def bake(piers, marinas):
    audit = json.loads((MODERN / "audit.json").read_text())
    count = len(audit["sites"])
    index = json.loads((MODERN / "index.json").read_text())[:count]
    surveyed = sh.STRtree([sh.box(*(v * 1e-7 for v in b[:4])) for b in index])
    free = np.ones(len(piers), bool)
    free[np.unique(surveyed.query(piers, "intersects")[0])] = False
    piers = piers[free & (sh.get_dimensions(piers) > 0)]
    marinas = np.array([p for m in marinas for p in areas_of(m)])
    tree = sh.STRtree(sh.buffer(marinas, NEAR_DEG))
    of_pier = {}
    for pier, marina in tree.query(piers, "intersects").T.tolist():
        of_pier.setdefault(pier, []).append(marina)
    fine = [
        box["bbox"]
        for name in FINE_SHORES
        if (path := HYDROLOGY / f"{name}.json").exists()
        for box in json.loads(path.read_text())["boxes"]
    ]
    coast = Coast((HYDROLOGY / "coast_mask.bin").read_bytes())
    print(f"{launch(coast, fine, piers, marinas, of_pier)} marinas moved to water")
    kept = sorted(of_pier)
    jobs = []
    for cell in cells(piers[kept]):
        mine = [kept[i] for i in cell]
        near = sorted({m for p in mine for m in of_pier[p]})
        outlines = [widen(marinas[m]) for m in near]
        jobs.append((sh.to_wkb(piers[mine]), sh.to_wkb(outlines)))
    frames = surveyed_frames(count)
    with ProcessPoolExecutor() as pool:
        for made in pool.map(_frame, jobs, chunksize=8):
            if made:
                frames.append(made[0])
                index.append(made[1])
    for first in range(0, len(frames), FRAMES_PER_PACK):
        number = first // FRAMES_PER_PACK
        _write_bundle(PACKS, number, frames[first : first + FRAMES_PER_PACK])
    for stale in PACKS.glob("*.ohb"):
        if int(stale.stem) * FRAMES_PER_PACK >= len(frames):
            stale.unlink()
    lines = ",\n".join(json.dumps(b, separators=(",", ":")) for b in index)
    (MODERN / "index.json").write_text(f"[\n{lines}\n]\n")
    print(
        f"{len(kept)} piers of {len({m for ms in of_pier.values() for m in ms})} marinas"
    )
    print(f"{len(frames)} frames, {sum(map(len, frames[count:])) / 1e6:.2f} MB new")


@traced
def main():
    import pyarrow.parquet as pq

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cache", type=Path)
    parser.add_argument("--release", default=RELEASE)
    args = parser.parse_args()
    configure(args.cache)

    def shapes(kind, wanted):
        folder = args.cache if wanted == "marina" else args.cache / wanted
        fetch(folder, args.release, kind, wanted)
        parts = [p for p in sorted(folder.glob("*.parquet")) if p.stat().st_size]
        tables = (pq.read_table(p, columns=["geometry"]) for p in parts)
        return sh.from_wkb([g for t in tables for g in t["geometry"].to_pylist()])

    bake(shapes("infrastructure", "pier"), shapes("land_use", "marina"))


if __name__ == "__main__":
    main()
