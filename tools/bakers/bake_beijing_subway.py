# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.3", "pillow==13.0.0", "pyarrow==27.0.0", "rasterio==1.5.2", "shapely==2.2.0"]
# ///
"""Bakes data/railways/beijing_subway.json: Beijing's underground stations and its lines.

`fetch CACHE` downloads the sources (about 2 minutes, 180 MB kept): the lines, their stations in
order and the years they opened from Wikidata, the tracks, streets and buildings from an Overture
Maps release (OSM's, for the most part), the ground from Copernicus GLO-30, and the signs' letters from Noto Sans SC. `bake CACHE` lays the
stations out with New York's planner (subway_plan.py) in about three minutes.
See data/README.md.
"""

import argparse
import collections
import json
import math
import sys
import urllib.parse
import urllib.request
from multiprocessing import get_context
from pathlib import Path

import numpy as np
import shapely

_HERE = str(Path(__file__).resolve().parent)
if _HERE not in sys.path:
    sys.path.insert(0, _HERE)
from bake_subway import OVERTURE, fetch_overture, read_streets, table
from subway_hall import Frame, Hall, _left, _unit
from subway_plan import Ground, plan

from timefly_bake.log import configure, traced

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "data/railways/beijing_subway.json"
BOX = 115.95, 39.62, 116.88, 40.30  # west, south, east, north
FRAME = Frame(39.93, 116.40)
PER_DEGREE = 3_600
GROUND_URL = "https://copernicus-dem-30m.s3.amazonaws.com/{0}/{0}.tif"
GROUND_TILE = "Copernicus_DSM_COG_10_N{:02d}_00_E{:03d}_00_DEM"
WIKIDATA = "https://query-next.wikidata.org/sparql"
FONT_URL = (
    "https://raw.githubusercontent.com/notofonts/noto-cjk/"
    "f8d157532fbfaeda587e826d4cd5b21a49186f7c/Sans/SubsetOTF/SC/NotoSansSC-Bold.otf"
)
# What the signs and the riders' newspapers say besides the stations' names, and how many squares a
# letter is each way.
WORDS = "地铁出入口开往方向号线内外环分钟进站苍蝇日报嗡"
LETTER = 24
# The stations open by this year; a line's later ones are left out.
LAST_YEAR = 2026
# Stations in a line's plan where only other lines stop yet, by its route.
NOT_YET = {"BJ8": {"大红门"}, "BJ18": {"西二旗", "大钟寺"}}


class Line:
    """A line: its route's id in the game, its sign, its items in Wikidata (its own first), its
    two ends (its trains go round where they are one) and how long its platforms are (m)."""

    def __init__(self, route, sign, items, ends, platform_m=120):
        self.route, self.sign, self.platform_m = route, sign, platform_m
        self.items = items.split()
        self.first, self.last = ends.split()
        self.loop = self.first == self.last


