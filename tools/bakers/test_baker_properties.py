"""Property tests for baker codecs and geometry helpers (Hypothesis)."""

from __future__ import annotations

import math
import os
import struct
import sys
from pathlib import Path

import pytest
import shapely
import zstandard
from hypothesis import given, settings
from hypothesis import strategies as st
from shapely import affinity

BAKERS = Path(__file__).resolve().parent
if str(BAKERS) not in sys.path:
    sys.path.insert(0, str(BAKERS))

import bake_metro_playgrounds as playgrounds  # noqa: E402
import modern_road_codec as road_codec  # noqa: E402

settings.register_profile("bake", deadline=None)
settings.register_profile("deep", max_examples=500, deadline=None)
settings.load_profile(os.environ.get("HYPOTHESIS_PROFILE", "bake"))


def _road_row() -> st.SearchStrategy[list]:
    return st.tuples(
        st.integers(0, 2**64 - 1),
        st.floats(0.5, 100.0, allow_nan=False, allow_infinity=False, width=64),
        st.integers(0, 7),
        st.integers(0, 2),
        st.integers(0, 1),
        st.integers(0, 1),
        st.lists(
            st.lists(st.integers(-500_000, 500_000), min_size=2, max_size=2),
            min_size=2,
            max_size=16,
        ),
    ).map(
        lambda t: [t[0], 2026, 2027, t[1], t[2], t[3], t[4], t[5], t[6]]
    )


@given(st.lists(_road_row(), min_size=1, max_size=32))
def test_modern_road_codec_round_trips(rows):
    data = road_codec.encode(rows)
    assert road_codec.decode(data) == rows


@given(st.lists(_road_row(), min_size=1, max_size=12), st.data())
def test_modern_road_codec_rejects_truncations(rows, data):
    encoded = road_codec.encode(rows)
    cut = data.draw(st.integers(0, len(encoded) - 1))
    with pytest.raises(ValueError):
        road_codec.decode(encoded[:cut])


@given(st.lists(_road_row(), min_size=1, max_size=16), st.data())
def test_modern_road_codec_mr2_profiles_round_trip(rows, data):
    body = road_codec.encode(rows)
    # Sparse MR2 profile directory supports non-path rows with crossing <= 1.
    eligible = [i for i, r in enumerate(rows) if r[5] <= 1 and not r[7]]
    extra = bytearray()
    expected = {}
    for i in eligible:
        if data.draw(st.booleans()):
            has_heights = data.draw(st.booleans())
            has_join = data.draw(st.booleans())
            base_bits = data.draw(st.integers(0, 7)) if has_heights else 0
            other_bits = data.draw(st.integers(0, 7)) << 3
            flags = base_bits | other_bits | (64 if has_join else 0)
            index = i | (128 if has_heights else 0)
            extra.extend([index, flags])
            if has_join:
                extra.extend(data.draw(st.binary(min_size=2, max_size=2)))
            count = len(rows[i][8])
            if has_heights:
                heights = bytes(
                    data.draw(
                        st.lists(
                            st.integers(base_bits * 32, 255),
                            min_size=count,
                            max_size=count,
                        )
                    )
                )
                extra.extend(heights)
            else:
                heights = bytes(count)
            expected[i] = (flags, heights)
    framed = road_codec.with_profiles(body, bytes(extra))
    split_body, split_extra = road_codec.split_profiles(framed)
    assert split_body == body
    assert split_extra == bytes(extra)
    if extra:
        parsed = road_codec.profiles(split_body, split_extra)
        assert parsed == expected
    assert road_codec.decode(framed) == rows


@given(
    st.floats(-65.0, 65.0, allow_nan=False, allow_infinity=False),
    st.floats(-170.0, 170.0, allow_nan=False, allow_infinity=False),
    st.floats(3.0, 200.0, allow_nan=False, allow_infinity=False),
    st.floats(3.0, 200.0, allow_nan=False, allow_infinity=False),
    st.floats(0.0, 180.0, allow_nan=False, allow_infinity=False),
    st.booleans(),
)
def test_playground_rect_respects_bounds_and_orientation(lat0, lon0, w_m, h_m, angle_deg, l_shape):
    local = shapely.box(-w_m / 2, -h_m / 2, w_m / 2, h_m / 2)
    if l_shape:
        cutout = shapely.box(0.0, 0.0, w_m / 2, h_m / 2)
        local = local.difference(cutout)
    local = affinity.rotate(local, angle_deg, origin=(0, 0))
    sx = playgrounds.METRES * math.cos(math.radians(lat0))
    poly = affinity.translate(affinity.scale(local, 1.0 / sx, 1.0 / playgrounds.METRES, origin=(0, 0)), lon0, lat0)
    res = playgrounds.rect(poly)
    if res is None:
        return
    lat, lon, half_long, half_short, bearing = res
    assert all(math.isfinite(v) for v in res)
    assert 0.0 <= bearing < math.pi
    assert playgrounds.MIN_SIDE_M / 2 - 1e-6 <= half_short <= half_long + 1e-6
    assert half_long <= playgrounds.MAX_HALF_M + 1e-6


@given(
    st.lists(
        st.tuples(
            st.floats(-80.0, 80.0, allow_nan=False, allow_infinity=False),
            st.floats(-179.0, 179.0, allow_nan=False, allow_infinity=False),
            st.floats(2.5, 60.0, allow_nan=False, allow_infinity=False),
            st.floats(2.5, 60.0, allow_nan=False, allow_infinity=False),
            st.floats(0.0, math.pi * 0.9999, allow_nan=False, allow_infinity=False),
        ),
        max_size=40,
    )
)
def test_playground_encode_packs_sorted_zstd_rows(rows):
    blob = playgrounds.encode(rows)
    assert blob[:4] == playgrounds.MAGIC
    (count,) = struct.unpack_from("<I", blob, 4)
    assert count == len(rows)
    raw = zstandard.ZstdDecompressor().decompress(blob[8:])
    assert len(raw) == 14 * len(rows)
    lats = [struct.unpack_from("<iiHHH", raw, i * 14)[0] for i in range(len(rows))]
    assert lats == sorted(lats)
