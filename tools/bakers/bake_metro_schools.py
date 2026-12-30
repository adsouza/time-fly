# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy","pyarrow","fsspec","aiohttp","requests","shapely==2.2.0","zstandard==0.25.0"]
# ///
"""Add mapped schools to `data/buildings/modern/building_uses.bin`.

Scans Overture release `2026-11-18.0` across the present-day survey windows
(`bake_metro_grounds.windows()`), caching filtered results per Parquet file in `CACHE_DIR`:

- `base/land_use`: class `school` (OpenStreetMap `amenity=school` areas), the grounds.
- `buildings/building`: class `school` (`building=school`), for schools mapped with no grounds.

Every surveyed building or part in a school's grounds of at least `MIN_SCHOOL_M2` is a school
building (kind 12): sheds and shelters keep their look. The bulkiest whole building of each
grounds, or a `building=school` outside any, is the one with the entrance (kind 13). Grounds over
`MAX_GROUNDS_M2` are a quarter mapped as a school, and hold too many buildings that aren't one.
Every other use already in the table wins over a school (a school's chapel stays a chapel), but
for a park's plain pavilion. Existing school rows are dropped first, so re-runs are idempotent.

    uv run --script tools/bakers/bake_metro_schools.py data/buildings/modern/building_uses.bin CACHE_DIR PACKS_DIR

The map data is © OpenStreetMap contributors (ODbL 1.0), via Overture Maps.
"""

import argparse
from collections import Counter
from pathlib import Path
import sys

import numpy as np
import shapely

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "bake"))
import bake_metro_cemeteries as cem  # noqa: E402
import bake_metro_civic as civic  # noqa: E402
import bake_metro_grounds as grounds  # noqa: E402
from timefly_bake.log import traced  # noqa: E402

SCHOOL, SCHOOL_FRONT = civic.SCHOOL, civic.SCHOOL_FRONT
MIN_SCHOOL_M2 = 120.0
MAX_GROUNDS_M2 = 400_000.0
# A `building=school`'s centre is this near (degrees, about 10 m) its surveyed box's.
NEAR_DEG = 1e-4


@traced
def read_schools(columns, classes=("school",)):
    """A `civic.scan_file` reader of the rows of `classes`, their geometry as hex WKB."""

    def read(pf, g, sub_boxes):
        import pyarrow as pa
        import pyarrow.compute as pc

        t = pf.read_row_group(g, columns=["class", "bbox"], use_threads=False)
        want = pc.fill_null(pc.is_in(t["class"], value_set=pa.array(classes)), False)
        if not pc.any(want).as_py():
            return []
        want = pc.and_(want, civic.filter_bbox_table(t, sub_boxes))
        if not pc.any(want).as_py():
            return []
        rows = pf.read_row_group(g, columns=columns, use_threads=False).filter(want)
        return [[r["id"], r["geometry"].hex()] for r in rows.to_pylist()]

    return read


@traced
def polygons(rows):
    """Each area once, its polygons apart."""
    found = {gid: wkb for gid, wkb in rows}
    parts = [p for gid in sorted(found) for p in shapely.get_parts(shapely.from_wkb(bytes.fromhex(found[gid])))]
    return [p for p in parts if p.geom_type == "Polygon"]


@traced
def match(packs, areas, buildings):
    """The school rows `{(lat_e7, lon_e7): kind}` of the packs."""
    areas = [a for a in areas if cem.area_m2(a) <= MAX_GROUNDS_M2]
    in_areas = shapely.STRtree(areas)
    centres = shapely.STRtree([b.centroid for b in buildings])
    found, fronts, alone = {}, {}, set()
    for path in sorted(packs.glob("*.ohb"), key=lambda p: int(p.stem)):
        rows = cem.unpack_pack(path.read_bytes())
        if not len(rows):
            continue
        points = shapely.points(rows[:, 1] * 1e-7, rows[:, 0] * 1e-7)
        m2 = 4.0 * rows[:, 2] * rows[:, 3] * 0.01
        part = (rows[:, 4] & cem.PART) != 0
        area_of = dict(zip(*(k.tolist() for k in in_areas.query(points, predicate="within"))))
        for i, area in area_of.items():
            if m2[i] < MIN_SCHOOL_M2:
                continue
            key = (int(rows[i, 0]), int(rows[i, 1]))
            found[key] = SCHOOL
            bulk = float(m2[i] * rows[i, 5])
            if not part[i] and bulk > fronts.get(area, (0.0, key))[0]:
                fronts[area] = (bulk, key)
        # A `building=school` outside any grounds.
        near = centres.query(points, predicate="dwithin", distance=NEAR_DEG)[0]
        for i in np.unique(near).tolist():
            if i not in area_of and not part[i] and m2[i] >= MIN_SCHOOL_M2:
                alone.add((int(rows[i, 0]), int(rows[i, 1])))
    found.update({key: SCHOOL_FRONT for _, key in fronts.values()})
    found.update({key: SCHOOL_FRONT for key in alone})
    return found


@traced
def merge(existing, schools):
    """The table's rows with `schools` among them."""
    held = {(lat, lon): k for lat, lon, k in existing if k not in (SCHOOL, SCHOOL_FRONT)}
    for key, kind in schools.items():
        if held.get(key, civic.PARK_HOUSE) == civic.PARK_HOUSE:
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
    reader = read_schools(["id", "class", "geometry"])
    areas = polygons(civic.fetch_layer(args.cache, "school_grounds", "base", "land_use", tree, boxes, reader))
    buildings = polygons(civic.fetch_layer(args.cache, "school_buildings", "buildings", "building", tree, boxes, reader))
    print(f"{len(areas)} school grounds, {len(buildings)} school buildings", flush=True)
    rows = merge(existing, match(args.packs, areas, buildings))
    data = cem.encode_uses(rows)
    args.building_uses.write_bytes(data)
    print(f"{len(rows)} rows {dict(sorted(Counter(k for *_, k in rows).items()))}, {len(data):,} bytes")


if __name__ == "__main__":
    main()
