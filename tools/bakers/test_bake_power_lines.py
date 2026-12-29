"""Mapped ways to lines, pylons along them, lines out to farms, and packing."""

import struct

import numpy as np
import pytest
import shapely
import zstandard

import bake_power_lines as power

DEG = 1 / power.M_PER_DEG


def way(*places, group=2, cables=3, year=0):
    """A way through places east and north of 0, 0 (m)."""
    return (np.array(places, float) * DEG, group, cables, year)


def metres(xy):
    return np.round(xy / DEG).tolist()


def test_ways_that_meet_end_to_end_are_one_line():
    lines = [way((0, 0), (300, 0)), way((600, 0), (300, 0)), way((600, 0), (900, 0))]
    (one,) = power.chains(lines, lambda ends: False)
    east = [x for x, _ in metres(one[0])]
    assert sorted(east) == [0, 300, 600, 900] and east in (sorted(east), sorted(east)[::-1])


def test_ways_stay_apart_at_a_junction_and_where_the_voltage_changes():
    fork = [way((0, 0), (300, 0)), way((300, 0), (600, 0)), way((300, 0), (300, 300))]
    assert len(power.chains(fork, lambda ends: False)) == 3
    change = [way((0, 0), (300, 0)), way((300, 0), (600, 0), group=1)]
    assert len(power.chains(change, lambda ends: False)) == 2


def test_a_lesser_line_counts_only_where_it_ends_at_a_farm():
    lines = [way((0, 0), (300, 0), group=0)]
    assert power.chains(lines, lambda ends: False) == []
    assert len(power.chains(lines, lambda ends: True)) == 1


def test_pylons_stand_neither_crowded_nor_too_far_apart():
    bend = np.array([(0, 0), (10, 5), (300, 0), (2_300, 0)]) * DEG
    east = [x for x, _ in metres(power._spaced(bend, 2))]
    assert east[:2] == [0, 300]
    steps = np.diff(east)
    assert steps.max() <= power.LONGEST_M[2] and steps.min() >= power.APART_M


@pytest.mark.parametrize("away, count", [(2_000, 1), (200, 0), (9_000, 0)])
def test_a_large_farm_gets_a_line_to_the_nearest_one(away, count):
    land = shapely.STRtree([shapely.box(-1, -1, 1, 1)])
    farm = np.array([(0, away), (0, away + 100)]) * DEG
    lines = [way((-300, 0), (0, 0), (300, 0))]
    made = power.spurs(lines, farm, np.array([0.6, 0.6]), land)
    assert len(made) == count
    for xy, group, _, _ in made:
        assert group == 0 and metres(xy)[-1] == [0, 0]
    # Not a small one, nor one at sea.
    assert power.spurs(lines, farm, np.array([0.2, 0.2]), land) == []
    shore = shapely.STRtree([shapely.box(-1, -1, 1, 500 * DEG)])
    assert power.spurs(lines, farm, np.array([0.6, 0.6]), shore) == []


def test_a_long_line_is_cut_into_runs_that_know_their_neighbours():
    e5 = np.stack([np.arange(70) * 300, np.full(70, -500)], 1).astype(np.int32)
    flags = np.zeros(70, np.uint8)
    rows = power._runs(e5, flags, (2, 3, 0, 7, 1), 1900, 9999)
    assert [len(r[1]) for r in rows] == [34, 35, 7]
    own = [[f & power.LEAD == 0 for f in r[1]] for r in rows]
    assert sum(map(sum, own)) == 70
    assert own[1][:2] == [False, True] and own[1][-3:] == [True, False, False]
    bounds, frame = power._frame(rows)
    west, south, east, north, *years = struct.unpack_from("<4i2d", frame)
    assert (west, south, east, north, years) == (-50_000, 0, -50_000, 2_070_000, [1900, 9999])
    assert bounds == [west, south, east, north, *years]
    body = zstandard.ZstdDecompressor().decompress(frame[32:])
    assert body[:3] == b"PL1" and struct.unpack_from("<II", body, 3) == (3, 76)
