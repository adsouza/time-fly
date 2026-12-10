#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "shapely>=2", "pyarrow", "fsspec", "aiohttp", "requests"]
# ///
"""Bake the building heights of the chosen skylines (`data/culture/skylines/<id>.json`).

For each plan of `data/culture/skylines.json` this reads today's building footprints from the
Overture Maps buildings theme (OpenStreetMap's buildings, with Microsoft's and USGS lidar
heights where OSM has none) inside the plan's division (Manhattan: New York County, its
largest piece, so Liberty and Ellis Islands stay out), and sums them on the plan's grid of
`cell_m` squares: how much of each square buildings cover, and the footprint-weighted median,
90th-percentile and highest height. The game (`timefly_core::settlement::skyline`) lays its
own generic blocks and towers on the street grid and reads their heights from these cells, so
towers stand where Manhattan's do and lower blocks between.

    uv run --script packaging/bake_skylines.py data/culture/skylines.json data/culture/skylines [CACHE_DIR] [IDS]

The plan's frame is the tangent plane at its origin (azimuthal equidistant, as a region's frame
in `timefly_core::region::frame`), turned `yaw_deg` east of north: v along the avenues, u across
them. Each output holds the grid's origin corner (u0, v0), its columns and rows, and `cells`:
base64 of columns x rows x 4 bytes, rows by increasing v, each by increasing u: cover (share of
the cell under buildings x 250, at most 250), median, 90th-percentile and highest height, each
in 2 m steps (at most 255, 510 m). A building with no height counts FLOORS_M a floor, else
DEFAULT_HEIGHT_M.

A plan may give `clip_m`, a ring of (u, v) points in its frame: only buildings whose centres
lie inside it count (San Francisco's two grids, each on its own side of Market Street), within
its division if it names one.

CACHE_DIR, if given, keeps the fetched buildings between runs; IDS, if given, bakes only those
plans (comma-separated).
"""

import base64
import json
import math
import pathlib
import re
import sys

import numpy as np
import shapely

