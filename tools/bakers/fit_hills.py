#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "scipy", "tifffile", "imagecodecs"]
# ///
"""Fit the surveyed city hills' knobs (`data/landmarks/hills.json`, `timefly_core::landmarks::hills`).

A region's ground is ETOPO 2022 at one arc-minute, each node the mean of the four cells round
it (`tools/bake/timefly_bake/etopo.py`), read bilinearly: a hill a few kilometres across loses
most of its height. For each hill of HILLS below this:

1. Reads Copernicus GLO-30 (pixel centres on whole arc-seconds, first row on the north edge;
   fetched from copernicus-dem-30m.s3.amazonaws.com into CACHE_DIR) on a STEP_M grid round the
   anchor, takes its 3 x 3 median then 3 x 3 mean (so lone buildings and tree crowns drop out)
   and caps it at the cited summit: the survey. Over the sea (GLO-30 at 1 m or less) the survey
   is the ground of step 2, so no knob reaches out over the water.
2. The game's ground under the hill: with BASE_DIR, the region's own (`real_bake_region`'s
   `hill_base_dump`: a Present region round the anchor, finalised, its hill knobs taken out,
   read every 30 m), which carries the grid's own texels, rivers and graded works; without it,
   ETOPO 60″ (NCEI's OPeNDAP server) as the game reads it: node means, bilinear.
3. Greedily, from the highest crest (a cell no lower than CREST_CELLS cells either side along
   one grid direction, the survey smoothed over CREST_SIGMA cells) of the hill ground still
   more than STOP_M under the survey, adds a knob (`Crater::knob`:
   `h + max(top - h, 0) (1 - (d/r)^2)^2`) topped at the survey there, its radius (R_MIN_M to
   R_MAX_M) the one that brings the whole grid nearest the survey, a metre over it costing
   OVER_WEIGHT metres under and a metre of misfit between neighbouring cells' rises
   SLOPE_WEIGHT; a knob that helps nowhere is skipped. A knob is flat at its centre: one set
   on a flank leaves a terrace. "Hill ground" is the ground 25 m over the median of the ring
   FIT_M to FIT_M + 1500 m out, connected to the summit and within FIT_M of the anchor. At most
   MAX_KNOBS knobs.
4. Refines the knobs together (`refine`: least squares, REFINE_EVALS evaluations) toward the
   survey smoothed over REFINE_SIGMA_CELLS cells, slopes included: the greedy knobs' round
   rims and the hollows between them (Mount Royal and Urca, 2026-12-11 renders) smooth into
   one hill. The knobs are written in order of top, the order the game raises them in.
5. A summit the survey shaves (radar on steep rock, the smoothing) by more than 15 m keeps one
   150 m knob at its cited height where the survey peaks.

    cargo test --release -p timefly_worldgen --test real_bake_region hill_base_dump -- --ignored
        (with TIMEFLY_REAL_DATA and HILL_DUMP_OUT=BASE_DIR)
    uv run --script tools/bakers/fit_hills.py data/landmarks/hills.json [CACHE_DIR [BASE_DIR]]

CACHE_DIR (default a new temporary directory) keeps the GLO-30 tiles (about 30 MB each) and the
ETOPO reads between runs. FIT_ONLY (ids, comma-separated) fits only those hills, and writes
only them. Prints, per hill, the knob count, the hill ground's RMS shortfall before and after,
the slope misfit, and the shares of the hill ground in hollows 2 m deeper than the survey's
(`pits`) and on terraces (`terraces`). About a minute a hill.
"""

from __future__ import annotations

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import json
import math
import os
import re
import sys
import tempfile
import urllib.request

import numpy as np
import tifffile
from scipy.optimize import least_squares
from scipy.ndimage import binary_dilation, gaussian_filter, grey_closing, label, median_filter, uniform_filter

