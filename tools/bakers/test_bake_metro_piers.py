"""Only a measured pier area can support an over-water building."""

import gzip
import json
import math
import struct
from itertools import islice

import pytest
import shapely as sh
import zstandard
from bake_metro_piers import (
    FRAMES_PER_PACK,
    PILOTS,
    PROJECT,
    _district,
    _shore,
    _shore_parts,
    _survey,
    _windows,
    cached,
)
from shapely.geometry import LineString, Polygon, box


def test_waterfront_extends_200_m_beyond_each_district():
    regions = _windows()
    districts = json.loads(
        (PROJECT / "data/buildings/modern/districts.json").read_bytes()
    )
    for district in districts:
        point, [(west, south, east, north)] = regions[district["id"]]
        assert point == district["center"]
        lat, lon = point
        sx = 111195 * math.cos(math.radians(lat))
        assert (north - lat) * 111195 == pytest.approx(5200)
        assert (lat - south) * 111195 == pytest.approx(5200)
        assert (east - lon) * sx == pytest.approx(5200)
        assert (lon - west) * sx == pytest.approx(5200)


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


def test_multipart_decks_reference_the_right_terminal_and_ignore_lines():
    first = box(0, 0, 0.001, 0.001)
    second = box(0.003, 0, 0.004, 0.001)
    line = LineString([(0.01, 0), (0.012, 0)])
    rows, stats = _district(
        {"area": sh.MultiPolygon([first, second]), "line": line},
        0,
        lambda _: [
            dict(
                id="terminal",
                geometry=second.buffer(-0.0001).wkb_hex,
                height=None,
                num_floors=2,
            )
        ],
    )
    assert stats["deck_polygons"] == 3
    assert rows[-1][17] == 1
    assert rows[-1][7] == 7.2
    lines, stats = _district({"line": line}, 0, None)
    assert len(lines) == 1 and not stats["building_ids"]


def test_overlapping_windows_do_not_duplicate_decks_or_invent_point_shapes(tmp_path):
    cached(
        tmp_path / "piers.zst",
        lambda: [
            dict(id="p", geometry=sh.Point(1, 1).wkb_hex),
            dict(id="other-window", geometry=box(0, 0, 1, 1).wkb_hex),
        ],
    )
    assert _survey(tmp_path, "here", (0, 0), {"other-window"}) == ([], {}, ["p"])


