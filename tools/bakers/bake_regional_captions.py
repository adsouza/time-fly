# /// script
# requires-python = ">=3.12"
# dependencies = ["shapely==2.1.2"]
# ///
"""Bake display footprints from Natural Earth 5.1.2 (public domain).

Fetch the OHM caption tiles and install the zstd CLI, then pass the
geojson directory of natural-earth-vector v5.1.2 as argument.
The game selects a caption at a point, independently of border linework.
"""

import hashlib
import json
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

import numpy as np
import shapely
from shapely import Polygon, box

from timefly_bake.log import configure, traced

ROOT = Path(__file__).resolve().parents[2] / "data/culture/political"
FILES = {
    "admin_1_states_provinces": "22d0e3ad85eb3e27f17cabf8ba2d50e554fbc27a87796ff891d958185da62fb5",
    "admin_0_disputed_areas": "9cafef8b7dfb6b164dc58f218f981f4ace9f716f6c03795d4c62d1ac9f3d50f5",
}


@traced
def features(directory, name):
    source = directory / f"ne_10m_{name}.geojson"
    if hashlib.sha256(source.read_bytes()).hexdigest() != FILES[name]:
        raise ValueError(f"Unexpected Natural Earth version for {source}")
    for item in json.loads(source.read_bytes())["features"]:
        yield item["properties"], item["geometry"]


@traced
def golan(areas):
    # Read the same archived borders as the flight. The land returned in
    # 1974 is the difference between the two Israeli outlines inside Syria.
    tile = "ohm-political/21-12.opm"
    path = ROOT.parents[2] / "crates/timefly/assets" / tile
    packs = json.loads((ROOT.parents[2] / "historical/packs.json").read_text())
    if hashlib.sha256(path.read_bytes()).hexdigest() != packs[tile]["sha256"]:
        raise ValueError("Fetch the pinned OHM caption tiles first")
    raw = subprocess.check_output(["zstd", "-dc", path])
    pos = 0

    def integer():
        nonlocal pos
        pos += 4
        return int.from_bytes(raw[pos - 4 : pos], "little")

    size = integer()
    owners, _, parts = json.loads(raw[pos : pos + size])
    pos += size
    shapes = {key: [] for key in ("r2742218", "r2864017", "r2921293", "r2734971")}
    for _, ids in parts:
        keys = shapes.keys() & {owners[i][6] for i in ids}
        rings = []
        for _ in range(integer()):
            count = integer()
            if keys:
                ring = np.frombuffer(raw, "<i4", count * 2, pos).reshape(-1, 2)
                rings.append(ring.cumsum(axis=0, dtype=np.int32) / 1e7)
            pos += 8 * count
        for key in keys:
            shapes[key].append(Polygon(rings[0], rings[1:]))
    before, after, syria, golan = map(shapely.union_all, shapes.values())
    areas["Golan"].append(golan)
    areas["Separation"].append(
        max(shapely.get_parts((before & syria) - after), key=lambda p: p.area)
    )


# These clips select regional captions within land outlines. They don't
# represent exclusive territories or the extent of land rights.
CLIPS = {
    "CA-BC": ("HaidaGwaii", box(-133.3, 51.8, -130.9, 54.3)),
    "US-WA": ("Makah", box(-124.85, 48.1, -124.35, 48.43)),
    "CA-QC": ("Nunavik", box(-81, 55, -55, 64)),
    "CA-NT": (
        "Inuvialuit",
        Polygon(
            [
                (-137, 67.9),
                (-133, 67.9),
                (-130, 68.7),
                (-126, 68.5),
                (-119, 67.9),
                (-115, 77),
                (-137, 77),
            ]
        ),
    ),
    "CA-YT": ("Inuvialuit", box(-141, 68.65, -136, 71)),
    "CA-NL": (
        "Nunatsiavut",
        Polygon(
            [
                (-65, 60.5),
                (-63.2, 56.3),
                (-60.3, 54.82),
                (-58.7, 54.45),
                (-57.9, 54.5),
                (-60.7, 60.6),
            ]
        ),
    ),
    "RU-SAK": ("Kurils", box(145.4, 43, 157, 51)),
    "RU-MUR": ("Sapmi", box(28, 66, 42, 71)),
    "FI-10": (
        "Sapmi",
        Polygon([(20, 68), (24, 68.1), (27, 67.75), (29, 68.4), (30, 71), (20, 71)]),
    ),
}
for code in (
    "NO-19",
    "NO-20",
    "NO-18",
    "NO-17",
    "NO-16",
    "SE-BD",
    "SE-AC",
    "SE-Z",
    "SE-W",
):
    CLIPS[code] = (
        "Sapmi",
        Polygon(
            [
                (10, 62),
                (13, 61.7),
                (17, 63.6),
                (22, 66),
                (25, 66.1),
                (32, 69),
                (32, 72),
                (10, 72),
            ]
        ),
    )


