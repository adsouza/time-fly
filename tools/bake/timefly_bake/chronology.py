"""``timefly-bake chronology``: the owner's civilizations sheet into the game's chronology.

Reads ``data/culture/civilizations.csv`` (the owner's sheet with the logged corrections) and the
hand-written, reviewed ``data/culture/mapping.json``, and writes ``data/culture/chronology.json``
(committed; the core compiles it in) plus a Markdown review table listing every cell (M5 plan,
D1 and D2, Task 2).

The mapping holds the convention runs (row ranges: the descending run is BCE and the ascending
run CE, ruling O1), per-entry kind overrides (the admixtures of Appendix C, and any word-list
miss), polygon overrides (D3), ``replaces`` links and explicit ``ends`` (Appendix B), end
dates (``end_dates``: a civilization's span closes at that date, as "1100 BCE" or "1450 CE"),
caption labels (``labels``: the name captions show where the sheet's reads as something else, as
"Harappa" reads as the city), and ``uncertain`` flags. Entry ids are ``<region>-<slug(name)>-<convention><year>``.

Attribution follows ruling O3: a repeated name whose span is still open in its column is a
``Phase`` and renews that civilization; an ``End`` closes the most recent open span in its column
unless the mapping names what it ends; a civilization that ``replaces`` another closes it; an
``Admixture`` starts and ends nothing. A civilization with an end date is closed from that date: a
later ``End`` cannot pair with it, and a later row with its name starts a new span.
"""

from __future__ import annotations

import argparse
import csv
import io
import json
import logging
import re
import sys
import unicodedata
from dataclasses import dataclass
from pathlib import Path

from timefly_bake import log
from timefly_bake.log import traced

_log = logging.getLogger(__name__)

PRESENT_CE = 2026
CHRONOLOGY_VERSION = 1
CONVENTIONS = ("bce", "ce", "approx_bp")
KINDS = ("Civilization", "Phase", "End", "Admixture", "Event", "Technology")

# Word lists that propose kinds; the mapping corrects them (D2).
_END_NAMES = {"collapse", "fall", "fall of rome"}
_TECHNOLOGY_NAMES = {
    "alphabet", "atlatl", "barley", "bow & arrow", "bronze", "cattle", "cattle farming", "copper",
    "corn", "crops", "cuneiform script", "dogs", "farming", "greek writing", "iron",
    "iron smelting", "isthmian script", "knives", "language", "millet", "millet farming", "money",
    "ovicaprid farming", "paper", "phoenician alphabet", "pottery", "rice", "sanskrit", "silk",
    "sorghum", "sorghum farming", "soybeans", "spindles & donkeys", "squash", "wheels", "writing",
    "budj bim eel traps", "igbo-ukwu bronzes",
}
_TECHNOLOGY_PREFIXES = ("farming (", "pottery (", "bronze (", "horses (", "chariots (", "coins (")
_EVENT_NAMES = {
    "austronesian expansion", "bantu expansion", "blombos cave engravings", "borobudur",
    "buddhism", "chauvet cave art", "christianity", "civil war", "cold snap", "decline",
    "desertification", "division", "drought", "great pyramid", "greek classical",
    "greek dark age", "homo sapiens (jebel irhoud)", "lake mungo burials", "lascaux cave art",
    "madagascar settled", "maltese temples", "modern humans arrive", "modern humans leave africa",
    "neanderthals vanish", "persian war", "polytheism", "silla unification", "step pyramid",
    "stonehenge", "tonga settled", "tyre surrenders", "unification", "varna gold",
    "watson brake mounds",
}

# Base regions larger than about 5 million km2, flagged in the review table so the owner can add
# smaller polygon overrides (D3). Task 3 recomputes this from the drawn polygons.
LARGE_REGIONS = {
    "amazonia-and-caribbean", "arctic", "australia", "central-asia", "china", "frangistan",
    "nilo-saharan", "north-america", "sahel", "southeast-asia", "steppes", "west-africa",
}
# A collapse ending a span older than this is flagged as an odd pairing for review.
_ODD_PAIRING_YEARS = 3000.0


class ChronologyError(ValueError):
    """The sheet or the mapping is inconsistent (a bad year, an End with nothing open, ...)."""


@dataclass(frozen=True)
class Cell:
    row: int  # 1-based line in the CSV; the header is row 1
    year_text: str
    column: str
    name: str


@traced
def slug(text: str) -> str:
    """Lower-case ASCII slug: accents folded, every other run of non-alphanumerics one hyphen."""
    folded = unicodedata.normalize("NFKD", text.replace("–", "-"))
    ascii_text = folded.encode("ascii", "ignore").decode("ascii").lower()
    return re.sub(r"[^a-z0-9]+", "-", ascii_text).strip("-")


