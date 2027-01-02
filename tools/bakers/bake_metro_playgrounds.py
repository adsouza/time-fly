# /// script
# requires-python = ">=3.12"
# dependencies = ["pyarrow","fsspec","aiohttp","shapely==2.2.0","zstandard==0.25.0"]
# ///
"""Mapped playgrounds for the present-day metro surveys (`data/buildings/modern/playgrounds.bin`).

Every OpenStreetMap `leisure=playground` area that Overture's base theme carries as land use of
class `playground`, inside the windows whose present-day buildings the game streams (the
metro approaches, districts, model, travel and natural surveys of `bake_metro_buildings.py`).
The game stands a playground in each at the Present stop
(`crates/timefly_core/src/settlement/city/mapped_playgrounds.rs`).

Each area becomes one rectangle: its minimum rotated rectangle, shrunk about its centre until
at least `INSIDE` of it lies inside the area, so an L-shaped or ragged outline doesn't push the
equipment onto a path or a lawn next door. An area whose box's middle lies outside it (a ring
round a building, a U) takes the largest rectangle one of its quarters holds. Areas under `MIN_AREA_M2` or narrower than
`MIN_SIDE_M` are left out, and the halves are capped at `MAX_HALF_M`.

Layout (little-endian): `b"TPG1"`, `u32` count, then the zstd-compressed rows sorted by latitude,
14 bytes each: `i32` latitude and `i32` longitude (1e-7 degree) of the rectangle's centre,
`u16` half length and `u16` half width (cm), `u16` the long side's bearing counter-clockwise
from east, in 1/65536 of a half turn.

    uv run --script tools/bakers/bake_metro_playgrounds.py data/buildings/modern/playgrounds.bin CACHE_DIR

The map data is © OpenStreetMap contributors (ODbL 1.0), via Overture Maps.
"""

import argparse
from concurrent.futures import ThreadPoolExecutor
import json
import math
from pathlib import Path
import struct
import sys
import threading
import time

import shapely
import zstandard
from shapely import affinity

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "bake"))
from timefly_bake import overture  # noqa: E402
from timefly_bake.log import traced  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/bakers"))
import bake_metro_grounds as grounds  # noqa: E402

FIXTURES = ROOT / "docs/testing/metros"
TABLES = ROOT / "data/buildings/modern"
RELEASE = "2026-11-18.0"
MARGIN_M = 2500
METRES = math.pi * 6371000 / 180
MIN_AREA_M2 = 60.0
MIN_SIDE_M = 5.0
MAX_HALF_M = 60.0
INSIDE = 0.9
MAGIC = b"TPG1"
ROW = struct.Struct("<iiHHH")


@traced
def windows():
    """The present-day building windows, as `bake_metro_buildings.windows` lists them:
    `(name, [boxes (w, s, e, n)])`."""
    metros = json.loads((FIXTURES / "approaches.json").read_bytes())
    metros.append(json.loads((FIXTURES / "atlas/historical/london-approach.json").read_bytes()))
    for metro in metros:
        for i, centre in enumerate(metro["centres"], 1):
            boxes = []
            for probe in ("target", "core", "eye"):
                lat, lon = centre[probe]
                dy = MARGIN_M / METRES
                dx = dy / math.cos(math.radians(abs(lat) + dy))
                boxes.append((lon - dx, lat - dy, lon + dx, lat + dy))
            yield f"{metro['id']}-{i}", boxes
    for filename in ("districts.json", "models.json", "model-edges.json", "travel.json", "natural.json", "neighbourhoods.json", "city-gaps.json", "historic-cities.json", "model-additions.json", "rock-art.json", "rock-art-2.json", "rock-art-3.json", "rock-art-4.json", "waterloo.json", "pisa.json", "mines.json", "sedlec.json", "mines-2.json", "yogini.json", *(p.name for p in sorted(TABLES.glob("heritage-*.json"))), "arctic.json", "escalator-towns.json", "metro-downtowns.json", "metro-downtowns-2.json", "jersey-city.json"):
        for district in json.loads((TABLES / filename).read_bytes()):
            lat, lon = district["center"]
            dy = district["half_width_m"] / METRES
            dx = dy / math.cos(math.radians(lat))
            yield district["id"], [(lon - dx, lat - dy, lon + dx, lat + dy)]


@traced
def keys():
    return overture.keys(RELEASE, "base", "land_use")


class Source:
    """The land-use files, each opened once, with their row groups' bounds."""

    def __init__(self):
        import fsspec

        self.fs = fsspec.filesystem("https", client_kwargs={"trust_env": True})
        self.files = []
        self.lock = threading.Lock()
        with ThreadPoolExecutor(16) as pool:
            for key, groups in pool.map(self._groups, keys()):
                self.files.append((key, groups))

    def _groups(self, key):
        import pyarrow.parquet as pq

        md = pq.ParquetFile(self.fs.open(f"{overture.HOST}/{key}", block_size=1 << 20)).metadata
        names = [md.row_group(0).column(i).path_in_schema for i in range(md.num_columns)]
        ix = {k: names.index(f"bbox.{k}") for k in ("xmin", "xmax", "ymin", "ymax")}
        groups = []
        for g in range(md.num_row_groups):
            st = {k: md.row_group(g).column(i).statistics for k, i in ix.items()}
            if all(v is not None and v.has_min_max for v in st.values()):
                groups.append((g, st["xmin"].min, st["ymin"].min, st["xmax"].max, st["ymax"].max))
        return key, groups

    def playgrounds(self, bbox):
        """`(id, wkb)` of the playground land use whose bbox meets `bbox`."""
        import pyarrow.compute as pc
        import pyarrow.parquet as pq

        w, s, e, n = bbox
        out = []
        for key, groups in self.files:
            hit = [g for g, x0, y0, x1, y1 in groups if x0 < e and x1 > w and y0 < n and y1 > s]
            if not hit:
                continue
            f = pq.ParquetFile(self.fs.open(f"{overture.HOST}/{key}", block_size=4 << 20))
            for g in hit:
                t = f.read_row_group(g, columns=["class", "bbox"])
                b = t.column("bbox")
                keep = pc.and_(
                    pc.equal(t.column("class"), "playground"),
                    pc.and_(
                        pc.and_(pc.less(pc.struct_field(b, "xmin"), e), pc.greater(pc.struct_field(b, "xmax"), w)),
                        pc.and_(pc.less(pc.struct_field(b, "ymin"), n), pc.greater(pc.struct_field(b, "ymax"), s)),
                    ),
                )
                if not pc.any(keep).as_py():
                    continue
                rows = f.read_row_group(g, columns=["id", "geometry"]).filter(keep).to_pylist()
                out.extend((r["id"], r["geometry"]) for r in rows)
        return out


