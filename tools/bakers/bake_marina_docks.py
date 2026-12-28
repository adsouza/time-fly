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

A marina's docks are mapped without the quays and gangways that join them, so walkways link them
end to end (`links`), and the game runs one more from each linked group to the shore it draws.
A frame holds the linked docks (form 15), the corners of each linked group (form 20) and the
marinas' outlines (form 19), which say where boats lie. No shore or buildings are added.

The game's shore is Natural Earth's, up to a kilometre from the real one, so a harbour basin can
lie on what the game draws as dry land, or far out from it. Such a marina moves as a whole to the
nearest water by the shore, at most `REACH_M` away (`berth`). Where a finer shore is baked
(`FINE_SHORES`) it stays where it is, as does one far from the sea, on a lake or a river.

    uv run --script tools/bakers/bake_marina_docks.py /tmp/marina-cache

A few countries' marinas are drawn before the Present too, from an estimated year
(`FIRST_YEARS`). The cities' frames are the Present's alone, so their marinas' docks come again in
frames of their own for the years before it.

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
from shapely.geometry import mapping, shape

from timefly_bake.log import configure, traced

COUNTRIES = (
    "https://raw.githubusercontent.com/nvkelso/natural-earth-vector/v5.1.2/geojson/"
    "ne_50m_admin_0_countries.geojson"
)
HYDROLOGY = PROJECT / "data/hydrology"
# The tables of finer shores than the coast mask's, each with its boxes; `city_shores` when baked.
FINE_SHORES = ("harbours", "islands", "city_shores")
PACKS = PROJECT / "crates/timefly/assets/modern-piers"
FRAMES_PER_PACK = 32
YEAR = int(RELEASE[:4])
# The countries (ISO 3166-1 alpha-3) whose marinas are drawn from each year; the rest appear at the
# Present alone. Few marinas have a known date: 185 in OpenStreetMap (`start_date`) and Wikidata
# (inception or opening) on 2026-12-28. Listed are the countries where at least half of three
# dated marinas or more stood by then (Uruguay's four are of older harbours), and, on judgement,
# some with fewer: Canada in 1974; Norway, Belgium, Italy, Ireland and Australia in 1991. New
# Zealand's five dated ones are all later, but Auckland's Westhaven is far older.
FIRST_YEARS = {
    1974: {"USA", "CAN", "FRA", "DEU", "FIN", "SWE", "DNK", "URY"},
    1991: {
        *("ESP", "NLD", "GBR", "HRV", "TUR"),
        *("NOR", "BEL", "ITA", "IRL", "AUS", "NZL"),
    },
}
DOCK, MARINA, GROUP = 15, 19, 20
# A frame's docks lie in one square of this size (degrees).
CELL_DEG = 0.1
# How far (degrees, about 15 m) from a marina's outline its piers may lie.
NEAR_DEG = 1.5e-4
# How far a seaside marina moves at most and in steps of how much; how far from the shore all its
# docks then lie at least, and the nearest of them at most (m).
REACH_M, STEP_M, CLEAR_M, NEAR_M = 1_500.0, 50.0, 60.0, 160.0
# Docks within this distance (m) are linked, by walkways this wide (m). Those of a harbour that
# lies by the coarse shore reach farther, as its far side has no land of its own there.
LINK_M, SEA_LINK_M, WALKWAY_M = 150.0, 600.0, 3.0
# The game's gangway reaches a shore this far off (m; `GANGWAY_REACH_M` in quays.rs). A harbour
# farther out in the coarse sea, such as one on an island the coast mask lacks, is left out.
GANGWAY_M = 400.0
# A linked group's corners, at most.
CORNERS = 12
BEARINGS = np.arange(16) * math.tau / 16
M_PER_DEG = 111_195.0
SLOPE_M = 30.0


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

    def slope(self, lon, lat):
        """How `land_m` rises to the east and to the north at each place (m per m)."""
        north = SLOPE_M / M_PER_DEG
        east = north / np.cos(np.radians(lat))
        here = self.land_m(lon, lat)
        rise = [self.land_m(lon + east, lat), self.land_m(lon, lat + north)]
        return (np.array(rise) - here).T / SLOPE_M

    def shore_m(self, lon, lat):
        """The distance (m) to the shore, less than 0 in the sea. `land_m` counts east and west
        alone, so it runs ahead of the distance off a coast that lies to the north or south."""
        steep = np.hypot(*self.slope(lon, lat).T)
        with np.errstate(divide="ignore"):
            return self.land_m(lon, lat) / np.where(steep < 1e-3, 0, steep)


