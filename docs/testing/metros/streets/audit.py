# /// script
# requires-python = ">=3.11"
# dependencies = ["shapely==2.2.0","numpy==2.5.5","zstandard==0.25.0"]
# ///
"""Measure the street geometry in the shipped packs for metro approaches and skyline districts."""

import argparse
import csv
import gzip
import json
import math
import struct
import sys
from functools import lru_cache
from pathlib import Path

import numpy as np
import zstandard
from shapely import LineString, box, union_all

ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT / "packaging"))
import modern_road_codec  # noqa: E402

METROS = ROOT / "docs/testing/metros"
R = 6371000.0


def bounds(lat, lon, half_m):
    sy = R * math.pi / 180
    sx = sy * math.cos(math.radians(lat))
    return (
        lon - half_m / sx,
        lat - half_m / sy,
        lon + half_m / sx,
        lat + half_m / sy,
    ), np.array([sx, sy])


@lru_cache(128)
def pack(layer, i):
    raw = (ROOT / f"crates/timefly/assets/{layer}-roads/{i}.rds").read_bytes()
    assert raw[:4] == b"TRD1"
    count = struct.unpack_from("<I", raw, 4)[0]
    sizes = struct.unpack_from(f"<{count}I", raw, 8)
    pos = 8 + 4 * count
    frames = []
    for size in sizes:
        frames.append(
            (struct.unpack_from("<4i2d", raw, pos), raw[pos + 32 : pos + size])
        )
        pos += size
    assert pos == len(raw)
    return frames


@lru_cache(384)
def frame(layer, i, j):
    data = zstandard.ZstdDecompressor().decompress(pack(layer, i)[j][1])
    return modern_road_codec.decode(data) if layer == "modern" else json.loads(data)


@lru_cache(2)
def index(layer):
    return json.loads((ROOT / f"data/roads/{layer}/index.json").read_bytes())


def local_rows(layer, lat, lon, half_m, *, streets_only=False):
    area, scale = bounds(lat, lon, half_m)
    region = np.asarray(area) * 1e7

    def overlaps(bounds):
        return (
            bounds[0] <= region[2]
            and bounds[1] <= region[3]
            and bounds[2] >= region[0]
            and bounds[3] >= region[1]
        )

    clip = box(-half_m, -half_m, half_m, half_m)
    anchor = np.array([lon, lat])
    found = []
    for i, b in enumerate(index(layer)):
        if not overlaps(b):
            continue
        for j, (b, _) in enumerate(pack(layer, i)):
            if not overlaps(b):
                continue
            for (
                fid,
                start,
                end,
                width,
                surface,
                crossing,
                uncertain,
                path,
                coords,
            ) in frame(layer, i, j):
                if crossing == 2 or (streets_only and path):
                    continue
                xy = np.asarray(coords)
                if not overlaps((*xy.min(axis=0), *xy.max(axis=0))):
                    continue
                line = LineString((xy * 1e-7 - anchor) * scale).intersection(clip)
                if line.length > 0:
                    found.append((fid, start, end, line))
    return found


def assert_modern_coverage(lat, lon, covered_tiles, half_m=1000):
    west_south_east_north, _ = bounds(lat, lon, half_m)
    west, south, east, north = west_south_east_north

    def tile(latitude, longitude):
        return int((longitude + 180) / 360 * 16384), int(
            (1 - math.asinh(math.tan(math.radians(latitude))) / math.pi) * 8192
        )

    left, top = tile(north, west)
    right, bottom = tile(south, east)
    for x in range(left, right + 1):
        for y in range(top, bottom + 1):
            if (x << 16 | y) not in covered_tiles:
                raise ValueError(f"Modern coverage gap at {lat}, {lon} in tile {x}/{y}")


def district_lengths(output):
    districts = json.loads((ROOT / "data/buildings/modern/districts.json").read_bytes())
    coverage = (ROOT / "data/roads/modern/coverage.bin").read_bytes()
    tiles = {key for (key,) in struct.iter_unpack("<I", coverage)}
    with output.open("w", newline="") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(["district", "latitude", "longitude", "width_m", "surface_streets_m"])
        for district in districts:
            lat, lon = district["center"]
            half = district["half_width_m"]
            assert_modern_coverage(lat, lon, tiles, half)
            streets = local_rows("modern", lat, lon, half, streets_only=True)
            length = union_all([row[3] for row in streets]).length
            writer.writerow([district["name"], lat, lon, 2 * half, round(length, 1)])


