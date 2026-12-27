# /// script
# requires-python = ">=3.11"
# dependencies = ["mapbox-vector-tile==2.3.0", "requests>=2.32", "zstandard==0.25.0"]
# ///
"""Take the parking aisles out of the present-day street packs, without baking them again.

Tony, 2026-12-22, on the lanes between the rows of a parking lot: "I think we should dispense
with those in the game, in the spirit of not giving too much weight to private car
infrastructure." `bake_metro_roads.py` now leaves them out. This applies the same rule to packs
baked before it did, so that packs without an aisle keep their bytes and checksums.

The short pieces that join two roads come back with `restore_aisle_links.py`.

    uv run --script tools/bakers/strip_parking_aisles.py collect AISLES.txt
    uv run --script tools/bakers/strip_parking_aisles.py strip AISLES.txt PACKS_DIR

`collect` reads the OpenFreeMap tiles of `data/roads/modern/tiles.json` and lists the ids of the
`service=parking_aisle` ways, one line a tile; run again, it goes on where it stopped. It does not
hold the tiles to their pinned digests: OpenFreeMap has written about half of them again since the
bake, with the same way ids (99% of the aisles are in the packs, in either half). `strip`
drops their rows from every pack that has any, keeps the freeway profiles of the rows that
remain, and brings `data/roads/modern/audit.json` up to date. A pack keeps its number and its
entry in `index.json`.
"""

import argparse
import json
import struct
import sys
import threading
import time
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from pathlib import Path

import zstandard

sys.path.insert(0, str(Path(__file__).resolve().parent))
import modern_road_codec as codec  # noqa: E402

from timefly_bake.log import traced  # noqa: E402

DATA = Path(__file__).resolve().parents[2] / "data/roads/modern"
AISLE = "parking_aisle"


@traced
def aisles_in(raw):
    """The ids of the parking aisles in one vector tile."""
    from mapbox_vector_tile.Mapbox import vector_tile_pb2

    found = set()
    for layer in vector_tile_pb2.tile.FromString(raw).layers:
        if layer.name != "transportation":
            continue
        for f in layer.features:
            tags = zip(f.tags[::2], f.tags[1::2])
            if any(layer.keys[k] == "service" and layer.values[v].string_value == AISLE for k, v in tags):
                found.add(f.id)
    return found


@traced
def collect(out):
    import requests

    source = json.loads((DATA / "audit.json").read_bytes())["source"]
    lines = out.read_text().splitlines() if out.exists() else []
    # A line cut short by a stopped run has no full stop.
    lines = [line for line in lines if line.endswith(" .")]
    out.write_text("".join(line + "\n" for line in lines))
    done = {tuple(map(int, line.split()[:2])) for line in lines}
    local, lock = threading.local(), threading.Lock()

    def fetch(tile):
        x, y, _ = tile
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
        ids = " ".join(map(str, sorted(aisles_in(r.content))))
        with lock:
            f.write(f"{x} {y} {ids} .\n")

    tiles = json.loads((DATA / "tiles.json").read_bytes())
    with out.open("a") as f, ThreadPoolExecutor(8) as pool:
        list(pool.map(fetch, [t for t in tiles if tuple(t[:2]) not in done]))


@traced
def read_aisles(path):
    found = set()
    for line in path.read_text().splitlines():
        _, _, *ids, stop = line.split()
        if stop != ".":
            raise ValueError("incomplete aisle list: run `collect` again")
        found.update(map(int, ids))
    return found


def _entries(body, extra):
    """Each freeway profile in `extra`: its row and its bytes (`codec.profiles` checks them)."""
    codec.profiles(body, extra)
    rows = body[3]
    while extra:
        i = extra[0] & 127
        size = 2 + (2 if extra[1] & 64 else 0)
        if extra[0] & 128:
            size += body[4 + 20 * rows + i]
        yield i, extra[:size]
        extra = extra[size:]


@traced
def strip_frame(raw, aisles):
    """The frame `raw` without the rows of `aisles`: itself when it has none, `None` when it has
    nothing else. Also the rows dropped."""
    body, extra = codec.split_profiles(raw)
    rows = codec.decode(body)
    # A row with a freeway's profile stays, whatever its way is tagged as now.
    profiled = dict(_entries(body, extra))
    kept = [i for i, row in enumerate(rows) if row[0] not in aisles or i in profiled]
    dropped = len(rows) - len(kept)
    if not dropped:
        return raw, 0
    if not kept:
        return None, dropped
    stripped = codec.encode([rows[i] for i in kept])
    if extra:
        place = {old: new for new, old in enumerate(kept)}
        profiles = bytearray()
        for i, entry in profiled.items():
            profiles += bytes([place[i] | (entry[0] & 128)]) + entry[1:]
        stripped = codec.with_profiles(stripped, profiles)
    return stripped, dropped


_AISLES = frozenset()


def _with_aisles(aisles):
    global _AISLES
    _AISLES = aisles


def _strip_pack(path):
    """Strip one pack in place; the rows and the frames dropped."""
    data = path.read_bytes()
    count = struct.unpack_from("<I", data, 4)[0]
    decoder, encoder = zstandard.ZstdDecompressor(), zstandard.ZstdCompressor(level=7)
    offset, frames, dropped = 8 + 4 * count, [], 0
    for size in struct.unpack_from(f"<{count}I", data, 8):
        frame = data[offset : offset + size]
        offset += size
        raw, gone = strip_frame(decoder.decompress(frame[32:]), _AISLES)
        dropped += gone
        if raw is None:
            continue
        # The frame's bounds still hold what is left of it.
        frames.append(frame[:32] + encoder.compress(raw) if gone else frame)
    if dropped:
        if not frames:
            raise ValueError(f"{path.name} holds nothing but parking aisles")
        header = struct.pack(f"<4sI{len(frames)}I", b"TRD1", len(frames), *map(len, frames))
        # A new file: a checkout may share its packs with another by hard links.
        fresh = path.with_suffix(".part")
        fresh.write_bytes(header + b"".join(frames))
        fresh.replace(path)
    return dropped, count - len(frames)


@traced
def strip(aisles, packs):
    paths = sorted(packs.glob("*.rds"), key=lambda p: int(p.stem))
    with ProcessPoolExecutor(initializer=_with_aisles, initargs=(aisles,)) as pool:
        results = list(pool.map(_strip_pack, paths, chunksize=32))
    rows, frames = map(sum, zip(*results))
    return sum(1 for gone, _ in results if gone), rows, frames


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=("collect", "strip"))
    parser.add_argument("aisles", type=Path)
    parser.add_argument("packs", type=Path, nargs="?")
    args = parser.parse_args()
    if args.step == "collect":
        collect(args.aisles)
        return
    aisles = read_aisles(args.aisles)
    before = sum(p.stat().st_size for p in args.packs.glob("*.rds"))
    packs, rows, frames = strip(aisles, args.packs)
    after = sum(p.stat().st_size for p in args.packs.glob("*.rds"))
    audit = json.loads((DATA / "audit.json").read_bytes())
    audit["frames"] -= frames
    audit["parking_aisle_records_left_out"] = audit.get("parking_aisle_records_left_out", 0) + rows
    (DATA / "audit.json").write_text(json.dumps(audit, indent=2, sort_keys=True) + "\n")
    print(f"{len(aisles):,} aisles: {rows:,} records and {frames:,} frames out of {packs:,} packs, {before:,} to {after:,} bytes")


if __name__ == "__main__":
    main()
