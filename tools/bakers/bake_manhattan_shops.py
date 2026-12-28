#!/usr/bin/env python3
"""Which sides of Manhattan's streets are lined with shops
(`data/buildings/modern/manhattan_shops.bin`), from New York City's open data.

    python3 tools/bakers/bake_manhattan_shops.py fetch CACHE
    python3 tools/bakers/bake_manhattan_shops.py bake CACHE

`fetch` saves three tables. `bake` finds the lots with a shop and lays each one's front along the
street its address names:

- the Department of Finance's storefront registry (Local Law 157 of 2019), which owners of
  ground-floor shops file every year;
- PLUTO, the city's tax lots, for the lots with any retail floor area and each lot's front;
- the city's street centrelines, for where a named street runs.

The fronts that touch along one side of a street are joined into runs. The file lists the runs
from south to north as four little-endian 16-bit numbers each: the latitude and longitude of the
two ends on the street's centreline, as 65,535ths of BOX. The shops stand on the right as one
goes from the first end to the second.
"""

import argparse
import json
import math
import re
import struct
import sys
import urllib.parse
import urllib.request
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/bake"))
from timefly_bake.log import traced  # noqa: E402

OUT = ROOT / "data/buildings/modern/manhattan_shops.bin"
API = "https://data.cityofnewyork.us/resource/"
YEAR = "2025"
TABLES = {
    "registry": (
        "92iy-9c3n",
        "borough_block_lot,property_street,latitude,longitude",
        f"borough='MANHATTAN' AND reporting_year='{YEAR}' AND latitude IS NOT NULL",
    ),
    "lots": (
        "64uk-42ks",
        "bbl,address,lotfront,latitude,longitude",
        "borough='MN' AND retailarea > 0 AND latitude IS NOT NULL",
    ),
    "streets": ("inkn-q76z", "physicalid,full_street_name,the_geom", "boroughcode='1'"),
}
# South, west, north, east.
BOX = (40.68, -74.03, 40.89, -73.90)
# Manhattan with Marble Hill, Roosevelt Island and Governors Island, down the middle of the rivers
# round it: latitude and longitude.
MANHATTAN = (
    (40.6840, -74.0270),
    (40.7200, -74.0225),
    (40.7600, -74.0080),
    (40.8200, -73.9660),
    (40.8800, -73.9330),
    (40.8785, -73.9240),
    (40.8790, -73.9075),
    (40.8755, -73.9065),
    (40.8730, -73.9070),
    (40.8660, -73.9120),
    (40.8450, -73.9300),
    (40.8280, -73.9345),
    (40.8080, -73.9325),
    (40.8000, -73.9270),
    (40.7760, -73.9390),
    (40.7480, -73.9590),
    (40.7280, -73.9680),
    (40.7085, -73.9760),
    (40.7030, -74.0030),
    (40.6880, -74.0110),
)
METRES_LAT = 110_574.0
METRES_LON = 111_320.0 * math.cos(math.radians(40.78))
FOOT_M = 0.3048
# The front (m) of a shop the registry lists on a street its lot has no address on.
SIDE_SHOP_M = 10.0
# How far (m) a lot's middle and a registered shop may lie from the street they are on.
LOT_REACH_M, SHOP_REACH_M = 130.0, 60.0
# Fronts this near (m) each other join; a shorter run is dropped.
JOIN_M, SHORTEST_M = 2.0, 4.0

ORDINALS = (
    "FIRST SECOND THIRD FOURTH FIFTH SIXTH SEVENTH EIGHTH NINTH TENTH ELEVENTH TWELFTH".split()
)
SHORT = {word: str(i) for i, word in enumerate(ORDINALS, 1)} | {
    "AVENUE": "AVE",
    "AV": "AVE",
    "STREET": "ST",
    "SAINT": "ST",
    "ROAD": "RD",
    "PLACE": "PL",
    "BOULEVARD": "BLVD",
    "BL": "BLVD",
    "WEST": "W",
    "EAST": "E",
    "NORTH": "N",
    "SOUTH": "S",
    "SQUARE": "SQ",
    "DRIVE": "DR",
    "LANE": "LN",
    "TERRACE": "TER",
    "PLAZA": "PLZ",
    "PARKWAY": "PKWY",
    "FREDRICK": "FREDERICK",
    "DOUGLAS": "DOUGLASS",
    "FORT": "FT",
}
ALIASES = {
    "AVE OF THE AMERICAS": "6 AVE",
    "AVE OF THE AMER": "6 AVE",
    "AVE OF AMERICAS": "6 AVE",
    "MALCOLM X BLVD": "LENOX AVE",
    "ADAM C POWELL BLVD": "ADAM CLAYTON POWELL JR BLVD",
    "ADAM CLAYTON POWELL BLVD": "ADAM CLAYTON POWELL JR BLVD",
}


def _street_name(text: str) -> str:
    """The name `text` in one spelling: `West 95th Street` and `W 95 ST` are both `W 95 ST`."""
    words = re.sub(r"[^A-Z0-9 ]", " ", text.upper()).split()
    words = [re.sub(r"^(\d+)(ST|ND|RD|TH)$", r"\1", w) for w in words]
    name = " ".join(SHORT.get(w, w) for w in words)
    return ALIASES.get(name, name)


def _address_street(address: str) -> str:
    """The street of a lot's `address`, without the house number."""
    return _street_name(re.sub(r"^\d+[A-Z]?([-/ ]\d+/\d+|-\d+)?\s+", "", address.strip().upper()))


