"""Building heights from Japan's MLIT Project PLATEAU LOD1 3D Tiles (CC BY 4.0).

Project PLATEAU provides airborne-LiDAR-measured `bldg:measuredHeight` values across
450+ municipalities in Japan via `api.plateauview.mlit.go.jp` and Re:Earth's CDN.
Each `.b3dm` tile is Draco-compressed glTF with ECEF coordinates relative to an RTC
origin. Footprints are reconstructed as 2D convex hulls per `_BATCHID` and matched
by containment or substantial overlap to avoid bleeding tower heights onto annexes.
"""

from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
from pathlib import Path
import struct
import sys
import threading
import time

import numpy as np
import requests
import shapely

_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402

SOURCE = "plateau_lod1"
ATTRIBUTION = "MLIT Project PLATEAU (LOD1 building heights, CC BY 4.0)"
CATALOG_URL = "https://api.plateauview.mlit.go.jp/datacatalog/plateau-datasets"
HEADERS = {"User-Agent": "time-fly-bakers/1.0"}
MIN_OVERLAP = 0.35

_LOCK = threading.Lock()
_CATALOG_MEMO: dict[str, list[dict]] = {}
_REGIONS_MEMO: dict[str, list[tuple[str, list[float]]]] = {}

_BT_DTYPES = {
    "BYTE": "<i1",
    "UNSIGNED_BYTE": "<u1",
    "SHORT": "<i2",
    "UNSIGNED_SHORT": "<u2",
    "INT": "<i4",
    "UNSIGNED_INT": "<u4",
    "FLOAT": "<f4",
    "DOUBLE": "<f8",
}
_GLTF_DTYPES = {
    5120: np.int8,
    5121: np.uint8,
    5122: np.int16,
    5123: np.uint16,
    5125: np.uint32,
    5126: np.float32,
}
_GLTF_COMPS = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}


@traced
def covers(bbox):
    w, s, e, n = bbox
    if not (w < 146.0 and e > 122.9 and s < 45.6 and n > 24.0):
        return False
    cx, cy = (w + e) / 2, (s + n) / 2
    # Skip Korean peninsula / Jeju and northeast China outside Okinawa/Tsushima.
    if cx < 129.6 and cy > 33.0 and not (129.0 <= cx and cy < 34.8):
        return False
    if cx < 124.5 and cy > 27.5:
        return False
    return True


@traced
def has_coverage(_cache: Path, bbox) -> bool:
    return covers(bbox)


def _get(url, *, timeout=45):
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


def _atomic_write(path: Path, data: bytes):
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_suffix(f".{threading.get_ident()}.tmp")
    tmp.write_bytes(data)
    tmp.replace(path)


def _catalog(cache: Path) -> list[dict]:
    key = str(cache)
    with _LOCK:
        if key in _CATALOG_MEMO:
            return _CATALOG_MEMO[key]
    path = cache / "plateau-catalog.json"
    if path.exists():
        datasets = json.loads(path.read_bytes())
    else:
        raw = json.loads(_get(CATALOG_URL, timeout=60))
        by_code = {}
        for d in raw.get("datasets", []):
            if d.get("type_en") != "bldg" or str(d.get("lod")) != "1":
                continue
            url = d.get("url")
            if not url or not url.endswith("tileset.json"):
                continue
            cid = (str(d.get("city_code") or ""), str(d.get("ward_code") or ""))
            rank = (int(d.get("year") or 0), int(d.get("registration_year") or 0))
            if cid not in by_code or rank > by_code[cid][0]:
                by_code[cid] = (rank, dict(id=d.get("id"), city_code=cid[0], ward_code=cid[1], url=url))
        datasets = [v[1] for v in by_code.values()]
        _atomic_write(path, json.dumps(datasets).encode())
    with _LOCK:
        _CATALOG_MEMO[key] = datasets
    return datasets


def _tileset_path(cache: Path, url: str) -> Path:
    digest = hashlib.sha256(url.encode()).hexdigest()[:16]
    return cache / "plateau-tilesets" / f"{digest}.json"


