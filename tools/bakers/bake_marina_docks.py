# /// script
# requires-python = ">=3.12"
# dependencies = [
#   "osmium==4.4.0", "numpy", "scipy", "pyarrow", "fsspec", "aiohttp",
#   "requests", "shapely==2.2.0", "contourpy==1.4.0", "zstandard==0.25.0",
# ]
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
lie on what the game draws as dry land, or far out from it. So a marina by the sea is drawn only
where a finer shore is baked (`FINE_SHORES`; `pick_marina_shores.py` picks boxes for the rest).
There its docks are joined to OpenStreetMap's quays too, and its breakwaters and moles are drawn
(form 21, `walls`): the land too narrow for the shore tables' grid, the quays that the drawn shore
cuts off beside the docks, and Overture's class `breakwater`. Without them the docks of Antibes and
Cascais lay in the open sea (Tony, 2026-12-27).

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
from itertools import pairwise
from pathlib import Path

import contourpy
import numpy as np
import shapely as sh
import zstandard
from bake_city_shores import STEP_M, features
from bake_marinas import M_PER_DEG, MODERN, NEAR_DEG, PROJECT, RELEASE, known, read, widen
from bake_ohm_buildings import _record, _write_bundle, _write_pack
from bake_ohm_industry import _geometry
from scipy.ndimage import map_coordinates
from shapely.geometry import mapping, shape

from timefly_bake.log import configure, traced

COUNTRIES = (
    "https://raw.githubusercontent.com/nvkelso/natural-earth-vector/v5.1.2/geojson/"
    "ne_50m_admin_0_countries.geojson"
)
HYDROLOGY = PROJECT / "data/hydrology"
# The tables of finer shores than the coast mask's, each with its boxes; `city_shores` when baked.
FINE_SHORES = ("harbours", "islands", "city_shores")
# Those by whose boxes the ground follows the shore closely (`hydrology::coastmask::fine_land_m`).
DRAWN_SHORES = ("harbours", "city_shores")
# Whose shore it is where boxes overlap, unless its box ends within so far (m).
OVER, EDGE_M = ("harbours", "islands", "city_shores"), 1_000.0
PACKS = PROJECT / "crates/timefly/assets/modern-piers"
FRAMES_PER_PACK = 32
CELLS_AT_ONCE = 256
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
DOCK, MARINA, GROUP, WALL = 15, 19, 20, 21
# A frame's docks lie in one square of this size (degrees).
CELL_DEG = 0.1
# A marina so far (m) or less from the coast mask's shore is by the sea.
REACH_M = 1_500.0
# Docks within this distance (m) are linked, by walkways this wide (m).
LINK_M, WALKWAY_M = 150.0, 3.0
# Docks this near (m) to a mapped quay are joined to it.
QUAY_M = 60.0
# Land narrower than this (m) is missing from the finer shores (`bake_city_shores.MIN_LAND_M`). It
# is drawn as a breakwater up to so far (m) from a harbour's docks, where it covers at least so
# much (m2) and is so many times as long as it is wide, and runs so far (m) into the wider land.
NARROW_M, WALLS_M, WALL_M2, SLENDER, ROOT_M = 60.0, 400.0, 300.0, 4.0, 12.0
# Mapped land that the game draws as sea is a quay within `QUAY_M` of a harbour's docks and
# breakwaters, the whole of it where it is less than `ISLE_M` across (Limassol's made islands),
# but for slivers thinner than this (m). It goes on to where the drawn shore stands so
# far (m) off, which is told at points so far apart (m).
SLIVER_M, ASHORE_M, GRID_M = 8.0, 8.0, 10.0
ISLE_M = 700.0
# The width (m) of a breakwater mapped as a line.
WALL_M = 6.0
# A linked group's corners, at most.
CORNERS = 12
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


def _polygon(pier):
    """A mapped pier's outline: its own, or its centreline's at the usual width."""
    if sh.get_dimensions(pier) == 2:
        return sh.make_valid(pier)
    return sh.union_all([_geometry(line, "pier", {}) for line in sh.get_parts(pier)])


def _ends(dock, k):
    """The corners a walkway may leave a dock from, in metres."""
    return sh.get_coordinates(sh.convex_hull(dock))[:-1] * k


