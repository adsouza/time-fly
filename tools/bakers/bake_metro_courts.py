# /// script
# requires-python = ">=3.12"
# dependencies = ["numba","numpy","scipy","pyarrow","fsspec","aiohttp","requests","shapely==2.2.0","zstandard==0.25.0"]
# ///
"""Tennis, basketball and handball courts for the present-day metro surveys
(`data/buildings/modern/courts.bin`).

Tony, 2026-12-28, asked whether New York's tennis courts were in the game, then for real ones,
with basketball and handball. `bake_metro_grounds.py` keeps a `leisure=pitch` of 500 m² or more
as a mown field and drops the smaller, so a block of courts was a lawn and most single courts were
missing. This takes OpenStreetMap's pitches tagged `sport=tennis`, `basketball`,
`american_handball` or `handball` in the same windows and lays each as courts of the right size.

- An outline drawn round two or more courts mapped one by one is dropped, and so is a court that
  lies mostly in a larger one. So are courts indoors, underground or on a roof.
- A pitch is one court or a grid of them, whichever comes nearest the sport's own size (`SIZES`).
  A basketball pitch too short for two hoops is a half court. OpenStreetMap's `hoops` decides
  where it is given.
- `handball` is one-wall handball in the United States and team handball elsewhere. A wall
  stands where a wall is mapped by the court, else between two courts that meet end to end, else
  at the court's north end. A pitch deep enough for two courts has the wall across its middle.
- Courts are mostly mapped as their painted lines alone. Neighbours in a row become one block,
  each court as wide as the row's step; a block then grows by its sport's run-off as far as the
  next one lets it.
- The colours (`LOOKS`) follow `surface` where it is mapped, else the country's custom for clay,
  else a draw shared by the courts of one place. American clay is green, but for Riverside Park's
  red courts at 96th Street.

Layout (little-endian): `b"TCT1"`, `u32` count, then the zstd-compressed rows sorted by latitude,
16 bytes each: `i32` latitude and `i32` longitude (1e-7 degree) of the block's centre; `u16` half
its side along the courts' length and `u16` half the other side (cm); `u16` the bearing of the
courts' length counter-clockwise from east, in 1/65536 of a turn (a half court's hoop and a
handball court's wall stand at its start); `u8` the layout (`LAYOUTS`) in the low four bits and
the look in the high; `u8` how many courts there are along that bearing (low three bits), whether
the map says a fence stands round them (bit 3) and how many there are across it (high four).

Run after `bake_metro_grounds.py`. It also takes these courts' lawns out of the grounds table:

    uv run --script tools/bakers/bake_metro_courts.py data/buildings/modern/courts.bin \\
        data/buildings/modern/grounds.bin CACHE_DIR

The map data is © OpenStreetMap contributors (ODbL 1.0), via Overture Maps.
"""

import argparse
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, replace
import json
import math
from pathlib import Path
import struct
import sys
import time

import shapely
from shapely import affinity
import zstandard

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "bake"))
import bake_metro_grounds as grounds  # noqa: E402

from timefly_bake import overture  # noqa: E402
from timefly_bake.log import traced  # noqa: E402

