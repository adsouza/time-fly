# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.4.6", "pytest", "zstandard==0.25.0"]
# ///
"""Checks for the shopping street bake: joining runs, cutting them, known squares and the table."""

import struct
import sys
from pathlib import Path

import pytest

np = pytest.importorskip("numpy")
zstandard = pytest.importorskip("zstandard")

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bake_shop_streets as bake  # noqa: E402

METRE = 1 / bake.METRES


def runs(*ends):
    """Runs near 0° N 10° E from their ends in metres."""
    return np.array(ends) * METRE + np.array([10.0, 0.0, 10.0, 0.0])


def metres(ends):
    return np.round((np.array(ends) - np.array([10.0, 0.0, 10.0, 0.0])) / METRE).astype(int).tolist()


def test_runs_that_go_straight_on_join():
    line = runs([100, 0, 200, 1], [0, 0, 100, 0], [200, 1, 200, 90])
    assert sorted(metres(bake._joined(line))) == [[0, 0, 200, 1], [200, 1, 200, 90]]


def test_a_run_follows_its_street_round_a_bend():
    # Each piece turns by 8°, little enough to join; the whole curve is no straight line.
    turn = np.radians(8.0) * np.arange(6)
    points = np.concatenate([[[0, 0]], np.cumsum(20 * np.stack([np.cos(turn), np.sin(turn)], 1), 0)])
    joined = bake._joined(runs(*np.concatenate([points[:-1], points[1:]], 1)))
    assert 1 < len(joined) < 6
    for x0, y0, x1, y1 in metres(joined):
        between = points[(points[:, 0] > x0 + 1) & (points[:, 0] < x1 - 1)]
        off = (between[:, 0] - x0) * (y1 - y0) - (between[:, 1] - y0) * (x1 - x0)
        assert (np.abs(off) / np.hypot(x1 - x0, y1 - y0) < bake.BEND_M + 1).all()


def test_shops_are_known_where_streets_have_enough():
    streets = {(x, y): 1000.0 for x in range(9) for y in range(9)}
    shops = {(x, y): 100.0 for x in range(3) for y in range(9)}
    far = np.array([[50.0, 50.0, 1e6]])
    known = bake._known(shops, streets, far, np.array([False]))
    assert (1, 4) in known
    assert not any(x > 4 for x, _ in known)


def test_a_city_with_few_shops_for_its_people_is_not_known():
    # Two cities of a million, one with 5,000 shops and one with 1,000.
    cities = np.array([[0.45, 0.45, 1e6], [0.45, 5.45, 1e6]])
    enough = bake._well_mapped(cities, {(4, 4): 5000, (54, 4): 1000})
    assert enough.tolist() == [True, False]
    lined = {(4, 4): 1000.0, (54, 4): 1000.0}
    assert bake._known(lined, lined, cities, enough) == [(4, 4)]


def test_the_table_holds_long_runs_in_pieces():
    south = np.array([[-0.013, -0.031, -0.013, -0.006], [0.0101, 0.0052, 0.0103, 0.0052]])
    table = bake._packed(bake._cut(south), [(-1, -1), (0, 0)])
    assert table[:4] == b"TSS1"
    body = zstandard.ZstdDecompressor().decompress(table[4:])
    assert struct.unpack_from("<I4h", body) == (2, -1, -1, 0, 0)
    cells = [
        struct.unpack_from("<hhH", body, 16 + 6 * k) for k in range(struct.unpack_from("<I", body, 12)[0])
    ]
    assert sum(n for *_, n in cells) == 4
    planes = np.frombuffer(body, np.uint8, offset=16 + 6 * len(cells)).reshape(6, 4)
    ends = []
    for (x, y), row in zip([c[:2] for c in cells for _ in range(c[2])], planes.T):
        bits = int.from_bytes(row.tobytes(), "little")
        lat, lon, up, east = (bits >> 12 * k & 0xFFF for k in range(4))
        up, east = ((v ^ 0x800) - 0x800 for v in (up, east))
        at = np.array([x * bake.CELL + lon * bake.UNIT, y * bake.CELL + lat * bake.UNIT])
        ends.append([*at, *(at + np.array([east, up]) * bake.UNIT)])
    ends = np.array(sorted(ends, key=lambda e: e[1]))
    assert np.abs(ends[0, :2] - south[0, :2]).max() < 1.5 * bake.UNIT
    assert np.abs(ends[2, 2:] - south[0, 2:]).max() < 2.5 * bake.UNIT
    assert np.abs(ends[3] - south[1]).max() < 1.5 * bake.UNIT


def test_a_run_too_long_for_the_table_is_refused():
    with pytest.raises(ValueError):
        bake._packed(np.array([[0.0, 0.0, 0.012, 0.0]]), [])
