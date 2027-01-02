#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "scipy", "tifffile", "imagecodecs", "zstandard"]
# ///
"""Bake the fine relief boxes (`data/terrain/fine_relief.bin`, `timefly_core::region::fine_relief`).

A region's ground is ETOPO 2022 at one arc-minute, each node the mean of the four cells round
it (`tools/bake/timefly_bake/etopo.py`), read bilinearly. A canyon narrower than a few
kilometres loses most of its depth to that: the Colorado at Phantom Ranch drew 330 m over its
bed, the rims 200 m under theirs, and no wall steeper than 14 degrees (the survey's: 45 and
more). For each box of BOXES below this:

1. Reads Copernicus GLO-30 (pixel centres on whole arc-seconds, first row on the north edge;
   fetched from copernicus-dem-30m.s3.amazonaws.com into CACHE_DIR) and takes its mean over each
   STEP_AS cell, centred on whole multiples of STEP_AS (a 7-pixel box, the edge pixels at half
   weight): the survey.
2. Reads the ETOPO 60″ cells round the box (a local copy of the global netCDF when ETOPO_NC is
   given, else NCEI's OPeNDAP server) and builds the game's coarse ground at the same points:
   node means, bilinear.
3. Stores the survey less the coarse ground, whole metres (i16), rows from the south, as one
   zstd frame per box.

    uv run --script tools/bakers/bake_fine_relief.py data/terrain/fine_relief.bin [CACHE_DIR] [ETOPO_NC]

Format, little-endian: `"TFRELIEF"`, `version: u32` (1), `count: u32`; per box `id_len: u8`,
the id (UTF-8), `south_as: i32`, `west_as: i32` (arc-seconds, the first sample's), `step_as:
u16`, `rows: u16`, `cols: u16`, `feather_m: f32`, `bytes: u32`, then that many bytes: a zstd
frame of `rows × cols` i16, row 0 the southernmost. Deterministic: the same tiles, ETOPO and
table give the same bytes. The shipped file was baked from the local netCDF; the OPeNDAP
server's ASCII rounds a few cells, which moves about one sample in 200,000 by a metre. Prints, per box, the residual's range and the coarse ground's RMS
error before (the residual) and after (its rounding).
"""

from __future__ import annotations

import json
import math
import os
import re
import struct
import sys
import tempfile
import urllib.request

from pathlib import Path

import numpy as np
import tifffile
import zstandard

_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import configure, traced  # noqa: E402

STEP_AS = 6
EARTH_M_PER_DEG = 111_195.0
# A corridor's waypoint moves to the lowest ground within this (m); see `corridor_weight`.
SNAP_M = 3000.0
LOW_WINDOW_M = 3000.0
# The band (m) inside a box's edge over which its relief fades in.
FEATHER_M = 3000.0
GLO_URL = "https://copernicus-dem-30m.s3.amazonaws.com/{n}/{n}.tif"
# Armenia and Azerbaijan are left out of the public 30 m set; the 90 m one has them.
GLO90_URL = "https://copernicus-dem-90m.s3.amazonaws.com/{n}/{n}.tif"
ETOPO_URL = (
    "https://www.ngdc.noaa.gov/thredds/dodsC/global/ETOPO2022/60s/60s_surface_elev_netcdf/"
    "ETOPO_2022_v1_60s_N90W180_surface.nc"
)

# id, name, south, west, north, east (degrees; edges on whole multiples of STEP_AS)
# A box's corridor: the residual is kept within `full_m` of the paths (each the least-cost way
# along the valley floor through its waypoints, upstream first) and fades out over `fade_m`
# beyond. Without one a whole box takes the survey, which reads as a rectangle of sharp ground
# in country that is rugged all round (Colca, the Yarlung Tsangpo); the Grand Canyon's plateau
# is smooth round its box, which keeps its side canyons whole.
def _lane(full_m, fade_m, *paths):
    return {"full_m": full_m, "fade_m": fade_m, "paths": paths}