STEP_M = 30.0
STOP_M = float(os.environ.get("FIT_STOP_M", 8.0))
OVER_WEIGHT = 2.5
SLOPE_WEIGHT = float(os.environ.get("FIT_SLOPE_WEIGHT", 2.0))
MAX_KNOBS = int(os.environ.get("FIT_MAX_KNOBS", 80))
BASE_HALF = 136
REFINE_SIGMA_CELLS = 1.5
REFINE_SLOPE_WEIGHT = 1.0
REFINE_EVALS = int(os.environ.get("FIT_REFINE_EVALS", 80))
REFINE_REACH_CELLS = 8
CREST_CELLS = int(os.environ.get("FIT_CREST_CELLS", 3))
CREST_SIGMA = float(os.environ.get("FIT_CREST_SIGMA", 2.0))
R_MAX_M, R_MIN_M = 1500.0, 40.0
EARTH_M_PER_DEG = 111_195.0
GLO_URL = "https://copernicus-dem-30m.s3.amazonaws.com/{n}/{n}.tif"
ETOPO_URL = (
    "https://www.ngdc.noaa.gov/thredds/dodsC/global/ETOPO2022/60s/60s_surface_elev_netcdf/"
    "ETOPO_2022_v1_60s_N90W180_surface.nc"
)
GLO_CREDIT = (
    "Copernicus DEM GLO-30 (produced using Copernicus WorldDEM-30 (c) DLR e.V. 2010-2014 and (c) "
    "Airbus Defence and Space GmbH 2014-2018 provided under COPERNICUS by the European Union and "
    "ESA; all rights reserved), tile {tiles}, read 2026-12-11: knobs fitted to its surface over "
    "ETOPO 2022 60″ by tools/bakers/fit_hills.py; the hill's ground within {after} m RMS of "
    "the survey (ETOPO alone {before} m)"
)
TO_CITE = "Summit {top} m: builder's figure (to cite), the hill's commonly given height"

# id, name, city, anchor lat, lon, cited summit (m), fit radius (m), summit source (None: to cite)
HILLS = [
    ("cerro-unita", "Cerro Unita", "Huara", -19.94916, -69.63372, 1263, 800,
     "https://patrimonio.bienes.cl/patrimonio/cerro-unita/ (isolated hill rising above the pampa; summit height from the local maximum of the cited Copernicus tile)."),
    ("mount-royal", "Mount Royal", "Montreal", 45.5065, -73.5877, 233, 2600,
     "https://en.wikipedia.org/wiki/Mount_Royal (summit 233 m at the Colline de la Croix; Outremont 211 m, Westmount 201 m)"),
    ("arthurs-seat", "Arthur's Seat", "Edinburgh", 55.9441, -3.1618, 251, 1800,
     "https://en.wikipedia.org/wiki/Arthur%27s_Seat (summit 251 m)"),
    ("lycabettus", "Mount Lycabettus", "Athens", 37.9838, 23.7432, 277, 1500,
     "https://en.wikipedia.org/wiki/Mount_Lycabettus (summit 277 m)"),
    ("sugarloaf", "Sugarloaf Mountain and Morro da Urca", "Rio de Janeiro", -22.9496, -43.1600, 396, 1500,
     "https://en.wikipedia.org/wiki/Sugarloaf_Mountain (summit 396 m)"),
    ("montjuic", "Montjuïc", "Barcelona", 41.3636, 2.1586, 184, 2200, None),
    ("montmartre", "Montmartre", "Paris", 48.8867, 2.3431, 130, 1300, None),
    ("fourviere", "Fourvière", "Lyon", 45.7623, 4.8226, 294, 1500, None),
    ("gellert", "Gellért Hill", "Budapest", 47.4867, 19.0453, 235, 1300, None),
    ("petrin", "Petřín", "Prague", 50.0833, 14.3953, 327, 1500, None),
    ("mount-eden", "Maungawhau / Mount Eden", "Auckland", -36.8770, 174.7643, 196, 1100, None),
    ("one-tree-hill", "Maungakiekie / One Tree Hill", "Auckland", -36.9001, 174.7832, 182, 1200,
     "https://en.wikipedia.org/wiki/Maungakiekie_/_One_Tree_Hill (summit 182 m)"),
    ("diamond-head", "Diamond Head", "Honolulu", 21.2617, -157.8056, 232, 1800,
     "https://en.wikipedia.org/wiki/Diamond_Head,_Hawaii (summit 762 ft, 232 m)"),
    ("twin-peaks", "Twin Peaks and Mount Davidson", "San Francisco", 37.7470, -122.4500, 282, 2400, None),
    ("golden-gate-bluffs", "Golden Gate bluffs and the Presidio", "San Francisco", 37.7990, -122.4740, 120, 2400, None),
    ("namsan", "Namsan", "Seoul", 37.5512, 126.9882, 262, 1800, None),
    ("camlica", "Çamlıca Hill", "Istanbul", 41.0270, 29.0690, 268, 1800, None),
    ("mount-victoria", "Mount Victoria", "Wellington", -41.2961, 174.7942, 196, 1500, None),
    ("bukit-timah", "Bukit Timah Hill", "Singapore", 1.3540, 103.7764, 164, 1800, None),
    ("vomero", "Vomero and Castel Sant'Elmo", "Naples", 40.8436, 14.2386, 250, 2000, None),
    ("garde", "Notre-Dame de la Garde hill", "Marseille", 43.2840, 5.3712, 149, 1500, None),
    ("san-cristobal", "Cerro San Cristóbal", "Santiago", -33.4256, -70.6333, 880, 2500, None),
    ("monte-urgull", "Monte Urgull", "San Sebastián", 43.3245, -1.9877, 123, 700, None),
    ("quebec-cap", "Cap Diamant", "Quebec City", 46.8070, -71.2070, 100, 1600, None),
]


