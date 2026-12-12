# /// script
# requires-python = ">=3.12"
# dependencies = ["osmium==4.4.0", "shapely==2.2.0", "numpy==2.5.5", "zstandard==0.25.0"]
# ///
"""Bake worldwide dated OHM jurisdictions and named places. Requires the osmium CLI."""

import argparse
import hashlib
import json
import shutil
import subprocess
import tempfile
from collections import Counter
from pathlib import Path

import numpy as np
import osmium
import shapely
import zstandard
from shapely.geometry import shape

from bake_ohm_buildings import PROJECT, SHA256, SNAPSHOT
from bake_ohm_industry import _gzip, _licence_reason as _source_licence_reason
from bake_ohm_landuse import _interval
from bake_ohm_waterways import _date_line
from timefly_bake.log import configure, traced

DATA = PROJECT / "data/culture/political"
BOUNDARIES = ("administrative", "political", "disputed", "claim")
FILTERS = ["nwr/place", "wr/boundary=" + ",".join(BOUNDARIES), "r/admin_level"]


def _category(kind, tags):
    boundary = tags.get("boundary")
    if kind != "n" and (
        boundary in BOUNDARIES
        or kind == "r"
        and tags.get("admin_level")
        and not boundary
        and tags.get("type") in ("boundary", "multipolygon")
    ):
        return "jurisdiction"
    if tags.get("place"):
        return "place"
    return None


def _licence_reason(tags):
    # Some boundary members spell out CC BY instead of using its identifier.
    # Normalize only the known full value for admission. Keep verbatim credits.
    tags = {
        k: "CC BY 4.0"
        if v.casefold() == "creative commons attribution 4.0 international license"
        else v
        for k, v in tags.items()
        if k.split(":")[-1] in ("license", "licence")
    }
    return _source_licence_reason(tags)


def _read_candidates(path):
    records, skipped, attributions, members = {}, {}, {}, {}
    # Only tagged objects can carry an explicit source/licence. Untagged ways
    # are examined separately below when a node has its own attribution.
    proc = osmium.FileProcessor(path).with_filter(osmium.filter.EmptyTagFilter())
    for obj in proc:
        kind = obj.type_str()
        key = kind + str(obj.id)
        tags = dict(obj.tags)
        credits = {
            k: v
            for k, v in tags.items()
            if k.startswith("source")
            or k.split(":")[-1] in ("attribution", "copyright", "licence", "license")
        }
        if credits:
            attributions[key] = credits
        feature = _category(kind, tags)
        if not feature:
            continue
        span = _interval(tags)
        reason = _licence_reason(tags)
        if isinstance(span, str):
            reason = reason or span
        if feature == "place" and not any(
            k == "name" or k.startswith("name:") for k in tags
        ):
            reason = reason or "unnamed-place"
        if obj.is_way() and (not obj.is_closed() or tags.get("area") == "no"):
            reason = reason or "open-or-linear-way"
        if obj.is_node() and not obj.location.valid():
            reason = reason or "missing-location"
        if reason:
            skipped[key] = reason
            continue
        record = dict(id=key, kind=feature, span=span, tags=tags)
        if obj.is_node():
            record["point"] = [obj.location.lon, obj.location.lat]
        if obj.is_relation():
            shell = [
                m.type + str(m.ref)
                for m in obj.members
                if m.role in ("", "outer", "inner") and m.type != "n"
            ]
            if any(k.startswith("r") for k in shell):
                skipped[key] = "nested-polygon-member"
                continue
            members[key] = shell
        records[key] = record
    return records, skipped, attributions, members


def _member_credits(path, records, skipped, attributions, members):
    """Propagate geometry-node and way credits to the actual polygon owners."""
    node_credits = {int(k[1:]) for k in attributions if k.startswith("n")}
    ways = {k for ways in members.values() for k in ways}
    ways.update(k for k in records if k.startswith("w"))
    credited_nodes = {}
    if node_credits:
        for way in osmium.FileProcessor(path, osmium.osm.WAY):
            key = "w" + str(way.id)
            if key in ways:
                ids = sorted({n.ref for n in way.nodes if n.ref in node_credits})
                if ids:
                    credited_nodes[key] = ["n" + str(i) for i in ids]
    for key in list(records):
        children = members.get(key, [key] if key.startswith("w") else [])
        ids = {k for k in children if k != key and k in attributions}
        for child in children:
            ids.update(credited_nodes.get(child, []))
        if any(_licence_reason(attributions[k]) for k in ids):
            skipped[key] = "unsupported-member-licence"
            del records[key]
        elif ids:
            records[key]["credits"] = sorted(ids)


def _polygons(geometry):
    """Split genuine wraparound shells, preserving every component and hole."""
    parts = []
    for poly in getattr(geometry, "geoms", [geometry]):
        rings = [poly.exterior, *poly.interiors]
        crosses = any(
            np.any(np.abs(np.diff(np.asarray(r.coords)[:, 0])) > 180) for r in rings
        )
        pieces = _date_line(poly) if crosses else [poly]
        if not pieces or not all(p.is_valid and p.area > 0 for p in pieces):
            return []
        parts.extend(pieces)
    return parts


