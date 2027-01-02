#!/usr/bin/env python3
"""Bake D-PLACE forager camp parameters and generate the Ethnographic Atlas house-shape audit.

Inputs (pinned under ``dataset_snapshots`` in ``data/sources.json``):
  - D-PLACE ``dplace-dataset-binford`` v3.3 (Binford 2001): 339 hunter-gatherer societies.
  - D-PLACE ``dplace-dataset-ea`` v3.3 (Murdock et al. 1999; Gray 1999): 1,291 societies.
  - Beck et al. (2023) Koppen-Geiger 0.1-degree raster (``1901_1930/koppen_geiger_0p1.tif``),
    read from ``--koppen``, ``data/raw/dplace/koppen_1901_1930_0p1.tif``,
    ``data/raw/koppen/koppen_geiger_tif.zip``, or extracted via HTTP range requests from the
    pinned URL in ``data/sources.json``.

Outputs (kept strictly separate under CC BY-NC 4.0):
  - ``data/culture/forager_camps.json``: Biome-varying mobile forager density, camp size, and
    shelter count bounds (from Binford ``B008``, ``B009``, ``B010``, ``B011``, ``B022``, ``B024``).
  - ``docs/testing/m5/dplace-house-audit.md``: Comparison of Time Fly's pre-colonial (1510 CE)
    village ground plan and roof shape against the nearest Ethnographic Atlas societies
    (``EA079``, ``EA082``, ``EA081``, ``EA083``).

Note on Binford variables ``B022`` and ``B024``:
  D-PLACE's ``variables.csv`` text descriptions mislabel ``B022`` and ``B024`` as "mean household
  size", whereas their numeric values equal ``GRP1 / HH`` (``B010 / B015``, median ~2.56
  households per small camp) and ``GRP2 / HH`` (``B011 / B015``, median ~7.35 households per
  aggregated camp). This baker uses them as household/shelter counts per camp.

Usage:
  uv run --project tools/bake python tools/bakers/bake_dplace.py
  uv run --project tools/bake python tools/bakers/bake_dplace.py --no-download
"""

from __future__ import annotations

import argparse
import csv
import hashlib
import json
import math
import re
import statistics
import struct
import sys
import urllib.request
import zipfile
import zlib
from collections import Counter, defaultdict
from pathlib import Path
from typing import Any

