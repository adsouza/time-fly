"""Joins the stations that are one great station under the street, by hand: Grand Central's three
and Times Square's four. Each line's own ticket hall gives way to the concourses that link them.

The concourses are drawn along the streets they really lie under, from the stations' published
layouts: at Grand Central one along East 42nd Street, from the shuttle past the Lexington Avenue
Line's mezzanine to the Flushing Line; at Times Square a ring under 42nd Street, 41st Street,
Broadway and Seventh Avenue. Their exact widths and ends are Claude's.
"""

import copy

import numpy as np
import shapely

from subway_hall import EAST_M, NORTH_M, ORIGIN, _left, _strip, _unit
from subway_plan import BODY_M, HALL_HIGH_M, LANDING_M, OPEN_M, PASSAGE_HALF_M, SLOPE, WALL_M
from subway_plan import TICKET_HIGH_M, TICKET_M

from timefly_bake.log import traced

CURB_M = 0.24  # a stair's top step over the ground the game draws


class Line:
    """A straight axis: metres `s` along it and `t` to its left."""

    def __init__(self, a, b):
        self.a = np.asarray(a, float)
        self.d = _unit(np.asarray(b, float) - self.a)

    def at(self, s, t=0.0):
        return self.a + self.d * s + _left(self.d) * t

    def meets(self, other):
        """How far along it the other axis crosses it."""
        s, _ = np.linalg.solve(np.stack([self.d, -other.d], axis=1), other.a - self.a)
        return s

    def room(self, s0, s1, t0, t1):
        return {
            "centre": self.at((s0 + s1) / 2, (t0 + t1) / 2),
            "dir": self.d,
            "half": [(s1 - s0) / 2, (t1 - t0) / 2],
            "height": TICKET_HIGH_M,
        }


def _shape(room, more=0.0):
    (a, b), d = room["half"], room["dir"]
    return _strip(room["centre"], d, -a - more, a + more, b + more)


def _grand_central(lines):
    lexington, flushing, shuttle = lines
    # The shuttle's axis runs on along 42nd Street, right through the middle of the others.
    street = Line(shuttle.a, flushing.a)
    middle = street.meets(lexington)
    return [
        lexington.room(18, 138, -14.8, 14.8),
        street.room(-24, middle - 12, -5.5, 5.5),
        street.room(middle + 12, street.meets(Line(flushing.at(30), flushing.at(30, 1))), -4.5, 4.5),
        flushing.room(6, 34, -6.5, 6.5),
        # The shuttle's western end, where the stair from Vanderbilt Avenue comes down.
        shuttle.room(62, 117, -6.5, 6.5),
    ]


def _times_square(lines):
    seventh, flushing, shuttle, broadway = lines
    across = flushing.meets(broadway), flushing.meets(seventh)
    return [
        # Under Seventh Avenue: over most of its platforms, and by its southern stair.
        seventh.room(92, seventh.meets(shuttle) + 7, -13.5, 13.5),
        seventh.room(-2, 30, -3, 13.5),
        # Under Broadway, narrower where stairs come down beside it.
        broadway.room(66, broadway.meets(shuttle) + 7, -10, 10),
        broadway.room(30, 68, -4, 10),
        # Under 42nd Street, from Seventh Avenue on to the shuttle.
        shuttle.room(66, shuttle.meets(seventh) + 8, -7, 7),
        # Under 41st Street, over the Flushing Line.
        flushing.room(across[0] - 5, across[1] + 5, -5.5, 5.5),
    ]


JOINED = {
    "GrandCentral": (["631", "723", "901"], _grand_central),
    "TimesSquare": (["127", "725", "902", "R16"], _times_square),
}


def _moved(row, by):
    row = copy.deepcopy(row)
    for hall in row["halls"]:
        hall["axis"] = [np.asarray(p) + by for p in hall["axis"]]
        hall["routes"] = row["routes"]
    for stair in row["stairs"]:
        stair["at"], stair["dir"] = np.asarray(stair["at"]) + by, np.asarray(stair["dir"], float)
        stair.pop("to", None)
    return row


def _lead_in(stairs, rooms):
    """Gives every street stair that does not end in a concourse a passage to one. The stairs no
    passage can be found for."""
    lost = []
    shapes = [_shape(r) for r in rooms]
    bodies = [_strip(s["at"], s["dir"], -WALL_M, s["run"], BODY_M) for s in stairs]
    pads = [_strip(s["at"], s["dir"], s["run"], s["run"] + LANDING_M, PASSAGE_HALF_M) for s in stairs]
    for i, stair in enumerate(stairs):
        if any(bodies[i].intersects(r.buffer(0.3)) for r in shapes):
            lost.append(stair)
            continue
        if any(pads[i].intersection(r).area > 1.5 for r in shapes):
            continue
        start = stair["at"] + stair["dir"] * (stair["run"] + LANDING_M - PASSAGE_HALF_M)
        best = None
        for room in rooms:
            inner = _shape(room, -PASSAGE_HALF_M - 0.4).exterior
            for q in (inner.interpolate(v) for v in np.arange(0, inner.length, 0.5)):
                way = np.array(q.coords[0]) - start
                length = np.hypot(*way)
                if best and length >= best[0]:
                    continue
                passage = _strip(start, way / length, -0.8, length + 1.2, PASSAGE_HALF_M)
                others = (b for j, b in enumerate(bodies) if j != i)
                clear = passage.intersection(bodies[i]).area < 0.6
                if clear and not any(passage.intersects(b.buffer(0.3)) for b in others):
                    best = length, start + way
        if best and best[0] < 60:
            stair["to"] = best[1]
        else:
            lost.append(stair)
    return lost


