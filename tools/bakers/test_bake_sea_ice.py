"""Checks the sea-ice bake on a made-up Arctic and Antarctic."""

import struct

import netCDF4
import numpy as np
import pytest
import tifffile
import zstandard

import bake_sea_ice as bake


@pytest.fixture
def arctic(tmp_path):
    """Ice north of 75 N in every July to September, 80% until 1950 and 40% after, in all
    longitudes but 0 to 90 E, which is land; and ice everywhere in winter."""
    path = tmp_path / "north.nc"
    lat = 89.875 - 0.25 * np.arange(240)
    lon = 0.125 + 0.25 * np.arange(1440)
    with netCDF4.Dataset(path, "w") as out:
        for name, size in (("time", 2016), ("latitude", 240), ("longitude", 1440)):
            out.createDimension(name, size)
        out.createVariable("latitude", "f4", ("latitude",))[:] = lat
        conc = out.createVariable(
            "seaice_conc", "u1", ("time", "latitude", "longitude"), zlib=True, complevel=1
        )
        conc.set_auto_mask(False)
        for first, last, cover in ((0, 1200, 80), (1200, 2016, 40)):
            months = np.arange(first, last)
            summer = np.isin(months % 12, (6, 7, 8))[:, None, None]
            year = np.where(lat > 75, cover, 0)[None, :, None]
            cells = np.where(summer, year, 100).astype("u1").repeat(1440, axis=2)
            cells[:, :, lon < 90] = 120
            conc[first:last] = cells
    return path


def test_the_norths_summers_are_averaged_and_its_land_filled(arctic):
    maps = bake.north(arctic)
    assert maps.shape == (len(bake.NORTH), bake.NORTH_ROWS[1], bake.COLS)
    row = lambda lat: int((lat - bake.NORTH_ROWS[0]) * 2)
    for cells, (year, _, _) in zip(maps, bake.NORTH):
        assert (cells[row(76) :] == (80 if year < 1950 else 40)).all(), year
        sea = np.r_[:180, 270:360]
        assert (cells[: row(74.9)][:, sea] == 0).all(), year
        # A degree into the land the ice is its sea's.
        assert (cells[: row(74.9), [181, 268]] == 0).all(), year


def test_the_souths_grid_is_read_by_place(tmp_path):
    # Each pixel's cover tells its longitude; the continent is land.
    edge = np.arange(332) * -25_000.0 + 4_350_000.0 - 12_500.0
    across = np.arange(316) * 25_000.0 - 3_950_000.0 + 12_500.0
    x, y = np.meshgrid(across, edge)
    cover = np.where(np.arctan2(x, y) > 0, 900, 200).astype("u2")
    cover[np.hypot(x, y) < 1_000_000.0] = 2540
    for _, first, _ in bake.SOUTH:
        tifffile.imwrite(tmp_path / bake.south_name(first, 2), cover)
    maps = bake.south(tmp_path)
    assert maps.shape == (len(bake.SOUTH), bake.SOUTH_ROWS[1], bake.COLS)
    # 30 and 150 degrees east lie on the grid's right, and west on its left.
    for lon in (30, 150):
        assert (maps[:, :, 180 + lon] == 90).all()
        assert (maps[:, :, 180 - lon] == 20).all()


def test_thin_ice_is_noise():
    assert bake.percent(np.array([0.0, 7.9, 8.0, 55.4, 101.0])).tolist() == [0, 0, 8, 55, 100]


def test_the_file_reads_back(tmp_path):
    cells = np.arange(24, dtype="u1").reshape(2, 3, 4)
    path = tmp_path / "ice.bin"
    bake.write([(-80, [1985, 2021], cells)], path)
    raw = path.read_bytes()
    assert raw[:4] == bake.MAGIC
    assert struct.unpack_from("<hHHH2h", raw, 4) == (-80, 3, 4, 2, 1985, 2021)
    (size,) = struct.unpack_from("<I", raw, 16)
    assert len(raw) == 20 + size
    assert zstandard.ZstdDecompressor().decompress(raw[20:]) == cells.tobytes()
