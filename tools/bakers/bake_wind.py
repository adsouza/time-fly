# /// script
# requires-python = ">=3.11"
# dependencies = ["aiohttp", "fsspec", "numpy", "pyarrow", "requests", "scipy", "shapely"]
# ///
"""Bake the world's wind turbines and surviving windmills (`data/industry/wind.bin`).

    uv run --script tools/bakers/bake_wind.py fetch CACHE_DIR [--release R]
    uv run --script tools/bakers/bake_wind.py bake CACHE_DIR data/industry/wind.bin

Sources (see `data/industry/wind_README.md` for the licences):

- **Where turbines stand today:** OpenStreetMap's wind generators, through Overture Maps'
  `base/infrastructure` (`source_tags`), and the national registers' extra ones in GOWIRES.
- **How big they are:** OpenStreetMap's own tags, else the nearest turbine of GOWIRES, of the
  European offshore turbine database or of the US Wind Turbine Database (USWTDB). One with no
  size anywhere takes its country's usual one, as far as the gap to its neighbour allows.
- **1991:** the USWTDB's first release, which still lists California's farms of the 1980s, the
  turbines that OpenStreetMap dates to 1991 or before, and Vindeby. Denmark had some 3,000 by
  then, and nobody's open map says where, so some of today's places stand in for theirs.
- **Windmills:** Wikidata's, with a place, and OpenStreetMap's in a few districts (`MILL_BOXES`)
  where Wikidata has none beside them.

Layout: the magic b"TFWD", a u32 row count and a zstd frame of 15-byte rows (little-endian):
i32 latitude and i32 longitude (1e-5 degrees), u8 kind (`KINDS`), u8 hub height (m; a windmill's
is 0), u8 rotor diameter (m; a windmill's is 0), u16 the first year it stands and u16 the first
year it no longer does (0 where unknown). The rows are sorted by their quarter-degree cell (row
from the south, then column from 180 W), then by latitude.
"""

from __future__ import annotations

import argparse
import csv
import json
import re
import struct
import sys
import time
import urllib.parse
import urllib.request
from collections import Counter, defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "bake"))
from timefly_bake.log import traced

RELEASE = "2026-12-16.0"
SPARQL = "https://query-next.wikidata.org/sparql"
OVERPASS = "https://overpass.private.coffee/api/interpreter"
# Where OpenStreetMap is asked for the mills that Wikidata lacks (south, west, north, east): La
# Mancha, the Iranian plateau, Portugal's west, the west of the Netherlands and East Frisia. The free
# servers answer for little more than this in a day.
MILL_BOXES = (
    (39.43, -3.64, 39.48, -3.58),
    (39.25, -3.25, 39.75, -2.7),
    (33.9, 58.5, 35.3, 61.2),
    (38.4, -9.6, 40.2, -8.0),
    (50.5, 4.5, 52.0, 6.0),
    (53.5, 7.5, 54.0, 9.0),
    (53.5, 9.0, 54.0, 10.5),
)
USER_AGENT = "wind-table-baker/1.0"
FILES = {
    "gowires.csv": "https://zenodo.org/api/records/18768952/files/gowires.csv/content",
    "uswtdb_v1_0.csv": "the USWTDB's v1.0 (April 2018), from ScienceBase",
    "uswtdb_v9_0.csv": "the USWTDB's v9.0 (June 2026), from ScienceBase",
    "eww.csv": "the turbines of https://zenodo.org/records/17311571",
}
MAGIC = b"TFWD"
KINDS = {
    "turbine": 0,
    "lattice": 1,
    "mill": 2,
    "post": 3,
    "smock": 4,
    "tower": 5,
    "panemone": 6,
    "stone": 7,
    "cloth": 8,
    "farm pump": 9,
    "sail pump": 10,
}
CELL_DEG = 0.25
EARTH_M = 6_371_000.0
# A turbine of one source is another's within this distance (m).
SAME_M = 90.0
APART_M = 150.0
# Closer than this, OpenStreetMap's windmill is one that Wikidata has too.
SAME_MILL_M = 60.0
# Mills stand no closer than this: at Nashtifan each bay of a long row is mapped by itself, and the
# game's mill is a block of three.
MILL_M = 16.0
TURBINE_M = 12.0
DANES_1991 = 3000
# Vindeby, the first offshore wind farm: 11 turbines in two rows off Lolland, 1991 to 2017.
VINDEBY = (54.9700, 11.1300)


# --- fetch ---------------------------------------------------------------------------------------


