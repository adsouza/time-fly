# /// script
# requires-python = ">=3.12"
# dependencies = ["numba","numpy","scipy","pyarrow","fsspec","aiohttp","requests","shapely==2.2.0","zstandard==0.25.0"]
# ///
"""Open-air public swimming pools for the present-day metro surveys (`data/buildings/modern/pools.bin`).

Tony, 2026-12-30, after New York's pools had swimmers: "What about other places?", then "Go ahead"
to the real public pools of other cities. OpenStreetMap maps some 281,000 pools in the survey
windows, nearly all of them behind houses. This keeps those the public swims in:

- Never one that is private, indoors, under a roof or on one, or out of use.
- One that the map opens to the public (`access`), unless it is a hotel's own; one in a park, a
  sports ground or a water park; one mapped for `sport=swimming`; and an unmarked one of
  `LARGE_M2` or more. The last two not among homes, hotels or schools.
- A paddling pool within `BESIDE_M` of one that is kept.
- None within a modelled landmark's grounds, which have pools of their own.

A pool is laid as a rectangle: its own, or the largest about its middle that lies in it. Its deck
is `DECK_M` wide, and a pool whose deck would meet a larger one's water is left out.

The table is the courts' (`bake_metro_courts.py`), its layouts `POOL` and `PADDLING`; a block's
sides are the deck's outer ones.

    uv run --script tools/bakers/bake_metro_pools.py data/buildings/modern/pools.bin CACHE_DIR

The map data is © OpenStreetMap contributors (ODbL 1.0), via Overture Maps.
"""

import argparse
from collections import Counter
import json
import math
from pathlib import Path
import struct
import sys

import shapely
from shapely import affinity
import zstandard

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "bake"))
import bake_metro_courts as courts  # noqa: E402
import bake_metro_grounds as grounds  # noqa: E402

from timefly_bake.log import traced  # noqa: E402

LANDMARKS = Path(__file__).resolve().parents[2] / "data/landmarks/landmarks.json"
POOL, PADDLING = 6, 7
# The width (m) of a pool's deck: `Courts::DECK_M` in the core.
DECK_M = 2.5
# The least water (m²) of a public pool, of one that nothing but its map shape and sport says is
# public, of one that only its size does, and of a paddling pool; the least side (m), and the most of
# the short and of the long: Toulouse's is 150 m by 50, Frankfurt's 220 long.
LEAST_M2, SPORT_M2, LARGE_M2, PADDLING_M2 = 150.0, 300.0, 500.0, 30.0
SIDE_M = (4.0, 60.0, 230.0)
BESIDE_M = 60.0
# The least share of a pool that the rectangle about its middle has to cover.
COVERS = 0.6

SHUT = ("private", "no", "residents", "members", "permit", "delivery")
PUBLIC = ("yes", "public", "permissive", "customers", "designated")
NOT_SWUM_IN = ("ornamental", "pond", "plunge", "hot_tub", "spa", "reflecting", "fountain", "landing", "splash", "whirlpool", "natural")
FOR_CHILDREN = ("wading", "paddling", "kids", "children", "toddler", "baby")
# Which of the map's land the public swims in, and which it does not, by any of these tags.
OPEN_LAND = {
    ("leisure", "park"), ("leisure", "water_park"), ("leisure", "sports_centre"), ("leisure", "stadium"),
    ("leisure", "recreation_ground"), ("landuse", "recreation_ground"), ("amenity", "community_centre"),
    ("amenity", "public_bath"),
}
OWN_LAND = {
    ("landuse", "residential"), ("amenity", "school"), ("landuse", "education"), ("tourism", "hotel"),
    ("tourism", "apartment"), ("tourism", "resort"), ("leisure", "resort"), ("leisure", "beach_resort"),
    ("leisure", "golf_course"),
}
LAND_CLASSES = [
    "water_park", "park", "recreation_ground", "stadium", "resort", "beach_resort", "school", "residential",
    "golf_course", "theme_park", "university", "college",
]


