#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["aiohttp", "fsspec", "openpyxl==3.1.5", "pyarrow", "pyproj==3.7.2", "requests", "shapely>=2"]
# ///
"""Bakes the lights of England and Wales (issue #964): two files under
``data/landmarks/lighthouses/``, each under the licence of its own source.

``lights.json`` (CC BY-NC-SA 4.0) comes from "Historical light aids to navigation, 1514-1911"
(https://doi.org/10.5255/UKDA-SN-854172): unpack ``854172_HistoricalLighthouses.zip`` from
https://reshare.ukdataservice.ac.uk/854522/ and give its ``HistoricalLighthouses.xlsx``.

``standing.json`` (ODbL) holds the lighthouses and light vessels OpenStreetMap maps today near
those stations. The game reads both to tell which of the lights of 1911 still stand. Get it from
an Overpass server with :data:`QUERY` (``--query`` prints it). It also names the stations that
stand off OpenStreetMap's shore (``at_sea``), read from Overture Maps' base theme: the game draws a
coarser shore, and moves a light across it to the side it really stands on.

The survey's grid coordinates are WGS84 positions put through the British National Grid's
projection with no change of datum: read as true grid references they lie 100 m to the west and
north of the mapped lighthouses, and undone the same way (EPSG:27700 to EPSG:4277, taken as WGS84)
within about 8 m.

Usage: ``uv run --script tools/bakers/bake_lighthouses.py --survey HistoricalLighthouses.xlsx
--osm overpass.json``.
"""

from __future__ import annotations

import argparse
import json
import math
import re
import sys
from collections.abc import Iterable
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "bake"))
from timefly_bake.log import traced  # noqa: E402
from timefly_bake.overture import HOST, keys  # noqa: E402

OUT = ROOT / "data" / "landmarks" / "lighthouses"
M_PER_DEG = 111_195.0
COUNTS = ("LH_MED", "LH_1693", "LH_1753", "LH_1831", "LH_1851", "LH_1911")
RANGES = ("REACH_1831", "REACH_1851", "REACH_1911")

QUERY = """[out:json][timeout:180][bbox:49,-7,56,2.9];
(nwr[man_made=lighthouse];
 nwr["seamark:type"~"^(light_major|light_vessel|light_float|landmark)$"];);
out center tags;"""

# Rows left out, and why.
DROPPED = {
    "AyrePoint": "a second Point of Ayre (PointOfAir), placed at Birkenhead",
    "TeesRiverFourthBuoy": "a lit buoy",
    "FifthBuoy": "a lit buoy",
    "SeventhBuoy": "a lit buoy",
    "NinthBuoy": "a lit buoy",
    "HorseSandNorthDolphin": "beside HorseSand, the fort's own light",
    "HorseSandSouthDolphin": "placed among the Southampton dolphins, 20 km from its twin",
    "JackInTheBox": "a Tees light placed at Felixstowe",
    "HawsPoint": "a Walney light placed at Heysham",
    "WithinsWay": "an upper Mersey light placed at Wallasey",
    "PovertyNook": "an upper Mersey light placed off Bootle",
}
_MAPPED = "placed 0.3-2 km from its tower, which still stands"
# Rows whose position is wrong: `[lat, lon]`, and why.
MOVED = {
    "Nab_LV": ([50.6944, -1.0278], "its longitude lost its minus sign"),
    "Owers_LV": ([50.5117, -0.6667], "its longitude lost its minus sign"),
    "NewQuay": ([52.2160, -4.3550], "New Quay in Cardigan Bay, between Aberystwyth and Fishguard"),
    "MilfordNeylandPoint_LV": ([51.7013, -4.9464], "placed at sea; Neyland Spit in the Haven"),
    "Lynmouth": ([51.2322, -3.8290], "placed at the Foreland's light; the harbour's tower"),
    "Casquets": ([49.7222, -2.3770], _MAPPED),
    "ChickenRock": ([54.0380, -4.8376], _MAPPED),
    "Gunfleet": ([51.7687, 1.3415], _MAPPED),
    "Hodbarrow": ([54.1903, -3.2675], _MAPPED),
    "Leasowe": ([53.4132, -3.1258], _MAPPED),
    "LeeScar": ([54.8630, -3.4132], _MAPPED),
    "Lowestoft": ([52.4870, 1.7560], _MAPPED),
    "PointAyr": ([53.3570, -3.3222], _MAPPED),
    "Portishead": ([51.4946, -2.7736], _MAPPED),
    "ShorneMead": ([51.4486, 0.4373], _MAPPED),
    "WhitefordPoint": ([51.6526, -4.2511], _MAPPED),
}
# Rows of the survey that count one light twice, by the row that keeps it.
JOINED = {
    # The old north pier's light, at the site of the pier that followed it.
    "SunderlandNEPier": "SunderlandInnerNorthPier",
}
# Lightships a tower took over from: the tower's row takes the lists from then on.
RELIEVED = {
    # (first list that is the tower's, the year it was lit)
    "PlymouthBreakwater_LV": ("PlymouthBreakWater", 4, 1844),
    "Gunfleet_LV": ("Gunfleet", 4, 1850),
}
HARBOUR = re.compile(
    r"pier|break ?water|dock|harbour|quay|jetty|camber|mole|groyne|pool|dolphin|lock|basin"
    r"|landing|wharf|training ?wall|embark|embank|ferry|bridge|port$|stairs|esplanade|railway",
    re.IGNORECASE,
)
# A light that could be seen this far (nautical miles) stood on more than a post.
SEA_LIGHT_NMI = 9
# Rows closer than this (m) are one station.
SAME_M = 25.0
# A mapped light this near (m) a station is the station's own; a light vessel swings, and has
# been laid afresh, much farther off.
TOWER_M = 200.0
VESSEL_M = 10_000.0
# The Overture release the shore is read from.
RELEASE = "2026-11-18.0"
# The shore is looked at this far (m) round a station.
WINDOW_M = 1_000.0
# Land narrower than this (m) is a pier or a spit, which the terrain can't draw.
NARROW_M = 60.0
# An island smaller than this (m²) is a rock: the terrain's texels are 293 m apart.
ISLAND_M2 = 500_000.0