# id, name, south, west, north, east (degrees; edges on whole multiples of STEP_AS), corridor
BOXES = [
    # Lees Ferry and Marble Canyon to the Grand Wash Cliffs, with the Little Colorado's gorge,
    # Havasu Canyon and Peach Springs Canyon down to Diamond Creek.
    ("grand-canyon", "Grand Canyon", 35.70, -113.98, 36.95, -111.55, None),
    # The Colca from Chivay past Cabanaconde to below Huambo.
    ("colca", "Colca Canyon", -15.95, -72.40, -15.40, -71.50,
     _lane(5000, 8000, [(-15.638, -71.601), (-15.62, -71.97), (-15.85, -72.30)])),
    # The Cotahuasi from the town of Cotahuasi to its meeting with the Ocoña.
    ("cotahuasi", "Cotahuasi Canyon", -15.55, -73.20, -15.05, -72.75,
     _lane(5000, 8000, [(-15.215, -72.890), (-15.45, -73.13)])),
    # The great bend round Namcha Barwa: Pe to Medog.
    ("yarlung-tsangpo", "Yarlung Tsangpo Grand Canyon", 29.25, 94.60, 30.10, 95.55,
     _lane(6000, 10000, [(29.51, 94.86), (29.34, 95.33)])),
    # The Kali Gandaki between Dhaulagiri and Annapurna, Jomsom to Tatopani.
    ("kali-gandaki", "Kali Gandaki Gorge", 28.35, 83.45, 28.90, 83.85,
     _lane(6000, 10000, [(28.78, 83.73), (28.48, 83.65)])),
    # The Jinsha between the Jade Dragon and Haba Snow Mountains, Qiaotou to Daju.
    ("tiger-leaping", "Tiger Leaping Gorge", 27.05, 99.95, 27.45, 100.35,
     _lane(5000, 8000, [(27.205, 100.075), (27.35, 100.23)])),
    # The Urique through the Barranca del Cobre to Urique town.
    ("copper-canyon", "Copper Canyon", 27.00, -108.10, 27.85, -107.45,
     _lane(6000, 8000, [(27.75, -107.60), (27.52, -107.80), (27.215, -107.917)])),
    # The Snake from Hells Canyon Dam to the Salmon's mouth.
    ("hells-canyon", "Hells Canyon", 45.10, -116.95, 45.95, -116.45,
     _lane(6000, 8000, [(45.244, -116.701), (45.857, -116.792)])),
    # The Tara through Durmitor to Šćepan Polje.
    ("tara", "Tara River Canyon", 42.90, 18.85, 43.40, 19.65,
     _lane(4000, 6000, [(42.97, 19.57), (43.149, 19.296), (43.33, 18.87)])),
    # The Gunnison below the Crystal Dam.
    ("black-canyon-gunnison", "Black Canyon of the Gunnison", 38.45, -107.95, 38.75, -107.55,
     _lane(3000, 5000, [(38.51, -107.62), (38.58, -107.72), (38.70, -107.90)])),
    # The Fish River from below Seeheim to Ai-Ais.
    ("fish-river", "Fish River Canyon", -28.00, 17.40, -27.30, 17.80,
     _lane(4000, 6000, [(-27.38, 17.66), (-27.65, 17.60), (-27.92, 17.49)])),
    # The Blyde from Bourke's Luck to the Blydepoort dam.
    ("blyde-river", "Blyde River Canyon", -24.80, 30.70, -24.45, 30.95,
     _lane(4000, 6000, [(-24.676, 30.812), (-24.54, 30.80)])),
    # The Verdon from Castellane to the Lac de Sainte-Croix.
    ("verdon", "Gorges du Verdon", 43.68, 6.15, 43.88, 6.58,
     _lane(3000, 5000, [(43.847, 6.513), (43.78, 6.38), (43.764, 6.250)])),
    # The Green and the Colorado to their meeting, and Cataract Canyon below.
    ("canyonlands", "Canyonlands", 37.90, -110.25, 38.70, -109.50,
     _lane(6000, 8000, [(38.58, -109.60), (38.19, -109.89), (37.98, -110.18)],
              [(38.62, -110.15), (38.19, -109.89)])),
    # Mount Olympus: the ring of peaks round Mytikas, the Kazania cirque and the Mavrolongos gorge.
    ("mount-olympus", "Mount Olympus", 40.02, 22.24, 40.16, 22.48, None),
    # The bowl La Paz lies in, under the edge of the plateau El Alto stands on: down the
    # Choqueyapu from above the city to Mallasa and the Valley of the Moon, and the Achocalla
    # basin beside it.
    ("la-paz-rim", "La Paz", -16.76, -68.30, -16.34, -67.92,
     _lane(5000, 7000, [(-16.42, -68.145), (-16.50, -68.133), (-16.54, -68.08), (-16.60, -68.06)],
              [(-16.575, -68.155), (-16.60, -68.06)])),
    # The Bay of Kotor and the mountains over it, up to Lovćen and Orjen's foot.
    ("bay-of-kotor", "Bay of Kotor", 42.34, 18.48, 42.60, 18.90, None),
    # The Drina's narrow valley at Višegrad.
    ("visegrad", "Drina at Višegrad", 43.70, 19.16, 43.88, 19.42, None),
    # The long ridge under Gjirokastër's castle and the slopes on both sides of it.
    ("gjirokastra", "Gjirokastër", 40.02, 20.06, 40.13, 20.22, None),
    # The meeting of the Mtkvari and the Aragvi, and the hill of the Jvari church over it.
    ("mtskheta", "Mtskheta", 41.79, 44.65, 41.89, 44.81, None),
    # The ravine of the Azat round Geghard.
    ("geghard", "Geghard", 40.10, 44.76, 40.18, 44.88, None),
    # The shelf of Haghpat over the gorge of the Debed.
    ("haghpat", "Haghpat", 41.04, 44.62, 41.14, 44.78, None),
    # The high valley of Ushguli under Shkhara.
    ("ushguli", "Ushguli", 42.86, 42.92, 43.00, 43.12, None),
    # The hill of Khinalig among its valleys.
    ("khinalig", "Khinalig", 41.12, 48.04, 41.24, 48.22, None),
    # The spur of Derbent's citadel, at the narrow place between the hills and the sea.
    ("derbent", "Derbent", 42.01, 48.18, 42.11, 48.32, None),
    # The cliff of Bandiagara over Teli and Kani Kombole.
    ("bandiagara", "Bandiagara", 14.12, -3.68, 14.24, -3.48, None),
    # The plateau of Cidade Velha's fort, 120 m over the sea, and the valley beside it.
    ("cidade-velha", "Cidade Velha", 14.90, -23.65, 14.97, -23.55, None),
    # Sukur's plateau, with steep edges on every side.
    ("sukur", "Sukur", 10.66, 13.50, 10.82, 13.65, None),
    # The ridge of the Diy-Gid-Biy ruins in the Mandara Mountains.
    ("diy-gid-biy", "Diy-Gid-Biy", 10.84, 13.72, 10.97, 13.88, None),
    # The north edge of the Simien Mountains, over a kilometre high, and the gorge of the Jinbar.
    ("simien", "Simien Mountains", 13.20, 38.03, 13.32, 38.18, None),
    # The twelve hills round Antananarivo stand up from a plain: this is Ambohimanga, the blue one.
    ("ambohimanga", "Ambohimanga", -18.81, 47.51, -18.71, 47.62, None),
    # Le Morne Brabant, a block of basalt 556 m high on a spit of sand.
    ("le-morne", "Le Morne", -20.51, 57.27, -20.40, 57.38, None),
    # Port Louis between its hills and its harbour.
    ("port-louis", "Port Louis", -20.21, 57.45, -20.12, 57.55, None),
    # Moroni's shore under Karthala, which the coarse ground lifts 100 m.
    ("moroni", "Moroni", -11.76, 43.21, -11.65, 43.32, None),
    # Meintjieskop, the ridge in Pretoria that the Union Buildings sit against.
    ("meintjieskop", "Meintjieskop", -25.79, 28.16, -25.69, 28.27, None),
    # The slope that the Canal du Midi comes down by eight locks, west of Beziers.
    ("fonserannes", "Fonserannes", 43.28, 3.14, 43.38, 3.26, None),
    # The sharp ridge that a castle stands on, east of the Fenouillèdes.
    ("queribus", "Quéribus", 42.79, 2.56, 42.89, 2.69, None),
    # Hilly towns with outdoor escalators (data/escalators/README.md), whose streets the coarse
    # ground leaves nearly level: 2% where they climb 14%.
    # Barcelona from the sea to Collserola: Montjuïc, el Carmel, Roquetes, Santa Coloma.
    ("barcelona", "Barcelona", 41.32, 2.04, 41.53, 2.30, None),
    # Hong Kong Island's north shore and Kowloon, Tsuen Wan to Sha Tin.
    ("hong-kong", "Hong Kong", 22.20, 114.05, 22.46, 114.34, None),
    ("san-sebastian", "San Sebastián, Pasaia and Hernani", 43.17, -2.08, 43.42, -1.73, None),
    ("bilbao", "Bilbao and Portugalete", 43.20, -3.08, 43.37, -2.82, None),
    ("monaco", "Monaco", 43.68, 7.35, 43.79, 7.50, None),
    ("porto", "Porto", 41.09, -8.68, 41.20, -8.55, None),
    ("mecca", "Mecca", 21.37, 39.76, 21.48, 39.89, None),
    ("xiamen", "Xiamen", 24.39, 118.05, 24.50, 118.17, None),
    ("chongqing", "Chongqing", 29.49, 106.45, 29.63, 106.64, None),
    ("medellin", "Medellín", 6.19, -75.68, 6.31, -75.52, None),
    ("nagasaki", "Nagasaki", 32.68, 129.80, 32.79, 129.94, None),
    # The flat bed of the old lake that Xochimilco's canals run through, under the Ajusco's foot.
    ("xochimilco", "Xochimilco", 19.18, -99.18, 19.36, -98.98, None),
    # The gorge of the Gokase at Takachiho, in the edge of Aso's lava.
    ("takachiho", "Takachiho Gorge", 32.64, 131.23, 32.77, 131.37, None),
    ("santander", "Santander", 43.40, -3.90, 43.53, -3.72, None),
    ("eibar", "Eibar, Ermua and Elgoibar", 43.13, -2.56, 43.27, -2.34, None),
    # The country round the great waterfalls, whose own cliffs are in falls.bin (tools/bakers/falls).
    # The Niagara Escarpment and the gorge from the falls to Lake Ontario.
    ("niagara", "Niagara Gorge", 43.00, -79.26, 43.29, -78.95, None),
    # The Batoka Gorge from Victoria Falls down.
    ("batoka", "Batoka Gorge", -18.10, 25.72, -17.82, 26.32, None),
    # The lower Iguazu from its falls to the Paraná.
    ("iguazu", "Lower Iguazu", -25.78, -54.64, -25.53, -54.34, None),
    # Auyán-tepui, a table mountain a kilometre high that Angel Falls comes off.
    ("auyan-tepui", "Auyán-tepui", 5.70, -62.76, 6.10, -62.28, None),
    # The Potaro's gorge below Kaieteur Falls.
    ("kaieteur", "Kaieteur Gorge", 5.08, -59.62, 5.42, -59.28, None),
    # Yosemite Valley from the Merced's gorge at El Portal to Half Dome and Little Yosemite.
    ("yosemite", "Yosemite Valley", 37.60, -119.82, 37.90, -119.40, None),
    # The canyon of the Hvítá below Gullfoss.
    ("hvita", "Hvítárgljúfur", 64.24, -20.32, 64.39, -19.96, None),
    # The mountains behind Nachi Falls, a landmark with its own cliff.
    ("nachi", "Nachi Falls", 33.58, 135.77, 33.78, 136.01, None),
    # Edmonton: the valley of the North Saskatchewan, 50 m deep and a kilometre wide through the city,
    # with the ravines of Whitemud and Mill Creeks.
    ("edmonton", "Edmonton", 53.38, -113.76, 53.70, -113.26, None),
    # The Churchill from Jacopie Lake over Churchill Falls and down its canyon in Labrador.
    ("churchill-falls", "Churchill Falls and Bowdoin Canyon", 53.36, -64.50, 53.70, -63.60,
     _lane(4000, 7000, [(53.650, -64.372), (53.594, -64.308), (53.550, -64.281), (53.523, -64.172),
                        (53.507, -63.940), (53.478, -63.760), (53.406, -63.601)])),
    # Two falls of listed.json 8 km apart in each: boxes that overlap would show a step where one ends.
    ("missouri-falls", "Great Falls of the Missouri and Rainbow Falls", 47.43, -111.35, 47.67, -110.97, None),
    ("dynkur", "Dynkur and Gljúfurleitarfoss", 64.22, -19.50, 64.44, -18.96, None),
    # Major hilly cities whose hills and basins the 60-arcsec terrain smooths away.
    ("rio-de-janeiro", "Rio de Janeiro", -23.06, -43.44, -22.84, -43.12, None),
    ("istanbul", "Istanbul", 40.96, 28.86, 41.22, 29.18, None),
    ("lisbon", "Lisbon", 38.64, -9.28, 38.80, -9.06, None),
    ("rome", "Rome", 41.82, 12.38, 41.98, 12.58, None),
    ("athens", "Athens", 37.90, 23.62, 38.06, 23.86, None),
    ("seoul", "Seoul", 37.44, 126.82, 37.68, 127.16, None),
    ("cape-town", "Cape Town", -34.08, 18.32, -33.86, 18.56, None),
    ("bogota", "Bogotá", 4.52, -74.22, 4.78, -73.98, None),
    # Lake Texcoco and central Mexico City, meeting Xochimilco's north edge at 19.36.
    ("lake-texcoco", "Lake Texcoco", 19.36, -99.22, 19.64, -98.86, None),
]


