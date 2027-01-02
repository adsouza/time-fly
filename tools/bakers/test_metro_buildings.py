"""Recheck the shipped windows and exercise the independent TMB2 reader."""

import json
import struct

import numpy as np
import pytest
import shapely
from shapely.affinity import rotate, translate
import zstandard

import metro_wings
import open_buildings
import modern_road_codec

from bake_metro_buildings import (
    FITTED_WINGS,
    _fit_wings,
    METRES,
    PART,
    NAMED,
    RECORD,
    ROOT,
    bounds,
    bundles,
    estimates,
    heights,
    national_estimates,
    proxies,
    windows,
)


def test_height_precedence():
    records = [
        dict(height=45, num_floors=3),
        dict(height=None, num_floors=5),
        dict(height=9999, num_floors=None),
        dict(height=0, num_floors=0),
        dict(height=None, num_floors=None, estimate=7.5),
        dict(height=None, num_floors=2, estimate=30),
    ]
    raster = dict(transform=[1, 0, 0, 0, -1, 1], cells=[[10, 20, 30, 0, 40, 50]])
    h, counts = heights(records, np.arange(6), np.ones(6), raster)
    assert h.tolist() == [45, 18, 30, 12, 7.5, 7.2]
    assert counts == dict(
        reported=1, floors=2, open_buildings_2023=1, ghsl_2018=1, default=1
    )


def test_google_heights_fill_in_only_what_nobody_recorded(tmp_path, monkeypatch):
    def row(key, half, **known):
        box = shapely.box(-half / METRES, -half / METRES, half / METRES, half / METRES)
        return dict(dict(id=key, geometry=box.wkb_hex, height=None, num_floors=None), **known)

    raw = [
        row("recorded", 5, height=9),
        row("floors", 5, num_floors=2),
        row("tower", 5),
        row("low", 5),
        row("missed house", 5),
        row("blank house", 5),
        row("missed block", 20),
        row("off the map", 5),
        row("beside a tower", 5),
        row("narrow beside a tower", 3.5),
        row("shed", 2.9),
    ]
    nan = np.nan
    bbox = (-0.05, -0.05, 0.05, 0.05)
    asked = []

    def survey(cache, bbox, shapes):
        asked.append(len(shapes))
        return (
            np.array([30, 2, 0.5, 0, 0.5, nan, 60, 60]),
            np.array([31.26, 2.4, 0.9, nan, 0.9, nan, 80, 80]),
            None,
        )

    monkeypatch.setattr(open_buildings, "survey", survey)
    assert estimates(tmp_path, bbox, raw) == {
        "tower": 31.3,
        "low": 3.6,
        "missed house": 3.6,
        "blank house": 3.6,
        "beside a tower": 40,
        "narrow beside a tower": 21,
    }
    # Nor does it ask about a footprint too small to draw.
    assert asked == [8]
    assert estimates(tmp_path, bbox, raw[:2]) == {}


def test_national_height_precedence():
    records = [
        dict(height=45, num_floors=3, national_source="plateau_lod1", national_height=60),
        dict(height=None, num_floors=5, national_source="plateau_lod1", national_height=60),
        dict(height=None, num_floors=None, national_source="plateau_lod1", national_height=31.2, estimate=9.0),
        dict(height=None, num_floors=None, national_source="bag3d_2025", national_height=18.5, estimate=9.0),
        dict(height=None, num_floors=None, national_source="ign_bdtopo", national_height=22.0, estimate=9.0),
        dict(height=None, num_floors=None, national_source="cnbh_10m", national_height=26.4, estimate=9.0),
        dict(height=None, num_floors=None, national_source="plateau_lod1", national_height=999.0, estimate=7.5),
        dict(height=None, num_floors=None),
        dict(height=0, num_floors=0),
    ]
    raster = dict(transform=[1, 0, 0, 0, -1, 1], cells=[[10, 20, 30, 40, 50, 60, 70, 80, 0]])
    h, counts = heights(records, np.arange(9), np.ones(9), raster)
    assert h.tolist() == [45, 18, 31.2, 18.5, 22.0, 26.4, 7.5, 80, 12]
    assert counts == dict(
        reported=1,
        floors=1,
        plateau_lod1=1,
        bag3d_2025=1,
        ign_bdtopo=1,
        cnbh_10m=1,
        open_buildings_2023=1,
        ghsl_2018=1,
        default=1,
    )
    # Replacing a parent carrying a national height with parts subtracts it cleanly.
    parent = dict(
        id="P",
        geometry=shapely.box(-30 / METRES, -20 / METRES, 30 / METRES, 20 / METRES).wkb_hex,
        height=None,
        num_floors=None,
        national_source="plateau_lod1",
        national_height=24.0,
    )
    grid = dict(transform=[1, 0, -0.5, 0, -1, 0.5], cells=[[40]])
    _, part_counts, _ = proxies([parent], grid, [(-0.1, -0.1, 0.1, 0.1)], [], parts=[_part("t", 80)])
    assert part_counts.get("plateau_lod1", 0) == 0
    assert part_counts["part_height"] == part_counts["podium"] == 1


def test_national_estimates_rules_and_sliver_guard(tmp_path):
    def row(key, hw, hh, **known):
        box = shapely.box(-hw / METRES, -hh / METRES, hw / METRES, hh / METRES)
        return dict(dict(id=key, geometry=box.wkb_hex, height=None, num_floors=None), **known)

    raw = [
        row("recorded", 10, 10, height=12),
        row("vec_ok", 10, 10),
        row("vec_low", 10, 10),
        row("vec_sliver", 1.5, 12),  # 72 m², narrow=3.0 m -> 60m > 8*3m rejected
        row("raster_ok", 10, 10),
        row("raster_tall", 4, 4),  # narrow = 8m -> cap 4*8 = 32m
        row("raster_low", 10, 10),  # area 400 >= 250 m² and < 2.0 m -> skipped
        row("raster_missed_big", 12, 12),  # area 576 >= 250 m² and < 2.0 m -> skipped
        row("raster_missed_small", 5, 5),  # area 100 < 250 m² and < 2.0 m -> clamped to 3.6 m
        row("tiny", 2, 2),  # area 16 < 36 m² -> ignored
    ]

    class FakeVec:
        SOURCE = "plateau_lod1"

        @staticmethod
        def covers(_bbox):
            return True

        @staticmethod
        def survey(_cache, _bbox, shapes):
            assert len(shapes) == 8
            return np.array([42.5, 1.2, 60.0, np.nan, np.nan, np.nan, np.nan, np.nan])

    class FakeRaster:
        SOURCE = "cnbh_10m"

        @staticmethod
        def covers(_bbox):
            return True

        @staticmethod
        def survey(_cache, _bbox, shapes):
            # vec_sliver remains unmatched after FakeVec and receives NaN from FakeRaster.
            assert len(shapes) == 6
            return np.array([np.nan, 18.0, 55.0, 1.2, 1.2, 1.2])

    out = national_estimates(tmp_path, (-0.05, -0.05, 0.05, 0.05), raw, providers=(FakeVec, FakeRaster))
    assert out == {
        "vec_ok": ["plateau_lod1", 42.5],
        "vec_low": ["plateau_lod1", 2.5],
        "raster_ok": ["cnbh_10m", 18.0],
        "raster_tall": ["cnbh_10m", 32.0],
        "raster_missed_small": ["cnbh_10m", 3.6],
    }
    assert "raster_low" not in out
    assert "raster_missed_big" not in out
    assert "vec_sliver" not in out
    assert "recorded" not in out
    assert "tiny" not in out