@traced
def tile_name(a: int, o: int) -> str:
    ns = f"N{a:02d}" if a >= 0 else f"S{-a:02d}"
    ew = f"E{o:03d}" if o >= 0 else f"W{-o:03d}"
    return f"Copernicus_DSM_COG_10_{ns}_00_{ew}_00_DEM"


class Glo:
    def __init__(self, cache: str):
        self.cache, self.tiles = cache, {}

    def tile(self, a: int, o: int):
        if (a, o) not in self.tiles:
            name = tile_name(a, o)
            path = os.path.join(self.cache, name + ".tif")
            if not os.path.exists(path):
                try:
                    urllib.request.urlretrieve(GLO_URL.format(n=name), path + ".part")
                    os.replace(path + ".part", path)
                except OSError:
                    path = None
            self.tiles[(a, o)] = tifffile.imread(path).astype(np.float32) if path else None
        return self.tiles[(a, o)]

    def at(self, lat: float, lon: float) -> float:
        a, o = math.floor(lat), math.floor(lon)
        t = self.tile(a, o)
        if t is None:
            return 0.0
        h, w = t.shape
        i = min(max(int(round((a + 1 - lat) * h)), 0), h - 1)
        j = min(max(int(round((lon - o) * w)), 0), w - 1)
        return float(t[i, j])


@traced
def grid_points(lat0, lon0, half_m):
    n = int(half_m / STEP_M)
    yy, xx = np.mgrid[-n : n + 1, -n : n + 1] * STEP_M  # rows run south
    lat = lat0 - yy / EARTH_M_PER_DEG
    lon = lon0 + xx / (EARTH_M_PER_DEG * math.cos(math.radians(lat0)))
    return xx, -yy, lat, lon