@traced
def metres(a: Iterable[float], b: Iterable[float]) -> float:
    """The distance between two `(lat, lon)` points, near enough over a few kilometres."""
    (la, lo), (lb, lp) = a, b
    return math.hypot(la - lb, (lo - lp) * math.cos(math.radians(la))) * M_PER_DEG


@traced
def words(name: str) -> list[str]:
    """The words run together in a survey name."""
    return re.sub(r"(?<=[a-z0-9])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])|_", " ", name).split()


@traced
def slug(name: str) -> str:
    """The stable id of a survey name: `Spurn_LV` is `spurn-lv`, `StAnthony` is `st-anthony`."""
    return "-".join(words(name)).lower()


@traced
def title(name: str) -> str:
    """A survey name in words: `Spurn_LV` is `Spurn lightship`."""
    return " ".join("lightship" if w == "LV" else w for w in words(name))


@traced
def style(name: str, counts: list[int], ranges: list[float | None]) -> str:
    """What carried the light, from its name, its age and how far it was seen."""
    if name.endswith("_LV"):
        return "lightship"
    if HARBOUR.search(name):
        return "harbour"
    far = max((r or 0 for r in ranges), default=0)
    return "tower" if any(counts[:4]) or far >= SEA_LIGHT_NMI else "harbour"


@traced
def rows_of(survey: Path) -> list[dict]:
    """The survey's rows, with WGS84 positions."""
    from openpyxl import load_workbook
    from pyproj import Transformer

    sheet = load_workbook(survey, read_only=True, data_only=True).worksheets[0]
    lines = sheet.iter_rows(values_only=True)
    head = [str(h).strip() for h in next(lines)]
    unproject = Transformer.from_crs(27700, 4277)
    rows = []
    for line in lines:
        cells = dict(zip(head, line, strict=False))
        if not cells.get("Name"):
            continue
        lat, lon = unproject.transform(float(cells["POINT_X"]), float(cells["POINT_Y"]))
        number = {k: float(cells.get(k) or 0) for k in (*COUNTS, *RANGES, "Height", "YearBuilt")}
        rows.append(
            {
                "name": str(cells["Name"]).strip(),
                "at": [lat, lon],
                "lights": [int(number[k]) for k in COUNTS],
                "range": [number[k] or None for k in RANGES],
                "feet": number["Height"] or None,
                "built": int(number["YearBuilt"]) or None,
            }
        )
    return rows


def _join(kept: dict, other: dict) -> None:
    """Folds the counts of `other` into `kept`: one station, listed twice."""
    if not any(kept["lights"][:5]) and any(other["lights"][:5]):
        kept["built"] = other["built"] or kept["built"]
    kept["lights"] = [max(a, b) for a, b in zip(kept["lights"], other["lights"], strict=True)]
    kept["range"] = [
        max(filter(None, pair), default=None) for pair in zip(kept["range"], other["range"], strict=True)
    ]
    kept["feet"] = kept["feet"] or other["feet"]


