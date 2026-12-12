#!/usr/bin/env python3
"""Bake the small GLO-30 and ESA WorldCover valley surveys around landmark dams.

Run in the tools/bake Python environment. Only TIFF blocks containing the samples are
fetched. Each 73-square grid is row-major from the southwest, east/north tangent metres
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

REPO = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPO / "tools" / "bake"))
from timefly_bake.beyer import RangeFile
from timefly_bake.log import configure, traced
from timefly_bake.reservoirshores import tile_name

SITES = {
    "tarbela": 110,
    "coulee": 90,
    "kariba": 80,
    "renaissance-dam": 105,
    "neuschwanstein": 50,
}


@lru_cache(maxsize=12)
def _source(url):
    request = urllib.request.Request(url, method="HEAD")
    with urllib.request.urlopen(request, timeout=20) as response:
        size = int(response.headers["Content-Length"])
    reader = RangeFile(url, size, block=32768, cap_bytes=4 * 1024 * 1024)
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
    south, west = math.floor(lat), math.floor(lon)
    name = tile_name(south, west)
    url = f"https://copernicus-dem-30m.s3.amazonaws.com/{name[:-4]}/{name}"
    return round(float(_sample(url, south + 1 - lat, lon - west, True)))


def _is_water(lat, lon):
    south, west = 3 * math.floor(lat / 3), 3 * math.floor(lon / 3)
    name = f"{'N' if south >= 0 else 'S'}{abs(south):02d}{'E' if west >= 0 else 'W'}{abs(west):03d}"
    url = f"https://esa-worldcover.s3.eu-central-1.amazonaws.com/v200/2021/map/ESA_WorldCover_10m_2021_v200_{name}_Map.tif"
    return _sample(url, (south + 3 - lat) / 3, (lon - west) / 3, False) == 80


@traced
def main():
    catalogue = REPO / "data" / "landmarks"
    sites = {e["id"]: e["anchor"] for e in json.loads((catalogue / "landmarks.json").read_text())["entries"]}
    for name, step in SITES.items():
        lat, lon = sites[name]
        castle = name == "neuschwanstein"
        path = catalogue / "sites" / ("jugend-heights.bin" if castle else f"{name}-valley.bin")
        heights = np.fromfile(path, dtype="<i2").reshape(73, 73) if castle else np.empty((73, 73), dtype="<i2")
        metres_lon = 111_195 * math.cos(math.radians(lat))
        for row in range(73):
            a = lat + (row - 36) * step / 111_195
            for col in range(73):
                b = lon + (col - 36) * step / metres_lon
                h = int(heights[row, col]) if castle else _height(a, b)
                if h < 0:
                    h = ~h
                heights[row, col] = ~h if _is_water(a, b) else h
        heights.tofile(path)


if __name__ == "__main__":
    configure(None, "INFO")
    main()
