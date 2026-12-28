"""The shore boxes of the marinas."""

import numpy as np
import pick_marina_shores as pick
import shapely as sh
from bake_city_shores import ENTRANCE_WIDTH_M, widen_entrances
from bake_islands import open_narrow
from scipy import ndimage

CELL = 3 / 3600


def _bodies(dry):
    return ndimage.label(~dry, structure=np.ones((3, 3)))[1]


def test_a_basins_narrow_entrance_is_widened_and_a_stream_is_not():
    # A raster of 20 m: the sea in the south, a basin joined to it by a gap 40 m wide, and a
    # stream as wide from the sea to a lake a kilometre inland.
    dry = np.ones((120, 200), bool)
    dry[:20] = False
    dry[26:46, 30:60] = False
    dry[20:26, 44:46] = False
    dry[80:110, 130:170] = False
    dry[20:80, 150:152] = False
    narrow = open_narrow(dry, 20, 20, 60, 60)
    assert _bodies(dry) == 1 and _bodies(narrow) == 3
    wide = widen_entrances(dry, narrow, 20, 20)
    assert _bodies(wide) == 2, "the basin joins the sea and the lake doesn't"
    assert (~wide[23, 30:60]).sum() * 20 >= ENTRANCE_WIDTH_M
    assert (wide[:, 100:] == narrow[:, 100:]).all()


def test_near_boxes_join_and_far_ones_stay():
    near = pick.joined([[7.0, 43.0, 7.04, 43.04], [7.03, 43.0, 7.07, 43.04], [9.0, 43.0, 9.04, 43.04]])
    assert near == [[7.0, 43.0, 7.07, 43.04], [9.0, 43.0, 9.04, 43.04]]


def test_a_box_grows_on_every_side_by_whole_cells():
    west, south, east, north = pick.grown([7.0, 60.0, 7.01, 60.01], 2_000)
    assert 0.017 < north - 60.01 < 0.020 and 0.017 < 60.0 - south < 0.020
    assert 0.035 < east - 7.01 < 0.038 and 0.035 < 7.0 - west < 0.038


def test_a_basin_must_join_the_open_sea():
    class Coast:
        """Sea west of 7 degrees, and land up to 2 km from it."""

        def land_m(self, lon, lat):
            return np.clip((lon - 7.0) * 111_195.0, -2_000, 2_000)

    box = [6.98, -0.03, 7.04, 0.03]
    rows, cols = (round((box[i + 2] - box[i]) / CELL) + 1 for i in (1, 0))
    lon = box[0] + np.arange(cols) * CELL
    grid = np.tile(np.where(lon < 7.0, -20, 20), (rows, 1))
    docks = np.array([[7.01, 0.0]])
    assert not pick.reaches_the_sea(Coast(), box, CELL, grid, docks), "it is on dry land"
    basin = (lon > 7.005) & (lon < 7.015)
    grid[30:42, basin] = -10
    assert not pick.reaches_the_sea(Coast(), box, CELL, grid, docks), "it is a pond"
    grid[35:37, lon < 7.01] = -10
    assert pick.reaches_the_sea(Coast(), box, CELL, grid, docks)


def test_a_marina_near_a_boxs_edge_is_not_held_by_it():
    boxes = [[7.0, 0.0, 7.1, 0.1], [7.09, 0.0, 7.2, 0.1]]
    held = pick.well_held(boxes)
    assert held.intersects(sh.Point(7.05, 0.05)) and held.intersects(sh.Point(7.15, 0.05))
    assert not held.intersects(sh.Point(7.05, 0.005))
    assert not held.intersects(sh.Point(7.095, 0.05)), "it is at the edge of both"


def test_a_marina_in_an_island_box_keeps_its_first_box():
    box = [7.0, 0.0, 7.05, 0.05]
    nothing = sh.to_wkb(np.array([], dtype=object))
    assert pick.fitted((box, CELL, nothing, nothing, [[7.02, 0.02]], True)) == box


def test_the_boxes_hold_marinas_that_lay_on_dry_land():
    held = pick.well_held([b for name in pick.DRAWN_SHORES for b in pick.boxes_of(name)])
    # Dubrovnik, Yas Marina, Road Town, Mergellina and Southport.
    for lat, lon in (
        (42.6705, 18.1245),
        (24.4680, 54.6080),
        (18.4245, -64.6165),
        (40.8272, 14.2229),
        (-27.9683, 153.4215),
    ):
        assert held.intersects(sh.Point(lon, lat)), (lat, lon)
