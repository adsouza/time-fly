"""The spray showers' bake: parts of one set are one sprinkler, and the rows are sorted."""

import struct
import sys
from pathlib import Path

import zstandard

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bake_spray_showers as bake  # noqa: E402


def test_points_close_together_are_one_sprinkler():
    step = 1.0 / bake.METRES
    points = [(40.7 + 20 * step, -73.9), (40.7, -73.9), (40.7 + 3 * step, -73.9)]
    assert bake.merged(points) == [(40.7, -73.9), (40.7 + 20 * step, -73.9)]


def test_rows_are_packed_from_south_to_north():
    blob = bake.encode([(40.8, -73.9), (40.7, -74.0)])
    assert blob[:8] == bake.MAGIC + struct.pack("<I", 2)
    rows = list(bake.ROW.iter_unpack(zstandard.decompress(blob[8:])))
    assert rows == [(407000000, -740000000), (408000000, -739000000)]
