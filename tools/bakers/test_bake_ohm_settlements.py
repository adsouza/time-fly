import unittest

from shapely.geometry import Point, Polygon

from bake_ohm_settlements import Feature, _date_value, group_features, _interval, _mask


class SettlementEvidence(unittest.TestCase):
    def test_dates_preserve_subyear_periods_and_year_zero(self):
        self.assertEqual(_date_value("-0001"), -1)
        self.assertEqual(_date_value("0000-07-02"), 0.5)
        self.assertEqual(
            _interval({"start_date": "2008-08-25", "end_date": "2008-09-01"}, "place"),
            (2008 + 237 / 366, 2008 + 244 / 366),
        )
        self.assertEqual(
            _interval(
                {"start_date:edtf": "1850/1860", "end_date:edtf": "1870/1880"}, "place"
            ),
            (1860, 1870),
        )
        self.assertEqual(
            _interval({"start_date": "1800", "start_date:fixme": "arbitrary"}, "place"),
            "arbitrary-date",
        )
        self.assertEqual(
            _interval({"start_date": "1800"}, "abandoned:place"), "unknown-abandonment"
        )
        self.assertEqual(_interval({"end_date": "1500"}, "place"), "unknown-start")

    def test_identity_uses_the_place_itself_and_wraps_longitude(self):
        def node(i, name, lon, q):
            return Feature(
                i,
                {"name": name, "wikidata": q, "place:wikidata": "Q2679045"},
                "place",
                Point(lon, 10),
                span=(1800, 1900),
            )

        rows = {
            f.id: f
            for f in [
                node(4, "Port", 179.999, "Q1"),
                node(8, "Port", -179.999, "Q1"),
                node(12, "Farm", 179.999, "Q9"),
                node(16, "Port", 179.999, "Q8"),
            ]
        }
        groups = group_features(rows, [])
        self.assertEqual(
            sorted(sorted(f.id for f in g) for g in groups.values()),
            [[4, 8], [12], [16]],
        )

    def test_polygon_holes_remain_open(self):
        outer = [(0, 0), (0.01, 0), (0.01, 0.01), (0, 0.01)]
        hole = [(0.002, 0.002), (0.008, 0.002), (0.008, 0.008), (0.002, 0.008)]
        lat, lon, cell, half, occupied = _mask(Polygon(outer, [hole]))

        def index(x, y):
            return int((lat - y) * 111195 // cell + half) * 2 * half + int(
                (x - lon) * 111195 // cell + half
            )

        self.assertNotIn(index(0.005, 0.005), occupied)
        self.assertIn(index(0.001, 0.005), occupied)


if __name__ == "__main__":
    unittest.main()
