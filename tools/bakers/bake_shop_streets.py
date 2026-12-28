# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.4.6", "pyarrow", "requests", "scipy", "shapely==2.2.0", "zstandard==0.25.0", "fsspec", "aiohttp"]
# ///
"""The shopping streets of the present-day street survey (`data/buildings/modern/shop_streets.bin`).

    uv run --script tools/bakers/bake_shop_streets.py fetch CACHE_DIR
    uv run --script tools/bakers/bake_shop_streets.py bake CACHE_DIR crates/timefly/assets/modern-roads

`fetch` reads the shops, restaurants, cafés, bars and banks of Overture's `places/place` near the
surveyed streets. `bake` puts each on the nearest street of the street packs, on the side it
stands. A side has shops where at least `ENOUGH` are near, one that is `REACH_M` along the street
counting nothing. In Manhattan the city's own records take their place (`manhattan_shops.bin`,
`bake_manhattan_shops.py`). Held against those records, this finds 64% of Manhattan's shopping
streets, and 41% of what it finds is one; 10% of all street sides are.

Overture knows few shops in some countries: 1.3 for every 1,000 people of Cairo, and 11.7 in Paris.
A block of `BLOCK` degrees counts as known where the nearest city has at least `SHOPS_PER_1000`
and shops line at least `KNOWN_SHARE` of the streets in and round the block. In the others the
game goes on guessing on the streets that the table leaves bare.

The file is `TSS1` and a zstd frame, all little-endian: a u32 count of known blocks and each one's
i16 longitude and latitude (floor, in units of `BLOCK`); a u32 count of cells and each one's i16
longitude and latitude (floor, in units of `CELL`) and u16 count of runs; then the runs, cell by
cell, as six byte planes. A run is four 12-bit numbers, low bits first: its start's latitude and
longitude from the cell's south-west corner and its end's from its start (signed), in units of
CELL / 4096. The shops are on the right of a run.

Places: © Overture Maps Foundation, CDLA Permissive 2.0. Streets: © OpenStreetMap contributors.
"""

import argparse
import json
import math
import struct
import sys
import time
from collections import Counter, defaultdict
from concurrent.futures import ThreadPoolExecutor
from multiprocessing import Pool
from pathlib import Path

import numpy as np
import zstandard

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(ROOT / "tools/bake"))
import bake_manhattan_shops as manhattan  # noqa: E402
from timefly_bake.log import traced  # noqa: E402

OUT = ROOT / "data/buildings/modern/shop_streets.bin"
PEOPLE = ROOT / "data/culture/cities/ghsl_people.json"
INDEX = ROOT / "data/roads/modern/index.json"
BUCKET = "overturemaps-us-west-2"
RELEASE = "2026-11-18.0"
MIN_CONFIDENCE = 0.5
SHOPS = """
animal_and_pet_store arts_crafts_and_hobby_store bank_or_credit_union bar
books_music_and_video_store cafe casual_eatery coffee_shop convenience_store department_store
electronics_store fashion_and_apparel_store fast_food_restaurant flowers_and_gifts_store
food_and_beverage_store food_and_drink hardware_home_and_garden_store laundry_service lounge
musical_instrument_and_pro_audio_store non_alcoholic_beverage_venue office_supply_store
personal_care_and_beauty_store pharmacy_and_drug_store restaurant second_hand_store
smoothie_juice_bar specialty_store sporting_goods_store toys_and_games_store
vision_or_eye_care_clinic animal_or_pet_service vehicle_parts_store warehouse_club_store
""".split()

METRES = 111_195.0
# The squares (degrees) that points and runs are filed in, and those that count as known or not.
CELL, BLOCK = 0.02, 0.1
UNIT = CELL / 4096
# How far (m) a shop may be from the middle of its street, and how much nearer than a street with
# a pavement an alley or a drive has to be.
STREET_M, ALLEY_M = 45.0, 12.0
ALLEY_WIDTH_M = 5.0
REACH_M, ENOUGH, STEP_M = 40.0, 1.0, 6.0
SHORTEST_M = 8.0
# The longest step (degrees) either way from a run's start to its end that the table can hold.
LONGEST = 2000 * UNIT
# How sharply runs may turn and still join, as a cosine, and how far (m) the street may then bend
# away from the line between the ends.
STRAIGHT, BEND_M = 0.985, 3.0
KNOWN_SHARE, SHOPS_PER_1000 = 0.006, 3.5
# How far (degrees) from a city's middle its shops and its people count, and how far it speaks for.
CITY, CITY_REACH = 0.35, 0.5