@traced
def game_age(year: int, convention: str) -> float:
    """Years before 2026 CE (D1): CE ``2026 - n``, BCE ``2026 + n - 1``, approximate BP
    ``n + 76``. Year zero does not exist in either era and is rejected."""
    if convention not in CONVENTIONS:
        raise ChronologyError(f"unknown convention {convention!r}")
    if convention != "approx_bp" and year == 0:
        raise ChronologyError("there is no year zero")
    if year < 0:
        raise ChronologyError(f"negative year {year}")
    if convention == "ce":
        return float(PRESENT_CE - year)
    if convention == "bce":
        return float(PRESENT_CE + year - 1)
    return float(year + 76)


@traced
def year_of(game_years: float, convention: str) -> int:
    """The inverse of :func:`game_age`."""
    if convention == "ce":
        return int(round(PRESENT_CE - game_years))
    if convention == "bce":
        return int(round(game_years - PRESENT_CE + 1))
    if convention == "approx_bp":
        return int(round(game_years - 76))
    raise ChronologyError(f"unknown convention {convention!r}")


@traced
def parse_year(text: str) -> int:
    """A year cell as written ("313,000", "850") as a number."""
    cleaned = text.strip().replace(",", "")
    if not cleaned.isdigit():
        raise ChronologyError(f"not a year: {text!r}")
    return int(cleaned)


@traced
def read_sheet(text: str) -> tuple[list[str], list[tuple[int, str, list[str]]]]:
    """The header's region columns and every data row as ``(row, year cell, cells)``."""
    rows = list(csv.reader(io.StringIO(text)))
    if not rows or rows[0][0] != "Year":
        raise ChronologyError("the sheet must start with a Year column")
    columns = rows[0][1:]
    data = []
    for index, row in enumerate(rows[1:], start=2):
        if len(row) != len(columns) + 1:
            raise ChronologyError(f"row {index}: {len(row)} fields, expected {len(columns) + 1}")
        data.append((index, row[0], row[1:]))
    return columns, data


@traced
def cells_of(columns: list[str], data) -> list[Cell]:
    """Every non-empty cell. Rows with no entries (the sheet's empty 11,000 row) give none."""
    out = []
    for row, year_text, cells in data:
        for column, name in zip(columns, cells):
            if name.strip():
                out.append(Cell(row, year_text, column, name.strip()))
    return out


def _convention(row: int, mapping: dict) -> str:
    for run in mapping["conventions"]:
        first, last = run["rows"]
        if first <= row <= last:
            return run["convention"]
    raise ChronologyError(f"row {row} is in no convention run")


@traced
def proposed_kind(name: str) -> str:
    """The word lists' proposal for a cell (D2); the mapping overrides it."""
    lower = name.lower()
    if lower in _END_NAMES or lower.startswith("fall "):
        return "End"
    if lower in _TECHNOLOGY_NAMES or lower.startswith(_TECHNOLOGY_PREFIXES):
        return "Technology"
    if lower in _EVENT_NAMES:
        return "Event"
    return "Civilization"


_END_DATE = re.compile(r"^\s*([\d,]+)\s+(BCE|CE)\s*$")


@traced
def parse_end_date(text: str) -> tuple[int, str]:
    """An end date as the mapping writes it ("1100 BCE", "1,450 CE") as ``(year, convention)``."""
    match = _END_DATE.match(text)
    if not match:
        raise ChronologyError(f"not an end date: {text!r} (want e.g. '1100 BCE' or '1450 CE')")
    return parse_year(match.group(1)), match.group(2).lower()


def _entry_id(region: str, name: str, convention: str, year: int) -> str:
    return f"{region}-{slug(name)}-{convention}{year}"


