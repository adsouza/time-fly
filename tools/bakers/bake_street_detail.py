# /// script
# requires-python = ">=3.12"
# dependencies = ["requests>=2.32", "shapely==2.2.0", "pyshp==2.3.1", "zstandard==0.25.0"]
# ///
"""Street detail for the present-day street packs: traffic signals, marked crossings and bus
stops, and the sidewalks and cycle lanes tagged on the streets. The game draws them at the
Present stop within a few hundred metres of the camera (`crates/timefly_core/src/settlement/city/
street_detail.rs`). They stream with the street packs (Tony, 2026-12-18): `modern-streets/N.sds`
holds the detail of the streets in `modern-roads/N.rds`.

The source is OpenStreetMap through the Overpass API: one query per zoom-11 block of the
street packs' zoom-14 tiles (`data/roads/modern/tiles.json`), cached as compact JSON lines
(`fetch`). Nodes outside the street tiles are dropped; ways are kept by id, since the street
packs carry each street's OSM way id (their row ids are `way id × 10 + 2`).
Pedestrian and living streets count as tagged with no sidewalks unless mapped with them; a
cache from before the query took them in gets them from `fetch --shared` (`*.shared.jsonl.gz`).

Each row also carries the local street style of the country it lies in (Natural Earth 1:10m
admin-0 polygons): the side traffic keeps to, the signal heads' mounting (mast arms in North
America, horizontal heads in Japan, posts elsewhere) and the colour of cycle lanes (red in the
Netherlands and Belgium).

A street detail pack is a `TRD1` pack (`crates/timefly_settlement/src/survey.rs`) of one frame
whose 32-byte bounds span its street pack's frames. Its Zstandard payload is `MS1`, the `u32`
counts of its side and furniture rows, then the rows (little-endian): the sides of the ways its
street pack draws, sorted by way id, then furniture within its bounds. Each piece of furniture
lies in exactly one pack, the one with the smallest bounds that hold it, so a tile reading every
pack that covers it reads each piece once.

* furniture, 11 bytes: `i32` latitude and `i32` longitude (1e-7
  degree), `u8` kind (1 signal, 2 crossing, 3 bus stop), `u8` detail (signal: bits 0-1 the
  way's direction it faces, 1 forward, 2 backward; bit 2 a pedestrian crossing's signal.
  Crossing: bits 0-1 markings, 1 zebra, 2 lines; bit 4 signalled. Bus stop: bit 0 a shelter,
  bit 1 a bench), `u8` style.
* sides, 10 bytes: `u64` OSM way id, `u16` sides (bits 0-1 sidewalk
  left, 2-3 sidewalk right: 1 yes, 2 none, 3 mapped separately; bits 4-6 cycleway left, 7-9
  cycleway right: 1 lane, 2 track, 3 shared lane, 4 shared bus lane, 5 mapped separately;
  bits 10-11 one-way, 1 forward, 2 backward; bits 12-14 a one-way street's untagged-side
  cycleway, on the side traffic keeps to, bit 15 set when it runs against the traffic).
* style (furniture): bit 0 traffic keeps left; bits 1-2 signals, 0 posts, 1 mast arms, 2 horizontal heads;
  bits 3-4 cycle lanes, 0 asphalt, 1 red.

    uv run --script tools/bakers/bake_street_detail.py fetch CACHE_DIR [--endpoint URL] [--jobs N] [--shard K/N] [--shared]
    uv run --script tools/bakers/bake_street_detail.py bake ASSETS NE_ADMIN0_ZIP CACHE_DIR [CACHE_DIR ...]

`bake` reads the street packs in `ASSETS/modern-roads` and writes `ASSETS/modern-streets`; any
number of caches in the fetch's line format are merged (an Overpass fetch, a Geofabrik one).

The map data is © OpenStreetMap contributors (ODbL 1.0).
"""

import argparse
import os
from concurrent.futures import ThreadPoolExecutor
import gzip
import io
import json
import math
from pathlib import Path
import struct
import sys
import time
import zipfile

