#!/usr/bin/env python3
"""Bake the navigation canals' courses (landmark plan Task 11) into `canals.tfc`.

The Grand Canal's reaches come from OpenStreetMap: relation 1112801 (京杭大运河, the World
Heritage canal), its `main_stream` members, cut into the reaches `data/landmarks/canals.json`
dates; relation 19773466 (通惠河) and relations 8144665/8144666 (浙东运河). The Sui dynasty's
Tongji Canal is gone from the ground and from OpenStreetMap, so its course is traced by hand
through the cities it is recorded to have passed (TONGJI), to within a few kilometres.

    python3 packaging/bake_canals.py osm.json relations.json crates/timefly/assets/landmarks/canals.tfc

`osm.json` is an Overpass answer with `out tags geom` (see data/README.md, "Canal courses");
`relations.json` the same relations with their members (`out body`).

Layout of `canals.tfc` (little-endian), read by `timefly_core::landmarks::canals::Courses`:
b"TFC1", u32 reach count, then per reach: u8 id length, the id (UTF-8), u32 point count, and
that many i32 pairs of latitude and longitude in millionths of a degree.
"""

import json
import math
import struct
import sys
from collections import defaultdict
from pathlib import Path

_BAKE = str(Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import configure, traced

SIMPLIFY_M = 10.0

# Where the main stream is cut into reaches: each reach runs from its first cut to its last,
# both the main-stream vertex nearest the given point.
GRAND_CANAL_CUTS = [
    # (reach id, start [lat, lon], end [lat, lon]): south to north.
    ("jiangnan", (30.2566, 120.2286), (32.1890, 119.5724)),  # Hangzhou to the Yangtze at Zhenjiang
    ("li", (32.2200, 119.5508), (33.5565, 119.0832)),  # the Yangtze at Yangzhou to Huai'an
    ("zhong", (33.5565, 119.0832), (34.5732, 117.4700)),  # Huai'an to Weishan Lake
    ("lu-south", (34.5732, 117.4700), (35.3945, 116.5459)),  # through the lakes to Jining
    ("lu-summit", (35.3945, 116.5459), (36.0008, 116.1994)),  # Jining over the summit to the Yellow River
    ("lu-north", (36.1044, 116.2019), (36.8400, 115.7000)),  # the Yellow River to Linqing
    ("nan", (36.8400, 115.7000), (39.1507, 117.1209)),  # Linqing to Tianjin
    ("bei", (39.1506, 117.1211), (39.9217, 116.6656)),  # Tianjin to Tongzhou
]

# The Sui Tongji Canal (605), from the Yellow River at Banzhu by Xingyang to the Huai at Xuyi,
# through the places the record names: Kaifeng (Bianzhou), Chenliu, Qixian, Shangqiu (Songzhou),
# Yongcheng, Suzhou (Yongqiao), Lingbi, Sixian (Sizhou) and Xuyi. Hand traced; data/README.md.
TONGJI = [
    (34.835, 113.380),  # Banzhu, Xingyang
    (34.770, 113.680),  # Zhengzhou, north
    (34.797, 114.310),  # Kaifeng
    (34.700, 114.540),  # Chenliu
    (34.548, 114.780),  # Qixian
    (34.440, 115.300),  # Ningling
    (34.417, 115.650),  # Shangqiu
    (34.160, 116.020),  # Xiayi
    (33.930, 116.370),  # Yongcheng
    (33.770, 116.700),  # Liuzi, Huaibei (excavated wharf)
    (33.640, 116.980),  # Suzhou (Yongqiao)
    (33.540, 117.550),  # Lingbi
    (33.480, 117.890),  # Sixian
    (33.250, 118.250),  # Qingyang
    (33.010, 118.520),  # Xuyi, on the Huai
]


def _metres(a, b):
    lat = math.radians((a[0] + b[0]) / 2)
    dx = math.radians(b[1] - a[1]) * math.cos(lat) * 6_371_000.0
    dy = math.radians(b[0] - a[0]) * 6_371_000.0
    return math.hypot(dx, dy)


@traced
def simplify(points, tol):
    """Douglas-Peucker in a local flat frame."""
    if len(points) < 3:
        return points
    k = math.cos(math.radians(points[0][0]))
    xy = [(p[1] * k * 111_195.0, p[0] * 111_195.0) for p in points]
    keep = [False] * len(points)
    keep[0] = keep[-1] = True
    stack = [(0, len(points) - 1)]
    while stack:
        i, j = stack.pop()
        (ax, ay), (bx, by) = xy[i], xy[j]
        dx, dy = bx - ax, by - ay
        length = math.hypot(dx, dy) or 1e-9
        best, at = 0.0, None
        for m in range(i + 1, j):
            px, py = xy[m]
            d = abs((px - ax) * dy - (py - ay) * dx) / length
            if d > best:
                best, at = d, m
        if at is not None and best > tol:
            keep[at] = True
            stack += [(i, at), (at, j)]
    return [p for p, kept in zip(points, keep) if kept]


@traced
def chains(segments):
    """Join ways that meet end to end at nodes where exactly two ways meet."""
    ends = defaultdict(list)
    for i, s in enumerate(segments):
        ends[s[0]].append(i)
        ends[s[-1]].append(i)
    used = [False] * len(segments)
    out = []
    free = [i for i, s in enumerate(segments) if len(ends[s[0]]) != 2 or len(ends[s[-1]]) != 2]
    for i in free + list(range(len(segments))):
        if used[i]:
            continue
        used[i] = True
        line = list(segments[i])
        for _ in range(2):
            while True:
                tip = line[-1]
                nxt = [j for j in ends[tip] if not used[j]]
                if len(nxt) != 1 or len(ends[tip]) != 2:
                    break
                j = nxt[0]
                used[j] = True
                s = segments[j]
                line += s[1:] if s[0] == tip else s[::-1][1:]
            line.reverse()
        out.append(line)
    return out


def _length(line):
    return sum(_metres(a, b) for a, b in zip(line, line[1:]))


def _nearest(line, p):
    return min(range(len(line)), key=lambda i: _metres(line[i], p))


@traced
def main(osm_path, rel_path, out_path):
    elements = json.load(open(osm_path))["elements"]
    ways = {e["id"]: [(g["lat"], g["lon"]) for g in e["geometry"]]
            for e in elements if e["type"] == "way" and e.get("geometry")}
    relations = {r["id"]: r for r in json.load(open(rel_path))["elements"]}

    def members(rid, role=None):
        return [ways[m["ref"]] for m in relations[rid]["members"]
                if m["type"] == "way" and m["ref"] in ways and (role is None or m.get("role", "") == role)]

    main_stream = sorted(chains(members(1112801, "main_stream")), key=_length, reverse=True)
    reaches = []
    for rid, start, end in GRAND_CANAL_CUTS:
        line = min(main_stream, key=lambda c: _metres(c[_nearest(c, start)], start) + _metres(c[_nearest(c, end)], end))
        i, j = _nearest(line, start), _nearest(line, end)
        part = line[i:j + 1] if i <= j else line[j:i + 1][::-1]
        reaches.append((rid, part))
    tonghui = max(chains(members(19773466)), key=_length)
    # Beijing's end first: the reach runs from Tongzhou (where "bei" ends) up to the city.
    if _metres(tonghui[0], (39.9217, 116.6656)) > _metres(tonghui[-1], (39.9217, 116.6656)):
        tonghui.reverse()
    reaches.append(("tonghui", tonghui))
    west = max(chains(members(8144666)), key=_length)
    east = max(chains(members(8144665)), key=_length)
    if west[0][1] > west[-1][1]:
        west.reverse()
    if east[0][1] > east[-1][1]:
        east.reverse()
    reaches.append(("zhedong", west + east[1:] if _metres(west[-1], east[0]) < 50 else west + east))
    reaches.append(("tongji", TONGJI))

    out = bytearray(b"TFC1")
    out += struct.pack("<I", len(reaches))
    for rid, line in reaches:
        line = simplify(line, SIMPLIFY_M)
        print(f"{rid:10s} {len(line):5d} points {_length(line) / 1000:7.1f} km  "
              f"{line[0][0]:.4f},{line[0][1]:.4f} -> {line[-1][0]:.4f},{line[-1][1]:.4f}")
        name = rid.encode()
        out += struct.pack("<B", len(name)) + name + struct.pack("<I", len(line))
        for lat, lon in line:
            out += struct.pack("<ii", round(lat * 1e6), round(lon * 1e6))
    open(out_path, "wb").write(out)
    print(f"{out_path}: {len(out)} bytes")


if __name__ == "__main__":
    configure(None)
    main(*sys.argv[1:4])
