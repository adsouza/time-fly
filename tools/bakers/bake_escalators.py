# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.3", "pyarrow==27.0.0", "rasterio==1.5.2", "shapely==2.2.0", "zstandard==0.25.0"]
# ///
"""Bake the world's outdoor escalators from an Overpass export (data/escalators/README.md).

OpenStreetMap rarely says whether an escalator is indoors, so the bake keeps those that climb
a real hillside: the Copernicus GLO-30 ground must rise with them, and the buildings and
stations of an Overture Maps release (their public bucket) must not hold them. Overture keeps a
release for about two months, so another run needs a newer one.
"""

import argparse
import gzip
import json
import math
import os
import re
import struct
import sys
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/bake"))
from timefly_bake.log import configure, traced

RELEASE = "2026-12-16.0"
BUCKET = "overturemaps-us-west-2/release/{}/theme={}"
DEM = "/vsicurl/https://copernicus-dem-{0}m.s3.amazonaws.com/{1}/{1}.tif"

# Metres a degree of latitude spans.
DEGREE_M = 111_195
# Shorter ways are single stoops, mostly at doors.
SHORTEST_M = 7
# The least the ground climbs along an outdoor escalator (rise over run). Gentler ones are
# nearly all in malls, stations and footbridges the game doesn't draw.
LEAST_SLOPE = 0.06
# An escalator this near a station's middle, or an unnamed one this near a platform, serves
# the station.
STATION_M, PLATFORM_M = 60, 12
STATIONS = ("subway_station", "railway_station", "railway_halt")
# Bends closer to a straight run than this are mapping noise.
STRAIGHT_M = 0.8
# Neighbours side by side stand at least this far apart, middle to middle: the model's width.
GAUGE_M = 1.9
# Escalators side by side within this are a pair (or more) of one bank.
BANK_M = 5
# No outdoor escalator ran before this year: an older date is the street's own.
FIRST_YEAR = 1950

# OSM way ids kept whatever the rules say. Sources are in the README.
FEATURED = {406641200}  # Medellín, Comuna 13: a house's outline overlaps it
# Ski conveyors tagged as escalators.
DROPPED = {1083467635}
OPENED = {406641200: 2011}
OPENED_BY_NAME = {"Central-Mid-Levels Escalator System": 1993}
PAINT = {406641200: 2}  # the orange roofs


def _number(text):
    match = re.match(r"[+-]?\d+(?:\.\d+)?", text)
    return float(match[0]) if match else 0.0


def _outdoors(tags):
    """Whether the tags allow a running, public escalator at street level."""
    shut = ("construction", "proposed", "disused", "abandoned", "demolished")
    levels = re.sub(r"(\d)-", r"\1;", tags.get("level", "0")).split(";")
    return (
        all(tags.get(k, "no") == "no" for k in shut)
        and tags.get("access")
        not in ("private", "no", "customers", "permit", "employees")
        and not tags.get("indoor", "no").startswith(("yes", "room"))
        and _number(tags.get("layer", "0")) >= 0
        and all(_number(v) == 0 for v in levels)
    )


def _climb(tags):
    """1 where the way is drawn uphill, -1 downhill, 0 where it doesn't say."""
    incline = tags.get("incline", "")
    if re.match(r"up|\+?\d", incline):
        return 1
    return -1 if re.match(r"down|-", incline) else 0


def _flat(points):
    """Latitude/longitude points as metres east and north of the first."""
    points = np.asarray(points, float)
    east = math.cos(math.radians(points[0, 0])) * DEGREE_M
    return (points - points[0])[:, ::-1] * [east, DEGREE_M]


def _length(points):
    return float(np.hypot(*np.diff(_flat(points), axis=0).T).sum())


@traced
def candidates(export):
    response = json.loads(gzip.decompress(export.read_bytes()))
    if response.get("remark") or not response["elements"]:
        raise ValueError("Incomplete Overpass response")
    ways = []
    for way in response["elements"]:
        points = [(p["lat"], p["lon"]) for p in way["geometry"]]
        if way["id"] in DROPPED or _length(points) < SHORTEST_M:
            continue
        if _outdoors(way["tags"]) or way["id"] in FEATURED:
            ways.append({"id": way["id"], "tags": way["tags"], "points": points})
    return ways


def _middle(way):
    (a, b), (c, d) = way["points"][0], way["points"][-1]
    return (a + c) / 2, (b + d) / 2


