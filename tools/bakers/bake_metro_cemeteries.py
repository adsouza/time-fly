# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy","pyarrow","fsspec","aiohttp","requests","shapely==2.2.0","zstandard==0.25.0"]
# ///
"""Mapped cemeteries and the uses of the buildings in cemeteries and parks, for the present-day
metro surveys (`data/buildings/modern/cemeteries.bin`, `data/buildings/modern/building_uses.bin`).

Tony's bug shots of 2026-12-18 (Green-Wood Cemetery, Brooklyn, at Present) showed its mapped
mausoleums drawn as three-storey brick walk-ups standing in what read as a park: the surveys
carry no building use, and the bake gave each tomb without a mapped height its neighbourhood's
GHS-BUILT-H mean. He chose stone tombs with headstone rows in cemeteries, and a plain pavilion
look for the buildings in parks.

The areas come from the Overture base theme's land use: class `cemetery` and `grave_yard`
(OpenStreetMap `landuse=cemetery`, `amenity=grave_yard`) and class `park` (`leisure=park`), in
the windows of `bake_metro_grounds.py`.

- **cemeteries.bin** is a `TGR1` table (`bake_metro_grounds.py`'s layout, kind 4): up to
  `MAX_PIECES` rectangles per cemetery, each fitted as the grounds' are, which the game paints
  with rows of headstones.
- **building_uses.bin** names the surveyed buildings (the numbered `modern-buildings` packs'
  rows, `data/buildings/modern/index.json`) that stand in a cemetery or a park: a small one in a
  cemetery is a tomb (kind 1), anything else there or in a large park a park building (kind 2).
  With `--hospitals` and `--helipads` (caches of Overture land use class `hospital` and
  infrastructure class `helipad`/`heliport`, fetched as the cemeteries are), every building or
  part in a hospital's grounds is a hospital building (kind 3), and one whose footprint holds a
  mapped helipad a hospital building with a pad on its roof (kind 4). A cemetery's use wins over
  a hospital's, a hospital's over a park's.
  A row is found by its centre exactly as the pack holds it. Layout (little-endian):
  `b"TBU1"`, `u32` count, then the zstd-compressed rows sorted by latitude then longitude, 9
  bytes each: `i32` latitude and `i32` longitude (1e-7 degree), `u8` the kind.

    uv run --script tools/bakers/bake_metro_cemeteries.py data/buildings/modern CACHE_DIR PACKS_DIR \
        --hospitals HOSPITAL_CACHE --helipads HELIPAD_CACHE

`PACKS_DIR` holds the pinned `modern-buildings/N.ohb` packs (`fetch_modern.py`). The map data is
© OpenStreetMap contributors (ODbL 1.0), via Overture Maps.
"""

import argparse
import json
from concurrent.futures import ThreadPoolExecutor
import math
from pathlib import Path
import struct
import sys

import numpy as np
import shapely
import zstandard
from shapely import affinity

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "bake"))
import bake_metro_grounds as grounds  # noqa: E402

from timefly_bake.log import traced  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
METRES = grounds.METRES
# (theme type, class) -> area kind.
CEMETERY, GRAVE_YARD, PARK = 4, 5, 6
CLASSES = {
    ("land_use", "cemetery"): CEMETERY,
    ("land_use", "grave_yard"): GRAVE_YARD,
    ("land_use", "park"): PARK,
}
# The painted cemetery rectangles: a churchyard of a few graves is too small to read; a large
# cemetery's irregular outline takes several pieces.
MIN_CEMETERY_M2 = 600.0
MIN_SIDE_M = 8.0
MAX_HALF_M = 650.0  # the table's u16 centimetres hold 655 m
MAX_PIECES = 8
PIECE_SHARE = 0.03
INSIDE = 0.9
TGR_KIND = 4
# Building uses.
TOMB, PARK_HOUSE, HOSPITAL, HOSPITAL_HELIPAD = 1, 2, 3, 4
# Which use wins where areas overlap: a cemetery's, then a hospital's, then a park's.
RANK = {TOMB: 0, PARK_HOUSE: 2, HOSPITAL: 1, HOSPITAL_HELIPAD: 1}
HOSPITAL_CLASSES = {("land_use", "hospital"): 7}
HELIPAD_CLASSES = {("infrastructure", "helipad"): 8, ("infrastructure", "heliport"): 9}
# A cemetery building up to this footprint (m²) is a tomb (Green-Wood's mausoleums: median 59);
# a larger one (a chapel, a gatehouse, a crematory, the sheds) a park building.
MAX_TOMB_M2 = 300.0
# Parks at least this large (m²) hold park buildings: a pocket park's neighbours are the
# street's houses, mapped into it at its edge.
MIN_PARK_M2 = 20_000.0
# The largest footprint (m²) restyled in a park: a museum or a stadium in one keeps its look.
MAX_PARK_HOUSE_M2 = 2_000.0
# A "park" whose buildings cover more than this share of it is a built-up quarter mapped as one
# (Tianjin's 123 ha with 2,231 buildings, a housing estate in Addis Ababa): its buildings keep
# their look. Central Park's cover about 1%.
MAX_PARK_BUILT = 0.04
TBU = struct.Struct("<iiB")
PART = 1 << 15