def _falls_boxes():
    """The country round each falls of the falls baker's tables, about 11 km each way."""
    here = Path(__file__).resolve()
    rows = json.loads((here.parent / "falls" / "falls.json").read_text(encoding="utf-8"))
    listed = here.parents[2] / "data" / "terrain" / "listed_falls.json"
    rows += json.loads(listed.read_text(encoding="utf-8"))
    brinks = []
    for row in rows:
        if "around_m" in row:
            brink = max(row["leaps"], key=lambda leap: leap["drop_m"])["at"]
        else:
            leap = max(row["leaps"], key=lambda leap: leap["drop"])
            brink = leap["lat"], leap["lon"]
        shared = any(s + 0.06 < brink[0] < n - 0.06 and w + 0.06 < brink[1] < e - 0.06
                     for _, _, s, w, n, e, _ in BOXES)
        if any(math.dist(brink, b) < 0.06 for b in brinks) or shared:
            continue  # another's box holds it, or one of its own above
        brinks.append(brink)
        lat, lon = round(brink[0], 2), round(brink[1], 2)
        wide = round(0.1 / math.cos(math.radians(lat)), 2)
        edges = lat - 0.1, lon - wide, lat + 0.1, lon + wide
        yield (row["id"], row["name"], *(round(e, 2) for e in edges), None)