class Drawn:
    """The shores the game draws in the finer boxes."""

    def __init__(self):
        self.boxes, self.level = [], []
        for level, name in enumerate(OVER):
            boxes = list(self._boxes(HYDROLOGY / f"{name}.bin"))
            self.boxes += boxes
            self.level += [level] * len(boxes)
        self.bounds = np.array(
            [(w, s, w + c * cell, s + r * cell) for w, s, cell, c, r, _ in self.boxes]
        )
        self.tree = sh.STRtree(sh.box(*self.bounds.T))

    @staticmethod
    def _boxes(path):
        data = path.read_bytes()
        at = 8
        for _ in range(struct.unpack_from("<I", data, 4)[0]):
            at += 1 + data[at]
            *box, size = struct.unpack_from("<dddIII", data, at)
            at += 36 + size
            yield *box, data[at - size : at]

    def grid(self, x, y):
        """The drawn shore about a place (degrees): the west and south edges of the box that the
        game takes there, its cell, and its heights over the sea (m). None where no box holds
        the place."""
        held = self.tree.query(sh.Point(x, y), "within")
        if not len(held):
            return None
        east = math.cos(math.radians(y))
        near = np.abs(self.bounds[held] - [x, y, x, y]) * [east, 1, east, 1]
        inside = near.min(1) * M_PER_DEG
        best = min(
            zip(held, inside, strict=True),
            key=lambda b: (b[1] < EDGE_M, self.level[b[0]] if b[1] >= EDGE_M else 0, -b[1]),
        )[0]
        west, south, cell, cols, rows, packed = self.boxes[best]
        land = np.frombuffer(zstandard.ZstdDecompressor().decompress(packed), np.int8)
        return west, south, cell, land.reshape(rows, cols) * STEP_M

    def sea(self, around):
        """What the bounds `around` hold of the drawn sea and the land by it; nothing where no
        box holds their middle."""
        w, s, e, n = around
        held = self.grid((w + e) / 2, (s + n) / 2)
        if held is None:
            return sh.Polygon()
        west, south, cell, land = held
        step = GRID_M / M_PER_DEG
        x = np.arange(w, e, step / math.cos(math.radians((s + n) / 2)))
        y = np.arange(s, n, step)
        at = np.meshgrid((y - south) / cell, (x - west) / cell, indexing="ij")
        land = map_coordinates(land, at, order=1, mode="nearest")
        fill = contourpy.contour_generator(x, y, land, fill_type="OuterOffset")
        shapes = [
            sh.Polygon(points[at[0] : at[1]], [points[a:b] for a, b in pairwise(at[1:])])
            for points, at in zip(*fill.filled(-np.inf, ASHORE_M), strict=True)
        ]
        return sh.union_all(sh.make_valid(shapes))


def _slender(part):
    """Whether a shape is long for its width."""
    length = part.length / 2
    return length > SLENDER * part.area / length