def _root_region_deg(node: dict):
    reg = node.get("boundingVolume", {}).get("region")
    if reg and len(reg) >= 4:
        return [float(np.degrees(v)) for v in reg[:4]]
    boxes = []
    for ch in node.get("children", []):
        r = _root_region_deg(ch)
        if r is not None:
            boxes.append(r)
    if not boxes:
        return None
    return [
        min(b[0] for b in boxes),
        min(b[1] for b in boxes),
        max(b[2] for b in boxes),
        max(b[3] for b in boxes),
    ]


def _load_tileset(cache: Path, url: str) -> dict:
    path = _tileset_path(cache, url)
    if path.exists():
        return json.loads(path.read_bytes())
    data = _get(url, timeout=45)
    _atomic_write(path, data)
    return json.loads(data)


def _regions(cache: Path) -> list[tuple[str, list[float]]]:
    key = str(cache)
    with _LOCK:
        if key in _REGIONS_MEMO:
            return _REGIONS_MEMO[key]
    path = cache / "plateau-regions.json"
    if path.exists():
        rows = json.loads(path.read_bytes())
    else:
        datasets = _catalog(cache)

        def fetch_one(ds):
            url = ds["url"]
            try:
                ts = _load_tileset(cache, url)
                reg = _root_region_deg(ts["root"])
                return [url, reg] if reg is not None else None
            except Exception:
                return None

        with ThreadPoolExecutor(16) as pool:
            rows = [r for r in pool.map(fetch_one, datasets) if r is not None]
        _atomic_write(path, json.dumps(rows).encode())
    out = [(u, r) for u, r in rows]
    with _LOCK:
        _REGIONS_MEMO[key] = out
    return out


def _collect_uris(node: dict, bbox_rad, out: list[str], refine: str = "REPLACE"):
    w, s, e, n = bbox_rad
    reg = node.get("boundingVolume", {}).get("region")
    if reg and len(reg) >= 4:
        if reg[2] < w or reg[0] > e or reg[3] < s or reg[1] > n:
            return
    node_refine = node.get("refine", refine)
    children = node.get("children") or []
    content = node.get("content") or {}
    uri = content.get("uri") or content.get("url")
    if uri and uri.endswith(".b3dm"):
        if node_refine == "ADD" or not children:
            out.append(uri)
    elif uri and uri.endswith(".json"):
        # Nested external tileset reference is rare in PLATEAU LOD1; handled by caller if needed.
        pass
    for ch in children:
        _collect_uris(ch, bbox_rad, out, node_refine)


def _read_accessor(gltf: dict, gbin: bytes, idx: int) -> np.ndarray:
    acc = gltf["accessors"][idx]
    bv = gltf["bufferViews"][acc["bufferView"]]
    start = bv.get("byteOffset", 0) + acc.get("byteOffset", 0)
    dt = _GLTF_DTYPES[acc["componentType"]]
    nc = _GLTF_COMPS[acc["type"]]
    count = acc["count"]
    stride = bv.get("byteStride")
    if not stride or stride == np.dtype(dt).itemsize * nc:
        arr = np.frombuffer(gbin, dtype=dt, count=count * nc, offset=start)
        return arr.reshape(count, nc) if nc > 1 else arr
    step = np.dtype(dt).itemsize * nc
    out = np.empty((count, nc), dtype=dt)
    for i in range(count):
        p = start + i * stride
        out[i] = np.frombuffer(gbin, dtype=dt, count=nc, offset=p)
    return out if nc > 1 else out[:, 0]