@traced
def fetch(cache: Path, release: str) -> None:
    missing = [
        f"{cache / name}: {src}"
        for name, src in FILES.items()
        if not (cache / name).exists()
    ]
    if missing:
        raise SystemExit("Download these first:\n" + "\n".join(missing))
    fetch_overture(cache, release)
    fetch_mills(cache)
    fetch_osm_mills(cache)


@traced
def fetch_overture(cache: Path, release: str) -> None:
    import fsspec
    import pyarrow as pa
    import pyarrow.compute as pc
    import pyarrow.parquet as pq
    from timefly_bake import overture

    fs = fsspec.filesystem("https", client_kwargs={"trust_env": True})
    out = cache / "overture"
    out.mkdir(parents=True, exist_ok=True)

    def one(key: str) -> None:
        done = out / (Path(key).stem + ".parquet")
        if done.exists():
            return
        file = pq.ParquetFile(
            fs.open(f"{overture.HOST}/{key}", block_size=1 << 20), pre_buffer=True
        )
        tables = []
        for g in range(file.metadata.num_row_groups):
            table = file.read_row_group(g, columns=["class", "source_tags", "geometry"])
            table = table.filter(pc.equal(table["class"], "generator"))
            keep = [
                _is_wind(dict(tags or [])) for tags in table["source_tags"].to_pylist()
            ]
            if any(keep):
                tables.append(table.filter(pa.array(keep, pa.bool_())))
        if tables:
            part = done.with_suffix(".tmp")
            pq.write_table(pa.concat_tables(tables), part, compression="zstd")
            part.replace(done)

    with ThreadPoolExecutor(8) as pool:
        list(pool.map(one, overture.keys(release, "base", "infrastructure")))


def _is_wind(tags: dict) -> bool:
    return (
        "wind" in tags.get("generator:source", "")
        or tags.get("generator:method") == "wind_turbine"
    )


@traced
def fetch_mills(cache: Path) -> None:
    query = """SELECT ?i (SAMPLE(?c) AS ?c1) (GROUP_CONCAT(DISTINCT ?t;separator="|") AS ?ty)
        (SAMPLE(?inc) AS ?from) (SAMPLE(?d) AS ?gone) (SAMPLE(?s) AS ?state) WHERE {
        ?i wdt:P31/wdt:P279* wd:Q38720 . ?i wdt:P625 ?c . ?i wdt:P31 ?t0 .
        ?t0 rdfs:label ?t FILTER(lang(?t)="en") OPTIONAL{?i wdt:P571 ?inc}
        OPTIONAL{?i wdt:P576 ?d}
        OPTIONAL{?i wdt:P5816 ?s0 . ?s0 rdfs:label ?s FILTER(lang(?s)="en")} } GROUP BY ?i"""
    body = urllib.parse.urlencode({"query": query}).encode()
    request = urllib.request.Request(
        SPARQL, body, {"User-Agent": USER_AGENT, "Accept": "text/csv"}
    )
    for attempt in range(4):
        try:
            with urllib.request.urlopen(request, timeout=120) as response:
                (cache / "mills.csv").write_bytes(response.read())
                return
        except OSError:
            if attempt == 3:
                raise
            time.sleep(5 * 2**attempt)


@traced
def fetch_osm_mills(cache: Path) -> None:
    out = cache / "mills_osm"
    out.mkdir(exist_ok=True)
    for box in MILL_BOXES:
        name = ",".join(f"{v:g}" for v in box)
        done = out / f"{name}.json"
        if done.exists():
            continue
        query = f'[out:json][timeout:60];nwr["man_made"="windmill"]({name});out center tags;'
        body = urllib.parse.urlencode({"data": query}).encode()
        request = urllib.request.Request(OVERPASS, body, {"User-Agent": USER_AGENT})
        for attempt in range(6):
            try:
                with urllib.request.urlopen(request, timeout=90) as response:
                    done.write_text(json.dumps(json.load(response)["elements"]))
                    break
            except OSError:
                if attempt == 5:
                    raise
                time.sleep(10 * 2**attempt)


# --- the sources ---------------------------------------------------------------------------------


def _number(text) -> float:
    """The first number of a tag (m), or 0."""
    found = re.match(r"\s*(\d+(?:[.,]\d+)?)", str(text or ""))
    return float(found.group(1).replace(",", ".")) if found else 0.0


def _year(text) -> int:
    found = re.match(r"\s*(\d{4})", str(text or ""))
    return int(found.group(1)) if found else 0


