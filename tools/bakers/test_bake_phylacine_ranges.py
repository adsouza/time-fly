"""Unit tests for tools/bakers/bake_phylacine_ranges.py."""

from __future__ import annotations

import csv
import io
import math
import struct
import sys
import zipfile
from pathlib import Path

import numpy as np
import pytest
import rasterio
import zstandard as zstd
from pyproj import Transformer
from rasterio.io import MemoryFile
from rasterio.transform import Affine

BAKERS = Path(__file__).resolve().parent
if str(BAKERS) not in sys.path:
    sys.path.insert(0, str(BAKERS))

import bake_phylacine_ranges as bpr  # noqa: E402


def _make_tif(
    mask: np.ndarray,
    *,
    crs: str = bpr.EXPECTED_CRS,
    transform: tuple[float, ...] = bpr.EXPECTED_TRANSFORM,
    nodata: float = -1.7e308,
    dtype: str = "float64",
) -> bytes:
    affine = Affine(*transform[:6])
    with MemoryFile() as mem:
        with mem.open(
            driver="GTiff",
            height=mask.shape[0],
            width=mask.shape[1],
            count=1,
            dtype=dtype,
            crs=crs,
            transform=affine,
            nodata=nodata,
        ) as ds:
            ds.write(mask.astype(dtype), 1)
        return mem.read()


def _make_fixture_zip(
    path: Path,
    species_rasters: dict[str, tuple[np.ndarray, np.ndarray]],
    *,
    meta_overrides: dict[str, dict[str, str]] | None = None,
    crs: str = bpr.EXPECTED_CRS,
    transform: tuple[float, ...] = bpr.EXPECTED_TRANSFORM,
    current_nodata: float = -1.7e308,
) -> Path:
    meta_overrides = meta_overrides or {}
    meta_buf = io.StringIO()
    writer = csv.DictWriter(
        meta_buf,
        fieldnames=[
            "Binomial.1.2",
            "Number.Cells.Current.Range",
            "Number.Cells.Present.Natural.Range",
        ],
    )
    writer.writeheader()
    with zipfile.ZipFile(path, "w", compression=zipfile.ZIP_DEFLATED) as zf:
        for sp, (nat, cur) in species_rasters.items():
            row = {
                "Binomial.1.2": sp,
                "Number.Cells.Current.Range": str(int((cur == 1.0).sum())),
                "Number.Cells.Present.Natural.Range": str(int((nat == 1.0).sum())),
            }
            row.update(meta_overrides.get(sp, {}))
            writer.writerow(row)
            zf.writestr(f"Data/Ranges/Present_natural/{sp}.tif", _make_tif(nat, crs=crs, transform=transform))
            zf.writestr(
                f"Data/Ranges/Current/{sp}.tif",
                _make_tif(cur, crs=crs, transform=transform, nodata=current_nodata),
            )
        zf.writestr("Data/Ranges/Spatial_metadata.csv", meta_buf.getvalue())
    return path


def _decode_tfp1(blob: bytes) -> dict[str, dict[str, np.ndarray]]:
    hdr_size = struct.calcsize(bpr.HEADER_FMT)
    magic, rows, cols, ox, oy, sx, sy, count, raw_len = struct.unpack(bpr.HEADER_FMT, blob[:hdr_size])
    assert magic == bpr.MAGIC
    assert (rows, cols) == bpr.EXPECTED_SHAPE
    assert (sx, 0.0, ox, 0.0, sy, oy, 0.0, 0.0, 1.0) == bpr.EXPECTED_TRANSFORM
    pos = hdr_size
    entries = []
    for _ in range(count):
        klen = blob[pos]
        pos += 1
        key = blob[pos : pos + klen].decode("utf-8")
        pos += klen
        flags, nat_idx, cur_idx = struct.unpack("<BHH", blob[pos : pos + 5])
        pos += 5
        entries.append((key, flags, nat_idx, cur_idx))
    raw = zstd.ZstdDecompressor().decompress(blob[pos:], max_output_size=raw_len)
    assert len(raw) == raw_len
    plane_bytes = (rows * cols + 7) // 8
    out: dict[str, dict[str, np.ndarray]] = {}
    for key, flags, nat_idx, cur_idx in entries:
        item: dict[str, np.ndarray] = {}
        if flags & bpr.FLAG_NATURAL:
            chunk = np.frombuffer(raw[nat_idx * plane_bytes : (nat_idx + 1) * plane_bytes], dtype=np.uint8)
            item["Present_natural"] = np.unpackbits(chunk, bitorder="big")[: rows * cols].reshape(rows, cols).astype(bool)
        if flags & bpr.FLAG_CURRENT:
            chunk = np.frombuffer(raw[cur_idx * plane_bytes : (cur_idx + 1) * plane_bytes], dtype=np.uint8)
            item["Current"] = np.unpackbits(chunk, bitorder="big")[: rows * cols].reshape(rows, cols).astype(bool)
        out[key] = item
    return out


