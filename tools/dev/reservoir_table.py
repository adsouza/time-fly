#!/usr/bin/env python3
"""Generates the worldwide reservoir table (M6 landmarks Task 21): the rows of
``data/hydrology/reservoir_lakes.json`` after Lake Nasser, and ``data/landmarks/dam_walls.json``.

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

Walls: at the GDW dam point, square to the reservoir (the outline's centroid within 3 km), then
turned (±45°) and slid (±300 m) onto the line whose ground stands highest above the water.

Then each wall moves onto the outline's end above its tailwater (:func:`refit`): GDW's barrier
points lie inside the reservoir, often a few hundred metres up it, and the ridge fit put Hoover's
wall on the canyon's rim.

Shores: each wall gets a fine-shore box (``shores``, source ``outline``) reaching
:data:`SHORE_UP_M` up the reservoir and :data:`SHORE_DOWN_M` below the wall. Then
``timefly-bake reservoir-shores`` draws the shore there from the GDW outline and the GLO-90
flat at 3″, so the lake reaches the wall where the game's 1′ terrain has no gorge, and the game
keeps the lake off the land below the wall.

Usage: ``python3 -I tools/dev/reservoir_table.py --zip GDW_v1_0_shp.zip --dem DIR [--fetch]``;
``--shores-only`` recomputes the shore boxes from ``dam_walls.json`` alone, and
``--refit-walls --zip ZIP --dem DIR`` moves the walls first (the GLO-90 tiles round the walls).
"""

from __future__ import annotations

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


def tile_path(dem: Path, la: int, lo: int) -> Path:
    ns = f"N{la:02d}" if la >= 0 else f"S{-la:02d}"
    ew = f"E{lo:03d}" if lo >= 0 else f"W{-lo:03d}"
    return dem / f"Copernicus_DSM_COG_30_{ns}_00_{ew}_00_DEM.tif"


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


def edges(rings):
    out = []
    for r in rings:
        x0, y0 = r[:, 0], r[:, 1]
        out.append(np.stack([x0, y0, np.roll(x0, -1), np.roll(y0, -1)], 1))
    return np.concatenate(out)


def crossings(e, y):
    hit = (e[:, 1] <= y) != (e[:, 3] <= y)
    e = e[hit]
    t = (y - e[:, 1]) / (e[:, 3] - e[:, 1])
    return np.sort(e[:, 0] + t * (e[:, 2] - e[:, 0]))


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


def wall(dem: Dem, rings, dam, level, attrs, fill_year, name):
    lat0, lon0 = dam
    c = math.cos(math.radians(lat0))
    e = edges(rings)
    # The reservoir's side: the outline's centroid within 3 km.
    grid = np.arange(-3000, 3001, 60)
    nn, ee = np.meshgrid(grid, grid, indexing="ij")
    disk = nn ** 2 + ee ** 2 <= 3000 ** 2
    lat, lon = lat0 + nn[disk] / M_PER_DEG, lon0 + ee[disk] / (M_PER_DEG * c)
    inside = np.zeros(lat.shape, bool)
    for y in np.unique(lat):
        sel = lat == y
        inside[sel] = np.searchsorted(crossings(e, y), lon[sel]) % 2 == 1
    if inside.sum() < 5:
        return None
    u = np.array([ee[disk][inside].mean(), nn[disk][inside].mean()])
    u /= np.linalg.norm(u)
    num = lambda k: float(attrs[k]) if float(attrs[k]) > 0 else None  # noqa: E731
    hgt = num("DAM_HGT_M") or num("ALT_HGT_M")
    length = min(4000.0, num("DAM_LEN_M") or num("ALT_LEN_M") or 600.0)
    crest = level + min(8.0, max(2.0, 0.05 * (hgt or 40.0)))
    ground = lambda x, y: dem.at(lat0 + y / M_PER_DEG, lon0 + x / (M_PER_DEG * c))  # noqa: E731
    if hgt is None:
        bed = min(ground(-u[0] * t - u[1] * s, -u[1] * t + u[0] * s)
                  for t in range(100, 801, 50) for s in range(-200, 201, 50))
        hgt = max(10.0, crest - bed)
    best = None
    for turn in range(-45, 46, 3):
        th = math.atan2(u[1], u[0]) + math.pi / 2 + math.radians(turn)
        t = np.array([math.cos(th), math.sin(th)])
        for off in range(-300, 301, 50):
            o = u * off
            hs = np.array([ground(*(o + d * t)) for d in np.linspace(-length / 2, length / 2, 41)])
            key = (-float(np.mean(hs >= level + 0.5)), abs(turn), abs(off))
            if best is None or key < best[0]:
                best = (key, t, o)
    _, t, o = best
    yaw = math.degrees(math.atan2(t[0], t[1])) % 360
    if (math.degrees(math.atan2(u[0], u[1])) - yaw) % 360 > 180:
        yaw = (yaw + 180) % 360  # the reservoir on the right
    return {
        "gdw_id": int(float(attrs["GDW_ID"])), "dam": name,
        "anchor": [round(lat0 + o[1] / M_PER_DEG, 6), round(lon0 + o[0] / (M_PER_DEG * c), 6)],
        "yaw_deg": round(yaw, 1), "length_m": round(length), "crest_m": round(crest, 1),
        "height_m": round(hgt, 1),
        "style": "concrete" if hgt >= 60 and length / hgt < 8 else "embankment",
        "built": fill_year,
    }


