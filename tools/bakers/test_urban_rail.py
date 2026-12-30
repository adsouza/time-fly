# /// script
# requires-python = ">=3.12"
# dependencies = ["osmium==4.4.0", "shapely==2.2.0"]
# ///
"""Focused checks for the surveyed railway bake. No network or source files needed."""

import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import bake_railways

import bake_urban_rail as rail
import rail_viaducts as viaducts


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

    def test_monorail_guideways_and_tunnels(self):
        for tags in ({"bridge": "yes"}, {"bridge": "viaduct"}, {"layer": "2"}):
            way = {"railway": "monorail", **tags}
            self.assertEqual(rail._style(way, "KualaLumpur"), (rail.MONORAIL, 8.0))
            self.assertIsNone(rail._style({**way, "tunnel": "yes"}, None))
        self.assertEqual(
            rail._style({"railway": "tram", "layer": "1"}, None), (rail.GROUND, 0.0)
        )

    def test_elevated_transit_keeps_approaches_without_street_track_or_heavy_trains(
        self,
    ):
        from shapely import LineString

        for kind, expected in [("tram", rail.EARTH), ("monorail", rail.MONORAIL)]:
            tags = {"railway": kind}
            ways = [
                (
                    rail._style({**tags, "bridge": "yes"}, None),
                    LineString([(0, 0), (0.001, 0)]),
                    rail._service(tags),
                ),
                (
                    rail._style(tags, None),
                    LineString([(0.001, 0), (0.01, 0)]),
                    rail._service(tags),
                ),
            ]
            rows = list(rail._transit_profiles(ways))
            self.assertEqual(len(rows), 2)
            self.assertEqual(rows[-1][2] >> 12, expected)
            self.assertEqual(rows[-1][2] & 63, 0)
            service = rail.LIGHT_RAIL if kind == "tram" else rail.STRADDLE
            self.assertEqual([row[3] for row in rows], [service, service])

    def test_modern_transit_service_keeps_inactive_lines_empty(self):
        for kind, service in [("subway", rail.SUBWAY), ("light_rail", rail.LIGHT_RAIL)]:
            self.assertEqual(rail._service({"railway": kind}), (service, False))
        for kind in rail.METRO:
            for restriction in [
                {"service": "crossover"},
                {"access": "private"},
                {"disused": "yes"},
            ]:
                self.assertEqual(rail._service({"railway": kind, **restriction})[0], 0)

    def test_shared_tram_and_light_rail_edge_keeps_surface_service(self):
        from shapely import LineString

        line = LineString([(6.84452, 51.19921), (6.84471, 51.19909)])
        ways = [
            ((rail.GROUND, 0.0), line, rail._service({"railway": kind}))
            for kind in ("tram", "light_rail")
        ]
        for ordered in (ways, ways[::-1]):
            (row,) = rail._transit_profiles(ordered)
            self.assertEqual(row[2:], (rail.GROUND << 12, rail.LIGHT_RAIL))

    def test_suspension_is_local_to_monorail_guideways(self):
        from shapely import LineString

        for lon, lat, kind, expected in [
            (7.14844, 51.2559, "monorail", rail.SUSPENDED),
            (7.14844, 51.2559, "subway", rail.SUBWAY),
            (140.11, 35.62, "monorail", rail.SUSPENDED),
            (139.75, 35.63, "monorail", rail.STRADDLE),
            (101.71032, 3.15113, "monorail", rail.STRADDLE),
        ]:
            tags = {"railway": kind, "bridge": "yes"}
            line = LineString([(lon, lat), (lon + 0.001, lat)])
            ways = [(rail._style(tags, None), line, rail._service(tags))]
            (row,) = rail._transit_profiles(ways)
            self.assertEqual(row[3], expected)

    def test_match_parallel_decks_but_not_crossings_or_distant_lines(self):
        a, b = (0, 0), (100, 0)
        self.assertEqual(viaducts.overlap(a, b, (80, 5), (20, 5)), (0.2, 0.8))
        self.assertEqual(viaducts.overlap(a, b, (-20, 0), (120, 0)), (0.0, 1.0))
        self.assertIsNone(viaducts.overlap(a, b, (20, -20), (30, 20)))
        self.assertIsNone(viaducts.overlap(a, b, (20, 25), (80, 25)))
        self.assertIsNone(viaducts.overlap(a, b, (105, 0), (120, 0)))
        self.assertIsNone(viaducts.overlap(a, a, a, b))
        self.assertEqual(
            list(viaducts.sections([(0.4, 0.7), (0.2, 0.5), (0.7, 0.8)])),
            [(0.0, 0.2, False), (0.2, 0.8, True), (0.8, 1.0, False)],
        )

    def test_grade_replaces_only_its_own_edge_and_preserves_service(self):
        tracks = [
            ((0.0, 0.0), (0.001, 0.0), 1, "rail", 0),
            ((0.001, 0.0), (0.01, 0.0), 4, "rail", 1),
            ((0.01, 0.0), (0.02, 0.0), 3, "rail", 1),
        ]
        pieces = [
            (((100, 0), (400, 0), rail.GROUND, 0.0), 1),
            (((400, 0), (700, 0), rail.CONCRETE, 8.0), 1),
            (((700, 0), (1000, 0), rail.GROUND, 0.0), 1),
        ]
        with (
            tempfile.TemporaryDirectory() as tmp,
            patch.object(bake_railways, "tracks", return_value=tracks),
        ):
            path = Path(tmp)
            viaducts.write_grades(path / "grades.zlib", rail._profiles(pieces))
            rows = list(bake_railways.graded_tracks(None, path))
            self.assertEqual([r[3] for r in rows], [1, 4, 4, 4, 4, 4, 3])
            self.assertEqual([r[4] for r in rows], [0, 1, 1, 1, 1, 1, 1])
            self.assertEqual(
                [r[2] >> 12 for r in rows],
                [0, 0, rail.EARTH, rail.CONCRETE, rail.EARTH, 0, 0],
            )
            self.assertTrue(all(a[1] == b[0] for a, b in zip(rows, rows[1:])))
            tracks[1] = ((0.001, 0.0), (0.02, 0.0), 4, "rail", 1)
            with self.assertRaisesRegex(ValueError, "does not end"):
                list(bake_railways.graded_tracks(None, path))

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