def test_bake_roundtrip_union_extinct_and_determinism(tmp_path: Path):
    nat_a = np.zeros(bpr.EXPECTED_SHAPE, dtype=np.float64)
    cur_a = np.zeros(bpr.EXPECTED_SHAPE, dtype=np.float64)
    nat_a[10, 20] = 1.0
    nat_a[10, 21] = 1.0
    cur_a[10, 20] = 1.0

    nat_b = np.zeros(bpr.EXPECTED_SHAPE, dtype=np.float64)
    cur_b = np.zeros(bpr.EXPECTED_SHAPE, dtype=np.float64)
    nat_b[12, 30] = 1.0
    cur_b[12, 30] = 1.0

    nat_ext = np.zeros(bpr.EXPECTED_SHAPE, dtype=np.float64)
    cur_ext = np.zeros(bpr.EXPECTED_SHAPE, dtype=np.float64)
    nat_ext[0, 359] = 1.0

    # Simulate v1.2.1 edited Current nodata sentinel (-3.4e38).
    archive = _make_fixture_zip(
        tmp_path / "fixture.zip",
        {
            "Alpha_one": (nat_a, cur_a),
            "Beta_two": (nat_b, cur_b),
            "Gamma_ext": (nat_ext, cur_ext),
        },
        current_nodata=-3.3999999521443642e38,
    )
    groups = {"pair": ("Alpha_one", "Beta_two"), "extinct": ("Gamma_ext",)}
    blob1, stats = bpr.bake_archive(archive, groups=groups)
    blob2, _ = bpr.bake_archive(archive, groups=groups)
    assert blob1 == blob2
    assert stats == [("extinct", 1, 1, 0), ("pair", 2, 3, 2)]

    decoded = _decode_tfp1(blob1)
    assert set(decoded) == {"extinct", "pair"}
    assert "Current" not in decoded["extinct"]
    assert decoded["extinct"]["Present_natural"][0, 359]
    assert decoded["pair"]["Present_natural"][10, 20]
    assert decoded["pair"]["Present_natural"][10, 21]
    assert decoded["pair"]["Present_natural"][12, 30]
    assert decoded["pair"]["Current"][10, 20]
    assert not decoded["pair"]["Current"][10, 21]
    assert decoded["pair"]["Current"][12, 30]


def test_bake_rejects_bad_crs_transform_values_and_metadata(tmp_path: Path):
    good = np.zeros(bpr.EXPECTED_SHAPE, dtype=np.float64)
    good[5, 5] = 1.0
    groups = {"g": ("Sp_a",)}

    bad_crs = _make_fixture_zip(tmp_path / "crs.zip", {"Sp_a": (good, good)}, crs="EPSG:4326")
    with pytest.raises(ValueError, match="CRS"):
        bpr.bake_archive(bad_crs, groups=groups)

    bad_tf = list(bpr.EXPECTED_TRANSFORM)
    bad_tf[2] += 100.0
    bad_tf_zip = _make_fixture_zip(tmp_path / "tf.zip", {"Sp_a": (good, good)}, transform=tuple(bad_tf))
    with pytest.raises(ValueError, match="transform"):
        bpr.bake_archive(bad_tf_zip, groups=groups)

    non_bin = good.copy()
    non_bin[5, 6] = 2.0
    bad_val = _make_fixture_zip(tmp_path / "val.zip", {"Sp_a": (non_bin, good)})
    with pytest.raises(ValueError, match="non-binary"):
        bpr.bake_archive(bad_val, groups=groups)

    bad_meta = _make_fixture_zip(
        tmp_path / "meta.zip",
        {"Sp_a": (good, good)},
        meta_overrides={"Sp_a": {"Number.Cells.Current.Range": "99"}},
    )
    with pytest.raises(ValueError, match="Spatial_metadata.csv"):
        bpr.bake_archive(bad_meta, groups=groups)

    missing_zip = _make_fixture_zip(tmp_path / "miss.zip", {"Sp_a": (good, good)})
    with pytest.raises(ValueError, match="missing"):
        bpr.bake_archive(missing_zip, groups={"g": ("No_such",)})


def test_synonym_check_rejects_unconfirmed_mapping():
    with pytest.raises(ValueError, match="not confirmed"):
        bpr._check_synonyms([{"Binomial.1.2": "Something_else", "Genus.1.2": "Something", "Species.1.2": "else"}])


def test_closed_form_behrmann_cea_matches_pyproj_epsg_6933():
    to_cea = Transformer.from_crs("EPSG:4326", "EPSG:6933", always_xy=True)
    a = 6378137.0
    f = 1.0 / 298.257223563
    e2 = 2.0 * f - f * f
    e = math.sqrt(e2)
    lat_ts = math.radians(30.0)
    k0 = math.cos(lat_ts) / math.sqrt(1.0 - e2 * math.sin(lat_ts) ** 2)

    for lat in (-60.0, -30.0, 0.0, 30.0, 60.0, 85.0):
        sl = math.sin(math.radians(lat))
        q = (1.0 - e2) * (sl / (1.0 - e2 * sl * sl) - (1.0 / (2.0 * e)) * math.log((1.0 - e * sl) / (1.0 + e * sl)))
        my = a * q / (2.0 * k0)
        for lon in (-180.0, -90.0, 0.0, 45.0, 179.9):
            mx = a * k0 * math.radians(lon)
            px, py = to_cea.transform(lon, lat)
            assert abs(px - mx) < 1e-3
            assert abs(py - my) < 1e-3
