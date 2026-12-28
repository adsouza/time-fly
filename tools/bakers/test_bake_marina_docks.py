"""The docks of marinas outside the surveyed cities."""

import json

import bake_marina_docks as docks
import bake_marinas as marinas
import numpy as np
import pytest
import shapely as sh
import zstandard


def _pier(x, y, length):
    return sh.LineString([(x, y), (x, y + length)])


NORTH = np.array([0.0, 1.0])
NOWHERE = sh.Polygon()


def _harbour(piers, outlines, years=(1974, 2027), land=(), breakwaters=()):
    return piers, outlines, NORTH, years, land, (), breakwaters, NOWHERE


def _metres(*box):
    return sh.box(*np.array(box) / docks.M_PER_DEG)


def test_a_frame_holds_merged_docks_then_their_corners_and_outlines():
    piers = [
        _pier(5.0, 50.0, 0.001),
        sh.LineString([(4.999, 50.0005), (5.001, 50.0005)]),
    ]
    rows = docks.records(
        [_harbour(piers, [sh.box(4.99, 49.99, 5.01, 50.01)])]
    )
    assert [r[9] for r in rows] == [docks.DOCK, docks.GROUP, docks.MARINA]
    assert [r[0] for r in rows] == [0, 1, 2]
    assert {(r[1], r[2]) for r in rows} == {(1974, 2027)}
    [[ring]] = rows[0][5]
    # Two crossing walkways, each 4 m wide.
    assert len(ring) == 12
    assert docks.records([_harbour([], [sh.box(0, 0, 1, 1)])]) == []


def test_a_row_of_docks_is_joined_at_its_landward_ends():
    # Five fingers 20 m apart, 80 m long, and one more 400 m off.
    east = 20 / docks.M_PER_DEG
    piers = [_pier(i * east, 0.0, 80 / docks.M_PER_DEG) for i in (0, 1, 2, 3, 4, 25)]
    rows = docks.records([_harbour(piers, [])])
    assert [r[9] for r in rows] == [docks.DOCK] * 2 + [docks.GROUP] * 2
    walkways, groups = docks.links([docks._polygon(p) for p in piers], NORTH)
    assert sorted(map(sorted, groups)) == [[0, 1, 2, 3, 4], [5]]
    assert len(walkways) == 4
    for walkway in walkways:
        assert walkway.centroid.y * docks.M_PER_DEG > 70, "it lies at the land's side"


def test_docks_by_a_mapped_quay_are_joined_to_it_and_not_to_each_other():
    # A basin behind a quay in the north, with a mole 20 m wide round its east and south.
    land = [
        _metres(-500, 200, 500, 700),
        _metres(200, -100, 220, 210),
        _metres(0, -100, 220, -80),
    ]
    metre = 1 / docks.M_PER_DEG
    by_quay, on_mole, adrift = (
        _pier(x * metre, y * metre, 60 * metre) for x, y in ((50, 120), (190, 0), (-100, 0))
    )
    piers = [by_quay, on_mole, adrift]
    rows = docks.records([_harbour(piers, [], (1974, docks.YEAR), land)])
    forms = [r[9] for r in rows]
    assert forms == [docks.WALL, *[docks.DOCK] * (forms.count(docks.DOCK)), docks.GROUP, docks.GROUP]
    # The mole outlasts the docks, which a surveyed city's own frame has at the Present.
    assert {(r[9], r[2]) for r in rows} == {
        (docks.WALL, docks.YEAR + 1),
        (docks.DOCK, docks.YEAR),
        (docks.GROUP, docks.YEAR),
    }
    wide, [mole] = docks.walls(piers, land, [], [], NOWHERE)
    assert wide.intersects(by_quay.buffer(25 * metre)) and not wide.intersects(on_mole)
    assert 9_000 < mole.area * docks.M_PER_DEG**2 < 12_000, "with its root in the quay"
    walkways, joined = docks.ashore([docks._polygon(p) for p in piers], [wide, mole])
    assert joined == [0, 1] and len(walkways) == 2


def test_a_row_of_docks_without_a_marina_makes_a_harbour():
    metre = 1 / docks.M_PER_DEG

    def row(count, length, west, lat=0.0):
        return [_pier((west + 30 * i) * metre, lat, length * metre) for i in range(count)]

    harbour, few = row(6, 80, 0), row(3, 80, 1_000)
    gardens = row(12, 10, 2_000)
    quays = [sh.buffer(p, 15 * metre) for p in row(6, 150, 4_000)]
    marked = row(6, 80, 6_000)
    marina = sh.convex_hull(sh.union_all(marked))
    piers = np.array([*harbour, *few, *gardens, *quays, *marked], dtype=object)
    [outline] = marinas.unmarked(piers, np.array([marina]))
    assert outline.covers(sh.union_all(harbour))
    assert outline.area * docks.M_PER_DEG**2 < 220 * 150
    # It is as large by the pole, where a degree of longitude is short.
    north = [_pier(x * metre / 0.5, 60.0, 80 * metre) for x in range(0, 180, 30)]
    [outline] = marinas.unmarked(np.array(north), np.array([marina]))
    assert 20_000 < outline.area * docks.M_PER_DEG**2 * 0.5 < 220 * 150


