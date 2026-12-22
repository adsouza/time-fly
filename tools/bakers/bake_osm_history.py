"""Bake selected OSM dates in the game's streaming survey format."""

import argparse
from collections import Counter, defaultdict
from contextlib import contextmanager
import io
import json
import math
from pathlib import Path
import sqlite3
import struct
import tempfile

import zstandard
from bake_ohm_buildings import (
    _form,
    _kind,
    _metres,
    _record,
    _split_stages,
    _uncovered,
    _write_pack,
)
from bake_ohm_roads import RoadWriter, _highway, _road_style, bundle_roads
from select_dated_osm import loads, dumps
from stream_dated_osm import URL, ETAG
from timefly_bake.log import traced

# Keep OSM identities distinct from the OHM IDs used for landmarks and industry.
OSM = 1 << 48
COORD = struct.Struct("<ii2d")


def _read(path):
    with (
        path.open("rb") as src,
        zstandard.ZstdDecompressor().stream_reader(src) as reader,
    ):
        for line in io.BufferedReader(reader):
            yield loads(line)


@contextmanager
def _ledger(path):
    with (
        path.open("wb") as raw,
        zstandard.ZstdCompressor(level=6).stream_writer(raw) as out,
    ):
        yield out


def _height(t, key, levels):
    value = _metres(t, key, levels)
    return round(value, 2) if 0 < value <= 2000 else 0


def _structure(key, span, tags, geom):
    if "removed:building" in tags:
        tags = {**tags, "building": tags["removed:building"]}
    shape = _record(geom)
    if not shape:
        return None
    x, y, polygons, triangles = shape
    # Exclude degenerate and implausibly large meshes before indexing.
    if any(
        abs(dx) > 1000000 or abs(dy) > 1000000
        for polygon in polygons
        for ring in polygon
        for dx, dy in ring
    ):
        return None
    return [
        OSM + key,
        *span,
        *shape,
        _height(tags, "height", "building:levels"),
        _height(tags, "min_height", "building:min_level"),
        _form(tags, _kind(tags)),
        0,
        int(tags.get("building:part", "no") != "no"),
        _height(tags, "width", ""),
        _height(tags, "length", ""),
        {"flat": 1, "gabled": 2, "hipped": 3, "pyramidal": 4}.get(
            tags.get("roof:shape"), 0
        ),
        _height(tags, "roof:height", ""),
    ]


def _placeholder(tags):
    # Some bulk imports use zero, one or a signed age for modern homes, and the
    # Dutch building register 1005 for a year it doesn't know.
    # Require a padded calendar year for these ambiguous short values.
    raw = tags.get("start_date", "").strip()
    return raw in ("0000", "0", "1", "1005") or (
        raw.startswith("+") and raw[1:].isdigit() and len(raw) < 5
    )


def _stage_records(path, db, ledger, stats):
    covered = defaultdict(list)
    db.execute("create table features(cell integer, id integer, data blob)")
    for choice, key, span, tags, geom, members in _read(path):
        if _placeholder(tags):
            stats["placeholder-year"] += 1
            continue
        row = _structure(key, span, tags, geom)
        if row is None:
            stats["invalid-geometry"] += 1
            continue
        for member in members:
            covered[OSM + member].append(span)
        cell = (row[4] // 500000 + 1800) * 7200 + row[3] // 500000 + 3600
        db.execute(
            "insert into features values(?,?,?)",
            (cell, row[0], dumps([choice, _split_stages(row, tags)])),
        )
        ledger.write(
            dumps(
                [
                    key,
                    tags.get("start_date"),
                    tags.get("start_date:edtf"),
                    tags.get("end_date"),
                    tags.get("end_date:edtf"),
                ]
            )
            + b"\n"
        )
    db.execute("create index ordered on features(cell,id)")
    db.commit()
    return covered


def _buildings(path, out, assets, temp, coords):
    stats = Counter()
    db = sqlite3.connect(temp)
    with _ledger(out / "dates.jsonl.zst") as ledger:
        covered = _stage_records(path, db, ledger, stats)
    frames, rows = [], []

    def flush():
        bounds = []
        payload = _write_pack(rows, assets, bounds)
        frames.append((bounds[0], payload))
        rows.clear()

    previous = None
    for cell, key, blob in db.execute(
        "select cell,id,data from features order by cell,id"
    ):
        choice, stages = loads(blob)
        parts = [r for stage in stages for r in _uncovered(stage, covered.get(key, ()))]
        if not parts:
            stats["merged-outer"] += 1
            continue
        stats["included." + choice] += 1
        for r in parts:
            if rows and (previous != cell or len(rows) >= 256):
                flush()
            rows.append(r)
            previous = cell
            if choice == "world":
                coords.write(COORD.pack(r[3], r[4], r[1], r[2]))
            stats["stages"] += 1
    if rows:
        flush()
    db.close()
    stats["frames"] = bundle_roads(frames, assets, out, extension="ohb")
    return stats


def _roads(path, out, assets, temp, coords):
    stats = Counter()
    writer = RoadWriter(temp)
    with _ledger(out / "dates.jsonl.zst") as ledger:
        for choice, key, span, t, geom, _ in _read(path):
            if _placeholder(t):
                stats["placeholder-year"] += 1
                continue
            points = [[round(x * 1e7), round(y * 1e7)] for x, y in geom["coordinates"]]
            if len(set(map(tuple, points))) < 2:
                stats["invalid-geometry"] += 1
                continue
            style = _road_style(_highway(t), t)
            writer.line(OSM + key, span, style, points)
            stats["included." + choice] += 1
            if choice == "world":
                coords.write(COORD.pack(*points[0], *span))
            ledger.write(
                dumps(
                    [
                        key,
                        t.get("start_date"),
                        t.get("start_date:edtf"),
                        t.get("end_date"),
                        t.get("end_date:edtf"),
                    ]
                )
                + b"\n"
            )
    stats["frames"] = writer.finish(assets, out)
    return stats


@traced
def bake(layer, source, root, scratch):
    out = root / "data/osm/history" / layer
    assets = root / "crates/timefly/assets" / ("osm-" + layer)
    for directory in (out, assets, scratch):
        directory.mkdir(parents=True, exist_ok=True)
    process = {"roads": _roads, "buildings": _buildings}[layer]
    with (
        tempfile.TemporaryDirectory(dir=scratch) as d,
        (scratch / (layer + ".coords")).open("wb") as coords,
    ):
        stats = process(
            source / (layer + ".zst"), out, assets, Path(d) / "rows.db", coords
        )
    stats["packs"] = math.ceil(stats["frames"] / 32)
    selection = json.loads((source / "selection.json").read_bytes())
    audit = dict(
        snapshot=URL,
        etag=ETAG,
        records=stats,
        selection={k: v for k, v in selection.items() if k.startswith(layer + ".")},
    )
    (out / "audit.json").write_text(json.dumps(audit, sort_keys=True, indent=2) + "\n")
    print(stats, flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("layer", choices=["buildings", "roads"])
    parser.add_argument("source", type=Path)
    parser.add_argument("root", type=Path)
    parser.add_argument("scratch", type=Path)
    args = parser.parse_args()
    bake(args.layer, args.source, args.root, args.scratch)
