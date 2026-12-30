"""Broken railway tracks joined for trains to run on, away from tunnels and landmarks."""

import numpy as np
import pytest
from rail_joins import CLASS, MOUTH, START, WORD, X, Y, join, mark, smooth

# A degree of latitude is 111.2 km, so on the equator 100 units are 111 m.
KEPT = [(0.0, 0.0, 3000)]


def tracks(*rows):
    return np.array(rows, np.int64)


def reach(edges, start, kind=None):
    """Every point a train can get to from `start` by edges that share their ends."""
    seen, todo = {start}, [start]
    links = [
        (tuple(e[:2]), tuple(e[2:4]))
        for e in edges.tolist()
        if kind is None or e[CLASS] & 15 == kind
    ]
    while todo:
        at = todo.pop()
        for a, b in links:
            for p, q in ((a, b), (b, a)):
                if p == at and q not in seen:
                    seen.add(q)
                    todo.append(q)
    return seen


@pytest.mark.parametrize("shift", [0, 1, 8, -8])
def test_a_gap_is_joined_even_onto_a_track_a_little_to_the_side(shift):
    edges = tracks([0, 0, 500, 0, 0, 0, 1], [540, shift, 1000, shift, 0, 0, 1])
    assert (1000, shift) in reach(join(edges), (0, 0))


def test_a_track_that_stops_beside_another_joins_it_part_way():
    # The second starts 3 m to the side, before the first ends.
    edges = tracks([0, 0, 500, 0, 0, 0, 1], [300, 3, 1000, 3, 0, 0, 1])
    joined = join(edges)
    assert (1000, 3) in reach(joined, (0, 0))
    # Nothing is drawn twice along the way.
    assert len(joined) == len(np.unique(joined, axis=0))


@pytest.mark.parametrize(
    "other",
    [
        [600, 200, 1000, 200, 0, 0, 1],  # too far to the side
        [700, 0, 1000, 0, 0, 0, 1],  # too far ahead
        [520, 0, 520, 500, 0, 0, 1],  # across it
        [540, 0, 1000, 0, 0, 0, 6],  # a metro
        [540, 0, 1000, 0, 0, 0, 0],  # a siding
        [540, 0, 1000, 0, 0, 0x3410, 1],  # a viaduct 8 m up
        [540, 0, 1000, 0, 1900, 1950, 1],  # from the past
    ],
)
def test_tracks_that_do_not_belong_together_stay_apart(other):
    edges = tracks([0, 0, 500, 0, 0, 0, 1], other)
    assert np.array_equal(join(edges), edges)


def test_a_track_that_ends_almost_on_another_meets_it_there():
    # Less than a metre and a quarter to the side: the other track bends to the end.
    edges = tracks([0, 1, 500, 1, 0, 0, 1], [300, 0, 1000, 0, 0, 0, 1])
    joined = join(edges)
    assert len(joined) == 3
    assert (1000, 0) in reach(joined, (0, 1))


def test_a_disused_siding_is_tied_to_the_line_by_a_gentle_switch():
    line, siding = [0, 0, 1000, 0, 0, 0, 1], [600, 7, 800, 40, 0, 0, 0]
    other = [100, -5, 300, -5, 0, 0, 0]
    edges = tracks(line, siding, other)
    tied = join(edges, sidings=np.array([False, True, False]))
    assert (0, 0) in reach(tied, (800, 40))
    (link,) = (e for e in tied.tolist() if e[:2] == [600, 7] and e[3] == 0)
    assert link[CLASS] == 0
    # It swings no more than about ten degrees from the siding's own way.
    way = np.array([link[2] - 600, -7]) @ [-200, -33]
    assert way / np.hypot(link[2] - 600, 7) / np.hypot(200, 33) > 0.98
    # A narrow gauge track beside the line stays apart from it.
    assert other in tied.tolist()
    assert (0, 0) not in reach(tied, (100, -5))
    # Trains have no use for either.
    assert np.array_equal(join(edges), edges)


def test_a_high_speed_line_runs_on_over_ordinary_track_but_not_the_other_way():
    fast, slow = [0, 0, 500, 0, 0, 0, 2], [540, 0, 1000, 0, 0, 0, 1]
    joined = join(tracks(fast, slow))
    assert (1000, 0) in reach(joined, (0, 0))
    assert joined[-1, CLASS] == 2
    # Where they share a point already, neither needs anything.
    slow[X] = 500
    assert np.array_equal(join(tracks(fast, slow)), tracks(fast, slow))


def test_a_joint_in_the_past_stands_only_while_both_tracks_do():
    edges = tracks([0, 0, 500, 0, 1900, 1950, 1], [540, 0, 1000, 0, 1920, 9999, 1])
    joints = join(edges)[2:]
    # Each leads to the other, by one joint.
    assert joints.tolist() == [[500, 0, 540, 0, 1920, 1950, 1]]


