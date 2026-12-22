"""Building heights from Google's Open Buildings 2.5D Temporal map, for footprints with none recorded.

The map (Sirko et al. 2023, https://arxiv.org/abs/2310.11622; CC BY 4.0 or ODbL 1.0) gives a height
and a building presence each year from 2016 to 2023, over Africa, South and South-East Asia, Latin
America and the Caribbean. Its GeoTIFFs are public. A tile covers 12.5 km, and its folder is the
level 7 S2 cell its centre falls in.
"""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402

from concurrent.futures import ThreadPoolExecutor
import json

import numpy as np
import rasterio
import requests
import s2sphere
import shapely
from rasterio.warp import transform, transform_bounds
from rasterio.windows import Window

YEAR = 2023
BUCKET = "open-buildings-temporal-data"
FILES = f"https://storage.googleapis.com/{BUCKET}/"
OBJECTS = f"https://storage.googleapis.com/storage/v1/b/{BUCKET}/o"
S2_LEVEL = 7
HEIGHT, PRESENCE = 2, 3
# The pixels are 0.5 m, but the map resolves about 4 m. Its 2 m overview gives the same means to
# within half a metre and is a sixteenth of the reading.
PIXEL_M = 2.0
ROWS = 1024
GDAL = dict(
    GDAL_DISABLE_READDIR_ON_OPEN="EMPTY_DIR",
    GDAL_HTTP_MAX_RETRY=6,
    GDAL_HTTP_RETRY_DELAY=1,
)


def _cells(bbox):
    w, s, e, n = bbox
    cover = s2sphere.RegionCoverer()
    cover.min_level = cover.max_level = S2_LEVEL
    cover.max_cells = 64
    corners = [s2sphere.LatLng.from_degrees(*p) for p in ((s, w), (n, e))]
    return sorted(c.to_token() for c in cover.get_covering(s2sphere.LatLngRect.from_point_pair(*corners)))


def _cell_tiles(cache, token):
    """The names and lon/lat bounds of one S2 cell's tiles: none outside the map."""
    path = cache / f"open-buildings-{YEAR}-{token}.json"
    if path.exists():
        return json.loads(path.read_bytes())
    prefix = f"v1/geotiffs/{token}_{YEAR}_06_30/"
    response = requests.get(OBJECTS, params=dict(prefix=prefix, maxResults=1000), timeout=90)
    response.raise_for_status()
    listing = response.json()
    if "nextPageToken" in listing:
        raise ValueError(f"unfinished listing of {prefix}")
    names = [i["name"] for i in listing.get("items", []) if i["name"].endswith(".tif")]

    def bounds(name):
        with rasterio.Env(**GDAL), rasterio.open(FILES + name) as ds:
            return [name, transform_bounds(ds.crs, "EPSG:4326", *ds.bounds)]

    with ThreadPoolExecutor(16) as pool:
        tiles = list(pool.map(bounds, names))
    tmp = path.with_suffix(f".{id(tiles)}.tmp")
    tmp.write_text(json.dumps(tiles))
    tmp.replace(path)
    return tiles


@traced
def tiles(cache, bbox):
    w, s, e, n = bbox
    return [
        name
        for token in _cells(bbox)
        for name, (a, b, c, d) in _cell_tiles(cache, token)
        if a < e and c > w and b < n and d > s
    ]


def _overview(name):
    with rasterio.open(FILES + name) as ds:
        # The listing runs from the coarsest overview to the finest.
        level = ds.overviews(HEIGHT).index(round(PIXEL_M / ds.res[0]))
    return rasterio.open(FILES + name, overview_level=level)


def _pixels(shapes, grid):
    """Every (shape, row, column) whose pixel centre lies in the shape, or its nearest pixel if none."""
    a, e, c, f = grid.a, grid.e, grid.c, grid.f
    w, s, x, n = shapely.bounds(shapes).T
    col0, row0 = np.floor((w - c) / a).astype(int), np.floor((n - f) / e).astype(int)
    cols = np.floor((x - c) / a).astype(int) - col0 + 1
    rows = np.floor((s - f) / e).astype(int) - row0 + 1
    size = cols * rows
    i = np.repeat(np.arange(len(shapes)), size)
    k = np.arange(size.sum()) - np.repeat(np.cumsum(size) - size, size)
    row, col = row0[i] + k // cols[i], col0[i] + k % cols[i]
    shapely.prepare(shapes)
    inside = shapely.contains_xy(shapes[i], c + a * (col + 0.5), f + e * (row + 0.5))
    centre = shapely.point_on_surface(shapes)
    lone = np.flatnonzero(np.bincount(i[inside], minlength=len(shapes)) == 0)
    at = (
        np.floor((shapely.get_y(centre[lone]) - f) / e).astype(int),
        np.floor((shapely.get_x(centre[lone]) - c) / a).astype(int),
    )
    return tuple(np.concatenate(p) for p in ((i[inside], lone), (row[inside], at[0]), (col[inside], at[1])))


def _sums(ds, shapes):
    """Pixel count, height, presence and presence times height summed over each shape."""
    i, row, col = _pixels(shapes, ds.transform)
    keep = (row >= 0) & (row < ds.height) & (col >= 0) & (col < ds.width)
    i, row, col = i[keep], row[keep], col[keep]
    out = np.zeros((4, len(shapes)))
    for top in range(row.min(initial=ds.height) // ROWS * ROWS, row.max(initial=-1) + 1, ROWS):
        strip = (row >= top) & (row < top + ROWS)
        if not strip.any():
            continue
        left, right = col[strip].min(), col[strip].max() + 1
        window = Window(left, top, right - left, min(ROWS, ds.height - top))
        height, presence = ds.read([HEIGHT, PRESENCE], window=window)[
            :, row[strip] - top, col[strip] - left
        ].astype(float)
        seen = height >= 0  # nodata is -99
        for total, value in zip(out, (np.ones_like(height), height, presence, presence * height)):
            total += np.bincount(i[strip][seen], value[seen], len(shapes))
    return out


@traced
def survey(cache, bbox, shapes):
    """Mean height, presence-weighted height and mean presence over each lon/lat polygon (NaN: unmapped)."""
    centre = shapely.centroid(shapes)
    lon, lat = shapely.get_x(centre), shapely.get_y(centre)
    total = np.zeros((4, len(shapes)))
    for name in tiles(cache, bbox):
        with rasterio.Env(**GDAL), _overview(name) as ds:
            x, y = map(np.array, transform("EPSG:4326", ds.crs, lon, lat))
            left, bottom, right, top = ds.bounds
            # Adjoining tiles share an edge, so the first one holding a centre owns it.
            mine = np.flatnonzero(
                (x >= left) & (x < right) & (y > bottom) & (y <= top) & (total[0] == 0)
            )
            if not len(mine):
                continue
            metres = shapely.transform(
                shapes[mine],
                lambda xy: np.array(transform("EPSG:4326", ds.crs, xy[:, 0], xy[:, 1])).T,
            )
            total[:, mine] = _sums(ds, metres)
    with np.errstate(invalid="ignore", divide="ignore"):
        count, height, presence, weighted = total
        return height / count, weighted / presence, presence / count
