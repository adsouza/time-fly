#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5", "scipy>=1.14", "shapely==2.2.0", "zstandard==0.25.0", "osmium==4.4.0", "mapbox-vector-tile==2.3.0", "requests>=2.32"]
# ///
"""The world's bridges from the year each opened: `data/roads/bridges.json`.

Before the Present the game draws today's bridges only where that is a fair guess (`roads.rs`,
`bridged_by_then`). Wikidata knows when many of them opened. This script

1. asks Wikidata for every bridge with a place and an opening year, and for those of
   `UNDATED_M` or more whose year it doesn't know (the answers stay in the cache folder: delete
   them to ask again),
2. keeps those that carry a road, a street or a path, lie by a town (`NEAR_CITY_M`), and are at
   least `SHORTEST_M` long,
3. finds each one's deck in the street packs or, outside the mapped streets, in the same map's
   tiles (`bake_metro_roads.py`), with `APPROACH_M` of the road at either end, and
4. writes a row for each deck and each approach, with its years, and the keys of the packs' pieces
   that the rows stand for, so that the game doesn't draw those twice.

A row is `[id, start, end, width, surface, crossing, conjectural, path, points, rise]`, as the
game's `Road`. Points are ten-millionths of a degree of longitude and latitude, each as its
difference from the last. The end is 2026 where today's streets take over, and 2027 where no street
is mapped. A bridge of no known year stands today only, where no street is mapped: today's streets have
the others. `bridges.csv` beside the table names the bridges.

Usage: bake_dated_bridges.py <cache folder>

Bridges and years: Wikidata, CC0. Lines © OpenStreetMap contributors, ODbL 1.0, by way of
OpenFreeMap and OpenMapTiles.
"""

import argparse
import copy
import csv
import json
import math
import re
import struct
import sys
from collections import Counter, defaultdict
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from pathlib import Path

import numpy as np
import requests
from scipy.spatial import cKDTree
import shapely
import zstandard

import modern_road_codec as codec
from bake_stone_streets import key as piece_key

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/bake"))
from timefly_bake.log import traced  # noqa: E402

OUT = ROOT / "data/roads"
ASSETS = ROOT / "crates/timefly/assets"
SPARQL = "https://query-next.wikidata.org/sparql"
EARTH_M = 6_371_000
DEGREE_M = math.radians(1) * EARTH_M

# How near a town a bridge lies: the people of the town, and the distance from its middle.
NEAR_CITY_M = ((50_000, 15_000), (1_000_000, 30_000), (5_000_000, 45_000))
SHORTEST_M = 80
APPROACH_M = 120
# A bridge of unknown length is followed this far from its middle at the most.
UNKNOWN_REACH_M = 1_500
# How far along a very long bridge its roads are looked for.
LONGEST_M = 30_000
# A bridge of an unknown year has at least this length, and stands from `TODAY` on.
UNDATED_M = 300
TODAY = 2026
# So long a deck is drawn even where the map shows less than a third of the bridge.
PLENTY_M = 600
VERY_LONG_M = 10_000
# How near Wikidata's point lies to the deck: a farther one counts if no nearer one is there, and
# the last two only for a bridge of at least so many metres.
NEAR_M = ((45, 0), (140, 0), (400, 800), (800, VERY_LONG_M))
# So near the deck of another bridge, one shares it: the bridge before or after it at that place.
SAME_DECK_M = 140
# Two decks side by side carry one bridge's two carriageways.
SIDE_BY_SIDE_M = 40
# The map's tiles round their points to 0.6 m, so a line cut at a tile's edge meets its other half
# only so nearly.
JOINT_M = 1.6
# The squares, in map units (about 200 m), that say which roads lie near a bridge.
CELL = 20_000
# The lift (m) the game gives any bridge (`ROAD_LIFT`), and the most it can (`HALO`).
PLAIN_LIFT, MOST_LIFT = 6.4, 45.0
# The stops of the time slider that can draw these.
STOPS = (1200, 1350, 1450, 1526, 1600, 1655, 1728, 1776, 1820, 1857, 1900, 1929, 1950, 1974, 1991)
# Row ids start here, above every map id; the rest is the Wikidata number.
FIRST_ID = 1_126_000_000_000_000

DATED = """SELECT ?b ?d ?at WHERE {
 ?b wdt:%s ?d ; wdt:P625 ?at ; wdt:P31/wdt:P279* wd:Q12280 . }"""