MAGIC = b"TCT1"
ROW = struct.Struct("<iiHHHBB")
PITCH = 2
TENNIS, BASKETBALL, HALF_COURT, HANDBALL, HANDBALL_PAIR, TEAM_HANDBALL = LAYOUTS = range(6)
GREEN, BLUE, GREEN_ON_RED, RED_CLAY, GREEN_CLAY, GRASS, ASPHALT, CONCRETE = LOOKS = range(8)
# Per layout: the least, usual and most length and width (m) of one court as it is mapped, from
# its lines alone to its fence.
SIZES = {
    TENNIS: ((20.0, 24.0, 42.0), (9.0, 11.5, 22.0)),
    BASKETBALL: ((18.0, 26.0, 36.0), (10.0, 15.0, 22.0)),
    HALF_COURT: ((7.0, 13.0, 18.0), (7.0, 14.0, 20.0)),
    HANDBALL: ((7.5, 10.4, 15.5), (4.5, 6.6, 10.0)),
    HANDBALL_PAIR: ((16.0, 21.5, 32.0), (4.5, 6.6, 10.0)),
    TEAM_HANDBALL: ((26.0, 40.0, 50.0), (14.0, 20.0, 30.0)),
}
# A block of courts is mapped to its fence, so each is at least this long and wide (m) in it.
IN_BLOCK = {TENNIS: (30.0, 14.0), BASKETBALL: (20.0, 12.0)}
# Per layout: the length and width (m) a court grows to where there is room.
GROWN = {
    TENNIS: (35.0, 17.0),
    BASKETBALL: (30.0, 17.0),
    HALF_COURT: (14.0, 15.0),
    HANDBALL: (13.0, 7.6),
    HANDBALL_PAIR: (26.0, 7.6),
    TEAM_HANDBALL: (43.0, 22.0),
}
MOST = 15
# The least share of its minimum rotated rectangle a pitch fills.
FILLS = 0.7
# Neighbours are one row within these: their bearings (radians), their sizes (share), how far
# one stands ahead of the next (m) and the most between their long sides (m).
SAME_BEARING = math.radians(4)
SAME_SIZE = 0.15
AHEAD_M = 2.0
BETWEEN_M = 7.5
# Courts this near (m) are one place and share a draw of colours.
PLACE_M = 40.0
WALL_REACH_M = 2.5


@traced
def on_the_ground(tags):
    """Whether a pitch lies in the open on the ground: not indoors, on a roof, covered or below."""
    return not (
        tags.get("indoor") in ("yes", "room", "building")
        or tags.get("location") in ("indoor", "roof", "rooftop", "underground")
        or "building" in tags
        or tags.get("covered") == "yes"
        or tags.get("level", "0").split(";")[0] not in ("0", "")
        or tags.get("layer", "0") not in ("0", "")
    )


@traced
def sport_of(tags, lat, lon):
    """`TENNIS`, `BASKETBALL`, `HANDBALL` (one-wall) or `TEAM_HANDBALL`, or None."""
    if not on_the_ground(tags):
        return None
    sports = [s.strip() for s in tags.get("sport", "").split(";")]
    turf = tags.get("surface") in ("grass", "sand", "dirt", "earth", "ground")
    for s in sports:
        if s == "tennis":
            return TENNIS
        if s == "basketball" and not (turf and len(sports) > 1):
            return BASKETBALL
        if s in ("american_handball", "wallball") or (s == "handball" and in_united_states(lat, lon)):
            return HANDBALL
        if s in ("handball", "team_handball") and tags.get("surface") not in ("sand", "grass"):
            return TEAM_HANDBALL
    return None


@traced
def in_united_states(lat, lon):
    return 24.0 < lat < 49.0 and -125.0 < lon < -66.5 or 18.0 < lat < 23.0 and -161.0 < lon < -154.0


@traced
def north_america(lat, lon):
    return 24.0 < lat < 72.0 and -170.0 < lon < -52.0


@traced
def clay_country(lat, lon):
    """Where an unmarked tennis court is most likely red clay: the continent of Europe from the
    Rhine and the Alps east and south, and South America."""
    return (36.0 < lat < 60.0 and 5.5 < lon < 32.0) or (-56.0 < lat < 12.0 and -82.0 < lon < -34.0)


# Riverside Park's courts at 96th Street, the city's red clay ones.
RED_IN_NEW_YORK = (40.7962, -73.9779, 40.7976, -73.9762)