@traced
def corrected(rows: list[dict]) -> list[dict]:
    """The rows less those never lit or misplaced, each station once."""
    named = {r["name"]: r for r in rows if any(r["lights"])}
    unknown = {*DROPPED, *MOVED, *JOINED, *JOINED.values(), *RELIEVED} - named.keys()
    if unknown:
        raise ValueError(f"corrections to rows the survey lacks: {sorted(unknown)}")
    for name in DROPPED:
        del named[name]
    for name, (at, _why) in MOVED.items():
        named[name]["at"] = at
    for name, keeper in JOINED.items():
        _join(named[keeper], named.pop(name))
    for ship, (tower, first, year) in RELIEVED.items():
        _join_from(named[tower], named[ship], first, year)
    kept: list[dict] = []
    for row in named.values():
        if not any(row["lights"]):
            continue  # its tower took over all its lists
        near = next((k for k in kept if metres(k["at"], row["at"]) < SAME_M), None)
        # A lightship's station and the light on the shore beside it are two.
        if near and near["name"].endswith("_LV") == row["name"].endswith("_LV"):
            _join(near, row)
        else:
            kept.append(row)
    return kept


def _join_from(tower: dict, ship: dict, first: int, year: int) -> None:
    """Gives `tower`, lit in `year`, the lists from the `first` on that count its lightship."""
    for k in range(first, len(COUNTS)):
        tower["lights"][k] = tower["lights"][k] or min(ship["lights"][k], 1)
        ship["lights"][k] = 0
        reach = k - (len(COUNTS) - len(RANGES))
        tower["range"][reach] = tower["range"][reach] or ship["range"][reach]
        ship["range"][reach] = None
    tower["built"] = year


@traced
def light(row: dict) -> dict:
    """The table's row for a station."""
    out = {
        "id": slug(row["name"]),
        "name": title(row["name"]),
        "style": style(row["name"], row["lights"], row["range"]),
        "anchor": [round(v, 5) for v in row["at"]],
        "lights": row["lights"],
    }
    if any(row["range"]):
        out["range_nmi"] = row["range"]
    if row["feet"]:
        out["lantern_ft"] = row["feet"]
    if row["built"]:
        out["built"] = row["built"]
    return out


@traced
def standing(elements: list[dict], lights: list[dict]) -> dict[str, list[dict]]:
    """The mapped lighthouses and light vessels near a station of the survey."""
    found: dict[str, list[dict]] = {"towers": [], "vessels": []}
    for e in elements:
        tags = e.get("tags", {})
        mark = tags.get("seamark:type", "")
        name = tags.get("seamark:name") or tags.get("name") or ""
        # The numbered floats of the Humber are buoys in all but name.
        vessel = mark in ("light_vessel", "light_float") and name and not name.startswith("No.")
        tower = tags.get("man_made") == "lighthouse" or mark == "light_major"
        if not (vessel or tower):
            continue
        c = e.get("center", e)
        at = [round(c["lat"], 5), round(c["lon"], 5)]
        reach = VESSEL_M if vessel else TOWER_M
        kin = [r for r in lights if (r["style"] == "lightship") == bool(vessel)]
        if any(metres(at, r["anchor"]) <= reach for r in kin):
            found["vessels" if vessel else "towers"].append({"osm": f"{e['type']}/{e['id']}", "at": at})
    for kind in found.values():
        kind.sort(key=lambda o: o["osm"])
    # A lighthouse is often mapped twice, its light and its walls.
    towers: list[dict] = []
    for o in found["towers"]:
        if all(metres(o["at"], k["at"]) > SAME_M for k in towers):
            towers.append(o)
    found["towers"] = towers
    return found


@traced
def ashore(at: Iterable[float], land: list) -> bool:
    """Whether a station stands on land the terrain could draw: `land` holds the polygons (degrees
    east and north) of the mapped shore near it."""
    import shapely

    lat, lon = at
    scale = [M_PER_DEG * math.cos(math.radians(lat)), M_PER_DEG]
    window = shapely.box(-WINDOW_M, -WINDOW_M, WINDOW_M, WINDOW_M)
    local = [shapely.transform(g, lambda p: (p - [lon, lat]) * scale) for g in land]
    near = shapely.unary_union([shapely.make_valid(g).intersection(window) for g in local])
    solid = near.buffer(-NARROW_M / 2).buffer(NARROW_M / 2 + 1.0)
    here = shapely.Point(0.0, 0.0)
    return any(g.area >= ISLAND_M2 and g.contains(here) for g in getattr(solid, "geoms", [solid]))