UNDATED = """SELECT ?b ?at WHERE {
 ?b p:P2043/psn:P2043/wikibase:quantityAmount ?length ; wdt:P625 ?at ; wdt:P31/wdt:P279* wd:Q12280 .
 FILTER(?length >= %d) MINUS{?b wdt:P571 ?made} MINUS{?b wdt:P1619 ?opened} MINUS{?b wdt:P576 ?gone} }"""
DETAILS = """SELECT ?b ?name ?kind ?carries ?length ?clear ?end WHERE { VALUES ?b { %s }
 OPTIONAL{?b rdfs:label ?name FILTER(LANG(?name)="en")}
 OPTIONAL{?b wdt:P31 ?kind} OPTIONAL{?b wdt:P2505 ?carries} OPTIONAL{?b wdt:P576 ?end}
 OPTIONAL{?b p:P2043/psn:P2043/wikibase:quantityAmount ?length}
 OPTIONAL{?b p:P2793/psn:P2793/wikibase:quantityAmount ?clear} }"""
# Which of the things that bridges carry are roads or paths (Boston's Route 3), or kinds of them.
CARRIED = """SELECT DISTINCT ?c ?way WHERE { VALUES ?c { %s } VALUES ?way { wd:Q34442 wd:Q79007 wd:Q5004679 }
 ?c %s ?way . }"""
NAMES = """SELECT ?b ?name WHERE { VALUES ?b { %s } ?b rdfs:label ?name FILTER(LANG(?name)="en") }"""

# Wikidata's classes and their names there, which `_check_classes` compares: a wrong number looks
# like any other. Bridges for trains or water alone, unless they say that they carry a road or a path.
RAIL = {
    "Q1210334": "railway bridge",
    "Q39486269": "railway viaduct",
    "Q108893042": "high-speed railway bridge",
    "Q109274653": "high-speed railway viaduct",
    "Q136005637": "abandoned railway bridge",
    "Q4291972": "metro bridge",
    "Q18615527": "tram bridge",
    "Q7197275": "pipeline bridge",
    "Q1030403": "navigable aqueduct",
    "Q18870689": "aqueduct",
}
FOOT = {
    "Q1068842": "footbridge",
    "Q40531603": "railway footbridge",
    "Q131436863": "covered footbridge",
    "Q105501780": "pedestrian and bicycle bridge",
    "Q2502622": "bicycle bridge",
    "Q116281018": "rail trail bridge",
}
ROAD_KINDS = {
    "Q537127": "road bridge",
    "Q43514341": "highway bridge",
    "Q136004523": "motorway river bridge",
    "Q6636777": "road-rail bridge",
}
ROADS = {"Q34442": "road", "Q79007": "street"}
PATHS = {"Q5004679": "path"}
# Found wrong: a year of another bridge or a slip, five bridges that
# carry trains, and some that would get the road of another bridge (Oakland's Cypress Street Viaduct,
# down in 1989, two covered bridges under the Haggenbrücke, and the bridge of boats at Worms).
YEARS = {1_868_889: 1971, 1_912_236: 2001, 1_466_700: 1918, 7_431_172: 1897}
TRAINS = {5_046_667, 5_120_309, 7_148_477, 137_208_610, 137_209_390}
ELSEWHERE = {805_987, 29_651_255, 29_651_323, 42_131_774}
# Railway or tram bridges that a road shares, though Wikidata does not say so: the Huey P. Long, Galveston,
# Strawberry Mansion, Grosse Ile, Rama VI, Chulalongkorn, Nanchang and Futago bridges, Paris's Pont de
# Bercy and Pont National, the Ponts de Bezons, Wilson and de la Villeneuve, Prague's Mánes and Dvorce
# bridges, Seville's Delicias, Stockholm's Fredriksdalsbron, Kansas City's Rock Island and a street in Boston.
SHARED = {
    579_088, 5_519_420, 7_622_457, 7_976_136, 1_538_802, 16_258_271, 15_935_720, 11_430_750, 1_513_866, 2_307_685,
    3_396_868, 3_396_789, 105_942_514, 12_039_154, 12_038_733, 3_397_332, 185_341, 7_354_501, 141_604_568,
}  # fmt: skip
OWN = re.compile(r"bridge|pont|viaduct")
# A path this close to the place of a railway bridge runs over it: many carry one now that the trains are gone.
OVER_IT_M = 25
RAIL_NAME = re.compile(r"\b(rail|railway|railroad|train|metro bridge|eisenbahn\w*|s-bahn|ferroviar\w*|ferrocarril|chemin de fer|aqueduct|pipeline)\b", re.I)


