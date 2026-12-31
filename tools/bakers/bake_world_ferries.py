# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "zstandard==0.25.0"]
# ///
"""Bake the ferries of the world's harbours outside New York.

    python3 tools/bakers/bake_world_ferries.py WATER [HARBOUR ...]

writes `data/culture/world_ferries.json`, in the shape of `ferries.json` (`bake_ferries.py`), from
the hand table `data/ports/ferry_harbours.json`; with names of harbours, only their rows.

- **Landings** are fitted to the shore the game draws at each stop, as near as they go to the
  place the table gives. Boats lie side by side with their bows to the shore: small ones at a
  floating stage with a gangway, double-enders in slips between racks of piles, large ships at a
  bridge with short racks. All keep clear of mapped piers, waterside buildings and cruise ships'
  berths, and one with a single bow has room to turn round off its berth.
- **Courses** go the shortest way that keeps off the shore and off the other landings.
- Folder WATER holds the drawn water: the ignored test `write_the_ferry_harbours_water`
  (`timefly_worldgen`) writes it to `TIMEFLY_WATER`. The survey packs must be there
  (`packaging/fetch_modern.py`, `packaging/fetch_historical.py`).
- **Times** come from the ignored test `rewrite_the_ferry_times`, as for `ferries.json`.
"""

import argparse
import json
import math
import sys
from concurrent.futures import ProcessPoolExecutor
from functools import partial
from itertools import chain, pairwise
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/bake"))
from ferry_water import COURSE_CELL, OUTLINES, Water, frames
from timefly_bake.log import configure, traced

OUT = ROOT / "data/culture/world_ferries.json"
TABLE = ROOT / "data/ports/ferry_harbours.json"
VESSELS = ROOT / "data/culture/maritime.json"
CRUISES = ROOT / "data/ports/cruise_berths.json"
PACKS = ROOT / "crates/timefly/assets"
M_PER_LAT = 111_195.0
PRESENT = 2026

# The types that sail either end first (`timefly_ships::double_ender`).
DOUBLE_ENDED = {
    "sidewheel-ferry",
    "beam-ferry",
    "steam-ferry",
    "star-ferry",
    "lady-ferry",
    "first-fleeter",
    "manly-ferry",
    "evergreen-ferry",
    "strait-ferry",
    "shuttle-ferry",
    "island-ferry",
    "seabus",
}
# A ship at least this long (m) with a single bow lies at a bridge, not at a floating stage.
SHIP_M = 90.0
# The room (m) each side of a boat in its slip and at a stage, and the racks' own width.
RACK_ROOM_M, STAGE_ROOM_M, RACK_M = 1.6, 2.5, 2.4
# A stage's depth (m), and the least and the most from its bows back to the shore.
STAGE_M, STAGE_GAP_M, GAP_M = 7.0, 15.0, 70.0
# How far (m) from the table's place a landing may lie, but for a harbour with its own `reach_m`.
REACH_M = 420.0
OFFING_M = 70.0
RUN_LENGTHS = 2.3
# The cruise ships' lengths (m), and how far their berths reach out from the pier's edge and back.
CRUISE = {"giant": 362, "modern": 285, "expedition": 140, "sail": 162}
CRUISE_M = (-20.0, 62.0)
# How many courses to try for one that touches nothing.
TRIES = 8
# The years round a stop that its rows hold for.
ROUND_YEARS = 3


def _way(degrees):
    a = math.radians(degrees)
    return np.array([math.sin(a), math.cos(a)])