def test_bundles_target_packs_preserves_pack_count():
    n = 200
    records = np.zeros(n, dtype=RECORD)
    records["lon"] = np.arange(n, dtype=np.int32) * 100 + 1390000000
    records["lat"] = np.arange(n, dtype=np.int32) * 50 + 350000000
    records["a"] = 100
    records["b"] = 80
    records["bearing"] = 150
    records["height"] = 120
    default_packs = list(bundles(records))
    assert len(default_packs) == 1
    split_packs = list(bundles(records, target_packs=2))
    assert len(split_packs) == 2
    expected = np.concatenate(list(decode(default_packs[0][1])))
    actual = np.concatenate([np.concatenate(list(decode(blob))) for _, blob in split_packs])
    assert len(actual) == len(expected) == n
    assert np.array_equal(actual, expected)
    for box, blob in split_packs:
        rows = np.concatenate(list(decode(blob)))
        assert bounds(rows) == box


def test_centres_bearings_overlap_and_named_sites():
    shape = rotate(shapely.box(-20 / METRES, -5 / METRES, 20 / METRES, 5 / METRES), 30)

    def row(key, x=0):
        return dict(
            id=key,
            geometry=translate(shape, xoff=x).wkb_hex,
            height=42,
            num_floors=None,
        )

    raw = [
        row("a"),
        row("a"),
        row("prior", -0.04),
        row("outside", 0.1),
        *map(row, NAMED),
    ]
    grid = dict(transform=[1, 0, -0.5, 0, -1, 0.5], cells=[[12]])
    data, counts, buildings = proxies(
        raw, grid, [(-0.05, -0.1, 0.05, 0.1)], [(-0.05, -0.1, -0.03, 0.1)]
    )
    assert buildings == 1
    assert data.tolist() == [(0, 0, 200, 50, 600, 420, 0)]
    assert counts["reported"] == 1


def decode(pack):
    magic, n = struct.unpack_from("<4sI", pack)
    assert magic == b"TMB2" and 1 <= n <= 32
    offset = 8 + n * 4
    for size in struct.unpack_from(f"<{n}I", pack, 8):
        rect = struct.unpack_from("<4i2d", pack, offset)
        raw = zstandard.ZstdDecompressor().decompress(pack[offset + 32 : offset + size])
        matrix = np.frombuffer(raw, dtype="u1").reshape(18, -1).T.copy()
        records = matrix.view(RECORD).ravel()
        for field in ("lon", "lat"):
            np.cumsum(records[field], out=records[field])
        assert 1 <= len(records) <= 512
        assert bounds(records) == list(rect)
        assert np.all(records["bearing"] < 1800)
        assert np.all((records["base"] == 0) | (records["base"] >= PART))
        assert np.all((records["base"] & (PART - 1)) < records["height"])
        assert np.all(
            (records["height"] > 0)
            & (records["b"] > 0)
            & (records["a"] >= records["b"])
        )
        offset += size
        yield records
    assert offset == len(pack)


def test_fitted_wings_leave_courtyards_and_concave_entrances_open():
    shape = shapely.box(0, 0, 130, 80).difference(
        shapely.union_all([shapely.box(20, 20, 40, 60), shapely.box(90, 30, 140, 50)])
    )
    shape = rotate(shape, 38, origin=(0, 0))
    wings = _fit_wings(shape, np.zeros(2), np.ones(2), 38, 5)
    assert shapely.covers(shape, wings).all()
    union = shapely.union_all(wings)
    assert union.area > 0.7 * shape.area
    assert np.isclose(union.area, shapely.area(wings).sum())


def test_victoria_wharf_keeps_the_access_roads_clear():
    # East and north in metres from the basin camera. These four-metre street
    # segments enter the recesses in the two original Overture footprints.
    roads = shapely.MultiLineString(
        [
            [(-387.37, -105.36), (-355.68, -146.44), (-323.01, -133.08)],
            [(-64.58, 6.04), (-69.52, 0.10)],
            [(-66.05, -3.86), (-60.12, 1.59), (-57.15, 7.53)],
        ]
    ).buffer(2)
    audit = json.loads((ROOT / "data/buildings/modern/audit.json").read_bytes())
    pack = audit["approaches"]["cape-town-1"]["first_pack"]
    path = ROOT / f"crates/timefly/assets/modern-buildings/{pack}.ohb"
    data = np.concatenate(list(decode(path.read_bytes())))
    east = (data["lon"] * 1e-7 - 18.422830) * METRES * np.cos(np.radians(33.9026))
    north = (data["lat"] * 1e-7 + 33.902600) * METRES
    for height, bounds_m, minimum in [
        (72, (-400, -260, -40, 60), 38000),
        (216, (-125, -90, 40, 50), 4500),
    ]:
        selected = (data["height"] == height) & shapely.contains_xy(
            shapely.box(*bounds_m), east, north
        )
        wings = []
        for i in np.flatnonzero(selected):
            row = data[i]
            a, b = row["a"] / 10, row["b"] / 10
            rect = rotate(shapely.box(-a, -b, a, b), 90 - row["bearing"] / 10)
            wings.append(translate(rect, east[i], north[i]))
        footprint = shapely.union_all(wings)
        assert footprint.area >= minimum
        assert footprint.disjoint(roads)