def _ask(query, path):
    """Wikidata's answer to `query`, kept at `path`."""
    if not path.exists():
        for _ in range(4):
            r = requests.post(
                SPARQL, data={"query": query}, headers={"Accept": "text/csv", "User-Agent": "bridge-years/1.0"}, timeout=90
            )
            if r.ok:
                break
        r.raise_for_status()
        path.write_bytes(r.content)
    with path.open(newline="", encoding="utf-8") as rows:
        return list(csv.DictReader(rows))


def _year_of(date):
    found = re.match(r"(-?\d{1,4})", date or "")
    return int(found[1]) if found else None


def _unit(lat, lon):
    """Places on the globe, in metres from its middle."""
    a, o = np.radians(lat), np.radians(lon)
    return np.stack([np.cos(a) * np.cos(o), np.cos(a) * np.sin(o), np.sin(a)], -1) * EARTH_M


def _by_a_town(lat, lon):
    """Whether each of the places lies by one of the world's towns."""
    folder = ROOT / "data/culture/cities"
    now = json.loads((folder / "world_cities.json").read_bytes())["cities"]
    old = json.loads((folder / "cities.json").read_bytes())["cities"]
    towns = [(c[1], c[2], max(c[3])) for c in now]
    towns += [(c["lat"], c["lon"], max(p for _, p in c["pop"])) for c in old if c["pop"]]
    by = np.zeros(len(lat), bool)
    for people, reach in NEAR_CITY_M:
        tree = cKDTree(_unit(*np.array([(la, lo) for la, lo, n in towns if n >= people]).T))
        by |= tree.query(_unit(lat, lon))[0] <= reach
    return by


def _number(item):
    return int(item.rsplit("/Q", 1)[1])


def _for_trains(b):
    """Whether nothing in the kinds of bridge `b` says that it carries more than trains."""
    kinds = b["kinds"]
    return not kinds & (ROAD_KINDS.keys() | FOOT.keys()) and bool(kinds & RAIL.keys() or RAIL_NAME.search(b["name"]))


def _check_classes(cache):
    """Stop if one of the classes above is not what its name says."""
    ours = RAIL | FOOT | ROAD_KINDS | ROADS | PATHS
    items = " ".join(f"wd:{c}" for c in ours)
    theirs = {f"Q{_number(r['b'])}": r["name"] for r in _ask(NAMES % items, cache / "classes.csv")}
    if wrong := {c: theirs.get(c) for c, name in ours.items() if theirs.get(c) != name}:
        raise ValueError(f"Wikidata has other names for these classes: {wrong}")


def _sort(b, ways):
    """Say whether bridge `b` was made for trains alone, and whether only a path crosses it. `ways` has
    what of the things that bridges carry is a road or a path."""
    kinds = b["kinds"]
    carried = {way for c in b["carries"] for way in ways.get(c, ())}
    trains = _for_trains(b)
    b["rail"] = trains and not carried and b["q"] not in SHARED
    roads = kinds & ROAD_KINDS.keys() or carried & ROADS.keys()
    b["foot"] = b["rail"] or not roads and bool(kinds & FOOT.keys() or (trains and carried))


