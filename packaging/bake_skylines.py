#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "shapely>=2", "pyarrow", "fsspec", "aiohttp", "requests", "rasterio"]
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

A plan may also give:

- `skew_deg`: its cross streets' further turn past square (Frame).
- `cover: "clipped"`: each cell takes the part of every building over it, not the whole of
  those whose centres it holds (for cells smaller than the city's big buildings: Barcelona's
  50 m cells and its cadastre's 500 m² houses).
- `heights: "known"`: only buildings whose height or floors OpenStreetMap records vote on a
  cell's heights (the rest still cover it), so a city whose courtyard sheds go untagged
  (Barcelona) does not stand at DEFAULT_HEIGHT_M; a cell with none known takes the default.
- `mask`: the cells built on the plan's own streets. Overture's roads (the transportation
  theme's road segments) within `reach_m` of a cell must run along the plan's lines, within
  `angle_deg` of their bearing and `tolerance_m` of a line, in both directions; elsewhere the
  plan's blocks are not the city's (Barcelona's Gràcia, Sants and old town round the Eixample),
  and the cell is left empty, as is every cell in a division of `outside` (Gràcia's old village,
  whose own streets happen to run close to the grid's lines).
- eras with `from_today`: drawn from today's cells, heights held to the era's `cap_m`, and, with
  `within` (a division as `division` names one), only the cells inside it (Barcelona's 1929
  grid within today's Eixample district: Sant Martí's part of the grid was still factories).
  Written as `<id>-<year>.json` beside today's; packaging/bake_skyline_eras.py bakes the rest.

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
def fetch(theme, kind, bbox, columns, files=None):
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
        tables = [t for t in pool.map(one, keys(theme, kind) if files is None else files) if t is not None]
    return pa.concat_tables(tables).to_pylist() if tables else []


def _unit(lat, lon):
    la, lo = math.radians(lat), math.radians(lon)
    return np.array([math.cos(la) * math.cos(lo), math.cos(la) * math.sin(lo), math.sin(la)])


class Frame:
    """The plan's frame: azimuthal equidistant at the origin, turned yaw east of north. With a
    skew, the u axis (the cross streets' direction) turns that much further clockwise, so the
    cross streets need not meet the avenues square (Barcelona's Eixample: 90.23 degrees)."""

    def __init__(self, lat, lon, yaw_deg, skew_deg=0.0):
        la, lo = math.radians(lat), math.radians(lon)
        self.c = _unit(lat, lon)
        self.north = np.array([-math.sin(la) * math.cos(lo), -math.sin(la) * math.sin(lo), math.cos(la)])
        self.east = np.array([-math.sin(lo), math.cos(lo), 0.0])
        y = math.radians(yaw_deg)
        k = math.radians(yaw_deg + skew_deg)
        # (east, north) = u (cos k, -sin k) + v (sin y, cos y), inverted.
        m = np.array([[math.cos(k), math.sin(y)], [-math.sin(k), math.cos(y)]])
        self.inv = np.linalg.inv(m)
        self.skewed = skew_deg != 0.0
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
        if self.skewed:
            return np.c_[x, y] @ self.inv.T
        return np.c_[x * self.co - y * self.s, x * self.s + y * self.co]

    def lonlat(self, u, v):
        """The plan's point (u, v) metres as (lon, lat) degrees."""
        m = np.linalg.inv(self.inv)
        x, y = m @ np.array([u, v])
        r = math.hypot(x, y)
        if r == 0.0:
            d = self.c
        else:
            ang = r / EARTH_RADIUS_M
            t = (x * self.east + y * self.north) / r
            d = math.cos(ang) * self.c + math.sin(ang) * t
        return math.degrees(math.atan2(d[1], d[0])), math.degrees(math.asin(d[2]))


@traced
def division_land(plan, want=None):
    want = want or plan["division"]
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
    frame = Frame(*plan["origin"], plan["yaw_deg"], plan.get("skew_deg", 0.0))
    cell = plan["cell_m"]
    clip = shapely.Polygon(plan["clip_m"]) if "clip_m" in plan else None
    parts = []
    clipped = plan.get("cover") == "clipped"
    for r in rows:
        g = shapely.transform(shapely.from_wkb(r["wkb"]), frame.uv)
        c = g.centroid
        if clip is not None and not clip.contains(c):
            continue
        h = r["h"] if r["h"] is not None else np.nan
        if not clipped:
            parts.append((c.x, c.y, g.area, h))
            continue
        # Each cell takes the part of the building over it, not the whole at its centre.
        if not g.is_valid:
            g = g.buffer(0)
        x0, y0, x1, y1 = g.bounds
        for ci in range(int(math.floor(x0 / cell)), int(math.floor(x1 / cell)) + 1):
            for cj in range(int(math.floor(y0 / cell)), int(math.floor(y1 / cell)) + 1):
                part = g.intersection(shapely.box(ci * cell, cj * cell, (ci + 1) * cell, (cj + 1) * cell))
                if part.area > 0.0:
                    parts.append(((ci + 0.5) * cell, (cj + 0.5) * cell, part.area, h))
    a = np.array(parts)
    if plan.get("heights") != "known":
        a[np.isnan(a[:, 3]), 3] = DEFAULT_HEIGHT_M
    u0 = math.floor(a[:, 0].min() / cell) * cell - cell
    v0 = math.floor(a[:, 1].min() / cell) * cell - cell
    cols = int((a[:, 0].max() - u0) // cell) + 2
    rows_n = int((a[:, 1].max() - v0) // cell) + 2
    i = ((a[:, 0] - u0) // cell).astype(int)
    j = ((a[:, 1] - v0) // cell).astype(int)
    out = np.zeros((rows_n, cols, 4), np.uint8)
    order = np.lexsort((np.nan_to_num(a[:, 3], nan=-1.0), j * cols + i))
    flat = (j * cols + i)[order]
    starts = np.r_[0, np.nonzero(np.diff(flat))[0] + 1]
    ends = np.r_[starts[1:], len(flat)]
    for s0, s1 in zip(starts, ends):
        k = order[s0:s1]
        cover = a[k, 2].sum()
        known = k[~np.isnan(a[k, 3])]
        if len(known) == 0:
            known, a_h = k, np.full(len(k), DEFAULT_HEIGHT_M)
        else:
            a_h = a[known, 3]
        h, w = a_h, a[known, 2]
        cw = np.cumsum(w) / w.sum()
        q = lambda p: h[min(np.searchsorted(cw, p), len(h) - 1)]
        jj, ii = divmod(flat[s0], cols)
        step = lambda m: min(255, int(round(m / 2.0)))
        out[jj, ii] = (min(250, int(round(250 * cover / cell**2))), step(q(0.5)), step(q(0.9)), step(h.max()))
    if "mask" in plan:
        keep = street_mask(plan, frame, u0, v0, cols, rows_n)
        for want in plan["mask"].get("outside", []):
            land = division_land(plan, want)
            for jj, ii in zip(*np.nonzero(keep)):
                p = frame.lonlat(u0 + (ii + 0.5) * cell, v0 + (jj + 0.5) * cell)
                if land.contains(shapely.Point(p)):
                    keep[jj, ii] = False
        out[~keep] = 0
        # Keep only the rectangle round what is left, a cell to spare.
        jj, ii = np.nonzero(out[..., 0])
        j0, j1 = max(0, jj.min() - 1), min(rows_n, jj.max() + 2)
        i0, i1 = max(0, ii.min() - 1), min(cols, ii.max() + 2)
        out = np.ascontiguousarray(out[j0:j1, i0:i1])
        u0, v0 = float(u0 + i0 * cell), float(v0 + j0 * cell)
        rows_n, cols = int(j1 - j0), int(i1 - i0)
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


def _plan_lines(plan, key, pitch_key, lo, hi):
    """A plan's line positions (m) along `key` within [lo, hi], past either end of its list
    more at `pitch_key` (as timefly_core::settlement::skyline)."""
    lines = list(plan[key])
    pitch = plan[pitch_key]
    while lines[0] > lo:
        lines.insert(0, lines[0] - pitch)
    while lines[-1] < hi:
        lines.append(lines[-1] + pitch)
    return np.array(lines)


@traced
def street_mask(plan, frame, u0, v0, cols, rows_n):
    """Which cells lie on the plan's own streets (the module docs' `mask`)."""
    m = plan["mask"]
    cell = plan["cell_m"]
    reach, tol, angle = m["reach_m"], m["tolerance_m"], math.radians(m["angle_deg"])
    u1, v1 = u0 + cols * cell, v0 + rows_n * cell
    avenues = _plan_lines(plan, "avenues_u_m", "avenue_pitch_out_m", u0, u1)
    streets = _plan_lines(plan, "streets_v_m", "street_pitch_m", v0, v1)
    hits = np.zeros((2, rows_n, cols), bool)
    k = int(math.ceil(reach / cell))
    skip = {"footway", "path", "steps", "cycleway", "track", "bridleway", "service", "unknown"}
    for r in fetch("transportation", "segment", plan["bbox"], ["geometry", "class", "subtype"]):
        if r["subtype"] != "road" or r["class"] in skip:
            continue
        uv = frame.uv(np.array(shapely.from_wkb(r["geometry"]).coords))
        for a, b in zip(uv[:-1], uv[1:]):
            d = b - a
            length = math.hypot(*d)
            if length < 5.0:
                continue
            # 0: an avenue (along v, at a line of u); 1: a street (along u, at a line of v).
            along_v = abs(d[0]) / length < math.sin(angle)
            along_u = abs(d[1]) / length < math.sin(angle)
            if not (along_v or along_u):
                continue
            axis = 0 if along_v else 1
            lines = avenues if along_v else streets
            for t in np.arange(0.0, 1.0, min(1.0, cell / 2.0 / length)):
                p = a + d * t
                if np.abs(lines - p[axis]).min() > tol:
                    continue
                i, j = int((p[0] - u0) // cell), int((p[1] - v0) // cell)
                hits[axis, max(0, j - k):j + k + 1, max(0, i - k):i + k + 1] = True
    keep = hits[0] & hits[1]
    # The grid itself, not the odd crossing elsewhere whose streets happen to line up: only the
    # pieces of at least `min_cells` cells, counting cells `join_cells` apart as joined.
    join, least = m.get("join_cells", 2), m.get("min_cells", 0)
    seen = np.zeros_like(keep)
    out = np.zeros_like(keep)
    for j0, i0 in zip(*np.nonzero(keep)):
        if seen[j0, i0]:
            continue
        piece, todo = [], [(j0, i0)]
        seen[j0, i0] = True
        while todo:
            j, i = todo.pop()
            piece.append((j, i))
            for jj in range(max(0, j - join), min(rows_n, j + join + 1)):
                for ii in range(max(0, i - join), min(cols, i + join + 1)):
                    if keep[jj, ii] and not seen[jj, ii]:
                        seen[jj, ii] = True
                        todo.append((jj, ii))
        if len(piece) >= least:
            for j, i in piece:
                out[j, i] = True
    return out


@traced
def era_from_today(plan, era, today, cache):
    """An era drawn from today's cells (the module docs' `from_today`)."""
    cells = np.frombuffer(base64.b64decode(today["cells"]), np.uint8).reshape(today["rows"], today["columns"], 4).copy()
    cap = min(255, int(era["cap_m"] // 2))
    cells[..., 1:] = np.minimum(cells[..., 1:], cap)
    if "within" in era:
        land = division_land(plan, era["within"])
        frame = Frame(*plan["origin"], plan["yaw_deg"], plan.get("skew_deg", 0.0))
        cell = today["cell_m"]
        for jj in range(today["rows"]):
            for ii in range(today["columns"]):
                if not cells[jj, ii, 0]:
                    continue
                u, v = today["u0_m"] + (ii + 0.5) * cell, today["v0_m"] + (jj + 0.5) * cell
                if not land.contains(shapely.Point(frame.lonlat(u, v))):
                    cells[jj, ii] = 0
    return {**today, "id": f"{plan['id']}-{era['year']}", "cells": base64.b64encode(cells.tobytes()).decode()}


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
        for era in plan.get("eras", []):
            if era.get("from_today"):
                then = era_from_today(plan, era, baked, cache)
                (out / f"{then['id']}.json").write_text(json.dumps(then, indent=1) + "\n")
                print(f"{then['id']}: today's cells to {era['cap_m']} m")

    from bake_skyline_surveys import bake_survey

    for survey in config.get("surveys", []):
        # OpenStreetMap extracts ship as dated snapshots with their own source geometry.
        if survey.get("source") == "osm-snapshot":
            continue
        if only is None or survey["id"] in only:
            baked = bake_survey(survey, cache)
            (out / f"{survey['id']}.json").write_text(json.dumps(baked, separators=(",", ":")) + "\n")
            print(survey["id"], baked["sources"])


if __name__ == "__main__":
    configure(None)
    main(*sys.argv[1:])
