"""Temporal support, relation holes, source reconciliation and worldwide accounting."""

import gzip
import json
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path
from bake_ohm_landuse import DATA, _classify, _compile_pack, _interval


class LandUseBake(unittest.TestCase):
    def test_temporal_evidence(self):
        self.assertEqual(_interval({"end_date": "1910"}), "unknown-start")
        self.assertEqual(_interval({"source:date": "1890"}), (1890, 1891))
        self.assertEqual(_interval({"start_date": "-99998"}), "unsupported-early-start")
        self.assertEqual(
            _interval({"start_date:edtf": "1700/1710", "end_date:edtf": "1850/1860"}),
            (1710, 1850),
        )
        self.assertEqual(_interval({"start_date": "~1900"}), (1900, 2027))
        self.assertEqual(
            _interval({"disused:landuse": "orchard", "start_date": "1800"}),
            "unknown-closure",
        )
        self.assertEqual(
            _interval(
                {"start_date": "1800", "end_date": "2000", "closure_date": "1975"}
            ),
            (1800, 1975),
        )
        self.assertEqual(_classify({"landuse": "reservoir"}), None)
        self.assertEqual(_classify({"landuse": "forest", "leisure": "park"}), "forest")

    @unittest.skipUnless(shutil.which("osmium"), "fixture export needs osmium")
    def test_relation_reuses_outer_only_during_its_dated_lifetime(self):
        nodes = [(0, 0), (4, 0), (4, 4), (0, 4), (1, 1), (2, 1), (2, 2), (1, 2)]
        parts = [
            f'<node id="{i}" lon="{x}" lat="{y}" version="1"/>'
            for i, (x, y) in enumerate(nodes, 1)
        ]
        for wid, points, tags in [
            (
                10,
                [1, 2, 3, 4, 1],
                '<tag k="landuse" v="forest"/><tag k="start_date" v="1800"/>',
            ),
            (11, [5, 6, 7, 8, 5], '<tag k="source" v="original inner survey"/>'),
        ]:
            refs = "".join(f'<nd ref="{i}"/>' for i in points)
            parts.append(f'<way id="{wid}" version="1">{refs}{tags}</way>')
        parts.append(
            '<relation id="12" version="1"><member type="way" ref="10" role="outer"/><member type="way" ref="11" role="inner"/><tag k="type" v="multipolygon"/><tag k="landuse" v="forest"/><tag k="start_date" v="1850"/><tag k="end_date" v="1900"/></relation>'
        )
        with tempfile.TemporaryDirectory() as tmp:
            dest = Path(tmp)
            (dest / "survey.osm").write_text(
                '<osm version="0.6">' + "".join(parts) + "</osm>"
            )
            path = dest / "survey.pbf"
            subprocess.run(
                ["osmium", "cat", dest / "survey.osm", "-o", path], check=True
            )
            _compile_pack(path, dest)
            with gzip.open(dest / "sources.jsonl.gz") as f:
                rows = {r[0]: r for r in map(json.loads, f)}
            self.assertEqual(rows[41][4], [[1800, 1850], [1900, 2027]])
            self.assertEqual(rows[41][5], [50])
            with gzip.open(dest / "members.jsonl.gz") as f:
                self.assertIn(
                    [45, {"source": "original inner survey"}], list(map(json.loads, f))
                )

            # With the same dates, use and outer and no holes, exactly one must survive.
            xml = (
                (dest / "survey.osm")
                .read_text()
                .replace('<member type="way" ref="11" role="inner"/>', "")
                .replace('v="1850"', 'v="1800"')
                .replace('<tag k="end_date" v="1900"/>', "")
            )
            (dest / "survey.osm").write_text(xml)
            subprocess.run(
                ["osmium", "cat", dest / "survey.osm", "-o", path, "--overwrite"],
                check=True,
            )
            _compile_pack(path, dest)
            with gzip.open(dest / "sources.jsonl.gz") as f:
                rows = {r[0]: r for r in map(json.loads, f)}
            self.assertEqual(rows[41][4], [])
            self.assertEqual(rows[50][4], [[1800, 2027]])

    def test_shipped_accounting(self):
        audit = json.loads((DATA / "audit.json").read_text())
        counts = [sum(audit[s].values()) for s in ("included", "merged", "skipped")]
        self.assertEqual(sum(counts), audit["candidates"])
        with gzip.open(DATA / "sources.jsonl.gz") as f:
            rows = [json.loads(line) for line in f]
        self.assertEqual(len(rows), sum(counts[:2]))
        self.assertEqual(len({r[-1] for r in rows}), len(rows))
        self.assertEqual((DATA / "polygons.bin").stat().st_size, audit["bytes"])
