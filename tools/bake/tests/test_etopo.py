"""The ETOPO loader reads the GeoTIFF as the netCDF of the same grid."""

import netCDF4
import numpy as np
import pytest
import tifffile

from timefly_bake import etopo, tiles


@pytest.fixture
def one_degree(monkeypatch):
    """A 1 degree global grid (180 x 360 cells) in place of the 60 arc-second one."""
    monkeypatch.setattr(tiles, "PER_DEG", 1)
    monkeypatch.setattr(etopo, "_STEP_DEG", 1.0)
    rng = np.random.default_rng(7)
    return rng.normal(0.0, 2000.0, (180, 360)).astype(np.float32)  # south to north


def _write_tif(path, cells_south_to_north, tie=(0.0, 0.0, 0.0, -180.0, 90.0, 0.0), raster=1):
    keys = (1, 1, 1, 3, 1024, 0, 1, 2, 1025, 0, 1, raster, 2048, 0, 1, 4326)
    tifffile.imwrite(
        path,
        np.ascontiguousarray(cells_south_to_north[::-1]),
        tile=(16, 16),
        extratags=[
            (33550, "d", 3, (1.0, 1.0, 0.0)),
            (33922, "d", 6, tie),
            (34735, "H", len(keys), keys),
            (42113, "s", 0, "-99999"),
        ],
    )


def _write_nc(path, cells_south_to_north):
    with netCDF4.Dataset(path, "w") as ds:
        ds.createDimension("lat", 180)
        ds.createDimension("lon", 360)
        ds.createVariable("lat", "f8", ("lat",))[:] = np.arange(180) - 89.5
        ds.createVariable("lon", "f8", ("lon",))[:] = np.arange(360) - 179.5
        ds.createVariable("z", "f4", ("lat", "lon"))[:] = cells_south_to_north


def test_geotiff_loads_as_the_netcdf_of_the_same_grid(tmp_path, one_degree):
    _write_tif(tmp_path / "e.tif", one_degree)
    _write_nc(tmp_path / "e.nc", one_degree)
    from_tif = etopo.load(tmp_path / "e.tif")
    assert from_tif.shape == (181, 360)
    np.testing.assert_array_equal(from_tif, etopo.load(tmp_path / "e.nc"))


def test_geotiff_with_another_corner_or_point_cells_is_refused(tmp_path, one_degree):
    _write_tif(tmp_path / "shifted.tif", one_degree, tie=(0.0, 0.0, 0.0, -179.5, 89.5, 0.0))
    with pytest.raises(ValueError, match="tie point"):
        etopo.load(tmp_path / "shifted.tif")
    _write_tif(tmp_path / "points.tif", one_degree, raster=2)
    with pytest.raises(ValueError, match="pixel-is-area"):
        etopo.load(tmp_path / "points.tif")


def test_geotiff_nodata_is_refused(tmp_path, one_degree):
    one_degree[3, 4] = -99999.0
    _write_tif(tmp_path / "hole.tif", one_degree)
    with pytest.raises(ValueError, match="1 missing"):
        etopo.load(tmp_path / "hole.tif")
