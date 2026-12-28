# /// script
# requires-python = ">=3.11"
# dependencies = ["osmium==4.4.0", "shapely==2.2.0", "numpy==2.5.5", "zstandard==0.25.0"]
# ///
"""Bake spatially indexed, dated surface hydrography from the pinned OHM planet."""

import argparse
import io
import gzip
import hashlib
import json
import math
import re
import struct
import subprocess
import tempfile
from collections import Counter, defaultdict
from pathlib import Path

import numpy as np
import osmium
import shapely
import zstandard
from shapely.affinity import scale, translate
from shapely.geometry import LineString, Point, Polygon, box, shape

from bake_ohm_buildings import SHA256, SNAPSHOT, _dates
from bake_ohm_settlements import PROJECT, _encode
from ohm_testbeds import historical_extract
from timefly_bake.log import configure, traced

DATA = PROJECT / "data/hydrology/ohm"
KINDS = ("river", "stream", "canal", "dam", "weir", "riverbank")
LIFE = ("abandoned", "disused", "demolished", "removed", "was", "razed", "historic")
FILTERS = [
    "nwr/waterway=" + ",".join(KINDS),
    "nwr/water=reservoir,river,canal",
    "nwr/landuse=reservoir",
    "nwr/man_made=dam",
    *["nwr/" + prefix + ":waterway=" + ",".join(KINDS) for prefix in LIFE],
]


def _kind(t):
    if t.get("water") == "reservoir" or t.get("landuse") == "reservoir":
        return "reservoir"
    if t.get("man_made") == "dam":
        return "dam"
    if t.get("water") in ("river", "canal"):
        return "riverbank"
    for k in ("waterway", *(p + ":waterway" for p in LIFE)):
        if t.get(k) in KINDS:
            return t[k]
    return None


def _span(t):
    if any(t.get(p + ":waterway") for p in LIFE) and not (
        t.get("end_date") or t.get("end_date:edtf")
    ):
        return "unknown-closure"
    if "date:edtf" in t and "/" not in t["date:edtf"]:
        t = {"as_of_date": t["date:edtf"], **t}
    return _dates(t)


def _reason(t):
    for key, val in t.items():
        if key.split(":")[-1] in ("license", "licence"):
            lic = val.lower().replace("-", " ")
            if re.search(r"\b(nc|nd)\b|noncommercial|no.derivatives", lic) or not any(
                s in lic
                for s in (
                    "cc0",
                    "cc by",
                    "public domain",
                    "odbl",
                    "dl de",
                    "copyright expired",
                    "datenlizenz",
                    "pddl",
                )
            ):
                return "unsupported-licence"
    if t.get("tunnel", "no") != "no" or t.get("location") == "underground":
        return "underground"
    # A water main inside a bridge, as New York's High Bridge: no water on the ground.
    if t.get("bridge") == "aqueduct" and t.get("usage") == "transmission":
        return "inside-a-bridge"
    if t.get("intermittent") == "yes" or t.get("seasonal", "no") != "no":
        return "unresolved-season"
    return None


def _width(t, kind):
    m = re.fullmatch(r"(\d+(?:\.\d+)?)\s*(m|ft)?", t.get("width", "").strip())
    if m:
        width = float(m[1]) * (0.3048 if m[2] == "ft" else 1)
        if 0 < width < 20000:
            return round(width, 2)
    return {"river": 35, "stream": 4, "canal": 12, "dam": 10, "weir": 5}.get(kind, 0)


def _parts(geom):
    if geom.geom_type.startswith("Multi") or geom.geom_type == "GeometryCollection":
        for part in geom.geoms:
            yield from _parts(part)
    elif not geom.is_empty:
        yield geom


def _select(path, ids, excluded):
    selected, skipped = {}, Counter()
    for o in osmium.FileProcessor(path).with_filter(osmium.filter.EmptyTagFilter()):
        t = dict(o.tags)
        kind = _kind(t)
        if not kind:
            continue
        span = _span(t)
        reason = span if isinstance(span, str) else _reason(t)
        if reason:
            skipped[reason] += 1
            excluded.write(_encode([o.type_str() + str(o.id), reason]) + b"\n")
            continue
        key = o.type_str() + str(o.id)
        selected[key] = (kind, span, t)
    ids.write_text("".join(k + "\n" for k in selected))
    return selected, skipped