LINES = [
    Line("BJ1", "1", "Q748987", "苹果园 环球度假区"),
    Line("BJ2", "2", "Q680973", "西直门 西直门"),
    Line("BJ3", "3", "Q6553113", "东四十条 东坝北", 186),
    Line("BJ4", "4", "Q304264", "安河桥北 公益西桥"),
    Line("BJ5", "5", "Q647340", "天通苑北 宋家庄"),
    Line("BJ6", "6", "Q6553138", "金安桥 潞城", 158),
    Line("BJ7", "7", "Q6553149", "北京西 环球度假区", 158),
    Line("BJ8", "8", "Q847771", "朱辛庄 瀛海"),
    Line("BJ9", "9", "Q5929508", "国家图书馆 郭公庄"),
    Line("BJ10", "10", "Q847886", "巴沟 巴沟"),
    Line("BJ11", "11", "Q6553057", "模式口 新首钢"),
    Line("BJ12", "12", "Q26262009", "四季青桥 东坝北", 186),
    Line("BJ13", "13", "Q847744", "西直门 东直门"),
    Line("BJ14", "14", "Q6553070", "张郭庄 善各庄", 140),
    Line("BJ15", "15", "Q734917", "清华东路西口 俸伯"),
    Line("BJ16", "16", "Q6553080", "北安河 宛平城", 186),
    Line("BJ17", "17", "Q24834015", "未来科学城北 嘉会湖", 186),
    Line("BJ18", "18", "Q135581001 Q847744", "马连洼 天通苑东"),
    Line("BJ19", "19", "Q6553202", "牡丹园 新宫", 186),
    Line("BJDX", "DX", "Q5242742", "公益西桥 天宫院"),
    Line("BJCP", "CP", "Q5066697", "蓟门桥 昌平西山口"),
    Line("BJFS", "FS", "Q5433860", "东管头南 阎村东"),
    Line("BJYZ", "YZ", "Q5944471", "宋家庄 亦庄火车"),
    Line("BJAE", "AE", "Q847767", "北新桥 3号航站楼"),
    Line("BJDA", "DA", "Q19840478", "草桥 大兴机场", 186),
]
# Stations farther apart than this (m) are never in each other's way.
APART_M = 700
# How far (m) along its line a station moves whose way down is blocked, one after another.
SHIFTS_M = 0, 60, -60, 110, -110, 160, -160
# What two stairs that come down toward each other leave between them.
LANDING_M = 1.2
# The ground and the streets, for the processes that lay the stations out.
_AROUND = []
_ALIKE = math.cos(math.radians(14))


@traced
def ask(query):
    """The rows of a query to Wikidata, its items by their numbers."""
    prefixes = {"wd": "entity/", "wdt": "prop/direct/", "p": "prop/", "ps": "prop/statement/", "pq": "prop/qualifier/"}
    head = "".join(f"PREFIX {k}: <http://www.wikidata.org/{v}> " for k, v in prefixes.items())
    head += "PREFIX rdfs: <http://www.w3.org/2000/01/rdf-schema#> "
    body = urllib.parse.urlencode({"query": head + query}).encode()
    agent = {"User-Agent": "map-bake/1.0", "Accept": "application/sparql-results+json"}
    with urllib.request.urlopen(urllib.request.Request(WIKIDATA, body, agent), timeout=120) as r:
        rows = json.load(r)["results"]["bindings"]
    item = "http://www.wikidata.org/entity/"
    return [{k: v["value"].removeprefix(item) for k, v in row.items()} for row in rows]


@traced
def fetch_lines(path):
    """The stations of the lines, their places, names, neighbours and opening days."""
    lines = " ".join(f"wd:{line.items[0]}" for line in LINES)
    stations = ask(f"SELECT ?s ?c ?line WHERE {{ VALUES ?line {{{lines}}} ?s wdt:P81 ?line; wdt:P625 ?c }}")
    of = "VALUES ?s {" + " ".join(sorted({f"wd:{r['s']}" for r in stations})) + "}"
    names = 'FILTER(LANG(?l) IN ("zh-hans","zh-cn","zh","en"))'
    found = {
        "stations": stations,
        "names": ask(f"SELECT ?s ?l (LANG(?l) AS ?in) WHERE {{ {of} ?s rdfs:label ?l {names} }}"),
        "opened": ask(f"SELECT ?s ?day WHERE {{ {of} ?s wdt:P1619 ?day }}"),
        "beside": ask(f"SELECT ?s ?to ?line WHERE {{ {of} ?s p:P197 ?x . ?x ps:P197 ?to; pq:P81 ?line }}"),
        "colours": ask(f"SELECT ?line ?c WHERE {{ VALUES ?line {{{lines}}} ?line wdt:P465 ?c }}"),
    }
    path.write_text(json.dumps(found, ensure_ascii=False))


