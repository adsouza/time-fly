# /// script
# requires-python = ">=3.11"
# dependencies = ["osmium==4.4.0", "shapely==2.2.0", "numpy==2.5.5", "zstandard==0.25.0"]
# ///
"""Bake dated land-cover polygons from the pinned worldwide OHM planet."""

import argparse
import hashlib
import json
import math
import shutil
import struct
import subprocess
import tempfile
from collections import Counter, defaultdict
from pathlib import Path

import osmium
import zstandard
from shapely.geometry import shape, mapping

from bake_ohm_buildings import PROJECT, SHA256, SNAPSHOT, _dates, _record
from bake_ohm_industry import _gzip, _licence_reason
from bake_ohm_settlements import _encode, _token
from bake_ohm_waterways import _date_line
from timefly_bake.log import configure, traced

DATA = PROJECT / "data/landuse/ohm"
# IDs are shared with landuse::survey and the terrain shader.
GROUPS = {
    "forest": "forest woodland wood trees",
    "crops": "farmland farm field allotments allotment orchard vineyard plantation plant_nursery greenhouse_horticulture",
    "open": "grass grassland pasture meadow village_green recreation_ground golf_course pitch flowerbed heath scrub",
    "managed": "park garden cemetery churchyard",
    "urban": "residential commercial industrial retail garages built_up urban brownfield construction farmyard",
}
IDS = {kind: i for i, kind in enumerate(GROUPS, 1)}
CLASSES = {v: k for k, vs in GROUPS.items() for v in vs.split()}
KEYS = ("landcover", "natural", "landuse", "leisure")
HISTORICAL = ("disused:landuse", "abandoned:landuse")
FILTERS = [
    "nwr/landuse",
    *["nwr/" + k for k in HISTORICAL],
    "nwr/natural=wood,grassland,heath,scrub",
    "nwr/landcover",
    "nwr/leisure=park,garden,golf_course,pitch,recreation_ground",
]
SCALE = 1_000_000


def _classify(t):
    for k in (*KEYS, *HISTORICAL):
        if kind := CLASSES.get(t.get(k)):
            return kind
    return None


def _interval(t):
    # A map's publication date establishes a single observation, not an unbounded start.
    tags = t.copy()
    # Repeated deep-past placeholders in this snapshot appear even on orchards.
    # A specific ancient observation (e.g. Pando, with a dated source) stays eligible.
    if tags.get("start_date") in {"-99998", "-271820", "-39999"} and not tags.get(
        "start_date:edtf"
    ):
        del tags["start_date"]
        if not any(
            tags.get(k)
            for k in ("source:date", "as_of_date", "survey:date", "survey_date")
        ):
            return "unsupported-early-start"
    reference = tags.pop("source:date", None) or tags.get("date:edtf")
    if reference:
        tags.setdefault("as_of_date", reference)
    if any(k in t for k in HISTORICAL) or any(
        t.get(k) == "yes" for k in ("disused", "abandoned")
    ):
        closed = t.get("disused:start_date") or t.get("abandoned:start_date")
        if closed and not tags.get("end_date"):
            tags["end_date"] = closed
        if not (tags.get("end_date") or tags.get("end_date:edtf")):
            return "unknown-closure"
    span = _dates(tags)
    if isinstance(span, str):
        return span
    for key in (
        "disused:start_date",
        "abandoned:start_date",
        "closure_date",
        "demolished:date",
    ):
        if tags.get(key):
            bounded = _dates(
                {"start_date": str(math.floor(span[0])), "end_date": tags[key]}
            )
            if isinstance(bounded, str):
                return bounded
            span = (span[0], min(span[1], bounded[1]))
    return span if span[0] < span[1] else "empty-or-reversed"


def _candidates(path):
    tags, members, member_tags = {}, {}, {}
    for o in osmium.FileProcessor(path).with_filter(osmium.filter.EmptyTagFilter()):
        t = dict(o.tags)
        key = _token(o.type_str(), o.id)
        if o.is_way() and any(
            k.split(":")[-1]
            in ("source", "attribution", "copyright", "license", "licence")
            or k.startswith("source:")
            for k in t
        ):
            member_tags[key] = t
        if not (
            _classify(t)
            or "landuse" in t
            or "landcover" in t
            or any(k in t for k in HISTORICAL)
        ):
            continue
        tags[key] = t
        if o.is_relation():
            members[key] = [
                (_token(m.type, m.ref), m.role)
                for m in o.members
                if m.role in ("inner", "outer", "")
            ]
    return tags, members, member_tags


def _catalog(path, tags, members, member_tags):
    ready, skipped = {}, {}
    for key, t in tags.items():
        span = _interval(t)
        kind = _classify(t)
        reason = _licence_reason(t)
        if not reason and any(
            _licence_reason(member_tags.get(child, {}))
            for child, _ in members.get(key, [])
        ):
            reason = "unsupported-member-licence"
        if not kind:
            reason = "unclassified-land-use"
        elif isinstance(span, str):
            reason = reason or span
        elif key % 4 == 0 or t.get("area") == "no":
            reason = "no-polygon"
        if reason:
            skipped[key] = reason
        else:
            ready[key] = (kind, span)

    geoms = {}
    with subprocess.Popen(
        ["osmium", "export", "-a", "type,id", "-f", "geojsonseq", path],
        stdout=subprocess.PIPE,
    ) as proc:
        for line in proc.stdout:
            f = json.loads(line[1:])
            t = f["properties"]
            key = _token(t["@type"][0], t["@id"])
            if key not in ready or f["geometry"]["type"] not in (
                "Polygon",
                "MultiPolygon",
            ):
                continue
            g = shape(f["geometry"])
            pieces = []
            for p in getattr(g, "geoms", [g]):
                pieces.extend(_date_line(p))
            if pieces and all(p.is_valid and p.area > 0 for p in pieces):
                geoms[key] = pieces
        if proc.wait():
            raise RuntimeError("osmium export failed")
    for key in ready.keys() - geoms.keys():
        skipped[key] = "missing-or-invalid-polygon"
    return ready, skipped, geoms


