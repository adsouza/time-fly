#!/usr/bin/env python3
"""Count present-day cable transport near metro cores or recorded city sites."""

import argparse
import csv
import json
import math
import struct
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/bake"))
from timefly_bake.cities import modern_footprint_anchor  # noqa: E402

METROS = ROOT / "docs/testing/metros"
MODES = [
    "Street routes",
    "Funicular alignments",
    "Aerial tram sections",
    "Gondola or mixed lift sections",
]


def segments():
    for aerial, file, fmt in [
        (False, "railways/cable.bin", "<IHBHH"),
        (True, "aerialways/lines.bin", "<IHB3sBB"),
    ]:
        data = memoryview((ROOT / "data" / file).read_bytes())
        while data:
            row = struct.unpack_from(fmt, data)
            data = data[struct.calcsize(fmt) :]
            if aerial:
                _, year, tram, _, _, count = row
                mode = 2 if tram else 3
                paths = [count]
            else:
                _, year, street, out, back = row
                mode = 0 if street else 1
                paths = [out, back]
            edges = []
            for size in paths:
                points = [
                    (x / 1e7, y / 1e7, span)
                    for x, y, span in struct.iter_unpack("<iiB", data[: 9 * size])
                ]
                data = data[9 * size :]
                edges.extend(
                    (a, b) for a, b in zip(points, points[1:]) if aerial or b[2] != 255
                )
            yield mode, year, edges


def distance(core, edges):
    # Local tangent-plane approximation in km. All paths are <15 km long.
    lat, lon = core
    scale = math.cos(math.radians(lat)) * 111.195
    x, y, _ = edges[0][0]
    if abs(lat - x) * 111 > 45 or abs(lon - y) * scale > 45:
        return math.inf
    best = math.inf
    for (x, y, _), (u, v, _) in edges:
        dx, dy = (u - x) * 111.195, (v - y) * scale
        px, py = (lat - x) * 111.195, (lon - y) * scale
        t = min(1, max(0, (dx * px + dy * py) / max(dx * dx + dy * dy, 1e-10)))
        best = min(best, math.hypot(px - dx * t, py - dy * t))
    return best


def sites(cities):
    if cities:
        data = json.loads((ROOT / "data/culture/cities/cities.json").read_text())
        for c in data["cities"]:
            if modern_footprint_anchor(c):
                yield f"{c['name']}, {c['country']}", [(c["lat"], c["lon"])]
    else:
        metros = json.loads((METROS / "approaches.json").read_text())
        metros.append(
            json.loads((METROS / "atlas/historical/london-approach.json").read_text())
        )
        for metro in metros:
            yield metro["name"], [c["core"] for c in metro["centres"]]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--cities", action="store_true", help="use all recorded modern footprint sites"
    )
    args = parser.parse_args()
    routes = list(segments())
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["Area", *MODES, "Dated records", "Nearest within 25 km (km)"])
    totals = Counter()
    for site, cores in sorted(sites(args.cities)):
        # Take each record only once, even for metros with several cores.
        matches = [
            (d, mode, year)
            for mode, year, edges in routes
            if (d := min(distance(p, edges) for p in cores)) <= 25
        ]
        counts = Counter(mode for d, mode, year in matches)
        totals["areas"] += 1
        totals["within 25 km"] += bool(matches)
        totals["within 5 km"] += any(d <= 5 for d, _, _ in matches)
        totals["ground"] += bool(counts[0] or counts[1])
        totals["aerial"] += bool(counts[2] or counts[3])
        writer.writerow(
            [
                site,
                *(counts[i] for i in range(4)),
                sum(bool(y) for _, _, y in matches),
                round(min(matches)[0], 2) if matches else "",
            ]
        )
    print(dict(totals), file=sys.stderr)


if __name__ == "__main__":
    main()