# The checkout (a copy of the script run elsewhere names it in TIMEFLY_ROOT).
ROOT = Path(os.environ.get("TIMEFLY_ROOT") or Path(__file__).resolve().parents[2])
sys.path.insert(0, str(ROOT / "tools/bake"))
from timefly_bake.log import traced  # noqa: E402

ENDPOINT = "https://overpass-api.de/api/interpreter"
USER_AGENT = "timefly-street-bake/1.0 (offline map bake for a game)"
PASSES = 4
FURNITURE = struct.Struct("<iiBBB")
SIDES = struct.Struct("<QH")

# Overpass admits a query by the time and memory it declares: with a 1 GiB `maxsize` a busy
# server never admitted these; at the defaults a dense block that runs out returns an error
# remark and is split into quarters.
QUERY = """[out:json][timeout:180][bbox:{s:.6f},{w:.6f},{n:.6f},{e:.6f}];
(node[highway~"^(traffic_signals|crossing|bus_stop)$"];
 node[public_transport=platform][bus=yes];);
out qt;
(way[highway][~"^(sidewalk|cycleway|footway|oneway|busway|lanes)(:.*)?$"~"."];
 way[highway~"^(pedestrian|living_street)$"];);
out tags qt;
"""
# Pedestrian and living streets alone, for blocks fetched before the query took them in.
SHARED_QUERY = """[out:json][timeout:180][bbox:{s:.6f},{w:.6f},{n:.6f},{e:.6f}];
way[highway~"^(pedestrian|living_street)$"];
out tags qt;
"""
SHARED_SUFFIX = ".shared"
NODE_KEYS = (
    "highway", "public_transport", "bus", "shelter", "bench", "covered", "crossing",
    "crossing:markings", "crossing:signals", "crossing_ref", "traffic_signals",
    "traffic_signals:direction", "direction", "button_operated", "physically_present",
)
WAY_PREFIX = ("sidewalk", "cycleway", "oneway", "busway", "footway", "highway", "lanes")

LEFT_HAND = set(
    "GB IE IM JE GG MT CY JP IN PK BD LK NP BT AU NZ ZA ID MY SG TH HK MO BN TL KE TZ UG ZM ZW "
    "MZ BW NA MW LS SZ MU SC JM TT BS BB GY SR FJ PG SB WS TO".split()
)
MAST_ARMS = {"US", "CA", "MX", "PR"}
HORIZONTAL = {"JP"}
RED_LANES = {"NL", "BE"}


@traced
def tiles():
    return [(x, y) for x, y, _ in json.loads((ROOT / "data/roads/modern/tiles.json").read_bytes())]


@traced
def tile_of(lat, lon):
    return int((lon + 180) / 360 * 16384), int(
        (1 - math.asinh(math.tan(math.radians(lat))) / math.pi) / 2 * 16384
    )


@traced
def blocks():
    """The zoom-11 blocks of the street tiles: `((bx, by), (s, w, n, e))` over their tiles."""

    def lon(x):
        return x / 16384 * 360 - 180

    def lat(y):
        return math.degrees(math.atan(math.sinh(math.pi * (1 - 2 * y / 16384))))

    grouped = {}
    for x, y in tiles():
        grouped.setdefault((x >> 3, y >> 3), []).append((x, y))
    for key, ts in sorted(grouped.items()):
        xs = [t[0] for t in ts]
        ys = [t[1] for t in ts]
        yield key, (lat(max(ys) + 1), lon(min(xs)), lat(min(ys)), lon(max(xs) + 1))


@traced
def compact(elements):
    """One JSON line per element, keeping only the tags the bake reads."""
    lines = []
    for el in elements:
        tags = el.get("tags", {})
        if el["type"] == "node":
            keep = {k: v for k, v in tags.items() if k in NODE_KEYS}
            lines.append(json.dumps(["n", el["id"], el["lat"], el["lon"], keep], separators=(",", ":")))
        elif el["type"] == "way":
            keep = {k: v for k, v in tags.items() if k.startswith(WAY_PREFIX) and len(k) <= 40}
            lines.append(json.dumps(["w", el["id"], keep], separators=(",", ":")))
    return gzip.compress(("\n".join(lines) + "\n").encode(), 6)


