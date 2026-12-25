# /// script
# requires-python = ">=3.11"
# dependencies = ["osmium==4.4.0", "shapely==2.2.0", "numpy==2.5.5", "zstandard==0.25.0"]
# ///
"""Bake the pinned OHM planet into independently loadable building meshes."""

import argparse
import calendar
import gzip
import hashlib
import json
import math
import re
import shutil
import sqlite3
import struct
import subprocess
import tempfile
from collections import Counter, defaultdict
from functools import lru_cache
from pathlib import Path

import osmium
import shapely
import zstandard
from shapely.geometry import Polygon, mapping

from ohm_testbeds import historical_extract
from bake_ohm_settlements import (
    PROJECT,
    _encode,
    _date_value,
    _interval,
    _token,
)
from timefly_bake.log import configure, traced

SNAPSHOT = "https://planet.openhistoricalmap.org/planet/planet-261211_0000.osm.pbf"
SHA256 = "4198aff94224f345636dfb323594f564291e06b545d1c319b32d69744ef70793"
ASSETS = PROJECT / "crates/timefly/assets/ohm-buildings"
DATA = PROJECT / "data/landmarks/ohm"
HISTORIC = "castle monument memorial church temple tower fort manor palace city_gate wayside_shrine ruins building monastery tomb wayside_cross aqueduct pillory".split()
TOWERS = "tower water_tower lighthouse obelisk windmill".split()
LIFE = "ruins construction demolished abandoned razed disused destroyed".split()
FILTERS = [
    "nwr/building",
    "nwr/building:part",
    "nwr/amenity=place_of_worship",
    "nwr/artwork_type=statue,sculpture",
    "nwr/historic=" + ",".join(HISTORIC),
    "nwr/man_made=" + ",".join(TOWERS),
    *["nwr/" + k + ":building" for k in LIFE],
    "r/type=building",
]


def _kind(t):
    for k in LIFE:
        if t.get(k + ":building"):
            return k
    for k in ("building:part", "building"):
        if t.get(k) not in (None, "no"):
            return t[k]
    if t.get("historic") in HISTORIC:
        return t["historic"]
    if t.get("man_made") in TOWERS:
        return t["man_made"]
    if t.get("artwork_type") in ("statue", "sculpture"):
        return t["artwork_type"]
    if t.get("amenity") == "place_of_worship":
        return "place_of_worship"
    return None


@lru_cache(maxsize=32768)
def _span(start, end, start_edtf, end_edtf, fix_start, fix_end):
    tags = dict(
        zip(
            (
                "start_date",
                "end_date",
                "start_date:edtf",
                "end_date:edtf",
                "start_date:fixme",
                "end_date:fixme",
            ),
            (start, end, start_edtf, end_edtf, fix_start, fix_end),
        )
    )
    for key in ("start_date", "end_date"):
        edtf = tags[key + ":edtf"]
        if "/" in edtf:
            tags[key] = ""
    return _interval(tags, "building")


