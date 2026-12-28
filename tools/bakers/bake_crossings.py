# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "scipy", "shapely>=2", "zstandard"]
# ///
"""Join the Present rail and road surveys in map space, before streaming.

Run from the repo root with unpacked railways and both pinned road sets.
First solve roads over solid embankments. Then lift open railway viaducts
above the solved road network. Use the sorted source coordinates so the game
can evaluate the final constraints before clipping in any local frame.

Road arrays contain clipped xy endpoints (1e-7 degrees), two endpoint lifts
(fifths of a metre), crossing, path, width (cm), profile flags or -1, and the
original xy endpoints. Rail arrays contain xy endpoints, two heights (m),
structure and service. A rail tile prefixes these columns with the cell ID.
"""

import argparse
import collections
from functools import lru_cache
import hashlib
import heapq
import json
import math
from pathlib import Path
import struct
import sys

import numpy as np
from scipy.spatial import cKDTree
from scipy.sparse import csr_matrix
from scipy.sparse.csgraph import dijkstra
import shapely as s
import zstandard

_ROOT = Path(__file__).resolve().parents[2]
_PKG = str(_ROOT / "packaging")
if _PKG not in sys.path:
    sys.path.insert(0, _PKG)

import modern_road_codec as codec

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "bake"))
from timefly_bake.log import configure, traced  # noqa: E402

YEAR = 2026
DATA = ROOT / "data/roads/modern"
COVER = set(np.fromfile(DATA / "coverage.bin", "<u4").tolist())
unpack = zstandard.ZstdDecompressor().decompress
ROAD_GRADE = 0.08
RAIL_GRADE = 0.05
EARTH = 5
CABLE = 8
# The class bits that mark an end as a tunnel mouth: see rail_joins.MOUTH.
TUNNEL = np.uint8(192)
MAX_ROAD_LIFT = 51  # an unsigned byte in fifths of a metre


def _frames(b):
    assert b[:4] == b"TRD1"
    n = struct.unpack_from("<I", b, 4)[0]
    o = 8 + 4 * n
    for sz in struct.unpack_from(f"<{n}I", b, 8):
        yield o + 32, o + sz, struct.unpack_from("<4i2d", b, o)
        o += sz
    assert o == len(b)


def _outside(a, b):
    """Keep only the parts of a dated road outside modern zoom-14 coverage."""

    def grid(x, y):
        return (
            (x / 1e7 + 180) * 16384 / 360,
            (1 - math.asinh(math.tan(math.radians(y / 1e7))) / math.pi) * 8192,
        )

    u, v = grid(*a), grid(*b)
    ts = [0.0, 1.0]
    for p, q in zip(u, v):
        if abs(q - p) > 8192:
            yield a, b
            return
        if int(p) != int(q):
            ts.extend(
                (k - p) / (q - p)
                for k in range(math.floor(min(p, q)) + 1, math.floor(max(p, q)) + 1)
            )
    ts.sort()
    for start, h in zip(ts, ts[1:]):
        if h <= start:
            continue
        x, y = [math.floor(p + (q - p) * ((start + h) / 2)) for p, q in zip(u, v)]
        if (x << 16 | y) not in COVER:

            def at(t):
                return (
                    a
                    if t == 0
                    else b
                    if t == 1
                    else [round(p + t * (q - p)) for p, q in zip(a, b)]
                )

            yield at(start), at(h)


def _catalog(assets):
    refs = []
    bb = []
    for d in ["modern", "historical"]:
        for fn, info in sorted(
            json.loads((ROOT / "data" / d / "packs.json").read_bytes()).items()
        ):
            if not fn.startswith(d + "-roads/"):
                continue
            path = assets / fn
            b = path.read_bytes()
            if hashlib.sha256(b).hexdigest() != info["sha256"]:
                raise ValueError(f"Road pack checksum mismatch: {fn}")
            for i, j, h in _frames(b):
                if h[4] <= YEAR < h[5]:
                    refs.append((d == "modern", path, i, j))
                    bb.append(h[:4])
    return refs, s.STRtree(s.box(*np.asarray(bb).T))


@lru_cache(128)
def _read(p):
    return p.read_bytes()


