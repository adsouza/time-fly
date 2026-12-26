#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["pyarrow==21.0.0", "shapely==2.2.0", "zstandard==0.25.0"]
# ///
"""When the avenues of old towns were cut: `data/roads/modern/openings.json`, a year by street.

The game lays today's streets at past stops (`replanned.rs`). An avenue driven through an old
town since would stand there too, so `data/roads/modern/avenues.json` lists such avenues by name
with the year each was open and its source. The street packs hold no names: this script finds
each pack's street beside an Overture segment of that name and writes its id under that year.
The map tiles gather many short streets of one class under a single id. Those are told apart
piece by piece, and a dated piece is written as its id and its first point (`pieces`).

Two more rules hold in each town. A long wide street without a name is a ramp or a ring road
(`unnamed_wide`); a short one is a crossing. Of a street mapped as two carriageways, the second came with its widening
(`second_carriageway`).

Usage: bake_street_openings.py
"""

import json
import math
import sys
from collections import Counter, defaultdict
from pathlib import Path

import zstandard
from shapely import from_wkb
from shapely.affinity import scale, translate
from shapely.geometry import LineString
from shapely.ops import unary_union
from shapely.strtree import STRtree

import modern_road_codec
from bake_street_detail import _road_frames

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/bake"))
from timefly_bake.log import traced  # noqa: E402

DATA = ROOT / "data/roads/modern"
PACKS = ROOT / "crates/timefly/assets/modern-roads"
METRES = 111_132
# How near (m) a pack's street runs to the named segment it is.
BESIDE_M = 6
# How far (m) from the first carriageway the second lies, and the least width (m) of one.
APART_M = (8, 45)
CARRIAGEWAY_M = 7
WIDE_M = 9
# The longest (m) a crossing's own piece of road is.
CROSSING_M = 60
NOT_STREETS = {"footway", "steps", "cycleway", "path"}


def _plane(box):
    """A map from degrees to metres about the box's middle."""
    lon, lat = (box[0] + box[2]) / 2, (box[1] + box[3]) / 2
    kx = METRES * math.cos(math.radians(lat))
    return lambda g: scale(translate(g, -lon, -lat), kx, METRES, origin=(0, 0))


def _named(release, box):
    # Only the bake needs it, not the tests.
    import pyarrow.compute as pc
    import pyarrow.dataset as ds
    import pyarrow.fs as fs

    west, south, east, north = box
    bounds = (
        (pc.field("bbox", "xmin") < east)
        & (pc.field("bbox", "xmax") > west)
        & (pc.field("bbox", "ymin") < north)
        & (pc.field("bbox", "ymax") > south)
    )
    path = f"overturemaps-us-west-2/release/{release}/theme=transportation/type=segment/"
    store = fs.S3FileSystem(anonymous=True, region="us-west-2")
    rows = ds.dataset(path, filesystem=store, format="parquet").to_table(
        columns=["geometry", "class", "subtype", "names"], filter=bounds
    )
    for row in rows.to_pylist():
        name = (row["names"] or {}).get("primary")
        if name and row["subtype"] == "road" and row["class"] not in NOT_STREETS:
            yield name, from_wkb(row["geometry"])


def _streets(box):
    """Each street of the packs with its middle in the box: id, width (m), line (degrees), middle
    and pieces, each its first point as the packs hold it and its line."""
    west, south, east, north = (round(v * 1e7) for v in box)
    index = json.loads((DATA / "index.json").read_bytes())
    inflate = zstandard.ZstdDecompressor().decompress
    lines, widths = defaultdict(dict), {}
    for pack, (w, s, e, n, *_) in enumerate(index):
        if w > east or e < west or s > north or n < south:
            continue
        for _, _, payload in _road_frames((PACKS / f"{pack}.rds").read_bytes()):
            for row in modern_road_codec.decode(inflate(payload)):
                if row[7] == 0:
                    line = LineString([(x / 1e7, y / 1e7) for x, y in row[8]])
                    lines[row[0]].setdefault(tuple(row[8][0]), []).append(line)
                    widths[row[0]] = row[3]
    for id_, starts in lines.items():
        pieces = [(start, unary_union(of)) for start, of in starts.items()]
        line = unary_union([of for _, of in pieces])
        middle = line.interpolate(0.5, normalized=True)
        if box[0] < middle.x < box[2] and box[1] < middle.y < box[3]:
            yield id_, widths[id_], line, middle, pieces