def _decode_b3dm(raw: bytes, tf_ecef):
    import DracoPy

    if len(raw) < 28 or raw[:4] != b"b3dm":
        return np.empty(0, dtype=object), np.empty(0, dtype=np.float32)
    _, _, _, ft_json_len, ft_bin_len, bt_json_len, bt_bin_len = struct.unpack("<4s6I", raw[:28])
    o = 28
    ft_json = json.loads(raw[o : o + ft_json_len]) if ft_json_len else {}
    o += ft_json_len + ft_bin_len
    bt_json = json.loads(raw[o : o + bt_json_len]) if bt_json_len else {}
    bt_bin = raw[o + bt_json_len : o + bt_json_len + bt_bin_len]
    glb = raw[o + bt_json_len + bt_bin_len :]
    n_feat = int(ft_json.get("BATCH_LENGTH") or 0)
    if n_feat == 0 or len(glb) < 20:
        return np.empty(0, dtype=object), np.empty(0, dtype=np.float32)

    mh = bt_json.get("bldg:measuredHeight")
    if isinstance(mh, list):
        heights = np.array(
            [float(v) if v is not None and v != "" else np.nan for v in mh[:n_feat]],
            dtype=np.float64,
        )
    elif isinstance(mh, dict) and mh.get("componentType") in _BT_DTYPES:
        dt = _BT_DTYPES[mh["componentType"]]
        heights = np.frombuffer(bt_bin, dtype=dt, count=n_feat, offset=mh["byteOffset"]).astype(np.float64)
    else:
        return np.empty(0, dtype=object), np.empty(0, dtype=np.float32)

    c0_len, _ = struct.unpack("<2I", glb[12:20])
    gltf = json.loads(glb[20 : 20 + c0_len])
    c1_off = 20 + c0_len
    if c1_off + 8 > len(glb):
        return np.empty(0, dtype=object), np.empty(0, dtype=np.float32)
    c1_len, _ = struct.unpack("<2I", glb[c1_off : c1_off + 8])
    gbin = glb[c1_off + 8 : c1_off + 8 + c1_len]

    rtc = np.array(ft_json.get("RTC_CENTER", [0.0, 0.0, 0.0]), dtype=np.float64)
    cesium_rtc = gltf.get("extensions", {}).get("CESIUM_RTC")
    if cesium_rtc and "center" in cesium_rtc:
        rtc = np.array(cesium_rtc["center"], dtype=np.float64)

    all_xy = []
    all_bid = []
    for mesh in gltf.get("meshes", []):
        for prim in mesh.get("primitives", []):
            draco_ext = prim.get("extensions", {}).get("KHR_draco_mesh_compression")
            if draco_ext:
                bv = gltf["bufferViews"][draco_ext["bufferView"]]
                off = bv.get("byteOffset", 0)
                buf = gbin[off : off + bv["byteLength"]]
                dm = DracoPy.decode(buf)
                pos = np.asarray(dm.points, dtype=np.float64)
                bid_uid = draco_ext.get("attributes", {}).get("_BATCHID")
                bid = None
                if bid_uid is not None:
                    for attr in dm.attributes:
                        if attr.get("unique_id") == bid_uid:
                            bid = np.asarray(attr["data"], dtype=np.int64).ravel()
                            break
                if bid is None or len(bid) != len(pos):
                    continue
            else:
                attrs = prim.get("attributes", {})
                if "POSITION" not in attrs or "_BATCHID" not in attrs:
                    continue
                pos = _read_accessor(gltf, gbin, attrs["POSITION"]).astype(np.float64)
                bid = _read_accessor(gltf, gbin, attrs["_BATCHID"]).astype(np.int64).ravel()
            if len(pos) == 0:
                continue
            valid = (bid >= 0) & (bid < n_feat) & np.isfinite(heights[np.clip(bid, 0, n_feat - 1)]) & (heights[np.clip(bid, 0, n_feat - 1)] > 0)
            if not np.any(valid):
                continue
            pos, bid = pos[valid], bid[valid]
            # glTF Y-up (X, Y, Z) -> 3D Tiles ECEF Z-up (X, -Z, Y) + RTC
            ecef_x = pos[:, 0] + rtc[0]
            ecef_y = -pos[:, 2] + rtc[1]
            ecef_z = pos[:, 1] + rtc[2]
            lon, lat, _ = tf_ecef.transform(ecef_x, ecef_y, ecef_z)
            all_xy.append(np.column_stack([lon, lat]))
            all_bid.append(bid)

    if not all_xy:
        return np.empty(0, dtype=object), np.empty(0, dtype=np.float32)

    xy = np.concatenate(all_xy, axis=0)
    bids = np.concatenate(all_bid, axis=0)
    order = np.argsort(bids, kind="stable")
    xy, bids = xy[order], bids[order]
    uniq, inv = np.unique(bids, return_inverse=True)
    mps = shapely.multipoints(xy, indices=inv)
    hulls = shapely.convex_hull(mps)
    hvals = heights[uniq].astype(np.float32)
    keep = (shapely.get_type_id(hulls) == 3) & np.isfinite(hvals) & (hvals > 0.5) & (hvals <= 900.0)
    return hulls[keep], hvals[keep]