@traced
def slopes(ways):
    """Sets each way's `slope`: the ground's rise over run along it, uphill where tagged."""
    import rasterio
    from rasterio.windows import Window

    os.environ.update(
        AWS_NO_SIGN_REQUEST="YES",
        GDAL_DISABLE_READDIR_ON_OPEN="EMPTY_DIR",
        CPL_VSIL_CURL_ALLOWED_EXTENSIONS=".tif",
    )
    tiles = defaultdict(list)
    for way in ways:
        lat, lon = _middle(way)
        tiles[math.floor(lat), math.floor(lon)].append(way)

    def tile(key):
        lat, lon = key
        where = (
            f"{'N' if lat >= 0 else 'S'}{abs(lat):02d}_00_"
            f"{'E' if lon >= 0 else 'W'}{abs(lon):03d}_00_DEM"
        )
        try:
            source, reach = (
                rasterio.open(DEM.format(30, "Copernicus_DSM_COG_10_" + where)),
                4,
            )
        except rasterio.errors.RasterioIOError as error:
            # The public 30 m set leaves out Armenia and Azerbaijan. The 90 m one has them.
            if "404" not in str(error):
                raise
            source, reach = (
                rasterio.open(DEM.format(90, "Copernicus_DSM_COG_30_" + where)),
                1,
            )
        with source:
            for way in tiles[key]:
                lat, lon = _middle(way)
                row, col = source.index(lon, lat)
                size = 2 * reach + 1
                window = Window(col - reach, row - reach, size, size)
                z = source.read(1, window=window, boundless=True, fill_value=-9999)
                if (z < -900).any():
                    continue
                north, east = np.mgrid[reach : -reach - 1 : -1, -reach : reach + 1]
                step = np.array([source.transform.a, -source.transform.e]) * DEGREE_M
                step[0] *= math.cos(math.radians(lat))
                a = np.c_[
                    east.ravel() * step[0], north.ravel() * step[1], np.ones(size**2)
                ]
                plane = np.linalg.lstsq(a, z.ravel().astype(float), rcond=None)[0]
                end = _flat(way["points"])[-1]
                rise = float(plane[:2] @ end) / max(np.hypot(*end), 1)
                climb = _climb(way["tags"])
                way["climb"] = climb or (1 if rise > 0 else -1)
                way["slope"] = rise * way["climb"]

    with ThreadPoolExecutor(32) as pool:
        list(pool.map(tile, tiles))
    return [w for w in ways if w.get("slope", 0) >= LEAST_SLOPE]


@traced
def overture(release, kind, columns, ways, reach):
    """The features of one Overture type within `reach` degrees of a way's middle."""
    import pyarrow as pa
    import pyarrow.parquet as pq
    from pyarrow import fs

    source = fs.S3FileSystem(anonymous=True, region="us-west-2")
    where = fs.FileSelector(BUCKET.format(release, kind))
    at = np.array([_middle(w)[::-1] for w in ways])
    edges = [f"bbox.{k}" for k in ("xmin", "xmax", "ymin", "ymax")]

    def near(west, east, south, north):
        x, y = at.T
        return (
            (x >= west - reach)
            & (x <= east + reach)
            & (y >= south - reach)
            & (y <= north + reach)
        )

    def read(path):
        file = pq.ParquetFile(path, filesystem=source, pre_buffer=True)
        meta = file.metadata
        index = {meta.schema.column(i).path: i for i in range(meta.num_columns)}
        found = []
        for g in range(meta.num_row_groups):
            stats = [meta.row_group(g).column(index[e]).statistics for e in edges]
            hit = near(stats[0].min, stats[1].max, stats[2].min, stats[3].max)
            if not hit.any():
                continue
            table = file.read_row_group(g, columns=["bbox", *columns])
            box = table["bbox"].combine_chunks()
            west, east, south, north = (
                box.field(e[5:]).to_numpy(zero_copy_only=False) for e in edges
            )
            keep = np.zeros(len(table), bool)
            for x, y in at[hit]:
                keep |= (
                    (west <= x + reach)
                    & (east >= x - reach)
                    & (south <= y + reach)
                    & (north >= y - reach)
                )
            found += table.filter(pa.array(keep)).drop(["bbox"]).to_pylist()
        return found

    paths = [f.path for f in source.get_file_info(where)]
    with ThreadPoolExecutor(12) as pool:
        return [row for rows in pool.map(read, paths) for row in rows]


@traced
def outside(ways, buildings, stops):
    """The ways that no building holds and no station owns."""
    import shapely

    walls = [
        b
        for b in buildings
        if not b["is_underground"] and b["class"] not in ("roof", "carport")
    ]
    walls = shapely.STRtree(shapely.from_wkb([b["geometry"] for b in walls]))
    stops = [s for s in stops if s["class"] in (*STATIONS, "platform", "stop_position")]
    shapes = shapely.from_wkb([s["geometry"] for s in stops])
    tree = shapely.STRtree(shapes)

    def kept(way):
        if way["id"] in FEATURED:
            return True
        lat, lon = _middle(way)
        middle = shapely.Point(lon, lat)
        ends = [shapely.Point(p[::-1]) for p in (way["points"][0], way["points"][-1])]
        if len(walls.query(middle, "within")):
            return False
        if all(len(walls.query(p, "within")) for p in ends):
            return False
        nearest = tree.query_nearest(middle)
        if not len(nearest):
            return True
        line = shapely.shortest_line(middle, shapes[nearest[0]])
        away = _length([p[::-1] for p in line.coords])
        kind = stops[nearest[0]]["class"]
        if kind in STATIONS:
            return away >= STATION_M
        return kind != "platform" or away >= PLATFORM_M or "name" in way["tags"]

    return [w for w in ways if kept(w)]