@traced
def fetch_ground(path):
    """The ground's height (m) over the city, an arc second apart."""
    import rasterio
    from rasterio.windows import from_bounds

    west, south, east, north = BOX
    heights = np.full(
        (round((north - south) * PER_DEGREE), round((east - west) * PER_DEGREE)), np.nan, "f4"
    )
    for lat in range(int(south), int(north) + 1):
        for lon in range(int(west), int(east) + 1):
            w, e = max(west, lon), min(east, lon + 1)
            s, n = max(south, lat), min(north, lat + 1)
            shape = round((n - s) * PER_DEGREE), round((e - w) * PER_DEGREE)
            with rasterio.open(GROUND_URL.format(GROUND_TILE.format(lat, lon))) as source:
                window = from_bounds(w, s, e, n, source.transform)
                part = source.read(1, window=window, out_shape=shape)
            row, column = round((north - n) * PER_DEGREE), round((w - west) * PER_DEGREE)
            heights[row : row + shape[0], column : column + shape[1]] = part
    np.save(path, heights)


@traced
def fetch(cache):
    cache.mkdir(parents=True, exist_ok=True)
    fetch_lines(cache / "lines.json")
    for kind in OVERTURE:
        fetch_overture(kind, cache / f"{kind}.parquet", BOX)
    fetch_ground(cache / "ground.npy")
    urllib.request.urlretrieve(FONT_URL, cache / "font.otf")


class Stop:
    """A station as Wikidata has it, whatever the lines that stop there."""

    def __init__(self, names, place, opened):
        self.zh = next(names[k] for k in ("zh-hans", "zh-cn", "zh") if k in names)
        self.zh = self.zh.removesuffix("站")
        self.name = names.get("en", self.zh).removesuffix(" station").removesuffix(" Station")
        self.place, self.opened = place, opened


@traced
def read_stops(found):
    names, opened = collections.defaultdict(dict), {}
    for row in found["names"]:
        names[row["s"]][row["in"]] = row["l"]
    for row in found["opened"]:
        if row["day"][:4].isdigit():
            opened[row["s"]] = min(int(row["day"][:4]), opened.get(row["s"], 9999))
    stops = {}
    for row in found["stations"]:
        lon, lat = map(float, row["c"][row["c"].index("(") + 1 : -1].split())
        stops[row["s"]] = Stop(names[row["s"]], FRAME.place(lat, lon), opened.get(row["s"], 9999))
    return stops


@traced
def way(line, stops, beside):
    """The line's open stations from one end to the other."""
    skip = NOT_YET.get(line.route, ())
    near = collections.defaultdict(set)
    for row in beside:
        a, b = row["s"], row["to"]
        if row["line"] in line.items and a in stops and b in stops:
            near[a].add(b)
            near[b].add(a)
    firsts = [s for s in sorted(near) if stops[s].zh == line.first]
    # The longest way on from the first; the item's other branches end at depots.
    best, trail = [], [[s] for s in firsts]
    while trail:
        path = trail.pop()
        here = path[-1]
        trail += [[*path, s] for s in sorted(near[here]) if s not in path]
        ends = path[0] in near[here] if line.loop else stops[here].zh == line.last
        if ends and len(path) > max(2, len(best)):
            best = path
    if not best:
        raise ValueError(f"no way along {line.route}")
    return [s for s in best if stops[s].opened <= LAST_YEAR and stops[s].zh not in skip]


@traced
def years(path, shared, stops):
    """The year each station opened on this line: where another line stops too, not before the
    nearest of the line's own (its station may have been the other's first)."""
    own = [i for i, s in enumerate(path) if s not in shared]
    out = []
    for i, s in enumerate(path):
        near = min(own, key=lambda j: (abs(j - i), stops[path[j]].opened), default=i)
        out.append(max(stops[s].opened, stops[path[near]].opened) if s in shared else stops[s].opened)
    return out


