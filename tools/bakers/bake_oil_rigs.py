#!/usr/bin/env python3
"""Bake worldwide offshore oil & gas platforms into data/landmarks/oil_rigs/rigs.json.

Sources:
  - BOEM Gulf of Mexico Platform Structures (US Public Domain)
  - EMODnet Human Activities Offshore Installations / OSPAR (CC0 1.0)
  - SODIR Norway Fixed Facilities (NLOD / CC BY 4.0)
  - Curated rest-of-world offshore supplement (data/landmarks/oil_rigs/curated_offshore.json)

Usage:
  python3 tools/bakers/bake_oil_rigs.py --raw-dir /path/to/cache [--fetch]
"""

from __future__ import annotations

import argparse
import csv
import io
import json
import math
import re
import sys
import urllib.request
import zipfile
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "bake"))
from timefly_bake.log import traced  # noqa: E402

DATA_DIR = ROOT / "data" / "landmarks" / "oil_rigs"
CURATED_PATH = DATA_DIR / "curated_offshore.json"
OUT_PATH = DATA_DIR / "rigs.json"

BOEM_URL = "https://www.data.boem.gov/Platform/Files/PlatStrucRawData.zip"
EMODNET_URL = (
    "https://ows.emodnet-humanactivities.eu/wfs"
    "?service=WFS&version=1.1.0&request=GetFeature"
    "&typeName=emodnet:platforms&outputFormat=csv"
)
SODIR_URL = (
    "https://factpages.sodir.no/public?/Factpages/external/tableview/facility_fixed"
    "&rs:Command=Render&rc:Toolbar=false&rc:Parameters=f&IpAddress=not_used"
    "&CultureCode=en&rs:Format=CSV&Top100=false"
)

SOURCES = [
    "BOEM Data Center Platform Structures (US Public Domain, Gulf of Mexico)",
    "EMODnet Human Activities / OSPAR Inventory of Offshore Installations (CC0 1.0)",
    "Norwegian Offshore Directorate (SODIR) Factpages fixed facilities (NLOD / CC BY 4.0)",
    "Curated rest-of-world offshore supplement (data/landmarks/oil_rigs/curated_offshore.json)",
]

EARTH_RADIUS_M = 6_371_000.0
MIN_YEAR = 1890
MAX_YEAR = 2026
DATE_RE = re.compile(r"(18|19|20)\d{2}")
NON_ID_RE = re.compile(r"[^a-z0-9]+")
POINT_RE = re.compile(r"POINT\s*\(\s*([-+]?\d+(?:\.\d+)?)\s+([-+]?\d+(?:\.\d+)?)\s*\)")

# Spatial priority: lower number wins when deduplicating nearby platforms.
SOURCE_PRIORITY = {
    "curated": 0,
    "sodir": 1,
    "boem": 2,
    "emodnet": 3,
}


@traced
def slugify(text: str, max_len: int = 44) -> str:
    slug = NON_ID_RE.sub("-", text.lower()).strip("-")
    if not slug:
        slug = "rig"
    return slug[:max_len].strip("-") or "rig"


@traced
def parse_year(raw: str | None) -> int | None:
    if not raw:
        return None
    m = DATE_RE.search(raw)
    if not m:
        return None
    year = int(m.group(0))
    if MIN_YEAR <= year <= MAX_YEAR:
        return year
    return None


@traced
def parse_float(raw: str | None) -> float | None:
    if not raw:
        return None
    try:
        v = float(raw.strip())
    except ValueError:
        return None
    return v if math.isfinite(v) else None


@traced
def dms_to_deg(deg: str, mins: str, secs: str, hemi: str) -> float | None:
    d = parse_float(deg)
    m = parse_float(mins) or 0.0
    s = parse_float(secs) or 0.0
    if d is None:
        return None
    val = abs(d) + abs(m) / 60.0 + abs(s) / 3600.0
    code = hemi.strip().upper()
    if code in ("S", "W"):
        val = -val
    return val


@traced
def distance_m(a: tuple[float, float], b: tuple[float, float]) -> float:
    dlat = math.radians(a[0] - b[0])
    dlon = math.radians(a[1] - b[1]) * math.cos(math.radians(0.5 * (a[0] + b[0])))
    return math.hypot(dlat, dlon) * EARTH_RADIUS_M


@traced
def valid_latlon(lat: float | None, lon: float | None) -> bool:
    return (
        lat is not None
        and lon is not None
        and -85.0 <= lat <= 85.0
        and -180.0 <= lon <= 180.0
        and not (abs(lat) < 0.01 and abs(lon) < 0.01)
    )


