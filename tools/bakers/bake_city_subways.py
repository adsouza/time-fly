# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.3", "pillow==13.0.0", "pyarrow==27.0.0", "rasterio==1.5.2", "shapely==2.2.0"]
# ///
"""Bakes the subways of the cities of city_subways.py: their underground stations and lines.

`CITY fetch CACHE` downloads the sources (about 2 minutes, 180 MB kept): the lines, their stations
in order and the years they opened from Wikidata, the tracks, streets and buildings from an Overture
Maps release (OSM's, for the most part), the ground from Copernicus GLO-30, and for signs in Chinese
or Korean their letters from Noto Sans. `CITY bake CACHE` lays the stations out with New York's planner
(subway_plan.py) in about three minutes. See data/README.md.
"""

import argparse
import collections
import json
import math
import re
import sys
import urllib.parse
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from multiprocessing import get_context
from pathlib import Path

import numpy as np
import shapely

_HERE = str(Path(__file__).resolve().parent)
if _HERE not in sys.path:
    sys.path.insert(0, _HERE)
from bake_subway import OVERTURE, fetch_overture, read_streets, table
from city_subways import CITIES, LAST_YEAR
from subway_hall import Hall, _left, _unit
from subway_plan import SLOPE, Ground, plan

from timefly_bake.log import configure, traced

ROOT = Path(__file__).resolve().parents[2]
PER_DEGREE = 3_600
GROUND_URL = "https://copernicus-dem-30m.s3.amazonaws.com/{0}/{0}.tif"
GROUND_TILE = "Copernicus_DSM_COG_10_N{:02d}_00_E{:03d}_00_DEM"
WIKIDATA = "https://query-next.wikidata.org/sparql"
FONT_URL = (
    "https://raw.githubusercontent.com/notofonts/noto-cjk/"
    "f8d157532fbfaeda587e826d4cd5b21a49186f7c/Sans/SubsetOTF/{0}/NotoSans{0}-Bold.otf"
)
# How many squares a letter is each way.
LETTER = 24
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
def fetch_lines(path, city):
    """The stations of the lines, their places, names, neighbours and opening days."""
    lines = " ".join(f"wd:{item}" for line in city.lines for item in line.items)
    stations = ask(f"SELECT ?s ?c ?line WHERE {{ VALUES ?line {{{lines}}} ?s wdt:P81 ?line; wdt:P625 ?c }}")
    of = "VALUES ?s {" + " ".join(sorted({f"wd:{r['s']}" for r in stations})) + "}"
    tongues = ",".join(f'"{k}"' for k in (*city.signs, city.latin) if k)
    names = f"FILTER(LANG(?l) IN ({tongues}))"
    found = {
        "stations": stations,
        "names": ask(f"SELECT ?s ?l (LANG(?l) AS ?in) WHERE {{ {of} ?s rdfs:label ?l {names} }}"),
        "opened": ask(f"SELECT ?s ?day WHERE {{ {of} ?s wdt:P1619 ?day }}"),
        "beside": ask(f"SELECT ?s ?to ?line WHERE {{ {of} ?s p:P197 ?x . ?x ps:P197 ?to; pq:P81 ?line }}"),
        # Those with an entrance that is a listed monument in France's register.
        "listed": ask(f'SELECT ?s WHERE {{ {of} ?s wdt:P380 ?m FILTER(STRSTARTS(?m,"PA")) }}'),
        "colours": ask(f"SELECT ?line ?c WHERE {{ VALUES ?line {{{lines}}} ?line wdt:P465 ?c }}"),
    }
    path.write_text(json.dumps(found, ensure_ascii=False))


@traced
def fetch_ground(path, city):
    """The ground's height (m) over the city, an arc second apart."""
    import rasterio
    from rasterio.windows import from_bounds

    west, south, east, north = city.box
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
def fetch(cache, city):
    cache.mkdir(parents=True, exist_ok=True)
    jobs = [lambda: fetch_lines(cache / "lines.json", city), lambda: fetch_ground(cache / "ground.npy", city)]
    jobs += [lambda k=k: fetch_overture(k, cache / f"{k}.parquet", city.box) for k in OVERTURE]
    if city.words:
        jobs.append(lambda: urllib.request.urlretrieve(FONT_URL.format(city.font), cache / "font.otf"))
    with ThreadPoolExecutor(len(jobs)) as pool:
        for job in [pool.submit(job) for job in jobs]:
            job.result()


