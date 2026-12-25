import tempfile
import unittest
from pathlib import Path

import shapely
from shapely.geometry import MultiPolygon, Polygon, box, mapping

from bake_ohm_buildings import (
    DATA,
    _curated_buildings,
    _cut_parts,
    _dates,
    _polygon,
    _record,
    _relations,
    _split_stages,
    _uncovered,
)


def row(geometry, start=1800, end=1900):
    return [1, start, end, *_record(mapping(geometry)), 10, 0, 0, 0, 0, 0, 0, 0, 0]


class BuildingEvidence(unittest.TestCase):
    def test_curated_keys_match_the_shipped_building_encoding(self):
        self.assertEqual(
            (DATA / "curated_buildings.json").read_bytes(), _curated_buildings()
        )

    def test_dates_do_not_bridge_uncertainty_or_imply_unobserved_years(self):
        self.assertEqual(
            _dates(
                {
                    "start_date": "1830",
                    "start_date:edtf": "1820/1840",
                    "end_date:edtf": "1860/1880",
                }
            ),
            (1840, 1860),
        )
        self.assertEqual(
            _dates(
                {
                    "start_date": "0000",
                    "start_date:fixme": "arbitrary",
                    "source:date": "1900",
                }
            ),
            (1900, 1901),
        )
        self.assertEqual(_dates({"end_date": "1810"}), "unknown-start")
        self.assertEqual(_dates({"start_date": "0"}), "undated")
        start, end = _dates({"source:date": "1860-02~"})
        self.assertAlmostEqual(end - start, 29 / 366)
        self.assertEqual(
            _dates({"source:date": "1800", "end_date:edtf": "1820/1830"}), (1800, 1820)
        )
        self.assertEqual(
            _dates({"start_date": "1800", "demolished:date": "1850"}), (1800, 1850)
        )

    def test_dated_parts_replace_only_the_occupied_wing_and_period(self):
        parent = row(box(0, 0, 0.0004, 0.0004))
        part = row(box(0, 0, 0.0001, 0.0004), 1820, 1850)
        clipped = list(_cut_parts(parent, _polygon(parent), [(part, _polygon(part))]))
        self.assertEqual(
            [r[1:3] for r in clipped], [[1800, 1820], [1820, 1850], [1850, 1900]]
        )
        self.assertEqual(
            [_polygon(r).area for r in clipped], [16000000, 12000000, 16000000]
        )
        self.assertEqual(
            [
                r[1:3]
                for r in _uncovered(parent, [(1810, 1820), (1815, 1830), (1850, 1900)])
            ],
            [[1800, 1810], [1830, 1850]],
        )

    def test_hole_and_separate_wing_never_gain_a_roof_triangle(self):
        outer = box(0, 0, 0.0004, 0.0004)
        hole = box(0.0001, 0.0001, 0.0003, 0.0003)
        multi = MultiPolygon(
            [
                Polygon(outer.exterior.coords, [hole.exterior.coords]),
                box(0.001, 0, 0.002, 0.001),
            ]
        )
        rec = row(multi)
        triangles = []
        for rings, cap in zip(rec[5], rec[6]):
            coords = [(rec[3] + x, rec[4] + y) for ring in rings for x, y in ring]
            triangles.extend(Polygon([coords[i] for i in t]) for t in cap)
        self.assertTrue(shapely.union_all(triangles).equals(_polygon(rec)))

    def test_explicit_assembly_can_date_an_undated_part(self):
        xml = """<osm version="0.6">
          <way id="8"><tag k="building" v="yes"/><tag k="start_date" v="1800"/><tag k="end_date" v="1875"/></way>
          <way id="9"><tag k="building:part" v="tower"/></way>
          <relation id="12"><member type="way" ref="8" role="outline"/><member type="way" ref="9" role="part"/>
          <tag k="type" v="building"/></relation></osm>"""
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "assembly.osm"
            path.write_text(xml)
            _, parents, _ = _relations(path)
        part = parents[9 * 4 + 1]
        self.assertEqual(_dates(part), (1800, 1875))
        self.assertEqual(part["source:building_relation"], "relation/12")
        self.assertEqual(part["source:building_outline"], str(8 * 4 + 1))

    def test_antimeridian_uses_local_edges(self):
        r = row(
            Polygon([(179.999, 0), (-179.999, 0), (-179.999, 0.001), (179.999, 0.001)])
        )
        self.assertLessEqual(max(abs(p[0]) for ring in r[5][0] for p in ring), 20000)

    def test_construction_and_ruins_have_independent_boundaries(self):
        r = row(box(0, 0, 0.001, 0.001))
        stages = _split_stages(
            r, {"start_date:construction": "1797", "ruins:start_date": "1884"}
        )
        self.assertEqual(
            [(v[1], v[2], v[9]) for v in stages],
            [(1797, 1800, 2), (1800, 1884, 0), (1884, 1900, 1)],
        )
