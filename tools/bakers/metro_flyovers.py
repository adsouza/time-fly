"""Carry freeway profiles across source tiles, streaming frames and split ways."""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import hashlib
import heapq
import math
import struct
from collections import Counter, defaultdict

import zstandard

import modern_road_codec as codec


def _deck_level(key, level):
    # In z14 tiles 13720–13721/6698 the two highest trunk decks use
    # sparse OSM layers above the local 1–5. Keep their ordering within
    # MR2's three bits. Reject unreviewed out-of-range layers as before.
    return {(12904560672, 8): 6, (12904560612, 11): 7}.get((key, level), level)


def _tags(directory, pins):
    from mapbox_vector_tile.Mapbox import vector_tile_pb2

    tags = {}
    for x, y, digest in pins:
        raw = (directory / f"{x}-{y}.pbf").read_bytes()
        if hashlib.sha256(raw).hexdigest() != digest:
            raise ValueError("pinned transportation tile digest mismatch")
        for layer in vector_tile_pb2.tile.FromString(raw).layers:
            if layer.name != "transportation":
                continue
            values = [v.ListFields()[0][1] for v in layer.values]
            for f in layer.features:
                props = {
                    layer.keys[k]: values[v] for k, v in zip(f.tags[::2], f.tags[1::2])
                }
                kind = props.get("class")
                if kind not in ("motorway", "trunk") and not props.get("expressway"):
                    continue
                if props.get("brunnel") in ("tunnel", "ford") or not f.id:
                    continue
                level = max(0, props.get("layer", 0))
                if props.get("brunnel") == "bridge":
                    level = max(1, level)
                level = _deck_level(f.id, level)
                motorway = kind == "motorway" or bool(props.get("expressway"))
                flags = (
                    level
                    | (8 if motorway else 0)
                    | (16 if props.get("ramp") else 0)
                    | (32 if not props.get("oneway") else 0)
                )
                if level > 7 or tags.setdefault(f.id, flags) != flags:
                    raise ValueError(f"ambiguous freeway level for {f.id}")
    return tags


def _metres(a, b):
    dx = (b[0] - a[0]) * math.cos(math.radians(a[1] * 1e-7))
    return math.hypot(dx, b[1] - a[1]) * 0.0111195


@traced
def grades(ways):
    """Spread each deck's clearance along connected approaches at up to 8%.

    Work on the whole network before streaming. Crossings between segments
    are not junctions. Only coincident mapped vertices carry a grade onward.
    """
    graph = defaultdict(list)
    lifts = {}
    for level, points in ways:
        for p in points:
            if level:
                lifts[p] = max(lifts.get(p, 0), level * 6.4)
        for a, b in zip(points, points[1:]):
            drop = _metres(a, b) * 0.08
            graph[a].append((b, drop))
            graph[b].append((a, drop))

    queue = [(-lift, p) for p, lift in lifts.items()]
    heapq.heapify(queue)
    while queue:
        negative, a = heapq.heappop(queue)
        if -negative < lifts[a]:
            continue
        for b, drop in graph[a]:
            lift = -negative - drop
            if lift > lifts.get(b, 0):
                lifts[b] = lift
                heapq.heappush(queue, (-lift, b))
    return {p: round(h * 5) for p, h in lifts.items()}


@traced
def end_cuts(ways):
    """Shared mitres for bends split between two rows, including tile seams.

    Encode the shift along each tangent as a fraction of the half-width.
    At forks there is no unique continuation. Keep the ends square there.
    """
    links = defaultdict(set)
    for points in ways:
        for a, b in zip(points, points[1:]):
            links[a].add(b)
            links[b].add(a)
    cuts = {}
    for p, neighbours in links.items():
        if len(neighbours) != 2:
            continue
        a, b = sorted(neighbours)
        scale = math.cos(math.radians(p[1] * 1e-7))
        x, z = (a[0] - p[0]) * scale, p[1] - a[1]
        u, v = (b[0] - p[0]) * scale, p[1] - b[1]
        norm = math.hypot(x, z) * math.hypot(u, v)
        denom = norm - x * u - z * v
        if denom <= norm * 0.5:
            continue
        shift = round(64 * (x * v - z * u) / denom)
        if shift:
            cuts[p, a] = shift
            cuts[p, b] = -shift
    return cuts


def _frames(path):
    pack = path.read_bytes()
    magic, n = struct.unpack_from("<4sI", pack)
    if magic != b"TRD1" or not 1 <= n <= 32:
        raise ValueError("invalid road bundle")
    offset = 8 + 4 * n
    for size in struct.unpack_from(f"<{n}I", pack, 8):
        frame = pack[offset : offset + size]
        yield frame[:32], frame[32:]
        offset += size
    if offset != len(pack):
        raise ValueError("invalid road bundle size")


@traced
def enrich(directory, assets, pins):
    """Append sparse profiles to the exact MR1 road rows, leaving other frames alone."""
    tags = _tags(directory, pins)
    decoder = zstandard.ZstdDecompressor()
    encoder = zstandard.ZstdCompressor(level=7)
    profiles = {}
    counts = Counter()
    for path in sorted(assets.glob("*.rds")):
        for j, (_, compressed) in enumerate(_frames(path)):
            raw = decoder.decompress(compressed)
            # Read only the ID planes until we encounter a freeway.
            body, _ = codec.split_profiles(raw)
            ids = codec._records(body[4 : 4 + body[3] * 8], struct.Struct("<Q"))
            if not any(key in tags for (key,) in ids) and raw.startswith(codec.MAGIC):
                continue
            entries = {}
            for i, row in enumerate(codec.decode(body)):
                if row[0] in tags and row[5] in (0, 1) and not row[7]:
                    flags = tags[row[0]]
                    entries[i] = (flags, list(map(tuple, row[-1])))
                    counts[flags & 7] += 1
            profiles[path, j] = entries

    heights = grades(
        (flags & 7, points)
        for entries in profiles.values()
        for flags, points in entries.values()
    )
    cuts = end_cuts(
        points for entries in profiles.values() for _, points in entries.values()
    )
    for path in sorted({p for p, _ in profiles}):
        frames = []
        for j, (bounds, compressed) in enumerate(_frames(path)):
            if (path, j) in profiles:
                body, _ = codec.split_profiles(decoder.decompress(compressed))
                extra = bytearray()
                for i, (flags, points) in profiles[path, j].items():
                    lifts = bytes(heights.get(p, 0) for p in points)
                    ends = (
                        cuts.get((points[0], points[1]), 0),
                        cuts.get((points[-1], points[-2]), 0),
                    )
                    extra.extend(
                        [
                            i | (128 if any(lifts) else 0),
                            flags | (64 if any(ends) else 0),
                        ]
                    )
                    if any(ends):
                        extra.extend(struct.pack("bb", *ends))
                    if any(lifts):
                        extra.extend(lifts)
                compressed = encoder.compress(codec.with_profiles(body, extra))
            frames.append(bounds + compressed)
        header = struct.pack(
            f"<4sI{len(frames)}I", b"TRD1", len(frames), *map(len, frames)
        )
        path.write_bytes(header + b"".join(frames))
    return dict(sorted(counts.items()))
