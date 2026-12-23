#!/usr/bin/env python3
"""Generates the worldwide reservoir table (M6 landmarks Task 21): the rows of
``data/hydrology/reservoir_lakes.json`` after Lake Nasser.

Inputs: the Global Dam Watch v1.0 shapefile zip (figshare file 47913754, ~70 MB) and a folder of
Copernicus GLO-90 tiles (``Copernicus_DSM_COG_30_<N|S>yy_00_<E|W>xxx_00_DEM.tif`` from
copernicus-dem-90m.s3.amazonaws.com; ``--fetch`` downloads the ~1,200 tiles the reservoirs need,
about 5 GB). Then run ``timefly-bake reservoir-lakes`` to bake the outlines.

Selection: every GDW reservoir of at least 100 km², less the natural lakes a dam regulates or
raised (GDW ``LAKE_CTRL``, and :data:`NATURAL` by name), those the lake map already draws over
more than half their cells (unless :data:`REPLACE` marks them artificial), and :data:`SKIP`.

Level: the GLO-90 value most cells inside the outline share, where it holds 40% of them (the
elevation data flattens water); else the lower quartile of the elevation along the outline, 1.5 km
or more from the dam (a reservoir filled after the survey, or a sloping run-of-river pool).

Usage: ``python3 -I tools/bakers/reservoir_table.py --zip GDW_v1_0_shp.zip --dem DIR [--fetch]``.
"""

from __future__ import annotations

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import argparse
import concurrent.futures as cf
import json
import math
import os
import struct
import sys
import urllib.error
import urllib.request
import zipfile
from pathlib import Path

import numpy as np
import tifffile

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "bake"))
from timefly_bake import lakemap, reservoirlakes as rl  # noqa: E402

MIN_AREA_KM2 = 100.0
M_PER_DEG = 111_195.0
NASSER = 59  # listed by hand in Task 20

# Natural lakes a dam regulates or raised, which GDW leaves unflagged: they stood in every era.
NATURAL = {
    108: "Lake Chelan", 110: "Coeur d'Alene Lake", 120: "Chesuncook Lake", 128: "Sebago Lake",
    129: "Lake George", 199: "Lake Junín", 409: "Lake Victoria (New South Wales)",
    74: "Ossokmanuan Lake", 239: "Kovdozero", 255: "Torrön", 240: "Altevatnet",
    412: "Great Lake (Tasmania)", 89: "Powell Lake", 109: "Lac Preissac", 84: "Lac du Bonnet",
    101: "Victoria Lake (Newfoundland)", 103: "Meelpaeg Lake", 69: "Menihek Lakes",
    7431: "Nüshan Lake", 7598: "Chengxi Lake",
}
SKIP = {
    399: "Calueque: GDW lists it as planned; the elevation data holds no lake",
    58: "Razzaza (Bahr al Milh): a natural depression the lake map draws; its surface has fallen far below the outline",
    200: "Pedra do Cavalo: narrower than the lake grid, it holds no 3 arc-minute cell",
}
# Artificial reservoirs the lake map draws as lakes: the table takes their outline over.
REPLACE = {119, 234, 235, 274, 312, 315, 323, 382, 391, 396, 33408}
# Reservoirs GDW flags as lake control that are mostly new water.
EXTRA = {14, 56, 414, 238}
# Fill years from dated records (plan B9), where GDW has none or dates a later work.
FILL = {
    43: (1981, "Filled to 63 m in 1981 (Cheboksary hydro plant); GDW gives no year."),
    270: (1979, "Filled 1978-79 (Nizhnekamsk hydro plant); GDW gives no year."),
    277: (1987, "First units 1987 (Shulbinsk hydro plant, en.wikipedia.org/wiki/Shulbinsk_Hydroelectric_Power_Plant); GDW gives no year."),
    300: (1960, "Hanhowuz reservoir, filled from the Karakum Canal after it reached the Tejen in 1960; GDW gives no year, and any year from 1930 to 1991 draws the same stops."),
    347: (1999, "First filled October 1999 (en.wikipedia.org/wiki/Singur_Dam); GDW: built before 1985."),
    7428: (1941, "Veselovskoye reservoir on the Manych, built 1932-1941; GDW: built before 1985."),
    7434: (1985, "Rengali dam on the Brahmani, completed 1985; GDW gives no year."),
    7581: (1960, "Xiashan reservoir, built 1958-1960; GDW: built before 1985."),
    33408: (1955, "Narva hydro plant and reservoir, 1955; GDW gives no year."),
    173: (1916, "Elephant Butte Dam completed 1916 and storing water from 1915; GDW dates the later dike, 1921."),
    56: (1956, "The Samarra Barrage turned Tigris floods into the Wadi Tharthar from 1956; GDW gives no year."),
}
NAMES = {
    300: "Hanhowuz Reservoir", 7428: "Veselovskoye Reservoir", 7434: "Rengali Reservoir",
    7581: "Xiashan Reservoir", 56: "Lake Tharthar", 7430: "Lake Tishrin",
    25678: "Koto Panjang Reservoir", 28069: "Lianhua Reservoir", 34623: "Wuhai Lake",
}


