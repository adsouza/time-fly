# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.5.5","zstandard==0.25.0","mapbox-vector-tile==2.3.0","requests>=2.32"]
# ///
"""Bake the streets a city's buses drive on (data/buses/README.md).

    uv run --script tools/bakers/bake_buses.py CITY TILE_CACHE [--assets crates/timefly/assets]

CITY is one of `CITIES`.

The streets are the ones the game draws at the Present: the main streets (tertiary and up) of the
street packs, with the bus stops and traffic signals of the street detail packs. A pack's row
doesn't say which way a one-way street runs, so that comes from the OpenFreeMap tiles the packs
were baked from, fetched into TILE_CACHE.

The output is little-endian: the magic `BUS1`, then a Zstandard frame holding four u32: the
number of chains, the size of the points table (bytes), and the numbers of stops and lights. Then
those four tables.

* chain, 10 bytes: `u32` from and `u32` to (its end nodes), `u8` width (dm), `u8` flags (bit 0
  buses run both ways along it, not just from its first point to its last).
* points: each chain's `u16` count, then `i32` longitude and latitude (1e-7 degree) of its first
  point and `i16` steps to each next one.
* stop, 7 bytes: `u32` chain, `u16` distance from its start (dm), `u8` flags (bit 0 it serves
  the buses that run against the chain).
* light, 7 bytes: `u32` chain, `u16` distance (dm), `u8` flags (bit 0 it stands at a junction).
"""

import argparse
import math
import struct
import sys
from collections import Counter, defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/bake"))

import zstandard  # noqa: E402

import modern_road_codec  # noqa: E402
from timefly_bake.log import traced  # noqa: E402

SOURCE = "https://tiles.openfreemap.org/planet/20261122_124456_pt/14"
# The ground baked for each city: west, south, east, north. `town.rs` names the same.
CITIES = {
    # Inner London, out to about the South and North Circular Roads.
    "london": (-0.26, 51.44, 0.03, 51.58),
    # Karachi. Its surveyed streets reach from Clifton to Liaquatabad and Gulshan-e-Iqbal.
    "karachi": (66.93, 24.78, 67.16, 25.02),
    # Manhattan up to 125th Street, with Brooklyn and Queens across the river.
    "new_york": (-74.03, 40.69, -73.90, 40.84),
}
# The pack rows' widths (m) of the main streets: tertiary, secondary, primary and trunk.
WIDTHS = (7, 8, 9, 10)
TUNNEL = 2
# A freeway profile's flags: a motorway or an expressway, and a slip road.
FREEWAY = 8 | 16
# The sharpest turn a bus takes, as a cosine of the change of heading.
SHARPEST = -0.35
# Cut ends this near (m) are one place: the tiles round their points to 0.4 m.
JOIN_M = 1.5
STOP_REACH_M = 15.0
LIGHT_REACH_M = 12.0
JUNCTION_M = 4.0
# How far (m) from its chain's ends a stop must lie for a bus to stand clear of the corner.
STOP_CLEAR_M = 14.0

# The city being baked, and metres to its table's units.
BOX = SCALE = None


@traced
def bake_city(name):
    global BOX, SCALE
    BOX = CITIES[name]
    lat = math.radians((BOX[1] + BOX[3]) / 2)
    SCALE = (111320 * math.cos(lat) / 1e7, 111250 / 1e7)


@traced
def metres(p):
    return p[0] * SCALE[0], p[1] * SCALE[1]


@traced
def inside(p, margin=0.0):
    x, y = p[0] / 1e7, p[1] / 1e7
    return (
        BOX[0] - margin < x < BOX[2] + margin and BOX[1] - margin < y < BOX[3] + margin
    )


@traced
def frames(path):
    data = path.read_bytes()
    if data[:4] != b"TRD1":
        raise ValueError(f"not a survey pack: {path}")
    count = struct.unpack_from("<I", data, 4)[0]
    offset = 8 + 4 * count
    for size in struct.unpack_from(f"<{count}I", data, 8):
        bounds = struct.unpack_from("<4i", data, offset)
        west, south, east, north = [v / 1e7 for v in bounds]
        if west < BOX[2] and east > BOX[0] and south < BOX[3] and north > BOX[1]:
            yield zstandard.ZstdDecompressor().decompress(
                data[offset + 32 : offset + size], max_output_size=1 << 28
            )
        offset += size


