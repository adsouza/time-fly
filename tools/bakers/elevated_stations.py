"""New York's elevated stations: their platforms fitted to the tracks beside them, and the stairs
to the street. bake_elevated.py bakes them.

A hall is as in subway_hall.py: an axis with platforms and tracks at offsets to its left.
"""

import collections

import numpy as np
import shapely

from subway_hall import Hall, _left, axis

from timefly_bake.log import traced

# From a track's middle to a platform's edge: half of the widest car, and a hand's breadth.
EDGE_M = 1.63
# The least room (m) between two tracks, and across a platform with a track on one side or both.
TRACK_M, SIDE_M, ISLAND_M = 3.55, 3.0, 3.6
# Where a platform's edge can be, seen from the track that serves it (m).
BESIDE_M = 1.0, 5.2
# Where a track curves past its platform on the map: Broadway Junction's, straightened.
TRACKS = {"L22": [-7.4, 2.4]}


class Raised(Hall):
    """Platforms beside tracks on a deck."""

    @traced
    def __init__(self, platforms, graph, level, only_level, tracks=None):
        self.points, offsets, widths = axis(platforms)
        self.level, self.y = level, None
        self.line = shapely.LineString(self.points)
        self.length = self.line.length
        mapped = sorted((float(o - w / 2), float(o + w / 2)) for o, w in zip(offsets, widths))
        self.tracks = tracks or self._tracks(graph, mapped, level if only_level else None)
        self.platforms = [p for m in mapped if (p := self._platform(m))]
        self.walls = [
            min(self.platforms[0][0], self.tracks[0] - 2.1),
            max(self.platforms[-1][1], self.tracks[-1] + 2.1),
        ]

    def _tracks(self, graph, mapped, level):
        """The offsets of the tracks that run the hall's length."""
        reach = max(abs(mapped[0][0]), abs(mapped[-1][1])) + 5
        steps = np.arange(8, self.length - 6, 12.0)
        rows = []
        for s in steps:
            across = _left(self.direction(s))
            found = graph.crossings(self.at(s, 0), across, reach, level)
            rows.append([t for t, *_ in found])
        groups = []
        for t in sorted(t for row in rows for t in row):
            if groups and t - groups[-1][-1] < 0.45:
                groups[-1].append(t)
            else:
                groups.append([t])
        kept = [float(np.median(g)) for g in groups if len(g) > 0.55 * len(steps)]
        low, high = mapped[0][0] - 4.8, mapped[-1][1] + 4.8
        kept = [t for t in kept if low < t < high]
        # Room for two trains side by side.
        for _ in range(20):
            for i, (a, b) in enumerate(zip(kept, kept[1:])):
                lacking = TRACK_M - (b - a)
                if lacking > 0:
                    kept[i] -= lacking / 2
                    kept[i + 1] += lacking / 2
        return kept

    def _platform(self, span):
        """A mapped platform drawn up to its tracks."""
        low, high = span
        middle = (low + high) / 2
        near, far = BESIDE_M
        right = [t for t in self.tracks if t < middle and low - far < t < low + 1.2 - near + 1]
        left = [t for t in self.tracks if t > middle and high - 1.2 + near - 1 < t < high + far]
        if not right and not left:
            return None
        if right:
            low = max(right) + EDGE_M
        if left:
            high = min(left) - EDGE_M
        if right and left:
            lacking = ISLAND_M - (high - low)
            if lacking > 0:
                # The tracks swing apart for it.
                for i, t in enumerate(self.tracks):
                    self.tracks[i] += -lacking / 2 if t < middle else lacking / 2
                low, high = low - lacking / 2, high + lacking / 2
        elif right:
            high = max(high, low + SIDE_M)
        else:
            low = min(low, high - SIDE_M)
        return [low, high]

    def beside(self, t, side):
        """Whether a platform lies beside the track at t, to its left (1) or its right (-1)."""
        edges = (e for p in self.platforms for e in p)
        return any(0 < (e - t) * side < EDGE_M + 0.3 for e in edges)

    def served(self):
        """The tracks with a platform."""
        return [t for t in self.tracks if self.beside(t, 1) or self.beside(t, -1)]


@traced
def read_platforms(cache):
    """The platforms over the streets: (shape, level)."""
    import pyarrow.parquet as pq

    from subway_hall import metres

    others = "Staten", "PATH", "Trans-Hudson", "LIRR", "Long Island", "Metro-North", "AirTrain"
    rows = pq.read_table(cache / "infrastructure.parquet", filters=[("class", "=", "platform")])
    found, seen = [], set()
    for row in rows.to_pylist():
        shape = metres(shapely.from_wkb(row["geometry"]))
        tags = dict(row["source_tags"] or [])
        if shape.geom_type != "Polygon" or shape.area < 200 or shape.wkb in seen:
            continue
        seen.add(shape.wkb)
        try:
            level = max(int(float(v)) for v in (tags.get("level") or "").split(";"))
        except ValueError:
            level = 2
        if level >= 1 and not any(o in str(tags) for o in others):
            found.append((shape, level))
    return found


@traced
def halls(platforms, listed, graph):
    """Each station's halls, the lowest first."""
    own = collections.defaultdict(lambda: collections.defaultdict(list))
    for shape, level in platforms:
        away, stop = min((shape.distance(r["p"]), s) for s, r in listed.items())
        if away < 90:
            own[stop][level].append(shape)
    # Both sides of a station lie at one level, even where the map has them at two, unless one
    # stands on the other.
    found = {}
    for stop, levels in own.items():
        shapes = list(levels.items())
        stacked = len(shapes) > 1 and any(
            a.intersection(b).area > 0.3 * a.area
            for _, one in shapes[:1] for _, two in shapes[1:] for a in one for b in two
        )  # fmt: skip
        if not stacked:
            shapes = [(max(levels), [p for _, of in shapes for p in of])]
        fixed = list(TRACKS.get(stop, ())) or None
        found[stop] = [Raised(of, graph, level, stacked, fixed) for level, of in sorted(shapes)]
    return found
