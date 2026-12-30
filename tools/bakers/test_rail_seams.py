"""Today's tracks drawn once, and in one piece, across the seams of the source's map tiles."""

import numpy as np
import pytest
from rail_joins import U, V, X, Y
from rail_seams import _to_tiles, _to_units, close, tiles_of

# The seam between these two is 30 degrees east, and the tiles are 9.8 km wide.
WEST, EAST = np.array([2388.0, 2047.0]), np.array([2389.0, 2047.0])
SEAM = _to_units(EAST)[0]


def track(x, y, u, v, word=0, kind=1):
    """An edge by how far (in units) its ends lie from the seam, and from the equator."""
    return [round(SEAM + x), y, round(SEAM + u), v, 0, word, kind]


def closed(west, east, sites=()):
    edges = np.array(west + east, np.int64)
    tile = np.array([WEST] * len(west) + [EAST] * len(east))
    return close(edges, tile, sites)


def ends(edges):
    return sorted(
        [tuple(e) for e in edges[:, [X, Y]]] + [tuple(e) for e in edges[:, [U, V]]]
    )


def test_tiles_and_units_go_back_and_forth():
    corner = _to_units(np.array([[2388.0, 1100.0]])) / 1e5
    assert _to_tiles(corner) == pytest.approx(np.array([[2388.0, 1100.0]]))


def bounds(west, north, east, south):
    a, b = _to_units(np.array([[west, south], [east, north]])) / 1e5
    return [*a, *b]


def test_a_railway_belongs_to_the_tile_it_runs_through():
    inside = [
        bounds(10 - 1 / 64, 20.2, 10.6, 20.7),
        bounds(10.2, 20.9, 10.4, 21 + 1 / 64),
    ]
    assert tiles_of(np.array(inside)).tolist() == [[10, 20], [10, 20]]


def test_a_railway_in_the_strip_two_tiles_share_goes_by_its_neighbours_in_the_source():
    a, b = bounds(10.2, 20.2, 10.8, 20.8), bounds(11.2, 20.2, 11.8, 20.8)
    strip = bounds(10.995, 20.4, 11.005, 20.5)
    assert tiles_of(np.array([a, strip, a, b]))[1].tolist() == [10, 20]
    assert tiles_of(np.array([a, b, strip, b]))[2].tolist() == [11, 20]
    # At the turn from one tile to the next it could be either's.
    assert np.isnan(tiles_of(np.array([a, strip, b]))[1]).all()
    # A railway without a line is in no tile.
    nowhere = tiles_of(np.array([a, [np.nan] * 4, a]))
    assert np.isnan(nowhere[1]).all()
    assert nowhere[2].tolist() == [10, 20]


def test_a_railway_wider_than_a_tile_is_refused():
    with pytest.raises(ValueError, match="more than one"):
        tiles_of(np.array([bounds(10.2, 20.2, 11.8, 20.8)]))


def test_a_track_crosses_the_seam_once_and_in_one_piece():
    # Each side runs on past the seam, and they lie 8 m apart.
    edges = closed([track(-4000, 100, 137, 100)], [track(-137, 107, 4000, 107)])
    assert len(edges) == 2
    points = ends(edges)
    assert points[1] == points[2]
    x, y = points[1]
    assert abs(x - SEAM) <= 1
    assert y in (103, 104)
    assert (points[0][1], points[-1][1]) == (100, 107)


def test_tracks_side_by_side_keep_their_order_over_the_seam():
    # All of them shift by more than the distance between them.
    west = [track(-4000, y, 137, y) for y in (100, 105, 110)]
    east = [track(-137, y, 4000, y) for y in (107, 112, 117)]
    edges = closed(west, east)
    assert len(edges) == 6
    to = {e[1]: e[3] for e in edges[edges[:, X] < SEAM - 10].tolist()}
    on = {e[1]: e[3] for e in edges[edges[:, X] > SEAM - 10].tolist()}
    assert [on[to[y]] for y in (100, 105, 110)] == [107, 112, 117]


def test_a_track_at_a_slant_meets_its_other_half_farther_along_the_seam():
    # 6 m to the side of each other, and 19 m along the seam.
    west = [track(-1000, 1000, 40, 4120)]
    east = [track(-40, 3863, 1000, 6983)]
    points = ends(closed(west, east))
    assert points[1] == points[2]


@pytest.mark.parametrize(
    "other",
    [
        track(-137, 130, 4000, 130),  # too far to the side
        track(-137, 10, 137, 210),  # another way
    ],
)
def test_tracks_that_are_not_one_stay_apart_at_the_seam(other):
    points = ends(closed([track(-4000, 100, 137, 100)], [other]))
    assert len(set(points)) == 4
    # The first still stops at its tile's edge.
    assert (round(SEAM), 100) in points


def test_what_lies_beyond_the_tile_goes_and_the_rest_keeps_its_heights():
    ramp = 5 << 12 | 0 << 6 | 40
    edges = closed([track(-300, 100, 100, 100, ramp), track(100, 100, 137, 100)], [])
    ((x, _, u, _, _, word, _),) = edges.tolist()
    assert (x, u) == (round(SEAM - 300), round(SEAM))
    # Three quarters of the way up.
    assert word == 5 << 12 | 0 << 6 | 30


def test_tracks_by_a_landmark_or_of_no_tile_stay_as_they_are():
    west, east = track(-400, 100, 137, 100), track(-137, 107, 400, 107)
    here = [(SEAM / 1e5, 0.0, 3000)]
    assert closed([west], [east], here).tolist() == [west, east]
    edges = np.array([west, east], np.int64)
    assert close(edges, np.full((2, 2), np.nan)).tolist() == [west, east]
