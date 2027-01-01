"""Building heights from France's IGN BD TOPO v3.4 (Etalab Licence Ouverte 2.0).

Maps each window bbox to intersecting French departments using `departements.geojson`,
downloads the department `.7z` GeoPackage archive once, extracts ONLY the `batiment`
layer (`hauteur > 0`) into a compact spatially-indexed slim GeoPackage in EPSG:2154,
and immediately deletes the `.7z` and full multi-theme archive. Falls back to IGN WFS
if a department archive is unavailable.
"""

from pathlib import Path
import subprocess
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

SOURCE = "ign_bdtopo"
ATTRIBUTION = "IGN BD TOPO v3.4, 2025-03-15 (Etalab Licence Ouverte 2.0)"
DEPTS_URL = "https://raw.githubusercontent.com/gregoiredavid/france-geojson/master/departements.geojson"
ARCHIVE_URL = (
    "https://data.geopf.fr/telechargement/download/BDTOPO/"
    "BDTOPO_3-4_TOUSTHEMES_GPKG_LAMB93_D{dept}_2025-03-15/"
    "BDTOPO_3-4_TOUSTHEMES_GPKG_LAMB93_D{dept}_2025-03-15.7z"
)
WFS_URL = "https://data.geopf.fr/wfs/ows"
HEADERS = {"User-Agent": "time-fly-bakers/1.0"}
MIN_OVERLAP = 0.35

_LOCK = threading.Lock()
_DEPT_LOCKS: dict[str, threading.Lock] = {}
_DEPTS_MEMO = {}


@traced
def covers(bbox):
    w, s, e, n = bbox
    return w < 9.6 and e > -5.2 and s < 51.2 and n > 41.3


def _dept_lock(padded: str) -> threading.Lock:
    with _LOCK:
        return _DEPT_LOCKS.setdefault(padded, threading.Lock())


def _pad_dept(code: str) -> str:
    code = str(code).upper().strip()
    if code.isdigit():
        return code.zfill(3)
    return code


def _depts(cache: Path):
    import pyogrio

    key = str(cache)
    with _LOCK:
        if key in _DEPTS_MEMO:
            return _DEPTS_MEMO[key]
    path = cache / "france-departements.geojson"
    if not path.exists():
        path.parent.mkdir(parents=True, exist_ok=True)
        r = requests.get(DEPTS_URL, headers=HEADERS, timeout=60)
        r.raise_for_status()
        tmp = path.with_suffix(".tmp")
        tmp.write_bytes(r.content)
        tmp.replace(path)
    meta, _, geoms, attrs = pyogrio.raw.read(str(path), columns=["code"])
    cols = dict(zip(meta["fields"], attrs))
    codes = [_pad_dept(c) for c in cols["code"].tolist()]
    shapes = shapely.from_wkb(geoms)
    shapely.prepare(shapes)
    tree = shapely.STRtree(shapes)
    entry = (codes, tree)
    with _LOCK:
        _DEPTS_MEMO[key] = entry
    return entry


@traced
def departments_for(cache: Path, bbox) -> list[str]:
    if not covers(bbox):
        return []
    codes, tree = _depts(cache)
    hits = tree.query(shapely.box(*bbox), predicate="intersects")
    return sorted({codes[i] for i in hits.tolist()})


@traced
def has_coverage(cache: Path, bbox) -> bool:
    return covers(bbox) and bool(departments_for(cache, bbox))


def _slim_path(cache: Path, padded: str) -> Path:
    return cache / "ign-batiment" / f"D{padded}.gpkg"


def _download_file(url: str, dest: Path, timeout=180):
    for attempt in range(4):
        try:
            with requests.get(url, headers=HEADERS, stream=True, timeout=timeout) as r:
                if r.status_code in (400, 404):
                    return False
                if r.status_code == 429 or r.status_code >= 500:
                    raise requests.HTTPError(f"HTTP {r.status_code}", response=r)
                r.raise_for_status()
                with dest.open("wb") as fp:
                    for chunk in r.iter_content(1 << 20):
                        if chunk:
                            fp.write(chunk)
            return True
        except Exception:
            if attempt == 3:
                raise
            time.sleep(2**attempt)
    return False