def test_ground_street_strips_use_full_width_and_flat_ends(tmp_path, monkeypatch):
    # A bridge, tunnel, path and zero-length segment leave ground-level
    # buildings intact. The centreline of the street lies outside the lot.
    rows = [
        [i, 2026, 2027, 6, 1, crossing, 0, path, [[0, y], [length, y]]]
        for i, (crossing, path, y, length) in enumerate(
            [
                (0, 0, 0, 100),
                (1, 0, 5, 100),
                (2, 0, 6, 100),
                (0, 1, 7, 100),
                (0, 0, 8, 0),
            ]
        )
    ]
    bounds = [0, 0, 100, 8, 2026, 2027]
    frame = struct.pack("<4i2d", *bounds) + zstandard.compress(
        modern_road_codec.encode(rows)
    )
    folder = tmp_path / "crates/timefly/assets/modern-roads"
    folder.mkdir(parents=True)
    (folder / "0.rds").write_bytes(struct.pack("<4sII", b"TRD1", 1, len(frame)) + frame)
    monkeypatch.setattr(metro_wings, "ROOT", tmp_path)
    monkeypatch.setattr(metro_wings, "_road_index", lambda: [bounds])
    tree = metro_wings.streets(
        [shapely.box(10, 2, 20, 4)], np.zeros(2), np.full(2, 1e7)
    )
    assert len(tree) == 1
    assert tree.geometries[0].equals_exact(
        shapely.box(0, -3, 100, 3), 1e-8, normalize=True
    )


def test_street_fit_preserves_parent_and_recess_after_packing(monkeypatch):
    site = shapely.box(-70, -40, 70, 40).difference(shapely.box(12, 0, 71, 41))
    road = shapely.box(18, 10, 90, 16)
    grid = dict(transform=[1, 0, -0.5, 0, -1, 0.5], cells=[[25]])

    def bake(streets, scale=1, parts=()):
        monkeypatch.setattr(metro_wings, "streets", lambda *_: shapely.STRtree(streets))
        shape = shapely.transform(site, lambda xy: xy * scale / METRES)
        parent = dict(id="P", geometry=shape.wkb_hex, height=32, num_floors=None)
        audit = {}
        rows, counts, buildings = proxies(
            [parent],
            grid,
            [(-0.1, -0.1, 0.1, 0.1)],
            [],
            parts=parts,
            street_audit=audit,
        )
        assert buildings == 1 and len(rows) == sum(counts.values())
        return rows, audit

    baseline, _ = bake([])
    fitted, audit = bake([road])

    def faces(rows):
        return metro_wings.rectangles(rows, np.zeros(2), np.full(2, METRES))

    assert faces(baseline)[0].intersects(road)
    assert audit == dict(large=1, conflicts=1, fitted=1, wings=len(fitted))
    assert 1 < len(fitted) <= 12
    assert np.all(fitted["height"] == 320) and np.all(fitted["base"] == 0)
    footprint = shapely.union_all(faces(fitted))
    assert site.covers(footprint) and footprint.disjoint(road)
    assert footprint.area >= site.area * metro_wings.MIN_COVERAGE
    assert np.array_equal(fitted, bake([road])[0])

    # A street through the actual site is ambiguous. Skip small buildings
    # and keep measured parts even when a single rectangle would conflict.
    assert np.array_equal(baseline, bake([road, shapely.box(-60, -20, 65, 0)])[0])
    assert bake([road], scale=0.4)[1]["large"] == 0
    stack, stats = bake([road], parts=[_part("tower", 100)])
    assert stats["large"] == 0 and np.all(stack["base"] >= PART)


def _check_district(key, target, boxes, assets, index):
    # Overlapping windows assign buildings to the first owner. Shibuya owns
    # much of central Shinjuku, so use the spatial index as the game does.
    lat, lon = target
    [(west, south, east, north)] = boxes
    sx = METRES * np.cos(np.radians(lat))
    assert np.isclose((north - south) * METRES, 10000)
    assert np.isclose((east - west) * sx, 10000)
    frames = []
    for i, (w, s, e, n, _, _) in enumerate(index):
        if (
            w <= east * 1e7
            and e >= west * 1e7
            and s <= north * 1e7
            and n >= south * 1e7
        ):
            frames.extend(decode((assets / f"{i}.ohb").read_bytes()))
    data = np.concatenate(frames)
    dx = np.abs(data["lon"] * 1e-7 - lon) * sx
    dy = np.abs(data["lat"] * 1e-7 - lat) * METRES
    inside = (dx <= 5000) & (dy <= 5000)
    assert np.any(dx * dx + dy * dy < 1500**2), key
    assert np.any(inside & (dx > 4000)), key
    assert np.any(inside & (dy > 4000)), key
    if key in {
        "district-yokohama",
        "district-dubai-marina",
        "district-doha-west-bay",
        "district-tokyo-shinjuku",
        "district-paris-la-defense",
        "district-london-canary-wharf",
    }:
        core = (dx <= 1500) & (dy <= 1500)
        assert np.sum(core & (data["height"] >= 1000)) >= 10, key


# Cities that sank: no building of today stands there to survey.
# Two sunken cities, and a fortress drowned by Lake Nasser.
UNDER_THE_SEA = {"canopus", "thonis-heracleion", "buhen-fortress"}
# Offshore oil rigs standing in the sea (no city buildings to survey) and
# onshore oilfield landmarks not yet included in a modern building survey bake.
OIL_RIG_SITES = {
    "drake-well",
    "spindletop",
    "summerland-oil-field",
    "bibi-heybat",
    "neft-dashlari",
    "ship-shoal-32",
    "ekofisk",
    "troll-a",
    "hibernia",
    "thunder-horse",
}
# Remote Paleolithic cave sites outside modern city building surveys.
HOMININ_CAVE_SITES = {
    "denisova-cave",
    "liang-bua",
    "shanidar-cave",
}


