"""Offline unit tests for `tools/bakers/bake_bedrock.py`."""

from __future__ import annotations

import struct
import sys
from pathlib import Path

import numpy as np
import pytest
from shapely.geometry import box

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bake_bedrock as bb  # noqa: E402


def _enc_varint(n: int) -> bytes:
    assert n >= 0
    out = bytearray()
    while True:
        b = n & 0x7F
        n >>= 7
        if n:
            out.append(b | 0x80)
        else:
            out.append(b)
            return bytes(out)


def _enc_zigzag(n: int) -> int:
    return (n << 1) ^ (n >> 63)


def _enc_len(field: int, payload: bytes) -> bytes:
    return _enc_varint((field << 3) | 2) + _enc_varint(len(payload)) + payload


def _enc_varint_field(field: int, val: int) -> bytes:
    return _enc_varint((field << 3) | 0) + _enc_varint(val)


def _enc_packed(field: int, vals: list[int]) -> bytes:
    body = b"".join(_enc_varint(v) for v in vals)
    return _enc_len(field, body)


def _enc_value_str(s: str) -> bytes:
    return _enc_len(1, s.encode("utf-8"))


def _enc_value_double(d: float) -> bytes:
    return _enc_varint((3 << 3) | 1) + struct.pack("<d", d)


def _enc_value_int(v: int) -> bytes:
    if v < 0:
        v += 1 << 64
    return _enc_varint_field(4, v)


def _ring_cmds(points: list[tuple[int, int]], start: tuple[int, int] = (0, 0)) -> tuple[list[int], tuple[int, int]]:
    """Builds MoveTo/LineTo/ClosePath commands for a ring of pixel points."""
    assert len(points) >= 3
    cx, cy = start
    cmds: list[int] = [(1 << 3) | 1]  # MoveTo(1)
    dx, dy = points[0][0] - cx, points[0][1] - cy
    cmds.extend([_enc_zigzag(dx), _enc_zigzag(dy)])
    cx, cy = points[0]
    rest = points[1:]
    cmds.append((len(rest) << 3) | 2)  # LineTo(len)
    for px, py in rest:
        cmds.extend([_enc_zigzag(px - cx), _enc_zigzag(py - cy)])
        cx, cy = px, py
    cmds.append((1 << 3) | 7)  # ClosePath(1)
    return cmds, (cx, cy)


def _build_synthetic_mvt() -> bytes:
    # Exterior ring clockwise in y-down space (positive shoelace area)
    ext = [(100, 100), (900, 100), (900, 900), (100, 900)]
    # Interior hole counter-clockwise in y-down space (negative shoelace area)
    hole = [(300, 300), (300, 500), (500, 500), (500, 300)]
    ext_cmds, cursor = _ring_cmds(ext)
    hole_cmds, _ = _ring_cmds(hole, start=cursor)
    geom = ext_cmds + hole_cmds

    feat = (
        _enc_packed(2, [0, 0, 1, 1, 2, 2])
        + _enc_varint_field(3, 3)  # POLYGON
        + _enc_packed(4, geom)
    )
    layer = (
        _enc_len(1, b"units")
        + _enc_len(2, feat)
        + _enc_len(3, b"lith_type1")
        + _enc_len(3, b"best_age_top")
        + _enc_len(3, b"source_id")
        + _enc_len(4, _enc_value_str("limestone"))
        + _enc_len(4, _enc_value_double(180.5))
        + _enc_len(4, _enc_value_int(147))
        + _enc_varint_field(5, 4096)
    )
    return _enc_len(3, layer)


def test_decode_mvt_polygon_with_hole_and_properties():
    tile = _build_synthetic_mvt()
    layers = bb.decode_mvt_tile(tile)
    assert "units" in layers
    extent, features = layers["units"]
    assert extent == 4096
    assert len(features) == 1
    props, geom = features[0]
    assert props["lith_type1"] == "limestone"
    assert props["best_age_top"] == pytest.approx(180.5)
    assert props["source_id"] == 147

    polys = bb.mvt_geometry_to_polygons(geom, z=3, x=4, y=2, extent=extent)
    assert len(polys) == 1
    poly = polys[0]
    assert poly.is_valid
    assert len(poly.interiors) == 1
    assert poly.area > 0