@traced
def unpack_pack(data):
    """The rows of one `TMB2` pack as arrays: latitude and longitude (1e-7 degree), half length
    and half width (dm), base (dm, its high bit a part's), top (dm) and bearing (tenths of a
    degree clockwise from north, along the half length), each frame's deltas summed as the game
    does (`timefly_settlement::survey::modern`)."""
    assert data[:4] == b"TMB2", "not a TMB2 pack"
    frames = struct.unpack_from("<I", data, 4)[0]
    lengths = struct.unpack_from(f"<{frames}I", data, 8)
    at = 8 + 4 * frames
    out = []
    for length in lengths:
        frame = data[at : at + length]
        at += length
        raw = zstandard.ZstdDecompressor().decompressobj().decompress(frame[32:])
        n = len(raw) // 18
        rows = np.frombuffer(raw, np.uint8).reshape(18, n).T.copy()
        xy = np.cumsum(rows[:, :8].copy().view("<i4").astype(np.int64), axis=0)
        xy = (xy + (1 << 31)) % (1 << 32) - (1 << 31)
        words = rows[:, 8:].copy().view("<u2")
        out.append(np.column_stack([xy[:, 1], xy[:, 0], words[:, 0], words[:, 1], words[:, 4], words[:, 3], words[:, 2]]))
    return np.concatenate(out) if out else np.zeros((0, 7), np.int64)


@traced
def fit(local):
    """The rectangle of one cemetery piece in local metres, as `bake_metro_grounds.fit`."""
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
    scale = 1.0
    while True:
        r = affinity.scale(box, scale, scale, origin=centre)
        if r.intersection(local).area >= INSIDE * r.area:
            break
        scale -= 0.05
        if scale < 0.3:
            # A ring of a piece round a hole (what a first rectangle leaves of a large cemetery):
            # its box's middle is the hole, so no shrinking brings it inside.
            return None
    long_m, short_m = long_m * scale, short_m * scale
    if short_m < MIN_SIDE_M or long_m * short_m < MIN_CEMETERY_M2 / 2:
        return None
    hl, hs = min(long_m / 2, MAX_HALF_M), min(short_m / 2, MAX_HALF_M)
    r = affinity.rotate(shapely.box(-hl, -hs, hl, hs), bearing, origin=(0, 0), use_radians=True)
    r = affinity.translate(r, centre.x, centre.y)
    return r, centre.x, centre.y, hl, hs, bearing % math.pi


@traced
def to_local(part):
    lon0, lat0 = part.centroid.x, part.centroid.y
    sx = METRES * math.cos(math.radians(lat0))
    local = affinity.scale(affinity.translate(part, -lon0, -lat0), sx, METRES, origin=(0, 0))
    return shapely.make_valid(local), lat0, lon0, sx