def _frames(n):
    root = PROJECT / "crates/timefly/assets/modern-piers"
    packs = range((n + FRAMES_PER_PACK - 1) // FRAMES_PER_PACK)
    assert {p.name for p in root.glob("*.ohb")} == {f"{i}.ohb" for i in packs}
    for i in packs:
        data = (root / f"{i}.ohb").read_bytes()
        count = min(n - i * FRAMES_PER_PACK, FRAMES_PER_PACK)
        size, *lengths = struct.unpack_from(f"<{count + 1}I", data)
        assert size == count
        offset = 4 * (count + 1)
        for length in lengths:
            yield json.loads(zstandard.decompress(data[offset : offset + length]))
            offset += length
        assert offset == len(data)


def _polygon(row):
    [rings] = row[5]
    [triangles] = row[6]
    shape = Polygon(rings[0], rings[1:])
    points = [p for ring in rings for p in ring]
    faces = [Polygon([points[i] for i in t]) for t in triangles]
    assert shape.is_valid and faces
    assert sum(t.area for t in faces) == shape.area
    assert sh.union_all(faces).equals(shape)
    return sh.affinity.translate(shape, row[3], row[4])


def test_shipped_pier_surveys_match_audit_bounds_and_caps():
    root = PROJECT / "data/industry/modern"
    audit = json.loads((root / "audit.json").read_bytes())
    index = json.loads((root / "index.json").read_bytes())
    sites = audit["sites"]
    assert tuple(islice(sites, 5)) == PILOTS
    assert {
        "accra",
        "kochi",
        "yangon",
        "toronto-1",
        "chicago-1",
        "nyc-1",
        "venice",
        "tokyo-bay",
        "sf-bay-area-1",
        "seattle-1",
        "hong-kong-1",
    } <= sites.keys()
    assert set(_windows()) == sites.keys() | set(audit["without_unique_geometry"])
    for stats, expected in zip(
        islice(sites.values(), 5),
        [(73, 121, 1), (61, 191, 12), (16, 3, 0), (241, 170, 13), (1, 39, 0)],
        strict=True,
    ):
        assert (
            tuple(stats[k] for k in ("areas", "centrelines", "buildings")) == expected
        )
    seen = set()
    with gzip.open(root / "sources.jsonl.gz") as ledger:
        sources = [json.loads(line) for line in ledger]
    for (site, stats), src, bounds, rows in zip(
        # The frames after the sites' are other harbours' (`bake_marina_docks.py`).
        sites.items(),
        sources,
        index[: len(sites)],
        islice(_frames(len(index)), len(sites)),
        strict=True,
    ):
        assert site == src["site"]
        areas, lines = src["polygon_ids"], src["centreline_ids"]
        assert stats["areas"] == len(areas)
        assert stats["centrelines"] == len(lines)
        assert stats["buildings"] == len(src["building_ids"])
        ids = areas | lines
        assert ids and seen.isdisjoint(ids) and areas.keys().isdisjoint(lines), site
        seen.update(ids)
        assert all("@" in ref for ref in ids.values())
        assert stats["shore_polygons"] == sum(row[9] == 18 for row in rows)
        assert stats["deck_polygons"] == sum(row[9] == 15 for row in rows)
        assert stats["buildings"] == sum(row[9] == 0 for row in rows)
        if site == "dar-es-salaam":
            _check_ferry_shores(rows)
        if site == "tokyo-1":
            _check_tokyo_banks(rows)
        if site == "rio-de-janeiro-1":
            _check_rio_shores(rows)
        shapes = []
        for i, row in enumerate(rows):
            assert row[:3] == [i, 2026, 2027]
            shape = _polygon(row)
            if row[9] == 0:
                deck = row[17]
                assert row[7] > 0 and 0 <= deck < i and rows[deck][9] == 15
                # A surveyed wall may round to the adjacent centimetre.
                assert shapes[deck].buffer(2).covers(shape), (site, i)
            else:
                assert row[9] in (15, 18)
            shapes.append(shape)
        assert [*sh.total_bounds(shapes), 2026, 2027] == bounds, site


def test_inland_pier_landings_do_not_fill_the_lake_or_its_basin():
    def feature(subtype, kind, geom):
        return {
            "subtype": subtype,
            "class": kind,
            "geometry": geom.wkb_hex,
            "id": subtype,
        }

    lake = box(-0.01, -0.01, 0, 0.01)
    basin = box(-0.001, 0.0002, 0.0008, 0.0006)
    features = {
        "land": [feature("land", "land", box(-1, -1, 1, 1))],
        "water": [
            feature("physical", "bay", box(-0.01, -0.01, 0.003, 0.01)),
            feature("lake", "lake", lake),
            feature("reservoir", "basin", basin),
        ],
    }
    pier = box(-0.001, -0.0001, 0.0001, 0.0001)
    shores, _ = _shore(0, 0, 220, features, pier)
    strip = sh.union_all(shores)
    assert strip.covers(sh.Point(0.0003, 0))
    assert strip.intersection(lake.union(basin)).area < 1e-16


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
    # The original seven ferry-area decks and five more reach the shore.
    # Six polygons in the southern harbour lie 6–143 m off mapped dry land.
    # Check their locations so a disconnected ferry landing cannot pass.
    decks = [world(row) for row in rows if row[9] == 15]
    offshore = [deck for deck in decks if land.distance(deck) > 1]
    assert len(decks) == 18 and len(offshore) == 6
    for point in [
        (392986680, -68424146),
        (392987384, -68427362),
        (392988490, -68445551),
        (392993654, -68437728),
        (392996292, -68440168),
        (392998933, -68507914),
    ]:
        assert any(deck.contains(sh.Point(point)) for deck in offshore)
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


def _check_tokyo_banks(rows):
    land = sh.union_all([_polygon(row) for row in rows if row[9] == 18])
    # Road 714702060 reaches both ends of the first bridge. Test the
    # divided crossing upstream too, without filling either waterway.
    for approach in [
        [(1397900391, 356835792), (1397907364, 356830258), (1397910261, 356828689)],
        [(1397927642, 356819583), (1397928661, 356818929), (1397934616, 356817186)],
        [(1397907364, 356868514), (1397907794, 356867948)],
        [(1397929198, 356878840), (1397929573, 356878274)],
    ]:
        assert land.covers(LineString(approach))
    for crossing in [
        [(1397913000, 356827000), (1397923000, 356822000)],
        [(1397917000, 356873000), (1397925000, 356876000)],
    ]:
        assert land.disjoint(LineString(crossing))


def _check_rio_shores(rows):
    land = sh.union_all([_polygon(row) for row in rows if row[9] == 18])
    # Street centrelines from the shipped 2026 road frames, in 1e-7 degrees.
    # Follow the southern quay (297263010), the causeway around the bend
    # and the road on Ilha Fiscal (152215220). Allow 10 cm for rounding.
    street = LineString(
        [
            (-431737965, -228978018),
            (-431713289, -228986122),
            (-431678903, -228997093),
            (-431678045, -228997142),
            (-431677133, -228997044),
            (-431676543, -228996549),
            (-431676006, -228995907),
            (-431668920, -228976832),
            (-431667155, -228972039),
            (-431666511, -228971841),
            (-431659591, -228969765),
            (-431660664, -228966751),
            (-431667584, -228968579),
            (-431666511, -228971841),
        ]
    )
    assert land.buffer(10).covers(street)
    # Neither the harbour off Praça XV nor the water inside the bend
    # should acquire a land surface.
    assert land.disjoint(
        LineString([(-431739000, -228993000), (-431710000, -229000000)])
    )
    assert land.disjoint(
        LineString([(-431706000, -228980000), (-431684000, -228988000)])
    )


def test_island_street_cannot_claim_open_water_or_the_clipped_mainland():
    pier = box(-0.001, -0.0001, 0.0001, 0.0001)
    land = {
        "id": "mainland",
        "subtype": "land",
        "class": "land",
        "geometry": box(0, -1, 1, 1).wkb_hex,
    }
    for point in [(-0.002, 0), (0.002, 0)]:
        with pytest.raises(ValueError, match="missing or clipped"):
            _shore(
                0, 0, 220, {"land": [land], "water": []}, pier, island_streets=[point]
            )
