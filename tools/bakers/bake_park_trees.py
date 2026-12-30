#!/usr/bin/env python3
"""The trees of parks (`data/landmarks/<park>_trees.bin`), from OpenStreetMap through Overture Maps.

    uv run --with pyarrow --with shapely --with numpy tools/bakers/bake_park_trees.py fetch CACHE PARK
    uv run --with shapely --with numpy --with zstandard tools/bakers/bake_park_trees.py bake CACHE PARK

`fetch` saves the park's features of one Overture release as JSON; `bake` places the trees. Central
Park has over 18,000 (Central Park Conservancy); the other parks' models hold the ground round their
lakes. Trees that OpenStreetMap maps one by one stand where they are mapped. The rest are made up:
close together in its woods, a row along a walled park's walls, and in loose groves over the open
ground. None stands in water or on a path, a meadow, a ball field, a playground, a rock or a building,
nor within a block of tennis courts (`bake_metro_courts.py`), between its courts included.

The file is a list of `[x, z]` as little-endian 16-bit half-metres in the park's model space, in
random order, so that every n-th tree is a fair sample of them.
"""

import argparse
import concurrent.futures
import json
import math
import struct
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/bake"))
from timefly_bake import overture  # noqa: E402
from timefly_bake.log import traced  # noqa: E402

RELEASE = "2026-12-16.0"
LAYERS = {"land": "base", "land_use": "base", "segment": "transportation", "building": "buildings"}
COURTS = ROOT / "data/buildings/modern/courts.bin"


@dataclass(frozen=True)
class Park:
    """A park: its bounds (west, south, east, north), its trees, whether rows line its walls, how
    far (m) the trees keep off the water, whether its islands are woods, and whether every tree is
    one found in a laser survey: `crowns.json` in its cache, a list of `[x, z, height]` in the
    park's model space."""

    bbox: tuple[float, float, float, float]
    trees: int
    seed: int
    walled: bool = False
    shore_m: float = 8.0
    wooded_islands: bool = False
    surveyed: bool = False


PARKS = {
    "central-park": Park((-73.9830, 40.7635, -73.9480, 40.8015), 18_000, 1858, walled=True),
    # No count was found: a guess at Central Park's thickness on its dry ground.
    "lumphini-park": Park((100.5355, 13.7250, 100.5475, 13.7370), 3_600, 1925, walled=True),
    # About 80 to the hectare off the water and the paths, for a park of well-grown shade trees.
    "el-retiro": Park((-3.6890, 40.4135, -3.6785, 40.4215), 600, 1867),
    "hyde-park": Park((-0.1850, 51.4995, -0.1520, 51.5145), 2_600, 1847),
    # Its small island is thick with trees, which reach out over the water.
    "patterson-park-boat-lake": Park(
        (-76.5850, 39.2855, -76.5735, 39.2925), 200, 1864, shore_m=2.5, wooded_islands=True
    ),
    "sanfrancisco-palace-lagoon": Park(
        (-122.4500, 37.8013, -122.4465, 37.8046), 79, 1915, surveyed=True
    ),
}

# The least distance (m) between two trees in a wood and on open ground, and the woods' trees per
# hectare.
WOOD_GAP_M, OPEN_GAP_M = 4.5, 7.0
WOOD_PER_HA = 190
# The rows along the walls: how far (m) in and how far apart.
WALL_M, WALL_GAP_M = 7.0, 10.0
MEADOW_CLEAR_M = 1.0
# Half the width (m) a path keeps free of trunks, by its class.
PATHS = {
    "footway": 3.0,
    "path": 2.5,
    "steps": 3.0,
    "cycleway": 3.0,
    "pedestrian": 4.0,
    "bridleway": 4.0,
    "service": 4.5,
}
ROAD_M = 8.0
# Ground no tree stands on, and how far (m) it reaches round what is mapped.
BARE = {
    "pitch": 3.0,
    "court": 1.5,
    "playground": -3.0,
    "track": 2.0,
    "bare_rock": 1.0,
    "sand": 1.0,
    "building": 4.0,
}