@traced
def fetch(cache, endpoint, jobs, shard=(0, 1), shared=False):
    import requests

    session = requests.Session()
    session.headers["User-Agent"] = USER_AGENT
    cache.mkdir(parents=True, exist_ok=True)

    def query(bb, depth=0):
        q = (SHARED_QUERY if shared else QUERY).format(s=bb[0], w=bb[1], n=bb[2], e=bb[3])
        for attempt in range(3 if depth < 3 else 8):
            try:
                r = session.post(endpoint, data={"data": q}, timeout=400)
                if r.status_code == 200 and r.content.lstrip().startswith(b"{"):
                    d = r.json()
                    if "error" in d.get("remark", "").lower():
                        raise RuntimeError(d["remark"][:200])
                    return d["elements"]
                msg = f"{r.status_code} {r.content[:120]!r}"
            except Exception as ex:
                msg = repr(ex)[:200]
            print("retry", bb, depth, attempt, msg, flush=True)
            time.sleep(20 * (attempt + 1))
        if depth >= 3:
            raise RuntimeError(f"gave up on {bb}")
        s, w, n, e = bb
        m, c = (s + n) / 2, (w + e) / 2
        seen, out = set(), []
        for sub in ((s, w, m, c), (s, c, m, e), (m, w, n, c), (m, c, n, e)):
            for el in query(sub, depth + 1):
                if (el["type"], el["id"]) not in seen:
                    seen.add((el["type"], el["id"]))
                    out.append(el)
        return out

    def one(job):
        (bx, by), bb = job
        out = cache / f"{bx}_{by}{SHARED_SUFFIX if shared else ''}.jsonl.gz"
        try:
            elements = query(bb)
        except RuntimeError as ex:
            print("skipped", bx, by, ex, flush=True)
            return None
        tmp = out.with_suffix(".tmp")
        tmp.write_bytes(compact(elements))
        tmp.replace(out)
        print("block", bx, by, len(elements), flush=True)
        return len(elements)

    suffix = SHARED_SUFFIX if shared else ""
    todo = [b for b in blocks() if not (cache / f"{b[0][0]}_{b[0][1]}{suffix}.jsonl.gz").exists()]
    # The surveyed cities' centres first, so a partial fetch covers where people fly most.
    first = set()
    metros = json.loads((ROOT / "docs/testing/metros/approaches.json").read_bytes())
    for metro in metros:
        for centre in metro["centres"]:
            for probe in ("core", "target"):
                x, y = tile_of(*centre[probe])
                first.add((x >> 3, y >> 3))
    todo.sort(key=lambda b: (b[0] not in first, b[0]))
    # Several fetches (one per Overpass server) can share a cache, each taking every n-th block.
    todo = todo[shard[0] :: shard[1]]
    # A block the server keeps refusing is skipped and tried again in a later pass, so one bad
    # block never ends an unattended run; the run stops once a pass adds nothing.
    for attempt in range(PASSES):
        print(len(todo), "blocks to fetch, pass", attempt + 1, flush=True)
        with ThreadPoolExecutor(jobs) as pool:
            counts = list(pool.map(one, todo))
        failed = [job for job, n in zip(todo, counts) if n is None]
        if not failed or len(failed) == len(todo):
            break
        todo = failed
        time.sleep(600)
    print(len(failed), "blocks left unfetched", flush=True)


@traced
def is_yes(value):
    return value in ("yes", "true", "1")


@traced
def signal_detail(tags):
    direction = tags.get("traffic_signals:direction", tags.get("direction", ""))
    detail = {"forward": 1, "backward": 2}.get(direction, 0)
    if tags.get("crossing") == "traffic_signals" or tags.get("traffic_signals") == "crossing":
        detail |= 4
    return detail


