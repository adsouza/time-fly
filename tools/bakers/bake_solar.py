# /// script
# requires-python = ">=3.11"
# dependencies = ["aiohttp", "fsspec", "numpy", "pyarrow", "requests", "scipy", "shapely>=2.1"]
# ///
"""Bake the outlines of the world's solar farms (`data/industry/solar_*.bin`).

    uv run --script tools/bakers/bake_solar.py fetch CACHE_DIR [--release R]
    uv run --script tools/bakers/bake_solar.py bake CACHE_DIR data/industry

It writes two tables, which are kept apart because their licences don't mix (see
`data/industry/solar_README.md`). The game leaves out a plant of the second that the first has.

- `solar_osm.bin`: OpenStreetMap's solar plants, and its larger fields of panels that no plant
  holds, through Overture Maps' `base/infrastructure` (`source_tags`).
- `solar_sam.bin`: TransitionZero's Solar Asset Mapper (TZ-SAM), found in satellite pictures.

Where OpenStreetMap maps a plant's rows one by one, they say which way the rows run, and so
whether the panels lie fixed, facing the sun at noon, or turn after it about an axis from north
to south. Another plant of OpenStreetMap's takes after those round it. One of TZ-SAM's goes by
its country and size (`TRACKERS`).

Layout, little-endian: the magic b"TFSO", a u32 count of cells, then for each cell of `CELL_DEG`
degrees that has any plants its bounds as i32 west, south, east and north (1e-5 degrees), a u32
offset into what follows the index and a u32 length. Each cell is a zstd frame of plants:

- i32 latitude and i32 longitude of its first corner (1e-5 degrees), u8 kind (`KINDS`), u8 which
  way its rows run (degrees from north, clockwise, below 180), u16 the first year it stands (0
  where unknown) and u8 corners;
- the step from each corner to the next, first of latitude and then of longitude, as
  variable-length numbers with the sign in the lowest bit (`_short`).

An outline is one ring that doesn't cross itself. One with holes is cut into pieces without.
"""

from __future__ import annotations

import argparse
import json
import re
import sqlite3
import struct
import sys
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
import shapely
from shapely.strtree import STRtree

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "bake"))
from timefly_bake.log import traced

RELEASE = "2026-12-16.0"
SAM = "https://zenodo.org/api/records/20843067/files/TZ-SAM.gpkg/content"
MAGIC = b"TFSO"
KINDS = {"fixed": 0, "tracked": 1, "troughs": 2, "mirrors": 3}
CELL_DEG = 1.0
DEGREE_M = 111_195.0
# The smallest plant kept, and the smallest field of panels that no plant holds
# or that only TZ-SAM has (m²).
LEAST_M2 = 5_000.0
LEAST_FIELD_M2 = 10_000.0
# Corners that move the outline less than this (m) are left out: TZ-SAM's follow a picture's pixels
# of 10 m. So are holes smaller than this.
SIMPLER_M = {"solar_osm.bin": 5.0, "solar_sam.bin": 9.0}
LEAST_HOLE_M2 = 2_500.0
MOST_CORNERS = 255
# A mapped row is at least this long (m) and this many times as long as wide.
ROW_M = 8.0
ROW_RATIO = 2.5
# Rows this near (degrees) to north and south turn after the sun.
TURNS_DEG = 30.0
# A plant whose rows nobody maps takes after this many round it.
NEIGHBOURS = 9
# Mirrors make steam in plants this large (m²) and this near the equator; "thermal" plants
# elsewhere heat water for a town in flat boxes, laid out as fixed panels are.
LEAST_THERMAL_M2 = 80_000.0
MOST_THERMAL_LAT = 45.0
# Where most large plants turn after the sun (south, west, north, east), and from which size (m²):
# the United States and Mexico, South America, Iberia, the south of Italy, Egypt to Oman, southern
# Africa, Australia, Uzbekistan.
TRACKERS = (
    ((14.0, -125.0, 43.0, -66.0), 60_000.0),
    ((-56.0, -82.0, 8.0, -34.0), 100_000.0),
    ((36.0, -9.6, 42.5, 0.5), 150_000.0),
    ((36.5, 8.0, 42.0, 18.6), 150_000.0),
    ((16.0, 25.0, 33.0, 60.0), 200_000.0),
    ((-35.0, 11.0, -15.0, 33.0), 100_000.0),
    ((-44.0, 112.0, -10.0, 154.0), 60_000.0),
    ((37.0, 56.0, 45.0, 73.0), 200_000.0),
)


