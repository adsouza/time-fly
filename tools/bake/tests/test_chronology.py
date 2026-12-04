"""The chronology import (M5 plan Task 2, D1 and D2)."""

import json
import re
from pathlib import Path

import pytest
from hypothesis import given, settings
from hypothesis import strategies as st

from timefly_bake import chronology as chron
from timefly_bake.chronology import ChronologyError

ROOT = Path(__file__).resolve().parents[3]
CULTURE = ROOT / "data" / "culture"
CSV_TEXT = (CULTURE / "civilizations.csv").read_text(encoding="utf-8")
MAPPING = json.loads((CULTURE / "mapping.json").read_text(encoding="utf-8"))


@pytest.fixture(scope="module")
def shipped():
    return chron.build(CSV_TEXT, MAPPING)


def entry(chronology, entry_id):
    matches = [e for e in chronology["entries"] if e["id"] == entry_id]
    assert matches, f"no entry {entry_id}"
    return matches[0]


def named(chronology, region, name):
    return [e for e in chronology["entries"] if e["region"] == region and e["name"] == name]


# A small sheet for rule tests: Year plus two columns, rows 2..n.
def sheet(rows):
    lines = ["Year,North,South"] + [",".join(r) for r in rows]
    return "\r\n".join(lines)


def simple_mapping(last_bce_row, last_row, **extra):
    mapping = {
        "conventions": [
            {"rows": [2, last_bce_row], "convention": "bce"},
            {"rows": [last_bce_row + 1, last_row], "convention": "ce"},
        ]
    }
    mapping.update(extra)
    return mapping


# --- Reading the sheet -------------------------------------------------------------------------


def test_reads_163_rows_and_26_regions(shipped):
    columns, data = chron.read_sheet(CSV_TEXT)
    assert len(data) == 163
    assert len(columns) == 26
    assert shipped["regions"][0] == "nilo-saharan"
    assert "frangistan" in shipped["regions"] and "japan-and-korea" in shipped["regions"]


def test_skips_the_empty_11000_row():
    columns, data = chron.read_sheet(CSV_TEXT)
    row18 = [d for d in data if d[0] == 18]
    assert row18 and row18[0][1] == "11,000" and not any(c.strip() for c in row18[0][2])
    assert not [c for c in chron.cells_of(columns, data) if c.row == 18]


def test_a_row_with_the_wrong_field_count_is_an_error():
    with pytest.raises(ChronologyError, match="row 3"):
        chron.read_sheet("Year,A,B\r\n10,x,\r\n9,x\r\n")
    with pytest.raises(ChronologyError, match="Year"):
        chron.read_sheet("When,A\r\n1,x\r\n")


def test_a_row_outside_every_run_is_an_error():
    text = sheet([("10", "Alpha", ""), ("5", "Beta", "")])
    with pytest.raises(ChronologyError, match="row 3"):
        chron.build(text, {"conventions": [{"rows": [2, 2], "convention": "bce"}]})


# --- Conventions and game age (D1, O1) ---------------------------------------------------------


def test_descending_rows_are_bce_and_ascending_rows_are_ce(shipped):
    hundreds = sorted(
        (e for e in shipped["entries"] if e["year"] == 100), key=lambda e: e["source_row"]
    )
    assert {e["convention"] for e in hundreds if e["source_row"] <= 131} == {"bce"}
    assert {e["convention"] for e in hundreds if e["source_row"] >= 132} == {"ce"}
    assert {e["game_age"] for e in hundreds if e["convention"] == "bce"} == {2125.0}
    assert {e["game_age"] for e in hundreds if e["convention"] == "ce"} == {1926.0}
    ones = [e for e in shipped["entries"] if e["source_text"] == "1"]
    assert ones and {(e["convention"], e["game_age"]) for e in ones} == {("bce", 2026.0)}


def test_converts_each_convention():
    assert chron.game_age(1, "bce") == 2026.0
    assert chron.game_age(1, "ce") == 2025.0
    assert chron.game_age(850, "ce") == 1176.0
    assert chron.game_age(12000, "approx_bp") == 12076.0
    for convention in ("bce", "ce"):
        with pytest.raises(ChronologyError, match="year zero"):
            chron.game_age(0, convention)
    with pytest.raises(ChronologyError):
        chron.game_age(-5, "ce")
    with pytest.raises(ChronologyError):
        chron.game_age(5, "ad")
    with pytest.raises(ChronologyError):
        chron.year_of(5.0, "ad")
    # 2030 CE is in the future: a negative game age, never a stop (Task 4 skips them).
    assert chron.game_age(2030, "ce") < 0