@traced
def crossing_detail(tags):
    """A crossing's markings and signals, or `None` for an unmarked one."""
    markings = tags.get("crossing:markings", "")
    kind = tags.get("crossing", "")
    if markings in ("zebra", "zebra:double", "zebra:bicolour", "zebra:paired") or tags.get("crossing_ref") == "zebra" or kind == "zebra":
        marks = 1
    elif markings in ("lines", "ladder", "ladder:skewed", "ladder:paired", "dashes", "dots", "yes", "surface", "pictograms"):
        marks = 2
    elif markings == "no" or kind in ("unmarked", "no", "informal"):
        return None
    elif kind in ("marked", "uncontrolled", "traffic_signals"):
        marks = 2
    else:
        return None
    signals = kind == "traffic_signals" or is_yes(tags.get("crossing:signals", ""))
    return marks | (16 if signals else 0)


@traced
def stop_detail(tags):
    if tags.get("physically_present") == "no":
        return None
    shelter = is_yes(tags.get("shelter", "")) or is_yes(tags.get("covered", ""))
    return int(shelter) | (2 if is_yes(tags.get("bench", "")) else 0)


SIDEWALK = {"yes": 1, "both": 1, "no": 2, "none": 2, "separate": 3}
CYCLE = {"lane": 1, "opposite_lane": 1, "track": 2, "opposite_track": 2, "shared_lane": 3,
         "share_busway": 4, "opposite_share_busway": 4, "shared_busway": 4, "separate": 5}


@traced
def sides(tags):
    """A way's sides word (module docs), or 0 when nothing is tagged."""
    left = right = 0
    base = tags.get("sidewalk", "")
    if base in ("both", "yes"):
        left = right = 1
    elif base == "left":
        left, right = 1, 2
    elif base == "right":
        left, right = 2, 1
    elif base in SIDEWALK:
        left = right = SIDEWALK[base]
    both = SIDEWALK.get(tags.get("sidewalk:both", ""), 0)
    left = SIDEWALK.get(tags.get("sidewalk:left", ""), both or left)
    right = SIDEWALK.get(tags.get("sidewalk:right", ""), both or right)
    if not (left or right) and tags.get("highway") in ("pedestrian", "living_street"):
        # A street shared by everyone on foot has no kerbs unless mapped with them.
        left = right = 2

    oneway = {"yes": 1, "true": 1, "1": 1, "-1": 2, "reverse": 2}.get(tags.get("oneway", ""), 0)
    cl = cr = kept = 0
    base = tags.get("cycleway", "")
    if base in CYCLE:
        kind = CYCLE[base]
        if base.startswith("opposite") or oneway:
            # On a one-way street the lane's side depends on the side traffic keeps to,
            # which the game reads from the row's place: bits 12-14 hold the lane, bit 15
            # whether it runs against the traffic.
            kept = kind | (8 if base.startswith("opposite") else 0)
        else:
            cl = cr = kind
    both = CYCLE.get(tags.get("cycleway:both", ""), 0)
    cl = CYCLE.get(tags.get("cycleway:left", ""), both or cl)
    cr = CYCLE.get(tags.get("cycleway:right", ""), both or cr)
    if cl or cr:
        kept = 0
    return left | right << 2 | cl << 4 | cr << 7 | oneway << 10 | kept << 12


