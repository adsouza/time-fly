#!/usr/bin/env python3
"""Unit tests for tools/bakers/bake_oil_rigs.py."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bake_oil_rigs as baker


class BakeOilRigsTest(unittest.TestCase):
    def test_emodnet_point_reads_lat_first(self) -> None:
        pt = baker.parse_emodnet_point("POINT (55.71545 4.74882)")
        self.assertIsNotNone(pt)
        self.assertAlmostEqual(pt[0], 55.71545, places=4)
        self.assertAlmostEqual(pt[1], 4.74882, places=4)

    def test_classify_emodnet_skips_subsea_and_buoys(self) -> None:
        self.assertIsNone(baker.classify_emodnet("Subsea steel", 120.0, None))
        self.assertIsNone(baker.classify_emodnet("BUOY", 40.0, None))
        self.assertEqual(
            baker.classify_emodnet("Gravity-based concrete", 145.0, 20000.0),
            ("offshore_gravity_base", 3),
        )
        self.assertEqual(
            baker.classify_emodnet("FPSO", 1100.0, 12000.0),
            ("offshore_floating", 3),
        )

    def test_classify_boem_maps_deepwater_to_floating(self) -> None:
        self.assertEqual(baker.classify_boem("TLP", 900.0, True), ("offshore_floating", 3))
        self.assertEqual(baker.classify_boem("FIXED", 120.0, True), ("offshore_jacket", 2))
        self.assertEqual(baker.classify_boem("CAIS", 15.0, False), ("offshore_jacket", 1))

    def test_deduplicate_prefers_curated_and_sodir(self) -> None:
        rows = [
            {
                "id": "emod-1",
                "name": "E",
                "style": "offshore_jacket",
                "anchor": [60.6458, 3.7265],
                "built": 1995,
                "gone": None,
                "water_m": 300.0,
                "size": 3,
                "flare": True,
                "_source": "emodnet",
            },
            {
                "id": "sodir-1",
                "name": "S",
                "style": "offshore_gravity_base",
                "anchor": [60.6460, 3.7268],
                "built": 1995,
                "gone": None,
                "water_m": 303.0,
                "size": 3,
                "flare": True,
                "_source": "sodir",
            },
        ]
        kept = baker.deduplicate(rows)
        self.assertEqual(len(kept), 1)
        self.assertEqual(kept[0]["id"], "sodir-1")

    def test_dms_to_deg_handles_hemispheres(self) -> None:
        val = baker.dms_to_deg("56", "54", "30.0", "N")
        self.assertAlmostEqual(val, 56.908333, places=4)
        west = baker.dms_to_deg("90", "30", "0", "W")
        self.assertAlmostEqual(west, -90.5, places=4)


if __name__ == "__main__":
    unittest.main()
