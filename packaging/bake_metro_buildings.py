# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy","shapely==2.2.0","pyarrow","fsspec","aiohttp","requests","rasterio","zstandard==0.25.0"]
# ///
"""Streamable present-day building surveys for the metro flight fixture."""

import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import math
from pathlib import Path
import struct
import tempfile
import time

import numpy as np
import shapely
import zstandard

from bake_skylines import DEFAULT_HEIGHT_M, FLOORS_M, RELEASE
from timefly_bake.log import traced


ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "docs/testing/metros"
MARGIN_M = 2500
METRES = math.pi * 6371000 / 180


@traced
def windows():
    metros = json.loads((FIXTURES / "approaches.json").read_bytes())
    metros.append(
        json.loads((FIXTURES / "atlas/historical/london-approach.json").read_bytes())
    )
    for metro in metros:
        for i, centre in enumerate(metro["centres"], 1):
            boxes = []
            for probe in ("target", "core", "eye"):
                lat, lon = centre[probe]
                dy = MARGIN_M / METRES
                dx = dy / math.cos(math.radians(abs(lat) + dy))
                boxes.append((lon - dx, lat - dy, lon + dx, lat + dy))
            yield f"{metro['id']}-{i}", centre, boxes


@traced
def cached(path, load):
    if path.exists():
        return
    for attempt in range(4):
        try:
            data = load()
            break
        except Exception:
            if attempt == 3:
                raise
            time.sleep(2**attempt)
    tmp = path.with_suffix(".tmp")
    tmp.write_bytes(
        zstandard.ZstdCompressor(level=3).compress(json.dumps(data).encode())
    )
    tmp.replace(path)


@traced
def location(cache, window):
    key, _, boxes = window
    west, south, east, north = zip(*boxes)
    bbox = [min(west), min(south), max(east), max(north)]
    version = hashlib.sha256(
        json.dumps([RELEASE, bbox, "ghsl-h-r2023a"]).encode()
    ).hexdigest()[:16]
    return cache / f"{key}-{version}", bbox


@traced
def inputs(cache, window):
    from bake_skyline_surveys import _footprints, _height_grid

    key = window[0]
    folder, bbox = location(cache, window)
    folder.mkdir(exist_ok=True, parents=True)
    cached(folder / "buildings.zst", lambda: _footprints(bbox))
    cached(folder / "heights.zst", lambda: _height_grid(bbox))
    print(key, "ready", flush=True)
    return folder


# Named models in the CN Tower group have their own dated reservations.
NAMED = {"85d3f0d4-b629-41ae-b0b4-dee28937732c", "f8848705-3eb8-47b3-b30e-52f44e9d1195"}
RECORD = np.dtype(
    [
        ("lon", "<i4"),
        ("lat", "<i4"),
        ("a", "<u2"),
        ("b", "<u2"),
        ("bearing", "<u2"),
        ("height", "<u2"),
    ]
)
YEAR = int(RELEASE[:4])


@traced
def heights(rows, lon, lat, grid):
    # The 2018 GHS-BUILT-H layer is north-up. A zero is a missing observation.
    a, b, x, d, e, y = grid["transform"]
    if b or d or a <= 0 or e >= 0:
        raise ValueError("unexpected GHSL transform")
    block = np.asarray(grid["cells"])[
        np.floor((lat - y) / e).astype(int), np.floor((lon - x) / a).astype(int)
    ]
    reported = np.array([row["height"] for row in rows], dtype=float)
    floors = np.array([row["num_floors"] for row in rows], dtype=float) * FLOORS_M
    # Reject impossible heights, including elevations accidentally tagged as heights.
    masks = [(h > 0) & (h <= 900) for h in (reported, floors, block)]
    selected = np.select(masks, [reported, floors, block], default=DEFAULT_HEIGHT_M)
    counts = np.bincount(np.select(masks, [0, 1, 2], default=3), minlength=4)
    return selected, dict(
        zip(("reported", "floors", "ghsl_2018", "default"), counts.tolist())
    )