@traced
def fetch(cache: Path, park: Park) -> None:
    import pyarrow.parquet as pq
    import shapely
    from pyarrow import fs

    store = fs.S3FileSystem(anonymous=True, region="us-west-2")
    bucket = "overturemaps-us-west-2/"
    west, south, east, north = park.bbox

    def rows(key: str) -> list[dict]:
        file = pq.ParquetFile(store.open_input_file(bucket + key))
        meta = file.metadata
        names = [meta.schema.column(i).path for i in range(meta.num_columns)]
        side = {s: names.index(f"bbox.{s}") for s in ("xmin", "xmax", "ymin", "ymax")}
        found = []
        for g in range(meta.num_row_groups):
            at = {s: meta.row_group(g).column(i).statistics for s, i in side.items()}
            if (
                at["xmin"].min > east
                or at["xmax"].max < west
                or at["ymin"].min > north
                or at["ymax"].max < south
            ):
                continue
            columns = ["bbox", "subtype", "class", "geometry"]
            for row in file.read_row_group(g, columns=columns).to_pylist():
                b = row["bbox"]
                if (
                    b["xmin"] <= east
                    and b["xmax"] >= west
                    and b["ymin"] <= north
                    and b["ymax"] >= south
                ):
                    shape = shapely.from_wkb(row["geometry"]).wkt
                    found.append({"class": row["class"], "wkt": shape})
        return found

    cache.mkdir(parents=True, exist_ok=True)
    for kind, theme in LAYERS.items():
        keys = overture.keys(RELEASE, theme, kind)
        with concurrent.futures.ThreadPoolExecutor(16) as pool:
            found = [row for part in pool.map(rows, keys) for row in part]
        (cache / f"{kind}.json").write_text(json.dumps(found))
        print(f"{kind}: {len(found)} features")


@traced
def courts(park: Park):
    """The mapped blocks of courts near the park, as polygons (longitude, latitude)."""
    import shapely
    import zstandard

    row = struct.Struct("<iiHHHBB")
    data = COURTS.read_bytes()
    count = struct.unpack_from("<I", data, 4)[0]
    body = zstandard.ZstdDecompressor().decompress(data[8:], max_output_size=count * row.size)
    west, south, east, north = park.bbox
    for lat, lon, half_u, half_v, bearing, *_ in row.iter_unpack(body):
        lat, lon = lat * 1e-7, lon * 1e-7
        if not (west < lon < east and south < lat < north):
            continue
        turn = bearing / 65536 * math.tau
        # The block's sides, in degrees.
        scale = 0.01 / (111_320.0 * math.cos(math.radians(lat))), 0.01 / 111_050.0
        u = math.cos(turn) * half_u * scale[0], math.sin(turn) * half_u * scale[1]
        v = -math.sin(turn) * half_v * scale[0], math.cos(turn) * half_v * scale[1]
        yield shapely.Polygon(
            [
                (lon + a * u[0] + b * v[0], lat + a * u[1] + b * v[1])
                for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))
            ]
        )