@traced
def etopo_ground(lat0, lon0, lat, lon, cache):
    i0 = int(math.floor((lat0 + 90) * 60)) - 6
    j0 = int(math.floor((lon0 + 180) * 60)) - 8
    path = os.path.join(cache, f"etopo_{i0}_{j0}.txt")
    if not os.path.exists(path):
        url = f"{ETOPO_URL}.ascii?z%5B{i0}:1:{i0 + 12}%5D%5B{j0}:1:{j0 + 16}%5D"
        with urllib.request.urlopen(url, timeout=120) as r, open(path, "w") as f:
            f.write(r.read().decode())
    rows = []
    for line in open(path):
        m = re.match(r"^\[(\d+)\], (.*)", line)
        if m:
            rows.append([float(x) for x in m.group(2).split(",")])
    z = np.array(rows, np.float32)
    nodes = (z[:-1, :-1] + z[1:, :-1] + z[:-1, 1:] + z[1:, 1:]) / 4
    nlat0, nlon0 = -90 + (i0 + 1) / 60, -180 + (j0 + 1) / 60  # node (0, 0)
    u, v = (lat - nlat0) * 60, (lon - nlon0) * 60
    i, j = np.floor(u).astype(int), np.floor(v).astype(int)
    fu, fv = u - i, v - j
    a = nodes[i, j] * (1 - fv) + nodes[i, j + 1] * fv
    b = nodes[i + 1, j] * (1 - fv) + nodes[i + 1, j + 1] * fv
    return a * (1 - fu) + b * fu


@traced
def knob(h, d2, top, r):
    w = (1 - np.minimum(d2 / (r * r), 1.0)) ** 2
    return h + np.maximum(top - h, 0) * w


@traced
def base_ground(hid, n, base_dir):
    z = np.fromfile(os.path.join(base_dir, f"{hid}.f32"), "<f4").reshape(2 * BASE_HALF + 1, -1)
    return z[BASE_HALF - n : BASE_HALF + n + 1, BASE_HALF - n : BASE_HALF + n + 1].astype(np.float64)


@traced
def crests(z):
    """Cells on a crest of `z` (smoothed): no lower than the CREST_CELLS cells either side
    along one of the four grid directions at least. A knob is flat at its centre, so one set on
    a flank leaves a terrace there; on a crest the ground is level across it anyway."""
    z = gaussian_filter(z, CREST_SIGMA)
    n = z.shape[0]
    pad = np.pad(z, CREST_CELLS, mode="edge")
    out = np.zeros(z.shape, bool)
    for di, dj in ((0, 1), (1, 0), (1, 1), (1, -1)):
        top = np.ones(z.shape, bool)
        for k in range(1, CREST_CELLS + 1):
            for sgn in (1, -1):
                i0, j0 = CREST_CELLS + sgn * k * di, CREST_CELLS + sgn * k * dj
                top &= z >= pad[i0 : i0 + n, j0 : j0 + z.shape[1]]
        out |= top
    return out


@traced
def pits(x, survey, mask):
    """Hill-ground cells (share) sitting in a hollow 2 m deeper than the survey's there."""
    depth = lambda z: grey_closing(z, size=(7, 7)) - z
    return round(float(((depth(x) - depth(survey))[mask] > 2.0).mean()), 3)


@traced
def terraces(x, survey, mask):
    """Hill-ground cells (share) under a quarter as steep as the survey where it slopes 1 in 10."""
    slope = lambda z: np.hypot(*np.gradient(z, STEP_M))
    s = slope(survey)
    return round(float(((slope(x) < 0.25 * s) & (s > 0.1))[mask].mean()), 3)


@traced
def apply_knobs(h, east, north, knobs):
    """`knobs` raised on `h` in list order, as the game folds them."""
    for e, n, top, r in knobs:
        h = knob(h, (east - e) ** 2 + (north - n) ** 2, top, r)
    return h