@traced
def bridges(cache):
    """Wikidata's bridges near a town: name, place, length, years and what they carry."""
    _check_classes(cache)
    found = {}
    # The day it opened counts before the day it was made.
    for prop in ("P571", "P1619"):
        for r in _ask(DATED % prop, cache / f"dated-{prop}.csv"):
            at, year = re.match(r"point\((\S+) (\S+)\)", r["at"], re.I), _year_of(r["d"])
            if at and year is not None and year < 2026:
                q = _number(r["b"])
                old = found.get(q, {})
                if old.get("by") == prop:
                    year = min(year, old["start"])
                found[q] = dict(q=q, lat=float(at[2]), lon=float(at[1]), start=year, by=prop)
    dated = [found[q] for q in sorted(found)]
    unknown = {}
    for r in _ask(UNDATED % UNDATED_M, cache / "undated.csv"):
        at, q = re.match(r"point\((\S+) (\S+)\)", r["at"], re.I), _number(r["b"])
        if at and q not in found:
            unknown[q] = dict(q=q, lat=float(at[2]), lon=float(at[1]), start=TODAY)
    undated = [unknown[q] for q in sorted(unknown)]

    def near_a_town(items):
        by = _by_a_town(*np.array([(b["lat"], b["lon"]) for b in items]).T)
        new = dict(name="", length=0.0, clear=0.0, end=None, kinds=set(), carries=set())
        return [b | copy.deepcopy(new) for b, near in zip(items, by) if near]

    dated, undated = near_a_town(dated), near_a_town(undated)
    rows = dated + undated
    found = {b["q"]: b for b in rows}

    def details(job):
        items, name = job
        return _ask(DETAILS % " ".join(f"wd:Q{b['q']}" for b in items), cache / f"{name}.csv")

    jobs = [(part[k : k + 300], f"{name}-{k}") for part, name in ((dated, "details"), (undated, "undated")) for k in range(0, len(part), 300)]
    with ThreadPoolExecutor(3) as pool:
        for part in pool.map(details, jobs):
            for r in part:
                b = found[_number(r["b"])]
                b["name"] = r["name"]
                b["kinds"] |= {r["kind"].rsplit("/", 1)[1]} if r["kind"].startswith("http") else set()
                b["carries"] |= {r["carries"].rsplit("/", 1)[1]} if r["carries"].startswith("http") else set()
                b["length"] = max(b["length"], float(r["length"] or 0))
                b["clear"] = max(b["clear"], float(r["clear"] or 0))
                b["end"] = _year_of(r["end"]) or b["end"]
    carried = sorted({c for b in rows if _for_trains(b) or b["kinds"] & FOOT.keys() for c in b["carries"]})
    ways = {}
    for k in range(0, len(carried), 300):
        items = " ".join(f"wd:{c}" for c in carried[k : k + 300])
        for name, by in (("carried", "wdt:P31/wdt:P279*"), ("carried-kinds", "wdt:P279*")):
            for r in _ask(CARRIED % (items, by), cache / f"{name}-{k}.csv"):
                ways.setdefault(f"Q{_number(r['c'])}", set()).add(f"Q{_number(r['way'])}")
    for b in rows:
        b["start"] = YEARS.get(b["q"], b["start"])
        # A few items give their year as their length.
        b["length"] = 0.0 if b["length"] and abs(b["length"] - b["start"]) <= 1 else b["length"]
        _sort(b, ways)
    return [b for b in rows if b["q"] not in TRAINS | ELSEWHERE and not 0 < b["length"] < SHORTEST_M]


def _lifts_and_width(profile, width):
    """A freeway row's highest deck and its width (`freeway.rs`), or none and the row's own."""
    if profile is None:
        return 0.0, width
    flags, heights = profile
    wide = flags & 32
    width = (8.5 if wide else 6) if flags & 16 else (15.5 if wide else 12) if flags & 8 else 8.5
    return max(heights, default=0) / 5, width


