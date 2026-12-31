# /// script
# requires-python = ">=3.12"
# dependencies = ["numba","numpy","scipy","pyarrow","fsspec","aiohttp","requests","shapely==2.2.0","zstandard==0.25.0"]
# ///
"""Soccer fields and cricket grounds among the mapped pitches (`data/buildings/modern/grounds.bin`,
kinds 11 and 12).

Tony, 2026-12-31: "Are futbol (soccer) & cricket fields painted to show their field markings (and
the cricket pitches)?" `bake_metro_grounds.py` keeps every `leisure=pitch` of 500 m² or more as a
plain rectangle (kind 2). Those OpenStreetMap tags `sport=soccer` or `cricket` become a field of
that sport instead, on which the game paints its lines
(`crates/timefly_core/src/settlement/city/mapped_grounds.rs`). One with no `sport` stays plain.

- **A soccer field** is mapped along its touchlines, so it fills its outline's minimum rotated
  rectangle, shrunk until most of it lies inside. A larger outline is a ground with more than the
  field in it: the field, of the largest size the rules allow, lies in its middle.
- **A cricket ground** is mapped along its boundary, so it is the oval in that rectangle. One too
  narrow for a boundary is the pitch alone, mapped by itself. The game lays a ground's pitch from
  north to south, as the rules of play advise: hardly any ground has its pitch mapped too.
- A pitch with several sports is a court or a ball field where those bakes made it one, else a
  field of the first of these two sports it names. Pitches indoors, on a roof or under cover are
  left out.
- An outline drawn round several fields of a sport is dropped, else a field that lies mostly in a
  larger one of its sport. So are a soccer field that lies in a ball field or over the middle of a
  cricket ground.

Run after `bake_metro_grounds.py`, `bake_metro_ballfields.py` and `bake_metro_courts.py`. It
rewrites the table in place, and a second run changes nothing. A plain rectangle of a pitch gives
way to the field drawn on it where that covers most of the outline; else it stays round the field:

    uv run --script tools/bakers/bake_metro_fields.py data/buildings/modern/grounds.bin CACHE_DIR

The map data is © OpenStreetMap contributors (ODbL 1.0), via Overture Maps.
"""

import argparse
from collections import Counter
from dataclasses import dataclass
import math
from pathlib import Path
import sys

import shapely
from shapely import affinity

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "bake"))
import bake_metro_courts as courts  # noqa: E402
import bake_metro_grounds as grounds  # noqa: E402

from timefly_bake.log import traced  # noqa: E402

PITCH, BALL_FIELDS = 2, range(7, 11)
SOCCER, CRICKET = 11, 12
SPORTS = {"soccer": SOCCER, "cricket": CRICKET}
# The least area (m²) of a soccer field, and half the most a field measures (m): the Laws of the
# Game's 120 by 90, and a cricket boundary 90 m from the middle.
MIN_SOCCER_M2 = 250.0
MOST_HALF_M = {SOCCER: (60.0, 45.0), CRICKET: (90.0, 90.0)}
# The least half width (m) of a ground with a boundary (`civic::CRICKET_OVAL_M`).
OVAL_M = 16.0
# A pitch mapped alone is this long (m), its half sides at least these.
STRIP_LONG_M = (12.0, 50.0)
STRIP_HALF_M = (12.0, 2.5)
INSIDE = 0.9
# The share of an outline its field covers for the outline's plain rectangles to give way.
MOST_OF_IT = 0.75
# A soccer field with this share of it in a ball field, or this near (m) the middle of a cricket
# ground, is left out.
IN_BALL_FIELD = 0.3
ROUND_WICKET_M = 13.0


@dataclass(frozen=True)
class Field:
    """A field: its table row, its shape and its mapped outline (lon/lat)."""

    row: tuple
    shape: shapely.Geometry
    outline: shapely.Geometry

    @property
    def kind(self):
        return self.row[5]


@traced
def sport_of(tags):
    """`SOCCER` or `CRICKET`, the first of them a pitch is tagged with, or None."""
    if not courts.on_the_ground(tags):
        return None
    return next((SPORTS[s] for s in (s.strip() for s in tags.get("sport", "").split(";")) if s in SPORTS), None)