def test_a_mapped_breakwater_stands_alone_and_a_round_islet_is_not_one():
    metre = 1 / docks.M_PER_DEG
    pier = _pier(0, 0, 60 * metre)
    line = sh.LineString([(-100 * metre, -90 * metre), (100 * metre, -90 * metre)])
    islet = sh.Point(150 * metre, 0).buffer(20 * metre)
    far = _metres(-100, -900, 100, -890)
    _, [wall] = docks.walls([pier], [islet, far], [], [line], NOWHERE)
    assert wall.area * docks.M_PER_DEG**2 == pytest.approx(200 * docks.WALL_M, rel=0.1)


def test_a_quay_that_the_drawn_shore_cuts_off_is_drawn():
    metre = 1 / docks.M_PER_DEG
    # Docks 60 m long off a quay, before a drawn shore 40 m inland of it.
    piers = [_pier(x * metre, -60 * metre, 60 * metre) for x in (0, 30, 60)]
    land, sea = _metres(-900, 0, 900, 900), _metres(-900, -900, 900, 40)
    _, [quay] = docks.walls(piers, [land], [], [], sea)
    west, south, east, north = np.array(quay.bounds) * docks.M_PER_DEG
    assert (south, north) == pytest.approx((0, 40), abs=1)
    assert (west, east) == pytest.approx((-60, 120), abs=12), "it ends by the docks"
    # A small island by the docks is drawn whole, and its far end isn't cut off.
    isle = _metres(100, -300, 160, -20)
    _, shapes = docks.walls(piers, [land, isle], [], [], sea)
    assert any(s.symmetric_difference(isle).area < 0.05 * isle.area for s in shapes)
    # Water mapped inside the land, as Sydney's harbour is, is no quay.
    basin = _metres(-900, -900, 900, 0)
    around = _metres(-900, -900, 900, 900)
    _, [same] = docks.walls(piers, [around], [basin], [], sea)
    assert same.symmetric_difference(quay).area < 0.02 * quay.area


def test_the_drawn_sea_is_the_games():
    drawn = docks.Drawn()
    # Port Vauban at Antibes, Dubrovnik's marina up its inlet, and Paris.
    for lon, lat, wet in ((7.1290, 43.5850, True), (18.1230, 42.6712, True), (2.35, 48.85, False)):
        sea = drawn.sea((lon - 0.01, lat - 0.01, lon + 0.01, lat + 0.01))
        assert sea.intersects(sh.Point(lon, lat)) == wet
        assert wet or sea.is_empty
    antibes = drawn.sea((7.11, 43.57, 7.15, 43.60))
    assert not antibes.intersects(sh.Point(7.118, 43.583)), "the town is dry"


def test_a_groups_corners_are_few_and_lie_on_its_docks():
    ring = sh.Point(0, 0).buffer(0.001, quad_segs=16)
    corners = docks._corners([ring])
    assert len(corners.exterior.coords) - 1 <= docks.CORNERS
    at = sh.points(corners.exterior.coords)
    assert (sh.distance(ring, at) < 1e-9).all()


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


def test_a_harbour_by_the_drawn_shore_is_by_the_sea():
    coast = _coast()
    # Port Vauban at Antibes, whose basin lies inland of the coast mask's shore.
    assert docks.by_the_sea(coast, [_pier(7.1250, 43.5860, 0.002)])
    assert docks.by_the_sea(coast, [_pier(-40.0, 30.0, 0.002)])
    assert not docks.by_the_sea(coast, [_pier(2.35, 48.85, 0.002)])


def test_a_marinas_first_year_is_its_countrys(tmp_path):
    def country(code, west):
        shape = {"type": "Polygon", "coordinates": [_square(west)]}
        return {"properties": {"ADM0_A3": code}, "geometry": shape}

    countries = [country(c, 10 * i) for i, c in enumerate(("USA", "ESP", "QAT"))]
    path = tmp_path / "countries.geojson"
    path.write_text(json.dumps({"features": countries}))
    # The last lies off the shore of the third.
    places = sh.points([[1, 1], [11, 1], [22.5, 1]])
    assert docks.first_years(path, places) == [1974, 1991, docks.YEAR]


def _square(west):
    return [[west, 0], [west + 2, 0], [west + 2, 2], [west, 2], [west, 0]]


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
        assert forms <= {docks.DOCK, docks.GROUP, docks.MARINA, docks.WALL}, i
        west, south, east, north = index[i][:4]
        assert min(r[3] for r in rows) >= west and max(r[4] for r in rows) <= north
        assert index[i][4:] == [min(r[1] for r in rows), max(r[2] for r in rows)]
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