def _ensure_department(cache: Path, padded: str) -> Path | None:
    import pyogrio

    out_path = _slim_path(cache, padded)
    if out_path.exists():
        return out_path
    with _dept_lock(padded):
        if out_path.exists():
            return out_path
        out_path.parent.mkdir(parents=True, exist_ok=True)
        url = ARCHIVE_URL.format(dept=padded)
        with tempfile.TemporaryDirectory(dir=cache) as tmpdir:
            tmp = Path(tmpdir)
            archive = tmp / f"D{padded}.7z"
            if not _download_file(url, archive):
                return None
            extracted_dir = tmp / "ext"
            extracted_dir.mkdir()
            # Extract only the GeoPackage file(s) from the 7z archive.
            subprocess.run(
                ["7z", "e", "-y", f"-o{extracted_dir}", str(archive), "*.gpkg"],
                check=True,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.PIPE,
            )
            archive.unlink(missing_ok=True)
            gpkgs = list(extracted_dir.glob("*.gpkg"))
            if not gpkgs:
                return None
            src_gpkg = gpkgs[0]
            meta, _, geoms, attrs = pyogrio.raw.read(
                str(src_gpkg), layer="batiment", columns=["hauteur"]
            )
            src_gpkg.unlink(missing_ok=True)
            cols = dict(zip(meta["fields"], attrs))
            h = np.array(
                [float(v) if v is not None else np.nan for v in cols["hauteur"]],
                dtype=np.float64,
            )
            ok = np.isfinite(h) & (h > 0.5) & (h <= 900.0)
            # Some batiment geometries are Polygon Z or MultiPolygon Z; strip Z to 2D.
            valid_geoms = shapely.force_2d(shapely.from_wkb(geoms[ok]))
            valid_wkb = shapely.to_wkb(valid_geoms)
            tmp_out = out_path.with_suffix(f".{threading.get_ident()}.tmp.gpkg")
            pyogrio.raw.write(
                str(tmp_out),
                valid_wkb,
                field_data=[h[ok].astype(np.float32)],
                fields=["hauteur"],
                layer="batiment",
                driver="GPKG",
                crs=meta["crs"] or "EPSG:2154",
                geometry_type="Unknown",
                layer_options={"SPATIAL_INDEX": "YES"},
            )
            tmp_out.replace(out_path)
    return out_path


@traced
def evict_department(cache: Path, padded: str):
    _slim_path(cache, padded).unlink(missing_ok=True)


def _wfs_fallback(bbox, tf):
    w, s, e, n = bbox
    polys, hs = [], []
    start = 0
    step = 5000
    while start < 100_000:
        params = dict(
            service="WFS",
            version="2.0.0",
            request="GetFeature",
            typeNames="BDTOPO_V3:batiment",
            propertyName="geometrie,hauteur",
            bbox=f"{w},{s},{e},{n},CRS:84",
            outputFormat="application/json",
            count=step,
            startIndex=start,
        )
        r = requests.get(WFS_URL, params=params, headers=HEADERS, timeout=60)
        r.raise_for_status()
        feats = r.json().get("features", [])
        for f in feats:
            h = (f.get("properties") or {}).get("hauteur")
            geom = f.get("geometry")
            if h is None or geom is None:
                continue
            fh = float(h)
            if 0.5 < fh <= 900.0:
                g = shapely.force_2d(shapely.geometry.shape(geom))
                polys.append(g)
                hs.append(fh)
        if len(feats) < step:
            break
        start += step
    if not polys:
        return np.empty(0, dtype=object), np.empty(0, dtype=np.float32)
    arr = shapely.transform(
        np.array(polys, dtype=object),
        lambda xy: np.column_stack(tf.transform(xy[:, 0], xy[:, 1])),
    )
    return arr, np.array(hs, dtype=np.float32)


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
def survey(cache: Path, bbox, shapes: np.ndarray) -> np.ndarray:
    """Return IGN BD TOPO heights (m) for WGS84 polygons, NaN where unmatched."""
    import pyogrio
    from pyproj import Transformer

    out = np.full(len(shapes), np.nan, dtype=np.float64)
    if len(shapes) == 0:
        return out
    depts = departments_for(cache, bbox)
    if not depts:
        return out

    tf = Transformer.from_crs("EPSG:4326", "EPSG:2154", always_xy=True)
    w, s, e, n = bbox
    xs, ys = tf.transform([w, e, w, e], [s, s, n, n])
    bbox_l93 = (min(xs), min(ys), max(xs), max(ys))

    all_g, all_h = [], []
    missing_archive = False
    for padded in depts:
        slim = _ensure_department(cache, padded)
        if slim is None:
            missing_archive = True
            continue
        meta, _, geoms, attrs = pyogrio.raw.read(
            str(slim), layer="batiment", bbox=bbox_l93, columns=["hauteur"]
        )
        if len(geoms) == 0:
            continue
        cols = dict(zip(meta["fields"], attrs))
        all_g.append(shapely.from_wkb(geoms))
        all_h.append(cols["hauteur"].astype(np.float32))

    if missing_archive and not all_g:
        fg, fh = _wfs_fallback(bbox, tf)
        if len(fh):
            all_g.append(fg)
            all_h.append(fh)

    if not all_g:
        return out

    polys = np.concatenate(all_g)
    p_heights = np.concatenate(all_h)
    shapes_l93 = shapely.transform(shapes, lambda xy: np.column_stack(tf.transform(xy[:, 0], xy[:, 1])))
    return _match_polygons(shapes_l93, polys, p_heights)
