"""Trace the past river courses of data/hydrology/rivers_past.json over ETOPO 2022.

Each course is the least-cost path over ETOPO 2022 60 arc-second cells through its cited
waypoints, in order; a ``"straight"`` course instead joins its waypoints in straight lines, for
a bed whose low ground is not its course (the Yellow River's abandoned bed is a levee ridge, its
waypoints a few km apart along the bed as mapped today). A step costs its length times (1 + 2 * h), where h is the cell's height
(m) above the lowest cell within RELIEF_CELLS of it, so the path keeps to the low ground of a
dry bed or a flood channel without following the regional slope.

The least-cost path runs along the 60" grid, in straight runs and 45-degree bends, which the
game drew as a ruler-straight river with sharp corners (Harappa, 2026-12-04). So the path is
resampled every STEP_M, smoothed with a Gaussian of SMOOTH_M (its two ends held), and given
meanders: an offset across it of MEANDER_M times a fixed sum of sines (MEANDER_WAVES, phases
from the river's name), faded to nothing within MEANDER_FADE_M of each waypoint so the course
still passes its towns and the detours still meet today's course. Then it is simplified to
SIMPLIFY_DEG and rounded to 0.001 degrees. A ``"detour"`` starts and ends on today's course of
its name (rivers_today.json), on one piece of it or on two, on a point of it or within
DETOUR_END_KM, and the game splices it into that course; a detour to its own ``"mouth"`` only
starts there.

Run from the repository root, with the raw ETOPO file fetched:

    uv run --project tools/bake python tools/bakers/trace_past_rivers.py \
        data/hydrology/rivers_past.json data/raw/etopo/ETOPO_2022_v1_60s_N90W180_surface.nc

It rewrites each course's "points" in place and leaves every other field as it is.
"""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import heapq
import json
import math
import random
import sys
from pathlib import Path

import netCDF4
import numpy as np

RELIEF_CELLS = 8
SIMPLIFY_DEG = 0.0007
MARGIN_DEG = 0.4
STEP_M = 100.0
SMOOTH_M = 900.0
MEANDER_M = 550.0
# (wavelength m, weight): a lowland river's bends, a few km apart, on a longer swing.
MEANDER_WAVES = [(3_600.0, 1.0), (6_100.0, 0.7), (11_300.0, 0.5)]
MEANDER_FADE_M = 2_500.0
M_PER_DEG = 111_195.0
# As the game's DETOUR_END_KM (hydrology/today_rivers.rs): how far a detour's end may lie from
# today's course where no point of it is the end itself.
DETOUR_END_KM = 6.0


@traced
def km(a, b):
    """The distance (km) between (lat, lon) points `a` and `b`, as the game measures it."""
    dx = (b[1] - a[1]) * math.cos(math.radians(a[0]))
    return 111.2 * math.hypot(dx, b[0] - a[0])


@traced
def smoothstep(e0, e1, x):
    t = min(max((x - e0) / (e1 - e0), 0.0), 1.0)
    return t * t * (3.0 - 2.0 * t)


@traced
def meander(pts, ways, name):
    """The path `pts` ((lat, lon), passing through each of `ways`) resampled, smoothed and
    given meanders (module docs). Returns (lat, lon) points."""
    lat0 = sum(p[0] for p in pts) / len(pts)
    kx = M_PER_DEG * math.cos(math.radians(lat0))
    xy = np.array([((p[1] * kx), (p[0] * M_PER_DEG)) for p in pts])
    seg = np.hypot(*np.diff(xy, axis=0).T)
    s = np.concatenate([[0.0], np.cumsum(seg)])
    total = s[-1]
    n = max(int(math.ceil(total / STEP_M)), 2)
    t = np.linspace(0.0, total, n + 1)
    xs, ys = np.interp(t, s, xy[:, 0]), np.interp(t, s, xy[:, 1])
    # Each waypoint's arc position: the first path point at it, in order.
    way_s, k = [], 0
    for w in ways:
        while k < len(pts) and (abs(pts[k][0] - w[0]) > 1e-9 or abs(pts[k][1] - w[1]) > 1e-9):
            k += 1
        assert k < len(pts), f"{name}: waypoint {w} not on the path"
        way_s.append(s[k])
    # Gaussian smoothing, the ends held (mirror padding about each end).
    r = int(3 * SMOOTH_M / STEP_M)
    g = np.exp(-0.5 * (np.arange(-r, r + 1) * STEP_M / SMOOTH_M) ** 2)
    g /= g.sum()

    def smooth(v):
        pad = np.concatenate([2 * v[0] - v[r:0:-1], v, 2 * v[-1] - v[-2 : -r - 2 : -1]])
        return np.convolve(pad, g, mode="valid")

    xs_s, ys_s = smooth(xs), smooth(ys)
    xs_s[0], ys_s[0], xs_s[-1], ys_s[-1] = xs[0], ys[0], xs[-1], ys[-1]
    # Meanders across the smoothed line.
    rng = random.Random(name)
    phases = [rng.uniform(0.0, 2.0 * math.pi) for _ in MEANDER_WAVES]
    wsum = sum(w for _, w in MEANDER_WAVES)
    wave = sum(
        w * np.sin(2.0 * math.pi * t / lam + ph) for (lam, w), ph in zip(MEANDER_WAVES, phases)
    ) / wsum
    near = np.min(np.abs(t[:, None] - np.array(way_s)[None, :]), axis=1)
    fade = np.array([smoothstep(0.0, MEANDER_FADE_M, d) for d in near])
    dx, dy = np.gradient(xs_s), np.gradient(ys_s)
    norm = np.hypot(dx, dy)
    norm[norm == 0] = 1.0
    off = MEANDER_M * wave * fade
    xm, ym = xs_s - dy / norm * off, ys_s + dx / norm * off
    xm[0], ym[0], xm[-1], ym[-1] = xs[0], ys[0], xs[-1], ys[-1]
    return [(y / M_PER_DEG, x / kx) for x, y in zip(xm, ym)]