def test_model_windows_cover_every_catalog_anchor():
    landmarks = ROOT / "data/landmarks"
    entries = json.loads((landmarks / "landmarks.json").read_bytes())["entries"]
    entries += json.loads((landmarks / "stadiums.json").read_bytes())["stadiums"]
    routes = {key: boxes for key, _, boxes in windows()}
    margin = 1000 / METRES

    def covers(boxes, anchor):
        lat, lon = anchor
        dx = margin / np.cos(np.radians(lat))
        return any(
            w <= lon - dx and e >= lon + dx and s <= lat - margin and n >= lat + margin
            for w, s, e, n in boxes
        )

    def surveyed(anchor):
        """Whether the windows cover the ground round an anchor between them.

        They need not do so alone: in the middle of a big city many windows meet.
        """
        lat, lon = anchor
        dx = margin / np.cos(np.radians(lat))
        west, south, east, north = lon - dx, lat - margin, lon + dx, lat + margin
        near = [
            (w, s, e, n)
            for boxes in routes.values()
            for w, s, e, n in boxes
            if w < east and e > west and s < north and n > south
        ]
        # The windows' edges cut the ground into cells, each wholly in a window or out of it.
        xs = sorted({west, east, *(x for w, _, e, _ in near for x in (w, e) if west < x < east)})
        ys = sorted({south, north, *(y for _, s, _, n in near for y in (s, n) if south < y < north)})
        return all(
            any(w <= x0 and x1 <= e and s <= y0 and y1 <= n for w, s, e, n in near)
            for x0, x1 in zip(xs, xs[1:])
            for y0, y1 in zip(ys, ys[1:])
        )

    by_id = {}
    for entry in entries:
        by_id.setdefault(entry["id"], []).append(entry["anchor"])
        if entry["id"] in UNDER_THE_SEA | OIL_RIG_SITES | HOMININ_CAVE_SITES:
            continue
        assert surveyed(entry["anchor"]), entry["id"]

    assigned = set()
    for filename in ("models.json", "model-edges.json", "model-additions.json", "rock-art.json", "rock-art-2.json", "rock-art-3.json", "rock-art-4.json", "waterloo.json", "pisa.json", "mines.json", "sedlec.json", "mines-2.json", "yogini.json", *(p.name for p in sorted((ROOT / "data/buildings/modern").glob("heritage-*.json")))):
        path = ROOT / "data/buildings/modern" / filename
        for site in json.loads(path.read_bytes()):
            boxes = routes["model-" + site["id"]]
            assert site["models"]
            for key in site["models"]:
                assert key not in assigned
                assigned.add(key)
                (anchor,) = by_id[key]
                assert covers(boxes, anchor), key
    assert len(assigned) == 2749

    travel = json.loads((ROOT / "data/buildings/modern/travel.json").read_bytes())
    assert {site["id"] for site in travel} == {"tunis", "carthage"} | {
        f"t{i:03}" for i in range(1, 129)
    }
    natural = json.loads((ROOT / "data/buildings/modern/natural.json").read_bytes())
    assert [site["id"] for site in natural] == [
        "semuc-champey", "millpu", "rotomahana", "huanglong", "pamukkale", "plitvice"
    ]
    arctic = json.loads((ROOT / "data/buildings/modern/arctic.json").read_bytes())
    assert [site["id"] for site in arctic] == ["murmansk", "norilsk", "talnakh", "tromso"]
    for site in arctic:
        boxes = routes["arctic-" + site["id"]]
        assert all(covers(boxes, (lat, lon)) for _, lat, lon in site["sites"])
    downtowns = json.loads((ROOT / "data/buildings/modern/metro-downtowns.json").read_bytes())
    assert len(downtowns) == len({site["id"] for site in downtowns}) == 56
    for site in downtowns:
        boxes = routes["downtown-" + site["id"]]
        assert all(covers(boxes, (lat, lon)) for _, lat, lon in site["sites"])
    more = json.loads((ROOT / "data/buildings/modern/metro-downtowns-2.json").read_bytes())
    assert [site["name"] for site in more] == ["Riyadh", "Surabaya", "Bengaluru"]
    for site in more:
        boxes = routes["downtown-" + site["id"]]
        assert all(covers(boxes, (lat, lon)) for _, lat, lon in site["sites"])
    jersey = json.loads((ROOT / "data/buildings/modern/jersey-city.json").read_bytes())
    assert [site["id"] for site in jersey] == ["jersey-city-bayonne"]
    for site in jersey:
        boxes = routes["gap-" + site["id"]]
        assert all(covers(boxes, (lat, lon)) for _, lat, lon in site["sites"])
    neighbourhoods = json.loads(
        (ROOT / "data/buildings/modern/neighbourhoods.json").read_bytes()
    )
    assert [site["id"] for site in neighbourhoods] == [
        "bronx-zoo", "coney-island", "midway", "galveston", "beverly-hills",
        "venice-beach", "fort-worth", "coral-gables", "fort-lauderdale", "buckhead",
        "old-town-alexandria",
    ]
    towns = json.loads((ROOT / "data/buildings/modern/escalator-towns.json").read_bytes())
    assert [site["id"] for site in towns] == ["barcelona-north", "santander", "eibar"]
    gaps = json.loads((ROOT / "data/buildings/modern/city-gaps.json").read_bytes())
    assert [site["id"] for site in gaps] == [
        "delhi-gurgaon",
        "delhi-noida",
        "mumbai-haji-ali",
        "mumbai-powai",
        "pune-koregaon-park",
        "kolkata-dakshineswar",
        "kolkata-new-town",
        "kolkata-kalighat",
        "bengaluru-electronic-city",
        "bengaluru-whitefield",
        "bengaluru-koramangala",
        "hyderabad-hitec-city",
        "hyderabad-hussain-sagar",
        "manila-makati",
        "manila-mall-of-asia",
        "rio-de-janeiro-barra",
        "fortaleza-castelao",
        "medellin-poblado",
        "jeddah-corniche",
        "lagos-lekki",
        "lagos-ikoyi",
        "lagos-ikeja",
        "karachi-clifton",
        "guadalajara-tlaquepaque",
        "guadalajara-zapopan",
        "monterrey-san-pedro",
        "tehran-tajrish",
        "cape-town-robben-island",
        "cape-town-muizenberg",
        "moscow-vdnkh",
        "moscow-kolomenskoye",
    ]
    historic = json.loads(
        (ROOT / "data/buildings/modern/historic-cities.json").read_bytes()
    )
    assert [site["id"] for site in historic] == [
        "suzhou-old-town",
        "suzhou-baodai",
        "yazd-old-town",
        "yazd-towers-of-silence",
        "mexico-city-guadalupe",
        "mexico-city-aicm-neza",
        "mexico-city-iztapalapa",
        "mexico-city-xochimilco",
        "mexico-city-ecatepec",
        "istanbul-fatih",
        "istanbul-camlica",
        "istanbul-bosphorus",
        "istanbul-yss-bridge",
        "beijing-lugou-bridge",
        "beijing-ming-tombs",
        "delhi-nizamuddin-lodhi",
        "delhi-tughlaqabad",
        "delhi-wazirabad",
        "lima-callao-airport",
        "lima-san-juan-lurigancho",
        "lima-cajamarquilla",
        "lima-norte-comas",
        "lima-sur-ves",
        "lima-pachacamac",
        "hanoi-co-loa",
        "xian-qujiang-dayanta",
        "xian-gaoxin-cbd",
        "xian-han-changan",
        "xian-banpo",
        "xian-olympic-center",
        "uruk-warka",
        "babylon-hillah",
        "nineveh-mosul",
        "hattusa-bogazkale",
        "linzi-zibo",
        "mari-tell-hariri",
        "amarna-tell-el-amarna",
        "caral-supe",
        "mycenae-mykines",
        "nimrud-kalhu",
        "khorsabad-dur-sharrukin",
        "catalhoyuk-cumra",
        "kairouan",
        "hoi-an",
        "luang-prabang",
        "bhaktapur",
        "jaisalmer",
        "pingyao",
        "gyeongju",
        "ghadames",
        "stone-town",
        "harar",
        "ilha-mocambique",
        "saint-louis-senegal",
        "ollantaytambo",
        "fes-el-bali",
        "lamu",
        "taos-pueblo",
        "acoma-pueblo",
        "uxmal",
    ]
    for prefix, sites in [
        ("travel-", travel),
        ("natural-", natural),
        ("neighbourhood-", neighbourhoods),
        ("gap-", gaps),
        ("gap-", towns),
        ("historic-", historic),
    ]:
        for site in sites:
            boxes = routes[prefix + site["id"]]
            assert site["sites"]
            for label, lat, lon in site["sites"]:
                assert covers(boxes, (lat, lon)), label