# The wall's place: GDW's barrier points lie inside the outline, a few hundred metres up the
# reservoir from the dam. The dam stands where the outline ends above its tailwater: ground well
# below the level (FIT_DROP_SHARE of the dam's height, at least FIT_DROP_M) within FIT_GAP_M of
# the water, nearest the barrier point. Searched on a FIT_GRID_M grid ±FIT_HALF_M round it.
FIT_GRID_M = 30.0
FIT_HALF_M = 3000.0
FIT_DROP_M = 5.0
FIT_DROP_SHARE = 0.3
FIT_GAP_M = 400.0
# How far (m) the wall's centre stands from the water's end, at most: the dam's face.
FIT_STEP_M = 150.0


def _fit_grid(lat0):
    n = int(2 * FIT_HALF_M / FIT_GRID_M) + 1
    c = math.cos(math.radians(lat0))
    return n, c


def local_water(rings, lat0, lon0):
    """The outline's water on the fit grid round (lat0, lon0), rows south to north."""
    n, c = _fit_grid(lat0)
    dlat = FIT_GRID_M / M_PER_DEG
    dlon = FIT_GRID_M / (M_PER_DEG * c)
    north = lat0 + FIT_HALF_M / M_PER_DEG + dlat / 2
    west = lon0 - FIT_HALF_M / (M_PER_DEG * c) - dlon / 2
    # _cells_inside wants square cells: stretch longitudes by cos(lat).
    stretched = [np.stack([(r[:, 0] - west) * c + west, r[:, 1]], 1) for r in rings]
    mask = np.zeros((n, n), bool)
    for row, c0, c1 in lakemap._cells_inside(stretched, north, west, dlat, n, n):
        mask[n - 1 - row, c0:c1] = True
    return mask


def local_dem(dem: Dem, lat0, lon0):
    """GLO-90 heights on the fit grid round (lat0, lon0), rows south to north."""
    n, c = _fit_grid(lat0)
    off = np.arange(n) * FIT_GRID_M - FIT_HALF_M
    lats, lons = lat0 + off / M_PER_DEG, lon0 + off / (M_PER_DEG * c)
    return np.array([[dem.at(y, x) for x in lons] for y in lats], np.float32)


def tailwater_fit(water, heights, level, height_m):
    """The wall across the outline's end above its tailwater, on the fit grid: its centre
    (east, north m from the grid's centre) and yaw (the reservoir at yaw + 90°); None where no
    ground below the dam lies near the water."""
    from scipy import ndimage

    n = water.shape[0]
    mid = n // 2
    low = ~water & (heights < level - max(FIT_DROP_M, FIT_DROP_SHARE * height_m))
    gap, (wj, wi) = ndimage.distance_transform_edt(~water, return_indices=True)
    near = low & (gap * FIT_GRID_M <= FIT_GAP_M)
    if not near.any():
        return None
    jj, ii = np.nonzero(near)
    k = int(np.argmin(np.hypot(jj - mid, ii - mid)))
    qj, qi = int(jj[k]), int(ii[k])
    j0, i0 = int(wj[qj, qi]), int(wi[qj, qi])
    dx, dy = (qi - i0) * FIT_GRID_M, (qj - j0) * FIT_GRID_M
    d = math.hypot(dx, dy)
    ux, uy = dx / d, dy / d  # downstream
    step = min(d / 2, FIT_STEP_M)
    east, north = (i0 - mid) * FIT_GRID_M + ux * step, (j0 - mid) * FIT_GRID_M + uy * step
    up = math.degrees(math.atan2(-ux, -uy)) % 360
    return east, north, round((up - 90) % 360, 1)


# The wall spans only the crossing: the run along its line where the ground CROSS_PROBE_M above
# it is water and CROSS_PROBE_M below it is not, plus CROSS_ABUTMENT_M at each end, at most the
# published length (Itaipu's 4 km and Mangla's 3 km walls stood in open water, round 3).
CROSS_PROBE_M = 90.0
CROSS_ABUTMENT_M = 120.0
CROSS_MIN_M = 100.0
# How far (m) from the fitted centre the crossing's nearest point may lie.
CROSS_REACH_M = 300.0