@traced
def window_min(z, k):
    """The minimum of each cell's (2k+1)^2 window, edge-padded."""
    pad = np.pad(z, k, mode="edge")
    out = np.full(z.shape, np.inf)
    rows = [pad[i : i + z.shape[0], :] for i in range(2 * k + 1)]
    rowmin = np.minimum.reduce(rows)
    for j in range(2 * k + 1):
        out = np.minimum(out, rowmin[:, j : j + z.shape[1]])
    return out


@traced
def least_cost(cost, lat, lon, a, b):
    """Dijkstra over 8-neighbour steps from cell a to cell b; step cost is the mean of the two
    cells' costs times the step's ground length."""
    h, w = cost.shape
    dist = np.full(cost.shape, np.inf)
    prev = -np.ones(cost.shape, dtype=np.int64)
    dist[a] = 0.0
    heap = [(0.0, a)]
    dy = 111_195.0 * (lat[1] - lat[0])
    while heap:
        d, (i, j) = heapq.heappop(heap)
        if (i, j) == b:
            break
        if d > dist[i, j]:
            continue
        dx = dy * math.cos(math.radians(lat[i]))
        for di in (-1, 0, 1):
            for dj in (-1, 0, 1):
                if di == 0 and dj == 0:
                    continue
                ni, nj = i + di, j + dj
                if not (0 <= ni < h and 0 <= nj < w):
                    continue
                step = math.hypot(di * dy, dj * dx)
                nd = d + step * 0.5 * (cost[i, j] + cost[ni, nj])
                if nd < dist[ni, nj]:
                    dist[ni, nj] = nd
                    prev[ni, nj] = i * w + j
                    heapq.heappush(heap, (nd, (ni, nj)))
    path = [b]
    while path[-1] != a:
        k = prev[path[-1]]
        path.append((k // w, k % w))
    return path[::-1]


@traced
def rdp(points, eps):
    if len(points) < 3:
        return points
    (y0, x0), (y1, x1) = points[0], points[-1]
    dx, dy = x1 - x0, y1 - y0
    norm = math.hypot(dx, dy) or 1e-12
    far, at = 0.0, 0
    for k, (y, x) in enumerate(points[1:-1], 1):
        d = abs(dy * (x - x0) - dx * (y - y0)) / norm
        if d > far:
            far, at = d, k
    if far <= eps:
        return [points[0], points[-1]]
    return rdp(points[: at + 1], eps)[:-1] + rdp(points[at:], eps)


@traced
def main(table_path, etopo_path):
    table = json.loads(Path(table_path).read_text())
    today = json.loads((Path(table_path).parent / "rivers_today.json").read_text())["rivers"]
    etopo = netCDF4.Dataset(etopo_path)
    lat_all = np.asarray(etopo["lat"][:])
    lon_all = np.asarray(etopo["lon"][:])
    for river in table["rivers"]:
        ways = [tuple(p) for p in river["waypoints"]]
        lats = [p[0] for p in ways]
        lons = [p[1] for p in ways]
        i0 = np.searchsorted(lat_all, min(lats) - MARGIN_DEG)
        i1 = np.searchsorted(lat_all, max(lats) + MARGIN_DEG)
        j0 = np.searchsorted(lon_all, min(lons) - MARGIN_DEG)
        j1 = np.searchsorted(lon_all, max(lons) + MARGIN_DEG)
        lat, lon = lat_all[i0:i1], lon_all[j0:j1]
        z = np.asarray(etopo["z"][i0:i1, j0:j1], dtype=float)
        cost = 1.0 + 2.0 * (z - window_min(z, RELIEF_CELLS))

        def cell(p):
            return (int(np.abs(lat - p[0]).argmin()), int(np.abs(lon - p[1]).argmin()))

        pts = [ways[0]]
        for a, b in zip(ways, ways[1:]):
            if not river.get("straight"):
                path = least_cost(cost, lat, lon, cell(a), cell(b))
                pts += [(float(lat[i]), float(lon[j])) for i, j in path[1:-1]]
            pts.append(b)
        pts = meander(pts, ways, river["name"])
        pts = rdp(pts, SIMPLIFY_DEG)
        pts[0], pts[-1] = ways[0], ways[-1]
        if river.get("detour"):
            # Each end (only the first for a detour to its own "mouth") on today's course of its
            # name, or within DETOUR_END_KM of it: on one piece, or on two pieces of it (the
            # game follows the pieces between them).
            pieces = [r["points"] for r in today if r["name"] == river["name"]]
            ends = [ways[0]] if river.get("mouth") else [ways[0], ways[-1]]
            for e in ends:
                near = min(km(e, q) for pts in pieces for q in pts)
                assert near <= DETOUR_END_KM, (
                    f"{river['name']}: the detour's end {e} is {near:.1f} km from today's course"
                )
        out = []
        for p in pts:
            q = [round(p[0], 3), round(p[1], 3)]
            if not out or out[-1] != q:
                out.append(q)
        river["points"] = out
        print(f"{river['name']}: {len(out)} points", file=sys.stderr)
    Path(table_path).write_text(json.dumps(table, indent=2, ensure_ascii=False) + "\n")


if __name__ == "__main__":
    main(*sys.argv[1:3])