@traced
def look_of(sport, surface, lat, lon, draw):
    """One of `LOOKS`; `draw` (0 to 1) is the place's own."""
    clay = surface in ("clay", "ground", "dirt", "earth", "compacted", "gravel", "fine_gravel", "saibro", "artificial_clay", "sand")
    if sport == TENNIS:
        if clay or (surface is None and clay_country(lat, lon) and draw < 0.75):
            s, w, n, e = RED_IN_NEW_YORK
            red = not north_america(lat, lon) or (s < lat < n and w < lon < e)
            return RED_CLAY if red else GREEN_CLAY
        if surface in ("grass", "artificial_turf", "turf"):
            return GRASS
        return GREEN if draw < 0.4 else BLUE if draw < 0.75 else GREEN_ON_RED
    if surface in ("asphalt", "paved"):
        return ASPHALT if draw < 0.7 or sport in (HANDBALL, TEAM_HANDBALL) else GREEN_ON_RED
    if surface in ("concrete", "paving_stones", "sett"):
        return CONCRETE
    if surface in ("grass", "artificial_turf", "turf"):
        return GRASS
    if clay:
        return ASPHALT if surface != "clay" else RED_CLAY
    if sport == HANDBALL:
        return CONCRETE if draw < 0.6 else ASPHALT if draw < 0.8 else GREEN
    if surface is None and draw < 0.5:
        return ASPHALT
    return (GREEN_ON_RED, GREEN, BLUE)[int(draw * 97) % 3]


@dataclass(frozen=True)
class Block:
    """Courts in local metres about its place: the centre, half the sides along (`u`) and across
    (`v`) the courts' length, its bearing (radians counter-clockwise from east), what and how many
    they are, their `surface` tag and whether a fence is mapped round them."""

    x: float
    y: float
    u: float
    v: float
    bearing: float
    layout: int
    nu: int
    nv: int
    surface: str | None
    fenced: bool

    def rect(self, u=None, v=None):
        r = shapely.box(-(u or self.u), -(v or self.v), u or self.u, v or self.v)
        return affinity.translate(affinity.rotate(r, self.bearing, origin=(0, 0), use_radians=True), self.x, self.y)

    def turned(self, turn):
        return replace(self, bearing=(self.bearing + turn) % math.tau)

    def along(self):
        return math.cos(self.bearing), math.sin(self.bearing)


@traced
def grid(sport, a, b, hoops):
    """The courts a pitch of sides `a` and `b` (m) holds: `(layout, courts along a, along b,
    whether their length runs along a)`, or None where none fits."""
    kinds = {
        TENNIS: [TENNIS],
        BASKETBALL: [HALF_COURT] if hoops == 1 else [BASKETBALL] if hoops in (2, 4) else [BASKETBALL, HALF_COURT],
        HANDBALL: [HANDBALL, HANDBALL_PAIR],
        TEAM_HANDBALL: [TEAM_HANDBALL],
    }[sport]
    best = None
    for layout in kinds:
        (l0, l1, l2), (w0, w1, w2) = SIZES[layout]
        for along in (True, False):
            long, wide = (a, b) if along else (b, a)
            for nu in range(1, 5 if layout in (TENNIS, BASKETBALL) else 2):
                for nv in range(1, MOST + 1):
                    cu, cv = long / nu, wide / nv
                    many = nu * nv > 1
                    least = IN_BLOCK.get(layout, (l0, w0)) if many else (l0, w0)
                    if not (least[0] <= cu <= l2 and least[1] <= cv <= w2):
                        continue
                    if hoops in (2, 4) and layout == BASKETBALL and nu * nv != hoops // 2:
                        continue
                    ideal = (35.0, 17.5) if layout == TENNIS and many else (l1, w1)
                    cost = abs(math.log(cu / ideal[0])) + abs(math.log(cv / ideal[1]))
                    # A half court is as wide as it is long: a longer pitch is a small full one.
                    cost += 0.35 * (layout == HALF_COURT) * max(cu, cv) / 13.0 if hoops != 1 else 0.0
                    if best is None or cost < best[0] - 1e-9:
                        best = (cost, layout, nu if along else nv, nv if along else nu, along)
    return best and best[1:]