@traced
def proxies(raw, grid, boxes, previous):
    # One record per GERS ID. Only earlier windows that actually overlap can own
    # the same centroid. Keep the first in fixture order regardless of fetch order.
    rows = {row["id"]: row for row in raw if row["id"] not in NAMED}
    shapes = shapely.from_wkb([bytes.fromhex(row["geometry"]) for row in rows.values()])
    invalid = ~shapely.is_valid(shapes)
    shapes[invalid] = shapely.make_valid(shapes[invalid])
    for i in np.flatnonzero(shapely.get_type_id(shapes) == 6):
        shapes[i] = max(shapes[i].geoms, key=lambda g: g.area)
    centre = shapely.centroid(shapes)
    lon, lat = shapely.get_x(centre), shapely.get_y(centre)
    keep = np.zeros(len(lon), dtype=bool)
    for w, s, e, n in boxes:
        keep |= (w <= lon) & (lon <= e) & (s <= lat) & (lat <= n)
    for w, s, e, n in previous:
        keep &= ~((w <= lon) & (lon <= e) & (s <= lat) & (lat <= n))
    # Match the skyline survey's 36 m² threshold and preserve mapped area.
    origin = np.mean(np.array(boxes).reshape(-1, 2), axis=0)
    scale = METRES * np.array([math.cos(math.radians(origin[1])), 1.0])
    keep &= (shapely.get_type_id(shapes) == 3) & (
        shapely.area(shapes) * scale.prod() >= 36
    )
    if not keep.any():
        raise ValueError("empty survey window")
    g = shapely.transform(shapes[keep], lambda xy: (xy - origin) * scale)
    rect = shapely.minimum_rotated_rectangle(g)
    xy = shapely.get_coordinates(rect).reshape(-1, 5, 2)
    edges = np.diff(xy[:, :3], axis=1)
    length = np.linalg.norm(edges, axis=2)
    longest = edges[np.arange(len(g)), length.argmax(axis=1)]
    half = (
        np.sort(length, axis=1)[:, ::-1]
        * (0.5 * np.sqrt(shapely.area(g) / shapely.area(rect)))[:, None]
    )
    bearing = np.degrees(np.arctan2(longest[:, 0], longest[:, 1]))
    h, counts = heights(
        np.array(list(rows.values()), dtype=object)[keep], lon[keep], lat[keep], grid
    )
    points = centre[keep]
    outside = ~shapely.covers(shapes[keep], points)
    points[outside] = shapely.point_on_surface(shapes[keep][outside])
    output = np.empty(len(g), dtype=RECORD)
    output["lon"] = np.rint(shapely.get_x(points) * 1e7)
    output["lat"] = np.rint(shapely.get_y(points) * 1e7)
    if not np.all((half > 0) & (half < 6553.5)):
        raise ValueError("invalid extent")
    output["a"], output["b"] = np.maximum(1, np.rint(half * 10)).T
    output["bearing"] = np.rint(bearing * 10) % 1800
    output["height"] = np.maximum(1, np.rint(h * 10))
    return output, counts


@traced
def spread(bits):
    # Interleave the low 16 bits of each axis for spatially local frames.
    bits = (bits | bits << 8) & 0x00FF00FF
    bits = (bits | bits << 4) & 0x0F0F0F0F
    bits = (bits | bits << 2) & 0x33333333
    return (bits | bits << 1) & 0x55555555


@traced
def bounds(records):
    x, y = records["lon"].astype(float), records["lat"].astype(float)
    r = (np.hypot(records["a"].astype(float), records["b"]) / 10 + 1) * 1e7 / METRES
    dx = r / np.cos(np.radians((np.abs(y) + r) / 1e7))
    return [
        math.floor(min(x - dx)),
        math.floor(min(y - r)),
        math.ceil(max(x + dx)),
        math.ceil(max(y + r)),
        YEAR,
        YEAR + 1,
    ]


