# /// script
# requires-python = ">=3.12"
# dependencies = ["duckdb==2.0.1", "ijson==3.6.0", "numpy==2.5.3", "shapely==2.2.0", "zstandard==0.25.0"]
# ///
"""Bake the pinned global railway snapshot outside Git. See data/README.md."""

import argparse
import hashlib
import json
import math
import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import time
import zlib
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
_BAKE = str(ROOT / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
_PKG = str(ROOT / "packaging")
if _PKG not in sys.path:
    sys.path.insert(0, _PKG)
import itertools

import numpy as np
import rail_bridges
from check_railways import check
from ohm_testbeds import is_test_feature
from rail_joins import CLASS, MOUTH, START, WORD, U, V, X, Y, join, mark, smooth, unique
from rail_seams import close, tiles_of

from timefly_bake.log import configure, traced

TRAFFIC = ROOT / "data/railways/traffic.bin"
# Dated ways of early raised railways, by what they stood on, city and line.
ELEVATED_WAYS = ROOT / "data/railways/elevated.json"
# Match timefly_core::transport::stock::{ELEVATED, ARCHES}, on top of the traffic class.
RAISED = {"columns": 16, "arches": 32}
# Where today's tracks run into tunnels: see bake_rail_mouths.py.
MOUTHS = ROOT / "data/railways/mouths.bin"
LANDMARKS = ROOT / "data/landmarks/landmarks.json"
# Landmark models fit their own tracks to the source's exact points: leave the tracks alone near
# those that timefly_railways::carries_tracks lists, and at these (longitude, latitude, metres).
CARRIERS = [
    "williamsburg-bridge",
    "manhattan-bridge",
    "hell-gate-bridge",
    "sydney-harbour-bridge",
    "forth-bridge",
    "paris-pont-de-bir-hakeim",
    "crossing-landwasser",
    "crossing-victoria-falls",
    "crossing-oresund",
    "crossing-erasmus",
    "crossing-dom-luis",
    "long-bien-bridge",
    "edmonton-high-level-bridge",
    "crossing-old-yamuna",
    "veresk-bridge",
    "crossing-montreal-victoria",
    "crossing-montreal-champlain",
    "crossing-montreal-saint-laurent",
]
TERMINALS = [
    (1.129, 51.094, 4000),  # Channel Tunnel, Folkestone
    (1.8, 50.924, 5000),  # Channel Tunnel, Coquelles
    (77.117, 30.992, 1000),  # Kalka-Shimla Railway, Barog
]
ASSETS = ROOT / "crates/timefly/assets/railways"
MODERN = "https://raw.githubusercontent.com/cartobaldrica/RailGlobe/03113874fdd15e89bf1588860d6f485b0e7a3f67/data/processing/railroads.parquet"
MODERN_SHA = "47b8e72964d320a85e8965a959ec6abee4aeb0312aa4139be2ea40149f1f1e34"
OVERPASS = "https://overpass-api.openhistoricalmap.org/api/interpreter"
QUERY = (
    '[out:json][date:"2026-12-06T03:13:05Z"][timeout:240][maxsize:1073741824];'
    'way[railway~"^(rail|narrow_gauge|light_rail|preserved|disused|abandoned|razed|construction)$"]'
    "[start_date];out tags geom qt;"
)


def _year(value):
    match = re.fullmatch(r"(\d{4})(?:-\d\d(?:-\d\d)?)?", value)
    return int(match[1]) if match else None


def _underground(tags):
    return tags.get("tunnel", "no") != "no" or tags.get("location") == "underground"


def _interval(tags):
    if tags.get("license", "CC0") not in ("CC0", "ODbL", "public domain"):
        return None
    if tags["railway"] in ("construction", "razed", "abandoned"):
        return None
    start = _year(tags["start_date"])
    end = _year(tags.get("end_date", "9999"))
    if start and end and 1500 <= start < end:
        return start, end


# The zoom-10 modern extract retains names but no speeds or electrification.
# Only use express sets on positively identified high-speed lines.
_FAST = re.compile(
    r"高速[线線鉄鐵铁]|客专线|고속선|\bLGV\b|high[- ]speed|Schnellfahrstrecke|"
    r"alta velocid|alta velocit|Yüksek Hızlı|\bHSL[- ]",
    re.IGNORECASE,
)
# Ordinary track named after the high-speed line that is to use it one day.
_PLANNED = re.compile(r"high[- ]speed.*\bproject\b", re.IGNORECASE)


def _inactive(tags):
    return (
        tags.get("service") in ("yard", "siding", "spur", "crossover")
        or tags.get("usage") in ("test", "tourism", "military")
        or tags.get("disused") == "yes"
        or tags.get("abandoned") == "yes"
    )


def _traffic(kind, name, tags=None):
    tags = tags or {}
    if kind != "rail" or _inactive(tags):
        return 0
    if "新幹線" in name:
        return 5
    if tags.get("highspeed") == "yes" or (
        _FAST.search(name) and not _PLANNED.search(name)
    ):
        return 2
    if (
        tags.get("usage") == "industrial"
        or tags.get("railway:traffic_mode") == "freight"
    ):
        return 3
    if tags.get("electrified") in ("yes", "contact_line", "rail"):
        return 4
    return 1


def _features(modern):
    """The kind, name and geometry of each railway in the source, in a stable order."""
    import duckdb

    db = duckdb.connect(config={"threads": 1})
    return db.execute(
        """select kind, name, geometry from read_parquet(?)
        where kind_detai='rail' or kind in ('ng','du') order by fid""",
        [str(modern)],
    )


@traced
def source_tiles(modern):
    """The source tile each railway was cut from, or no number: only main lines were. And
    whether it is disused."""
    import shapely

    kinds, _, shapes = zip(*_features(modern).fetchall())
    kinds = np.array(kinds)
    tiles = np.full((len(kinds), 2), np.nan)
    main = kinds == "rail"
    tiles[main] = tiles_of(shapely.bounds(shapely.from_wkb(shapes))[main])
    return tiles, kinds == "du"


@traced
def tracks(modern, survey):
    """Stable edge order shared by the survey and the normal tile bake: each edge's ends,
    traffic class, kind and railway."""
    import shapely

    boxes = json.loads((survey / "boxes.json").read_text())
    mask = shapely.union_all([shapely.box(*b) for b in boxes.values()])
    shapely.prepare(mask)
    rows = _features(modern)
    railway = itertools.count()
    while batch := rows.fetchmany(2048):
        for kind, name, geom in batch:
            track, number = shapely.from_wkb(geom), next(railway)
            if mask.intersects(track):
                track = track.difference(mask)
            for line in shapely.get_parts(track):
                if line.geom_type == "LineString":
                    coords = list(line.coords)
                    service = _traffic(kind, name or "")
                    for a, b in itertools.pairwise(coords):
                        yield a, b, service, kind, number


@traced
def graded_tracks(modern, survey):
    # Replace only affected edges, preserving the service of the original
    # track through every ramp. Parts store the end point in survey units.
    raw = zlib.decompress((survey / "grades.zlib").read_bytes())
    parts = struct.iter_unpack("<IiiH", raw)
    part = next(parts, None)
    for i, (a, b, service, _, number) in enumerate(tracks(modern, survey)):
        if part is None or part[0] != i:
            yield a, b, 0, service, number
            continue
        while part and part[0] == i:
            _, x, y, code = part
            end = (x / 1e5, y / 1e5)
            yield a, end, code, service, number
            a = end
            part = next(parts, None)
        if (x, y) != tuple(round(v * 1e5) for v in b):
            raise ValueError(f"rail profile does not end on edge {i}")
    if part:
        raise ValueError("unused railway grades")


@traced
def elevated_ways(path=ELEVATED_WAYS):
    """What each listed way stood on, as the mark its edges' traffic class takes."""
    ways = {}
    for support, cities in json.loads(path.read_text()).items():
        for lines in cities.values():
            for way in (way for ids in lines.values() for way in ids):
                if way in ways:
                    raise ValueError(f"elevated way {way} is listed twice")
                ways[way] = RAISED[support]
    return ways


def _raised(tags):
    """Whether a dated way's own tags have it above the ground."""
    return tags.get("bridge", "no") != "no" or float(tags.get("layer", 0)) > 0


def _grid(degrees):
    """Hundred-thousandths of a degree, the tiles' unit."""
    return round(degrees * 100000)


def _edges(points, start, end, traffic):
    """The edges along a line of (longitude, latitude), as rail_joins takes them."""
    points = [(_grid(x), _grid(y)) for x, y in points]
    for (x, y), (u, v) in itertools.pairwise(points):
        u = x + (u - x + 18000000) % 36000000 - 18000000
        if (x, y) != (u, v):
            yield x, y, u, v, start, end, traffic


def _array(rows, width):
    flat = np.fromiter((v for row in rows for v in row), np.int64)
    return flat.reshape(-1, width)


@traced
def whole(rows, tiles, disused, sites):
    """The source's edges, each with its railway last, without the seams of the source's tiles,
    and with the disused sidings tied to the lines they left."""
    edges, railway = rows[:, :7], rows[:, 7]
    siding = disused[railway]
    lines = close(edges[~siding], tiles[railway[~siding]], sites)
    edges = np.concatenate([lines, edges[siding]])
    # The full survey of the sidings misses the simplified lines by some metres.
    return join(edges, sites, sidings=np.arange(len(edges)) >= len(lines))


@traced
def modern_edges(modern, survey, sites):
    """Today's tracks. Without a start year the end year holds the deck style and the
    heights of both ends instead: zero in the oldest records."""
    rows = _array(
        (
            (*edge, number)
            for a, b, code, service, number in graded_tracks(modern, survey)
            for edge in _edges([a, b], 0, code, service)
        ),
        8,
    )
    main = whole(rows, *source_tiles(modern), sites)
    raw = zlib.decompress((survey / "survey.zlib").read_bytes())
    detailed = (
        r
        for r in ((*p[:4], 0, *p[4:]) for p in struct.iter_unpack("<iiiiHB", raw))
        if r[:2] != r[2:4]
    )
    return np.concatenate([main, _array(detailed, 7)])


def _mouths(line, years):
    """Both ends of a tunnel, as rail_joins.mark takes them."""
    line = np.asarray(line, float) * 1e5
    for at, on in (line[:2], line[:-3:-1]):
        way = (on - at) * [math.cos(math.radians(at[1] * 1e-5)), 1]
        if way.any():
            yield *at, *(way / math.hypot(*way)), *years


@traced
def modern_mouths(path=MOUTHS):
    at = np.frombuffer(
        zlib.decompress(path.read_bytes()), [("x", "<i4"), ("y", "<i4"), ("way", "u1")]
    )
    way = at["way"] * (2 * np.pi / 256)
    today = np.zeros(len(at)), np.ones(len(at))
    return np.stack([at["x"], at["y"], np.cos(way), np.sin(way), *today], 1)


@traced
def dated_edges(history, stats):
    """The tracks of the past, and the mouths of their tunnels."""
    import ijson

    rows, mouths = [], []
    elevated = elevated_ways()
    with history.open("rb") as f:
        for way in ijson.items(f, "elements.item", use_float=True):
            tags = way["tags"]
            if is_test_feature(f"w{way['id']}", tags):
                continue
            dates = _interval(tags)
            if not dates:
                continue
            line = [(p["lon"], p["lat"]) for p in way["geometry"]]
            if _underground(tags):
                mouths += _mouths(line, dates)
                continue
            stats["dated_ways"] += 1
            service = _traffic(tags["railway"], tags.get("name", ""), tags)
            if way["id"] in elevated:
                if not _raised(tags):
                    raise ValueError(f"elevated way {way['id']} is not on a bridge")
                service |= elevated.pop(way["id"])
            rows += _edges(line, *dates, service)
    if elevated:
        raise ValueError(f"no dated track for elevated ways {sorted(elevated)}")
    return _array(rows, 7), np.array(mouths)


@traced
def exact_sites(path=LANDMARKS):
    """The places whose tracks keep the source's exact points."""
    entries = {e["id"]: e for e in json.loads(path.read_text())["entries"]}
    sites = list(TERMINALS)
    for name in CARRIERS:
        lat, lon = entries[name]["anchor"]
        # The tracks also line up with its approaches.
        sites.append((lon, lat, entries[name]["footprint"]["rect"][0] / 2 + 2500))
    return sites


@traced
def connect(edges, mouths, sites):
    """`edges` with their tunnel mouths marked, their breaks joined and their corners rounded."""
    return smooth(join(mark(unique(edges), mouths), sites), sites)


@traced
def cells(edges):
    """Each edge's tile and cell, and its record in the tile with its traffic class last, in
    the order of the tiles."""
    size = np.abs(edges[:, [U, V]] - edges[:, [X, Y]]).max(1)
    pieces = np.maximum(1, -(-size // 10000))
    edge = np.repeat(np.arange(len(edges)), pieces)
    i = np.arange(len(edge)) - np.repeat(np.cumsum(pieces) - pieces, pieces)
    e, n = edges[edge], pieces[edge]
    from_, by = e[:, [X, Y]], e[:, [U, V]] - e[:, [X, Y]]
    a = from_ + np.rint(by * (i / n)[:, None]).astype(np.int64)
    b = from_ + np.rint(by * ((i + 1) / n)[:, None]).astype(np.int64)
    # Only the outer pieces of a cut edge reach a tunnel.
    kind = e[:, CLASS]
    kind = np.where(i > 0, kind & ~MOUTH[0], kind)
    kind = np.where(i + 1 < n, kind & ~MOUTH[1], kind)
    corner = (a + b) // 20000
    col, row = (corner + [1800, 900]).T
    # The last byte of the key is the class. Sorting it last keeps the .rail files apart from it.
    records = np.zeros(
        len(e), [("at", "<i2", 4), ("start", "<u2"), ("end", "<u2"), ("kind", "u1")]
    )
    records["at"] = np.concatenate([a - corner * 10000, b - corner * 10000], 1)
    records["start"], records["end"], records["kind"] = e[:, START], e[:, WORD], kind
    raw = records.view("u1").reshape(len(e), 13)
    whole = raw[:, :12].copy().view(">u4").astype(np.int64)
    tile = row // 50 * 72 + col % 3600 // 50
    cell = row % 50 * 50 + col % 50
    order = np.lexsort((raw[:, 12], *whole.T[::-1], cell, tile))
    return tile[order], cell[order], raw[order]


@traced
def bake(modern, history, out):
    import zstandard

    stats = Counter()
    sites = exact_sites()
    today = modern_edges(modern, ROOT / "data/railways", sites)
    past, mouths = dated_edges(history, stats)
    if not len(today) or not len(past):
        raise ValueError("missing railway data")
    today = connect(today, modern_mouths(), sites)
    past = np.concatenate([past, rail_bridges.before(today, past, rail_bridges.read())])
    past = connect(past, mouths, sites)
    stats["modern_edges"], stats["dated_edges"] = len(today), len(past)
    tiles, spots, records = cells(np.concatenate([today, past]))
    out.mkdir(parents=True, exist_ok=True)
    index = bytearray(72 * 36)
    traffic = bytearray()
    compressor = zstandard.ZstdCompressor(level=9)
    names, first = np.unique(tiles, return_index=True)
    for tile, lo, hi in zip(names, first, np.append(first[1:], len(tiles))):
        index[tile] = 1
        offsets = np.searchsorted(spots[lo:hi], np.arange(2501)) * 12
        body, kinds = records[lo:hi, :12], records[lo:hi, 12].tobytes()
        raw = offsets.astype("<u4").tobytes() + body.tobytes()
        (out / f"{tile}.rail").write_bytes(raw)
        packed = compressor.compress(kinds)
        traffic += (
            hashlib.sha256(raw).digest() + struct.pack("<I", len(packed)) + packed
        )
        stats.update(kinds)
        stats["largest"] = max(stats["largest"], len(raw))
    (out / "index.bin").write_bytes(index)
    print(stats, sum(index), "tiles")
    return traffic


@traced
def download(path, url, *args, retries=2):
    subprocess.run(
        [
            "curl",
            "-sSL",
            "--fail-with-body",
            "--compressed",
            "--retry",
            str(retries),
            "--max-time",
            "360",
            "--output",
            str(path),
            *args,
            url,
        ],
        check=True,
    )


@traced
def download_history(path):
    # Overpass can return an XML error with HTTP 200 when under load.
    # Inspect only the prefix so the worldwide response stays on disk.
    for attempt, delay in enumerate((30, 90, None), start=1):
        path.unlink(missing_ok=True)
        succeeded = False
        try:
            # Handle retries here so curl never overwrites an error body.
            download(
                path, OVERPASS, "-G", "--data-urlencode", f"data={QUERY}", retries=0
            )
        except subprocess.CalledProcessError as exc:
            message = f"Overpass download failed (curl exit {exc.returncode})"
        else:
            succeeded = True
            message = "Expected Overpass JSON"
        if path.exists():
            with path.open("rb") as response:
                prefix = response.read(2048).lstrip()
            if succeeded and prefix.startswith(b"{"):
                return
            message += f", received {prefix!r}"
            if prefix.startswith(b"<") and (folder := os.getenv("OVERPASS_ERRORS")):
                dest = Path(folder) / f"attempt-{attempt}.xml"
                dest.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, dest)
        if delay is None:
            raise ValueError(message)
        print(f"{message}. Retrying in {delay}s", flush=True)
        time.sleep(delay)


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=ASSETS)
    parser.add_argument(
        "--write-traffic",
        action="store_true",
        help="Update the embedded rolling stock classes after checking the tiles",
    )
    args = parser.parse_args()
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    # Validate the complete bake before touching any previously installed tile.
    with tempfile.TemporaryDirectory(dir=out, prefix=".bake-") as tmp:
        work = Path(tmp)
        modern = work / "railroads.parquet"
        history = work / "history.json"
        download(modern, MODERN)
        if hashlib.sha256(modern.read_bytes()).hexdigest() != MODERN_SHA:
            raise ValueError("unexpected RailGlobe snapshot")
        download_history(history)
        tiles = work / "tiles"
        traffic = bake(modern, history, tiles)
        check(tiles)
        if (tiles / "index.bin").read_bytes() != (ASSETS / "index.bin").read_bytes():
            raise ValueError("generated railway index differs from the compiled index")
        if args.write_traffic:
            TRAFFIC.parent.mkdir(exist_ok=True)
            TRAFFIC.write_bytes(traffic)
        elif traffic != TRAFFIC.read_bytes():
            raise ValueError("rail traffic classes differ from the shipped database")
        stale = {p.name for p in out.glob("*.rail") if p.stem.isdecimal()} - {
            p.name for p in tiles.glob("*.rail")
        }
        for tile in tiles.glob("*.rail"):
            tile.replace(out / tile.name)
        for name in stale:
            (out / name).unlink()
        if out != ASSETS:
            (tiles / "index.bin").replace(out / "index.bin")


if __name__ == "__main__":
    configure(None)
    main()
