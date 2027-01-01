"""Building heights from Netherlands 3DBAG v20250903 (AHN LiDAR + BAG, CC BY 4.0).

Downloads `tile_index.fgb` once, fetches intersecting `.gpkg.gz` tiles in parallel,
joins `lod12_2d.b3_h_70p` against `pand.b3_h_maaiveld` via `identificatie`, and
caches compact per-tile `(WKB, height)` archives in RD New (EPSG:28992).
"""

from concurrent.futures import ThreadPoolExecutor
import gzip
from pathlib import Path
import sys
import tempfile
import threading
import time

import numpy as np
import requests
import shapely

_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402

SOURCE = "bag3d_2025"
ATTRIBUTION = "3DBAG v20250903 by 3D Geoinformation group (TU Delft) and 3DGI (CC BY 4.0)"
TILE_INDEX_URL = "https://data.3dbag.nl/v20250903/tile_index.fgb"
HEADERS = {"User-Agent": "time-fly-bakers/1.0"}
MIN_OVERLAP = 0.35

_LOCK = threading.Lock()
_INDEX_MEMO = {}


@traced
def covers(bbox):
    w, s, e, n = bbox
    return w < 7.3 and e > 3.3 and s < 53.6 and n > 50.7


def _get(url, *, timeout=60):
    for attempt in range(4):
        try:
            r = requests.get(url, headers=HEADERS, timeout=timeout)
            if r.status_code == 429 or r.status_code >= 500:
                raise requests.HTTPError(f"HTTP {r.status_code}", response=r)
            r.raise_for_status()
            return r.content
        except Exception:
            if attempt == 3:
                raise
            time.sleep(1.5 * (2**attempt))


def _tile_index(cache: Path):
    import pyogrio

    key = str(cache)
    with _LOCK:
        if key in _INDEX_MEMO:
            return _INDEX_MEMO[key]
    path = cache / "3dbag-v20250903-tile_index.fgb"
    if not path.exists():
        path.parent.mkdir(parents=True, exist_ok=True)
        tmp = path.with_suffix(".tmp")
        tmp.write_bytes(_get(TILE_INDEX_URL, timeout=90))
        tmp.replace(path)
    meta, _, geoms, attrs = pyogrio.raw.read(str(path), columns=["tile_id", "gpkg_download"])
    cols = dict(zip(meta["fields"], attrs))
    shapes = shapely.from_wkb(geoms)
    shapely.prepare(shapes)
    tree = shapely.STRtree(shapes)
    entry = (cols["tile_id"].tolist(), cols["gpkg_download"].tolist(), tree)
    with _LOCK:
        _INDEX_MEMO[key] = entry
    return entry


def _load_tile_cached(cache: Path, tile_id: str, url: str):
    import pyogrio

    safe = str(tile_id).replace("/", "-")
    cpath = cache / "3dbag-tiles" / f"{safe}.npz"
    if cpath.exists():
        with np.load(cpath, allow_pickle=False) as z:
            buf = z["wkb"].tobytes()
            offs = z["offs"]
            hs = z["heights"]
        if len(hs) == 0:
            return np.empty(0, dtype=object), np.empty(0, dtype=np.float32)
        wkbs = [buf[offs[i] : offs[i + 1]] for i in range(len(hs))]
        return shapely.from_wkb(wkbs), hs

    raw_gz = _get(url, timeout=60)
    raw = gzip.decompress(raw_gz)
    with tempfile.NamedTemporaryFile(suffix=".gpkg", delete=True) as tmp:
        tmp.write(raw)
        tmp.flush()
        meta_p, _, _, attrs_p = pyogrio.raw.read(
            tmp.name, layer="pand", columns=["identificatie", "b3_h_maaiveld"]
        )
        fp = dict(zip(meta_p["fields"], attrs_p))
        meta_l, _, geom_l, attrs_l = pyogrio.raw.read(
            tmp.name, layer="lod12_2d", columns=["identificatie", "b3_h_70p"]
        )
        fl = dict(zip(meta_l["fields"], attrs_l))

    ground = {}
    for k, v in zip(fp["identificatie"], fp["b3_h_maaiveld"]):
        if v is None:
            continue
        fv = float(v)
        if np.isfinite(fv):
            ground[str(k)] = fv

    h70 = np.array(
        [float(v) if v is not None else np.nan for v in fl["b3_h_70p"]], dtype=np.float64
    )
    hg = np.array([ground.get(str(k), np.nan) for k in fl["identificatie"]], dtype=np.float64)
    bh = h70 - hg
    ok = np.isfinite(bh) & (bh > 0.5) & (bh <= 900.0)
    if ok.any():
        geoms = shapely.from_wkb(geom_l[ok])
        hs = bh[ok].astype(np.float32)
        wkbs = shapely.to_wkb(geoms)
        lens = np.fromiter((len(w) for w in wkbs), dtype=np.int64, count=len(wkbs))
        offs = np.concatenate([[0], np.cumsum(lens)])
        buf = b"".join(wkbs)
    else:
        geoms = np.empty(0, dtype=object)
        hs = np.empty(0, dtype=np.float32)
        offs = np.zeros(1, dtype=np.int64)
        buf = b""

    cpath.parent.mkdir(parents=True, exist_ok=True)
    tmp_out = cpath.with_suffix(f".{threading.get_ident()}.tmp.npz")
    np.savez_compressed(tmp_out, wkb=np.frombuffer(buf, dtype=np.uint8), offs=offs, heights=hs)
    tmp_out.replace(cpath)
    return geoms, hs


