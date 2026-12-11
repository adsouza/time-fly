#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["shapely>=2", "pyarrow", "fsspec", "aiohttp", "requests"]
# ///
"""Bake Venice's Grand Canal into `canals.tfc`, beside the reaches already there (the Grand
Canal of China's and the Panama Canal's), replacing its own reaches (REACHES; the rii are
`bake_venice_rii.py`'s).

The region's texels are about 293 m apart and the Grand Canal is 30 to 90 m wide, so the
harbour bake leaves Venice's canals out of the shore (`min_water_m` in
`data/hydrology/harbours.json`) and the canal is `painted` in `data/landmarks/canals.json`: the
terrain paint draws it as water at its true width (`timefly_core::landmarks::canals::water_marks`),
as it does the rii and Amsterdam's grachten. Before, the few texels that fell on the widened
canal drew it as a string of round pools, and then its graded dish a band too wide for it.

The course is OpenStreetMap's centreline of the Canal Grande (`waterway=canal`), as Overture
Maps' base theme carries it (release RELEASE, type `water`, lines of class `canal` named
"Canal Grande" inside BOX), chained from the Bacino di San Marco to the station, resampled to
RESAMPLE_M and simplified to SIMPLIFY_M.

    uv run --script packaging/bake_venice.py crates/timefly/assets/landmarks/canals.tfc

The layout is `bake_canals.py`'s.
"""

import math
import re
import struct
import sys
from pathlib import Path

_BAKE = str(Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import configure, traced

RELEASE = "2026-11-18.0"
HOST = "https://overturemaps-us-west-2.s3.amazonaws.com"
# [west, south, east, north]: the historic city.
BOX = (12.30, 45.425, 12.36, 45.445)
# (reach id, the Overture line's primary name).
REACHES = [("venice-canal-grande", "Canal Grande")]
SIMPLIFY_M = 5.0
RESAMPLE_M = 10.0
# The chained parts' ends must meet within this (m).
JOIN_M = 30.0


def _metres(a, b):
    lat = math.radians((a[0] + b[0]) / 2)
    return (math.radians(b[1] - a[1]) * math.cos(lat) * 6371000.0,
            math.radians(b[0] - a[0]) * 6371000.0)


def _dist(a, b):
    return math.hypot(*_metres(a, b))


@traced
def lines(name):
    """The `[lat, lon]` points of each Overture water line called `name` in BOX."""
    import fsspec
    import pyarrow.parquet as pq
    import requests
    import shapely

    listing = requests.get(
        f"{HOST}/?list-type=2&prefix=release/{RELEASE}/theme=base/type=water/", timeout=60
    ).text
    w, s, e, n = BOX
    fs = fsspec.filesystem("https", client_kwargs={"trust_env": True})
    out = []
    for key in re.findall(r"<Key>([^<]*)</Key>", listing):
        f = pq.ParquetFile(fs.open(f"{HOST}/{key}", block_size=4 << 20))
        md = f.metadata
        names = [md.row_group(0).column(i).path_in_schema for i in range(md.num_columns)]
        ix = {k: names.index(f"bbox.{k}") for k in ("xmin", "xmax", "ymin", "ymax")}
        groups = []
        for g in range(md.num_row_groups):
            st = {k: md.row_group(g).column(i).statistics for k, i in ix.items()}
            if st["xmin"].min < e and st["xmax"].max > w and st["ymin"].min < n and st["ymax"].max > s:
                groups.append(g)
        if not groups:
            continue
        rows = f.read_row_groups(groups, columns=["names", "class", "geometry", "bbox"]).to_pylist()
        for r in rows:
            b = r["bbox"]
            if b["xmax"] < w or b["xmin"] > e or b["ymax"] < s or b["ymin"] > n:
                continue
            if r["class"] != "canal" or (r["names"] or {}).get("primary") != name:
                continue
            g = shapely.from_wkb(r["geometry"])
            if g.geom_type == "LineString":
                out.append([(lat, lon) for lon, lat in g.coords])
    return out


@traced
def chain(parts):
    """The parts joined end to end into one course."""
    course = parts.pop(0)
    while parts:
        best = min(
            ((_dist(end, p[k]), i, at_end, k)
             for i, p in enumerate(parts)
             for at_end, end in ((True, course[-1]), (False, course[0]))
             for k in (0, -1)),
        )
        d, i, at_end, k = best
        if d > JOIN_M:
            sys.exit(f"a part ends {d:.0f} m from the course")
        p = parts.pop(i)
        if at_end:
            course += (p if k == 0 else p[::-1])[1:]
        else:
            course = (p if k == -1 else p[::-1])[:-1] + course
    return course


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
    bx, by = _metres(a, b)
    worst, at = -1.0, 0
    for i in range(1, len(pts) - 1):
        px, py = _metres(a, pts[i])
        t = max(0.0, min(1.0, (px * bx + py * by) / max(bx * bx + by * by, 1e-9)))
        d = math.hypot(px - bx * t, py - by * t)
        if d > worst:
            worst, at = d, i
    if worst <= SIMPLIFY_M:
        return [a, b]
    return _simplify(pts[: at + 1])[:-1] + _simplify(pts[at:])


@traced
def simplify(pts):
    """Douglas-Peucker to SIMPLIFY_M."""
    return _simplify(pts)


@traced
def read_tfc(path):
    data = Path(path).read_bytes()
    assert data[:4] == b"TFC1", "not a canal file"
    (count,) = struct.unpack_from("<I", data, 4)
    at, out = 8, []
    for _ in range(count):
        n = data[at]
        rid = data[at + 1: at + 1 + n].decode()
        at += 1 + n
        (m,) = struct.unpack_from("<I", data, at)
        at += 4
        pts = [(la * 1e-6, lo * 1e-6) for la, lo in struct.iter_unpack("<ii", data[at: at + 8 * m])]
        at += 8 * m
        out.append((rid, pts))
    assert at == len(data), "trailing bytes"
    return out


@traced
def write_tfc(path, reaches):
    out = bytearray(b"TFC1") + struct.pack("<I", len(reaches))
    for rid, pts in reaches:
        b = rid.encode()
        out += struct.pack("<B", len(b)) + b + struct.pack("<I", len(pts))
        for lat, lon in pts:
            out += struct.pack("<ii", round(lat * 1e6), round(lon * 1e6))
    Path(path).write_bytes(bytes(out))


@traced
def main(tfc_path):
    new = []
    for rid, name in REACHES:
        parts = lines(name)
        if not parts:
            sys.exit(f"no line named {name!r} in {BOX}")
        course = chain(parts)
        # From the Bacino di San Marco (its south-eastern end) to the station.
        if course[0][1] < course[-1][1]:
            course.reverse()
        new.append((rid, simplify(resample(course))))
    kept = [(rid, pts) for rid, pts in read_tfc(tfc_path) if rid not in dict(REACHES)]
    write_tfc(tfc_path, kept + new)
    for rid, pts in new:
        km = sum(_dist(a, b) for a, b in zip(pts, pts[1:])) / 1000
        print(f"{rid}: {len(pts)} points, {km:.1f} km")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    configure(None)
    main(sys.argv[1])
