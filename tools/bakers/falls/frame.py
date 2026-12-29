"""Shared: each site's patch frame, the DEM and the OSM features on it."""

import json, math, os, sys
from pathlib import Path

import numpy as np, rasterio
from pyproj import Transformer, CRS
from scipy.ndimage import map_coordinates
import shapely, shapely.geometry as sg
from rasterio import features as rf
from affine import Affine

_BAKE = str(Path(__file__).resolve().parents[2] / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import traced

# The working folder: dem/, tiles/ and osm/ from download.py, work/ and png/ from the rest.
D = os.environ.get("FALLS_WORK", "falls_work").rstrip("/") + "/"
# id: centre lat, lon, bearing-ish yaw (deg, u axis from +x east toward +z south), half u, half v (m), step
SITES = {
    "niagara": (43.0760, -79.0540, 0, 2900, 1900, 10),
    "niagara-gorge": (43.1100, -79.0640, -90, 2300, 900, 12),
    "niagara-lower": (43.1450, -79.0500, -68, 3500, 900, 14),
    "victoria": (-17.9290, 25.8560, 0, 1500, 1700, 10),
    "iguazu": (-25.6880, -54.4425, 0, 1700, 1700, 10),
    "angel": (5.9690, -62.5330, 0, 1500, 1500, 12),
    "kaieteur": (5.1800, -59.4800, 0, 1500, 1700, 10),
    "yosemite": (37.7520, -119.5960, 0, 1100, 1400, 8),
    "gullfoss": (64.3270, -20.1230, 0, 900, 1400, 5),
}


class Patch:
    def __init__(s, k, over=None):
        s.k = k
        s.cliff = 15.0  # a step (m) in the river that is a brink
        la, lo, yaw, hu, hv, st = over or SITES[k]
        s.lat, s.lon, s.yaw, s.hu, s.hv, s.st = la, lo, math.radians(yaw), hu, hv, st
        s.crs = CRS.from_proj4(f"+proj=tmerc +lat_0={la} +lon_0={lo} +k=1 +ellps=WGS84 +units=m")
        s.fwd = Transformer.from_crs(4326, s.crs, always_xy=True)
        s.inv = Transformer.from_crs(s.crs, 4326, always_xy=True)
        s.nu = int(2 * hu / st) + 1
        s.nv = int(2 * hv / st) + 1
        u = (np.arange(s.nu) - (s.nu - 1) / 2) * st
        v = (np.arange(s.nv) - (s.nv - 1) / 2) * st
        s.u, s.v = u, v
        U, V = np.meshgrid(u, v)
        s.U, s.V = U, V
        c, n = math.cos(s.yaw), math.sin(s.yaw)
        s.X = U * c - V * n
        s.Z = U * n + V * c  # x east, z south
        s.LON, s.LAT = s.inv.transform(s.X, -s.Z)

    def uv(s, lon, lat):
        x, y = s.fwd.transform(np.asarray(lon, float), np.asarray(lat, float))
        z = -y
        c, n = math.cos(s.yaw), math.sin(s.yaw)
        return x * c + z * n, -x * n + z * c

    def dem(s, name=None, order=1):
        n = name or s.k.split("-")[0]
        with rasterio.open(D + f"dem/{n}.tif") as d:
            t = Transformer.from_crs(4326, d.crs, always_xy=True)
            X, Y = t.transform(s.LON, s.LAT)
            c, r = (~d.transform) * (X, Y)
            r0, r1 = int(max(r.min() - 4, 0)), int(min(r.max() + 5, d.height))
            c0, c1 = int(max(c.min() - 4, 0)), int(min(c.max() + 5, d.width))
            a = d.read(1, window=((r0, r1), (c0, c1))).astype(float)
            a[a < -1000] = np.nan
            return map_coordinates(a, [r - 0.5 - r0, c - 0.5 - c0], order=order, mode="nearest")

    def feats(s, t="water"):
        fs = json.load(open(D + f"osm/ov_{s.k.split('-')[0]}_{t}.json"))["features"]
        out = []
        for f in fs:
            g = sg.shape(f["geometry"])
            g = shapely.transform(g, lambda p: np.column_stack(s.uv(p[:, 0], p[:, 1])))
            out.append((g, f["properties"]))
        return out

    def mask(s, geoms):
        geoms = [g for g in geoms if not g.is_empty]
        if not geoms:
            return np.zeros((s.nv, s.nu), bool)
        T = Affine(s.st, 0, s.u[0] - s.st / 2, 0, s.st, s.v[0] - s.st / 2)
        return rf.rasterize([(g, 1) for g in geoms], out_shape=(s.nv, s.nu), transform=T).astype(
            bool
        )
