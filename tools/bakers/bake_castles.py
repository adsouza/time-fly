# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Bake Castles of the World (`data/landmarks/castles/castles.json`).

    uv run --script tools/bakers/bake_castles.py bake \
        data/raw/castles/castles.csv data/landmarks/castles/castles.json \
        [--ohm-sources data/landmarks/ohm/sources.jsonl.gz]

Source (CC0 1.0 Universal, factual records only — linked Commons photos and Wikipedia
texts are excluded):

- Castles of the World v2.5.0 (`Flightmussy/castlemap-dataset`,
  commit `b066dcd88fb1b4aa922c71a200864f39cc71e9a8`, DOI `10.5281/zenodo.21322359`).
  Curated from Wikidata (CC0).

Deduplicates strictly against:
1. Multi-kilometre fortifications already drawn by dedicated line/world assets
   (`great_wall.tfl`, `hadrians-wall`, `walls.json`).
2. `data/landmarks/landmarks.json` (oriented-rectangle overlap against footprint,
   precinct and ruins rectangles, plus exact/strong phrase name matching within 1.5 km).
3. `data/landmarks/armories.json`, `data/landmarks/stadiums.json`,
   `data/landmarks/power_plants/plants.json` and `data/landmarks/monasteries/cistercians.csv`.
4. Dated OpenHistoricalMap buildings (`data/landmarks/ohm/linked-sources.jsonl.gz` and,
   when available, `data/landmarks/ohm/sources.jsonl.gz` or `--ohm-sources`) by exact
   Wikidata QID.
5. Internal duplicate points within 40 m (keeping the higher `fame_rank`, breaking ties by
   having a documented founding year).