@traced
def outlines(shapes, sports):
    """The indices of the outlines drawn round two or more courts, and of the courts that lie
    mostly in a larger one."""
    tree = shapely.STRtree(shapes)
    centres = shapely.centroid(shapes)
    order = sorted(range(len(shapes)), key=lambda i: -shapes[i].area)
    dropped = set()
    for i in order:
        held = [j for j in tree.query(shapes[i].buffer(1.0), predicate="intersects") if j != i]
        inside = [j for j in held if shapes[j].area < 0.6 * shapes[i].area and shapes[i].contains(centres[j])]
        if len(inside) > 1:
            dropped.add(i)
    kept = []
    for i in order:
        if i in dropped:
            continue
        over = [j for j in tree.query(shapes[i], predicate="intersects") if j in kept]
        if any(shapes[j].intersection(shapes[i]).area > 0.25 * shapes[i].area for j in over):
            dropped.add(i)
        else:
            kept.append(i)
    return dropped


@traced
def laid(shape, sport, tags):
    """The block of courts one pitch (local metres) holds, or None."""
    box = shapely.minimum_rotated_rectangle(shape)
    if box.geom_type != "Polygon" or shape.area < FILLS * box.area:
        return None
    c = list(box.exterior.coords)
    a, b = math.dist(c[0], c[1]), math.dist(c[1], c[2])
    hoops = tags.get("hoops", "")
    got = grid(sport, a, b, int(hoops) if hoops.isdigit() else 0)
    if got is None:
        return None
    layout, na, nb, along = got
    (x0, y0), (x1, y1) = (c[0], c[1]) if along else (c[1], c[2])
    u, v, nu, nv = (a, b, na, nb) if along else (b, a, nb, na)
    centre = box.centroid
    bearing = math.atan2(y1 - y0, x1 - x0) % math.pi
    fenced = tags.get("barrier") == "fence" or tags.get("fenced") == "yes" or "fence_type" in tags
    return Block(centre.x, centre.y, u / 2, v / 2, bearing, layout, nu, nv, tags.get("surface"), fenced)


@traced
def facing(block, others, walls):
    """A half court or a one-wall court turned so its hoop or wall stands at its bearing's start."""
    ux, uy = block.along()
    ends = [(block.x + s * ux * block.u, block.y + s * uy * block.u) for s in (-1, 1)]
    if block.layout == HANDBALL:
        for wall in walls:
            d = [wall.distance(shapely.Point(e)) for e in ends]
            if min(d) < WALL_REACH_M and abs(d[0] - d[1]) > 0.5 * block.u:
                return block if d[0] < d[1] else block.turned(math.pi)
    near = []
    for end in ends:
        spot = shapely.Point(end)
        near.append(min((o.distance(spot) for o in others), default=99.0))
    if abs(near[0] - near[1]) > 1.0 and min(near) < 4.0:
        # Two walls stand back to back; two hoops face each other's backs across a full court.
        first = near[0] < near[1]
        meets = first if block.layout == HANDBALL else not first
        return block if meets else block.turned(math.pi)
    north = ends[0][1] >= ends[1][1]
    return block if north else block.turned(math.pi)


@traced
def paired(blocks):
    """One-wall courts back to back as one, with the wall between them."""
    out, used = [], set()
    for i, b in enumerate(blocks):
        if i in used:
            continue
        if b.layout == HANDBALL:
            for j in range(i + 1, len(blocks)):
                o = blocks[j]
                if j in used or o.layout != HANDBALL or b.nv != o.nv or abs(b.v - o.v) > SAME_SIZE * b.v:
                    continue
                ux, uy = b.along()
                dx, dy = o.x - b.x, o.y - b.y
                ahead, aside = dx * ux + dy * uy, dy * ux - dx * uy
                opposed = abs(abs(((b.bearing - o.bearing) % math.tau) - math.pi)) < SAME_BEARING
                if opposed and abs(aside) < 1.0 and ahead < 0 and -ahead < b.u + o.u + 1.5:
                    used.add(j)
                    b = replace(b, x=b.x + dx / 2, y=b.y + dy / 2, u=(b.u + o.u - ahead) / 2, layout=HANDBALL_PAIR)
                    break
        out.append(b)
    return out


