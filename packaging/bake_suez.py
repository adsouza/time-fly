#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["shapely>=2", "pyarrow", "fsspec", "aiohttp", "requests"]
# ///
"""Bake the Suez Canal's reaches into `canals.tfc`, beside the reaches already there,
replacing any `suez-` reaches.

The canal is a still channel at sea level from Port Said to Suez (`timefly_core::landmarks::
canals`), cut through the desert and through Lake Timsah and the Bitter Lakes; where the region
already draws water (the Great Bitter Lake, the sea) the canal yields to it.

Each reach is one of OpenStreetMap's canal centrelines (`waterway=canal`), as Overture Maps'
base theme carries it (release RELEASE, type `water`, lines of class `canal` inside BOX), picked
by its primary name and its two ends (REACHES, within END_M), resampled to RESAMPLE_M and
simplified to SIMPLIFY_M:

- `suez-north`: Port Said to the junction south of Ismailia (1869);
- `suez-south`: the junction through the Bitter Lakes to Suez (1869);
- `suez-port-said-bypass` and `suez-ballah-bypass`: the 1980 bypasses;
- `suez-new-channel`: the parallel channel opened on 6 August 2015.

    uv run --script packaging/bake_suez.py crates/timefly/assets/landmarks/canals.tfc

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
# [west, south, east, north]: Port Said to Suez.
BOX = (32.20, 29.90, 32.65, 31.35)
CANAL = "\u0642\u0646\u0627\u0629 \u0627\u0644\u0633\u0648\u064a\u0633"  # Suez Canal
NEW_CANAL = CANAL + " \u0627\u0644\u062c\u062f\u064a\u062f\u0629"  # the New Suez Canal
# (reach id, the Overture line's primary name, its two ends [lat, lon]).
REACHES = [
    ("suez-north", CANAL, (31.2757, 32.3263), (30.4522, 32.3500)),
    ("suez-south", CANAL, (30.4522, 32.3500), (29.9303, 32.5607)),
    ("suez-port-said-bypass", CANAL, (31.2342, 32.3470), (31.1015, 32.3087)),
    ("suez-ballah-bypass", CANAL, (30.8114, 32.3177), (30.7200, 32.3421)),
    ("suez-new-channel", NEW_CANAL, (30.7364, 32.3382), (30.4352, 32.3578)),
]
# A line's ends must lie this close (m) to a reach's.
END_M = 300.0
SIMPLIFY_M = 10.0
RESAMPLE_M = 20.0


def _metres(a, b):
    lat = math.radians((a[0] + b[0]) / 2)
    return (math.radians(b[1] - a[1]) * math.cos(lat) * 6371000.0,
            math.radians(b[0] - a[0]) * 6371000.0)


def _dist(a, b):
    return math.hypot(*_metres(a, b))


@traced
def lines():
    """`(name, [lat, lon] points)` of each named Overture canal line in BOX."""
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
            name = (r["names"] or {}).get("primary")
            if r["class"] != "canal" or not name:
                continue
            g = shapely.from_wkb(r["geometry"])
            if g.geom_type == "LineString":
                out.append((name, [(lat, lon) for lon, lat in g.coords]))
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
def pick(found, name, start, end):
    """The line called `name` running from `start` to `end` (either way round)."""
    for n, pts in found:
        if n != name:
            continue
        for p in (pts, pts[::-1]):
            if _dist(p[0], start) <= END_M and _dist(p[-1], end) <= END_M:
                return list(p)
    sys.exit(f"no line {name!r} from {start} to {end}")


@traced
def main(tfc_path):
    found = lines()
    new = [(rid, simplify(resample(pick(found, name, a, b)))) for rid, name, a, b in REACHES]
    kept = [(rid, pts) for rid, pts in read_tfc(tfc_path) if not rid.startswith("suez-")]
    write_tfc(tfc_path, kept + new)
    for rid, pts in new:
        km = sum(_dist(a, b) for a, b in zip(pts, pts[1:])) / 1000
        print(f"{rid}: {len(pts)} points, {km:.1f} km")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    configure(None)
    main(sys.argv[1])