@traced
def classify_boem(struc_type: str, water_m: float | None, major: bool) -> tuple[str, int]:
    code = struc_type.strip().upper()
    floating_codes = {"SEMI", "TLP", "SPAR", "FPSO", "MTLP", "FPU", "SS", "FLT"}
    if code in floating_codes or (water_m is not None and water_m >= 320.0):
        return "offshore_floating", 3 if (major or (water_m or 0) >= 600.0) else 2
    if code in {"CT", "COMPL"}:
        return "offshore_jacket", 3
    if code in {"CAIS", "WP"}:
        return "offshore_jacket", 1
    if major or (water_m is not None and water_m >= 60.0):
        return "offshore_jacket", 2
    return "offshore_jacket", 1


@traced
def parse_boem_zip(zip_path: Path) -> list[dict[str, Any]]:
    rows: list[dict[str, Any]] = []
    with zipfile.ZipFile(zip_path) as zf:
        name = next(
            n for n in zf.namelist() if n.lower().endswith("mv_platstruc_structures.txt")
        )
        with zf.open(name) as raw:
            text = io.TextIOWrapper(raw, encoding="utf-8", errors="replace")
            for rec in csv.DictReader(text):
                lat = parse_float(rec.get("LATITUDE"))
                lon = parse_float(rec.get("LONGITUDE"))
                if not valid_latlon(lat, lon):
                    continue
                built = parse_year(rec.get("INSTALL_DATE"))
                if built is None:
                    continue
                gone = parse_year(rec.get("REMOVAL_DATE"))
                if gone is not None and gone <= built:
                    gone = built + 1 if built < MAX_YEAR else None
                water_ft = parse_float(rec.get("WATER_DEPTH"))
                water_m = round(water_ft * 0.3048, 1) if water_ft and water_ft > 0 else None
                major = rec.get("MAJ_STRUC_FLAG", "").strip().upper() == "Y"
                style, size = classify_boem(rec.get("STRUC_TYPE_CODE", ""), water_m, major)
                area = rec.get("AREA_CODE", "").strip()
                block = rec.get("BLOCK_NUMBER", "").strip()
                num = rec.get("STRUCTURE_NUMBER", "").strip()
                sname = rec.get("STRUCTURE_NAME", "").strip()
                rid = slugify(f"boem-{area}-{block}-{num}-{sname}")
                rows.append(
                    {
                        "id": rid,
                        "name": sname or f"{area} {block} #{num}".strip(),
                        "style": style,
                        "anchor": [round(lat, 5), round(lon, 5)],
                        "built": built,
                        "gone": gone,
                        "water_m": water_m,
                        "size": size,
                        "flare": size >= 2,
                        "_source": "boem",
                    }
                )
    return rows


@traced
def classify_emodnet(category: str, water_m: float | None, weight_top: float | None) -> tuple[str, int] | None:
    cat = category.strip().lower()
    skip = ("subsea", "buoy", "sbm", "terminal", "other")
    if cat == "other surface":
        pass
    elif any(tok in cat for tok in skip) and "fpso" not in cat and "floating" not in cat:
        return None
    if "gravity" in cat or "concrete" in cat and "floating" not in cat:
        return "offshore_gravity_base", 3
    if "floating" in cat or "fpso" in cat or "fso" in cat:
        return "offshore_floating", 3 if (weight_top or 0) >= 8000 else 2
    size = 3 if (weight_top or 0) >= 10000 else 2 if (weight_top or 0) >= 2000 or (water_m or 0) >= 70 else 1
    return "offshore_jacket", size


@traced
def parse_emodnet_point(geom: str) -> tuple[float, float] | None:
    """EMODnet WFS 1.1.0 emits POINT (lat lon) — latitude FIRST."""
    m = POINT_RE.search(geom or "")
    if not m:
        return None
    lat, lon = float(m.group(1)), float(m.group(2))
    return (lat, lon) if valid_latlon(lat, lon) else None