class Styles:
    """Each point's country style (module docs), from Natural Earth's admin-0 polygons."""

    def __init__(self, zip_path):
        import shapefile
        import shapely
        from shapely.geometry import shape

        with zipfile.ZipFile(zip_path) as z:
            name = next(n[:-4] for n in z.namelist() if n.endswith(".shp"))
            reader = shapefile.Reader(
                shp=io.BytesIO(z.read(name + ".shp")),
                dbf=io.BytesIO(z.read(name + ".dbf")),
                shx=io.BytesIO(z.read(name + ".shx")),
            )
            fields = [f[0] for f in reader.fields[1:]]
            self.geoms, self.codes = [], []
            for rec in reader.iterShapeRecords():
                row = dict(zip(fields, rec.record))
                code = row.get("ISO_A2_EH") or row.get("ISO_A2")
                if code in (None, "", "-99"):
                    code = row.get("WB_A2", "")
                self.geoms.append(shape(rec.shape.__geo_interface__))
                self.codes.append(code)
        self.tree = shapely.STRtree(self.geoms)
        self.cache = {}

    def code(self, lat, lon):
        import shapely

        key = (round(lat, 2), round(lon, 2))
        if key not in self.cache:
            point = shapely.Point(lon, lat)
            hits = [i for i in self.tree.query(point) if self.geoms[i].covers(point)]
            if not hits:
                near = self.tree.nearest(point)
                hits = [near] if near is not None else []
            self.cache[key] = self.codes[hits[0]] if hits else ""
        return self.cache[key]

    def style(self, lat, lon):
        code = self.code(lat, lon)
        return (
            int(code in LEFT_HAND)
            | (1 if code in MAST_ARMS else 2 if code in HORIZONTAL else 0) << 1
            | int(code in RED_LANES) << 3
        )


FRAME_BOUNDS = struct.Struct("<4i2d")
# Furniture finds the frames whose bounds may hold it in cells of this many 1e-7 degrees.
CELL = 100_000


def _road_frames(pack):
    """The frames of a `TRD1` street pack: each one's 32 bounds bytes, its bounds and payload."""
    if pack[:4] != b"TRD1":
        raise ValueError("not a street pack")
    count = struct.unpack_from("<I", pack, 4)[0]
    offset = 8 + 4 * count
    for size in struct.unpack_from(f"<{count}I", pack, 8):
        head = pack[offset : offset + FRAME_BOUNDS.size]
        yield head, FRAME_BOUNDS.unpack(head), pack[offset + FRAME_BOUNDS.size : offset + size]
        offset += size


def _row_ids(payload, inflate):
    """The row ids of a street frame (its MR1 or MR2 header table alone)."""
    sys.path.insert(0, str(ROOT / "packaging"))
    import modern_road_codec as codec

    data, _ = codec.split_profiles(inflate(payload))
    n = data[3]
    return [r[0] for r in codec._records(data[4 : 4 + n * codec.HEADER.size], codec.HEADER)]


def _read_caches(caches):
    nodes, ways = {}, {}
    for cache in caches:
        for path in sorted(cache.glob("*.jsonl.gz")):
            # A block with nothing mapped (sea, mountains) is cached as one empty line.
            for line in filter(None, gzip.decompress(path.read_bytes()).splitlines()):
                el = json.loads(line)
                if el[0] == "n":
                    nodes[el[1]] = el[2:]
                else:
                    # Merge, so a pedestrian-only pass (or another source) keeps a way's other tags.
                    ways.setdefault(el[1], {}).update(el[2])
    return nodes, ways


def _furniture_rows(nodes, styles):
    covered = set(tiles())
    furniture, counts = [], {}
    for lat, lon, tags in nodes.values():
        if tile_of(lat, lon) not in covered:
            continue
        hw = tags.get("highway", "")
        if hw == "traffic_signals":
            if tags.get("traffic_signals") in ("emergency", "ramp_meter", "level_crossing"):
                continue
            kind, detail = 1, signal_detail(tags)
        elif hw == "crossing" or ("crossing" in tags and hw != "bus_stop"):
            kind, detail = 2, crossing_detail(tags)
        elif hw == "bus_stop" or (tags.get("public_transport") == "platform" and tags.get("bus") == "yes"):
            kind, detail = 3, stop_detail(tags)
        else:
            continue
        if detail is None:
            continue
        counts[kind] = counts.get(kind, 0) + 1
        furniture.append((round(lat * 1e7), round(lon * 1e7), kind, detail, styles.style(lat, lon)))
    furniture.sort()
    return furniture, counts


