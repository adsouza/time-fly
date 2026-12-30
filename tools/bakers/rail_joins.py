"""Join railway tracks where the source breaks them, so that trains can run on.

The present-day tracks were drawn for a small-scale map (zoom 10). Short pieces are missing,
tracks shift by up to 10 m and curves become corners (rail_seams.py closes the seams first). A
train follows tracks that share an end, so it would reach the end of its line at each break.
Tracks that end because they go into a tunnel are marked instead, and stay as they are.

Coordinates are whole hundred-thousandths of a degree, as in the tiles, and distances metres.
"""

import sys
from pathlib import Path

import numpy as np
import shapely

_BAKE = str(Path(__file__).resolve().parents[1] / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
import itertools

from timefly_bake.log import traced

UNIT_M = 1.112
# The sharpest turn (as a cosine) a train takes at a joint: match
# timefly_railways::traffic::route. Where only two tracks meet there is no
# other way to go, so a corner is a curve that lost its points.
SWITCH, CORNER = 0.82, 0.3
# How far ahead a broken track looks for the next, and how much farther ahead than to
# the side: a train changes track no more sharply than this.
AHEAD_M, SLANT = 90.0, 2.5
# No train hurries a siding's switch, but one this gentle looks like one.
SIDING_SLANT = 6.0
# A track that ends this close to another lies on it.
SAME_M = 1.2
# A joint leads onto at least this much track.
ONWARD_M = 40.0
# Corners sharper than this (as a cosine) are rounded, this far to each side at most.
ROUND, ROUND_M = 0.9, 70.0
# How far a track may end from the tunnel it runs into, and how well (as a cosine) the two line
# up: the sources round the same point differently, and stop at different ends of a portal.
MOUTH_M, STRAIGHT = 12.0, 0.7

X, Y, U, V, START, WORD, CLASS = range(7)

# The end of what still stands.
PRESENT = 2026
# An edge that runs into a tunnel at its first end, and at its last: match
# timefly_core::transport::stock::{MOUTH_FIRST, MOUTH_LAST}, on top of the traffic class.
MOUTH = np.array([64, 128])
_PLAIN = ~MOUTH.sum()


def _network(kind):
    """The tracks a train can share: match timefly_railways::traffic::route::network. Zero where
    no train runs."""
    shared = np.where(np.isin(kind & 15, (1, 3, 4)), 1, kind & 15) | (kind & 48)
    return np.where(kind & 15, shared, 0)


def _leads(net, onto):
    """Whether a train goes on from one network's track to the other's. A high-speed train carries
    on over ordinary track where its own line ends."""
    return (net == onto) | ((net == 2) & (onto == 1))


def _level(word, dated, last):
    """The surveyed height at an edge's end, in half metres."""
    height = np.where(last, word & 63, (word >> 6) & 63)
    return np.where(dated, 0, height)


class _Ends:
    """Both ends of every edge in a network, by default those that trains use, and the pairs that
    meet."""

    def __init__(self, edges, net=None):
        net = _network(edges[:, CLASS]) if net is None else net
        used = np.flatnonzero(net)
        self.edge = np.repeat(used, 2)
        self.last = np.tile([False, True], len(used))
        e = edges[self.edge]
        self.at = np.where(self.last[:, None], e[:, [U, V]], e[:, [X, Y]])
        away = np.where(self.last[:, None], e[:, [X, Y]], e[:, [U, V]])
        self.scale = np.cos(np.radians(self.at[:, 1] * 1e-5))
        # The way a train leaves the edge here.
        d = (self.at - away).astype(float)
        d[:, 0] *= self.scale
        self.length = np.hypot(*d.T)
        self.out = d / self.length[:, None]
        self.length *= UNIT_M
        self.net = net[self.edge]
        self.dated = e[:, START] != 0
        self.years = np.where(self.dated[:, None], e[:, [START, WORD]], [0, 1])
        self.level = _level(e[:, WORD], self.dated, self.last)
        self.mouth = e[:, CLASS] & MOUTH[self.last.astype(int)] != 0

    def pairs(self):
        """Every ordered pair of ends at one point, of tracks a train can go between."""
        key = (self.at[:, 0].astype(np.int64) << 32) + self.at[:, 1]
        order = np.argsort(key, kind="stable")
        _, first, size = np.unique(key[order], return_index=True, return_counts=True)
        group = np.repeat(np.arange(len(first)), size)
        m = np.repeat(np.arange(len(order)), size[group])
        start = np.repeat(np.cumsum(size[group]) - size[group], size[group])
        n = first[group][m] + np.arange(len(m)) - start
        apart = m != n
        m, n = order[m[apart]], order[n[apart]]
        meet = (
            _leads(self.net[m], self.net[n])
            & (self.years[m, 0] < self.years[n, 1])
            & (self.years[n, 0] < self.years[m, 1])
            & (np.abs(self.level[m] - self.level[n]) <= 2)
        )
        return m[meet], n[meet]

    def turn(self, m, n):
        return -np.sum(self.out[m] * self.out[n], axis=1)

    def dead(self):
        """Ends no track or tunnel leads on from, and the years of each without one."""
        m, n = self.pairs()
        alone = np.bincount(m, minlength=len(self.edge)) == 1
        on = self.turn(m, n) >= np.where(alone[m] & alone[n], CORNER, SWITCH)
        m, n = m[on], n[on]
        years = self.years.copy()
        # The years before the first track that leads on, else those after the last.
        lo = np.full(len(years), 1 << 30)
        hi = np.zeros(len(years), int)
        np.minimum.at(lo, m, self.years[n, 0])
        np.maximum.at(hi, m, self.years[n, 1])
        some = hi > 0
        before = some & (lo > years[:, 0])
        years[before, 1] = np.minimum(lo, years[:, 1])[before]
        after = some & ~before
        years[after, 0] = np.maximum(hi, years[:, 0])[after]
        ends = np.flatnonzero((years[:, 0] < years[:, 1]) & ~self.mouth)
        return ends, years[ends], some


def _near(at, sites):
    """Which points lie by one of the sites."""
    near = np.zeros(len(at), bool)
    scale = np.cos(np.radians(at[:, 1] * 1e-5))
    for lon, lat, radius in sites:
        d = np.hypot((at[:, 0] - lon * 1e5) * scale, at[:, 1] - lat * 1e5)
        near |= d * UNIT_M < radius
    return near


@traced
def mark(edges, mouths):
    """`edges` with a mark on each end that runs into one of the tunnels. Each mouth is its
    longitude and latitude, the way in (east, north) and the tunnel's years (0 and 1 today)."""
    ends = _Ends(edges)
    dead, years, _ = ends.dead()
    at, way, span = mouths[:, :2], mouths[:, 2:4], mouths[:, 4:]
    tree = shapely.STRtree(shapely.points(at))
    # The query is in raw degrees, so ask for enough of the longitude and then measure.
    reach = MOUTH_M / UNIT_M
    pad = np.stack([reach / ends.scale[dead], np.full(len(dead), reach)], 1)
    p = ends.at[dead]
    k, t = tree.query(shapely.box(*np.concatenate([p - pad, p + pad], 1).T))
    d = at[t] - p[k]
    d[:, 0] *= ends.scale[dead[k]]
    # The track has to lead nowhere else in all its years, and the tunnel to be there for most.
    own, span = (np.minimum(v, PRESENT + 1) for v in (ends.years[dead[k]], span[t]))
    held = np.minimum(own[:, 1], span[:, 1]) - np.maximum(own[:, 0], span[:, 0])
    good = (
        (np.hypot(*d.T) <= reach)
        & (np.sum(ends.out[dead[k]] * way[t], 1) > STRAIGHT)
        & (years[k] == ends.years[dead[k]]).all(1)
        & (2 * held > own[:, 1] - own[:, 0])
    )
    into = np.unique(dead[k[good]])
    edges = edges.copy()
    # An edge can run into a tunnel at both ends.
    np.bitwise_or.at(
        edges[:, CLASS], ends.edge[into], MOUTH[ends.last[into].astype(int)]
    )
    return edges


def _targets(ends, dead, years, some, edges, slant):
    """For each dead end that has one, the place on another track to go on to:
    (index into `dead`, edge, how far along it, how far away)."""
    rows = ends.edge[::2]
    e = edges[rows]
    tree = shapely.STRtree(shapely.linestrings(e[:, :4].reshape(-1, 2, 2)))
    reach = AHEAD_M / UNIT_M
    p, h, scale = ends.at[dead], ends.out[dead], ends.scale[dead]
    # A box round the track ahead.
    far = p + h * reach / np.stack([scale, np.ones_like(scale)], 1)
    pad = np.stack([20 / scale, np.full_like(scale, 20)], 1)
    box = np.concatenate([np.minimum(p, far) - pad, np.maximum(p, far) + pad], 1)
    k, t = tree.query(shapely.box(*box.T))
    same = rows[t] != ends.edge[dead[k]]
    k, t = k[same], t[same]
    # The other track in metres ahead of the end and to its side.
    d = (e[t, :4].reshape(-1, 2, 2) - p[k][:, None]) * 1.0
    d[..., 0] *= scale[k][:, None]
    d *= UNIT_M
    ahead = d[..., 0] * h[k, None, 0] + d[..., 1] * h[k, None, 1]
    side = d[..., 1] * h[k, None, 0] - d[..., 0] * h[k, None, 1]
    run, slip = ahead[:, 1] - ahead[:, 0], side[:, 1] - side[:, 0]
    length = np.hypot(run, slip)
    dated = e[t, START] != 0
    span = np.where(dated[:, None], e[t][:, [START, WORD]], [0, 1])
    good = (
        _leads(ends.net[dead[k]], ends.net[2 * t])
        & (dated == ends.dated[dead[k]])
        & (np.abs(run) >= SWITCH * length)
        & (span[:, 0] < years[k, 1])
        & (years[k, 0] < span[:, 1])
    )
    k, t, ahead, side, run, slip, length, dated = (
        v[good] for v in (k, t, ahead, side, run, slip, length, dated)
    )
    # Along the other track, the first place far enough ahead for its distance to the side.
    slope = slip / run
    level0 = side[:, 0] - slope * ahead[:, 0]
    beside = np.abs(level0) <= SAME_M
    with np.errstate(divide="ignore", invalid="ignore"):
        first = np.maximum(
            np.where(1 - slant * slope > 0, slant * level0 / (1 - slant * slope), 1e9),
            np.where(1 + slant * slope > 0, -slant * level0 / (1 + slant * slope), 1e9),
        )
    lo, hi = ahead.min(1), ahead.max(1)
    first = np.maximum(np.where(beside, 0, first), lo)
    u = (first - ahead[:, 0]) / run
    # Snap to an end of the other track rather than cut a scrap off it.
    room = np.abs(first - lo) < 3
    u = np.where(room, np.round(np.clip(u, 0, 1)), u)
    first = ahead[:, 0] + u * run
    aside = side[:, 0] + u * slip
    gap = np.hypot(first, aside)
    along = np.sign(run)
    cos_there = np.where(
        gap > SAME_M,
        (first * run + aside * slip) * along / np.maximum(gap * length, 1e-9),
        np.abs(run) / length,
    )
    height = np.where(
        dated,
        0,
        ((e[t, WORD] >> 6) & 63) * (1 - u) + (e[t, WORD] & 63) * u,
    )
    # What lies past the joint: the rest of this track, and whatever its end leads on to.
    onward = np.where(run > 0, 1 - u, u) * length
    at_end = 2 * t + (run > 0)
    good = (
        (first <= hi + 0.01)
        & (first >= -0.5)
        & (gap <= AHEAD_M)
        & (cos_there >= 0.86)
        & ((gap <= SAME_M) | (gap * SWITCH <= np.maximum(first, 0) + 0.6))
        & (np.abs(height - ends.level[dead[k]]) <= 2)
        & (onward + 100 * some[at_end] >= ONWARD_M)
    )
    score = gap + 3 * np.abs(aside) + np.where(some[at_end], 0, 30)
    k, t, u, gap, score = k[good], t[good], u[good], gap[good], score[good]
    order = np.lexsort((rows[t], score, k))
    k, t, u, gap = k[order], t[order], u[order], gap[order]
    first = np.unique(k, return_index=True)[1]
    return k[first], rows[t[first]], u[first], gap[first]


def _word(word, dated, t0, t1):
    """The part `t0`..`t1` of an edge's survey word: its style and heights. A date stays."""
    a, b = (word >> 6) & 63, word & 63
    at = [np.rint(a + (b - a) * t).astype(int) for t in (t0, t1)]
    return np.where(dated, word, (word >> 12 << 12) | at[0] << 6 | at[1])


def _split(edges, cuts):
    """`edges` cut at each (edge, how far along, point)."""
    which, along, point = cuts
    if not len(which):
        return edges
    order = np.lexsort((along, which))
    which, along, point = which[order], along[order], point[order]
    keep = np.ones(len(edges), bool)
    keep[which] = False
    whole = edges[which]
    fresh = np.ones(len(which), bool)
    fresh[1:] = which[1:] != which[:-1]
    ending = np.append(fresh[1:], True)
    lead = whole.copy()
    lead[:, [U, V]] = point
    before = np.where(fresh, 0, np.roll(along, 1))
    lead[~fresh, X], lead[~fresh, Y] = np.roll(point, 1, 0)[~fresh].T
    dated = whole[:, START] != 0
    lead[:, WORD] = _word(whole[:, WORD], dated, before, along)
    tail = whole[ending].copy()
    tail[:, [X, Y]] = point[ending]
    tail[:, WORD] = _word(whole[ending, WORD], dated[ending], along[ending], 1.0)
    # Only the outer pieces reach a tunnel.
    lead[:, CLASS] &= np.where(fresh, ~MOUTH[1], _PLAIN)
    tail[:, CLASS] &= ~MOUTH[0]
    return np.concatenate([edges[keep], lead, tail])


@traced
def unique(edges):
    """`edges` without the ones drawn twice: a second copy looks like a junction."""
    flip = (edges[:, X] > edges[:, U]) | (
        (edges[:, X] == edges[:, U]) & (edges[:, Y] > edges[:, V])
    )
    key = edges.copy()
    key[flip] = edges[flip][:, [U, V, X, Y, START, WORD, CLASS]]
    today = flip & (edges[:, START] == 0)
    word = edges[today, WORD]
    key[today, WORD] = word >> 12 << 12 | (word & 63) << 6 | (word >> 6) & 63
    order = np.lexsort(key.T)
    fresh = np.append(True, (np.diff(key[order], axis=0) != 0).any(1))
    return edges[np.sort(order[fresh])]


def _solid(edges):
    """The edges that go anywhere: the tiles round to a hundred-thousandth of a degree."""
    return edges[(edges[:, X] != edges[:, U]) | (edges[:, Y] != edges[:, V])]


@traced
def join(edges, sites=(), sidings=None):
    """`edges` with a joint from each broken track to the next, where there is one. With
    `sidings`, a mask of edges that no train uses, tie the loose ends of those alone, to each
    other or to a railway."""
    net, slant = None, SLANT
    if sidings is not None:
        railway = np.isin(edges[:, CLASS] & 15, range(1, 6))
        net, slant = (sidings | railway).astype(int), SIDING_SLANT
    ends = _Ends(edges, net)
    dead, years, some = ends.dead()
    clear = ~_near(ends.at[dead], sites)
    if sidings is not None:
        clear &= sidings[ends.edge[dead]]
    dead, years = dead[clear], years[clear]
    k, target, u, gap = _targets(ends, dead, years, some, edges, slant)
    ours, years = dead[k], years[k]
    e = edges[target]
    point = np.rint(e[:, [X, Y]] + (e[:, [U, V]] - e[:, [X, Y]]) * u[:, None]).astype(
        int
    )
    # Where the tracks lie on each other the joint is the end itself.
    on = gap <= SAME_M
    point[on & (u > 0) & (u < 1)] = ends.at[ours][on & (u > 0) & (u < 1)]
    link = edges[ends.edge[ours]].copy()
    link[:, CLASS] &= _PLAIN
    link[:, [X, Y]] = ends.at[ours]
    link[:, [U, V]] = point
    dated = link[:, START] != 0
    link[dated, START] = np.maximum(years[:, 0], e[:, START])[dated]
    link[dated, WORD] = np.minimum(years[:, 1], e[:, WORD])[dated]
    there = np.rint(((e[:, WORD] >> 6) & 63) * (1 - u) + (e[:, WORD] & 63) * u).astype(
        int
    )
    here = ends.level[ours]
    style = np.maximum(link[:, WORD] >> 12, np.where(there > 0, e[:, WORD] >> 12, 0))
    word = style << 12 | here << 6 | there
    link[~dated, WORD] = word[~dated]
    inside = (u > 0) & (u < 1)
    cut = _split(edges, (target[inside], u[inside], point[inside]))
    # Two broken tracks can each lead to the other.
    return unique(_solid(np.concatenate([cut, link])))


@traced
def smooth(edges, sites=()):
    """`edges` with each corner between two tracks on the ground rounded into a curve."""
    ends = _Ends(edges)
    m, n = ends.pairs()
    # Every edge counts here: a siding that leaves from a corner holds it in place.
    every = np.concatenate([edges[:, [X, Y]], edges[:, [U, V]]]).astype(np.int64)
    keys, count = np.unique((every[:, 0] << 32) + every[:, 1], return_counts=True)
    at = ends.at.astype(np.int64)
    size = count[np.searchsorted(keys, (at[:, 0] << 32) + at[:, 1])]
    turn = ends.turn(m, n)
    e, f = edges[ends.edge[m]], edges[ends.edge[n]]
    flat = np.where(ends.dated, 0, edges[ends.edge, WORD] & 0xFFF) == 0
    corner = (
        (ends.edge[m] < ends.edge[n])
        & (size[m] == 2)
        & (turn < ROUND)
        & (turn >= CORNER)
        & flat[m]
        & flat[n]
        & (e[:, START] == f[:, START])
        & (e[:, WORD] == f[:, WORD])
        & (e[:, CLASS] & _PLAIN == f[:, CLASS] & _PLAIN)
    )
    corner[corner] = ~_near(ends.at[m[corner]], sites)
    m, n, turn = m[corner], n[corner], turn[corner]
    trim = np.minimum(ROUND_M, 0.45 * np.minimum(ends.length[m], ends.length[n]))
    m, n, turn, trim = (v[trim >= 8] for v in (m, n, turn, trim))
    metre = np.stack([1 / ends.scale[m], np.ones(len(m))], 1) / UNIT_M
    p = ends.at[m].astype(float)
    a = p - ends.out[m] * trim[:, None] * metre
    b = p - ends.out[n] * trim[:, None] * metre
    edges = edges.copy()
    for end, q in ((m, a), (n, b)):
        q = np.rint(q).astype(int)
        for last, cols in ((False, (X, Y)), (True, (U, V))):
            pick = ends.last[end] == last
            edges[ends.edge[end[pick]], cols[0]] = q[pick, 0]
            edges[ends.edge[end[pick]], cols[1]] = q[pick, 1]
    arcs = []
    # One piece for each 15 degrees, or each 8 m where the curve is shorter.
    angle = np.degrees(np.arccos(turn))
    pieces = np.clip(
        np.minimum(np.ceil(angle / 15), np.floor(2 * trim / 8)), 2, 6
    ).astype(int)
    for count in range(2, 7):
        s = pieces == count
        points = [
            np.rint((1 - t) ** 2 * a[s] + 2 * t * (1 - t) * p[s] + t * t * b[s]).astype(
                int
            )
            for t in np.linspace(0, 1, count + 1)
        ]
        for q, r in itertools.pairwise(points):
            arc = edges[ends.edge[m[s]]].copy()
            arc[:, CLASS] &= _PLAIN
            arc[:, [X, Y]], arc[:, [U, V]] = q, r
            arcs.append(arc)
    return _solid(np.concatenate([edges, *arcs]))
