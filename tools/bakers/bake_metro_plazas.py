# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy","scipy","pyarrow","fsspec","aiohttp","requests","shapely==2.2.0","zstandard==0.25.0"]
# ///
"""Plazas for the mapped car parks of city cores (`data/buildings/modern/grounds.bin`, kind 6).

Tony, 2026-12-18: "I'd prefer not to depict infrastructure dedicated to private automobiles",
then "Keep what exists, especially in suburbs, but let's use plazas over parking lots in city
cores." So a mapped car park (`bake_metro_grounds.py`, kind 1) whose neighbourhood is built up
like a city core becomes a plaza (kind 6), which the game paves pale with planting beds
(`crates/timefly_core/src/settlement/city/mapped_grounds.rs`); the suburbs' keep their asphalt.

A neighbourhood's build-up is its floor area ratio: the surveyed buildings' volume within
`RADIUS_M` of the car park's centre (the pinned `modern-buildings` packs, `fetch_modern.py`),
over `STOREY_M` a storey, divided by the circle's area. A car park whose ratio is at least
`CORE_FAR` is a city core's. Detached suburbs stand near 0.2, terraced inner suburbs under 1,
and the cores well over: see `README.md` beside the table for the measured places.

Run after `bake_metro_grounds.py`; it rewrites the table in place (a car park already a plaza
stays one):

    uv run --script packaging/bake_metro_plazas.py data/buildings/modern/grounds.bin PACKS_DIR
"""

import argparse
import json
import math
from pathlib import Path
import struct
import sys

import numpy as np
import zstandard
from scipy.spatial import cKDTree

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bake_metro_cemeteries as cemeteries  # noqa: E402
import bake_metro_grounds as grounds  # noqa: E402

from timefly_bake.log import traced  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
CAR_PARK, PLAZA = 1, 6
# The neighbourhood measured round a car park (m): a few blocks each way.
RADIUS_M = 250.0
# A storey's height (m), turning surveyed volume into floor area.
STOREY_M = 3.2
# The least floor area ratio of a city core.
CORE_FAR = 2.0
EARTH_M = 6371000.0


@traced
def decode(data):
    """The rows of a `TGR1` table as `(lat_e7, lon_e7, half_l, half_w, bearing, kind)` tuples."""
    assert data[:4] == grounds.MAGIC, "not a TGR1 table"
    count = struct.unpack_from("<I", data, 4)[0]
    body = zstandard.ZstdDecompressor().decompress(data[8:], max_output_size=count * grounds.ROW.size)
    return [grounds.ROW.unpack_from(body, i * grounds.ROW.size) for i in range(count)]


@traced
def encode(rows):
    """`rows` as a `TGR1` table, sorted as `bake_metro_grounds.encode` sorts them."""
    rows = sorted(rows)
    body = b"".join(grounds.ROW.pack(*r) for r in rows)
    return grounds.MAGIC + struct.pack("<I", len(rows)) + zstandard.ZstdCompressor(level=19).compress(body)


@traced
def unit(lat_e7, lon_e7):
    """Points on the Earth's surface in metres from its centre: the chord between two near
    points is their distance along the ground."""
    lat = np.radians(np.asarray(lat_e7, np.float64) * 1e-7)
    lon = np.radians(np.asarray(lon_e7, np.float64) * 1e-7)
    return EARTH_M * np.column_stack([np.cos(lat) * np.cos(lon), np.cos(lat) * np.sin(lon), np.sin(lat)])


@traced
def floor_area_ratios(centres, packs):
    """Each of `centres`' (`[lat_e7, lon_e7]`) floor area ratio within `RADIUS_M`."""
    index = json.loads((ROOT / "data/buildings/modern/index.json").read_text())
    centres = np.asarray(centres, np.int64)
    tree = cKDTree(unit(centres[:, 0], centres[:, 1]))
    floor = np.zeros(len(centres))
    for i, (lon0, lat0, lon1, lat1, *_) in enumerate(index):
        # The car parks the pack's buildings can reach: within its bounding circle and the radius.
        mid = unit([(lat0 + lat1) // 2], [(lon0 + lon1) // 2])[0]
        corner = unit([lat0], [lon0])[0]
        near = tree.query_ball_point(mid, np.linalg.norm(corner - mid) + RADIUS_M + 50.0)
        if not near:
            continue
        rows = cemeteries.unpack_pack((packs / f"{i}.ohb").read_bytes())
        if not len(rows):
            continue
        lat, lon, hl, hs, base, top = (rows[:, k] for k in range(6))
        volume = 0.04 * hl * hs * np.maximum(top - (base & ~cemeteries.PART), 0) * 0.1
        built = cKDTree(unit(lat, lon))
        for c, found in zip(near, built.query_ball_point(tree.data[near], RADIUS_M)):
            floor[c] += volume[found].sum() / STOREY_M
    return floor / (math.pi * RADIUS_M**2)


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("table", type=Path)
    parser.add_argument("packs", type=Path)
    parser.add_argument("--probe", nargs=2, type=float, action="append", default=[], metavar=("LAT", "LON"))
    args = parser.parse_args()
    rows = decode(args.table.read_bytes())
    parks = [i for i, r in enumerate(rows) if r[5] == CAR_PARK]
    probes = [(round(lat * 1e7), round(lon * 1e7)) for lat, lon in args.probe]
    ratios = floor_area_ratios([rows[i][:2] for i in parks] + probes, args.packs)
    for (lat, lon), far in zip(args.probe, ratios[len(parks) :]):
        print(f"probe {lat:.4f},{lon:.4f}: floor area ratio {far:.2f}")
    plazas = 0
    for i, far in zip(parks, ratios):
        if far >= CORE_FAR:
            rows[i] = rows[i][:5] + (PLAZA,)
            plazas += 1
    data = encode(rows)
    args.table.write_bytes(data)
    print(f"{plazas} of {len(parks)} car parks are city cores' plazas; {len(data):,} bytes")
    print("ratio percentiles 10/50/90/99:", np.percentile(ratios[: len(parks)], [10, 50, 90, 99]).round(2))


if __name__ == "__main__":
    main()