@traced
def refine(knobs, ground, survey, hill_ground, east, north, zone, cited, fit_m):
    """The greedy knobs moved, raised, lowered and resized together (least squares, every 2nd
    cell) toward the survey smoothed over REFINE_SIGMA_CELLS, a metre over it costing
    sqrt(OVER_WEIGHT) under, and the slope's misfit REFINE_SLOPE_WEIGHT: the greedy knobs'
    round rims and the hollows between them smooth into one hill. Kept in order of top, the
    order they are raised in."""
    sub = (slice(None, None, 2), slice(None, None, 2))
    e_, n_, g_, z_ = east[sub], north[sub], ground[sub], zone[sub]
    near = binary_dilation(hill_ground, iterations=REFINE_REACH_CELLS)
    smooth = gaussian_filter(survey, REFINE_SIGMA_CELLS)
    t_ = np.where(near, np.maximum(smooth, ground), np.minimum(smooth, ground))[sub]
    tx, ty = np.diff(t_, axis=1), np.diff(t_, axis=0)
    k = len(knobs)

    def ordered(p):
        q = p.reshape(k, 4)
        return q[np.argsort(q[:, 2], kind="stable")]

    def residuals(p):
        h = apply_knobs(g_, e_, n_, ordered(p))
        err = h - t_
        err = np.where(err > 0, err * math.sqrt(OVER_WEIGHT), err)
        sx = (np.diff(h, axis=1) - tx)[z_[:, :-1]]
        sy = (np.diff(h, axis=0) - ty)[z_[:-1, :]]
        return np.concatenate([err[z_], REFINE_SLOPE_WEIGHT * sx, REFINE_SLOPE_WEIGHT * sy])

    lo = np.tile([-fit_m, -fit_m, 0.0, R_MIN_M], k)
    hi = np.tile([fit_m, fit_m, float(cited), R_MAX_M], k)
    p0 = np.clip(np.array(knobs, float).ravel(), lo + 1e-6, hi - 1e-6)
    got = least_squares(residuals, p0, bounds=(lo, hi), max_nfev=REFINE_EVALS,
                        x_scale=np.tile([50.0, 50.0, 10.0, 50.0], k), diff_step=1e-3)
    kept, h = [], ground.copy()
    for q in ordered(got.x):
        raised = knob(h, (east - q[0]) ** 2 + (north - q[1]) ** 2, q[2], q[3])
        if (raised - h).max() >= 0.5:
            kept.append([round(float(v), 1) for v in q])
            h = raised
    return kept


