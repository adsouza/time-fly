# /// script
# requires-python = ">=3.12"
# dependencies = ["numba","numpy","scipy","pyarrow","fsspec","aiohttp","requests","shapely==2.2.0","zstandard==0.25.0"]
# ///
"""Ball fields among the mapped pitches (`data/buildings/modern/grounds.bin`, kinds 7 to 10).

Tony, 2026-12-22: "Can the baseball fields actually have the diamond & mound visible on them?"
`bake_metro_grounds.py` keeps every `leisure=pitch` as a plain rectangle (kind 2). Those
OpenStreetMap tags `sport=baseball` or `softball` become a ball field instead: one rectangle whose
corner at home plate the kind names, 7 plus

    1 where home plate is at the far end of the rectangle's long axis (along its bearing), and
    2 where it is to the right of that axis,

on which the game paints the infield, the bases and the mound
(`crates/timefly_core/src/settlement/city/mapped_grounds.rs`).

A ball field is mapped as the fan between its foul lines, so the corner of its minimum rotated
rectangle that the outfield fence cuts off lies opposite home plate. Where the fence cuts none
off (a field mapped as a square), home is the corner whose batter looks
nearest east-north-east, as the rules of baseball recommend. The rectangle shrinks toward home
plate, not its centre, until most of it lies inside the field, so the foul lines stay put.

Run after `bake_metro_grounds.py` (and `bake_metro_plazas.py`, in either order); it rewrites the
table in place, replacing the rectangles whose centres lie in a ball field:

    uv run --script tools/bakers/bake_metro_ballfields.py data/buildings/modern/grounds.bin CACHE_DIR

The map data is © OpenStreetMap contributors (ODbL 1.0), via Overture Maps.
"""

import argparse
from concurrent.futures import ThreadPoolExecutor
import json
import math
from pathlib import Path
import re
import sys
import time

import shapely
from shapely import affinity

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "bake"))
import bake_metro_grounds as grounds  # noqa: E402
import bake_metro_plazas as plazas  # noqa: E402

from timefly_bake import overture
from timefly_bake.log import traced  # noqa: E402

PITCH, BALL_FIELD = 2, 7
SPORTS = re.compile(r"(^|;)\s*(baseball|softball)\s*(;|$)")
# The least side (m) that holds a youth infield: 60 feet between bases, home plate's backstop
# and the dirt behind second base (`fabric::BallField`).
MIN_SIDE_M = 32.0
# A field mapped as its infield's dirt alone (Central Park's Great Lawn) is at least this wide (m);
# its rectangle grows away from home plate to hold the grass just behind the bases.
INFIELD_SIDE_M = 18.0
INFIELD_GROWN_M = 36.0
# The least share of the rectangle's diagonal the fence cuts off home's opposite corner, over
# what is cut off home itself, for the shape to say where home is.
CUT = 0.06
# Where a batter looks (radians counter-clockwise from east): east-north-east.
BATTER_LOOKS = math.radians(22.5)


@traced
def ball_fields(cache, windows):
    """The ball fields' polygons (lon/lat, WKB) whose bounds meet `windows`' boxes, by id."""
    import fsspec
    import pyarrow.compute as pc
    import pyarrow.parquet as pq

    fs = fsspec.filesystem("https", client_kwargs={"trust_env": True})
    boxes = [shapely.box(*b) for _, bs in windows for b in bs]
    tree = shapely.STRtree(boxes)

    def read(key):
        path = cache / f"ball-{Path(key).stem}.json"
        if path.exists():
            return json.loads(path.read_text())
        f = pq.ParquetFile(fs.open(f"{overture.HOST}/{key}", block_size=1 << 20), pre_buffer=True)
        md, found = f.metadata, {}
        names = [md.row_group(0).column(i).path_in_schema for i in range(md.num_columns)]
        ix = [names.index(f"bbox.{k}") for k in ("xmin", "ymin", "xmax", "ymax")]
        for g in range(md.num_row_groups):
            st = [md.row_group(g).column(i).statistics for i in ix]
            if not len(tree.query(shapely.box(st[0].min, st[1].min, st[2].max, st[3].max))):
                continue
            t = f.read_row_group(g, columns=["class"])
            keep = pc.equal(t.column("class"), "pitch")
            if not pc.any(keep).as_py():
                continue
            t = f.read_row_group(g, columns=["id", "geometry", "source_tags"]).filter(keep)
            for r in t.to_pylist():
                sport = dict(r["source_tags"] or ()).get("sport", "")
                if SPORTS.search(sport) and len(tree.query(shapely.from_wkb(r["geometry"]))):
                    found[r["id"]] = r["geometry"].hex()
        path.write_text(json.dumps(found))
        print(f"{path.stem}: {len(found)} ball fields", flush=True)
        return found

    def tried(key):
        for attempt in range(4):
            try:
                return read(key)
            except Exception:
                if attempt == 3:
                    raise
                time.sleep(2**attempt)

    out = {}
    with ThreadPoolExecutor(8) as pool:
        for part in pool.map(tried, grounds.keys("land_use")):
            out.update(part)
    return out