def test_mapped_buildings_around_models():
    catalog = ROOT / "data/landmarks"
    sites = json.loads((catalog / "landmarks.json").read_bytes())["entries"]
    sites += json.loads((catalog / "stadiums.json").read_bytes())["stadiums"]
    lat, lon = np.array([site["anchor"] for site in sites]).T
    x, y = lon * 1e7, lat * 1e7
    dy = 1000 * 1e7 / METRES
    dx = dy / np.cos(np.radians(lat))
    nearby = shapely.STRtree(shapely.box(x - dx, y - dy, x + dx, y + dy))
    found = np.zeros(len(sites), dtype=bool)
    assets = ROOT / "crates/timefly/assets/modern-buildings"
    index = json.loads((ROOT / "data/buildings/modern/index.json").read_bytes())
    for j, (w, s, e, n, start, end) in enumerate(index):
        assert (start, end) == (2026, 2027)
        ids = nearby.query(shapely.box(w, s, e, n))
        if found[ids].all():
            continue
        data = np.concatenate(list(decode((assets / f"{j}.ohb").read_bytes())))
        for i in ids[~found[ids]]:
            east = (data["lon"] - x[i]) / dx[i]
            north = (data["lat"] - y[i]) / dy
            found[i] = np.any(east**2 + north**2 <= 1)
    # No mapped parent >= 36 square metres within 1 km in this release.
    assert {sites[i]["id"] for i in np.flatnonzero(~found)} == UNDER_THE_SEA | OIL_RIG_SITES | HOMININ_CAVE_SITES | {
        "stonehenge",
        "delta-oesterdam",
        # In the middle of the St. Lawrence.
        "crossing-montreal-estacade",
        "pueblo-bonito",
        # These former silica springs are on the present-day lakeshore.
        "pink-terrace",
        "white-terrace",
        # Rock art in open desert and on the Tassili plateau.
        "dabous-giraffes",
        "sefar-great-god",
        # In a forest reserve and a canyon, with only small huts near.
        "cerro-azul-lindosa",
        "cueva-pintada",
        # In the Ennedi and Acacus deserts and on summer pasture in the Altai.
        "manda-gueli",
        "uan-muhuggiag",
        "tsagaan-salaa",
        # On a bare cape of the Calanques.
        "cosquer",
        # Alone above its valley.
        "kaldar-cave",
        # In an empty desert valley.
        "purron-dam",
        # In the rain forest of Manú and the cloud forest of the Río Abiseo.
        "pusharo-petroglyphs",
        "gran-pajaten",
        # In forest far from any house, and on ice.
        "pala-u",
        "hamiguitan",
        "carstensz-glacier",
        # On the steppe inside a city that is only grass.
        "xanadu-muqing-pavilion",
        # Two rocks out in Hạ Long Bay, and a cave far inside the jungle.
        "ha-long-fighting-cocks",
        "son-doong",
        # In Mongolia: stones on the steppe, a glade of graves, and a pass.
        "uushigiin-ovor",
        "gol-mod-tomb",
        "bosgo-ovoo",
        # A cliff in the empty desert, and a town the desert took back.
        "hima-petroglyphs",
        "qaryat-al-faw",
        # A village whose houses are holes in a hill, and a desert gorge.
        "maymand",
        "wadi-wurayah-falls",
        "tiwega-furnaces",
        # A heap of shells among mangroves.
        "dioron-boumak",
        # Bare hills, and two high edges far from any town.
        "fincha-habera",
        "hadar-lucy",
        "jinbar-falls",
        # A camp among the dunes.
        "khomani-camp",
        # An empty village on a small island of Haida Gwaii.
        "sgang-gwaay",
        # Red rocks with no house near them.
        "murujuga",
        # A chief's burial island, reached by boat.
        "eretoka",
        # A plane on top of a table mountain.
        "jimmie-angels-plane",
        # No house for a kilometre: rocks, cliffs and caves around the world.
        "rabbitkettle-tufa-mound",
        "lena-pillars",
        # No house for a kilometre: China's mountains.
        "jianglang-peaks",
        # No house for a kilometre: mountains and glaciers around the world.
        "margherita-peak",
        # No house for a kilometre: deserts around the world.
        "maheno-wreck",
        "shahdad-kaluts",
        "tree-of-tenere",
        "cerro-colorado-crater",
        "deadvlei",
        "lencois-lagoons",
        "uruq-dunes",
        "ounianga-lakes",
        "singing-dune",
        # No house for a kilometre: fossil beds around the world.
        "riversleigh-bluff",
        "vaureal-falls",
        "makhonjwa-cableway",
        # No house for a kilometre: African grassland and lakes.
        "central-island-craters",
        "manovo-koumbala",
        "selous-grave",
        "great-nile-migration",
        "bogoria-geysers",
        "djoudj-pelicans",
        # No house for a kilometre: forests of the Congo and Guinea.
        "salonga-bonobos",
        "tai-nut-crackers",
        "mount-nimba",
        # No house for a kilometre: southern and eastern African wilds.
        "bwindi-buhoma",
        "kosi-fish-traps",
        "okavango-mokoro",
        # No house for a kilometre: reefs and islands of the west.
        "barcena-volcano",
        "darwins-arch",
        "xlapak-canal",
        # No house for a kilometre: reefs and islands of the east.
        "jellyfish-lake",
        "socotra-dragon-trees",
        # No house for a kilometre: coasts and wetlands.
        "shekhertek-temple",
        "tiaozini-birds",
        # No house for a kilometre: cold and lonely islands.
        "lusitania-bay-penguins",
        "campbell-loneliest-tree",
        "henderson-north-beach",
        "balls-pyramid",
        # No house for a kilometre: the Amazon and Atlantic forests.
        "emas-mounds",
        "voltzberg",
        "alerce-abuelo",
        "chiribiquete",
        "arcoiris-falls",
        # No house for a kilometre: the Central American and Caribbean forests.
        "boiling-lake",
        "rio-platano-carvings",
        "nanny-town",
        # No house for a kilometre: the forests of East Asia and Oceania.
        "wuyipeng-pandas",
        "anmon-falls",
        "jomon-sugi",
        "minamijima",
        "kinsakubaru",
        # No house for a kilometre: the steppes, mountains and forests of inner Asia.
        "tigrovaya-balka",
        "golestan-forest",
        "aksu-canyon",
        "usoi-dam",
        "wubei-bridge",
        "torey-lakes",
        "ukok-mound",
        "bayanbulak-swans",
        "korgalzhyn-flamingos",
        "tsugeer-dunes",
        # No house for a kilometre: the cold north and of North American forests and swamps.
        "margerie-glacier",
        "beaver-dam",
        "blagodatnoye",
        "artery-lake",
        "tall-trees",
        "putorana-reindeer",
        # No house for a kilometre: northern Russia, Belarus, Ukraine and Estonia.
        "besov-nos",
        # No house for a kilometre: Latvia, Lithuania, Denmark and Greenland.
        "aasivissuit-camp",
        "hvalsey-church",
        # No house for a kilometre: peaks, falls and caves from the Jungfrau to Lapland.
        "gavarnie-falls",
        "manpupuner",
        "laponia-reindeer",
        # No house for a kilometre: old woods, dunes and wetlands of Europe.
        "srebarna-pelicans",
        "bialowieza-bison",
        "fisht-wisent",
        # No house for a kilometre: forests, rivers, caves and furrows of Kenya on the.
        "mara-crossing",
        "elsas-grave",
        # No house for a kilometre: lakes, standing stones, oases, temples and a pyramid of.
        "mount-kulal",
        "lake-paradise",
        # No house for a kilometre: castles, monasteries, tombs, an oasis town and three wild.
        "ras-mohammed",
        "widan-el-faras",
        # No house for a kilometre: temples, monasteries, a fort, the Nile's gauge and two very.
        "regenfeld",
        # No house for a kilometre: a quarry, an observatory, tombs, churches, a cave.
        "dababiya",
        # No house for a kilometre: two caves, a ring of stones, a hill, two city walls, a.
        "cross-river-gorillas",
        "gashaka-gumti",
        "lake-chad",
        # No house for a kilometre: dragon trees, a lagoon, seals, two towers, a church, two.
        "ajgal-dragon-trees",
        "cabo-blanco-seals",
        "khnifiss",
        "aghem-draa",
        # No house for a kilometre: two mountains, a lake, a mosque, an arch, two desert towns.
        "garet-el-djenoun",
        "chott-el-djerid",
        # No house for a kilometre: two islands, a wood, a tomb and a palace of Madagascar, and.
        "anjanaharibe",
        "nosy-lonjo",
        "kitum-cave",
        # No house for a kilometre: a stone fort of Uganda, two stone towns, red cliffs, a rock.
        "chilojo-cliffs",
        "sarpan",
        "mount-binga",
        "mavhuradonha",
        "cekeen-tumuli",
        # No house for a kilometre: a pink lake and a peanut port of Senegal, two parks, a hill.
        "boucle-du-baoule",
        "es-souk",
        # No house for a kilometre: two mosques, two churches, a fort wall, a sacred hut, an.
        "lac-magui",
        "gourma-elephants",
        "bafing-makana",
        # No house for a kilometre: two lost gold towns of Mauritania, and two palaces, a mud.
        "gadabedji",
        # No house for a kilometre: a palm grove, two lakes and a pond, river islands, a stone.
        "mare-ounsolo",
        "jobaria-dig",
        "dramandougou",
        "mare-aux-hippopotames",
        "mekrou",
        # No house for a kilometre: a round hall, two mud mosques and a village of Burkina.
        "nki-bai",
        # No house for a kilometre: three palaces, a lizard tower, carved marble, two groups of.
        "waza",
        # No house for a kilometre: a rainforest and a memorial of Cameroon, iron ovens, an.
        "tele-nugar",
        "lake-chad-bol",
        "begon",
        "djourab",
        "zakouma",
        # No house for a kilometre: temples, a palace, an island town, a church of pilgrims, a.
        "deriba",
        "al-radom",
        "gala-abou-ahmed",
        "dinder",
        # No house for a kilometre: a rock with engraved circles and a memorial of Angola, two.
        "lomami",
        "birougou",
        "upemba",
        "moukalaba-doudou",
        "bangombe-reactor",
        "bateke-plateau",
        "matupi-cave",
        "moulende",
        # No house for a kilometre: a beach of Gabon, a penguin island, a painted shelter, a.
        "deception-valley",
        "welwitschia-plains",
        "succulent-karoo",
        "nyae-nyae",
        "toutswemogala",
        "gcwihaba-caves",
        "loango-beach",
        # No house for a kilometre: the camp at Kalambo Falls, the king's mound at Lealui, a.
        "kafue-flats",
        "kasanka-bat-forest",
        "chirundu-fossil-forest",
        "mutinondo",
        # No house for a kilometre: two fossil beds of Zambia, Kubu Island and Moremi Gorge in.
        "manyikeni",
        "lake-chilwa",
        # No house for a kilometre: all twelve places of the Comoros on the Tentative List: a.
        "livingstone-bats",
        "moheli-islets",
        "karthala",
        "simamboini-mangrove",
        # No house for a kilometre: a beach in a park, an island with its own lark.
        "conkouati",
        "raso-islet",
        # No house for a kilometre: a hippos' pool, an elephants' forest, a cliff of engravings, a salt lake.
        "badiar-pool",
        "fazao-elephants",
        "abourma-engravings",
        "lake-assal",
        # No house for a kilometre: a juniper forest, two antelopes' hills and a lake's stone.
        "djalelo-gerenuk",
        "lake-abbe",
        "rusizi-delta",
        # No house for a kilometre: the royal drums, a sacred wood, the rock where Livingstone.
        "kibira-forest",
        "bushbushle",
        # No house for a kilometre: standing stones, a rock covered in antelopes, an iron.
        "sudd",
        "bouar-megaliths",
        "aka-camp",
        "gola-forest",
        "mbaere-bodingue",
        # No house for a kilometre: farmers' tombs, a square full of cisterns, a great cave, a.
        "ghirza-tombs",
        "haua-fteah",
        "bassari-village",
        # No house for a kilometre: a stone village on a marble hill, a village of tall stone.
        "farasan-islands",
        "wadi-al-disah",
        "khaybar-kite",
        "kherfi-beehives",
        # No house for a kilometre: a desert palace, a school's gate, the barracks with the.
        "wasit-gate",
        # No house for a kilometre: Jerash's oval plaza, the Roman towns of Gadara, Pella and.
        "qasr-bshir",
        "jordan-harra",
        # No house for a kilometre: a desert prince's palace by the Sea of Galilee, the White.
        "makhtesh-ramon",
        "har-karkom",
        # No house for a kilometre: the white mountain town of Al-Qarrah, Tarim's tall mud.
        "shuran-crater",
        # No house for a kilometre: the incense port of Qana, Queen Arwa's mosque in Jiblah.
        "wadi-hadramawt",
        # No house for a kilometre: Yemen's terraces, the forts of Rustaq and al-Hazm, the.
        "hallaniyat",
        "bar-al-hakman",
        "babak-fort",
        "daymaniyat",
        # No house for a kilometre: the shrines of Bayazid in Bastam and Imam Reza in Mashhad.
        "lake-hamoun",
        "damavand",
        "harra-forest",
        # No house for a kilometre: Ganjali Khan's square in Kerman, the Agha Bozorg Mosque in.
        "karaftu-caves",
        "jashak-salt-dome",
        "khabr",
        "sabalan",
        # No house for a kilometre: the Great Wall of Gorgan, Izadkhast, Narin Castle in.
        "kul-e-farah",
        "gorgan-wall",
        # No house for a kilometre: the Arg of Karim Khan in Shiraz, Ferdowsi's tomb in Tous.
        "chega-sofla",
        # No house for a kilometre: the Alaeddin Mosque in Nigde, Mamure Castle, Becin Castle.
        "lake-tuz",
        # No house for a kilometre: the Royal Tombs of Amasya, the Midas Monument, Van.
        "kizilirmak-delta",
        # No house for a kilometre: the Khatm al-Melaha Rock Carvings, Mleiha, the Tombs of.
        "hatta-tombs",
    }