def _geometry(path, selected, member_sources):
    """Resolve full multipolygons (including holes) and waterway relation member ways."""
    factory = osmium.geom.GeoJSONFactory()
    relations, polygons = {}, {}
    for r in osmium.FileProcessor(path, osmium.osm.RELATION):
        k = "r" + str(r.id)
        if k in selected and r.tags.get("type") == "waterway":
            relations[k] = [
                m.ref
                for m in r.members
                if m.type == "w" and m.role in ("", "main_stream", "side_stream")
            ]
        if k in selected and r.tags.get("type") == "multipolygon":
            polygons[k] = [m.ref for m in r.members if m.type == "w"]
    needed = {wid for ways in (relations | polygons).values() for wid in ways}
    forbidden = set()
    lines, geoms = {}, {}
    for o in osmium.FileProcessor(path).with_locations().with_areas():
        typ = o.type_str()
        if typ == "a":
            key = ("w" if o.from_way() else "r") + str(o.orig_id())
        else:
            key = typ + str(o.id)
        if key not in selected and not (typ == "w" and o.id in needed):
            continue
        try:
            if typ == "w":
                line = shape(json.loads(factory.create_linestring(o)))
                if o.id in needed:
                    member_tags = dict(o.tags)
                    reason = _reason(member_tags)
                    if member_tags and key not in selected:
                        member_sources.write(_encode([key, member_tags]) + b"\n")
                    if reason == "unsupported-licence":
                        forbidden.add(o.id)
                    if not reason and not any(
                        k.startswith(("start_date", "end_date")) for k in member_tags
                    ):
                        lines[o.id] = line
                if key in selected:
                    if selected[key][0] in ("riverbank", "reservoir"):
                        if line.is_ring:
                            geoms[key] = [Polygon(line)]
                    else:
                        geoms[key] = [line]
            elif typ == "a" and selected[key][0] in (
                "riverbank",
                "reservoir",
                "dam",
                "weir",
            ):
                geoms[key] = list(
                    _parts(shape(json.loads(factory.create_multipolygon(o))))
                )
            elif typ == "n" and selected[key][0] in ("dam", "weir"):
                geoms[key] = [Point(o.location.lon, o.location.lat)]
        except (osmium.InvalidLocationError, RuntimeError, ValueError):
            continue
    for key, members in relations.items():
        # Independently dated member ways own their geometry, including temporal gaps.
        geoms[key] = [
            lines[m] for m in members if m in lines and "w" + str(m) not in selected
        ]
    for key, members in polygons.items():
        if forbidden.intersection(members):
            geoms.pop(key, None)
    return geoms, relations | polygons


def _date_line(g):
    if g.bounds[2] - g.bounds[0] <= 180:
        return [g]
    unwrapped = shapely.transform(
        g, lambda x, y: (np.where(x < 0, x + 360, x), y), interleaved=False
    )
    if not unwrapped.is_valid:
        return []
    west = unwrapped.intersection(box(0, -90, 180, 90))
    east = translate(unwrapped.intersection(box(180, -90, 360, 90)), xoff=-360)
    return [
        p for half in (west, east) for p in _parts(half) if p.geom_type == g.geom_type
    ]


def _paths(g):
    rings = [g.exterior, *g.interiors] if isinstance(g, Polygon) else [g]
    return [
        [[round(x * 1e5), round(y * 1e5)] for x, y in ring.coords] for ring in rings
    ]


def _corridor(line, metres):
    # Local east/north scales keep the surveyed clearance in metres at high latitudes.
    k = max(0.01, math.cos(math.radians(line.centroid.y)))
    metric = scale(line, xfact=k, yfact=1.0, origin=(0, 0))
    return scale(
        metric.buffer(metres / 111195.0), xfact=1.0 / k, yfact=1.0, origin=(0, 0)
    )