def _moves(lat):
    """Every move (degrees) a marina may make, the nearest first."""
    far = np.arange(STEP_M, REACH_M + STEP_M / 2, STEP_M)[:, None]
    east = far * np.sin(BEARINGS) / math.cos(math.radians(lat))
    return np.c_[east.ravel(), (far * np.cos(BEARINGS)).ravel()] / M_PER_DEG


@traced
def berth(coast, docks, taken):
    """How far (degrees) to move a marina's `docks` so that they lie in drawn water by the shore,
    clear of the places in `taken`; `None` where they stay as they are."""
    hull = sh.convex_hull(sh.union_all(docks))
    at = sh.get_coordinates(sh.segmentize(hull, STEP_M / M_PER_DEG))
    moves = np.r_[[[0.0, 0.0]], _moves(at[:, 1].mean())]
    moved = (at + moves[:, None]).reshape(-1, 2)
    shore = coast.shore_m(*moved.T).reshape(len(moves), -1).max(1)
    by_shore = (shore < -CLEAR_M) & (shore > -NEAR_M)
    if by_shore[0]:
        return None
    for move in moves[by_shore]:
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
def launch(coast, finer, piers, marinas, groups, of_pier):
    """Moves the seaside marinas to the game's shore (`berth`), all but those in the `finer` boxes;
    says how many."""
    hulls = {}
    for number, group in enumerate(groups):
        hull = sh.convex_hull(sh.union_all(piers[group]))
        hulls[number] = hull.buffer(NEAR_DEG)
    placed = sh.STRtree(list(hulls.values()))
    moved = 0
    for number, group in enumerate(groups):
        if finer.intersects(hulls[number]):
            continue
        reach = hulls[number].buffer(4 * REACH_M / M_PER_DEG)
        others = [hulls[i] for i in placed.query(reach) if i != number]
        move = berth(coast, piers[group], others)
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


def _ends(dock, k):
    """The corners a walkway may leave a dock from, in metres."""
    return sh.get_coordinates(sh.convex_hull(dock))[:-1] * k


@traced
def links(docks, landward, reach_m=LINK_M):
    """The walkways that join separate `docks`, each to its nearest neighbour within `reach_m` by
    way of their ends, the `landward` ones where it makes little difference; and the docks of each
    joined group."""
    k = np.array([math.cos(math.radians(docks[0].centroid.y)), 1]) * M_PER_DEG
    ends = [_ends(d, k) for d in docks]
    of = np.repeat(np.arange(len(docks)), [len(e) for e in ends])
    ends = np.concatenate(ends)
    inland = ends @ landward
    apart = np.linalg.norm(ends[:, None] - ends, axis=2)
    cost = apart - 0.2 * (inland[:, None] + inland - 2 * inland.max())
    cost[apart > reach_m] = np.inf
    walkways, groups, left = [], [], set(range(len(docks)))
    while left:
        group = [min(left)]
        left.remove(group[0])
        while left:
            near = np.where(
                np.isin(of, group)[:, None] & np.isin(of, list(left)), cost, np.inf
            )
            a, b = np.unravel_index(near.argmin(), near.shape)
            if near[a, b] == np.inf:
                break
            group.append(int(of[b]))
            left.remove(group[-1])
            line = sh.LineString([ends[a], ends[b]])
            if line.length > 0.5:
                walkway = line.buffer(WALKWAY_M / 2, cap_style="square")
                walkways.append(sh.transform(walkway, lambda at: at / k))
        groups.append(group)
    return walkways, groups


