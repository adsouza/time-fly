"""Which yards are container docks, and how a quay is laid along the drawn shore."""

import bake_port_quays as ports
import numpy as np
import pytest
import shapely as sh

LAT, LON = 40.0, -74.0
CELL = 20 / ports.M_PER_DEG
EAST_M = ports.M_PER_DEG * np.cos(np.radians(LAT))


class Shore:
    """Land south of the middle, sea north of it, but for a mole that sticks out for 20 m."""

    def grid(self, lon, lat):
        north = (np.arange(400) - 200) * CELL * ports.M_PER_DEG
        land = np.repeat(-north[:, None], 400, axis=1)
        land[200:220, 200] = 50.0
        return LON - 200 * CELL, LAT - 200 * CELL, CELL, land


def yard(*bounds):
    """A yard with these bounds in metres."""
    return sh.transform(sh.box(*bounds), lambda q: q / [EAST_M, ports.M_PER_DEG] + [LON, LAT])


def test_tags_or_a_name_make_a_container_yard():
    assert ports.for_containers({"industrial": "container_terminal"}, "")
    assert ports.for_containers({"industrial": "port", "cargo": "containers"}, "")
    assert ports.for_containers({"industrial": "port"}, "Terminal de contenedores")
    assert ports.for_containers({"industrial": "port"}, "Maher Terminals")
    assert not ports.for_containers({"industrial": "port"}, "Oil dock")
    assert not ports.for_containers({"industrial": "depot"}, "Container depot")
    assert not ports.for_containers({"landuse": "industrial"}, "Maher Terminals")


def test_yards_that_touch_are_one_dock():
    a, b, c = yard(0, -300, 400, 0), yard(430, -300, 800, 0), yard(1200, -300, 1500, 0)
    found = sorted(name for _, name in ports.docks([(a, "A"), (b, "B"), (c, "")]))
    assert found == ["", "A / B"]


def test_a_quay_follows_the_shore_and_looks_out_to_sea():
    site = ports.Site(yard(-900, -300, -100, 0), Shore())
    quay, *others = site.quays()
    row = site.row(quay, "Dock")
    assert others == []
    assert min(row["out"], 360 - row["out"]) <= 3
    assert row["length"] >= 780
    assert 300 <= row["depth"] <= 360
    assert abs(row["at"][0] - LAT) * ports.M_PER_DEG < 30


def test_a_yard_inland_has_no_quay():
    assert ports.Site(yard(-400, -1500, 400, -1000), Shore()).quays() == []


def test_the_edge_lies_past_every_step_of_the_shore():
    shore = np.array([0.0] * 40 + [30.0] + [0.0] * 40 + [90.0] * 10)
    assert ports.longest(shore, np.full(len(shore), True)) == (0, 80, 30.0)


def test_a_dock_gives_its_quays_their_years():
    rows = [{"at": [LAT, LON]}, {"at": [LAT + 0.1, LON]}]
    near = {"name": "Near", "at": [LAT, LON], "within_m": 300, "from": 1969, "until": 2004}
    far = {"name": "Far", "at": [0, 0], "within_m": 300, "from": 1970}
    assert ports.date(rows, [near, far]) == ["Far"]
    assert rows[0]["from"] == 1969 and rows[0]["until"] == 2004
    assert "from" not in rows[1]


@pytest.mark.parametrize("wet_from,depth", [(40, 400), (37, 400), (30, 40)])
def test_the_yard_ends_where_the_ground_is_wet(wet_from, depth):
    wet = np.zeros((30, 60), bool)
    wet[:, wet_from:] = True
    assert ports.yard_depth(wet, np.full(wet.shape, True), 40) == depth


def test_a_marked_terminal_has_its_quay_on_the_wet_side():
    """Whichever end comes first, and no deeper than it says."""

    def place(east, north):
        return [LAT + north / ports.M_PER_DEG, LON + east / EAST_M]

    west, east = place(-900, -10), place(-100, -10)
    for edge in ([west, east], [east, west]):
        [row] = ports.by_hand([{"name": "Pier", "edge": edge, "depth": 200}], Shore())
        assert row["name"] == "Pier"
        assert min(row["out"], 360 - row["out"]) <= 3
        assert row["length"] >= 700
        assert 160 <= row["depth"] <= 200


def test_marked_terminals_lie_side_by_side():
    edges = [
        [[LAT, LON + a / EAST_M], [LAT, LON + b / EAST_M]] for a, b in ((-900, -500), (-500, -100))
    ]
    rows = ports.by_hand(
        [{"name": name, "edge": e} for name, e in zip("AB", edges, strict=True)], Shore()
    )
    assert sorted(row["name"] for row in rows) == ["A", "B"]