# --- fetch ---------------------------------------------------------------------------------------


@traced
def fetch(cache: Path, release: str) -> None:
    import fsspec
    import pyarrow as pa
    import pyarrow.compute as pc
    import pyarrow.parquet as pq
    from timefly_bake import overture

    if not (cache / "TZ-SAM.gpkg").exists():
        raise SystemExit(f"Download this first:\n{cache / 'TZ-SAM.gpkg'}: {SAM}")
    fs = fsspec.filesystem("https", client_kwargs={"trust_env": True})
    out = cache / "overture"
    out.mkdir(parents=True, exist_ok=True)

    def one(key: str) -> None:
        done = out / (Path(key).stem + ".parquet")
        if done.exists():
            return
        file = pq.ParquetFile(
            fs.open(f"{overture.HOST}/{key}", block_size=1 << 20), pre_buffer=True
        )
        tables = []
        for g in range(file.metadata.num_row_groups):
            table = file.read_row_group(g, columns=["class", "source_tags", "geometry"])
            table = table.filter(
                pc.is_in(table["class"], pa.array(["plant", "generator"]))
            )
            tags = table["source_tags"].to_pylist()
            keep = [_is_solar(dict(t or [])) for t in tags]
            if any(keep):
                tables.append(table.filter(pa.array(keep, pa.bool_())))
        if tables:
            part = done.with_suffix(".tmp")
            pq.write_table(pa.concat_tables(tables), part, compression="zstd")
            part.replace(done)

    with ThreadPoolExecutor(6) as pool:
        list(pool.map(one, overture.keys(release, "base", "infrastructure")))


def _is_solar(tags: dict) -> bool:
    if "roof" in (tags.get("generator:place"), tags.get("location")):
        return False
    sources = tags.get("plant:source", "") + tags.get("generator:source", "")
    return "solar" in sources


# --- the sources ---------------------------------------------------------------------------------


def _m2(shapes) -> np.ndarray:
    south, north = shapely.bounds(shapes)[:, [1, 3]].T
    return shapely.area(shapes) * DEGREE_M**2 * np.cos(np.radians((south + north) / 2))


def _year(text) -> int:
    found = re.search(r"\b(19[5-9]\d|20[0-3]\d)\b", str(text or ""))
    return int(found.group(1)) if found else 0


@traced
def load_osm(cache: Path) -> tuple[list[dict], np.ndarray]:
    """The plants, and every mapped row: longitude, latitude and the way it runs (degrees)."""
    import pyarrow.parquet as pq

    plants, fields, rows = [], [], []
    for path in sorted((cache / "overture").glob("*.parquet")):
        columns = ["class", "source_tags", "geometry"]
        for batch in pq.ParquetFile(path).iter_batches(200_000, columns=columns):
            shapes = shapely.from_wkb(batch["geometry"].to_numpy(zero_copy_only=False))
            polygons = np.isin(shapely.get_type_id(shapes), (3, 6))
            plant = np.array(batch["class"].to_pylist()) == "plant"
            m2 = np.where(polygons, _m2(shapes), 0)
            for k in np.nonzero(plant & (m2 >= LEAST_M2))[0]:
                plants.append(
                    _plant(shapes[k], dict(batch["source_tags"][int(k)].as_py()), m2[k])
                )
            for k in np.nonzero(~plant & (m2 >= LEAST_FIELD_M2))[0]:
                fields.append(
                    _plant(shapes[k], dict(batch["source_tags"][int(k)].as_py()), m2[k])
                )
            rows.append(_rows(shapes[~plant & (shapely.get_type_id(shapes) == 3)]))
    tree = STRtree([p["shape"] for p in plants])
    held = tree.query([f["shape"] for f in fields], predicate="intersects")[0]
    loose = np.setdiff1d(np.arange(len(fields)), held)
    return plants + [fields[k] for k in loose], np.concatenate(rows)