def _dates(t):
    # New York's and Ithaca's building surveys write 0 where they know no year.
    if t.get("start_date", "").strip() == "0" and not t.get("start_date:edtf"):
        t = {k: v for k, v in t.items() if k != "start_date"}
    end = t.get("end_date") or t.get("demolished:date") or t.get("demolition_date", "")
    span = _span(
        t.get("start_date", ""),
        end,
        t.get("start_date:edtf", ""),
        t.get("end_date:edtf", ""),
        t.get("start_date:fixme", ""),
        t.get("end_date:fixme", ""),
    )
    if span in ("arbitrary-date", "unknown-start", "undated"):
        for k in ("as_of_date", "survey:date", "survey_date", "source:date"):
            stamp = t.get(k, "")
            if not stamp:
                continue
            if re.fullmatch(r"\d{8}(?:\d{6})?", stamp):
                stamp = f"{stamp[:4]}-{stamp[4:6]}-{stamp[6:8]}"
            try:
                observed = _date_value(stamp)
            except ValueError:
                continue
            # A lone dated observation supports its year/month/day of observation.
            # A documented closure can bound a longer interval starting at the survey.
            if (end or t.get("end_date:edtf")) and "arbitrary" not in t.get(
                "end_date:fixme", ""
            ).lower():
                return _span(stamp, end, "", t.get("end_date:edtf", ""), "", "")

            year = math.floor(observed)
            days_in_year = 365 + calendar.isleap(year)
            fields = stamp.strip().strip("~?%").lstrip("+-").split("-")
            if len(fields) == 3:
                length = 1
            elif len(fields) == 2:
                length = calendar.monthrange(year, int(fields[1]))[1]
            else:
                length = days_in_year
            end_of_observation = min(2027, observed + length / days_in_year)
            return (
                (observed, end_of_observation)
                if observed < end_of_observation
                else "empty-or-reversed"
            )
    if not isinstance(span, str) and span[0] >= span[1]:
        return "empty-or-reversed"
    return span


def _metres(t, key, levels):
    raw = t.get(key, "")
    match = re.fullmatch(r"([0-9]+(?:\.[0-9]+)?)\s*(m|ft|')?", raw.strip())
    if match:
        return float(match[1]) * (0.3048 if match[2] in ("ft", "'") else 1)
    try:
        return max(0, float(t[levels]) * 3)
    except (KeyError, ValueError):
        return 0


def _form(t, kind):
    values = {
        kind,
        t.get("historic"),
        t.get("man_made"),
        t.get("building"),
        t.get("building:condition"),
    }
    if t.get("ruins") == "yes":
        values.add("ruins")
    for i, kinds in enumerate(
        (
            {"ruins"},
            {"construction"},
            {
                "obelisk",
                "monument",
                "memorial",
                "wayside_shrine",
                "statue",
                "sculpture",
                "wayside_cross",
            },
            set(TOWERS),
            {"church", "temple", "cathedral", "chapel", "place_of_worship"},
            {"castle", "fort", "palace", "city_gate"},
        ),
        1,
    ):
        if values & kinds:
            return i
    return 0


def _record(geom, scale=1e7):
    """Quantized anchor plus delta rings and cap triangles, including all holes."""
    if geom["type"] == "Point":
        x, y = geom["coordinates"]
        return [round(x * scale), round(y * scale), [], []]
    result = []
    for polygon in (
        geom["coordinates"] if geom["type"] == "MultiPolygon" else [geom["coordinates"]]
    ):
        rings = []
        for ring in polygon:
            points = [(round(x * scale), round(y * scale)) for x, y in ring[:-1]]
            points = [p for i, p in enumerate(points) if p != points[i - 1]]
            if len(points) < 3:
                return None
            rings.append(points)
        x, y = rings[0][0]
        if not result:
            ox, oy = x, y
        # The common rectangular footprint needs no GEOS operation.
        if any(abs(x - ox) > 1_800_000_000 for ring in rings for x, _ in ring):
            rings = [
                [
                    (ox + (x - ox + 1_800_000_000) % 3_600_000_000 - 1_800_000_000, y)
                    for x, y in ring
                ]
                for ring in rings
            ]
        hull = rings[0]
        turns = [
            (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0])
            for a, b, c in zip(hull, hull[1:] + hull[:1], hull[2:] + hull[:2])
        ]
        if len(rings) == 1 and len(hull) <= 5 and (min(turns) > 0 or max(turns) < 0):
            tris = [[0, i, i + 1] for i in range(1, len(hull) - 1)]
        else:
            poly = Polygon(hull, rings[1:])
            if not poly.is_valid or poly.area == 0:
                return None
            indices = {p: i for i, p in enumerate(p for ring in rings for p in ring)}
            tris = [
                [indices[tuple(p)] for p in tri.exterior.coords[:3]]
                for tri in shapely.constrained_delaunay_triangles(poly).geoms
            ]
        result.append([[[[a - ox, b - oy] for a, b in ring] for ring in rings], tris])
    return [ox, oy, [r[0] for r in result], [r[1] for r in result]] if result else None


