#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "tifffile", "imagecodecs", "h5py", "netCDF4", "zstandard", "shapely>=2"]
# ///
"""Bake the small GLO-30 and ESA WorldCover valley surveys around landmark dams.

Run with `uv run tools/bakers/bake_dam_valleys.py`. Only TIFF blocks containing the samples are
fetched. Each square grid is row-major from the southwest, east/north tangent metres
about the landmark anchor, int16 metres above sea level, complemented on permanent water.
Neuschwanstein retains its finer Bavarian DGM1 elevations and receives the same water mask.
"""
import json
import math
import sys
import urllib.request
from functools import lru_cache
from pathlib import Path

import numpy as np
import tifffile

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "tools" / "bake"))
from timefly_bake.log import configure, traced

SITES = {
    "tarbela": 110,
    "coulee": 90,
    "kariba": 80,
    "renaissance-dam": 105,
    "neuschwanstein": 50,
}

# A long oblique bridge can span several WorldCover TIFF blocks.
FETCH_LIMIT = 24 * 1024 * 1024


@lru_cache(maxsize=12)
def _source(url):
    from timefly_bake.beyer import RangeFile

    request = urllib.request.Request(url, method="HEAD")
    with urllib.request.urlopen(request, timeout=20) as response:
        size = int(response.headers["Content-Length"])
    reader = RangeFile(url, size, block=32768, cap_bytes=FETCH_LIMIT)
    return tifffile.TiffFile(reader), reader


@lru_cache(maxsize=32)
def _tile(url, index):
    tif, reader = _source(url)
    page = tif.pages[0]
    reader.seek(page.dataoffsets[index])
    block, _, _ = page.decode(reader.read(page.databytecounts[index]), index)
    return block[0, :, :, 0]


def _sample(url, lat_fraction, lon_fraction, is_point):
    page = _source(url)[0].pages[0]
    rows, cols = page.shape
    grid_index = round if is_point else math.floor
    row = min(rows - 1, grid_index(lat_fraction * rows))
    col = min(cols - 1, grid_index(lon_fraction * cols))
    index = (row // page.tilelength) * math.ceil(cols / page.tilewidth) + col // page.tilewidth
    return _tile(url, index)[row % page.tilelength, col % page.tilewidth]


def _height(lat, lon):
    from timefly_bake.reservoirshores import tile_name

    south, west = math.floor(lat), math.floor(lon)
    name = tile_name(south, west)
    url = f"https://copernicus-dem-30m.s3.amazonaws.com/{name[:-4]}/{name}"
    return round(float(_sample(url, south + 1 - lat, lon - west, True)))


def _cover(lat, lon):
    south, west = 3 * math.floor(lat / 3), 3 * math.floor(lon / 3)
    name = f"{'N' if south >= 0 else 'S'}{abs(south):02d}{'E' if west >= 0 else 'W'}{abs(west):03d}"
    url = f"https://esa-worldcover.s3.eu-central-1.amazonaws.com/v200/2021/map/ESA_WorldCover_10m_2021_v200_{name}_Map.tif"
    return _sample(url, (south + 3 - lat) / 3, (lon - west) / 3, False)


def _is_water(lat, lon):
    return _cover(lat, lon) == 80


def _shore_bands(site, shore, grid, step, reservoir, level):
    """Water-only contours on both sides of the surveyed shore near a wall."""
    from shapely.geometry import LineString, Point, Polygon
    from shapely import make_valid

    lat, lon = site["anchor"]
    lon_m = 111_195 * math.cos(math.radians(lat))
    yaw = math.radians(site["yaw_deg"])
    crest = LineString([
        (x * math.sin(yaw) + z * math.cos(yaw), x * math.cos(yaw) - z * math.sin(yaw))
        for x, z in site["stages"][-1]["params"]["crest_m"]
    ])
    water = Polygon()
    for ring in shore["rings"]:
        polygon = Polygon([((x - lon) * lon_m, (y - lat) * 111_195) for x, y in ring])
        water = water.symmetric_difference(make_valid(polygon))
    # A tenth percentile of the lower river's water elevations, as in the dam gorge survey.
    origin = grid.shape[0] // 2
    lower = []
    for row, col in zip(*np.where(grid < 0)):
        sample = Point((col - origin) * step, (row - origin) * step)
        elevation = ~grid[row, col]
        if crest.distance(sample) < 1100 and not water.contains(sample) and elevation < level - 15:
            lower.append(elevation)
    bands = []
    near_wall = crest.buffer(1100)
    # Positive offsets extend away from the lake. The two outer bands cover 470 m (a region
    # cell's diagonal); the inner band preserves the fixed upper surface up to the shore.
    for offset, width in [(95, 95), (330, 140), (-95, 95)]:
        edge = water.buffer(offset, quad_segs=4).boundary.intersection(near_wall).simplify(7)
        for line in getattr(edge, "geoms", [edge]):
            if line.geom_type == "LineString" and line.length >= 12:
                bands.append({
                    "upper": offset < 0,
                    "half_width_m": width + 1.0,
                    "line": [[round(x, 1), round(y, 1)] for x, y in line.coords],
                })
    return {"gdw_id": reservoir, "tailwater_m": round(float(np.quantile(lower, 0.1)), 1), "bands": bands}


@traced
def main():
    catalogue = REPO / "data" / "landmarks"
    sites = {e["id"]: e for e in json.loads((catalogue / "landmarks.json").read_text())["entries"]}
    hydro = REPO / "data" / "hydrology"
    outlines = json.loads((hydro / "landmark-reservoir-shores.json").read_text())
    lakes = json.loads((hydro / "reservoir_lakes.json").read_text())["reservoirs"]
    bands = []
    for name, step in SITES.items():
        lat, lon = sites[name]["anchor"]
        castle = name == "neuschwanstein"
        path = catalogue / "sites" / ("jugend-heights.bin" if castle else f"{name}-valley.bin")
        side = 145 if name == "tarbela" else 73
        origin = side // 2
        heights = np.fromfile(path, dtype="<i2").reshape(side, side) if castle else np.empty((side, side), dtype="<i2")
        metres_lon = 111_195 * math.cos(math.radians(lat))
        for row in range(side):
            a = lat + (row - origin) * step / 111_195
            for col in range(side):
                b = lon + (col - origin) * step / metres_lon
                h = int(heights[row, col]) if castle else _height(a, b)
                if h < 0:
                    h = ~h
                heights[row, col] = ~h if _is_water(a, b) else h
        heights.tofile(path)
        if not castle:
            shore_id = "gerd" if name == "renaissance-dam" else name
            reservoir = next(r for r in lakes if any(s["id"] == shore_id for s in r.get("shores", [])))
            bands.append(_shore_bands(sites[name], outlines[shore_id], heights, step, reservoir["gdw_id"], reservoir["level_m"]))
    (hydro / "dam-shore-bands.json").write_text(json.dumps(bands, separators=(",", ":")) + "\n")


if __name__ == "__main__":
    configure(None, "INFO")
    main()