def _plant(shape, tags: dict, m2: float) -> dict:
    if tags.get("location") == "rooftop":
        m2 = 0.0
    return {
        "shape": shape,
        "m2": m2,
        "thermal": "thermal"
        in tags.get("plant:method", tags.get("generator:method", "")),
        "from": _year(tags.get("start_date")),
    }


def _rows(shapes: np.ndarray) -> np.ndarray:
    """The long narrow ones among `shapes`: longitude, latitude and bearing."""
    n = len(shapes)
    xy, of = shapely.get_coordinates(shapes, return_index=True)
    # A ring's last point is its first again.
    again = np.r_[True, of[1:] != of[:-1]]
    xy, of = xy[~again], of[~again]
    count = np.maximum(np.bincount(of, minlength=n), 1)
    lon, lat = (np.bincount(of, xy[:, k], n) / count for k in (0, 1))
    x = (xy[:, 0] - lon[of]) * DEGREE_M * np.cos(np.radians(lat[of]))
    y = (xy[:, 1] - lat[of]) * DEGREE_M
    xx, yy, xy_ = (np.bincount(of, v, n) for v in (x * x, y * y, x * y))
    way = 0.5 * np.arctan2(2 * xy_, xx - yy)
    half = np.zeros((2, n))
    np.maximum.at(half[0], of, np.abs(x * np.cos(way[of]) + y * np.sin(way[of])))
    np.maximum.at(half[1], of, np.abs(y * np.cos(way[of]) - x * np.sin(way[of])))
    long = (2 * half[0] >= ROW_M) & (half[0] >= ROW_RATIO * half[1])
    return np.c_[lon, lat, (90 - np.degrees(way)) % 180][long]


@traced
def load_sam(cache: Path) -> list[dict]:
    db = sqlite3.connect(cache / "TZ-SAM.gpkg")
    table = db.execute("SELECT table_name FROM gpkg_contents").fetchone()[0]
    found = db.execute(f'SELECT geom, constructed_before FROM "{table}"').fetchall()
    shapes = shapely.make_valid(np.array([_gpkg_shape(blob) for blob, _ in found]))
    m2 = _m2(shapes)
    return [
        {"shape": shapes[k], "m2": m2[k], "thermal": False, "from": 0}
        for k in range(len(found))
        if m2[k] >= LEAST_FIELD_M2
    ]


def _gpkg_shape(blob: bytes):
    """A GeoPackage's shape: its WKB follows a header with a box of 0 to 8 numbers."""
    box = (0, 32, 48, 48, 64)[blob[3] >> 1 & 7]
    return shapely.from_wkb(blob[8 + box :])


# --- which way the rows run ----------------------------------------------------------------------