@traced
def open_air(tags):
    """Whether a pool is an outdoor one in use, by its own tags."""
    return not (
        tags.get("access") in SHUT
        or tags.get("private") == "yes"
        or tags.get("indoor") in ("yes", "room", "building")
        or tags.get("location") in ("indoor", "roof", "rooftop", "underground")
        or tags.get("covered") == "yes"
        or tags.get("outdoor") == "no"
        or "building" in tags
        or "disused" in tags
        or "abandoned" in tags
        or tags.get("level", "0").split(";")[0] not in ("0", "")
        or tags.get("layer", "0") not in ("0", "")
        or tags.get("swimming_pool") in NOT_SWUM_IN
    )


@traced
def land_of(tags):
    """`True` for land the public swims in, `False` for somebody's own, None for neither."""
    said = set(tags.items())
    if said & OWN_LAND and not said & {("leisure", "water_park")}:
        return False
    return True if said & OPEN_LAND else None


@traced
def public(tags, area, on_open, on_own):
    """Whether the public swims in an outdoor pool of `area` m² with these tags."""
    if tags.get("access") in PUBLIC:
        return area >= LEAST_M2 and not (on_own and tags["access"] == "customers")
    if on_open:
        return area >= LEAST_M2
    if on_own:
        return False
    return area >= (SPORT_M2 if "swimming" in tags.get("sport", "") else LARGE_M2)


@traced
def rectangle(shape):
    """The rectangle a pool (local metres) is laid as: `(x, y, half long, half short, bearing)`,
    or None."""
    box = shapely.minimum_rotated_rectangle(shape)
    if box.geom_type != "Polygon":
        return None
    scale = grounds.inside_scale(box, shape)
    if scale is None or scale * scale * box.area < COVERS * shape.area:
        return None
    c = list(box.exterior.coords)
    a, b = math.dist(c[0], c[1]), math.dist(c[1], c[2])
    (x0, y0), (x1, y1) = (c[0], c[1]) if a >= b else (c[1], c[2])
    long, short = max(a, b) * scale, min(a, b) * scale
    if not SIDE_M[0] <= short <= SIDE_M[1] or long > SIDE_M[2]:
        return None
    return box.centroid.x, box.centroid.y, long / 2, short / 2, math.atan2(y1 - y0, x1 - x0) % math.pi


@traced
def outline(r, more):
    """The rectangle `r` grown by `more` m to each side."""
    x, y, u, v, bearing = r
    box = shapely.box(-u - more, -v - more, u + more, v + more)
    return affinity.translate(affinity.rotate(box, bearing, origin=(0, 0), use_radians=True), x, y)


@traced
def apart(rects):
    """The indices of the rectangles that keep their decks out of a larger one's water."""
    order = sorted(range(len(rects)), key=lambda i: -rects[i][2] * rects[i][3])
    kept = []
    for i in order:
        if all(outline(rects[i], DECK_M).disjoint(outline(rects[j], 0.0)) for j in kept):
            kept.append(i)
    return sorted(kept)


@traced
def place_rows(shapes, tags, chosen):
    """The table's rows for the pools of one place (degrees). `chosen` says which the public swims
    in; of the others, small ones beside them are paddling pools."""
    lon0, lat0 = shapes[0].centroid.x, shapes[0].centroid.y
    sx = grounds.METRES * math.cos(math.radians(lat0))
    shapes = [shapely.make_valid(courts.local(s, lon0, lat0)) for s in shapes]
    main = shapely.union_all([s for s, c in zip(shapes, chosen) if c]).buffer(BESIDE_M)
    rects, kinds = [], []
    for shape, t, c in zip(shapes, tags, chosen):
        small = t.get("swimming_pool") in FOR_CHILDREN or shape.area < LEAST_M2
        if not c and not (PADDLING_M2 <= shape.area < SPORT_M2 and shape.intersects(main)):
            continue
        r = rectangle(shape)
        if r:
            rects.append(r)
            kinds.append(PADDLING if small else POOL)
    out = []
    for i in apart(rects):
        x, y, u, v, bearing = rects[i]
        out.append(
            courts.ROW.pack(
                round((lat0 + y / grounds.METRES) * 1e7),
                round((lon0 + x / sx) * 1e7),
                round((u + DECK_M) * 100),
                round((v + DECK_M) * 100),
                round(bearing / math.tau * 65536) % 65536,
                kinds[i] | courts.CONCRETE << 4,
                1 | 1 << 4,
            )
        )
    return out


