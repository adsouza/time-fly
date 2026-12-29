#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5", "pyarrow==27.0.0", "shapely==2.2.0", "zstandard==0.25.0"]
# ///
"""Which of today's streets are paved in stone: `data/roads/modern/stone-streets.bin`.

The street packs come from map tiles that say only "paved" or "unpaved". Overture Maps'
transportation theme keeps OpenStreetMap's word for it: `paving_stones` covers setts, cobbles,
slabs and paving bricks. This script gathers those segments, finds the pieces of the packs' streets
that run along them, and writes each piece's key: a 32-bit hash of the street's id and the piece's
first point, as the map tiles gather many short streets under one id (`bake_street_openings.py`).
`timefly_core::settlement::city::stone_streets` reads them.

The file is the keys in rising order: a u32 count, then each key's difference from the last as a
varint, all little-endian.

One street in some ten thousand that isn't stone shares a key with one that is.

Usage: bake_stone_streets.py <cache folder>
"""

import json
import math
import struct
import sys
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from pathlib import Path

import numpy as np
import shapely
import zstandard

import modern_road_codec
from bake_street_detail import _road_frames

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/bake"))
from timefly_bake.log import traced  # noqa: E402

RELEASE = "2026-12-16.0"
DATA = ROOT / "data/roads/modern"
PACKS = ROOT / "crates/timefly/assets/modern-roads"
METRES = 111_132
# Not streets: the game draws their paving as a path's.
NOT_STREETS = {None, "bridleway", "cycleway", "footway", "path", "steps", "track", "unknown"}
# How near (m) a pack's street runs to the segment it is, and how much of it must.
BESIDE_M = 4.0
MOST = 0.6
# The width (m) the packs give a service lane (`bake_metro_roads.py`).
SERVICE_M = 4.0


def _stone_part(line, rules):
    """The stretches of `line` whose surface is paving stones."""
    from shapely.ops import substring

    parts = []
    for rule in rules:
        if rule["value"] == "paving_stones":
            a, b = rule["between"] or (0, 1)
            parts.append(substring(line, a or 0, 1 if b is None else b, normalized=True))
    return [p for p in parts if p.geom_type == "LineString"]


def _gather_file(job):
    path, out = job
    if out.exists():
        return
    import pyarrow.fs as fs
    import pyarrow.parquet as pq

    store = fs.S3FileSystem(anonymous=True, region="us-west-2")
    found = []
    file = pq.ParquetFile(store.open_input_file(path), pre_buffer=True)
    for group in range(file.metadata.num_row_groups):
        table = file.read_row_group(group, columns=["class", "road_surface"], use_threads=False)
        rows = [
            (i, rules)
            for i, (kind, rules) in enumerate(zip(*(c.to_pylist() for c in table.columns)))
            if rules
            and kind not in NOT_STREETS
            and any(r["value"] == "paving_stones" for r in rules)
        ]
        if rows:
            lines = file.read_row_group(group, columns=["geometry"], use_threads=False)[0]
            for i, rules in rows:
                found += _stone_part(shapely.from_wkb(lines[i].as_py()), rules)
    partial = out.with_suffix(".part")
    partial.write_bytes(shapely.to_wkb(shapely.MultiLineString(found)))
    partial.rename(out)
    print(out.name, len(found), flush=True)


@traced
def gather(cache):
    """Downloads the stone segments of the whole world to `cache`, a file for each of the
    release's, and reads them."""
    import pyarrow.fs as fs

    store = fs.S3FileSystem(anonymous=True, region="us-west-2")
    base = f"overturemaps-us-west-2/release/{RELEASE}/theme=transportation/type=segment/"
    files = sorted(
        f.path for f in store.get_file_info(fs.FileSelector(base)) if f.path.endswith(".parquet")
    )
    jobs = [(f, cache / f"{RELEASE}-{k}.wkb") for k, f in enumerate(files)]
    with ThreadPoolExecutor(12) as pool:
        list(pool.map(_gather_file, jobs))
    return [g for _, out in jobs for g in shapely.from_wkb(out.read_bytes()).geoms]


@traced
def key(id_, x, y):
    """The key of a street's piece: the top 32 bits of its id and first point, mixed."""
    mask = (1 << 64) - 1
    h = id_ & mask
    for word in ((x & 0xFFFFFFFF) << 32 | (y & 0xFFFFFFFF), 0x9E3779B97F4A7C15):
        h = ((h ^ word) * 0xBF58476D1CE4E5B9) & mask
        h ^= h >> 31
    h = (h * 0x94D049BB133111EB) & mask
    return h >> 32


_STONES = None


def _load(cache):
    global _STONES
    lines = np.array(
        [g for f in sorted(cache.glob(f"{RELEASE}-*.wkb")) for g in shapely.from_wkb(f.read_bytes()).geoms]
    )
    _STONES = shapely.STRtree(lines)


def _match(pack):
    inflate = zstandard.ZstdDecompressor().decompress
    keys = []
    for _, (w, s, e, n, *_), payload in _road_frames((PACKS / f"{pack}.rds").read_bytes()):
        box = shapely.box(w / 1e7, s / 1e7, e / 1e7, n / 1e7)
        near = _STONES.query(box)
        if not len(near):
            continue
        lat = (s + n) / 2e7
        scale = np.array([METRES * math.cos(math.radians(lat)), METRES])
        plane = lambda g: shapely.transform(g, lambda c: c * scale)  # noqa: E731
        lines = plane(_STONES.geometries.take(near))
        beside = shapely.union_all(shapely.buffer(lines, BESIDE_M, quad_segs=2))
        shapely.prepare(beside)
        for row in modern_road_codec.decode(inflate(payload)):
            # A path is laid as the pavements round it are, and a service lane is mostly a drive.
            if row[7] != 0 or row[3] == SERVICE_M:
                continue
            line = plane(shapely.LineString(np.array(row[8]) / 1e7))
            if line.length < 1 or not shapely.intersects(beside, line):
                continue
            if shapely.intersection(beside, line).length > MOST * line.length:
                keys.append((key(row[0], *row[8][0]), line.length))
    return keys


@traced
def write(keys):
    out = bytearray(struct.pack("<I", len(keys)))
    last = 0
    for k in keys:
        d, last = k - last, k
        while d > 127:
            out.append(d & 127 | 128)
            d >>= 7
        out.append(d)
    (DATA / "stone-streets.bin").write_bytes(out)


@traced
def bake(cache):
    packs = len(json.loads((DATA / "index.json").read_bytes()))
    keys, metres = set(), 0.0
    with ProcessPoolExecutor(4, initializer=_load, initargs=(cache,)) as pool:
        for found in pool.map(_match, range(packs), chunksize=32):
            keys.update(k for k, *_ in found)
            metres += sum(length for *_, length in found)
    write(sorted(keys))
    print(len(keys), "pieces,", round(metres / 1000), "km")


if __name__ == "__main__":
    cache = Path(sys.argv[1])
    cache.mkdir(parents=True, exist_ok=True)
    print(len(gather(cache)), "segments in stone")
    bake(cache)
