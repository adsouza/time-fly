"""Reservoir shores (M6 Task 20): water at the table level, signed distances, the file."""

import json
import struct

import numpy as np
import pytest
import tifffile
import zstandard

from timefly_bake import reservoirshores as rs


def test_water_is_the_level_less_specks():
    dem = np.full((40, 40), 200.0, dtype=np.float32)
    dem[:, :20] = 171.0  # the lake
    dem[5, 30] = 171.0  # a flat patch of desert at the level
    dem[30, 10] = 180.0  # a rock in the bay
    water = rs.water_mask(dem, 171.0)
    assert water[:, :19].all()
    assert not water[:, 21:].any()


def test_distances_are_signed_and_metric():
    water = np.zeros((60, 60), dtype=bool)
    water[:, :30] = True
    d = rs.signed_distance(water, 0.0)
    cell = np.radians(rs.CELL_DEG) * rs.EARTH_RADIUS_M
    # A cell beside the shore stands half a cell from it; ten cells on, ten and a half.
    assert d[30, 30] == pytest.approx(0.5 * cell, rel=1e-6)
    assert d[30, 29] == pytest.approx(-0.5 * cell, rel=1e-6)
    assert d[30, 40] == pytest.approx(10.5 * cell, rel=1e-6)
    assert d[30, 0] == pytest.approx(-29.5 * cell, rel=1e-6)


def _tile(path, lat, lon, value_at):
    rows = np.arange(3600)[:, None]
    cols = np.arange(3600)[None, :]
    dem = value_at(lat + 1 - rows / 3600.0, lon + cols / 3600.0).astype(np.float32)
    tifffile.imwrite(path / rs.tile_name(lat, lon), dem)


def test_a_box_across_two_tiles_bakes(tmp_path):
    # Water west of 10.0 E at level 50, land east of it; the box straddles the tiles.
    def value_at(lat, lon):
        return np.where(lon + 0 * lat < 10.0, 50.0, 60.0)

    _tile(tmp_path, 45, 9, value_at)
    _tile(tmp_path, 45, 10, value_at)
    box = [9.99, 45.5, 10.01, 45.51]
    dem = rs.read_box(tmp_path, box)
    assert dem.shape == (37, 73)
    assert (dem[:, :36] == 50.0).all() and (dem[:, 36:] == 60.0).all()
    table = {
        "reservoirs": [
            {
                "gdw_id": 1,
                "name": "A",
                "fill_year": 1950,
                "level_m": 50.0,
                "fill_source": "-",
                "level_source": "-",
                "shores": [{"id": "a", "box": box}],
            }
        ]
    }
    (tmp_path / "t.json").write_text(json.dumps(table))
    out = tmp_path / "s.bin"
    rs.bake_reservoir_shores(tmp_path, out, tmp_path / "t.json")
    b = out.read_bytes()
    assert b[:4] == b"TFR1" and struct.unpack_from("<I", b, 4)[0] == 1
    assert b[8] == 1 and b[9:10] == b"a"
    west, south, cell = struct.unpack_from("<ddd", b, 10)
    assert (west, south) == (9.99, 45.5) and cell == rs.CELL_DEG
    cols, rows, n = struct.unpack_from("<III", b, 34)
    steps = np.frombuffer(
        zstandard.ZstdDecompressor().decompress(b[46 : 46 + n]), dtype=np.int8
    ).reshape(rows, cols)
    assert (steps[:, :36] < 0).all() and (steps[:, 36:] > 0).all()


def test_a_box_off_whole_arcseconds_is_refused(tmp_path):
    with pytest.raises(ValueError):
        rs.read_box(tmp_path, [9.99001, 45.5, 10.01, 45.51])


def test_an_outline_box_takes_its_water_from_the_rings():
    # A square lake from 10.0 to 10.01 E, 45.5 to 45.51 N; a box over its eastern shore on
    # points 3 arc-seconds apart.
    ring = np.array([[10.0, 45.5], [10.01, 45.5], [10.01, 45.51], [10.0, 45.51], [10.0, 45.5]])
    box = [10.005, 45.5025, 10.0175, 45.5075]
    water = rs.outline_mask(box, 3, [[ring]])
    assert water.shape == (7, 16)
    # Columns 0..5 lie at 10.005..10.00917 E (inside), 6 on 10.01 E (the edge, outside).
    assert water[:, :6].all() and not water[:, 6:].any()
    d = rs.signed_distance(water, 45.5, 3 / 3600.0)
    assert (d[:, :6] < 0).all() and (d[:, 6:] > 0).all()


def test_an_outline_box_off_its_grid_is_refused():
    with pytest.raises(ValueError):
        rs.outline_mask([10.0, 45.5, 10.0101, 45.51], 3, [])


def test_below_a_wall_the_outline_is_dry_and_gorges_widen():
    # A lake north of 45.5 N, a one-cell gorge down to a wall at 45.5 N (yaw 270: the
    # reservoir to the north), and the outline running on 300 m below the wall.
    box = [10.0, 45.49, 10.02, 45.52]
    lake = np.array([[10.0, 45.505], [10.02, 45.505], [10.02, 45.52], [10.0, 45.52], [10.0, 45.505]])
    gorge = np.array(
        [[10.0095, 45.497], [10.0105, 45.497], [10.0105, 45.506], [10.0095, 45.506], [10.0095, 45.497]]
    )
    water = rs.outline_water(box, 3, [[lake], [gorge]], None, 100.0, [45.5, 10.01, 270.0, 200.0])
    rows = water.shape[0]
    lat = lambda j: 45.49 + j * 3 / 3600.0  # noqa: E731
    above = [j for j in range(rows) if 45.5015 < lat(j) < 45.504]
    below = [j for j in range(rows) if lat(j) < 45.4995]
    # The gorge is one cell wide; widened, it holds at least three cells on each row above.
    assert all(water[j].sum() >= 3 for j in above)
    assert not water[below].any()


def test_only_water_joined_to_the_wall_is_kept():
    # The lake north of a wall at 45.5 N, and a pond 1 km east of it that does not touch it.
    box = [10.0, 45.49, 10.04, 45.52]
    lake = np.array([[10.0, 45.5005], [10.02, 45.5005], [10.02, 45.52], [10.0, 45.52], [10.0, 45.5005]])
    pond = np.array([[10.03, 45.505], [10.035, 45.505], [10.035, 45.51], [10.03, 45.51], [10.03, 45.505]])
    water = rs.outline_water(box, 3, [[lake], [pond]], None, 100.0, [45.5, 10.01, 270.0, 500.0])
    lons = 10.0 + np.arange(water.shape[1]) * 3 / 3600.0
    assert water[:, lons < 10.02].any()
    assert not water[:, lons > 10.025].any()
