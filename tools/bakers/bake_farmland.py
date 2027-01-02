#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "rasterio", "zstandard"]
# ///
"""Bake global 0.5-degree crop and livestock share grids for Time Fly.

Sources (both CC BY 4.0):
  - Crops: FAO CROPGRIDS 2020 physical crop area GeoTIFFs (CG-CA, 0.05 deg WGS84),
    from Tang et al. (2024), Scientific Data 11:413 (doi:10.1038/s41597-024-03247-7)
    and FAO (2025, doi:10.4060/cd6325en).
    https://storage.googleapis.com/fao-gismgr-faostat-data/DATA/FAOSTAT/MAPSET/CG-CA/
  - Livestock: ESSD AGLW 1961-2021 (Du et al., 2025, ESSD 17:5543-5556,
    doi:10.5194/essd-17-5543-2025; Zenodo doi:10.5281/zenodo.17128483),
    calibrated against FAO GLW4 (2020). Only the 21 GeoTIFFs for 1974, 1991, and 2021
    are extracted from `LivestockMap.zip` via HTTP Range requests.

Binary formats (0.5 deg equirectangular WGS84, 720 x 360, north-to-south, west-to-east):
  - `crops_grid.bin` (`TFCR`):
      Header `<4sHHBBHI` (16 bytes): magic, cols, rows, channels(3), flags(1=zstd),
      year(2020), raw_len(3 * rows * cols).
      Payload: channel-planar [Wheat, Corn, Rice] uint8 percentages summing to 100
      (0 sum = unmapped; falls back to `data/ecology/crops.json`).
  - `livestock_grid.bin` (`TFLV`):
      Header `<4sHHBBBBI` (16 bytes) + `<3H` (years=[1974, 1991, 2021]):
      magic, cols, rows, channels(7), epochs(3), flags(1=zstd), reserved(0),
      raw_len(epochs * 7 * rows * cols).
      Payload: epoch-major, channel-planar [Cattle, Buffalo, Horse, Sheep, Goat, Pig, Chicken]
      uint8 TLU-weighted percentages summing to 100 (0 sum = unmapped; falls back to
      `data/ecology/livestock.json`).

Run:
  tools/bake/.venv/bin/python tools/bakers/bake_farmland.py --update-sources --report
"""

from __future__ import annotations

import argparse
import hashlib
import json
import struct
import sys
import time
import urllib.error
import urllib.request
import zlib
from pathlib import Path
from typing import Any

import numpy as np
import zstandard
from rasterio.io import MemoryFile

