# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Bake the Great Wall's course from OpenStreetMap into crates/timefly/assets/landmarks.

Input: either an Overpass JSON answer with way geometry (`out tags geom`, as
great_wall_survey.py fetches) or an OPL file (`.opl`) of a filtered extract, with the ways'
nodes and the relations (data/README.md gives the osmium commands).

    python3 tools/bakers/bake_great_wall.py ~/Data/great-wall/osm.json
    python3 tools/bakers/bake_great_wall.py ~/Data/great-wall/wall.opl --out /tmp/wall.tfl

Output: the TFL1 layout that `timefly_core::landmarks::lines::Sections::parse` reads:
"TFL1", u32 section count, then per section u8 era, u8 build, i16 year built, u32 point
count and (i32 lat, i32 lon) pairs in millionths of a degree, little-endian.

Which ways: those named for the wall (长城, 長城, 边墙, 邊牆, 界壕, "Great Wall") or members of
a collection, site or historic route so named, and mapped as a wall (barrier=city_wall, wall or
ditch, or historic=citywalls or ruins), not a road, bus route, district or building that shares
the name; closed rings (city and fort walls, towers) and ways shorter than MIN_M are left out.
Era by the way's name token, else its relation's (the Han and Jin sites), else Ming. Build:
trench for the Jin works and ditches, else the mapped material (stone, soil), else Ming masonry
east of MASONRY_EAST_LON (Beijing and Hebei) and rammed earth west of it.

The forts in MODELLED are landmarks with walls of their own: the course is cut where it enters
one's footprint in data/landmarks/landmarks.json.
"""

import argparse
import json
import math
import re
import struct
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
_BAKE = str(ROOT / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import configure, traced
LANDMARKS = ROOT / "data" / "landmarks" / "landmarks.json"
# The forts on the wall that the landmark table models, walls and all.
MODELLED = {"jiayuguan-fort"}
OUT = ROOT / "crates/timefly/assets/landmarks/great_wall.tfl"
NAMES = re.compile(r"长城|長城|边墙|邊牆|界壕|Great Wall", re.I)
# Era order is lines.rs Era::ALL; built years are Era::built_year.
ERAS = ["WarringStates", "Qin", "Han", "NorthernWei", "NorthernQi", "Sui", "Jin", "Ming"]
BUILT = [-300, -214, -110, 423, 555, 585, 1123, 1474]
MASONRY, EARTH, TRENCH = 0, 1, 2
# Name tokens, first match wins: a dynasty right before the word for the wall (汉长城, 汉代长城,
# 北齐長城), so place names such as 秦皇岛 or 燕山 don't decide; or the English period name.
WALL = r"(?:代|朝)?(?:长城|長城|边墙|邊牆)"
TOKENS = [
    (r"界壕|Jin\b", "Jin"),
    (r"(?:北齐|北齊)" + WALL + r"|Northern Qi", "NorthernQi"),
    (r"北魏" + WALL + r"|Northern Wei", "NorthernWei"),
    (r"隋" + WALL + r"|\bSui\b", "Sui"),
    (r"(?:汉|漢)" + WALL + r"|\bHan\b", "Han"),
    (r"秦" + WALL + r"|\bQin\b", "Qin"),
    (r"(?:战国|戰國|燕|赵|趙|齐|齊|魏|楚|中山)" + WALL + r"|Warring States", "WarringStates"),
    (r"明" + WALL + r"|\bMing\b", "Ming"),
]
MASONRY_EAST_LON = 111.5
MIN_M = 50.0
SIMPLIFY_M = 8.0
BBOX = (30.0, 72.0, 50.0, 128.0)


def _metres(a, b):
    lat = math.radians((a[0] + b[0]) / 2)
    dx = math.radians(b[1] - a[1]) * math.cos(lat)
    dy = math.radians(b[0] - a[0])
    return 6_371_000.0 * math.hypot(dx, dy)


def _length(points):
    return sum(_metres(a, b) for a, b in zip(points, points[1:]))


@traced
def simplify(points, tol):
    """Douglas-Peucker in a local flat projection (m)."""
    if len(points) < 3:
        return points
    k = math.cos(math.radians(points[0][0]))
    xy = [((p[1] - points[0][1]) * k * 111_195.0, (p[0] - points[0][0]) * 111_195.0) for p in points]
    keep = [False] * len(points)
    keep[0] = keep[-1] = True
    stack = [(0, len(points) - 1)]
    while stack:
        i, j = stack.pop()
        (ax, ay), (bx, by) = xy[i], xy[j]
        dx, dy = bx - ax, by - ay
        norm = math.hypot(dx, dy) or 1e-9
        best, at = 0.0, None
        for m in range(i + 1, j):
            px, py = xy[m]
            t = max(0.0, min(1.0, ((px - ax) * dx + (py - ay) * dy) / (norm * norm)))
            d = math.hypot(px - ax - t * dx, py - ay - t * dy)
            if d > best:
                best, at = d, m
        if at is not None and best > tol:
            keep[at] = True
            stack += [(i, at), (at, j)]
    return [p for p, kept in zip(points, keep) if kept]


def _era_token(tags):
    """The dynasty a way's or relation's name or period tags name, if any."""
    text = " ".join(tags.get(k, "") for k in ("name", "name:zh", "name:en", "historic:period",
                                             "historic:civilization", "description"))
    for pattern, era in TOKENS:
        if re.search(pattern, text):
            return era
    return None


def _build_of(era, tags, points):
    """Trench for the Jin works and ditches; then the mapped material; then by era and place."""
    if era == "Jin" or tags.get("barrier") == "ditch":
        return TRENCH
    material = tags.get("material", "")
    if material in ("stone", "brick", "granite", "limestone"):
        return MASONRY
    if material in ("soil", "earth", "rammed_earth", "clay"):
        return EARTH
    if era == "Ming":
        lon = sum(p[1] for p in points) / len(points)
        return MASONRY if lon >= MASONRY_EAST_LON else EARTH
    return EARTH


def _wall_like(tags):
    """A way mapped as a wall, not a road, building or district that shares the wall's name."""
    if "building" in tags:
        return False
    return (tags.get("barrier") in ("city_wall", "wall", "ditch")
            or tags.get("historic") in ("citywalls", "ruins", "archaeological_site", "castle_wall")
            or "ruins" in tags)