@traced
def rows(blocks):
    """Side-by-side courts of one kind as blocks, each court as wide as the row's step."""
    left = sorted(blocks, key=lambda b: (b.layout, b.x, b.y))
    out = []
    while left:
        row = [left.pop(0)]
        grew = row[0].nu == 1
        while grew and sum(b.nv for b in row) < MOST:
            grew = False
            for j, o in enumerate(left):
                for end in {0, len(row) - 1}:
                    if o.nu == 1 and sum(b.nv for b in row) + o.nv <= MOST and beside(row, end, o):
                        # Kept from right to left, whichever way each was mapped.
                        at = 0 if side(row[0], o) < 0 else len(row)
                        row.insert(at, replace(left.pop(j), bearing=row[0].bearing))
                        grew = True
                        break
                if grew:
                    break
        out.append(joined(row))
    return out


@traced
def side(b, o):
    """How far (m) `o` stands to the left of `b`'s bearing."""
    ux, uy = b.along()
    return (o.y - b.y) * ux - (o.x - b.x) * uy


@traced
def beside(row, end, o):
    """Whether `o` stands next in the row past its court `end`, at the row's own step."""
    b = row[end]
    turn = abs((b.bearing - o.bearing + math.pi) % math.tau - math.pi)
    if b.layout in (TENNIS, BASKETBALL, HANDBALL_PAIR, TEAM_HANDBALL):
        turn = min(turn, math.pi - turn)
    cell, other = b.v / b.nv, o.v / o.nv
    if (
        o.layout != b.layout
        or o.surface != b.surface
        or turn > SAME_BEARING
        or abs(o.u - b.u) > SAME_SIZE * b.u
        or abs(other - cell) > SAME_SIZE * cell
    ):
        return False
    ux, uy = b.along()
    aside = side(b, o)
    if len(row) > 1 and (aside > 0) == (side(b, row[1 if end == 0 else end - 1]) > 0):
        return False
    gap = abs(aside) - b.v - o.v
    if abs((o.x - b.x) * ux + (o.y - b.y) * uy) > AHEAD_M or not -0.1 * cell < gap < BETWEEN_M:
        return False
    if len(row) == 1:
        return True
    a, z = row[0], row[-1]
    step = abs(side(a, z)) / (sum(r.nv for r in row) - (a.nv + z.nv) / 2)
    return abs(abs(aside) / ((b.nv + o.nv) / 2) - step) < 1.0


@traced
def joined(row):
    if len(row) == 1:
        return row[0]
    a, z = row[0], row[-1]
    n = sum(b.nv for b in row)
    step = math.dist((a.x, a.y), (z.x, z.y)) / (n - (a.nv + z.nv) / 2)
    # The row's middle lies between its ends' outer sides.
    ux, uy = a.along()
    left = side(a, z)
    sign = 1 if left > 0 else -1
    first = (a.nv / 2) * step
    mid = sign * (n * step / 2 - first)
    x, y = a.x - uy * mid, a.y + ux * mid
    ahead = ((z.x - a.x) * ux + (z.y - a.y) * uy) / 2
    return replace(a, x=x + ux * ahead, y=y + uy * ahead, v=n * step / 2, nv=n, fenced=any(b.fenced for b in row))


@traced
def grown(blocks):
    """The blocks with their sport's run-off, as far as the next one lets each grow."""
    done = list(blocks)
    for i, b in enumerate(blocks):
        long, wide = GROWN[b.layout]
        cell_v = b.v / b.nv
        more_u = max(0.0, long * b.nu / 2 - b.u)
        # The courts of a row keep their step.
        more_v = max(0.0, wide / 2 - cell_v) if b.nv == 1 else 0.0
        near = [o.rect() for j, o in enumerate(done) if j != i and math.dist((o.x, o.y), (b.x, b.y)) < 160.0]
        for share in (1.0, 0.75, 0.5, 0.25):
            r = b.rect(b.u + share * more_u, b.v + share * more_v)
            if not any(r.intersection(o).area > 0.5 for o in near):
                # A wall, or a half court's hoop, stays where it is: the court grows from it.
                ux, uy = b.along()
                shift = share * more_u * 0.8 if b.layout in (HANDBALL, HALF_COURT) else 0.0
                done[i] = replace(
                    b, u=b.u + share * more_u, v=b.v + share * more_v, x=b.x + ux * shift, y=b.y + uy * shift
                )
                break
    return done


