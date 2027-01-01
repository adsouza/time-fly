"""Checks the glacier bake on a round ice cap on a slope."""

import struct

import numpy as np
import pytest
import rasterio
import zstandard
from rasterio.transform import from_origin

import bake_glaciers as bake

# A disc of ice 5 km across its radius, centred at 500 km east and 5,200 km north in UTM 32.
RADIUS_M = 5_000.0
CENTRE = (500_000.0, 5_200_000.0)


@pytest.fixture
def cap(tmp_path):
    n = 140
    edge = n * 50.0
    at = (np.arange(n) + 0.5) * 100.0 - edge
    x, south = np.meshgrid(at, at)
    ice = np.hypot(x, south) < RADIUS_M
    # Rising 100 m a kilometre eastward from 2,000 m over a geoid at 50 m.
    surface = np.where(ice, 2_050.0 + 0.1 * x, np.nan).astype("float32")
    path = tmp_path / "iceboost_x_rgi11_v70G_epsg_32632.tif"
    with rasterio.open(
        path, "w", driver="GTiff", width=n, height=n, count=5, dtype="float32", nodata=np.nan,
        crs="EPSG:32632", transform=from_origin(CENTRE[0] - edge, CENTRE[1] + edge, 100, 100),
    ) as out:
        for band in (1, 2, 3, 4):
            out.write(surface, band)
        out.write(np.where(ice, 50.0, np.nan).astype("float32"), 5)
    return path


def _levels(tiles, east_m, north_m):
    from pyproj import Transformer

    to_lon_lat = Transformer.from_crs(32632, 4326, always_xy=True)
    lon, lat = to_lon_lat.transform(CENTRE[0] + east_m, CENTRE[1] + north_m)
    south, west = int(np.floor(lat)), int(np.floor(lon))
    row, col = int((lat - south) * bake.CELLS), int((lon - west) * bake.CELLS)
    return tiles[south, west][:, row, col] if (south, west) in tiles else (0, 0)


def test_cells_hold_the_distance_and_the_height(cap):
    tiles = bake.bake([str(cap)], 1)
    edge, height = _levels(tiles, 0, 0)
    assert edge == 1 + 2 * bake.EDGE_M / bake.EDGE_STEP_M
    assert abs(int(height) - (1 + bake.HEIGHT_STEPS)) <= 1
    # Just off and far off the ice.
    for east in (-1, 1):
        edge, height = _levels(tiles, east * (RADIUS_M + 200.0), 0)
        assert 2 <= edge <= 6
        # The cap's low side stands about 500 m under its median: held to the layer's range.
        assert height == (1 + 2 * bake.HEIGHT_STEPS if east > 0 else 1)
        assert _levels(tiles, east * (RADIUS_M + 1_500.0), 0)[0] == 0
    # The ground the map calls ice is the disc.
    half = 1 + bake.EDGE_M / bake.EDGE_STEP_M
    cell = (bake.METRES_PER_DEGREE / bake.CELLS) ** 2 * np.cos(np.radians(46.95))
    area = sum((t[0] >= half).sum() for t in tiles.values()) * cell
    assert area == pytest.approx(np.pi * RADIUS_M**2, rel=0.06)


def test_the_file_lists_its_tiles_in_order(tmp_path):
    levels = np.zeros((2, bake.CELLS, bake.CELLS), np.uint8)
    levels[0, 3, 4] = 9
    out = tmp_path / "glaciers.bin"
    bake.write({(46, 8): levels, (-44, 170): levels}, out)
    data = out.read_bytes()
    assert data[:4] == b"TFI1" and struct.unpack("<II", data[4:12]) == (15, 2)
    south, west, size = struct.unpack("<hhI", data[12:20])
    assert (south, west) == (-44, 170)
    held = zstandard.ZstdDecompressor().decompress(data[20 : 20 + size])
    assert held == levels.tobytes()


def test_a_wrong_archive_stops_the_bake(tmp_path):
    (tmp_path / "x.zip").write_bytes(b"not it")
    with pytest.raises(SystemExit):
        bake.check_zip(tmp_path / "x.zip")