def _relations(path):
    outers, assemblies = {}, {}
    for r in osmium.FileProcessor(path, osmium.osm.RELATION):
        t = dict(r.tags)
        if t.get("type") == "multipolygon" and _kind(t):
            outers[r.id] = [
                m.ref for m in r.members if m.type == "w" and m.role in ("", "outer")
            ]
        if t.get("type") == "building":
            assemblies[r.id] = (
                t,
                [
                    (m.role, _token(m.type, m.ref))
                    for m in r.members
                    if m.role in ("outline", "part")
                ],
            )
    ids = {key for _, members in assemblies.values() for _, key in members}
    tags = {
        _token(o.type_str(), o.id): dict(o.tags)
        for o in osmium.FileProcessor(path).with_filter(
            osmium.filter.IdFilter(k // 4 for k in ids)
        )
    }
    inherited = defaultdict(list)
    for rel, (t, members) in assemblies.items():
        outlines = [
            k
            for role, k in members
            if role == "outline"
            and k in tags
            and not isinstance(_dates(t | tags[k]), str)
        ]
        for role, k in members:
            if k not in tags:
                continue
            parent = {**t, "source:building_relation": f"relation/{rel}"}
            if (
                role == "part"
                and len(outlines) == 1
                and isinstance(_dates(parent | tags[k]), str)
            ):
                outline = tags[outlines[0]]
                parent = {
                    **{
                        key: value
                        for key, value in outline.items()
                        if key.startswith(
                            (
                                "start_date",
                                "end_date",
                                "source",
                                "license",
                                "licence",
                                "attribution",
                            )
                        )
                    },
                    **parent,
                    "source:building_outline": str(outlines[0]),
                }
            if role == "part":
                parent["building:part"] = "yes"
            else:
                parent.setdefault("building", "yes")
            inherited[k].append(parent)
    # A component reused by several assemblies inherits only their common evidence.
    parents = {
        k: {
            tag: value
            for tag, value in choices[0].items()
            if all(choice.get(tag) == value for choice in choices[1:])
        }
        for k, choices in inherited.items()
    }
    return outers, parents, assemblies


@traced
def collect(path, db, provenance, audit):
    outers, parents, assemblies = _relations(path)
    db.execute(
        "create table mergers(child integer,parent integer,reason text, start real,end real)"
    )
    included_relations = []
    catalog = {}
    missing = set()
    skipped = {}
    for o in osmium.FileProcessor(path).with_filter(osmium.filter.EmptyTagFilter()):
        key = _token(o.type_str(), o.id)
        if _kind(o.tags) or key in parents or (o.is_relation() and o.id in assemblies):
            missing.add(key)
    audit["candidates"] = len(missing)
    db.execute(
        "create table features(id integer primary key, cell integer, row blob, detail integer)"
    )
    attrs = [
        "osmium",
        "export",
        "-a",
        "type,id",
        "-f",
        "geojsonseq",
        "--geometry-types=point,polygon",
        path,
    ]
    with subprocess.Popen(attrs, stdout=subprocess.PIPE) as proc:
        for line in proc.stdout:
            f = json.loads(line[1:])
            t, geom = f["properties"], f["geometry"]
            k, n = t["@type"][0], t["@id"]
            key = _token(k, n)
            parent = parents.get(key, {})
            date_tags = parent | t
            kind = _kind(date_tags)
            if not kind or (k == "r" and n in assemblies):
                continue
            missing.remove(key)
            audit["exported"] += 1
            span = _dates(date_tags)
            licence = date_tags.get("license", date_tags.get("licence", "CC0"))
            if any(
                word in licence.upper() for word in ("-NC", "-ND", "NONCOMMERCIAL")
            ) or not any(
                s in licence.upper()
                for s in (
                    "CC0",
                    "CC BY",
                    "CC-BY",
                    "PUBLIC DOMAIN",
                    "ODBL",
                    "DL-DE/BY",
                    "DL-DE-BY",
                    "DL-DE/",
                    "DATENLIZENZ",
                    "COPYRIGHT EXPIRED",
                )
            ):
                reason = "unresolved-licence"
            elif isinstance(span, str):
                reason = span
            elif (
                kind in ("demolished", "razed", "destroyed", "abandoned", "disused")
                and not date_tags.get("end_date")
                and not date_tags.get("end_date:edtf")
                and not date_tags.get("demolished:date")
                and not date_tags.get("demolition_date")
            ):
                reason = "missing-removal-date"
            elif t.get("memorial") in ("plaque", "stolperstein") and not t.get(
                "building"
            ):
                reason = "surface-marker"
            elif t.get("historic") == "ship":
                reason = "ship"
            else:
                reason = None
            if reason:
                skipped[key] = reason
                continue
            coords = _record(geom)
            if coords is None:
                skipped[key] = "invalid-polygon"
                continue
            if k == "r" and n in outers:
                included_relations.append((n, span))
            x, y, polys, tris = coords
            src = {
                a: v
                for a, v in date_tags.items()
                if a.startswith(
                    (
                        "source",
                        "attribution",
                        "license",
                        "licence",
                        "start_date",
                        "end_date",
                        "ref:",
                    )
                )
                or a
                in (
                    "name",
                    "operator",
                    "wikidata",
                    "copyright",
                    "as_of_date",
                    "survey_date",
                    "survey:date",
                    "demolition_date",
                    "demolished:date",
                    "ruins:start_date",
                    "building",
                    "building:part",
                    "historic",
                    "man_made",
                    "amenity",
                    "height",
                    "min_height",
                    "width",
                    "length",
                    "building:levels",
                    "building:min_level",
                    "roof:shape",
                    "roof:height",
                )
            }
            src["license"] = licence
            encoded = _encode(src)
            idx = catalog.get(encoded)
            if idx is None:
                idx = len(catalog)
                catalog[encoded] = idx
                provenance.write(_encode([idx, src]) + b"\n")
            h = _metres(t, "height", "building:levels")
            low = _metres(t, "min_height", "building:min_level")
            row = [
                key,
                *span,
                x,
                y,
                polys,
                tris,
                round(h, 2),
                round(low, 2),
                _form(t, kind),
                idx,
                int(date_tags.get("building:part", "no") != "no"),
                _metres(t, "width", ""),
                _metres(t, "length", ""),
                {"flat": 1, "gabled": 2, "hipped": 3, "pyramidal": 4}.get(
                    t.get("roof:shape"), 0
                ),
                _metres(t, "roof:height", ""),
            ]
            # Group by the cell containing the anchor. Each frame is indexed by its full extents.
            cell = (math.floor(y / 1e6) + 900) * 3600 + math.floor(x / 1e6) + 1800
            db.execute(
                "insert into features values(?,?,?,?)",
                (key, cell, _encode(row), int(bool(row[11]) or not polys)),
            )
        if proc.wait():
            raise RuntimeError("osmium export failed")
    for rel, (_, members) in assemblies.items():
        joined = False
        for _, key in members:
            found = db.execute("select row from features where id=?", (key,)).fetchone()
            if found:
                member = json.loads(found[0])
                db.execute(
                    "insert into mergers values(?,?,?,?,?)",
                    (_token("r", rel), key, "building-assembly", *member[1:3]),
                )
                joined = True
        missing.remove(_token("r", rel))
        if joined:
            audit["merged"]["building-assembly"] += 1
        else:
            skipped[_token("r", rel)] = "no-usable-assembly-members"
    skipped.update((key, "missing-area-or-location") for key in missing)
    audit["skipped"] = Counter(skipped.values())
    for n, span in included_relations:
        for way in outers[n]:
            key = _token("w", way)
            rec = db.execute("select row from features where id=?", (key,)).fetchone()
            if rec:
                r = json.loads(rec[0])
                if r[1] < span[1] and span[0] < r[2]:
                    db.execute(
                        "insert into mergers values(?,?,?,?,?)",
                        (key, _token("r", n), "multipolygon-outer", *span),
                    )
    db.execute("create index spatial on features(cell)")
    db.commit()
    return skipped


def _polygon(row):
    x, y = row[3:5]
    polys = [
        Polygon(
            [(x + a, y + b) for a, b in rings[0]],
            [[(x + a, y + b) for a, b in ring] for ring in rings[1:]],
        )
        for rings in row[5]
    ]
    return shapely.union_all(polys)


def _cells(bounds):
    x0, y0, x1, y1 = bounds
    return (
        (x, y)
        for x in range(math.floor(x0 / 1e6), math.floor(x1 / 1e6) + 1)
        for y in range(math.floor(y0 / 1e6), math.floor(y1 / 1e6) + 1)
    )


def _cut_parts(parent, poly, parts):
    """Keep the uncovered outline in each distinct period of its grounded parts."""
    times = sorted(
        {
            parent[1],
            parent[2],
            *[max(parent[1], p[1]) for p, _ in parts],
            *[min(parent[2], p[2]) for p, _ in parts],
        }
    )
    for a, b in zip(times, times[1:]):
        active = [geom for p, geom in parts if p[1] <= a < p[2]]
        rec = parent.copy()
        rec[1:3] = a, b
        if active:
            rest = poly.difference(shapely.union_all(active), grid_size=1)
            polygons = [
                g
                for g in shapely.get_parts(rest)
                if g.geom_type == "Polygon" and g.area > 0
            ]
            if not polygons:
                continue
            coords = _record(mapping(shapely.MultiPolygon(polygons)), scale=1)
            if coords is None:
                raise ValueError(f"invalid remainder for {parent[0]}")
            rec[3:7] = coords
        yield rec


def _detail_index(db):
    details = defaultdict(list)
    for (raw,) in db.execute("select row from features where detail=1"):
        r = json.loads(raw)
        if r[5]:
            geom = _polygon(r)
        else:
            geom = shapely.Point(r[3], r[4])
        for cell in _cells(geom.bounds):
            details[cell].append((r, geom))
    return details


def _reconcile(row, details, sources, merged, links):
    if not row[5] or row[11]:
        return [row]
    x, y = row[3:5]
    points = [(x + a, y + b) for poly in row[5] for ring in poly for a, b in ring]
    xs, ys = zip(*points)
    nearby = {
        r[0]: (r, g)
        for cell in _cells((min(xs), min(ys), max(xs), max(ys)))
        for r, g in details.get(cell, ())
        if row[1] < r[2] and row[2] > r[1]
    }
    if not nearby:
        return [row]
    poly = _polygon(row)
    parts = []
    for detail, geom in nearby.values():
        if not poly.covers(geom):
            continue
        if detail[11] and detail[8] == 0 and detail[5]:
            parts.append((detail, geom))
        elif not detail[5] and row[1] <= detail[1] and row[2] >= detail[2]:
            a, b = sources[row[10]], sources[detail[10]]
            if any(a.get(k) and a[k] == b.get(k) for k in ("wikidata", "name")):
                if detail[0] not in merged:
                    merged.add(detail[0])
                    links.write(
                        _encode([detail[0], row[0], "point-in-footprint"]) + b"\n"
                    )
    if not parts:
        return [row]
    result = list(_cut_parts(row, poly, parts))
    for part, _ in parts:
        links.write(_encode([row[0], part[0], "outline-with-part"]) + b"\n")
    return result


def _write_pack(rows, out, index):
    coords = [
        (x + dx, y + dy)
        for _, _, _, x, y, polys, *_ in rows
        for dx, dy in ([p for poly in polys for ring in poly for p in ring] or [[0, 0]])
    ]
    xs, ys = zip(*coords)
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
    return zstandard.ZstdCompressor(level=10).compress(_encode(rows))


def _write_bundle(out, number, frames):
    # Each subframe can be decompressed independently after one geographic download.
    header = struct.pack("<I", len(frames)) + struct.pack(
        f"<{len(frames)}I", *map(len, frames)
    )
    (out / f"{number}.ohb").write_bytes(header + b"".join(frames))


def _split_stages(rec, tags):
    stages = []
    try:
        built = _date_value(tags.get("start_date:construction", ""))
        if built < rec[1] and rec[9] not in (1, 2):
            early = rec.copy()
            early[1:3] = built, rec[1]
            early[9] = 2
            stages.append(early)
    except ValueError:
        pass
    try:
        ruins = _date_value(tags.get("ruins:start_date", ""))
        if rec[1] < ruins < rec[2]:
            standing, ruin = rec.copy(), rec.copy()
            standing[2], ruin[1], ruin[9] = ruins, ruins, 1
            return [*stages, standing, ruin]
    except ValueError:
        pass
    return [*stages, rec]


def _uncovered(row, exclusions):
    start = row[1]
    for a, b in sorted(exclusions):
        if b <= start or a >= row[2]:
            continue
        if start < a:
            yield [row[0], start, a, *row[3:]]
        start = max(start, b)
    if start < row[2]:
        yield [row[0], start, row[2], *row[3:]]


def _curated_buildings():
    """Mapped outlines whose first vertex can lie outside their landmark base."""
    entries = (
        ("w", 198_757_929, "oriental-pearl-tower"),
        ("w", 198_757_933, "shanghai-convention-center"),
        ("w", 198_757_934, "aurora-plaza"),
        ("w", 198_552_980, "space-needle"),
        ("w", 200_160_737, "carthage-baths"),
        # Chapel of St Thomas on the Bridge lies east of Old London Bridge's 28 m footprint.
        ("w", 198_639_963, "crossing-old-london"),
        ("n", 2_093_040_848, "crossing-old-london"),
        # OHM Pharos of Alexandria (Q43244, 110 m, -283..1303) sits east of pharos-qaitbay's anchor.
        ("w", 199_888_766, "pharos-qaitbay"),
    )
    return _encode({str(_token(kind, oid)): name for kind, oid, name in entries}) + b"\n"


@traced
def pack(db, out, metadata, audit):
    details = _detail_index(db)
    with gzip.open(metadata / "sources.jsonl.gz", "rb") as src:
        sources = dict(json.loads(line) for line in src)
    points = set()
    db.execute("create table resolved(cell integer, id integer, row blob)")
    with (
        (metadata / "merges.jsonl.gz").open("wb") as stream,
        gzip.GzipFile(filename="", fileobj=stream, mode="wb", mtime=0) as links,
    ):
        covered = defaultdict(list)
        for child, parent, reason, a, b in db.execute(
            "select * from mergers order by child,parent"
        ):
            links.write(_encode([child, parent, reason, a, b]) + b"\n")
            if reason == "multipolygon-outer":
                covered[child].append((a, b))
        for cell, raw in db.execute("select cell,row from features order by cell,id"):
            rec = json.loads(raw)
            surviving = [
                r
                for stage in _split_stages(rec, sources[rec[10]])
                for r in _uncovered(stage, covered.get(rec[0], ()))
            ]
            if not surviving:
                audit["merged"]["multipolygon-outer"] += 1
                continue
            rows = [
                r
                for stage in surviving
                for r in _reconcile(stage, details, sources, points, links)
            ]
            if rows:
                audit["included"] += 1
            else:
                audit["merged"]["outline-covered-by-parts"] += 1
            db.executemany(
                "insert into resolved values(?,?,?)",
                ((cell, r[0], _encode(r)) for r in rows),
            )
        audit["merged"]["point-in-footprint"] = len(points)
        audit["included"] -= len(points)
    db.execute("create index ready on resolved(cell,id)")
    index, batch, frames = [], [], []
    last = None
    for cell, key, raw in db.execute(
        "select cell,id,row from resolved order by cell,id"
    ):
        if key in points:
            continue
        if cell != last or len(batch) >= 512:
            if batch:
                frames.append(_write_pack(batch, out, index))
                if len(frames) == 32:
                    _write_bundle(out, len(index) // 32 - 1, frames)
                    frames = []
            batch = []
            last = cell
        batch.append(json.loads(raw))
    if batch:
        frames.append(_write_pack(batch, out, index))
    if frames:
        _write_bundle(out, (len(index) - 1) // 32, frames)
    (metadata / "curated_buildings.json").write_bytes(_curated_buildings())
    (metadata / "index.json").write_bytes(_encode(index) + b"\n")
    audit["indexed_frames"] = len(index)
    audit["packs"] = math.ceil(len(index) / 32)


def _linked_sources(planet, metadata):
    """Retain both source identities even when a component has no independent mesh."""
    with gzip.open(metadata / "merges.jsonl.gz", "rb") as stream:
        keys = {key for line in stream for key in json.loads(line)[:2]}
    selected = osmium.FileProcessor(planet).with_filter(
        osmium.filter.IdFilter(key // 4 for key in keys)
    )
    with (
        (metadata / "linked-sources.jsonl.gz").open("wb") as out,
        gzip.GzipFile(filename="", fileobj=out, mode="wb", mtime=0) as gz,
    ):
        for obj in selected:
            key = _token(obj.type_str(), obj.id)
            if key in keys:
                gz.write(_encode([key, dict(obj.tags)]) + b"\n")


@traced
def bake(planet):
    with planet.open("rb") as stream:
        if hashlib.file_digest(stream, "sha256").hexdigest() != SHA256:
            raise ValueError("planet SHA-256 differs from pin")
    DATA.mkdir(parents=True, exist_ok=True)
    ASSETS.mkdir(parents=True, exist_ok=True)
    audit = dict(
        snapshot=SNAPSHOT,
        sha256=SHA256,
        skipped=Counter(),
        merged=Counter(),
        exported=0,
        included=0,
    )
    with tempfile.TemporaryDirectory() as temp:
        metadata, assets = Path(temp) / "metadata", Path(temp) / "assets"
        metadata.mkdir()
        assets.mkdir()
        path = Path(temp) / "extract.pbf"
        historical_extract(planet, FILTERS, path)
        db = sqlite3.connect(Path(temp) / "rows.db")
        with (
            (metadata / "sources.jsonl.gz").open("wb") as out,
            gzip.GzipFile(filename="", fileobj=out, mode="wb", mtime=0) as gz,
        ):
            skipped = collect(path, db, gz, audit)
        with (
            (metadata / "skipped.jsonl.gz").open("wb") as stream,
            gzip.GzipFile(filename="", fileobj=stream, mode="wb", mtime=0) as gz,
        ):
            for key, reason in sorted(skipped.items()):
                gz.write(_encode([key, reason]) + b"\n")
        pack(db, assets, metadata, audit)
        _linked_sources(path, metadata)
        db.close()
        assert (
            audit["included"]
            + sum(audit["merged"].values())
            + sum(audit["skipped"].values())
            == audit["candidates"]
        )
        (metadata / "audit.json").write_text(
            json.dumps(audit, indent=2, sort_keys=True) + "\n"
        )
        # Publish the manifest only once every pack has been produced.
        for dest, directory in ((ASSETS, assets), (DATA, metadata)):
            for file in sorted(directory.iterdir()):
                shutil.move(file, dest / file.name)
        for old in ASSETS.glob("*.ohb"):
            if old.stem.isdecimal() and int(old.stem) >= audit["packs"]:
                old.unlink()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("planet", type=Path)
    configure(None)
    bake(parser.parse_args().planet)
