"""Industrial lifetimes, spatial identity and shipped-data accounting."""

import gzip
import json
import unittest

from shapely.geometry import LineString, Point, Polygon, box

from bake_ohm_industry import ASSETS, DATA, _form_for, _geometry, _group, _stages


class IndustryBake(unittest.TestCase):
    def test_occupation_closure_and_removal_are_separate(self):
        self.assertEqual(
            _stages(
                {
                    "start_date": "1800",
                    "closure_date": "1850",
                    "end_date": "1910",
                    "demolished:date": "1900",
                }
            ),
            [(1800, 1850, 0), (1850, 1900, 1)],
        )
        self.assertEqual(
            _stages(
                {
                    "disused:man_made": "watermill",
                    "start_date": "1901",
                    "end_date": "1911",
                }
            ),
            [(1901, 1911, 1)],
        )
        self.assertEqual(
            _stages({"razed:building": "factory", "start_date": "1901"}),
            "unknown-removal",
        )
        self.assertEqual(_stages({"end_date": "1850"}), "unknown-start")
        self.assertEqual(
            _stages({"start_date:edtf": "1700/1720", "end_date:edtf": "1800/1850"}),
            [(1720, 1800, 0)],
        )
        self.assertEqual(_stages({"as_of_date": "1875"}), [(1875, 1876, 0)])
        self.assertEqual(
            _stages({"source:license": "CC-BY-NC", "start_date": "1900"}),
            "unsupported-licence",
        )

    def test_site_groups_keep_wings_and_courtyard_separate(self):
        yard = Polygon(
            [(0, 0), (10, 0), (10, 10), (0, 10)],
            holes=[[(4, 4), (4, 6), (6, 6), (6, 4)]],
        )
        geoms = {
            1: yard,
            2: box(1, 1, 2, 2),
            3: box(7, 7, 8, 8),
            4: Point(5, 5),
            5: Point(2, 3),
        }
        features = {k: ([(1850, 1900, 0)], 8 if k == 1 else 12) for k in geoms}
        features[5] = ([(1900, 1910, 0)], 12)
        self.assertEqual(_group(features, geoms, {}), {2: 1, 3: 1})
        self.assertEqual(_form_for({"man_made": "works"}, yard), 8)
        self.assertEqual(
            _form_for({"man_made": "works", "building": "industrial"}, geoms[2]), 12
        )

    def test_mapped_pier_keeps_its_width_at_high_latitude(self):
        line = LineString([(5, 65), (5, 65.001)])
        deck = _geometry(line, "pier", {"width": "6"})
        import math

        self.assertAlmostEqual(
            (deck.bounds[2] - deck.bounds[0]) * 111320 * math.cos(math.radians(65)), 6
        )
        self.assertIsNone(_geometry(line, "factory", {}))

    def test_disused_ice_factory_reuses_one_surveyed_building(self):
        import struct
        import zstandard
        from bake_ohm_buildings import ASSETS as buildings, DATA as survey

        def active_rows(assets, index):
            result = []
            for i, (x, y, xx, yy, start, end) in enumerate(index):
                if not (
                    x <= -842109872 <= xx
                    and y <= 397569030 <= yy
                    and start <= 1920 < end
                ):
                    continue
                data = (assets / f"{i // 32}.ohb").read_bytes()
                n = struct.unpack_from("<I", data)[0]
                sizes = struct.unpack_from(f"<{n}I", data, 4)
                offset = 4 + 4 * n + sum(sizes[: i % 32])
                rows = json.loads(
                    zstandard.ZstdDecompressor().decompress(
                        data[offset : offset + sizes[i % 32]]
                    )
                )
                result.extend(
                    r for r in rows if r[0] == 797817381 and r[1] <= 1920 < r[2]
                )
            return result

        (original,) = active_rows(
            buildings, json.loads((survey / "index.json").read_bytes())
        )
        (style,) = active_rows(ASSETS, json.loads((DATA / "index.json").read_bytes()))
        self.assertTrue(original[5])
        self.assertEqual((style[5], style[9], style[16], style[18]), ([], 12, 1, True))

    def test_every_worldwide_candidate_has_one_disposition(self):
        audit = json.loads((DATA / "audit.json").read_text())
        with gzip.open(DATA / "sources.jsonl.gz") as f:
            kept = {row[0] for row in map(json.loads, f)}
        with gzip.open(DATA / "skipped.jsonl.gz") as f:
            skipped = {row[0] for row in map(json.loads, f)}
        self.assertFalse(kept & skipped)
        self.assertEqual(len(kept), audit["included"] + sum(audit["merged"].values()))
        self.assertEqual(len(skipped), sum(audit["skipped"].values()))
        self.assertEqual(len(kept | skipped), audit["candidates"])