@traced
def rects(part):
    """The rectangles of one cemetery polygon (lon/lat): `(lat, lon, half_long, half_short,
    bearing, kind)`, as `bake_metro_grounds.rects`."""
    local, lat0, lon0, sx = to_local(part)
    whole = local.area
    if whole < MIN_CEMETERY_M2:
        return []
    out, left = [], local
    for _ in range(4 * MAX_PIECES):
        pieces = [p for p in shapely.get_parts(left) if p.geom_type == "Polygon"]
        if not pieces or len(out) == MAX_PIECES:
            break
        piece = max(pieces, key=lambda p: p.area)
        if out and piece.area < PIECE_SHARE * whole:
            break
        got = fit(piece)
        if got is None:
            # Cut in four through its middle, and the next largest piece tried: a ring round
            # the first rectangle once fitted the same rectangle into its hole over and over
            # (Green-Wood's renders, seven copies of one piece).
            left = shapely.make_valid(left.difference(quarter_cuts(piece)))
            continue
        r, x, y, hl, hs, bearing = got
        out.append((lat0 + y / METRES, lon0 + x / sx, hl, hs, bearing, TGR_KIND))
        left = shapely.make_valid(left.difference(r.buffer(1.0)))
    return out


@traced
def quarter_cuts(piece):
    """Two strips a metre wide through `piece`'s middle along x and z, within it: taken from
    it, they leave its quarters."""
    x0, y0, x1, y1 = piece.bounds
    c = piece.centroid
    cuts = shapely.union(shapely.box(c.x - 0.5, y0, c.x + 0.5, y1), shapely.box(x0, c.y - 0.5, x1, c.y + 0.5))
    return cuts.intersection(piece.buffer(1.0))


@traced
def area_m2(part):
    return to_local(part)[0].area


@traced
def areas(cache):
    """Every window's cached areas, each polygon once: `[(kind, polygon)]`."""
    every = list(grounds.windows())
    found = {}
    source = None
    missing = [w for w in every if not (cache / f"{w[0]}.json").exists()]
    if missing:
        grounds.CLASSES = CLASSES
        source = grounds.Source()
    with ThreadPoolExecutor(8) as pool:
        for part in pool.map(lambda w: grounds.cached(cache, w[0], w[1], source), every):
            found.update(part)
    boxes = [shapely.box(*b) for _, bs in every for b in bs]
    inside = shapely.STRtree(boxes)
    out = []
    for gid in sorted(found):
        kind, wkb = found[gid]
        for part in shapely.get_parts(shapely.from_wkb(bytes.fromhex(wkb))):
            if part.geom_type == "Polygon" and len(inside.query(part.centroid, predicate="within")):
                out.append((kind, part))
    return out


@traced
def footprint(lat_e7, lon_e7, hl, hs, bearing):
    """A pack row's footprint as a lon/lat polygon."""
    lat, lon = lat_e7 * 1e-7, lon_e7 * 1e-7
    sx = METRES * math.cos(math.radians(lat))
    b = math.radians(bearing * 0.1)
    # Along the half length: clockwise from north, so east sin b, north cos b.
    axis = (math.sin(b) * hl * 0.1, math.cos(b) * hl * 0.1)
    across = (math.cos(b) * hs * 0.1, -math.sin(b) * hs * 0.1)
    corners = [
        (lon + (i * axis[0] + j * across[0]) / sx, lat + (i * axis[1] + j * across[1]) / METRES)
        for i, j in [(-1, -1), (1, -1), (1, 1), (-1, 1)]
    ]
    return shapely.Polygon(corners)


@traced
def helipad_points(cache):
    """Every cached helipad's and heliport's centre (lon/lat): a pad is often mapped as a point."""
    found = {}
    for path in sorted(cache.glob("*.json")):
        found.update(json.loads(path.read_text()))
    return [shapely.from_wkb(bytes.fromhex(wkb)).centroid for _, wkb in (found[g] for g in sorted(found))]


