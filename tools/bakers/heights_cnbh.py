"""Building heights from China's CNBH-10m v1 raster (Wu et al. 2023, ESSD, CC BY 4.0).

Tiles are hosted on Zenodo record `7923866` as 2° × 2° UTM GeoTIFFs at 10 m resolution
named `CNBH10m_X{lon}Y{lat}.tif`, centred on odd integers `(X, Y)`. Only valid finite
heights in `(0, 900]` m are sampled via pixel-in-polygon mean (with `point_on_surface`
fallback for footprints smaller than a 10 m pixel).
"""

import json
from pathlib import Path
import re
import sys
import threading
import time

import numpy as np
import rasterio
from rasterio.warp import transform
from rasterio.windows import Window
import requests
import shapely

_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402

SOURCE = "cnbh_10m"
ATTRIBUTION = "CNBH-10m v1, Wu et al. 2023, ESSD (Zenodo 7923866, CC BY 4.0)"
ZENODO_API = "https://zenodo.org/api/records/7923866"
HEADERS = {"User-Agent": "time-fly-bakers/1.0"}
ROWS = 1024

_LOCK = threading.Lock()
_TILE_LOCKS: dict[str, threading.Lock] = {}
_FILES_MEMO: dict[str, dict[str, dict]] = {}
_TILE_RE = re.compile(r"CNBH10m_X(\d+)Y(\d+)\.tif$")


@traced
def covers(bbox):
    w, s, e, n = bbox
    if not (w < 136.0 and e > 73.0 and s < 54.0 and n > 17.0):
        return False
    cx, cy = (w + e) / 2, (s + n) / 2
    # Skip Korean peninsula and Japan.
    if 124.0 <= cx <= 131.0 and 33.0 <= cy <= 43.0:
        return False
    if cx >= 129.0 and cy <= 46.0:
        return False
    # Skip Taiwan (CNBH-10m covers mainland China only).
    if 119.3 <= cx <= 122.2 and 21.8 <= cy <= 25.4:
        return False
    return True


def _tile_lock(key: str) -> threading.Lock:
    with _LOCK:
        return _TILE_LOCKS.setdefault(key, threading.Lock())


def _files(cache: Path) -> dict[str, dict]:
    memo_key = str(cache)
    with _LOCK:
        if memo_key in _FILES_MEMO:
            return _FILES_MEMO[memo_key]
    path = cache / "cnbh-10m-files.json"
    if path.exists():
        mapping = json.loads(path.read_bytes())
    else:
        r = requests.get(ZENODO_API, headers=HEADERS, timeout=60)
        r.raise_for_status()
        mapping = {}
        for f in r.json().get("files", []):
            key = f["key"]
            m = _TILE_RE.search(key)
            if not m:
                continue
            x, y = int(m.group(1)), int(m.group(2))
            mapping[key] = dict(
                url=f["links"]["self"],
                size=f["size"],
                bounds=[x - 1.0, y - 1.0, x + 1.0, y + 1.0],
            )
        path.parent.mkdir(parents=True, exist_ok=True)
        tmp = path.with_suffix(".tmp")
        tmp.write_text(json.dumps(mapping))
        tmp.replace(path)
    with _LOCK:
        _FILES_MEMO[memo_key] = mapping
    return mapping


@traced
def tiles_for(cache: Path, bbox) -> list[str]:
    if not covers(bbox):
        return []
    w, s, e, n = bbox
    out = []
    for key, info in _files(cache).items():
        a, b, c, d = info["bounds"]
        if a < e and c > w and b < n and d > s:
            out.append(key)
    return sorted(out)


@traced
def has_coverage(cache: Path, bbox) -> bool:
    return covers(bbox) and bool(tiles_for(cache, bbox))


def _tile_path(cache: Path, key: str) -> Path:
    return cache / "cnbh-tiles" / key