@traced
def tile_path(dem: Path, la: int, lo: int) -> Path:
    ns = f"N{la:02d}" if la >= 0 else f"S{-la:02d}"
    ew = f"E{lo:03d}" if lo >= 0 else f"W{-lo:03d}"
    return dem / f"Copernicus_DSM_COG_30_{ns}_00_{ew}_00_DEM.tif"


@traced
def fetch(dem: Path, tiles: set) -> None:
    def get(t):
        p = tile_path(dem, *t)
        if p.exists() or p.with_suffix(".none").exists():
            return
        url = f"https://copernicus-dem-90m.s3.amazonaws.com/{p.stem}/{p.name}"
        try:
            with urllib.request.urlopen(url, timeout=120) as r:
                blob = r.read()
        except urllib.error.HTTPError as e:
            if e.code in (403, 404):
                p.with_suffix(".none").touch()
                return
            raise
        p.with_suffix(".part").write_bytes(blob)
        os.replace(p.with_suffix(".part"), p)

    with cf.ThreadPoolExecutor(16) as ex:
        list(ex.map(get, sorted(tiles)))


class Dem:
    def __init__(self, folder: Path):
        self.folder, self.cache = folder, {}

    def tile(self, la, lo):
        if (la, lo) not in self.cache:
            if len(self.cache) > 40:
                self.cache.clear()
            p = tile_path(self.folder, la, lo)
            self.cache[(la, lo)] = tifffile.imread(p) if p.exists() else None
        return self.cache[(la, lo)]

    def at(self, lat, lon):
        la, lo = math.floor(lat), math.floor(lon)
        a = self.tile(la, lo)
        if a is None:
            return math.nan
        h, w = a.shape
        r = min(h - 1, int(round((la + 1 - lat) * h)))
        c = min(w - 1, int(round((lon - lo) * w)))
        return float(a[r, c])


@traced
def edges(rings):
    out = []
    for r in rings:
        x0, y0 = r[:, 0], r[:, 1]
        out.append(np.stack([x0, y0, np.roll(x0, -1), np.roll(y0, -1)], 1))
    return np.concatenate(out)


@traced
def crossings(e, y):
    hit = (e[:, 1] <= y) != (e[:, 3] <= y)
    e = e[hit]
    t = (y - e[:, 1]) / (e[:, 3] - e[:, 1])
    return np.sort(e[:, 0] + t * (e[:, 2] - e[:, 0]))


@traced
def values_inside(dem: Dem, e, la, lo):
    """The tile's elevations whose pixel centres lie inside the outline's edges ``e``."""
    a = dem.tile(la, lo)
    if a is None:
        return np.empty(0, np.float32)
    h, w = a.shape
    band = (np.minimum(e[:, 1], e[:, 3]) <= la + 1.001) & (np.maximum(e[:, 1], e[:, 3]) >= la - 0.001)
    e = e[band]
    if not len(e):
        return np.empty(0, np.float32)
    lo_y, hi_y = float(min(e[:, 1].min(), e[:, 3].min())), float(max(e[:, 1].max(), e[:, 3].max()))
    out = []
    for row in range(max(0, math.floor((la + 1 - hi_y) * h) - 1), min(h - 1, math.ceil((la + 1 - lo_y) * h) + 1) + 1):
        xs = crossings(e, la + 1 - row / h)
        for x0, x1 in zip(xs[0::2], xs[1::2]):
            c0, c1 = max(0, math.ceil((x0 - lo) * w)), min(w, math.ceil((x1 - lo) * w))
            if c1 > c0:
                out.append(a[row, c0:c1])
    return np.concatenate(out) if out else np.empty(0, np.float32)


@traced
def level_of(dem: Dem, rings, dam):
    e = edges(rings)
    pts = np.concatenate(rings)
    w, s = pts.min(0)
    east, n = pts.max(0)
    v = [values_inside(dem, e, la, lo) for la in range(math.floor(s), math.floor(n) + 1)
         for lo in range(math.floor(w), math.floor(east) + 1)]
    v = np.concatenate(v)
    u, counts = np.unique(v, return_counts=True)
    share = counts.max() / v.size
    if share >= 0.4:
        level = round(float(u[counts.argmax()]) * 2) / 2
        return level, f"GLO-90 flat {level:g} m over {share:.0%} of the outline"
    if len(pts) > 4000:
        pts = pts[np.linspace(0, len(pts) - 1, 4000).astype(int)]
    lat0, lon0 = dam
    shore = [dem.at(y, x) for x, y in pts
             if math.hypot((x - lon0) * math.cos(math.radians(y)), y - lat0) * M_PER_DEG > 1500]
    shore = np.array([z for z in shore if math.isfinite(z)])
    level = round(float(np.percentile(shore, 25)) * 2) / 2
    return level, f"GLO-90 shore, lower quartile {level:g} m (the elevation data holds no flat surface: {share:.0%})"


