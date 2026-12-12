"""Only a measured pier area can support an over-water building."""

import json
import struct

import shapely as sh
import zstandard
from shapely.geometry import LineString, Polygon, box

from bake_metro_piers import PROJECT, _shore_parts, _district


def test_only_area_evidence_supports_roofs_and_holes_remain_open():
    deck = Polygon(
        box(0, 0, 0.001, 0.001).exterior, [box(0.0003, 0.0003, 0.0007, 0.0007).exterior]
    )
    pier = LineString([(0, 0), (0.002, 0)])
    buildings = [
        box(0.0001, 0.0001, 0.0002, 0.0002),
        box(0.0004, 0.0004, 0.0006, 0.0006),
        box(0.0008, 0.0001, 0.0011, 0.0003),
        box(0.0011, -0.00001, 0.0015, 0.00001),
    ]
    rows, audit = _district(
        {"area": deck, "line": pier},
        0,
        lambda _: [
            {"id": str(i), "geometry": geom.wkb_hex, "height": 6, "num_floors": None}
            for i, geom in enumerate(buildings)
        ],
    )
    assert audit["building_ids"] == ["0"]
    assert rows[-1][7] == 6
    assert rows[0][9] == 15
    assert len(rows[0][5][0]) == 2


def test_five_shipped_pier_surveys_match_audit_and_caps():
    audit = json.loads((PROJECT / "data/industry/modern/audit.json").read_bytes())
    data = (PROJECT / "crates/timefly/assets/modern-piers/0.ohb").read_bytes()
    count, *lengths = struct.unpack_from("<6I", data)
    assert count == 5
    offset = 24
    for (site, stats), length, expected in zip(
        audit["sites"].items(),
        lengths,
        [(16, 6, 0), (21, 37, 7), (7, 0, 0), (120, 1, 3), (1, 17, 0)],
        strict=True,
    ):
        assert (
            tuple(
                len(stats[k]) for k in ("polygon_ids", "centreline_ids", "building_ids")
            )
            == expected
        ), site
        rows = json.loads(zstandard.decompress(data[offset : offset + length]))
        offset += length
        assert set(stats["osm_records"]) == set(
            stats["polygon_ids"] + stats["centreline_ids"]
        )
        assert all("@" in ref for ref in stats["osm_records"].values())
        assert stats["shore_polygons"] > 0
        assert stats["shore_polygons"] == sum(row[9] == 18 for row in rows)
        assert (
            len(rows) == stats["deck_polygons"] + stats["shore_polygons"] + expected[2]
        )
        if site == "dar-es-salaam":
            _check_ferry_shores(rows)
        for row in rows:
            assert row[1:3] == [2026, 2027]
            assert row[9] in (15, 18) or (row[9] == 0 and row[7] > 0)
            for rings, triangles in zip(row[5], row[6], strict=True):
                shape = Polygon(rings[0], rings[1:])
                points = [p for ring in rings for p in ring]
                faces = [Polygon([points[i] for i in t]) for t in triangles]
                assert shape.is_valid and faces
                assert sum(t.area for t in faces) == shape.area
                assert sh.union_all(faces).equals(shape)
    assert offset == len(data)


def test_pier_shore_stops_at_real_water_and_cannot_support_buildings():
    # A separate island across the channel is near the pier but does not touch it.
    land = sh.union_all([box(0, -0.01, 0.01, 0.01), box(-0.0006, -0.01, -0.0004, 0.01)])
    pier = box(-0.0002, -0.00004, 0, 0.00004)
    access = list(_shore_parts(pier, land, 0, 0))
    strip = sh.union_all(access)
    assert land.covers(strip) and pier.touches(strip)
    assert 0.0019 < strip.bounds[2] < 0.0021
    assert not list(_shore_parts(box(-0.0002, -0.00004, -0.0001, 0.00004), land, 0, 0))
    footprint = box(0.0001, -0.00002, 0.0002, 0.00002)
    assert strip.covers(footprint)
    rows, audit = _district(
        {"area": pier},
        0,
        lambda _: [{"id": "house", "geometry": footprint.wkb_hex}],
        lambda *_: (access, {}),
    )
    assert audit["building_ids"] == [] and len(rows) == 1 + len(access)


def _check_ferry_shores(rows):
    def world(row):
        return sh.affinity.translate(
            Polygon(row[5][0][0], row[5][0][1:]), row[3], row[4]
        )

    land = sh.union_all([world(row) for row in rows if row[9] == 18])
    # Seven mapped decks reach the real coastline to within a coordinate
    # step. Keep both ferry landings and the headland behind the T pier.
    for row in rows:
        if row[9] == 15:
            assert land.distance(world(row)) <= 1
    for point in [
        (392951000, -68259000),
        (392975500, -68197000),
        (392978500, -68200500),
        (393016300, -68218000),
        # Kivukoni market approach beyond the old 220 m cutoff.
        (392997500, -68189000),
    ]:
        assert land.contains(sh.Point(point))
    # Open ferry water must remain clear of the shore overlay.
    assert land.disjoint(LineString([(392994000, -68205000), (392970000, -68230000)]))
