# /// script
# requires-python = ">=3.11"
# dependencies = ["osmium==4.4.0", "shapely==2.2.0", "numpy==2.5.5", "zstandard==0.25.0"]
# ///
"""Bake dated industrial sites from the same OHM planet as the building survey."""

import argparse
import gzip
import hashlib
import json
import math
import shutil
import subprocess
import tempfile
from collections import Counter, defaultdict
from pathlib import Path

import osmium
import shapely
from shapely.geometry import mapping, shape

from bake_ohm_buildings import (
    PROJECT,
    SHA256,
    SNAPSHOT,
    _dates,
    _metres,
    _record,
    _write_bundle,
    _write_pack,
)
from bake_ohm_waterways import _reason
from bake_ohm_settlements import _date_value, _encode, _token
from timefly_bake.log import configure, traced

# Ground extents and water basins are independent of the buildings inside them.
TAGS = {
    "landuse": {
        "quarry": "quarry",
        "industrial": "yard",
        "port": "port",
        "harbour": "port",
    },
    "man_made": {
        "works": "factory",
        "mine": "mine",
        "mineshaft": "shaft",
        "adit": "shaft",
        "watermill": "mill",
        "windmill": "windmill",
        "pier": "pier",
        "quay": "pier",
        "wharf": "pier",
    },
    "industrial": {
        "mine": "mine",
        "quarry": "quarry",
        "factory": "factory",
        "mill": "mill",
        "port": "port",
        "shipyard": "shipyard",
    },
    "waterway": {"dock": "basin", "boatyard": "shipyard"},
    "harbour": {"yes": "port", "industrial": "port"},
    "seamark:type": {"harbour": "port"},
    "historic": {
        "mine": "mine",
        "quarry": "quarry",
        "mill": "mill",
        "factory": "factory",
        "port": "port",
        "dock": "basin",
    },
    "craft": {"mill": "mill", "sawmill": "mill"},
    "building": {"factory": "factory", "industrial": "factory", "mill": "mill"},
    "site": {
        "industrial": "yard",
        "mine": "mine",
        "port": "port",
        "factory": "factory",
    },
}
PREFIXES = ("", "disused:", "abandoned:", "demolished:", "razed:", "ruins:")
FILTERS = [
    "nwr/" + prefix + k + "=" + ",".join(v)
    for k, v in TAGS.items()
    for prefix in PREFIXES
]

# Values follow the original survey forms (0..6).
FORMS = {
    "quarry": 7,
    "mine": 7,
    "yard": 8,
    "shaft": 9,
    "mill": 10,
    "windmill": 11,
    "factory": 12,
    "port": 13,
    "basin": 14,
    "pier": 15,
    "shipyard": 13,
}
EXTENTS = {7, 8, 13, 14}
STRUCTURES = {9, 10, 11, 12, 16}
ASSETS = PROJECT / "crates/timefly/assets/ohm-industry"
DATA = PROJECT / "data/industry/ohm"


def _kind(tags):
    # Specific use wins over the enclosing land-use class.
    for k in (
        "man_made",
        "waterway",
        "industrial",
        "craft",
        "historic",
        "harbour",
        "seamark:type",
        "building",
        "site",
        "landuse",
    ):
        for prefix in PREFIXES:
            kind = TAGS[k].get(tags.get(prefix + k, ""))
            if kind:
                return kind


def _licence_reason(t):
    return _reason(
        {k: v for k, v in t.items() if k.split(":")[-1] in ("license", "licence")}
    )


def _stages(t):
    reason = _licence_reason(t)
    if reason:
        return reason
    span = _dates(t)
    if isinstance(span, str):
        return span
    for key in ("demolished:date", "demolition_date"):
        if t.get(key):
            try:
                span = span[0], min(span[1], _date_value(t[key]))
            except ValueError:
                return "unresolved-removal"
            if span[0] >= span[1]:
                return "empty-or-reversed"
    removed = any(
        k.startswith(("demolished:", "razed:")) for k in t if k != "demolished:date"
    )
    if removed and not any(
        t.get(k)
        for k in ("end_date", "end_date:edtf", "demolished:date", "demolition_date")
    ):
        return "unknown-removal"
    inactive = any(t.get(k) == "yes" for k in ("disused", "abandoned", "ruins")) or any(
        _kind({k: v})
        for k, v in t.items()
        if k.startswith(("disused:", "abandoned:", "ruins:"))
    )
    close = next(
        (
            t[k]
            for k in (
                "disused:start_date",
                "abandoned:start_date",
                "ruins:start_date",
                "closure_date",
                "disused:date",
            )
            if t.get(k)
        ),
        None,
    )
    if close:
        try:
            stop = _date_value(close)
        except ValueError:
            return "unresolved-closure"
        a, b = span
        return [
            (x, y, state)
            for x, y, state in ((a, min(b, stop), 0), (max(a, stop), b, 1))
            if x < y
        ]
    return [(*span, int(inactive))]


