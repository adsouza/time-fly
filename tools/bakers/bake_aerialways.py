"""Bake passenger ropeways from Overpass exports (data/aerialways/README.md)."""

import argparse
import json
import math
import re
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/bake"))
from timefly_bake.log import traced  # noqa: E402

KINDS = ("cable_car", "gondola", "mixed_lift")
# OSM way IDs. Sources and the year convention are in the database README.
OPENED = {
    22886820: 1976,
    29189291: 1912,
    29189293: 1913,
    360392328: 1955,
    1383308360: 2018,
    26351045: 2006,
    949698608: 1977,
    949698609: 1977,
    303448772: 2014,
    468979884: 2014,
    317641508: 2014,
    468979880: 2014,
    468979882: 2014,
    478380256: 2017,
    525274552: 2017,
    550034671: 2018,
    568547581: 2018,
    549632681: 2018,
    629624209: 2018,
    656749456: 2018,
    675876725: 2019,
    280627255: 1993,  # Maçka–Taşkışla TF1
    35384825: 2005,  # Eyüp–Pierre Loti TF2
}
PAINT = {
    22886820: "e72c2f",
    29189291: "ff9523",
    29189293: "ff9523",
    360392328: "ce3425",
    1383308360: "d92327",
    26351045: "268eb5",
    949698608: "f6a721",
    949698609: "ea4737",
    732032987: "26bada",
    732032990: "26bada",
    733415474: "26bada",
    971830671: "26bada",
    1185737684: "26bada",
}
# These stops are bends in the way without aerialway=station nodes.
STATIONS = {
    13000682641,
    13000682645,
    13000682662,
    13000682681,
    12806592203,
    14021178190,
}
TRAM_HEIGHTS = {371023432: 48, 246167742: 75, 7603834022: 46}


def _distance(a, b):
    return 111195 * math.hypot(
        a[0] - b[0], (a[1] - b[1]) * math.cos(math.radians(a[0]))
    )


def _supports(way, nodes, tram):
    ids = way["nodes"]
    geometry = way["geometry"]
    if ids[0] == ids[-1]:
        # Each Ocean Park loop maps both directions. Use one run of towers.
        if way["id"] not in (949698608, 949698609):
            return []
        ids, geometry = ids[2:21], geometry[2:21]
    points = []
    for i, node in enumerate(ids):
        pos = geometry[i]
        tags = nodes.get(node, {})
        kind = tags.get("aerialway")
        station = (
            i in (0, len(ids) - 1)
            or node in STATIONS
            or kind in ("station", "deflection_roller", "station;pylon")
            or tags.get("public_transport") == "stop_position"
        )
        if not station and kind != "pylon":
            continue
        height = tags.get("height", "")
        h = round(float(height)) if re.fullmatch(r"\d+(?:\.\d+)?", height) else 0
        h = TRAM_HEIGHTS.get(node, h if 10 <= h <= 180 else (40 if tram else 27))
        point = (pos["lat"], pos["lon"], 0 if station else h)
        if points and _distance(points[-1], point) < 8:
            if station:
                points[-1] = point
            continue
        points.append(point)
    return points


@traced
def bake(source):
    def read(file):
        response = json.loads((source / f"{file}.json").read_bytes())
        if response.get("remark") or not response["elements"]:
            raise ValueError(f"Incomplete Overpass response for {file}")
        return response["elements"]

    out = bytearray()
    kept = set()
    dated = 0
    for kind in KINDS:
        nodes = {n["id"]: n["tags"] for n in read(kind + "-nodes")}
        for way in sorted(read(kind), key=lambda w: w["id"]):
            key, tags = way["id"], way["tags"]
            if (
                any(
                    tags.get(k, "no") != "no"
                    for k in (
                        "construction",
                        "abandoned",
                        "disused",
                        "proposed",
                        "demolished",
                        "end_date",
                    )
                )
                or tags.get("area") == "yes"
            ):
                continue
            tram = kind == "cable_car" and key != 210129474
            points = _supports(way, nodes, tram)
            length = sum(_distance(a, b) for a, b in zip(points, points[1:]))
            if length < 40:
                continue
            year = re.match(
                r"(\d{4})(?:-\d\d){0,2}$",
                tags.get("start_date") or tags.get("opening_date", ""),
            )
            start = OPENED.get(key, int(year[1]) if year else 0)
            if start > 2026:
                continue
            colour = tags.get("colour", "").lower().removeprefix("#")
            colour = {"skyblue": "53c9ed", "silver": "c3ced4", "brown": "98542e"}.get(
                colour, colour
            )
            if not re.fullmatch("[0-9a-f]{6}", colour):
                colour = ("df3733", "f5ad29", "218bb4", "36a575")[key % 4]
            duration = tags.get("aerialway:duration", "")
            minutes = float(duration) if re.fullmatch(r"\d+(?:\.\d+)?", duration) else 0
            speed = length / (60 * minutes) if minutes else (7 if tram else 5)
            out.extend(
                struct.pack(
                    "<IHB3sBB",
                    key,
                    start,
                    tram,
                    bytes.fromhex(PAINT.get(key, colour)),
                    round(min(12, max(1, speed)) * 10),
                    len(points),
                )
            )
            for lat, lon, h in points:
                out.extend(struct.pack("<iiB", round(lat * 1e7), round(lon * 1e7), h))
            kept.add(key)
            dated += bool(start)
    if missing := (OPENED.keys() | PAINT.keys()) - kept:
        raise ValueError(f"Missing featured ways: {missing}")
    print(f"{len(kept)} ways, {dated} dated, {len(out)} bytes")
    return out


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("exports", type=Path)
    source = parser.parse_args().exports
    (ROOT / "data/aerialways/lines.bin").write_bytes(bake(source))
