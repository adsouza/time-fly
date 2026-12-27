# /// script
# requires-python = ">=3.11"
# dependencies = ["osmium==4.4.0","shapely==2.2.0","numpy==2.5.5","zstandard==0.25.0","mapbox-vector-tile==2.3.0","requests>=2.32"]
# ///
"""Add the short pieces of parking aisle that join two roads to the present-day street packs.

`strip_parking_aisles.py` took every parking aisle out of the packs, and some roads lost their
connection (`aisle_links.py`). This adds those pieces in packs of their own after the others, so
that every pack already published keeps its number, its bytes and its checksum. A new bake of the
streets (`bake_metro_roads.py`) keeps the pieces by itself and needs no such packs.

    uv run --script tools/bakers/restore_aisle_links.py collect CACHE_DIR
    uv run --script tools/bakers/restore_aisle_links.py add CACHE_DIR ASSETS_DIR

`collect` keeps the transportation layer of every OpenFreeMap tile the packs cover; run again, it
goes on where it stopped. Like `strip_parking_aisles.py` it does not hold the tiles to their pinned
digests. `add` writes the packs, an empty street detail pack beside each, and their bounds in
`data/roads/modern/index.json`, and counts them in `audit.json`.
"""

import argparse
import json
import struct
import sys
import tempfile
import threading
import time
from collections import defaultdict
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from pathlib import Path

import zstandard

sys.path.insert(0, str(Path(__file__).resolve().parent))
import aisle_links  # noqa: E402
import modern_road_codec as codec  # noqa: E402
from bake_metro_roads import _streets_only  # noqa: E402
from bake_ohm_roads import RoadWriter  # noqa: E402

from timefly_bake.log import traced  # noqa: E402

DATA = Path(__file__).resolve().parents[2] / "data/roads/modern"
AUDIT_KEY = "aisle_link_packs"
# The links of one square of this many degrees share their packs.
SQUARE_DEG = 1.0


def _tiles():
    return [(v >> 16, v & 0xFFFF) for (v,) in struct.iter_unpack("<I", (DATA / "coverage.bin").read_bytes())]


@traced
def collect(cache):
    import requests
    from mapbox_vector_tile.Mapbox import vector_tile_pb2

    source = json.loads((DATA / "audit.json").read_bytes())["source"]
    cache.mkdir(parents=True, exist_ok=True)
    local = threading.local()

    def fetch(tile):
        x, y = tile
        if not hasattr(local, "session"):
            local.session = requests.Session()
        for attempt in range(6):
            try:
                r = local.session.get(f"{source}/{x}/{y}.pbf", timeout=45)
                r.raise_for_status()
                break
            except requests.RequestException:
                if attempt == 5:
                    raise
                time.sleep(2**attempt)
        kept = vector_tile_pb2.tile()
        for layer in vector_tile_pb2.tile.FromString(r.content).layers:
            if layer.name == "transportation":
                kept.layers.add().CopyFrom(layer)
        part = cache / f"{x}-{y}.part"
        part.write_bytes(kept.SerializeToString())
        part.replace(cache / f"{x}-{y}")

    with ThreadPoolExecutor(8) as pool:
        list(pool.map(fetch, [t for t in _tiles() if not (cache / f"{t[0]}-{t[1]}").exists()]))


def _tile_rows(task):
    import mapbox_vector_tile

    cache, x, y = task
    tile = mapbox_vector_tile.decode(
        (cache / f"{x}-{y}").read_bytes(), default_options={"y_coord_down": True}
    )
    roads = tile.get("transportation")
    return aisle_links.rows(roads, x, y) if roads else []


@traced
def rows(cache):
    """Every tile's links once: a neighbour's margin can hold the same one."""
    streets_only = _streets_only()
    tasks = [(cache, x, y) for x, y in _tiles() if (x, y) not in streets_only]
    found = {}
    with ProcessPoolExecutor() as pool:
        for part in pool.map(_tile_rows, tasks, chunksize=64):
            for ident, span, style, points in part:
                ends = tuple(map(tuple, points))
                found.setdefault(min(ends, ends[::-1]), (ident, span, style, points))
    return list(found.values())


@traced
def add(cache, assets):
    audit = json.loads((DATA / "audit.json").read_bytes())
    if AUDIT_KEY in audit:
        raise ValueError("these street packs have their aisle links already")
    index = json.loads((DATA / "index.json").read_bytes())
    links = rows(cache)
    squares = defaultdict(list)
    for link in links:
        lon, lat = link[3][0]
        squares[lat // int(SQUARE_DEG * 1e7), lon // int(SQUARE_DEG * 1e7)].append(link)
    first, frames, size = len(index), 0, 0
    empty = zstandard.ZstdCompressor(level=19).compress(b"MS1" + bytes(8))
    with tempfile.TemporaryDirectory() as temp:
        for i, square in enumerate(sorted(squares)):
            folder = Path(temp) / str(i)
            writer = RoadWriter(Path(temp) / f"{i}.sqlite")
            for link in squares[square]:
                writer.line(*link)
            frames += writer.finish(folder, folder, encode=codec.encode)
            for k, bounds in enumerate(json.loads((folder / "index.json").read_bytes())):
                pack = (folder / f"{k}.rds").read_bytes()
                (assets / "modern-roads" / f"{len(index)}.rds").write_bytes(pack)
                body = struct.pack("<4i2d", *bounds) + empty
                (assets / "modern-streets" / f"{len(index)}.sds").write_bytes(
                    b"TRD1" + struct.pack("<II", 1, len(body)) + body
                )
                index.append(bounds)
                size += len(pack)
    audit[AUDIT_KEY] = {"first": first, "packs": len(index) - first, "links": len(links)}
    audit["frames"] += frames
    (DATA / "index.json").write_text(json.dumps(index, separators=(",", ":")) + "\n")
    (DATA / "audit.json").write_text(json.dumps(audit, indent=2, sort_keys=True) + "\n")
    print(f"{len(links):,} links in {len(index) - first:,} packs from {first}, {size:,} bytes")


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=("collect", "add"))
    parser.add_argument("cache", type=Path)
    parser.add_argument("assets", type=Path, nargs="?")
    args = parser.parse_args()
    if args.step == "collect":
        collect(args.cache)
    else:
        add(args.cache, args.assets)


if __name__ == "__main__":
    main()