@traced
def home_corner(box, local):
    """`box`'s corners from home plate round, and whether the field's shape says where home is."""
    corners = list(box.exterior.coords)[:4]
    diagonal = math.dist(corners[0], corners[2])
    cut = [local.distance(shapely.Point(c)) / diagonal for c in corners]
    centre = box.centroid
    score = [cut[(k + 2) % 4] - cut[k] for k in range(4)]
    home = max(range(4), key=score.__getitem__)
    told = score[home] >= CUT
    if not told:
        look = [math.atan2(centre.y - y, centre.x - x) - BATTER_LOOKS for x, y in corners]
        home = max(range(4), key=lambda k: math.cos(look[k]))
    return corners[home:] + corners[:home], told


@traced
def field(polygon):
    """One ball field (lon/lat) as `(table row, whether its shape says where home is)`, or None
    where it is too small for an infield."""
    lon0, lat0 = polygon.centroid.x, polygon.centroid.y
    sx = grounds.METRES * math.cos(math.radians(lat0))
    local = affinity.scale(affinity.translate(polygon, -lon0, -lat0), sx, grounds.METRES, origin=(0, 0))
    local = shapely.make_valid(local)
    box = shapely.minimum_rotated_rectangle(local)
    if box.geom_type != "Polygon":
        return None
    (home, first, _, third), told = home_corner(box, local)
    scale = 1.0
    while scale > 0.7:
        r = affinity.scale(box, scale, scale, origin=(*home, 0))
        if r.intersection(local).area >= grounds.INSIDE * r.area:
            break
        scale -= 0.05
    sides = sorted(((math.dist(home, c) * scale, c) for c in (first, third)), reverse=True)
    (long_m, along), (short_m, across) = sides
    if short_m < INFIELD_SIDE_M or (short_m < MIN_SIDE_M and long_m > 1.5 * short_m):
        return None
    if short_m < MIN_SIDE_M:
        long_m = short_m = INFIELD_GROWN_M
    # The rectangle keeps at home plate where the cap on its halves cuts it.
    hl, hs = (min(s / 2, grounds.MAX_HALF_M[PITCH]) for s in (long_m, short_m))
    step = lambda to, half: [half * (b - a) / math.dist(home, to) for a, b in zip(home, to)]  # noqa: E731
    (ux, uy), (vx, vy) = step(along, hl), step(across, hs)
    x, y = home[0] + ux + vx, home[1] + uy + vy
    bearing = math.atan2(uy, ux) % math.pi
    c, s = math.cos(bearing), math.sin(bearing)
    far_end = -(ux + vx) * c - (uy + vy) * s > 0
    right = -(ux + vx) * s + (uy + vy) * c > 0
    row = (
        round((lat0 + y / grounds.METRES) * 1e7),
        round((lon0 + x / sx) * 1e7),
        round(hl * 100),
        round(hs * 100),
        round(bearing / math.pi * 65536) % 65536,
        BALL_FIELD + far_end + 2 * right,
    )
    return row, told


@traced
def unnested(polygons, fields):
    """The `fields` of `polygons` without the outline drawn round several fields, and without the
    infield mapped again inside its own field. An outline often leaves its infields out, so the
    hull says what it holds."""
    tree = shapely.STRtree([p.centroid for p in polygons])
    inside = [
        [int(j) for j in tree.query(p.convex_hull, predicate="contains") if j != i and polygons[j].area < 0.5 * p.area]
        for i, p in enumerate(polygons)
    ]
    dropped = {i for i, held in enumerate(inside) if len(held) > 1}
    dropped |= {held[0] for held in inside if len(held) == 1}
    kept = [i for i in range(len(polygons)) if i not in dropped]
    return [fields[i] for i in kept]


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("table", type=Path)
    parser.add_argument("cache", type=Path)
    args = parser.parse_args()
    args.cache.mkdir(parents=True, exist_ok=True)
    windows = list(grounds.windows())
    found = ball_fields(args.cache, windows)
    inside = shapely.STRtree([shapely.box(*b) for _, bs in windows for b in bs])
    polygons, fields, guessed = [], [], 0
    for gid in sorted(found):
        for part in shapely.get_parts(shapely.from_wkb(bytes.fromhex(found[gid]))):
            if part.geom_type != "Polygon" or not len(inside.query(part.centroid, predicate="within")):
                continue
            got = field(part)
            if got:
                polygons.append(part)
                fields.append(got[0])
                guessed += not got[1]
    fields = unnested(polygons, fields)
    # A pitch's rectangle was fitted inside its field: its centre says which it was. A table
    # already holding ball fields loses them first, so a second run changes nothing.
    rows = [r for r in plazas.decode(args.table.read_bytes()) if r[5] not in range(BALL_FIELD, BALL_FIELD + 4)]
    taken = shapely.STRtree(polygons)
    kept = [
        r
        for r in rows
        if r[5] != PITCH or not len(taken.query(shapely.Point(r[1] * 1e-7, r[0] * 1e-7), predicate="within"))
    ]
    data = plazas.encode(kept + fields)
    args.table.write_bytes(data)
    print(
        f"{len(fields)} ball fields ({guessed} outlines with home plate by the rules' bearing) for "
        f"{len(rows) - len(kept)} pitches; {len(data):,} bytes"
    )


if __name__ == "__main__":
    main()
