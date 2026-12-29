"""Plans underground stations: where each stair leaves the sidewalk, how deep the halls
lie, and the ticket halls, passages and flights between them.

New York lists where each entrance is and OpenStreetMap maps the platforms. What lies between is
not published, so it is laid out here: a plain station that works, never in another station's way.
bake_subway.py reads the sources and writes the result. The depths and widths below are also
`timefly_core::transport::subway`'s; its tests compare them with the table.
"""

import collections

import numpy as np
import shapely

from subway_hall import NEW_YORK, _left, _strip, _unit

from timefly_bake.log import traced

SLOPE = 0.62
HALF_M, WALL_M = 1.1, 0.2  # a stair's half width, and its walls
OPEN_M = 4.8  # how much of a street stair is open to the sky
BODY_M = HALF_M + WALL_M
# Under the station's datum: the platforms of a station without a ticket hall, or the ticket hall.
SHALLOW_M, TICKET_M = 4.8, 4.3
SHALLOW_HIGH_M, TICKET_HIGH_M, HALL_HIGH_M = 3.6, 2.8, 3.8
UNDER_TICKET_M, UNDER_HALL_M = 4.7, 5.2  # from a floor to the hall's below it
BED_M = 1.1
LANDING_M, PASSAGE_HALF_M = 2.6, 1.4
# Half the roadway the game draws for each class of road (m).
ROAD_M = {
    "primary": 4.5, "secondary": 4, "tertiary": 3.5, "residential": 3, "unclassified": 3,
    "trunk": 5, "motorway": 6, "living_street": 2.5, "service": 2, "unknown": 2.5,
}  # fmt: skip
# Laid out before the rest: Rockefeller Center's lower hall fills the ground under Sixth Avenue.
FIRST = ("D17",)
BLOCKED = 900


class Ground:
    """The ground's height (m) over the city."""

    def __init__(self, heights, west, north, per_degree, frame=NEW_YORK):
        self.frame = frame
        self.heights, self.west, self.north, self.per_degree = heights, west, north, per_degree

    def __call__(self, p):
        lat, lon = self.frame.degrees(p)
        rows, columns = self.heights.shape
        i = min(max(int((self.north - lat) * self.per_degree), 0), rows - 1)
        j = min(max(int((lon - self.west) * self.per_degree), 0), columns - 1)
        return float(np.nan_to_num(self.heights[i, j], nan=3.0))