@traced
def read_packs(assets):
    """The main streets' rows (id, width, points) and the stops' and signals' points."""
    rows, stops, signals, tagged = [], set(), set(), {}
    for path in sorted((assets / "modern-roads").glob("*.rds")):
        for frame in frames(path):
            body, extra = modern_road_codec.split_profiles(frame)
            profiles = modern_road_codec.profiles(body, extra) if extra else {}
            for i, row in enumerate(modern_road_codec.decode(frame)):
                key, _, _, width, _, crossing, _, path_flag, points = row
                flags = profiles.get(i, (0,))[0]
                if path_flag or crossing == TUNNEL or flags & FREEWAY:
                    continue
                if width in WIDTHS and any(inside(p) for p in points):
                    rows.append((key, width, crossing, [tuple(p) for p in points]))
    for path in sorted((assets / "modern-streets").glob("*.sds")):
        for frame in frames(path):
            sides, furniture = struct.unpack_from("<II", frame, 3)
            offset = 11
            for _ in range(sides):
                way, word = struct.unpack_from("<QH", frame, offset)
                tagged[way] = (word >> 10) & 3
                offset += 10
            for _ in range(furniture):
                lat, lon, kind, _, _ = struct.unpack_from("<iiBBB", frame, offset)
                offset += 11
                if inside((lon, lat)) and kind in (1, 3):
                    (signals if kind == 1 else stops).add((lon, lat))
    return rows, sorted(stops), sorted(signals), tagged


@traced
def one_ways(cache):
    """The one-way segments of the tiles' streets, each from its first point to its last, and
    every segment they hold."""
    import mapbox_vector_tile
    from mapbox_vector_tile.Mapbox import vector_tile_pb2
    import requests


    def tile(lon, lat):
        y = (1 - math.asinh(math.tan(math.radians(lat))) / math.pi) / 2
        return int((lon + 180) / 360 * 16384), int(y * 16384)

    (x0, y0), (x1, y1) = tile(BOX[0], BOX[3]), tile(BOX[2], BOX[1])
    coords = [(x, y) for x in range(x0, x1 + 1) for y in range(y0, y1 + 1)]
    cache.mkdir(parents=True, exist_ok=True)

    def fetch(k):
        path = cache / f"{k[0]}-{k[1]}.pbf"
        if not path.exists():
            reply = requests.get(f"{SOURCE}/{k[0]}/{k[1]}.pbf", timeout=45)
            reply.raise_for_status()
            path.write_bytes(reply.content)
        return path.read_bytes()

    with ThreadPoolExecutor(8) as pool:
        tiles = list(pool.map(fetch, coords))
    result = []
    for (x, y), data in zip(coords, tiles):
        source, only = vector_tile_pb2.tile.FromString(data), vector_tile_pb2.tile()
        for layer in source.layers:
            if layer.name == "transportation":
                only.layers.add().CopyFrom(layer)
        if not only.layers:
            continue
        roads = mapbox_vector_tile.decode(
            only.SerializeToString(), default_options={"y_coord_down": True}
        )["transportation"]
        extent = roads["extent"]

        def place(p):
            v = (y + p[1] / extent) / 16384
            lat = math.degrees(math.atan(math.sinh(math.pi * (1 - 2 * v))))
            return round(((x + p[0] / extent) / 16384 * 360 - 180) * 1e7), round(
                lat * 1e7
            )

        for feature in roads["features"]:
            props, shape = feature["properties"], feature["geometry"]
            if props.get("class") not in ("trunk", "primary", "secondary", "tertiary"):
                continue
            if shape["type"] not in ("LineString", "MultiLineString"):
                continue
            lines = shape["coordinates"]
            for line in [lines] if shape["type"] == "LineString" else lines:
                points = [place(p) for p in line]
                if props.get("oneway") == -1:
                    points.reverse()
                for pair in zip(points, points[1:]):
                    result.append((*pair, bool(props.get("oneway"))))
    return result