class Plane:
    """The plane of a harbour's box: metres east and north of its south-west corner."""

    def __init__(self, harbour):
        self.south, self.west, self.north, self.east = harbour["box"]
        middle = math.radians((self.south + self.north) / 2)
        self.per_lon = M_PER_LAT * math.cos(middle)
        cell = harbour["cell_m"]
        self.rows = int((self.north - self.south) * M_PER_LAT / cell)
        self.cols = int((self.east - self.west) * self.per_lon / cell)

    def xy(self, lat, lon):
        return np.array(
            [(lon - self.west) * self.per_lon, (lat - self.south) * M_PER_LAT]
        )

    def latlon(self, p, digits=6):
        lat, lon = self.south + p[1] / M_PER_LAT, self.west + p[0] / self.per_lon
        return [round(float(lat), digits), round(float(lon), digits)]

    def holds(self, lat, lon):
        return self.south < lat < self.north and self.west < lon < self.east


def _outlines_in(harbours, path):
    planes = [(h["id"], Plane(h)) for h in harbours]
    found = []
    for rows in frames(path):
        for r in rows:
            if r[9] in OUTLINES:
                continue
            lat, lon = r[4] / 1e7, r[3] / 1e7
            for id_, plane in planes:
                if not plane.holds(lat, lon):
                    continue
                scale = [plane.per_lon, M_PER_LAT]
                for polygon in r[5]:
                    ring = np.array(polygon[0], float) / 1e7 * scale
                    found.append((id_, r[1], r[2], plane.xy(lat, lon) + ring))
    return found


@traced
def outlines(harbours):
    """(harbour, first year, last year, points) of every mapped pier and building of `harbours`."""
    layers = ("ohm-buildings", "ohm-industry", "modern-piers")
    packs = [sorted((PACKS / layer).glob("*.ohb")) for layer in layers]
    if not all(packs):
        raise SystemExit(f"fetch the packs of {layers} first")
    with ProcessPoolExecutor() as pool:
        paths = list(chain.from_iterable(packs))
        found = pool.map(partial(_outlines_in, harbours), paths, chunksize=8)
        return [row for rows in found for row in rows]


def _cruise_rings(plane, stop):
    """The outlines of the cruise ships' berths of a year, with room round the ships."""
    for berth in json.loads(CRUISES.read_text()):
        lat, lon = berth["at"]
        here = (berth["from"] or PRESENT) <= stop <= (berth["until"] or PRESENT)
        if not here or not plane.holds(lat, lon):
            continue
        half = CRUISE[berth["ship"]] / 2 + 12.0
        yield _rectangle(plane.xy(lat, lon), _way(berth["out"]), CRUISE_M, half)


class Boat:
    """A type's size, and how it lies and leaves."""

    def __init__(self, vessel):
        hull = vessel["hull"]
        self.length, self.beam = hull["length_m"], hull["beam_m"]
        self.double = vessel["id"] in DOUBLE_ENDED
        self.dock = (
            "slip" if self.double else "bridge" if self.length > SHIP_M else "stage"
        )
        room = STAGE_ROOM_M if self.dock == "stage" else RACK_ROOM_M + RACK_M / 2
        self.wide = self.beam + 2 * room
        # As `ferries.rs` has it: how far it backs off before it turns, how far out it comes
        # straight in from, and how far right of its course it keeps.
        self.back = min(1.3 * self.length, 60.0 + 0.1 * self.length)
        self.run_in = max(1.2 * self.length, 60.0)
        self.keep = max(self.beam / 2 + 4.0, 9.0) + self.beam / 2 + 5.0

    @property
    def far(self):
        """How far (m) off its bow a course to its berth ends."""
        if self.double:
            return RUN_LENGTHS * self.length
        return 0.5 * self.length + self.run_in + max(0.4 * self.length, 15.0)

    @property
    def straight(self):
        """How far (m) straight off its bow the water must be clear."""
        return max(self.length + OFFING_M, self.far + 10.0)

    @property
    def off(self):
        """How far (m) off its bow a course from its berth begins."""
        return self.far if self.double else 0.5 * self.length + self.back


