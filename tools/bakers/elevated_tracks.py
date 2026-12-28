"""The tracks of New York's elevated lines, as OpenStreetMap maps them, and the ways trains take
over them. bake_elevated.py bakes them.

Everything is in metres east and north of :data:`subway_hall.ORIGIN`.
"""

import collections
import heapq
import math

import numpy as np
import shapely

from subway_hall import _unit, metres

from timefly_bake.log import traced

# A turn (degrees) no train takes: a way back, or across a switch's point.
SHARP_DEG = 35
# How far (degrees) from where the next station lies a track may leave a terminal.
ABOUT_DEG = 100
# What a train goes out of its way (m) to save a radian of turning: past a crossover or two.
TURN_M = 700.0
# What it takes (m) to call at a track with no way on: never.
FAR_M = 14_000.0


def _angle(a, b):
    return math.acos(max(-1.0, min(1.0, float(_unit(a) @ _unit(b)))))


class Tracks:
    """The subway's tracks as a graph: points, and the level of what lies between two of them."""

    @traced
    def __init__(self, segments):
        self.points, self.near = [], collections.defaultdict(dict)
        self.known = {}
        for shape, levels, tunnels in segments:
            line = metres(shape)
            along = [line.project(shapely.Point(p), normalized=True) for p in line.coords]
            # A closed or a doubled line projects its last point onto its first.
            along[0], along[-1] = 0.0, 1.0
            marks = sorted({v for _, span in [*levels, *tunnels] for v in span or ()} - set(along))
            stops = sorted([*zip(along, line.coords), *((v, None) for v in marks)], key=lambda v: v[0])
            last = None
            for share, p in stops:
                p = p or line.interpolate(share, normalized=True).coords[0]
                here = self._point(p)
                if last is not None and last[0] != here:
                    middle = (share + last[1]) / 2
                    level = next((v for v, s in levels if _within(s, middle)), 0)
                    under = any(_within(s, middle) for _, s in tunnels) or level < -1
                    self._join(last[0], here, (level, under))
                last = here, share
        self._index()

    def _point(self, p):
        key = round(p[0], 1), round(p[1], 1)
        if key not in self.known:
            self.known[key] = len(self.points)
            self.points.append(np.array(p[:2], float))
        return self.known[key]

    def _join(self, a, b, kind):
        self.near[a][b] = self.near[b][a] = kind

    def _index(self):
        self.edges = [(a, b) for a, others in self.near.items() for b in others if a < b]
        lines = [shapely.LineString([self.points[a], self.points[b]]) for a, b in self.edges]
        self.tree = shapely.STRtree(lines)

    @traced
    def crossings(self, middle, across, reach, level=None):
        """Where tracks cross a line: how far along it, and the two points either side."""
        cut = shapely.LineString([middle - across * reach, middle + across * reach])
        found = []
        for i in self.tree.query(cut, predicate="intersects"):
            a, b = self.edges[i]
            if level is not None and self.near[a][b][0] != level:
                continue
            way = self.points[b] - self.points[a]
            if abs(_unit(way) @ across) > 0.5:
                continue
            p = shapely.LineString([self.points[a], self.points[b]]).intersection(cut)
            if p.geom_type == "Point":
                found.append((float((np.array(p.coords[0]) - middle) @ across), a, b))
        return sorted(found)

    @traced
    def split(self, places):
        """Adds a point on each edge (a, b) at p; the points' numbers."""
        added = []
        for a, b, p in places:
            while b not in self.near[a]:
                # Split before: go on from the nearer half.
                a, b = min(
                    ((x, y) for x, y in self.halves[frozenset((a, b))]),
                    key=lambda e: shapely.LineString([self.points[v] for v in e]).distance(
                        shapely.Point(p)
                    ),
                )
            here = len(self.points)
            self.points.append(np.array(p, float))
            kind = self.near[a].pop(b)
            self.near[b].pop(a)
            self._join(a, here, kind)
            self._join(here, b, kind)
            self.halves[frozenset((a, b))] = (a, here), (here, b)
            added.append(here)
        return added

    halves: dict = {}

    @traced
    def way(self, start, targets, came=None, heading=None):
        """The best way from a point to one of the targets, as points. It goes on from the point
        `came` or, at a terminal, off in the direction `heading`."""
        targets = set(targets)
        first = came, start
        best, back, heap = {first: 0.0}, {}, [(0.0, 0, first)]
        count = 0
        while heap:
            cost, _, state = heapq.heappop(heap)
            if cost > best[state]:
                continue
            prev, here = state
            if here in targets and here != start:
                path = [here]
                while state in back:
                    state = back[state]
                    path.append(state[1])
                return path[::-1], cost
            before = self.points[here] - self.points[prev] if prev is not None else heading
            for there in self.near[here]:
                step = self.points[there] - self.points[here]
                turn = _angle(before, step) if before is not None else 0.0
                if turn > math.radians(SHARP_DEG if prev is not None else ABOUT_DEG) or there == prev:
                    continue
                on = cost + float(np.hypot(*step)) + TURN_M * turn
                to = here, there
                if on < FAR_M + 4000 and on < best.get(to, math.inf):
                    best[to] = on
                    back[to] = state
                    count += 1
                    heapq.heappush(heap, (on, count, to))
        return None, math.inf


    @traced
    def on(self, before, here, length):
        """The points straight on from one, past the one before it, for a length or to the track's
        end."""
        path = []
        while length > 0:
            way = self.points[here] - self.points[before]
            ahead = [v for v in self.near[here] if v != before]
            ahead = [(_angle(way, self.points[v] - self.points[here]), v) for v in ahead]
            if not ahead or min(ahead)[0] > math.radians(SHARP_DEG):
                break
            before, here = here, min(ahead)[1]
            length -= float(np.hypot(*(self.points[here] - self.points[before])))
            path.append(here)
        return path


def _within(span, share):
    return span is None or span[0] <= share <= span[1]


@traced
def read_tracks(cache):
    """The subway's tracks from the fetched segments."""
    import pyarrow.parquet as pq

    rows = pq.read_table(
        cache / "segment.parquet",
        filters=[("class", "=", "subway")],
        columns=["geometry", "level_rules", "rail_flags", "names"],
    ).to_pylist()
    segments = []
    for row in rows:
        name = (row["names"] or {}).get("primary") or ""
        if "PATH" in name or "World Trade Center" in name or name.endswith(" Yard"):
            continue
        levels = [(r["value"], r["between"]) for r in row["level_rules"] or []]
        tunnels = [
            (0, f["between"]) for f in row["rail_flags"] or [] if "is_tunnel" in f["values"]
        ]
        segments.append((shapely.from_wkb(row["geometry"]), levels, tunnels))
    return Tracks(segments)