def _geometry(geom, kind, t):
    if geom.geom_type == "LineString":
        if kind != "pier":
            return None
        # Quays and piers mapped as centrelines. Buffer in local metres.
        from shapely import affinity

        x, y = geom.coords[0]
        sx = 111320 * math.cos(math.radians(y))
        if sx < 1 or geom.bounds[2] - geom.bounds[0] > 180:
            return None
        local = affinity.scale(geom, xfact=sx, yfact=110574, origin=(x, y))
        width = _metres(t, "width", "") or 4
        return affinity.scale(
            local.buffer(width / 2, cap_style="flat", join_style="mitre"),
            xfact=1 / sx,
            yfact=1 / 110574,
            origin=(x, y),
        )
    return geom if geom.geom_type in ("Point", "Polygon", "MultiPolygon") else None


def _catalog(path):
    objects, members = {}, {}
    for o in osmium.FileProcessor(path).with_filter(osmium.filter.EmptyTagFilter()):
        tags = dict(o.tags)
        if not _kind(tags):
            continue
        key = _token(o.type_str(), o.id)
        objects[key] = tags
        if o.is_relation():
            members[key] = [(_token(m.type, m.ref), m.role) for m in o.members]
    geometries = {}
    with subprocess.Popen(
        ["osmium", "export", "-a", "type,id", "-f", "geojsonseq", path],
        stdout=subprocess.PIPE,
    ) as proc:
        for line in proc.stdout:
            feat = json.loads(line[1:])
            t = feat["properties"]
            key = _token(t["@type"][0], t["@id"])
            if key not in objects:
                continue
            g = _geometry(shape(feat["geometry"]), _kind(t), t)
            if g is not None and (
                key not in geometries
                or feat["geometry"]["type"] in ("Polygon", "MultiPolygon")
            ):
                geometries[key] = g
        if proc.wait():
            raise RuntimeError("osmium export failed")
    # Relation geometry may carry attribution on individual outer or inner ways.
    way_ids = {
        key
        for children in members.values()
        for key, role in children
        if role in ("outer", "inner") and key % 4 == 1
    }
    way_tags = {}
    for way in (
        osmium.FileProcessor(path)
        .with_filter(osmium.filter.EntityFilter(osmium.osm.WAY))
        .with_filter(osmium.filter.IdFilter(k // 4 for k in way_ids))
    ):
        if way.tags:
            way_tags[_token("w", way.id)] = dict(way.tags)
    return objects, members, geometries, way_tags


def _form_for(t, geom):
    kind = _kind(t)
    if any(t.get(prefix + "man_made") == "watermill" for prefix in PREFIXES):
        return 16
    if (
        kind == "factory"
        and geom.geom_type != "Point"
        and t.get("building", "no") == "no"
    ):
        return 8
    return FORMS[kind]


def _building_matches(features, geoms):
    """Intersect dated structures with the final building pack, including its clipped outlines."""
    import struct
    import zstandard
    from bake_ohm_buildings import ASSETS as buildings, DATA as metadata, _polygon
    from shapely.geometry import Point, box
    from shapely import affinity

    keys = [k for k, (_, f) in features.items() if f in STRUCTURES]
    matches = defaultdict(list)
    if not keys:
        return matches
    polys = [
        affinity.scale(geoms[k], xfact=1e7, yfact=1e7, origin=(0, 0)) for k in keys
    ]
    tree = shapely.STRtree(polys)
    index = json.loads((metadata / "index.json").read_bytes())
    z = zstandard.ZstdDecompressor()
    parents = defaultdict(list)
    with gzip.open(metadata / "merges.jsonl.gz", "rt") as stream:
        for line in stream:
            child, parent, reason, *_ = json.loads(line)
            if child in features and reason in (
                "outline-with-part",
                "point-in-footprint",
                "multipolygon-outer",
            ):
                parents[parent].append(child)
    for bundle in sorted(buildings.glob("*.ohb")):
        n = int(bundle.stem) * 32
        data = None
        for i, (x, y, xx, yy, a, b) in enumerate(index[n : n + 32]):
            if not len(tree.query(box(x - 1, y - 1, xx + 1, yy + 1))):
                continue
            if data is None:
                data = bundle.read_bytes()
                count = struct.unpack_from("<I", data)[0]
                sizes = struct.unpack_from(f"<{count}I", data, 4)
                header = 4 + 4 * count
            off = header + sum(sizes[:i])
            for row in json.loads(z.decompress(data[off : off + sizes[i]])):
                rid, ra, rb, ox, oy, rings = row[:6]
                for child in parents.get(rid, ()):
                    matches[child].append((ra, rb, rid))
                if rid in features and features[rid][1] in STRUCTURES:
                    matches[rid].append((ra, rb, rid))
                if not rings:
                    continue
                # Most frames also contain many nonindustrial city blocks.
                coords = [p for poly in rings for ring in poly for p in ring]
                xs, ys = zip(*coords)
                nearby = tree.query(
                    box(
                        ox + min(xs) - 1,
                        oy + min(ys) - 1,
                        ox + max(xs) + 1,
                        oy + max(ys) + 1,
                    )
                )
                if not len(nearby):
                    continue
                footprint = _polygon(row)
                for j in nearby:
                    key = keys[j]
                    if key == rid:
                        continue
                    p = polys[j]
                    if (isinstance(p, Point) and footprint.covers(p)) or (
                        p.area
                        and footprint.area
                        and p.intersection(footprint).area
                        >= 0.95 * max(p.area, footprint.area)
                    ):
                        matches[key].append((ra, rb, rid))
    return matches


def _group(features, geoms, members):
    groups = {}
    extents = [k for k, (_, f) in features.items() if f in EXTENTS and geoms[k].area]
    tree = shapely.STRtree([geoms[k] for k in extents])
    for k, (stages, _) in features.items():
        g = geoms[k]
        eligible = [
            extents[j]
            for j in tree.query(g, predicate="covered_by")
            if extents[j] != k
            and geoms[extents[j]].area > g.area
            and any(
                a < d and c < b
                for a, b, _ in stages
                for c, d, _ in features[extents[j]][0]
            )
        ]
        if eligible:
            groups[k] = min(eligible, key=lambda p: (geoms[p].area, p))
    for parent, children in members.items():
        for k, role in children:
            if (
                k in features
                and parent != k
                and (parent in features or role not in ("outer", "inner"))
            ):
                groups[k] = parent
    return groups


def _gzip(path, rows):
    with (
        path.open("wb") as raw,
        gzip.GzipFile(filename="", fileobj=raw, mode="wb", mtime=0) as out,
    ):
        for row in rows:
            out.write(_encode(row) + b"\n")


def _compile(path, out, metadata):
    tags, members, geoms, way_tags = _catalog(path)
    features, skip = {}, {}
    coords = {}
    for key, t in tags.items():
        stages = _stages(t)
        if any(
            _licence_reason(way_tags.get(child, {}))
            for child, role in members.get(key, ())
            if role in ("outer", "inner")
        ):
            skip[key] = "unsupported-member-licence"
        elif isinstance(stages, str):
            skip[key] = stages
        elif key not in geoms or not geoms[key].is_valid:
            skip[key] = "missing-or-invalid-geometry"
        elif (rec := _record(mapping(geoms[key]))) is None:
            skip[key] = "invalid-quantized-geometry"
        else:
            coords[key] = rec
            features[key] = (stages, _form_for(t, geoms[key]))
    groups = _group(features, geoms, members)
    building_matches = _building_matches(features, geoms)
    matches = defaultdict(list, {k: v.copy() for k, v in building_matches.items()})
    for parent, children in members.items():
        if parent not in features:
            continue
        for child, role in children:
            if (
                child in features
                and role == "outer"
                and features[child][1] == features[parent][1]
            ):
                matches[child].extend((a, b, parent) for a, b, _ in features[parent][0])
    # Merge colocated labels with a structure of the same use, preserving distinct buildings.
    outlines = [k for k in features if geoms[k].area]
    tree = shapely.STRtree([geoms[k] for k in outlines])
    for key in features:
        if geoms[key].geom_type != "Point":
            continue
        for i in tree.query(geoms[key], predicate="covered_by"):
            other = outlines[i]
            if _kind(tags[key]) == _kind(tags[other]) and any(
                tags[key].get(k) and tags[key][k] == tags[other].get(k)
                for k in ("name", "wikidata")
            ):
                matches[key].extend((a, b, other) for a, b, _ in features[other][0])
    from bake_ohm_buildings import _uncovered

    bins = defaultdict(list)
    merged = Counter()
    sources = []
    for key, (stages, form) in sorted(features.items()):
        x, y, polys, tris = coords[key]
        t = tags[key]
        links = sorted(set(matches[key]))
        emitted = False
        for a, b, inactive in stages:
            row = [
                key,
                a,
                b,
                x,
                y,
                polys,
                tris,
                _metres(t, "height", "building:levels"),
                0,
                form,
                0,
                0,
                _metres(t, "width", ""),
                _metres(t, "length", ""),
                0,
                0,
                inactive,
                groups.get(key, key),
            ]
            for c, d, target in sorted(set(building_matches.get(key, ()))):
                if max(a, c) < min(b, d):
                    # Reuse the surveyed structure (including its clipped parts and height).
                    # The index only needs a location for this material/model override.
                    bins[(x // 2500000, y // 2500000)].append(
                        [
                            target,
                            max(a, c),
                            min(b, d),
                            x,
                            y,
                            [],
                            [],
                            0,
                            0,
                            form,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            inactive,
                            groups.get(key, key),
                            True,
                        ]
                    )
            for r in _uncovered(row, [(c, d) for c, d, _ in links]):
                bins[(x // 2500000, y // 2500000)].append(r)
                emitted = True
        if not emitted:
            reason = (
                "existing-surveyed-building"
                if building_matches.get(key)
                else "related-site-geometry"
            )
            merged[reason] += 1
        sources.append([key, groups.get(key, key), stages, links, t])
    index, frames = [], []
    for cell, rows in sorted(bins.items()):
        for i in range(0, len(rows), 128):
            frames.append(_write_pack(rows[i : i + 128], out, index))
            if len(frames) == 32:
                _write_bundle(out, (len(index) - 1) // 32, frames)
                frames = []
    if frames:
        _write_bundle(out, (len(index) - 1) // 32, frames)
    (metadata / "index.json").write_bytes(_encode(index) + b"\n")
    _gzip(metadata / "sources.jsonl.gz", sources)
    _gzip(
        metadata / "members.jsonl.gz",
        (
            [parent, child, role, way_tags.get(child, {})]
            for parent, children in sorted(members.items())
            if parent in features
            for child, role in children
        ),
    )
    _gzip(
        metadata / "skipped.jsonl.gz",
        ([k, reason, tags[k]] for k, reason in sorted(skip.items())),
    )
    audit = dict(
        snapshot=SNAPSHOT,
        sha256=SHA256,
        candidates=len(tags),
        included=len(sources) - sum(merged.values()),
        merged=merged,
        skipped=Counter(skip.values()),
        grouped=len(groups),
        frames=len(index),
        rows=sum(map(len, bins.values())),
        kinds=Counter(_kind(tags[k]) for k in features),
    )
    (metadata / "audit.json").write_text(
        json.dumps(audit, indent=2, sort_keys=True) + "\n"
    )


@traced
def bake(planet):
    with planet.open("rb") as stream:
        if hashlib.file_digest(stream, "sha256").hexdigest() != SHA256:
            raise ValueError("planet SHA-256 differs from pin")
    with tempfile.TemporaryDirectory() as tmp:
        temp = Path(tmp)
        extract = temp / "industry.pbf"
        subprocess.run(
            ["osmium", "tags-filter", planet, *FILTERS, "-o", extract], check=True
        )
        assets = temp / "assets"
        metadata = temp / "data"
        assets.mkdir()
        metadata.mkdir()
        _compile(extract, assets, metadata)
        for dest, src in ((ASSETS, assets), (DATA, metadata)):
            dest.mkdir(parents=True, exist_ok=True)
            for f in src.iterdir():
                shutil.copyfile(f, dest / f.name)
        for old in ASSETS.glob("*.ohb"):
            if not (assets / old.name).exists():
                old.unlink()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("planet", type=Path)
    configure(None)
    bake(parser.parse_args().planet)