@traced
def straighten(points):
    """Drops the points that lie on a straight run (Douglas-Peucker)."""
    flat = _flat(points)
    if len(points) < 3:
        return list(points)
    run = flat[-1]
    size = np.hypot(*run)
    if size < 0.1:
        off = np.hypot(*flat.T)
    else:
        t = np.clip(flat @ run / size**2, 0, 1)
        off = np.hypot(*(flat - t[:, None] * run).T)
    i = int(off.argmax())
    if off[i] <= STRAIGHT_M:
        return [points[0], points[-1]]
    return straighten(points[: i + 1])[:-1] + straighten(points[i:])


def _runs_down(way):
    """Whether the steps carry people down, or `None` where the map doesn't say."""
    way_on = {"forward": 1, "forwards": 1, "backward": -1}.get(way["tags"]["conveying"])
    return None if way_on is None else way_on != way["climb"]


@traced
def banks(ways):
    """Sets which way each escalator runs, and spreads those mapped on top of each other.

    Where a bank of two or more says nothing, those on the left (looking up) come down.
    """
    ways = sorted(ways, key=lambda w: w["id"])
    for way in ways:
        way["down"] = _runs_down(way)
        way["points"] = straighten(way["points"])[:: way["climb"]]
    cells = defaultdict(list)
    for way in ways:
        lat, lon = _middle(way)
        cells[round(lat * 500), round(lon * 500)].append(way)
    seen = set()
    for way in ways:
        if way["id"] in seen:
            continue
        middle = np.array(_middle(way))
        run = _flat(way["points"])[-1]
        size = np.hypot(*run)
        if size < SHORTEST_M / 2:
            continue
        run = run / size
        right = np.array([run[1], -run[0]])
        lat, lon = (round(v * 500) for v in middle)
        bank = []
        for other in (
            w
            for i in (-1, 0, 1)
            for j in (-1, 0, 1)
            for w in cells[lat + i, lon + j]
            if w["id"] not in seen
        ):
            away = _flat([middle, _middle(other)])[1]
            heading = _flat(other["points"])[-1]
            level = heading @ run > 0.95 * np.hypot(*heading)
            if level and abs(away @ run) < size / 2 and abs(away @ right) < BANK_M:
                bank.append((float(away @ right), other["id"], other))
        bank.sort(key=lambda b: b[:2])
        seen.update(b[1] for b in bank)
        if len(bank) > 1 and all(b[2]["down"] is None for b in bank):
            for _, _, other in bank[: len(bank) // 2]:
                other["down"] = True
        at = [b[0] for b in bank]
        spread = list(at)
        for i in range(1, len(bank)):
            spread[i] = max(spread[i], spread[i - 1] + GAUGE_M)
        shift = np.mean(at) - np.mean(spread)
        for before, after, (_, _, other) in zip(at, spread, bank):
            move = (after + shift - before) * right / DEGREE_M
            move[0] /= math.cos(math.radians(middle[0]))
            other["points"] = [
                (p[0] + move[1], p[1] + move[0]) for p in other["points"]
            ]
    return ways


def _opened(way):
    tags = way["tags"]
    if year := OPENED.get(way["id"]) or OPENED_BY_NAME.get(tags.get("name:en")):
        return year
    match = re.match(r"(\d{4})(?:-\d\d){0,2}$", tags.get("start_date", ""))
    year = int(match[1]) if match else 0
    return year if FIRST_YEAR <= year <= 2026 else 0


@traced
def pack(ways):
    out = bytearray()
    for way in ways:
        roof = PAINT.get(way["id"], 0)
        if not roof and way["tags"].get("covered", "no") != "no":
            roof = 1
        points = way["points"]
        out += struct.pack(
            "<IHBB", way["id"], _opened(way), bool(way["down"]) | roof << 1, len(points)
        )
        for lat, lon in points:
            out += struct.pack("<ii", round(lat * 1e7), round(lon * 1e7))
    return bytes(out)


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("export", type=Path, help="the gzipped Overpass JSON")
    parser.add_argument("--release", default=RELEASE)
    args = parser.parse_args()
    ways = slopes(candidates(args.export))
    stops = overture(
        args.release,
        "base/type=infrastructure",
        ["geometry", "class"],
        ways,
        0.003,
    )
    buildings = overture(
        args.release,
        "buildings/type=building",
        ["geometry", "class", "is_underground"],
        ways,
        0.0015,
    )
    ways = banks(outside(ways, buildings, stops))
    if missing := (FEATURED | OPENED.keys()) - {w["id"] for w in ways}:
        raise ValueError(f"Missing featured ways: {missing}")
    data = pack(ways)
    dated = sum(_opened(w) > 0 for w in ways)
    print(f"{len(ways)} ways, {dated} dated, {len(data)} bytes")
    (ROOT / "data/escalators/lines.bin").write_bytes(data)


if __name__ == "__main__":
    configure(None)
    main()