class Streets:
    """What a stair on the sidewalk keeps clear of, and what it lines up with."""

    @traced
    def __init__(self, buildings, roads, steps, frame=NEW_YORK):
        self.buildings, self.steps = buildings, steps
        self.roads = [frame.metres(g) for g, _ in roads]
        self.half = [ROAD_M[c] for _, c in roads]
        self.minor = [c in ("service", "unknown") for _, c in roads]
        self.building_tree = shapely.STRtree(buildings)
        self.road_tree = shapely.STRtree(self.roads)
        self.step_tree = shapely.STRtree(steps)

    def _ways(self, p, beside):
        """The directions of the streets at a point, the nearest first."""
        ways = []
        for i in beside:
            road = self.roads[i]
            s = road.project(p)
            a, b = (
                np.array(road.interpolate(v).coords[0])
                for v in (max(0, s - 3), min(road.length, s + 3))
            )
            if np.hypot(*(b - a)) < 1:
                continue
            way = _unit(b - a)
            if all(abs(way @ d) < 0.9 for d in ways):
                ways.append(way)
            if len(ways) == 2:
                break
        return ways

    def _mapped(self, p):
        """The top and the direction of the stair OpenStreetMap maps at a point."""
        best = None
        here = np.array(p.coords[0])
        for i in self.step_tree.query(p, predicate="dwithin", distance=7):
            line = np.array(self.steps[i].coords)
            top, foot = line[0], line[-1]
            if np.hypot(*(foot - here)) < np.hypot(*(top - here)):
                top, foot = foot, top
            away = self.steps[i].distance(p)
            if np.hypot(*(foot - top)) > 2 and (best is None or away < best[0]):
                best = away, _unit(foot - top), top
        return best

    def spots(self, entrance, hall):
        """The best places for a stair near an entrance: (cost, top, direction), best first."""
        p, far = shapely.Point(entrance["p"]), entrance.get("far")
        near = self.road_tree.query(p, predicate="dwithin", distance=60)
        beside = sorted(near, key=lambda i: self.roads[i].distance(p) + 12 * self.minor[i])
        walls = [
            self.buildings[i]
            for i in self.building_tree.query(p, predicate="dwithin", distance=30)
        ]
        built = shapely.union_all(walls).buffer(0.25)
        driven = shapely.union_all(
            [
                self.roads[i].buffer(self.half[i] + 0.2, cap_style="flat")
                for i in beside
                if self.roads[i].distance(p) < 30
            ]
        )
        if far:
            across, along = np.arange(-14, 14.1, 1.0), (-12, -8, -4, 0, 4, 8, 12)
        else:
            across, along = np.arange(-5, 5.1, 0.5), (-5, -2.5, 0, 2.5, 5)
        tops, ways, costs = [], [], []
        for turn, way in enumerate(self._ways(p, beside) or [hall.direction(1.0)]):
            for d in (way, -way):
                for o in along:
                    for t in across:
                        tops.append(entrance["p"] + d * (o - 1) + _left(d) * t)
                        ways.append(d)
                        costs.append(abs(o) * 0.35 + abs(t) * 0.6 + turn * 1.2)
        mapped = self._mapped(p)
        if mapped:
            _, d, top = mapped
            for t in across:
                tops.append(top + _left(d) * t)
                ways.append(d)
                costs.append(abs(t) * 0.6 - 4)
        tops, ways, costs = np.array(tops), np.array(ways), np.array(costs)
        side = np.c_[-ways[:, 1], ways[:, 0]]

        def area_in(start, end, half, shape):
            a, b, n = tops + ways * start, tops + ways * end, side * half
            quads = shapely.polygons(np.stack([a - n, b - n, b + n, a + n], 1))
            return shapely.area(shapely.intersection(quads, shape))

        costs = costs + 6 * area_in(-1.6, OPEN_M + 0.3, HALF_M + 0.35, built)
        costs += 4 * area_in(-0.4, OPEN_M + 0.4, HALF_M + 0.4, driven)
        if mapped:
            costs -= 3 * np.clip(ways @ mapped[1], 0, 1)
        order = np.argsort(costs)[:200]
        return [(float(costs[i]), tops[i], ways[i]) for i in order if costs[i] < BLOCKED]