@traced
def dam_points(zf):
    """GDW id -> (lat, lon) of each barrier point."""
    stem = "GDW_v1_0_shp/GDW_barriers_v1_0"
    recs = lakemap._read_dbf(zf.read(f"{stem}.dbf"))
    shx, shp = zf.read(f"{stem}.shx"), zf.read(f"{stem}.shp")
    out = {}
    for i, a in enumerate(recs):
        off, _ = struct.unpack_from(">ii", shx, 100 + 8 * i)
        kind, x, y = struct.unpack_from("<idd", shp, 2 * off + 8)
        if kind == 1:
            out[int(float(a["GDW_ID"]))] = (y, x)
    return out


@traced
def main() -> int:
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    p.add_argument("--zip", type=Path, required=True)
    p.add_argument("--dem", type=Path, required=True)
    p.add_argument("--fetch", action="store_true")
    args = p.parse_args()
    with zipfile.ZipFile(args.zip) as zf:
        recs = lakemap._read_dbf(rl._member(zf, "dbf"))
        shx, shp = rl._member(zf, "shx"), rl._member(zf, "shp")
        points = dam_points(zf)
    lake_ids, _ = lakemap.decode((lakemap.DATA_DIR / "lake_map.bin").read_bytes())
    chosen = []
    for i, a in enumerate(recs):
        g = int(float(a["GDW_ID"]))
        if float(a["AREA_SKM"] or 0) < MIN_AREA_KM2 or g == NASSER or g in NATURAL or g in SKIP:
            continue
        if a["LAKE_CTRL"] and g not in EXTRA:
            continue
        rings = rl._shape(shp, shx, i)
        cells = lakemap.rasterise([(a, rings)]) > 0
        in_lake = (lake_ids[cells] > 0).sum() > 0.5 * cells.sum()
        if in_lake and g not in REPLACE:
            continue
        chosen.append((g, a, rings))
    if args.fetch:
        tiles = set()
        for g, a, rings in chosen:
            pts = np.concatenate(rings)
            (w, s), (e, n) = pts.min(0), pts.max(0)
            tiles |= {(la, lo) for la in range(math.floor(s), math.floor(n) + 1)
                      for lo in range(math.floor(w), math.floor(e) + 1)}
            la, lo = points[g]
            tiles |= {(math.floor(la + dy), math.floor(lo + dx)) for dy in (-0.05, 0, 0.05) for dx in (-0.05, 0, 0.05)}
        args.dem.mkdir(parents=True, exist_ok=True)
        fetch(args.dem, tiles)
    dem = Dem(args.dem)
    rows = []
    for g, a, rings in sorted(chosen, key=lambda c: c[0]):
        level, level_source = level_of(dem, rings, points[g])
        year = int(float(a["YEAR_DAM"]))
        fill_year, fill_source = FILL.get(g, (year, f"GRanD {year}"))
        assert fill_year > 0, (g, a["RES_NAME"])
        name = NAMES.get(g) or a["RES_NAME"] or f"{a['DAM_NAME']} reservoir"
        row = {"gdw_id": g, "name": name, "dam": a["DAM_NAME"] or name, "fill_year": fill_year,
               "fill_source": fill_source, "level_m": level, "level_source": level_source}
        if g in REPLACE:
            row["replaces_lake_map"] = True
        rows.append(row)
    write_tables(rows)
    print(f"{len(rows)} reservoirs")
    return 0


@traced
def write_tables(rows):
    path = ROOT / "data" / "hydrology" / "reservoir_lakes.json"
    text = path.read_text(encoding="utf-8")
    table = json.loads(text)
    nasser = table["reservoirs"][0]
    assert nasser["gdw_id"] == NASSER
    # Hand-listed shore boxes (Three Gorges) stay with their reservoirs.
    shores = {r["gdw_id"]: r["shores"] for r in table["reservoirs"][1:] if "shores" in r}
    rows = [dict(r, shores=shores[r["gdw_id"]]) if r["gdw_id"] in shores else r for r in rows]
    # Keep the hand-written Nasser entry's text; one line per generated row after it.
    marker = '\n    },\n    {"gdw_id"'
    if marker in text:
        head = text[: text.index(marker) + 6]
    else:
        head = text[: text.rstrip().rfind("]")].rstrip()
    out = head + ",\n" + ",\n".join("    " + json.dumps(r, ensure_ascii=False) for r in rows)
    out += "\n  ]\n}\n"
    json.loads(out)
    path.write_text(out, encoding="utf-8")


if __name__ == "__main__":
    sys.exit(main())