@traced
def bake(cache: Path, name: str) -> None:
    import numpy as np
    import shapely

    table = json.loads((ROOT / "data/landmarks/landmarks.json").read_text())
    entry = next(e for e in table["entries"] if e["id"] == name)
    lat, lon = entry["anchor"]
    yaw = math.radians(entry["yaw_deg"])
    params = entry["stages"][-1]["params"]
    half = params["half_m"]
    park = shapely.box(-half[0], -half[1], half[0], half[1])

    def local(points):
        north = (points[:, 1] - lat) * 111_050.0
        east = (points[:, 0] - lon) * 111_320.0 * math.cos(math.radians(lat))
        along = math.cos(yaw) * north + math.sin(yaw) * east
        return np.c_[along, -math.sin(yaw) * north + math.cos(yaw) * east]

    def features(kind):
        for row in json.loads((cache / f"{kind}.json").read_text()):
            shape = shapely.transform(shapely.from_wkt(row["wkt"]), local)
            if shape.intersects(park):
                yield row["class"], shape if shape.is_valid else shape.buffer(0)

    land = list(features("land"))
    islands = [
        shapely.Polygon(island)
        for o in params.get("water_outlines", [])
        for island in o.get("islands", [])
        if PARKS[name].wooded_islands
    ]
    woods = shapely.union_all([*(s for c, s in land if c == "wood"), *islands]).intersection(park)
    mapped = [(s.x, s.y) for c, s in land if c == "tree" and s.geom_type == "Point"]

    def outlines(key, margin):
        # Every stage's: a meadow or a water is kept clear before and after it changed.
        stages = [s["params"].get(key, []) for s in entry["stages"]]
        rings = [
            shapely.Polygon(o["ring"], o.get("islands", [])) for stage in stages for o in stage
        ]
        return [shapely.make_valid(ring).buffer(margin) for ring in rings]

    paths = [s.buffer(PATHS.get(c, ROAD_M)) for c, s in features("segment")]
    bare = [s.buffer(BARE[c]) for c, s in land if c in BARE and s.area > 0]
    bare += [s.buffer(BARE[c]) for c, s in features("land_use") if c in BARE and s.area > 0]
    bare += [s.buffer(BARE["building"]) for _, s in features("building")]
    bare += [shapely.transform(s, local).buffer(BARE["court"]) for s in courts(PARKS[name])]
    clear = outlines("water_outlines", PARKS[name].shore_m)
    clear += outlines("lawn_outlines", MEADOW_CLEAR_M)
    taken = shapely.union_all([*clear, *paths, *bare])
    shapely.prepare([woods, taken, park])

    rng = np.random.default_rng(PARKS[name].seed)
    cell = WOOD_GAP_M
    grid: dict[tuple[int, int], list[tuple[float, float]]] = {}
    trees: list[tuple[float, float]] = []

    def plant(x: float, z: float, gap: float) -> bool:
        i, j, reach = int(x // cell), int(z // cell), math.ceil(gap / cell)
        for a in range(i - reach, i + reach + 1):
            for b in range(j - reach, j + reach + 1):
                if any(math.hypot(x - p, z - q) < gap for p, q in grid.get((a, b), ())):
                    return False
        grid.setdefault((i, j), []).append((x, z))
        trees.append((x, z))
        return True

    if PARKS[name].surveyed:
        for x, z, _ in json.loads((cache / "crowns.json").read_text()):
            plant(x, z, 2.0)
        save(name, trees, rng)
        return

    # A mapped tree stands where it is, unless the game's paths are broader than the real ones.
    inside = park.buffer(-3.0)
    for x, z in mapped:
        if inside.contains(shapely.Point(x, z)) and not shapely.contains_xy(taken, x, z):
            plant(x, z, 2.0)
    print(f"{len(trees)} mapped trees")

    # The rows along the walls.
    x_in, z_in = half[0] - WALL_M, half[1] - WALL_M
    wall = shapely.LinearRing([(-x_in, -z_in), (x_in, -z_in), (x_in, z_in), (-x_in, z_in)])
    for k in range(int(wall.length / WALL_GAP_M) if PARKS[name].walled else 0):
        p = wall.interpolate(k * WALL_GAP_M)
        x, z = p.x + rng.uniform(-1.5, 1.5), p.y + rng.uniform(-1.5, 1.5)
        if not shapely.contains_xy(taken, x, z):
            plant(x, z, OPEN_GAP_M)

    def spots(n):
        x = rng.uniform(-half[0] + 4.0, half[0] - 4.0, n)
        z = rng.uniform(-half[1] + 4.0, half[1] - 4.0, n)
        free = ~shapely.contains_xy(taken, x, z)
        return x[free], z[free]

    # The woods.
    want = len(trees) + int(WOOD_PER_HA * woods.difference(taken).area / 1e4)
    while len(trees) < want:
        x, z = spots(20_000)
        within = shapely.contains_xy(woods, x, z)
        for p, q in zip(x[within], z[within], strict=True):
            if len(trees) < want:
                plant(float(p), float(q), WOOD_GAP_M)
    print(f"{len(trees)} with the walls' rows and the woods")

    # Loose groves: a sum of a few long waves says how thick the trees stand.
    waves = [
        (rng.uniform(40.0, 160.0), rng.uniform(0.0, math.tau), rng.uniform(0.0, math.tau))
        for _ in range(12)
    ]

    def thick(x, z):
        total = sum(
            np.sin(math.tau * (x * math.cos(a) + z * math.sin(a)) / long + phase)
            for long, a, phase in waves
        )
        return 1.0 / (1.0 + np.exp(-0.9 * total))

    tries, most = 0, PARKS[name].trees
    while len(trees) < most:
        tries += 1
        if tries > 200:
            raise RuntimeError(f"only {len(trees)} trees fit")
        x, z = spots(20_000)
        chosen = rng.uniform(size=len(x)) < thick(x, z) ** 2
        for p, q in zip(x[chosen], z[chosen], strict=True):
            if len(trees) < most:
                plant(float(p), float(q), OPEN_GAP_M)

    save(name, trees, rng)


@traced
def save(name: str, trees: list[tuple[float, float]], rng) -> None:
    import numpy as np

    out = np.round(np.array(trees) * 2.0).astype("<i2")
    rng.shuffle(out)
    path = ROOT / f"data/landmarks/{name.replace('-', '_')}_trees.bin"
    path.write_bytes(out.tobytes())
    print(f"{len(out)} trees, {path.stat().st_size} bytes")


@traced
def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("step", choices=("fetch", "bake"))
    parser.add_argument("cache", type=Path, help="this park's own folder")
    parser.add_argument("park", choices=PARKS)
    args = parser.parse_args()
    if args.step == "fetch":
        fetch(args.cache, PARKS[args.park])
    else:
        bake(args.cache, args.park)


if __name__ == "__main__":
    main()