@traced
def places(points):
    """The points (metres) grouped: within `PLACE_M` of one another through a chain of them."""
    tree = shapely.STRtree(points)
    group = [-1] * len(points)
    for i in range(len(points)):
        if group[i] >= 0:
            continue
        group[i], todo = i, [i]
        while todo:
            for j in tree.query(points[todo.pop()].buffer(PLACE_M), predicate="intersects"):
                if group[j] < 0:
                    group[j] = i
                    todo.append(int(j))
    out = {}
    for i, g in enumerate(group):
        out.setdefault(g, []).append(i)
    return list(out.values())


@traced
def draw_of(lat, lon):
    """The place's draw (0 to 1), from its position to about 10 m."""
    h = (round(lat * 1e4) * 73856093 ^ round(lon * 1e4) * 19349663) & 0xFFFFFFFF
    h = (h ^ h >> 15) * 0x2C1B3C6D & 0xFFFFFFFF
    return ((h ^ h >> 12) * 0x297A2D39 & 0xFFFFFFFF) / 2**32


@traced
def read(cache, kind, prefix, wanted, tree, classes):
    """The features of the Overture type `kind` whose class is one of `classes` and whose shape
    meets `tree`'s boxes: `{id: [wkb hex, tags]}`, those of each file cached."""
    import fsspec
    import pyarrow as pa
    import pyarrow.compute as pc
    import pyarrow.parquet as pq

    fs = fsspec.filesystem("https", client_kwargs={"trust_env": True})

    def one(key):
        path = cache / f"{prefix}-{Path(key).stem}.json"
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
            keep = pc.is_in(f.read_row_group(g, columns=["class"]).column("class"), value_set=pa.array(classes))
            if not pc.any(keep).as_py():
                continue
            t = f.read_row_group(g, columns=["id", "geometry", "source_tags"]).filter(keep)
            for r in t.to_pylist():
                tags = dict(r["source_tags"] or ())
                if wanted(tags) and len(tree.query(shapely.from_wkb(r["geometry"]), predicate="intersects")):
                    found[r["id"]] = [r["geometry"].hex(), tags]
        path.write_text(json.dumps(found))
        print(f"{path.stem}: {len(found)}", flush=True)
        return found

    def tried(key):
        for attempt in range(4):
            try:
                return one(key)
            except Exception:
                if attempt == 3:
                    raise
                time.sleep(2**attempt)

    out = {}
    with ThreadPoolExecutor(8) as pool:
        for part in pool.map(tried, grounds.keys(kind)):
            out.update(part)
    return out


@traced
def local(shape, lon0, lat0):
    sx = grounds.METRES * math.cos(math.radians(lat0))
    return affinity.scale(affinity.translate(shape, -lon0, -lat0), sx, grounds.METRES, origin=(0, 0))


@traced
def place_rows(shapes, tags, walls):
    """One place's table rows, and the indices of the pitches it draws or drops for its courts."""
    lon0, lat0 = shapes[0].centroid.x, shapes[0].centroid.y
    sx = grounds.METRES * math.cos(math.radians(lat0))
    shapes = [shapely.make_valid(local(s, lon0, lat0)) for s in shapes]
    walls = [local(w, lon0, lat0) for w in walls]
    sports = [sport_of(t, lat0, lon0) for t in tags]
    dropped = outlines(shapes, sports)
    blocks, seen = [], set(dropped)
    for i, (shape, sport) in enumerate(zip(shapes, sports)):
        if i in dropped:
            continue
        b = laid(shape, sport, tags[i])
        if b:
            blocks.append(b)
            seen.add(i)
    if not blocks:
        return [], []
    rects = [b.rect() for b in blocks]
    turned = [
        facing(b, [r for o, r in zip(blocks, rects) if o is not b and o.layout == b.layout], walls)
        if b.layout in (HANDBALL, HALF_COURT)
        else b
        for b in blocks
    ]
    blocks = grown(paired(rows(turned)))
    draw = draw_of(lat0, lon0)
    out = []
    for b in blocks:
        lat, lon = lat0 + b.y / grounds.METRES, lon0 + b.x / sx
        sport = {HALF_COURT: BASKETBALL, HANDBALL_PAIR: HANDBALL}.get(b.layout, b.layout)
        look = look_of(sport, b.surface, lat, lon, draw)
        out.append(
            ROW.pack(
                round(lat * 1e7),
                round(lon * 1e7),
                round(b.u * 100),
                round(b.v * 100),
                round(b.bearing / math.tau * 65536) % 65536,
                b.layout | look << 4,
                b.nu | b.fenced << 3 | b.nv << 4,
            )
        )
    return out, sorted(seen)