def test_classify_feature_lithology_carbonate_age_and_filters():
    assert bb.classify_feature({"lith_type1": "limestone", "best_age_top": 160, "best_age_bottom": 200}) == (
        bb.LITH_CARBONATE,
        True,
        bb.AGE_JURASSIC_TRIASSIC,
        False,
    )
    assert bb.classify_feature({"lith_type1": "sandstone", "lith_type2": "dolostone", "best_age_top": 280, "best_age_bottom": 300}) == (
        bb.LITH_SANDSTONE,
        True,
        bb.AGE_LATE_PALEOZOIC,
        False,
    )
    assert bb.classify_feature({"lith_type1": "sandstone", "descrip": "non-carbonate red beds", "best_age_top": 220, "best_age_bottom": 240}) == (
        bb.LITH_SANDSTONE,
        False,
        bb.AGE_JURASSIC_TRIASSIC,
        False,
    )
    # Pure marble does not trigger the karst carbonate flag.
    assert bb.classify_feature({"lith_type1": "marble", "best_age_top": 400, "best_age_bottom": 450}) == (
        bb.LITH_QUARTZITE_MARBLE,
        False,
        bb.AGE_EARLY_PALEOZOIC,
        False,
    )
    # Unconsolidated sediments never carry the carbonate flag even if calcareous.
    assert bb.classify_feature({"lith_type1": "alluvium", "descrip": "calcareous limestone gravel", "best_age_top": 0.5, "best_age_bottom": 1.5}) == (
        bb.LITH_UNCONSOLIDATED,
        False,
        bb.AGE_QUATERNARY,
        False,
    )
    assert bb.classify_feature({"lith_type1": "basalt", "best_age_top": 60, "best_age_bottom": 66}) == (
        bb.LITH_MAFIC_VOLCANIC,
        False,
        bb.AGE_CENOZOIC,
        False,
    )
    assert bb.classify_feature({"lith_type1": "granite", "best_age_top": 1000, "best_age_bottom": 1500}) == (
        bb.LITH_GRANITIC,
        False,
        bb.AGE_PRECAMBRIAN,
        False,
    )
    assert bb.classify_feature({"lith_type1": "metamorphic", "lith": "gneiss", "best_age_top": 300, "best_age_bottom": 1000}) == (
        bb.LITH_GNEISS,
        False,
        bb.AGE_PRECAMBRIAN,
        False,
    )
    assert bb.classify_feature({"lith_type1": "carbonate", "lith": "Major:{limestone}, Minor{gypsum,marl}", "best_age_top": 200, "best_age_bottom": 240}) == (
        bb.LITH_CARBONATE,
        True,
        bb.AGE_JURASSIC_TRIASSIC,
        False,
    )
    assert bb.classify_feature({"lith_type1": "sedimentary", "lith": "Major:{sandstone}, Minor{limestone}", "best_age_top": 200, "best_age_bottom": 240}) == (
        bb.LITH_SANDSTONE,
        True,
        bb.AGE_JURASSIC_TRIASSIC,
        False,
    )
    assert bb.classify_feature({"lith_type1": "ice", "name": "Greenland ice sheet"}) == (
        bb.LITH_NONE,
        False,
        bb.AGE_UNKNOWN,
        True,
    )
    assert bb.classify_feature({"lith_type1": None, "name": "Phanerozoic ice"}) == (
        bb.LITH_NONE,
        False,
        bb.AGE_UNKNOWN,
        True,
    )
    assert bb.classify_feature({"lith_type1": "water", "name": "lake"}) == (
        bb.LITH_NONE,
        False,
        bb.AGE_UNKNOWN,
        False,
    )