class Tracks:
    """The mapped subway tracks: which pair of them a station is on."""

    @traced
    def __init__(self, cache):
        import pyarrow.parquet as pq

        rows = pq.read_table(cache / "segment.parquet", filters=[("class", "=", "subway")])
        self.rows, self.lines = rows.to_pylist(), []
        for row in self.rows:
            self.lines.append(FRAME.metres(shapely.from_wkb(row["geometry"])))
        self.tree = shapely.STRtree(self.lines)
        whole = shapely.get_parts(shapely.line_merge(shapely.union_all(self.lines)))
        self.whole = [t for t in whole if t.geom_type == "LineString" and t.length > 60]

    def level(self, p):
        """How deep the track at `p` is mapped, 0 for one in the open."""
        here = shapely.Point(p)
        i = min(self.tree.query(here, predicate="dwithin", distance=5), key=lambda i: self.lines[i].distance(here))
        s = self.lines[i].project(here, normalized=True)

        def at(rules):
            return (r for r in rules or [] if r["between"] is None or r["between"][0] <= s <= r["between"][1])

        level = min((r["value"] for r in at(self.rows[i]["level_rules"])), default=0)
        tunnel = any("is_tunnel" in r["values"] for r in at(self.rows[i]["rail_flags"]))
        return min(level, -1) if tunnel else 0

    def pair(self, p, beside):
        """The one or two tracks at `p` that go on past the stations beside it, and how far the
        first is from `p`, with those stations' own distances added."""
        here = shapely.Point(p)
        found = []
        for track in self.whole:
            away = track.distance(here)
            if away < 120:
                on = sum(min(track.distance(shapely.Point(q)), 400) for q in beside)
                found.append((away + 0.3 * on, track))
        if not found:
            return None
        found.sort(key=lambda f: f[0])
        away, first = found[0]
        foot = shapely.Point(first.interpolate(first.project(here)))
        d = _direction(first, first.project(here))
        for _, track in found[1:]:
            along = _direction(track, track.project(foot))
            if abs(d @ along) > _ALIKE and 2.8 < track.distance(foot) < 30:
                return away, first, track
        return away, first, None

    def depth(self, p, track, half):
        """How deep the station on the track is mapped, 0 where any of it lies in the open."""
        s = track.project(shapely.Point(p))
        ends = [track.interpolate(min(max(s + k, 0), track.length)) for k in (-half, 0, half)]
        levels = [self.level(e.coords[0]) for e in ends]
        return min(levels) if max(levels) < 0 else 0


def _direction(line, s):
    a, b = (np.array(line.interpolate(v).coords[0]) for v in (max(0, s - 15), min(line.length, s + 15)))
    return _unit(b - a)


@traced
def lay_hall(p, first, second, platform_m, level, on=0):
    """A hall where the tracks pass `p`, or `on` metres on: a platform between them where they lie
    apart, else one at either side."""
    middle = min(max(first.project(shapely.Point(p)) + on, 0), first.length)
    for half in (platform_m / 2, 55, 45):
        steps = np.arange(-half, half + 0.1, 5.0)
        if middle - half < 0 or middle + half > first.length:
            # The mapped track ends: go on straight.
            d = _direction(first, middle)
            at = [np.array(first.interpolate(middle).coords[0]) + d * s for s in steps]
        else:
            at = [np.array(first.interpolate(middle + s).coords[0]) for s in steps]
        line = shapely.LineString(at)
        apart = 0.0
        if second is not None:
            other = [np.array(shapely.shortest_line(shapely.Point(q), second).coords[1]) for q in at]
            sides = [_left(_direction(line, line.project(shapely.Point(q)))) @ (o - q) for q, o in zip(at, other)]
            apart = float(np.median(sides))
        sign = 1 if apart >= 0 else -1
        if abs(apart) < 2.8:
            # Only one track is mapped, or the two run into each other.
            offsets = [(1.75, 11.75)]
        elif abs(apart) >= 5.5:
            # They bend apart where the map has them too close for a platform.
            wide = min(max(abs(apart) - 3.5, 6.0), 14.0)
            offsets = [(abs(apart) / 2 - wide / 2, abs(apart) / 2 + wide / 2)]
        else:
            offsets = [(-7.25, -1.75), (abs(apart) + 1.75, abs(apart) + 7.25)]
        platforms = []
        for low, high in offsets:
            strip = line.offset_curve(sign * (low + high) / 2).buffer((high - low) / 2, cap_style="flat")
            platforms.append(strip)
        try:
            return Hall(platforms, [], level)
        except ValueError:
            continue
    raise ValueError("no straight stretch")