def crossing(water, east, north, yaw, length_m):
    """The crossing of the wall at (east, north) on the fit grid with ``yaw`` (reservoir at yaw
    + 90°): its centre (east, north) and length, or None where the line crosses no water's end
    within :data:`CROSS_REACH_M` of the centre."""
    n = water.shape[0]
    mid = n // 2
    t = (math.sin(math.radians(yaw)), math.cos(math.radians(yaw)))
    u = (math.sin(math.radians(yaw + 90)), math.cos(math.radians(yaw + 90)))
    half = length_m / 2 + CROSS_REACH_M
    s = np.arange(-half, half + 1e-9, FIT_GRID_M)

    def wet(k):
        x = east + s * t[0] + k * u[0]
        y = north + s * t[1] + k * u[1]
        i = np.rint(x / FIT_GRID_M).astype(int) + mid
        j = np.rint(y / FIT_GRID_M).astype(int) + mid
        ok = (i >= 0) & (i < n) & (j >= 0) & (j < n)
        out = np.zeros(len(s), bool)
        out[ok] = water[j[ok], i[ok]]
        return out

    dam = wet(CROSS_PROBE_M) & ~wet(-CROSS_PROBE_M)
    if not dam.any():
        return None
    k = int(np.argmin(np.where(dam, np.abs(s), np.inf)))
    if abs(s[k]) > CROSS_REACH_M:
        return None
    a = b = k
    while a > 0 and dam[a - 1]:
        a -= 1
    while b < len(s) - 1 and dam[b + 1]:
        b += 1
    centre = (s[a] + s[b]) / 2
    span = s[b] - s[a] + FIT_GRID_M + 2 * CROSS_ABUTMENT_M
    span = max(CROSS_MIN_M, min(length_m, span))
    return east + centre * t[0], north + centre * t[1], span


def flat_water(water, heights, level):
    """The outline's water and the GLO-90 cells within FLAT_TOL_M of ``level`` that touch it."""
    from scipy import ndimage

    flat = np.abs(heights - level) <= FLAT_TOL_M
    flat = ndimage.binary_opening(flat)
    both = water | flat
    labels, _ = ndimage.label(both)
    keep = np.unique(labels[water & (labels > 0)])
    return np.isin(labels, keep) & both


FLAT_TOL_M = 0.5


def refit(w, rings, point, dem: Dem, level):
    """Wall ``w`` moved onto the outline's end above its tailwater (:func:`tailwater_fit`) and
    cut to its crossing (:func:`crossing`), or unchanged where no tailwater is found."""
    lat0, lon0 = point
    water = local_water(rings, lat0, lon0)
    heights = local_dem(dem, lat0, lon0)
    f = tailwater_fit(water, heights, level, w["height_m"])
    if f is None:
        return w
    east, north, yaw = f
    length = w["length_m"]
    cross = crossing(flat_water(water, heights, level), east, north, yaw, length)
    if cross is not None:
        east, north, length = cross
    c = math.cos(math.radians(lat0))
    anchor = [round(lat0 + north / M_PER_DEG, 6), round(lon0 + east / (M_PER_DEG * c), 6)]
    style = "concrete" if w["height_m"] >= 60 and length / w["height_m"] < 8 else "embankment"
    return {**w, "anchor": anchor, "yaw_deg": yaw, "length_m": round(length), "style": style}


# A wall's fine-shore box: the bounds of a rectangle reaching SHORE_UP_M up the reservoir from
# the wall and SHORE_DOWN_M below it, SHORE_HALF_M to either side, blended in over
# SHORE_BLEND_M. Below the wall the game drops the lake where the box holds land.
SHORE_UP_M = 12000.0
SHORE_DOWN_M = 4000.0
SHORE_HALF_M = 4000.0
SHORE_BLEND_M = 800.0
SHORE_CELL_ARCSEC = 3