@traced
def building_uses(polygons, packs, hospitals=(), helipads=()):
    """The uses `(lat_e7, lon_e7, kind)` of the pack rows standing in a cemetery, a hospital's
    grounds or a large park. A "park" as built up as a town (a housing estate, a campus or a
    whole quarter mapped as one, the Presidio) keeps its buildings as they are."""
    cemeteries = [p for k, p in polygons if k in (CEMETERY, GRAVE_YARD)]
    parks = [p for k, p in polygons if k == PARK and area_m2(p) >= MIN_PARK_M2]
    trees = [shapely.STRtree(cemeteries), shapely.STRtree(parks), shapely.STRtree(list(hospitals))]
    pads = shapely.STRtree(list(helipads))
    found = []
    built = np.zeros(len(parks))
    for path in sorted(packs.glob("*.ohb"), key=lambda p: int(p.stem)):
        rows = unpack_pack(path.read_bytes())
        points = shapely.points(rows[:, 1] * 1e-7, rows[:, 0] * 1e-7)
        in_cemetery = set(trees[0].query(points, predicate="within")[0].tolist())
        row, park = trees[1].query(points, predicate="within")
        in_park = dict(zip(row.tolist(), park.tolist()))
        in_hospital = set(trees[2].query(points, predicate="within")[0].tolist()) if hospitals else set()
        for i in in_cemetery | set(in_park) | in_hospital:
            lat, lon, hl, hs, base, _, bearing = (int(v) for v in rows[i])
            part = bool(base & PART)
            if part and i not in in_hospital:
                continue
            area = 4 * hl * hs * 0.01
            if i in in_park and not part:
                built[in_park[i]] += area
            pad = False
            if i in in_hospital and not part and len(helipads):
                pad = bool(len(pads.query(footprint(lat, lon, hl, hs, bearing), predicate="contains")))
            found.append((lat, lon, area, part, i in in_cemetery, i in in_hospital, pad, in_park.get(i)))
    shares = built / np.array([area_m2(p) for p in parks]) if parks else np.zeros(0)
    print(f"{int((shares > MAX_PARK_BUILT).sum())} of {len(parks)} parks too built up", flush=True)
    uses = {}
    for lat, lon, area, part, cemetery, hospital, pad, park in found:
        if cemetery and not part:
            kind = TOMB if area <= MAX_TOMB_M2 else PARK_HOUSE
        elif hospital:
            kind = HOSPITAL_HELIPAD if pad else HOSPITAL
        elif park is not None and area <= MAX_PARK_HOUSE_M2 and shares[park] <= MAX_PARK_BUILT:
            kind = PARK_HOUSE
        else:
            continue
        held = uses.get((lat, lon))
        if held is None or RANK[kind] < RANK[held] or (RANK[kind] == RANK[held] and kind > held):
            uses[(lat, lon)] = kind
    return sorted((lat, lon, k) for (lat, lon), k in uses.items())


@traced
def encode_uses(rows):
    body = b"".join(TBU.pack(lat, lon, kind) for lat, lon, kind in rows)
    return b"TBU1" + struct.pack("<I", len(rows)) + zstandard.ZstdCompressor(level=19).compress(body)


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out_dir", type=Path)
    parser.add_argument("cache", type=Path)
    parser.add_argument("packs", type=Path)
    parser.add_argument("--hospitals", type=Path, help="cache of Overture land use class hospital")
    parser.add_argument("--helipads", type=Path, help="cache of Overture infrastructure helipad/heliport")
    args = parser.parse_args()
    args.cache.mkdir(parents=True, exist_ok=True)
    polygons = areas(args.cache)
    # A cemetery mapped twice (as `cemetery` and as `grave_yard`) is painted once.
    rows = sorted({r for k, p in polygons if k in (CEMETERY, GRAVE_YARD) for r in rects(p)})
    data = grounds.encode(rows)
    (args.out_dir / "cemeteries.bin").write_bytes(data)
    print(f"{sum(k != PARK for k, _ in polygons)} cemeteries, {len(rows)} rectangles, {len(data):,} bytes")
    hospitals = []
    if args.hospitals:
        grounds.CLASSES = HOSPITAL_CLASSES
        hospitals = [p for _, p in areas(args.hospitals)]
        print(f"{len(hospitals)} hospital grounds", flush=True)
    helipads = helipad_points(args.helipads) if args.helipads else []
    uses = building_uses(polygons, args.packs, hospitals, helipads)
    data = encode_uses(uses)
    (args.out_dir / "building_uses.bin").write_bytes(data)
    counts = {k: sum(1 for *_, kind in uses if kind == k) for k in (TOMB, PARK_HOUSE, HOSPITAL, HOSPITAL_HELIPAD)}
    print(f"{len(uses)} building uses {counts}, {len(data):,} bytes")


if __name__ == "__main__":
    main()