HEADER = np.dtype(
    [
        ("id", "<u8"),
        ("width", "<f8"),
        *((k, "u1") for k in ("surface", "crossing", "guess", "path", "n")),
    ]
)
POINT = np.dtype([("x", "<i4"), ("y", "<i4")])


def _cell(lon, lat):
    return np.floor(lon / CELL).astype(np.int64) * 100_000 + np.floor(lat / CELL).astype(np.int64)


def _length(ends):
    """The length (m) of each `(lon, lat, lon, lat)`."""
    east = (ends[:, 2] - ends[:, 0]) * np.cos(np.radians(ends[:, 1]))
    return np.hypot(east, ends[:, 3] - ends[:, 1]) * METRES


# --- fetch ---


def _surveyed_cells():
    """Which `CELL` squares, by longitude and latitude from the south-west corner of the map, the
    street packs' bounds reach."""
    found = np.zeros((round(360 / CELL), round(180 / CELL)), bool)
    for row in json.loads(INDEX.read_text()):
        w, s, e, n = (math.floor(v * 1e-7 / CELL) for v in row[:4])
        x, y = len(found) // 2, found.shape[1] // 2
        found[x + w : x + e + 1, y + s : y + n + 1] = True
    return found


def _shops_in(key, cells, s3):
    """The latitude and longitude of the shops of one Parquet file that stand in `cells`."""
    import pyarrow as pa
    import pyarrow.compute as pc
    import pyarrow.parquet as pq

    file = pq.ParquetFile(f"{BUCKET}/{key}", filesystem=s3)
    kinds, found = pa.array(SHOPS), [np.zeros((0, 2))]
    for group in range(file.metadata.num_row_groups):
        t = file.read_row_group(
            group,
            columns=["basic_category", "confidence", "operating_status", "bbox"],
            use_threads=False,
        )
        shop = pc.fill_null(pc.is_in(t["basic_category"], value_set=kinds), False)
        sure = pc.fill_null(pc.greater_equal(t["confidence"], MIN_CONFIDENCE), True)
        status = t["operating_status"]
        is_open = pc.is_in(status, value_set=pa.array(["open", "operational"]))
        t = t.filter(pc.and_(pc.and_(shop, sure), pc.or_(pc.is_null(status), is_open)))
        lon, lat = (pc.struct_field(t["bbox"], k).to_numpy() for k in ("xmin", "ymin"))
        x, y = (np.floor(v / CELL).astype(int) + n // 2 for v, n in zip((lon, lat), cells.shape))
        near = cells[np.minimum(x, cells.shape[0] - 1), np.minimum(y, cells.shape[1] - 1)]
        found.append(np.stack([lat[near], lon[near]], 1))
    return np.concatenate(found)


@traced
def fetch(cache: Path) -> None:
    import pyarrow.fs as pafs
    import requests

    parts = cache / "parts"
    parts.mkdir(parents=True, exist_ok=True)
    cells = _surveyed_cells()
    base = f"https://stac.overturemaps.org/{RELEASE}/places/place/collection.json"
    links = [k["href"] for k in requests.get(base, timeout=60).json()["links"] if k["rel"] == "item"]
    s3 = pafs.S3FileSystem(anonymous=True, region="us-west-2")

    def one(numbered):
        part, link = parts / f"{numbered[0]:04}.npy", numbered[1]
        if not part.exists():
            item = requests.get(link, timeout=60).json()
            shops = _shops_in(item["assets"]["aws"]["href"].split(".com/")[1], cells, s3)
            np.save(part.with_suffix(".part.npy"), shops)
            part.with_suffix(".part.npy").replace(part)
        return np.load(part)

    with ThreadPoolExecutor(6) as pool:
        shops = np.concatenate(list(pool.map(one, enumerate(links))))
    np.save(cache / "shops.npy", np.unique(np.round(shops, 6), axis=0))
    print(f"{len(shops)} shops")


# --- the streets ---


def _planes(data, kind):
    rows = len(data) // kind.itemsize
    raw = np.frombuffer(data, np.uint8).reshape(kind.itemsize, rows)
    return np.frombuffer(raw.T.tobytes(), kind)


def _streets(pack: Path):
    """Each straight piece of a pack's streets on the ground (`modern_road_codec.py`): its ends as
    `(lon, lat, lon, lat)` and its width (m)."""
    data, zstd = pack.read_bytes(), zstandard.ZstdDecompressor()
    (count,) = struct.unpack_from("<I", data, 4)
    start, ends, widths = 8 + 4 * count, [np.zeros((0, 4))], [np.zeros(0)]
    for size in struct.unpack_from(f"<{count}I", data, 8):
        raw = zstd.decompress(data[start + 32 : start + size])
        start += size
        if raw.startswith(b"MR2"):
            raw = b"MR1" + raw[5 + int.from_bytes(raw[3:5], "little") :]
        split = 4 + raw[3] * HEADER.itemsize
        roads, points = _planes(raw[4:split], HEADER), _planes(raw[split:], POINT)
        lon, lat = (np.cumsum(points[k].astype(np.int64)) * 1e-7 for k in ("x", "y"))
        road = np.repeat(np.arange(len(roads)), roads["n"])
        on = (road[1:] == road[:-1]) & (roads["path"][road[1:]] == 0) & (roads["crossing"][road[1:]] == 0)
        ends.append(np.stack([lon[:-1], lat[:-1], lon[1:], lat[1:]], 1)[on])
        widths.append(roads["width"][road[1:]][on])
    ends, widths = np.concatenate(ends), np.concatenate(widths)
    whole = _length(ends) > 0.5
    return ends[whole], widths[whole]


class Filed:
    """Points by `CELL`. `rows` start with a longitude and a latitude."""

    def __init__(self, rows):
        cells = _cell(rows[:, 0], rows[:, 1])
        order = np.argsort(cells, kind="stable")
        self.rows, self.cells = rows[order], cells[order]

    def _slots(self, ends, reach):
        """The points within `reach` m of the box round `ends`, and perhaps more."""
        lon, lat = ends[:, [0, 2]], ends[:, [1, 3]]
        up = reach / METRES
        out = up / math.cos(math.radians(np.abs(lat).max()))
        low, high = (math.floor(v / CELL) for v in (lat.min() - up, lat.max() + up))
        slots = [np.zeros(0, int)]
        for x in range(
            math.floor((lon.min() - out) / CELL),
            math.floor((lon.max() + out) / CELL) + 1,
        ):
            i, j = np.searchsorted(self.cells, [x * 100_000 + low, x * 100_000 + high + 1])
            slots.append(np.arange(i, j))
        return np.concatenate(slots)


def _flat(ends):
    """The first point of `ends`, and the metres in a degree of longitude and latitude there."""
    return ends[0, :2], np.array([METRES * math.cos(math.radians(np.median(ends[:, 1]))), METRES])


def _snap(pack):
    """Each shop's nearest street in `pack`: the shop's slot, how far off it is, and `(lon, lat,
    east, north)`, its place on the street and the way the street runs with the shop on the right."""
    import shapely

    ends, widths = _streets(pack)
    slots = _SHOPS._slots(ends, STREET_M) if len(ends) else ()
    if not len(slots):
        return None
    zero, scale = _flat(ends)
    a, b = (ends[:, :2] - zero) * scale, (ends[:, 2:] - zero) * scale
    length = np.hypot(*(b - a).T)
    shops = (_SHOPS.rows[slots] - zero) * scale
    points, best, piece = (
        shapely.points(shops),
        np.full(len(slots), np.inf),
        np.zeros(len(slots), int),
    )
    for some, handicap in (
        (widths >= ALLEY_WIDTH_M, 0.0),
        (widths < ALLEY_WIDTH_M, ALLEY_M),
    ):
        which = np.flatnonzero(some)
        if not len(which):
            continue
        tree = shapely.STRtree(shapely.linestrings(np.stack([a[which], b[which]], 1)))
        (i, j), away = tree.query_nearest(
            points, max_distance=STREET_M, return_distance=True, all_matches=False
        )
        better = away + handicap < best[i]
        best[i[better]], piece[i[better]] = away[better] + handicap, which[j[better]]
    near = np.isfinite(best)
    piece, shops = piece[near], shops[near] - a[piece[near]]
    way = (b - a)[piece] / length[piece, None]
    along = np.clip((shops * way).sum(1), 0.0, length[piece])
    on = (a[piece] + way * along[:, None]) / scale + zero
    right = shops[:, 0] * way[:, 1] > shops[:, 1] * way[:, 0]
    return (
        slots[near],
        best[near],
        np.concatenate([on, way * np.where(right, 1, -1)[:, None]], 1),
    )


def _shares(cells, metres):
    """The metres of street in each `BLOCK`, by the block's corner."""
    blocks, slot = np.unique(np.floor(cells / BLOCK).astype(int), axis=0, return_inverse=True)
    return dict(zip(map(tuple, blocks.tolist()), np.bincount(slot.ravel(), metres).tolist()))


def _lined(pack):
    """The runs of shops along the streets of `pack`, as `(lon, lat, lon, lat)`, and the metres of
    street by block."""
    from scipy.spatial import cKDTree

    ends, widths = _streets(pack)
    if not len(ends):
        return None
    metres = _shares(ends[:, :2], _length(ends) * (widths >= ALLEY_WIDTH_M))
    slots = _PLACED._slots(ends, REACH_M)
    if not len(slots):
        return np.zeros((0, 4)), metres
    zero, scale = _flat(ends)
    a, b = (ends[:, :2] - zero) * scale, (ends[:, 2:] - zero) * scale
    shops, ways = (_PLACED.rows[slots, :2] - zero) * scale, _PLACED.rows[slots, 2:]
    length, tree = np.hypot(*(b - a).T), cKDTree(shops)
    near = tree.query_ball_point((a + b) / 2, length / 2 + REACH_M, return_length=True) > 0
    a, b, length = a[near], b[near], length[near]
    if not len(a):
        return np.zeros((0, 4)), metres
    # Tries every STEP_M along each piece.
    tries = np.maximum(1, np.round(length / STEP_M).astype(int))
    piece = np.repeat(np.arange(len(a)), tries)
    k = np.arange(len(piece)) - np.repeat(np.cumsum(tries) - tries, tries)
    way = (b - a) / length[:, None]
    at = a[piece] + way[piece] * (length[piece] * (k + 0.5) / tries[piece])[:, None]
    pairs = cKDTree(at).sparse_distance_matrix(tree, REACH_M, output_type="coo_matrix")
    i, j = pairs.row, pairs.col
    off, axis = shops[j] - at[i], way[piece[i]]
    along = np.abs((off * axis).sum(1))
    across = np.abs(off[:, 0] * axis[:, 1] - off[:, 1] * axis[:, 0])
    same, facing = across < 4.0 + 0.12 * along, (ways[j] * axis).sum(1)
    found = []
    for side in (1, -1):
        counts = same & (facing * side > 0.9)
        shops_by = np.bincount(i[counts], 1.0 - along[counts] / REACH_M, len(at))
        lined, breaks = shops_by >= ENOUGH, piece[1:] != piece[:-1]
        first = np.flatnonzero(lined & np.r_[True, ~lined[:-1] | breaks])
        last = np.flatnonzero(lined & np.r_[~lined[1:] | breaks, True])
        p = piece[first]
        p0 = a[p] + way[p] * (length[p] * k[first] / tries[p])[:, None]
        p1 = a[p] + way[p] * (length[p] * (k[last] + 1) / tries[p])[:, None]
        found.append(np.concatenate([p0, p1][::side], 1))
    return np.concatenate(found) / np.tile(scale, 2) + np.tile(zero, 2), metres


# --- the runs ---


def _joined(ends):
    """Runs that go on where another stops, straight on, as one."""
    keys = np.round(ends * 1e6).astype(np.int64).tolist()
    way = ends[:, 2:] - ends[:, :2]
    way[:, 0] *= np.cos(np.radians(ends[:, 1]))
    way = (way / np.hypot(*way.T)[:, None]).tolist()
    starts = defaultdict(list)
    for i, (x, y, *_) in enumerate(keys):
        starts[x // 3, y // 3].append(i)
    after, follows = [None] * len(keys), [False] * len(keys)

    def straight(i, j):
        return way[i][0] * way[j][0] + way[i][1] * way[j][1]

    for i, (*_, x, y) in enumerate(keys):
        near = (
            j
            for dx in (-1, 0, 1)
            for dy in (-1, 0, 1)
            for j in starts.get((x // 3 + dx, y // 3 + dy), ())
            if j != i and not follows[j] and max(abs(keys[j][0] - x), abs(keys[j][1] - y)) <= 2
        )
        best = max(near, key=lambda j: straight(i, j), default=None)
        if best is not None and straight(i, best) > STRAIGHT:
            after[i], follows[best] = best, True
    done, rows = [False] * len(keys), []
    # The runs nothing leads to first, then the rings.
    for i in [
        *(i for i, f in enumerate(follows) if not f),
        *(i for i, f in enumerate(follows) if f),
    ]:
        if done[i]:
            continue
        j, done[i], line = i, True, [i]
        while (k := after[j]) is not None and not done[k] and straight(j, k) > STRAIGHT:
            j, done[k] = k, True
            line.append(j)
        rows += _unbent(np.concatenate([ends[line, :2], ends[line[-1:], 2:]]))
    return np.array(rows)


def _unbent(points):
    """The stretches of the line through `points` that keep within `BEND_M` of the straight one
    between their ends, as `(lon, lat, lon, lat)`."""
    if len(points) > 2:
        scale = np.array([METRES * math.cos(math.radians(points[0, 1])), METRES])
        from_first = (points - points[0]) * scale
        way = from_first[-1] / max(np.hypot(*from_first[-1]), 0.01)
        off = np.abs(from_first[:, 0] * way[1] - from_first[:, 1] * way[0])
        k = int(off[1:-1].argmax()) + 1
        if off[k] > BEND_M:
            return _unbent(points[: k + 1]) + _unbent(points[k:])
    return [[*points[0], *points[-1]]]


def _cut(ends):
    """The runs with those over `LONGEST` cut up."""
    parts = np.ceil(np.abs(ends[:, 2:] - ends[:, :2]).max(1) / LONGEST).astype(int)
    row = np.repeat(np.arange(len(ends)), parts)
    k = (np.arange(len(row)) - np.repeat(np.cumsum(parts) - parts, parts))[:, None]
    n, a, d = parts[row][:, None], ends[row, :2], (ends[:, 2:] - ends[:, :2])[row]
    return np.concatenate([a + d * k / n, a + d * (k + 1) / n], 1)


def _cities():
    """The latitude, longitude and people of today's cities."""
    rows = json.loads(PEOPLE.read_text())["epochs"]["2020"]["cities"]
    return np.array([row[1:4] for row in rows], float)


def _well_mapped(cities, shops):
    """Whether Overture knows enough shops for the people in and round each of `cities`. `shops`
    holds the number in each block, by its corner."""
    found = []
    reach = round(CITY / BLOCK)
    for lat, lon, _ in cities:
        x, y = math.floor(lon / BLOCK), math.floor(lat / BLOCK)
        square = range(-reach, reach + 1)
        near = np.hypot(cities[:, 0] - lat, (cities[:, 1] - lon) * math.cos(math.radians(lat))) < CITY
        count = sum(shops.get((x + i, y + j), 0) for i in square for j in square)
        found.append(count * 1000 >= SHOPS_PER_1000 * cities[near, 2].sum())
    return np.array(found)


def _known(runs, streets, cities, well_mapped):
    """The blocks where the shops are known, given the metres of runs and of streets by block."""

    def share(x, y, r):
        near = [(x + i, y + j) for i in range(-r, r + 1) for j in range(-r, r + 1)]
        return sum(runs.get(b, 0.0) for b in near) / 2 / max(sum(streets.get(b, 0.0) for b in near), 1.0)

    def trusted(x, y):
        lon, lat = (x + 0.5) * BLOCK, (y + 0.5) * BLOCK
        away = np.hypot(cities[:, 0] - lat, (cities[:, 1] - lon) * math.cos(math.radians(lat)))
        nearest = away.argmin()
        return away[nearest] > CITY_REACH or well_mapped[nearest]

    # The wider look tells a quiet suburb from a country without records, and the narrower one
    # tells Shenzhen from Hong Kong.
    return sorted(b for b in streets if min(share(*b, 1), share(*b, 2)) >= KNOWN_SHARE and trusted(*b))


def _packed(ends, known):
    """The table (module docs)."""
    corner = np.floor(ends[:, :2] / CELL).astype(np.int64)
    start = np.floor((ends[:, :2] / CELL - corner) * 4096).astype(np.int64)
    step = np.round((ends[:, 2:] - ends[:, :2]) / UNIT).astype(np.int64)
    if np.abs(step).max(initial=0) > 2047:
        raise ValueError("a run is too long for the table")
    order = np.lexsort([start[:, 1], start[:, 0], corner[:, 1], corner[:, 0]])
    corner, start, step = corner[order], start[order], step[order] & 0xFFF
    cells, counts = np.unique(corner, axis=0, return_counts=True)
    bits = start[:, 1] | start[:, 0] << 12 | step[:, 1] << 24 | step[:, 0] << 36
    raw = bits.astype("<u8").view(np.uint8).reshape(-1, 8)[:, :6].T.tobytes()
    head = np.array(known, "<i2").reshape(-1, 2).tobytes()
    index = b"".join(struct.pack("<hhH", *c, n) for c, n in zip(cells.tolist(), counts.tolist()))
    body = struct.pack("<I", len(known)) + head + struct.pack("<I", len(cells)) + index + raw
    return b"TSS1" + zstandard.ZstdCompressor(level=19).compress(body)


def _hold(shops=None, placed=None):
    global _SHOPS, _PLACED
    _SHOPS, _PLACED = shops, placed


@traced
def bake(cache: Path, packs: Path, jobs: int) -> None:
    files, begun = sorted(packs.glob("*.rds"), key=lambda p: int(p.stem)), time.time()
    shops = Filed(np.load(cache / "shops.npy")[:, ::-1])
    best, placed = np.full(len(shops.rows), np.inf), np.zeros((len(shops.rows), 4))
    with Pool(jobs, _hold, (shops,)) as pool:
        for found in pool.imap_unordered(_snap, files, chunksize=16):
            if found is not None:
                slots, away, on = found
                nearer = away < best[slots]
                best[slots[nearer]], placed[slots[nearer]] = away[nearer], on[nearer]
    placed = Filed(placed[np.isfinite(best)])
    print(f"{len(placed.rows)} shops on surveyed streets ({time.time() - begun:.0f} s)")
    found, streets = [], Counter()
    with Pool(jobs, _hold, (None, placed)) as pool:
        for lined in pool.imap(_lined, files, chunksize=16):
            if lined is not None:
                found.append(lined[0])
                streets.update(lined[1])
    ends = _joined(np.concatenate(found))
    ends = ends[_length(ends) >= SHORTEST_M]
    middle = (ends[:, :2] + ends[:, 2:]) / 2
    ends = ends[[not manhattan.in_manhattan(lat, lon) for lon, lat in middle]]
    ends = _cut(np.concatenate([ends, manhattan.shipped()]))
    cities = _cities()
    near = np.floor(shops.rows / BLOCK).astype(int)
    count = {tuple(b): n for b, n in zip(*(v.tolist() for v in np.unique(near, axis=0, return_counts=True)))}
    known = _known(_shares(ends[:, :2], _length(ends)), streets, cities, _well_mapped(cities, count))
    OUT.write_bytes(_packed(ends, known))
    print(
        f"{len(ends)} runs, {_length(ends).sum() / 1000:.0f} km, {len(known)} of {len(streets)} "
        f"blocks known, {OUT.stat().st_size} bytes ({time.time() - begun:.0f} s)"
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    steps = parser.add_subparsers(dest="step", required=True)
    for name in ("fetch", "bake"):
        steps.add_parser(name).add_argument("cache", type=Path)
    steps.choices["bake"].add_argument("packs", type=Path)
    steps.choices["bake"].add_argument("--jobs", type=int, default=3)
    args = parser.parse_args()
    if args.step == "fetch":
        fetch(args.cache)
    else:
        bake(args.cache, args.packs, args.jobs)
