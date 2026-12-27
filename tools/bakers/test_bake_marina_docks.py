"""The docks of marinas outside the surveyed cities."""

import json

import bake_marina_docks as docks
import numpy as np
import pytest
import shapely as sh
import zstandard


def _pier(x, y, length):
    return sh.LineString([(x, y), (x, y + length)])


def test_a_frame_holds_merged_docks_and_then_outlines():
    piers = [
        _pier(5.0, 50.0, 0.001),
        sh.LineString([(4.999, 50.0005), (5.001, 50.0005)]),
    ]
    rows = docks.records(piers, [sh.box(4.99, 49.99, 5.01, 50.01)])
    assert [r[9] for r in rows] == [docks.DOCK, docks.MARINA]
    assert [r[0] for r in rows] == [0, 1]
    [[ring]] = rows[0][5]
    # Two crossing walkways, each 4 m wide.
    assert len(ring) == 12
    assert docks.records([], [sh.box(0, 0, 1, 1)]) == []


def test_piers_share_a_frame_by_square_and_near_squares_follow():
    at = [(0.01, 0.01), (0.02, 0.02), (0.11, 0.01), (90.01, 0.01), (0.01, 0.11)]
    order = docks.cells(np.array([_pier(x, y, 0.001) for x, y in at]))
    assert sorted(map(len, order)) == [1, 1, 1, 2]
    places = {i: n for n, cell in enumerate(order) for i in cell}
    assert places[3] in (0, 3), "the far square lies at an end"


def _coast():
    return docks.Coast((docks.HYDROLOGY / "coast_mask.bin").read_bytes())


def test_the_coast_is_the_games():
    lon, lat = np.array([[2.35, 48.85], [-40.0, 30.0], [7.12, 43.58]]).T
    paris, atlantic, antibes = _coast().land_m(lon, lat)
    assert paris > 2_000 and atlantic < -2_000
    assert 0 < antibes < 1_500


def test_a_harbour_on_the_drawn_land_moves_whole_to_near_water():
    coast = _coast()
    # Port Vauban at Antibes, whose basin lies inland of the game's shore.
    pier = _pier(7.1250, 43.5860, 0.002)
    move = docks.afloat(coast, [pier], [])
    east, north = move * docks.M_PER_DEG * [np.cos(np.radians(43.586)), 1]
    assert np.hypot(east, north) <= docks.REACH_M + 1
    at = sh.get_coordinates(pier) + move
    assert (coast.land_m(*at.T) < -docks.CLEAR_M).all()
    # It keeps clear of the marina already there.
    there = sh.LineString(at).buffer(1e-4)
    other = docks.afloat(coast, [pier], [there])
    assert not sh.LineString(sh.get_coordinates(pier) + other).intersects(there)
    # In the sea, and far from it, docks stay as they are.
    assert docks.afloat(coast, [_pier(-40.0, 30.0, 0.002)], []) is None
    assert docks.afloat(coast, [_pier(2.35, 48.85, 0.002)], []) is None


def test_marinas_that_share_a_pier_move_together():
    groups = docks._groups({0: [5], 1: [5, 7], 2: [7], 3: [9]})
    assert [list(g) for g in groups] == [[0, 1, 2], [3]]


def test_the_shipped_frames_lie_outside_the_cities_and_match_the_index():
    index = json.loads((docks.MODERN / "index.json").read_text())
    count = len(json.loads((docks.MODERN / "audit.json").read_text())["sites"])
    assert len(index) > 5_000 > count
    frames = docks.surveyed_frames(len(index))
    assert len(frames) == len(index)
    for i in range(count, len(index), 97):
        rows = json.loads(zstandard.decompress(frames[i]))
        forms = {r[9] for r in rows}
        assert forms == {docks.DOCK, docks.MARINA}, i
        west, south, east, north = index[i][:4]
        assert min(r[3] for r in rows) >= west and max(r[4] for r in rows) <= north
        assert (east - west) * 1e-7 < 1 and (north - south) * 1e-7 < 1


@pytest.mark.parametrize("name, lon, lat", [("Sausalito", -122.48, 37.86)])
def test_a_known_harbour_is_there(name, lon, lat):
    index = json.loads((docks.MODERN / "index.json").read_text())
    x, y = lon * 1e7, lat * 1e7
    near = 200_000
    assert any(
        w - near <= x <= e + near and s - near <= y <= n + near
        for w, s, e, n, *_ in index
    ), name
