# /// script
# requires-python = ">=3.11"
# dependencies = ["osmium==4.4.0", "shapely==2.2.0", "numpy==2.5.5", "zstandard==0.25.0"]
# ///
"""Bake dated roads into spatially and temporally indexed, independently compressed frames."""

import argparse
import gzip
import hashlib
import json
import math
import sqlite3
import struct
import tempfile
from collections import Counter, defaultdict
from pathlib import Path

import osmium
import zstandard
from bake_ohm_buildings import PROJECT, SHA256, SNAPSHOT, _dates, _encode
from ohm_testbeds import historical_extract
from timefly_bake.log import traced

DATA = PROJECT / "data/roads/historical"
ASSETS = PROJECT / "crates/timefly/assets/historical-roads"
LIFE = ("abandoned", "demolished", "razed", "disused", "removed", "destroyed")
FILTERS = [
    "w/highway",
    *["w/" + k + ":highway" for k in LIFE],
    "r/route",
    "r/type=route",
    "wr/historic=road,trade_route",
]
ROUTES = {
    "road",
    "highway",
    "hiking",
    "foot",
    "bicycle",
    "cycling",
    "horse",
    "trade",
    "trade_route",
    "historic",
}
PATHS = {"path", "footway", "steps", "bridleway", "cycleway", "track", "trail"}
STREETS = set(
    "motorway trunk primary secondary tertiary residential unclassified living_street pedestrian road service busway corridor raceway".split()
)
STREETS.update(
    k + "_link" for k in ("motorway", "trunk", "primary", "secondary", "tertiary")
)
WIDTHS = {
    "motorway": 12,
    "trunk": 10,
    "primary": 9,
    "secondary": 8,
    "tertiary": 7,
    "service": 4,
    "track": 3,
    "footway": 1.6,
    "steps": 1.5,
    "path": 1.4,
    "cycleway": 2,
    "bridleway": 2,
}
PAVED = {"paved", "asphalt", "concrete", "concrete:plates", "concrete:lanes"}
STONE = {"cobblestone", "sett", "paving_stones", "unhewn_cobblestone", "stone", "brick"}
MEMBER_ROLES = {
    "",
    "forward",
    "backward",
    "north",
    "south",
    "east",
    "west",
    "main",
    "alternate",
    "alternative",
}


def _road_style(kind, tags):
    surface = tags.get("surface", "")
    width = WIDTHS.get(kind, 5 if kind.endswith("_link") else 6)
    try:
        measured = float(tags.get("width", "").removesuffix(" m"))
        if math.isfinite(measured) and 0 < measured <= 100:
            width = measured
    except ValueError:
        pass
    crossing = (
        2
        if tags.get("tunnel", "no") not in ("no", "")
        else 1
        if tags.get("bridge", "no") not in ("no", "")
        else 3
        if tags.get("ford", "no") not in ("no", "")
        else 0
    )
    tone = (
        1
        if surface in PAVED
        else 2
        if surface in STONE
        else 3
        if surface in {"gravel", "fine_gravel", "compacted"}
        else 4
        if surface
        else 0
    )
    uncertain = any(
        tags.get(k, "").lower()
        in {"yes", "approximate", "conjectural", "uncertain", "inferred"}
        for k in (
            "conjectural",
            "approximate",
            "certainty",
            "location:certainty",
            "accuracy",
        )
    )
    return [width, tone, crossing, int(uncertain), int(kind in PATHS)]


def _licence_ok(tags):
    value = tags.get("license", tags.get("licence", "CC0")).upper()
    return not any(s in value for s in ("-NC", "-ND", "NONCOMMERCIAL")) and any(
        s in value
        for s in (
            "CC0",
            "PUBLIC DOMAIN",
            "CC BY",
            "CC-BY",
            "ODBL",
            "DL-DE/BY",
            "DL-DE-BY",
            "DL-DE/",
            "DATENLIZENZ",
            "COPYRIGHT EXPIRED",
        )
    )


