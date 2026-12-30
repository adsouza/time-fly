# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy","pyarrow","fsspec","aiohttp","requests","shapely==2.2.0","zstandard==0.25.0"]
# ///
"""Add mapped places of worship, fire stations, police stations and municipal water towers to
`data/buildings/modern/building_uses.bin`.

Reads the existing `TBU1` table and keeps only kinds 1–4 (`Tomb`, `ParkHouse`, `Hospital`,
`HospitalHelipad`) and the schools (`bake_metro_schools.py`), so re-runs are idempotent. Scans Overture release `2026-11-18.0` across the
present-day survey windows (`bake_metro_grounds.windows()`), caching filtered results per
Parquet file in `CACHE_DIR`:

- `buildings/building`: explicit classes (`church`, `cathedral`, `chapel`, `mosque`, `temple`,
  `shrine`, `synagogue`, `fire_station`) or `subtype == "religious"`.
- `places/place`: `police_station`, `fire_station`, and worship categories (confidence >= 0.7,
  operating_status open or null) used to place police stations, fallback fire stations, and
  disambiguate `subtype == "religious"` buildings with no specific class.
- `base/infrastructure`: `class == "water_tower"`.

Kinds:
  1 Tomb, 2 ParkHouse, 3 Hospital, 4 HospitalHelipad (preserved from input)
  5 Church, 6 Mosque, 7 Temple, 8 Synagogue
  9 FireStation, 10 PoliceStation, 11 WaterTower
  12 School, 13 SchoolFront (preserved from input)
  14–18 the parts of a church (preserved from input; `bake_metro_church_parts.py`)

Priority merge order (lower wins):
  Tomb (0) < Worship 5..=8 (1) < Station/WaterTower 9..=11 (2) < Hospital 3..=4 (3)
  < School 12..=13 (4) < ParkHouse (5)

    uv run --script tools/bakers/bake_metro_civic.py data/buildings/modern/building_uses.bin CACHE_DIR PACKS_DIR

`--only ID...` scans those windows alone and keeps every other row of the table, for windows added
since the last whole bake (the Arctic towns: `--only murmansk norilsk talnakh tromso`).

The map data is © OpenStreetMap contributors (ODbL 1.0), via Overture Maps.
"""

import argparse
from concurrent.futures import ThreadPoolExecutor, as_completed
import json
import math
from pathlib import Path
import struct
import sys
import time

import numpy as np
import shapely
import zstandard

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tools/bake"))
import bake_metro_cemeteries as cem  # noqa: E402
import bake_metro_grounds as grounds  # noqa: E402
from timefly_bake.log import traced  # noqa: E402

BUCKET = "overturemaps-us-west-2"
RELEASE = grounds.RELEASE
METRES = grounds.METRES
TBU = cem.TBU
PART = cem.PART

TOMB, PARK_HOUSE, HOSPITAL, HOSPITAL_HELIPAD = 1, 2, 3, 4
CHURCH, MOSQUE, TEMPLE, SYNAGOGUE = 5, 6, 7, 8
FIRE_STATION, POLICE_STATION, WATER_TOWER = 9, 10, 11
SCHOOL, SCHOOL_FRONT = 12, 13
CHURCH_PARTS = range(14, 19)

PRIORITY = {
    TOMB: 0,
    CHURCH: 1,
    MOSQUE: 1,
    TEMPLE: 1,
    SYNAGOGUE: 1,
    FIRE_STATION: 2,
    POLICE_STATION: 2,
    WATER_TOWER: 2,
    HOSPITAL: 3,
    HOSPITAL_HELIPAD: 3,
    SCHOOL: 4,
    SCHOOL_FRONT: 4,
    **dict.fromkeys(CHURCH_PARTS, 1),
    PARK_HOUSE: 5,
}

BUILDING_CLASS_MAP = {
    "church": CHURCH,
    "cathedral": CHURCH,
    "chapel": CHURCH,
    "mosque": MOSQUE,
    "temple": TEMPLE,
    "shrine": TEMPLE,
    "synagogue": SYNAGOGUE,
    "fire_station": FIRE_STATION,
}

PLACE_WORSHIP_MAP = {
    "christian_place_of_worship": CHURCH,
    "muslim_place_of_worship": MOSQUE,
    "jewish_place_of_worship": SYNAGOGUE,
    "hindu_place_of_worship": TEMPLE,
    "buddhist_place_of_worship": TEMPLE,
}

PLACE_CLASSES = sorted(list(PLACE_WORSHIP_MAP.keys()) + ["police_station", "fire_station"])