def _curated():
    """Keep the staged, surveyed canal corridors and corrected river reaches authoritative."""
    buf = (PROJECT / "crates/timefly/assets/landmarks/canals.tfc2").read_bytes()
    n = struct.unpack_from("<I", buf, 4)[0]
    table = json.loads(buf[8 : 8 + n])
    widths = {
        r["id"]: max([r["width_m"], *[s.get("width_m", 0) for s in r["stages"]]])
        for c in table["canals"]
        for r in c["reaches"]
    }
    courses = io.BytesIO(buf[8 + n :])
    assert courses.read(4) == b"TFC1"
    (count,) = struct.unpack("<I", courses.read(4))
    canals = []
    for _ in range(count):
        key = courses.read(courses.read(1)[0]).decode()
        (size,) = struct.unpack("<I", courses.read(4))
        line = LineString(
            [
                (x / 1e6, y / 1e6)
                for y, x in struct.iter_unpack("<ii", courses.read(8 * size))
            ]
        )
        canals.append(_corridor(line, widths[key] / 2 + 50))
    surveyed = json.loads(
        (PROJECT / "data/hydrology/surveyed_reaches.json").read_text()
    )
    rivers = [
        _corridor(LineString([(x, y) for y, x in r["points"]]), 300.0)
        for r in surveyed["reaches"]
    ]
    return shapely.STRtree(canals), shapely.STRtree(rivers)


def _diversions(selected, geoms):
    """Pair consecutive versions of a named reach only when both endpoints agree."""
    starts = defaultdict(list)
    ends = []
    for key, (kind, span, t) in selected.items():
        if kind != "river" or not t.get("name"):
            continue
        for g in geoms.get(key, []):
            if not isinstance(g, LineString) or g.length < 0.003:
                continue
            starts[t["name"], span[0]].append((key, g, span))
            if span[1] < 2027:
                ends.append((key, t["name"], g, span))
    displaced, links = [], []
    for key, name, g, span in ends:
        a, b = Point(g.coords[0]), Point(g.coords[-1])
        candidates = []
        for successor, h, later in starts[name, span[1]]:
            c, d = Point(h.coords[0]), Point(h.coords[-1])
            error = min(
                max(a.distance(c), b.distance(d)), max(a.distance(d), b.distance(c))
            )
            if error < min(0.004, min(g.length, h.length) * 0.12):
                candidates.append((error, successor, h, later))
        if len(candidates) != 1:
            continue
        _, successor, h, later = candidates[0]
        for inactive, other, active, source in [
            (g, h, later, key),
            (h, g, span, successor),
        ]:
            # Keep junctions and coincident stretches, remove just the displaced corridor.
            for part in _parts(inactive.difference(other.buffer(0.001))):
                if isinstance(part, LineString) and part.length > 0.001:
                    displaced.append((source, active, part))
                    links.append((key, successor))
    return displaced, sorted(set(links))


