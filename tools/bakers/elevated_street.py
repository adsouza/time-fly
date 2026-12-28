"""Where the stairs up to New York's elevated stations stand, and the station houses they lead to.

The city lists where each entrance is. A stair stands there on the sidewalk, along the street, and
climbs toward the station house under the tracks, which a covered way joins it to. The house lies
between the platforms at either side, whose own stairs come down beside it.
"""

import numpy as np
import shapely

from subway_hall import _left, _strip, _unit

from timefly_bake.log import traced

# A stair's half width with its sides, and how long it is where the street is as far under the
# station house as it mostly is; past its top a landing, square, joins the way across.
BODY_M, RUN_M, LANDING_M = 1.1, 6.4, 2.0
# How much of a stair is too low to walk or drive under.
LOW_M = 4.6
# A station house's least length along the platforms, and how far apart two may be.
HOUSE_M, APART_M = 16.0, 46.0
# The most (m) that the way from a stair's top may span.
WAY_M = 34.0
# How wide a station house is at least, and what stays clear round it.
CORE_M, CLEAR_M = 6.0, 0.15
# A stair from the house to a platform: its length, half its width, and the landing at its foot. So
# far along, it has climbed high enough to pass over a way or another landing.
FLIGHT_M, FLIGHT_HALF_M, FOOT_M, OVER_M = 8.63, 0.72, 1.5, 4.3
# How near a train passes to a platform's edge that it stops at.
EDGE_M = 1.75


def _backs(hall):
    """For each platform, which way is out from the side that no trains stop at: 0 for one between
    two tracks."""

    def stops(edge):
        return any(abs(t - edge) < EDGE_M for t in hall.tracks)

    return [0 if stops(a) == stops(b) else (1 if stops(a) else -1) for a, b in hall.platforms]


@traced
def core(hall):
    """How far across the platforms a station house reaches: not under those at either side."""
    low, high = hall.walls
    for (a, b), out in zip(hall.platforms, _backs(hall)):
        if out < 0:
            low = max(low, b + 0.1)
        elif out > 0:
            high = min(high, a - 0.1)
    lacking = max(0, CORE_M - (high - low)) / 2
    return [low - lacking, high + lacking]


def _under(hall, start, end, low, high):
    """The plan of what lies between two places along the hall and two across it."""
    bends = (hall.line.project(shapely.Point(p)) for p in hall.points[1:-1])
    marks = np.unique([start, end] + [s for s in bends if start < s < end])
    edge = [hall.at(s, low) for s in marks] + [hall.at(s, high) for s in marks[::-1]]
    return shapely.Polygon(edge).buffer(0)


class Sidewalks:
    """The buildings and roads around the stations, and what stands on the sidewalks already."""

    @traced
    def __init__(self, streets, taken):
        self.streets, self.taken = streets, list(taken)

    @traced
    def stair(self, entrance, hall, house, own):
        """The best stair by an entrance to a station house, or None: its foot and the way up. It
        keeps off the houses and the station's `own` other stairs."""
        p = shapely.Point(entrance)
        streets = self.streets
        near = streets.road_tree.query(p, predicate="dwithin", distance=60)
        beside = sorted(near, key=lambda i: streets.roads[i].distance(p) + 12 * streets.minor[i])
        built = shapely.union_all(
            [
                streets.buildings[i]
                for i in streets.building_tree.query(p, predicate="dwithin", distance=45)
            ]
        )
        driven = shapely.union_all(
            [
                streets.roads[i].buffer(streets.half[i] + 0.2, cap_style="flat")
                for i in beside
                if streets.roads[i].distance(p) < 30
            ]
        )
        (_, _, low, high) = house
        start, end = house[0] + 1.6, house[1] - 1.6
        best = None
        ways = streets._ways(p, beside) or [hall.direction(sum(house) / 2)]
        for turn, way in enumerate(ways):
            for d in (way, -way):
                for along in np.arange(-6, 6.1, 1.5):
                    for aside in np.arange(-6, 6.1, 0.5):
                        foot = entrance + d * along + _left(d) * aside
                        cost = abs(along) * 0.3 + abs(aside) * 0.6 + turn * 1.2
                        if best and cost >= best[0]:
                            continue
                        landing = foot + d * (RUN_M + LANDING_M / 2)
                        s, t = hall.place(landing)
                        if s < 1 or s > hall.length - 1:
                            continue
                        goal = np.clip(s, start, end)
                        # Under the tracks the way ends at the house's front.
                        to = hall.at(goal, np.clip(t, low, high))
                        span = float(np.hypot(*(to - landing)))
                        if span > WAY_M:
                            continue
                        cost += 0.12 * span + 0.2 * abs(goal - s)
                        if best and cost >= best[0]:
                            continue
                        body = _strip(foot, d, -0.3, RUN_M + LANDING_M, BODY_M + 0.1)
                        foreground = _strip(foot, d, -1.4, LOW_M, BODY_M + 0.1)
                        if any(foreground.intersects(o) for o in self.taken):
                            continue
                        if any(body.intersects(o) for o in own):
                            continue
                        way = _way(landing, to)
                        # Nor does the way turn back over the stair itself.
                        steps = _strip(foot, d, 0, RUN_M, BODY_M)
                        if way.intersection(steps).area > 0.4 or any(way.intersects(o) for o in own[2:]):
                            continue
                        cost += 5 * body.intersection(built).area
                        cost += 4 * foreground.intersection(driven).area
                        if span > 0.3:
                            cost += 3 * way.intersection(built).area
                        if best is None or cost < best[0]:
                            best = cost, foot, d, way
        if best is None or best[0] > 45:
            return None
        _, foot, d, way = best
        self.taken.append(_strip(foot, d, -1.4, LOW_M, BODY_M + 0.3))
        body = _strip(foot, d, -1.4, RUN_M + LANDING_M, BODY_M)
        return {"foot": foot, "d": d, "cost": best[0], "body": body, "way": way}