def _metres(lat, lon) -> tuple[float, float]:
    """East and north (m) of BOX's south-west corner."""
    return (float(lon) - BOX[1]) * METRES_LON, (float(lat) - BOX[0]) * METRES_LAT


def _nearest(pieces, p, reach):
    """The piece of a street nearest `p` within `reach` m, how far along it `p` lies, and
    whether `p` is on its right."""
    best = None
    for key, (ax, ay), (bx, by) in pieces:
        dx, dy = bx - ax, by - ay
        length = math.hypot(dx, dy)
        if length < 0.5:
            continue
        ux, uy = dx / length, dy / length
        rx, ry = p[0] - ax, p[1] - ay
        along = min(max(rx * ux + ry * uy, 0.0), length)
        away = math.hypot(rx - ux * along, ry - uy * along)
        if away <= reach and (best is None or away < best[0]):
            best = (away, key, along, length, rx * uy - ry * ux > 0.0)
    return best and best[1:]


def _join(spans):
    """Overlapping or touching `(from, to)` spans joined, the short ones dropped."""
    joined = []
    for lo, hi in sorted(spans):
        if joined and lo - joined[-1][1] <= JOIN_M:
            joined[-1][1] = max(joined[-1][1], hi)
        else:
            joined.append([lo, hi])
    return [(lo, hi) for lo, hi in joined if hi - lo >= SHORTEST_M]


@traced
def fetch(cache: Path) -> None:
    cache.mkdir(parents=True, exist_ok=True)
    for name, (table, columns, where) in TABLES.items():
        query = {"$select": columns, "$where": where, "$order": ":id", "$limit": 100_000}
        with urllib.request.urlopen(f"{API}{table}.json?{urllib.parse.urlencode(query)}") as r:
            rows = json.load(r)
        (cache / f"{name}.json").write_text(json.dumps(rows))
        print(f"{name}: {len(rows)} rows")


def _runs(registry, lots, streets):
    """Each run of shops: its two ends (m), the shops on the right from the first."""
    pieces, ends = defaultdict(list), {}
    for row in streets:
        name = _street_name(row["full_street_name"])
        for line, points in enumerate(row["the_geom"]["coordinates"]):
            points = [_metres(lat, lon) for lon, lat in points]
            for k, (a, b) in enumerate(zip(points, points[1:])):
                key = (row["physicalid"], line, k)
                pieces[name].append((key, a, b))
                ends[key] = (a, b)
    spans, seen, lost = defaultdict(list), set(), 0

    def lay(name, p, front, reach):
        found = _nearest(pieces.get(name, ()), p, reach)
        if found is None:
            return False
        key, along, length, right = found
        lo, hi = max(along - front / 2, 0.0), min(along + front / 2, length)
        spans[key, right].append((lo, hi))
        return True

    for lot in lots:
        name = _address_street(lot.get("address", ""))
        front = float(lot.get("lotfront") or 0) * FOOT_M or SIDE_SHOP_M
        if lay(name, _metres(lot["latitude"], lot["longitude"]), front, LOT_REACH_M):
            seen.add((lot["bbl"].split(".")[0], name))
        else:
            lost += 1
    for shop in registry:
        name = _street_name(shop.get("property_street", ""))
        if (shop["borough_block_lot"], name) in seen:
            continue
        p = _metres(shop["latitude"], shop["longitude"])
        lost += not lay(name, p, SIDE_SHOP_M, SHOP_REACH_M)
    print(f"{len(seen)} lots; {lost} rows on no street the city names so")
    for (key, right), list_ in spans.items():
        (ax, ay), (bx, by) = ends[key]
        length = math.hypot(bx - ax, by - ay)
        ux, uy = (bx - ax) / length, (by - ay) / length
        for lo, hi in _join(list_):
            run = (ax + ux * lo, ay + uy * lo), (ax + ux * hi, ay + uy * hi)
            yield run if right else run[::-1]


@traced
def bake(cache: Path) -> None:
    tables = {name: json.loads((cache / f"{name}.json").read_text()) for name in TABLES}
    found = list(_runs(**tables))
    span = ((BOX[3] - BOX[1]) * METRES_LON, (BOX[2] - BOX[0]) * METRES_LAT)
    rows = []
    for ends in found:
        row = []
        for x, y in ends:
            row += [round(y / span[1] * 65_535), round(x / span[0] * 65_535)]
        rows.append(tuple(row))
    rows.sort()
    OUT.write_bytes(b"".join(struct.pack("<4H", *row) for row in rows))
    total = sum(math.dist(*ends) for ends in found) / 1000
    print(f"{len(rows)} runs, {total:.0f} km, {OUT.stat().st_size} bytes")


@traced
def in_manhattan(lat: float, lon: float) -> bool:
    inside = False
    for (ay, ax), (by, bx) in zip(MANHATTAN, MANHATTAN[1:] + MANHATTAN[:1]):
        if (ay > lat) != (by > lat) and lon < ax + (bx - ax) * (lat - ay) / (by - ay):
            inside = not inside
    return inside


@traced
def shipped():
    """The baked runs as an array of `(lon, lat, lon, lat)`, for `bake_shop_streets.py`."""
    import numpy as np

    south, west, north, east = BOX
    share = (
        np.frombuffer(OUT.read_bytes(), "<u2").reshape(-1, 4)[:, [1, 0, 3, 2]] / 65_535
    )
    return share * np.tile([east - west, north - south], 2) + np.tile([west, south], 2)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=("fetch", "bake"))
    parser.add_argument("cache", type=Path)
    args = parser.parse_args()
    {"fetch": fetch, "bake": bake}[args.step](args.cache)