@traced
def parse_emodnet_csv(csv_path: Path) -> list[dict[str, Any]]:
    rows: list[dict[str, Any]] = []
    with open(csv_path, encoding="utf-8-sig", errors="replace") as f:
        for rec in csv.DictReader(f):
            pt = parse_emodnet_point(rec.get("the_geom", ""))
            if pt is None:
                continue
            water_m = parse_float(rec.get("water_depth"))
            if water_m is not None and water_m <= 0:
                water_m = None
            weight_top = parse_float(rec.get("weight_top"))
            classified = classify_emodnet(rec.get("category", ""), water_m, weight_top)
            if classified is None:
                continue
            style, size = classified
            built = (
                parse_year(rec.get("production_start"))
                or parse_year(rec.get("valid_from"))
                or 1985
            )
            status = rec.get("current_status", "").strip().lower()
            gone = parse_year(rec.get("valid_to"))
            if gone is None and "removed" in status:
                gone = min(MAX_YEAR, max(built + 1, 2020))
            if gone is not None and gone <= built:
                gone = built + 1 if built < MAX_YEAR else None
            pid = rec.get("platformid") or rec.get("FID") or rec.get("name") or "x"
            name = rec.get("name", "").strip() or pid
            rows.append(
                {
                    "id": slugify(f"ospar-{pid}"),
                    "name": name,
                    "style": style,
                    "anchor": [round(pt[0], 5), round(pt[1], 5)],
                    "built": built,
                    "gone": gone,
                    "water_m": round(water_m, 1) if water_m is not None else None,
                    "size": size,
                    "flare": size >= 2,
                    "_source": "emodnet",
                }
            )
    return rows


@traced
def classify_sodir(kind: str) -> tuple[str, int] | None:
    k = kind.strip().upper()
    skip = ("ONSHORE", "LANDFALL", "WIND TURBINE", "LOADING SYSTEM")
    if any(tok in k for tok in skip):
        return None
    if "CONDEEP" in k or "CONCRETE" in k or "DORIS" in k or "MOPUSTOR" in k:
        return "offshore_gravity_base", 3
    if any(tok in k for tok in ("FPSO", "FSU", "SEMISUB", "SPAR", "TLP")):
        return "offshore_floating", 3
    if "12 LEGS" in k or "8 LEGS" in k:
        return "offshore_jacket", 3
    if "TRIPOD" in k or "MONOTOWER" in k or "JACK-UP" in k:
        return "offshore_jacket", 1
    return "offshore_jacket", 2


@traced
def parse_sodir_csv(csv_path: Path) -> list[dict[str, Any]]:
    rows: list[dict[str, Any]] = []
    with open(csv_path, encoding="utf-8-sig", errors="replace") as f:
        for rec in csv.DictReader(f):
            if rec.get("fclSurface", "").strip().upper() != "Y":
                continue
            classified = classify_sodir(rec.get("fclKind", ""))
            if classified is None:
                continue
            lat = dms_to_deg(
                rec.get("fclNsDeg", ""),
                rec.get("fclNsMin", ""),
                rec.get("fclNsSec", ""),
                rec.get("fclNsCode", "N"),
            )
            lon = dms_to_deg(
                rec.get("fclEwDeg", ""),
                rec.get("fclEwMin", ""),
                rec.get("fclEwSec", ""),
                rec.get("fclEwCode", "E"),
            )
            if not valid_latlon(lat, lon):
                continue
            built = parse_year(rec.get("fclStartupDate"))
            if built is None:
                continue
            gone = parse_year(rec.get("fclDateRemoved"))
            if gone is not None and gone <= built:
                gone = built + 1 if built < MAX_YEAR else None
            water_m = parse_float(rec.get("fclWaterDepth"))
            style, size = classified
            npdid = rec.get("fclNpdidFacility", "").strip()
            name = rec.get("fclName", "").strip() or f"sodir-{npdid}"
            rows.append(
                {
                    "id": slugify(f"sodir-{npdid or name}"),
                    "name": name,
                    "style": style,
                    "anchor": [round(lat, 5), round(lon, 5)],
                    "built": built,
                    "gone": gone,
                    "water_m": round(water_m, 1) if water_m and water_m > 0 else None,
                    "size": size,
                    "flare": size >= 2,
                    "_source": "sodir",
                }
            )
    return rows


@traced
def load_curated(path: Path) -> list[dict[str, Any]]:
    data = json.loads(path.read_text(encoding="utf-8"))
    out = []
    for r in data["rigs"]:
        row = dict(r)
        row["_source"] = "curated"
        out.append(row)
    return out


@traced
def merge_radius_m(row: dict[str, Any]) -> float:
    """Larger thinning cell for small shallow platforms to keep dense shelves crisp and fast."""
    if row["_source"] == "curated":
        return 200.0
    if row["size"] >= 3 or row["style"] in ("offshore_gravity_base", "offshore_floating"):
        return 350.0
    if row["size"] == 2:
        return 1200.0
    return 4500.0