def _flights(halls, rooms, stairs):
    """Stairs from the concourses down to every platform, spread along it: up to four each, and two
    of the long ones."""
    whole = shapely.union_all([_shape(r, -0.6) for r in rooms])
    taken = [_strip(s["at"], s["dir"], -1.5, s["run"] + 2 * LANDING_M, BODY_M) for s in stairs]
    found = []
    walls = [_strip(h["axis"][0], _unit(h["axis"][-1] - h["axis"][0]), 0,
                    np.hypot(*(h["axis"][-1] - h["axis"][0])), max(np.abs(h["walls"])))
             for h in halls]  # fmt: skip
    for index, hall in enumerate(halls):
        drop = hall["depth"] - TICKET_M
        length = drop / SLOPE
        # Where it is still high enough to meet the halls right under the concourse.
        upper = min(length, (HALL_HIGH_M + 3.5) / SLOPE)
        beside = [w for i, w in enumerate(walls) if i != index]
        long = sum(np.hypot(*(q - p)) for p, q in zip(hall["axis"], hall["axis"][1:]))
        for low, high in hall["platforms"]:
            spots, before = [], 0.0
            for p, q in zip(hall["axis"], hall["axis"][1:]):
                leg, end = Line(p, q), np.hypot(*(q - p))
                for s in np.arange(2, end - 2, 0.5):
                    for way in (1, -1):
                        top, d = leg.at(s, (low + high) / 2), leg.d * way
                        # People walk up to its head, and round it.
                        head = _strip(top, d, -2.2, OPEN_M + 0.9, BODY_M + 0.9)
                        if (
                            2 < s + way * (length + 2) < end - 2
                            and whole.contains(head)
                            and not any(head.intersects(b) for b in taken)
                            and not any(
                                _strip(top, d, 0.5, upper, BODY_M).intersects(w) for w in beside
                            )
                        ):
                            spots.append((before + s, way, top, d))
                before += end
            chosen = []
            while spots and len(chosen) < (4 if drop < 6 else 2):
                # The next is as far as can be from those there are; the first near the middle.
                def apart(spot):
                    middle = spot[0] + spot[1] * length / 2
                    if not chosen:
                        return -abs(middle - long / 2)
                    return min(abs(middle - c[0] - c[1] * length / 2) for c in chosen)  # noqa: B023

                spot = max(spots, key=apart)
                if chosen and apart(spot) < length + 9:
                    break
                chosen.append(spot)
            for _, _, top, d in chosen:
                found.append({"at": top, "dir": d, "hall": index, "drop": drop})
                taken.append(_strip(top, d, -1.5, length + 1.5, BODY_M))
    return found


def _numbers(row):
    """The row as the table has it, its measures rounded."""

    def tidy(value, digits):
        if isinstance(value, dict):
            return {k: tidy(v, 4 if k == "dir" else 2) for k, v in value.items()}
        if isinstance(value, list | tuple | np.ndarray):
            return [tidy(v, digits) for v in value]
        return round(float(value), digits) if isinstance(value, float) else value

    at = row["at"]
    return {**tidy(row, 2), "at": at}


@traced
def join(rows, ground):
    """The table's rows with each great station's put together in one, on `ground` (m) at a place
    in metres."""
    rows = {r["stop"]: r for r in rows}
    for design, (stops, lay_out) in JOINED.items():
        parts = [rows.pop(stop) for stop in stops]

        def place(row):
            lat, lon = row["at"]
            return np.array([(lon - ORIGIN[1]) * EAST_M, (lat - ORIGIN[0]) * NORTH_M])

        anchor = place(parts[0])
        parts = [_moved(row, place(row) - anchor) for row in parts]
        halls = [h for row in parts for h in row["halls"]]
        stairs = [s for row in parts for s in row["stairs"]]
        rooms = lay_out([Line(row["halls"][0]["axis"][0], row["halls"][0]["axis"][-1]) for row in parts])
        # One datum for all of it, so the stairs from higher ground are longer.
        heights = [ground(anchor + s["at"]) for s in stairs]
        first = halls[0]
        line = Line(first["axis"][0], first["axis"][-1])
        over = [ground(anchor + line.at(s, t)) for s in np.arange(0, 170, 14) for t in first["walls"]]
        datum = min(heights + over)
        for stair, height in zip(stairs, heights, strict=True):
            stair["run"] = max((height + CURB_M - datum + TICKET_M) / SLOPE, OPEN_M + 1.2)
        lost = _lead_in(stairs, rooms)
        for stair in lost:
            print(design, "has no way in from", stair["at"].round(1))
        stairs = [s for s in stairs if not any(s is other for other in lost)]
        rows[stops[0]] = _numbers(
            {
                **parts[0],
                "routes": [r for row in parts for r in row["routes"]],
                "opened": min(row["opened"] for row in parts),
                "halls": halls,
                "rooms": [],
                "stairs": stairs,
                "flights": _flights(halls, rooms, stairs),
                "chambers": rooms,
                "design": design,
            }
        )
    return sorted(rows.values(), key=lambda r: r["stop"])