def test_shipped_approaches():
    directory = ROOT / "data/buildings/modern"
    audit = json.loads((directory / "audit.json").read_bytes())
    index = json.loads((directory / "index.json").read_bytes())
    assets = ROOT / "crates/timefly/assets/modern-buildings"
    routes = list(windows())
    original = [
        key
        for key, _, _ in routes
        if not key.startswith(
            ("district-", "model-", "travel-", "natural-", "neighbourhood-", "gap-", "historic-", "arctic-", "downtown-")
        )
    ]
    assert len({key.rsplit("-", 1)[0] for key in original}) == 104
    assert len(original) == 109
    assert len(routes) == len(audit["approaches"]) == 2845
    assert len({key for key, _, _ in routes}) == len(routes)
    assert audit["district_margins_m"] == [5000, 7000]
    cursor = total = size = 0
    sums = dict(large=0, conflicts=0, fitted=0, wings=0)
    for key, centre, boxes in routes:
        row = audit["approaches"][key]
        stats = row["street_fits"]
        assert 0 <= stats["fitted"] <= stats["conflicts"] <= stats["large"]
        assert stats["fitted"] <= stats["wings"] <= 12 * stats["fitted"]
        for field in sums:
            sums[field] += stats[field]
        assert row["first_pack"] == cursor
        frames = []
        for _ in range(row["packs"]):
            pack = (assets / f"{cursor}.ohb").read_bytes()
            size += len(pack)
            rows = np.concatenate(list(decode(pack)))
            assert bounds(rows) == index[cursor]
            frames.append(rows)
            cursor += 1
        if centre.get("bare"):
            # Nothing mapped there reaches 36 square metres.
            assert not frames and row["buildings"] == 0, key
            continue
        assert frames and row["buildings"] > 0, key
        data = np.concatenate(frames)
        assert len(data) == sum(row["heights"].values())
        total += len(data)
        flag = data["base"] >= PART
        assert flag.sum() == sum(
            row["heights"].get(k, 0) for k in ("part_height", "part_floors", "podium")
        )
        if key == "district-yokohama":
            # Landmark Tower in Minato Mirai.
            assert np.any(
                (data["height"] == 2958)
                & (np.abs(data["lat"] - 354545970) < 1000)
                & (np.abs(data["lon"] - 1396314760) < 1000)
            )
        if key == "cape-town-1":
            # The high-rise core is south of the lower Victoria Basin waterfront.
            assert np.any(
                flag
                & (data["height"] == 1420)
                & (np.abs(data["lat"] + 339189360) < 1000)
                & (np.abs(data["lon"] - 184234600) < 1000)
            )
        if key == "toronto-1":
            # Scotia Plaza has no parent height, but a tower rising to 274.9 m.
            assert np.any(
                flag
                & (data["height"] == 2749)
                & (np.abs(data["lat"] - 436490000) < 50000)
                & (np.abs(data["lon"] + 793790000) < 50000)
            )
        if key.startswith(("model-", "travel-", "natural-", "neighbourhood-", "gap-", "historic-", "downtown-")):
            wide = {"travel-t118": 7000, "gap-jersey-city-bayonne": 7000}
            # These three each reach several places of a Comoros island.
            wide |= dict.fromkeys(("model-karthala", "model-dzialandze", "model-livingstone-bats"), 5600)
            assert centre["half_width_m"] == wide.get(key, 5000)
        elif key.startswith("arctic-"):
            assert 3000 <= centre["half_width_m"] <= 7500
        elif key.startswith("district-"):
            assert centre["half_width_m"] == 5000
            _check_district(key, centre["target"], boxes, assets, index)
        else:
            for probe in ("target", "core", "eye"):
                lat, lon = centre[probe]
                dx = (data["lon"] * 1e-7 - lon) * np.cos(np.radians(lat))
                dy = data["lat"] * 1e-7 - lat
                assert np.min(dx * dx + dy * dy) < (2500 / METRES) ** 2, (key, probe)
    assert cursor == len(index)
    assert (
        sum(a["buildings"] for a in audit["approaches"].values()) == audit["buildings"]
    )
    assert sums["fitted"] > 0
    assert audit["street_fits"] == dict(
        minimum_area_m2=metro_wings.LARGE_M2,
        minimum_coverage=metro_wings.MIN_COVERAGE,
        **sums,
    )
    assert total == audit["records"]
    assert size == audit["bytes"]