@traced
def bake(assets, ne_zip, caches):
    import zstandard

    nodes, ways = _read_caches(caches)
    words = {way: w for way, tags in ways.items() if tags.get("highway") and (w := sides(tags))}
    furniture, counts = _furniture_rows(nodes, Styles(ne_zip))
    roads = sorted((assets / "modern-roads").glob("*.rds"), key=lambda p: int(p.stem))
    inflate = zstandard.ZstdDecompressor().decompress
    # A pack's bounds span its frames'.
    # A pack's bounds span its frames'. Each piece goes to the pack of the smallest frame that
    # holds it.
    spans, cells = [], {}
    for k, path in enumerate(roads):
        bounds = [b for _, b, _ in _road_frames(path.read_bytes())]
        w, s_, e, n, start, end = zip(*bounds)
        spans.append((min(w), min(s_), max(e), max(n), min(start), max(end)))
        for frame in bounds:
            for cx in range(frame[0] // CELL, frame[2] // CELL + 1):
                for cy in range(frame[1] // CELL, frame[3] // CELL + 1):
                    cells.setdefault((cx, cy), []).append((k, frame))
    held = {}
    for lat, lon, *rest in furniture:
        best = None
        for k, (w, s_, e, n, _, _) in cells.get((lon // CELL, lat // CELL), ()):
            if w <= lon <= e and s_ <= lat <= n:
                key = ((e - w) * (n - s_), k)
                best = key if best is None or key < best else best
        if best:
            held.setdefault(best[1], []).append((lat, lon, *rest))
    out = assets / "modern-streets"
    out.mkdir(parents=True, exist_ok=True)
    zstd = zstandard.ZstdCompressor(level=19)
    totals = [0, 0, 0]
    for k, path in enumerate(roads):
        frames = _road_frames(path.read_bytes())
        ids = {i for _, _, payload in frames for i in _row_ids(payload, inflate)}
        ways_here = sorted({i // 10 for i in ids if i % 10 == 2})
        side_rows = [(way, words[way]) for way in ways_here if way in words]
        pieces = held.get(k, [])
        raw = (
            b"MS1"
            + struct.pack("<II", len(side_rows), len(pieces))
            + b"".join(SIDES.pack(*r) for r in side_rows)
            + b"".join(FURNITURE.pack(*r) for r in pieces)
        )
        body = FRAME_BOUNDS.pack(*spans[k]) + zstd.compress(raw)
        pack = b"TRD1" + struct.pack("<II", 1, len(body)) + body
        (out / f"{path.stem}.sds").write_bytes(pack)
        totals[0] += len(side_rows)
        totals[1] += len(pieces)
        totals[2] += len(pack)
    dropped = len(furniture) - sum(map(len, held.values()))
    print(
        f"furniture {totals[1]} {counts} (outside every street frame: {dropped}), "
        f"sides {totals[0]} of {len(words)} tagged ways, {len(roads)} packs, {totals[2]:,} bytes"
    )


@traced
def main():
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="cmd", required=True)
    f = sub.add_parser("fetch")
    f.add_argument("cache", type=Path)
    f.add_argument("--endpoint", default=ENDPOINT)
    f.add_argument("--jobs", type=int, default=2)
    f.add_argument("--shard", default="0/1", help="K/N: fetch every N-th block from the K-th")
    f.add_argument("--shared", action="store_true", help="only pedestrian and living streets")
    b = sub.add_parser("bake")
    b.add_argument("assets", type=Path)
    b.add_argument("ne_zip", type=Path)
    b.add_argument("caches", type=Path, nargs="+")
    a = ap.parse_args()
    if a.cmd == "fetch":
        k, n = map(int, a.shard.split("/"))
        fetch(a.cache, a.endpoint, a.jobs, (k, n), a.shared)
    else:
        bake(a.assets, a.ne_zip, a.caches)


if __name__ == "__main__":
    main()
