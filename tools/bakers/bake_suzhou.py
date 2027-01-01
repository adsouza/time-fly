#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "scipy", "scikit-image", "shapely>=2", "pillow", "pyarrow", "fsspec", "aiohttp", "requests", "zstandard"]
# ///
"""Bake Suzhou's surveyed painted canal network and two-era city wall circuit from Overture Maps.

Reads OpenStreetMap water and city-wall features from Overture Maps release `RELEASE` (pure WGS84):
  1. `data/landmarks/canal_sources/suzhou.json`: the Outer City Moat (`外城河`, 514 BCE), the Xu
     River (`胥江`, 514 BCE), the Shangtang Canal (`上塘河`, 610 CE), the Shantang Canal (`山塘河`,
     825 CE), radiating approach waterways (`娄江`, `相门塘`, `葑门塘`, `西塘河`, `大运河`), and
     the internal Pingjiang-era canal grid skeletonized from elongated water polygons inside the
     moat (`第一横河`, `第二横河`, `第四直河`, and the unnamed canals of the old walled city).
     Every reach is `painted: true` so the terrain paint draws it at its true width.
  2. `data/culture/cities/walls.json` and `data/culture/cities/walls.tfl`: the walled enclosure
     derived by offsetting the Outer City Moat inward (snapped cleanly to the ten surviving
     `barrier=city_wall` polygons) and cutting openings at the eight historic gates. Published as
     two sequential traced wall entries (`suzhou-earth`, -514..922; `suzhou-brick`, 922..1958)
     while preserving all other existing cities in `walls.tfl` byte-for-byte.

    uv run --script tools/bakers/bake_suzhou.py [--cache DIR] [--apply-walls]
"""

from __future__ import annotations

import argparse
import json
import math
import pickle
import re
import struct
import sys
from collections import defaultdict
from pathlib import Path

import numpy as np
import shapely
from PIL import Image, ImageDraw
from scipy.ndimage import distance_transform_edt
from shapely.geometry import LineString, Point
from shapely.ops import linemerge, polygonize, unary_union
from skimage.morphology import skeletonize

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "bakers"))
sys.path.insert(0, str(ROOT / "tools" / "bake"))

import trace_made_land as made  # noqa: E402
from timefly_bake import canal_sources  # noqa: E402
from timefly_bake.log import configure, traced  # noqa: E402

RELEASE = made.RELEASE
# [west, south, east, north]: historic Suzhou, Tiger Hill, Hanshan Temple and Baodai Bridge.
BOX = (120.555, 31.255, 120.655, 31.345)
OLD_WALL_BOX = (120.595, 31.285, 120.645, 31.335)

# Local equirectangular frame centred on the polygonized Outer City Moat.
LAT0 = 31.3108
LON0 = 120.6211
M_PER_DEG = 111_195.0
SX = math.cos(math.radians(LAT0)) * M_PER_DEG
SY = M_PER_DEG

SIMPLIFY_OUTER_M = 8.0
SIMPLIFY_INNER_M = 6.0
WALL_SIMPLIFY_M = 18.0
WALL_INSET_M = 65.0
GATE_HALF_M = 14.0
CELL_M = 4.0
MIN_INNER_LEN_M = 110.0
SPUR_M = 32.0
KNOT_M = 16.0
DEPTH_M = 2.5
ERA_CITY = 8
BUILD_EARTH = 1
BUILD_RAMPART = 3

WALLS_JSON = ROOT / "data/culture/cities/walls.json"
WALLS_TFL = ROOT / "data/culture/cities/walls.tfl"

OSM_SRC = (
    f"OpenStreetMap contributors (ODbL), surveyed through Overture Maps release {RELEASE}: "
    "the course (tools/bakers/bake_suzhou.py)"
)
SUZHOU_HIST = (
    "https://en.wikipedia.org/wiki/Suzhou (Great City of Helü founded by Wu Zixu in 514 BCE "
    "with a dual grid of streets and canals enclosed by moat and walls); "
    "https://en.wikipedia.org/wiki/Pingjiang_Tu (1229 Southern Song stone plan recording the "
    "same walled canal layout)"
)

