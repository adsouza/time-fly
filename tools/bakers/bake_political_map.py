# /// script
# requires-python = ">=3.12"
# dependencies = ["osmium==4.4.0", "shapely==2.2.0", "numpy==2.5.5", "zstandard==0.25.0"]
# ///
"""Build the flight map from the verified political survey, without rereading the planet."""

import gzip
import json
import math
import re
import struct
from collections import defaultdict
from pathlib import Path

import numpy as np
import shapely
import zstandard
from shapely.geometry import Polygon, box

from bake_ohm_political import DATA, PROJECT
from bake_ohm_settlements import _encode
from timefly_bake.log import configure, traced

OUT = PROJECT / "crates/timefly/assets/ohm-political"
COMP = zstandard.ZstdCompressor(level=9)
LAND = {
    "city": 6.0,
    "town": 4.0,
    "borough": 4.0,
    "village": 2.0,
    "hamlet": 1.0,
    "suburb": 1.5,
    "quarter": 1.0,
    "neighbourhood": 0.75,
    "locality": 1.0,
}
NON_SETTLEMENT_PLACES = {
    "square",
    "city_block",
    "plot",
    "farm",
    "polder",
    "island",
    "islet",
    "sea",
    "ocean",
    "state",
    "county",
    "country",
    "region",
    "province",
    "territory",
}
LANG = re.compile(r"name:([a-z]{2,3}(?:-[\w-]+)?)$")


def _rows(name):
    with gzip.open(DATA / name, "rt", encoding="utf-8") as file:
        yield from map(json.loads, file)


def _poly(raw):
    if raw[:1] == b"W":
        return shapely.from_wkb(raw[1:])
    assert raw[:1] == b"D"
    count = int.from_bytes(raw[1:5], "little")
    sizes = np.frombuffer(raw, "<u4", count=count, offset=5)
    planes = np.frombuffer(raw, "u1", offset=5 + 4 * count).reshape(2, 4, -1)
    delta = planes.transpose(0, 2, 1).copy().view("<i4").reshape(2, -1).T
    rings = [
        np.cumsum(r, axis=0) / 1e7
        for r in np.split(delta, np.cumsum(sizes)[:-1].astype(int))
    ]
    return Polygon(rings[0], rings[1:])


def _cell(x, y):
    return min(35, max(0, math.floor((x + 180) / 10))), min(
        17, max(0, math.floor((y + 90) / 10))
    )


def _cells(bounds):
    a, b, c, d = bounds
    x, y = _cell(a, b)
    u, v = _cell(c, d)
    return [(i, j) for i in range(x, u + 1) for j in range(y, v + 1)]


def _names(t):
    names = {m[1]: v for k, v in t.items() if (m := LANG.fullmatch(k))}
    names[""] = t.get("name") or t.get("name:en") or next(iter(names.values()), "")
    return names


def _uncertain(t):
    return any(
        any(ch in t.get(k, "") for ch in "~?%/")
        for k in ("start_date", "end_date", "start_date:edtf", "end_date:edtf")
    )


def _rings(poly, scale):
    return [
        np.rint(np.asarray(r.coords)[:-1] * scale).astype(np.int32)
        for r in (poly.exterior, *poly.interiors)
    ]


def _pack_geometry(header, parts):
    # Each part starts with its ring count, then (count, interleaved i32 deltas) per ring.
    head = _encode(header)
    return COMP.compress(struct.pack("<I", len(head)) + head + b"".join(parts))


def _bytes(rings):
    pieces = [struct.pack("<I", len(rings))]
    for r in rings:
        xy = r.astype("<i4", copy=True)
        xy[1:] -= xy[:-1]
        pieces += [struct.pack("<I", len(xy)), xy.tobytes()]
    return b"".join(pieces)


def _pieces(geom):
    if geom.geom_type == "Polygon":
        if not geom.is_empty:
            yield geom
    elif hasattr(geom, "geoms"):
        for g in geom.geoms:
            yield from _pieces(g)


