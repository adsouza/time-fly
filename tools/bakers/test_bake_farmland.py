"""Unit and shipped-table tests for tools/bakers/bake_farmland.py."""

from __future__ import annotations

import json
import sys
from pathlib import Path

import numpy as np

BAKERS_DIR = Path(__file__).resolve().parent
REPO_ROOT = BAKERS_DIR.parents[1]
if str(BAKERS_DIR) not in sys.path:
    sys.path.insert(0, str(BAKERS_DIR))

import bake_farmland as bf  # noqa: E402


def test_largest_remainder_percent_basic_and_ties() -> None:
    assert bf.largest_remainder_percent(np.array([0.0, 0.0, 0.0])).tolist() == [0, 0, 0]
    assert bf.largest_remainder_percent(np.array([10.0, 0.0, 0.0])).tolist() == [100, 0, 0]
    # Equal thirds: 33.333... each -> tie breaks to index 0 -> [34, 33, 33].
    thirds = bf.largest_remainder_percent(np.array([1.0, 1.0, 1.0]))
    assert thirds.tolist() == [34, 33, 33]
    assert int(thirds.sum()) == 100
    # Entries under 1% noise floor are dropped before renormalization.
    noisy = bf.largest_remainder_percent(np.array([99.5, 0.5, 0.0]), noise_floor=0.01)
    assert noisy.tolist() == [100, 0, 0]
    # NaN and negative entries are treated as zero.
    cleaned = bf.largest_remainder_percent(np.array([np.nan, -5.0, 3.0, 1.0]))
    assert cleaned.tolist() == [0, 0, 75, 25]


def test_crops_grid_encode_decode_roundtrip() -> None:
    planes = np.zeros((3, bf.ROWS, bf.COLS), dtype=np.uint8)
    r, c = bf._cell_rc(42.0, -93.5)
    planes[:, r, c] = [10, 85, 5]
    blob = bf.encode_crops_grid(planes, year=2020, compress=True)
    year, decoded = bf.decode_crops_grid(blob)
    assert year == 2020
    assert np.array_equal(decoded, planes)


def test_livestock_grid_encode_decode_roundtrip() -> None:
    planes = np.zeros((3, 7, bf.ROWS, bf.COLS), dtype=np.uint8)
    r, c = bf._cell_rc(-43.5, 171.5)
    planes[0, :, r, c] = [20, 0, 5, 70, 0, 5, 0]
    planes[1, :, r, c] = [35, 0, 3, 57, 0, 5, 0]
    planes[2, :, r, c] = [70, 0, 0, 22, 0, 4, 4]
    blob = bf.encode_livestock_grid(planes, years=(1974, 1991, 2021), compress=True)
    years, decoded = bf.decode_livestock_grid(blob)
    assert years == (1974, 1991, 2021)
    assert np.array_equal(decoded, planes)


def test_synthetic_crop_aggregation_and_threshold() -> None:
    small = np.zeros((bf.ROWS * 10, bf.COLS * 10), dtype=np.float32)
    corn = np.zeros_like(small)
    rice = np.zeros_like(small)
    # Place a NaN and a cell below 5 km^2 threshold at (row=10, col=20).
    small[100, 200] = np.nan
    small[100, 201] = 2.0
    # Place valid 60/40 wheat/corn at (row=50, col=60).
    small[500:510, 600:610] = 0.6
    corn[500:510, 600:610] = 0.4
    planes = bf.quantize_crops(
        bf.aggregate_crop_raster(small),
        bf.aggregate_crop_raster(corn),
        bf.aggregate_crop_raster(rice),
    )
    assert planes[:, 10, 20].tolist() == [0, 0, 0]
    assert planes[:, 50, 60].tolist() == [60, 40, 0]


def test_synthetic_livestock_aggregation_and_tlu_weights() -> None:
    # 1 deg pixels spanning 90N..89N, 180W..178W -> 1 row x 2 cols -> maps to (0..1, 0..3).
    # Use a 0.5 deg pixel grid: 2x2 pixels covering 90N..89N, 180W..-179W.
    tf = (0.5, 0.0, -180.0, 0.0, -0.5, 90.0)
    data = np.array([[10.0, np.nan], [0.0, 0.01]], dtype=np.float32)
    sums, counts = bf.aggregate_livestock_raster(data, tf)
    means = np.divide(sums, counts, out=np.zeros_like(sums), where=counts > 0.0)
    assert means[0, 0] == 10.0
    assert means[0, 1] == 0.0
    assert np.isclose(means[1, 1], 0.01)

    stack = np.zeros((7, bf.ROWS, bf.COLS), dtype=np.float64)
    stack[0, 10, 20] = 10.0  # Cattle: 10 * 1.0 = 10.0 TLU
    stack[6, 10, 20] = 2000.0  # Chicken: 2000 * 0.005 = 10.0 TLU
    stack[0, 11, 20] = 0.01  # Below 0.05 TLU threshold -> unmapped
    quant = bf.quantize_livestock(stack)
    assert quant[:, 10, 20].tolist() == [50, 0, 0, 0, 0, 0, 50]
    assert quant[:, 11, 20].tolist() == [0, 0, 0, 0, 0, 0, 0]


def test_shipped_farmland_grids_and_sources_pins() -> None:
    crops_path = REPO_ROOT / "data" / "ecology" / "crops_grid.bin"
    livestock_path = REPO_ROOT / "data" / "ecology" / "livestock_grid.bin"
    assert crops_path.exists() and crops_path.stat().st_size < 200_000
    assert livestock_path.exists() and livestock_path.stat().st_size < 1_000_000

    year, cplanes = bf.decode_crops_grid(crops_path.read_bytes())
    assert year == 2020
    sums = cplanes.sum(axis=0)
    assert set(np.unique(sums)).issubset({0, 100})

    ri, ci = bf._cell_rc(42.0, -93.5)
    assert cplanes[1, ri, ci] >= 80  # Iowa corn
    rk, ck = bf._cell_rc(38.5, -98.5)
    assert cplanes[0, rk, ck] >= 60  # Kansas wheat
    rm, cm = bf._cell_rc(10.0, 105.5)
    assert cplanes[2, rm, cm] >= 85  # Mekong rice
    ro, co = bf._cell_rc(0.0, -140.0)
    assert int(cplanes[:, ro, co].sum()) == 0

    years, lplanes = bf.decode_livestock_grid(livestock_path.read_bytes())
    assert years == (1974, 1991, 2021)
    for ei in range(3):
        lsums = lplanes[ei].sum(axis=0)
        assert set(np.unique(lsums)).issubset({0, 100})

    rtx, ctx = bf._cell_rc(31.5, -99.0)
    assert lplanes[2, 0, rtx, ctx] >= 70  # Texas cattle
    rnz, cnz = bf._cell_rc(-43.5, 171.5)
    assert not np.array_equal(lplanes[0, :, rnz, cnz], lplanes[2, :, rnz, cnz])  # 1974 vs 2021
    riq, ciq = bf._cell_rc(33.0, 44.0)
    assert lplanes[2, 5, riq, ciq] == 0  # Iraq zero pigs

    sources = json.loads((REPO_ROOT / "data" / "sources.json").read_text(encoding="utf-8"))
    file_paths = {f["path"] for f in sources.get("files", [])}
    assert not any(p.startswith("farmland/") for p in file_paths)
    snaps = {s["name"]: s for s in sources.get("dataset_snapshots", [])}
    assert bf.CROPS_SNAPSHOT_NAME in snaps
    assert bf.AGLW_SNAPSHOT_NAME in snaps