@traced
def deduplicate(rows: list[dict[str, Any]]) -> list[dict[str, Any]]:
    ordered = sorted(
        rows,
        key=lambda r: (
            SOURCE_PRIORITY.get(r["_source"], 9),
            -int(r["size"]),
            r["built"],
            r["id"],
        ),
    )
    kept: list[dict[str, Any]] = []
    grid: dict[tuple[int, int], list[dict[str, Any]]] = {}
    cell_deg = 0.05  # ~5.5 km latitude cell

    def cell_of(lat: float, lon: float) -> tuple[int, int]:
        return (int(math.floor(lat / cell_deg)), int(math.floor(lon / cell_deg)))

    for r in ordered:
        lat, lon = r["anchor"]
        cx, cy = cell_of(lat, lon)
        threshold = merge_radius_m(r)
        conflict = False
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                for existing in grid.get((cx + dx, cy + dy), ()):
                    pair_limit = max(threshold, 250.0)
                    if r["size"] >= 3 and existing["size"] >= 3:
                        pair_limit = 350.0
                    if distance_m((lat, lon), tuple(existing["anchor"])) < pair_limit:
                        conflict = True
                        break
                if conflict:
                    break
            if conflict:
                break
        if conflict:
            continue
        kept.append(r)
        grid.setdefault((cx, cy), []).append(r)

    return kept


@traced
def assign_unique_ids(rows: list[dict[str, Any]]) -> list[dict[str, Any]]:
    seen: dict[str, int] = {}
    out: list[dict[str, Any]] = []
    for r in sorted(rows, key=lambda item: (item["id"], item["anchor"][0], item["anchor"][1])):
        base = slugify(r["id"])
        n = seen.get(base, 0)
        seen[base] = n + 1
        rid = base if n == 0 else f"{base}-{n + 1}"
        out.append(
            {
                "id": rid,
                "name": r["name"],
                "style": r["style"],
                "anchor": r["anchor"],
                "built": int(r["built"]),
                "gone": int(r["gone"]) if r["gone"] is not None else None,
                "water_m": r["water_m"],
                "size": int(r["size"]),
                "flare": bool(r["flare"]),
            }
        )
    return out


@traced
def fetch_raw(raw_dir: Path) -> None:
    raw_dir.mkdir(parents=True, exist_ok=True)
    targets = [
        (BOEM_URL, raw_dir / "PlatStrucRawData.zip"),
        (EMODNET_URL, raw_dir / "emodnet_platforms.csv"),
        (SODIR_URL, raw_dir / "sodir_facility_fixed.csv"),
    ]
    for url, dst in targets:
        req = urllib.request.Request(url, headers={"User-Agent": "time-fly-baker/1.0"})
        with urllib.request.urlopen(req, timeout=90) as resp:
            dst.write_bytes(resp.read())


@traced
def bake(raw_dir: Path, out_path: Path = OUT_PATH) -> dict[str, Any]:
    boem = parse_boem_zip(raw_dir / "PlatStrucRawData.zip")
    emodnet = parse_emodnet_csv(raw_dir / "emodnet_platforms.csv")
    sodir = parse_sodir_csv(raw_dir / "sodir_facility_fixed.csv")
    curated = load_curated(CURATED_PATH)
    deduped = deduplicate(curated + sodir + boem + emodnet)
    rigs = assign_unique_ids(deduped)
    doc = {
        "version": 1,
        "licence": "Mixed open licences — see data/landmarks/oil_rigs/README.md",
        "sources": SOURCES,
        "rigs": rigs,
    }
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(doc, separators=(",", ":")) + "\n", encoding="utf-8")
    return {
        "boem_raw": len(boem),
        "emodnet_raw": len(emodnet),
        "sodir_raw": len(sodir),
        "curated_raw": len(curated),
        "kept": len(rigs),
        "bytes": out_path.stat().st_size,
    }


@traced
def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--raw-dir", type=Path, required=True)
    parser.add_argument("--fetch", action="store_true")
    parser.add_argument("--out", type=Path, default=OUT_PATH)
    args = parser.parse_args()
    if args.fetch:
        fetch_raw(args.raw_dir)
    stats = bake(args.raw_dir, args.out)
    print(json.dumps(stats, indent=2))


if __name__ == "__main__":
    main()
