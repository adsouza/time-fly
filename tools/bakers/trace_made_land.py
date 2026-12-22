#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "shapely>=2", "pyarrow", "fsspec", "aiohttp", "requests", "zstandard"]
# ///
"""Trace made land (`data/hydrology/made_land.json`): ground filled out of a harbour, which the
game draws as water before the year it was made (`timefly_core::hydrology::made_land`).

Each piece below names the street that marked an old shore and the way out over the water from
it. Its outline is the strip from that street's centreline out over the water, clipped to
today's land (the harbour box's shore in `harbours.bin`, the island the street is on) widened
by REACH_M, so its seaward side lies past today's shore and never reaches the far bank.
Centrelines are OpenStreetMap's street segments from the Overture Maps transportation theme,
binned along the street so parallel carriageways merge.

    uv run --script packaging/trace_made_land.py data/hydrology/harbours.bin data/hydrology/made_land.json
"""

import json
import math
import os
import pickle
import re
import struct
import sys
from pathlib import Path

import fsspec
import numpy as np
import pyarrow.parquet as pq
import requests
import shapely
import zstandard
from shapely.geometry import LineString, Point, Polygon, box
from shapely.ops import unary_union

_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import configure, traced

RELEASE = "2026-11-18.0"
BASE = "https://overturemaps-us-west-2.s3.us-west-2.amazonaws.com/"
# The seaward side lies this far (m) out past today's shore.
REACH_M = 80.0
# How far (m) the strip runs out from its street (clipped to the reach).
STRIP_M = 1500.0
METRES_PER_DEG = 111_195.0

LOWER_MANHATTAN = (
    "Wikipedia, Lower Manhattan expansion (the original shore along Pearl, Cherry and Greenwich "
    "streets; Water Street 1730, Front Street 1780, South Street 1800; the Battery from 1855; "
    "Battery Park City's fill finished July 1976); street lines from OpenStreetMap via Overture "
    f"Maps {RELEASE}"
)

# Each area: the harbour box, a point on the island its streets stand on, the box to read
# streets from ([west, south, east, north]), and its pieces: id, name, made_ce, a note before the
# shared source, the streets (name and a [west, south, east, north] filter on their points),
# the street's bearing (degrees, along it; or the bearing and the bin length in metres, for a
# street with many carriageways and ramps), the bearing out over the water, and how far (m) the
# centreline runs on past its ends (so neighbouring pieces overlap). An optional "dry" ring ([lat,
# lon]) is ground that stood before every fill, cut out of the pieces.
AREAS = [
    {
        "harbour": "new-york",
        "island": (-74.008, 40.710),
        "bbox": (-74.025, 40.698, -73.965, 40.722),
        "source": LOWER_MANHATTAN,
        # New Amsterdam's strand on the Castello Plan (1660): the houses along Pearl Street and
        # Fort Amsterdam (OpenHistoricalMap) stood behind it, seaward of today's street lines.
        "dry": [
            (40.7060, -74.0138), (40.7056, -74.0151), (40.7046, -74.0156), (40.7036, -74.0154),
            (40.7029, -74.0148), (40.7025, -74.0142), (40.7023, -74.0133), (40.7023, -74.0126),
            (40.7027, -74.0117), (40.7031, -74.0110), (40.7036, -74.0103), (40.7050, -74.0110),
        ],
        "pieces": [
            ("manhattan-pearl-street", "Lower Manhattan's East River shore, Pearl Street out to Water Street", 1730, "",
             [("Pearl Street", (-74.0135, -90, -74.0002, 40.7097))], 60, 135, 120),
            ("manhattan-water-street", "Lower Manhattan's East River shore, Water Street out to Front Street", 1780, "",
             [("Water Street", (-180, -90, -74.0002, 90))], 55, 135, 120),
            ("manhattan-front-street", "Lower Manhattan's East River shore, Front Street out to South Street", 1800, "",
             [("Water Street", (-180, -90, -74.0105, 90)), ("Front Street", (-180, -90, -74.0002, 90))], 55, 135, 120),
            ("manhattan-cherry-street", "The East River shore from Dover Street to Montgomery Street, Cherry Street out to South Street", 1800,
             "South Street's extension of about 1800 reached past Dover Street to Corlears Hook over the next decades (any year between the 1776 and 1857 stops draws the same).",
             [("Pearl Street", (-74.0006, 40.7088, -74.0, 40.71)), ("Cherry Street", (-180, -90, -73.985, 90))], 80, 170, 250),
            ("manhattan-the-battery", "The Battery, State Street out", 1870,
             "Filled from 1855 and joined to Castle Garden about 1869 (Wikipedia, Castle Clinton), so the 1857 stop still draws Castle Garden on its island; 1870 for its finished outline (any year between the 1857 and 1929 stops draws the same).",
             [("State Street", (-180, -90, 180, 90))], 160, 225, 120),
            ("manhattan-greenwich-street", "Lower Manhattan's Hudson shore, Greenwich Street out to West Street", 1830,
             "Filled out through Washington Street to West Street, the waterfront street lined with piers, by about 1830 (approximate); the Department of Docks' bulkhead, begun in 1871, only widened West Street, too narrow a strip to draw apart (any year between the 1776 and 1857 stops draws the same).",
             [("Greenwich Street", (-180, -90, 180, 40.7175))], 15, 270, 120),
            ("battery-park-city", "Battery Park City, West Street out", 1976, "",
             [("West Street", (-180, 40.704, -74.0115, 40.718))], (15, 120), 270, 120),
        ],
    },
]

