import json

import numpy as np
import pytest
import rasterio
import shapely
from rasterio.transform import from_origin
from rasterio.warp import transform

import open_buildings


@pytest.fixture
def tile(tmp_path, monkeypatch):
    """A 512 m tile near Nairobi at 0.5 m: a 40 m tower, 12 m across, on ground with nothing on it."""
    left, top = 256000, 9858000
    path = tmp_path / "tile.tif"
    bands = np.zeros((3, 1024, 1024), np.float32)
    bands[1:, 200:224, 200:224] = np.array([40, 0.8])[:, None, None]
    bands[1:, :, 1000:] = -99
    profile = dict(driver="GTiff", count=3, width=1024, height=1024, dtype="float32", nodata=-99)
    with rasterio.open(
        path, "w", crs="EPSG:32737", transform=from_origin(left, top, 0.5, 0.5), **profile
    ) as ds:
        ds.write(bands)
        ds.build_overviews([4], rasterio.enums.Resampling.average)
    monkeypatch.setattr(open_buildings, "FILES", f"{tmp_path}/")
    monkeypatch.setattr(open_buildings, "tiles", lambda cache, bbox: ["tile.tif"])

    def place(x, y, half):
        """A square centred `x` metres east and `y` metres south of the corner, in lon/lat."""
        box = shapely.box(left + x - half, top - y - half, left + x + half, top - y + half)
        return shapely.transform(
            box, lambda xy: np.array(transform("EPSG:32737", "EPSG:4326", *xy.T)).T
        )

    return place


def test_survey_reads_each_footprint(tile):
    shapes = np.array(
        [
            tile(106, 106, 6),  # the tower's own footprint
            tile(112, 106, 6),  # half off it, as a mapped outline can be
            tile(300, 300, 6),  # open ground
            tile(106, 106, 0.3),  # smaller than a pixel
            tile(506, 300, 3),  # no data
            tile(900, 300, 6),  # beyond the tile
        ]
    )
    height, weighted, presence = open_buildings.survey(None, None, shapes)
    assert np.allclose(height[:4], [40, 20, 0, 40], atol=4)
    # The pixels with a building in them carry the height.
    assert np.allclose(weighted[[0, 1, 3]], 40, atol=0.5)
    assert np.allclose(presence[:4], [0.8, 0.4, 0, 0.8], atol=0.08)
    assert np.isnan(weighted[2])
    assert np.isnan(height[4:]).all()


def test_tiles_come_from_the_windows_s2_cells(tmp_path, monkeypatch):
    nairobi = (36.777, -1.329, 36.867, -1.239)
    assert open_buildings._cells(nairobi) == ["182f4"]
    near, far = [36.72, -1.36, 36.83, -1.25], [37.5, -1.36, 37.6, -1.25]
    path = tmp_path / f"open-buildings-{open_buildings.YEAR}-182f4.json"
    path.write_text(json.dumps([["near", near], ["far", far]]))
    assert open_buildings.tiles(tmp_path, nairobi) == ["near"]