_BAKE = str(pathlib.Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import configure, traced

HOST = "https://overturemaps-us-west-2.s3.amazonaws.com"
RELEASE = "2026-11-18.0"
EARTH_RADIUS_M = 6_371_000.0
FLOORS_M = 3.6
DEFAULT_HEIGHT_M = 12.0


@traced
def keys(theme, kind):
    import requests

    out, token = [], None
    while True:
        params = {"list-type": "2", "prefix": f"release/{RELEASE}/theme={theme}/type={kind}/"}
        if token:
            params["continuation-token"] = token
        text = requests.get(f"{HOST}/", params=params, timeout=60).text
        out += re.findall(r"<Key>([^<]*)</Key>", text)
        m = re.search(r"<NextContinuationToken>([^<]*)</NextContinuationToken>", text)
        if not m:
            return out
        token = m.group(1)


@traced
def fetch(theme, kind, bbox, columns):
    """Overture rows of `kind` whose bbox meets `bbox` (w, s, e, n), reading only the row
    groups whose statistics meet it."""
    from concurrent.futures import ThreadPoolExecutor

    import fsspec
    import pyarrow as pa
    import pyarrow.compute as pc
    import pyarrow.parquet as pq

    w, s, e, n = bbox
    fs = fsspec.filesystem("https", client_kwargs={"trust_env": True})

    def one(key):
        f = pq.ParquetFile(fs.open(f"{HOST}/{key}", block_size=4 << 20))
        md = f.metadata
        names = [md.row_group(0).column(i).path_in_schema for i in range(md.num_columns)]
        ix = {k: names.index(f"bbox.{k}") for k in ("xmin", "xmax", "ymin", "ymax")}
        groups = []
        for g in range(md.num_row_groups):
            st = {k: md.row_group(g).column(i).statistics for k, i in ix.items()}
            if any(v is None or not v.has_min_max for v in st.values()):
                continue
            if st["xmin"].min < e and st["xmax"].max > w and st["ymin"].min < n and st["ymax"].max > s:
                groups.append(g)
        if not groups:
            return None
        t = f.read_row_groups(groups, columns=[*columns, "bbox"])
        b = t.column("bbox")
        keep = pc.and_(
            pc.and_(pc.less(pc.struct_field(b, "xmin"), e), pc.greater(pc.struct_field(b, "xmax"), w)),
            pc.and_(pc.less(pc.struct_field(b, "ymin"), n), pc.greater(pc.struct_field(b, "ymax"), s)),
        )
        return t.filter(keep).select(columns)

    with ThreadPoolExecutor(16) as pool:
        tables = [t for t in pool.map(one, keys(theme, kind)) if t is not None]
    return pa.concat_tables(tables).to_pylist() if tables else []


def _unit(lat, lon):
    la, lo = math.radians(lat), math.radians(lon)
    return np.array([math.cos(la) * math.cos(lo), math.cos(la) * math.sin(lo), math.sin(la)])


class Frame:
    """The plan's frame: azimuthal equidistant at the origin, turned yaw east of north."""

    def __init__(self, lat, lon, yaw_deg):
        la, lo = math.radians(lat), math.radians(lon)
        self.c = _unit(lat, lon)
        self.north = np.array([-math.sin(la) * math.cos(lo), -math.sin(la) * math.sin(lo), math.cos(la)])
        self.east = np.array([-math.sin(lo), math.cos(lo), 0.0])
        y = math.radians(yaw_deg)
        self.s, self.co = math.sin(y), math.cos(y)

    def uv(self, lonlat):
        """(n, 2) lon/lat degrees to (n, 2) u, v metres."""
        la, lo = np.radians(lonlat[:, 1]), np.radians(lonlat[:, 0])
        d = np.c_[np.cos(la) * np.cos(lo), np.cos(la) * np.sin(lo), np.sin(la)]
        cos = d @ self.c
        t = d - np.outer(cos, self.c)
        sin = np.linalg.norm(t, axis=1)
        k = np.where(sin > 1e-15, np.arctan2(sin, cos) * EARTH_RADIUS_M / np.maximum(sin, 1e-15), 0.0)
        x, y = (t @ self.east) * k, (t @ self.north) * k
        return np.c_[x * self.co - y * self.s, x * self.s + y * self.co]


@traced
def division_land(plan):
    want = plan["division"]
    rows = fetch("divisions", "division_area", plan["bbox"], ["names", "subtype", "is_land", "geometry"])
    for r in rows:
        if (r["names"] or {}).get("primary") == want["name"] and r["subtype"] == want["subtype"] and r["is_land"]:
            g = shapely.from_wkb(r["geometry"])
            if want.get("part") == "largest" and g.geom_type == "MultiPolygon":
                g = max(g.geoms, key=lambda p: p.area)
            return g
    raise SystemExit(f"{plan['id']}: no land area named {want['name']}")


@traced
def bake(plan, cache):
    path = cache and pathlib.Path(cache) / f"{plan['id']}-buildings.json"
    if path and path.exists():
        rows = json.loads(path.read_text())
    else:
        land = division_land(plan) if "division" in plan else None
        raw = fetch("buildings", "building", plan["bbox"], ["geometry", "height", "num_floors"])
        rows = []
        for r in raw:
            g = shapely.from_wkb(r["geometry"])
            if g.geom_type not in ("Polygon", "MultiPolygon") or (land is not None and not land.contains(g.centroid)):
                continue
            h = r["height"]
            if h is None and r["num_floors"]:
                h = r["num_floors"] * FLOORS_M
            rows.append({"wkb": g.wkb_hex, "h": h})
        if path:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(json.dumps(rows))
    frame = Frame(*plan["origin"], plan["yaw_deg"])
    cell = plan["cell_m"]
    clip = shapely.Polygon(plan["clip_m"]) if "clip_m" in plan else None
    parts = []
    for r in rows:
        g = shapely.transform(shapely.from_wkb(r["wkb"]), frame.uv)
        c = g.centroid
        if clip is not None and not clip.contains(c):
            continue
        parts.append((c.x, c.y, g.area, r["h"] if r["h"] is not None else DEFAULT_HEIGHT_M))
    a = np.array(parts)
    u0 = math.floor(a[:, 0].min() / cell) * cell - cell
    v0 = math.floor(a[:, 1].min() / cell) * cell - cell
    cols = int((a[:, 0].max() - u0) // cell) + 2
    rows_n = int((a[:, 1].max() - v0) // cell) + 2
    i = ((a[:, 0] - u0) // cell).astype(int)
    j = ((a[:, 1] - v0) // cell).astype(int)
    out = np.zeros((rows_n, cols, 4), np.uint8)
    order = np.lexsort((a[:, 3], j * cols + i))
    flat = (j * cols + i)[order]
    starts = np.r_[0, np.nonzero(np.diff(flat))[0] + 1]
    ends = np.r_[starts[1:], len(flat)]
    for s0, s1 in zip(starts, ends):
        k = order[s0:s1]
        h, w = a[k, 3], a[k, 2]
        cw = np.cumsum(w) / w.sum()
        q = lambda p: h[min(np.searchsorted(cw, p), len(h) - 1)]
        jj, ii = divmod(flat[s0], cols)
        step = lambda m: min(255, int(round(m / 2.0)))
        out[jj, ii] = (min(250, int(round(250 * w.sum() / cell**2))), step(q(0.5)), step(q(0.9)), step(h.max()))
    return {
        "id": plan["id"],
        "release": RELEASE,
        "buildings": len(a),
        "cell_m": cell,
        "u0_m": u0,
        "v0_m": v0,
        "columns": cols,
        "rows": rows_n,
        "cells": base64.b64encode(out.tobytes()).decode(),
    }


@traced
def main(config_path, out_dir, cache=None, ids=None):
    config = json.loads(pathlib.Path(config_path).read_text())
    out = pathlib.Path(out_dir)
    out.mkdir(parents=True, exist_ok=True)
    only = set(ids.split(",")) if ids else None
    for plan in config["skylines"]:
        if only is not None and plan["id"] not in only:
            continue
        baked = bake(plan, cache)
        (out / f"{plan['id']}.json").write_text(json.dumps(baked, indent=1) + "\n")
        print(f"{plan['id']}: {baked['buildings']} buildings, {baked['columns']} x {baked['rows']} cells")


if __name__ == "__main__":
    configure(None)
    main(*sys.argv[1:])
