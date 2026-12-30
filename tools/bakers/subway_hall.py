"""The platform halls of underground stations, from the platforms mapped in OpenStreetMap.

A hall is an axis that may bend, with its platforms, tracks and walls at offsets to its left. Plans
are in metres east and north of a :class:`Frame`'s origin. bake_subway.py bakes New York's stations
from them and bake_city_subways.py the other cities'.
"""

import math
import sys
import warnings
from pathlib import Path

import numpy as np
import shapely

_BAKE = str(Path(__file__).resolve().parents[1] / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402

NORTH_M = 111_050.0


class Frame:
    """Metres east and north of a city's origin."""

    def __init__(self, lat, lon):
        self.lat, self.lon = lat, lon
        self.east_m = 111_319.5 * math.cos(math.radians(lat))

    def metres(self, shape):
        """A shape in longitude and latitude, in metres."""
        return shapely.transform(
            shape,
            lambda c: np.c_[(c[:, 0] - self.lon) * self.east_m, (c[:, 1] - self.lat) * NORTH_M],
        )

    def place(self, lat, lon):
        """A latitude and longitude, in metres."""
        return np.array([(lon - self.lon) * self.east_m, (lat - self.lat) * NORTH_M])

    def degrees(self, p):
        """The latitude and longitude of a point in metres."""
        return p[1] / NORTH_M + self.lat, p[0] / self.east_m + self.lon


NEW_YORK = Frame(40.74, -73.95)
ORIGIN = NEW_YORK.lat, NEW_YORK.lon
EAST_M = NEW_YORK.east_m

# A platform's least width (m), room for a stair and to pass beside it, and a track's.
PLATFORM_M = 3.7
TRACK_M = 3.55
# The sharpest bend (degrees) a car can take beside a platform.
BEND_DEG = 9


@traced
def metres(shape):
    """A shape in New York's longitude and latitude, in metres."""
    return NEW_YORK.metres(shape)


def _unit(v):
    return v / np.hypot(*v)


def _left(d):
    """A quarter turn to the left of a direction."""
    return np.array([-d[1], d[0]])


def _strip(p, d, start, end, half):
    """The rectangle from start to end metres along the unit vector d from p."""
    p, d = np.asarray(p, float), np.asarray(d, float)
    n = _left(d) * half
    a, b = p + d * start, p + d * end
    return shapely.Polygon([a - n, b - n, b + n, a + n])


def _bent(s, t):
    """The line through the offsets t at s in as few straight legs as follow it. Where platforms
    end one after another their middle jumps aside, and no train could follow it: it is smoothed
    until no bend is sharper than BEND_DEG."""
    for reach in (0, 4, 8, 12, 18, 26, 36, 50):
        near = np.exp(-(((s[:, None] - s) / max(reach, 0.1)) ** 2) / 2)
        # A straight line fitted to what is near each point, which keeps the ends' direction.
        smooth = [np.polyval(np.polyfit(s - a, t, 1, w=np.sqrt(w)), 0) if reach else b
                  for a, b, w in zip(s, t, near)]
        for loose in (1.2, 0.6, 0.3):
            points = np.array(shapely.LineString(np.c_[s, smooth]).simplify(loose).coords)
            legs = np.diff(points, axis=0)
            if np.all(np.abs(np.diff(np.degrees(np.arctan2(legs[:, 1], legs[:, 0])))) < BEND_DEG):
                return points
    raise ValueError("these platforms have no common line")


@traced
def axis(platforms):
    """The line that runs along all of the platforms, and each one's offset from it and width."""
    whole = shapely.union_all(platforms)
    middle = np.array(whole.centroid.coords[0])
    ring = np.array(whole.minimum_rotated_rectangle.exterior.coords)
    along = _unit(max(np.diff(ring, axis=0), key=lambda v: np.hypot(*v)))
    if along[1] < 0:
        along = -along
    across = _left(along)
    turned = [
        shapely.transform(p, lambda q: np.c_[(q - middle) @ along, (q - middle) @ across])
        for p in platforms
    ]
    first = min(p.bounds[0] for p in turned)
    last = max(p.bounds[2] for p in turned)
    steps = np.arange(math.ceil(first) + 2, last - 2, 4.0)
    mids = np.full((len(turned), len(steps)), np.nan)
    widths = mids.copy()
    for i, p in enumerate(turned):
        for j, s in enumerate(steps):
            cut = p.intersection(shapely.LineString([(s, -200), (s, 200)]))
            if not cut.is_empty:
                mids[i, j] = (cut.bounds[1] + cut.bounds[3]) / 2
                widths[i, j] = cut.length
    offsets = np.nanmedian(mids, 1)
    with warnings.catch_warnings():
        # Past the shorter platforms' ends there is nothing to average.
        warnings.simplefilter("ignore", RuntimeWarning)
        for _ in range(5):
            curve = np.nanmean(mids - offsets[:, None], 0)
            offsets = np.nanmedian(mids - curve, 1)
    known = ~np.isnan(curve)
    points = _bent(steps[known], curve[known])

    def carried(p, q, s):
        return [s, p[1] + (p[1] - q[1]) / (p[0] - q[0]) * (s - p[0])]

    points[0] = carried(points[0], points[1], first)
    points[-1] = carried(points[-1], points[-2], last)
    placed = np.array([middle + along * p[0] + across * p[1] for p in points])
    return placed, offsets, np.nanmedian(widths, 1)


class Hall:
    """Platforms side by side along an axis that may bend."""

    @traced
    def __init__(self, platforms, tracks, level):
        self.points, offsets, widths = axis(platforms)
        self.level = level
        self.line = shapely.LineString(self.points)
        self.length = self.line.length
        self.y = None
        merged = []
        for low, high in sorted(
            [float(o - w / 2), float(o + w / 2)] for o, w in zip(offsets, widths)
        ):
            if merged and low < merged[-1][1] + 0.8:
                merged[-1][1] = max(merged[-1][1], high)
            else:
                merged.append([low, high])
        self.platforms = merged
        self._lay(self._tracks_beside(tracks))

    def _tracks_beside(self, tracks):
        """The offsets of the hall's own tracks where they pass its middle."""
        middle = np.array(self.line.interpolate(0.5, normalized=True).coords[0])
        across = _left(self.direction(self.length / 2))
        cut = shapely.LineString([middle - across * 22, middle + across * 22])
        low, high = self.platforms[0][0], self.platforms[-1][1]
        found = []
        for line, levels in tracks:
            if not line.intersects(cut):
                continue
            for point in shapely.get_parts(line.intersection(cut)):
                share = line.project(point.centroid, normalized=True)
                level = 0
                for value, between in levels:
                    if between is None or between[0] <= share <= between[1]:
                        level = value
                t = (np.array(point.centroid.coords[0]) - middle) @ across
                if (
                    self.level in (level, None)
                    and low - 4.6 < t < high + 4.6
                    and not any(a + 0.3 < t < b - 0.3 for a, b in self.platforms)
                ):
                    found.append(t)
        own = []
        for t in sorted(found):
            if not own or t - own[-1] > 2.4:
                own.append(t)
        return own

    def _lay(self, found):
        """Widens the platforms and what lies between them to what the game needs, and lays the
        tracks and the two walls."""
        mapped = [list(p) for p in self.platforms]
        platforms = self.platforms
        for p in platforms:
            lacking = max(0, PLATFORM_M - (p[1] - p[0]))
            p[0] -= lacking / 2
            p[1] += lacking / 2
        counts = []
        for i in range(len(platforms) - 1):
            a, b = mapped[i][1], mapped[i + 1][0]
            count = sum(a < t < b for t in found) or max(1, round((b - a) / 3.75))
            lacking = max(0, count * TRACK_M - (platforms[i + 1][0] - platforms[i][1]))
            for k, p in enumerate(platforms):
                shift = -lacking / 2 if k <= i else lacking / 2
                p[0] += shift
                p[1] += shift
            counts.append(count)
        tracks = []
        for i, count in enumerate(counts):
            a, b = platforms[i][1], platforms[i + 1][0]
            tracks += [a + (b - a) / count * (k + 0.5) for k in range(count)]
        low, high = platforms[0][0], platforms[-1][1]
        outer = [any(t < low for t in found), any(t > high for t in found)]
        if len(platforms) == 1 and not any(outer):
            outer = [True, True]
        self.walls = [low - 3.7 * outer[0], high + 3.7 * outer[1]]
        tracks += [low - 1.75] * outer[0] + [high + 1.75] * outer[1]
        self.tracks = sorted(tracks)

    def direction(self, s):
        a, b = (
            np.array(self.line.interpolate(v).coords[0])
            for v in (max(0, s - 0.05), min(self.length, s + 0.05))
        )
        return _unit(b - a)

    def at(self, s, t):
        """The point s metres along the axis and t to its left."""
        d = self.direction(min(max(s, 0), self.length))
        return np.array(self.line.interpolate(s).coords[0]) + _left(d) * t

    def place(self, p):
        """How far along the axis a point is, and how far to its left."""
        s = self.line.project(shapely.Point(p))
        foot = np.array(self.line.interpolate(s).coords[0])
        return s, float((np.asarray(p) - foot) @ _left(self.direction(s)))

    def _moved(self, t):
        """The axis moved t to its left, mitred at its bends."""
        legs = [_unit(v) for v in np.diff(self.points, axis=0)]
        out = []
        for i, p in enumerate(self.points):
            beside = legs[max(0, i - 1) : i + 1]
            mean = _unit(sum(beside))
            out.append(p + _left(mean) * t / max(0.5, mean @ beside[0]))
        return np.array(out)

    def band(self, low, high, start=0, end=None):
        """The ground between two offsets, over a length of the axis or all of it."""
        if start == 0 and end is None:
            ring = np.r_[self._moved(low), self._moved(high)[::-1]]
        else:
            end = self.length if end is None else end
            bends = (self.line.project(shapely.Point(p)) for p in self.points)
            at = [start, *(s for s in bends if start + 0.1 < s < end - 0.1), end]
            ring = [self.at(s, low) for s in at] + [self.at(s, high) for s in at[::-1]]
        return shapely.Polygon(ring).buffer(0)
