"""Tests of `bake_castles.py`."""

from __future__ import annotations

import json
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bake_castles as bake


def row(**overrides) -> bake.CastleRow:
    base = {
        "qid": "Q12345",
        "name": "Example Castle",
        "category": "castle",
        "lat": 48.0,
        "lon": 11.0,
        "built": 1200,
        "approx": 0,
        "fame_rank": 500,
    }
    return bake.CastleRow(**(base | overrides))


def test_parse_year_handles_bce_missing_and_century_fallback():
    assert bake.parse_year("1070", "0", "11th century") == (1070, 0)
    assert bake.parse_year("-700", "1", "7th century BC") == (-700, 1)
    assert bake.parse_year("", "", "") == (0, 0)
    assert bake.parse_year("", "", "12th century") == (1150, 1)
    assert bake.parse_year("", "", "5th century BC") == (-450, 1)
    with pytest.raises(ValueError, match="year out of range"):
        bake.parse_year("0", "0", "")
    with pytest.raises(ValueError, match="year out of range"):
        bake.parse_year("2050", "0", "")
    with pytest.raises(ValueError, match="year_approx"):
        bake.parse_year("1200", "maybe", "")


def test_parse_csv_drops_media_columns_and_validates(tmp_path: Path):
    csv_path = tmp_path / "castles.csv"
    header = ",".join(bake.EXPECTED_COLUMNS)
    good = (
        "Q42,Test Keep,castle,France,FR,48.123456,2.345678,-250,1,3rd century BC,"
        "https://en.wikipedia.org/wiki/Test,https://commons.wikimedia.org/test.jpg,"
        "10,200,7,https://thecastlemap.com/test/,Someone,CC BY-SA 4.0"
    )
    csv_path.write_text(f"{header}\n{good}\n", encoding="utf-8")
    parsed = bake.parse_csv(csv_path)
    assert parsed == [
        bake.CastleRow(
            qid="Q42",
            name="Test Keep",
            category="castle",
            lat=48.12346,
            lon=2.34568,
            built=-250,
            approx=1,
            fame_rank=7,
        )
    ]
    serialized = bake.format_table(parsed)
    assert "wikipedia" not in serialized.lower()
    assert "wikimedia" not in serialized.lower()
    assert "thecastlemap" not in serialized.lower()


def test_deduplicate_covers_all_rules():
    landmarks = [
        {
            "id": "overlap-lm",
            "name": "Existing Site",
            "norm": bake.norm_name("Existing Site"),
            "category": "fortress",
            "anchor": (48.0, 11.0),
            "boxes": [((48.0, 11.0), 0.0, (80.0, 60.0))],
        },
        {
            "id": "named-palace",
            "name": "Fontainebleau Palace",
            "norm": bake.norm_name("Fontainebleau Palace"),
            "category": "palaces, forts & castles",
            "anchor": (48.402, 2.698),
            "boxes": [((48.402, 2.698), 0.0, (40.0, 40.0))],
        },
        {
            "id": "nearby-bridge",
            "name": "Ponte Vecchio",
            "norm": bake.norm_name("Ponte Vecchio"),
            "category": "engineering",
            "anchor": (43.768, 11.253),
            "boxes": [((43.768, 11.253), 0.0, (80.0, 20.0))],
        },
    ]
    armories = [((42.1, -72.6), 0.0, (60.0, 40.0))]
    abbeys = [("Aberconway Abbey", (53.28, -3.825))]
    other = [((50.0, 8.0), 0.0, (120.0, 80.0))]
    ohm_qids = {"Q999999"}

    rows = [
        row(qid="Q12501", name="Great Wall of China", lat=40.43, lon=116.56, fame_rank=1),
        row(qid="Q101", name="On Existing", lat=48.0001, lon=11.0001, fame_rank=2),
        row(qid="Q102", name="Palace of Fontainebleau", category="palace", lat=48.4035, lon=2.7005, fame_rank=3),
        row(qid="Q103", name="Palazzo Vecchio", category="palace", lat=43.7693, lon=11.2562, fame_rank=4),
        row(qid="Q104", name="Springfield Armory", category="fortress", lat=42.1003, lon=-72.6, fame_rank=5),
        row(qid="Q105", name="Aberconway Castle", lat=53.2802, lon=-3.825, fame_rank=6),
        row(qid="Q106", name="Conwy Castle", lat=53.2802, lon=-3.825, fame_rank=7),
        row(qid="Q107", name="On Stadium", lat=50.0001, lon=8.0, fame_rank=8),
        row(qid="Q999999", name="In OHM", lat=45.0, lon=5.0, fame_rank=9),
        row(qid="Q200", name="Famous Twin", lat=47.0, lon=9.0, fame_rank=10),
        row(qid="Q201", name="Obscure Twin", lat=47.0001, lon=9.0, fame_rank=11),
    ]
    kept, stats = bake.deduplicate(rows, landmarks, armories, abbeys, other, ohm_qids)
    assert [r.qid for r in kept] == ["Q103", "Q106", "Q200"]
    assert stats["covered_line_or_wall"] == 1
    assert stats["landmark_overlap"] == 1
    assert stats["landmark_name"] == 1
    assert stats["armory"] == 1
    assert stats["monastery"] == 1
    assert stats["stadium_or_power_plant"] == 1
    assert stats["ohm_wikidata"] == 1
    assert stats["internal_proximity"] == 1


def test_footprint_rect_and_seed_are_monotonic_and_positive():
    for cat in bake.CATEGORIES:
        big = bake.footprint_rect(cat, 1)
        small = bake.footprint_rect(cat, 9911)
        assert big[0] > small[0] >= 34.0
        assert big[1] > small[1] >= 34.0
    assert bake.seed_of("castle-q42646") == bake.seed_of("castle-q42646")
    assert 0.0 <= bake.yaw_deg("Q42646") < 360.0


def test_shipped_table_invariants():
    path = bake.ROOT / "data/landmarks/castles/castles.json"
    doc = json.loads(path.read_text(encoding="utf-8"))
    assert doc["version"] == 1
    assert doc["licence"] == "CC0 1.0"
    rows = doc["castles"]
    assert len(rows) > 9_000
    seen: set[str] = set()
    cats = set()
    for qid, name, cat, lat, lon, built, approx, fame_rank in rows:
        assert bake.QID_RE.match(qid) and qid not in seen
        seen.add(qid)
        assert name.strip()
        assert cat in (0, 1, 2, 3)
        cats.add(cat)
        assert abs(lat) <= 85.0 and abs(lon) <= 180.0
        assert built == 0 or (bake.OLDEST_YEAR <= built <= bake.PRESENT)
        assert approx in (0, 1)
        if built == 0:
            assert approx == 0
        assert fame_rank >= 1
        assert "http" not in name.lower()
    assert cats == {0, 1, 2, 3}
    assert "Q12501" not in seen
    assert "Q57357" not in seen
    assert "Q201428" not in seen
