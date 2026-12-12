"""Read the shipped survey to check historical transitions and coverage gaps."""

import gzip
import json
import unittest

import numpy as np
import shapely
import zstandard
from shapely.geometry import Point, Polygon

from bake_ohm_political import (
    DATA,
    _category,
    _encode_polygon,
    _licence_reason,
    _polygons,
)
from bake_ohm_settlements import _date_value


def rows(name):
    with gzip.open(DATA / name, "rt", encoding="utf-8") as f:
        yield from map(json.loads, f)


def decode_polygon(data):
    if data[:1] == b"W":
        return shapely.from_wkb(data[1:])
    assert data[:1] == b"D"
    count = int.from_bytes(data[1:5], "little")
    sizes = np.frombuffer(data, dtype="<u4", count=count, offset=5)
    planes = np.frombuffer(data, dtype="u1", offset=5 + 4 * count).reshape(2, 4, -1)
    deltas = planes.transpose(0, 2, 1).copy().view("<i4").reshape(2, -1).T
    rings = [
        np.cumsum(r, axis=0) / 1e7
        for r in np.split(deltas, np.cumsum(sizes)[:-1].astype(int))
    ]
    return Polygon(rings[0], rings[1:])


class PoliticalSurvey(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.areas = list(rows("areas.jsonl.gz"))
        cls.blocks = list(rows("blocks.jsonl.gz"))
        cls.features = {row["id"]: row for row in rows("features.jsonl.gz")}

    def active(self, key, date):
        start, end = self.features[key]["span"]
        return start <= _date_value(date) < end

    def covers(self, key, point):
        for index in self.features[key]["areas"]:
            block, start, length, west, south, east, north = self.areas[index]
            if west <= point.x <= east and south <= point.y <= north:
                shard, offset, size = self.blocks[block]
                with (DATA / f"areas-{shard:02d}.bin").open("rb") as f:
                    f.seek(offset)
                    raw = zstandard.ZstdDecompressor().decompress(f.read(size))
                if decode_polygon(raw[start : start + length]).covers(point):
                    return True
        return False

    def test_german_reunification(self):
        east, west, unified = "r2692241", "r2743610", "r2692699"
        leipzig, cologne = Point(12.37, 51.34), Point(6.96, 50.94)
        self.assertTrue(self.covers(east, leipzig))
        self.assertFalse(self.covers(east, cologne))
        self.assertFalse(self.covers(west, leipzig))
        self.assertTrue(self.covers(west, cologne))
        self.assertTrue(all(self.covers(unified, p) for p in (leipzig, cologne)))
        for date, expected in [
            ("1990-10-02", [True, True, False]),
            ("1990-10-03", [False, False, True]),
        ]:
            self.assertEqual(
                [self.active(k, date) for k in (east, west, unified)], expected
            )

    def test_saint_petersburg_observed_names(self):
        # Select by identity, date and actual mapped position, then language.
        for date, en, local in [
            ("1991-08", "Leningrad", "Ленинград"),
            ("1991-10", "Saint Petersburg", "Санкт-Петербург"),
        ]:
            matches = [
                r["tags"]
                for key, r in self.features.items()
                if r["kind"] == "place"
                and r["tags"].get("wikidata") == "Q656"
                and self.active(key, date)
                and Point(r["point"]).distance(Point(30.34, 59.93)) < 0.02
            ]
            self.assertEqual(
                [(t["name:en"], t["name"]) for t in matches], [(en, local)]
            )

    def test_overlapping_texas_claims(self):
        ids = ("r2692792", "r2693046")
        for date, expected in [
            ("1836-03-01", []),
            ("1836-03-02", list(ids)),
            ("1845-12-27", list(ids)),
            ("1845-12-28", []),
        ]:
            self.assertEqual(
                [
                    k
                    for k in ids
                    if self.active(k, date) and self.covers(k, Point(-103.26, 33.92))
                ],
                expected,
            )
        claim = self.features[ids[1]]
        self.assertEqual(claim["tags"]["disputed"], "yes")
        self.assertIn("w201267069", claim["credits"])
        member = next(
            tags for key, tags in rows("credits.jsonl.gz") if key == "w201267069"
        )
        self.assertEqual(
            member["licence"], "Creative Commons Attribution 4.0 International license"
        )
        self.assertIn("source:geometry", member)

    def test_uncovered_ocean_has_no_jurisdiction(self):
        point = Point(-140.0, -45.0)
        matches = [
            k
            for k, r in self.features.items()
            if r["kind"] == "jurisdiction"
            and self.active(k, "1750")
            and self.covers(k, point)
        ]
        self.assertEqual(matches, [])

    def test_hole_and_antimeridian(self):
        shell = [(179, -5), (-179, -5), (-179, 5), (179, 5)]
        hole = [(179.5, -1), (-179.5, -1), (-179.5, 1), (179.5, 1)]
        parts = _polygons(Polygon(shell, [hole]))
        self.assertEqual(len(parts), 2)
        for part in parts:
            self.assertTrue(
                part.equals_exact(decode_polygon(_encode_polygon(part)), 0.0)
            )
        for lon in (179.75, -179.75):
            self.assertTrue(any(p.covers(Point(lon, 3)) for p in parts))
            self.assertFalse(any(p.covers(Point(lon, 0)) for p in parts))
        self.assertFalse(any(p.covers(Point(0, 3)) for p in parts))
        self.assertIsNone(_category("r", {"boundary": "cultural", "admin_level": "2"}))

    def test_member_licence_spelling(self):
        raw = {"licence": "Creative Commons Attribution 4.0 International license"}
        self.assertIsNone(_licence_reason(raw))
        self.assertEqual(
            _licence_reason({**raw, "source:license": "CC BY-NC 4.0"}),
            "unsupported-licence",
        )
        self.assertEqual(_licence_reason({"licence": "unknown"}), "unsupported-licence")

    def test_accounting(self):
        audit = json.loads((DATA / "audit.json").read_text())
        skipped = dict(rows("skipped.jsonl.gz"))
        self.assertTrue(self.features.keys().isdisjoint(skipped))
        self.assertEqual(len(skipped), sum(audit["skipped"].values()))
        self.assertEqual(len(self.features), sum(audit["included"].values()))
        self.assertEqual(len(skipped) + len(self.features), audit["candidates"])


if __name__ == "__main__":
    unittest.main()