@traced
def load_osm(cache: Path) -> list[dict]:
    import pyarrow.parquet as pq
    import shapely

    out = []
    for path in sorted((cache / "overture").glob("*.parquet")):
        table = pq.read_table(path)
        shapes = shapely.from_wkb(table["geometry"].to_numpy(zero_copy_only=False))
        points = shapely.get_coordinates(shapely.centroid(shapes))
        for (lon, lat), pairs in zip(points, table["source_tags"].to_pylist()):
            tags = dict(pairs)
            kind = tags.get("generator:type", "")
            if kind == "vertical_axis" or tags.get("generator:place") == "roof":
                continue
            out.append(
                {
                    "at": (float(lat), float(lon)),
                    "rotor": _number(tags.get("rotor:diameter")),
                    "hub": _number(tags.get("height:hub")),
                    "mw": _power_mw(tags.get("generator:output:electricity")),
                    "from": _year(tags.get("start_date")),
                }
            )
    return out


def _power_mw(text) -> float:
    unit = {"k": 1e-3, "m": 1.0, "w": 1e-6}
    found = re.match(r"\s*(\d+(?:[.,]\d+)?)\s*([kKmMwW])", str(text or ""))
    return (
        float(found.group(1).replace(",", ".")) * unit[found.group(2).lower()]
        if found
        else 0.0
    )


@traced
def load_gowires(cache: Path) -> list[dict]:
    with (cache / "gowires.csv").open(encoding="latin-1", newline="") as f:
        return [
            {
                "at": (float(r["latitude"]), float(r["longitude"])),
                "rotor": _number(r["diameter"]),
                "hub": _number(r["hub_height"]),
                "country": r["country"],
                "register": r["source"] != "OSM",
            }
            for r in csv.DictReader(f, delimiter=";")
            if r["latitude"] and r["longitude"]
        ]


@traced
def load_usgs(path: Path) -> list[dict]:
    """The USWTDB's: the first release writes a missing number as -9999."""
    with path.open(encoding="latin-1", newline="") as f:
        return [
            {
                "at": (float(r["ylat"]), float(r["xlong"])),
                "rotor": _number(r["t_rd"]),
                "hub": _number(r["t_hh"]),
                "from": _year(r["p_year"]),
                "maker": r["t_manu"],
            }
            for r in csv.DictReader(f)
        ]


@traced
def load_offshore(cache: Path) -> list[dict]:
    with (cache / "eww.csv").open(encoding="utf-8", newline="") as f:
        return [
            {
                "at": (float(r["latitude"]), float(r["longitude"])),
                "rotor": _number(r["rotor_diameter"]),
                "hub": _number(r["hub_height"]),
            }
            for r in csv.DictReader(f)
        ]


# --- the bake ------------------------------------------------------------------------------------


@traced
def on_globe(rows: list[dict]) -> np.ndarray:
    lat, lon = np.radians(np.array([r["at"] for r in rows]).reshape(-1, 2)).T
    return EARTH_M * np.stack(
        [np.cos(lat) * np.cos(lon), np.cos(lat) * np.sin(lon), np.sin(lat)], 1
    )


@traced
def nearest(rows: list[dict], others: list[dict]) -> tuple[np.ndarray, np.ndarray]:
    from scipy.spatial import cKDTree

    return cKDTree(on_globe(others)).query(on_globe(rows))


@traced
def today(osm, registers) -> list[dict]:
    """Every turbine that stands today, with its size where any source has it."""
    rows = thinned(osm, TURBINE_M)
    for others in registers:
        far, which = nearest(rows, others)
        for r, d, k in zip(rows, far, which):
            other = others[k]
            if d < SAME_M:
                r["rotor"] = r["rotor"] or other["rotor"]
                r["hub"] = r["hub"] or other["hub"]
            if "country" in other and "country" not in r and d < 100_000:
                r["country"], r["inland"] = other["country"], d < SAME_M
        extra = [r for r in others if r.get("register", True)]
        far, _ = nearest(extra, rows)
        rows += [dict(r) for r, d in zip(extra, far) if d > APART_M]
    rows = thinned(rows, TURBINE_M)
    fill_sizes(rows)
    return rows


@traced
def thinned(rows: list[dict], apart_m: float) -> list[dict]:
    """Without the ones mapped twice, which stand closer than `apart_m` to one that is kept."""
    from scipy.spatial import cKDTree

    pairs = cKDTree(on_globe(rows)).query_pairs(apart_m)
    beside = defaultdict(list)
    for a, b in pairs:
        beside[max(a, b)].append(min(a, b))
    gone = set()
    for k in sorted(beside):
        if any(j not in gone for j in beside[k]):
            gone.add(k)
    return [r for k, r in enumerate(rows) if k not in gone]


