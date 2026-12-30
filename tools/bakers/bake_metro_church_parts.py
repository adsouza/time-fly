# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy","pyarrow","fsspec","aiohttp","requests","shapely==2.2.0","zstandard==0.25.0"]
# ///
"""Add the churches that OpenStreetMap maps in parts to `data/buildings/modern/building_uses.bin`.

A building with parts stands in the packs as its parts alone, so `bake_metro_civic.py`, which marks
whole buildings, never finds it: Trinity Church on Broadway, Grace Cathedral in San Francisco.

Scans Overture release `2026-11-18.0` across the present-day survey windows
(`bake_metro_grounds.windows()`), caching filtered results per Parquet file in `CACHE_DIR`:

- `buildings/building`: classes `church`, `cathedral` and `chapel` with parts, and religious
  buildings with parts that have no class but are named a church (Grace Cathedral).
- `buildings/building_part`: the parts of those.

Each surveyed part of a church is one of five kinds, by its mapped roof (`roof:shape`):

  14 ChurchWall: flat, or under a higher part.
  15 ChurchHall: under a gable.
  16 ChurchTower: a tower under a spire.
  17 ChurchSpire: all roof, on top of another part.
  18 ChurchDome: a dome on a low drum.

Two fifths of the parts have no mapped roof. Of those one too thin for anything else is a spire on
its tower, a wide one that stands on the ground a hall, and the rest are walls: a tower with a flat
top, as Grace Cathedral's two are. Every other use already
in the table wins. Existing rows of these kinds are dropped first, so re-runs are idempotent.

    uv run --script tools/bakers/bake_metro_church_parts.py data/buildings/modern/building_uses.bin CACHE_DIR PACKS_DIR

The map data is © OpenStreetMap contributors (ODbL 1.0), via Overture Maps.
"""

import argparse
from collections import Counter, defaultdict
from pathlib import Path
import re
import sys

import numpy as np
import shapely

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "bake"))
import bake_metro_cemeteries as cem  # noqa: E402
import bake_metro_civic as civic  # noqa: E402
import bake_metro_grounds as grounds  # noqa: E402
from timefly_bake.log import traced  # noqa: E402

CHURCH_CLASSES = ("cathedral", "chapel", "church")
# What a church is called where these packs are.
NAMED = re.compile(
    r"church|chapel|cathedral|basilica|minster|\babbey|kirche|kapelle|\bdom\b|münster|\w*kerk\b|kirke|kyrka|kirkko"
    r"|église|cathédrale|basilique|chapelle|iglesia|catedral|basílica|capilla|parroquia|igreja|capela|església"
    r"|chiesa|duomo|cattedrale|\bsan(?:to?|ta)?\b|\bsaint|\bst\b|kościół|katedra|kostel|chrám|templom|biserica|crkva"
    r"|церковь|храм|собор|часовня|церква|църква|ναός|εκκλησία|ეკლესია|ტაძარი|եկեղեցի|教堂|教会|성당|교회",
    re.IGNORECASE,
)
WALL, HALL, TOWER, SPIRE, DOME = 14, 15, 16, 17, 18
KINDS = (WALL, HALL, TOWER, SPIRE, DOME)
ROOFS = {
    "gabled": HALL,
    "half_hipped": HALL,
    "hipped": HALL,
    "gambrel": HALL,
    "mansard": HALL,
    "saltbox": HALL,
    "round": HALL,
    "pyramidal": TOWER,
    "dome": DOME,
    "onion": DOME,
    "flat": WALL,
    "skillion": WALL,
    "sawtooth": WALL,
}
# A part whose roof is this share of it or more is all roof.
ALL_ROOF = 0.8
# A higher part over this share of one hides its roof.
COVERED = 0.35
# A box over this share of a part stands for the whole of it, tower, spire or dome.
WHOLE = 0.55
# A tower's longest side (m), and how many times that it is at least as tall.
TOWER_M, SLIM = 14.0, 1.5
# The longest side (m) of a part that can only be a spire, where the roof isn't mapped.
NEEDLE_M = 5.0
# The least and greatest width (m) and the least height of a hall whose roof isn't mapped.
HALL_M, HALL_HIGH_M = (5.0, 36.0), 5.0


