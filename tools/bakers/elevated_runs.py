"""The trains' ways over New York's elevated lines: which tracks they take from station to station.

A line's trains go up it to its terminal and come back, or run through where it ends in tunnels
both ways. Where there is a track in the middle, others go up over that and stop at the express
stations only.
"""

import collections

import numpy as np
import shapely

from subway_hall import _left, _unit

from timefly_bake.log import traced

# How far (m) from its middle the way over a station's track passes at most.
REACH_M = 26.0


class Line:
    """A line from its terminal, or from the tunnel it comes out of, to the tunnel it goes into.
    `start` and `tunnel` are the stations before its first and past its last that its trains come
    from and go on to underground. `middle` lists the stations whose middle track the expresses
    don't use; a line without expresses has none. It ran through by the year `since`, and the
    city's own system took it over in the year `ind`."""

    def __init__(self, name, division, routes, stops, tunnel, *, start=None, since=1920, ind=None,
                 middle=None):
        self.name, self.division, self.routes = name, division, routes.split()
        self.stops, self.tunnel, self.start = stops.split(), tunnel, start
        self.since, self.ind = since, ind
        self.middle = None if middle is None else middle.split()


# Which of Coney Island's eight tracks each line's trains take there.
CONEY_ISLAND = {"Q": (0, 1), "N": (2, 3), "F": (4, 5), "D": (6, 7)}
JAMAICA = "J27 J28 J29 J30 J31 M11 M12 M13 M14 M16"
LINES = [
    Line("Astoria", "BMT", "N W", "R01 R03 R04 R05 R06 R08 718", "R11", middle=""),
    Line("Flushing", "IRT", "7", "702 705 706 707 708 709 710 711 712 713 714 715 716 718 719",
         "720", start="701", since=1928, middle=""),
    Line("Brighton", "BMT", "Q", "D43 D42 D41 D40", "D25"),
    Line("Sea Beach", "BMT", "N", "D43", "R41"),
    Line("West End", "BMT", "D", "D43 B23 B22 B21 B20 B19 B18 B17 B16 B15 B14 B13", "R36",
         middle=""),
    Line("Culver", "BMT", "F", "D43 D42 F39 F38 F36 F35 F34 F33 F32 F31 F30 F29", "F27",
         ind=1954, middle=""),
    Line("Gowanus", "IND", "F G", "F22 F23", "F24", start="F21", since=1933),
    Line("Jamaica", "BMT", "J Z", "J12 J13 J14 J15 J16 J17 J19 J20 J21 J22 J23 J24 " + JAMAICA,
         "M18", start="G06", middle="J13 M16"),
    Line("Myrtle", "BMT", "M", "M01 M04 M05 M06 M08 M09 M10 M11 M12 M13 M14 M16", "M18"),
    Line("Canarsie", "BMT", "L", "L29 L27 L26 L25 L24 L22", "L21"),
    Line("Liberty", "BMT", "A", "A65 A64 A63 A61 A60 A59", "A57", ind=1956),
    Line("Far Rockaway", "IND", "A", "H11 H10 H09 H08 H07 H06 A61 A60 A59", "A57", since=1956),
    Line("Rockaway Park", "IND", "A", "H15 H14 H13 H12 A61 A60 A59", "A57", since=1956),
    Line("Broadway", "IRT", "1", "101 103 104 106 107 108 109", "110", middle=""),
    Line("Manhattan Valley", "IRT", "1", "116", "117", start="115"),
    Line("New Lots", "IRT", "3", "257 256 255 254 253 252 251", "250"),
    Line("Pelham", "IRT", "6", "601 602 603 604 606 607 608 609 610 611 612", "613", middle=""),
    Line("Jerome", "IRT", "4", "401 402 405 406 407 408 409 410 411 412 413 414", "415",
         middle=""),
    Line("White Plains Road", "IRT", "2",
         "201 204 205 206 207 208 209 210 211 212 213 214 215 216 217 218 219 220", "221",
         middle=""),
    Line("Dyre", "IRT", "5", "501 213 214 215 216 217 218 219 220", "221", since=1941),
]  # fmt: skip