def _read_pack(path, wanted):
    """A pack's roads that touch `wanted`: id, width, surface, crossing, path, points and highest
    lift."""
    data, unpack, out = path.read_bytes(), zstandard.ZstdDecompressor().decompress, []
    count = int.from_bytes(data[4:8], "little")
    at = 8 + 4 * count
    for i in range(count):
        size = int.from_bytes(data[8 + 4 * i : 12 + 4 * i], "little")
        start, at = at, at + size
        w, s, e, n = (v // CELL for v in struct.unpack_from("<4i", data, start))
        if not any((x, y) in wanted for x in range(w, e + 1) for y in range(s, n + 1)):
            continue
        body = unpack(data[start + 32 : at])
        profiles = codec.profiles(*codec.split_profiles(body))
        for n, (way, _, _, width, surface, crossing, _, foot, points) in enumerate(codec.decode(body)):
            if crossing <= 1:
                if _touches(points, wanted):
                    lift, width = _lifts_and_width(profiles.get(n), width)
                    out.append((way, width, surface, crossing, foot, [tuple(p) for p in points], lift))
    return out


def _within(tree, bounds, more=4_000):
    """Whether a bridge lies within `more` metres of a box of the map."""
    w, s, e, n = (v * 1e-7 for v in bounds)
    middle = _unit((s + n) / 2, (w + e) / 2)
    return tree.query(middle)[0] < np.linalg.norm(_unit(n, e) - middle) + more


def _touches(points, wanted):
    return any((x // CELL, y // CELL) in wanted for x, y in points)


def _pack_roads(args):
    paths, wanted = args
    return [r for path in paths for r in _read_pack(path, wanted)]


def _tile_roads(args):
    import bake_metro_roads as metro

    cache, tiles, wanted = args
    return [
        (way, *style[:3], style[4], [tuple(p) for p in points], 0.0)
        for x, y in tiles
        for _, way, style, points in metro._lines_of_tile(cache / "tiles", x, y)
        if style[2] <= 1 and _touches(points, wanted)
    ]


def _tile_of(lon, lat):
    x = int((lon + 180) / 360 * 16384)
    y = int((1 - math.asinh(math.tan(math.radians(lat))) / math.pi) * 8192)
    return x, y


@traced
def roads_near(found, covered, cache):
    """The roads near the places `found`: those of the street packs, and those of the map tiles
    that no pack covers."""
    import bake_metro_roads as metro

    places = _unit(*np.array([(b["lat"], b["lon"]) for b in found]).T)
    tree = cKDTree(places)
    index = json.loads((ROOT / "data/roads/modern/index.json").read_bytes())
    packs = [ASSETS / f"modern-roads/{k}.rds" for k, box in enumerate(index) if _within(tree, box[:4])]
    tiles, wanted = set(), set()
    for b in found:
        reach = (min(b["length"], LONGEST_M) or UNKNOWN_REACH_M) / 2 + APPROACH_M + 200
        dlat = reach / DEGREE_M
        dlon = dlat / math.cos(math.radians(b["lat"]))
        west, south, east, north = b["lon"] - dlon, b["lat"] - dlat, b["lon"] + dlon, b["lat"] + dlat
        x0, y0 = _tile_of(west, north)
        x1, y1 = _tile_of(east, south)
        tiles |= {(x, y) for x in range(x0, x1 + 1) for y in range(y0, y1 + 1)} - covered
        x0, y0, x1, y1 = (int(v * 1e7 // CELL) for v in (west, south, east, north))
        wanted |= {(x, y) for x in range(x0, x1 + 1) for y in range(y0, y1 + 1)}
    tiles = sorted(tiles)
    metro._fetch(cache / "tiles", tiles)
    with ProcessPoolExecutor(4) as pool:
        jobs = pool.map(_pack_roads, [(packs[i::64], wanted) for i in range(64)])
        more = pool.map(_tile_roads, [(cache, tiles[i::64], wanted) for i in range(64)])
        mapped, more = ([r for part in parts for r in part] for parts in (jobs, more))
    print(f"{len(mapped)} mapped roads near them, {len(more)} in {len(tiles)} more tiles", flush=True)
    return mapped, more


def _reach(b):
    """How far from its middle a bridge's deck is followed."""
    return b["length"] / 2 * 1.15 + 40 if b["length"] else UNKNOWN_REACH_M


class Net:
    """Roads by where they lie and by where they end."""

    def __init__(self, rows):
        self.rows = rows
        self.ends = cKDTree(_unit(*(np.array([p for r in rows for p in (r[5][0], r[5][-1])])[:, ::-1] * 1e-7).T))
        spots, owner = [], []
        for i, r in enumerate(rows):
            if r[3] != 1:
                continue
            for (x0, y0), (x1, y1) in zip(r[5], r[5][1:]):
                span = math.hypot((x1 - x0) * math.cos(math.radians(y0 * 1e-7)), y1 - y0) * 1e-7 * DEGREE_M
                n = max(1, math.ceil(span / 15))
                for k in range(n + 1):
                    spots.append((y0 + (y1 - y0) * k / n, x0 + (x1 - x0) * k / n))
                    owner.append(i)
        self.decks, self.owner = cKDTree(_unit(*(np.array(spots) * 1e-7).T)), np.array(owner)

    def flat(self, lat, lon):
        """Map points to metres round a place."""
        east = DEGREE_M * math.cos(math.radians(lat))
        return lambda points: (np.asarray(points, float) * 1e-7 - (lon, lat)) * (east, DEGREE_M)

    def decks_at(self, b):
        """The rows of the bridge's decks nearest its place: one for each carriageway."""
        at = _unit(b["lat"], b["lon"])
        flat = self.flat(b["lat"], b["lon"])
        for reach in (near for near, least in NEAR_M if b["length"] >= least):
            rows = sorted(set(self.owner[self.decks.query_ball_point(at, reach + SIDE_BY_SIDE_M)].tolist()))
            if not rows:
                continue
            lines = {i: shapely.LineString(flat(self.rows[i][5])) for i in rows}
            here = shapely.Point(0, 0)
            away = {i: line.distance(here) for i, line in lines.items()}
            # A road goes before the footpath mapped beside it, on a bridge not for walkers alone.
            kind = [i for i in rows if bool(self.rows[i][4]) == b["foot"] and away[i] <= reach]
            if b.get("rail"):
                kind = [i for i in kind if away[i] <= OVER_IT_M]
            else:
                kind = kind or [i for i in rows if away[i] <= reach]
            if not kind:
                continue
            first = min(kind, key=lambda i: (away[i], i))
            if b["length"] >= VERY_LONG_M:
                # Its place can lie by a slip road halfway.
                first = max(kind, key=lambda i: (shapely.LineString(flat(self.deck(i, _reach(b), {})[0])).length, -i))
            axis = _heading(lines[first])
            beside = [
                i for i in rows
                if bool(self.rows[i][4]) == bool(self.rows[first][4])
                and away[i] <= away[first] + SIDE_BY_SIDE_M
                and lines[i].distance(lines[first]) > 2
                and abs(math.cos(_heading(lines[i]) - axis)) > 0.96
            ]  # fmt: skip
            return [first, *sorted(beside, key=lambda i: away[i])]
        return []

    def onward(self, row, tail, used, taken, decks):
        """The row that carries on straightest from `tail`, the last two points of a line."""
        a, b = (np.array(p, float) for p in tail)
        squeeze = math.cos(math.radians(b[1] * 1e-7))
        way = (b - a) * (squeeze, 1)
        best = None
        for k in self.ends.query_ball_point(_unit(b[1] * 1e-7, b[0] * 1e-7), JOINT_M):
            i, last = divmod(k, 2)
            r = self.rows[i]
            if i in used or i in taken or (r[3] == 1) < decks or bool(r[4]) != bool(row[4]):
                continue
            points = r[5][::-1] if last else r[5]
            on = (np.array(points[1], float) - points[0]) * (squeeze, 1)
            size = np.linalg.norm(way) * np.linalg.norm(on)
            turn = float(way @ on / size) if size else -1
            if turn > 0.8 and (best is None or turn > best[0]):
                best = turn, i, points
        return best and best[1:]

    def deck(self, first, reach, taken):
        """The bridge's deck through row `first`: its points, its rows, and its two approaches."""
        row = self.rows[first]
        points, used = list(row[5]), {first}
        mid = np.array(points[len(points) // 2], float)
        flat = self.flat(mid[1] * 1e-7, mid[0] * 1e-7)
        for _ in range(2):
            points.reverse()
            while np.linalg.norm(flat(points[-1])) < reach:
                more = self.onward(row, points[-2:], used, taken, True)
                if not more:
                    break
                used.add(more[0])
                points += more[1][1:]
        roads = []
        for line in (points[::-1], points):
            road, gone, seen = [line[-1]], 0.0, set(used)
            tail = line[-2:]
            while gone < APPROACH_M:
                more = self.onward(row, tail, seen, taken, False)
                if not more:
                    break
                seen.add(more[0])
                for p in more[1][1:]:
                    step = float(np.linalg.norm(flat(p) - flat(road[-1])))
                    if step == 0:
                        continue
                    if gone + step > APPROACH_M:
                        t = (APPROACH_M - gone) / step
                        p = tuple(round(a + (b - a) * t) for a, b in zip(road[-1], p))
                    road.append(p)
                    gone += step
                    if gone >= APPROACH_M:
                        break
                tail = more[1][-2:]
            if len(road) > 1:
                roads.append(road)
        return points, used, roads


def _heading(line):
    (x0, y0), (x1, y1) = line.coords[0], line.coords[-1]
    return math.atan2(y1 - y0, x1 - x0)


def _tidy(points, flat, spacing):
    """The line with its needless points gone and, where it rises, one at least every `spacing`."""
    line = shapely.LineString(flat(points)).simplify(0.4)
    kept = [_round_trip(p, points, flat) for p in line.coords]
    if spacing:
        out = [kept[0]]
        for a, b in zip(kept, kept[1:]):
            n = math.ceil(float(np.linalg.norm(flat(b) - flat(a))) / spacing)
            out += [tuple(round(p + (q - p) * k / n) for p, q in zip(a, b)) for k in range(1, n)] + [b]
        kept = out
    return kept


def _round_trip(at, points, flat):
    """The map point that `flat` put at `at`."""
    where = np.linalg.norm(flat(points) - at, axis=1)
    return tuple(int(v) for v in points[int(np.argmin(where))])


def _spans_as_far(b, deck):
    """Whether bridge `b`, whose place is by a deck, can be the one before it there. A short one by
    its end crosses something else (Argyle Street's, under the way to Sydney Harbour's bridge)."""
    if b["length"] >= deck["length"] / 2:
        return True
    line = shapely.LineString(deck["flat"](deck["points"]))
    place = shapely.Point(deck["flat"]([(b["lon"] * 1e7, b["lat"] * 1e7)])[0])
    return abs(line.project(place) - line.length / 2) <= max(line.length / 4, SAME_DECK_M / 2)


def _spans(items, covered):
    """The years a bridge stood there, by the items that say so, without the stops `covered`."""
    years = sorted((b["start"], b["end"] if b["end"] and b["end"] > b["start"] else 2027) for b in items)
    joined = []
    for lo, hi in years:
        if joined and lo <= joined[-1][1] + 5:
            joined[-1][1] = max(joined[-1][1], hi)
        else:
            joined.append([lo, hi])
    out = []
    for lo, hi in joined:
        for stop in sorted(covered):
            if lo <= stop < hi:
                if lo < stop:
                    out.append((lo, stop))
                lo = stop + 1
        if lo < hi:
            out.append((lo, hi))
    return out


@traced
def dated_decks():
    """OpenHistoricalMap's bridges: a point every 15 m of each, with its years."""
    unpack = zstandard.ZstdDecompressor().decompress
    spots, years = [], []
    for path in sorted((ASSETS / "historical-roads").glob("*.rds")):
        data = path.read_bytes()
        count = int.from_bytes(data[4:8], "little")
        at = 8 + 4 * count
        for i in range(count):
            size = int.from_bytes(data[8 + 4 * i : 12 + 4 * i], "little")
            for r in json.loads(unpack(data[at + 32 : at + size])):
                if r[5] == 1:
                    for (x0, y0), (x1, y1) in zip(r[8], r[8][1:]):
                        n = max(1, math.ceil(math.hypot(x1 - x0, y1 - y0) * 1e-7 * DEGREE_M / 15))
                        spots += [(y0 + (y1 - y0) * k / n, x0 + (x1 - x0) * k / n) for k in range(n + 1)]
                        years += [(r[1], r[2])] * (n + 1)
            at += size
    return cKDTree(_unit(*(np.array(spots) * 1e-7).T)), years


def _rise_of(b, length, lift, mapped):
    """How high (m) a deck rises: as mapped, as published, or by its length outside the map."""
    if mapped:
        rise = lift
    elif b["clear"] > PLAIN_LIFT:
        rise = b["clear"]
    else:
        rise = 15.0 if length >= 1_000 else 10.0 if length >= 400 else 0.0
    return round(min(rise, MOST_LIFT), 1) if rise > PLAIN_LIFT else 0


def _models():
    """The bridges with a model of their own: their middles, how near one a deck of the same bridge
    runs, and the years each model stands."""
    entries = json.loads((ROOT / "data/landmarks/landmarks.json").read_bytes())["entries"]
    spots, near, years = [], [], []
    for e in entries:
        if not (e["id"].startswith("crossing-") or "bridge" in e["category"].lower() or OWN.search(e["id"])):
            continue
        ends = [s["from"] for s in e["stages"][1:]] + [2027]
        spots.append(e["anchor"][:2])
        near.append(max(60, min(e["footprint"].get("rect", [0, 0])[1] / 2 + 20, 200)))
        years.append([(s["from"], end) for s, end in zip(e["stages"], ends) if s["state"] != "gone"])
    return cKDTree(_unit(*np.array(spots).T)), spots, near, years


def _without(years, gone):
    """The spans of `years` less those of `gone`."""
    for lo, hi in gone:
        years = [
            span
            for a, b in years
            for span in ((a, min(b, lo)), (max(a, hi), b))
            if span[0] < span[1]
        ]  # fmt: skip
    return years


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cache", type=Path)
    args = parser.parse_args()
    args.cache.mkdir(parents=True, exist_ok=True)
    found = bridges(args.cache)
    print(f"{len(found)} bridges near towns", flush=True)
    raw = np.fromfile(ROOT / "data/roads/modern/coverage.bin", "<u4").tolist()
    covered = {(v >> 16, v & 0xFFFF) for v in raw}
    found = [b for b in found if b["start"] < TODAY or _tile_of(b["lon"], b["lat"]) not in covered]
    rows, more = roads_near(found, covered, args.cache)
    packed = len(rows)
    net = Net(rows + more)
    (own, anchors, reaches, stands), (dated, dated_years) = _models(), dated_decks()

    # Each deck, with every bridge that says it stood there.
    decks, owner, why = [], {}, Counter()
    for b in sorted(found, key=lambda b: (-b["length"], b["q"])):
        reach = _reach(b)
        firsts = net.decks_at(b)
        if not firsts:
            why["no deck on the map"] += 1
            continue
        taken = set()
        for first in firsts:
            if first in taken:
                continue
            if first in owner:
                # From farther off it is likely another bridge.
                line = shapely.LineString(net.flat(b["lat"], b["lon"])(net.rows[first][5]))
                deck = decks[owner[first]]
                if line.distance(shapely.Point(0, 0)) <= SAME_DECK_M and _spans_as_far(b, deck):
                    deck["items"].append(b)
                continue
            points, used, roads = net.deck(first, reach, owner)
            taken |= used
            flat = net.flat(b["lat"], b["lon"])
            length = shapely.LineString(flat(points)).length
            if length < max(SHORTEST_M * 0.6, min(b["length"] * 0.35, PLENTY_M)):
                why["too little of it on the map"] += 1
                continue
            owner |= dict.fromkeys(used, len(decks))
            decks.append(dict(items=[b], points=points, used=used, roads=roads, length=length, flat=flat))

    held = {b["q"] for d in decks for b in d["items"]}
    lost = [f"Q{b['q']},{b['length']:.0f},{b['start']},{b['lat']:.4f},{b['lon']:.4f},{b['name']}" for b in found if b["q"] not in held]
    (args.cache / "lost.csv").write_text("\n".join(lost) + "\n")  # fmt: skip

    out, pieces, names = [], set(), []
    for d in decks:
        b = max(d["items"], key=lambda b: (b["end"] is None, b["length"]))
        mapped = [i for i in sorted(d["used"]) if i < packed]
        outside = len(mapped) < len(d["used"])
        first = net.rows[max(d["used"], key=lambda i: len(net.rows[i][5]))]
        middle = np.array(d["points"][len(d["points"]) // 2])[::-1] * 1e-7
        line = shapely.LineString(d["flat"](d["points"]))
        near = dated.query_ball_point(_every_15m(d["points"], line, d["flat"]), 25)
        seen = Counter(s for k in near for s in STOPS if any(dated_years[i][0] <= s < dated_years[i][1] for i in k))
        years = _spans(d["items"], {s for s, n in seen.items() if n * 2 >= len(near)})
        for i in own.query_ball_point(_unit(*middle), d["length"] + 200):
            if line.distance(shapely.Point(d["flat"]([(anchors[i][1] * 1e7, anchors[i][0] * 1e7)])[0])) < reaches[i]:
                years = _without(years, stands[i])
        years = [(lo, min(hi, 2027 if outside else 2026)) for lo, hi in years]
        years = [(lo, hi) for lo, hi in years if lo < hi]
        if not years:
            why["has its own model"] += 1
            continue
        lift = max(net.rows[i][6] for i in d["used"])
        # A deck partly in the mapped streets keeps their height, or it would have a step.
        rise = _rise_of(b, d["length"], lift, bool(mapped))
        for lo, hi in years:
            for k, (points, crossing) in enumerate([(d["points"], 1), *((r, 0) for r in d["roads"])]):
                line = _tidy(points, d["flat"], 80 if rise and crossing else 0)
                steps = [list(line[0])] + [[q[0] - p[0], q[1] - p[1]] for p, q in zip(line, line[1:])]
                row = [FIRST_ID + b["q"], lo, hi, first[1], first[2], crossing, 0, int(bool(first[4])), steps]
                out.append(row + [rise] if rise and crossing else row)
        # A deck of no known year leaves the years before it to the guess.
        pieces |= set() if years[0][0] == TODAY else {piece_key(net.rows[i][0], *net.rows[i][5][0]) for i in mapped if net.rows[i][3] == 1}
        names.append([f"Q{b['q']}", b["name"], *(round(float(v), 5) for v in middle), round(d["length"]),
                      " ".join("today" if lo == TODAY else f"{lo}-{hi if hi < 2026 else ''}" for lo, hi in years), rise,
                      "" if not outside else "outside the mapped streets"])  # fmt: skip
    out.sort(key=lambda r: (r[0], r[1], r[5] == 0, r[8]))
    keys = sorted(pieces)
    steps = [b - a for a, b in zip([0, *keys], keys)]
    table = dict(pieces=steps, rows=out)
    (OUT / "bridges.json").write_text(json.dumps(table, separators=(",", ":")).replace("],[1126", "],\n[1126") + "\n")
    with (OUT / "bridges.csv").open("w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(["wikidata", "name", "latitude", "longitude", "length_m", "years", "rise_m", "where"])
        w.writerows(sorted(names, key=lambda n: int(n[0][1:])))
    stats = defaultdict(int)
    for n in names:
        stats[n[7] or "mapped"] += 1
    print(f"{len(names)} decks {dict(stats)}, {len(out)} rows, {len(keys)} pieces; left out: {dict(why)}")


def _every_15m(points, line, flat):
    """Places along a deck, 15 m apart: `line` is `points` in metres."""
    far = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(flat(points), axis=0), axis=1))])
    at = np.linspace(0, line.length, max(2, math.ceil(line.length / 15)))
    lon, lat = (np.interp(at, far, axis) * 1e-7 for axis in np.array(points, float).T)
    return _unit(lat, lon)


if __name__ == "__main__":
    main()