_REPO_ROOT = Path(__file__).resolve().parents[2]
_BAKE = str(_REPO_ROOT / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import configure, traced  # noqa: E402

BIOME_ORDER = (
    "TropicalRainforest",
    "MonsoonSavanna",
    "HotDesert",
    "ColdDesert",
    "Steppe",
    "Mediterranean",
    "TemperateBroadleaf",
    "TemperateRainforest",
    "Boreal",
    "Tundra",
    "IceCap",
    "Alpine",
)

# Exact match with crates/timefly_core/src/region/biome.rs::biome_from_koppen.
_KOPPEN_TO_BIOME = {
    1: "TropicalRainforest",
    2: "TropicalRainforest",
    3: "MonsoonSavanna",
    4: "HotDesert",
    5: "ColdDesert",
    6: "Steppe",
    7: "Steppe",
    8: "Mediterranean",
    9: "Mediterranean",
    10: "Mediterranean",
    11: "TemperateBroadleaf",
    12: "TemperateBroadleaf",
    13: "TemperateBroadleaf",
    14: "TemperateBroadleaf",
    15: "TemperateRainforest",
    16: "TemperateRainforest",
    17: "TemperateBroadleaf",
    18: "TemperateBroadleaf",
    19: "Boreal",
    20: "Boreal",
    21: "TemperateBroadleaf",
    22: "TemperateBroadleaf",
    23: "Boreal",
    24: "Boreal",
    25: "TemperateBroadleaf",
    26: "TemperateBroadleaf",
    27: "Boreal",
    28: "Boreal",
    29: "Tundra",
    30: "IceCap",
}

KIT_DEFAULT_SHAPE: dict[str, tuple[str, str]] = {
    "indus": ("rect", "flat"),
    "near-east-mud-brick": ("rect", "flat"),
    "egyptian-mud-brick": ("rect", "flat"),
    "pueblo": ("rect", "flat"),
    "mediterranean-stone": ("rect", "pitched"),
    "ottoman-timber": ("rect", "pitched"),
    "european-timber": ("rect", "pitched"),
    "russian-izba": ("rect", "pitched"),
    "east-slavic-khata": ("rect", "pitched"),
    "chinese-earth-timber": ("rect", "pitched"),
    "japanese-timber": ("rect", "pitched"),
    "american-adobe-stone": ("rect", "pitched"),
    "north-american": ("rect", "pitched"),
    "northwest-plank": ("rect", "pitched"),
    "eastern-woodlands": ("round", "curved_cone"),
    "plains": ("round", "curved_cone"),
    "african-round-house": ("round", "curved_cone"),
    "african-homestead": ("round", "curved_cone"),
    "ethiopian-highland": ("round", "curved_cone"),
    "african-forest": ("rect", "pitched"),
    "steppe-yurt": ("round", "curved_cone"),
    "asian-stilts": ("rect", "pitched"),
    "southeast-asian-ground": ("rect", "pitched"),
    "pacific-islands": ("rect", "pitched"),
    "northern-arctic": ("round", "curved_cone"),
    "chibchan": ("round", "curved_cone"),
    "tropical-lowlands": ("round", "curved_cone"),
    "lowland-longhouse": ("rect", "pitched"),
    "mapuche-ruka": ("rect", "pitched"),
    "malagasy-highland": ("rect", "pitched"),
    "malagasy-east": ("rect", "pitched"),
    "malagasy-west": ("rect", "pitched"),
    "south-asian-village": ("rect", "pitched"),
    "camps": ("round", "curved_cone"),
}

_EA_WALL_NAMES = {
    1: "stone/stucco/brick",
    2: "plaster/wattle-and-daub",
    3: "wood/bamboo",
    4: "bark",
    5: "hides/skins",
    6: "fabric/felt",
    7: "mats/lattice",
    8: "grass/leaves/thatch",
    9: "adobe/dried brick",
    10: "open walls",
    11: "same as roof",
}

_EA_ROOF_MAT_NAMES = {
    1: "stone/slate",
    2: "plaster/clay",
    3: "wood/bamboo/shingles",
    4: "bark",
    5: "hides/skins",
    6: "fabric/felt",
    7: "mats",
    8: "grass/leaves/thatch",
    9: "earth/turf",
    10: "ice/snow",
    11: "tile/fired brick",
}

_ETHNONYM_FIXES = {
    "!Kung": "Ju/'hoansi (San)",
    "Kung": "Ju/'hoansi (San)",
    "Kung Bushmen": "Ju/'hoansi (San)",
    "Yurak-Samoyeds": "Nenets",
    "Ob Ostyak": "Khanty",
    "Selkup": "Selkup",
    "Lapps": "Sami",
    "Montagnais": "Innu",
    "Naskapi": "Innu (Naskapi)",
    "Dogrib": "Tlicho",
    "Kutchin": "Gwich'in",
    "Slave": "Dehcho Dene",
    "Slavey": "Dehcho Dene",
    "Hare": "K'asho Got'ine",
    "Beaver": "Dane-zaa",
    "Sekani": "Tsek'ene",
    "Carrier": "Dakelh",
    "Chipewyan": "Denesuline",
    "Kwakiutl": "Kwakwaka'wakw",
    "Nootka": "Nuu-chah-nulth",
    "Bella Coola": "Nuxalk",
    "Thompson": "Nlaka'pamux",
    "Shuswap": "Secwepemc",
    "Lillooet": "St'at'imc",
    "Diegueno": "Kumeyaay",
    "Diegueño": "Kumeyaay",
    "Papago": "Tohono O'odham",
    "Navaho": "Navajo (Diné)",
    "Creek": "Muscogee",
    "Ojibwa": "Ojibwe",
    "Chippewa": "Ojibwe",
    "Saulteaux": "Ojibwe",
    "Eastern Ojibwa": "Eastern Ojibwe",
    "Ona": "Selk'nam",
    "Yahgan": "Yaghan",
    "Alacaluf": "Kawésqar",
    "Goajiro": "Wayuu",
    "Cuna": "Guna",
    "Choco": "Emberá",
    "Yaruro": "Pumé",
    "Cágaba": "Kogi (Kággaba)",
    "Jivaro": "Shuar",
    "Campas": "Asháninka",
    "Banyaruanda": "Banyarwanda",
    "Goldi": "Nanai",
    "Gilyak": "Nivkh",
    "Tungus": "Evenki",
    "Kamchadal": "Itelmen",
    "Chukchee": "Chukchi",
    "Vogul": "Mansi",
    "Orotch": "Oroch",
    "Mbuti Pygmies": "Mbuti",
}

_DEPRECATED_PATTERNS = (
    (re.compile(r"\bbushm(?:e|a)n\b", re.IGNORECASE), "San"),
    (re.compile(r"\bhottentots?\b", re.IGNORECASE), "Khoekhoe"),
    (re.compile(r"\bkaffirs?\b", re.IGNORECASE), "Nguni"),
    (re.compile(r"\bpygm(?:y|ies)\b", re.IGNORECASE), "forest foragers"),
    (re.compile(r"\beskimos?\b", re.IGNORECASE), "Inuit/Yupik"),
    (re.compile(r"\blapps?\b", re.IGNORECASE), "Sami"),
    (re.compile(r"\bsamoyeds?\b", re.IGNORECASE), "Samoyedic"),
    (re.compile(r"\bostyaks?\b", re.IGNORECASE), "Khanty"),
    (re.compile(r"\bvoguls?\b", re.IGNORECASE), "Mansi"),
    (re.compile(r"\btungus\b", re.IGNORECASE), "Evenki"),
)

_KOPPEN_MEMBER = "1901_1930/koppen_geiger_0p1.tif"
_SHELTER_MIN_CLAMP = (1, 6)
_SHELTER_MAX_CLAMP = (2, 12)
_CITATIONS = [
    "Kirby, K. R., Gray, R. D., Greenhill, S. J., Jordan, F. M., Gomes-Ng, S., Bibiko, H.-J., Blasi, D. E., Botero, C. A., Bowern, C., Ember, C. R., Leehr, D., Low, B. S., McCarter, J., Divale, W., & Gavin, M. C. (2016). D-PLACE: A global database of cultural, linguistic and environmental diversity. PLOS ONE 11(7): e0158391. https://doi.org/10.1371/journal.pone.0158391",
    "Binford, L. R. (2001). Constructing Frames of Reference: An Analytical Method for Archaeological Theory Building Using Hunter-Gatherer and Environmental Data Sets. University of California Press. (D-PLACE dplace-dataset-binford v3.3)",
    "Murdock, G. P., Textor, R., Barry, H. III, White, D. R., Gray, J. P., & Divale, W. T. (1999). Ethnographic Atlas. World Cultures 10:24-136. (D-PLACE dplace-dataset-ea v3.3)",
    "Beck, H. E., McVicar, T. R., Vergopolan, N., Berg, A., Lutsko, N. J., Dufour, A., Zeng, Z., Jiang, X., van Dijk, A. I. J. M., & Miralles, D. G. (2023). High-resolution (1 km) Koppen-Geiger maps for 1901-2099 based on constrained CMIP6 projections. Scientific Data 10, 724.",
]

# Pre-fix baseline measured by running this audit against origin/main (83621b8) prior to #1516 fixes.
# Set to None until measured, then updated from the baseline audit run.
_PRE_FIX_BASELINE: dict[str, Any] | None = {
    "plan": (816, 1197),
    "roof": (753, 1135),
}


@traced
def biome_from_koppen(code: int) -> str | None:
    """Map a Beck et al. (2023) Koppen-Geiger code (1..30) to a Time Fly BiomeClass name."""
    return _KOPPEN_TO_BIOME.get(int(code))


@traced
def ea_plan_group(code: int | None) -> str | None:
    """Group EA079 ground-plan codes into ``round`` (1..4) or ``rect`` (5..6)."""
    if code in (1, 2, 3, 4):
        return "round"
    if code in (5, 6):
        return "rect"
    return None


@traced
def ea_roof_group(code: int | None) -> str | None:
    """Group EA082 roof-shape codes into ``curved_cone``, ``flat``, or ``pitched``."""
    if code in (1, 2, 3, 4, 5):
        return "curved_cone"
    if code == 7:
        return "flat"
    if code in (6, 8, 9):
        return "pitched"
    return None


@traced
def respectful_name(name: str) -> str:
    """Replace outdated historical ethnonyms from legacy ethnographic sources with current names."""
    cleaned = _ETHNONYM_FIXES.get(name.strip(), name.strip())
    for pat, repl in _DEPRECATED_PATTERNS:
        cleaned = pat.sub(repl, cleaned)
    return cleaned


@traced
def ensure_snapshots(
    sources_path: Path, raw_dir: Path, no_download: bool = False
) -> dict[str, list[dict[str, Any]]]:
    """Verify (and optionally download) pinned D-PLACE CSVs from ``data/sources.json``."""
    manifest = json.loads(sources_path.read_text(encoding="utf-8"))
    grouped: dict[str, list[dict[str, Any]]] = {}
    for snap in manifest.get("dataset_snapshots", []):
        if not snap.get("name", "").startswith("dplace-dataset-"):
            continue
        grouped[snap["name"]] = snap["files"]
        for entry in snap["files"]:
            _verify_or_fetch_file(entry, raw_dir.parent, no_download)
    for req in ("dplace-dataset-binford", "dplace-dataset-ea"):
        if req not in grouped:
            raise ValueError(f"missing {req!r} in {sources_path} dataset_snapshots")
    return grouped


def _verify_or_fetch_file(entry: dict[str, Any], raw_root: Path, no_download: bool) -> Path:
    dest = raw_root / entry["path"]
    if dest.exists():
        data = dest.read_bytes()
        _check_digest(entry, data, dest)
        return dest
    if no_download:
        raise FileNotFoundError(f"missing {dest} (pass without --no-download to fetch)")
    dest.parent.mkdir(parents=True, exist_ok=True)
    req = urllib.request.Request(entry["url"], headers={"User-Agent": "time-fly-bake/1.0"})
    with urllib.request.urlopen(req, timeout=60) as resp:
        data = resp.read()
    _check_digest(entry, data, dest)
    dest.write_bytes(data)
    return dest


def _check_digest(entry: dict[str, Any], data: bytes, path: Path) -> None:
    if len(data) != entry["bytes"]:
        raise ValueError(f"{path}: expected {entry['bytes']} bytes, got {len(data)}")
    got = hashlib.sha256(data).hexdigest()
    if got != entry["sha256"]:
        raise ValueError(f"{path}: sha256 mismatch: expected {entry['sha256']}, got {got}")


def _fetch_http_range(url: str, start: int, end: int) -> bytes:
    req = urllib.request.Request(
        url,
        headers={"Range": f"bytes={start}-{end}", "User-Agent": "time-fly-bake/1.0"},
    )
    with urllib.request.urlopen(req, timeout=30) as resp:
        return resp.read()


def _extract_koppen_member_via_range(sources_path: Path, out_path: Path) -> Path:
    manifest = json.loads(sources_path.read_text(encoding="utf-8"))
    kentry = next(f for f in manifest["files"] if f["path"] == "koppen/koppen_geiger_tif.zip")
    url, size = kentry["url"], int(kentry["bytes"])
    tail = _fetch_http_range(url, size - 65536, size - 1)
    eocd = tail.rfind(b"PK\x05\x06")
    cd_size, cd_off = struct.unpack_from("<II", tail, eocd + 12)
    cd = _fetch_http_range(url, cd_off, cd_off + cd_size - 1)
    pos = 0
    while pos < len(cd):
        if cd[pos : pos + 4] != b"PK\x01\x02":
            break
        comp, csize, _usize, nlen, elen, clen = struct.unpack_from("<H8xIIHHH", cd, pos + 10)
        loff = struct.unpack_from("<I", cd, pos + 42)[0]
        name = cd[pos + 46 : pos + 46 + nlen].decode("utf-8")
        if name == _KOPPEN_MEMBER:
            hdr = _fetch_http_range(url, loff, loff + 30 + len(name) + 1024 + csize)
            fnlen, exlen = struct.unpack_from("<HH", hdr, 26)
            raw = hdr[30 + fnlen + exlen : 30 + fnlen + exlen + csize]
            tif = zlib.decompress(raw, -15) if comp == 8 else raw
            out_path.parent.mkdir(parents=True, exist_ok=True)
            out_path.write_bytes(tif)
            return out_path
        pos += 46 + nlen + elen + clen
    raise FileNotFoundError(f"{_KOPPEN_MEMBER} not found in {url}")


@traced
def resolve_koppen_tif(
    sources_path: Path, raw_dir: Path, koppen_arg: Path | None, no_download: bool
) -> Path:
    """Locate or extract Beck et al. (2023) ``1901_1930/koppen_geiger_0p1.tif``."""
    if koppen_arg is not None:
        if not koppen_arg.exists():
            raise FileNotFoundError(f"missing --koppen file: {koppen_arg}")
        return koppen_arg
    cached = raw_dir / "koppen_1901_1930_0p1.tif"
    if cached.exists():
        return cached
    zip_path = raw_dir.parent / "koppen" / "koppen_geiger_tif.zip"
    if zip_path.exists():
        with zipfile.ZipFile(zip_path) as zf:
            cached.parent.mkdir(parents=True, exist_ok=True)
            cached.write_bytes(zf.read(_KOPPEN_MEMBER))
        return cached
    if no_download:
        raise FileNotFoundError(f"missing {cached} and {zip_path} (--no-download)")
    return _extract_koppen_member_via_range(sources_path, cached)


@traced
def load_koppen_grid(tif_path: Path) -> Any:
    """Load the 0.1-degree Koppen-Geiger GeoTIFF as a 2D uint8 array."""
    import rasterio

    with rasterio.open(tif_path) as src:
        return src.read(1)


@traced
def koppen_at(grid: Any, lat: float, lon: float) -> int:
    """Sample Koppen code at ``(lat, lon)``, snapping coastal ocean cells within 0.5 degrees."""
    h, w = grid.shape
    r = max(0, min(h - 1, int((90.0 - lat) / 180.0 * h)))
    c = max(0, min(w - 1, int((lon + 180.0) / 360.0 * w)))
    val = int(grid[r, c])
    if val != 0:
        return val
    for rad in range(1, 6):
        found = [
            int(grid[max(0, min(h - 1, r + dr)), (c + dc) % w])
            for dr in range(-rad, rad + 1)
            for dc in range(-rad, rad + 1)
            if int(grid[max(0, min(h - 1, r + dr)), (c + dc) % w]) > 0
        ]
        if found:
            return Counter(found).most_common(1)[0][0]
    return 0


@traced
def load_binford(binford_dir: Path) -> tuple[dict[str, dict[str, Any]], dict[str, dict[str, Any]]]:
    """Load Binford societies and selected continuous/categorical variables."""
    socs: dict[str, dict[str, Any]] = {}
    with (binford_dir / "societies.csv").open(encoding="utf-8", newline="") as f:
        for row in csv.DictReader(f):
            if row.get("Latitude") and row.get("Longitude"):
                socs[row["ID"]] = {
                    "id": row["ID"],
                    "name": row["Name"],
                    "lat": float(row["Latitude"]),
                    "lon": float(row["Longitude"]),
                    "region": row.get("region", ""),
                }
    vals: dict[str, dict[str, Any]] = defaultdict(dict)
    wanted = {"B005", "B008", "B009", "B010", "B011", "B015", "B022", "B024"}
    with (binford_dir / "data.csv").open(encoding="utf-8", newline="") as f:
        for row in csv.DictReader(f):
            vid, raw = row["Var_ID"], row["Value"]
            if vid not in wanted or raw in ("", "NA"):
                continue
            try:
                vals[row["Soc_ID"]][vid] = float(raw)
            except ValueError:
                vals[row["Soc_ID"]][vid] = raw
    return socs, vals


def _clamp_int(value: float, lo: int, hi: int) -> int:
    return max(lo, min(hi, int(round(value))))


def _summarize_group(
    sids: list[str], vals: dict[str, dict[str, Any]], note: str = ""
) -> dict[str, Any]:
    dens = [vals[i]["B008"] for i in sids if isinstance(vals[i].get("B008"), float)]
    gms = [
        math.sqrt(vals[i]["B010"] * vals[i]["B011"])
        for i in sids
        if isinstance(vals[i].get("B010"), float)
        and isinstance(vals[i].get("B011"), float)
        and vals[i]["B010"] > 0
        and vals[i]["B011"] > 0
    ]
    h_sm = [vals[i]["B022"] for i in sids if isinstance(vals[i].get("B022"), float)]
    h_lg = [vals[i]["B024"] for i in sids if isinstance(vals[i].get("B024"), float)]
    if not (dens and gms and h_sm and h_lg):
        raise ValueError(f"insufficient Binford data for group ({note}): n={len(sids)}")
    s_min = _clamp_int(statistics.median(h_sm), *_SHELTER_MIN_CLAMP)
    s_max = _clamp_int(statistics.median(h_lg), max(s_min + 1, _SHELTER_MAX_CLAMP[0]), _SHELTER_MAX_CLAMP[1])
    entry: dict[str, Any] = {
        "n_mobile": len(sids),
        "density_per_km2": round(statistics.median(dens), 4),
        "camp_people": round(statistics.median(gms), 1),
        "shelters_min": s_min,
        "shelters_max": s_max,
    }
    if note:
        entry["note"] = note
    return entry


@traced
def build_forager_table(
    socs: dict[str, dict[str, Any]],
    vals: dict[str, dict[str, Any]],
    koppen_grid: Any,
) -> dict[str, Any]:
    """Compute the CC BY-NC 4.0 biome-varying mobile forager camp parameter table."""
    by_biome_all: dict[str, list[str]] = defaultdict(list)
    by_biome_mob: dict[str, list[str]] = defaultdict(list)
    all_mobile: list[str] = []
    for sid, soc in sorted(socs.items()):
        biome = biome_from_koppen(koppen_at(koppen_grid, soc["lat"], soc["lon"]))
        if biome is None:
            continue
        by_biome_all[biome].append(sid)
        if vals[sid].get("B009") == "Mobile":
            by_biome_mob[biome].append(sid)
            all_mobile.append(sid)
    default_entry = _summarize_group(all_mobile, vals, "Global mobile hunter-gatherer median.")
    bw_pool = sorted(by_biome_mob["HotDesert"] + by_biome_mob["ColdDesert"])
    biomes: dict[str, Any] = {}
    for biome in BIOME_ORDER:
        if biome in ("HotDesert", "ColdDesert") and biome == "ColdDesert":
            entry = _summarize_group(
                bw_pool,
                vals,
                "Pooled Koppen arid desert (BWh + BWk) mobile bands; unpooled BWk (n=9) skews toward Great Basin marsh oases.",
            )
        elif biome in ("Alpine", "IceCap"):
            entry = _summarize_group(
                by_biome_mob["Tundra"],
                vals,
                f"Inherits Tundra mobile bands (n_mobile=0 in Binford for {biome}).",
            )
        else:
            entry = _summarize_group(by_biome_mob[biome], vals)
        entry["n_all"] = len(by_biome_all[biome])
        biomes[biome] = entry
    return {
        "version": 1,
        "licence": "CC BY-NC 4.0",
        "licence_url": "https://creativecommons.org/licenses/by-nc/4.0/",
        "source": "D-PLACE dplace-dataset-binford v3.3 (commit 62827a777dd87af4ee13b67447384ccf3ae73eef), classified with Beck et al. (2023) 1901-1930 Koppen-Geiger 0.1-degree map",
        "citations": _CITATIONS,
        "caveats": [
            "Binford's dataset records mostly 19th- and 20th-century societies, many displaced onto marginal land; values are a guide for earlier foragers, not a direct prehistoric record.",
            "Geographic coverage is heavily weighted toward North America and Australia, with sparse coverage in Europe, China, and the Near East; biome medians generalize better globally than nearest-neighbour interpolation.",
            "Uses mobile bands (B009 == Mobile) so sedentary plank-village and acorn-village complexes do not inflate pre-farming mobile camp densities.",
            "D-PLACE binford/variables.csv mislabels B022 and B024 descriptions as mean household size; their numeric values represent households per small camp (GRP1/HH) and aggregated camp (GRP2/HH).",
            "Separate CC BY-NC 4.0 file (non-commercial use only).",
        ],
        "default": default_entry,
        "biomes": biomes,
    }


@traced
def load_ea(ea_dir: Path) -> tuple[dict[str, dict[str, Any]], dict[str, dict[str, int]]]:
    """Load Ethnographic Atlas societies and house variables (EA030, EA079, EA081, EA082, EA083)."""
    socs: dict[str, dict[str, Any]] = {}
    with (ea_dir / "societies.csv").open(encoding="utf-8", newline="") as f:
        for row in csv.DictReader(f):
            if row.get("Latitude") and row.get("Longitude"):
                socs[row["ID"]] = {
                    "id": row["ID"],
                    "name": respectful_name(row["Name"]),
                    "lat": float(row["Latitude"]),
                    "lon": float(row["Longitude"]),
                    "region": row.get("region", ""),
                }
    wanted = {"EA030", "EA079", "EA081", "EA082", "EA083"}
    vals: dict[str, dict[str, int]] = defaultdict(dict)
    with (ea_dir / "data.csv").open(encoding="utf-8", newline="") as f:
        for row in csv.DictReader(f):
            vid, cid = row["Var_ID"], row["Code_ID"]
            if vid in wanted and cid and not cid.endswith("-NA"):
                vals[row["Soc_ID"]][vid] = int(cid.split("-")[1])
    return socs, vals


def _point_in_poly(lat: float, lon: float, poly: list[list[float]]) -> bool:
    inside = False
    n = len(poly)
    j = n - 1
    for i in range(n):
        yi, xi = poly[i]
        yj, xj = poly[j]
        if ((yi > lat) != (yj > lat)) and (lon < (xj - xi) * (lat - yi) / (yj - yi + 1e-15) + xi):
            inside = not inside
        j = i
    return inside


def _dist_deg(lat: float, lon: float, poly: list[list[float]]) -> float:
    cosl = math.cos(math.radians(lat))
    return min(math.hypot(lat - pt[0], (lon - pt[1]) * cosl) for pt in poly)


def _load_coverage_lookup(repo_root: Path) -> tuple[dict[tuple[str, str], str], list[Any], list[Any]]:
    cov_text = (repo_root / "crates/timefly_core/src/settlement/coverage.rs").read_text(encoding="utf-8")
    cov_rows = {
        (m.group(1), m.group(2)): m.group(3)
        for m in re.finditer(r'(?:fam|fallback)!\(\s*"([^"]+)",\s*(\w+),\s*"([^"]+)"', cov_text)
    }
    reg_ids = {r for r, _ in cov_rows} | {"greater-antilles"}
    reg_data = json.loads((repo_root / "data/culture/regions.json").read_text(encoding="utf-8"))["regions"]
    regions = []
    for r in reg_data:
        if r["id"] not in reg_ids:
            continue
        polys = [
            (min(p[0] for p in poly), max(p[0] for p in poly), min(p[1] for p in poly), max(p[1] for p in poly), poly)
            for poly in r["polygons"]
        ]
        regions.append((r["area_km2"], r["id"], polys))
    regions.sort(key=lambda x: x[0])
    contact = json.loads((repo_root / "data/culture/contact.json").read_text(encoding="utf-8"))["areas"]
    return cov_rows, regions, contact


def _regions_at(lat: float, lon: float, regions: list[Any]) -> list[str]:
    hits = [
        rid
        for _area, rid, polys in regions
        if any(s <= lat <= n and w <= lon <= e and _point_in_poly(lat, lon, poly) for s, n, w, e, poly in polys)
    ]
    if not hits:
        best = min(
            ((_dist_deg(lat, lon, poly), rid) for _area, rid, polys in regions for _s, _n, _w, _e, poly in polys),
            key=lambda x: x[0],
        )
        hits = [best[1]]
    return hits


def _native_area_at(lat: float, lon: float, year: int, contact: list[Any]) -> dict[str, Any] | None:
    for area in contact:
        if year >= area.get("native_from", 1500):
            for box in area["boxes"]:
                if box[0] <= lat < box[2] and box[1] <= lon < box[3]:
                    return area if year < area["native_until"] else None
    return None


def _in_box(lat: float, lon: float, s: float, n: float, w: float, e: float) -> bool:
    return s <= lat <= n and w <= lon <= e


def _family_africa(row: str, lat: float, lon: float) -> str:
    if row != "african-round-house":
        return row
    if not (_in_box(lat, lon, -36.0, 21.0, -18.0, 52.0) and not (lon > 42.5 and lat < -11.0)):
        return row
    if _in_box(lat, lon, 6.0, 16.0, 36.0, 40.8) or _in_box(lat, lon, 7.0, 10.0, 40.8, 43.0):
        return "ethiopian-highland"
    forest = (
        _in_box(lat, lon, -8.0, 4.5, 9.0, 27.5)
        or _in_box(lat, lon, 3.2, 7.2, 8.4, 12.0)
        or _in_box(lat, lon, 4.0, 6.5, -11.5, -6.5)
        or _in_box(lat, lon, 4.0, 7.6, -6.5, 6.5)
        or _in_box(lat, lon, 4.0, 6.8, 6.5, 9.0)
    )
    return "african-forest" if forest else "african-homestead"


def _family_savanna_village(row: str, lat: float, lon: float) -> str:
    # Mirrors african_savanna_village() for rural villages (!town).
    if row == "egyptian-mud-brick" and 2.0 <= lat < 14.5 and 22.0 <= lon <= 36.0:
        return "african-homestead"
    if row == "near-east-mud-brick" and 10.0 <= lat < 14.5 and ((-17.5 <= lon < -10.0) or (-2.0 <= lon <= 22.0)):
        return "african-homestead"
    return row


def _family_sea_and_madagascar(row: str, lat: float, lon: float, year: int) -> str:
    if row == "malagasy-highland":
        if (
            _in_box(lat, lon, -20.0, -17.2, 46.1, 48.35)
            or _in_box(lat, lon, -22.3, -20.0, 46.4, 47.55)
            or _in_box(lat, lon, -17.2, -15.6, 47.6, 48.75)
        ):
            return "malagasy-highland"
        if lat > -13.6:
            return "malagasy-west"
        east = (lat > -20.0 and lon > 48.35) or (-22.3 < lat <= -20.0 and lon > 47.55) or (lat <= -22.3 and lon > 46.6)
        return "malagasy-east" if east else "malagasy-west"
    if row == "asian-stilts" and _in_box(lat, lon, -11.0, 29.0, 92.0, 141.0) and not (lat > 21.8 and lon > 119.8):
        ground = (
            _in_box(lat, lon, 18.0, 22.0, 105.2, 108.0)
            or _in_box(lat, lon, 15.5, 18.0, 105.8, 108.8)
            or _in_box(lat, lon, 11.0, 15.5, 108.2, 109.6)
            or _in_box(lat, lon, 8.5, 11.0, 104.8, 107.3)
            or _in_box(lat, lon, -9.0, -5.8, 105.1, 116.8)
        )
        if year >= 1300 and ground:
            return "southeast-asian-ground"
    return row


def _family_places_and_steppe(row: str, lat: float, lon: float, year: int) -> str:
    places = (
        ("european-timber", 35.9, 43.1, -9.7, 0.0, -2000, 9999, "mediterranean-stone"),
        ("european-timber", 38.0, 42.7, 0.0, 4.5, -2000, 9999, "mediterranean-stone"),
        ("european-timber", 42.7, 44.1, 1.0, 2.5, -2000, 9999, "mediterranean-stone"),
        ("european-timber", 42.3, 44.3, 2.5, 7.7, -2000, 9999, "mediterranean-stone"),
        ("european-timber", 35.0, 42.5, 8.0, 18.6, -2000, 9999, "mediterranean-stone"),
        ("european-timber", 42.5, 44.9, 14.8, 16.6, -2000, 9999, "mediterranean-stone"),
        ("european-timber", 41.8, 43.0, 16.6, 19.2, -2000, 9999, "mediterranean-stone"),
        ("european-timber", 34.0, 41.3, 19.0, 29.0, -2000, 9999, "mediterranean-stone"),
        ("north-american", 34.7, 37.0, -108.9, -105.3, 1500, 9999, "pueblo"),
        ("north-american", 22.0, 31.3, -116.0, -104.5, 1550, 9999, "american-adobe-stone"),
    )
    for fr, s, n, w, e, yf, yu, fam in places:
        if row == fr and _in_box(lat, lon, s, n, w, e) and yf <= year < yu:
            row = fam
            break
    rus = row == "northern-arctic" and lon < 50.0 and lat < 60.0
    if (row in ("steppe-yurt", "european-timber") or rus) and 44.0 <= lat <= 72.0 and lon >= 26.0:
        siberia = lon >= 60.0 and lat < 64.0 and (lat >= 53.0 or (lon >= 88.0 and lat >= 51.5))
        if lon < 60.0 and lat >= 52.0 and year >= 900:
            return "russian-izba"
        if lon < 60.0 and lat >= 48.0 and lon < 40.0 and year >= 900:
            return "east-slavic-khata"
        if siberia and year >= 1650:
            return "russian-izba"
        if row == "european-timber" and (lon >= 60.0 or (lat >= 65.0 and lon >= 48.0)):
            return "northern-arctic"
    return row


def _village_family(
    lat: float,
    lon: float,
    cov_rows: dict[tuple[str, str], str],
    regions: list[Any],
    contact: list[Any],
    year: int = 1510,
) -> tuple[str, str]:
    band = "Ce1500" if year >= 1500 else "Ce500"
    hits = _regions_at(lat, lon, regions)
    row = next((cov_rows[(rid, band)] for rid in hits if (rid, band) in cov_rows), "camps")
    if "greater-antilles" in hits and row == "lowland-longhouse":
        row = "tropical-lowlands"
    if row == "indus":
        row = "south-asian-village"
    row = _family_sea_and_madagascar(row, lat, lon, year)
    row = _family_africa(row, lat, lon)
    row = _family_places_and_steppe(row, lat, lon, year)
    row = _family_savanna_village(row, lat, lon)
    na = _native_area_at(lat, lon, year, contact)
    overridable = {
        "european-timber",
        "mediterranean-stone",
        "north-american",
        "american-adobe-stone",
        "tropical-lowlands",
        "lowland-longhouse",
    }
    if na and na.get("family") and row in overridable:
        row = na["family"]
    return row, hits[0]


def _game_shape(family: str, lat: float, lon: float) -> tuple[str, str]:
    plan, roof = KIT_DEFAULT_SHAPE.get(family, ("rect", "pitched"))
    if family == "south-asian-village" and (
        _in_box(lat, lon, 23.5, 32.5, 55.0, 76.5) or _in_box(lat, lon, 22.6, 24.8, 55.0, 71.3)
    ):
        roof = "flat"
    return plan, roof


@traced
def audit_ethnographic_atlas(
    ea_socs: dict[str, dict[str, Any]],
    ea_vals: dict[str, dict[str, int]],
    repo_root: Path,
) -> dict[str, Any]:
    """Compare Time Fly's pre-colonial (1510 CE) village house shapes against Ethnographic Atlas."""
    cov_rows, regions, contact = _load_coverage_lookup(repo_root)
    by_fam: dict[str, dict[str, Any]] = defaultdict(
        lambda: {"n": 0, "p_ok": 0, "p_bad": 0, "r_ok": 0, "r_bad": 0, "plans": Counter(), "roofs": Counter()}
    )
    by_reg: dict[tuple[str, str], dict[str, Any]] = defaultdict(
        lambda: {"n": 0, "p_bad": 0, "r_bad": 0, "plans": Counter(), "roofs": Counter(), "examples": []}
    )
    tot_p_ok = tot_p_bad = tot_r_ok = tot_r_bad = 0
    for sid, soc in sorted(ea_socs.items()):
        v = ea_vals.get(sid, {})
        ep, er = ea_plan_group(v.get("EA079")), ea_roof_group(v.get("EA082"))
        if not ep and not er:
            continue
        fam, _cov_reg = _village_family(soc["lat"], soc["lon"], cov_rows, regions, contact, 1510)
        gp, gr = _game_shape(fam, soc["lat"], soc["lon"])
        st = by_fam[fam]
        rf = by_reg[(soc["region"] or "Unknown", fam)]
        st["n"] += 1
        rf["n"] += 1
        p_bad = bool(ep and ep != gp)
        r_bad = bool(er and er != gr)
        if ep:
            st["plans"][ep] += 1
            rf["plans"][ep] += 1
            st["p_bad" if p_bad else "p_ok"] += 1
            tot_p_bad += int(p_bad)
            tot_p_ok += int(not p_bad)
        if er:
            st["roofs"][er] += 1
            rf["roofs"][er] += 1
            st["r_bad" if r_bad else "r_ok"] += 1
            tot_r_bad += int(r_bad)
            tot_r_ok += int(not r_bad)
        rf["p_bad"] += int(p_bad)
        rf["r_bad"] += int(r_bad)
        if (p_bad or r_bad) and len(rf["examples"]) < 4:
            wm = _EA_WALL_NAMES.get(v.get("EA081", 0), "?")
            rm = _EA_ROOF_MAT_NAMES.get(v.get("EA083", 0), "?")
            rf["examples"].append(f"{soc['name']} ({soc['lat']:.1f}, {soc['lon']:.1f}): {ep or '-'}/{er or '-'}, {wm}/{rm}")
    return {
        "total_plan": (tot_p_ok, tot_p_ok + tot_p_bad),
        "total_roof": (tot_r_ok, tot_r_ok + tot_r_bad),
        "by_family": by_fam,
        "by_region": by_reg,
    }


def _pct(ok: int, total: int) -> str:
    return f"{100.0 * ok / total:.1f}%" if total else "—"


@traced
def render_audit_markdown(audit: dict[str, Any], foragers: dict[str, Any]) -> str:
    """Format the Ethnographic Atlas house-shape audit and Binford biome summary as Markdown."""
    p_ok, p_tot = audit["total_plan"]
    r_ok, r_tot = audit["total_roof"]
    lines = [
        "# D-PLACE Ethnographic Atlas House-Shape Audit & Binford Forager Summary",
        "",
        "> **Licence:** CC BY-NC 4.0 (separate non-commercial audit report).",
        "> **Sources:** D-PLACE `dplace-dataset-ea` v3.3 (Murdock et al. 1999; Gray 1999) and `dplace-dataset-binford` v3.3 (Binford 2001), Kirby et al. (2016), *PLOS ONE* 11(7): e0158391.",
        "> **Reproduce:** `uv run --project tools/bake python tools/bakers/bake_dplace.py`",
        "",
        "## Caveats",
        "",
        "- Ethnographic Atlas and Binford records come mostly from 19th- and 20th-century accounts, many after displacement or colonial contact. They are used as a comparative guide, not a literal prehistoric record.",
        "- Outdated source ethnonyms are normalized to respectful current names in this report.",
        "- Game shapes are evaluated for traditional rural villages (`Tier::Village`) at **1510 CE** (pre-colonial defaults) against `EA079` (ground plan: `round` = 1–4, `rect` = 5–6) and `EA082` (roof shape: `curved_cone` = 1–5, `flat` = 7, `pitched` = 6/8/9).",
        "",
        "## Overall Agreement",
        "",
        f"- **Ground plan (`EA079`):** {p_ok} / {p_tot} ({_pct(p_ok, p_tot)})",
        f"- **Roof shape (`EA082`):** {r_ok} / {r_tot} ({_pct(r_ok, r_tot)})",
    ]
    if _PRE_FIX_BASELINE is not None:
        bp_ok, bp_tot = _PRE_FIX_BASELINE["plan"]
        br_ok, br_tot = _PRE_FIX_BASELINE["roof"]
        lines.append(
            f"- **Pre-fix baseline (`origin/main` 83621b8):** ground plan {bp_ok} / {bp_tot} ({_pct(bp_ok, bp_tot)}), roof shape {br_ok} / {br_tot} ({_pct(br_ok, br_tot)})"
        )
    lines += [
        "",
        "## Agreement by Kit Family",
        "",
        "| Kit family | Game plan/roof | n | Plan mismatches | Roof mismatches | EA plans | EA roofs |",
        "| --- | --- | ---: | ---: | ---: | --- | --- |",
    ]
    for fam, st in sorted(audit["by_family"].items(), key=lambda kv: -(kv[1]["p_bad"] + kv[1]["r_bad"])):
        gp, gr = KIT_DEFAULT_SHAPE.get(fam, ("?", "?"))
        pt = st["p_ok"] + st["p_bad"]
        rt = st["r_ok"] + st["r_bad"]
        ep_s = ", ".join(f"{k}:{v}" for k, v in sorted(st["plans"].items()))
        er_s = ", ".join(f"{k}:{v}" for k, v in sorted(st["roofs"].items()))
        lines.append(f"| `{fam}` | {gp}/{gr} | {st['n']} | {st['p_bad']}/{pt} | {st['r_bad']}/{rt} | {ep_s} | {er_s} |")

    lines += [
        "",
        "## Remaining Regional Disagreements (`n >= 5` and `>= 45%` mismatch)",
        "",
        "Many remaining entries reflect genuine mixed traditions or nomadic tent dwellings inside regions whose settled villages build in mud brick or thatch (for example, desert tents in the Maghreb and northern Sahel alongside flat-roofed oases and towns).",
        "",
        "| EA region | Kit family | n | Plan bad | Roof bad | Examples |",
        "| --- | --- | ---: | ---: | ---: | --- |",
    ]
    found_any = False
    for (ereg, fam), rf in sorted(audit["by_region"].items(), key=lambda kv: -(kv[1]["p_bad"] + kv[1]["r_bad"])):
        if rf["n"] >= 5 and (rf["p_bad"] / rf["n"] >= 0.45 or rf["r_bad"] / rf["n"] >= 0.45):
            found_any = True
            ex = "; ".join(rf["examples"][:3])
            lines.append(f"| {ereg} | `{fam}` | {rf['n']} | {rf['p_bad']} | {rf['r_bad']} | {ex} |")
    if not found_any:
        lines.append("| — | — | 0 | 0 | 0 | None |")

    lines += [
        "",
        "## Fixes Applied in #1516",
        "",
        "Core game tables remain Time Fly's own hand-written architectural rules (backed by Oliver 1997, Nabokov & Easton 1989, Denyer 1978, Ames & Maschner 1999, Vansina 1990), corrected where the audit flagged clear mismatches:",
        "",
        "1. **South Sudan & rural southern/central Sahel (`coverage.rs`):** Rural villages (not towns) between 2°N–14.5°N in Sudan/Darfur/Nuba Mountains (`egyptian-mud-brick`) and southern/central Sahel & Senegambia (`near-east-mud-brick`, outside Mali's Niger-bend flat-roofed *banco* zone) now use `african-homestead` round conical thatch houses, keeping Sennar, Timbuktu, Djenné, Gao, Kano, and Bornu as mud-brick towns.",
        "2. **African forest zone (`families.rs` `africa::Zone::at`):** Trimmed savanna rims (Albertine Rift/Rwanda/Burundi, southern Katanga, northern Guinea/Sierra Leone/Liberia, Benue valley) back to `Zone::Round` and included the Cameroon Grassfields/Bioko in `Zone::Forest`.",
        "3. **Arctic & Subarctic Siberia (`families.rs` `steppe`):** Capped Siberian Russian log-village zone at 64°N and routed pre-1650 Siberia plus Arctic tundra (`>= 65°N`, east of 48°E) from `european-timber` to `northern-arctic` (conical tents and pit houses).",
        "4. **Western & Boreal North America + Orinoco/Venezuela (`contact.json`, `kits.json`):** Switched `north-american` cold/warm houses from flat boxes to `pit_house`/`thatched_house`; narrowed `new-granada` (`chibchan`) west of -72.5°W so Venezuela/Orinoco build `lowland-longhouse` pitched thatch; expanded `northwest-plank` along the Oregon/Washington, BC, and SE Alaska coasts; moved California, Great Basin, Plateau, and Northern Rockies to `camps`; moved Subarctic Alaska (`far-north`) and `boreal-canada` to `northern-arctic`.",
        "",
        "## Binford Mobile Forager Table (`data/culture/forager_camps.json`)",
        "",
        "| BiomeClass | n (mobile/all) | Density (people/km²) | Camp people | Shelters | Note |",
        "| --- | ---: | ---: | ---: | :---: | --- |",
    ]
    d = foragers["default"]
    lines.append(
        f"| *default* | {d['n_mobile']} | {d['density_per_km2']:.4f} | {d['camp_people']:.1f} | {d['shelters_min']}–{d['shelters_max']} | {d.get('note', '')} |"
    )
    for biome in BIOME_ORDER:
        e = foragers["biomes"][biome]
        lines.append(
            f"| `{biome}` | {e['n_mobile']}/{e['n_all']} | {e['density_per_km2']:.4f} | {e['camp_people']:.1f} | {e['shelters_min']}–{e['shelters_max']} | {e.get('note', '')} |"
        )
    lines.append("")
    return "\n".join(lines)


@traced
def run_bake(
    sources_path: Path,
    raw_dir: Path,
    koppen_arg: Path | None,
    out_camps: Path,
    out_audit: Path,
    no_download: bool,
) -> tuple[dict[str, Any], dict[str, Any]]:
    """Run both D-PLACE bakes and write the CC BY-NC 4.0 outputs."""
    ensure_snapshots(sources_path, raw_dir, no_download=no_download)
    koppen_path = resolve_koppen_tif(sources_path, raw_dir, koppen_arg, no_download=no_download)
    koppen_grid = load_koppen_grid(koppen_path)
    b_socs, b_vals = load_binford(raw_dir / "binford")
    foragers = build_forager_table(b_socs, b_vals, koppen_grid)
    out_camps.parent.mkdir(parents=True, exist_ok=True)
    out_camps.write_text(json.dumps(foragers, indent=2) + "\n", encoding="utf-8")

    ea_socs, ea_vals = load_ea(raw_dir / "ea")
    audit = audit_ethnographic_atlas(ea_socs, ea_vals, _REPO_ROOT)
    out_audit.parent.mkdir(parents=True, exist_ok=True)
    out_audit.write_text(render_audit_markdown(audit, foragers), encoding="utf-8")
    return foragers, audit


@traced
def main(argv: list[str] | None = None) -> int:
    """CLI entry point for baking D-PLACE tables and house-shape audit."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sources", type=Path, default=_REPO_ROOT / "data/sources.json")
    parser.add_argument("--raw", type=Path, default=_REPO_ROOT / "data/raw/dplace")
    parser.add_argument("--koppen", type=Path, default=None)
    parser.add_argument("--out-camps", type=Path, default=_REPO_ROOT / "data/culture/forager_camps.json")
    parser.add_argument("--out-audit", type=Path, default=_REPO_ROOT / "docs/testing/m5/dplace-house-audit.md")
    parser.add_argument("--no-download", action="store_true")
    args = parser.parse_args(argv)
    configure(None)
    _foragers, audit = run_bake(
        args.sources, args.raw, args.koppen, args.out_camps, args.out_audit, args.no_download
    )
    p_ok, p_tot = audit["total_plan"]
    r_ok, r_tot = audit["total_roof"]
    print(f"wrote {args.out_camps}")
    print(f"wrote {args.out_audit} (plan {p_ok}/{p_tot}, roof {r_ok}/{r_tot})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