def test_a_joint_and_the_pieces_of_a_cut_track_keep_the_heights():
    level = 3 << 12 | 16 << 6 | 16
    ramp = 5 << 12 | 16 << 6 | 0
    edges = tracks([0, 0, 500, 0, 0, level, 1], [480, 2, 1480, 2, 0, ramp, 1])
    joined = join(edges)
    pieces = joined[(joined[:, 1] == 2) & (joined[:, 3] == 2)]
    assert len(pieces) == 2
    # The ramp's fall is shared between its pieces, without a step.
    assert pieces[0, WORD] & 63 == pieces[1, WORD] >> 6 & 63
    assert (pieces[:, WORD] >> 12 == 5).all()


def test_a_corner_becomes_a_curve():
    edges = tracks([0, 0, 500, 0, 0, 0, 1], [500, 0, 900, 400, 0, 0, 1])
    curve = smooth(edges)
    assert (900, 400) in reach(curve, (0, 0))
    ways = {tuple(e[:2]): e[2:4] - e[:2] for e in curve}
    at, last, turns = (0, 0), None, []
    while at in ways:
        way = ways[at] / np.hypot(*ways[at])
        if last is not None:
            turns.append(way @ last)
        at, last = tuple((np.array(at) + ways[at]).tolist()), way
    assert len(turns) >= 3
    assert min(turns) > 0.95


@pytest.mark.parametrize(
    "third", [[500, 0, 500, 300, 0, 0, 1], [500, 0, 500, 300, 0, 0, 0]]
)
def test_a_corner_where_another_track_leaves_stays(third):
    edges = tracks([0, 0, 500, 0, 0, 0, 1], [500, 0, 900, 400, 0, 0, 1], third)
    assert np.array_equal(smooth(edges), edges)


def test_tracks_by_a_landmark_keep_their_points():
    edges = tracks(
        [0, 0, 500, 0, 0, 0, 1],
        [540, 0, 1000, 0, 0, 0, 1],
        [1000, 0, 1400, 400, 0, 0, 1],
    )
    assert np.array_equal(smooth(join(edges, KEPT), KEPT), edges)


EAST = [1.0, 0.0]


def test_a_track_that_ends_at_a_tunnel_is_marked_and_left_alone():
    # The next track is close enough to join.
    edges = tracks([500, 0, 0, 0, 0, 0, 6], [540, 0, 1000, 0, 0, 0, 6])
    marked = mark(edges, np.array([[505, 3, *EAST, 0, 1]]))
    assert marked[:, CLASS].tolist() == [6 | MOUTH[0], 6]
    assert not np.isin(500, join(marked)[2:, [X, Y]])


@pytest.mark.parametrize(
    "mouth",
    [
        [520, 0, *EAST, 0, 1],  # too far
        [500, 0, 0.0, 1.0, 0, 1],  # to the side
        [500, 0, -1.0, 0.0, 0, 1],  # behind
        [0, 0, *EAST, 0, 1],  # the other way
    ],
)
def test_a_tunnel_elsewhere_marks_nothing(mouth):
    edges = tracks([0, 0, 500, 0, 0, 0, 6])
    assert np.array_equal(mark(edges, np.array([mouth])), edges)


@pytest.mark.parametrize(
    "years,held", [((1900, 1950), True), ((1880, 9999), True), ((1940, 9999), False)]
)
def test_a_tunnel_of_the_past_has_to_be_there_for_most_of_the_track_s_time(years, held):
    edges = tracks([0, 0, 500, 0, 1900, 1950, 1])
    marked = mark(edges, np.array([[500, 0, *EAST, *years]]))
    assert bool(marked[0, CLASS] & MOUTH[1]) == held
    # A track that carries on in the open for some of the time gets no mouth.
    on = tracks([0, 0, 500, 0, 1900, 1950, 1], [500, 0, 900, 0, 1940, 1950, 1])
    assert np.array_equal(mark(on, np.array([[500, 0, *EAST, *years]])), on)


def test_only_the_outer_pieces_of_a_cut_track_keep_its_mouths():
    long = [0, 5, 2000, 5, 0, 0, 1 | MOUTH.sum()]
    joined = join(tracks([600, 0, 1000, 0, 0, 0, 1], long))
    pieces = joined[(joined[:, Y] == 5) & (joined[:, 3] == 5)]
    assert len(pieces) >= 2
    first = pieces[:, X] == 0
    last = pieces[:, 2] == 2000
    assert ((pieces[:, CLASS] & MOUTH[0] != 0) == first).all()
    assert ((pieces[:, CLASS] & MOUTH[1] != 0) == last).all()
    assert (joined[:, START] == 0).all()