BOXES += _falls_boxes()


@traced
def tile_name(a: int, o: int) -> str:
    ns = f"N{a:02d}" if a >= 0 else f"S{-a:02d}"
    ew = f"E{o:03d}" if o >= 0 else f"W{-o:03d}"
    return f"Copernicus_DSM_COG_10_{ns}_00_{ew}_00_DEM"


class Glo:
    def __init__(self, cache: str):
        self.cache, self.tiles, self.used = cache, {}, []

    @staticmethod
    def fetch(url: str, name: str, path: str):
        if not os.path.exists(path):
            urllib.request.urlretrieve(url.format(n=name), path + ".part")
            os.replace(path + ".part", path)

    @staticmethod
    def coarse_only(name: str) -> bool:
        return name.split("COG_10_")[1] in {
            f"N{a}_00_E0{o}_00_DEM" for a in range(38, 42) for o in range(43, 51)
        } - {f"N{a}_00_E043_00_DEM" for a in range(38, 42)}

    def tile(self, a: int, o: int):
        if (a, o) not in self.tiles:
            name = tile_name(a, o)
            path = os.path.join(self.cache, name + ".tif")
            if self.coarse_only(name):
                name = name.replace("COG_10", "COG_30")
                path = os.path.join(self.cache, name + ".tif")
                self.fetch(GLO90_URL, name, path)
                self.tiles[(a, o)] = thrice(tifffile.imread(path).astype(np.float64))
            else:
                self.fetch(GLO_URL, name, path)
                self.tiles[(a, o)] = every_second(tifffile.imread(path).astype(np.float64))
            self.used.append(name)
        return self.tiles[(a, o)]

    def pixels(self, lat_as: np.ndarray, lon_as: np.ndarray) -> np.ndarray:
        """GLO-30 at whole arc-second points (rows `lat_as`, columns `lon_as`)."""
        out = np.empty((lat_as.size, lon_as.size))
        # A tile's rows run from its north edge (row 0) down to one arc-second over its south
        # edge, which is the row 0 of the tile below.
        for a in range(math.floor((lat_as.min() - 1) / 3600), math.floor((lat_as.max() - 1) / 3600) + 1):
            for o in range(math.floor(lon_as.min() / 3600), math.floor(lon_as.max() / 3600) + 1):
                mi = (lat_as > a * 3600) & (lat_as <= (a + 1) * 3600)
                mj = (lon_as >= o * 3600) & (lon_as < (o + 1) * 3600)
                if not (mi.any() and mj.any()):
                    continue
                t = self.tile(a, o)
                if t.shape != (3600, 3600):
                    raise SystemExit(f"{tile_name(a, o)}: {t.shape} is not 3600 x 3600")
                r = (a + 1) * 3600 - lat_as[mi]
                c = lon_as[mj] - o * 3600
                out[np.ix_(mi, mj)] = t[np.ix_(r, c)]
        return out


