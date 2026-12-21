#!/usr/bin/env python3
"""Refresh the panama survey source for the assembled canal catalogue.

The courses are OpenStreetMap's: the canal's centrelines (`waterway=canal`, one lane of each
lock flight), chained from the Atlantic to the Pacific, and the 2016 access channels. Each is cut
where it enters a lock's footprint (the `panama-canal` entries of `data/landmarks/landmarks.json`,
from its lower gate to its forebay's end, grown by half the reach's width, so the water's round
end stops at the lower gate and at the forebay; the lower guide walls stand in the water), and the summit pound is cut at Gamboa, where the Culebra Cut leaves
the lake.

    python3 -I tools/bakers/bake_panama.py osm.json

`osm.json` is the Overpass answer `panama_survey.py` writes (see data/README.md, "Canal
courses"). The layout is `bake_canals.py`'s.
"""

import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
_BAKE = str(ROOT / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake import canal_sources, overpass
from timefly_bake.log import configure, traced
SIMPLIFY_M = 5.0
RESAMPLE_M = 10.0

# The 1914 route, Atlantic to Pacific: the reaches between the locks, each a chain of ways.
ROUTE = [
    ("panama-atlantic", [179053881, 1470097954, 179053884]),
    ("panama-lake-and-cut", [472165626, 837625228, 837625225, 1413388543, 837625226, 179053888,
                             603141917, 179053887]),
    ("panama-miraflores", [472165620, 179053883, 179053885]),
    ("panama-pacific", [472165609, 179053882]),
]
# Where the summit pound is cut: the Chagres at Gamboa, the Culebra Cut's north end (the first
# node of way 603141917).
GAMBOA = (9.111186, -79.697696)
# The 2016 access channels, each through its lock: the reach below the lock, then above it.
ACCESS = [
    (516778212, "panama-agua-clara-locks", "panama-agua-clara-sea", "panama-agua-clara-lake"),
    (516775939, "panama-cocoli-locks", "panama-cocoli-sea", "panama-cocoli-cut"),
]
# The locks a 1914 reach ends at, in route order.
ROUTE_LOCKS = ["panama-gatun-locks", "panama-pedro-miguel-locks", "panama-miraflores-locks"]


def _metres(a, b):
    lat = math.radians((a[0] + b[0]) / 2)
    return (math.radians(b[1] - a[1]) * math.cos(lat) * 6371000.0,
            math.radians(b[0] - a[0]) * 6371000.0)


def _dist(a, b):
    return math.hypot(*_metres(a, b))


@traced
def chain(ways, ids):
    """The ways' points end to end, each turned to meet the last."""
    out = []
    for w in ids:
        pts = list(ways[w])
        if not out:
            nxt = ways[ids[1]] if len(ids) > 1 else pts
            ends = (nxt[0], nxt[-1])
            if min(_dist(pts[0], e) for e in ends) < min(_dist(pts[-1], e) for e in ends):
                pts.reverse()
            out = pts
            continue
        if _dist(out[-1], pts[-1]) < _dist(out[-1], pts[0]):
            pts.reverse()
        gap = _dist(out[-1], pts[0])
        if gap > 60.0:
            raise ValueError(f"way {w} starts {gap:.0f} m from the chain's end")
        out += pts[1:] if gap < 1.0 else pts
    return out


@traced
def resample(pts):
    out = [pts[0]]
    for a, b in zip(pts, pts[1:]):
        k = max(1, math.ceil(_dist(a, b) / RESAMPLE_M))
        out += [(a[0] + (b[0] - a[0]) * j / k, a[1] + (b[1] - a[1]) * j / k) for j in range(1, k + 1)]
    return out


def _simplify(pts):
    if len(pts) < 3:
        return pts
    a, b = pts[0], pts[-1]
    ax, ay = 0.0, 0.0
    bx, by = _metres(a, b)
    worst, at = -1.0, 0
    for i in range(1, len(pts) - 1):
        px, py = _metres(a, pts[i])
        lx, ly = bx - ax, by - ay
        t = max(0.0, min(1.0, (px * lx + py * ly) / max(lx * lx + ly * ly, 1e-9)))
        d = math.hypot(px - lx * t, py - ly * t)
        if d > worst:
            worst, at = d, i
    if worst <= SIMPLIFY_M:
        return [a, b]
    return _simplify(pts[: at + 1])[:-1] + _simplify(pts[at:])


@traced
def simplify(pts):
    """Douglas-Peucker to SIMPLIFY_M."""
    return _simplify(pts)


class Lock:
    def __init__(self, entry):
        self.id = entry["id"]
        self.anchor = entry["anchor"]
        self.yaw = math.radians(entry["yaw_deg"])
        self.half = (entry["footprint"]["rect"][0] / 2, entry["footprint"]["rect"][1] / 2)
        # The lower guide walls stand in the lower pound's water: the cut starts at the gate.
        self.lower = entry["stages"][0]["params"].get("approach_m", [0.0, 0.0])[0]

    def frame(self, p):
        e, n = _metres(self.anchor, p)
        s, c = math.sin(self.yaw), math.cos(self.yaw)
        return n * c + e * s, e * c - n * s

    def holds(self, p, margin):
        along, across = self.frame(p)
        lo, hi = -self.half[0] + self.lower - margin, self.half[0] + margin
        return lo <= along <= hi and abs(across) <= self.half[1] + margin


@traced
def cut(pts, locks, margin):
    """The runs of `pts` outside every lock's footprint, grown by `margin` (m)."""
    runs, run = [], []
    for p in pts:
        if any(lock.holds(p, margin) for lock in locks):
            if len(run) >= 2:
                runs.append(run)
            run = []
        else:
            run.append(p)
    if len(run) >= 2:
        runs.append(run)
    return runs


@traced
def split_at(pts, at):
    k = min(range(len(pts)), key=lambda i: _dist(pts[i], at))
    if _dist(pts[k], at) > 50.0:
        raise ValueError(f"the route passes {_dist(pts[k], at):.0f} m from {at}")
    return pts[: k + 1], pts[k:]


@traced
def courses(ways, locks, reaches):
    """Split the surveyed route at lock footprints and at the Gamboa cut."""
    widths = {
        r["id"]: max([r["width_m"]] + [s.get("width_m", 0.0) for s in r["stages"]])
        for r in reaches
    }

    def half(rid):
        return widths[rid] / 2

    baked = {}
    for k, (rid, ids) in enumerate(ROUTE):
        pts = resample(chain(ways, ids))
        near = [locks[ROUTE_LOCKS[j]] for j in (k - 1, k) if 0 <= j < len(ROUTE_LOCKS)]
        margin = half("panama-culebra" if rid == "panama-lake-and-cut" else rid)
        runs = cut(pts, near, margin)
        if len(runs) != 1:
            raise ValueError(f"{rid}: {len(runs)} runs outside its locks")
        if rid == "panama-lake-and-cut":
            lake, culebra = split_at(runs[0], GAMBOA)
            baked["panama-gatun-lake"], baked["panama-culebra"] = lake, culebra
        else:
            baked[rid] = runs[0]
    for way, lock, below, above in ACCESS:
        pts = resample(chain(ways, [way]))
        runs = cut(pts, [locks[lock]], max(half(below), half(above)))
        if len(runs) != 2:
            raise ValueError(f"way {way}: {len(runs)} runs outside {lock}")
        # Below the lock is its lower end's side: the flight's axis points uphill.
        first = locks[lock].frame(runs[0][len(runs[0]) // 2])[0]
        lo, hi = (runs[0], runs[1]) if first < 0 else (runs[1], runs[0])
        baked[below], baked[above] = lo, hi

    if set(baked) != set(widths):
        raise ValueError(f"baked {sorted(baked)} but the table has {sorted(widths)}")
    return [(rid, simplify(baked[rid])) for rid in sorted(baked)]


@traced
def main(osm_path):
    needed = [way for _, ids in ROUTE for way in ids] + [a[0] for a in ACCESS]
    ways = overpass.way_lines(json.loads(Path(osm_path).read_bytes()), needed)
    entries = json.loads((ROOT / "data/landmarks/landmarks.json").read_bytes())["entries"]
    locks = {e["id"]: Lock(e) for e in entries if e["group"] == "panama-canal"}
    canal = canal_sources.source("panama")["canal"]
    if canal["id"] != "panama-canal":
        raise ValueError("expected panama-canal metadata")
    new = courses(ways, locks, canal["reaches"])
    canal_sources.update("panama", new)
    for rid, pts in new:
        km = sum(_dist(a, b) for a, b in zip(pts, pts[1:])) / 1000
        print(f"{rid}: {len(pts)} points, {km:.1f} km")


if __name__ == "__main__":
    configure(None)
    try:
        main(*sys.argv[1:])
    except ValueError as exc:
        sys.exit(str(exc))