class Stop:
    """A station as Wikidata has it, whatever the lines that stop there."""

    def __init__(self, names, place, opened, city):
        self.sign = next((names[k] for k in city.signs if k in names), "").removesuffix("站").removesuffix("역")
        # "Gangnam station", "Express Bus Terminal Station, Seoul", "Seongnam Station (Gyeonggi)".
        self.name = re.sub(r" [Ss]tation(, \w+| \(\w+\))?$", "", names.get(city.latin, self.sign)).replace("–", "-")
        self.sign, self.name = city.named.get(self.sign, (self.sign, self.name))
        # The years it opened on one line after another.
        self.place, self.opened = place, sorted(opened)

    @property
    def first(self):
        return self.opened[0] if self.opened else 9999


@traced
def read_stops(found, city):
    names, opened = collections.defaultdict(dict), collections.defaultdict(set)
    for row in found["names"]:
        names[row["s"]][row["in"]] = row["l"]
    for row in found["opened"]:
        if row["day"][:4].isdigit():
            opened[row["s"]].add(int(row["day"][:4]))
    stops = {}
    for row in found["stations"]:
        lon, lat = map(float, row["c"][row["c"].index("(") + 1 : -1].split())
        stops[row["s"]] = Stop(names[row["s"]], city.frame.place(lat, lon), opened[row["s"]], city)
    return stops


@traced
def way(line, stops, beside, skip=()):
    """The line's open stations from one end to the other."""
    is_open = lambda s: stops[s].first <= LAST_YEAR and stops[s].sign not in skip  # noqa: E731
    if line.order:
        by_sign = collections.defaultdict(list)
        for key, stop in stops.items():
            by_sign[stop.sign].append(key)
        best = []
        for sign in line.order.split():
            if not by_sign[sign]:
                raise ValueError(f"no {sign} on {line.route}")
            here = stops[best[-1]].place if best else stops[by_sign[sign][0]].place
            best.append(min(by_sign[sign], key=lambda k: np.hypot(*(stops[k].place - here))))
        return list(filter(is_open, best))
    near = collections.defaultdict(set)
    for row in beside:
        a, b = row["s"], row["to"]
        if row["line"] in line.items and a in stops and b in stops:
            near[a].add(b)
            near[b].add(a)
    firsts = [s for s in sorted(near) if stops[s].sign == line.ends[0]]
    # The longest way on from the first; the item's other branches end at depots.
    best, trail = [], [[s] for s in firsts]
    while trail:
        path = trail.pop()
        here = path[-1]
        trail += [[*path, s] for s in sorted(near[here]) if s not in path]
        ends = path[0] in near[here] if line.loop else stops[here].sign == line.ends[1]
        on = not line.via or line.via in (stops[s].sign for s in path)
        if ends and on and len(path) > max(2, len(best)):
            best = path
    if not best:
        raise ValueError(f"no way along {line.route}")
    return list(filter(is_open, best))


@traced
def years(path, shared, stops, known=()):
    """The year each station opened on this line, by its name where that is `known`: where another
    line stops too, the first of the station's years that is not before the nearest of the line's
    own (it may have been the other's first)."""
    own = [i for i, s in enumerate(path) if s not in shared]
    out = []
    for i, s in enumerate(path):
        near = min(own, key=lambda j: (abs(j - i), stops[path[j]].first), default=i)
        since = max(stops[s].first, stops[path[near]].first) if s in shared else stops[s].first
        since = next((y for y in stops[s].opened if y >= since), since)
        out.append(known[stops[s].sign] if stops[s].sign in known else since)
    return out