def _way(landing, to):
    """The plan of the way from a landing to its house."""
    span = float(np.hypot(*(to - landing)))
    if span < 0.05:
        return shapely.Polygon()
    return _strip(landing, _unit(to - landing), 0, span, 1.05)


@traced
def flight(hall, house, platform, out, taken):
    """The stair from a house up to a platform that lies beside it, or in it: where its foot is and
    which way along the platforms it goes. It keeps off the ways and landings `taken`."""
    low, high = hall.platforms[platform]
    back = low if out < 0 else high
    t = back - out * (FLIGHT_HALF_M + 0.35) if out else (low + high) / 2
    best = None
    for way in (1, -1):
        for s in np.arange(house[0] + 0.3, house[1] - 0.3, 0.5):
            foot, top = s + way * FOOT_M, s + way * (FOOT_M + FLIGHT_M)
            if not house[0] + 0.2 < foot < house[1] - 0.2:
                continue
            if not 2 < top < hall.length - 2 or (out == 0 and not house[0] < top < house[1]):
                continue
            cost = abs(top - hall.length / 2) + 0.4 * abs(foot - sum(house[:2]) / 2)
            if best and cost >= best[0]:
                continue
            on = foot + way * OVER_M
            wide = FLIGHT_HALF_M + CLEAR_M
            across = sorted([t - out * wide, house[2] if out < 0 else house[3]]) if out else None
            plan = _under(hall, min(s, on), max(s, on), t - wide, t + wide)
            if out:
                # The landing at its foot reaches the house's wall.
                reach = sorted([t + out * wide, across[1] if out < 0 else across[0]])
                plan = plan.union(_under(hall, min(s, foot), max(s, foot), *reach))
            if any(plan.intersects(o) for o in taken):
                continue
            whole = _under(hall, min(s, top), max(s, top), t - wide, t + wide)
            best = cost, float(foot), float(t), way, whole
    return best


@traced
def houses(hall, entrances):
    """The lengths of the platforms over a station house: one by each cluster of entrances."""
    found = []
    for s in sorted(np.clip(hall.place(e)[0], 12, hall.length - 12) for e in entrances):
        if found and s - found[-1][0] < APART_M:
            found[-1].append(s)
        else:
            found.append([s])
    if not found:
        found = [[hall.length / 2]]
    spans = []
    for group in found:
        middle = np.clip(np.mean(group), 11 + HOUSE_M / 2, hall.length - 11 - HOUSE_M / 2)
        spans.append([middle - HOUSE_M / 2, middle + HOUSE_M / 2])
    return spans


@traced
def lay_out(station, sidewalks):
    """A station's houses and its stairs. Where the city lists no street stairs that fit, some go
    where there is room by the middle of the platforms."""
    hall = station["halls"][0]
    across = core(hall)
    spans = [span + across for span in houses(hall, station["entrances"])]
    station["rooms"], stairs = spans, []
    plans = [_under(hall, a, b, low, high).buffer(CLEAR_M) for a, b, low, high in spans]
    plans += [shapely.Polygon()] * (2 - len(plans))

    def build(at):
        s = hall.place(at)[0]
        house = min(spans, key=lambda h: abs(s - (h[0] + h[1]) / 2))
        own = plans + [t["body"] for t in stairs]
        stair = sidewalks.stair(at, hall, house, own)
        if stair and not any(t["way"].intersects(stair["body"]) for t in stairs):
            stairs.append(stair)

    for entrance in station["entrances"]:
        build(entrance)
    low, high = hall.walls
    middle = (spans[0][0] + spans[0][1]) / 2
    for along in (0, -18, 18, -34, 34):
        for aside in (low - 5, high + 5):
            if len(stairs) < 2:
                build(hall.at(np.clip(middle + along, 8, hall.length - 8), aside))
    station["stairs"] = stairs
    station["flights"] = _flights(hall, spans, stairs)


def _flights(hall, spans, stairs):
    """The stairs to every platform from each house. A street stair that leaves no room for one is
    taken out again."""
    found = []
    for house in spans:
        for i, out in enumerate(_backs(hall)):
            while True:
                taken = [t[k] for t in stairs for k in ("body", "way")] + [f["plan"] for f in found]
                best = flight(hall, house, i, out, taken)
                if best or len(stairs) < 2:
                    break
                free = [t for t in stairs if _frees(hall, house, i, out, stairs, found, t)]
                if not free:
                    break
                worst = max(free, key=lambda t: t["cost"])
                stairs[:] = [t for t in stairs if t is not worst]
            if best:
                _, foot, t, way, plan = best
                found.append({"at": [foot, t], "way": way, "platform": i, "plan": plan})
    return found


def _frees(hall, house, i, out, stairs, found, one):
    others = [t[k] for t in stairs if t is not one for k in ("body", "way")]
    return flight(hall, house, i, out, others + [f["plan"] for f in found]) is not None
