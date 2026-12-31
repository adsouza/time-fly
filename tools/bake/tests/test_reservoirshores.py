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


def test_a_northern_tile_gives_each_arcsecond_its_nearest_column(tmp_path):
    # North of 50 degrees a row holds 2400 pixels, 1.5 arc-seconds apart.
    tile = np.broadcast_to(np.arange(2400, dtype=np.float32), (3600, 2400))
    tifffile.imwrite(tmp_path / rs.tile_name(53, -65), tile)
    dem = rs.read_box(tmp_path, [-65.0, 53.5, -65.0 + 12 / 3600, 53.5 + 1 / 3600])
    assert dem.shape == (2, 13)
    off = np.abs(dem[0] * 1.5 - np.arange(13))
    assert off.max() <= 0.75


def test_a_box_can_keep_every_few_arcseconds(tmp_path):
    def value_at(lat, lon):
        return np.where(lon + 0 * lat < 10.5, 50.0, 60.0)

    _tile(tmp_path, 45, 10, value_at)
    shore = {"id": "a", "box": [10.49, 45.5, 10.51, 45.51], "cell_arcsec": 6}
    reservoir = {"gdw_id": 1, "name": "A", "fill_year": 1950, "level_m": 50.0}
    reservoir |= {"fill_source": "-", "level_source": "-"}
    table = {"reservoirs": [{**reservoir, "shores": [shore]}]}
    (tmp_path / "t.json").write_text(json.dumps(table))
    rs.bake_reservoir_shores(tmp_path, tmp_path / "s.bin", tmp_path / "t.json")
    b = (tmp_path / "s.bin").read_bytes()
    assert struct.unpack_from("<d", b, 26)[0] == pytest.approx(6 * rs.CELL_DEG)
    cols, rows, n = struct.unpack_from("<III", b, 34)
    assert (cols, rows) == (13, 7)
    steps = np.frombuffer(
        zstandard.ZstdDecompressor().decompress(b[46 : 46 + n]), dtype=np.int8
    ).reshape(rows, cols)
    assert (steps[:, :6] < 0).all() and (steps[:, 6:] > 0).all()


def test_a_box_off_whole_arcseconds_is_refused(tmp_path):
    with pytest.raises(ValueError):
        rs.read_box(tmp_path, [9.99001, 45.5, 10.01, 45.51])


def test_a_box_can_mask_its_water_at_its_own_level(tmp_path):
    # The survey holds the water at 48 inside the box, not the table's 50 (Three Gorges: 155
    # behind the dam, 157.5 over the outline).
    def value_at(lat, lon):
        return np.where(lon + 0 * lat < 10.5, 48.0, 60.0)

    _tile(tmp_path, 45, 10, value_at)
    shore = {"id": "a", "box": [10.49, 45.5, 10.51, 45.51]}
    table = {
        "reservoirs": [
            {
                "gdw_id": 1,
                "name": "A",
                "fill_year": 1950,
                "level_m": 50.0,
                "fill_source": "-",
                "level_source": "-",
                "shores": [shore],
            }
        ]
    }
    (tmp_path / "t.json").write_text(json.dumps(table))
    with pytest.raises(ValueError, match="water share"):
        rs.bake_reservoir_shores(tmp_path, tmp_path / "s.bin", tmp_path / "t.json")
    shore["mask_level_m"] = 48.0
    (tmp_path / "t.json").write_text(json.dumps(table))
    summary = rs.bake_reservoir_shores(
        tmp_path, tmp_path / "s.bin", tmp_path / "t.json"
    )
    assert 0.4 < summary["a"]["water"] < 0.6


def test_mapped_basin_preserves_island_and_grid_orientation():
    outer = [[1, 0], [7, 0], [7, 5], [1, 5], [1, 0]]
    island = [[2, 1], [4, 1], [4, 3], [2, 3], [2, 1]]
    mask = rs.outline_mask({"rings": [outer, island]}, [0, 0, 8, 8], 1.0)
    assert mask.shape == (9, 9)
    assert mask[4, 5] and not mask[2, 3] and not mask[7, 5]