class Underground:
    """What is already under the city, on a grid of cells."""

    CELL_M = 64

    def __init__(self):
        self.items, self.cells = [], collections.defaultdict(list)

    def _cells(self, bounds):
        x0, y0, x1, y1 = (int(v // self.CELL_M) for v in bounds)
        return [(i, j) for i in range(x0, x1 + 1) for j in range(y0, y1 + 1)]

    def add(self, shape, low, high, station, kind):
        shapely.prepare(shape)
        for c in self._cells(shape.bounds):
            self.cells[c].append(len(self.items))
        self.items.append((shape, low, high, station, kind))

    def taken(self, shape, low, high, station=None, through=()):
        """The area (m²) of shape that other rooms take between two heights. A station's own rooms
        of the kinds in through are no obstacle to it."""
        total = 0.0
        for k in {k for c in self._cells(shape.bounds) for k in self.cells.get(c, ())}:
            other, bottom, top, owner, kind = self.items[k]
            if (
                bottom < high
                and top > low
                and not (owner == station and kind in through)
                and other.intersects(shape)
            ):
                total += other.intersection(shape).area
        return total


def _rock(top, d, length, high, low, headroom=TICKET_HIGH_M):
    """What a stair passes through, in thirds: each with its lowest and highest point."""
    for i in range(3):
        a, b = length * i / 3, length * (i + 1) / 3
        start, end = (high - (high - low) * v / length for v in (a, b))
        shape = _strip(top, d, a - (WALL_M if i == 0 else 0), b, BODY_M)
        yield shape, end - 0.4, start + (headroom if i else 0.2)


class Planner:
    """Lays the stations out one after another."""

    def __init__(self, ground, streets, landing=0):
        self.ground, self.streets, self.landing = ground, streets, landing
        self.under = Underground()
        self.opened = []
        self.log = collections.Counter()

    @traced
    def prepare(self, station):
        """Which entrances get a stair, the station's datum, and whether it needs a ticket hall."""
        entrances = station["entrances"]
        stairs = [e for e in entrances if e["kind"].startswith("Stair")]
        if not stairs:
            # Every way in is through a building: put stairs on the sidewalk by the door.
            doors = [e for e in entrances if e["kind"] != "Elevator"] or entrances
            stairs = [dict(e, far=True) for e in doors]
        station["mapped"] = stairs
        hall = station["halls"][0]
        over = [
            self.ground(hall.at(s, t))
            for s in np.linspace(0, hall.length, 12)
            for t in (hall.walls[0], 0, hall.walls[1])
        ]
        # Low entrances take the ticket hall down with them, within reason.
        low = [self.ground(e["p"]) for e in stairs]
        low = [v for v in low if v > min(over) - 5] or [min(low)]
        station["datum"] = min([*over, *low])
        platforms = hall.platforms
        beside = [0, 0]
        for e in stairs:
            beside[int(hall.place(e["p"])[1] > sum(hall.walls) / 2)] += 1
        station["direct"] = (
            hall.level == -1
            and len(platforms) == 2
            and hall.walls == [platforms[0][0], platforms[1][1]]
            and min(beside) > 0
        )

    def _shell(self, station, index):
        """A platform hall with its walls, and its lowest and highest points."""
        hall = station["halls"][index]
        shallow = station["direct"] and index == 0
        high = SHALLOW_HIGH_M if shallow else HALL_HIGH_M
        return (
            hall.band(hall.walls[0] - 0.3, hall.walls[1] + 0.3),
            hall.y - BED_M - 0.3,
            hall.y + high + 0.3,
        )

    @traced
    def dig(self, station):
        """Finds each hall's depth: as shallow as what is over it and the other stations allow."""
        stop, datum = station["stop"], station["datum"]
        first = station["halls"][0]
        if station["direct"]:
            first.y = datum - SHALLOW_M
            if self.under.taken(*self._shell(station, 0)) > 1:
                station["direct"] = False
                self.log["given a ticket hall"] += 1
        above = station["floor"] = datum - (SHALLOW_M if station["direct"] else TICKET_M)
        for i, hall in enumerate(station["halls"]):
            if not (station["direct"] and i == 0):
                level = -2 if hall.level is None else hall.level
                deeper = max(0, -level - 2) * 5
                hall.y = above - (UNDER_TICKET_M + deeper if i == 0 else UNDER_HALL_M)
                shape = self._shell(station, i)[0]
                for _ in range(60):
                    low, high = hall.y - BED_M - 0.5, hall.y + HALL_HIGH_M + 0.5
                    if self.under.taken(shape, low, high) <= 1:
                        break
                    hall.y -= 0.5
            above = hall.y
        for i in range(len(station["halls"])):
            self.under.add(*self._shell(station, i), stop, "hall")

    def _free(self, station):
        """The lengths of the first hall with nothing of another station's in the way of a ticket
        hall over it."""
        hall, floor = station["halls"][0], station["floor"]
        found = []
        for s in np.arange(2, hall.length - 2, 1.0):
            shape = hall.band(hall.walls[0] - 0.3, hall.walls[1] + 0.3, s, s + 1)
            high = floor + TICKET_HIGH_M + 0.4
            if self.under.taken(shape, floor - 0.5, high, station["stop"], ("hall",)) >= 0.05:
                continue
            if found and found[-1][1] == s:
                found[-1][1] = s + 1
            else:
                found.append([s, s + 1])
        return [v for v in found if v[1] - v[0] >= 9]

    @traced
    def let_down(self, station):
        """Places the station's street stairs and the passages from their feet."""
        hall = station["halls"][0]
        if station["direct"]:
            targets = [hall.band(a + 0.4, b - 0.4) for a, b in hall.platforms]
            beds = shapely.union_all([hall.band(t - 1.5, t + 1.5) for t in hall.tracks])
        else:
            station["free"] = self._free(station)
            low, high = hall.walls[0] + 0.8, hall.walls[1] - 0.8
            targets = [
                shapely.union_all([hall.band(low, high, a + 1, b - 1) for a, b in station["free"]])
            ]
            beds = shapely.Polygon()
        station["stairs"] = []
        for entrance in station["mapped"]:
            middle = hall.place(entrance["p"])[1]
            nearest = 0
            if station["direct"]:
                nearest = int(
                    np.argmin([abs(middle - sum(p) / 2) for p in hall.platforms])
                )
            stair = self._stair(station, entrance, targets[nearest], beds)
            if stair is None:
                self.log["stairs with no way in"] += 1
                continue
            station["stairs"].append(stair)
            self._open(station, stair)

    def _stair(self, station, entrance, target, beds):
        """The best stair from an entrance's spots with a way on to the target."""
        stop, floor = station["stop"], station["floor"]
        ceiling = floor + (SHALLOW_HIGH_M if station["direct"] else TICKET_HIGH_M) + 0.3
        own = ("hall", "pad", "passage")
        best = None
        for cost, top, d in entrance["spots"][:120]:
            if best and cost >= best["cost"]:
                break
            opening = _strip(top, d, -0.4, OPEN_M + 0.4, HALF_M + 0.4)
            if any(opening.intersects(o) for o in self.opened):
                continue
            street = self.ground(top)
            if street - floor < 2.7:
                continue
            length = max((street - floor) / SLOPE, OPEN_M + 1.2)
            body = _strip(top, d, -WALL_M - 0.1, length + 0.05, BODY_M + 0.05)
            foot = top + d * length
            pad = _strip(foot, d, -0.3, LANDING_M, PASSAGE_HALF_M)
            if body.intersects(beds) or pad.intersection(beds).area > 0.3:
                continue
            parts = _rock(top, d, length, street, floor)
            if sum(self.under.taken(*p, stop, ("hall",)) for p in parts) > 0.05:
                continue
            if self.under.taken(pad, floor - 0.3, ceiling, stop, own) > 0.05 or target.is_empty:
                continue
            passage, cost = None, cost + 0.05 * length
            if pad.intersection(target).area < 1.5:
                start = foot + d * (LANDING_M - PASSAGE_HALF_M)
                span = floor - 0.3, ceiling, stop, own
                passage = self._passage(start, d, target, body, beds, span, station["direct"])
                if passage is None:
                    continue
                cost += 1 + passage["cost"]
            if best is None or cost < best["cost"]:
                best = dict(
                    cost=cost, top=top, d=d, length=length, street=street, foot=foot,
                    pad=pad, passage=passage, body=body, exit=entrance["exit"], opening=opening,
                )  # fmt: skip
        return best

    def _passage(self, start, d, target, body, beds, span, direct):
        """The shortest straight passage from a stair's landing to the target."""
        low, high, stop, own = span
        ends = [shapely.shortest_line(shapely.Point(start), target).coords[1]]
        for ring in shapely.get_parts(target.boundary):
            s = ring.project(shapely.Point(ends[0]))
            for o in (-24, -16, -10, -6, -3, 3, 6, 10, 16, 24):
                ends.append(ring.interpolate((s + o) % ring.length).coords[0])
        best = None
        for end in ends:
            way = np.array(end) - start
            length = np.hypot(*way)
            if length < 0.05:
                way, length = d, 0.05
            way = way / length
            cost = length * 0.12
            if length > (60 if direct else 170) or (best and best["cost"] <= cost):
                continue
            shape = _strip(start, way, -PASSAGE_HALF_M * 0.6, length + 1.2, PASSAGE_HALF_M)
            if (
                shape.intersection(body).area > 0.1
                or shape.intersection(beds).area > 0.2
                or self.under.taken(shape, low, high, stop, own) > 0.05
            ):
                continue
            best = dict(cost=cost, shape=shape, end=start + way * length)
        return best

    def _open(self, station, stair):
        """Marks the ground a stair takes."""
        stop, floor = station["stop"], station["floor"]
        ceiling = floor + (SHALLOW_HIGH_M if station["direct"] else TICKET_HIGH_M) + 0.3
        self.opened.append(stair["opening"])
        for part in _rock(stair["top"], stair["d"], stair["length"], stair["street"], floor):
            self.under.add(*part, stop, "stair")
        self.under.add(stair["pad"], floor - 0.3, ceiling, stop, "pad")
        if stair["passage"]:
            self.under.add(stair["passage"]["shape"], floor - 0.3, ceiling, stop, "passage")
        self.log["stairs"] += 1

    @traced
    def fit_out(self, station):
        """Lays the ticket halls where the stairs come down, and the flights to every platform."""
        hall = station["halls"][0]
        station["rooms"], station["flights"] = [], []
        if not station["direct"]:
            for (start, end), free in self._ticket_halls(station):
                lacking = list(hall.platforms)
                for _ in range(8):
                    lacking = [
                        p
                        for p in lacking
                        if not self._flight(station, 0, p, (start, end), None)
                    ]
                    if not lacking:
                        break
                    start, end = max(free[0], start - 6), min(free[1], end + 6)
                self.log["platforms a ticket hall has no flight to"] += len(lacking)
                station["rooms"].append((start, end))
                floor = station["floor"]
                shape = hall.band(hall.walls[0] - 0.3, hall.walls[1] + 0.3, start, end)
                top = floor + TICKET_HIGH_M + 0.3
                self.under.add(shape, floor - 0.3, top, station["stop"], "ticket hall")
        for i in range(1, len(station["halls"])):
            for p in station["halls"][i].platforms:
                if self._flight(station, i, p, None, i - 1):
                    continue
                rooms = () if station["direct"] else station["rooms"]
                if not any(self._flight(station, i, p, r, None) for r in rooms):
                    self.log["platforms with no flight"] += 1

    def _ticket_halls(self, station):
        """The lengths of the first hall under a ticket hall: round each cluster of stairs."""
        hall, found = station["halls"][0], []
        feet = []
        for stair in station["stairs"]:
            passage = stair["passage"]
            feet.append(hall.place(passage["end"] if passage else stair["foot"] + stair["d"])[0])
        for free in station["free"]:
            clusters = []
            for s in sorted(s for s in feet if free[0] - 0.5 <= s <= free[1] + 0.5):
                if clusters and s - clusters[-1][1] < 40:
                    clusters[-1][1] = s
                else:
                    clusters.append([s, s])
            for a, b in clusters:
                a, b = a - 2.5, b + 2.5
                more = max(0, 18 - (b - a)) / 2
                a, b = a - more, b + more
                if a < free[0]:
                    a, b = free[0], b + free[0] - a
                if b > free[1]:
                    a, b = a - (b - free[1]), free[1]
                a = max(a, free[0])
                if found and a - found[-1][0][1] < 8 and found[-1][1] is free:
                    found[-1][0][1] = max(b, found[-1][0][1])
                else:
                    found.append(([a, b], free))
        return found

    def _flight(self, station, index, platform, room, above):
        """Adds a stair down to a platform of a hall: from a length of the ticket hall, or from the
        platforms of the hall above. Whether there was room for one."""
        halls, stop = station["halls"], station["stop"]
        hall = halls[index]
        high = station["floor"] if above is None else halls[above].y
        length = (high - hall.y) / SLOPE
        hole = ((3.3 if above is None else 3.6) + 0.05) / SLOPE
        if room:
            low, top = room[0] + 1, room[1] - 1
            if index:
                low, top = sorted(hall.place(halls[0].at(s, 0))[0] for s in (low, top))
        else:
            low, top = 3, hall.length - 3
        middle = sum(platform) / 2
        slack = max((platform[1] - platform[0]) / 2 - BODY_M - 0.1, 0)
        solid = [s["body"] for s in station["stairs"]] + [f["body"] for f in station["flights"]]
        feet = [f["foot"] for f in station["flights"] if f["hall"] == index]
        pads = [s["pad"] for s in station["stairs"]]
        kinds = ("hall", "ticket hall", "stair", "pad", "passage")
        best = None
        for t in (middle, middle - 0.6, middle + 0.6, middle - 1.2, middle + 1.2):
            if abs(t - middle) > slack:
                continue
            for way in (1, -1):
                for s in np.arange(low, top + 0.01, 1.0):
                    if room and not low <= s + way * hole <= top:
                        continue
                    if not 1.5 <= s + way * (length + 1.5) <= hall.length - 1.5:
                        continue
                    a, b = hall.at(s, t), hall.at(s + way * length, t)
                    d = _unit(b - a)
                    bend = abs(hall.place((a + b) / 2)[1] - t)
                    if bend > 0.9:
                        continue
                    body = _strip(a, d, -WALL_M, length, BODY_M)
                    # And room to walk up to its top step.
                    before = _strip(a, d, -1.4, 0, 0.9)
                    if any(body.intersects(q) or before.intersects(q) for q in solid):
                        continue
                    # Two that come down toward each other leave room to step off.
                    foot = _strip(a, d, length, length + self.landing, 0.9)
                    if self.landing and any(foot.intersects(q) for q in feet):
                        continue
                    cost = bend * 4 + abs(s - (low + top) / 2) * 0.02
                    cost += sum(body.intersects(q) for q in pads) * 3
                    if above is not None and not _on_platform(halls[above], a, a + d * hole):
                        continue
                    if best and cost >= best[0]:
                        continue
                    parts = _rock(a, d, length, high, hall.y)
                    if sum(self.under.taken(*p, stop, kinds) for p in parts) > 0.05:
                        continue
                    best = cost, a, d, body, foot
        if best is None:
            return False
        _, a, d, body, foot = best
        station["flights"].append(
            dict(top=a, d=d, hall=index, drop=high - hall.y, body=body, foot=foot)
        )
        for part in _rock(a, d, length, high, hall.y):
            self.under.add(*part, stop, "stair")
        self.log["flights"] += 1
        return True


def _on_platform(hall, *points):
    """Whether the points all lie on one of the hall's platforms, clear of its edges."""
    at = [hall.place(p) for p in points]
    return all(1 < s < hall.length - 1 for s, _ in at) and any(
        all(low + 0.9 <= t <= high - 0.9 for _, t in at) for low, high in hall.platforms
    )


def _order(station):
    """Which stations are laid out first: the shallow ones, then from the top down."""
    level = station["halls"][0].level
    return not station["direct"], station["stop"] not in FIRST, 2 if level is None else -level


@traced
def plan(stations, ground, streets, run=map, landing=0):
    """Lays out every station, and returns the counts of what was built. `run` maps the search for
    the stairs' spots, which don't depend on each other. Stairs that come down toward each other
    leave `landing` metres between them."""
    planner = Planner(ground, streets, landing)
    for station in stations:
        planner.prepare(station)
    stations.sort(key=_order)
    jobs = [(e, s["halls"][0]) for s in stations for e in s["mapped"]]
    for (entrance, _), spots in zip(jobs, run(streets.spots, *zip(*jobs))):
        entrance["spots"] = spots
    for station in stations:
        planner.dig(station)
        planner.let_down(station)
    for station in stations:
        planner.fit_out(station)
    return planner.log