"""

from __future__ import annotations

import argparse
import csv
import gzip
import json
import math
import re
import sys
import unicodedata
from collections import Counter, defaultdict
from dataclasses import dataclass
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "bake"))
from timefly_bake.log import traced

ROOT = Path(__file__).resolve().parents[2]
UPSTREAM_TAG = "v2.5.0"
UPSTREAM_COMMIT = "b066dcd88fb1b4aa922c71a200864f39cc71e9a8"
PRESENT = 2026
OLDEST_YEAR = -23974
EARTH_RADIUS_M = 6_371_000.0
DEG_M = 111_195.0

CATEGORIES = ("castle", "fortress", "palace", "ruin")
CATEGORY_ID = {name: i for i, name in enumerate(CATEGORIES)}

EXPECTED_COLUMNS = (
    "qid",
    "name",
    "category",
    "country",
    "iso",
    "lat",
    "lon",
    "year",
    "year_approx",
    "century",
    "wikipedia",
    "image",
    "sitelinks",
    "pageviews",
    "fame_rank",
    "url",
    "image_by",
    "image_licence",
)

# Fortifications already drawn by dedicated line or world tables where point proximity misses them.
COVERED_QIDS: dict[str, str] = {
    "Q12501": "great_wall.tfl (Great Wall of China)",
    "Q1190340": "great_wall.tfl (Hushan Great Wall)",
    "Q111192246": "great_wall.tfl (Great Wall of China at Huanghuacheng)",
    "Q57357": "landmarks.json hadrians-wall (Hadrian's Wall)",
    "Q927701": "culture/cities/walls.json nanjing (City Wall of Nanjing)",
}

# Footprint base + rank-scaled sizes (m), mirrored in `crates/timefly_core/src/landmarks/castles.rs`.
FOOTPRINT_BASE_M: dict[str, tuple[float, float, float, float]] = {
    "castle": (44.0, 18.0, 36.0, 14.0),
    "fortress": (52.0, 22.0, 44.0, 20.0),
    "palace": (50.0, 22.0, 38.0, 16.0),
    "ruin": (40.0, 16.0, 34.0, 12.0),
}

# Extra margin (m) when testing overlap against curated landmarks/precincts/ruins.
OVERLAP_MARGIN_M = 10.0
NAME_MATCH_RADIUS_M = 1500.0
ARMORY_RADIUS_M = 120.0
ABBEY_RADIUS_M = 150.0
INTERNAL_DUP_RADIUS_M = 40.0

QID_RE = re.compile(r"^Q[1-9]\d*$")
CENTURY_RE = re.compile(r"^(\d+)(?:st|nd|rd|th)\s+century(?:\s+(BC|BCE|AD|CE))?$", re.IGNORECASE)

# Words ignored only when checking distinctive token overlap against abbeys or phrase matches.
GENERIC_WORDS = frozenset({
    "the", "of", "de", "la", "le", "les", "du", "des", "el", "al", "in", "on", "at", "and",
    "da", "do", "di", "van", "von", "der", "die", "das", "st", "saint", "san", "santa",
    "castle", "palace", "fort", "fortress", "citadel", "chateau", "schloss", "burg", "palazzo",
    "palacio", "castelo", "castillo", "royal", "imperial", "old", "new", "great", "ruin", "ruins",
    "abbey", "monastery", "priory", "city", "wall", "walls", "gate", "tower", "house", "hall",
    "manor", "complex", "national", "historic", "state",
})

# Landmark categories that should not suppress a nearby palace/castle via substring name match alone
# (exact name equality and geometric footprint overlap still apply).
NON_FORT_PHRASE_CATEGORIES = frozenset({
    "bridge", "bridges", "bridges and engineering", "station", "train station",
    "stations & transport", "religious sites", "religious", "religious buildings",
    "church", "historic churches", "mosque", "temple", "monument", "monuments",
    "monuments & memorials", "monuments & public art", "memorials", "statue",
    "colossal statues", "fountains", "tower", "towers & skyscrapers", "skyscraper",
    "communications tower", "streets, squares & districts", "plaza", "park",
    "parks & attractions", "sports & racing", "hotels, dining & retail",
    "engineering", "engineering landmarks", "engineering works", "natural landmarks",
    "natural wonders", "wild landmarks", "nature", "university", "government & civic",
})


@dataclass(frozen=True)
class CastleRow:
    qid: str
    name: str
    category: str
    lat: float
    lon: float
    built: int  # chronology year (negative = BCE, no year zero); 0 = unknown
    approx: int  # 0 or 1
    fame_rank: int


@traced
def seed_of(entry_id: str) -> int:
    """FNV-1a 32-bit hash matching `stadiums::seed_of` in Rust."""
    h = 0x811C9DC5
    for b in entry_id.encode("utf-8"):
        h = ((h ^ b) * 0x01000193) & 0xFFFFFFFF
    return h


@traced
def entry_id(qid: str) -> str:
    return f"castle-{qid.lower()}"


@traced
def yaw_deg(qid: str) -> float:
    return (seed_of(entry_id(qid)) % 3600) / 10.0


@traced
def footprint_rect(category: str, fame_rank: int) -> tuple[float, float]:
    """Deterministic footprint `[length, width]` (m), matching Rust `castles.rs`."""
    base_l, span_l, base_w, span_w = FOOTPRINT_BASE_M[category]
    t = 1.0 - min(max(fame_rank - 1, 0), 9999) / 10_000.0
    scale = t * t * t
    return (base_l + span_l * scale, base_w + span_w * scale)


@traced
def norm_name(s: str) -> str:
    s = unicodedata.normalize("NFKD", s).encode("ascii", "ignore").decode("ascii").lower()
    return re.sub(r"[^a-z0-9]+", " ", s).strip()


@traced
def distinctive_tokens(s: str) -> set[str]:
    return {t for t in norm_name(s).split() if len(t) >= 3 and t not in GENERIC_WORDS}


@traced
def distance_m(a: tuple[float, float], b: tuple[float, float]) -> float:
    lat1, lon1 = math.radians(a[0]), math.radians(a[1])
    lat2, lon2 = math.radians(b[0]), math.radians(b[1])
    dp = lat2 - lat1
    dl = lon2 - lon1
    x = math.sin(dp * 0.5) ** 2 + math.cos(lat1) * math.cos(lat2) * math.sin(dl * 0.5) ** 2
    return 2.0 * EARTH_RADIUS_M * math.asin(min(1.0, math.sqrt(x)))


@traced
def rects_overlap(
    c1: tuple[float, float],
    yaw1_deg: float,
    size1: tuple[float, float],
    c2: tuple[float, float],
    yaw2_deg: float,
    size2: tuple[float, float],
    margin_m: float = 0.0,
) -> bool:
    """Separating-axis overlap test matching `stadiums::shares_site` in a local tangent plane."""
    lat, lon = c1
    dx = ((c2[1] - lon + 180.0) % 360.0 - 180.0) * math.cos(math.radians(lat)) * DEG_M
    dy = (c2[0] - lat) * DEG_M
    r1 = math.radians(yaw1_deg)
    r2 = math.radians(yaw2_deg)
    # In `north = +y, east = +x`, yaw clockwise from north gives axis `(sin, cos)`.
    a1 = (math.sin(r1), math.cos(r1))
    p1 = (a1[1], -a1[0])
    a2 = (math.sin(r2), math.cos(r2))
    p2 = (a2[1], -a2[0])
    h1 = (size1[0] * 0.5 + margin_m, size1[1] * 0.5 + margin_m)
    h2 = (size2[0] * 0.5, size2[1] * 0.5)
    for n in (a1, p1, a2, p2):
        reach1 = h1[0] * abs(a1[0] * n[0] + a1[1] * n[1]) + h1[1] * abs(p1[0] * n[0] + p1[1] * n[1])
        reach2 = h2[0] * abs(a2[0] * n[0] + a2[1] * n[1]) + h2[1] * abs(p2[0] * n[0] + p2[1] * n[1])
        if abs(dx * n[0] + dy * n[1]) > reach1 + reach2:
            return False
    return True


@traced
def parse_century(text: str) -> int:
    """Midpoint chronology year of a century string (e.g. `'12th century'` -> `1150`)."""
    m = CENTURY_RE.match(text.strip())
    if not m:
        return 0
    num = int(m.group(1))
    if num < 1 or num > 250:
        return 0
    era = (m.group(2) or "AD").upper()
    if era in ("BC", "BCE"):
        return -((num - 1) * 100 + 50)
    mid = (num - 1) * 100 + 50
    return mid if mid <= PRESENT else 0


@traced
def parse_year(year_text: str, approx_text: str, century_text: str) -> tuple[int, int]:
    """Parse chronology founding year (negative = BCE, no year zero) and approx flag.

    Returns `(0, 0)` when neither `year` nor `century` is documented.
    """
    raw_year = year_text.strip()
    if raw_year:
        y = int(raw_year)
        if y == 0 or y < OLDEST_YEAR or y > PRESENT:
            raise ValueError(f"year out of range: {raw_year!r}")
        raw_approx = approx_text.strip()
        if raw_approx not in ("0", "1"):
            raise ValueError(f"unexpected year_approx value: {approx_text!r}")
        return (y, int(raw_approx))
    raw_century = century_text.strip()
    if raw_century:
        mid = parse_century(raw_century)
        if mid != 0 and OLDEST_YEAR <= mid <= PRESENT:
            return (mid, 1)
    return (0, 0)


@traced
def parse_csv(path: Path) -> list[CastleRow]:
    """Read and validate `castles.csv`, keeping factual columns only (no URLs or media fields)."""
    with path.open(encoding="utf-8", newline="") as f:
        reader = csv.DictReader(f)
        cols = tuple(reader.fieldnames or ())
        if cols != EXPECTED_COLUMNS:
            raise ValueError(f"unexpected CSV columns: {cols!r}")
        out: list[CastleRow] = []
        seen_qids: set[str] = set()
        for line_no, rec in enumerate(reader, start=2):
            qid = rec["qid"].strip()
            if not QID_RE.match(qid):
                raise ValueError(f"line {line_no}: bad QID {qid!r}")
            if qid in seen_qids:
                raise ValueError(f"line {line_no}: duplicate QID {qid}")
            seen_qids.add(qid)
            name = rec["name"].strip()
            if not name:
                raise ValueError(f"line {line_no}: empty name for {qid}")
            category = rec["category"].strip().lower()
            if category not in CATEGORY_ID:
                raise ValueError(f"line {line_no}: unknown category {category!r} for {qid}")
            lat = float(rec["lat"])
            lon = float(rec["lon"])
            if not (math.isfinite(lat) and math.isfinite(lon) and abs(lat) <= 85.0 and abs(lon) <= 180.0):
                raise ValueError(f"line {line_no}: coordinates out of range for {qid}: ({lat}, {lon})")
            built, approx = parse_year(rec["year"], rec["year_approx"], rec["century"])
            fame_rank = int(rec["fame_rank"])
            if fame_rank < 1:
                raise ValueError(f"line {line_no}: bad fame_rank {fame_rank} for {qid}")
            out.append(CastleRow(
                qid=qid,
                name=name,
                category=category,
                lat=round(lat, 5),
                lon=round(lon, 5),
                built=built,
                approx=approx,
                fame_rank=fame_rank,
            ))
    return out


def _cell(lat: float, lon: float, scale: float = 10.0) -> tuple[int, int]:
    return (math.floor(lat * scale), math.floor(lon * scale))


@traced
def load_landmark_boxes(path: Path) -> list[dict]:
    data = json.loads(path.read_text(encoding="utf-8"))
    entries = []
    for e in data["entries"]:
        boxes = [(tuple(e["anchor"]), float(e["yaw_deg"]), tuple(e["footprint"]["rect"]))]
        if e.get("precinct"):
            p = e["precinct"]
            boxes.append((tuple(p["anchor"]), float(p["yaw_deg"]), tuple(p["rect"])))
        if e.get("ruins"):
            r = e["ruins"]
            boxes.append((tuple(r["anchor"]), float(r["yaw_deg"]), tuple(r["rect"])))
        entries.append({
            "id": e["id"],
            "name": e["name"],
            "norm": norm_name(e["name"]),
            "category": e["category"].lower(),
            "anchor": tuple(e["anchor"]),
            "boxes": boxes,
        })
    return entries


@traced
def load_ohm_qids(paths: list[Path]) -> set[str]:
    """Collect Wikidata QIDs from OHM building source ledgers (`historic` or `building` features)."""
    qids: set[str] = set()
    for p in paths:
        if not p.exists():
            continue
        opener = gzip.open if p.suffix == ".gz" else open
        with opener(p, "rt", encoding="utf-8") as f:
            for line in f:
                rec = json.loads(line)
                if not isinstance(rec, list) or len(rec) < 2 or not isinstance(rec[1], dict):
                    continue
                tags = rec[1]
                wd = tags.get("wikidata")
                if not isinstance(wd, str) or not QID_RE.match(wd):
                    continue
                if "historic" in tags or "building" in tags:
                    qids.add(wd)
    return qids


@traced
def load_armories(path: Path) -> list[tuple[tuple[float, float], float, tuple[float, float]]]:
    data = json.loads(path.read_text(encoding="utf-8"))
    return [
        (tuple(a["anchor"]), float(a["faces_deg"]), tuple(a["size_m"]))
        for a in data["armories"]
    ]


@traced
def load_abbeys(path: Path) -> list[tuple[str, tuple[float, float]]]:
    out = []
    with path.open(encoding="utf-8", errors="replace", newline="") as f:
        reader = csv.reader(f)
        next(reader, None)
        for parts in reader:
            if len(parts) < 3:
                continue
            try:
                lat = float(parts[1].strip().lstrip("\ufeff"))
                lon = float(parts[2].strip().lstrip("\ufeff"))
            except ValueError:
                continue
            out.append((parts[0].strip(), (lat, lon)))
    return out


@traced
def load_stadium_boxes(path: Path) -> list[tuple[tuple[float, float], float, tuple[float, float]]]:
    data = json.loads(path.read_text(encoding="utf-8"))
    return [
        (tuple(s["anchor"]), float(s["yaw_deg"]), tuple(s["rect"]))
        for s in data["stadiums"]
    ]


@traced
def load_plant_boxes(path: Path) -> list[tuple[tuple[float, float], float, tuple[float, float]]]:
    data = json.loads(path.read_text(encoding="utf-8"))
    out = []
    for row in data["plants"]:
        # name, style, lat, lon, yaw, length, width, ...
        out.append(((float(row[2]), float(row[3])), float(row[4]), (float(row[5]), float(row[6]))))
    return out


@traced
def name_matches_landmark(castle_norm: str, landmark: dict, dist_m: float) -> bool:
    """True when `castle_norm` names the same site as a nearby curated landmark entry."""
    lm_norm = landmark["norm"]
    if not castle_norm or not lm_norm:
        return False
    if castle_norm == lm_norm:
        return True
    if landmark["category"] in NON_FORT_PHRASE_CATEGORIES:
        return False
    if len(castle_norm) >= 8 and re.search(rf"\b{re.escape(castle_norm)}\b", lm_norm):
        return True
    if len(lm_norm) >= 8 and re.search(rf"\b{re.escape(lm_norm)}\b", castle_norm):
        return True
    ctoks = distinctive_tokens(castle_norm)
    etoks = distinctive_tokens(lm_norm)
    if ctoks and etoks:
        if ctoks == etoks:
            return True
        if (ctoks <= etoks or etoks <= ctoks) and (len(ctoks & etoks) >= 2 or dist_m <= 120.0):
            return True
    return False


@traced
def deduplicate(
    rows: list[CastleRow],
    landmarks: list[dict],
    armories: list[tuple[tuple[float, float], float, tuple[float, float]]],
    abbeys: list[tuple[str, tuple[float, float]]],
    other_boxes: list[tuple[tuple[float, float], float, tuple[float, float]]],
    ohm_qids: set[str],
    covered_qids: dict[str, str] = COVERED_QIDS,
) -> tuple[list[CastleRow], Counter[str]]:
    """Filter duplicates deterministically, returning kept rows sorted by `(fame_rank, qid)` and stats."""
    stats: Counter[str] = Counter()

    lm_grid: dict[tuple[int, int], list[dict]] = defaultdict(list)
    for e in landmarks:
        lm_grid[_cell(*e["anchor"], 10.0)].append(e)

    other_grid: dict[tuple[int, int], list[tuple[tuple[float, float], float, tuple[float, float]]]] = defaultdict(list)
    for box in other_boxes:
        other_grid[_cell(*box[0], 10.0)].append(box)

    abbey_grid: dict[tuple[int, int], list[tuple[str, tuple[float, float]]]] = defaultdict(list)
    for nm, pos in abbeys:
        abbey_grid[_cell(*pos, 10.0)].append((nm, pos))

    # Preserve fame_rank priority, using a documented founding year only as tie-breaker.
    ordered = sorted(rows, key=lambda r: (r.fame_rank, r.built == 0, r.qid))

    kept: list[CastleRow] = []
    kept_grid: dict[tuple[int, int], list[CastleRow]] = defaultdict(list)

    for r in ordered:
        if r.qid in covered_qids:
            stats["covered_line_or_wall"] += 1
            continue
        pos = (r.lat, r.lon)
        yaw = yaw_deg(r.qid)
        rect = footprint_rect(r.category, r.fame_rank)
        cnorm = norm_name(r.name)
        gi, gj = _cell(r.lat, r.lon, 10.0)

        matched_lm = False
        matched_name = False
        for di in (-1, 0, 1):
            for dj in (-1, 0, 1):
                for e in lm_grid.get((gi + di, gj + dj), ()):
                    d = distance_m(pos, e["anchor"])
                    if d < 3500.0 and any(
                        rects_overlap(pos, yaw, rect, bp, by, br, OVERLAP_MARGIN_M)
                        for bp, by, br in e["boxes"]
                    ):
                        matched_lm = True
                        break
                    if d <= NAME_MATCH_RADIUS_M and name_matches_landmark(cnorm, e, d):
                        matched_name = True
                        break
                if matched_lm or matched_name:
                    break
            if matched_lm or matched_name:
                break
        if matched_lm:
            stats["landmark_overlap"] += 1
            continue
        if matched_name:
            stats["landmark_name"] += 1
            continue

        if any(
            distance_m(pos, ap) <= ARMORY_RADIUS_M or rects_overlap(pos, yaw, rect, ap, ay, ar, 0.0)
            for ap, ay, ar in armories
            if abs(pos[0] - ap[0]) < 0.02 and abs(pos[1] - ap[1]) < 0.04
        ):
            stats["armory"] += 1
            continue

        ctoks = distinctive_tokens(r.name)
        matched_abbey = False
        for di in (-1, 0, 1):
            for dj in (-1, 0, 1):
                for nm, apos in abbey_grid.get((gi + di, gj + dj), ()):
                    if distance_m(pos, apos) <= ABBEY_RADIUS_M and (ctoks & distinctive_tokens(nm)):
                        matched_abbey = True
                        break
                if matched_abbey:
                    break
            if matched_abbey:
                break
        if matched_abbey:
            stats["monastery"] += 1
            continue

        matched_other = False
        for di in (-1, 0, 1):
            for dj in (-1, 0, 1):
                for bp, by, br in other_grid.get((gi + di, gj + dj), ()):
                    if distance_m(pos, bp) < 1500.0 and rects_overlap(pos, yaw, rect, bp, by, br, 0.0):
                        matched_other = True
                        break
                if matched_other:
                    break
            if matched_other:
                break
        if matched_other:
            stats["stadium_or_power_plant"] += 1
            continue

        if r.qid in ohm_qids:
            stats["ohm_wikidata"] += 1
            continue

        ki, kj = _cell(r.lat, r.lon, 100.0)
        matched_internal = False
        for di in (-1, 0, 1):
            for dj in (-1, 0, 1):
                for prev in kept_grid.get((ki + di, kj + dj), ()):
                    if distance_m(pos, (prev.lat, prev.lon)) < INTERNAL_DUP_RADIUS_M:
                        matched_internal = True
                        break
                if matched_internal:
                    break
            if matched_internal:
                break
        if matched_internal:
            stats["internal_proximity"] += 1
            continue

        kept.append(r)
        kept_grid[(ki, kj)].append(r)

    kept.sort(key=lambda r: (r.fame_rank, r.qid))
    return kept, stats


@traced
def format_table(rows: list[CastleRow]) -> str:
    """Serialize compact JSON with one row per line so diffs remain legible."""
    header = {
        "version": 1,
        "licence": "CC0 1.0",
        "sources": [
            f"Castles of the World {UPSTREAM_TAG} (Flightmussy/castlemap-dataset, "
            f"commit {UPSTREAM_COMMIT}, doi:10.5281/zenodo.21322359, CC0 1.0); "
            "curated from Wikidata (CC0)"
        ],
        "columns": (
            "qid, name, category (0=castle, 1=fortress, 2=palace, 3=ruin), "
            "lat, lon, built (chronology year, negative=BCE, 0=unknown), approx (0/1), fame_rank"
        ),
    }
    lines = [
        "{",
        f' "version": {json.dumps(header["version"])},',
        f' "licence": {json.dumps(header["licence"])},',
        f' "sources": {json.dumps(header["sources"], ensure_ascii=False)},',
        f' "columns": {json.dumps(header["columns"])},',
        ' "castles": [',
    ]
    for i, r in enumerate(rows):
        row = [r.qid, r.name, CATEGORY_ID[r.category], r.lat, r.lon, r.built, r.approx, r.fame_rank]
        comma = "," if i + 1 < len(rows) else ""
        lines.append(json.dumps(row, ensure_ascii=False, separators=(",", ":")) + comma)
    lines.append(" ]")
    lines.append("}")
    return "\n".join(lines) + "\n"


@traced
def bake(csv_path: Path, out_path: Path, ohm_sources: list[Path]) -> tuple[list[CastleRow], Counter[str]]:
    rows = parse_csv(csv_path)
    landmarks = load_landmark_boxes(ROOT / "data/landmarks/landmarks.json")
    armories = load_armories(ROOT / "data/landmarks/armories.json")
    abbeys = load_abbeys(ROOT / "data/landmarks/monasteries/cistercians.csv")
    other_boxes = (
        load_stadium_boxes(ROOT / "data/landmarks/stadiums.json")
        + load_plant_boxes(ROOT / "data/landmarks/power_plants/plants.json")
    )
    ohm_qids = load_ohm_qids(ohm_sources)
    kept, stats = deduplicate(rows, landmarks, armories, abbeys, other_boxes, ohm_qids)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(format_table(kept), encoding="utf-8")
    return kept, stats


@traced
def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="cmd", required=True)
    bake_cmd = sub.add_parser("bake", help="Deduplicate and bake castles.csv into castles.json.")
    bake_cmd.add_argument(
        "csv_path",
        type=Path,
        nargs="?",
        default=ROOT / "data/raw/castles/castles.csv",
    )
    bake_cmd.add_argument(
        "out_path",
        type=Path,
        nargs="?",
        default=ROOT / "data/landmarks/castles/castles.json",
    )
    bake_cmd.add_argument(
        "--ohm-sources",
        type=Path,
        action="append",
        default=[],
        help="Optional OHM sources.jsonl.gz ledger(s) for Wikidata QID deduplication.",
    )
    args = parser.parse_args(argv)
    ohm_paths = [ROOT / "data/landmarks/ohm/linked-sources.jsonl.gz"]
    default_sources = ROOT / "data/landmarks/ohm/sources.jsonl.gz"
    if args.ohm_sources:
        ohm_paths.extend(args.ohm_sources)
    elif default_sources.exists():
        ohm_paths.append(default_sources)
    kept, stats = bake(args.csv_path, args.out_path, ohm_paths)
    cats = Counter(r.category for r in kept)
    dated = sum(1 for r in kept if r.built != 0)
    bce = sum(1 for r in kept if r.built < 0)
    print(f"Kept {len(kept)} entries (dated={dated}, bce={bce}, undated={len(kept) - dated})")
    print(f"By category: {dict(sorted(cats.items()))}")
    print(f"Dropped ({sum(stats.values())} total): {dict(sorted(stats.items()))}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