@traced
def shores(points: list[list[float]], release: str = RELEASE) -> list[list]:
    """The mapped land near each point, from Overture's copy of OpenStreetMap's coastline."""
    from concurrent.futures import ThreadPoolExecutor

    import fsspec
    import pyarrow as pa
    import pyarrow.compute as pc
    import pyarrow.parquet as pq
    import shapely

    fs = fsspec.filesystem("https", client_kwargs={"trust_env": True})
    pad = 1.5 * WINDOW_M / M_PER_DEG
    boxes = [(lon - 2 * pad, lat - pad, lon + 2 * pad, lat + pad) for lat, lon in points]

    def meets(a: tuple, b: tuple) -> bool:
        return a[0] < b[2] and a[2] > b[0] and a[1] < b[3] and a[3] > b[1]

    def read(key: str) -> list:
        file = pq.ParquetFile(fs.open(f"{HOST}/{key}", block_size=1 << 20))
        meta = file.metadata
        names = [meta.row_group(0).column(i).path_in_schema for i in range(meta.num_columns)]
        column = [names.index(f"bbox.{k}") for k in ("xmin", "ymin", "xmax", "ymax")]
        found = []
        for g in range(meta.num_row_groups):
            stat = [meta.row_group(g).column(i).statistics for i in column]
            extent = (stat[0].min, stat[1].min, stat[2].max, stat[3].max)
            if not any(meets(extent, b) for b in boxes):
                continue
            rows = file.read_row_group(g, columns=["class", "geometry"])
            kept = pc.is_in(rows.column("class"), value_set=pa.array(["land", "island", "islet"]))
            for shape in shapely.from_wkb(rows.filter(kept).column("geometry").to_pylist()):
                if shape.geom_type in ("Polygon", "MultiPolygon"):
                    found.append(shape)
        return found

    with ThreadPoolExecutor(8) as pool:
        land = [g for part in pool.map(read, keys(release, "base", "land")) for g in part]
    tree = shapely.STRtree(land)
    return [[land[k] for k in tree.query(shapely.box(*b))] for b in boxes]


def _dump(path: Path, head: dict, lists: dict[str, list[dict]]) -> None:
    """Writes a table with one row to a line."""
    parts = [f'  "{k}": {json.dumps(v, ensure_ascii=False)}' for k, v in head.items()]
    for key, rows in lists.items():
        body = ",\n".join(f"    {json.dumps(r, ensure_ascii=False)}" for r in rows)
        parts.append(f'  "{key}": [\n{body}\n  ]')
    path.write_text("{\n" + ",\n".join(parts) + "\n}\n", encoding="utf-8")


@traced
def main() -> None:
    """Bakes both tables."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--survey", type=Path, help="HistoricalLighthouses.xlsx")
    parser.add_argument("--osm", type=Path, help="the Overpass answer (JSON)")
    parser.add_argument("--query", action="store_true", help="print the Overpass query and stop")
    args = parser.parse_args()
    if args.query:
        print(QUERY)
        return
    if not (args.survey and args.osm):
        parser.error("--survey and --osm are both needed")
    lights = [light(r) for r in corrected(rows_of(args.survey))]
    # A lightship is afloat wherever the shore is.
    fixed = [r for r in lights if r["style"] != "lightship"]
    shore = shores([r["anchor"] for r in fixed])
    afloat = [r["id"] for r, land in zip(fixed, shore, strict=True) if not ashore(r["anchor"], land)]
    mapped = standing(json.loads(args.osm.read_text(encoding="utf-8"))["elements"], lights)
    OUT.mkdir(parents=True, exist_ok=True)
    _dump(
        OUT / "lights.json",
        {
            "version": 1,
            "licence": "CC BY-NC-SA 4.0 (https://creativecommons.org/licenses/by-nc-sa/4.0/)",
            "sources": [
                "Buxton-Dunn, O., Alvarez-Palau, E., Bogart, D. and Shaw-Taylor, L. (2020), Historical light aids to navigation"
                " 1514-1911, UK Data Service, https://doi.org/10.5255/UKDA-SN-854172; positions, repeated and misplaced"
                " rows corrected for this game"
            ],
        },
        {"lights": lights},
    )
    _dump(
        OUT / "standing.json",
        {
            "version": 1,
            "licence": "ODbL 1.0 (https://opendatacommons.org/licenses/odbl/1-0/)",
            "sources": ["© OpenStreetMap contributors (https://www.openstreetmap.org/copyright)"],
            "at_sea": afloat,
        },
        mapped,
    )
    print(f"{len(lights)} stations, {len(afloat)} towers off the shore")
    print(f"{len(mapped['towers'])} towers and {len(mapped['vessels'])} vessels standing")


if __name__ == "__main__":
    main()