@traced
def read_churches(pf, g, sub_boxes):
    """The churches mapped in parts, as `[id, outline as hex WKB]`."""
    import pyarrow as pa
    import pyarrow.compute as pc

    t = pf.read_row_group(g, columns=["subtype", "class", "has_parts", "bbox"], use_threads=False)
    want = pc.fill_null(pc.is_in(t["class"], value_set=pa.array(CHURCH_CLASSES)), False)
    unsaid = pc.and_(pc.fill_null(pc.equal(t["subtype"], "religious"), False), pc.is_null(t["class"]))
    want = pc.and_(pc.or_(want, unsaid), pc.fill_null(t["has_parts"], False))
    if not pc.any(want).as_py():
        return []
    want = pc.and_(want, civic.filter_bbox_table(t, sub_boxes))
    if not pc.any(want).as_py():
        return []
    rows = pf.read_row_group(g, columns=["id", "class", "names", "geometry"], use_threads=False).filter(want)
    return [
        [r["id"], r["geometry"].hex()]
        for r in rows.to_pylist()
        if r["class"] or NAMED.search((r["names"] or {}).get("primary") or "")
    ]


@traced
def read_parts(churches):
    """A `civic.scan_file` reader of the parts of `churches` (their IDs)."""

    def read(pf, g, sub_boxes):
        import pyarrow as pa
        import pyarrow.compute as pc

        t = pf.read_row_group(g, columns=["building_id"], use_threads=False)
        want = pc.fill_null(pc.is_in(t["building_id"], value_set=pa.array(churches)), False)
        if not pc.any(want).as_py():
            return []
        columns = ["building_id", "height", "min_height", "roof_height", "roof_shape", "geometry"]
        rows = pf.read_row_group(g, columns=columns, use_threads=False).filter(want)
        return [
            [r["building_id"], r["height"], r["min_height"], r["roof_height"], r["roof_shape"], r["geometry"].hex()]
            for r in rows.to_pylist()
        ]

    return read


@traced
def kind_of(row, others, roof):
    """The kind of the pack `row`, one of a church's: `(outline in metres, base m, top m)`.
    `others` are the church's other rows, and `roof` is the mapped part it belongs to:
    `(shape, roof height, share of the part it covers)`."""
    box, base, top = row
    over = [o for o, _, high in others if high > top + 0.5]
    if over and shapely.union_all(over).intersection(box).area > COVERED * box.area:
        return WALL
    shape, roof_m, share = roof
    xy = np.asarray(box.exterior.coords)
    sides = sorted(float(np.hypot(*(xy[i + 1] - xy[i]))) for i in (0, 1))
    tall = top - base
    slim = sides[1] <= TOWER_M and tall >= SLIM * sides[1]
    if shape is None:
        if slim:
            return TOWER if sides[1] <= NEEDLE_M else WALL
        wide = HALL_M[0] <= sides[0] <= HALL_M[1] and tall >= HALL_HIGH_M
        return HALL if base == 0.0 and wide else WALL
    kind = ROOFS.get(shape, WALL)
    if kind in (TOWER, DOME) and share < WHOLE:
        return WALL
    if kind == TOWER and (base > 0.0 and not slim or (roof_m or 0.0) >= ALL_ROOF * tall):
        return SPIRE if base > 0.0 else TOWER
    return kind


@traced
def local(geometry, lat, lon):
    """`geometry` in metres about `lat`, `lon`."""
    scale = np.array([civic.METRES * np.cos(np.radians(lat)), civic.METRES])
    return shapely.transform(geometry, lambda xy: (xy - [lon, lat]) * scale)