# Radiating named waterways outside the moat: (osm_name, slug, from_year, caption, default_w, max_w, source).
NAMED_OUTER = [
    (
        "胥江",
        "xujiang",
        -514,
        "dug from 514 BCE to link the city with Lake Tai",
        30.0,
        55.0,
        "https://en.wikipedia.org/wiki/Wu_Zixu (Xu River dug out from Xumen toward Lake Tai in the late Spring and Autumn period); "
        + SUZHOU_HIST,
    ),
    (
        "山塘河",
        "shantang",
        825,
        "dug in 825 by Bai Juyi from Changmen to Tiger Hill",
        18.0,
        36.0,
        "https://en.wikipedia.org/wiki/Shantang_Street (Seven-li Shantang Canal dug in 825 under Tang prefect Bai Juyi)",
    ),
    (
        "上塘河",
        "shangtang",
        610,
        "western waterway linking Changmen to the Jiangnan Grand Canal",
        24.0,
        45.0,
        "https://en.wikipedia.org/wiki/Grand_Canal_(China) (Jiangnan Canal completed by the Sui by 610, joined to Changmen by the Shangtang Canal)",
    ),
    (
        "娄江",
        "loujiang",
        -514,
        "eastern outlet from Loumen toward the Yangtze delta",
        28.0,
        55.0,
        SUZHOU_HIST,
    ),
    (
        "相门塘",
        "xiangmentang",
        -514,
        "eastern waterway leaving Xiangmen Gate",
        20.0,
        40.0,
        SUZHOU_HIST,
    ),
    (
        "葑门塘",
        "fengmentang",
        -514,
        "southeastern waterway leaving Fengmen Gate",
        22.0,
        45.0,
        SUZHOU_HIST,
    ),
    (
        "西塘河",
        "xitanghe",
        610,
        "northern approach canal joining the city moat at Pingmen",
        24.0,
        48.0,
        SUZHOU_HIST,
    ),
]

# Approximate WGS84 locations of historic Suzhou gates used to cut clean openings in the wall ring.
HISTORIC_GATES = [
    ("Changmen", 31.3143, 120.6004),
    ("Xumen", 31.2983, 120.6064),
    ("Panmen", 31.2896, 120.6120),
    ("Shemen", 31.2903, 120.6258),
    ("Fengmen", 31.2994, 120.6386),
    ("Xiangmen", 31.3119, 120.6369),
    ("Loumen", 31.3248, 120.6357),
    ("Qimen", 31.3318, 120.6256),
    ("Pingmen", 31.3292, 120.6114),
]


@traced
def to_m(g):
    return shapely.transform(g, lambda c: (c - [LON0, LAT0]) * [SX, SY])


@traced
def to_deg_pts(coords):
    return [(LAT0 + y / SY, LON0 + x / SX) for x, y in coords]


def _dist(a, b):
    return math.hypot(b[0] - a[0], b[1] - a[1])


def _length(pts):
    return sum(_dist(a, b) for a, b in zip(pts, pts[1:]))


def _simplify_xy(pts, tol):
    if len(pts) < 3:
        return list(pts)
    line = LineString(pts).simplify(tol, preserve_topology=False)
    return list(line.coords)


def _parts(g):
    if g.is_empty:
        return []
    if g.geom_type == "LineString":
        return [g]
    if hasattr(g, "geoms"):
        out = []
        for sub in g.geoms:
            out.extend(_parts(sub))
        return out
    return []