class Tracks:
    """The mapped subway tracks: which pair of them a station is on."""

    @traced
    def __init__(self, cache, city, kinds=("subway",)):
        import pyarrow.parquet as pq

        rows = pq.read_table(cache / "segment.parquet", filters=[("class", "in", kinds)])
        self.rows, self.lines = rows.to_pylist(), []
        for row in self.rows:
            self.lines.append(city.frame.metres(shapely.from_wkb(row["geometry"])))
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
def lay_hall(p, first, second, platform_m, level, on=0, sides_m=0):
    """A hall where the tracks pass `p`, or `on` metres on: a platform between them where they lie
    apart, else one at either side. `sides_m` is how wide those are where a city's halls have them
    also where only one track is mapped."""
    middle = min(max(first.project(shapely.Point(p)) + on, 0), first.length)
    whole = platform_m / 2
    for half in (whole, min(whole * 0.92, 55), min(whole * 0.85, 45)):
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
        side = sides_m or 5.5
        if sides_m and abs(apart) < 5.5:
            apart = max(abs(apart), 3.0) * sign
        if abs(apart) < 2.8:
            # Only one track is mapped, or the two run into each other.
            offsets = [(1.75, 11.75)]
        elif abs(apart) >= 5.5:
            # They bend apart where the map has them too close for a platform.
            wide = min(max(abs(apart) - 3.5, 6.0), 14.0)
            offsets = [(abs(apart) / 2 - wide / 2, abs(apart) / 2 + wide / 2)]
        else:
            offsets = [(-1.75 - side, -1.75), (abs(apart) + 1.75, abs(apart) + 1.75 + side)]
        platforms = []
        for low, high in offsets:
            strip = line.offset_curve(sign * (low + high) / 2).buffer((high - low) / 2, cap_style="flat")
            platforms.append(strip)
        try:
            hall = Hall(platforms, [], level)
            # On a bend a gap for two tracks can look as wide as New York's for three.
            hall.tracks = [hall.tracks[0], hall.tracks[-1]]
            return hall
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
def read_stations(cache, city):
    """The underground stations of every line, and the lines with the stops of theirs."""
    found = json.loads((cache / "lines.json").read_text())
    stops = read_stops(found, city)
    mapped = {kinds: Tracks(cache, city, kinds.split()) for kinds in {line.tracks for line in city.lines}}
    listed = {row["s"] for row in found.get("listed", ())}
    points = collections.defaultdict(list)
    import pyarrow.parquet as pq

    named = pq.read_table(cache / "infrastructure.parquet", filters=[("class", "=", "subway_station")])
    for row in named.to_pylist():
        name = (row.get("names") or {}).get("primary") or ""
        p = city.frame.metres(shapely.from_wkb(row["geometry"])).centroid
        points[name.removesuffix("站").removesuffix("역")].append(np.array(p.coords[0]))
    colours = {row["line"]: row["c"] for row in found["colours"]}
    stations, lines, log, trunk = [], [], collections.Counter(), {}
    everywhere = city.skip.get("*", set())
    ways = [way(ln, stops, found["beside"], everywhere | city.skip.get(ln.route, set())) for ln in city.lines]
    calls = collections.Counter(s for ln, path in zip(city.lines, ways) if not ln.branch_of for s in path)
    shared = {s for s, n in calls.items() if n > 1}
    for line, path in zip(city.lines, ways):
        older = {s for s in path if stops[s].first < line.since}
        opened = years(path, shared | older, stops, city.opened.get(line.route, ()))
        own, tracks = [], mapped[line.tracks]
        for i, key in enumerate(path):
            stop = stops[key]
            if station := trunk.get((line.branch_of, key)):
                station["routes"].append(line.route)
                own.append(station["stop"])
                continue
            n = len(path)
            ends = [path[k % n if line.loop else min(max(k, 0), n - 1)] for k in (i - 1, i + 1)]
            beside = [stops[k].place for k in {*ends} - {key}]
            places = [q for q in points[stop.sign] if np.hypot(*(q - stop.place)) < 700]
            fits = [(tracks.pair(q, beside), q) for q in [*places, stop.place]]
            fits = [f for f in fits if f[0]]
            if not fits:
                log["with no track"] += 1
                print("no track:", line.route, stop.sign)
                continue
            (_, first, second), p = min(fits, key=lambda f: f[0][0])
            platform_m = line.platform_m or city.platform_m
            level = tracks.depth(p, first, platform_m / 2)
            if level == 0:
                log["in the open"] += 1
                continue
            log["platform between" if second is not None else "one track"] += 1
            stations.append(
                {
                    "name": stop.name,
                    "sign": stop.sign,
                    "stop": f"{line.route}-{i + 1:02d}",
                    "division": city.division,
                    "routes": [line.route],
                    "opened": opened[i],
                    "lie": (p, first, second, platform_m, min(level, -2)),
                    "sides_m": city.sides_m,
                    "listed": key in listed,
                }
            )
            trunk[line.route, key] = stations[-1]
            own.append(stations[-1]["stop"])
        colour = colours.get(line.items[0], "7C858C")
        lines.append({"route": line.route, "sign": line.sign, "colour": colour, "loop": line.loop, "stops": own})
        print(line.route, len(path), "stations,", len(own), "of them under the ground")
    print(dict(log))
    # No train runs on what is nearly all in the open.
    short = {line["route"] for line in lines if len(line["stops"]) < 3}
    lines = [line for line in lines if line["route"] not in short]
    for station in stations:
        station["routes"] = [route for route in station["routes"] if route not in short]
    stations = [station for station in stations if station["routes"]]
    # The older station was dug first, and the newer one under it.
    stations.sort(key=lambda s: s["opened"])
    return stations, lines