@traced
def every_second(t: np.ndarray) -> np.ndarray:
    """A tile whose columns lie farther apart than an arc-second (from 50 degrees of latitude on),
    read linearly at every one."""
    if t.shape[1] == 3600:
        return t
    at = np.arange(3600) * t.shape[1] / 3600
    j = np.minimum(at.astype(int), t.shape[1] - 2)
    f = np.minimum(at - j, 1.0)
    return t[:, j] * (1 - f) + t[:, j + 1] * f


@traced
def thrice(t: np.ndarray) -> np.ndarray:
    """A 90 m tile (pixel centres on whole 3 arc-seconds) read bilinearly at every arc-second."""
    at = np.arange(3 * t.shape[0]) / 3.0
    i = np.minimum(at.astype(int), t.shape[0] - 2)
    f = np.minimum(at - i, 1.0)
    rows = t[i] * (1 - f)[:, None] + t[i + 1] * f[:, None]
    return rows[:, i] * (1 - f) + rows[:, i + 1] * f


@traced
def survey(glo: Glo, lat_as: np.ndarray, lon_as: np.ndarray) -> np.ndarray:
    """The mean of GLO-30 over each STEP_AS cell centred on the points."""
    h = STEP_AS // 2
    lat_px = np.arange(lat_as.min() - h, lat_as.max() + h + 1)
    lon_px = np.arange(lon_as.min() - h, lon_as.max() + h + 1)
    px = glo.pixels(lat_px, lon_px)
    if (px < -1000).any():
        raise SystemExit("GLO-30 has no-data pixels in the box")
    k = np.ones(STEP_AS + 1)
    k[0] = k[-1] = 0.5
    k /= k.sum()
    rows = np.apply_along_axis(lambda v: np.convolve(v, k, mode="valid"), 0, px)
    both = np.apply_along_axis(lambda v: np.convolve(v, k, mode="valid"), 1, rows)
    return both[:: STEP_AS, :: STEP_AS]