@traced
def build(csv_text: str, mapping: dict) -> dict:
    """The chronology: regions in column order and entries oldest first (D1)."""
    columns, data = read_sheet(csv_text)
    regions = [slug(c) for c in columns]
    region_of = dict(zip(columns, regions))
    entries = []
    for cell in cells_of(columns, data):
        convention = _convention(cell.row, mapping)
        year = parse_year(cell.year_text)
        region = region_of[cell.column]
        entries.append(
            {
                "id": _entry_id(region, cell.name, convention, year),
                "region": region,
                "name": cell.name,
                "kind": proposed_kind(cell.name),
                "source_row": cell.row,
                "source_text": cell.year_text,
                "convention": convention,
                "year": year,
                "game_age": game_age(year, convention),
                "uncertain": False,
                "polygon": region,
            }
        )
    ids = [e["id"] for e in entries]
    if len(set(ids)) != len(ids):
        dupes = sorted({i for i in ids if ids.count(i) > 1})
        raise ChronologyError(f"duplicate ids: {dupes}")
    by_id = {e["id"]: e for e in entries}
    for section in ("kinds", "polygons", "replaces", "ends", "end_dates", "labels"):
        for key in mapping.get(section, {}):
            if key not in by_id:
                raise ChronologyError(f"mapping {section}: no entry {key!r}")
    for key in mapping.get("uncertain", []):
        if key not in by_id:
            raise ChronologyError(f"mapping uncertain: no entry {key!r}")
    for key, kind in mapping.get("kinds", {}).items():
        if kind not in KINDS or kind == "Phase":
            raise ChronologyError(f"mapping kinds: {key}: {kind!r} cannot be set by hand")
        by_id[key]["kind"] = kind
    for key, polygon in mapping.get("polygons", {}).items():
        by_id[key]["polygon"] = polygon
    for key in mapping.get("uncertain", []):
        by_id[key]["uncertain"] = True
    for key in mapping.get("attested_by", []):
        if key not in by_id or by_id[key]["kind"] != "Civilization":
            raise ChronologyError(f"mapping attested_by: expected a civilization: {key}")
        by_id[key]["attested_by"] = True
    for key, label in mapping.get("labels", {}).items():
        if not label.strip():
            raise ChronologyError(f"mapping labels: {key} has an empty label")
        by_id[key]["label"] = label
    for key, text in mapping.get("end_dates", {}).items():
        e = by_id[key]
        if e["kind"] != "Civilization":
            raise ChronologyError(f"mapping end_dates: {key} is a {e['kind']}, not a Civilization")
        year, convention = parse_end_date(text)
        end_age = game_age(year, convention)
        if end_age >= e["game_age"]:
            raise ChronologyError(f"mapping end_dates: {key} ends at or before it starts ({text})")
        e["end_year"] = year
        e["end_convention"] = convention
        e["end_game_age"] = end_age
    # Oldest first; within a year, column order, then id (independent of the sheet's row order).
    entries.sort(key=lambda e: (-e["game_age"], regions.index(e["region"]), e["id"]))
    _attribute(entries, regions, mapping)
    return {
        "version": CHRONOLOGY_VERSION,
        "present_ce": PRESENT_CE,
        "regions": regions,
        "entries": entries,
    }


def _attribute(entries: list[dict], regions: list[str], mapping: dict) -> None:
    """Phases, ends and replacements per column, in date order (O3, D2)."""
    replaces = mapping.get("replaces", {})
    explicit_ends = mapping.get("ends", {})
    by_id = {e["id"]: e for e in entries}
    for key, target in list(replaces.items()) + list(explicit_ends.items()):
        if target not in by_id:
            raise ChronologyError(f"mapping: {key} names unknown entry {target!r}")
    for region in regions:
        # name -> (span start id, the game age it was last renewed)
        open_spans: dict[str, tuple[str, float]] = {}
        for entry in (e for e in entries if e["region"] == region):
            # Spans whose end date has come are closed (at that date they are already closed).
            for name, (start, _) in list(open_spans.items()):
                end_age = by_id[start].get("end_game_age")
                if end_age is not None and end_age >= entry["game_age"]:
                    del open_spans[name]
            kind = entry["kind"]
            if kind != "Civilization" and entry["id"] in replaces:
                raise ChronologyError(f"{entry['id']}: only a Civilization can replace another")
            if kind != "End" and entry["id"] in explicit_ends:
                raise ChronologyError(f"{entry['id']}: only an End can end another")
            if kind == "Civilization":
                if entry["name"] in open_spans:
                    if "end_game_age" in entry:
                        raise ChronologyError(f"{entry['id']}: a phase cannot have an end date")
                    entry["kind"] = "Phase"
                    start, _ = open_spans[entry["name"]]
                    open_spans[entry["name"]] = (start, entry["game_age"])
                    continue
                if entry["id"] in replaces:
                    target = by_id[replaces[entry["id"]]]
                    if open_spans.get(target["name"], ("",))[0] != target["id"]:
                        raise ChronologyError(f"{entry['id']} replaces {target['id']}, not open")
                    if "end_game_age" in target:
                        raise ChronologyError(f"{entry['id']} replaces {target['id']}, which "
                                              "has an end date")
                    del open_spans[target["name"]]
                    entry["replaces"] = target["id"]
                open_spans[entry["name"]] = (entry["id"], entry["game_age"])
            elif kind == "End":
                if entry["id"] in explicit_ends:
                    target_id = explicit_ends[entry["id"]]
                    name = by_id[target_id]["name"]
                    if open_spans.get(name, ("",))[0] != target_id:
                        raise ChronologyError(f"{entry['id']} ends {target_id}, which is not open")
                else:
                    if not open_spans:
                        raise ChronologyError(f"{entry['id']}: an End with no open span")
                    name = min(open_spans, key=lambda n: open_spans[n][1])
                    target_id = open_spans[name][0]
                if "end_game_age" in by_id[target_id]:
                    raise ChronologyError(f"{entry['id']} ends {target_id}, which has an end date")
                entry["ends"] = target_id
                del open_spans[name]


