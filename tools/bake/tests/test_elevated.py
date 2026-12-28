"""New York's elevated stations and tracks (tools/bakers/elevated_street.py, elevated_tracks.py)."""

import sys
from pathlib import Path

import numpy as np
import pytest

shapely = pytest.importorskip("shapely")
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "bakers"))
from elevated_street import FLIGHT_M, RUN_M, Sidewalks, core, lay_out  # noqa: E402
from elevated_tracks import Tracks  # noqa: E402
from subway_hall import EAST_M, NORTH_M, ORIGIN, Hall, _strip  # noqa: E402
from subway_plan import Streets  # noqa: E402


def lonlat(points):
    return shapely.LineString([(x / EAST_M + ORIGIN[1], y / NORTH_M + ORIGIN[0]) for x, y in points])


def hall(platforms, at):
    """Platforms north of the origin between offsets to the left of their axis, tracks at others."""
    boxes = [shapely.box(-high, 0, -low, 160) for low, high in platforms]
    lines = [(shapely.LineString([(-t, -50), (-t, 210)]), [(1, None)]) for t in at]
    laid = Hall(boxes, lines, 1)
    # Beside a platform a train's doors reach its edge.
    laid.tracks = list(at)
    return laid


SIDES = ([(3.6, 7.3), (-7.3, -3.6)], (-2.1, 2.1))
MIDDLE = ([(-2.5, 2.5)], (-4.0, 4.0))


@pytest.mark.parametrize(("platforms", "at"), [SIDES, MIDDLE])
def test_street_stairs_lead_past_the_house_to_every_platform(platforms, at):
    road = lonlat([(0, -100), (0, 300)])
    streets = Streets([shapely.box(16, -100, 30, 300)], [(road, "secondary")], [])
    entrances = [np.array([x, y]) for x in (-10.5, 10.5) for y in (30.0, 130.0)]
    station = {"halls": [hall(platforms, at)], "entrances": entrances}
    lay_out(station, Sidewalks(streets, []))
    here = station["halls"][0]
    assert len(station["rooms"]) == 2
    assert len(station["stairs"]) == 4
    bodies = [_strip(t["foot"], t["d"], 0, RUN_M, 1.0) for t in station["stairs"]]
    for start, end, low, high in station["rooms"]:
        house = shapely.Polygon([here.at(*p) for p in ((start, low), (end, low), (end, high), (start, high))])
        assert not any(b.intersects(house) for b in bodies)
    for i, body in enumerate(bodies):
        assert not any(body.intersects(b) for b in bodies[:i])
        assert not body.intersects(streets.buildings[0])
    for i, (low, high) in enumerate(here.platforms):
        flights = [f for f in station["flights"] if f["platform"] == i]
        assert len(flights) == 2
        for flight in flights:
            s, t = flight["at"]
            assert low < t < high
            assert 0 < s + flight["way"] * FLIGHT_M < here.length


def test_a_house_lies_between_the_platforms_at_the_sides():
    assert core(hall(*SIDES)) == pytest.approx([-3.5, 3.5], abs=0.2)
    low, high = core(hall(*MIDDLE))
    assert high - low >= 6


def test_a_train_keeps_to_the_track_that_bends_least():
    main = lonlat([(0, 0), (0, 100), (0, 200), (0, 300)])
    aside = lonlat([(0, 100), (12, 200), (12, 300)])
    graph = Tracks([(main, [(1, None)], []), (aside, [(1, None)], [])])
    at = {tuple(np.round(p).astype(int)): i for i, p in enumerate(graph.points)}
    path, _ = graph.way(at[0, 100], [at[12, 300]], came=at[0, 0])
    assert path == [at[0, 100], at[12, 200], at[12, 300]]
    assert graph.on(at[0, 0], at[0, 100], 150) == [at[0, 200], at[0, 300]]
    # Back from the end of one it can't turn into the other.
    assert graph.way(at[0, 100], [at[12, 300]], came=at[0, 200])[0] is None
