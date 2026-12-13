# /// script
# requires-python = ">=3.12"
# dependencies = ["osmium==4.4.0", "pyshp==3.1.14", "shapely==2.2.0"]
# ///
"""Focused checks for the surveyed railway bake. No network or source files needed."""

import unittest

import bake_urban_rail as rail


class UrbanRail(unittest.TestCase):
    def test_structures_and_clearance(self):
        for tags in ({"tunnel": "yes"}, {"location": "underground"}):
            self.assertIsNone(rail._style({"bridge": "yes", **tags}, "Berlin"))
        self.assertEqual(rail._style({"layer": "3"}, "Hamburg"), (rail.GROUND, 0.0))
        self.assertEqual(
            rail._style({"embankment": "yes"}, "Hamburg"), (rail.EARTH, 4.0)
        )
        self.assertEqual(
            rail._style({"bridge": "yes", "min_height": "5.5 m"}, "Tokyo"),
            (rail.CONCRETE, 6.5),
        )
        for city in ("NewYork", "Chicago"):
            self.assertEqual(
                rail._style({"railway": "subway", "bridge": "yes", "layer": "2"}, city),
                (rail.STEEL, 8.0),
            )
        self.assertEqual(
            rail._style({"name": "Berliner Stadtbahn", "bridge": "viaduct"}, "Berlin"),
            (rail.BRICK, 8.0),
        )

    def test_approaches_cross_reversed_edges_but_not_unconnected_tracks(self):
        start, joint, end = (0, 0), (50, 0), (400, 0)
        rows = list(
            rail._profiles(
                [
                    (((-10, 0), start, rail.STEEL, 8.0), 4),
                    ((joint, start, rail.GROUND, 0.0), 4),
                    ((joint, end, rail.GROUND, 0.0), 4),
                    (((20, -5), (20, 5), rail.GROUND, 0.0), 0),
                ]
            )
        )
        self.assertEqual(
            [code >> 12 for _, _, code, _ in rows],
            [rail.STEEL, rail.EARTH, rail.EARTH, rail.GROUND, rail.GROUND],
        )
        self.assertEqual([row[3] for row in rows], [4, 4, 4, 4, 0])
        self.assertEqual(rows[0][2] & 63, 16)
        self.assertEqual(rows[1][2] & 63, 16)
        self.assertEqual((rows[1][2] >> 6) & 63, (rows[2][2] >> 6) & 63)
        self.assertEqual(rows[2][1], (144, 0))
        self.assertEqual(rows[2][2] & 63, 0)

    def test_long_gap_between_spans_returns_to_grade(self):
        rows = list(
            rail._profiles(
                [
                    (((-5, 0), (0, 0), rail.BRICK, 8.0), 4),
                    (((0, 0), (500, 0), rail.GROUND, 0.0), 4),
                    (((500, 0), (510, 0), rail.CONCRETE, 8.0), 4),
                ]
            )
        )
        self.assertEqual(rows[2], ((144, 0), (356, 0), rail.GROUND << 12, 4))


if __name__ == "__main__":
    unittest.main()