def _named(tags):
    return any(NAMES.search(tags.get(k, "")) for k in ("name", "name:zh", "name:en"))


def _wall_relation(tags):
    """A relation gathering the wall: a collection, site or historic route named for it (not a
    bus route, stop, district or building that shares the name)."""
    kind = tags.get("type")
    return _named(tags) and (kind in ("collection", "site") or tags.get("route") == "historic")


def _opl_text(value):
    """OPL's escapes: %hex% is a Unicode code point."""
    return re.sub(r"%([0-9a-fA-F]+)%", lambda m: chr(int(m[1], 16)), value)


def _opl_tags(field):
    tags = {}
    for pair in filter(None, field.split(",")):
        k, _, v = pair.partition("=")
        tags[_opl_text(k)] = _opl_text(v)
    return tags


@traced
def read_opl(text):
    """An OPL file as the Overpass answer's shape: ways with geometry, relations with members."""
    nodes, ways, rels = {}, [], []
    for line in text.splitlines():
        if not line:
            continue
        kind, oid, fields = line[0], int(line.split(" ", 1)[0][1:]), {}
        for f in line.split(" ")[1:]:
            if f:
                fields[f[0]] = f[1:]
        if kind == "n" and fields.get("x") and fields.get("y"):
            nodes[oid] = {"lat": float(fields["y"]), "lon": float(fields["x"])}
        elif kind == "w":
            refs = [int(r[1:]) for r in fields.get("N", "").split(",") if r]
            ways.append((oid, _opl_tags(fields.get("T", "")), refs))
        elif kind == "r":
            members = []
            for m in filter(None, fields.get("M", "").split(",")):
                ref, _, _ = m.partition("@")
                members.append({"type": {"n": "node", "w": "way", "r": "relation"}[ref[0]],
                                "ref": int(ref[1:])})
            rels.append({"type": "relation", "id": oid, "tags": _opl_tags(fields.get("T", "")),
                         "members": members})
    elements, missing = list(rels), 0
    for oid, tags, refs in ways:
        geometry = [nodes[r] for r in refs if r in nodes]
        missing += len(refs) - len(geometry)
        elements.append({"type": "way", "id": oid, "tags": tags, "nodes": refs,
                         "geometry": geometry})
    if missing:
        print(f"warning: {missing} way nodes missing from the extract", file=sys.stderr)
    return {"elements": elements}


@traced
def ways_of(doc):
    """(tags, [(lat, lon)], the era its wall relations name or None, in a wall relation) for each
    way with geometry."""
    rels = [e for e in doc["elements"] if e["type"] == "relation" and _wall_relation(e.get("tags", {}))]
    members = {}
    for r in rels:
        era = _era_token(r.get("tags", {}))
        for m in r.get("members", []):
            if m["type"] == "way":
                members[m["ref"]] = members.get(m["ref"]) or era
    for e in doc["elements"]:
        if e["type"] == "way" and e.get("geometry"):
            yield (e.get("tags", {}), [(p["lat"], p["lon"]) for p in e["geometry"]],
                   members.get(e["id"]), e["id"] in members)