@traced
def letters(names, words, path):
    """The signs' letters as rows of squares from the top, each row in hexadecimal digits with the
    leftmost square highest."""
    from PIL import Image, ImageDraw, ImageFont

    font, drawn = ImageFont.truetype(path, LETTER), {}
    for letter in sorted({c for c in "".join([*names, words]) if ord(c) > 0x2E80}):
        tile = Image.new("L", (LETTER, LETTER))
        ImageDraw.Draw(tile).text((LETTER / 2, LETTER / 2), letter, font=font, fill=255, anchor="mm")
        inked = np.array(tile) > 145
        drawn[letter] = np.packbits(inked, axis=1).tobytes().hex()
    return drawn


@traced
def groups(stations, apart_m=700):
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
            new |= {int(k) for k in tree.query(middles[i], predicate="dwithin", distance=apart_m)} - group
        left -= group
        found.append([stations[i] for i in sorted(group)])
    return sorted(found, key=len, reverse=True)


def _placed(station, on=0):
    """The station with its hall `on` metres along the line, and where its ways in are looked for."""
    hall = lay_hall(*station["lie"], on, station["sides_m"])
    return {**station, "halls": [hall], "entrances": list(_corners(hall))}


def _lacks(station):
    """How much keeps people from its trains: 1000 with no way in, else its platforms with no
    stair down to them."""
    if not (station["stairs"] and station["flights"]):
        return 1000
    hall = station["halls"][0]
    to = [hall.place(f["top"] + f["d"] * f["drop"] / SLOPE)[1] for f in station["flights"]]
    return sum(not any(low < t < high for t in to) for low, high in hall.platforms)


def _lay_out(group):
    """Lays out a group. A station whose stairs down to its platforms would run into another line's
    moves along its own, as the real ones lie beside one another."""
    tries = dict.fromkeys((s["stop"] for s in group), 0)
    best = None
    for _ in range(3 * len(SHIFTS_M)):
        laid = [_placed(s, SHIFTS_M[tries[s["stop"]]]) for s in group]
        log = plan(laid, *_AROUND, landing=LANDING_M)
        lacks = {s["stop"]: _lacks(s) for s in laid}
        if best is None or sum(lacks.values()) < best[0]:
            best = sum(lacks.values()), laid, log
        on = [stop for stop, lacking in lacks.items() if lacking and tries[stop] + 1 < len(SHIFTS_M)]
        if not on:
            break
        tries[on[0]] += 1
    return best[1:]


def _bared(heights):
    """The ground without what stands on it: the lowest within 60 m, evened out."""

    def near(of, how):
        wide = np.lib.stride_tricks.sliding_window_view(np.pad(of, 2, mode="edge"), (5, 5))
        return how(wide, axis=(2, 3))

    return near(near(heights, np.min), np.mean)