@lru_cache(1600)
def _roads(ref):
    modern, p, i, j = ref
    data = unpack(_read(p)[i:j])
    if modern:
        rows = codec.decode(data)
        profiles = codec.profiles(*codec.split_profiles(data))
    else:
        rows = json.loads(data)
        profiles = {}
    out = []
    for n, (_id, lo, hi, w, _surface, c, _uncertain, path, pts) in enumerate(rows):
        if c == 2 or w <= 0 or not lo <= YEAR < hi:
            continue
        f = -1
        hh = None
        if n in profiles:
            f, hh = profiles[n]
            w = (
                (8.5 if f & 32 else 6)
                if f & 16
                else (15.5 if f & 32 else 12)
                if f & 8
                else 8.5
            )
        lift = 0 if c != 1 else 21 if path else 32
        width = round(w * 100)
        for k, (a, b) in enumerate(zip(pts, pts[1:])):
            if a == b:
                continue
            start, r = (hh[k], hh[k + 1]) if hh is not None else (lift, lift)
            for q, z in [(a, b)] if modern else _outside(a, b):
                if q != z:
                    out.append((*q, *z, start, r, c, path, width, f, *a, *b))
    return np.array(out, dtype=np.int64).reshape(-1, 14)


def _solve(d, lengths, extra=None):
    # Shortest paths from a virtual source implement the runtime max-height
    # propagation. Each link costs the available headroom above its seed.
    # Build CSR directly to keep parallel edges from summing their costs.
    net = d[:, 6] != 3
    if extra is None and not d[:, 4:6].any():
        return np.zeros((len(d), 2))
    pts = d[:, :4].reshape(-1, 2)
    keys = (pts[:, 0].astype(np.int64) << 32) | (pts[:, 1] & 0xFFFFFFFF)
    us, ix = np.unique(keys, return_inverse=True)
    ix = ix.reshape(-1, 2)
    N = len(us)
    seed = np.zeros(N)
    np.maximum.at(seed, ix.ravel(), d[:, 4:6].ravel() / 5)
    if extra is not None:
        np.maximum.at(seed, ix.ravel(), extra.ravel())
    src = np.flatnonzero(seed)
    a, b = ix[net].T
    row = np.r_[a, b, np.full(len(src), N)]
    col = np.r_[b, a, src]
    weight = np.r_[
        lengths[net] * ROAD_GRADE, lengths[net] * ROAD_GRADE, MAX_ROAD_LIFT - seed[src]
    ]
    order = np.argsort(row, kind="stable")
    mat = csr_matrix(
        (
            weight[order],
            col[order],
            np.r_[0, np.cumsum(np.bincount(row, minlength=N + 1))],
        ),
        shape=(N + 1, N + 1),
    )
    lifts = np.maximum(
        0, MAX_ROAD_LIFT - dijkstra(mat, directed=True, indices=N, limit=MAX_ROAD_LIFT)
    )
    h = lifts[ix]
    h[~net] = 0
    return h


def _cables():
    b = (ROOT / "data/railways/cable.bin").read_bytes()
    k = 0
    seen = set()
    cells = collections.defaultdict(list)
    while k < len(b):
        _id, _start, kind, n, m = struct.unpack_from("<IHBHH", b, k)
        k += 11
        for sz in (n, m):
            if not sz:
                continue
            pts = list(struct.iter_unpack("<iiB", b[k : k + 9 * sz]))
            k += 9 * sz
            samples = [(pts[0][1], pts[0][0])]
            height = [0]
            ds = [0]
            spans = [0]
            for (y, x, _), (v, u, span) in zip(pts, pts[1:]):
                length = (
                    math.hypot((u - x) * math.cos(math.radians(y * 1e-7)), v - y)
                    * 0.0111195
                )
                count = math.ceil(length / 6)
                for i in range(1, count + 1):
                    samples.append((x + (u - x) * i / count, y + (v - y) * i / count))
                    height.append(
                        min(8, height[-1] + length / count * 0.1) if span == 1 else 0
                    )
                    ds.append(length / count)
                    spans.append(span)
            height[-1] = 0
            for i in range(len(height) - 1, 0, -1):
                height[i - 1] = min(height[i - 1], height[i] + ds[i] * 0.1)
            for i, (a, z) in enumerate(zip(samples, samples[1:])):
                key = tuple(sorted((a, z)))
                if spans[i + 1] == 255 or ds[i + 1] < 0.01 or key in seen:
                    continue
                seen.add(key)
                x, y = math.floor(a[0] / 1e6) + 1800, math.floor(a[1] / 1e6) + 900
                cells[y // 50 * 72 + x // 50].append(
                    [
                        (y % 50) * 50 + x % 50,
                        *a,
                        *z,
                        height[i],
                        height[i + 1],
                        8,
                        20 + kind,
                    ]
                )
    return cells


def _classes():
    b = (ROOT / "data/railways/traffic.bin").read_bytes()
    res = {}
    i = 0
    while i < len(b):
        h, n = struct.unpack_from("<32sI", b, i)
        i += 36
        res[h] = b[i : i + n]
        i += n
    return res