def _ensure_tile(cache: Path, key: str) -> Path:
    path = _tile_path(cache, key)
    if path.exists():
        return path
    with _tile_lock(key):
        if path.exists():
            return path
        info = _files(cache)[key]
        path.parent.mkdir(parents=True, exist_ok=True)
        tmp = path.with_suffix(f".{threading.get_ident()}.tmp")
        for attempt in range(4):
            try:
                with requests.get(info["url"], headers=HEADERS, stream=True, timeout=180) as r:
                    if r.status_code == 429 or r.status_code >= 500:
                        raise requests.HTTPError(f"HTTP {r.status_code}", response=r)
                    r.raise_for_status()
                    with tmp.open("wb") as fp:
                        for chunk in r.iter_content(1 << 20):
                            if chunk:
                                fp.write(chunk)
                tmp.replace(path)
                break
            except Exception:
                tmp.unlink(missing_ok=True)
                if attempt == 3:
                    raise
                time.sleep(2**attempt)
    return path


@traced
def evict_tiles(cache: Path, keep=()):
    keep_set = set(keep)
    folder = cache / "cnbh-tiles"
    if not folder.exists():
        return
    for p in folder.glob("*.tif"):
        if p.name not in keep_set:
            p.unlink(missing_ok=True)


def _pixels(shapes, grid):
    a, e, c, f = grid.a, grid.e, grid.c, grid.f
    w, s, x, n = shapely.bounds(shapes).T
    col0, row0 = np.floor((w - c) / a).astype(int), np.floor((n - f) / e).astype(int)
    cols = np.maximum(1, np.floor((x - c) / a).astype(int) - col0 + 1)
    rows = np.maximum(1, np.floor((s - f) / e).astype(int) - row0 + 1)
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
    i, row, col = _pixels(shapes, ds.transform)
    keep = (row >= 0) & (row < ds.height) & (col >= 0) & (col < ds.width)
    i, row, col = i[keep], row[keep], col[keep]
    counts = np.zeros(len(shapes), dtype=np.float64)
    totals = np.zeros(len(shapes), dtype=np.float64)
    if len(i) == 0:
        return counts, totals
    for top in range(int(row.min()) // ROWS * ROWS, int(row.max()) + 1, ROWS):
        strip = (row >= top) & (row < top + ROWS)
        if not strip.any():
            continue
        left, right = int(col[strip].min()), int(col[strip].max()) + 1
        win = Window(left, top, right - left, min(ROWS, ds.height - top))
        vals = ds.read(1, window=win)[row[strip] - top, col[strip] - left].astype(np.float64)
        valid = np.isfinite(vals) & (vals > 0.0) & (vals <= 900.0)
        if valid.any():
            idx = i[strip][valid]
            counts += np.bincount(idx, minlength=len(shapes))
            totals += np.bincount(idx, weights=vals[valid], minlength=len(shapes))
    return counts, totals


@traced
def survey(cache: Path, bbox, shapes: np.ndarray) -> np.ndarray:
    """Return CNBH-10m mean building heights (m) for WGS84 polygons, NaN where unmapped."""
    out = np.full(len(shapes), np.nan, dtype=np.float64)
    if len(shapes) == 0 or not covers(bbox):
        return out
    keys = tiles_for(cache, bbox)
    if not keys:
        return out
    centre = shapely.centroid(shapes)
    lon, lat = shapely.get_x(centre), shapely.get_y(centre)
    counts = np.zeros(len(shapes), dtype=np.float64)
    totals = np.zeros(len(shapes), dtype=np.float64)
    for key in keys:
        tpath = _ensure_tile(cache, key)
        with rasterio.open(tpath) as ds:
            x, y = map(np.asarray, transform("EPSG:4326", ds.crs, lon, lat))
            left, bottom, right, top = ds.bounds
            mine = np.flatnonzero((x >= left) & (x < right) & (y > bottom) & (y <= top) & (counts == 0))
            if not len(mine):
                continue
            metres = shapely.transform(
                shapes[mine],
                lambda xy: np.column_stack(transform("EPSG:4326", ds.crs, xy[:, 0], xy[:, 1])),
            )
            c, t = _sums(ds, metres)
            counts[mine] = c
            totals[mine] = t
    ok = counts > 0
    out[ok] = totals[ok] / counts[ok]
    return out
