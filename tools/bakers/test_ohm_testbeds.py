import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
import unittest

import zstandard

from ohm_testbeds import TEST_IDS, historical_extract


class OpenHistoricalMapTestbeds(unittest.TestCase):
    def test_extract_keeps_genuine_members_of_test_relations(self):
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = root / "survey.opl"
            source.write_text(
                "n1 Tplace=village,testbed=yes x0 y0\n"
                "n2 Tplace=village,name=Test,testbed=no x1 y0\n"
                "n3 T x2 y0\n"
                "n2096350253 Tplace=city,name=Townvilleopolis x0 y0\n"
                "w10 Thighway=primary Nn2,n3\n"
                "r2928399 Ttype=route,route=road Mw10@\n"
            )
            out = root / "selected.pbf"
            historical_extract(source, ["n/place", "r/route"], out)
            rows = subprocess.check_output(
                ["osmium", "cat", out, "-f", "opl"], text=True
            )
            self.assertEqual(
                [row.split()[0] for row in rows.splitlines()], ["n2", "n3", "w10"]
            )
            self.assertIn("name=Test", rows)

    def test_shipped_settlements_leave_the_ice_sheet_clear_and_keep_coastal_sites(self):
        raw = (TEST_IDS.parent / "culture/sites/ohm.json.zst").read_bytes()
        sites, _ = json.loads(zstandard.ZstdDecompressor().decompress(raw))
        fixtures = set(TEST_IDS.read_text().splitlines())
        for key, *_ in sites:
            ident, kind = divmod(key, 4)
            self.assertNotIn(f"{'nwr'[kind]}{ident}", fixtures)
        greenland = {
            name
            for _, name, lat, lon, start, end, _ in sites
            if 60 < lat < 72 and -55 < lon < -41 and start <= 1776 < end
        }
        self.assertTrue({"Godthåb", "Qeqertarsuaq", "Neu-Herrnhut"} <= greenland)
        self.assertFalse(
            any(
                69.93 < lat < 70.09 and -42.74 < lon < -41.90
                for _, _, lat, lon, *_ in sites
            )
        )
