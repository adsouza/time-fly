#!/usr/bin/env python3
"""Central Park's hills and rocks (`data/landmarks/central_park_ground.bin`), from the USGS laser
survey of New York (2013 to 2014) and OpenStreetMap through Overture Maps.

    uv run --with laspy --with lazrs --with pyarrow --with shapely --with numpy --with scipy \
        tools/bakers/bake_park_ground.py fetch CACHE
    uv run --with shapely --with numpy --with scipy tools/bakers/bake_park_ground.py bake CACHE

The game lays the park on one level, though its real ground falls 40 m from end to end, so that its
lakes and the streets round it meet it. The hills are what stands over the ground round them: the
survey less a smooth surface through the low ground within 120 m of each point. They fade out at the
park's edge, at its waters (those that are gone today too) and at the buildings that have a level
ground of their own. Beside three sights at the water they are measured from the water instead. The
sunken roads across the park are filled in, and so is the way under Bethesda Terrace.

The file, little-endian: the hills, `HILL_COLUMNS` by `HILL_ROWS` heights over the level park in tenths
of a metre (one byte each), row by row across the park; then the rocks, one record for each corner of
their 2 m lattice: its column and row (16 bits each), its height over the level park in centimetres
(16 bits, signed) and whether the cell uptown and east of it is rock (16 bits).
"""

import argparse
import concurrent.futures
import functools
import json
import math
import struct
import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / "tools/bake"), str(ROOT / "tools/bakers")]
from timefly_bake import overture  # noqa: E402
from timefly_bake.log import traced  # noqa: E402

RELEASE = "2026-12-16.0"
SURVEY = {
    "url": "https://s3-us-west-2.amazonaws.com/usgs-lidar-public/NY_NewYorkCity",
    "depth": 9,
    "ground_classes": [2],
    "noise_classes": [7, 18],
}
BOX = (-73.9835, 40.7630, -73.9475, 40.8020)
OUT = ROOT / "data/landmarks/central_park_ground.bin"

# The hills' lattice about the park's middle: its step (m), its columns uptown and rows across.
STEP_M = 8.0
HILL_COLUMNS, HILL_ROWS = 513, 105
ROCK_M = 2.0
# How wide (m) the ground is taken for level, how much of it is low, and what counts as no hill.
LOCAL_M, LOW_PERCENT, LEVEL_M = 244, 12, 0.5
# Where the hills fade out: how far (m) from the water and the edge they start, and over how long.
SHORE_M, EDGE_M = (6.0, 26.0), (8.0, 40.0)
# Where a sight joins the water to the land over it, the hills are measured from the water's own level
# and not from the ground nearby: a line from `u, v` to `u, v`, how far (m) round it that holds and over
# how long it fades, the level (m over the sea, as the survey has it), and where the hills fade out at
# the water there. The Mall runs level to Bethesda Terrace, so its line is the terrace's too.
BY_THE_WATER = [
    (((-1500.0, 170.0), (-1065.0, 72.0)), (50.0, 90.0), 17.0, SHORE_M),
    (((-1065.0, 65.0), (-1065.0, 65.0)), (110.0, 150.0), 17.0, SHORE_M),
    (((-910.0, -87.5), (-910.0, -87.5)), (34.0, 14.0), 16.9, (1.0, 11.0)),  # Bow Bridge
    (((-1854.5, 238.0), (-1854.5, 238.0)), (30.0, 14.0), 9.1, (1.0, 11.0)),  # Gapstow Bridge
]
# Bethesda Terrace's upper level, with the stair that comes down through it: from the fountain (`u, v`), turned this
# far (degrees), from and to along the axis and across, at this height (m over the sea). The model
# digs the stair and the arcade, so the hills go right over them.
DECK_AT, DECK_TURN, DECK, DECK_M = (-1012.0, 60.0), -12.7, (-108.0, -57.0, -28.0, 28.0), 23.4
# Ground kept level, `u, v` from and to: the Metropolitan Museum's, and Vista Rock's own model.
LEVEL = [(-395.0, 205.0, -30.0, 415.0), (-516.0, -138.0, -398.0, -24.0)]