def _load_tile_cached(cache: Path, tile_url: str, tf_ecef):
    digest = hashlib.sha256(tile_url.encode()).hexdigest()[:16]
    cpath = cache / "plateau-tiles" / f"{digest}.npz"
    if cpath.exists():
        with np.load(cpath, allow_pickle=False) as z:
            buf = z["wkb"].tobytes()
            offs = z["offs"]
            hs = z["heights"]
        if len(hs) == 0:
            return np.empty(0, dtype=object), np.empty(0, dtype=np.float32)
        wkbs = [buf[offs[i] : offs[i + 1]] for i in range(len(hs))]
        return shapely.from_wkb(wkbs), hs

    raw = _get(tile_url, timeout=45)
    geoms, hs = _decode_b3dm(raw, tf_ecef)
    cpath.parent.mkdir(parents=True, exist_ok=True)
    if len(hs) == 0:
        buf = b""
        offs = np.zeros(1, dtype=np.int64)
        hs = np.empty(0, dtype=np.float32)
    else:
        wkbs = shapely.to_wkb(geoms)
        lens = np.fromiter((len(w) for w in wkbs), dtype=np.int64, count=len(wkbs))
        offs = np.concatenate([[0], np.cumsum(lens)])
        buf = b"".join(wkbs)
    tmp = cpath.with_suffix(f".{threading.get_ident()}.tmp.npz")
    np.savez_compressed(tmp, wkb=np.frombuffer(buf, dtype=np.uint8), offs=offs, heights=hs)
    tmp.replace(cpath)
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
    # 1. Centroid inside PLATEAU footprint polygon (best intersection area on ties).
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

    # 2. Unmatched shapes: intersecting polygon covering >= MIN_OVERLAP of min(shape, poly).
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
    """Return PLATEAU LOD1 measured heights (m) for WGS84 polygons, NaN where unmatched."""
    out = np.full(len(shapes), np.nan, dtype=np.float64)
    if len(shapes) == 0 or not covers(bbox):
        return out
    from pyproj import Transformer

    w, s, e, n = bbox
    overlapping = [u for u, reg in _regions(cache) if reg[2] >= w and reg[0] <= e and reg[3] >= s and reg[1] <= n]
    if not overlapping:
        return out
    bbox_rad = tuple(float(np.radians(v)) for v in bbox)
    tile_urls = []
    seen = set()
    for turl in overlapping:
        ts = _load_tileset(cache, turl)
        base = turl.rsplit("/", 1)[0] + "/"
        uris = []
        _collect_uris(ts["root"], bbox_rad, uris, ts["root"].get("refine", "REPLACE"))
        for uri in uris:
            full = uri if uri.startswith("http") else base + uri
            if full not in seen:
                seen.add(full)
                tile_urls.append(full)
    if not tile_urls:
        return out

    tf_local = threading.local()

    def load_one(url):
        if not hasattr(tf_local, "tf"):
            tf_local.tf = Transformer.from_crs("EPSG:4978", "EPSG:4326", always_xy=True)
        return _load_tile_cached(cache, url, tf_local.tf)

    all_g, all_h = [], []
    with ThreadPoolExecutor(12) as pool:
        for geoms, hs in pool.map(load_one, tile_urls):
            if len(hs):
                all_g.append(geoms)
                all_h.append(hs)
    if not all_g:
        return out

    polys = np.concatenate(all_g)
    p_heights = np.concatenate(all_h)
    bnds = shapely.bounds(polys)
    in_box = (bnds[:, 2] >= w) & (bnds[:, 0] <= e) & (bnds[:, 3] >= s) & (bnds[:, 1] <= n)
    if not in_box.any():
        return out
    return _match_polygons(shapes, polys[in_box], p_heights[in_box])