@traced
def etopo_cells(i0: int, i1: int, j0: int, j1: int, cache: str, nc: str | None) -> np.ndarray:
    """ETOPO 60″ cells [i0, i1) x [j0, j1) (cell i centred at -90 + (i + 0.5)/60)."""
    if nc and nc.lower().endswith((".tif", ".tiff")):
        with tifffile.TiffFile(nc) as tf:
            arr = tf.pages[0].asarray()
        # GeoTIFF row 0 is at +90° (north); flip to match NetCDF south-to-north indexing.
        rows = arr.shape[0]
        return np.asarray(arr[rows - i1 : rows - i0, j0:j1][::-1], dtype=np.float64)
    if nc:
        import netCDF4

        with netCDF4.Dataset(nc) as ds:
            return np.asarray(ds["z"][i0:i1, j0:j1], dtype=np.float64)
    path = os.path.join(cache, f"etopo_{i0}_{i1}_{j0}_{j1}.txt")
    if not os.path.exists(path):
        url = f"{ETOPO_URL}.ascii?z%5B{i0}:1:{i1 - 1}%5D%5B{j0}:1:{j1 - 1}%5D"
        with urllib.request.urlopen(url, timeout=300) as r, open(path + ".part", "w") as f:
            f.write(r.read().decode())
        os.replace(path + ".part", path)
    rows = []
    for line in open(path):
        m = re.match(r"^\[(\d+)\], (.*)", line)
        if m:
            rows.append([float(x) for x in m.group(2).split(",")])
    return np.array(rows, np.float64)