@traced
def landmark_grounds():
    """A circle (degrees) round each modelled landmark's grounds."""
    out = []
    for e in json.loads(LANDMARKS.read_text())["entries"]:
        foot = e.get("footprint", {})
        reach = math.hypot(*foot["rect"]) / 2 if "rect" in foot else foot.get("radius", 60.0)
        if reach > 1_500.0:
            continue
        lat, lon = e["anchor"]
        ring = shapely.Point(0, 0).buffer((reach + 15.0) / grounds.METRES)
        out.append(affinity.translate(affinity.scale(ring, 1 / math.cos(math.radians(lat)), 1.0), lon, lat))
    return out


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("table", type=Path)
    parser.add_argument("cache", type=Path)
    args = parser.parse_args()
    args.cache.mkdir(parents=True, exist_ok=True)
    windows = shapely.STRtree([shapely.box(*b) for _, bs in grounds.windows() for b in bs])
    found = courts.read(args.cache, "water", "pools", lambda _: True, windows, ["swimming_pool"])
    modelled = shapely.STRtree(landmark_grounds())
    shapes, tags, areas = [], [], []
    for gid in sorted(found):
        wkb, t = found[gid]
        if not open_air(t):
            continue
        for part in shapely.get_parts(shapely.from_wkb(bytes.fromhex(wkb))):
            c = part.centroid
            area = part.area * grounds.METRES**2 * math.cos(math.radians(c.y))
            if part.geom_type != "Polygon" or area < PADDLING_M2 or not len(windows.query(c, predicate="within")):
                continue
            if not len(modelled.query(c, predicate="within")):
                shapes.append(part)
                tags.append(t)
                areas.append(area)
    big = shapely.STRtree([s.centroid.buffer(2e-4) for s, a in zip(shapes, areas) if a >= LEAST_M2])
    land = courts.read(args.cache, "land_use", "pool-land", lambda _: True, big, LAND_CLASSES)
    sides = {True: [], False: []}
    for wkb, t in land.values():
        side = land_of(t)
        if side is not None:
            sides[side].append(shapely.from_wkb(bytes.fromhex(wkb)))
    trees = {side: shapely.STRtree(s) for side, s in sides.items()}

    def on(side, shape):
        return len(trees[side].query(shape.centroid, predicate="within")) > 0

    chosen = [
        a >= LEAST_M2 and public(t, a, on(True, s), on(False, s)) for s, t, a in zip(shapes, tags, areas)
    ]
    points = [
        shapely.Point(
            s.centroid.x * grounds.METRES * math.cos(math.radians(round(s.centroid.y, 1))),
            s.centroid.y * grounds.METRES,
        )
        for s in shapes
    ]
    near = shapely.STRtree([p for p, c in zip(points, chosen) if c])
    kept = [i for i, p in enumerate(points) if len(near.query(p.buffer(2 * BESIDE_M), predicate="intersects"))]
    out = []
    for group in courts.places([points[i] for i in kept]):
        group = [kept[k] for k in group]
        if any(chosen[i] for i in group):
            out += place_rows([shapes[i] for i in group], [tags[i] for i in group], [chosen[i] for i in group])
    out = sorted(set(out), key=lambda r: courts.ROW.unpack(r)[:2])
    data = courts.MAGIC + struct.pack("<I", len(out)) + zstandard.ZstdCompressor(level=19).compress(b"".join(out))
    args.table.write_bytes(data)
    kinds = Counter(courts.ROW.unpack(r)[5] & 15 for r in out)
    print(f"{len(found)} mapped, {sum(chosen)} public, {kinds[POOL]} laid with {kinds[PADDLING]} paddling pools, {len(data):,} bytes")


if __name__ == "__main__":
    main()