def _bearing(line):
    line = line.geoms[0] if hasattr(line, "geoms") else line
    (ax, ay), (bx, by) = line.coords[0], line.coords[-1]
    return math.atan2(by - ay, bx - ax)


@traced
def second_carriageways(lines):
    """The ids in `lines` ((id, line in metres) of one street) that run beside a longer one."""
    kept, second = [], []
    for id_, line in sorted(lines, key=lambda r: (-r[1].length, r[0])):
        middle = line.interpolate(0.5, normalized=True)
        beside = any(
            APART_M[0] < k.distance(middle) < APART_M[1]
            and abs(math.sin(_bearing(k) - _bearing(line))) < 0.2
            and k.buffer(APART_M[1]).intersection(line).length > 0.6 * line.length
            for k in kept
        )
        if beside:
            second.append(id_)
        else:
            kept.append(line)
    return second


def _name_of(line, segments, tree):
    near = Counter()
    for k in tree.query(line.buffer(BESIDE_M)):
        name, segment = segments[k]
        near[name] += line.intersection(segment.buffer(BESIDE_M)).length
    name, length = max(near.items(), key=lambda r: (r[1], r[0]), default=(None, 0))
    return name if length > 0.5 * line.length else None


@traced
def openings(town, release):
    """The year each street of `town` was cut by, for those cut since the old town was laid out,
    by its id, or by the id and first point of a piece."""
    metres = _plane(town["box"])
    segments = [(name, metres(g)) for name, g in _named(release, town["box"])]
    tree = STRtree([g for _, g in segments])
    whole = [a for a in town["avenues"] if not a.get("second_carriageway")]
    widened = {
        name: a["year"]
        for a in town["avenues"]
        if a.get("second_carriageway")
        for name in a["names"]
    }
    years, streets, found = {}, defaultdict(list), set()

    def cut(name, lat):
        found.add(name)
        for a in whole:
            south, north = a.get("north_of", -90), a.get("south_of", 90)
            if name in a["names"] and south <= lat < north:
                return a["year"]
        return None

    for id_, width, line, middle, pieces in _streets(town["box"]):
        line = metres(line)
        name = _name_of(line, segments, tree)
        if year := cut(name, middle.y):
            years[id_] = year
        if name is None:
            for start, piece in pieces:
                if year := cut(_name_of(metres(piece), segments, tree), start[1] / 1e7):
                    years[(id_, *start)] = year
        if name is None and width >= WIDE_M and line.length > CROSSING_M:
            years[id_] = town["unnamed_wide"]
        elif id_ not in years and name and width >= CARRIAGEWAY_M:
            streets[name].append((id_, line))
    if lost := {n for a in town["avenues"] for n in a["names"]} - found:
        print(f"{town['id']}: no street in the packs is {', '.join(sorted(lost))}")
    for name, lines in streets.items():
        for id_ in second_carriageways(lines):
            years[id_] = widened.get(name, town["second_carriageway"])
    return years


@traced
def main():
    table = json.loads((DATA / "avenues.json").read_bytes())
    streets, pieces = defaultdict(set), defaultdict(set)
    for town in table["towns"]:
        for key, year in openings(town, table["release"]).items():
            (pieces if isinstance(key, tuple) else streets)[year].add(key)
    tables = (
        f'"{kind}": {{\n'
        + ",\n".join(
            f'"{year}": {json.dumps(sorted(keys), separators=(",", ":"))}'
            for year, keys in sorted(of.items())
        )
        + "\n}"
        for kind, of in (("streets", streets), ("pieces", pieces))
    )
    (DATA / "openings.json").write_text("{\n" + ",\n".join(tables) + "\n}\n")
    for of in (streets, pieces):
        print({year: len(keys) for year, keys in sorted(of.items())})


if __name__ == "__main__":
    main()
