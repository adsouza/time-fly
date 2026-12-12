import unittest

from bake_ohm_roads import _dates, _disjoint, _licence_ok, _road_style


class RoadEvidence(unittest.TestCase):
    def test_disjoint_route_memberships_keep_the_gap(self):
        self.assertEqual(
            _disjoint([(1800, 1850), (1820, 1840), (1900, 1950)]),
            [[1800, 1850], [1900, 1950]],
        )

    def test_point_observation_and_missing_start(self):
        self.assertEqual(_dates({"as_of_date": "1805"}), (1805, 1806))
        self.assertEqual(_dates({"end_date": "1880"}), "unknown-start")

    def test_crossings_width_and_uncertainty(self):
        self.assertEqual(
            _road_style(
                "footway", {"width": "2.5 m", "bridge": "yes", "conjectural": "yes"}
            ),
            [2.5, 0, 1, 1, 1],
        )
        self.assertEqual(_road_style("path", {"tunnel": "yes"})[2], 2)
        self.assertEqual(_road_style("track", {"ford": "yes"})[2], 3)
        self.assertFalse(_licence_ok({"license": "CC-BY-NC"}))
