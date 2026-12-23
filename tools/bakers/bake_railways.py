# /// script
# requires-python = ">=3.12"
# dependencies = ["duckdb==2.0.1", "ijson==3.6.0", "shapely==2.2.0", "zstandard==0.25.0"]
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
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
_BAKE = str(ROOT / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
_PKG = str(ROOT / "packaging")
if _PKG not in sys.path:
    sys.path.insert(0, _PKG)
from check_railways import check
from ohm_testbeds import is_test_feature
from timefly_bake.log import configure, traced  # noqa: E402

TRAFFIC = ROOT / "data/railways/traffic.bin"
# Dated ways of early raised railways, by what they stood on, city and line.
ELEVATED_WAYS = ROOT / "data/railways/elevated.json"
# Match timefly_core::transport::stock::{ELEVATED, ARCHES}, on top of the traffic class.
RAISED = {"columns": 16, "arches": 32}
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


def _interval(tags):
    if tags.get("license", "CC0") not in ("CC0", "ODbL", "public domain"):
        return None
    if tags["railway"] in ("construction", "razed", "abandoned"):
        return None
    if tags.get("tunnel", "no") != "no" or tags.get("location") == "underground":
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
    if tags.get("highspeed") == "yes" or _FAST.search(name):
        return 2
    if (
        tags.get("usage") == "industrial"
        or tags.get("railway:traffic_mode") == "freight"
    ):
        return 3
    if tags.get("electrified") in ("yes", "contact_line", "rail"):
        return 4
    return 1


@traced
def tracks(modern, survey):
    """Stable edge order shared by the survey and the normal tile bake."""
    import duckdb
    import shapely

    boxes = json.loads((survey / "boxes.json").read_text())
    mask = shapely.union_all([shapely.box(*b) for b in boxes.values()])
    shapely.prepare(mask)
    db = duckdb.connect(config={"threads": 1})
    rows = db.execute(
        """select kind, name, geometry from read_parquet(?)
        where kind_detai='rail' or kind in ('ng','du') order by fid""",
        [str(modern)],
    )
    while batch := rows.fetchmany(2048):
        for kind, name, geom in batch:
            track = shapely.from_wkb(geom)
            if mask.intersects(track):
                track = track.difference(mask)
            for line in shapely.get_parts(track):
                if line.geom_type == "LineString":
                    coords = list(line.coords)
                    service = _traffic(kind, name or "")
                    for a, b in zip(coords, coords[1:]):
                        yield a, b, service, kind


@traced
def graded_tracks(modern, survey):
    # Replace only affected edges, preserving the service of the original
    # track through every ramp. Parts store the end point in survey units.
    raw = zlib.decompress((survey / "grades.zlib").read_bytes())
    parts = struct.iter_unpack("<IiiH", raw)
    part = next(parts, None)
    for i, (a, b, service, _) in enumerate(tracks(modern, survey)):
        if part is None or part[0] != i:
            yield a, b, 0, service
            continue
        while part and part[0] == i:
            _, x, y, code = part
            end = (x / 1e5, y / 1e5)
            yield a, end, code, service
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


@traced
def bake(modern, history, out):
    import ijson
    import zstandard

    cells = defaultdict(bytearray)
    stats = Counter()

    def add(points, start, end, traffic):
        # Split long edges before indexing by midpoint. Both ends lie within
        # 0.05 degrees of the midpoint, including across the antimeridian.
        for (x, y), (u, v) in zip(points, points[1:]):
            dx, dy = (u - x + 180) % 360 - 180, v - y
            n = max(1, math.ceil(max(abs(dx), abs(dy)) * 10))
            for i in range(n):
                a, b = x + dx * i / n, y + dy * i / n
                c, d = x + dx * (i + 1) / n, y + dy * (i + 1) / n
                col, row = math.floor((a + c) * 5) + 1800, math.floor((b + d) * 5) + 900
                ox, oy = (col - 1800) / 10, (row - 900) / 10
                coords = tuple(
                    round(t * 100000) for t in (a - ox, b - oy, c - ox, d - oy)
                )
                if coords[:2] == coords[2:]:
                    continue
                tile = row // 50 * 72 + col % 3600 // 50
                cells[tile, row % 50 * 50 + col % 50] += struct.pack(
                    "<hhhhHHB", *coords, start, end, traffic
                )
                stats["dated_edges" if start else "modern_edges"] += 1

    survey = ROOT / "data/railways"
    for a, b, code, service in graded_tracks(modern, survey):
        add([a, b], 0, code, service)
    # Only modern records (start == 0) reuse the end year for the deck
    # style and endpoint heights. Old modern records have a zero here.
    raw = zlib.decompress((survey / "survey.zlib").read_bytes())
    for x, y, u, v, code, service in struct.iter_unpack("<iiiiHB", raw):
        add([(x / 1e5, y / 1e5), (u / 1e5, v / 1e5)], 0, code, service)
    elevated = elevated_ways()
    with history.open("rb") as f:
        for way in ijson.items(f, "elements.item", use_float=True):
            if is_test_feature(f"w{way['id']}", way["tags"]):
                continue
            dates = _interval(way["tags"])
            if dates:
                stats["dated_ways"] += 1
                tags = way["tags"]
                service = _traffic(tags["railway"], tags.get("name", ""), tags)
                if way["id"] in elevated:
                    if not _raised(tags):
                        raise ValueError(f"elevated way {way['id']} is not on a bridge")
                    service |= elevated.pop(way["id"])
                add([(p["lon"], p["lat"]) for p in way["geometry"]], *dates, service)
    if elevated:
        raise ValueError(f"no dated track for elevated ways {sorted(elevated)}")
    if not stats["dated_edges"] or not stats["modern_edges"]:
        raise ValueError("missing railway data")
    out.mkdir(parents=True, exist_ok=True)
    index = bytearray(72 * 36)
    traffic = bytearray()
    compressor = zstandard.ZstdCompressor(level=9)
    for tile in sorted({key[0] for key in cells}):
        index[tile] = 1
        offsets = [0]
        body = bytearray()
        kinds = bytearray()
        for cell in range(2500):
            # Overpass can return identical ways in different orders.
            records = cells.get((tile, cell), b"")
            # Sort the original 12-byte key first. Splitting off the last
            # byte leaves all existing .rail files and download pins intact.
            for record in sorted(
                records[i : i + 13] for i in range(0, len(records), 13)
            ):
                body += record[:12]
                kinds.append(record[12])
            offsets.append(len(body))
        raw = struct.pack("<2501I", *offsets) + body
        (out / f"{tile}.rail").write_bytes(raw)
        packed = compressor.compress(kinds)
        traffic += (
            hashlib.sha256(raw).digest() + struct.pack("<I", len(packed)) + packed
        )
        stats.update(kinds)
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