def _safe_inter_area(a: np.ndarray, b: np.ndarray) -> np.ndarray:
    try:
        return shapely.area(shapely.intersection(a, b))
    except shapely.errors.GEOSException:
        try:
            return shapely.area(
                shapely.intersection(shapely.make_valid(a), shapely.make_valid(b), grid_size=0.01)
            )
        except shapely.errors.GEOSException:
            areas = np.zeros(len(a), dtype=np.float64)
            for i in range(len(a)):
                try:
                    areas[i] = shapely.area(shapely.intersection(a[i], b[i]))
                except shapely.errors.GEOSException:
                    try:
                        areas[i] = shapely.area(
                            shapely.intersection(
                                shapely.make_valid(a[i]), shapely.make_valid(b[i]), grid_size=0.01
                            )
                        )
                    except shapely.errors.GEOSException:
                        areas[i] = 0.0
            return areas


def _match_polygons(shapes: np.ndarray, polys: np.ndarray, p_heights: np.ndarray) -> np.ndarray:
    out = np.full(len(shapes), np.nan, dtype=np.float64)
    if len(shapes) == 0 or len(polys) == 0:
        return out
    bad_p = ~shapely.is_valid(polys)
    if bad_p.any():
        polys = polys.copy()
        polys[bad_p] = shapely.make_valid(polys[bad_p])
    bad_s = ~shapely.is_valid(shapes)
    if bad_s.any():
        shapes = shapes.copy()
        shapes[bad_s] = shapely.make_valid(shapes[bad_s])
    shapely.prepare(polys)
    tree = shapely.STRtree(polys)
    cents = shapely.centroid(shapes)
    outside = ~shapely.covers(shapes, cents)
    if outside.any():
        cents[outside] = shapely.point_on_surface(shapes[outside])
    gi, pi = tree.query(cents, predicate="within")
    if len(gi):
        inter = _safe_inter_area(shapes[gi], polys[pi])
        p_cents = shapely.centroid(polys[pi])
        dist = shapely.distance(cents[gi], p_cents)
        best = {}
        for g_idx, p_idx, area, d in zip(gi.tolist(), pi.tolist(), inter.tolist(), dist.tolist()):
            score = (area, -d)
            if g_idx not in best or score > best[g_idx][0]:
                best[g_idx] = (score, float(p_heights[p_idx]))
        for g_idx, (_, h) in best.items():
            out[g_idx] = h

    unm = np.flatnonzero(np.isnan(out))
    if len(unm):
        u_shapes = shapes[unm]
        ug, up = tree.query(u_shapes, predicate="intersects")
        if len(ug):
            inter = _safe_inter_area(u_shapes[ug], polys[up])
            min_area = np.minimum(shapely.area(u_shapes[ug]), shapely.area(polys[up]))
            ok = (min_area > 0) & (inter / min_area >= MIN_OVERLAP)
            best = {}
            for g_local, p_idx, area in zip(ug[ok].tolist(), up[ok].tolist(), inter[ok].tolist()):
                if g_local not in best or area > best[g_local][0]:
                    best[g_local] = (area, float(p_heights[p_idx]))
            for g_local, (_, h) in best.items():
                out[unm[g_local]] = h
    return out


@traced
def has_coverage(cache: Path, bbox) -> bool:
    if not covers(bbox):
        return False
    from pyproj import Transformer

    tf = Transformer.from_crs("EPSG:4326", "EPSG:28992", always_xy=True)
    w, s, e, n = bbox
    xs, ys = tf.transform([w, e, w, e], [s, s, n, n])
    query_box = shapely.box(min(xs), min(ys), max(xs), max(ys))
    _, _, tree = _tile_index(cache)
    return len(tree.query(query_box, predicate="intersects")) > 0


@traced
def survey(cache: Path, bbox, shapes: np.ndarray) -> np.ndarray:
    """Return 3DBAG heights (m) for WGS84 polygons, NaN where unmatched."""
    out = np.full(len(shapes), np.nan, dtype=np.float64)
    if len(shapes) == 0 or not covers(bbox):
        return out
    from pyproj import Transformer

    tf = Transformer.from_crs("EPSG:4326", "EPSG:28992", always_xy=True)
    w, s, e, n = bbox
    xs, ys = tf.transform([w, e, w, e], [s, s, n, n])
    query_box = shapely.box(min(xs), min(ys), max(xs), max(ys))
    tile_ids, urls, tree = _tile_index(cache)
    hits = tree.query(query_box, predicate="intersects")
    if len(hits) == 0:
        return out

    todo = [(tile_ids[i], urls[i]) for i in hits.tolist()]
    all_g, all_h = [], []
    with ThreadPoolExecutor(8) as pool:
        for geoms, hs in pool.map(lambda pair: _load_tile_cached(cache, pair[0], pair[1]), todo):
            if len(hs):
                all_g.append(geoms)
                all_h.append(hs)
    if not all_g:
        return out

    polys = np.concatenate(all_g)
    p_heights = np.concatenate(all_h)
    shapes_rd = shapely.transform(shapes, lambda xy: np.column_stack(tf.transform(xy[:, 0], xy[:, 1])))
    return _match_polygons(shapes_rd, polys, p_heights)
