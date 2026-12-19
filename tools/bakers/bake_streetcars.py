# /// script
# requires-python = ">=3.12"
# dependencies = ["zstandard==0.25.0"]
# ///
"""Index surface trams from Overpass exports. See data/streetcars/README.md."""

import argparse
import json
import math
import struct
from collections import Counter, defaultdict
from pathlib import Path

from bake_railways import ROOT, _interval, is_test_feature
from timefly_bake.log import traced

SCALE = 200_000
DIRECTED = 128


def _dates(way, history):
    t = way["tags"]
    if (
        t.get("railway") != "tram"
        or t.get("service") in ("yard", "siding", "spur", "crossover")
        or t.get("usage") in ("test", "industrial", "military")
        or t.get("tunnel", "no") != "no"
        or t.get("location") == "underground"
        or t.get("electrified") == "no"
        or t.get("traction", "electric") != "electric"
        or any(
            t.get(k, "no") != "no"
            for k in (
                "area",
                "indoor",
                "disused",
                "abandoned",
                "construction",
                "proposed",
            )
        )
    ):
        return None
    if not history:
        return (0, 0)
    if is_test_feature(f"w{way['id']}", t):
        return None
    dates = _interval(t)
    if dates:
        # Never send an electric tram down a horsecar line in the 1860s.
        start, end = dates
        start = max(start, 1885 if "electrified" in t or "traction" in t else 1900)
        if start < min(end, 2026):
            return start, end


def _style(lat, lon, name):
    if 43.57 < lat < 43.76 and -79.6 < lon < -79.26:
        return 7  # Toronto
    if 38.68 < lat < 38.8 and -9.25 < lon < -9.07:
        return 8  # Lisbon
    if 37.72 < lat < 37.82 and -122.52 < lon < -122.36:
        return 9  # San Francisco
    if 29.89 < lat < 30.03 and -90.17 < lon < -90.03:
        return 11 if "Canal" in name or "Riverfront" in name else 10
    return 6


def _simplify(points, scale):
    # Douglas-Peucker within a junction-free stretch, in local metres.
    if len(points) > 2:
        a, b = points[0]
        dx, dy = (points[-1][0] - a) * scale, points[-1][1] - b
        length2 = dx * dx + dy * dy or 1
        best, split = 0.0, 0
        for i, (x, y) in enumerate(points[1:-1], 1):
            u, v = (x - a) * scale, y - b
            t = max(0, min(1, (u * dx + v * dy) / length2))
            err = (u - t * dx) ** 2 + (v - t * dy) ** 2
            if err > best:
                best, split = err, i
        if best > (0.45 * SCALE / 111_195) ** 2:
            yield from _simplify(points[: split + 1], scale)
            yield from _simplify(points[split:], scale)
            return
    x, y = points[0]
    dx, dy = points[-1][0] - x, points[-1][1] - y
    n = math.ceil(max(abs(dx), abs(dy)) / (SCALE // 20))
    a = x, y
    for i in range(1, n + 1):
        b = x + round(dx * i / n), y + round(dy * i / n)
        yield a, b
        a = b


def _edges(way, counts):
    t = way["tags"]
    g = way["geometry"]
    if len(g) < 2:
        return
    style = _style(g[0]["lat"], g[0]["lon"], t.get("name", ""))
    direction = t.get("railway:preferred_direction")
    nodes = list(g)
    if t.get("oneway") == "-1" or direction == "backward":
        nodes.reverse()
    if direction in ("forward", "backward") or t.get("oneway") in ("yes", "1", "-1"):
        style |= DIRECTED
    scale = math.cos(math.radians(g[0]["lat"]))
    points = []
    for p in nodes:
        points.append((round(p["lon"] * SCALE), round(p["lat"] * SCALE)))
        if len(points) > 1 and counts[p["lon"], p["lat"]] > 1:
            yield from ((a, b, style) for a, b in _simplify(points, scale))
            points = points[-1:]
    if len(points) > 1:
        yield from ((a, b, style) for a, b in _simplify(points, scale))


def _cell(a, b):
    size = SCALE // 10
    x, y = ((u + v) // (2 * size) for u, v in zip(a, b))
    row, col = y + 900, x + 1800
    key = (row // 50 * 72 + col // 50) * 2500 + row % 50 * 50 + col % 50
    return key, (a[0] - x * size, a[1] - y * size, b[0] - x * size, b[1] - y * size)


@traced
def bake(modern, history, output):
    import zstandard

    cells = defaultdict(lambda: (bytearray(), bytearray()))
    for historical, files in [
        (False, sorted(modern.glob("*.json"))),
        (True, [history]),
    ]:
        ways = {}
        for path in files:
            data = json.loads(path.read_bytes())
            if "remark" in data:
                raise ValueError(data["remark"])
            for w in data["elements"]:
                if dates := _dates(w, historical):
                    ways[w["id"]] = (w, dates)
        if not ways:
            raise ValueError("no usable ways")
        counts = Counter(
            (p["lon"], p["lat"]) for w, _ in ways.values() for p in w["geometry"]
        )
        total = 0
        for i in sorted(ways):
            w, dates = ways[i]
            for a, b, style in _edges(w, counts):
                key, coords = _cell(a, b)
                edges, classes = cells[key]
                edges.extend(struct.pack("<hhhhHH", *coords, *dates))
                classes.append(style)
                total += 1
        print("OHM" if historical else "OSM", len(ways), "ways", total, "edges")
    header = bytearray(struct.pack("<I", len(cells)))
    frames = bytearray()
    compressor = zstandard.ZstdCompressor(level=15)
    for key, (edges, classes) in sorted(cells.items()):
        frame = compressor.compress(edges + classes)
        header.extend(struct.pack("<III", key, len(frames), len(frame)))
        frames.extend(frame)
    output.write_bytes(header + frames)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("modern", type=Path)
    parser.add_argument("history", type=Path)
    parser.add_argument("--out", type=Path, default=ROOT / "data/streetcars/lines.bin")
    args = parser.parse_args()
    bake(args.modern, args.history, args.out)