@traced
def lay_rows(plants: list[dict], rows: np.ndarray) -> None:
    """Gives OpenStreetMap's plants a kind and the way their rows run, from the mapped rows."""
    from scipy.spatial import cKDTree

    tree = STRtree(shapely.points(rows[:, :2]))
    inside = tree.query([p["shape"] for p in plants], predicate="contains")
    ways = defaultdict(list)
    for plant, row in inside.T:
        ways[int(plant)].append(rows[row, 2])
    known = {k: _middle_way(np.array(w)) for k, w in ways.items() if len(w) >= 3}
    centres = shapely.get_coordinates(shapely.centroid([p["shape"] for p in plants]))
    # A plant is like another that is near, and of its size.
    size = np.log2([max(p["m2"], 1.0) for p in plants])
    lat = np.radians(centres[:, 1])
    place = np.c_[centres[:, 0] * np.cos(lat), centres[:, 1], 0.4 * size]
    of = np.array(sorted(known))
    near = cKDTree(place[of]).query(place, NEIGHBOURS)[1]
    for k, p in enumerate(plants):
        way = known.get(k)
        votes = [_turns(known[int(of[n])]) for n in near[k]]
        turns = _turns(way) if way is not None else 2 * sum(votes) > len(votes)
        hot = p["m2"] >= LEAST_THERMAL_M2 and abs(centres[k, 1]) < MOST_THERMAL_LAT
        if p["thermal"] and hot:
            p["kind"], p["way"] = "troughs", 0.0 if way is None else way
        else:
            p["kind"] = "tracked" if turns else "fixed"
            p["way"] = way if way is not None else (0.0 if turns else 90.0)


def _turns(way: float) -> bool:
    return min(way, 180 - way) < TURNS_DEG