@traced
def walls(piers, land, water, breakwaters, sea):
    """The mapped land round a harbour's `piers` that the shore tables hold, and the breakwaters,
    moles and quays that they lack: `water` is mapped inside the land (Sydney Harbour), and `sea`
    is what the game draws as water."""
    k = np.array([math.cos(math.radians(sh.get_coordinates(piers)[0][1])), 1]) * M_PER_DEG
    piers, land, water, breakwaters = (
        sh.transform(np.array(shapes, dtype=object), lambda at: at * k)
        for shapes in (piers, land, water, breakwaters)
    )
    sea = sh.transform(sea, lambda at: at * k)
    basin = sh.convex_hull(sh.union_all(piers))
    near = basin.buffer(WALLS_M)
    around = near.buffer(4 * NARROW_M).bounds
    land, water = (
        sh.union_all(sh.make_valid(sh.clip_by_rect(sh.make_valid(shapes), *around)))
        for shapes in (land, water)
    )
    ground = land.difference(water)
    wide = ground.buffer(-NARROW_M / 2).buffer(NARROW_M / 2 + 1, join_style="mitre")
    mapped = [b if sh.get_dimensions(b) == 2 else b.buffer(WALL_M / 2) for b in breakwaters]
    mapped = sh.union_all(sh.make_valid(mapped)) if mapped else sh.Polygon()
    narrow = [
        part
        for part in sh.get_parts(ground.difference(wide))
        if part.area > WALL_M2 and (_slender(part) or part.intersects(mapped))
    ]
    rooted = sh.union_all(narrow).buffer(ROOT_M).intersection(ground)
    moles = [p for p in [*narrow, *sh.get_parts(mapped)] if p.intersects(near)]
    beside = sh.union_all([basin, *moles]).buffer(QUAY_M)
    cut = ground.intersection(sea).buffer(-SLIVER_M / 2)
    cut = sh.get_parts(cut.buffer(SLIVER_M / 2, join_style="mitre"))
    cut = cut[sh.intersects(cut, beside)]
    west, south, east, north = sh.bounds(cut).T
    small = np.hypot(east - west, north - south) < ISLE_M
    quays = sh.union_all([*cut[small], *sh.intersection(cut[~small], beside)])
    parts = sh.get_parts(sh.union_all([rooted, mapped.difference(wide), quays]).simplify(0.5))
    parts = parts[(sh.get_dimensions(parts) == 2) & (sh.area(parts) > WALL_M2)]
    kept = parts[sh.intersects(parts, near)]
    return sh.transform(wide, lambda at: at / k), [sh.transform(p, lambda at: at / k) for p in kept]


@traced
def ashore(docks, quays):
    """The walkways that join `docks` to the mapped `quays` near them, and the docks so joined."""
    k = np.array([math.cos(math.radians(docks[0].centroid.y)), 1]) * M_PER_DEG
    quays = sh.transform(sh.union_all(quays), lambda at: at * k)
    walkways, joined = [], []
    for i, dock in enumerate(docks):
        line = sh.shortest_line(sh.transform(dock, lambda at: at * k), quays)
        if line is None or line.length > QUAY_M:
            continue
        joined.append(i)
        if line.length > 0.5:
            walkway = line.buffer(WALKWAY_M / 2, cap_style="square")
            walkways.append(sh.transform(walkway, lambda at: at / k))
    return walkways, joined


@traced
def links(docks, landward, joined=()):
    """The walkways that join separate `docks`, each to its nearest neighbour within LINK_M by
    way of their ends, the `landward` ones where it makes little difference; and the docks of each
    joined group. The docks `joined` already are the first group's."""
    k = np.array([math.cos(math.radians(docks[0].centroid.y)), 1]) * M_PER_DEG
    ends = [_ends(d, k) for d in docks]
    of = np.repeat(np.arange(len(docks)), [len(e) for e in ends])
    ends = np.concatenate(ends)
    inland = ends @ landward
    apart = np.linalg.norm(ends[:, None] - ends, axis=2)
    cost = apart - 0.2 * (inland[:, None] + inland - 2 * inland.max())
    cost[apart > LINK_M] = np.inf
    walkways, groups, left = [], [], set(range(len(docks)))
    while left:
        group = list(joined) if joined and not groups else [min(left)]
        left.difference_update(group)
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
    its marinas, then its breakwaters. A harbour is its piers, its outlines, the way to the land,
    the first year of its docks and the one after their last, and the mapped land, water and
    breakwaters and the drawn sea round it, if it lies by them. Breakwaters stay to the Present,
    where a surveyed city's docks come from its own frames."""
    rows = []

    def add(shapes, years):
        for form, place in shapes:
            if record := _record(mapping(place)):
                rows.append([len(rows), *years, *record, 0, 0, form, 0, 0, 0, 0])

    for piers, outlines, landward, years, land, water, breakwaters, sea in harbours:
        wide, moles = sh.Polygon(), []
        if len(land) or len(breakwaters):
            wide, moles = walls(piers, land, water, breakwaters, sea)
            add([(WALL, m) for m in moles], (years[0], YEAR + 1))
        if years[0] >= years[1]:
            continue
        merged = sh.union_all([_polygon(p) for p in piers], grid_size=1e-7)
        parts = [p for p in sh.get_parts(merged) if p.geom_type == "Polygon"]
        docks = sorted(parts, key=lambda p: p.bounds)
        if not docks:
            continue
        quays, landed = ashore(docks, [wide, *moles])
        walkways, groups = links(docks, landward, landed)
        if landed:
            # Each meets the drawn shore by its own quay, but for those on a breakwater.
            by_land = sh.distance(docks, wide) < QUAY_M / M_PER_DEG
            groups = [[i] for i in landed if by_land[i]] + groups[1:]
        walkways += quays
        joined = sh.get_parts(sh.union_all([*docks, *walkways], grid_size=1e-7))
        shapes = [(DOCK, d) for d in sorted(joined, key=lambda p: p.bounds)]
        shapes += [(GROUP, _corners([docks[i] for i in g])) for g in groups]
        shapes += [(MARINA, o) for o in outlines]
        add(shapes, years)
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
    from a lake or river towards the middle of the marina's area, which holds its yard."""
    at = sh.centroid(sh.union_all(piers))
    lon, lat = np.array([at.x]), np.array([at.y])
    way = coast.slope(lon, lat)[0]
    if np.hypot(*way) < 1e-3:
        yard = sh.centroid(sh.union_all(areas))
        way = np.array([(yard.x - at.x) * math.cos(math.radians(at.y)), yard.y - at.y])
    size = np.hypot(*way)
    return way / size if size > 0 else np.array([0.0, 1.0])