def _fits(water, at, out, boats, stage):
    """How far (m) along `out` from each of the points `at` the bows of `boats` side by side lie
    nearest the shore, and how far behind them it is: rows of (bow, gap, how much farther the shore
    is at one end than at the other), nan where they do not fit."""
    side = np.array([out[1], -out[0]])
    step = max(water.cell_m / 2, 3.0)
    ahead = np.arange(-160.0, 330.0, step)
    wide = sum(b.wide for b in boats)
    straight = max(b.straight for b in boats)
    lies = max(b.length for b in boats) + 12.0
    across = np.linspace(-0.5, 0.5, max(5, int(wide / water.cell_m) + 1)) * wide
    reach = np.arange(-160.0, 330.0 + straight, step)
    lines = at[:, None, None] + reach[:, None, None] * out + across[:, None] * side
    clear, wet = water.at(water.clear, lines), water.at(water.wet, lines)
    whole = clear.all(2)
    # Its boats lie where no other landing's come and go.
    free = water.at(water.free, lines).all(2)
    here = int(lies / step)
    # How many points on from each are clear.
    run = np.zeros((len(at), len(reach) + 1), int)
    for k in range(len(reach) - 1, -1, -1):
        run[:, k] = np.where(whole[:, k], run[:, k + 1] + 1, 0)
    need = int(straight / step)
    out_rows = np.full((len(at), 3), np.nan)
    turning = [b for b in boats if not b.double]
    for i in range(len(at)):
        # The shore behind each point, at the middle and at both ends of the landing.
        for k in np.flatnonzero(run[i, : len(ahead)] >= need):
            dry = [k - np.argmin(wet[i, k::-1, j]) for j in (0, len(across) // 2, -1)]
            if any(wet[i, d, j] for d, j in zip(dry, (0, len(across) // 2, -1))):
                break
            gap = (k - dry[1]) * step
            if gap > GAP_M:
                break
            if not free[i, dry[1] : k + here].all():
                continue
            if stage and min(k - d for d in dry) * step < STAGE_GAP_M:
                continue
            if turning:
                far = max(b.length / 2 + b.back for b in turning)
                ring = max(b.length for b in turning) / 2 + 4.0
                angles = np.linspace(0, math.tau, 24, endpoint=False)
                disc = np.stack([np.cos(angles), np.sin(angles)], 1) * ring
                middle = at[i] + out * (ahead[k] + far)
                lanes = np.linspace(-0.5, 0.5, 3) * (wide - boats[0].wide)
                points = middle + lanes[:, None, None] * side + disc
                if not water.at(water.clear, points).all():
                    continue
            off = at[i] + out * (ahead[k] + straight - 10.0)
            cell = water.cell(off)
            if not all(0 <= c < n for c, n in zip(cell, water.reached.shape)):
                break
            if not water.reached[cell]:
                break
            out_rows[i] = ahead[k], gap, abs(dry[0] - dry[2]) * step
            break
    return out_rows


def _landing(water, place, boats, stage, reach):
    """Where `boats` lie side by side nearest `place`: the bow of each, the way out (degrees), and
    how far behind the shore is; `None` where there is no such water."""
    best = None
    for coarse in (True, False):
        turns = range(0, 360, 15) if coarse else (best[2] + t for t in (-10, -5, 5, 10))
        for turn in turns:
            out = _way(turn)
            side = np.array([out[1], -out[0]])
            along = np.arange(-reach * 0.7, reach * 0.7, 15.0 if coarse else 5.0)
            fits = _fits(water, place + along[:, None] * side, out, boats, stage)
            bows = place + along[:, None] * side + fits[:, :1] * out
            far = np.hypot(*(bows - place).T)
            cost = far + 0.6 * fits[:, 1] + 1.2 * fits[:, 2]
            cost[far > reach] = np.nan
            if np.isnan(cost).all():
                continue
            k = int(np.nanargmin(cost))
            if best is None or cost[k] < best[0]:
                best = (float(cost[k]), bows[k], turn, float(fits[k, 1]))
        if best is None:
            return None
    cost, middle, turn, gap = best
    side = np.array([_way(turn)[1], -_way(turn)[0]])
    wides = [b.wide for b in boats]
    lanes = np.cumsum(wides) - np.array(wides) / 2 - sum(wides) / 2
    return cost, [middle + side * lane for lane in lanes], turn, gap


def _rectangle(middle, out, ahead, half):
    side = np.array([out[1], -out[0]]) * half
    a, b = middle + out * ahead[0], middle + out * ahead[1]
    return np.array([a - side, a + side, b + side, b - side])


def _landing_row(plane, id_, name, boats, bows, turn, gap):
    """A landing's row of the table."""
    out = _way(turn)
    side = np.array([out[1], -out[0]])
    row = {"id": id_, "name": name, "barges": [], "gangways": [], "piles": []}
    dock = boats[0].dock
    row["berths"] = [
        {
            "id": f"berth-{k + 1}",
            "bow": plane.latlon(bow, 7),
            "heading_deg": round((turn + 180.0) % 360.0, 1),
        }
        for k, bow in enumerate(bows)
    ]
    if dock == "stage":
        middle = np.mean(bows, 0)
        face = 0.4 + STAGE_M / 2
        wide = sum(b.wide for b in boats)
        row["barges"] = [
            {
                "at": plane.latlon(middle - out * face, 7),
                "heading_deg": round((turn + 90.0) % 360.0, 1),
                "size_m": [round(max(wide, 14.0), 1), STAGE_M],
                "roof": "arched" if wide > 22.0 else None,
            }
        ]
        # Its gangway goes up beside the middle, where no boat's bow is over it.
        foot = middle - out * (0.4 + STAGE_M) + side * min(3.0, wide / 4)
        row["gangways"] = [
            {
                "from": plane.latlon(foot, 7),
                "to": plane.latlon(foot - out * (gap - STAGE_M + 2.0), 7),
                "width_m": 2.4,
            }
        ]
        return row
    for boat, berth in zip(boats, row["berths"]):
        berth["slip"] = {
            "clear_m": round(boat.beam + 2 * RACK_ROOM_M, 1),
            "racks_m": round(min(boat.length * 0.62, 34.0), 1),
            "bridge_m": round(max(gap, 9.0) + 3.0, 1),
        }
    return row


def _bound(plane, harbour, foot, feet, out):
    """How far to the side of the way `out` a line calling at `feet` is bound from `foot`."""
    k = feet.index(foot)
    to = harbour["feet"][feet[k + 1] if k + 1 < len(feet) else feet[k - 1]]
    off = plane.xy(*to[1:]) - plane.xy(*harbour["feet"][foot][1:])
    return math.atan2(off @ [out[1], -out[0]], off @ out)


def _stepped(points, step):
    """The points of a course every `step` metres or so, both ends kept."""
    points = np.array(points)
    along = np.concatenate([[0.0], np.cumsum(np.hypot(*np.diff(points, axis=0).T))])
    at = np.linspace(0.0, along[-1], max(2, math.ceil(along[-1] / step)) + 1)
    return np.stack([np.interp(at, along, points[:, k]) for k in (0, 1)], 1)


def _ease(t):
    t = np.clip(t, 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


def _sailed(start, leg, bow, out, boat):
    """The course that the game sails from `start` by `leg` to the berth at `bow`, with its bends
    rounded over and in the lane to its right (`course` in `ferries.rs`): its points, and the way
    ahead at each."""
    step = 2.0 * max(boat.length / 100.0, 1.0)
    to = bow + out * boat.length / 2
    points = _stepped([start, *leg, to + out * boat.run_in, to], step)
    last = len(points) - 1
    k = np.arange(last + 1)
    left = np.minimum(k, last - k)
    reach = np.minimum(left * 0.45, max(2.2 * boat.length, 70.0) / step / 1.7)
    for _ in range(3):
        # The mean of the points within reach of each, parts of the outermost with it.
        for c in (0, 1):
            sums = np.concatenate([[0.0], np.cumsum(points[:, c])])
            low, high = (
                np.interp(t, np.arange(last + 2), sums)
                for t in (k - reach, k + 1.0 + reach)
            )
            points[:, c] = (high - low) / (2 * reach + 1)
    begins = max(1.3 * boat.length, 70.0)
    halfway = last // 2 * step
    whole = max(min(begins + 190.0, halfway), begins + step)
    lane = max(boat.beam / 2 + 4.0, 9.0) * _ease((halfway - begins) / 190.0)
    ahead = np.gradient(points, axis=0)
    ahead /= np.maximum(np.hypot(*ahead.T), 1e-9)[:, None]
    right = np.stack([ahead[:, 1], -ahead[:, 0]], 1)
    lanes = lane * _ease((left * step - begins) / (whole - begins))
    return points + right * lanes[:, None], ahead


def _aground(water, start, leg, bow, out, boat):
    """The points of a boat's outline on this way that are not afloat."""
    points, ahead = _sailed(start, leg, bow, out, boat)
    right = np.stack([ahead[:, 1], -ahead[:, 0]], 1)
    places = [(0.5, 0.0), (0.0, 0.5), (0.0, -0.5), (-0.5, 0.5), (-0.5, -0.5)]
    outline = np.concatenate(
        [
            points + ahead * a * boat.length + right * b * (boat.beam + 2.0)
            for a, b in places
        ]
    )
    return outline[~water.at(water.afloat, outline)]


def _room(water, a, b, boat):
    """The room to keep on the way from `a` to `b`, as wide as there is for `boat`, and how near
    its ends it need not (`Water.course`); `None` where there is no way."""
    need = max(1, math.ceil(boat.keep / (water.cell_m * COURSE_CELL)))
    # The straight ways in and out are clear, whatever the coarser cells about them hold.
    for keep, near in [*((keep, 0) for keep in range(need, 0, -1)), (1, 2)]:
        if water.course(a, b, keep, near) is not None:
            return keep, near
    return None


class Unfit(Exception):
    """A line that the drawn water has no room for."""


def _there_and_back(water, a, b, boat):
    """The points between two berths (bow, way out), on the way there and on the way back, and how
    many points of the boats' outlines touch the ground."""
    (bow_a, out_a), (bow_b, out_b) = a, b
    start, end = bow_a + out_a * boat.off, bow_b + out_b * boat.far
    back_start, back_end = bow_b + out_b * boat.off, bow_a + out_a * boat.far
    near = math.dist(start, end) < boat.length
    if near or (boat.double and (end - start) @ (bow_b - bow_a) < 0):
        middle = [(start + end) / 2]
        return middle, middle, 0
    # A double-ender casts off from its berth; one with a single bow turns on the spot where its
    # course begins.
    from_a, from_b = (
        (bow_a + out_a * boat.length / 2, bow_b + out_b * boat.length / 2)
        if boat.double
        else (start, back_start)
    )
    room = _room(water, start, end, boat)
    if room is None:
        return None, None, 0
    least, shun = (math.inf, None, None), []
    for _ in range(TRIES):
        middle = water.course(start, end, *room, shun)[1:-1]
        there = [*([start] if boat.double else []), *middle, end]
        dry = _aground(water, from_a, there, bow_b, out_b, boat)
        # It comes straight in from farther off than it turned at on its way out, where that
        # cuts no corner. A short way may need a course of its own back.
        before = [p for p in middle[::-1] if math.dist(p, bow_a) > boat.far]
        own = water.course(back_start, back_end, *room, shun) if least[0] else None
        for points in (before, middle[::-1], *([own[1:-1]] if own else [])):
            back = [*([back_start] if boat.double else []), *points, back_end]
            more = _aground(water, from_b, back, bow_a, out_a, boat)
            if len(dry) + len(more) < least[0]:
                least = (len(dry) + len(more), there, back)
        if least[0] <= 2:
            break
        # Where it touched, it goes farther off the next time.
        shun += [*dry, *more]
    return *least[1:], least[0]


def _legs(water, lies, feet, boat):
    """The courses out by `feet`, and back by the same way, on whose other side the boats keep."""
    out, back = [], []
    for a, b in pairwise(feet):
        there, again, dry = _there_and_back(water, lies[a], lies[b], boat)
        if there is None:
            raise Unfit(f"no way from {a} to {b}")
        if dry:
            print(f"  {a} to {b}: aground at {dry} points")
        out.append(there)
        back.append(again)
    return [*feet, *feet[-2:0:-1]], out + back[::-1]


def _dock_all(water, plane, harbour, stop, lines, boats):
    """Fits every landing: its row, and where each line's boats lie at each of their feet."""
    users = {}
    for k, line in enumerate(lines):
        for foot in line["feet"]:
            users.setdefault((foot, boats[k].dock), []).append(k)
    rows, lies, unfit = [], {}, []
    reach = harbour.get("reach_m", REACH_M)
    largest = lambda u: -max(boats[k].length for k in u[1])
    for (foot, dock), here in sorted(users.items(), key=largest):
        name, *at = harbour["feet"][foot]
        place = plane.xy(*at)
        fitted = partial(_landing, water, place, stage=dock == "stage", reach=reach)
        found = fitted([boats[k] for k in here])
        if found is None:
            unfit.append(f"no room for {len(here)} boats at {foot}")
            continue
        out = _way(found[2])
        # The way to starboard seen from the shore is to the right: lines side by side in the
        # order that they turn off in.
        here.sort(key=lambda k: _bound(plane, harbour, foot, lines[k]["feet"], out))
        fleet = [boats[k] for k in here]
        found = fitted(fleet) or found
        cost, bows, turn, gap = found
        out = _way(turn)
        id_ = f"{harbour['id']}-{foot}-{stop}" + ("" if dock == "stage" else f"-{dock}")
        rows.append(_landing_row(plane, id_, name, fleet, bows, turn, gap))
        for k, bow, berth in zip(here, bows, rows[-1]["berths"]):
            lies[k, foot] = (bow, out, id_, berth["id"])
        # Nothing else comes where its boats lie.
        half = sum(b.wide for b in fleet) / 2 + 4.0
        deep = max(b.length for b in fleet) + 12.0
        middle = np.mean(bows, 0)
        water.fill(_rectangle(middle, out, (-gap, deep), half))
        straight = max(b.straight for b in fleet) + 10.0
        round_ = half + water.cell_m * COURSE_CELL * 1.5
        water.keep_free(_rectangle(middle, out, (-gap, straight), round_))
        print(f"  {harbour['id']} {stop} {foot}: {len(here)} at a {dock}, {cost:.0f}")
    water.survey()
    return rows, lies, unfit


def _stop_rows(folder, mapped, times, vessels, job):
    harbour, stop = job
    plane = Plane(harbour)
    drawn = folder / f"{harbour['id']}-{stop}.bin"
    if not drawn.exists():
        return [], [], [f"{harbour['id']} {stop}: no drawn water in {folder}"]
    depth = np.fromfile(drawn, np.int8)
    rings = [
        ring
        for id_, first, last, ring in mapped
        if id_ == harbour["id"] and first <= stop + 0.5 < last
    ]
    rings += _cruise_rings(plane, stop)
    water = Water(
        depth.reshape(plane.rows, plane.cols),
        harbour["cell_m"],
        rings,
    )
    lines = [line for line in harbour["lines"] if stop in line["stops"]]
    boats = [Boat(vessels[line["network"], stop]) for line in lines]
    landings, lies, unfit = _dock_all(water, plane, harbour, stop, lines, boats)
    routes = []
    for k, (line, boat) in enumerate(zip(lines, boats)):
        feet = line["feet"]
        if any((k, foot) not in lies for foot in feet):
            continue
        try:
            order, legs = _legs(water, {f: lies[k, f][:2] for f in feet}, feet, boat)
        except Unfit as why:
            unfit.append(str(why))
            continue
        names = [harbour["feet"][f][0] for f in feet]
        key = f"{harbour['id']}-{'-'.join(feet)}-{line['network']}-{stop}"
        start, layover = times.get(key, (0, 0))
        era = [
            f"{stop - ROUND_YEARS * (4 if stop == PRESENT else 1)} CE",
            "present" if stop == PRESENT else f"{stop + ROUND_YEARS} CE",
        ]
        routes.append(
            {
                "id": key,
                "network": line["network"],
                "name": " to ".join([names[0], names[-1]]),
                "era": era,
                "double_ended": boat.double,
                "headway_s": line["every_min"] * 60,
                "start_s": start,
                "layover_s": layover,
                "calls": [
                    {
                        "landing": lies[k, foot][2],
                        "berth": lies[k, foot][3],
                        "then": [plane.latlon(p) for p in leg],
                    }
                    for foot, leg in zip(order, legs)
                ],
            }
        )
    return landings, routes, [f"{harbour['id']} {stop}: {why}" for why in unfit]


def _year(text):
    return PRESENT if text == "present" else int(text.split()[0])


def _vessels(harbours):
    """The type of the boat that each network sails at each stop."""
    table = json.loads(VESSELS.read_text())
    types = {t["id"]: t for t in table["types"]}
    out = {}
    for v in table["vessels"]:
        first, last = map(_year, v["era"]) if "networks" in v["water"] else (0, 0)
        for network in v["water"].get("networks", []):
            for stop in {s for h in harbours for ln in h["lines"] for s in ln["stops"]}:
                if first <= stop <= last:
                    out[network, stop] = types[v["type"]]
    return out


@traced
def bake(folder, harbours, times):
    """The table's rows of `harbours`, and the lines that do not fit."""
    jobs = [
        (h, stop)
        for h in harbours
        for stop in sorted({s for line in h["lines"] for s in line["stops"]})
    ]
    mapped = outlines(harbours)
    work = partial(_stop_rows, folder, mapped, times, _vessels(harbours))
    landings, routes, unfit = [], [], []
    with ProcessPoolExecutor() as pool:
        for some, more, trouble in pool.map(work, jobs):
            landings += some
            routes += more
            unfit += trouble
    return landings, routes, unfit


@traced
def main():
    from bake_ferries import written

    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("water", type=Path)
    parser.add_argument("harbour", nargs="*")
    args = parser.parse_args()
    configure(args.water)
    every = json.loads(TABLE.read_text())["harbours"]
    harbours = [h for h in every if not args.harbour or h["id"] in args.harbour]
    old = json.loads(OUT.read_text())
    times = {r["id"]: (r["start_s"], r["layover_s"]) for r in old["routes"]}
    landings, routes, unfit = bake(args.water, harbours, times)
    for trouble in unfit:
        print(f"LEFT OUT {trouble}")
    done = tuple(f"{h['id']}-" for h in harbours)
    keep = lambda rows: [r for r in rows if not r["id"].startswith(done)]
    order = [h["id"] for h in every]
    place = lambda r: next(k for k, h in enumerate(order) if r["id"].startswith(h))
    table = {
        "sources": sorted({s for h in every for s in h["sources"]}),
        "landings": sorted(keep(old["landings"]) + landings, key=place),
        "routes": sorted(keep(old["routes"]) + routes, key=place),
    }
    OUT.write_text(written(table))
    print(f"wrote {OUT.relative_to(ROOT)}: {len(table['routes'])} lines")
    return bool(unfit)


if __name__ == "__main__":
    sys.exit(main())