def _middle_way(ways: np.ndarray) -> float:
    """The way that most of the rows run: the fullest of the 5° steps, and the mean about it."""
    step = np.bincount((ways // 5).astype(int) % 36, minlength=36)
    full = 5 * int(np.argmax(step + np.roll(step, 1) + np.roll(step, -1))) + 2.5
    off = (ways - full + 90) % 180 - 90
    return float((full + off[np.abs(off) < 7.5].mean()) % 180)


@traced
def guess_rows(plants: list[dict]) -> None:
    """Gives TZ-SAM's plants a kind, and the way their rows run, by where they are."""
    for p in plants:
        c = p["shape"].centroid
        turns = any(
            south < c.y < north and west < c.x < east and p["m2"] >= least
            for (south, west, north, east), least in TRACKERS
        )
        p["kind"], p["way"] = ("tracked", 0.0) if turns else ("fixed", 90.0)


@traced
def stand_towers(plants: list[dict], towers: list[dict]) -> None:
    """A plant with a tower has mirrors on posts round it."""
    tree = STRtree([p["shape"] for p in plants])
    for tower in towers:
        lat, lon = tower["at"]
        for k in tree.query(shapely.Point(lon, lat), predicate="intersects"):
            if plants[k]["thermal"]:
                plants[k]["kind"] = "mirrors"


# --- outlines ------------------------------------------------------------------------------------


@traced
def apart(plants: list[dict]) -> list[dict]:
    """The plants without what a smaller one has of a larger: a park is mapped whole and by parts."""
    plants = sorted(plants, key=lambda p: -p["m2"])
    shapes = np.array([p["shape"] for p in plants])
    over = STRtree(shapes).query(shapes, predicate="intersects")
    smaller = defaultdict(list)
    for a, b in over.T:
        if a < b:
            smaller[int(a)].append(int(b))
    out = []
    for k, p in enumerate(plants):
        shape = p["shape"]
        if smaller[k]:
            shape = shapely.difference(shape, shapely.union_all(shapes[smaller[k]]))
        if not shape.is_empty:
            out.append({**p, "shape": shape})
    return out


def _polygons(shape, simpler_m: float):
    """Its outlines with fewer corners, on the table's grid, and the holes that show."""
    lat = shape.centroid.y
    square_m = DEGREE_M**2 * np.cos(np.radians(lat))
    for part in shapely.get_parts(shape):
        if part.geom_type != "Polygon" or part.area * square_m < LEAST_M2:
            continue
        holes = [
            r
            for r in part.interiors
            if shapely.Polygon(r).area * square_m >= LEAST_HOLE_M2
        ]
        whole = shapely.Polygon(part.exterior, holes)
        for step in (1, 2, 4, 8, 16, 32):
            simple = whole.simplify(step * simpler_m / DEGREE_M)
            simple = shapely.set_precision(simple, 1e-5)
            if shapely.get_num_coordinates(simple) <= MOST_CORNERS:
                break
        for one in shapely.get_parts(simple):
            if one.geom_type == "Polygon" and one.area * square_m >= LEAST_M2 / 2:
                yield one


def _whole(polygon):
    """`polygon` cut through its holes, so that each piece is one ring."""
    if not polygon.interiors:
        yield polygon
        return
    x, _ = shapely.Polygon(polygon.interiors[0]).centroid.coords[0]
    west, south, east, north = polygon.bounds
    for half in ((west, south, x, north), (x, south, east, north)):
        for part in shapely.get_parts(
            shapely.set_precision(polygon & shapely.box(*half), 1e-5)
        ):
            if part.geom_type == "Polygon":
                yield from _whole(part)


def _packed_plant(p: dict, ring) -> bytes | None:
    corners = np.round(
        np.array(shapely.normalize(ring).exterior.coords)[:-1, ::-1] * 1e5
    )
    corners = corners.astype(int)
    if not 3 <= len(corners) <= MOST_CORNERS:
        return None
    way = round(p["way"]) % 180
    head = struct.pack(
        "<iiBBHB", *corners[0], KINDS[p["kind"]], way, p["from"], len(corners)
    )
    return head + b"".join(map(_short, np.diff(corners, axis=0).ravel()))


def _short(step: int) -> bytes:
    """A step in as few bytes as it takes: its sign in the lowest bit, 7 bits a byte from there."""
    left, out = abs(int(step)) << 1 | (step < 0), bytearray()
    while left > 127:
        out.append(left & 127 | 128)
        left >>= 7
    return bytes([*out, left])


@traced
def packed(plants: list[dict], simpler_m: float) -> tuple[bytes, int]:
    import pyarrow as pa

    cells = defaultdict(list)
    lost = 0
    for p in plants:
        for polygon in (w for q in _polygons(p["shape"], simpler_m) for w in _whole(q)):
            row = _packed_plant(p, polygon)
            if row is None:
                lost += 1
                continue
            c = polygon.centroid
            cells[int(c.y // CELL_DEG), int(c.x // CELL_DEG)].append(
                (c.y, c.x, polygon, row)
            )
    print(f"{lost} outlines left out for their size")
    codec = pa.Codec("zstd", compression_level=19)
    index, body = [], b""
    for _, inside in sorted(cells.items()):
        inside.sort(key=lambda r: r[:2])
        west, south, east, north = shapely.total_bounds([r[2] for r in inside])
        frame = codec.compress(b"".join(r[3] for r in inside), asbytes=True)
        bounds = (round(v * 1e5) for v in (west, south, east, north))
        index.append(struct.pack("<iiiiII", *bounds, len(body), len(frame)))
        body += frame
    count = sum(map(len, cells.values()))
    return MAGIC + struct.pack("<I", len(index)) + b"".join(index) + body, count


@traced
def bake(cache: Path, out: Path) -> None:
    towers = json.loads((out / "solar_plants.json").read_text())["towers"]
    plants, rows = load_osm(cache)
    lay_rows(plants, rows)
    stand_towers(plants, towers)
    sam = load_sam(cache)
    guess_rows(sam)
    for name, found in (
        ("solar_osm.bin", apart(plants)),
        ("solar_sam.bin", apart(sam)),
    ):
        data, count = packed(found, SIMPLER_M[name])
        (out / name).write_bytes(data)
        kinds = {k: sum(p["kind"] == k for p in found) for k in KINDS}
        print(
            f"{name}: {len(found)} plants, {count} outlines, {len(data)} bytes, {kinds}"
        )


@traced
def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    command = commands.add_parser("fetch")
    command.add_argument("cache", type=Path)
    command.add_argument("--release", default=RELEASE)
    command = commands.add_parser("bake")
    command.add_argument("cache", type=Path)
    command.add_argument("out", type=Path)
    args = parser.parse_args()
    if args.command == "fetch":
        fetch(args.cache, args.release)
    else:
        bake(args.cache, args.out)


if __name__ == "__main__":
    main()