def _survey(stack, reported=None):
    parent = dict(
        id="P",
        geometry=shapely.box(
            -30 / METRES, -20 / METRES, 30 / METRES, 20 / METRES
        ).wkb_hex,
        height=reported,
        num_floors=None,
    )
    grid = dict(transform=[1, 0, -0.5, 0, -1, 0.5], cells=[[40]])
    return proxies([parent], grid, [(-0.1, -0.1, 0.1, 0.1)], [], parts=stack)[:2]


def _part(identifier, top, bottom=0, half=10, **extra):
    geometry = shapely.box(
        -half / METRES, -half / METRES, half / METRES, half / METRES
    ).wkb_hex
    return dict(
        dict(
            id=identifier,
            building_id="P",
            height=top,
            min_height=bottom,
            num_floors=None,
            geometry=geometry,
        ),
        **extra,
    )


def test_fits_inherit_parent_height_and_yield_to_surveyed_parts(monkeypatch):
    monkeypatch.setitem(FITTED_WINGS, "P", (30, 3.6))
    rows, counts = _survey([], reported=15)
    assert len(rows) == counts["reported"] > 1
    assert np.all(rows["height"] == 150) and np.all(rows["base"] == 0)
    rows, counts = _survey([_part("tower", 80)])
    assert counts["part_height"] == counts["podium"] == 1
    assert len(rows) == 2 and np.all(rows["base"] >= PART)


