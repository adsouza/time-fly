# /// script
# requires-python = ">=3.12"
# dependencies = ["pyarrow","fsspec","aiohttp","shapely==2.2.0","zstandard==0.25.0"]
# ///
"""Mapped car parks, sports pitches and schoolyards for the present-day metro surveys
(`data/buildings/modern/grounds.bin`).

The paved and marked grounds that stand between the mapped buildings in the windows whose
present-day buildings the game streams (the windows of `bake_metro_playgrounds.py`): from
Overture's base theme, infrastructure of class `parking` (OpenStreetMap `amenity=parking` areas)
and land use of class `pitch` (`leisure=pitch`) and `schoolyard`. The game paints each at the
Present stop as asphalt, a mown pitch or concrete
(`crates/timefly_core/src/settlement/city/mapped_grounds.rs`).

Each area becomes up to `MAX_PIECES` rectangles. The first is its minimum rotated rectangle,
shrunk about its centre until at least `INSIDE` of it lies inside the area; each next one is
the same fit to the largest piece of the area the rectangles so far leave, while that piece holds
at least `PIECE_SHARE` of the area. So an L-shaped car park is two rectangles, not one box over
the lawn beside it. A piece whose box's middle lies outside it (a ring round a building, a U) is
cut into quarters, and those are fitted. Pieces under their kind's least area or narrower than
`MIN_SIDE_M` are left out, and halves are capped at their kind's largest. An area the source maps
twice gives its rectangles once.

Layout (little-endian): `b"TGR1"`, `u32` count, then the zstd-compressed rows sorted by latitude,
15 bytes each: `i32` latitude and `i32` longitude (1e-7 degree) of the rectangle's centre,
`u16` half length and `u16` half width (cm), `u16` the long side's bearing counter-clockwise
from east, in 1/65536 of a half turn, and `u8` the kind (1 car park, 2 pitch, 3 schoolyard).

    uv run --script tools/bakers/bake_metro_grounds.py data/buildings/modern/grounds.bin CACHE_DIR

The map data is © OpenStreetMap contributors (ODbL 1.0), via Overture Maps.
"""

import argparse
from collections import Counter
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
FIXTURES = ROOT / "docs/testing/metros"
TABLES = ROOT / "data/buildings/modern"
RELEASE = "2026-11-18.0"
MARGIN_M = 2500
METRES = math.pi * 6371000 / 180
# (theme type, class) -> kind.
CLASSES = {("infrastructure", "parking"): 1, ("land_use", "pitch"): 2, ("land_use", "schoolyard"): 3}
# Per kind: least area (m²) and largest half (m). A car park of under about forty cars, a
# single tennis court and a yard behind a house are left out: they don't read from the air, and
# the table stays a few MB (all of them were 846,000 rectangles, 8.5 MB).
MIN_AREA_M2 = {1: 1000.0, 2: 500.0, 3: 300.0}
MAX_HALF_M = {1: 150.0, 2: 80.0, 3: 80.0}
MIN_SIDE_M = 5.0
INSIDE = 0.9
MAX_PIECES = 3
PIECE_SHARE = 0.2
# The most times one area is cut into quarters for its rectangles to fit.
MAX_CUTS = 2
MAGIC = b"TGR1"
ROW = struct.Struct("<iiHHHB")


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
def keys(kind):
    return overture.keys(RELEASE, "base", kind)


class Source:
    """The infrastructure and land-use files, each opened once, with their row groups' bounds."""

    def __init__(self):
        import fsspec

        self.fs = fsspec.filesystem("https", client_kwargs={"trust_env": True})
        self.files = []
        self.lock = threading.Lock()
        every = [(t, k) for t in sorted({t for t, _ in CLASSES}) for k in keys(t)]
        with ThreadPoolExecutor(16) as pool:
            self.files = list(pool.map(self._groups, every))

    def _groups(self, typed):
        import pyarrow.parquet as pq

        theme_type, key = typed
        md = pq.ParquetFile(self.fs.open(f"{overture.HOST}/{key}", block_size=1 << 20)).metadata
        names = [md.row_group(0).column(i).path_in_schema for i in range(md.num_columns)]
        ix = {k: names.index(f"bbox.{k}") for k in ("xmin", "xmax", "ymin", "ymax")}
        groups = []
        for g in range(md.num_row_groups):
            st = {k: md.row_group(g).column(i).statistics for k, i in ix.items()}
            if all(v is not None and v.has_min_max for v in st.values()):
                groups.append((g, st["xmin"].min, st["ymin"].min, st["xmax"].max, st["ymax"].max))
        return theme_type, key, groups

    def grounds(self, bbox):
        """`(id, kind, wkb)` of the grounds whose bbox meets `bbox`."""
        import pyarrow as pa
        import pyarrow.compute as pc
        import pyarrow.parquet as pq

        w, s, e, n = bbox
        out = []
        for theme_type, key, groups in self.files:
            classes = {c: k for (t, c), k in CLASSES.items() if t == theme_type}
            hit = [g for g, x0, y0, x1, y1 in groups if x0 < e and x1 > w and y0 < n and y1 > s]
            if not hit:
                continue
            f = pq.ParquetFile(self.fs.open(f"{overture.HOST}/{key}", block_size=4 << 20))
            for g in hit:
                t = f.read_row_group(g, columns=["class", "bbox"])
                b = t.column("bbox")
                keep = pc.and_(
                    pc.is_in(t.column("class"), value_set=pa.array(sorted(classes))),
                    pc.and_(
                        pc.and_(pc.less(pc.struct_field(b, "xmin"), e), pc.greater(pc.struct_field(b, "xmax"), w)),
                        pc.and_(pc.less(pc.struct_field(b, "ymin"), n), pc.greater(pc.struct_field(b, "ymax"), s)),
                    ),
                )
                if not pc.any(keep).as_py():
                    continue
                rows = f.read_row_group(g, columns=["id", "class", "geometry"]).filter(keep).to_pylist()
                out.extend((r["id"], classes[r["class"]], r["geometry"]) for r in rows)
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
                rows = source.grounds(box)
                break
            except Exception:
                if attempt == 3:
                    raise
                time.sleep(2**attempt)
        for gid, kind, wkb in rows:
            found[gid] = [kind, wkb.hex()]
    tmp = path.with_suffix(".tmp")
    tmp.write_text(json.dumps(found))
    tmp.replace(path)
    return found


