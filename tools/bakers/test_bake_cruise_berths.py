"""How the berths of a cruise port are laid beside the shore and the piers."""

import bake_cruise_berths as cruise
import numpy as np
import pytest
import shapely as sh

LAT, LON = 25.0, -80.0
CELL = 20 / cruise.M_PER_DEG
EAST_M = cruise.M_PER_DEG * np.cos(np.radians(LAT))
PORT = {
    "name": "Port",
    "at": [LAT, LON],
    "berths": 2,
    "ship": "giant",
    "from": 1980,
    "until": None,
}


def shore():
    """Land south of the middle and sea north of it."""
    north = (np.arange(400) - 200) * CELL * cruise.M_PER_DEG
    return LON - 200 * CELL, LAT - 200 * CELL, CELL, np.repeat(-north[:, None], 400, axis=1)


def place(*bounds):
    """A box with these bounds in metres."""
    metre = [EAST_M, cruise.M_PER_DEG]
    return sh.transform(sh.box(*bounds), lambda q: q / metre + [LON, LAT])


def laid(port=PORT, piers=(), docks=()):
    return cruise.lay((port, shore(), list(piers), list(docks)))


def metres(row):
    lat, lon = row["at"]
    return (lon - LON) * EAST_M, (lat - LAT) * cruise.M_PER_DEG


def test_ships_lie_along_the_shore_with_open_water_beside_them():
    first, second = laid()
    for row in (first, second):
        assert min(row["out"], 360 - row["out"]) < 1
        assert row["way"] == "back" and row["reach"] <= cruise.BAND_M
        assert row["from"] == 1980 and row["ship"] == "giant"
        assert 0 <= metres(row)[1] <= 25
    assert abs(metres(first)[0] - metres(second)[0]) >= 362


def test_a_pier_draws_a_ship_out_from_the_shore():
    row, *_ = laid(PORT | {"berths": 1}, [place(-15, -20, 15, 400)])
    assert row["out"] in (90.0, 270.0)
    # Its causeway leads on past the pier's landward end.
    assert row["way"] in ("ahead", "astern") and row["reach"] < 60


def test_a_container_dock_keeps_its_water():
    dock = place(-600, -300, 600, 90)
    for row in laid(docks=[dock]):
        east, north = metres(row)
        assert abs(east) > 600 or north > 90


def test_a_port_off_the_fine_shores_has_none():
    assert cruise.lay((PORT, None, [], [])) is None


@pytest.mark.parametrize("rows,cols", [((0, 1), (0, 1)), ((-2, 2), (-1, 3)), ((-5, 5), (0, 1))])
def test_the_sum_over_every_block(rows, cols):
    grid = np.random.default_rng(3).random((12, 9)) < 0.4
    got = cruise.over(cruise.sums(grid), rows, cols)
    for i in range(12):
        for k in range(9):
            top, bottom, left, right = i + rows[0], i + rows[1], k + cols[0], k + cols[1]
            whole = top >= 0 and bottom <= 12 and left >= 0 and right <= 9
            assert got[i, k] == (grid[top:bottom, left:right].sum() if whole else -1)