@functools.cache
@traced
def park():
    """The park's entry in the landmark table."""
    table = json.loads((ROOT / "data/landmarks/landmarks.json").read_text())
    return next(e for e in table["entries"] if e["id"] == "central-park")


@traced
def in_park(lon, lat):
    """A place in the park's model: metres uptown and toward Fifth Avenue from its middle."""
    (lat0, lon0), yaw = park()["anchor"], math.radians(park()["yaw_deg"])
    east = (np.asarray(lon) - lon0) * math.cos(math.radians(lat0)) * 111_320
    north = (np.asarray(lat) - lat0) * 111_195
    return (
        east * math.sin(yaw) + north * math.cos(yaw),
        east * math.cos(yaw) - north * math.sin(yaw),
    )


@traced
def fetch(cache: Path) -> None:
    import pyarrow.parquet as pq
    import shapely
    from pyarrow import fs
    from skyline_sections import Lidar

    cache.mkdir(parents=True, exist_ok=True)
    west, south, east, north = BOX
    radius = 6_378_137.0
    low, high = (
        (math.radians(x) * radius, math.log(math.tan(math.pi / 4 + math.radians(y) / 2)) * radius)
        for x, y in ((west, south), (east, north))
    )
    lidar = Lidar(SURVEY)
    keys = lidar.tiles(lambda b: b[0] < high[0] and b[2] > low[0] and b[1] < high[1] and b[3] > low[1])

    def ground(key):
        at, z, bare = lidar.points(key)
        u, v = in_park(at[bare, 0], at[bare, 1])
        near = (abs(u) < 2070) & (abs(v) < 430)
        return np.c_[u, v, z[bare]][near].astype(np.float32)

    with concurrent.futures.ThreadPoolExecutor(12) as pool:
        np.save(cache / "ground.npy", np.vstack(list(pool.map(ground, keys))))

    store = fs.S3FileSystem(anonymous=True, region="us-west-2")

    def rows(key):
        file = pq.ParquetFile(store.open_input_file("overturemaps-us-west-2/" + key))
        meta, found = file.metadata, []
        names = [meta.schema.column(i).path for i in range(meta.num_columns)]
        side = {s: names.index(f"bbox.{s}") for s in ("xmin", "xmax", "ymin", "ymax")}
        for g in range(meta.num_row_groups):
            at = {s: meta.row_group(g).column(i).statistics for s, i in side.items()}
            if at["xmin"].min > east or at["xmax"].max < west or at["ymin"].min > north or at["ymax"].max < south:
                continue
            for row in file.read_row_group(g, columns=["bbox", "class", "names", "geometry"]).to_pylist():
                b = row["bbox"]
                if b["xmin"] <= east and b["xmax"] >= west and b["ymin"] <= north and b["ymax"] >= south:
                    name = (row["names"] or {}).get("primary")
                    shape = shapely.from_wkb(row["geometry"]).wkt
                    found.append({"class": row["class"], "name": name, "wkt": shape})
        return found

    for kind, theme in {"land": "base", "building": "buildings", "segment": "transportation"}.items():
        with concurrent.futures.ThreadPoolExecutor(12) as pool:
            found = [row for part in pool.map(rows, overture.keys(RELEASE, theme, kind)) for row in part]
        (cache / f"{kind}.json").write_text(json.dumps(found))


@traced
def lattice(half_u, half_v, step):
    u = np.arange(-half_u, half_u + step / 2, step)
    v = np.arange(-half_v, half_v + step / 2, step)
    return u, v, *np.meshgrid(u, v, indexing="ij")