def test_parse_year_reads_separators_and_rejects_text():
    assert chron.parse_year("313,000") == 313000
    assert chron.parse_year(" 850 ") == 850
    for bad in ("", "about 5", "1.5", "-3"):
        with pytest.raises(ChronologyError):
            chron.parse_year(bad)


def test_mantenos_starts_in_850_ce(shipped):
    e = entry(shipped, "andes-mantenos-guancavilcas-ce850")
    assert (e["name"], e["year"], e["convention"], e["game_age"]) == (
        "Manteños Guancavilcas", 850, "ce", 1176.0)


def test_makah_is_north_american(shipped):
    assert named(shipped, "north-america", "Makah")
    assert not named(shipped, "mesoamerica", "Makah")
    assert entry(shipped, "north-america-makah-bce2000")["polygon"] == "pacific-northwest"


# --- The corrections log -----------------------------------------------------------------------

_DATE = re.compile(r"([\d,]+) (BCE|CE)")


def _table_rows(text, header):
    """Rows (as cell lists) of every Markdown table whose header row is ``header``."""
    rows, inside = [], False
    for line in text.splitlines():
        if line.startswith("|"):
            cells = [c.strip() for c in line.strip().strip("|").split("|")]
            if cells == header:
                inside = True
            elif inside and not set(line) <= set("|-"):
                rows.append(cells)
        else:
            inside = False
    return rows


def _find(chronology, name, region=None, date=None):
    found = [
        e for e in chronology["entries"]
        if e["name"].lower() == name.lower()
        and (region is None or e["region"] == chron.slug(region))
        and (date is None or (e["year"], e["convention"]) == date)
    ]
    return found


def _date(text):
    m = _DATE.search(text)
    return (chron.parse_year(m.group(1)), m.group(2).lower()) if m else None


def test_the_corrections_log_matches_the_csv(shipped):
    text = (CULTURE / "CORRECTIONS.md").read_text(encoding="utf-8")
    region_names = {chron.slug(r): r for r in chron.read_sheet(CSV_TEXT)[0]}
    corrected = _table_rows(text, ["Entry", "Was", "Now", "Why"])
    added = _table_rows(text, ["Entry", "Region", "Date", "Source"])
    assert len(corrected) >= 20 and len(added) >= 90
    for name_cell, _was, now, _why in corrected:
        if name_cell == "Spelling":
            for name in now.split(", "):
                assert _find(shipped, name), f"spelling {name!r} is not in the CSV"
            continue
        name, _, rest = name_cell.partition(" (")
        regions = [r.strip() for r in rest.rstrip(")").split(",")] if rest else [None]
        name, _, name_date = name.partition(", ")
        date = _date(now) or _date(name_date)
        head = "" if _DATE.match(now) else now.split(",")[0].strip()
        if chron.slug(head) in region_names:
            regions = [head]
        elif head and not _DATE.fullmatch(head) and head != name:
            name = head  # "Hattians, 2490 BCE": the corrected name
        for region in regions:
            assert _find(shipped, name, region, date), f"{name_cell}: {now!r} is not in the CSV"
    for name, region, date_text, _source in added:
        assert _find(shipped, name, region, _date(date_text)), f"added {name} ({region}) missing"


# --- Order, kinds and attribution (D2, O3) -----------------------------------------------------


def test_out_of_order_rows_sort_by_game_age(shipped):
    ids = [e["id"] for e in shipped["entries"]]
    assert ids.index("west-africa-kanem-empire-ce799") > ids.index("sahel-ghana-empire-ce750")
    assert ids.index("anatolia-hittites-bce1680") > ids.index("anatolia-hittites-bce1750")
    ages = [e["game_age"] for e in shipped["entries"]]
    assert ages == sorted(ages, reverse=True)


def test_kinds_follow_the_mapping(shipped):
    for e in shipped["entries"]:
        if e["name"].lower() in ("collapse", "fall", "fall of rome"):
            assert e["kind"] == "End", e["id"]
    admixtures = {k for k, v in MAPPING["kinds"].items() if v == "Admixture"}
    assert len(admixtures) == 22
    assert {e["id"] for e in shipped["entries"] if e["kind"] == "Admixture"} == admixtures
    assert entry(shipped, "egypt-persians-bce525")["kind"] == "Admixture"
    assert entry(shipped, "china-pottery-bce18000")["kind"] == "Technology"
    assert entry(shipped, "egypt-unification-bce3100")["kind"] == "Event"


