"""Checks how the world's ferries are fitted to a harbour's drawn water."""

import json
import math

import bake_world_ferries as bake
import numpy as np
import pytest

BOX = [10.0, 20.0, 10.02, 20.02]
CELL_M = 5
STOP = 1974
LAUNCH = {
    "id": "harbor-launch",
    "hull": {"length_m": 20.0, "beam_m": 5.6, "draft_m": 1.3},
}
DOUBLE = {
    "id": "shuttle-ferry",
    "hull": {"length_m": 42.0, "beam_m": 12.0, "draft_m": 2.2},
}
SHIP = {
    "id": "ropax-ferry",
    "hull": {"length_m": 120.0, "beam_m": 20.0, "draft_m": 5.0},
}


def _harbour(lines=(("a", "b"),)):
    return {
        "id": "bay",
        "box": BOX,
        "cell_m": CELL_M,
        "feet": {
            "a": ["South Quay", 10.0045, 20.010],
            "b": ["North Quay", 10.0164, 20.010],
            "far": ["Hill", 10.0001, 20.0001],
        },
        "lines": [
            {"network": "line", "every_min": 20, "stops": [STOP], "feet": list(feet)}
            for feet in lines
        ],
        "sources": ["A source"],
    }


@pytest.fixture
def bay(tmp_path):
    """A bay 1,400 m wide with land to its south and north."""
    plane = bake.Plane(_harbour())
    depth = np.full((plane.rows, plane.cols), 60, np.int8)
    depth[:100] = depth[-80:] = -20
    depth.tofile(tmp_path / f"bay-{STOP}.bin")

    def fit(vessel, harbour=None, mapped=(), times=None):
        job = (harbour or _harbour(), STOP)
        return bake._stop_rows(
            tmp_path, mapped, times or {}, {("line", STOP): vessel}, job
        )

    return fit


def _bows(landings):
    plane = bake.Plane(_harbour())
    return {
        row["id"]: [plane.xy(*berth["bow"]) for berth in row["berths"]]
        for row in landings
    }


def test_a_small_boat_lies_at_a_floating_stage_with_a_gangway(bay):
    landings, (route,), unfit = bay(LAUNCH)
    assert unfit == []
    south, north = sorted(landings, key=lambda row: row["id"])
    assert south["berths"][0]["heading_deg"] == pytest.approx(180, abs=10)
    assert north["berths"][0]["heading_deg"] % 355 == pytest.approx(0, abs=10)
    assert [len(south[k]) for k in ("barges", "gangways")] == [1, 1]
    assert "slip" not in south["berths"][0]
    ((bow,),) = [_bows(landings)["bay-a-1974"]]
    # The barge between the bow and the shore, 500 m up the grid.
    assert 505 <= bow[1] <= 540
    assert route["double_ended"] is False and route["headway_s"] == 1200
    assert route["era"] == ["1971 CE", "1977 CE"]
    assert [c["landing"] for c in route["calls"]] == ["bay-a-1974", "bay-b-1974"]


def test_a_double_ender_has_a_slip_and_a_ship_a_bridge(bay):
    (south, _), (route,), _ = bay(DOUBLE)
    slip = south["berths"][0]["slip"]
    assert south["id"] == "bay-a-1974-slip" and south["barges"] == []
    assert slip["clear_m"] == 15.2 and slip["racks_m"] == 26.0
    assert route["double_ended"] is True
    (south, _), (route,), _ = bay(SHIP)
    assert south["id"] == "bay-a-1974-bridge"
    assert south["berths"][0]["slip"]["racks_m"] == 34.0
    assert route["double_ended"] is False


def test_boats_of_two_lines_lie_side_by_side(bay):
    landings, routes, _ = bay(LAUNCH, _harbour([("a", "b"), ("b", "a")]))
    assert len(routes) == 2 and len(landings) == 2
    a, b = _bows(landings)["bay-a-1974"]
    assert math.dist(a, b) == pytest.approx(bake.Boat(LAUNCH).wide, abs=0.1)


def test_a_landing_keeps_off_a_mapped_pier(bay):
    middle = bake.Plane(_harbour()).xy(10.0045, 20.010)[0]
    pier = np.array([[-12, 480], [12, 480], [12, 700], [-12, 700]], float)
    pier[:, 0] += middle
    landings, _, _ = bay(LAUNCH, mapped=[("bay", 1900, 2000, pier)])
    ((bow,),) = [_bows(landings)["bay-a-1974"]]
    assert abs(bow[0] - middle) > 12 + LAUNCH["hull"]["beam_m"] / 2
    # One long gone is in nobody's way.
    landings, _, _ = bay(LAUNCH, mapped=[("bay", 1800, 1900, pier)])
    ((bow,),) = [_bows(landings)["bay-a-1974"]]
    assert abs(bow[0] - middle) < 10


def test_what_does_not_fit_is_told(bay):
    _landings, routes, unfit = bay(LAUNCH, _harbour([("a", "far")]))
    assert routes == [] and unfit == ["bay 1974: no room for 1 boats at far"]


def test_times_are_kept(bay):
    times = {"bay-a-b-line-1974": (30, 40)}
    _, (route,), _ = bay(LAUNCH, times=times)
    assert (route["start_s"], route["layover_s"]) == (30, 40)


def test_the_table_and_the_baked_rows_agree():
    harbours = json.loads(bake.TABLE.read_text())["harbours"]
    baked = json.loads(bake.OUT.read_text())
    assert len({h["id"] for h in harbours}) == len(harbours)
    vessels = bake._vessels(harbours)
    want = set()
    for h in harbours:
        plane = bake.Plane(h)
        used = {foot for line in h["lines"] for foot in line["feet"]}
        assert used == set(h["feet"]), h["id"]
        assert all(plane.holds(*at) for _, *at in h["feet"].values()), h["id"]
        for line in h["lines"]:
            for stop in line["stops"]:
                assert (line["network"], stop) in vessels, h["id"]
                feet = "-".join(line["feet"])
                want.add(f"{h['id']}-{feet}-{line['network']}-{stop}")
    assert {r["id"] for r in baked["routes"]} == want