def test_stack_preserves_podium_mast_and_elevation():
    podium = _part("podium", 12, half=30)
    tower = _part("tower", 200, 12)
    mast = _part("mast", 235, 200, half=0.5)
    rows, counts = _survey(
        [tower, mast, podium, tower, _part("other", 320, building_id="Q")]
    )
    assert counts["part_height"] == 3 and counts["ghsl_2018"] == 0
    assert sorted(
        (int(r["height"]), int(r["base"]) - PART, int(r["a"])) for r in rows
    ) == [(120, 0, 300), (2000, 120, 100), (2350, 2000, 5)]
    assert np.array_equal(rows, _survey([podium, tower, mast])[0])


def test_partial_tower_does_not_extrude_the_whole_block():
    rows, counts = _survey([_part("tower", 280)])
    assert counts["podium"] == counts["part_height"] == 1
    assert sorted(zip(rows["a"], rows["height"])) == [(100, 2800), (300, 120)]


def test_floor_offsets_and_unusable_parts():
    rows, counts = _survey([_part("stack", None, None, num_floors=8, min_floor=2)])
    assert counts["part_floors"] == 1
    assert (PART + 72, 288) in list(zip(rows["base"], rows["height"]))
    for parts in [
        [_part("bad", 90, 90)],
        [_part("negative", 140, -10)],
        [_part("high", 901)],
        [_part("annex", 18)],
        [_part("floors", None, num_floors=90)],
        [_part("detached", 280, geometry=shapely.box(1, 1, 2, 2).wkb_hex)],
    ]:
        rows, counts = _survey(parts, reported=140)
        assert (
            counts["reported"] == 1
            and rows["base"].tolist() == [0]
            and rows["height"].tolist() == [1400]
        )


def test_floor_estimate_uses_surveyed_storey_height_and_deduplicates():
    rows, counts = _survey(
        [
            _part("measured", 129, num_floors=39),
            _part("duplicate", 120),
            _part("setback", None, None, half=8, num_floors=38, min_floor=20),
            _part("mast", 175, 129, half=0.25),
        ]
    )
    assert counts["part_height"] == 2
    assert counts["part_floors"] == 1
    assert (PART + 662, 1257) in list(zip(rows["base"], rows["height"]))
    assert (PART + 1290, 1750) in list(zip(rows["base"], rows["height"]))


def test_ground_level_slivers_are_rejected_while_elevated_masts_stay():
    # Narrow ground-level fins (1 m wide or 3 m wide and >= 24 m tall) are
    # dropped as slivers, whereas an elevated rooftop mast is preserved.
    fin = _part("fin", 180, 0, geometry=shapely.box(-0.000005, -0.00007, 0.000005, 0.00007).wkb_hex)
    pillar = _part("pillar", 40, 0, geometry=shapely.box(-0.000015, -0.00004, 0.000015, 0.00004).wkb_hex)
    mast = _part("mast", 210, 180, half=0.4)
    rows, counts = _survey([fin, pillar, mast])
    assert counts["part_height"] == 1
    assert any(int(r["height"]) == 2100 for r in rows)


def test_a_window_with_sheds_keeps_small_unknown_buildings_low():
    grid = dict(transform=[1, 0, -0.5, 0, -1, 0.5], cells=[[0]])
    raw = [
        dict(id=key, geometry=shapely.box(0, 0, m / METRES, m / METRES).wkb_hex, height=h, num_floors=None)
        for key, m, h in [("hut", 10, None), ("tower", 10, 30), ("barn", 40, None)]
    ]
    boxes = [(-0.1, -0.1, 0.1, 0.1)]
    for sheds, want in [(False, [120, 120, 300]), (True, [40, 120, 300])]:
        rows, _, _ = proxies(raw, grid, boxes, [], sheds=sheds)
        assert sorted(int(r["height"]) for r in rows) == want


def test_a_reviewed_height_stands_before_the_maps():
    grid = dict(transform=[1, 0, -0.5, 0, -1, 0.5], cells=[[15]])
    mosque = "d9ff62c4-c368-483c-99cf-5fb6ecf3c90c"
    raw = [
        dict(id=key, geometry=shapely.box(0, 0, 50 / METRES, 50 / METRES).wkb_hex, height=None, num_floors=None)
        for key in (mosque, "other")
    ]
    rows, counts, _ = proxies(raw, grid, [(-0.1, -0.1, 0.1, 0.1)], [])
    assert sorted(int(r["height"]) for r in rows) == [60, 150]
    assert (counts["reported"], counts["ghsl_2018"]) == (1, 1)


def test_only_a_bare_window_may_be_empty():
    grid = dict(transform=[1, 0, -0.5, 0, -1, 0.5], cells=[[0]])
    side = 10 / METRES
    hut, house = (
        dict(id=key, geometry=shape.wkb_hex, height=None, num_floors=None)
        for key, shape in [
            ("hut", shapely.box(0, 0, side / 2, side / 2)),
            ("house", shapely.box(0, 0, side, side)),
        ]
    )
    boxes = [(-0.1, -0.1, 0.1, 0.1)]
    with pytest.raises(ValueError, match="empty survey window"):
        proxies([hut], grid, boxes, [])
    rows, counts, buildings = proxies([hut], grid, boxes, [], bare=True)
    assert (len(rows), counts, buildings) == (0, {}, 0)
    assert list(bundles(rows)) == []
    with pytest.raises(ValueError, match="has buildings"):
        proxies([house], grid, boxes, [], bare=True)
