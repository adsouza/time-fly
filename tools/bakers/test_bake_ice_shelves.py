"""Checks the ice-shelf bake on a made-up bay whose front draws back."""

import struct

import numpy as np
import pytest
import zstandard

import bake_ice_shelves as bake

# A bay 40 km wide and 40 km deep, open northward in the projection, its head at y = 0.
WIDE, DEEP = 40_000.0, 40_000.0
MIDDLE = (-68.0, -64.0)


@pytest.fixture
def bay(monkeypatch):
    """Fronts across the bay 30 km out in 1950, 20 km out in 1990, and the bay's head since 2008;
    the front of 1950 stops 3 km short of the coast."""
    x, y = bake.to_metres(*MIDDLE)
    at = lambda *points: np.array([(x + a, y + b) for a, b in points])
    w = WIDE / 2
    half = 60_000.0
    lines = [
        (22010, 2001, at((-half, 30_000), (-w, 30_000), (-w, -10_000))),
        (22010, 2001, at((w, -10_000), (w, 30_000), (half, 30_000))),
        (bake.FRONT, 2008, at((-w, -10_000), (w, -10_000))),
        (bake.FRONT, 1950, at((-w, 20_000), (w - 3_000, 20_000))),
        (bake.FRONT, 1990, at((-w, 10_000), (w, 10_000))),
    ]
    shelf = (*MIDDLE, half, 8_000.0, (), [(bake.BEFORE, (1950,)), (1990.0, (1990,)), (1995.0, (1990,))])
    monkeypatch.setattr(bake, "SHELVES", {"bay": shelf})
    return lines


def _year(tiles, east, north):
    from pyproj import Transformer

    x, y = bake.to_metres(*MIDDLE)
    back = Transformer.from_crs(3031, 4326, always_xy=True)
    lon, lat = back.transform(x + east, y + north)
    south, west = int(np.floor(lat)), int(np.floor(lon))
    row, col = int((lat - south) * bake.CELLS), int((lon - west) * bake.CELLS)
    level = int(tiles[south, west][row, col]) if (south, west) in tiles else 0
    return bake.FIRST_YEAR + (level - 1) * bake.YEAR_STEP


def test_ice_goes_as_the_front_passes(bay):
    tiles, areas = bake.bake(bay)
    (before, first), (_, second), (_, held) = areas["bay"]
    assert before == bake.BEFORE
    assert first == pytest.approx(40 * 30, rel=0.06)
    assert second == held == pytest.approx(40 * 20, rel=0.06)
    # Half way between two fronts at half way between their years; gone at the head by 2008.
    assert _year(tiles, 0, 15_000) == pytest.approx(1965, abs=4)
    assert _year(tiles, 0, 10_500) == pytest.approx(1988, abs=4)
    assert 1995 <= _year(tiles, 0, 5_000) < 2001.5
    assert _year(tiles, 0, -9_000) == pytest.approx(bake.LAST, abs=2)
    # Behind the last front ice may have gone since, as far as the shelf's own reach.
    assert _year(tiles, 0, -14_000) == pytest.approx(bake.LAST, abs=1)
    assert _year(tiles, 0, -22_000) < bake.FIRST_YEAR
    # Out to sea no ice stood even before the surveys.
    assert _year(tiles, 0, 22_500) < bake.BEFORE
    assert _year(tiles, 0, 40_000) < bake.FIRST_YEAR


def test_years_fit_a_byte():
    assert bake.levels(np.array([0.0, 1929.9, 1930.0, 1940.0, 2008.0])).tolist() == [
        0, 0, 1, 32, 245,
    ]


def test_geopackage_lines_are_read():
    line = struct.pack("<BII4d", 1, 2, 2, 1.0, 2.0, 3.0, 4.0)
    head = b"GP\0" + bytes([1]) + struct.pack("<i", 3031)
    lines, _ = bake._points(head + struct.pack("<BII", 1, 5, 2) + line + line)
    assert [part.tolist() for part in lines] == [[[1.0, 2.0], [3.0, 4.0]]] * 2


def test_the_file_reads_back(tmp_path):
    cells = np.zeros((bake.CELLS, bake.CELLS), "u1")
    cells[3, 5] = 9
    bake.write({(-65, -61): cells}, tmp_path / "s.bin")
    raw = (tmp_path / "s.bin").read_bytes()
    assert struct.unpack_from("<4sIIhhI", raw) == (b"TFS2", 30, 1, -65, -61, len(raw) - 20)
    assert zstandard.ZstdDecompressor().decompress(raw[20:]) == cells.tobytes()