@traced
def by_the_sea(coast, piers):
    """Whether some of a harbour's `piers` lie in the coast mask's sea or by its shore."""
    at = sh.get_coordinates(sh.segmentize(piers, 100 / M_PER_DEG)).T
    return np.minimum(coast.land_m(*at), coast.shore_m(*at)).min() < REACH_M


@traced
def first_years(countries, places):
    """The first year each of the `places` is drawn, by the country it lies in or by."""
    features = json.loads(countries.read_bytes())["features"]
    tree = sh.STRtree([shape(f["geometry"]) for f in features])
    of = [features[i]["properties"]["ADM0_A3"] for i in tree.nearest(places)]
    years = {code: year for year, codes in FIRST_YEARS.items() for code in codes}
    return [years.get(code, YEAR) for code in of]


def _frame(job):
    harbours = [
        (sh.from_wkb(p), sh.from_wkb(o), way, years, *map(sh.from_wkb, around))
        for p, o, way, years, *around in job
    ]
    rows, index = records(harbours), []
    return (_write_pack(rows, None, index), index[0]) if rows else None


@traced
def framed(cells, shores):
    """The frames of the `cells` of harbours, a few at a time: all their shores are large."""

    def job(piers, outlines, way, years):
        around = map(sh.to_wkb, shores.near(piers))
        return sh.to_wkb(piers), sh.to_wkb(outlines), way, years, *around

    with ProcessPoolExecutor() as pool:
        for first in range(0, len(cells), CELLS_AT_ONCE):
            some = cells[first : first + CELLS_AT_ONCE]
            jobs = [[job(*harbour) for harbour in cell] for cell in some]
            yield from filter(None, pool.map(_frame, jobs, chunksize=4))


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

    def harbour(self, coast, group, years):
        """A harbour of `records`, but for the mapped shore round it."""
        areas = self.marinas[self.areas(group)]
        piers = self.piers[group]
        return piers, [widen(a) for a in areas], _landward(coast, piers, areas), years


class Shores:
    """OpenStreetMap's land, water and breakwaters round the harbours in the `finer` boxes."""

    def __init__(self, finer, harbours, cache, release):
        self.finer, self.drawn = finer, Drawn()
        frames = [
            _around(h.piers[group])
            for h in harbours
            for group in h.groups
            if finer.intersects(sh.union_all(h.piers[group]))
        ]
        ground = features(release, np.array(frames), str(cache / "shores"))
        breakwaters = read(cache, "infrastructure", "breakwater", release)
        breakwaters = breakwaters[sh.get_dimensions(breakwaters) > 0]
        self.kinds = [(np.array(g, dtype=object), sh.STRtree(g)) for g in (*ground, breakwaters)]

    def near(self, piers):
        """The land, the water in it, the breakwaters and the drawn sea round `piers`; none
        outside the finer boxes."""
        if not self.finer.intersects(sh.multipoints(sh.centroid(piers))):
            return [], [], [], sh.Polygon()
        bounds = _around(piers)
        around = sh.box(*bounds)
        kinds = [g[np.sort(tree.query(around))] for g, tree in self.kinds]
        return *kinds, self.drawn.sea(bounds)