def test_proposed_kinds_from_the_word_lists():
    assert chron.proposed_kind("fall of Rome") == "End"
    assert chron.proposed_kind("Fall of somewhere") == "End"
    assert chron.proposed_kind("horses (Botai)") == "Technology"
    assert chron.proposed_kind("Stonehenge") == "Event"
    assert chron.proposed_kind("Natufians") == "Civilization"


def test_a_repeated_open_name_is_a_phase(shipped):
    assyrians = sorted(named(shipped, "mesopotamia", "Assyrians"), key=lambda e: -e["game_age"])
    assert [(e["year"], e["kind"]) for e in assyrians] == [
        (2610, "Civilization"), (1392, "Phase"), (911, "Phase")]
    assert entry(shipped, "anatolia-hittites-bce1680")["kind"] == "Phase"


def test_a_name_after_its_end_starts_a_new_span():
    # D2's rule, on a small sheet. (The shipped Elamites of 1150 BCE are an admixture, Appendix C.)
    text = sheet([
        ("2000", "Elamites", ""), ("1800", "collapse", ""), ("1150", "Elamites", ""),
        ("1100", "Elamites", "")])
    out = chron.build(text, simple_mapping(5, 5))
    kinds = [(e["year"], e["kind"]) for e in out["entries"]]
    assert kinds == [(2000, "Civilization"), (1800, "End"), (1150, "Civilization"),
                     (1100, "Phase")]
    assert out["entries"][1]["ends"] == "north-elamites-bce2000"


def test_the_most_recent_renewal_is_ended():
    # Alpha opens first but is renewed after Beta opens, so the collapse ends Alpha (O3).
    text = sheet([("900", "Alpha", ""), ("800", "Beta", ""), ("700", "Alpha", ""),
                  ("600", "collapse", "")])
    out = chron.build(text, simple_mapping(5, 5))
    assert out["entries"][-1]["ends"] == "north-alpha-bce900"


def test_an_end_date_closes_a_span():
    # Alpha has an end date before the collapse, so the collapse ends Beta, and a later Alpha row
    # starts a new span rather than renewing the closed one.
    text = sheet([("900", "Alpha", ""), ("800", "Beta", ""), ("700", "collapse", ""),
                  ("600", "Alpha", "")])
    mapping = simple_mapping(5, 5, end_dates={"north-alpha-bce900": "850 BCE"})
    out = chron.build(text, mapping)
    alpha = out["entries"][0]
    assert (alpha["end_year"], alpha["end_convention"]) == (850, "bce")
    assert alpha["end_game_age"] == chron.game_age(850, "bce")
    assert out["entries"][2]["ends"] == "north-beta-bce800"
    assert out["entries"][3]["kind"] == "Civilization"
    assert "end_year" not in out["entries"][1]


def test_bad_end_dates_are_errors():
    text = sheet([("900", "Alpha", ""), ("800", "collapse", ""), ("700", "pottery", "")])
    for end_dates in (
        {"north-alpha-bce900": "950 BCE"},  # before it starts
        {"north-alpha-bce900": "900 BCE"},  # at its start
        {"north-alpha-bce900": "about 800"},  # not a date
        {"north-pottery-bce700": "600 BCE"},  # not a civilization
        {"north-nothing-bce1": "1 CE"},  # no such entry
        {"north-alpha-bce900": "850 BCE"},  # then the collapse has nothing open
    ):
        with pytest.raises(ChronologyError):
            chron.build(text, simple_mapping(4, 4, end_dates=end_dates))
    # An End naming a span that an end date already closed.
    with pytest.raises(ChronologyError):
        chron.build(text, simple_mapping(4, 4, end_dates={"north-alpha-bce900": "850 BCE"},
                                         ends={"north-collapse-bce800": "north-alpha-bce900"}))


def test_labels_name_an_entry_for_captions():
    text = sheet([("900", "Alpha", ""), ("800", "Beta", "")])
    out = chron.build(text, simple_mapping(3, 3, labels={"north-alpha-bce900": "Alphans"}))
    assert out["entries"][0]["label"] == "Alphans"
    assert out["entries"][0]["name"] == "Alpha"
    assert "label" not in out["entries"][1]
    for labels in ({"north-nothing-bce1": "X"}, {"north-alpha-bce900": " "}):
        with pytest.raises(ChronologyError):
            chron.build(text, simple_mapping(3, 3, labels=labels))