def _disjoint(spans):
    result = []
    for a, b in sorted(spans):
        if result and a <= result[-1][1]:
            result[-1][1] = max(result[-1][1], b)
        else:
            result.append([a, b])
    return result


@traced
def bundle_roads(frames, assets, data, *, extension="rds"):
    # Only the bundle envelopes belong in the startup index. Each streamed frame carries
    # its own spatial and temporal envelope before its independently compressed geometry.
    def morton(entry):
        bounds = entry[0]
        x = int((bounds[0] + bounds[2]) / 2e5) + 18000
        y = int((bounds[1] + bounds[3]) / 2e5) + 9000
        return sum(((x >> i & 1) | ((y >> i & 1) << 1)) << (2 * i) for i in range(16))

    frames.sort(key=morton)
    index = []
    for offset in range(0, len(frames), 32):
        group = frames[offset : offset + 32]
        bounds = list(zip(*(b for b, _ in group)))
        index.append(
            [
                min(bounds[0]),
                min(bounds[1]),
                max(bounds[2]),
                max(bounds[3]),
                min(bounds[4]),
                max(bounds[5]),
            ]
        )
        blobs = [struct.pack("<4i2d", *b) + raw for b, raw in group]
        header = (
            b"TRD1"
            + struct.pack("<I", len(blobs))
            + struct.pack(f"<{len(blobs)}I", *map(len, blobs))
        )
        (assets / f"{offset // 32}.{extension}").write_bytes(header + b"".join(blobs))
    (data / "index.json").write_bytes(_encode(index) + b"\n")
    for old in assets.glob(f"*.{extension}"):
        if int(old.stem) >= len(index):
            old.unlink()
    return len(frames)