@traced
def match_church(rows, parts):
    """The kinds of one church's pack rows, given its mapped parts."""
    lat, lon = rows[0, 0] * 1e-7, rows[0, 1] * 1e-7
    boxes = [local(cem.footprint(*(int(v) for v in (r[0], r[1], r[2], r[3], r[6]))), lat, lon) for r in rows]
    placed = [
        (box, float(int(r[4]) & ~cem.PART & 0xFFFF) * 0.1, float(r[5]) * 0.1)
        for box, r in zip(boxes, rows, strict=True)
    ]
    mapped = [(local(shapely.from_wkb(bytes.fromhex(wkb)), lat, lon), *rest) for *rest, wkb in parts]
    found = {}
    for i, row in enumerate(placed):
        box, _, top = row

        def fit(part):
            outline, height, _, _, _ = part
            level = 1.0 if height is None or abs(height - top) < 0.3 else 0.3
            return level * outline.intersection(box).area / outline.union(box).area

        best = max(mapped, key=fit)
        share = best[0].intersection(box).area / best[0].area
        roof = (best[4], best[3], share) if fit(best) > 0.05 else (None, None, 0.0)
        found[int(rows[i, 0]), int(rows[i, 1])] = kind_of(row, placed[:i] + placed[i + 1 :], roof)
    return found


@traced
def match(packs, churches, parts):
    """The church rows `{(lat_e7, lon_e7): kind}` of the packs."""
    of = defaultdict(list)
    for church, *part in parts:
        of[church].append(part)
    ids = sorted(i for i in churches if i in of)
    tree = shapely.STRtree([shapely.from_wkb(bytes.fromhex(churches[i])) for i in ids])
    held = defaultdict(list)
    for path in sorted(packs.glob("*.ohb"), key=lambda p: int(p.stem)):
        rows = cem.unpack_pack(path.read_bytes())
        rows = rows[(rows[:, 4] & cem.PART) != 0]
        if not len(rows):
            continue
        points = shapely.points(rows[:, 1] * 1e-7, rows[:, 0] * 1e-7)
        for i, church in zip(*(k.tolist() for k in tree.query(points, predicate="within"))):
            held[ids[church]].append(tuple(int(v) for v in rows[i]))
    found = {}
    for church, rows in sorted(held.items()):
        found.update(match_church(np.array(sorted(set(rows))), of[church]))
    return found


@traced
def merge(existing, churches):
    """The table's rows with `churches` among them."""
    held = {(lat, lon): k for lat, lon, k in existing if k not in KINDS}
    for key, kind in churches.items():
        # A church in a school's grounds, or with a park's plain look, is a church first.
        if held.get(key, civic.PARK_HOUSE) in (civic.PARK_HOUSE, civic.SCHOOL, civic.SCHOOL_FRONT):
            held[key] = kind
    return sorted((lat, lon, k) for (lat, lon), k in held.items())


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("building_uses", type=Path)
    parser.add_argument("cache", type=Path)
    parser.add_argument("packs", type=Path)
    args = parser.parse_args()
    args.cache.mkdir(parents=True, exist_ok=True)
    existing = civic.decode_uses(args.building_uses)
    boxes = [b for _, bs in grounds.windows() for b in bs]
    tree = shapely.STRtree([shapely.box(*b) for b in boxes])
    churches = dict(civic.fetch_layer(args.cache, "churches", "buildings", "building", tree, boxes, read_churches))
    reader = read_parts(sorted(churches))
    parts = civic.fetch_layer(args.cache, "church_parts", "buildings", "building_part", tree, boxes, reader)
    print(f"{len(churches)} churches in {len(parts)} parts", flush=True)
    rows = merge(existing, match(args.packs, churches, parts))
    data = cem.encode_uses(rows)
    args.building_uses.write_bytes(data)
    print(f"{len(rows)} rows {dict(sorted(Counter(k for *_, k in rows).items()))}, {len(data):,} bytes")


if __name__ == "__main__":
    main()
