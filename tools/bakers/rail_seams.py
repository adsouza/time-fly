"""Take the map tiles' seams out of the present-day tracks.

The source is a web map cut into square tiles at zoom 12. Each tile's lines run on for a 64th of a
tile (about 120 m) into the tiles beside it, and each tile simplifies them on its own, so every
track is drawn twice across a seam, up to 10 m apart, and both copies stop short in the open. Cut
each tile's tracks at its own edge and bring the two sides together there.

Coordinates are whole hundred-thousandths of a degree, as in the tiles, and distances metres.
"""

import itertools
import sys
from pathlib import Path

import numpy as np

_BAKE = str(Path(__file__).resolve().parents[1] / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from rail_joins import CLASS, UNIT_M, WORD, U, V, X, Y, _near, _word

from timefly_bake.log import traced

TILES = 1 << 12
# How far a tile's lines run on past its edge, with two of its grid's steps to spare.
BUFFER = 1 / 64 + 2 / 4096
# The two sides of a seam put a track at most this far to the side, and heading the same way (as
# a cosine). A track that crosses at a slant can meet the seam much farther along it.
ASIDE_M, SLIDE_M, ALONG = 14.0, 60.0, 0.9
# What leaving a track without a partner costs, against metres between partners.
ALONE = 14.0


def _to_tiles(points):
    """Longitudes and latitudes in degrees as tile columns and rows."""
    lat = np.radians(points[..., 1])
    row = (1 - np.arcsinh(np.tan(lat)) / np.pi) / 2
    return np.stack([(points[..., 0] + 180) / 360, row], -1) * TILES


def _to_units(tile):
    """A tile corner in hundred-thousandths of a degree."""
    lat = np.degrees(np.arctan(np.sinh(np.pi * (1 - 2 * tile[..., 1] / TILES))))
    return np.stack([tile[..., 0] / TILES * 360 - 180, lat], -1) * 1e5


@traced
def tiles_of(bounds):
    """The tile each feature was cut from, by its bounds in degrees (west, south, east, north),
    in the source's order: tile by tile, down each column from the south. Not a number where a
    feature lies in the strip that two tiles share and could be from either."""
    corners = _to_tiles(bounds.reshape(-1, 2, 2))
    first = np.ceil(corners.max(1) - 1 - BUFFER)
    last = np.floor(corners.min(1) + BUFFER)
    tile = np.where((first == last).all(1)[:, None], first, np.nan)
    if (first > last).any():
        raise ValueError("a railway runs through more than one source tile")
    known = np.flatnonzero(~np.isnan(tile[:, 0]))

    def order(t):
        return t[0], -t[1]

    # A few railways have no line at all.
    for i in np.flatnonzero(np.isnan(tile[:, 0]) & ~np.isnan(first[:, 0])):
        k = np.searchsorted(known, i)
        # Between its neighbours in the source, so from one of their tiles or one in between.
        lo = order(tile[known[k - 1]]) if k else (-1, 0)
        hi = order(tile[known[k]]) if k < len(known) else (TILES, 0)
        fits = [
            t
            for t in itertools.product(
                *(np.arange(a, b + 1) for a, b in zip(first[i], last[i]))
            )
            if lo <= order(t) <= hi
        ]
        if len(fits) == 1:
            first[i] = last[i] = fits[0]
    return np.where((first == last).all(1)[:, None], first, np.nan)


def _pairs(a, b):
    """Partners across a seam, in order along it so that tracks never cross: indices into the
    rows of `a` and `b`, each (metres along the seam, way over it (across, along), class)."""
    slide = np.abs(a[:, None, 0] - b[None, :, 0])
    way = a[:, None, 1] * b[None, :, 1] + a[:, None, 2] * b[None, :, 2]
    cost = slide * (a[:, None, 1] + b[None, :, 1]) / 2
    near = (cost <= ASIDE_M) & (slide <= SLIDE_M) & (way >= ALONG)
    cost = np.where(near, cost, np.inf)
    cost = cost + 4 * (a[:, None, 3] != b[None, :, 3])
    n, m = cost.shape
    best = np.zeros((n + 1, m + 1))
    best[:, 0], best[0] = ALONE * np.arange(n + 1), ALONE * np.arange(m + 1)
    for i, j in itertools.product(range(1, n + 1), range(1, m + 1)):
        best[i, j] = min(
            best[i - 1, j - 1] + cost[i - 1, j - 1],
            best[i - 1, j] + ALONE,
            best[i, j - 1] + ALONE,
        )
    i, j = n, m
    while i and j:
        if best[i, j] == best[i - 1, j - 1] + cost[i - 1, j - 1]:
            i, j = i - 1, j - 1
            yield i, j
        elif best[i, j] == best[i - 1, j] + ALONE:
            i -= 1
        else:
            j -= 1


@traced
def _cut(edges, tile):
    """`edges` cut at their tiles' edges, and which side of its tile each end was cut at:
    0 none, 1 west, 2 east, 3 south, 4 north."""
    lo = _to_units(tile + [0, 1])
    hi = _to_units(tile + [1, 0])
    a = edges[:, [X, Y]].astype(float)
    d = edges[:, [U, V]] - a
    # Where the edge crosses each side, as a share of its length.
    with np.errstate(divide="ignore", invalid="ignore"):
        t = np.stack([(lo - a) / d, (hi - a) / d], 2)
    enter, leave = np.fmin(*np.moveaxis(t, 2, 0)), np.fmax(*np.moveaxis(t, 2, 0))
    flat = d == 0
    out = flat & ((a < lo) | (a >= hi))
    enter[flat], leave[flat] = -np.inf, np.inf
    t0, t1 = enter.max(1), leave.min(1)
    rows = np.arange(len(edges))
    sides = np.zeros((len(edges), 2), int)
    for last, (at, t) in enumerate(((enter, t0), (leave, t1))):
        axis = at.argmax(1) if not last else at.argmin(1)
        ahead = (d[rows, axis] > 0) == bool(last)
        cut = t > 0 if not last else t < 1
        sides[:, last] = np.where(cut, 1 + 2 * axis + ahead, 0)
    t0, t1 = np.maximum(t0, 0), np.minimum(t1, 1)
    keep = (t0 < t1) & ~out.any(1)
    edges, tile, sides, a, d, t0, t1 = (
        v[keep] for v in (edges, tile, sides, a, d, t0, t1)
    )
    trimmed = edges.copy()
    trimmed[:, [X, Y]] = np.rint(a + d * t0[:, None])
    trimmed[:, [U, V]] = np.rint(a + d * t1[:, None])
    trimmed[:, WORD] = _word(edges[:, WORD], np.zeros(len(edges), bool), t0, t1)
    return trimmed, sides, tile


@traced
def close(edges, tile, sites=()):
    """Today's `edges`, each from the source tile in `tile`, with every track drawn once and in
    one piece across the seams. Those near the sites stay as they are."""
    middle = (edges[:, [X, Y]] + edges[:, [U, V]]) / 2
    ours = ~np.isnan(tile[:, 0]) & ~_near(middle, sites)
    cut, sides, tile = _cut(edges[ours], tile[ours])
    which, last = np.nonzero(sides)
    side = sides[which, last]
    ends = np.where(last[:, None] == 1, cut[which][:, [U, V]], cut[which][:, [X, Y]])
    # The way over the seam: across it, and along it.
    way = (cut[which][:, [U, V]] - cut[which][:, [X, Y]]).astype(float)
    way[:, 0] *= np.cos(np.radians(ends[:, 1] * 1e-5))
    way /= np.maximum(np.hypot(*way.T), 1e-9)[:, None]
    upright = side <= 2
    way[~upright] = way[~upright, ::-1]
    way *= np.where(way[:, 0] < 0, -1, 1)[:, None]
    # Which line of the grid, and on which side of it the track lies.
    line = np.where(
        upright, tile[which, 0] + (side == 2), tile[which, 1] + (side == 3)
    ).astype(int)
    before = (side == 2) | (side == 4)
    scale = np.where(upright, 1, np.cos(np.radians(ends[:, 1] * 1e-5)))
    along = np.where(upright, ends[:, 1], ends[:, 0]) * scale * UNIT_M
    order = np.lexsort((along, line, upright))
    fresh = (
        (np.diff(line[order]) != 0)
        | (np.diff(upright[order]) != 0)
        | (np.diff(along[order]) > SLIDE_M)
    )
    row = np.column_stack([along, way, cut[which, CLASS]])
    joined = 0
    for group in np.split(order, np.flatnonzero(fresh) + 1):
        a, b = group[before[group]], group[~before[group]]
        if not len(a) or not len(b):
            continue
        for i, j in _pairs(row[a], row[b]):
            pair = [a[i], b[j]]
            point = np.rint(ends[pair].mean(0)).astype(int)
            for e in pair:
                cut[which[e], [U, V] if last[e] else [X, Y]] = point
            joined += 1
    print(
        f"{joined} tracks closed over the seams, {len(which) - 2 * joined} ends alone"
    )
    solid = (cut[:, X] != cut[:, U]) | (cut[:, Y] != cut[:, V])
    return np.concatenate([edges[~ours], cut[solid]])
