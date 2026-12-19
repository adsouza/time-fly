"""Transfer urban bridge intervals to the existing RailGlobe network offline."""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import hashlib
import itertools
import json
import math
import struct
import zlib
from collections import defaultdict

import numpy as np
import shapely

from bake_railways import MODERN_SHA, ROOT, tracks


@traced
def city_windows():
    # Include every survey site and the anchors of the worldwide city fabric.
    points = []
    for path, key in (("cities", "cities"), ("modern_anchors", "anchors")):
        source = ROOT / f"data/culture/cities/{path}.json"
        points.extend((c["lat"], c["lon"]) for c in json.loads(source.read_text())[key])
    districts = json.loads((ROOT / "data/buildings/modern/districts.json").read_text())
    points.extend(c["center"] for c in districts)
    docs = ROOT / "docs/testing/metros"
    metros = json.loads((docs / "approaches.json").read_text())
    metros.append(
        json.loads((docs / "atlas/historical/london-approach.json").read_text())
    )
    points.extend(c["core"] for m in metros for c in m["centres"])
    boxes = []
    dy = 25 / 111.2
    for lat, lon in points:
        dx = dy / math.cos(math.radians(lat))
        boxes.append(shapely.box(lon - dx, lat - dy, lon + dx, lat + dy))
    mask = shapely.union_all(boxes)
    shapely.prepare(mask)
    return mask


@traced
def overlap(a, b, c, d):
    """Project a surveyed span c-d onto a-b. Coordinates are in 1e-5 degrees."""
    scale = math.cos(math.radians(a[1] * 1e-5))

    def offset(p):
        return complex((p[0] - a[0]) * scale, p[1] - a[1])

    line = offset(b)
    if not line:
        return None
    u, v = offset(c) / line, offset(d) / line
    if u.real > v.real:
        u, v = v, u
    # Two nearby parallel tracks may share a deck. A crossing cannot.
    if v.real <= u.real or abs(v.imag - u.imag) > 0.35 * (v.real - u.real):
        return None
    lo, hi = max(0.0, u.real), min(1.0, v.real)
    if lo >= hi:
        return None
    slope = (v.imag - u.imag) / (v.real - u.real)
    if any(
        abs(u.imag + (t - u.real) * slope) * abs(line) * 1.112 > 20 for t in (lo, hi)
    ):
        return None
    return lo, hi


@traced
def sections(spans):
    """Merge overlapping projections before cutting the source edge."""
    start = end = 0.0
    for lo, hi in sorted(spans):
        if lo > end:
            if start < end:
                yield start, end, True
            yield end, lo, False
            start = lo
        end = max(end, hi)
    if start < end:
        yield start, end, True
    if end < 1:
        yield end, 1.0, False


def _point(a, b, t):
    return tuple(round(x + (y - x) * t) for x, y in zip(a, b))


@traced
def graded_edges(modern, data, bridges, ground, concrete):
    if hashlib.sha256(modern.read_bytes()).hexdigest() != MODERN_SHA:
        raise ValueError("unexpected RailGlobe snapshot")
    tree = shapely.STRtree(shapely.linestrings(bridges))
    # Retain enough neighbouring track for the 160 m approaches, including
    # short edges that don't touch the bridge itself. Query in batches.
    source = enumerate(tracks(modern, data))
    for batch in itertools.batched(source, 16384):
        edges = np.rint(np.array([[a, b] for _, (a, b, _, _) in batch]) * 1e5)
        lines = shapely.linestrings(edges)
        candidates = defaultdict(list)
        for j, k in zip(*tree.query(lines, predicate="dwithin", distance=60)):
            interval = overlap(*edges[j], *bridges[k])
            if interval:
                candidates[j].append(interval)
        # At 70 degrees latitude, 500 longitude units still exceed 180 m.
        for j in np.sort(
            tree.query_nearest(lines, max_distance=550, all_matches=False)[0]
        ):
            i, (_, _, _, kind) = batch[j]
            if kind == "du":
                continue
            a, b = edges[j].tolist()
            for lo, hi, raised in sections(candidates[j]):
                p, q = _point(a, b, lo), _point(a, b, hi)
                if p != q:
                    style, height = (concrete, 8.0) if raised else (ground, 0.0)
                    yield (p, q, style, height), i


@traced
def write_grades(path, profiles):
    # Grades use the same construction word as the detailed survey. Preserve
    # the unsurveyed mountain profile on untouched sections of long edges.
    raw = bytearray()
    for i, group in itertools.groupby(profiles, key=lambda row: row[3]):
        rows = list(group)
        if any(word & 4095 for _, _, word, _ in rows):
            for _, (x, y), word, _ in rows:
                raw += struct.pack("<IiiH", i, x, y, word if word & 4095 else 0)
    path.write_bytes(zlib.compress(raw, 9))
