# /// script
# requires-python = ">=3.12"
# dependencies = ["shapely==2.1.2"]
# ///
"""Bake display footprints from Natural Earth 5.1.2 (public domain).

Run with the geojson directory of natural-earth-vector v5.1.2 as argument.
The game selects a caption at a point, independently of border linework.
"""

import hashlib
import json
import sys
from collections import defaultdict
from pathlib import Path

import shapely

ROOT = Path(__file__).resolve().parents[1] / "data/culture/political"
FILES = {
    "admin_1_states_provinces": "22d0e3ad85eb3e27f17cabf8ba2d50e554fbc27a87796ff891d958185da62fb5",
    "admin_0_disputed_areas": "9cafef8b7dfb6b164dc58f218f981f4ace9f716f6c03795d4c62d1ac9f3d50f5",
}


def features(directory, name):
    source = directory / f"ne_10m_{name}.geojson"
    if hashlib.sha256(source.read_bytes()).hexdigest() != FILES[name]:
        raise ValueError(f"Unexpected Natural Earth version for {source}")
    for item in json.loads(source.read_bytes())["features"]:
        yield item["properties"], item["geometry"]


def pack(shape):
    # Ignore tiny uninhabited rocks. Keep islands separate to reject most
    # point queries by their bounds, including the offshore Taiwanese islands.
    for polygon in shapely.get_parts(shape):
        if polygon.area < 0.00001:
            continue
        polygon = polygon.simplify(0.003)
        rings = [
            [[round(x * 1e7), round(y * 1e7)] for x, y in list(ring.coords)[:-1]]
            for ring in [polygon.exterior, *polygon.interiors]
        ]
        yield [list(polygon.bounds), rings]


def bake(directory):
    areas = defaultdict(list)
    for p, shape in features(directory, "admin_0_disputed_areas"):
        key = {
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
        key = {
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
                "TWN": "Taiwan",
                "UKR": "Ukraine",
                "HKG": "HongKong",
                "MAC": "Macao",
            }.get(p["adm0_a3"])
        if key:
            areas[key].append(shapely.from_geojson(json.dumps(shape)))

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
        data[key] = list(pack(shape))
    with (ROOT / "regional-outlines.json").open("w", encoding="utf-8") as out:
        json.dump(data, out, sort_keys=True, separators=(",", ":"))
        out.write("\n")


if __name__ == "__main__":
    bake(Path(sys.argv[1]))