def _corners(docks):
    """The outermost corners of joined docks, each on a dock."""
    ring = sh.get_coordinates(sh.convex_hull(sh.union_all(docks)))[:-1]
    if len(ring) > CORNERS:
        ring = ring[np.arange(CORNERS) * len(ring) // CORNERS]
    return sh.Polygon(ring)


@traced
def records(harbours):
    """A frame's rows, for each harbour its linked docks, each group's corners and the outlines of
    its marinas. A harbour is its piers, its outlines, the way to the land, the reach of its
    walkways (`links`), and its first year and the one after its last."""
    rows = []
    for piers, outlines, landward, reach_m, years in harbours:
        merged = sh.union_all([_polygon(p) for p in piers], grid_size=1e-7)
        parts = [p for p in sh.get_parts(merged) if p.geom_type == "Polygon"]
        docks = sorted(parts, key=lambda p: p.bounds)
        if not docks:
            continue
        walkways, groups = links(docks, landward, reach_m)
        joined = sh.get_parts(sh.union_all([*docks, *walkways], grid_size=1e-7))
        shapes = [(DOCK, d) for d in sorted(joined, key=lambda p: p.bounds)]
        shapes += [(GROUP, _corners([docks[i] for i in g])) for g in groups]
        shapes += [(MARINA, o) for o in outlines]
        for form, place in shapes:
            if record := _record(mapping(place)):
                rows.append([len(rows), *years, *record, 0, 0, form, 0, 0, 0, 0])
    return rows


@traced
def cells(harbours):
    """The harbours' places in the list by the square their middles lie in, in a winding order that
    keeps each pack's squares together."""
    middles = sh.centroid(harbours)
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


def _landward(coast, piers, areas):
    """The direction (east, north) of the land from a harbour's docks: up the game's shore, or
    from a lake or river towards the middle of the marina's area, which holds its yard. And
    whether the docks lie in the drawn sea by the shore."""
    at = sh.centroid(sh.union_all(piers))
    lon, lat = np.array([at.x]), np.array([at.y])
    way = coast.slope(lon, lat)[0]
    seaside = np.hypot(*way) >= 1e-3 and coast.land_m(lon, lat)[0] < 0
    if np.hypot(*way) < 1e-3:
        yard = sh.centroid(sh.union_all(areas))
        way = np.array([(yard.x - at.x) * math.cos(math.radians(at.y)), yard.y - at.y])
    size = np.hypot(*way)
    return way / size if size > 0 else np.array([0.0, 1.0]), seaside


@traced
def first_years(countries, places):
    """The first year each of the `places` is drawn, by the country it lies in or by."""
    features = json.loads(countries.read_bytes())["features"]
    tree = sh.STRtree([shape(f["geometry"]) for f in features])
    of = [features[i]["properties"]["ADM0_A3"] for i in tree.nearest(places)]
    years = {code: year for year, codes in FIRST_YEARS.items() for code in codes}
    return [years.get(code, YEAR) for code in of]


def _offshore_m(coast, piers):
    """How far (m) the drawn shore is from the nearest of a harbour's docks."""
    lon, lat = sh.get_coordinates(sh.segmentize(piers, STEP_M / M_PER_DEG)).T
    return -coast.shore_m(lon, lat).max()


def _frame(job):
    harbours = [(sh.from_wkb(p), sh.from_wkb(o), *rest) for p, o, *rest in job]
    rows, index = records(harbours), []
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


class Harbours:
    """The piers that marinas share, as one harbour each (`_groups`)."""

    def __init__(self, piers, marinas):
        self.piers, self.marinas, self.of_pier = piers, marinas.copy(), {}
        tree = sh.STRtree(sh.buffer(marinas, NEAR_DEG))
        for pier, marina in tree.query(piers, "intersects").T.tolist():
            self.of_pier.setdefault(pier, []).append(marina)
        self.groups = list(_groups(self.of_pier))

    def areas(self, group):
        """The numbers of the marinas a harbour's piers belong to."""
        return sorted({m for p in group for m in self.of_pier[p]})

    def job(self, coast, group, reach_m, years):
        """A harbour for a worker process's `records`."""
        areas = self.marinas[self.areas(group)]
        piers = self.piers[group]
        landward = _landward(coast, piers, areas)[0]
        outlines = [widen(a) for a in areas]
        return sh.to_wkb(piers), sh.to_wkb(outlines), landward, reach_m, years


@traced
def beyond(coast, finer, harbours, countries):
    """The harbours outside the surveyed cities, by the shore the game draws, cell by cell."""
    moved = launch(
        coast,
        finer,
        harbours.piers,
        harbours.marinas,
        harbours.groups,
        harbours.of_pier,
    )
    print(f"{moved} of {len(harbours.groups)} harbours moved to the shore")
    whole = [sh.union_all(harbours.piers[g]) for g in harbours.groups]
    years = first_years(countries, sh.centroid(whole))
    jobs, drawn, adrift = [], set(), 0
    for cell in cells(whole):
        job = []
        for i in cell:
            group = harbours.groups[i]
            piers = harbours.piers[group]
            areas = harbours.marinas[harbours.areas(group)]
            middles = sh.multipoints(sh.centroid(areas))
            coarse = _landward(coast, piers, areas)[1] and not finer.intersects(middles)
            if coarse and _offshore_m(coast, piers) > GANGWAY_M:
                adrift += len(group)
                continue
            drawn.update(group)
            reach_m = SEA_LINK_M if coarse else LINK_M
            job.append(harbours.job(coast, group, reach_m, (years[i], YEAR + 1)))
        jobs.append(job)
    print(f"{adrift} piers too far from the drawn shore are left out")
    print(f"{len(drawn)} piers of {len(harbours.areas(drawn))} marinas")
    return jobs


@traced
def earlier(coast, harbours, countries):
    """The surveyed cities' marinas before the Present, cell by cell: the cities' own frames show
    the Present alone."""
    whole = [sh.union_all(harbours.piers[g]) for g in harbours.groups]
    years = first_years(countries, sh.centroid(whole))
    jobs = [
        [
            harbours.job(coast, harbours.groups[i], LINK_M, (years[i], YEAR))
            for i in cell
            if years[i] < YEAR
        ]
        for cell in cells(whole)
    ]
    print(f"{sum(map(len, jobs))} harbours of the surveyed cities stand earlier")
    return jobs


@traced
def bake(piers, marinas, countries):
    audit = json.loads((MODERN / "audit.json").read_text())
    count = len(audit["sites"])
    index = json.loads((MODERN / "index.json").read_text())[:count]
    surveyed = sh.STRtree([sh.box(*(v * 1e-7 for v in b[:4])) for b in index])
    free = np.ones(len(piers), bool)
    free[np.unique(surveyed.query(piers, "intersects")[0])] = False
    solid = sh.get_dimensions(piers) > 0
    marinas = np.array([p for m in marinas for p in areas_of(m)])
    boxes = [
        sh.box(*box["bbox"])
        for name in FINE_SHORES
        if (path := HYDROLOGY / f"{name}.json").exists()
        for box in json.loads(path.read_text())["boxes"]
    ]
    finer = sh.union_all(boxes)
    sh.prepare(finer)
    coast = Coast((HYDROLOGY / "coast_mask.bin").read_bytes())
    jobs = beyond(coast, finer, Harbours(piers[free & solid], marinas), countries)
    jobs += earlier(coast, Harbours(piers[~free & solid], marinas), countries)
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
    print(f"{len(frames)} frames, {sum(map(len, frames[count:])) / 1e6:.2f} MB new")


@traced
def main():
    import pyarrow.parquet as pq
    import requests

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

    countries = args.cache / "countries.geojson"
    if not countries.exists():
        countries.write_bytes(requests.get(COUNTRIES, timeout=60).content)
    bake(shapes("infrastructure", "pier"), shapes("land_use", "marina"), countries)


if __name__ == "__main__":
    main()