@traced
def regional_default_worship(lat, lon):
    """Coarse regional fallback for `subtype == 'religious'` buildings with no class or POI."""
    # Israel / Palestine
    if 29.5 <= lat <= 33.4 and 34.2 <= lon <= 35.9:
        return SYNAGOGUE
    # Bali
    if -8.9 <= lat <= -8.0 and 114.4 <= lon <= 115.8:
        return TEMPLE
    # Middle East, North Africa, Pakistan, Central Asia, Turkey, Bangladesh, Malaysia, Indonesia
    if (
        (12.0 <= lat <= 42.0 and 26.0 <= lon <= 74.0)
        or (15.0 <= lat <= 37.5 and -17.5 <= lon <= 26.0)
        or (20.5 <= lat <= 26.7 and 88.0 <= lon <= 92.7)
        or (-11.0 <= lat <= 7.0 and 95.0 <= lon <= 141.0)
    ):
        return MOSQUE
    # India & Sri Lanka
    if 5.5 <= lat <= 35.5 and 68.0 <= lon <= 90.0:
        return TEMPLE
    # Philippines (mostly Christian)
    if 5.0 <= lat <= 21.0 and 116.5 <= lon <= 127.0:
        return CHURCH
    # East & Mainland SE Asia
    if 7.0 <= lat <= 46.0 and 92.0 <= lon <= 146.0:
        return TEMPLE
    return CHURCH


@traced
def decode_uses(path):
    data = path.read_bytes()
    assert data[:4] == b"TBU1", "not a TBU1 table"
    count = struct.unpack_from("<I", data, 4)[0]
    raw = zstandard.ZstdDecompressor().decompressobj().decompress(data[8:])
    assert len(raw) == count * TBU.size
    return [TBU.unpack_from(raw, i * TBU.size) for i in range(count)]


@traced
def stac_files(theme, typ, win_tree):
    """STAC parquet keys whose bbox intersects at least one survey window."""
    import requests

    col = requests.get(
        f"https://stac.overturemaps.org/{RELEASE}/{theme}/{typ}/collection.json",
        timeout=60,
    ).json()
    links = [l["href"] for l in col["links"] if l["rel"] == "item"]
    raw_boxes = col["extent"]["spatial"]["bbox"]
    boxes = raw_boxes[1:] if len(raw_boxes) > 1 else raw_boxes
    matched = []
    for bounds, link in zip(boxes, links, strict=True):
        a, b, c, d = bounds
        if len(win_tree.query(shapely.box(a, b, c, d), predicate="intersects")):
            matched.append((link, bounds))

    def resolve(pair):
        link, bounds = pair
        for attempt in range(4):
            try:
                item = requests.get(link, timeout=60).json()
                return item["assets"]["aws"]["href"].split(".com/")[1], bounds
            except Exception:
                if attempt == 3:
                    raise
                time.sleep(2**attempt)

    with ThreadPoolExecutor(16) as pool:
        return list(pool.map(resolve, matched))


@traced
def scan_file(s3, key, win_tree, win_boxes, cache_path, reader):
    if cache_path.exists():
        return json.loads(cache_path.read_text())
    import pyarrow.parquet as pq

    for attempt in range(4):
        try:
            pf = pq.ParquetFile(f"{BUCKET}/{key}", filesystem=s3)
            md = pf.metadata
            names = [md.row_group(0).column(i).path_in_schema for i in range(md.num_columns)]
            ix = {k: names.index(f"bbox.{k}") for k in ("xmin", "xmax", "ymin", "ymax")}
            rows = []
            for g in range(md.num_row_groups):
                st = {k: md.row_group(g).column(i).statistics for k, i in ix.items()}
                if not all(v is not None and v.has_min_max for v in st.values()):
                    continue
                rg_box = shapely.box(
                    st["xmin"].min, st["ymin"].min, st["xmax"].max, st["ymax"].max
                )
                hits = win_tree.query(rg_box, predicate="intersects")
                if not len(hits):
                    continue
                sub_boxes = [win_boxes[i] for i in hits]
                rows.extend(reader(pf, g, sub_boxes))
            break
        except Exception:
            if attempt == 3:
                raise
            time.sleep(2**attempt)
    tmp = cache_path.with_suffix(".tmp")
    tmp.write_text(json.dumps(rows))
    tmp.replace(cache_path)
    return rows


@traced
def filter_bbox_table(table, sub_boxes):
    import pyarrow as pa
    import pyarrow.compute as pc

    bb = table["bbox"]
    xmin = pc.struct_field(bb, "xmin").to_numpy()
    xmax = pc.struct_field(bb, "xmax").to_numpy()
    ymin = pc.struct_field(bb, "ymin").to_numpy()
    ymax = pc.struct_field(bb, "ymax").to_numpy()
    mask = np.zeros(len(table), dtype=bool)
    for w, s, e, n in sub_boxes:
        mask |= (xmin < e) & (xmax > w) & (ymin < n) & (ymax > s)
    return pa.array(mask)