@traced
def wants(tags):
    return any(s in tags.get("sport", "") for s in ("tennis", "basketball", "handball", "wallball"))


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("table", type=Path)
    parser.add_argument("grounds", type=Path)
    parser.add_argument("cache", type=Path)
    args = parser.parse_args()
    args.cache.mkdir(parents=True, exist_ok=True)
    windows = shapely.STRtree([shapely.box(*b) for _, bs in grounds.windows() for b in bs])
    found = read(args.cache, "land_use", "courts", wants, windows, ["pitch"])
    shapes, tags = [], []
    for gid in sorted(found):
        wkb, t = found[gid]
        for part in shapely.get_parts(shapely.from_wkb(bytes.fromhex(wkb))):
            c = part.centroid
            if part.geom_type != "Polygon" or not len(windows.query(c, predicate="within")):
                continue
            if sport_of(t, c.y, c.x) is not None:
                shapes.append(part)
                tags.append(t)
    handball = [i for i, t in enumerate(tags) if "handball" in t["sport"]]
    by_courts = shapely.STRtree([shapes[i].buffer(4e-5) for i in handball])
    mapped = read(args.cache, "infrastructure", "court-walls", lambda _: True, by_courts, ["wall"])
    walls = [shapely.from_wkb(bytes.fromhex(w)) for _, (w, _) in sorted(mapped.items())]
    walls_near = shapely.STRtree(walls)
    # Metres enough to group by: longitude shrunk at each point's own latitude.
    points = [
        shapely.Point(
            s.centroid.x * grounds.METRES * math.cos(math.radians(round(s.centroid.y, 1))),
            s.centroid.y * grounds.METRES,
        )
        for s in shapes
    ]
    out, used = [], []
    for group in places(points):
        near = shapely.union_all([shapes[i] for i in group]).buffer(4e-5)
        got, seen = place_rows(
            [shapes[i] for i in group], [tags[i] for i in group], [walls[k] for k in walls_near.query(near, predicate="intersects")]
        )
        out += got
        used += [shapes[group[k]] for k in seen]
    out = sorted(set(out), key=lambda r: ROW.unpack(r)[:2])
    data = MAGIC + struct.pack("<I", len(out)) + zstandard.ZstdCompressor(level=19).compress(b"".join(out))
    args.table.write_bytes(data)
    kinds, courts = Counter(), Counter()
    for r in out:
        *_, kind, count = ROW.unpack(r)
        kinds[kind & 15] += 1
        courts[kind & 15] += (count & 7) * (count >> 4)
    print(f"{len(shapes)} pitches, {len(out)} blocks {dict(sorted(kinds.items()))}, courts {dict(sorted(courts.items()))}, {len(data):,} bytes")
    # Here, not above: the bakers' tests have no numba, which it needs.
    import bake_metro_plazas as plazas

    # A pitch's rectangle was fitted inside its pitch: its centre says which it was.
    table = plazas.decode(args.grounds.read_bytes())
    taken = shapely.STRtree(used)
    kept = [
        r
        for r in table
        if r[5] != PITCH or not len(taken.query(shapely.Point(r[1] * 1e-7, r[0] * 1e-7), predicate="within"))
    ]
    args.grounds.write_bytes(plazas.encode(kept))
    print(f"{len(table) - len(kept)} lawns gave way to them")


if __name__ == "__main__":
    main()