def _pack(selected, geoms, relations, skipped, dest):
    chunks, merged, included = defaultdict(list), Counter(), Counter()
    seen = {}
    canal_masks, river_masks = _curated()

    def visible(g, kind):
        masks = canal_masks if kind == "canal" else river_masks
        if kind not in ("river", "riverbank", "displaced", "canal"):
            return [g]
        hits = masks.query(g, predicate="intersects")
        if not len(hits):
            return [g]
        return [
            p
            for p in _parts(
                g.difference(shapely.union_all(masks.geometries.take(hits)))
            )
            if p.geom_type == g.geom_type
        ]

    def add(id, kind, span, width, g, level):
        bbox = g.bounds
        cell = (
            math.floor((bbox[0] + bbox[2]) / 2),
            math.floor((bbox[1] + bbox[3]) / 2),
        )
        boat_denied = selected[id][2].get("boat") == "no"
        chunks[cell].append(
            ([id, kind, *span, width, g.geom_type, _paths(g), level, boat_denied], bbox)
        )

    displaced, links = _diversions(selected, geoms)
    for key, span, g in displaced:
        for part in visible(g, "displaced"):
            add(
                key,
                "displaced",
                span,
                _width(selected[key][2], "river"),
                part.simplify(0.00004),
                None,
            )
    with (
        (dest / "sources.jsonl.gz").open("wb") as raw,
        gzip.GzipFile(filename="", fileobj=raw, mode="wb", mtime=0) as src,
    ):
        for key, (kind, span, tags) in selected.items():
            wrote = False
            duplicate = None
            for g in (p for geom in geoms.get(key, []) for p in _date_line(geom)):
                if not g.is_valid:
                    continue
                g = g.simplify(0.00004, preserve_topology=True)
                paths = _paths(g)
                form = g.geom_type
                if form == "Polygon" and any(
                    len(set(map(tuple, p))) < 3 for p in paths
                ):
                    continue
                width = _width(tags, kind)
                signature = (
                    kind,
                    span,
                    width,
                    tags.get("boat") == "no",
                    g.normalize().wkb,
                )
                if signature in seen:
                    duplicate = seen[signature]
                    continue
                seen[signature] = key
                parts = visible(g, "canal" if tags.get("water") == "canal" else kind)
                if not parts:
                    duplicate = "curated-survey"
                level = tags.get("ele", "").removesuffix(" m").strip()
                level = (
                    float(level) if re.fullmatch(r"-?\d+(?:\.\d+)?", level) else None
                )
                for part in parts:
                    add(key, kind, span, width, part, level)
                    wrote = True
            if wrote:
                included[kind] += 1
                status = "included"
            elif duplicate or (
                tags.get("type") == "waterway"
                and relations.get(key)
                and all("w" + str(m) in selected for m in relations[key])
            ):
                status = "identical-geometry" if duplicate else "dated-member-ways"
                if duplicate == "curated-survey":
                    status = duplicate
                merged[status] += 1
            else:
                skipped["no-usable-surface-geometry"] += 1
                status = "no-usable-surface-geometry"
            src.write(
                _encode([key, status, duplicate, relations.get(key), tags]) + b"\n"
            )
    compressor = zstandard.ZstdCompressor(level=15)
    index, frames = [], bytearray()
    for _, entries in sorted(chunks.items()):
        rows, boxes = zip(*entries)
        frame = compressor.compress(_encode(rows))
        index.append(
            [
                min(b[0] for b in boxes),
                min(b[1] for b in boxes),
                max(b[2] for b in boxes),
                max(b[3] for b in boxes),
                min(row[2] for row in rows),
                max(row[3] for row in rows),
                len(frames),
                len(frame),
            ]
        )
        frames.extend(frame)
    header = _encode(index)
    (dest / "waterways.bin").write_bytes(
        struct.pack("<I", len(header)) + header + frames
    )
    (dest / "audit.json").write_text(
        json.dumps(
            dict(
                snapshot=SNAPSHOT,
                sha256=SHA256,
                diversion_pairs=links,
                included=included,
                merged=merged,
                skipped=skipped,
                frames=len(index),
            ),
            indent=2,
            sort_keys=True,
        )
        + "\n"
    )


@traced
def bake(planet):
    with planet.open("rb") as stream:
        if hashlib.file_digest(stream, "sha256").hexdigest() != SHA256:
            raise ValueError("planet SHA-256 differs from pin")
    with tempfile.TemporaryDirectory() as tmp:
        temp = Path(tmp)
        path = temp / "water.osm.pbf"
        historical_extract(planet, FILTERS, path)
        ids = temp / "ids"
        with (
            (temp / "excluded.jsonl.gz").open("wb") as raw,
            gzip.GzipFile(filename="", fileobj=raw, mode="wb", mtime=0) as excluded,
        ):
            selected, skipped = _select(path, ids, excluded)
        dated = temp / "dated.osm.pbf"
        subprocess.run(
            ["osmium", "getid", "-r", "-i", ids, path, "-o", dated], check=True
        )
        with (
            (temp / "members.jsonl.gz").open("wb") as raw,
            gzip.GzipFile(filename="", fileobj=raw, mode="wb", mtime=0) as members,
        ):
            geoms, relations = _geometry(dated, selected, members)
        _pack(selected, geoms, relations, skipped, temp)
        DATA.mkdir(exist_ok=True)
        for name in (
            "waterways.bin",
            "sources.jsonl.gz",
            "audit.json",
            "excluded.jsonl.gz",
            "members.jsonl.gz",
        ):
            (temp / name).replace(DATA / name)


if __name__ == "__main__":
    configure(None)
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("planet", type=Path)
    bake(parser.parse_args().planet)