def _corners(hall):
    """Where the four ways in are looked for: at the corners of the crossing over the hall."""
    low, high = hall.walls
    ends = hall.length * 0.2, hall.length * 0.8
    for s in ends:
        for t in (low - 14, high + 14):
            yield {"p": hall.at(s, t), "kind": "Stair", "exit": False, "far": True}


@traced
def read_stations(cache):
    """The underground stations of every line, and the lines with the stops of theirs."""
    found = json.loads((cache / "lines.json").read_text())
    stops, tracks = read_stops(found), Tracks(cache)
    points = collections.defaultdict(list)
    import pyarrow.parquet as pq

    mapped = pq.read_table(cache / "infrastructure.parquet", filters=[("class", "=", "subway_station")])
    for row in mapped.to_pylist():
        name = (row.get("names") or {}).get("primary") or ""
        p = FRAME.metres(shapely.from_wkb(row["geometry"])).centroid
        points[name.removesuffix("站")].append(np.array(p.coords[0]))
    colours = {row["line"]: row["c"] for row in found["colours"]}
    stations, lines, log = [], [], collections.Counter()
    ways = [way(line, stops, found["beside"]) for line in LINES]
    calls = collections.Counter(s for path in ways for s in path)
    shared = {s for s, n in calls.items() if n > 1}
    for line, path in zip(LINES, ways):
        opened = years(path, shared, stops)
        own = []
        for i, key in enumerate(path):
            stop = stops[key]
            n = len(path)
            ends = [path[k % n if line.loop else min(max(k, 0), n - 1)] for k in (i - 1, i + 1)]
            beside = [stops[k].place for k in {*ends} - {key}]
            places = [q for q in points[stop.zh] if np.hypot(*(q - stop.place)) < 700]
            fits = [(tracks.pair(q, beside), q) for q in [*places, stop.place]]
            fits = [f for f in fits if f[0]]
            if not fits:
                log["with no track"] += 1
                print("no track:", line.route, stop.zh)
                continue
            (_, first, second), p = min(fits, key=lambda f: f[0][0])
            level = tracks.depth(p, first, line.platform_m / 2)
            if level == 0:
                log["in the open"] += 1
                continue
            log["platform between" if second is not None else "one track"] += 1
            stations.append(
                {
                    "name": stop.name,
                    "zh": stop.zh,
                    "stop": f"{line.route}-{i + 1:02d}",
                    "division": "Beijing",
                    "routes": [line.route],
                    "opened": opened[i],
                    "lie": (p, first, second, line.platform_m, min(level, -2)),
                }
            )
            own.append(stations[-1]["stop"])
        colour = colours.get(line.items[0], "7C858C")
        lines.append({"route": line.route, "sign": line.sign, "colour": colour, "loop": line.loop, "stops": own})
        print(line.route, len(path), "stations,", len(own), "of them under the ground")
    print(dict(log))
    # The older station was dug first, and the newer one under it.
    stations.sort(key=lambda s: s["opened"])
    return stations, lines


@traced
def letters(names, path):
    """The signs' letters as rows of squares from the top, each row in hexadecimal digits with the
    leftmost square highest."""
    from PIL import Image, ImageDraw, ImageFont

    font, drawn = ImageFont.truetype(path, LETTER), {}
    for letter in sorted({c for c in "".join([*names, WORDS]) if ord(c) > 0x2E80}):
        tile = Image.new("L", (LETTER, LETTER))
        ImageDraw.Draw(tile).text((LETTER / 2, LETTER / 2), letter, font=font, fill=255, anchor="mm")
        inked = np.array(tile) > 145
        drawn[letter] = np.packbits(inked, axis=1).tobytes().hex()
    return drawn


