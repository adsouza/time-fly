import json
import math
from pathlib import Path

import pytest

from timefly_bake import regions
from timefly_bake.regions import OutlineError

ROOT = Path(__file__).resolve().parents[3]
SHIPPED = ROOT / "data" / "culture" / "regions.json"
OUTLINES = ROOT / "data" / "culture" / "region_outlines.json"
RAW = ROOT / "data" / "raw"


def _square(lon0, lat0, size):
    return [(lon0, lat0), (lon0 + size, lat0), (lon0 + size, lat0 + size), (lon0, lat0 + size)]


def _country(code, rings):
    """A GeoJSON admin-0 feature; ``rings`` are open (lon, lat) outer rings."""
    return {
        "properties": {"ADM0_A3": code},
        "geometry": {
            "type": "MultiPolygon",
            "coordinates": [[[list(p) for p in r + r[:1]]] for r in rings],
        },
    }


def test_outer_rings_open_and_drop_holes():
    ring = _square(0, 0, 2)
    hole = _square(0.5, 0.5, 0.5)
    poly = {"type": "Polygon", "coordinates": [[list(p) for p in ring + ring[:1]], hole]}
    assert regions.outer_rings(poly) == [ring]
    multi = {"type": "MultiPolygon", "coordinates": [poly["coordinates"], [ring]]}
    assert len(regions.outer_rings(multi)) == 2
    with pytest.raises(OutlineError):
        regions.outer_rings({"type": "LineString", "coordinates": []})


def test_clip_ring_cuts_to_the_box():
    got = regions.clip_ring(_square(0, 0, 10), lat=(-90, 5), lon=(2, 180))
    assert sorted(got) == sorted([(2, 0), (10, 0), (10, 5), (2, 5)])
    # Wholly outside: nothing left.
    assert regions.clip_ring(_square(0, 0, 1), lat=(20, 30), lon=(-180, 180)) == []


def test_simplify_ring_drops_near_collinear_points_only():
    ring = [(0, 0), (1, 0.01), (2, 0), (2, 2), (1, 2.5), (0, 2)]
    got = regions.simplify_ring(ring, 0.1)
    assert (1, 0.01) not in got
    assert (1, 2.5) in got
    assert got[0] == (0, 0)
    # Four points or fewer are kept as they are.
    assert regions.simplify_ring(_square(0, 0, 1), 10.0) == _square(0, 0, 1)


def test_densify_ring_splits_long_edges():
    got = regions.densify_ring(_square(0, 0, 10), 4.0)
    assert len(got) == 12
    for a, b in zip(got, got[1:] + got[:1]):
        assert max(abs(a[0] - b[0]), abs(a[1] - b[1])) <= 4.0 + 1e-9


def test_ring_area_of_a_one_degree_square_at_the_equator():
    side = 2 * math.pi * regions.EARTH_RADIUS_KM / 360
    assert regions.ring_area_km2(_square(0, 0, 1)) == pytest.approx(side * side, rel=1e-3)
    # Orientation doesn't matter.
    assert regions.ring_area_km2(_square(0, 0, 1)[::-1]) == pytest.approx(side * side, rel=1e-3)
    assert regions.ring_area_km2([(0, 0), (1, 1)]) == 0.0


def test_cap_radius():
    assert regions.cap_radius_deg(_square(-1, -1, 2)) == pytest.approx(math.sqrt(2), rel=1e-3)
    # A ring around the equator is wider than a hemisphere, which the bake refuses.
    assert regions.cap_radius_deg([(0, 0), (120, 0), (240, 0)]) >= 90.0


def test_finish_ring_rounds_and_collapses():
    got = regions.finish_ring(_square(0.004, 0.004, 1))
    assert got == [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]]
    assert regions.finish_ring(_square(0, 0, 0.001)) is None


def test_part_rings_keep_big_rings_and_each_countrys_biggest():
    big, islet, speck = _square(0, 0, 5), _square(10, 0, 0.1), _square(20, 0, 0.05)
    admin0 = [_country("AAA", [big, islet]), _country("BBB", [speck])]
    got = regions.part_rings({"countries": ["AAA", "BBB"]}, admin0, [])
    assert got == [big, speck]
    with pytest.raises(OutlineError, match="ZZZ"):
        regions.part_rings({"countries": ["ZZZ"]}, admin0, [])
    with pytest.raises(OutlineError, match="Nowhere"):
        regions.part_rings({"admin1": {"AAA": ["Nowhere"]}}, admin0, [])
    clipped = regions.part_rings(
        {"countries": ["AAA"], "clip": {"lat": [-90, 2]}}, admin0, []
    )
    assert max(p[1] for r in clipped for p in r) == 2


def test_a_box_part_is_its_own_ring():
    assert regions.part_rings({"box": {"lat": [-2.0, 1.0], "lon": [40.0, 42.0]}}, [], []) == [
        [(40.0, -2.0), (42.0, -2.0), (42.0, 1.0), (40.0, 1.0)]
    ]
    for bad in (
        {"box": {"lat": [1.0, -2.0], "lon": [40.0, 42.0]}},
        {"box": {"lat": [-2.0, 1.0], "lon": [40.0, 42.0]}, "countries": ["AAA"]},
    ):
        with pytest.raises(regions.OutlineError):
            regions.part_rings(bad, [], [])


def test_the_bake_writes_the_table(tmp_path):
    raw = tmp_path / "raw"
    (raw / "naturalearth").mkdir(parents=True)
    admin0 = {"features": [_country("AAA", [_square(0, 0, 5)])]}
    (raw / regions.ADMIN0).write_text(json.dumps(admin0))
    (raw / regions.ADMIN1).write_text(json.dumps({"features": []}))
    outlines = tmp_path / "outlines.json"
    region = {"id": "a", "name": "A", "parts": [{"countries": ["AAA"]}]}
    outlines.write_text(json.dumps({"regions": [region]}))
    out = tmp_path / "regions.json"
    table = regions.bake_regions(outlines, raw, out)
    assert json.loads(out.read_text()) == table
    assert table["regions"][0]["polygons"][0][0] == [0.0, 0.0]
    outlines.write_text(json.dumps({"regions": [region, region]}))
    with pytest.raises(OutlineError, match="twice"):
        regions.bake_regions(outlines, raw, out)
    assert regions.main(["--raw", str(raw), "--outlines", str(outlines), "--out", str(out)]) == 1


def test_the_committed_table_holds_every_outline_and_fits_the_budget():
    table = json.loads(SHIPPED.read_bytes())
    outlines = json.loads(OUTLINES.read_bytes())
    assert table["version"] == regions.REGIONS_VERSION
    assert [r["id"] for r in table["regions"]] == [r["id"] for r in outlines["regions"]]
    assert len(SHIPPED.read_bytes()) <= regions.MAX_TABLE_BYTES
    for r in table["regions"]:
        assert r["polygons"], r["id"]
        for poly in r["polygons"]:
            assert 3 <= len(poly) <= regions.MAX_VERTICES
            assert all(-90 <= lat <= 90 and -180 <= lon <= 180 for lat, lon in poly)
            assert regions.cap_radius_deg([(lon, lat) for lat, lon in poly]) < 90


@pytest.mark.skipif(
    not (RAW / regions.ADMIN0).exists(), reason="Natural Earth isn't fetched under data/raw"
)
def test_the_committed_table_matches_a_fresh_bake(tmp_path):
    out = tmp_path / "regions.json"
    regions.bake_regions(OUTLINES, RAW, out)
    assert out.read_text(encoding="utf-8") == SHIPPED.read_text(encoding="utf-8")