@traced
def degrees(shape, lon0, lat0):
    """`shape` in metres about a place back in lon/lat."""
    sx = grounds.METRES * math.cos(math.radians(lat0))
    return affinity.translate(affinity.scale(shape, 1 / sx, 1 / grounds.METRES, origin=(0, 0)), lon0, lat0)


@traced
def halves(local, box, sides, kind):
    """The half sides (m) of the field of `kind` a pitch in local metres holds, or None."""
    long, short = sides
    centre = (box.centroid.x, box.centroid.y)
    if kind == CRICKET:
        if short < 2 * OVAL_M:
            least, most = STRIP_LONG_M
            return (max(long / 2, STRIP_HALF_M[0]), max(short / 2, STRIP_HALF_M[1])) if least <= long <= most else None
        oval = affinity.scale(shapely.Point(centre).buffer(1.0), long / 2, short / 2)
        turn = math.atan2(*reversed(axis_of(box)))
        oval = affinity.rotate(oval, turn, origin=centre, use_radians=True)
        for step in range(9):
            scale = 1.0 - 0.05 * step
            r = affinity.scale(oval, scale, scale, origin=centre)
            if r.intersection(local).area >= INSIDE * r.area:
                break
        else:
            return None
    else:
        scale = grounds.inside_scale(box, local)
        if scale is None or long * short * scale**2 < MIN_SOCCER_M2 or short * scale < grounds.MIN_SIDE_M:
            return None
    most_long, most_short = MOST_HALF_M[kind]
    hl, hs = min(long * scale / 2, most_long), min(short * scale / 2, most_short)
    return (hl, hs) if kind == SOCCER or hs >= OVAL_M else None


@traced
def axis_of(box):
    """The unit vector along a rectangle's long side."""
    (x0, y0), (x1, y1), (x2, y2) = list(box.exterior.coords)[:3]
    a, b = (x1 - x0, y1 - y0), (x2 - x1, y2 - y1)
    x, y = a if math.hypot(*a) >= math.hypot(*b) else b
    n = math.hypot(x, y)
    return x / n, y / n


@traced
def field(outline, kind):
    """The `Field` of `kind` mapped as `outline` (lon/lat), or None where none fits."""
    lon0, lat0 = outline.centroid.x, outline.centroid.y
    local = shapely.make_valid(courts.local(outline, lon0, lat0))
    box = shapely.minimum_rotated_rectangle(local)
    if box.geom_type != "Polygon" or box.area < 1.0:
        return None
    c = list(box.exterior.coords)
    sides = sorted((math.dist(c[0], c[1]), math.dist(c[1], c[2])), reverse=True)
    half = halves(local, box, sides, kind)
    if half is None:
        return None
    x, y = axis_of(box)
    bearing = math.atan2(y, x) % math.pi
    at = box.centroid
    shape = shapely.Point(0, 0).buffer(1.0) if kind == CRICKET and half[1] >= OVAL_M else shapely.box(-1, -1, 1, 1)
    shape = affinity.rotate(affinity.scale(shape, *half, origin=(0, 0)), bearing, origin=(0, 0), use_radians=True)
    shape = degrees(affinity.translate(shape, at.x, at.y), lon0, lat0)
    centre = degrees(at, lon0, lat0)
    row = (
        round(centre.y * 1e7),
        round(centre.x * 1e7),
        round(half[0] * 100),
        round(half[1] * 100),
        round(bearing / math.pi * 65536) % 65536,
        kind,
    )
    return Field(row, shape, outline)


@traced
def rectangle(row):
    """A table row's rectangle (lon/lat)."""
    lat, lon = row[0] * 1e-7, row[1] * 1e-7
    r = shapely.box(-row[2] / 100, -row[3] / 100, row[2] / 100, row[3] / 100)
    return degrees(affinity.rotate(r, row[4] / 65536 * math.pi, origin=(0, 0), use_radians=True), lon, lat)