class Grid:
    """Segments by the 40 m cells they touch."""

    CELL = 40.0

    def __init__(self):
        self.cells = defaultdict(list)

    def add(self, a, b, value):
        (ax, ay), (bx, by) = metres(a), metres(b)
        steps = int(math.hypot(bx - ax, by - ay) // (self.CELL / 2)) + 1
        for cell in {
            (
                int((ax + (bx - ax) * i / steps) // self.CELL),
                int((ay + (by - ay) * i / steps) // self.CELL),
            )
            for i in range(steps + 1)
        }:
            self.cells[cell].append(((ax, ay), (bx, by), value))

    def near(self, x, y, reach):
        """Each segment within `reach` of a place: its distance, how far along it, its value and
        its direction."""
        cx, cy = int(x // self.CELL), int(y // self.CELL)
        for i in range(cx - 1, cx + 2):
            for j in range(cy - 1, cy + 2):
                for (ax, ay), (bx, by), value in self.cells.get((i, j), ()):
                    dx, dy = bx - ax, by - ay
                    length = math.hypot(dx, dy)
                    if length == 0:
                        continue
                    t = ((x - ax) * dx + (y - ay) * dy) / length**2
                    t = min(max(t, 0.0), 1.0)
                    off = math.hypot(x - ax - dx * t, y - ay - dy * t)
                    if off <= reach:
                        side = (dx * (y - ay) - dy * (x - ax)) / length
                        yield off, t * length, value, (dx / length, dy / length), side


@traced
def segments(rows, ways, tagged):
    """The network's segments with their width, whether they are one-way and whether they lie on
    the ground, each turned to run the way its traffic does."""
    grid = Grid()
    exact = {}
    for a, b, one_way in ways:
        exact[a, b] = one_way
        grid.add(a, b, one_way)
    result, counts = {}, Counter()
    for key, width, crossing, points in rows:
        tag = tagged.get(key // 10, 0) if key % 10 == 2 else None
        for a, b in zip(points, points[1:]):
            if a == b or (a, b) in result or (b, a) in result:
                continue
            if (a, b) in exact:
                way, source = (1 if exact[a, b] else 0), "tile"
            elif (b, a) in exact:
                way, source = (2 if exact[b, a] else 0), "tile"
            else:
                (ax, ay), (bx, by) = metres(a), metres(b)
                length = math.hypot(bx - ax, by - ay)
                best = min(
                    (
                        (off, (dx * (bx - ax) + dy * (by - ay)) / length, one_way)
                        for off, _, one_way, (dx, dy), _ in grid.near(
                            (ax + bx) / 2, (ay + by) / 2, 4.0
                        )
                        if length
                        and abs(dx * (bx - ax) + dy * (by - ay)) > 0.94 * length
                    ),
                    default=None,
                )
                if best is None:
                    # The street changed since the packs were baked. Its own tag still counts.
                    if not tag:
                        counts["unknown"] += 1
                        continue
                    way, source = tag, "tag"
                else:
                    way = (1 if best[1] > 0 else 2) if best[2] else 0
                    source = "near"
            counts[source] += 1
            if tag and source != "tag":
                counts["agrees" if tag == way else "differs"] += 1
            result[(b, a) if way == 2 else (a, b)] = (width, way != 0, crossing == 0)
    print("directions", dict(counts))
    return result


@traced
def joined(parts):
    """`parts` with ends less than `JOIN_M` apart made one."""
    degree = Counter(p for pair in parts for p in pair)
    cells = defaultdict(list)
    for p in degree:
        x, y = metres(p)
        cells[int(x // JOIN_M), int(y // JOIN_M)].append(p)
    alias = {}
    for p in sorted(degree):
        if degree[p] != 1:
            continue
        x, y = metres(p)
        near = [
            q
            for i in range(-1, 2)
            for j in range(-1, 2)
            for q in cells.get((int(x // JOIN_M) + i, int(y // JOIN_M) + j), ())
            if q != p
            and q not in alias
            and math.dist(metres(q), (x, y)) < JOIN_M
            and (p, q) not in parts
            and (q, p) not in parts
        ]
        if near:
            alias[p] = min(near, key=lambda q: math.dist(metres(q), (x, y)))
    result = {}
    for (a, b), value in parts.items():
        a, b = alias.get(a, a), alias.get(b, b)
        if a != b:
            result[a, b] = value
    print("joined ends", len(alias))
    return result


@traced
def crossed(parts):
    """`parts` cut where another street ends on them or crosses them on the ground: the tiles
    leave out most of the points where a long street only passes another. Drops whether each lies
    on the ground, which nothing needs after this."""
    grid = Grid()
    for pair, (_, _, ground) in parts.items():
        grid.add(*pair, (pair, ground))
    cuts = defaultdict(dict)
    for p in {p for pair in parts for p in pair}:
        for off, along, (pair, _), _, _ in grid.near(*metres(p), JOIN_M):
            if p not in pair and JOIN_M < along < length_m(pair) - JOIN_M:
                cuts[pair][p] = along
    looked = set()
    for members in list(grid.cells.values()):
        for k, (a, b, (pair, ground)) in enumerate(members):
            for c, d, (other, level) in members[k + 1 :]:
                if not (ground and level) or (pair, other) in looked:
                    continue
                looked |= {(pair, other), (other, pair)}
                if set(pair) & set(other):
                    continue
                ux, uy, vx, vy = b[0] - a[0], b[1] - a[1], d[0] - c[0], d[1] - c[1]
                det = ux * vy - uy * vx
                if abs(det) < 0.2 * math.hypot(ux, uy) * math.hypot(vx, vy):
                    continue
                wx, wy = c[0] - a[0], c[1] - a[1]
                t, u = (wx * vy - wy * vx) / det, (wx * uy - wy * ux) / det
                m, n = t * math.hypot(ux, uy), u * math.hypot(vx, vy)
                if not (
                    JOIN_M < m < length_m(pair) - JOIN_M
                    and JOIN_M < n < length_m(other) - JOIN_M
                ):
                    continue
                p = tuple(round(pair[0][i] + (pair[1][i] - pair[0][i]) * t) for i in (0, 1))
                cuts[pair][p] = m
                cuts[other][p] = n
    result = {}
    for pair, (width, one_way, _) in parts.items():
        found = cuts.get(pair, {})
        line = [pair[0], *sorted(found, key=found.get), pair[1]]
        for a, b in zip(line, line[1:]):
            if (b, a) not in result:
                result[a, b] = (width, one_way)
    print("cut", len(cuts), "segments")
    return result


@traced
def chains(parts):
    """The segments strung between the places where streets meet or change: each a list of points,
    a width and whether it is one-way."""
    touching = defaultdict(list)
    for pair in parts:
        for p in pair:
            touching[p].append(pair)

    def through(p, pair):
        """The one segment that carries on from `pair` at `p`."""
        ends = touching[p]
        if len(ends) != 2:
            return None
        other = ends[0] if ends[1] == pair else ends[1]
        if other == pair or parts[other] != parts[pair]:
            return None
        if parts[pair][1] and (other[0] == p) == (pair[0] == p):
            return None
        return other

    seen, result = set(), []
    for start in sorted(parts):
        if start in seen:
            continue
        seen.add(start)
        line = list(start)
        for forward in (True, False):
            pair = start
            while True:
                p = line[-1] if forward else line[0]
                pair = through(p, pair)
                if pair is None or pair in seen:
                    break
                seen.add(pair)
                q = pair[1] if pair[0] == p else pair[0]
                line.append(q) if forward else line.insert(0, q)
        result.append((line, *parts[start]))
    return result


@traced
def headings(line):
    """A line's unit directions as it leaves its first point and as it reaches its last."""

    def unit(a, b):
        (ax, ay), (bx, by) = metres(a), metres(b)
        d = math.hypot(bx - ax, by - ay)
        return (bx - ax) / d, (by - ay) / d

    return unit(line[0], line[1]), unit(line[-2], line[-1])


@traced
def length_m(line):
    return sum(math.dist(metres(a), metres(b)) for a, b in zip(line, line[1:]))


@traced
def rounds(lines):
    """The chains a bus can go on driving for ever, each with the ways it can be driven (`True`
    against the chain): the largest set of runs that all lead on to one another, no turn being
    sharper than `SHARPEST`."""
    runs, leaving = [], defaultdict(list)
    for i, (line, _, one_way) in enumerate(lines):
        for back in (False,) if one_way else (False, True):
            path = line[::-1] if back else line
            leaving[path[0]].append(len(runs))
            runs.append((i, path[-1], *headings(path)))
    onward = [
        [
            j
            for j in leaving[end]
            if runs[j][0] != i
            and last[0] * runs[j][2][0] + last[1] * runs[j][2][1] > SHARPEST
        ]
        for i, end, _, last in runs
    ]
    backward = [[] for _ in runs]
    for i, following in enumerate(onward):
        for j in following:
            backward[j].append(i)

    # Kosaraju: finish order going onward, then rings going backward.
    order, seen = [], set()
    for root in range(len(runs)):
        if root in seen:
            continue
        seen.add(root)
        stack = [(root, iter(onward[root]))]
        while stack:
            i, links = stack[-1]
            j = next((j for j in links if j not in seen), None)
            if j is None:
                order.append(i)
                stack.pop()
            else:
                seen.add(j)
                stack.append((j, iter(onward[j])))
    best, seen = set(), set()
    for root in reversed(order):
        if root in seen:
            continue
        ring, todo = {root}, [root]
        while todo:
            for j in backward[todo.pop()]:
                if j not in seen and j not in ring:
                    ring.add(j)
                    todo.append(j)
        seen |= ring
        best = max(best, ring, key=len)
    kept = defaultdict(set)
    for r in best:
        i, end, _, _ = runs[r]
        kept[i].add(end != lines[i][0][-1] or (r > 0 and runs[r - 1][0] == i))
    return kept


@traced
def bake(cache, assets, output):
    rows, stops, signals, tagged = read_packs(assets)
    parts = crossed(joined(segments(rows, one_ways(cache), tagged)))
    total = sum(length_m(pair) for pair in parts)
    every = chains(parts)
    # Turned so that a bus can always drive a chain from its first point to its last.
    lines = sorted(
        (every[i][0] if False in ways else every[i][0][::-1], every[i][1], len(ways) == 2)
        for i, ways in rounds(every).items()
    )
    print(
        f"{len(lines)} chains, {sum(length_m(c[0]) for c in lines) / 1000:.0f} km "
        f"of {total / 1000:.0f} km of main streets"
    )
    grid = Grid()
    ends = Counter(p for line, _, _ in every for p in (line[0], line[-1]))
    for i, (line, _, _) in enumerate(lines):
        at = 0.0
        for a, b in zip(line, line[1:]):
            grid.add(a, b, (i, at))
            at += length_m((a, b))
    lengths = [length_m(line) for line, _, _ in lines]
    stop_rows, light_rows = set(), set()
    for p in stops:
        near = sorted(grid.near(*metres(p), STOP_REACH_M), key=lambda n: n[0])
        for off, along, (i, start), _, side in near[:1]:
            at = start + along
            # Traffic keeps left. A stop to the right serves the buses that come the other way.
            back = side < 0
            if back and not lines[i][2]:
                continue
            if STOP_CLEAR_M < at < lengths[i] - STOP_CLEAR_M:
                stop_rows.add((i, round(at * 10), int(back)))
    corners = [metres(p) for p, n in ends.items() if n > 2]
    for p in signals:
        x, y = metres(p)
        junction = any(math.dist(c, (x, y)) <= JUNCTION_M for c in corners)
        # Each street through a junction meets its lights.
        reach = JUNCTION_M if junction else LIGHT_REACH_M
        found = {}
        for off, along, (i, start), _, _ in grid.near(x, y, reach):
            if i not in found or off < found[i][0]:
                found[i] = (off, start + along)
        if not junction and found:
            nearest = min(found, key=lambda i: found[i][0])
            found = {nearest: found[nearest]}
        for i, (_, at) in found.items():
            light_rows.add((i, round(at * 10), int(junction)))
    nodes = sorted({p for line, _, _ in lines for p in (line[0], line[-1])})
    nodes = {p: n for n, p in enumerate(nodes)}
    points = bytearray()
    head = bytearray()
    for line, width, both_ways in lines:
        head += struct.pack(
            "<IIBB", nodes[line[0]], nodes[line[-1]], round(width * 10), int(both_ways)
        )
        dense = [line[0]]
        for a, b in zip(line, line[1:]):
            n = max(abs(b[0] - a[0]), abs(b[1] - a[1])) // 32767 + 1
            dense += [
                tuple(round(a[k] + (b[k] - a[k]) * i / n) for k in (0, 1))
                for i in range(1, n + 1)
            ]
        points += struct.pack("<Hii", len(dense), *dense[0])
        for a, b in zip(dense, dense[1:]):
            points += struct.pack("<hh", b[0] - a[0], b[1] - a[1])
    tables = [
        bytes(head),
        bytes(points),
        b"".join(struct.pack("<IHB", *r) for r in sorted(stop_rows)),
        b"".join(struct.pack("<IHB", *r) for r in sorted(light_rows)),
    ]
    raw = struct.pack(
        "<4I", len(lines), len(points), len(stop_rows), len(light_rows)
    ) + b"".join(tables)
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_bytes(
        b"BUS1" + zstandard.ZstdCompressor(level=19, write_content_size=True).compress(raw)
    )
    print(
        f"{len(stop_rows)} stops of {len(stops)}, {len(light_rows)} lights of {len(signals)}, "
        f"{output.stat().st_size} bytes"
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("city", choices=CITIES)
    parser.add_argument("cache", type=Path)
    parser.add_argument(
        "--assets", type=Path, default=ROOT / "crates/timefly/assets"
    )
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    bake_city(args.city)
    output = args.output or ROOT / f"data/buses/{args.city}.bin"
    bake(args.cache, args.assets, output)