@traced
def read_buildings(pf, g, sub_boxes):
    import pyarrow as pa
    import pyarrow.compute as pc

    t = pf.read_row_group(g, columns=["subtype", "class", "bbox"], use_threads=False)
    want_cls = pc.fill_null(pc.is_in(t["class"], value_set=pa.array(sorted(BUILDING_CLASS_MAP))), False)
    want_rel = pc.fill_null(pc.equal(t["subtype"], "religious"), False)
    pre = pc.or_(want_cls, want_rel)
    if not pc.any(pre).as_py():
        return []
    want = pc.and_(pre, filter_bbox_table(t, sub_boxes))
    if not pc.any(want).as_py():
        return []
    sub_t = pf.read_row_group(g, columns=["subtype", "class", "geometry"], use_threads=False).filter(want)
    out = []
    for r in sub_t.to_pylist():
        c = shapely.from_wkb(r["geometry"]).centroid
        out.append([round(c.y, 7), round(c.x, 7), r["subtype"], r["class"]])
    return out


@traced
def read_places(pf, g, sub_boxes):
    import pyarrow as pa
    import pyarrow.compute as pc

    t = pf.read_row_group(
        g, columns=["basic_category", "confidence", "operating_status", "bbox"], use_threads=False
    )
    cat_ok = pc.fill_null(pc.is_in(t["basic_category"], value_set=pa.array(PLACE_CLASSES)), False)
    conf_ok = pc.or_(pc.is_null(t["confidence"]), pc.greater_equal(t["confidence"], 0.7))
    op_ok = pc.or_(pc.is_null(t["operating_status"]), pc.equal(t["operating_status"], "open"))
    pre = pc.and_(cat_ok, pc.and_(conf_ok, op_ok))
    if not pc.any(pre).as_py():
        return []
    want = pc.and_(pre, filter_bbox_table(t, sub_boxes))
    if not pc.any(want).as_py():
        return []
    sub_t = pf.read_row_group(g, columns=["basic_category", "geometry"], use_threads=False).filter(want)
    out = []
    for r in sub_t.to_pylist():
        c = shapely.from_wkb(r["geometry"]).centroid
        out.append([round(c.y, 7), round(c.x, 7), r["basic_category"]])
    return out


@traced
def read_water_towers(pf, g, sub_boxes):
    import pyarrow.compute as pc

    t = pf.read_row_group(g, columns=["class", "bbox"], use_threads=False)
    pre = pc.fill_null(pc.equal(t["class"], "water_tower"), False)
    if not pc.any(pre).as_py():
        return []
    want = pc.and_(pre, filter_bbox_table(t, sub_boxes))
    if not pc.any(want).as_py():
        return []
    sub_t = pf.read_row_group(g, columns=["geometry"], use_threads=False).filter(want)
    out = []
    for r in sub_t.to_pylist():
        c = shapely.from_wkb(r["geometry"]).centroid
        out.append([round(c.y, 7), round(c.x, 7)])
    return out


@traced
def fetch_layer(cache, tag, theme, typ, win_tree, win_boxes, reader):
    import pyarrow.fs as pafs

    layer_dir = cache / tag
    layer_dir.mkdir(parents=True, exist_ok=True)
    merged = cache / f"{tag}.json"
    if merged.exists():
        rows = json.loads(merged.read_text())
        print(f"{tag}: {len(rows)} cached rows", flush=True)
        return rows
    t0 = time.time()
    files = stac_files(theme, typ, win_tree)
    print(f"{tag}: scanning {len(files)} STAC parquet files", flush=True)
    s3 = pafs.S3FileSystem(anonymous=True, region="us-west-2")

    rows = []
    done = 0
    with ThreadPoolExecutor(16) as pool:
        futs = [
            pool.submit(scan_file, s3, key, win_tree, win_boxes, layer_dir / f"{idx:04d}.json", reader)
            for idx, (key, _) in enumerate(files)
        ]
        for fut in as_completed(futs):
            rows.extend(fut.result())
            done += 1
            if done % 20 == 0 or done == len(files):
                print(
                    f"  {tag}: {done}/{len(files)} files, {len(rows)} rows ({time.time() - t0:.1f}s)",
                    flush=True,
                )
    merged.write_text(json.dumps(rows))
    return rows