@traced
def usual(rows: list[dict]) -> dict[str, float]:
    sizes = defaultdict(list)
    for r in rows:
        if r["rotor"] >= 10:
            sizes[r.get("country", "")].append(r["rotor"])
    whole = float(np.median([s for v in sizes.values() for s in v]))
    return defaultdict(
        lambda: whole,
        {c: float(np.median(v)) for c, v in sizes.items() if len(v) >= 30},
    )


@traced
def fill_sizes(rows: list[dict]) -> None:
    from scipy.spatial import cKDTree

    points = on_globe(rows)
    gap = cKDTree(points).query(points, k=2)[0][:, 1]
    typical = usual(rows)
    for r, d in zip(rows, gap):
        rotor = r["rotor"]
        if not 3 <= rotor <= 320:
            # From its power: about 400 W a square metre of rotor.
            rotor = 2 * (r.get("mw", 0) * 1e6 / 400 / np.pi) ** 0.5
            if not 8 <= rotor <= 320:
                rotor = typical[r.get("country", "")]
            rotor = max(8.0, min(rotor, d / 2.6))
        r["rotor"] = rotor
        hub = r["hub"]
        if not rotor / 2 + 3 <= hub <= max(60.0, 2.2 * rotor):
            hub = 1.25 * rotor + 4 if rotor < 40 else 0.62 * rotor + 29
        r["hub"] = hub