def _encode_polygon(poly):
    """Store OHM coordinates exactly in integer tenths of microdegrees.

    Date-line intersections can introduce off-grid coordinates. Keep those
    polygons in WKB so clipping cannot collapse a sliver or move a seam.
    """
    rings = []
    for ring in (poly.exterior, *poly.interiors):
        coords = np.asarray(ring.coords)[:-1]
        ints = np.rint(coords * 1e7).astype("<i4")
        if not np.array_equal(ints / 1e7, coords):
            return b"W" + shapely.to_wkb(poly, byte_order=1)
        ints[1:] = ints[1:] - ints[:-1]
        rings.append(ints)
    header = np.array([len(rings), *(len(r) for r in rings)], dtype="<u4")
    # Group the bytes of like significance so repeated high bytes compress.
    xy = np.concatenate(rings).T.copy().view("u1").reshape(2, -1, 4)
    return b"D" + header.tobytes() + xy.transpose(0, 2, 1).tobytes()


def _area_components(path, records):
    seen = {}
    with subprocess.Popen(
        [
            "osmium",
            "export",
            "--geometry-types=polygon",
            "-a",
            "type,id",
            "-f",
            "geojsonseq",
            path,
        ],
        stdout=subprocess.PIPE,
    ) as proc:
        for line in proc.stdout:
            f = json.loads(line[1:])
            props = f["properties"]
            key = props["@type"][0] + str(props["@id"])
            if key not in records:
                continue
            parts = _polygons(shape(f["geometry"]))
            if not parts:
                continue
            frame_ids = []
            for poly in parts:
                # Generalize at globe scale while retaining even small islands and holes.
                p = poly.simplify(0.0005, preserve_topology=True).normalize()
                raw = _encode_polygon(p)
                digest = hashlib.sha256(raw).digest()
                if digest not in seen:
                    seen[digest] = len(seen)
                    yield raw, p.bounds
                frame_ids.append(seen[digest])
            records[key]["areas"] = frame_ids
            point = max(parts, key=lambda p: p.area).representative_point()
            records[key]["point"] = [point.x, point.y]
        if proc.wait():
            raise RuntimeError("osmium export failed")


def _area_blocks(components, index):
    block_id = 0
    payload = bytearray()
    for raw, bounds in components:
        if payload and len(payload) + len(raw) > 2 * 1024**2:
            yield payload
            block_id += 1
            payload = bytearray()
        index.append([block_id, len(payload), len(raw), *bounds])
        payload.extend(raw)
    if payload:
        yield payload


def _pack_areas(dest, components):
    # Neighbouring surveys often share long runs of coordinates. Compress a
    # bounded block together and record the byte range for each polygon.
    index, blocks = [], []
    comp = zstandard.ZstdCompressor(level=9)
    shard = 0
    out = (dest / f"areas-{shard:02d}.bin").open("wb")
    try:
        for payload in _area_blocks(components, index):
            packed = comp.compress(payload)
            if out.tell() and out.tell() + len(packed) > 32 * 1024**2:
                out.close()
                shard += 1
                out = (dest / f"areas-{shard:02d}.bin").open("wb")
            blocks.append([shard, out.tell(), len(packed)])
            out.write(packed)
    finally:
        out.close()
    _gzip(dest / "blocks.jsonl.gz", blocks)
    _gzip(dest / "areas.jsonl.gz", index)
    return len(index)


def _write_geometry(path, dest, records, skipped):
    count = _pack_areas(dest, _area_components(path, records))
    for key in list(records):
        if "point" not in records[key]:
            skipped[key] = "missing-or-invalid-polygon"
            del records[key]
    return count


def _compile_extract(path, dest):
    records, skipped, attributions, members = _read_candidates(path)
    _member_credits(path, records, skipped, attributions, members)
    unique = _write_geometry(path, dest, records, skipped)
    _gzip(dest / "features.jsonl.gz", (records[k] for k in sorted(records)))
    _gzip(dest / "skipped.jsonl.gz", sorted(skipped.items()))
    credits = {k for record in records.values() for k in record.get("credits", [])}
    _gzip(dest / "credits.jsonl.gz", ([k, attributions[k]] for k in sorted(credits)))
    audit = dict(
        snapshot=SNAPSHOT,
        sha256=SHA256,
        candidates=len(records) + len(skipped),
        included=Counter(r["kind"] for r in records.values()),
        merged=0,
        skipped=Counter(skipped.values()),
        unique_area_frames=unique,
        area_references=sum(len(r.get("areas", [])) for r in records.values()),
    )
    (dest / "audit.json").write_text(json.dumps(audit, sort_keys=True, indent=2) + "\n")


@traced
def bake(planet, dest):
    with planet.open("rb") as f:
        if hashlib.file_digest(f, "sha256").hexdigest() != SHA256:
            raise ValueError("planet SHA-256 differs from pin")
    with tempfile.TemporaryDirectory() as tmp:
        extract = Path(tmp) / "world.pbf"
        subprocess.run(
            ["osmium", "tags-filter", planet, *FILTERS, "-o", extract], check=True
        )
        out = Path(tmp) / "out"
        out.mkdir()
        _compile_extract(extract, out)
        dest.mkdir(parents=True, exist_ok=True)
        for file in sorted(out.iterdir()):
            shutil.copyfile(file, dest / file.name)
        for stale in dest.glob("areas-*.bin"):
            if not (out / stale.name).exists():
                stale.unlink()


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("planet", type=Path)
    cli.add_argument("--out", type=Path, default=DATA)
    args = cli.parse_args()
    configure(None)
    bake(args.planet, args.out)
