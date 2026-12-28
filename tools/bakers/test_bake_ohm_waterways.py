"""Temporal, geometry and overlap contracts for the OHM surface-water bake."""

import unittest
from shapely.geometry import LineString, Polygon

from bake_ohm_waterways import _curated, _date_line, _diversions, _kind, _reason, _span


class WaterwayBake(unittest.TestCase):
    def test_bounds_and_observations(self):
        self.assertEqual(_span({"end_date": "1800"}), "unknown-start")
        self.assertEqual(
            _span({"start_date:edtf": "1700/1720", "end_date:edtf": "1800/1850"}),
            (1720, 1800),
        )
        self.assertEqual(_span({"date:edtf": "1850"}), (1850, 1851))
        self.assertEqual(
            _span({"abandoned:waterway": "canal", "start_date": "1730"}),
            "unknown-closure",
        )

    def test_surface_and_licence_filters(self):
        self.assertEqual(_kind({"waterway": "dam"}), "dam")
        self.assertEqual(_kind({"water": "reservoir"}), "reservoir")
        self.assertEqual(_reason({"tunnel": "culvert"}), "underground")
        self.assertEqual(
            _reason({"bridge": "aqueduct", "usage": "transmission"}), "inside-a-bridge"
        )
        self.assertIsNone(_reason({"bridge": "aqueduct", "waterway": "canal"}))
        self.assertEqual(
            _reason({"source:1:license": "CC-BY-NC"}), "unsupported-licence"
        )

    def test_antimeridian_keeps_both_short_halves(self):
        way = LineString([(179.95, 0), (-179.95, 0)])
        parts = _date_line(way)
        self.assertEqual(len(parts), 2)
        self.assertAlmostEqual(sum(g.length for g in parts), 0.1)
        ring = Polygon([(179.9, 0), (-179.9, 0), (-179.9, 1), (179.9, 1)])
        self.assertAlmostEqual(sum(g.area for g in _date_line(ring)), 0.2)

    def test_replacement_requires_both_ends_one_successor_and_abutting_dates(self):
        old = LineString([(0, 0), (0.5, 0.2), (1, 0)])
        new = LineString([(0, 0), (0.5, 0), (1, 0)])
        rows = {
            "w1": ("river", (1800, 1850), {"name": "Test"}),
            "w2": ("river", (1850, 1900), {"name": "Test"}),
        }
        displaced, pairs = _diversions(rows, {"w1": [old], "w2": [new]})
        self.assertEqual(pairs, [("w1", "w2")])
        self.assertEqual(
            {(key, span) for key, span, _ in displaced},
            {("w1", (1850, 1900)), ("w2", (1800, 1850))},
        )
        rows["w3"] = rows["w2"]
        self.assertFalse(_diversions(rows, {"w1": [old], "w2": [new], "w3": [new]})[1])
        rows["w2"] = ("river", (1851, 1900), {"name": "Test"})
        self.assertFalse(_diversions(rows, {"w1": [old], "w2": [new]})[1])

    def test_paris_survey_remains_authoritative(self):
        _, masks = _curated()
        crossing = LineString([(2.290, 48.865), (2.297, 48.850)])
        self.assertGreater(len(masks.query(crossing, predicate="intersects")), 0)


class ShippedWaterways(unittest.TestCase):
    def test_archive_and_ledgers_balance_against_the_worldwide_audit(self):
        import gzip
        import json
        import struct
        from collections import Counter

        import zstandard
        from bake_ohm_waterways import DATA

        audit = json.loads((DATA / "audit.json").read_text())
        with gzip.open(DATA / "sources.jsonl.gz") as source:
            statuses = {key: status for key, status, *_ in map(json.loads, source)}
        with gzip.open(DATA / "excluded.jsonl.gz") as stream:
            excluded = Counter(reason for _, reason in map(json.loads, stream))
        for status in statuses.values():
            if status in audit["skipped"]:
                excluded[status] += 1
        self.assertEqual(excluded, audit["skipped"])
        self.assertEqual(
            {k: list(statuses.values()).count(k) for k in audit["merged"]},
            audit["merged"],
        )
        archive = (DATA / "waterways.bin").read_bytes()
        (size,) = struct.unpack_from("<I", archive)
        frames = json.loads(archive[4 : 4 + size])
        payload = memoryview(archive)[4 + size :]
        offset = 0
        seen = {}
        for west, south, east, north, start, end, at, length in frames:
            self.assertEqual(at, offset)
            offset += length
            rows = json.loads(
                zstandard.ZstdDecompressor().decompress(payload[at:offset])
            )
            for key, kind, a, b, width, form, paths, level, boat_denied in rows:
                self.assertLess(a, b)
                self.assertTrue(start <= a and b <= end)
                if kind != "displaced":
                    seen[key] = kind
                for points in paths:
                    self.assertTrue(
                        all(
                            west - 1e-5 <= x / 1e5 <= east + 1e-5
                            and south - 1e-5 <= y / 1e5 <= north + 1e-5
                            for x, y in points
                        )
                    )
        self.assertEqual(offset, len(payload))
        self.assertEqual(Counter(seen.values()), audit["included"])
        self.assertEqual(set(seen), {k for k, v in statuses.items() if v == "included"})