# Pieces drawn by hand, as written: no street marks their old shore.
BY_HAND = [
    {
        "id": "batavia-shore",
        "name": "The shore north of Batavia's castle",
        "made_ce": 1750,
        "source": (
            "Batavia Castle (1619 to 1809) stood at the Ciliwung's mouth, with a wall and a gate on "
            "the sea (Wikipedia, Batavia Castle); the river's mud has since carried the shore out "
            "past it. Drawn by hand from the castle's site, approximate; any year between the 1655 "
            "and 1776 stops draws the same."
        ),
        "ring": [
            [-6.096, 106.765], [-6.112, 106.783], [-6.1225, 106.798], [-6.1262, 106.806],
            [-6.1266, 106.8165], [-6.1235, 106.829], [-6.112, 106.852], [-6.097, 106.88],
            [-6.088, 106.88], [-6.088, 106.765],
        ],
    },
]


@traced
def segments(bbox, names):
    """Named road segments meeting `bbox`: [(name, [(lon, lat), ...])]."""
    prefix = f"release/{RELEASE}/theme=transportation/type=segment/"
    keys, token = [], None
    while True:
        params = {"list-type": "2", "prefix": prefix}
        if token:
            params["continuation-token"] = token
        text = requests.get(BASE, params=params, timeout=60).text
        keys += re.findall(r"<Key>([^<]*)</Key>", text)
        m = re.search(r"<NextContinuationToken>([^<]*)</NextContinuationToken>", text)
        if not m:
            break
        token = m.group(1)
    w, s, e, n = bbox
    fs = fsspec.filesystem("http")
    out = []
    for key in keys:
        f = pq.ParquetFile(fs.open(BASE + key, block_size=4 << 20))
        md = f.metadata
        idx = {md.schema.column(i).path: i for i in range(md.num_columns)}
        groups = []
        for g in range(md.num_row_groups):
            stat = lambda p: md.row_group(g).column(idx[p]).statistics
            if stat("bbox.xmax").min is None:
                continue
            if stat("bbox.xmin").min <= e and stat("bbox.xmax").max >= w and stat("bbox.ymin").min <= n and stat("bbox.ymax").max >= s:
                groups.append(g)
        if not groups:
            continue
        for row in f.read_row_groups(groups, columns=["names", "geometry", "bbox", "subtype"]).to_pylist():
            b = row["bbox"]
            if b["xmax"] < w or b["xmin"] > e or b["ymax"] < s or b["ymin"] > n:
                continue
            name = (row["names"] or {}).get("primary")
            if name in names and row["subtype"] == "road":
                out.append((name, list(shapely.from_wkb(row["geometry"]).coords)))
    return out


@traced
def cached(key, get):
    """`get()`, kept in $TRACE_CACHE (a directory) between runs when set."""
    cache = os.environ.get("TRACE_CACHE")
    path = cache and Path(cache) / f"{key}.pkl"
    if path and path.exists():
        return pickle.loads(path.read_bytes())
    got = get()
    if path:
        path.write_bytes(pickle.dumps(got))
    return got