@traced
def fit(hill, glo, cache, base_dir):
    hid, name, city, lat0, lon0, cited, fit_m, summit_src = hill
    east, north, lat, lon = grid_points(lat0, lon0, fit_m + R_MAX_M)
    g = np.vectorize(glo.at)(lat, lon).astype(np.float32)
    if base_dir:
        ground = base_ground(hid, east.shape[0] // 2, base_dir)
    else:
        ground = etopo_ground(lat0, lon0, lat, lon, cache)
    survey = np.minimum(uniform_filter(median_filter(g, size=3), size=3), cited)
    survey = np.where(g <= 1.0, np.minimum(ground, survey), survey)
    d = np.hypot(east, north)
    base = float(np.median(survey[(d >= fit_m) & (d <= fit_m + 1500)]))
    high = (survey >= base + 25) & (d <= fit_m)
    parts, _ = label(high)
    core = np.where((d <= 600) & high, survey, -1e9)
    seed = np.unravel_index(np.argmax(core), survey.shape)
    hill_ground = (parts == parts[seed]) & (parts[seed] > 0)
    h = ground.copy()
    sx, sy = np.diff(survey, axis=1), np.diff(survey, axis=0)

    def cost(x):
        under = np.where(x > survey, (x - survey) * OVER_WEIGHT, survey - x).sum()
        slope = np.abs(np.diff(x, axis=1) - sx).sum() + np.abs(np.diff(x, axis=0) - sy).sum()
        return under + SLOPE_WEIGHT * slope
    err = cost(h)
    radii = [R_MAX_M * 0.82**k for k in range(20) if R_MAX_M * 0.82**k >= R_MIN_M]
    knobs = []
    open_ground = hill_ground & crests(survey) if CREST_CELLS > 0 else hill_ground.copy()
    while len(knobs) < MAX_KNOBS:
        cand = np.where(open_ground & (survey - h > STOP_M), survey, -1e9)
        k = np.argmax(cand)
        if cand.flat[k] < -1e8:
            break
        top = float(survey.flat[k])
        d2 = (east - east.flat[k]) ** 2 + (north - north.flat[k]) ** 2
        best = min(((cost(hn), r, hn) for r in radii for hn in [knob(h, d2, top, r)]), key=lambda t: t[0])
        if best[0] >= err:
            open_ground.flat[k] = False
            continue
        err, r, h = best
        knobs.append([round(float(east.flat[k]), 1), round(float(north.flat[k]), 1), round(top, 1), round(r, 1)])
    if knobs:
        knobs = refine(knobs, ground, survey, hill_ground, east, north, d <= fit_m + 400, cited, fit_m)
        h = apply_knobs(ground.copy(), east, north, knobs)
    peak = np.argmax(np.where(hill_ground, survey, -1e9))
    if cited - survey.flat[peak] > 15:
        d2 = (east - east.flat[peak]) ** 2 + (north - north.flat[peak]) ** 2
        h = knob(h, d2, cited, 150.0)
        survey = np.where(d2 < 150.0**2, np.maximum(survey, knob(survey, d2, cited, 150.0)), survey)
        knobs.append([round(float(east.flat[peak]), 1), round(float(north.flat[peak]), 1), float(cited), 150.0])
    rms = lambda x: round(float(np.sqrt(((survey - x)[hill_ground] ** 2).mean())))
    inner = hill_ground[:-1, :-1]
    grad = lambda x: round(float(np.sqrt(((np.diff(x, axis=1)[:-1] - sx[:-1]) ** 2 + (np.diff(x, axis=0)[:, :-1] - sy[:, :-1]) ** 2)[inner].mean()) / STEP_M), 3)
    tiles = sorted({tile_name(math.floor(a), math.floor(o))[22:-7].replace("_00_", " ")
                    for a, o in zip(lat[[0, 0, -1, -1], [0, -1, 0, -1]], lon[[0, 0, -1, -1], [0, -1, 0, -1]])})
    print(f"{hid:<16} {len(knobs):>3} knobs, RMS shortfall {rms(ground):>4} -> {rms(h):>3} m, "
          f"slope error {grad(h)}, pits {pits(h, survey, hill_ground)}, terraces {terraces(h, survey, hill_ground)}", flush=True)
    return {
        "id": hid, "name": name, "city": city, "anchor": [lat0, lon0], "summit_m": float(cited),
        "knobs_m": knobs,
        "sources": [GLO_CREDIT.format(tiles=", ".join(tiles), after=rms(h), before=rms(ground)),
                    summit_src or TO_CITE.format(top=cited)],
    }


WHY = (
    "City hills narrower than the region terrain's one-arc-minute ETOPO grid, which averages most "
    "of their height away (owner question 2026-12-11, Mount Royal). Each hill's knobs ([east, "
    "north, top, radius], metres from its anchor) raise the ground back toward Copernicus GLO-30 "
    "in regions drawn from today's terrain (timefly_core::landmarks::hills). Fitted by "
    "tools/bakers/fit_hills.py."
)


@traced
def write(path, hills):
    out = ["{", '  "version": 1,', f'  "why": {json.dumps(WHY, ensure_ascii=False)},', '  "hills": [']
    for i, h in enumerate(hills):
        out.append("    {")
        for key in ("id", "name", "city", "anchor", "summit_m"):
            out.append(f'      "{key}": {json.dumps(h[key], ensure_ascii=False)},')
        out.append('      "knobs_m": [')
        out.append(",\n".join("        " + json.dumps(k) for k in h["knobs_m"]))
        out.append("      ],")
        out.append('      "sources": [' + ", ".join(json.dumps(s, ensure_ascii=False) for s in h["sources"]) + "]")
        out.append("    }" + ("," if i < len(hills) - 1 else ""))
    out += ["  ]", "}", ""]
    with open(path, "w", encoding="utf-8") as f:
        f.write("\n".join(out))


@traced
def main():
    out = sys.argv[1]
    cache = sys.argv[2] if len(sys.argv) > 2 else tempfile.mkdtemp(prefix="hills-")
    base_dir = sys.argv[3] if len(sys.argv) > 3 else None
    only = os.environ.get("FIT_ONLY")
    os.makedirs(cache, exist_ok=True)
    glo = Glo(cache)
    write(out, [fit(h, glo, cache, base_dir) for h in HILLS if not only or h[0] in only.split(",")])


if __name__ == "__main__":
    main()
