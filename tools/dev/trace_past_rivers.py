"""Trace the past river courses of data/hydrology/rivers_past.json over ETOPO 2022.

Each course is the least-cost path over ETOPO 2022 60 arc-second cells through its cited
waypoints, in order. A step costs its length times (1 + 2 * h), where h is the cell's height
(m) above the lowest cell within RELIEF_CELLS of it, so the path keeps to the low ground of a
dry bed or a flood channel without following the regional slope. The path is simplified to
SIMPLIFY_DEG and rounded to 0.001 degrees. A ``"detour"`` starts and ends on points of today's
course of its name (rivers_today.json), and the game splices it into that course.

Run from the repository root, with the raw ETOPO file fetched:

    uv run --project tools/bake python tools/dev/trace_past_rivers.py \
        data/hydrology/rivers_past.json data/raw/etopo/ETOPO_2022_v1_60s_N90W180_surface.nc

It rewrites each course's "points" in place and leaves every other field as it is.
"""

import heapq
import json
import math
import sys
from pathlib import Path

import netCDF4
import numpy as np

RELIEF_CELLS = 8
SIMPLIFY_DEG = 0.004
MARGIN_DEG = 0.4


def window_min(z, k):
    """The minimum of each cell's (2k+1)^2 window, edge-padded."""
    pad = np.pad(z, k, mode="edge")
    out = np.full(z.shape, np.inf)
    rows = [pad[i : i + z.shape[0], :] for i in range(2 * k + 1)]
    rowmin = np.minimum.reduce(rows)
    for j in range(2 * k + 1):
        out = np.minimum(out, rowmin[:, j : j + z.shape[1]])
    return out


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
            path = least_cost(cost, lat, lon, cell(a), cell(b))
            pts += [(float(lat[i]), float(lon[j])) for i, j in path[1:-1]]
            pts.append(b)
        pts = rdp(pts, SIMPLIFY_DEG)
        if river.get("detour"):
            ends = [list(ways[0]), list(ways[-1])]
            assert any(
                all(e in r["points"] for e in ends) for r in today if r["name"] == river["name"]
            ), f"{river['name']}: the detour's ends are not on today's course"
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