def test_parse_end_date():
    assert chron.parse_end_date("1100 BCE") == (1100, "bce")
    assert chron.parse_end_date(" 12,000 BCE ") == (12000, "bce")
    assert chron.parse_end_date("1450 CE") == (1450, "ce")
    for bad in ("1450", "1450 AD", "BCE 1100", ""):
        with pytest.raises(ChronologyError):
            chron.parse_end_date(bad)


STILL_HERE = {
    "australia-first-australians-bce48000", "maghreb-berbers-bce9670",
    "north-america-haida-bce8000", "north-america-makah-bce2000",
    "southern-africa-bantu-farmers-ce300", "arabia-muslims-ce622",
    "east-africa-swahili-towns-ce800",
}


def test_every_civilization_ends_unless_still_here(shipped):
    closed = {e.get("ends") for e in shipped["entries"]} | {
        e.get("replaces") for e in shipped["entries"]}
    for e in shipped["entries"]:
        if e["kind"] != "Civilization":
            continue
        ends = "end_year" in e or e["id"] in closed
        assert ends != (e["id"] in STILL_HERE), e["id"]
        assert not ("end_year" in e and e["id"] in closed), f"{e['id']} is closed twice"
    pp = entry(shipped, "north-america-poverty-point-bce1700")
    assert (pp["end_year"], pp["polygon"]) == (1100, "mississippi")


def test_the_end_dates_are_logged_with_sources():
    log = (CULTURE / "CORRECTIONS.md").read_text(encoding="utf-8")
    rows = _table_rows(log, ["Entry", "Ends", "Why"])
    assert all(len(r) == 3 and r[2] for r in rows), "an end date without a source"
    assert {r[0].strip("`"): r[1] for r in rows} == MAPPING["end_dates"]


APPENDIX_B = {
    "andes-collapse-bce4600": "andes-las-vegas-bce8000",
    "india-collapse-bce1800": "india-harappa-bce2610",
    "mesopotamia-collapse-bce1800": "mesopotamia-elamites-bce2000",
    "andes-collapse-bce1800": "andes-caral-bce3300",
    "levant-collapse-bce1200": "levant-canaanites-bce3800",
    "anatolia-collapse-bce1200": "anatolia-hittites-bce1750",
    "frangistan-collapse-bce1200": "frangistan-mycenaeans-bce1600",
    "egypt-collapse-bce1077": "egypt-new-kingdom-bce1554",
    "levant-collapse-bce609": "levant-israel-bce1046",
    "mesopotamia-collapse-bce609": "mesopotamia-assyrians-bce2610",
    "persia-fall-bce329": "persia-achaemenids-bce550",
    "frangistan-fall-of-rome-ce476": "frangistan-roman-empire-bce27",
    "mesoamerica-collapse-ce900": "mesoamerica-mayans-bce1000",
}


def test_every_end_names_what_it_ends(shipped):
    ends = {e["id"]: e.get("ends") for e in shipped["entries"] if e["kind"] == "End"}
    assert ends == APPENDIX_B
    for e in shipped["entries"]:
        assert ("ends" in e) == (e["kind"] == "End")


def test_replacements_follow_the_mapping(shipped):
    assert entry(shipped, "india-kot-diji-bce2800")["replaces"] == "india-hakra-wares-bce3800"
    assert entry(shipped, "india-harappa-bce2610")["replaces"] == "india-kot-diji-bce2800"
    assert entry(shipped, "frangistan-roman-empire-bce27")["replaces"] == (
        "frangistan-roman-republic-bce509")
    replacing = {e["id"] for e in shipped["entries"] if "replaces" in e}
    assert replacing == set(MAPPING["replaces"])


def test_an_end_with_nothing_open_is_an_error():
    text = sheet([("900", "collapse", ""), ("800", "Alpha", "")])
    with pytest.raises(ChronologyError, match="no open span"):
        chron.build(text, simple_mapping(3, 3))


def test_bad_mappings_are_errors():
    text = sheet([("900", "Alpha", ""), ("800", "Beta", "Gamma"), ("700", "collapse", "")])
    base = simple_mapping(4, 4)
    bad = [
        ({"kinds": {"north-nope-bce1": "Event"}}, "no entry"),
        ({"kinds": {"north-beta-bce800": "Phase"}}, "by hand"),
        ({"kinds": {"north-beta-bce800": "Empire"}}, "by hand"),
        ({"polygons": {"north-nope-bce1": "x"}}, "no entry"),
        ({"uncertain": ["north-nope-bce1"]}, "no entry"),
        ({"replaces": {"north-beta-bce800": "south-gamma-bce800"}}, "not open"),
        ({"replaces": {"north-collapse-bce700": "north-alpha-bce900"}}, "only a Civilization"),
        ({"ends": {"north-collapse-bce700": "south-gamma-bce800"}}, "not open"),
        ({"ends": {"north-beta-bce800": "north-alpha-bce900"}}, "only an End"),
    ]
    for extra, message in bad:
        with pytest.raises(ChronologyError, match=message):
            chron.build(text, {**base, **extra})