@traced
def pack(shape, tolerance=0.003):
    # Ignore tiny uninhabited rocks. Keep islands separate to reject most
    # point queries by their bounds, including the offshore Taiwanese islands.
    for polygon in shapely.get_parts(shape):
        if polygon.area < 0.00001:
            continue
        polygon = polygon.simplify(tolerance)
        rings = [
            [[round(x * 1e7), round(y * 1e7)] for x, y in list(ring.coords)[:-1]]
            for ring in [polygon.exterior, *polygon.interiors]
        ]
        yield [list(polygon.bounds), rings]


@traced
def bake(directory):
    areas = defaultdict(list)
    provinces = {}
    golan(areas)
    for p, shape in features(directory, "admin_0_disputed_areas"):
        key = {
            "Abkhazia": "Abkhazia",
            "South Ossetia": "SouthOssetia",
            "N. Cyprus": "NorthernCyprus",
            "Cyprus U.N. Buffer Zone": "CyprusBuffer",
            "W. Sahara": "SaharaWest" if p["ADM0_A3"] == "MAR" else "SaharaEast",
            "Aksai Chin": "AksaiChin",
            "Shaksam Valley": "Shaksgam",
            "Siachen Glacier": "Siachen",
            "Donetsk People's Republic": "Donbas",
            "Luhansk People's Republic": "Donbas",
        }.get(p["BRK_NAME"])
        if key:
            areas[key].append(shapely.from_geojson(json.dumps(shape)))

    for p, shape in features(directory, "admin_1_states_provinces"):
        code = p["iso_3166_2"]
        # Many modern mainland provinces are absent from the political
        # survey. Keep these separate from the dated territory overrides.
        if p["adm0_a3"] == "CHN" and code not in ("CN-XZ", "CN-X01~"):
            province = shapely.from_geojson(json.dumps(shape))
            if code == "CN-FJ":
                # The simplified coast misses the Xiamen waterfront.
                province |= province.buffer(0.006) & box(118.04, 24.42, 118.14, 24.53)
            provinces[code] = {
                "names": {lang: p[f"name_{lang}"] for lang in ("en", "zh", "zht")},
                "polygons": list(pack(province, 0.003 if code == "CN-FJ" else 0.012)),
            }
        key = {
            "NZ-NTL": "Northland",
            "NZ-WKO": "Waikato",
            "NZ-CIT": "Rekohu",
            "ZA-NL": "KwaZuluNatal",
            "ZA-EC": "EasternCape",
            "ZA-WC": "WesternCape",
            "ZA-GT": "Gauteng",
            "GH-AH": "Asante",
            "CD-KN": "Kinshasa",
            "JP-47": "Ryukyu",
            "JP-01": "Hokkaido",
            "US-HI": "Hawaii",
            "CL-AR": "Araucania",
            "CA-NU": "Nunavut",
            "UA-43": "Crimea",
            "UA-40": "Sevastopol",
            "IN-JK": "JammuKashmir",
            "IN-LA": "Ladakh",
            "PK-GB": "Gilgit",
            "PK-JK": "Azad",
            "CN-XZ": "Tibet",
            "TW-KIN": "Offshore",
        }.get(code)
        if not key:
            key = {
                "NZL": "Aotearoa"
                if code.startswith("NZ-") and "-X" not in code
                else None,
                "GRL": "Nunaat",
                "ZAF": "SouthAfrica",
                "LSO": "Lesotho",
                "SWZ": "Eswatini",
                "ZWE": "Zimbabwe",
                "BWA": "Botswana",
                "MOZ": "Mozambique",
                "MWI": "Malawi",
                "NAM": "Namibia",
                "ZMB": "Zambia",
                "TLS": "TimorLeste",
                "KOR": "Korea",
                "PRK": "Korea",
                "LVA": "Latvia",
                "LTU": "Lithuania",
                "EST": "Estonia",
                "TWN": "Taiwan",
                "UKR": "Ukraine",
                "HKG": "HongKong",
                "MAC": "Macao",
            }.get(p["adm0_a3"])
        if key:
            areas[key].append(shapely.from_geojson(json.dumps(shape)))

        if p["adm0_a3"] == "UGA" and p["name"] in ("Kampala", "Wakiso"):
            areas["Kampala"].append(shapely.from_geojson(json.dumps(shape)))
        if p["adm0_a3"] == "KEN" and code == "KE-300":
            # A narrow channel separates the island from the surrounding coast.
            areas["Mombasa"].append(
                shapely.from_geojson(json.dumps(shape)).buffer(0.015)
                & box(39.58, -4.12, 39.76, -3.95)
            )
        if code in CLIPS:
            key, clip = CLIPS[code]
            land = shapely.from_geojson(json.dumps(shape))
            areas[key].append(land & clip)
            if code == "RU-SAK":
                areas["SouthSakhalin"].append(land & box(141, 45, 144.9, 50))

    # This Natural Earth layer omits Matsu. Use small island neighbourhoods
    # around Nangan, Beigan, Juguang and Dongyin, separate from Fujian.
    for x, y in [
        (119.94, 26.155),
        (120.0, 26.22),
        (119.94, 25.97),
        (119.98, 25.96),
        (120.49, 26.37),
    ]:
        areas["Offshore"].append(shapely.Point(x, y).buffer(0.038, quad_segs=3))

    data = {}
    for key, parts in areas.items():
        shape = shapely.union_all(parts)
        if key == "Ukraine":
            # Join across narrow river channels at riverfront settlements.
            shape = shape.buffer(0.009, quad_segs=2)
        # Small coastal slack at villages on generalized shorelines.
        if key in ("Makah", "HaidaGwaii", "Kurils", "Nunavut", "Rekohu"):
            slack = {
                "Makah": 0.003,
                "HaidaGwaii": 0.006,
                "Kurils": 0.015,
                "Nunavut": 0.022,
                # Waitangi, the islands' main township, sits on Petre Bay.
                "Rekohu": 0.02,
            }
            shape = shape.buffer(slack[key], quad_segs=2)
        if key == "NorthernCyprus":
            # Include the Kyrenia waterfront on the simplified coastline.
            shape |= shape.buffer(0.002) & box(33.28, 35.33, 33.36, 35.35)
        if key == "CyprusBuffer":
            # The Green Line narrows through the old city of Nicosia.
            shape -= box(33.33, 35.14, 33.39, 35.169)
        if key == "Ryukyu":
            # NE groups Amami with Okinawa despite the different handover dates.
            areas_amami = shape & box(128.3, 27, 130.5, 29)
            data["Amami"] = list(pack(areas_amami))
            shape -= areas_amami
        if key == "Hawaii":
            shape &= box(-161, 18, -154, 23)
        tolerance = (
            0.001
            if key in ("Golan", "Separation", "CyprusBuffer", "NorthernCyprus")
            else 0.003
        )
        if key in (
            "Nunaat",
            "Nunavut",
            "Inuvialuit",
            "Nunavik",
            "Nunatsiavut",
            "Sapmi",
        ):
            tolerance = 0.025
        data[key] = list(pack(shape, tolerance))
    for filename, contents in [
        ("regional-outlines.json", data),
        ("china-provinces.json", provinces),
    ]:
        with (ROOT / filename).open("w", encoding="utf-8") as out:
            json.dump(contents, out, sort_keys=True, separators=(",", ":"))
            out.write("\n")


if __name__ == "__main__":
    configure(None)
    bake(Path(sys.argv[1]))
