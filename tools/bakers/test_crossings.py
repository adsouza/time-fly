# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "scipy", "shapely>=2", "zstandard"]
# ///
"""Synthetic road and rail networks, in the coordinate units of the shipped packs."""

from collections import defaultdict
from pathlib import Path
import struct
import tempfile
import unittest

import numpy as np

import bake_crossings as bake


def road(a, b, lift=32, profile=-1, crossing=1):
    return [*a, *b, lift, lift, crossing, 0, 900, profile, *a, *b]


def solve(tracks, roads):
    tracks = np.array(tracks)
    roads = np.array(roads)
    scale = np.array([0.0111195] * 2)
    xy = roads[:, :4] * np.tile(scale, 2)
    lengths = np.linalg.norm(xy[:, 2:] - xy[:, :2], axis=1)
    contacts = list(bake._crossings(tracks[:, :4] * np.tile(scale, 2), xy))
    tile = np.column_stack((np.zeros(len(tracks)), tracks))
    with tempfile.TemporaryDirectory() as folder:
        out = Path(folder)
        bake._resolve([(tracks, (roads, lengths, contacts, scale))], [tile], out)

        def read(name):
            return list(
                struct.iter_unpack(
                    "<4iHH", (out / f"{name}-clearance.bin").read_bytes()
                )
            )

        return read("road"), read("rail")


class Crossings(unittest.TestCase):
    def test_road_then_rail_within_one_interchange(self):
        # Reversing the order of the layers in the source must not reverse
        # the stack after raising the middle deck.
        ramps = [[-5000, 0, 5000, 0, 6, 7, 5, 1], [-5000, 500, 5000, 500, 8, 8, 4, 6]]
        links = [road((0, -4000), (0, 200)), road((0, 200), (0, 4000), profile=8)]
        lower, upper = solve(ramps, links)
        self.assertEqual((lower, upper), solve(ramps[::-1], links[::-1]))
        self.assertGreater(lower[0][-1], 1400)
        self.assertGreater(max(r[-1] for r in upper), lower[0][-1] + 600)

    def test_ground_shared_and_parallel_tracks_stay_put(self):
        tracks = [[-5000, 0, 5000, 0, 0, 0, 1, 1], [0, -5000, 0, 5000, 8, 8, 4, 6]]
        self.assertEqual(solve(tracks, [road((0, -4000), (0, 4000))]), ([], []))
        self.assertEqual(
            solve(tracks, [road((-4000, 0), (4000, 0), 0, crossing=0)]), ([], [])
        )

    def test_new_approach_meets_a_second_embankment(self):
        # At the second crossing the original 6.4 m seed has already run
        # out. Raising the first crossing brings the second into reach.
        tracks = [
            [-1000, 0, 1000, 0, 6, 6, 5, 1],
            [-1000, 9000, 1000, 9000, 7, 7, 5, 1],
        ]
        roads = [
            road((0, -1000), (0, 1000)),
            road((0, 1000), (0, 15000), 0, crossing=0),
        ]
        lower, upper = solve(tracks, roads)
        self.assertFalse(upper)
        self.assertEqual({r[1] for r in lower}, {-1000, 1000})

    def test_path_over_cable_railway_uses_original_unmasked_station(self):
        path = road((0, 0), (0, 5000), 21)
        path[7] = 1
        path[11] = -5000
        lower, upper = solve([[-5000, 2500, 5000, 2500, 4, 4, 8, 20]], [path])
        self.assertFalse(upper)
        self.assertEqual(lower[0][:4], (0, -5000, 0, 5000))
        self.assertAlmostEqual(lower[0][4] / 65535, 0.75, places=4)

    def test_higher_motorway_keeps_priority(self):
        lower, upper = solve(
            [[-5000, 0, 5000, 0, 8, 8, 4, 6]], [road((0, -5000), (0, 5000), 64, 8)]
        )
        self.assertGreater(lower[0][-1], 1500)
        self.assertFalse(upper)

    def test_grade_reaches_next_crossing_across_cell_seam(self):
        # Reversed ramp joins the viaduct at x=0. Another line shares the
        # coordinate but lies at grade and must not inherit the upper deck.
        first = [0, -5000, 0, 0, 0, 8, 8, 4, 6]
        ramp = [1, 2000, 0, 0, 0, 0, 8, 5, 6]
        other = [1, 0, 0, 0, 3000, 0, 0, 1, 1]
        ground = [2, 2000, 0, 8000, 0, 0, 0, 1, 1]
        pins = defaultdict(dict)
        bake._pin(pins, tuple(first[1:5]), 0.9, 16)
        checks = {tuple(ramp[1:5]): [(0.5, 7, 21, 4)]}
        bake._spread([np.array([first]), np.array([ramp, other, ground])], pins, checks)
        self.assertNotIn(tuple(other[1:5]), pins)
        self.assertGreaterEqual(pins[tuple(ramp[1:5])][32768], 2100)
        self.assertEqual(pins[tuple(ground[1:5])][0], pins[tuple(ramp[1:5])][0])
        self.assertEqual(pins[tuple(first[1:5])][65535], pins[tuple(ramp[1:5])][65535])


if __name__ == "__main__":
    unittest.main()