@traced
def groups(stations):
    """The stations that may be in each other's way, together: those within reach of one that is
    within reach of another, and so on."""
    middles = [shapely.Point(s["lie"][0]) for s in stations]
    left, found = set(range(len(stations))), []
    tree = shapely.STRtree(middles)
    while left:
        group, new = set(), {min(left)}
        while new:
            i = new.pop()
            group.add(i)
            new |= {int(k) for k in tree.query(middles[i], predicate="dwithin", distance=APART_M)} - group
        left -= group
        found.append([stations[i] for i in sorted(group)])
    return sorted(found, key=len, reverse=True)


def _placed(station, on=0):
    """The station with its hall `on` metres along the line, and where its ways in are looked for."""
    hall = lay_hall(*station["lie"], on)
    return {**station, "halls": [hall], "entrances": list(_corners(hall))}


def _lay_out(group):
    """Lays out a group. A station whose stairs down to its platforms would run into another line's
    moves along its own, as the real ones lie beside one another."""
    tries = dict.fromkeys((s["stop"] for s in group), 0)
    best = None
    for _ in range(3 * len(SHIFTS_M)):
        laid = [_placed(s, SHIFTS_M[tries[s["stop"]]]) for s in group]
        log = plan(laid, *_AROUND, landing=LANDING_M)
        shut = [s["stop"] for s in laid if not (s["stairs"] and s["flights"])]
        if best is None or len(shut) < best[0]:
            best = len(shut), laid, log
        on = [stop for stop in shut if tries[stop] + 1 < len(SHIFTS_M)]
        if not on:
            break
        tries[on[0]] += 1
    return best[1:]


@traced
def bake(cache, out):
    stations, lines = read_stations(cache)
    ground = Ground(np.load(cache / "ground.npy"), BOX[0], BOX[3], PER_DEGREE, FRAME)
    # For the streets, where they first lie.
    anywhere = [_placed(s, on) for s in stations for on in SHIFTS_M]
    _AROUND[:] = ground, read_streets(cache, anywhere, FRAME)
    log, laid = collections.Counter(), []
    with get_context("fork").Pool() as pool:
        for group, count in pool.imap(_lay_out, groups(stations)):
            laid += group
            log += count
    order = {s["stop"]: i for i, s in enumerate(stations)}
    stations = sorted(laid, key=lambda s: order[s["stop"]])
    zh = {s["stop"]: s["zh"] for s in stations}
    rows = [{**row, "zh": zh[row["stop"]]} for row in table(stations, FRAME)]
    shut = [row["name"] for row in rows if not (row["stairs"] and row["flights"])]
    rows = [row for row in rows if row["stairs"] and row["flights"]]
    kept = {row["stop"] for row in rows}
    lines = [{**line, "stops": [s for s in line["stops"] if s in kept]} for line in lines]
    dumps = lambda row: json.dumps(row, separators=(",", ":"), ensure_ascii=False)  # noqa: E731
    parts = [f'"{k}":[\n' + ",\n".join(map(dumps, of)) + "\n]" for k, of in (("lines", lines), ("stations", rows))]
    parts.append('"letters":' + dumps(letters(zh.values(), cache / "font.otf")))
    out.write_text("{" + ",\n".join(parts) + "}\n")
    print(len(rows), "stations:", ", ".join(f"{n} {what}" for what, n in log.items()), "left out with no way in:", shut)


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=["fetch", "bake"])
    parser.add_argument("cache", type=Path)
    parser.add_argument("--out", type=Path, default=OUT)
    args = parser.parse_args()
    if args.step == "fetch":
        fetch(args.cache)
    else:
        bake(args.cache, args.out)


if __name__ == "__main__":
    configure(None)
    main()