def _also(station, city):
    """What a station's row has besides what New York's have."""
    also = {}
    if station["sign"] != station["name"]:
        also["zh"] = station["sign"]
    if station["name"] in city.was:
        year, name, *sign = city.was[station["name"]]
        also["was"] = [year, name]
        if sign:
            also["was_zh"] = sign[0]
    if station["listed"]:
        also["listed"] = True
    return also


def _grounds(rows):
    """The ground each stair takes with the step before it, west to east: the shape, and the place of
    its station and of itself in the lists."""
    found, wide = [], math.cos(math.radians(rows[0]["at"][0]))
    for i, row in enumerate(rows):
        lat, lon = row["at"]
        home = np.array([lon * wide, lat]) * 111_195
        for k, stair in enumerate(row["stairs"]):
            d = np.array(stair["dir"])
            line = shapely.LineString([home + stair["at"] - d * 1.8, home + stair["at"] + d * 5.2])
            found.append((line.buffer(1.5, cap_style="flat"), i, k))
    return sorted(found, key=lambda f: f[0].bounds[0])


@traced
def part_stairs(rows):
    """Takes away the stairs that stand in another station's, where two lines' lie on one another:
    those of the station with the most. How many."""
    gone, found = set(), _grounds(rows)
    left = [len(row["stairs"]) for row in rows]
    for n, (shape, i, k) in enumerate(found):
        for other, j, m in found[n + 1 :]:
            if other.bounds[0] > shape.bounds[2]:
                break
            if i == j or {(i, k), (j, m)} & gone or not shape.intersects(other):
                continue
            out = (i, k) if left[i] > left[j] else (j, m)
            if left[out[0]] > 1:
                gone.add(out)
                left[out[0]] -= 1
    for i, row in enumerate(rows):
        row["stairs"] = [stair for k, stair in enumerate(row["stairs"]) if (i, k) not in gone]
    return len(gone)


@traced
def bake(cache, out, city):
    stations, lines = read_stations(cache, city)
    west, _, _, north = city.box
    heights = np.load(cache / "ground.npy")
    ground = Ground(_bared(heights) if city.bare else heights, west, north, PER_DEGREE, city.frame)
    # For the streets, where they first lie.
    anywhere = [_placed(s, on) for s in stations for on in SHIFTS_M]
    _AROUND[:] = ground, read_streets(cache, anywhere, city.frame)
    log, laid = collections.Counter(), []
    with get_context("fork").Pool() as pool:
        for group, count in pool.imap(_lay_out, groups(stations, city.apart_m)):
            laid += group
            log += count
    order = {s["stop"]: i for i, s in enumerate(stations)}
    stations = sorted(laid, key=lambda s: order[s["stop"]])
    also = {s["stop"]: _also(s, city) for s in stations}
    rows = [{**row, **also[row["stop"]]} for row in table(stations, city.frame)]
    shut = [row["name"] for row in rows if not (row["stairs"] and row["flights"])]
    rows = [row for row in rows if row["stairs"] and row["flights"]]
    log["stairs in another station's taken away"] = part_stairs(rows)
    kept = {row["stop"] for row in rows}
    lines = [{**line, "stops": [s for s in line["stops"] if s in kept]} for line in lines]
    dumps = lambda row: json.dumps(row, separators=(",", ":"), ensure_ascii=False)  # noqa: E731
    parts = [f'"{k}":[\n' + ",\n".join(map(dumps, of)) + "\n]" for k, of in (("lines", lines), ("stations", rows))]
    if city.words:
        names = [s["sign"] for s in stations] + [name for was in city.was.values() for name in was[2:]]
        parts.append('"letters":' + dumps(letters(names, city.words, cache / "font.otf")))
    out.write_text("{" + ",\n".join(parts) + "}\n")
    print(len(rows), "stations:", ", ".join(f"{n} {what}" for what, n in log.items()), "left out with no way in:", shut)


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("city", choices=CITIES)
    parser.add_argument("step", choices=["fetch", "bake"])
    parser.add_argument("cache", type=Path)
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    city = CITIES[args.city]
    if args.step == "fetch":
        fetch(args.cache, city)
    else:
        bake(args.cache, args.out or ROOT / "data/railways" / city.table, city)


if __name__ == "__main__":
    configure(None)
    main()