def test_two_pass_rasterization_priority_and_ice_mask():
    # Box around (lat=10..12, lon=20..22)
    full = box(20.0, 10.0, 22.0, 12.0)
    west = box(20.0, 10.0, 21.0, 12.0)
    east = box(21.0, 10.0, 22.0, 12.0)
    ice = box(20.0, 10.0, 20.5, 11.0)

    pass1 = [(full, bb.LITH_SANDSTONE, False, bb.AGE_EARLY_PALEOZOIC)]
    pass2 = [
        # Undifferentiated regional polygon (lith=0) updates age only, keeping Pass 1 sandstone.
        (west, bb.LITH_NONE, False, bb.AGE_CRETACEOUS),
        # Concrete regional polygon overrides both lithology and carbonate flag.
        (east, bb.LITH_CARBONATE, True, bb.AGE_JURASSIC_TRIASSIC),
    ]
    grid = bb.rasterize_features(pass1, pass2, [ice])

    # Inside west (outside ice): keeps Pass 1 sandstone, gets Pass 2 Cretaceous age.
    c_west = bb._cell_at(grid, 11.5, 20.5)
    assert (c_west & 0x0F) == bb.LITH_SANDSTONE
    assert not (c_west & bb.CARBONATE_FLAG)
    assert ((c_west >> 5) & 7) == bb.AGE_CRETACEOUS

    # Inside east: overridden by Pass 2 carbonate + Jurassic-Triassic.
    c_east = bb._cell_at(grid, 11.5, 21.5)
    assert (c_east & 0x0F) == bb.LITH_CARBONATE
    assert bool(c_east & bb.CARBONATE_FLAG)
    assert ((c_east >> 5) & 7) == bb.AGE_JURASSIC_TRIASSIC

    # Inside ice mask: cleared back to 0.
    assert bb._cell_at(grid, 10.5, 20.25) == 0


def test_tfb1_roundtrip_compressed_and_raw():
    grid = np.zeros((bb.ROWS, bb.COLS), dtype=np.uint8)
    grid[10, 20] = bb._pack_cell(bb.LITH_CARBONATE, True, bb.AGE_JURASSIC_TRIASSIC)
    grid[700, 1400] = bb._pack_cell(bb.LITH_MAFIC_VOLCANIC, False, bb.AGE_CENOZOIC)

    zstd_blob = bb.encode_bedrock_bin(grid, compress=True)
    raw_blob = bb.encode_bedrock_bin(grid, compress=False)
    assert zstd_blob[:4] == b"TFB1"
    assert raw_blob[:4] == b"TFB1"
    assert len(zstd_blob) < len(raw_blob)
    assert np.array_equal(bb.decode_bedrock_bin(zstd_blob), grid)
    assert np.array_equal(bb.decode_bedrock_bin(raw_blob), grid)

    with pytest.raises(ValueError, match="bad TFB1 magic"):
        bb.decode_bedrock_bin(b"BAD!" + raw_blob[4:])
    with pytest.raises(ValueError, match="truncated"):
        bb.decode_bedrock_bin(b"TFB1")


def test_narrow_sliver_rasterizes_and_center_hit_wins():
    # Target cell covers lon [8.00, 8.25], lat [46.50, 46.75] (center: lon 8.125, lat 46.625).
    sliver = box(8.01, 46.51, 8.05, 46.74)  # touches cell without hitting center
    grid = bb.rasterize_features(
        pass1=[],
        pass2=[(sliver, bb.LITH_GNEISS, False, bb.AGE_PRECAMBRIAN)],
        ice_polys=[],
    )
    c = bb._cell_at(grid, 46.625, 8.125)
    assert (c & 0x0F) == bb.LITH_GNEISS
    assert ((c >> 5) & 7) == bb.AGE_PRECAMBRIAN

    # When a non-carbonate center-covering polygon and a carbonate edge sliver share a cell,
    # the center-covering polygon wins for both lithology and carbonate flag.
    carb_sliver = box(8.01, 46.51, 8.05, 46.74)
    center_poly = box(8.08, 46.58, 8.20, 46.70)
    grid2 = bb.rasterize_features(
        pass1=[],
        pass2=[
            (center_poly, bb.LITH_GRANITIC, False, bb.AGE_CRETACEOUS),
            (carb_sliver, bb.LITH_CARBONATE, True, bb.AGE_JURASSIC_TRIASSIC),
        ],
        ice_polys=[],
    )
    c2 = bb._cell_at(grid2, 46.625, 8.125)
    assert (c2 & 0x0F) == bb.LITH_GRANITIC
    assert not (c2 & bb.CARBONATE_FLAG)
    assert ((c2 >> 5) & 7) == bb.AGE_CRETACEOUS