@traced
def overture(theme, kind, columns, bbox):
    """Rows of an Overture Maps theme/type whose bounding boxes meet `bbox`."""
    prefix = f"release/{RELEASE}/theme={theme}/type={kind}/"
    keys, token = [], None
    while True:
        params = {"list-type": "2", "prefix": prefix}
        if token:
            params["continuation-token"] = token
        text = requests.get(BASE, params=params, timeout=60).text
        keys += re.findall(r"<Key>([^<]*)</Key>", text)
        m = re.search(r"<NextContinuationToken>([^<]*)</NextContinuationToken>", text)
        if not m:
            break
        token = m.group(1)
    w, s, e, n = bbox
    fs = fsspec.filesystem("http")
    out = []
    for key in keys:
        f = pq.ParquetFile(fs.open(BASE + key, block_size=4 << 20))
        md = f.metadata
        idx = {md.schema.column(i).path: i for i in range(md.num_columns)}
        groups = []
        for g in range(md.num_row_groups):
            group = md.row_group(g)
            stat = lambda p, group=group, idx=idx: group.column(idx[p]).statistics
            if stat("bbox.xmax").min is None:
                continue
            if stat("bbox.xmin").min <= e and stat("bbox.xmax").max >= w and stat("bbox.ymin").min <= n and stat("bbox.ymax").max >= s:
                groups.append(g)
        if not groups:
            continue
        for row in f.read_row_groups(groups, columns=columns + ["bbox"]).to_pylist():
            b = row["bbox"]
            if b["xmax"] < w or b["xmin"] > e or b["ymax"] < s or b["ymin"] > n:
                continue
            out.append(row)
        print(f"{theme}/{kind}: {len(out)} rows", file=sys.stderr)
    return out


@traced
def harbour_land(path, harbour, bbox, metres):
    """Today's land in `bbox` from the harbour box's signed distances, in local metres."""
    blob = open(path, "rb").read()
    assert blob[:4] == b"TFH1"
    p = 8
    for _ in range(struct.unpack_from("<I", blob, 4)[0]):
        n = blob[p]
        ident = blob[p + 1 : p + 1 + n].decode()
        p += 1 + n
        w, s, cell, cols, rows, length = struct.unpack_from("<dddIII", blob, p)
        p += struct.calcsize("<dddIII")
        packed = blob[p : p + length]
        p += length
        if ident != harbour:
            continue
        grid = np.frombuffer(zstandard.ZstdDecompressor().decompress(packed, max_output_size=cols * rows), dtype=np.int8)
        grid = grid.reshape(rows, cols)
        cells = []
        for j in range(rows):
            lat = s + j * cell
            if not bbox[1] - 0.005 < lat < bbox[3] + 0.005:
                continue
            for i in range(cols):
                lon = w + i * cell
                if bbox[0] - 0.005 < lon < bbox[2] + 0.005 and grid[j, i] > 0:
                    # A hair over a cell, so neighbours join into one island.
                    x0, y0 = metres(lon - cell * 0.51, lat - cell * 0.51)
                    x1, y1 = metres(lon + cell * 0.51, lat + cell * 0.51)
                    cells.append(box(x0, y0, x1, y1))
        return unary_union(cells)
    raise SystemExit(f"no harbour box {harbour}")