def _compile_pack(path, dest):
    tags, members, member_tags = _candidates(path)
    ready, skipped, geoms = _catalog(path, tags, members, member_tags)
    # Quantize before deduplication or subtraction: only a usable parent can own an outer.
    records = {}
    for key, polys in geoms.items():
        parts = [
            _record(mapping(p.simplify(0.000003, preserve_topology=True)), SCALE)
            for p in polys
        ]
        if any(p is None for p in parts):
            skipped[key] = "invalid-quantized-polygon"
        else:
            records[key] = parts

    parents = defaultdict(list)
    for parent, children in members.items():
        for child, role in children:
            if (
                role in ("outer", "")
                and parent in records
                and child in records
                and ready[parent][0] == ready[child][0]
            ):
                parents[child].append(parent)

    seen, sources, status, chunks = {}, [], Counter(), defaultdict(list)
    # More specific footprint first; equal areas use the most recent start, then source ID.
    ordered = sorted(
        records, key=lambda k: (sum(p.area for p in geoms[k]), -ready[k][1][0], k)
    )
    for rank, key in enumerate(ordered):
        kind, (a, b) = ready[key]
        geometry = tuple(sorted(p.normalize().wkb for p in geoms[key]))
        spans = [(a, b)]
        links = []
        for owner in parents[key]:
            start, end = ready[owner][1]
            if start < b and end > a:
                links.append(owner)
            spans = [
                (begin, finish)
                for lo, hi in spans
                for begin, finish in [(lo, min(hi, start)), (max(lo, end), hi)]
                if begin < finish
            ]
        # A parent may have exactly the geometry of its tagged outer. Deduplicate
        # only intervals actually emitted, so the two never suppress each other.
        retained = []
        for span in spans:
            identity = kind, span, geometry
            if identity in seen:
                links.append(seen[identity])
            else:
                seen[identity] = key
                retained.append(span)
        spans = retained
        state = "included" if spans else "merged"
        status[state, kind] += 1
        sources.append(
            [
                key,
                kind,
                [a, b],
                state,
                spans,
                sorted(set(links)),
                members.get(key, []),
                tags[key],
                rank,
            ]
        )
        for part, p in zip(records[key], geoms[key]):
            x, y, rings, tris = part
            points = [pt for ring in rings[0] for pt in ring]
            bounds = [round(v * SCALE) for v in p.bounds]
            bucket = math.floor(p.centroid.x * 4), math.floor(p.centroid.y * 4)
            for start, end in spans:
                chunks[bucket].append(
                    ([rank, IDS[kind], start, end, x, y, points, tris[0]], bounds)
                )

    offsets, frames = [], bytearray()
    compress = zstandard.ZstdCompressor(level=12)
    for bucket, entries in sorted(chunks.items()):
        for i in range(0, len(entries), 64):
            rows, boxes = zip(*entries[i : i + 64])
            frame = compress.compress(_encode(rows))
            offsets.append(
                [
                    min(b[0] for b in boxes),
                    min(b[1] for b in boxes),
                    max(b[2] for b in boxes),
                    max(b[3] for b in boxes),
                    min(r[2] for r in rows),
                    max(r[3] for r in rows),
                    len(frames),
                    len(frame),
                ]
            )
            frames.extend(frame)
    header = _encode(offsets)
    (dest / "polygons.bin").write_bytes(
        struct.pack("<I", len(header)) + header + frames
    )
    _gzip(dest / "sources.jsonl.gz", sorted(sources))
    _gzip(
        dest / "skipped.jsonl.gz",
        ([k, why, tags[k]] for k, why in sorted(skipped.items())),
    )
    used = {k for parent in records for k, _ in members.get(parent, [])}
    _gzip(
        dest / "members.jsonl.gz",
        ([k, member_tags[k]] for k in sorted(used & member_tags.keys())),
    )
    counts = {
        s: {kind: status[s, kind] for kind in GROUPS} for s in ("included", "merged")
    }
    audit = dict(
        snapshot=SNAPSHOT,
        sha256=SHA256,
        candidates=len(tags),
        **counts,
        skipped=dict(Counter(skipped.values())),
        frames=len(offsets),
        bytes=(dest / "polygons.bin").stat().st_size,
    )
    assert sum(status.values()) + len(skipped) == len(tags)
    (dest / "audit.json").write_text(json.dumps(audit, sort_keys=True, indent=2) + "\n")


@traced
def bake(planet):
    with planet.open("rb") as f:
        if hashlib.file_digest(f, "sha256").hexdigest() != SHA256:
            raise ValueError("planet SHA-256 differs from pin")
    with tempfile.TemporaryDirectory() as tmp:
        temp = Path(tmp)
        extract = temp / "survey.pbf"
        subprocess.run(
            ["osmium", "tags-filter", planet, *FILTERS, "-o", extract], check=True
        )
        out = temp / "out"
        out.mkdir()
        _compile_pack(extract, out)
        DATA.mkdir(parents=True, exist_ok=True)
        for f in out.iterdir():
            shutil.copyfile(f, DATA / f.name)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("planet", type=Path)
    configure(None)
    bake(parser.parse_args().planet)