def shore_box(w):
    """The fine-shore box for wall ``w`` (a ``dam_walls.json`` row): [west, south, east, north]
    on whole multiples of :data:`SHORE_CELL_ARCSEC`, holding the wall."""
    lat0, lon0 = w["anchor"]
    c = math.cos(math.radians(lat0))
    up = math.radians(w["yaw_deg"] + 90.0)
    ue, un = math.sin(up), math.cos(up)
    corners = [(ue * a + un * b, un * a - ue * b)
               for a in (-SHORE_DOWN_M, SHORE_UP_M) for b in (-SHORE_HALF_M, SHORE_HALF_M)]
    xs, ys = [p[0] for p in corners], [p[1] for p in corners]
    q = 3600 / SHORE_CELL_ARCSEC
    snap = lambda v, f: f(v * q) / q  # noqa: E731
    return [
        round(snap(lon0 + min(xs) / (M_PER_DEG * c), math.floor), 6),
        round(snap(lat0 + min(ys) / M_PER_DEG, math.floor), 6),
        round(snap(lon0 + max(xs) / (M_PER_DEG * c), math.ceil), 6),
        round(snap(lat0 + max(ys) / M_PER_DEG, math.ceil), 6),
    ]


def shores_of(w):
    return [{"id": f"dam-gdw-{w['gdw_id']}", "box": shore_box(w), "source": "outline",
             "cell_arcsec": SHORE_CELL_ARCSEC, "blend_m": SHORE_BLEND_M,
             "wall": [w["anchor"][0], w["anchor"][1], w["yaw_deg"], w["length_m"]]}]


def shores_only(refit_from=None) -> int:
    """Recomputes every generated row's ``shores`` from ``dam_walls.json``; with
    ``refit_from`` = (GDW zip, GLO-90 folder), first moves each wall (:func:`refit`)."""
    table = json.loads((ROOT / "data" / "hydrology" / "reservoir_lakes.json").read_text("utf-8"))
    walls = json.loads((ROOT / "data" / "landmarks" / "dam_walls.json").read_text("utf-8"))["walls"]
    if refit_from is not None:
        zip_path, dem_dir = refit_from
        with zipfile.ZipFile(zip_path) as zf:
            points = dam_points(zf)
        feats = rl.gdw_features(zip_path, [w["gdw_id"] for w in walls])
        levels = {r["gdw_id"]: r["level_m"] for r in table["reservoirs"]}
        dem = Dem(dem_dir)
        walls = [refit(w, feats[w["gdw_id"]][1], points[w["gdw_id"]], dem, levels[w["gdw_id"]])
                 for w in walls]
    by_id = {w["gdw_id"]: w for w in walls}
    rows = [r for r in table["reservoirs"] if r["gdw_id"] != NASSER]
    for r in rows:
        r.pop("shores", None)
        if r["gdw_id"] in by_id:
            r["shores"] = shores_of(by_id[r["gdw_id"]])
    write_tables(rows, walls)
    print(f"{sum('shores' in r for r in rows)} shore boxes")
    return 0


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


def main() -> int:
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    p.add_argument("--zip", type=Path)
    p.add_argument("--dem", type=Path)
    p.add_argument("--fetch", action="store_true")
    p.add_argument("--shores-only", action="store_true")
    p.add_argument("--refit-walls", action="store_true")
    args = p.parse_args()
    if args.shores_only:
        return shores_only()
    if args.refit_walls:
        if args.zip is None or args.dem is None:
            p.error("--refit-walls needs --zip and --dem")
        return shores_only((args.zip, args.dem))
    if args.zip is None or args.dem is None:
        p.error("--zip and --dem are required")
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
    rows, walls = [], []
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
        w = wall(dem, rings, points[g], level, a, fill_year, row["dam"])
        if w:
            w = refit(w, rings, points[g], dem, level)
            walls.append(w)
            row["shores"] = shores_of(w)
    write_tables(rows, walls)
    print(f"{len(rows)} reservoirs, {len(walls)} walls")
    return 0


def write_tables(rows, walls):
    path = ROOT / "data" / "hydrology" / "reservoir_lakes.json"
    text = path.read_text(encoding="utf-8")
    table = json.loads(text)
    nasser = table["reservoirs"][0]
    assert nasser["gdw_id"] == NASSER
    # Keep the hand-written Nasser entry's text; one line per generated row after it.
    head = text[: text.index('\n    },\n    {"gdw_id"') + 6] if '\n    },\n    {"gdw_id"' in text else text[: text.rstrip().rfind("]")].rstrip()
    out = head + ",\n" + ",\n".join("    " + json.dumps(r, ensure_ascii=False) for r in rows) + "\n  ]\n}\n"
    json.loads(out)
    path.write_text(out, encoding="utf-8")
    wpath = ROOT / "data" / "landmarks" / "dam_walls.json"
    wtext = wpath.read_text(encoding="utf-8")
    whead = wtext[: wtext.index('  "walls": [')]
    wout = whead + '  "walls": [\n' + ",\n".join("    " + json.dumps(w, ensure_ascii=False) for w in walls) + "\n  ]\n}\n"
    json.loads(wout)
    wpath.write_text(wout, encoding="utf-8")


if __name__ == "__main__":
    sys.exit(main())