@traced
def coarse(lat_as, lon_as, cache, nc):
    """The game's coarse ground at the points: ETOPO node means, bilinear."""
    i0 = (int(lat_as.min()) + 90 * 3600) // 60 - 2
    i1 = (int(lat_as.max()) + 90 * 3600) // 60 + 3
    j0 = (int(lon_as.min()) + 180 * 3600) // 60 - 2
    j1 = (int(lon_as.max()) + 180 * 3600) // 60 + 3
    z = etopo_cells(i0, i1, j0, j1, cache, nc)
    nodes = (z[:-1, :-1] + z[1:, :-1] + z[:-1, 1:] + z[1:, 1:]) / 4
    # node (0, 0) sits between cells i0 and i0 + 1: at -90 + (i0 + 1)/60
    u = (lat_as[:, None] / 60.0 + 90 * 60) - (i0 + 1)
    v = (lon_as[None, :] / 60.0 + 180 * 60) - (j0 + 1)
    i, j = np.floor(u).astype(int), np.floor(v).astype(int)
    fu, fv = u - i, v - j
    a = nodes[i, j] * (1 - fv) + nodes[i, j + 1] * fv
    b = nodes[i + 1, j] * (1 - fv) + nodes[i + 1, j + 1] * fv
    return a * (1 - fu) + b * fu


def _cell(lat_as, lon_as, lat, lon):
    return (int(round((lat * 3600 - lat_as[0]) / STEP_AS)), int(round((lon * 3600 - lon_as[0]) / STEP_AS)))