@traced
def inside_scale(box, area):
    """How far to shrink `box` about its centre, down to half, for `INSIDE` of it to lie inside
    `area`; None where that is not enough (its middle is a hole or a bay of the area)."""
    for step in range(11):
        scale = 1.0 - 0.05 * step
        r = affinity.scale(box, scale, scale, origin=box.centroid)
        if r.intersection(area).area >= INSIDE * r.area:
            return scale
    return None


@traced
def quarter_cuts(piece):
    """Two strips a metre wide through the middle of `piece`'s box along x and z: taken from it,
    they leave its quarters."""
    x0, y0, x1, y1 = piece.bounds
    x, y = (x0 + x1) / 2, (y0 + y1) / 2
    return shapely.union(shapely.box(x - 0.5, y0, x + 0.5, y1), shapely.box(x0, y - 0.5, x1, y + 0.5))


@traced
def fit(local, kind):
    """The rectangle of one area in local metres: `(box, x, y, half_long, half_short, bearing)`
    with its bearing counter-clockwise from east, or None."""
    box = shapely.minimum_rotated_rectangle(local)
    corners = list(box.exterior.coords)[:4] if box.geom_type == "Polygon" else []
    if len(corners) < 4:
        return None
    (x0, y0), (x1, y1), (x2, y2) = corners[:3]
    a = math.hypot(x1 - x0, y1 - y0)
    b = math.hypot(x2 - x1, y2 - y1)
    if a >= b:
        bearing, long_m, short_m = math.atan2(y1 - y0, x1 - x0), a, b
    else:
        bearing, long_m, short_m = math.atan2(y2 - y1, x2 - x1), b, a
    centre = box.centroid
    scale = inside_scale(box, local)
    if scale is None:
        return None
    long_m, short_m = long_m * scale, short_m * scale
    if short_m < MIN_SIDE_M or long_m * short_m < MIN_AREA_M2[kind]:
        return None
    hl, hs = min(long_m / 2, MAX_HALF_M[kind]), min(short_m / 2, MAX_HALF_M[kind])
    r = affinity.rotate(shapely.box(-hl, -hs, hl, hs), bearing, origin=(0, 0), use_radians=True)
    r = affinity.translate(r, centre.x, centre.y)
    return r, centre.x, centre.y, hl, hs, bearing % math.pi


@traced
def rects(part, kind):
    """The rectangles of one polygon (lon/lat): `(lat, lon, half_long, half_short, bearing,
    kind)` each, in degrees, metres and radians counter-clockwise from east."""
    lon0, lat0 = part.centroid.x, part.centroid.y
    sx = METRES * math.cos(math.radians(lat0))
    local = affinity.scale(affinity.translate(part, -lon0, -lat0), sx, METRES, origin=(0, 0))
    local = shapely.make_valid(local)
    whole = local.area
    if whole < MIN_AREA_M2[kind]:
        return []
    out, left, cuts = [], local, 0
    while len(out) < MAX_PIECES:
        pieces = [p for p in shapely.get_parts(left) if p.geom_type == "Polygon"]
        if not pieces:
            break
        piece = max(pieces, key=lambda p: p.area)
        if out and piece.area < PIECE_SHARE * whole:
            break
        got = fit(piece, kind)
        if got is None:
            if cuts == MAX_CUTS or piece.area < MIN_AREA_M2[kind]:
                break
            left = shapely.make_valid(left.difference(quarter_cuts(piece)))
            cuts += 1
            continue
        r, x, y, hl, hs, bearing = got
        out.append((lat0 + y / METRES, lon0 + x / sx, hl, hs, bearing, kind))
        left = shapely.make_valid(left.difference(r.buffer(1.0)))
    return out


@traced
def packed(rows):
    """`rows` packed and sorted, each once: the source maps some areas twice."""
    return list(
        dict.fromkeys(
            ROW.pack(
                round(lat * 1e7),
                round(lon * 1e7),
                round(hl * 100),
                round(hs * 100),
                round(bearing / math.pi * 65536) % 65536,
                kind,
            )
            for lat, lon, hl, hs, bearing, kind in sorted(rows)
        )
    )


@traced
def encode(rows):
    rows = packed(rows)
    body = b"".join(rows)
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
                print(f"{k + 1}/{len(every)} windows, {len(found)} grounds", flush=True)
    boxes = [shapely.box(*b) for _, bs in every for b in bs]
    inside = shapely.STRtree(boxes)
    rows = []
    for gid in sorted(found):
        kind, wkb = found[gid]
        geometry = shapely.from_wkb(bytes.fromhex(wkb))
        for part in shapely.get_parts(geometry):
            if part.geom_type != "Polygon":
                continue
            if not len(inside.query(part.centroid, predicate="within")):
                continue
            rows += rects(part, kind)
    data = encode(rows)
    kinds = Counter(ROW.unpack(r)[5] for r in packed(rows))
    args.out.write_bytes(data)
    print(f"{len(found)} areas, {kinds.total()} rectangles {dict(sorted(kinds.items()))}, {len(data):,} bytes")


if __name__ == "__main__":
    main()