def _rail_tiles(assets):
    from check_railways import check

    check(assets / "railways")
    traffic = _classes()
    cable = _cables()
    for t, used in enumerate((assets / "railways/index.bin").read_bytes()):
        out = []
        if used:
            b = (assets / "railways" / f"{t}.rail").read_bytes()
            raw = np.frombuffer(b, "<i2", offset=10004).reshape(-1, 6)
            ids = np.repeat(
                np.arange(2500), np.diff(np.frombuffer(b, "<u4", count=2501)) // 12
            )
            h = hashlib.sha256(b).digest()
            c = (
                np.frombuffer(unpack(traffic[h]), "u1")
                if h in traffic
                else np.zeros(len(raw), "u1")
            )
            active = raw[:, 4] == 0
            e = raw[active].astype(np.int64)
            ids = ids[active]
            c = c[active] & ~TUNNEL
            word = e[:, 5] & 65535
            style = word >> 12
            hh = np.array([(word >> 6) & 63, word & 63]).T * 0.5
            hh[style == 0] = 0
            hh[c == 9] = np.maximum(8, hh[c == 9])
            x = (t % 72 * 50 + ids % 50 - 1800) * 1000000
            y = (t // 72 * 50 + ids // 50 - 900) * 1000000
            xy = e[:, :4] * 100 + np.stack([x, y, x, y], 1)

            out.append(np.c_[ids, xy, hh, style, c])
        if cable[t]:
            out.append(np.array(cable[t]))
        if out:
            r = np.concatenate(out)
            yield r[np.argsort(r[:, 0])]


# Store a grade cone's centre as a fraction of the original, unclipped edge.
# Round lifts up to centimetres. Both loaders use the exact same map keys.
STEPS = 65535


def _pin(pins, key, t, height):
    station = min(STEPS, max(0, round(t * STEPS)))
    pins[key][station] = max(pins[key].get(station, 0), math.ceil(height * 100))


def _floor_at(pins, t, length, grade):
    return max(
        (h * 0.01 - grade * length * abs(t - i / STEPS) for i, h in pins.items()),
        default=0.0,
    )


def _write(path, pins):
    with path.open("wb") as f:
        for edge, values in sorted(pins.items()):
            for station, h in sorted(values.items()):
                f.write(struct.pack("<4iHH", *edge, station, h))


def _crossings(rail, road):
    # Local equirectangular coordinates, in metres. Parallel alignments
    # (including shared decks) and tunnels aren't grade-separated crossings.
    a, b = rail[:, :2], rail[:, 2:4]
    c, d = road[:, :2], road[:, 2:4]
    i, j = s.STRtree(s.linestrings(np.stack([c, d], axis=1))).query(
        s.linestrings(np.stack([a, b], axis=1)), predicate="intersects"
    )
    u = b[i] - a[i]
    v = d[j] - c[j]
    w = c[j] - a[i]

    def cross(x, y):
        return x[:, 0] * y[:, 1] - x[:, 1] * y[:, 0]

    det = cross(u, v)
    sine = abs(det) / (np.linalg.norm(u, axis=1) * np.linalg.norm(v, axis=1))
    keep = sine >= math.sin(math.radians(15))
    return zip(
        i[keep],
        j[keep],
        cross(w, v)[keep] / det[keep],
        cross(w, u)[keep] / det[keep],
        sine[keep],
    )


def _road_level(row, h, length, t):
    a, b = h
    if row[9] < 0 and row[6] == 1:
        return (1 - t) * a + t * b
    return max(
        0.0,
        a - ROAD_GRADE * t * length,
        b - ROAD_GRADE * (1 - t) * length,
        ((1 - t) * row[4] + t * row[5]) * 0.2,
    )


def _roads_in_cell(r, refs, tree):
    pts = r[:, :4].reshape(-1, 2)
    lo, hi = pts.min(0), pts.max(0)
    origin = (lo + hi) * 0.5
    scale = np.array([math.cos(math.radians(origin[1] * 1e-7)), 1]) * 0.0111195
    # All 51 m profiles decay within 638 m of road, including across pack seams.
    margin = 750 / scale
    idx = tree.query(s.box(*(lo - margin), *(hi + margin)))
    if not len(idx):
        return
    d = np.concatenate([_roads(refs[k]) for k in idx])
    if not len(d):
        return

    def project(x):
        return ((x[:, :4].reshape(-1, 2) - origin) * scale).reshape(-1, 4)

    xy = project(d)
    tracks = project(r)
    corners = tracks.reshape(-1, 2)
    hit = np.flatnonzero(
        (
            (np.minimum(xy[:, :2], xy[:, 2:]) <= corners.max(0))
            & (np.maximum(xy[:, :2], xy[:, 2:]) >= corners.min(0))
        ).all(1)
    )
    candidates = [
        (i, hit[j], t, u, sine) for i, j, t, u, sine in _crossings(tracks, xy[hit])
    ]
    if not candidates:
        return
    length = np.linalg.norm(xy[:, 2:] - xy[:, :2], axis=1)
    # Retain only the connected halo for subsequent solves. Starting a 51 m
    # wave at each crossing endpoint bounds all possible incoming influences.
    starts = [j for _, j, *_ in candidates]
    seeds = np.zeros((len(d), 2))
    seeds[starts] = MAX_ROAD_LIFT
    flat = d.copy()
    flat[:, 4:6] = 0
    keep = (_solve(flat, length, seeds) > 0).any(1)
    keep[starts] = True
    index = keep.cumsum() - 1
    return (
        d[keep],
        length[keep],
        [(i, index[j], t, u, w) for i, j, t, u, w in candidates],
        scale,
    )


def _levels(d, length, scale, road_pins, xs):
    # A dated edge may be clipped at modern coverage. Use the original
    # station for its key, but propagate through the surviving portion only.
    extra = np.zeros((len(d), 2))
    for k in np.flatnonzero(np.isin(d[:, 10], xs, kind="sort")):
        pins = road_pins.get(tuple(d[k, 10:]))
        if not pins:
            continue
        for end in range(2):
            p = d[k, end * 2 : end * 2 + 2]
            full = np.linalg.norm((d[k, 12:] - d[k, 10:12]) * scale)
            t = np.linalg.norm((p - d[k, 10:12]) * scale) / full
            extra[k, end] = _floor_at(pins, t, full, ROAD_GRADE)
    return _solve(d, length, extra)


def _constraints(r, context, road_pins, rail_pins, xs, above, checks):
    d, length, pairs, scale = context
    h = _solve(d, length) if not len(xs) else _levels(d, length, scale, road_pins, xs)
    for i, j, t, u, sine in pairs:
        row = d[j]
        if row[6] == 3:
            continue
        rail = r[i, 4] * (1 - t) + r[i, 5] * t
        if rail <= 0 and rail_pins is None:
            continue
        road = _road_level(row, h[j], length[j], u)
        key = tuple(row[10:])
        full = np.linalg.norm((row[12:] - row[10:12]) * scale)
        along = (np.linalg.norm((row[:2] - row[10:12]) * scale) + u * length[j]) / full
        if len(xs) and key in road_pins:
            road = max(road, _floor_at(road_pins[key], along, full, ROAD_GRADE))
        if road <= 0:
            continue
        # Leave a span for train roofs, structure depth and panel interpolation.
        # Extend the clearance through the full oblique overlap on both routes.
        margin = (2.2 + row[8] / 200) / sine
        track = tuple(map(int, r[i, :4]))
        if rail_pins is None:
            if r[i, 6] in (EARTH, CABLE) or (not len(xs) and road >= rail + 2):
                above.add((key, track))
                needed = rail + 7.5 + (ROAD_GRADE + RAIL_GRADE) * margin
                if road < needed:
                    _pin(road_pins, key, along, needed)
        elif r[i, 6] != CABLE:
            needed = road + 7 + (ROAD_GRADE + RAIL_GRADE) * margin
            if (
                rail > 0
                and (key, track) not in above
                and r[i, 6] != EARTH
                and rail < needed
            ):
                _pin(rail_pins, track, t, needed)
            elif rail < needed:
                checks[track].append((t, road - 6.5, needed, rail))


def _resolve(cells, tiles, out):
    road_pins = collections.defaultdict(dict)
    rail_pins = collections.defaultdict(dict)
    above = set()
    checks = collections.defaultdict(list)
    # A rising approach can itself encounter another embankment. Revisit
    # until no crossing adds a constraint. Freeze the original open-deck
    # order on the first pass, before adjacent roads are raised.
    while True:
        xs = np.array(sorted({key[0] for key in road_pins}))
        prior = sum(sum(p.values()) for p in road_pins.values())
        for r, context in cells:
            if r[:, 4:6].any():
                _constraints(r, context, road_pins, None, xs, above, checks)
        if sum(sum(p.values()) for p in road_pins.values()) == prior:
            break
    for r, context in cells:
        _constraints(r, context, road_pins, rail_pins, xs, above, checks)
    _spread(tiles, rail_pins, checks)
    _write(out / "road-clearance.bin", road_pins)
    _write(out / "rail-clearance.bin", rail_pins)
    return len(road_pins), len(rail_pins)


@traced
def bake(assets, out):
    refs, tree = _catalog(assets)
    tiles = list(_rail_tiles(assets))

    # Include initially flat track within reach of a new approach, even in
    # neighbouring cells. A 51 m rise decays in 1,020 m at 5 percent.
    def sphere(points):
        lon, lat = np.radians(points * 1e-7).T
        return (
            6371000
            * np.c_[np.cos(lat) * np.cos(lon), np.cos(lat) * np.sin(lon), np.sin(lat)]
        )

    summits = np.concatenate([t[t[:, 5:7].max(1) > 0, 1:5] for t in tiles])
    nearby = cKDTree(sphere(summits.reshape(-1, 2)))
    cells = []
    for tile in tiles:
        distances, _ = nearby.query(
            sphere(tile[:, 1:5].reshape(-1, 2)), distance_upper_bound=1100
        )
        tile = tile[np.isfinite(distances.reshape(-1, 2)).any(1)]
        for cell in np.split(tile, np.flatnonzero(np.diff(tile[:, 0])) + 1):
            r = cell[:, 1:]
            r = r[np.any(r[:, :2] != r[:, 2:4], axis=1)]
            if not len(r):
                continue
            context = _roads_in_cell(r, refs, tree)
            if context:
                cells.append((r, context))
    _read.cache_clear()
    _roads.cache_clear()
    print(f"Matched {len(cells)} rail cells to roads")
    road_count, rail_count = _resolve(cells, tiles, out)
    print(f"Adjusted {road_count} road edges and {rail_count} rail edges")


def _spread(tiles, pins, checks):
    """Continue ramps across tiles, including onto the ground beyond the original slope.

    Road heights are fixed now. If a rising approach would cut through another
    bridge, carry the train above that bridge too. Each crossing adds at most
    one further constraint, so loops cannot keep raising each other.
    """
    edges = np.concatenate([tile[tile[:, 7] != CABLE, 1:7] for tile in tiles])
    length = (
        np.hypot(
            (edges[:, 2] - edges[:, 0])
            * np.cos(np.radians((edges[:, 1] + edges[:, 3]) * 5e-8)),
            edges[:, 3] - edges[:, 1],
        )
        * 0.0111195
    )
    # A compact adjacency index for 8 million endpoints. Include the original
    # height so two decks at the same map coordinate remain independent.
    x, y = edges[:, :4].reshape(-1, 2).astype(np.int64).T
    keys = (x // 100 * 20_000_000 + y // 100) * 64 + np.rint(
        edges[:, 4:6].reshape(-1) * 2
    ).astype(np.int64)
    order = np.argsort(keys)
    sorted_keys = keys[order]
    pending = []

    def seed(i, t, h):
        for side in (0, 1):
            level = h - RAIL_GRADE * length[i] * abs(t - side)
            if level > edges[i, 4 + side]:
                heapq.heappush(pending, (-level, keys[i * 2 + side]))

    def resolve_edge(i, k):
        # A new constraint can reach the next bridge inside one long chord,
        # even when it never reaches an endpoint.
        pending_checks = list(checks.get(k, ()))
        while pending_checks:
            for item in pending_checks:
                u, limit, needed, base = item
                if (
                    max(limit, base)
                    < _floor_at(pins[k], u, length[i], RAIL_GRADE)
                    < needed
                ):
                    _pin(pins, k, u, needed)
                    seed(i, u, needed)
                    pending_checks.remove(item)
                    break
            else:
                break

    for i in np.flatnonzero(
        np.isin(edges[:, 0].astype(np.int64), list({k[0] for k in pins}), kind="sort")
    ):
        k = tuple(map(int, edges[i, :4]))
        if k not in pins:
            continue
        resolve_edge(i, k)
        for station, height in pins[k].items():
            seed(i, station / STEPS, height * 0.01)
    best = {}
    while pending:
        neg, p = heapq.heappop(pending)
        if best.get(p, 0) >= -neg:
            continue
        best[p] = -neg
        for j in order[
            np.searchsorted(sorted_keys, p) : np.searchsorted(
                sorted_keys, p, side="right"
            )
        ]:
            i, t = divmod(int(j), 2)
            k = tuple(map(int, edges[i, :4]))
            _pin(pins, k, t, -neg)
            height = -neg - length[i] * RAIL_GRADE
            if height > edges[i, 5 - t]:
                heapq.heappush(pending, (-height, keys[j ^ 1]))
            resolve_edge(i, k)


if __name__ == "__main__":
    configure(None)
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("assets", type=Path)
    args = parser.parse_args()
    bake(args.assets, DATA)