def test_duplicate_ids_are_an_error():
    text = sheet([("900", "Alpha", ""), ("900", "Alpha", "")])
    with pytest.raises(ChronologyError, match="duplicate"):
        chron.build(text, simple_mapping(3, 3))


def test_overrides_apply(shipped):
    assert entry(shipped, "frangistan-minoans-bce2700")["polygon"] == "aegean"
    assert entry(shipped, "andes-monte-verde-bce12500")["polygon"] == "southern-chile"
    text = sheet([("900", "Alpha", "")])
    out = chron.build(text, simple_mapping(2, 2, uncertain=["north-alpha-bce900"]))
    assert out["entries"][0]["uncertain"] is True


def test_ids_are_unique_and_stable(shipped):
    ids = [e["id"] for e in shipped["entries"]]
    assert len(ids) == len(set(ids)) == 278
    for e in shipped["entries"]:
        assert e["id"] == f"{e['region']}-{chron.slug(e['name'])}-{e['convention']}{e['year']}"
    assert chron.slug("Çatalhöyük") == "catalhoyuk"
    assert chron.slug("Cucuteni–Trypillia") == "cucuteni-trypillia"


# --- Output ------------------------------------------------------------------------------------


def test_the_committed_chronology_matches_a_fresh_bake(shipped):
    committed = (CULTURE / "chronology.json").read_text(encoding="utf-8")
    assert committed == chron.chronology_json(shipped)
    review = (ROOT / "docs" / "testing" / "m5" / "chronology-review.md").read_text("utf-8")
    assert review == chron.review_table(shipped)


def test_the_review_table_lists_every_cell_and_flag(shipped):
    table = chron.review_table(shipped)
    rows = [line for line in table.splitlines() if re.match(r"\| \d", line)]
    assert len(rows) == len(shipped["entries"])
    las_vegas = next(r for r in rows if "ends Las Vegas" in r)
    assert "odd pairing" in las_vegas
    assert any("replaces Kot Diji (2,800 BCE)" in r for r in rows)
    language = next(r for r in rows if "| language |" in r and "nilo-saharan" in r)
    assert "large region" in language


def test_the_cli_writes_both_files(tmp_path):
    out, review = tmp_path / "c.json", tmp_path / "m5" / "review.md"
    args = ["--csv", str(CULTURE / "civilizations.csv"), "--mapping",
            str(CULTURE / "mapping.json"), "--out", str(out), "--review", str(review)]
    assert chron.main(args) == 0
    assert json.loads(out.read_text("utf-8"))["version"] == 1
    assert review.read_text("utf-8").startswith("# Chronology review")
    bad = tmp_path / "bad.json"
    bad.write_text(json.dumps({"conventions": []}), encoding="utf-8")
    assert chron.main(args[:2] + ["--mapping", str(bad), "--out", str(out)]) == 1


# --- Properties --------------------------------------------------------------------------------


@settings(max_examples=25, deadline=None)
@given(st.randoms(use_true_random=False))
def test_any_shuffled_row_order_gives_the_same_json(rng):
    header, *rows = CSV_TEXT.splitlines()
    bce, ce = rows[:130], rows[130:]
    # Shuffle within each convention run, keeping each run's rows in place.
    shuffled = bce[:]
    rng.shuffle(shuffled)
    shuffled_ce = ce[:]
    rng.shuffle(shuffled_ce)
    text = "\n".join([header] + shuffled + shuffled_ce)
    a = chron.build(CSV_TEXT, MAPPING)
    b = chron.build(text, MAPPING)
    strip = lambda c: [{k: v for k, v in e.items() if k != "source_row"} for e in c["entries"]]
    assert strip(a) == strip(b)


@given(st.integers(min_value=1, max_value=400_000), st.sampled_from(["bce", "ce", "approx_bp"]))
def test_any_year_round_trips_through_game_age(year, convention):
    assert chron.year_of(chron.game_age(year, convention), convention) == year