@traced
def encode(frame):
    # Delta coding the two coordinates and grouping equal byte positions puts
    # the high zeros and repeated heights together for Zstandard.
    coded = frame.copy()
    for name in ("lon", "lat"):
        coded[name][1:] = np.diff(frame[name])
    return coded.view("u1").reshape(-1, RECORD.itemsize).T.tobytes()


@traced
def bundles(records):
    def axis(name):
        a = records[name]
        return spread(
            ((a - a.min()).astype(float) * 65535 / max(1, int(np.ptp(a)))).astype(
                np.uint32
            )
        )

    morton = axis("lon") | (axis("lat") << 1)
    records = records[np.lexsort((records, morton))]
    compress = zstandard.ZstdCompressor(level=9).compress
    for start in range(0, len(records), 32 * 512):
        group = records[start : start + 32 * 512]
        frames = []
        for i in range(0, len(group), 512):
            frame = group[i : i + 512]
            frames.append(
                struct.pack("<4i2d", *bounds(frame)) + compress(encode(frame))
            )
        header = struct.pack(
            f"<4sI{len(frames)}I", b"TMB1", len(frames), *map(len, frames)
        )
        yield bounds(group), header + b"".join(frames)


@traced
def read(path):
    return json.loads(zstandard.ZstdDecompressor().decompress(path.read_bytes()))


@traced
def bake(window, folder, previous):
    key, _, boxes = window
    records, counts = proxies(
        read(folder / "buildings.zst"), read(folder / "heights.zst"), boxes, previous
    )
    packs = list(bundles(records))
    print(key, len(records), sum(len(p) for _, p in packs), counts, flush=True)
    return packs, counts


@traced
def run(cache, jobs):
    routes = list(windows())
    index = []
    audit = dict(
        overture=RELEASE,
        height_grid="GHS-BUILT-H ANBH 2018 R2023A",
        margin_m=MARGIN_M,
        named_exclusions=sorted(NAMED),
        approaches={},
    )
    assets = ROOT / "crates/timefly/assets/modern-buildings"
    tables = ROOT / "data/buildings/modern"
    with (
        ThreadPoolExecutor(jobs) as pool,
        tempfile.TemporaryDirectory(dir=cache) as staging,
    ):
        staging = Path(staging)
        folders = [pool.submit(inputs, cache, window) for window in routes]
        prior = []
        tasks = []
        for window, folder in zip(routes, folders):
            boxes = window[2]
            overlaps = [
                (w, s, e, n)
                for w, s, e, n in prior
                if any(
                    w <= right and s <= top and e >= left and n >= bottom
                    for left, bottom, right, top in boxes
                )
            ]
            tasks.append(pool.submit(bake, window, folder.result(), overlaps))
            prior.extend(boxes)
        for (key, _, _), task in zip(routes, tasks):
            packs, sources = task.result()
            audit["approaches"][key] = dict(
                first_pack=len(index), packs=len(packs), heights=sources
            )
            for box, blob in packs:
                (staging / f"{len(index)}.ohb").write_bytes(blob)
                index.append(box)
        audit["buildings"] = sum(
            sum(a["heights"].values()) for a in audit["approaches"].values()
        )
        audit["bytes"] = sum(p.stat().st_size for p in staging.iterdir())
        print(
            len(index),
            "packs",
            audit["buildings"],
            "buildings",
            audit["bytes"],
            "bytes",
        )
        # Publish only after all inputs have been processed.
        assets.mkdir(parents=True, exist_ok=True)
        tables.mkdir(parents=True, exist_ok=True)
        for path in staging.iterdir():
            (assets / path.name).write_bytes(path.read_bytes())
        for path in assets.glob("*.ohb"):
            if path.stem.isdecimal() and int(path.stem) >= len(index):
                path.unlink()
        (tables / "index.json").write_text(
            json.dumps(index, separators=(",", ":")) + "\n"
        )
        (tables / "audit.json").write_text(json.dumps(audit, indent=2) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cache", type=Path)
    parser.add_argument("--jobs", type=int, default=3)
    args = parser.parse_args()
    args.cache.mkdir(exist_ok=True, parents=True)
    run(args.cache, args.jobs)