@traced
def bake():
    OUT.mkdir(exist_ok=True)
    areas = list(_rows("areas.jsonl.gz"))
    blocks = list(_rows("blocks.jsonl.gz"))
    points = defaultdict(list)
    cities = []
    histories = defaultdict(list)
    identities = []
    owners = defaultdict(list)
    features = []
    for r in _rows("features.jsonl.gz"):
        t = r["tags"]
        names = _names(t)
        lo, hi = r["span"]
        if r["kind"] == "place":
            if t.get("place") in NON_SETTLEMENT_PLACES:
                continue
            lon, lat = r["point"]
            radius = LAND.get(t.get("place"), 0.75)
            row = [lon, lat, radius, lo, hi, names, _uncertain(t), r["id"]]
            if t.get("place") in ("city", "town"):
                population = t.get("population", "").replace(",", "")
                cities.append(
                    [
                        lon,
                        lat,
                        lo,
                        hi,
                        t["place"] == "city",
                        int(population)
                        if population.isascii()
                        and population.isdigit()
                        and len(population) < 12
                        else 0,
                        names,
                        _uncertain(t),
                    ]
                )
            if r["id"].startswith("n") and t.get("place") in LAND and t.get("wikidata"):
                histories[t["wikidata"]].append([lo, hi, names, _uncertain(t)])
            # A place can label a nearby fly across a cell edge or the date line.
            dy = radius / 110
            dx = min(
                180, dy / max(0.00001, math.cos(math.radians(min(90, abs(lat) + dy))))
            )
            cells = set()
            for shift in (-360, 0, 360):
                a, b = lon + shift - dx, lon + shift + dx
                if a <= 180 and b >= -180:
                    cells.update(_cells((a, lat - dy, b, lat + dy)))
            for cell in cells:
                points[cell].append(row)
            continue
        try:
            level = int(t.get("admin_level", 0))
        except ValueError:
            level = 0
        claimants = list(
            dict.fromkeys(
                v
                for k, v in sorted(t.items())
                if k == "claimed_by"
                or k.startswith(("claimed_by:", "territory:claimant:"))
            )
        )
        claim = (
            t.get("disputed") == "yes"
            or t.get("boundary") in ("disputed", "claim")
            or bool(claimants)
        )
        identities.append(t.get("wikidata"))
        feature = len(features)
        features.append(
            [lo, hi, level, claim, _uncertain(t), names, r["id"], ", ".join(claimants)]
        )
        for a in r["areas"]:
            owners[a].append(feature)

    # A municipal boundary can span a documented rename. Reuse point names
    # only for the same identity and a corroborated name, never for claims
    # which may deliberately share another jurisdiction's identifier.
    for feature, identity in zip(features, identities):
        history = histories.get(identity, [])
        primary = {row[2][""] for row in history}
        related = not feature[3] and len(primary) > 1 and feature[5][""] in primary
        feature.append(
            sorted(
                (
                    row
                    for row in history
                    if related and row[0] < feature[1] and feature[0] < row[1]
                ),
                key=lambda row: row[0],
                reverse=True,
            )
        )
    # Process each distinct survey component once. Spool tile geometry on disk
    # while grouping multiple dated observations that share that component.
    import tempfile

    with tempfile.TemporaryDirectory() as scratch:
        spool = Path(scratch)
        rows = defaultdict(list)
        outlines = []
        overview_parts = []
        file = None
        shard_id = block_id = None
        for i, (bi, offset, size, *bounds) in enumerate(areas):
            if i not in owners:
                continue
            if bi != block_id:
                s, start, length = blocks[bi]
                if s != shard_id:
                    if file is not None:
                        file.close()
                    file = (DATA / f"areas-{s:02d}.bin").open("rb")
                    shard_id = s
                file.seek(start)
                block = zstandard.ZstdDecompressor().decompress(file.read(length))
                block_id = bi
            p = _poly(block[offset : offset + size])
            relevant = [
                k for k in owners[i] if 0 < features[k][2] <= 4 or features[k][3]
            ]
            if relevant:
                # Rings draw on the unclipped globe so tile edges never become borders.
                poly = p.simplify(0.08, preserve_topology=True)
                if max(bounds[2] - bounds[0], bounds[3] - bounds[1]) >= 0.025:
                    outlines.append([bounds, relevant])
                    overview_parts.append(_bytes(_rings(poly, 100000)))
            cells = _cells(bounds)
            for x, y in cells:
                rect = box(x * 10 - 180, y * 10 - 90, x * 10 - 170, y * 10 - 80)
                g = p if len(cells) == 1 else p.intersection(rect)
                for piece in _pieces(g):
                    rows[x, y].append([piece.bounds, owners[i]])
                    with (spool / f"{x}-{y}").open("ab") as dst:
                        dst.write(_bytes(_rings(piece, 1e7)))
        if file is not None:
            file.close()
        available = []
        for x, y in sorted(points.keys() | rows.keys()):
            geom = spool / f"{x}-{y}"
            # Remap owner IDs locally so a flight fetches only the names for this tile.
            used = sorted({k for _, ks in rows[x, y] for k in ks})
            ids = {k: n for n, k in enumerate(used)}
            header = [
                [features[k] for k in used],
                points[x, y],
                [[b, [ids[k] for k in ks]] for b, ks in rows[x, y]],
            ]
            (OUT / f"{x}-{y}.opm").write_bytes(
                _pack_geometry(header, [geom.read_bytes()] if geom.exists() else [])
            )
            spans = [(features[k][0], features[k][1]) for k in used] + [
                (p[3], p[4]) for p in points[x, y]
            ]
            available.append(
                [
                    y * 36 + x,
                    math.floor(min(a for a, _ in spans)),
                    math.ceil(max(b for _, b in spans)),
                ]
            )
        used = sorted({k for _, ks in outlines for k in ks})
        ids = {k: n for n, k in enumerate(used)}
        # Only date, level and dispute status affect the globe's lines.
        header = [
            [features[k][:4] for k in used],
            [[b, [ids[k] for k in ks]] for b, ks in outlines],
        ]
        header.append(cities)
        (OUT / "globe.opg").write_bytes(_pack_geometry(header, overview_parts))
        (DATA / "cells.json").write_bytes(_encode(sorted(available)) + b"\n")


if __name__ == "__main__":
    configure(None)
    bake()