@traced
def in_1991(cache: Path, osm: list[dict], rows_today: list[dict]) -> list[dict]:
    """The turbines of 1991, which are gone today or are drawn from today's own rows."""
    out = []
    for k, r in enumerate(load_usgs(cache / "uswtdb_v1_0.csv")):
        # A few of the big ones of the 2000s are listed under their farm's first year.
        if not 0 < r["from"] <= 1991 or r["rotor"] > 40:
            continue
        rotor = r["rotor"] or 17.0
        lattice = r["maker"] == "Kenetech" or r["maker"] == "missing" and k % 3 == 0
        hub = r["hub"] if rotor / 2 + 3 <= r["hub"] <= 45 else rotor / 2 + 15
        out.append(
            {
                "at": r["at"],
                "rotor": rotor,
                "hub": hub,
                "lattice": lattice,
                "from": r["from"],
            }
        )
    dated = [r for r in osm if 0 < r["from"] <= 1991 and not _is_us(r["at"])]
    out += [{**_small(r), "from": r["from"]} for r in dated]
    danes = [r for r in rows_today if r.get("inland") and _is_danish(r["at"])]
    want = DANES_1991 - sum(_is_danish(r["at"]) for r in dated)
    step = max(1.0, len(danes) / want)
    out += [
        {**_small(danes[int(k * step)]), "from": 1985}
        for k in range(int(len(danes) / step))
    ]
    lat, lon = VINDEBY
    for k in range(11):
        east, north = 300 * (k // 2) + 150 * (k % 2), 300 * (k % 2)
        at = (lat + north / 111_195, lon + east / (111_195 * np.cos(np.radians(lat))))
        out.append({"at": at, "rotor": 35.0, "hub": 37.5, "from": 1991})
    return [{**r, "until": 2015} for r in out]


def _small(r: dict) -> dict:
    rotor = min(r["rotor"] or 18.0, 28.0)
    return {"at": r["at"], "rotor": rotor, "hub": rotor / 2 + 15}


def _is_us(at) -> bool:
    return 18 < at[0] < 72 and -170 < at[1] < -60


def _is_danish(at) -> bool:
    return (
        54.5 < at[0] < 57.8
        and 8.0 < at[1] < 12.7
        or 54.9 < at[0] < 55.4
        and 14.6 < at[1] < 15.2
    )


# Kinderdijk's sixteen mills of the Nederwaard and the Overwaard, which Wikidata doesn't date:
# 1738 and 1740.
KINDERDIJK = (51.873, 51.890, 4.630, 4.662)

GONE = ("demolished", "ruin", "disassembled", "destroyed")


@traced
def load_mills(cache: Path) -> list[dict]:
    out = []
    with (cache / "mills.csv").open(encoding="utf-8", newline="") as f:
        for r in csv.DictReader(f):
            point = re.search(r"\(([-\d.]+) ([-\d.]+)\)", r["c1"], re.IGNORECASE)
            types, state = r["ty"].lower(), r["state"].lower()
            if (
                not point
                or "watermill" in types
                or "windpump" in types
                or "fiction" in types
            ):
                continue
            first, gone = _year(r["from"]), _year(r["gone"])
            lat, lon = float(point.group(2)), float(point.group(1))
            south, north, west, east = KINDERDIJK
            if not first and south < lat < north and west < lon < east:
                first = 1740
            lost = any(w in types or w in state for w in GONE)
            if lost and not gone:
                # It stood once, and nobody says until when.
                gone = 1940
            out.append(
                {
                    "at": (lat, lon),
                    "kind": _mill_kind(types),
                    "from": first if first >= 900 else 0,
                    "until": gone if gone > max(first, 900) else 0,
                }
            )
    osm = load_osm_mills(cache)
    apart, _ = nearest(osm, out)
    out += [r for r, d in zip(osm, apart, strict=True) if d > SAME_MILL_M]
    # Along a row, so that the kept ones stand evenly.
    return thinned(sorted(out, key=lambda r: r["at"][1]), MILL_M)


@traced
def load_osm_mills(cache: Path) -> list[dict]:
    out = []
    for path in sorted((cache / "mills_osm").glob("*.json")):
        for e in json.loads(path.read_text()):
            tags, at = e["tags"], e.get("center", e)
            if tags.get("windmill:type") == "windpump":
                continue
            first = _year(tags.get("start_date", ""))
            words = " ".join(
                tags.get(k, "") for k in ("windmill:type", "building", "description")
            )
            ruined = [
                tags.get(k, "no")
                for k in ("ruins", "abandoned", "historic", "building")
            ]
            lost = ruined[0] != "no" or ruined[1] != "no" or "ruins" in ruined[2:]
            out.append(
                {
                    "at": (at["lat"], at["lon"]),
                    "kind": _mill_kind(words.lower()),
                    "from": first if first >= 900 else 0,
                    "until": max(1940, first + 1) if lost else 0,
                }
            )
    return out


def _mill_kind(types: str) -> str:
    if (
        "standerdmolen" in types
        or "post mill" in types
        or "paltrock" in types
        or "spider" in types
        or "tjasker" in types
    ):
        return "post"
    if any(w in types for w in ("smock", "stellingm", "grondzeiler", "galerieholl")):
        return "smock"
    return "tower" if "tower mill" in types else "mill"


@traced
def packed(rows: list[tuple]) -> bytes:
    import pyarrow as pa

    def order(r):
        return (
            int((r[0] / 1e5 + 90) // CELL_DEG),
            int((r[1] / 1e5 + 180) // CELL_DEG),
            r[0],
            r[1],
        )

    raw = b"".join(struct.pack("<iiBBBHH", *r) for r in sorted(rows, key=order))
    frame = pa.Codec("zstd", compression_level=19).compress(raw, asbytes=True)
    return MAGIC + struct.pack("<I", len(rows)) + frame


def _row(r: dict, kind: str) -> tuple:
    lat, lon = r["at"]
    metres = [max(0, min(255, round(r.get(k, 0)))) for k in ("hub", "rotor")]
    return (
        round(lat * 1e5),
        round(lon * 1e5),
        KINDS[kind],
        *metres,
        r.get("from", 0),
        r.get("until", 0),
    )


@traced
def bake(cache: Path, out: Path) -> None:
    osm = load_osm(cache)
    registers = [
        load_gowires(cache),
        load_offshore(cache),
        load_usgs(cache / "uswtdb_v9_0.csv"),
    ]
    now = today(osm, registers)
    then = in_1991(cache, osm, now)
    mills = load_mills(cache)
    rows = [_row({**r, "from": 0, "until": 0}, "turbine") for r in now]
    rows += [_row(r, "lattice" if r.get("lattice") else "turbine") for r in then]
    rows += [_row(r, r["kind"]) for r in mills]
    data = packed(rows)
    out.write_bytes(data)
    print(
        f"{len(now)} turbines today, {len(then)} in 1991, {len(mills)} windmills: {len(data)} bytes"
    )
    print(json.dumps(dict(Counter(r["kind"] for r in mills))))


@traced
def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    command = commands.add_parser("fetch")
    command.add_argument("cache", type=Path)
    command.add_argument("--release", default=RELEASE)
    command = commands.add_parser("bake")
    command.add_argument("cache", type=Path)
    command.add_argument("out", type=Path)
    args = parser.parse_args()
    if args.command == "fetch":
        fetch(args.cache, args.release)
    else:
        bake(args.cache, args.out)


if __name__ == "__main__":
    main()