@traced
def cached(cache, name, boxes, source):
    path = cache / f"{name}.json"
    if path.exists():
        return json.loads(path.read_text())
    found = {}
    for box in boxes:
        for attempt in range(4):
            try:
                rows = source.playgrounds(box)
                break
            except Exception:
                if attempt == 3:
                    raise
                time.sleep(2**attempt)
        for pid, wkb in rows:
            found[pid] = wkb.hex()
    tmp = path.with_suffix(".tmp")
    tmp.write_text(json.dumps(found))
    tmp.replace(path)
    return found


@traced
def fit(local, cuts=1):
    """The playground rectangle of one area in local metres: `(x, y, half_long, half_short,
    bearing)` with its bearing counter-clockwise from east, or None. An area its box doesn't fit
    is cut into quarters `cuts` times."""
    if local.area < MIN_AREA_M2:
        return None
    box = shapely.minimum_rotated_rectangle(local)
    corners = list(box.exterior.coords)[:4] if box.geom_type == "Polygon" else []
    if len(corners) < 4:
        return None
    scale = grounds.inside_scale(box, local)
    if scale is None:
        if not cuts:
            return None
        quarters = shapely.get_parts(shapely.make_valid(local.difference(grounds.quarter_cuts(local))))
        fits = [fit(q, cuts - 1) for q in quarters if q.geom_type == "Polygon"]
        return max((f for f in fits if f is not None), key=lambda f: f[2] * f[3], default=None)
    (x0, y0), (x1, y1), (x2, y2) = corners[:3]
    a = math.hypot(x1 - x0, y1 - y0)
    b = math.hypot(x2 - x1, y2 - y1)
    if a >= b:
        bearing, long_m, short_m = math.atan2(y1 - y0, x1 - x0), a, b
    else:
        bearing, long_m, short_m = math.atan2(y2 - y1, x2 - x1), b, a
    long_m, short_m = long_m * scale, short_m * scale
    if short_m < MIN_SIDE_M:
        return None
    # A bearing a rounding error below zero wraps to pi itself, which is east again.
    bearing %= math.pi
    if bearing >= math.pi:
        bearing = 0.0
    centre = box.centroid
    return centre.x, centre.y, min(long_m / 2, MAX_HALF_M), min(short_m / 2, MAX_HALF_M), bearing


@traced
def rect(part):
    """The playground rectangle of one polygon (lon/lat): `(lat, lon, half_long, half_short,
    bearing)` in degrees, metres and radians counter-clockwise from east, or None."""
    lon0, lat0 = part.centroid.x, part.centroid.y
    sx = METRES * math.cos(math.radians(lat0))
    local = affinity.scale(affinity.translate(part, -lon0, -lat0), sx, METRES, origin=(0, 0))
    got = fit(shapely.make_valid(local))
    if got is None:
        return None
    x, y, half_long, half_short, bearing = got
    return lat0 + y / METRES, lon0 + x / sx, half_long, half_short, bearing


@traced
def encode(rows):
    rows = sorted(rows)
    body = b"".join(
        ROW.pack(
            round(lat * 1e7),
            round(lon * 1e7),
            round(hl * 100),
            round(hs * 100),
            round(bearing / math.pi * 65536) % 65536,
        )
        for lat, lon, hl, hs, bearing in rows
    )
    return MAGIC + struct.pack("<I", len(rows)) + zstandard.ZstdCompressor(level=19).compress(body)


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", type=Path)
    parser.add_argument("cache", type=Path)
    args = parser.parse_args()
    args.cache.mkdir(parents=True, exist_ok=True)
    source = Source()
    every = list(windows())
    found = {}
    with ThreadPoolExecutor(8) as pool:
        for k, part in enumerate(pool.map(lambda w: cached(args.cache, w[0], w[1], source), every)):
            found.update(part)
            if k % 50 == 0:
                print(f"{k + 1}/{len(every)} windows, {len(found)} playgrounds", flush=True)
    boxes = [shapely.box(*b) for _, bs in every for b in bs]
    inside = shapely.STRtree(boxes)
    rows = []
    for pid in sorted(found):
        geometry = shapely.from_wkb(bytes.fromhex(found[pid]))
        for part in shapely.get_parts(geometry):
            if part.geom_type != "Polygon":
                continue
            if not len(inside.query(part.centroid, predicate="within")):
                continue
            r = rect(part)
            if r is not None:
                rows.append(r)
    data = encode(rows)
    args.out.write_bytes(data)
    print(f"{len(found)} areas, {len(rows)} playgrounds, {len(data):,} bytes")


if __name__ == "__main__":
    main()