def observations():
    metros = json.loads((METROS / "approaches.json").read_bytes()) + [
        json.loads((METROS / "atlas/historical/london-approach.json").read_bytes())
    ]
    with gzip.open(METROS / "atlas/historical/corrections/catalogue.jsonl.gz") as f:
        years = sorted({int(json.loads(row)["year"]) for row in f})
    coverage = (ROOT / "data/roads/modern/coverage.bin").read_bytes()
    covered_tiles = {key for (key,) in struct.iter_unpack("<I", coverage)}
    for metro in metros:
        for c in metro["centres"]:
            for which in ("target", "core"):
                lat, lon = c[which]
                assert_modern_coverage(lat, lon, covered_tiles)
                old = local_rows("historical", lat, lon, 1000)
                modern = local_rows("modern", lat, lon, 1000)
                previous = None
                length = 0
                for year in years:
                    # Every audited window lies inside the modern source coverage.
                    use = modern if year == 2026 else old
                    ids = tuple(
                        i for i, (_, a, b, _) in enumerate(use) if a <= year < b
                    )
                    key = (year == 2026, ids)
                    if key != previous:
                        length = (
                            union_all([use[i][3] for i in ids]).length if ids else 0.0
                        )
                        previous = key
                    yield [
                        metro["id"],
                        c["name"],
                        which,
                        lat,
                        lon,
                        year,
                        round(length, 1),
                        len(ids),
                    ]


def run(out):
    with (
        out.open("wb") as target,
        gzip.GzipFile(filename="", fileobj=target, mode="wb", mtime=0) as stream,
    ):
        import io

        with io.TextIOWrapper(stream, encoding="utf-8", newline="") as csvout:
            w = csv.writer(csvout, lineterminator="\n")
            w.writerow(
                [
                    "metro_id",
                    "approach",
                    "window",
                    "latitude",
                    "longitude",
                    "year",
                    "surface_centreline_m",
                    "clipped_line_pieces",
                ]
            )
            w.writerows(observations())


def segments(geom):
    if geom.is_empty:
        return
    if geom.geom_type == "LineString":
        coords = np.array(geom.coords)
        yield from zip(coords[:-1], coords[1:])
    elif hasattr(geom, "geoms"):
        for child in geom.geoms:
            yield from segments(child)


def compare_streets(references, output):
    from shapely import STRtree, points

    rows = []
    for case in json.loads(gzip.decompress(references.read_bytes())):
        name, lat, lon, year = (case[k] for k in ("district", "lat", "lon", "year"))
        layer = "modern" if year == 2026 else "historical"
        candidates = local_rows(layer, lat, lon, 360, streets_only=True)
        pieces = [
            (a, b)
            for _, start, end, line in candidates
            if start <= year < end
            for a, b in segments(line)
            if np.linalg.norm(b - a) > 0.001
        ]
        starts = np.asarray([a for a, b in pieces]).reshape(-1, 2)
        delta = np.asarray([b - a for a, b in pieces]).reshape(-1, 2)
        lens = np.linalg.norm(delta, axis=1)
        index = STRtree([LineString([a, b]) for a, b in pieces])
        _, scale = bounds(lat, lon, 300)
        anchor = np.array([lon, lat])
        total = 0.0
        hits = np.zeros(2)
        for line in case["coordinates"]:
            xy = (np.asarray(line) - anchor) * scale
            for a, b in zip(xy[:-1], xy[1:]):
                diff = b - a
                length = np.linalg.norm(diff)
                if length < 0.001:
                    continue
                n = math.ceil(length / 3)
                samples = a + (np.arange(n)[:, None] + 0.5) / n * diff
                sample_i, model_i = index.query(
                    points(samples), predicate="dwithin", distance=25.0
                )
                keep = (
                    np.abs(delta[model_i] @ diff)
                    >= math.cos(math.radians(15)) * lens[model_i] * length
                )
                sample_i, model_i = sample_i[keep], model_i[keep]
                off = samples[sample_i] - starts[model_i]
                d = delta[model_i]
                t = np.clip((off * d).sum(axis=1) / lens[model_i] ** 2, 0, 1)
                dist = np.linalg.norm(off - t[:, None] * d, axis=1)
                hits += (
                    np.array(
                        [len(np.unique(sample_i[dist <= tol])) for tol in (12.0, 25.0)]
                    )
                    * length
                    / n
                )
                total += length
        rows.append(
            [
                name,
                year,
                case["source"],
                round(total, 1),
                *[round(v / total * 100, 1) for v in hits],
            ]
        )
    with output.open("w") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(
            [
                "district",
                "year",
                "reference",
                "reference_m",
                "aligned_within_12m_pct",
                "aligned_within_25m_pct",
            ]
        )
        w.writerows(rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument(
        "--districts", action="store_true", help="Measure present-day district streets."
    )
    mode.add_argument(
        "--reference-lines",
        type=Path,
        help="Compare the archived reference lines instead of scanning all dates.",
    )
    args = parser.parse_args()
    if args.districts:
        district_lengths(args.output)
    elif args.reference_lines:
        compare_streets(args.reference_lines, args.output)
    else:
        run(args.output)