class Router:
    """Lays the lines' ways over the graph."""

    @traced
    def __init__(self, graph, halls, places):
        self.graph, self.halls, self.places = graph, halls, places
        self.nodes, self.back = {}, {}
        cuts = []
        for stop, of in halls.items():
            for i, hall in enumerate(of):
                s = hall.length / 2
                across = _left(hall.direction(s))
                middle = hall.at(s, 0)
                own = graph.crossings(middle, across, REACH_M + 8, hall.level)
                found = own if len(of) > 1 else graph.crossings(middle, across, REACH_M + 8)
                for k, t in enumerate(hall.tracks):
                    near = [f for f in own if abs(f[0] - t) < 1.5]
                    off, a, b = min(near or found, key=lambda f: abs(f[0] - t))
                    cuts.append(((stop, i, k), a, b, middle + across * off))
                    # At 111 Street in Queens the express track passes over a yard's.
                    for other, a, b in found:
                        if other != off and abs(other - off) < 0.4:
                            cuts.append(((stop, i, k), a, b, middle + across * other))
        graph.halves = {}
        points = graph.split([(a, b, p) for _, a, b, p in cuts])
        for (key, *_), here in zip(cuts, points):
            self.nodes.setdefault(key, here)
            self.back[here] = key
        self.lines = shapely.STRtree([shapely.Point(p) for p in graph.points])
        self.under = {}

    def _side(self, stop, ahead, routes):
        """The tracks trains that go on to the point ahead call at: the last with a platform on
        the right."""
        if stop == "D43":
            return [self.nodes[stop, 0, k] for k in CONEY_ISLAND[routes[0]]]
        found = []
        for i, hall in enumerate(self.halls[stop]):
            way = _unit(np.asarray(ahead) - hall.at(hall.length / 2, 0))
            on = 1 if way @ hall.direction(hall.length / 2) > 0 else -1
            served = [k for k, t in enumerate(hall.tracks) if t in hall.served()]
            if len(self.halls[stop]) > 1:
                found += [self.nodes[stop, i, k] for k in served]
            else:
                found.append(self.nodes[stop, i, served[0] if on > 0 else served[-1]])
        return found

    def _middle(self, stop):
        """The tracks in the middle of a station's three or four."""
        halls = self.halls[stop]
        if len(halls) == 1 and len(halls[0].tracks) in (3, 4):
            inner = range(1, len(halls[0].tracks) - 1)
            return [v for v, (at, _, k) in self.back.items() if at == stop and k in inner]
        return None

    def _near(self, stop, under):
        """The points of the tracks by a station that has none of the halls here."""
        if (stop, under) not in self.under:
            p = shapely.Point(self.places[stop])
            near = [int(i) for i in self.lines.query(p, predicate="dwithin", distance=130)]
            graph = self.graph
            near = [i for i in near if any(u == under for _, u in graph.near[i].values())]
            near.sort(key=lambda i: p.distance(shapely.Point(graph.points[i])))
            self.under[stop, under] = near[: None if under else 6]
        return self.under[stop, under]

    @traced
    def way(self, line, up, middle=False, end=None):
        """The points of a line's way down to its tunnel, or up from it. `end` is the point of the
        terminal's track it starts from, or one it is to keep off going up."""
        stops = line.stops[::-1] if up else line.stops
        first, last = (line.tunnel, line.start) if up else (line.start, line.tunnel)
        place = self.places
        ahead = {}
        for i, stop in enumerate(stops):
            after = stops[i + 1] if i + 1 < len(stops) else last
            before = stops[i - 1] if i else first
            here = np.asarray(place[stop])
            on = [_unit(place[after] - here)] if after else []
            ahead[stop] = here + 1000 * sum(on + ([_unit(here - place[before])] if before else []))
        legs = []
        for stop in stops:
            if stop not in self.halls:
                legs.append(self._near(stop, False))
            else:
                apart = middle and stop not in line.middle
                legs.append((apart and self._middle(stop)) or self._side(stop, ahead[stop], line.routes))
        if last:
            legs.append(self._near(last, True))
        if up and not last and stops[-1] in self.halls:
            # Either track at the terminal.
            count = len(self.halls[stops[-1]][0].tracks)
            here = [self.nodes[stops[-1], 0, k] for k in range(count)]
            legs[-1] = legs[-1] if count > 2 else here
        if end is not None:
            legs[-1 if up else 0] = [v for v in legs[-1] if v != end] if up else [end]
        # The best way to each of a station's tracks in turn: its cost, and its points.
        graph, near = self.graph, None
        onward = place[stops[1] if len(stops) > 1 else last or first]
        ways = {}
        if first:
            # From underground: the way out is the way in, the other way round.
            near = self._near(first, True)
            for start in legs[0]:
                heading = _unit(np.asarray(place[first]) - graph.points[start])
                back, cost = graph.way(start, near, heading=heading)
                if back:
                    ways[start] = cost, back[::-1]
        else:
            ways = {start: (0.0, [start]) for start in legs[0]}
        assert ways, ("no way from", first, stops[0])
        for i, targets in enumerate(legs[1:], 1):
            further = {}
            # Under the ground any track will do.
            for goals in [targets] if last and i == len(legs) - 1 else [[t] for t in targets]:
                for here, (cost, path) in ways.items():
                    came = path[-2] if len(path) > 1 else None
                    heading = None if came is not None else _unit(onward - graph.points[here])
                    more, extra = graph.way(here, goals, came=came, heading=heading)
                    if more and cost + extra < further.get(more[-1], (np.inf,))[0]:
                        further[more[-1]] = cost + extra, path + more[1:]
            assert further, ("no way on", stops, i)
            ways = further
        return min(ways.values(), key=lambda w: w[0])[1]