@traced
def unnested(fields):
    """`fields`, all of one sport, without the outlines round several and those in a larger one."""
    tree = shapely.STRtree([f.outline for f in fields])
    order = sorted(range(len(fields)), key=lambda i: -fields[i].outline.area)
    dropped, kept = set(), set()
    for i in order:
        whole = fields[i].outline
        held = [int(j) for j in tree.query(whole, predicate="intersects") if j != i and fields[j].outline.area < 0.6 * whole.area]
        shares = [fields[j].outline.intersection(whole).area / whole.area for j in held]
        if sum(s > 0.05 for s in shares) > 1 and sum(shares) > 0.5:
            dropped.add(i)
    for i in order:
        if i in dropped:
            continue
        own = fields[i].outline
        over = (int(j) for j in tree.query(own, predicate="intersects") if int(j) in kept)
        if not any(fields[j].outline.intersection(own).area > 0.25 * own.area for j in over):
            kept.add(i)
    return [fields[i] for i in sorted(kept)]


@traced
def clear_of(fields, ball_fields, ovals):
    """The soccer `fields` that don't lie in a ball field or over a cricket ground's middle."""
    balls = shapely.STRtree(ball_fields)
    middles = shapely.STRtree([o.shape.centroid.buffer(ROUND_WICKET_M / grounds.METRES) for o in ovals])

    def clear(f):
        near = balls.query(f.shape, predicate="intersects")
        shares = (ball_fields[j].intersection(f.shape).area / f.shape.area for j in near)
        return max(shares, default=0.0) < IN_BALL_FIELD and not len(middles.query(f.shape, predicate="intersects"))

    return [f for f in fields if clear(f)]


@traced
def laid(pitches, rows):
    """The fields of `pitches` (`(outline, tags)`) and the table `rows` with them in place of the
    plain rectangles they cover."""
    rows = [r for r in rows if r[5] not in (SOCCER, CRICKET)]
    found = {SOCCER: [], CRICKET: []}
    for outline, tags in pitches:
        kind = sport_of(tags)
        at = outline.centroid
        court = courts.sport_of(tags, at.y, at.x)
        if kind is None or (court is not None and courts.laid(courts.local(outline, at.x, at.y), court, tags)):
            continue
        got = field(outline, kind)
        if got:
            found[kind].append(got)
    ovals = unnested(found[CRICKET])
    ball_fields = [rectangle(r) for r in rows if r[5] in BALL_FIELDS]
    fields = clear_of(unnested(found[SOCCER]), ball_fields, ovals) + ovals
    whole = shapely.STRtree([f.outline for f in fields if f.shape.area >= MOST_OF_IT * f.outline.area])
    kept = [
        r
        for r in rows
        if r[5] != PITCH or not len(whole.query(shapely.Point(r[1] * 1e-7, r[0] * 1e-7), predicate="within"))
    ]
    return fields, kept + [f.row for f in fields]


@traced
def main():
    # Here, not above: the bakers' tests have no numba, which it needs.
    import bake_metro_plazas as plazas

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("table", type=Path)
    parser.add_argument("cache", type=Path)
    args = parser.parse_args()
    args.cache.mkdir(parents=True, exist_ok=True)
    windows = shapely.STRtree([shapely.box(*b) for _, bs in grounds.windows() for b in bs])
    wanted = lambda tags: any(s in tags.get("sport", "") for s in SPORTS)  # noqa: E731
    found = courts.read(args.cache, "land_use", "fields", wanted, windows, ["pitch"])
    pitches = []
    for gid in sorted(found):
        wkb, tags = found[gid]
        for part in shapely.get_parts(shapely.from_wkb(bytes.fromhex(wkb))):
            if part.geom_type == "Polygon" and len(windows.query(part.centroid, predicate="within")):
                pitches.append((part, tags))
    before = plazas.decode(args.table.read_bytes())
    fields, rows = laid(pitches, before)
    data = plazas.encode(rows)
    args.table.write_bytes(data)
    kinds = Counter(f.kind for f in fields)
    strips = sum(f.kind == CRICKET and f.row[3] < OVAL_M * 100 for f in fields)
    plain = [sum(r[5] == PITCH for r in table) for table in (before, rows)]
    print(
        f"{len(pitches)} pitches: {kinds[SOCCER]} soccer fields, {kinds[CRICKET]} cricket grounds ({strips} pitches "
        f"alone); plain pitches {plain[0]} to {plain[1]}; {len(data):,} bytes"
    )


if __name__ == "__main__":
    main()