@traced
def centreline(points, bearing, step=30.0):
    """A street's centreline along `bearing`: its points binned by distance along it, each bin's
    median across it, so parallel carriageways merge."""
    a = (math.sin(math.radians(bearing)), math.cos(math.radians(bearing)))
    b = (a[1], -a[0])
    bins = {}
    for x, y in points:
        t, u = x * a[0] + y * a[1], x * b[0] + y * b[1]
        bins.setdefault(int(t // step), []).append((t, u))
    line = []
    for k in sorted(bins):
        v = bins[k]
        t = sum(q[0] for q in v) / len(v)
        u = float(np.median([q[1] for q in v]))
        line.append((t * a[0] + u * b[0], t * a[1] + u * b[1]))
    return LineString(line).simplify(8)


@traced
def extended(line, by):
    c = list(line.coords)

    def past(p, q):
        dx, dy = p[0] - q[0], p[1] - q[1]
        d = math.hypot(dx, dy) or 1.0
        return (p[0] + dx / d * by, p[1] + dy / d * by)

    return LineString([past(c[0], c[1])] + c + [past(c[-1], c[-2])])


@traced
def trace(area, harbours_path):
    lon0 = (area["bbox"][0] + area["bbox"][2]) / 2
    lat0 = (area["bbox"][1] + area["bbox"][3]) / 2
    kx = math.cos(math.radians(lat0)) * METRES_PER_DEG
    metres = lambda lon, lat: ((lon - lon0) * kx, (lat - lat0) * METRES_PER_DEG)
    degrees = lambda x, y: (lon0 + x / kx, lat0 + y / METRES_PER_DEG)
    land = harbour_land(harbours_path, area["harbour"], area["bbox"], metres)
    parts = list(getattr(land, "geoms", [land]))
    island = next(q for q in parts if q.contains(Point(metres(*area["island"]))))
    reach = island.buffer(REACH_M).buffer(-20).buffer(20)
    dry = Polygon([metres(lon, lat) for lat, lon in area.get("dry", [])])
    names = {name for piece in area["pieces"] for name, _ in piece[4]}
    segs = segments(area["bbox"], names)
    out = []
    for pid, name, made, note, streets, along, out_bearing, past_m in area["pieces"]:
        points = [
            metres(lon, lat)
            for street, (w, s, e, n) in streets
            for seg_name, coords in segs
            if seg_name == street
            for lon, lat in coords
            if w <= lon <= e and s <= lat <= n
        ]
        bearing, step = along if isinstance(along, tuple) else (along, 30.0)
        line = extended(centreline(points, bearing, step), past_m)
        v = (math.sin(math.radians(out_bearing)) * STRIP_M, math.cos(math.radians(out_bearing)) * STRIP_M)
        c = list(line.coords)
        strip = Polygon(c + [(x + v[0], y + v[1]) for x, y in reversed(c)]).buffer(0)
        poly = strip.intersection(reach).difference(dry)
        if poly.geom_type != "Polygon":
            poly = max(poly.geoms, key=lambda q: q.area)
        poly = poly.simplify(6)
        ring = [[round(degrees(x, y)[1], 6), round(degrees(x, y)[0], 6)] for x, y in list(poly.exterior.coords)[:-1]]
        source = (note + " " if note else "") + area["source"]
        out.append({"id": pid, "name": name, "made_ce": made, "source": source, "ring": ring})
        print(f"{pid}: {len(ring)} points, {poly.area / 1e4:.1f} ha", file=sys.stderr)
    return out


COMMENT = (
    "Made land: ground filled out of a harbour or drained out of the sea, drawn as water before "
    "made_ce (the year the fill reached the outline's seaward edge, or the polder fell dry). Rings "
    "are [lat, lon] degrees, their seaward side drawn out past today's shore (OpenStreetMap via "
    f"Overture Maps {RELEASE}; ODbL 1.0, see data/README.md \"Made land\"): harbour fill traced "
    "along the streets that marked each old shore and clipped to today's shore "
    f"{REACH_M:.0f} m out by packaging/trace_made_land.py; polders traced from their boundaries "
    "less water by packaging/trace_polders.py. Pieces marked dug are the other way round: water "
    "dug out of the land (a canal), drawn as ground before made_ce, the year it was flooded; "
    "traced by packaging/trace_canals.py; Amsterdam's IJ, lakes and canals by "
    "packaging/trace_amsterdam.py. A piece's holes (old islands in a polder) are no part of "
    "it. Read by timefly_core::hydrology::made_land."
)


@traced
def write(out_path, pieces):
    """Writes `pieces` as the made land table, one piece to a few lines."""
    lines = ["{", f"  \"comment\": {json.dumps(COMMENT)},", "  \"pieces\": ["]
    for k, p in enumerate(pieces):
        points = lambda r: ", ".join(f"[{a:.6f}, {b:.6f}]" for a, b in r)
        ring = points(p["ring"])
        dug = ' "dug": true,' if p.get("dug") else ""
        holes = ""
        if p.get("holes"):
            holes = ",\n     \"holes\": [" + ", ".join(f"[{points(h)}]" for h in p["holes"]) + "]"
        lines.append(
            f"    {{\"id\": {json.dumps(p['id'])}, \"name\": {json.dumps(p['name'])}, \"made_ce\": {p['made_ce']},\n"
            f"     \"source\": {json.dumps(p['source'])},{dug}\n"
            f"     \"ring\": [{ring}]{holes}}}" + ("," if k < len(pieces) - 1 else "")
        )
    lines += ["  ]", "}"]
    with open(out_path, "w") as f:
        f.write("\n".join(lines) + "\n")


@traced
def update(out_path, pieces):
    """Writes `pieces` into the made land table at `out_path`, each in place of the piece with its
    id (new ones at the end), keeping every other piece (each trace script owns its own). A
    piece now cut into fewer parts drops its old numbered parts ("west-kowloon-3")."""
    with open(out_path) as f:
        table = json.load(f)["pieces"]
    ours = {p["id"]: p for p in pieces}
    base = lambda i: re.sub(r"-\d+$", "", i)
    traced = {base(i) for i in ours} | set(ours)
    table = [p for p in table if p["id"] in ours or (p["id"] not in traced and base(p["id"]) not in traced)]
    kept = [ours.pop(p["id"], p) for p in table]
    write(out_path, kept + [p for p in pieces if p["id"] in ours])


@traced
def main(harbours_path, out_path):
    update(out_path, [p for area in AREAS for p in trace(area, harbours_path)] + BY_HAND)


if __name__ == "__main__":
    configure(None)
    main(*sys.argv[1:3])