@traced
def chronology_json(chronology: dict) -> str:
    """The committed file's text: stable key order, one entry per line block, UTF-8."""
    return json.dumps(chronology, ensure_ascii=False, indent=1) + "\n"


def _display_year(entry: dict, prefix: str = "") -> str:
    year = f"{entry[prefix + 'year']:,}"
    return {"bce": f"{year} BCE", "ce": f"{year} CE", "approx_bp": f"about {year} BP"}[
        entry[prefix + "convention"]
    ]


@traced
def review_table(chronology: dict) -> str:
    """The owner's review table (Task 2, Step 3): every cell with its row, source text,
    convention, game age, kind, region, polygon, what it ends or replaces, and flags."""
    by_id = {e["id"]: e for e in chronology["entries"]}
    lines = [
        "# Chronology review",
        "",
        "Generated by `timefly-bake chronology` from `data/culture/civilizations.csv` and",
        "`data/culture/mapping.json`; do not edit by hand. Flags: *uncertain* (the mapping marks",
        "it), *large region* (a column region over about 5 million km² with no smaller polygon),",
        f"*odd pairing* (an End closing a span over {int(_ODD_PAIRING_YEARS):,} years old).",
        "",
        "| Row | Year cell | Date | Game age | Region | Name | Kind | Polygon | Ends, replaces or until "
        "| Flags |",
        "|---|---|---|---|---|---|---|---|---|---|",
    ]
    for e in chronology["entries"]:
        flags = []
        if e.get("attested_by"):
            flags.append("present by this date")
        if e["uncertain"]:
            flags.append("uncertain")
        if e["polygon"] == e["region"] and e["region"] in LARGE_REGIONS:
            flags.append("large region")
        link = ""
        if "ends" in e:
            target = by_id[e["ends"]]
            link = f"ends {target['name']} ({_display_year(target)})"
            if target["game_age"] - e["game_age"] > _ODD_PAIRING_YEARS:
                flags.append("odd pairing")
        elif "replaces" in e:
            target = by_id[e["replaces"]]
            link = f"replaces {target['name']} ({_display_year(target)})"
        if "end_year" in e:
            link = "; ".join(x for x in (link, f"until {_display_year(e, 'end_')}") if x)
        lines.append(
            f"| {e['source_row']} | {e['source_text']} | {_display_year(e)} | "
            f"{e['game_age']:,.0f} | {e['region']} | {e['name']} | {e['kind']} | {e['polygon']} | "
            f"{link} | {', '.join(flags)} |"
        )
    return "\n".join(lines) + "\n"


@traced
def bake_chronology(csv_path: Path, mapping_path: Path, out: Path, review: Path | None) -> dict:
    """Reads the sheet and mapping, writes the chronology and, if asked, the review table."""
    chronology = build(
        csv_path.read_text(encoding="utf-8"), json.loads(mapping_path.read_text("utf-8"))
    )
    out.write_text(chronology_json(chronology), encoding="utf-8")
    if review is not None:
        review.parent.mkdir(parents=True, exist_ok=True)
        review.write_text(review_table(chronology), encoding="utf-8")
    _log.info("chronology: %d entries in %d regions", len(chronology["entries"]),
              len(chronology["regions"]))
    return chronology


def _parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(prog="timefly-bake chronology", description=__doc__.split("\n")[0])
    p.add_argument("--csv", type=Path, required=True, help="data/culture/civilizations.csv")
    p.add_argument("--mapping", type=Path, required=True, help="data/culture/mapping.json")
    p.add_argument("--out", type=Path, required=True, help="data/culture/chronology.json")
    p.add_argument("--review", type=Path, help="docs/testing/m5/chronology-review.md")
    p.add_argument("--log-level", default="INFO", help="stderr log level (default INFO)")
    return p


@traced
def main(argv=None) -> int:
    """``timefly-bake chronology --csv ... --mapping ... --out ... [--review ...]``."""
    args = _parser().parse_args(sys.argv[1:] if argv is None else argv)
    log.configure(None, args.log_level)
    try:
        bake_chronology(args.csv, args.mapping, args.out, args.review)
    except ChronologyError as exc:
        _log.error("chronology: %s", exc)
        return 1
    return 0