def _load_data(cache: Path | None):
    if cache and (cache / "suzhou_water.pkl").exists() and (cache / "suzhou_walls.pkl").exists():
        with open(cache / "suzhou_water.pkl", "rb") as fh:
            water = pickle.load(fh)
        with open(cache / "suzhou_walls.pkl", "rb") as fh:
            walls = pickle.load(fh)
        return water, walls
    water = made.overture("base", "water", ["names", "class", "subtype", "geometry"], BOX)
    infra = made.overture(
        "base", "infrastructure", ["names", "class", "subtype", "geometry"], OLD_WALL_BOX
    )
    walls = [r for r in infra if r.get("class") == "city_wall"]
    if cache:
        cache.mkdir(parents=True, exist_ok=True)
        with open(cache / "suzhou_water.pkl", "wb") as fh:
            pickle.dump(water, fh)
        with open(cache / "suzhou_walls.pkl", "wb") as fh:
            pickle.dump(walls, fh)
    return water, walls


def _trace_skeleton(skel: np.ndarray):
    """Trace a binary 1-pixel skeleton into polylines of (col, row) coordinates."""
    ys, xs = np.nonzero(skel)
    pixels = set(zip(xs.tolist(), ys.tolist()))
    adj = {}
    for x, y in pixels:
        adj[(x, y)] = [
            (x + dx, y + dy)
            for dx in (-1, 0, 1)
            for dy in (-1, 0, 1)
            if (dx or dy) and (x + dx, y + dy) in pixels
        ]
    visited = set()
    lines = []

    def edge(a, b):
        return (a, b) if a < b else (b, a)

    starts = [p for p, nbrs in adj.items() if len(nbrs) != 2]
    for p in starts + list(pixels):
        for q in adj[p]:
            e = edge(p, q)
            if e in visited:
                continue
            line = [p, q]
            visited.add(e)
            cur, prev = q, p
            while len(adj[cur]) == 2:
                nxts = [n for n in adj[cur] if n != prev and edge(cur, n) not in visited]
                if not nxts:
                    break
                nxt = nxts[0]
                visited.add(edge(cur, nxt))
                line.append(nxt)
                prev, cur = cur, nxt
            lines.append(line)
    return lines