@traced
def bake(doc):
    sections, stats = [], Counter()
    for tags, points, relation_era, member in ways_of(doc):
        if not (_named(tags) or member):
            stats["skipped: not the wall"] += 1
            continue
        if not _wall_like(tags):
            stats["skipped: a road, building or area named for the wall"] += 1
            continue
        if len(points) < 2 or points[0] == points[-1]:
            stats["skipped: closed ring"] += 1
            continue
        lat0, lon0, lat1, lon1 = BBOX
        if not all(lat0 <= p[0] <= lat1 and lon0 <= p[1] <= lon1 for p in points):
            stats["skipped: outside China's wall box"] += 1
            continue
        metres_long = _length(points)
        if metres_long < MIN_M:
            stats["skipped: shorter than 50 m"] += 1
            continue
        era = _era_token(tags) or relation_era or "Ming"
        build = _build_of(era, tags, points)
        built = BUILT[ERAS.index(era)]
        start = re.match(r"(-?\d{1,4})", tags.get("start_date", ""))
        if start and -800 <= int(start[1]) <= 1650:
            built = int(start[1])
        sections.append((ERAS.index(era), build, built, simplify(points, SIMPLIFY_M)))
        stats[f"km {era} {['masonry', 'earth', 'trench'][build]}"] += metres_long / 1000
    sections.sort(key=lambda s: (s[0], s[3][0]))
    return sections, stats


def _model_frame(entry):
    """A landmark's footprint as a function from [lat, lon] to metres along its two sides,
    and half its size."""
    lat0, lon0 = entry["anchor"]
    turn = math.radians(entry["yaw_deg"])
    east = 111_320 * math.cos(math.radians(lat0))

    def at(p):
        x, y = (p[1] - lon0) * east, (p[0] - lat0) * 110_980
        return (x * math.sin(turn) + y * math.cos(turn),
                x * math.cos(turn) - y * math.sin(turn))

    return at, [v / 2 for v in entry["footprint"]["rect"]]


@traced
def outside(points, at, half):
    """The runs of `points` that lie outside the rectangle `half` across in the frame `at`."""
    runs, run = [], []
    for a, b in zip(points, points[1:]):
        p, q = at(a), at(b)
        lo, hi = 0.0, 1.0
        for u, v, h in zip(p, q, half):
            if u == v:
                if abs(u) > h:
                    lo, hi = 1.0, 0.0
                continue
            s, t = sorted(((-h - u) / (v - u), (h - u) / (v - u)))
            lo, hi = max(lo, s), min(hi, t)

        def on(t, a=a, b=b):
            return (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)

        if lo >= hi:
            run = run or [a]
            run.append(b)
            continue
        if lo > 0:
            run = run or [a]
            run.append(on(lo))
        if len(run) > 1:
            runs.append(run)
        run = [on(hi), b] if hi < 1 else []
    if len(run) > 1:
        runs.append(run)
    return runs


@traced
def clear_forts(sections, entries):
    """`sections` without the stretches inside the forts that have models of their own."""
    for entry in entries:
        if entry["id"] in MODELLED:
            at, half = _model_frame(entry)
            sections = [(*s[:3], run) for s in sections for run in outside(s[3], at, half)]
    return sorted(sections, key=lambda s: (s[0], s[3][0]))


@traced
def to_bytes(sections):
    out = bytearray(b"TFL1")
    out += struct.pack("<I", len(sections))
    for era, build, built, points in sections:
        out += struct.pack("<BBhI", era, build, built, len(points))
        for lat, lon in points:
            out += struct.pack("<ii", round(lat * 1e6), round(lon * 1e6))
    return bytes(out)


@traced
def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("input", type=Path)
    p.add_argument("--out", type=Path, default=OUT)
    args = p.parse_args()
    path = args.input.expanduser()
    doc = read_opl(path.read_text()) if path.suffix == ".opl" else json.loads(path.read_text())
    sections, stats = bake(doc)
    sections = clear_forts(sections, json.loads(LANDMARKS.read_text())["entries"])
    if not sections:
        sys.exit("no wall sections found")
    data = to_bytes(sections)
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_bytes(data)
    print(f"{len(sections)} sections, {sum(len(s[3]) for s in sections)} points, "
          f"{len(data)} bytes -> {args.out}")
    for k, v in sorted(stats.items()):
        print(f"  {k}: {v:.0f}" if isinstance(v, float) else f"  {k}: {v}")


if __name__ == "__main__":
    configure(None)
    main()