def _around(piers):
    """The bounds of what `walls` reads round a harbour's piers."""
    w, s, e, n = sh.total_bounds(piers)
    north = 2 * WALLS_M / M_PER_DEG
    east = north / math.cos(math.radians(n if n > -s else s))
    return w - east, s - north, e + east, n + north


@traced
def beyond(coast, finer, harbours, countries):
    """The harbours outside the surveyed cities, by the shore the game draws, cell by cell."""
    whole = [sh.union_all(harbours.piers[g]) for g in harbours.groups]
    years = first_years(countries, sh.centroid(whole))
    jobs, drawn, unshored = [], set(), 0
    for cell in cells(whole):
        job = []
        for i in cell:
            group = harbours.groups[i]
            piers = harbours.piers[group]
            areas = harbours.marinas[harbours.areas(group)]
            middles = sh.multipoints(sh.centroid(areas))
            if by_the_sea(coast, piers) and not finer.intersects(middles):
                unshored += 1
                continue
            drawn.update(group)
            job.append(harbours.harbour(coast, group, (years[i], YEAR + 1)))
        jobs.append(job)
    print(f"{unshored} harbours by the sea without a finer shore are left out")
    print(f"{len(drawn)} piers of {len(harbours.areas(drawn))} marinas")
    return jobs


@traced
def earlier(coast, harbours, countries):
    """The surveyed cities' marinas before the Present, cell by cell: the cities' own frames show
    the Present alone, and without breakwaters."""
    whole = [sh.union_all(harbours.piers[g]) for g in harbours.groups]
    years = first_years(countries, sh.centroid(whole))
    jobs = [
        [
            harbours.harbour(coast, harbours.groups[i], (years[i], YEAR))
            for i in cell
        ]
        for cell in cells(whole)
    ]
    count = sum(year < YEAR for year in years)
    print(f"{count} of {len(years)} harbours of the surveyed cities stand earlier")
    return jobs


@traced
def surveyed():
    """The frames of the surveyed cities, by their bounds."""
    count = len(json.loads((MODERN / "audit.json").read_text())["sites"])
    return json.loads((MODERN / "index.json").read_text())[:count]


@traced
def outside(piers, index):
    """Which piers lie outside the surveyed cities' frames."""
    tree = sh.STRtree([sh.box(*(v * 1e-7 for v in b[:4])) for b in index])
    free = np.ones(len(piers), bool)
    free[np.unique(tree.query(piers, "intersects")[0])] = False
    return free


@traced
def bake(piers, marinas, countries, cache, release):
    index = surveyed()
    count = len(index)
    free = outside(piers, index)
    solid = sh.get_dimensions(piers) > 0
    marinas = known(piers, marinas)
    boxes = [
        sh.box(*box["bbox"])
        for name in FINE_SHORES
        if (path := HYDROLOGY / f"{name}.json").exists()
        for box in json.loads(path.read_text())["boxes"]
    ]
    finer = sh.union_all(boxes)
    sh.prepare(finer)
    coast = Coast((HYDROLOGY / "coast_mask.bin").read_bytes())
    outer, inner = (Harbours(piers[which & solid], marinas) for which in (free, ~free))
    shores = Shores(finer, (outer, inner), cache, release)
    jobs = beyond(coast, finer, outer, countries)
    jobs += earlier(coast, inner, countries)
    frames = surveyed_frames(count)
    for frame, bounds in framed(jobs, shores):
        frames.append(frame)
        index.append(bounds)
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
    import requests

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cache", type=Path)
    parser.add_argument("--release", default=RELEASE)
    args = parser.parse_args()
    configure(args.cache)

    countries = args.cache / "countries.geojson"
    if not countries.exists():
        countries.write_bytes(requests.get(COUNTRIES, timeout=60).content)
    piers = read(args.cache, "infrastructure", "pier", args.release)
    marinas = read(args.cache, "land_use", "marina", args.release)
    bake(piers, marinas, countries, args.cache, args.release)


if __name__ == "__main__":
    main()