def _prune_lines(lines):
    """Drop short spurs and collapse tiny junction knots (same idea as bake_city_walls.py)."""
    while True:
        ends = defaultdict(int)
        for line in lines:
            ends[line[0]] += 1
            ends[line[-1]] += 1
        kept = [
            line
            for line in lines
            if not (
                line[0] != line[-1]
                and (ends[line[0]] == 1 or ends[line[-1]] == 1)
                and _length(line) < SPUR_M
            )
            and not (line[0] == line[-1] and ends[line[0]] > 2 and _length(line) < SPUR_M)
        ]
        if len(kept) < len(lines):
            lines = kept
            continue
        knot = next(
            (
                i
                for i, line in enumerate(lines)
                if line[0] != line[-1]
                and ends[line[0]] >= 3
                and ends[line[-1]] >= 3
                and _length(line) < KNOT_M
            ),
            None,
        )
        if knot is None:
            return lines
        a, b = lines[knot][0], lines[knot][-1]
        mid = ((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0)
        lines = [
            [
                mid if line[0] in (a, b) else line[0],
                *line[1:-1],
                mid if line[-1] in (a, b) else line[-1],
            ]
            for i, line in enumerate(lines)
            if i != knot
        ]


def _extract_moat(water):
    moat_lines = [
        to_m(shapely.from_wkb(r["geometry"]))
        for r in water
        if (r.get("names") or {}).get("primary") == "外城河"
        and shapely.from_wkb(r["geometry"]).geom_type == "LineString"
    ]
    polys = list(polygonize(unary_union(moat_lines)))
    if not polys:
        raise SystemExit("could not polygonize Suzhou outer moat (外城河)")
    return max(polys, key=lambda p: p.area)


def _measure_width(line, water_union, default_w, min_w, max_w):
    buf = line.buffer(45.0, cap_style="flat")
    area = water_union.intersection(buf).area
    if area <= 0.0 or line.length <= 0.0:
        return round(default_w)
    w = area / line.length
    return round(min(max(w, min_w), max_w))


def _outer_reaches(water, moat_ring, water_union):
    out = []
    # Split the moat into two halves (W/S and N/E) so each piece is a clean open polyline.
    ring_coords = _simplify_xy(list(moat_ring.exterior.coords), SIMPLIFY_OUTER_M)
    if ring_coords[0] != ring_coords[-1]:
        ring_coords.append(ring_coords[0])
    mid = len(ring_coords) // 2
    moat_halves = [ring_coords[: mid + 1], ring_coords[mid:]]
    for idx, pts in enumerate(moat_halves, 1):
        line = LineString(pts)
        w = _measure_width(line, water_union, 42.0, 28.0, 58.0)
        out.append((
            f"suzhou-outer-moat-{idx}",
            "Huancheng He (Outer City Moat)",
            w,
            [{
                "from": -514,
                "state": "water",
                "caption": "outer moat dug with Helü's walled city in 514 BCE",
                "sources": [SUZHOU_HIST, OSM_SRC, f"measured mean width from OpenStreetMap water: {w} m"],
            }],
            to_deg_pts(pts),
        ))

    clip_box = to_m(shapely.box(*BOX))
    for osm_name, slug, from_year, caption, default_w, max_w, hist_src in NAMED_OUTER:
        segs = []
        for r in water:
            if (r.get("names") or {}).get("primary") != osm_name:
                continue
            g = to_m(shapely.from_wkb(r["geometry"]))
            if g.geom_type != "LineString":
                continue
            inter = g.intersection(clip_box).difference(moat_ring.buffer(-15.0))
            segs.extend(_parts(inter))
        if not segs:
            continue
        u = unary_union(segs)
        merged = linemerge(u) if u.geom_type == "MultiLineString" else u
        parts = sorted(_parts(merged), key=lambda p: -p.length)
        k = 0
        for p in parts:
            if p.length < 150.0:
                continue
            k += 1
            pts = _simplify_xy(list(p.coords), SIMPLIFY_OUTER_M)
            if len(pts) < 2:
                continue
            w = _measure_width(p, water_union, default_w, 10.0, max_w)
            out.append((
                f"suzhou-{slug}-{k}",
                osm_name,
                w,
                [{
                    "from": from_year,
                    "state": "water",
                    "caption": caption,
                    "sources": [hist_src, OSM_SRC, f"measured mean width from OpenStreetMap water: {w} m"],
                }],
                to_deg_pts(pts),
            ))
    return out


def _inner_reaches(water, moat_ring):
    inner_mask = moat_ring.buffer(-45.0)
    kept_polys = []
    for r in water:
        if r.get("subtype") not in ("canal", "water", "river"):
            continue
        g = to_m(shapely.from_wkb(r["geometry"]))
        if g.geom_type not in ("Polygon", "MultiPolygon"):
            continue
        inter = g.intersection(inner_mask)
        if inter.is_empty:
            continue
        for p in (inter.geoms if inter.geom_type == "MultiPolygon" else [inter]):
            if p.area < 400.0:
                continue
            perim = p.exterior.length
            circ = 4.0 * math.pi * p.area / max(perim * perim, 1.0)
            if circ < 0.22:
                kept_polys.append(p)
    merged = unary_union(kept_polys)
    minx, miny, maxx, maxy = inner_mask.bounds
    nx = int(math.ceil((maxx - minx) / CELL_M)) + 2
    ny = int(math.ceil((maxy - miny) / CELL_M)) + 2
    img = Image.new("L", (nx, ny), 0)
    draw = ImageDraw.Draw(img)
    for p in (merged.geoms if hasattr(merged, "geoms") else [merged]):
        if p.geom_type == "Polygon":
            draw.polygon([((x - minx) / CELL_M, (y - miny) / CELL_M) for x, y in p.exterior.coords], fill=1)
            for hole in p.interiors:
                draw.polygon([((x - minx) / CELL_M, (y - miny) / CELL_M) for x, y in hole.coords], fill=0)
    grid = np.array(img, dtype=bool)
    dist_m = distance_transform_edt(grid) * CELL_M
    skel = skeletonize(grid)
    raw = _trace_skeleton(skel)
    m_lines = [
        [(minx + cx * CELL_M, miny + cy * CELL_M) for cx, cy in line]
        for line in raw
        if len(line) >= 2
    ]
    pruned = _prune_lines(m_lines)
    # Keep only meaningful canal runs; drop tiny stub fragments.
    out = []
    idx = 0
    for pts in sorted(pruned, key=lambda l: -_length(l)):
        if _length(pts) < MIN_INNER_LEN_M:
            continue
        simp = _simplify_xy(pts, SIMPLIFY_INNER_M)
        if len(simp) < 2:
            continue
        # Measure width from the distance transform along the polyline pixels.
        ws = []
        for x, y in pts:
            ix = int(np.clip(round((x - minx) / CELL_M), 0, nx - 1))
            iy = int(np.clip(round((y - miny) / CELL_M), 0, ny - 1))
            ws.append(2.0 * float(dist_m[iy, ix]))
        width = round(min(max(float(np.median(ws)) if ws else 8.0, 6.0), 18.0))
        idx += 1
        out.append((
            f"suzhou-inner-{idx}",
            "Old City Canal",
            width,
            [{
                "from": -514,
                "state": "water",
                "caption": "internal canal of the old walled city, mapped on the 1229 Pingjiang Tu",
                "sources": [SUZHOU_HIST, OSM_SRC, f"median skeleton width from OpenStreetMap water: {width} m"],
            }],
            to_deg_pts(simp),
        ))
    return out


def _wall_courses(moat_ring, wall_rows):
    """Build Suzhou's wall circuit from the moat ring inset inward, nudged onto surviving wall traces."""
    raw_ring = moat_ring.buffer(-WALL_INSET_M).exterior
    wall_geoms = [to_m(shapely.from_wkb(r["geometry"])).centroid for r in wall_rows]
    # Nudge ring vertices smoothly toward nearby surviving city_wall centroids (within 65 m).
    coords = list(raw_ring.coords)
    # Densify roughly every 60 m before snapping/simplifying.
    dense = []
    step = 60.0
    n_seg = max(1, int(math.ceil(raw_ring.length / step)))
    for i in range(n_seg):
        p = raw_ring.interpolate(i * raw_ring.length / n_seg)
        dense.append((p.x, p.y))
    # Build target offset from nearby surviving wall polygons (weighted moving average).
    offsets = []
    for x, y in dense:
        pt = Point(x, y)
        # Measure distance along the local inward normal toward the nearest wall polygon.
        best_d = 999.0
        best_delta = 0.0
        for r in wall_rows:
            g = to_m(shapely.from_wkb(r["geometry"]))
            if not g.is_empty and g.distance(pt) < 90.0:
                nearest = shapely.ops.nearest_points(g, pt)[0]
                if moat_ring.contains(nearest):
                    d_moat_wall = moat_ring.exterior.distance(nearest)
                    delta = d_moat_wall - WALL_INSET_M
                    if g.distance(pt) < best_d:
                        best_d = g.distance(pt)
                        best_delta = delta
        offsets.append(best_delta if best_d < 90.0 else None)
    # Smoothly interpolate wall offset around the loop using circular Gaussian weights.
    known = [(i, o) for i, o in enumerate(offsets) if o is not None]
    final_pts = []
    base = LineString([*dense, dense[0]])
    for i, (x, y) in enumerate(dense):
        if known:
            wsum = 0.0
            osum = 0.0
            for j, o in known:
                dk = min(abs(i - j), len(dense) - abs(i - j))
                w = math.exp(-(dk * dk) / (2.0 * 6.0 * 6.0))
                wsum += w
                osum += w * o
            inset = max(25.0, min(115.0, WALL_INSET_M + osum / max(wsum, 1e-6)))
        else:
            inset = WALL_INSET_M
        # Move radially inward/outward relative to moat exterior along local normal.
        prev_p = dense[(i - 1) % len(dense)]
        next_p = dense[(i + 1) % len(dense)]
        tx, ty = next_p[0] - prev_p[0], next_p[1] - prev_p[1]
        tlen = math.hypot(tx, ty) or 1.0
        # Test which normal points inside moat_ring.
        nx, ny = -ty / tlen, tx / tlen
        if not moat_ring.contains(Point(x + nx * 10.0, y + ny * 10.0)):
            nx, ny = -nx, -ny
        shift = inset - WALL_INSET_M
        final_pts.append((x + nx * shift, y + ny * shift))

    closed = LineString([*final_pts, final_pts[0]]).simplify(WALL_SIMPLIFY_M, preserve_topology=True)
    # Cut gate openings snapped cleanly onto the wall line (wider at Panmen for its landmark barbican).
    cutters = []
    for gname, gla, glo in HISTORIC_GATES:
        gx, gy = (glo - LON0) * SX, (gla - LAT0) * SY
        snapped = shapely.ops.nearest_points(closed, Point(gx, gy))[0]
        half = 32.0 if gname == "Panmen" else GATE_HALF_M
        cutters.append(snapped.buffer(half))
    cut = closed.difference(unary_union(cutters))
    runs = sorted(_parts(linemerge(cut) if cut.geom_type == "MultiLineString" else cut), key=lambda g: -g.length)
    courses = []
    for r in runs:
        if r.length < 100.0:
            continue
        pts = _simplify_xy(list(r.coords), 10.0)
        if len(pts) >= 2:
            courses.append([[round(la, 6), round(lo, 6)] for la, lo in to_deg_pts(pts)])
    return courses


def _parse_tfl(data: bytes):
    assert data[:4] == b"TFL1", "bad walls.tfl magic"
    count = struct.unpack_from("<I", data, 4)[0]
    pos = 8
    sections = []
    for _ in range(count):
        era, build, built, n = struct.unpack_from("<BBhI", data, pos)
        pos += 8
        pts = []
        for _ in range(n):
            la, lo = struct.unpack_from("<ii", data, pos)
            pos += 8
            pts.append((la / 1e6, lo / 1e6))
        sections.append((era, build, built, pts))
    assert pos == len(data), "trailing bytes in walls.tfl"
    return sections


def _encode_tfl(sections):
    out = bytearray(b"TFL1")
    out += struct.pack("<I", len(sections))
    for era, build, built, pts in sections:
        out += struct.pack("<BBhI", era, build, built, len(pts))
        for la, lo in pts:
            out += struct.pack("<ii", round(la * 1e6), round(lo * 1e6))
    return bytes(out)


def _update_walls(courses):
    cfg = json.loads(WALLS_JSON.read_text("utf-8"))
    # Remove any previous Suzhou entries so reruns are idempotent.
    cfg["walls"] = [w for w in cfg["walls"] if w["id"] not in ("suzhou-earth", "suzhou-brick")]
    new_entries = [
        {
            "id": "suzhou-earth",
            "name": "Walls of Helü's Great City (Suzhou)",
            "city": "Suzhou",
            "at": [LAT0, LON0],
            "half_km": [2.4, 2.8],
            "built": -514,
            "until": 922,
            "build": "earth",
            "source": f"{SUZHOU_HIST}; course inset from OpenStreetMap 外城河 and fitted to surviving barrier=city_wall segments ({RELEASE}) with openings at the historic gates (tools/bakers/bake_suzhou.py)",
            "courses": courses,
        },
        {
            "id": "suzhou-brick",
            "name": "Suzhou city wall (brick ramparts)",
            "city": "Suzhou",
            "at": [LAT0, LON0],
            "half_km": [2.4, 2.8],
            "built": 922,
            "until": 1958,
            "build": "rampart",
            "source": f"{SUZHOU_HIST}; brick-faced ramparts rebuilt under Wuyue (Qian Yuanliao) in 922 CE, depicted on the 1229 Pingjiang Tu, demolished 1958; course from OpenStreetMap ({RELEASE})",
            "courses": courses,
        },
    ]
    cfg["walls"].extend(new_entries)
    # Write one wall per line matching existing walls.json style.
    header = {k: v for k, v in cfg.items() if k != "walls"}
    h_str = json.dumps(header, ensure_ascii=False)[:-1]
    lines = [json.dumps(w, ensure_ascii=False) for w in cfg["walls"]]
    WALLS_JSON.write_text(h_str + ', "walls": [\n  ' + ",\n  ".join(lines) + "\n]}\n", "utf-8")

    # Preserve all non-Suzhou binary sections in walls.tfl byte-for-byte.
    existing = _parse_tfl(WALLS_TFL.read_bytes())
    kept = [
        s for s in existing
        if not (31.27 <= s[3][0][0] <= 31.35 and 120.58 <= s[3][0][1] <= 120.66 and s[2] in (-514, 922))
    ]
    for pts in courses:
        kept.append((ERA_CITY, BUILD_EARTH, -514, [(la, lo) for la, lo in pts]))
    for pts in courses:
        kept.append((ERA_CITY, BUILD_RAMPART, 922, [(la, lo) for la, lo in pts]))
    WALLS_TFL.write_bytes(_encode_tfl(kept))
    print(f"walls: {len(courses)} runs x2 eras appended -> {len(kept)} total sections in {WALLS_TFL}")


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--cache", type=Path, default=None)
    parser.add_argument("--apply-walls", action="store_true")
    args = parser.parse_args()
    configure(None)

    water, wall_rows = _load_data(args.cache)
    moat_ring = _extract_moat(water)
    water_polys = [
        to_m(shapely.from_wkb(r["geometry"]))
        for r in water
        if r.get("subtype") in ("canal", "water", "river")
        and shapely.from_wkb(r["geometry"]).geom_type in ("Polygon", "MultiPolygon")
    ]
    water_union = unary_union(water_polys)

    reaches_raw = _outer_reaches(water, moat_ring, water_union) + _inner_reaches(water, moat_ring)
    reaches = []
    courses = []
    total_segs = 0
    for rid, name, width_m, stages, pts in reaches_raw:
        reaches.append({
            "id": rid,
            "name": name,
            "width_m": float(width_m),
            "depth_m": DEPTH_M,
            "painted": True,
            "stages": stages,
        })
        courses.append((rid, pts))
        total_segs += len(pts) - 1

    print(f"canals: {len(reaches)} reaches, {total_segs} segments")
    if total_segs > 2500:
        raise SystemExit(f"too many canal segments ({total_segs}); increase simplify tolerance")

    suzhou_src = canal_sources.SOURCES / "suzhou.json"
    if not suzhou_src.exists():
        suzhou_src.write_text('{"canal":{"id":"suzhou-canals","name":"Canals of Suzhou","reaches":[]},"courses":[]}\n')
    canal_sources.update("suzhou", courses, reaches)
    print(f"wrote {suzhou_src}")

    if args.apply_walls:
        wc = _wall_courses(moat_ring, wall_rows)
        tot_km = sum(
            _length([((lo - LON0) * SX, (la - LAT0) * SY) for la, lo in c]) for c in wc
        ) / 1000.0
        print(f"wall circuit: {len(wc)} runs, {tot_km:.2f} km total")
        _update_walls(wc)


if __name__ == "__main__":
    main()