@traced
def heights(points, u, v):
    """The survey's middling height round each lattice point, and the nearest one's where none is."""
    from scipy.ndimage import distance_transform_edt

    step = u[1] - u[0]
    i = np.round((points[:, 0] - u[0]) / step).astype(int)
    j = np.round((points[:, 1] - v[0]) / step).astype(int)
    on = (i >= 0) & (i < len(u)) & (j >= 0) & (j < len(v))
    cell, z = i[on] * len(v) + j[on], points[on, 2]
    order = np.lexsort((z, cell))
    cells, first, count = np.unique(cell[order], return_index=True, return_counts=True)
    out = np.full(len(u) * len(v), np.nan)
    out[cells] = z[order][first + (count * 0.4).astype(int)]
    out = out.reshape(len(u), len(v))
    return out[tuple(distance_transform_edt(np.isnan(out), return_distances=False, return_indices=True))]


@traced
def bake(cache: Path) -> None:
    import shapely
    from scipy.ndimage import distance_transform_edt, gaussian_filter, median_filter, percentile_filter

    def load(kind):
        for row in json.loads((cache / f"{kind}.json").read_text()):
            shape = shapely.transform(shapely.from_wkt(row["wkt"]), lambda a: np.c_[in_park(a[:, 0], a[:, 1])])
            if abs(shape.centroid.x) < 2060 and abs(shape.centroid.y) < 425:
                yield row, shape

    def mask(shapes, uu, vv):
        shapes = [s for s in shapes if not s.is_empty]
        found = np.zeros(uu.shape, bool)
        for shape in shapes:
            a, b, c, d = shape.bounds
            i = slice(*np.searchsorted(uu[:, 0], [a, c]))
            j = slice(*np.searchsorted(vv[0], [b, d]))
            shapely.prepare(shape)
            found[i, j] |= shapely.contains_xy(shape, uu[i, j], vv[i, j])
        return found

    def ease(t):
        t = np.clip(t, 0, 1)
        return t * t * (3 - 2 * t)

    points = np.load(cache / "ground.npy")
    fine = STEP_M / 2
    u, v, uu, vv = lattice(STEP_M * (HILL_COLUMNS - 1) / 2, STEP_M * (HILL_ROWS - 1) / 2, fine)
    ground = median_filter(heights(points, u, v), 3)
    waters = [shapely.Polygon(o["ring"]) for s in park()["stages"] for o in s["params"]["water_outlines"]]
    rocks = [s for row, s in load("land") if row["class"] == "bare_rock" and s.area > 25]
    roads = [s.buffer(14) for row, s in load("segment") if "Transverse" in (row["name"] or "") and s.length > 60]
    houses = [s.buffer(4) for _, s in load("building")]
    # The sunken roads and the houses take the ground round them.
    filled = mask(roads + houses, uu, vv)
    near = distance_transform_edt(filled, return_distances=False, return_indices=True)
    ground = np.where(filled, gaussian_filter(ground[tuple(near)], 2), ground)
    turn = np.exp(-1j * math.radians(DECK_TURN))
    deck = ((uu - DECK_AT[0]) + 1j * (vv - DECK_AT[1])) * turn
    on_deck = (abs(deck.real - (DECK[0] + DECK[1]) / 2) < (DECK[1] - DECK[0]) / 2) & (
        abs(deck.imag - (DECK[2] + DECK[3]) / 2) < (DECK[3] - DECK[2]) / 2
    )
    ground = np.where(on_deck, DECK_M, ground)
    ground = gaussian_filter(ground, 1.0)
    low = percentile_filter(ground[::2, ::2], LOW_PERCENT, size=int(LOCAL_M / STEP_M) | 1)
    level = gaussian_filter(np.repeat(np.repeat(low, 2, 0), 2, 1)[: len(u), : len(v)], 14)
    dry = distance_transform_edt(~mask(waters, uu, vv)) * fine
    inside = np.minimum(u[-1] - abs(uu), v[-1] - abs(vv))
    shore = ease((dry - SHORE_M[0]) / SHORE_M[1])
    level = level + LEVEL_M
    for line, (full, over), water, (start, run) in BY_THE_WATER:
        away = shapely.distance(shapely.LineString(line), shapely.points(uu, vv))
        share = 1 - ease((away - full) / over)
        level += (water - level) * share
        shore += (ease((dry - start) / run) - shore) * share
    keep = shore * ease((inside - EDGE_M[0]) / EDGE_M[1])
    for a, b, c, d in LEVEL:
        out = np.hypot(np.maximum(np.maximum(a - uu, uu - c), 0), np.maximum(np.maximum(b - vv, vv - d), 0))
        keep *= ease(out / 24)
    hills = np.maximum(ground - level, 0) * keep
    coarse = gaussian_filter(hills, 0.7)[::2, ::2] * (keep[::2, ::2] > 0)
    code = np.round(coarse * 10).astype(np.uint8)
    assert code.shape == (HILL_COLUMNS, HILL_ROWS) and coarse.max() < 25.5

    # The rocks: the survey itself, moved to stand on the hills where each rock meets the grass.
    ru, rv, ruu, rvv = lattice(2048.0, 416.0, ROCK_M)
    surface = median_filter(heights(points, ru, rv), 3)
    from scipy.ndimage import map_coordinates

    lifted = map_coordinates(code / 10.0, [(ruu + 2048) / STEP_M, (rvv + 416) / STEP_M], order=1)
    corner = {}
    kept = 0
    for rock in rocks:
        a, b, c, d = rock.bounds
        if any(a < q and c > p and b < s and d > r for p, r, q, s in LEVEL):
            continue
        i0, i1 = np.searchsorted(ru, [a - 8, c + 8])
        j0, j1 = np.searchsorted(rv, [b - 8, d + 8])
        box = np.s_[i0:i1, j0:j1]
        cell = shapely.contains_xy(rock, ruu[box] + ROCK_M / 2, rvv[box] + ROCK_M / 2)
        on = shapely.contains_xy(rock.buffer(1.5), ruu[box], rvv[box])
        rim = on & ~shapely.contains_xy(rock.buffer(-2.0), ruu[box], rvv[box])
        if not cell.any() or not rim.any():
            continue
        # A plane through what the hills and the survey differ by along its rim.
        away = (lifted - surface)[box]
        x, y = ruu[box] - rock.centroid.x, rvv[box] - rock.centroid.y
        fit = np.linalg.lstsq(np.c_[np.ones(rim.sum()), x[rim], y[rim]], away[rim], rcond=None)[0]
        fit[1:] = np.clip(fit[1:], -0.2, 0.2)
        top = surface[box] + fit[0] + fit[1] * x + fit[2] * y
        # It stands out of the grass: at least a step in its middle, and never deep under it.
        deep = distance_transform_edt(shapely.contains_xy(rock, ruu[box], rvv[box])) * ROCK_M
        top = np.maximum(top, lifted[box] + np.where(deep > 0, 0.25 + 0.12 * np.minimum(deep, 6), -0.3))
        kept += 1
        for i, j in zip(*np.nonzero(cell)):
            for di, dj in ((0, 0), (1, 0), (0, 1), (1, 1)):
                k = (int(i0 + i + di), int(j0 + j + dj))
                corner.setdefault(k, [top[i + di, j + dj], 0])
            corner[int(i0 + i), int(j0 + j)][1] = 1
    body = code.tobytes() + b"".join(
        struct.pack("<HHhH", i, j, round(100 * h), rock) for (i, j), (h, rock) in sorted(corner.items())
    )
    OUT.write_bytes(body)
    print(f"hills to {coarse.max():.1f} m, {kept} rocks on {len(corner)} corners, {len(body)} bytes")


@traced
def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("step", choices=["fetch", "bake"])
    parser.add_argument("cache", type=Path)
    args = parser.parse_args()
    fetch(args.cache) if args.step == "fetch" else bake(args.cache)


if __name__ == "__main__":
    main()