@traced
def corridor_weight(bid, ground, lat_as, lon_as, lane):
    """1 within the lane's full width of its paths, fading to 0 over its fade (smoothstep)."""
    from scipy.ndimage import distance_transform_edt, minimum_filter
    from scipy.sparse import coo_matrix
    from scipy.sparse.csgraph import dijkstra

    rows, cols = ground.shape
    dy = STEP_AS / 3600 * EARTH_M_PER_DEG
    dx = dy * math.cos(math.radians(lat_as.mean() / 3600))
    # Each step costs its length times a steep penalty on height over the lowest ground within
    # LOW_WINDOW_M round it, so the cheapest way between two points of a river is down its
    # valley however far round the valley bends (the Yarlung Tsangpo's 250 km round Namcha
    # Barwa, against 45 km over the massif).
    low = minimum_filter(ground, size=2 * int(LOW_WINDOW_M / dy) + 1)
    cost = np.exp(np.minimum((ground - low) / 40.0, 40.0))
    idx = np.arange(rows * cols).reshape(rows, cols)
    src, dst, wt = [], [], []
    for di, dj in ((0, 1), (1, 0), (1, 1), (1, -1)):
        a = idx[0 : rows - di, max(0, -dj) : cols - max(0, dj)]
        b = idx[di:rows, max(0, dj) : cols - max(0, -dj)]
        length = math.hypot(di * dy, dj * dx)
        ca = cost.ravel()[a.ravel()]
        cb = cost.ravel()[b.ravel()]
        src.append(a.ravel())
        dst.append(b.ravel())
        wt.append(0.5 * (ca + cb) * length)
    src, dst, wt = np.concatenate(src), np.concatenate(dst), np.concatenate(wt)
    graph = coo_matrix(
        (np.concatenate([wt, wt]), (np.concatenate([src, dst]), np.concatenate([dst, src]))),
        shape=(rows * cols, rows * cols),
    ).tocsr()
    on = np.zeros((rows, cols), bool)
    snap = int(round(SNAP_M / dy))
    for path in lane["paths"]:
        cells = []
        for lat, lon in path:
            i, j = _cell(lat_as, lon_as, lat, lon)
            if not (0 <= i < rows and 0 <= j < cols):
                raise SystemExit(f"{bid}: waypoint {lat}, {lon} lies outside the box")
            i0, i1, j0, j1 = max(0, i - snap), min(rows, i + snap + 1), max(0, j - snap), min(cols, j + snap + 1)
            k = np.argmin(ground[i0:i1, j0:j1])
            cells.append((i0 + k // (j1 - j0), j0 + k % (j1 - j0)))
        for (i, j), (k, l) in zip(cells, cells[1:]):
            _, pred = dijkstra(graph, indices=idx[i, j], return_predecessors=True)
            v, top, steps = idx[k, l], ground[k, l], 0
            while v != idx[i, j]:
                if v < 0:
                    raise SystemExit(f"{bid}: no path between waypoints")
                on.flat[v] = True
                top = max(top, ground.flat[v])
                v, steps = pred[v], steps + 1
            on[i, j] = True
            print(
                f"{bid}: path {ground[i, j]:.0f} m to {ground[k, l]:.0f} m, {steps} cells, "
                f"highest {top:.0f} m"
            )
    dist = distance_transform_edt(~on, sampling=(dy, dx))
    t = np.clip((lane["full_m"] + lane["fade_m"] - dist) / lane["fade_m"], 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


@traced
def bake_box(box, glo, cache, nc):
    bid, name, s, w, n, e, lane = box
    s_as, w_as, n_as, e_as = (round(x * 3600) for x in (s, w, n, e))
    for x in (s_as, w_as, n_as, e_as):
        if x % STEP_AS:
            raise SystemExit(f"{bid}: edge {x}″ is not on the {STEP_AS}″ lattice")
    lat_as = np.arange(s_as, n_as + 1, STEP_AS)
    lon_as = np.arange(w_as, e_as + 1, STEP_AS)
    ground = survey(glo, lat_as, lon_as)
    resid = ground - coarse(lat_as, lon_as, cache, nc)
    if lane:
        resid *= corridor_weight(bid, ground, lat_as, lon_as, lane)
    q = np.round(resid).astype("<i2")
    frame = zstandard.ZstdCompressor(level=19).compress(q.tobytes())
    print(
        f"{bid}: {q.shape[0]} x {q.shape[1]} at {STEP_AS}″, residual {q.min()}..{q.max()} m, "
        f"coarse RMS error {math.sqrt(float((resid**2).mean())):.0f} m, "
        f"{len(frame) / 1e6:.2f} MB"
    )
    ident = bid.encode()
    head = struct.pack("<B", len(ident)) + ident
    head += struct.pack("<iiHHHfI", s_as, w_as, STEP_AS, q.shape[0], q.shape[1], FEATHER_M, len(frame))
    return head + frame


@traced
def read_existing_boxes(path: str) -> dict[str, bytes]:
    """Read raw TFRELIEF v1 box records from an existing fine_relief.bin by box id."""
    data = Path(path).read_bytes()
    if data[:8] != b"TFRELIEF":
        raise SystemExit(f"{path}: bad magic {data[:8]!r}")
    version, count = struct.unpack_from("<II", data, 8)
    if version != 1:
        raise SystemExit(f"{path}: unsupported version {version}")
    pos = 16
    out = {}
    for _ in range(count):
        start = pos
        (id_len,) = struct.unpack_from("<B", data, pos)
        pos += 1
        ident = data[pos : pos + id_len].decode("utf-8")
        pos += id_len
        _, _, _, _, _, _, size = struct.unpack_from("<iiHHHfI", data, pos)
        pos += 22 + size
        out[ident] = data[start:pos]
    if pos != len(data):
        raise SystemExit(f"{path}: trailing bytes ({pos} != {len(data)})")
    return out


@traced
def main():
    import argparse

    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--patch-from", default=None, help="Copy unchanged boxes verbatim from this file")
    ap.add_argument("out")
    ap.add_argument("cache", nargs="?", default=None)
    ap.add_argument("nc", nargs="?", default=None)
    args = ap.parse_args()
    out = args.out
    cache = args.cache if args.cache is not None else tempfile.mkdtemp()
    nc = args.nc
    existing = read_existing_boxes(args.patch_from) if args.patch_from else {}
    configure(None)
    glo = Glo(cache)
    body = b"".join(
        existing[b[0]] if b[0] in existing else bake_box(b, glo, cache, nc) for b in BOXES
    )
    with open(out, "wb") as f:
        f.write(b"TFRELIEF" + struct.pack("<II", 1, len(BOXES)) + body)
    print("GLO-30 tiles:", ", ".join(sorted(glo.used)))


if __name__ == "__main__":
    main()