@traced
def match_packs(packs_dir, buildings, places, water_towers):
    """Match extracted Overture civic features to non-part `TMB2` pack rows."""
    explicit_b = []
    generic_b = []
    for lat, lon, sub, cls in buildings:
        if cls in BUILDING_CLASS_MAP:
            explicit_b.append((lat, lon, BUILDING_CLASS_MAP[cls]))
        elif sub == "religious":
            generic_b.append((lat, lon))

    worship_pois = [(lat, lon, PLACE_WORSHIP_MAP[cat]) for lat, lon, cat in places if cat in PLACE_WORSHIP_MAP]
    police_pois = [(lat, lon) for lat, lon, cat in places if cat == "police_station"]
    fire_pois = [(lat, lon) for lat, lon, cat in places if cat == "fire_station"]

    exp_pts = shapely.points([x[1] for x in explicit_b], [x[0] for x in explicit_b]) if explicit_b else np.empty(0)
    gen_pts = shapely.points([x[1] for x in generic_b], [x[0] for x in generic_b]) if generic_b else np.empty(0)
    wp_pts = shapely.points([x[1] for x in worship_pois], [x[0] for x in worship_pois]) if worship_pois else np.empty(0)
    pol_pts = shapely.points([x[1] for x in police_pois], [x[0] for x in police_pois]) if police_pois else np.empty(0)
    fir_pts = shapely.points([x[1] for x in fire_pois], [x[0] for x in fire_pois]) if fire_pois else np.empty(0)
    wt_pts = shapely.points([x[1] for x in water_towers], [x[0] for x in water_towers]) if water_towers else np.empty(0)

    exp_tree = shapely.STRtree(exp_pts) if len(exp_pts) else None
    gen_tree = shapely.STRtree(gen_pts) if len(gen_pts) else None
    wp_tree = shapely.STRtree(wp_pts) if len(wp_pts) else None
    pol_tree = shapely.STRtree(pol_pts) if len(pol_pts) else None
    fir_tree = shapely.STRtree(fir_pts) if len(fir_pts) else None
    wt_tree = shapely.STRtree(wt_pts) if len(wt_pts) else None

    found = {}

    def put(lat_e7, lon_e7, kind):
        key = (lat_e7, lon_e7)
        held = found.get(key)
        if held is None or PRIORITY[kind] < PRIORITY[held]:
            found[key] = kind

    pack_paths = sorted(packs_dir.glob("*.ohb"), key=lambda p: int(p.stem))
    print(f"Matching against {len(pack_paths)} building packs...", flush=True)
    for idx, path in enumerate(pack_paths):
        rows = cem.unpack_pack(path.read_bytes())
        if len(rows) == 0:
            continue
        non_part = rows[(rows[:, 4] & PART) == 0]
        if len(non_part) == 0:
            continue
        min_lat = non_part[:, 0].min() * 1e-7 - 0.002
        max_lat = non_part[:, 0].max() * 1e-7 + 0.002
        min_lon = non_part[:, 1].min() * 1e-7 - 0.002
        max_lon = non_part[:, 1].max() * 1e-7 + 0.002
        pbox = shapely.box(min_lon, min_lat, max_lon, max_lat)

        hit_exp = exp_tree.query(pbox, predicate="intersects") if exp_tree else []
        hit_gen = gen_tree.query(pbox, predicate="intersects") if gen_tree else []
        hit_pol = pol_tree.query(pbox, predicate="intersects") if pol_tree else []
        hit_fir = fir_tree.query(pbox, predicate="intersects") if fir_tree else []
        hit_wt = wt_tree.query(pbox, predicate="intersects") if wt_tree else []
        if not (len(hit_exp) or len(hit_gen) or len(hit_pol) or len(hit_fir) or len(hit_wt)):
            continue

        polys = [
            cem.footprint(int(r[0]), int(r[1]), int(r[2]), int(r[3]), int(r[6]))
            for r in non_part
        ]
        fp_tree = shapely.STRtree(polys)

        def match_nearest(pt, max_m):
            hits = fp_tree.query(pt, predicate="intersects")
            if len(hits):
                return int(hits[0])
            deg = max_m / METRES
            near = fp_tree.query(pt.buffer(deg), predicate="intersects")
            if not len(near):
                return None
            lat = pt.y
            sx = METRES * math.cos(math.radians(lat))
            best_i, best_d = None, max_m
            for i in near:
                r = non_part[int(i)]
                d = math.hypot((r[1] * 1e-7 - pt.x) * sx, (r[0] * 1e-7 - lat) * METRES)
                if d < best_d:
                    best_d = d
                    best_i = int(i)
            return best_i

        for j in hit_exp:
            pt = exp_pts[int(j)]
            i = match_nearest(pt, 12.0)
            if i is not None:
                r = non_part[i]
                put(int(r[0]), int(r[1]), explicit_b[int(j)][2])

        for j in hit_gen:
            pt = gen_pts[int(j)]
            i = match_nearest(pt, 12.0)
            if i is None:
                continue
            r = non_part[i]
            kind = None
            if wp_tree is not None:
                wp_hits = wp_tree.query(polys[i], predicate="intersects")
                if len(wp_hits):
                    kind = worship_pois[int(wp_hits[0])][2]
            if kind is None:
                kind = regional_default_worship(r[0] * 1e-7, r[1] * 1e-7)
            put(int(r[0]), int(r[1]), kind)

        for j in hit_pol:
            pt = pol_pts[int(j)]
            hits = fp_tree.query(pt, predicate="intersects")
            if len(hits):
                i = int(hits[0])
                r = non_part[i]
                area = 4.0 * int(r[2]) * int(r[3]) * 0.01
                height_m = int(r[5]) * 0.1
                if 120.0 <= area <= 5000.0 and height_m <= 24.0:
                    put(int(r[0]), int(r[1]), POLICE_STATION)

        for j in hit_fir:
            pt = fir_pts[int(j)]
            hits = fp_tree.query(pt, predicate="intersects")
            if len(hits):
                i = int(hits[0])
                r = non_part[i]
                area = 4.0 * int(r[2]) * int(r[3]) * 0.01
                height_m = int(r[5]) * 0.1
                if 120.0 <= area <= 5000.0 and height_m <= 24.0:
                    put(int(r[0]), int(r[1]), FIRE_STATION)

        for j in hit_wt:
            pt = wt_pts[int(j)]
            hits = fp_tree.query(pt, predicate="intersects")
            i = int(hits[0]) if len(hits) else match_nearest(pt, 8.0)
            if i is not None:
                r = non_part[i]
                area = 4.0 * int(r[2]) * int(r[3]) * 0.01
                if area <= 600.0:
                    put(int(r[0]), int(r[1]), WATER_TOWER)

        if (idx + 1) % 500 == 0 or idx + 1 == len(pack_paths):
            print(f"  matched {idx + 1}/{len(pack_paths)} packs, {len(found)} civic hits", flush=True)

    return found


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("building_uses", type=Path)
    parser.add_argument("cache", type=Path)
    parser.add_argument("packs", type=Path)
    parser.add_argument("--only", nargs="+", metavar="ID", help="scan these windows alone, and add to the table")
    args = parser.parse_args()
    args.cache.mkdir(parents=True, exist_ok=True)

    existing = decode_uses(args.building_uses)
    kinds = range(1, 19) if args.only else (TOMB, PARK_HOUSE, HOSPITAL, HOSPITAL_HELIPAD, SCHOOL, SCHOOL_FRONT, *CHURCH_PARTS)
    kept = [(lat, lon, k) for lat, lon, k in existing if k in kinds]
    print(f"Preserved {len(kept)} existing rows from {args.building_uses}", flush=True)

    every = list(grounds.windows())
    if args.only:
        missing = set(args.only) - {name for name, _ in every}
        assert not missing, f"no such windows: {sorted(missing)}"
        every = [window for window in every if window[0] in args.only]
    win_boxes = [b for _, bs in every for b in bs]
    win_tree = shapely.STRtree([shapely.box(*b) for b in win_boxes])

    buildings = fetch_layer(args.cache, "buildings", "buildings", "building", win_tree, win_boxes, read_buildings)
    places = fetch_layer(args.cache, "places", "places", "place", win_tree, win_boxes, read_places)
    water_towers = fetch_layer(args.cache, "water_towers", "base", "infrastructure", win_tree, win_boxes, read_water_towers)

    civic = match_packs(args.packs, buildings, places, water_towers)

    merged = {}
    for lat, lon, k in kept:
        merged[(lat, lon)] = k
    for (lat, lon), k in civic.items():
        held = merged.get((lat, lon))
        if held is None or PRIORITY[k] < PRIORITY[held]:
            merged[(lat, lon)] = k

    rows = sorted((lat, lon, k) for (lat, lon), k in merged.items())
    data = cem.encode_uses(rows)
    args.building_uses.write_bytes(data)

    counts = {k: sum(1 for *_, kind in rows if kind == k) for k in range(1, 19)}
    print(f"Wrote {len(rows)} rows {counts}, {len(data):,} bytes -> {args.building_uses}", flush=True)


if __name__ == "__main__":
    main()