_REPO_ROOT = Path(__file__).resolve().parents[2]
_BAKE = str(_REPO_ROOT / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import configure, traced  # noqa: E402

COLS = 720
ROWS = 360
CELL_COUNT = COLS * ROWS
FLAG_ZSTD = 1
ZSTD_LEVEL = 19

CROPS_MAGIC = b"TFCR"
CROPS_HEADER_FMT = "<4sHHBBHI"
CROPS_YEAR = 2020
CROPS_CHANNELS = ("wheat", "corn", "rice")
CROPS_MIN_AREA_KM2 = 5.0
CROPS_NOISE_FLOOR = 0.01
CROPS_BASE_URL = (
    "https://storage.googleapis.com/fao-gismgr-faostat-data/DATA/FAOSTAT/MAPSET/CG-CA/"
)
SMALL_GRAIN_FILES = ("WHEAT", "BARLEY", "OATS", "RYE", "TRITICALE", "MILLET", "SORGHUM")
CROP_FILES = (*SMALL_GRAIN_FILES, "MAIZE", "RICE")
CROPS_SNAPSHOT_NAME = "fao-cropgrids-2020"

LIVESTOCK_MAGIC = b"TFLV"
LIVESTOCK_HEADER_FMT = "<4sHHBBBBI"
LIVESTOCK_EPOCHS = (1974, 1991, 2021)
LIVESTOCK_CODES = ("Cattl", "Buffa", "Horse", "Sheep", "Goats", "Swine", "Chick")
LIVESTOCK_NAMES = ("cattle", "buffalo", "horse", "sheep", "goat", "pig", "chicken")
LIVESTOCK_TLU_WEIGHTS = (1.0, 1.0, 0.8, 0.15, 0.15, 0.25, 0.005)
LIVESTOCK_MIN_TLU = 0.05
LIVESTOCK_NOISE_FLOOR = 0.01
AGLW_ZIP_URL = "https://zenodo.org/api/records/17128483/files/LivestockMap.zip/content"
AGLW_ZIP_MD5 = "a6042583181b6715f201618498cb61c1"
AGLW_ZIP_BYTES = 7_377_312_937
AGLW_SNAPSHOT_NAME = "aglw-1961-2021"

HTTP_USER_AGENT = "time-fly-bake-farmland/1.0"
MAX_RETRIES = 4
RETRY_BACKOFF_S = 2.0


def _sha256_hex(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def _http_get(url: str, byte_range: tuple[int, int] | None = None, timeout: int = 120) -> tuple[bytes, dict[str, str]]:
    headers = {"User-Agent": HTTP_USER_AGENT}
    if byte_range is not None:
        headers["Range"] = f"bytes={byte_range[0]}-{byte_range[1]}"
    last_err: Exception | None = None
    for attempt in range(MAX_RETRIES):
        try:
            req = urllib.request.Request(url, headers=headers)
            with urllib.request.urlopen(req, timeout=timeout) as resp:
                if byte_range is not None and resp.status not in (200, 206):
                    raise RuntimeError(f"unexpected HTTP {resp.status} for ranged GET {url}")
                data = resp.read()
                resp_headers = {k.lower(): v for k, v in resp.headers.items()}
                if byte_range is not None and resp.status == 206:
                    expected = byte_range[1] - byte_range[0] + 1
                    if len(data) != expected:
                        raise RuntimeError(
                            f"short ranged read for {url}: got {len(data)}, expected {expected}"
                        )
                return data, resp_headers
        except (urllib.error.URLError, TimeoutError, RuntimeError, OSError) as exc:
            last_err = exc
            if isinstance(exc, urllib.error.HTTPError) and 400 <= exc.code < 500 and exc.code != 429:
                raise
            if attempt + 1 < MAX_RETRIES:
                time.sleep(RETRY_BACKOFF_S * (2**attempt))
    assert last_err is not None
    raise last_err


def _verify_pin(path: Path, data: bytes, pinned: dict[str, Any] | None) -> None:
    if pinned is None:
        return
    exp_bytes = pinned.get("bytes")
    exp_sha = pinned.get("sha256")
    if exp_bytes is not None and len(data) != exp_bytes:
        raise ValueError(f"{path}: size mismatch (got {len(data)}, pinned {exp_bytes})")
    got_sha = _sha256_hex(data)
    if exp_sha is not None and got_sha != exp_sha:
        raise ValueError(f"{path}: sha256 mismatch (got {got_sha}, pinned {exp_sha})")


def _load_or_fetch_url(
    url: str,
    cache_path: Path,
    pinned: dict[str, Any] | None = None,
    verify_pins: bool = False,
) -> bytes:
    if cache_path.exists():
        data = cache_path.read_bytes()
        if verify_pins:
            _verify_pin(cache_path, data, pinned)
        return data
    print(f"fetching {url}")
    data, _ = _http_get(url)
    if verify_pins:
        _verify_pin(cache_path, data, pinned)
    cache_path.parent.mkdir(parents=True, exist_ok=True)
    cache_path.write_bytes(data)
    return data


def _parse_zip64_extra(extra: bytes, comp_sz: int, uncomp_sz: int, lho: int) -> tuple[int, int, int]:
    pos = 0
    while pos + 4 <= len(extra):
        eid, esz = struct.unpack_from("<HH", extra, pos)
        eb = extra[pos + 4 : pos + 4 + esz]
        if eid == 0x0001:
            off = 0
            if uncomp_sz == 0xFFFFFFFF:
                uncomp_sz = struct.unpack_from("<Q", eb, off)[0]
                off += 8
            if comp_sz == 0xFFFFFFFF:
                comp_sz = struct.unpack_from("<Q", eb, off)[0]
                off += 8
            if lho == 0xFFFFFFFF:
                lho = struct.unpack_from("<Q", eb, off)[0]
                off += 8
            return comp_sz, uncomp_sz, lho
        pos += 4 + esz
    raise ValueError("ZIP64 sentinel present without 0x0001 extra field")


def _parse_cd_entries(cd: bytes) -> dict[str, tuple[int, int, int, int]]:
    out: dict[str, tuple[int, int, int, int]] = {}
    pos = 0
    while pos + 46 <= len(cd) and cd[pos : pos + 4] == b"PK\x01\x02":
        method = struct.unpack_from("<H", cd, pos + 10)[0]
        comp_sz, uncomp_sz, nlen, elen, clen = struct.unpack_from("<IIHHH", cd, pos + 20)
        lho = struct.unpack_from("<I", cd, pos + 42)[0]
        name = cd[pos + 46 : pos + 46 + nlen].decode("utf-8", "replace")
        extra = cd[pos + 46 + nlen : pos + 46 + nlen + elen]
        if 0xFFFFFFFF in (comp_sz, uncomp_sz, lho):
            comp_sz, uncomp_sz, lho = _parse_zip64_extra(extra, comp_sz, uncomp_sz, lho)
        out[name] = (method, comp_sz, uncomp_sz, lho)
        pos += 46 + nlen + elen + clen
    return out


def _read_remote_zip_directory(url: str) -> dict[str, tuple[int, int, int, int]]:
    _, headers = _http_get(url, byte_range=(0, 15))
    cr = headers.get("content-range", "")
    if "/" not in cr:
        raise RuntimeError(f"server did not return Content-Range for {url}: {cr!r}")
    total = int(cr.rsplit("/", 1)[1])
    tail_size = min(262_144, total)
    tail_start = total - tail_size
    tail, _ = _http_get(url, byte_range=(tail_start, total - 1))
    eocd = tail.rfind(b"PK\x05\x06")
    if eocd < 0:
        raise RuntimeError("ZIP end-of-central-directory record not found")
    _, cd_size, cd_off = struct.unpack_from("<HII", tail, eocd + 10)
    loc = tail.rfind(b"PK\x06\x07", 0, eocd)
    if loc >= 0:
        z64_off = struct.unpack_from("<Q", tail, loc + 8)[0]
        z64_in_tail = z64_off - tail_start
        if z64_in_tail < 0 or z64_in_tail + 56 > len(tail):
            raise RuntimeError("ZIP64 EOCD record lies outside fetched tail")
        _, cd_size, cd_off = struct.unpack_from("<QQQ", tail, z64_in_tail + 32)
    cd, _ = _http_get(url, byte_range=(cd_off, cd_off + cd_size - 1))
    return _parse_cd_entries(cd)


def _fetch_remote_zip_member(
    url: str,
    entry: tuple[int, int, int, int],
    member_name: str,
) -> bytes:
    method, comp_sz, uncomp_sz, lho = entry
    lhdr, _ = _http_get(url, byte_range=(lho, lho + 29))
    if lhdr[:4] != b"PK\x03\x04":
        raise RuntimeError(f"{member_name}: bad local file header magic")
    lnlen, lelen = struct.unpack_from("<HH", lhdr, 26)
    data_off = lho + 30 + lnlen + lelen
    raw_comp, _ = _http_get(url, byte_range=(data_off, data_off + comp_sz - 1), timeout=240)
    if method == 8:
        data = zlib.decompress(raw_comp, -15)
    elif method == 0:
        data = raw_comp
    else:
        raise ValueError(f"{member_name}: unsupported ZIP method {method}")
    if len(data) != uncomp_sz:
        raise RuntimeError(
            f"{member_name}: uncompressed size mismatch ({len(data)} != {uncomp_sz})"
        )
    return data


@traced
def largest_remainder_percent(values: np.ndarray, noise_floor: float = 0.01) -> np.ndarray:
    """Quantizes a non-negative 1-D vector to uint8 integer percentages summing to 100.

    Entries below `noise_floor * sum(values)` are zeroed before quantization; ties in
    fractional remainders break deterministically by lowest index. All-zero vectors
    return all zeros.
    """
    arr = np.asarray(values, dtype=np.float64).copy()
    arr[~np.isfinite(arr) | (arr < 0.0)] = 0.0
    total = float(arr.sum())
    out = np.zeros(arr.shape, dtype=np.uint8)
    if total <= 0.0:
        return out
    arr[arr < noise_floor * total] = 0.0
    kept_total = float(arr.sum())
    if kept_total <= 0.0:
        return out
    scaled = arr * (100.0 / kept_total)
    floors = np.floor(scaled).astype(np.int64)
    remainders = scaled - floors
    deficit = 100 - int(floors.sum())
    if deficit > 0:
        # Stable sort on (-remainder, index) breaks ties by lowest channel index.
        order = np.argsort(-remainders, kind="stable")
        for idx in order[:deficit]:
            floors[idx] += 1
    return floors.astype(np.uint8)


def _quantize_grid_channels(
    stack: np.ndarray,
    min_total: float,
    noise_floor: float,
) -> np.ndarray:
    """Quantizes a `(C, H, W)` float64 stack to `(C, H, W)` uint8 percentages summing to 100."""
    channels, rows, cols = stack.shape
    flat = stack.reshape(channels, -1).T  # (N, C)
    clean = np.where(np.isfinite(flat) & (flat > 0.0), flat, 0.0)
    totals = clean.sum(axis=1)
    active = totals >= min_total
    out = np.zeros_like(clean, dtype=np.uint8)
    if not np.any(active):
        return out.T.reshape(channels, rows, cols)

    vals = clean[active].copy()
    t = totals[active, None]
    vals[vals < noise_floor * t] = 0.0
    kept_t = vals.sum(axis=1, keepdims=True)
    valid = (kept_t[:, 0] > 0.0)
    if not np.any(valid):
        return out.T.reshape(channels, rows, cols)

    vals = vals[valid]
    kept_t = kept_t[valid]
    scaled = vals * (100.0 / kept_t)
    floors = np.floor(scaled).astype(np.int64)
    rem = scaled - floors
    deficits = 100 - floors.sum(axis=1)
    # Break remainder ties deterministically toward lower channel index.
    order = np.argsort(-rem, axis=1, kind="stable")
    row_idx = np.arange(vals.shape[0])
    max_def = int(deficits.max())
    for k in range(max_def):
        mask = k < deficits
        floors[row_idx[mask], order[mask, k]] += 1

    active_indices = np.flatnonzero(active)[valid]
    out[active_indices] = floors.astype(np.uint8)
    return out.T.reshape(channels, rows, cols)


@traced
def aggregate_crop_raster(data: np.ndarray) -> np.ndarray:
    """Aggregates a `(3600, 7200)` 0.05-deg CROPGRIDS raster to `(360, 720)` block sums."""
    if data.shape != (ROWS * 10, COLS * 10):
        raise ValueError(f"unexpected crop raster shape {data.shape}")
    clean = np.where(np.isfinite(data) & (data > 0.0), data.astype(np.float64), 0.0)
    return clean.reshape(ROWS, 10, COLS, 10).sum(axis=(1, 3))


@traced
def quantize_crops(small_grain: np.ndarray, corn: np.ndarray, rice: np.ndarray) -> np.ndarray:
    """Quantizes `[wheat, corn, rice]` `(360, 720)` area arrays into `(3, 360, 720)` uint8."""
    stack = np.stack([small_grain, corn, rice], axis=0)
    return _quantize_grid_channels(stack, CROPS_MIN_AREA_KM2, CROPS_NOISE_FLOOR)


@traced
def aggregate_livestock_raster(
    data: np.ndarray,
    transform: tuple[float, ...],
) -> tuple[np.ndarray, np.ndarray]:
    """Bins a WGS84 livestock density raster onto the global `(360, 720)` 0.5-deg grid.

    Returns `(sum_grid, count_grid)` of shape `(360, 720)` so callers can compute cell means.
    """
    h, w = data.shape
    sx = float(transform[0])
    ox = float(transform[2])
    sy = -float(transform[4])
    oy = float(transform[5])
    if sx <= 0.0 or sy <= 0.0:
        raise ValueError(f"unexpected raster pixel step ({sx}, {sy})")

    lats = oy - (np.arange(h, dtype=np.float64) + 0.5) * sy
    lons = ox + (np.arange(w, dtype=np.float64) + 0.5) * sx
    rows = np.clip(np.floor((90.0 - lats) * 2.0).astype(np.int64), 0, ROWS - 1)
    cols = np.clip(np.floor(((lons + 180.0) % 360.0) * 2.0).astype(np.int64), 0, COLS - 1)

    row_counts = np.bincount(rows, minlength=ROWS).astype(np.float64)
    col_counts = np.bincount(cols, minlength=COLS).astype(np.float64)
    counts = np.outer(row_counts, col_counts)

    # Accumulate row sums across columns in two vectorized passes to keep memory modest.
    sums = np.zeros((ROWS, COLS), dtype=np.float64)
    clean = np.where(np.isfinite(data) & (data > 0.0), data.astype(np.float64), 0.0)
    # Group pixels sharing the same target col via slice ranges (cols are monotonic except wrap).
    for r_dst in np.unique(rows):
        r_mask = rows == r_dst
        band = clean[r_mask].sum(axis=0)
        sums[r_dst] += np.bincount(cols, weights=band, minlength=COLS)
    return sums, counts


@traced
def quantize_livestock(densities: np.ndarray) -> np.ndarray:
    """Applies TLU weights to `(7, 360, 720)` mean densities and quantizes to uint8 shares."""
    if densities.shape != (len(LIVESTOCK_NAMES), ROWS, COLS):
        raise ValueError(f"unexpected livestock density stack shape {densities.shape}")
    weights = np.asarray(LIVESTOCK_TLU_WEIGHTS, dtype=np.float64)[:, None, None]
    weighted = np.where(np.isfinite(densities) & (densities > 0.0), densities, 0.0) * weights
    return _quantize_grid_channels(weighted, LIVESTOCK_MIN_TLU, LIVESTOCK_NOISE_FLOOR)


def _read_geotiff_bytes(tif_bytes: bytes) -> tuple[np.ndarray, tuple[float, ...]]:
    with MemoryFile(tif_bytes) as memfile:
        with memfile.open() as ds:
            arr = ds.read(1)
            tf = tuple(ds.transform)
    return arr, tf


@traced
def encode_crops_grid(planes: np.ndarray, year: int = CROPS_YEAR, compress: bool = True) -> bytes:
    """Encodes `(3, 360, 720)` uint8 shares into a `TFCR` binary blob."""
    if planes.dtype != np.uint8 or planes.shape != (len(CROPS_CHANNELS), ROWS, COLS):
        raise ValueError(f"invalid crops planes shape/dtype: {planes.shape} {planes.dtype}")
    raw = np.ascontiguousarray(planes).tobytes()
    if compress:
        payload = zstandard.ZstdCompressor(level=ZSTD_LEVEL, threads=1).compress(raw)
        flags = FLAG_ZSTD
    else:
        payload = raw
        flags = 0
    header = struct.pack(
        CROPS_HEADER_FMT,
        CROPS_MAGIC,
        COLS,
        ROWS,
        len(CROPS_CHANNELS),
        flags,
        year,
        len(raw),
    )
    return header + payload


@traced
def decode_crops_grid(blob: bytes) -> tuple[int, np.ndarray]:
    """Decodes a `TFCR` binary blob into `(year, planes[3, 360, 720])`."""
    if len(blob) < 16:
        raise ValueError("truncated TFCR header")
    magic, cols, rows, channels, flags, year, raw_len = struct.unpack_from(CROPS_HEADER_FMT, blob, 0)
    if magic != CROPS_MAGIC or cols != COLS or rows != ROWS or channels != len(CROPS_CHANNELS):
        raise ValueError("invalid TFCR header")
    payload = blob[16:]
    if flags == FLAG_ZSTD:
        raw = zstandard.ZstdDecompressor().decompress(payload, max_output_size=raw_len)
    elif flags == 0:
        raw = payload
    else:
        raise ValueError(f"unsupported TFCR flags {flags}")
    if len(raw) != raw_len or raw_len != channels * rows * cols:
        raise ValueError(f"TFCR payload length mismatch ({len(raw)} != {raw_len})")
    return year, np.frombuffer(raw, dtype=np.uint8).reshape(channels, rows, cols).copy()


@traced
def encode_livestock_grid(
    epochs_planes: np.ndarray,
    years: tuple[int, ...] = LIVESTOCK_EPOCHS,
    compress: bool = True,
) -> bytes:
    """Encodes `(E, 7, 360, 720)` uint8 shares into a `TFLV` binary blob."""
    if epochs_planes.dtype != np.uint8 or epochs_planes.shape != (
        len(years),
        len(LIVESTOCK_NAMES),
        ROWS,
        COLS,
    ):
        raise ValueError(
            f"invalid livestock planes shape/dtype: {epochs_planes.shape} {epochs_planes.dtype}"
        )
    raw = np.ascontiguousarray(epochs_planes).tobytes()
    if compress:
        payload = zstandard.ZstdCompressor(level=ZSTD_LEVEL, threads=1).compress(raw)
        flags = FLAG_ZSTD
    else:
        payload = raw
        flags = 0
    header = struct.pack(
        LIVESTOCK_HEADER_FMT,
        LIVESTOCK_MAGIC,
        COLS,
        ROWS,
        len(LIVESTOCK_NAMES),
        len(years),
        flags,
        0,
        len(raw),
    ) + struct.pack(f"<{len(years)}H", *years)
    return header + payload


@traced
def decode_livestock_grid(blob: bytes) -> tuple[tuple[int, ...], np.ndarray]:
    """Decodes a `TFLV` binary blob into `(years, planes[E, 7, 360, 720])`."""
    if len(blob) < 16:
        raise ValueError("truncated TFLV header")
    magic, cols, rows, channels, epochs, flags, reserved, raw_len = struct.unpack_from(
        LIVESTOCK_HEADER_FMT, blob, 0
    )
    if (
        magic != LIVESTOCK_MAGIC
        or cols != COLS
        or rows != ROWS
        or channels != len(LIVESTOCK_NAMES)
        or reserved != 0
    ):
        raise ValueError("invalid TFLV header")
    hdr_end = 16 + 2 * epochs
    if len(blob) < hdr_end:
        raise ValueError("truncated TFLV years table")
    years = struct.unpack_from(f"<{epochs}H", blob, 16)
    payload = blob[hdr_end:]
    if flags == FLAG_ZSTD:
        raw = zstandard.ZstdDecompressor().decompress(payload, max_output_size=raw_len)
    elif flags == 0:
        raw = payload
    else:
        raise ValueError(f"unsupported TFLV flags {flags}")
    if len(raw) != raw_len or raw_len != epochs * channels * rows * cols:
        raise ValueError(f"TFLV payload length mismatch ({len(raw)} != {raw_len})")
    return years, np.frombuffer(raw, dtype=np.uint8).reshape(epochs, channels, rows, cols).copy()


def _cell_rc(lat: float, lon: float) -> tuple[int, int]:
    lon_w = (lon + 180.0) % 360.0 - 180.0
    lat_c = max(-90.0, min(90.0, lat))
    col = min(COLS - 1, max(0, int(((lon_w + 180.0) / 360.0) * COLS)))
    row = min(ROWS - 1, max(0, int(((90.0 - lat_c) / 180.0) * ROWS)))
    return row, col


def _load_snapshot_pins(sources_json: Path, snapshot_name: str) -> dict[str, dict[str, Any]]:
    if not sources_json.exists():
        return {}
    doc = json.loads(sources_json.read_text(encoding="utf-8"))
    for snap in doc.get("dataset_snapshots", []):
        if snap.get("name") == snapshot_name:
            return {f["path"]: f for f in snap.get("files", [])}
    return {}


def _upsert_snapshot(sources_json: Path, snapshot: dict[str, Any]) -> None:
    doc = json.loads(sources_json.read_text(encoding="utf-8"))
    comment = doc.get("comment", "")
    if "dataset_snapshots" not in comment:
        doc["comment"] = (
            comment.rstrip()
            + " `dataset_snapshots` pins non-globe datasets baked into separate "
            "tables without triggering `timefly-fetch` or busting the globe cache key."
        )
    snaps = [s for s in doc.get("dataset_snapshots", []) if s.get("name") != snapshot["name"]]
    snaps.append(snapshot)
    doc["dataset_snapshots"] = snaps
    sources_json.write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")


@traced
def bake_crops(
    raw_dir: Path,
    out_path: Path,
    sources_json: Path,
    update_sources: bool = False,
    verify_pins: bool = False,
    report: bool = False,
) -> np.ndarray:
    """Downloads/reads FAO CROPGRIDS 2020 rasters and writes `crops_grid.bin`."""
    pins = _load_snapshot_pins(sources_json, CROPS_SNAPSHOT_NAME)
    small_grain = np.zeros((ROWS, COLS), dtype=np.float64)
    corn = np.zeros((ROWS, COLS), dtype=np.float64)
    rice = np.zeros((ROWS, COLS), dtype=np.float64)
    file_records: list[dict[str, Any]] = []

    for crop in CROP_FILES:
        rel = f"farmland/cropgrids/FAOSTAT.CG-CA.2020.{crop}.tif"
        url = f"{CROPS_BASE_URL}FAOSTAT.CG-CA.2020.{crop}.tif"
        tif_bytes = _load_or_fetch_url(
            url,
            raw_dir / "cropgrids" / f"FAOSTAT.CG-CA.2020.{crop}.tif",
            pinned=pins.get(rel),
            verify_pins=verify_pins,
        )
        file_records.append(
            {"path": rel, "url": url, "bytes": len(tif_bytes), "sha256": _sha256_hex(tif_bytes)}
        )
        arr, _ = _read_geotiff_bytes(tif_bytes)
        block = aggregate_crop_raster(arr)
        if crop in SMALL_GRAIN_FILES:
            small_grain += block
        elif crop == "MAIZE":
            corn = block
        elif crop == "RICE":
            rice = block

    planes = quantize_crops(small_grain, corn, rice)
    blob = encode_crops_grid(planes, year=CROPS_YEAR, compress=True)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(blob)

    if update_sources:
        _upsert_snapshot(
            sources_json,
            {
                "name": CROPS_SNAPSHOT_NAME,
                "release": "FAO CROPGRIDS 2020 (CG-CA)",
                "licence": "CC BY 4.0 (Tang et al. 2024, doi:10.1038/s41597-024-03247-7; FAO 2025, doi:10.4060/cd6325en)",
                "licence_url": "https://creativecommons.org/licenses/by/4.0/",
                "output": "ecology/crops_grid.bin",
                "output_bytes": len(blob),
                "output_sha256": _sha256_hex(blob),
                "files": file_records,
            },
        )
    if report:
        _print_crops_report(planes, blob)
    return planes


@traced
def bake_livestock(
    raw_dir: Path,
    out_path: Path,
    sources_json: Path,
    update_sources: bool = False,
    verify_pins: bool = False,
    report: bool = False,
) -> np.ndarray:
    """Downloads/reads ESSD AGLW 1974/1991/2021 rasters and writes `livestock_grid.bin`."""
    pins = _load_snapshot_pins(sources_json, AGLW_SNAPSHOT_NAME)
    remote_cd: dict[str, tuple[int, int, int, int]] | None = None
    epochs_planes = np.zeros((len(LIVESTOCK_EPOCHS), len(LIVESTOCK_NAMES), ROWS, COLS), dtype=np.uint8)
    file_records: list[dict[str, Any]] = []

    for ei, year in enumerate(LIVESTOCK_EPOCHS):
        densities = np.zeros((len(LIVESTOCK_NAMES), ROWS, COLS), dtype=np.float64)
        for ci, code in enumerate(LIVESTOCK_CODES):
            member = f"LivestockMap/{code}_{year}.tif"
            rel = f"farmland/aglw/{code}_{year}.tif"
            cache_path = raw_dir / "aglw" / f"{code}_{year}.tif"
            if cache_path.exists():
                tif_bytes = cache_path.read_bytes()
                if verify_pins:
                    _verify_pin(cache_path, tif_bytes, pins.get(rel))
            else:
                if remote_cd is None:
                    print(f"reading ZIP64 central directory from {AGLW_ZIP_URL}")
                    remote_cd = _read_remote_zip_directory(AGLW_ZIP_URL)
                if member not in remote_cd:
                    raise KeyError(f"missing {member} in remote AGLW archive")
                print(f"range-fetching {member}")
                tif_bytes = _fetch_remote_zip_member(AGLW_ZIP_URL, remote_cd[member], member)
                if verify_pins:
                    _verify_pin(cache_path, tif_bytes, pins.get(rel))
                cache_path.parent.mkdir(parents=True, exist_ok=True)
                cache_path.write_bytes(tif_bytes)
            file_records.append(
                {
                    "path": rel,
                    "member": member,
                    "bytes": len(tif_bytes),
                    "sha256": _sha256_hex(tif_bytes),
                }
            )
            arr, tf = _read_geotiff_bytes(tif_bytes)
            sums, counts = aggregate_livestock_raster(arr, tf)
            densities[ci] = np.divide(sums, counts, out=np.zeros_like(sums), where=counts > 0.0)
        epochs_planes[ei] = quantize_livestock(densities)

    blob = encode_livestock_grid(epochs_planes, years=LIVESTOCK_EPOCHS, compress=True)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(blob)

    if update_sources:
        _upsert_snapshot(
            sources_json,
            {
                "name": AGLW_SNAPSHOT_NAME,
                "release": "ESSD AGLW 1961-2021 (epochs 1974, 1991, 2021)",
                "doi": "10.5281/zenodo.17128483",
                "archive_url": AGLW_ZIP_URL,
                "archive_bytes": AGLW_ZIP_BYTES,
                "archive_md5": AGLW_ZIP_MD5,
                "licence": "CC BY 4.0 (Du et al. 2025, doi:10.5194/essd-17-5543-2025; calibrated against FAO GLW4 2020)",
                "licence_url": "https://creativecommons.org/licenses/by/4.0/",
                "output": "ecology/livestock_grid.bin",
                "output_bytes": len(blob),
                "output_sha256": _sha256_hex(blob),
                "files": file_records,
            },
        )
    if report:
        _print_livestock_report(epochs_planes, blob)
    return epochs_planes


def _print_crops_report(planes: np.ndarray, blob: bytes) -> None:
    active = int((planes.sum(axis=0) > 0).sum())
    print(
        f"crops_grid.bin: {len(blob):,} bytes, sha256={_sha256_hex(blob)}, "
        f"active_cells={active:,}/{CELL_COUNT:,}"
    )
    spots = [
        ("Iowa", 42.0, -93.5),
        ("Kansas", 38.5, -98.5),
        ("France_Beauce", 48.5, 1.5),
        ("Mekong", 10.0, 105.5),
        ("Yangtze", 30.5, 114.3),
        ("Punjab", 30.5, 75.5),
        ("Brazil_MT", -12.5, -55.7),
        ("Australia_NSW", -34.0, 146.5),
        ("Ocean", 0.0, -140.0),
    ]
    for label, lat, lon in spots:
        r, c = _cell_rc(lat, lon)
        w, m, ri = (int(planes[0, r, c]), int(planes[1, r, c]), int(planes[2, r, c]))
        print(f"  {label:14s}: wheat={w:3d}% corn={m:3d}% rice={ri:3d}%")


def _print_livestock_report(epochs_planes: np.ndarray, blob: bytes) -> None:
    print(f"livestock_grid.bin: {len(blob):,} bytes, sha256={_sha256_hex(blob)}")
    for ei, year in enumerate(LIVESTOCK_EPOCHS):
        active = int((epochs_planes[ei].sum(axis=0) > 0).sum())
        print(f"  epoch {year}: active_cells={active:,}/{CELL_COUNT:,}")
    spots = [
        ("Texas", 31.5, -99.0),
        ("Iowa", 42.0, -93.5),
        ("NZ_Canterbury", -43.5, 171.5),
        ("Australia_NSW", -34.0, 146.5),
        ("Brazil_MG", -18.5, -46.5),
        ("Andes_Cusco", -13.5, -72.0),
        ("Iraq", 33.0, 44.0),
        ("Morocco", 33.5, -5.5),
        ("Ethiopia", 9.0, 38.5),
        ("India_UP", 26.5, 80.5),
        ("China_Henan", 34.0, 114.0),
        ("Mongolia", 47.5, 103.0),
        ("Ocean", 0.0, -140.0),
    ]
    for label, lat, lon in spots:
        r, c = _cell_rc(lat, lon)
        row_2021 = " ".join(
            f"{LIVESTOCK_NAMES[i][:3]}={int(epochs_planes[2, i, r, c])}"
            for i in range(len(LIVESTOCK_NAMES))
            if epochs_planes[2, i, r, c] > 0
        )
        nz_note = ""
        if label == "NZ_Canterbury":
            s74 = int(epochs_planes[0, 3, r, c])
            c74 = int(epochs_planes[0, 0, r, c])
            s91 = int(epochs_planes[1, 3, r, c])
            c91 = int(epochs_planes[1, 0, r, c])
            nz_note = f"  (1974 cat={c74} she={s74}; 1991 cat={c91} she={s91})"
        print(f"  {label:14s}: {row_2021 or 'unmapped'}{nz_note}")


@traced
def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Bake modern crop and livestock share grids.")
    parser.add_argument("--raw-dir", type=Path, default=_REPO_ROOT / "data" / "raw" / "farmland")
    parser.add_argument(
        "--crops-out", type=Path, default=_REPO_ROOT / "data" / "ecology" / "crops_grid.bin"
    )
    parser.add_argument(
        "--livestock-out",
        type=Path,
        default=_REPO_ROOT / "data" / "ecology" / "livestock_grid.bin",
    )
    parser.add_argument("--sources", type=Path, default=_REPO_ROOT / "data" / "sources.json")
    parser.add_argument("--update-sources", action="store_true")
    parser.add_argument("--verify-pins", action="store_true")
    parser.add_argument("--crops-only", action="store_true")
    parser.add_argument("--livestock-only", action="store_true")
    parser.add_argument("--report", action="store_true")
    args = parser.parse_args(argv)
    configure(None)
    if not args.livestock_only:
        bake_crops(
            raw_dir=args.raw_dir,
            out_path=args.crops_out,
            sources_json=args.sources,
            update_sources=args.update_sources,
            verify_pins=args.verify_pins,
            report=args.report,
        )
    if not args.crops_only:
        bake_livestock(
            raw_dir=args.raw_dir,
            out_path=args.livestock_out,
            sources_json=args.sources,
            update_sources=args.update_sources,
            verify_pins=args.verify_pins,
            report=args.report,
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