class RoadWriter:
    def __init__(self, temp):
        self.db = sqlite3.connect(temp)
        self.db.execute("create table chunks(cell integer, data blob)")

    def line(self, ident, span, style, coords):
        # Bound the work of a streamed row and its geographic frame without losing a vertex.
        run = []
        for pt in coords:
            if run and pt == run[-1]:
                continue
            if len(run) >= 32 or (
                len(run) >= 2 and max(abs(pt[i] - run[0][i]) for i in (0, 1)) > 20000
            ):
                self.chunk(ident, span, style, run)
                run = [run[-1]]
            run.append(pt)
        if len(run) >= 2:
            self.chunk(ident, span, style, run)

    def chunk(self, ident, span, style, run):
        x, y = run[0]
        cell = (y // 500000 + 1800) * 7200 + x // 500000 + 3600
        self.db.execute(
            "insert into chunks values (?,?)",
            (cell, _encode([ident, *span, *style, run])),
        )

    def finish(self, assets, data, *, encode=_encode):
        assets.mkdir(parents=True, exist_ok=True)
        data.mkdir(parents=True, exist_ok=True)
        index, packed, rows = [], [], []
        compressor = zstandard.ZstdCompressor(level=7)

        def flush():
            xs, ys = zip(*(p for r in rows for p in r[-1]))
            index.append(
                [
                    min(xs),
                    min(ys),
                    max(xs),
                    max(ys),
                    min(r[1] for r in rows),
                    max(r[2] for r in rows),
                ]
            )
            packed.append((index.pop(), compressor.compress(encode(rows))))
            rows.clear()

        prev = None
        for cell, raw in self.db.execute(
            "select cell,data from chunks order by cell,rowid"
        ):
            if rows and (prev != cell or len(rows) >= 128):
                flush()
            rows.append(json.loads(raw))
            prev = cell
        if rows:
            flush()
        self.db.close()
        return bundle_roads(packed, assets, data)


def _highway(tags):
    return (
        tags.get("highway")
        or next((tags[k + ":highway"] for k in LIFE if k + ":highway" in tags), None)
        or ("road" if tags.get("historic") in ("road", "trade_route") else None)
    )


@traced
def bake(planet, temp):
    with planet.open("rb") as f:
        if hashlib.file_digest(f, "sha256").hexdigest() != SHA256:
            raise ValueError("OHM snapshot SHA-256 mismatch")
    subset = temp / "ways.pbf"
    historical_extract(planet, FILTERS, subset)
    DATA.mkdir(parents=True, exist_ok=True)
    relations = {}
    parents = defaultdict(list)
    for r in osmium.FileProcessor(subset, osmium.osm.RELATION):
        t = dict(r.tags)
        if t.get("route") in ROUTES or t.get("historic") == "trade_route":
            relations[r.id] = (
                t,
                [
                    (m.type, m.ref)
                    for m in r.members
                    if m.role in MEMBER_ROLES and m.type in ("w", "r")
                ],
            )

    def ways(rid, seen):
        if rid in seen or rid not in relations:
            return
        for typ, ref in relations[rid][1]:
            if typ == "w":
                yield ref
            else:
                yield from ways(ref, seen | {rid})

    for rid in relations:
        for wid in set(ways(rid, set())):
            parents[wid].append(rid)
    writer = RoadWriter(temp / "out.sqlite")
    counts = Counter()
    reasons = Counter()
    used = set()
    with (
        (DATA / "sources.jsonl.gz").open("wb") as dest,
        gzip.GzipFile(fileobj=dest, filename="", mode="wb", mtime=0) as ledger,
    ):

        def record(key, status, reason, t, rels=()):
            counts[status] += 1
            if status == "skipped":
                reasons[reason] += 1
            ledger.write(_encode([key, status, reason, t, rels]) + b"\n")

        for w in osmium.FileProcessor(subset).with_locations():
            if not w.is_way():
                continue
            t = dict(w.tags)
            kind = _highway(t)
            rels = parents.get(w.id, [])
            if not kind and not rels:
                continue
            key = f"w{w.id}"
            reason = None
            routes = [relations[i][0] for i in rels if _licence_ok(relations[i][0])]
            if not kind and routes:
                kind = (
                    "path"
                    if routes[0].get("route") in ("foot", "hiking", "horse")
                    else "road"
                )
            if kind in ("construction", "proposed") or kind not in PATHS | STREETS:
                reason = "unsupported-highway"
            elif t.get("area") == "yes":
                reason = "area"
            elif not _licence_ok(t) or (rels and not routes and not _highway(t)):
                reason = "unresolved-licence"
            direct = _dates(t)
            spans = [] if isinstance(direct, str) else [direct]
            if not spans and routes:
                for parent in routes:
                    merged = parent | t
                    span = _dates(merged)
                    if not isinstance(span, str):
                        spans.append(span)
            if not spans:
                reason = reason or direct
            if any(k + ":highway" in t for k in LIFE) and not (
                t.get("end_date") or t.get("end_date:edtf") or t.get("demolished:date")
            ):
                reason = "missing-removal-date"
            if reason:
                record(key, "skipped", reason, t, rels)
                continue
            coords = []
            valid = True
            for node in w.nodes:
                if not node.location.valid():
                    valid = False
                    break
                pt = [node.location.x, node.location.y]
                if not coords or pt != coords[-1]:
                    coords.append(pt)
            if not valid or len(coords) < 2:
                record(key, "skipped", "incomplete-geometry", t, rels)
                continue
            style = _road_style(kind, t)
            for span in _disjoint(spans):
                writer.line(w.id, span, style, coords)
            used.update(i for i in rels if _licence_ok(relations[i][0]))
            record(key, "included", "way", t, rels)
        for rid, (tags, _) in relations.items():
            record(
                f"r{rid}",
                "merged" if rid in used else "skipped",
                "member-geometry" if rid in used else "no-eligible-member",
                tags,
            )
    frames = writer.finish(ASSETS, DATA)
    stats = dict(
        snapshot=SNAPSHOT,
        sha256=SHA256,
        records=dict(counts),
        skipped=dict(reasons),
        frames=frames,
        packs=(frames + 31) // 32,
    )
    (DATA / "audit.json").write_text(json.dumps(stats, indent=2, sort_keys=True) + "\n")
    print(stats)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("planet", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as temp:
        bake(args.planet, Path(temp))
