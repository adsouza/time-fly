# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.3", "pyarrow==27.0.0", "rasterio==1.5.2", "shapely==2.2.0"]
# ///
"""Bakes data/railways/nyc_elevated.json: New York's elevated stations, the tracks through them and
the trips of the trains.

It reads what `bake_subway.py fetch CACHE` downloaded, and data/railways/nyc_subway.json,
whose stairs stand on the same sidewalks. It takes about a minute. See data/README.md.
"""

import argparse
import collections
import json
import sys
from pathlib import Path

import numpy as np
import shapely

_HERE = str(Path(__file__).resolve().parent)
if _HERE not in sys.path:
    sys.path.insert(0, _HERE)
from bake_subway import ROOT, _numbers, _position, read_openings, read_streets
from elevated_runs import LINES, Router
from elevated_stations import halls, read_platforms
from elevated_street import Sidewalks, lay_out
from elevated_tracks import read_tracks
from subway_hall import EAST_M, NORTH_M, ORIGIN, _left, _strip, _unit

from timefly_bake.log import configure, traced

OUT = ROOT / "data/railways/nyc_elevated.json"
SUBWAY = ROOT / "data/railways/nyc_subway.json"
# How far (m) over the ground the rails run at each level of the map: the first two are one height.
RISE_M = {0: 0, 1: 8, 2: 8, 3: 14.5, 4: 22}
# Sutphin Boulevard, the first station east of the Jamaica line's ramp.
SUTPHIN = {"lat": 40.700486, "lon": -73.807969}
# Tracks are cut into pieces of at most this length (m) to be laid beside the platforms, and then
# drawn as straight as they keep within so far of those, and with points no farther apart.
PIECE_M, LOOSE_M, SPACED_M = 7.0, 0.04, 48.0
# How far (m) a track may leave the map's corners to round them.
ROUNDED_M = 2.0
# How far (m) from a track the trips take the others on its deck are: those across a platform, those
# in the middle that no train uses, and the switches.
BESIDE_M = 11.0
# A line doesn't come down to the ground for less than this (m): the map leaves a level out there.
DIP_M = 500.0
# How far (m) past the middle of a terminal's platform its tracks go on.
STAND_M = 96.0
# From how far (m) past a platform's end the tracks draw in to their places beside it.
DRAW_IN_M = 50.0
# How far off its place a track may be on the map.
ASTRAY_M = collections.defaultdict(lambda: 1.1, {"L22": 6.0})


@traced
def read_stations(cache, graph):
    """The elevated stations and their halls, and where every station of the city is."""
    rows = json.loads((cache / "stations.json").read_text())
    places = {r["gtfs_stop_id"]: _position(r, "gtfs_latitude", "gtfs_longitude") for r in rows}
    places["G06"] = _position(SUTPHIN, "lat", "lon")
    listed = {
        r["gtfs_stop_id"]: r
        for r in rows
        if r["structure"] in ("Elevated", "Viaduct") and r["line"] != "Staten Island"
    }
    # The two lines at Queensboro Plaza share its platforms.
    plaza = listed.pop("R09")
    for stop, row in listed.items():
        row["p"] = shapely.Point(places[stop])
    entrances = collections.defaultdict(list)
    for row in json.loads((cache / "entrances.json").read_text()):
        if row["entrance_type"].startswith("Stair"):
            entrances[row["station_id"]].append(_position(row, "entrance_latitude", "entrance_longitude"))
    years = read_openings(cache)
    found = {}
    for stop, of in halls(read_platforms(cache), listed, graph).items():
        row = listed[stop]
        ids = [row["station_id"], *([plaza["station_id"]] if stop == "718" else [])]
        own = [e for i in ids for e in entrances[i]]
        found[stop] = {
            "name": row["stop_name"],
            "stop": stop,
            "division": row["division"],
            "routes": row["daytime_routes"].split(),
            "opened": int(years[row["station_id"]]),
            "halls": of,
            "entrances": [e for e in own if of[0].line.distance(shapely.Point(e)) < 90],
        }
    found["718"]["routes"] += plaza["daytime_routes"].split()
    return found, places


@traced
def trips(router):
    """Every trip: (line, express, its legs). A leg is the points of its way, and the point where it
    stands at the terminal."""
    found = []

    def round_trip(line, express, there):
        back = router.way(line, False, end=there[-1])
        # As far past the middle of the platform as a train stands.
        past = router.graph.on(*there[-2:], STAND_M)
        legs = [(there + past, there[-1]), (past[::-1] + back, there[-1])]
        found.append((line, express, legs))

    for line in LINES:
        if line.start:
            for up in (False, True):
                found.append((line, False, [(router.way(line, up), None)]))
            if line.middle is not None:
                up = line.name == "Flushing"
                found.append((line, True, [(router.way(line, up, True), None)]))
            continue
        there = router.way(line, True)
        round_trip(line, False, there)
        if line.middle is not None:
            round_trip(line, True, router.way(line, True, True, there[-1]))
    return found


@traced
def _fill_dips(graph, ways):
    """Raises the short stretches on the ground between raised ones."""
    for path in (path for _, _, legs in ways for path, _ in legs):
        edges = list(zip(path, path[1:]))
        kinds = [graph.near[a][b] for a, b in edges]
        raised = [i for i, (level, under) in enumerate(kinds) if level > 0 and not under]
        for i, j in zip(raised, raised[1:]):
            dip = edges[i + 1 : j]
            long = sum(np.hypot(*(graph.points[b] - graph.points[a])) for a, b in dip)
            if long < DIP_M and not any(under for _, under in kinds[i + 1 : j]):
                for a, b in dip:
                    graph.near[a][b] = graph.near[b][a] = (1, False)


@traced
def _spare(graph, ways):
    """The other tracks on the trips' decks, and the year each came with."""
    used = {}
    for line, _, legs in ways:
        for path, _ in legs:
            for edge in zip(path, path[1:]):
                key = tuple(sorted(edge))
                used[key] = min(used.get(key, 9999), line.since)
    edges = list(used)
    tree = shapely.STRtree([shapely.LineString([graph.points[v] for v in e]) for e in edges])

    def way(edge):
        return _unit(graph.points[edge[1]] - graph.points[edge[0]])

    found = {}
    for edge, kind in [((a, b), k) for a, others in graph.near.items() for b, k in others.items() if a < b]:
        if edge in used or kind[1]:
            continue
        middle = shapely.Point((graph.points[edge[0]] + graph.points[edge[1]]) / 2)
        for i in tree.query(middle, predicate="dwithin", distance=BESIDE_M):
            other = edges[i]
            level = graph.near[other[0]][other[1]][0]
            beside = level == kind[0] or (level == 1 and kind[0] <= 0)
            if level > 0 and beside and abs(way(edge) @ way(other)) > 0.9:
                if kind[0] <= 0:
                    # Another in the same dip.
                    graph.near[edge[0]][edge[1]] = graph.near[edge[1]][edge[0]] = (1, False)
                found[edge] = min(found.get(edge, 9999), used[other])
    return found


class Laid:
    """The tracks the trips take, drawn in to the platforms and cut into lengths between switches."""

    @traced
    def __init__(self, graph, stations, ways):
        _fill_dips(graph, ways)
        self.points = list(graph.points)
        self.pieces = {}
        for line, _, legs in ways:
            for path, _ in legs:
                for a, b in zip(path, path[1:]):
                    self._cut(graph, a, b)
        self.spare = {}
        for (a, b), since in _spare(graph, ways).items():
            self._cut(graph, a, b)
            inner = self.pieces[a, b]
            self.spare |= {tuple(sorted(e)): since for e in zip(inner, inner[1:])}
        # Each cut path, up to where it goes underground at either end for good.
        self.paths = [[self._whole(graph, path) for path, _ in legs] for _, _, legs in ways]
        self.level = {}
        for (a, b), inner in self.pieces.items():
            kind = graph.near[a][b]
            for x, y in zip(inner, inner[1:]):
                self.level[x, y] = self.level[y, x] = kind
        self._round_off()
        for station in stations.values():
            for hall in station["halls"]:
                self._draw_in(station, hall)

    def _cut(self, graph, a, b):
        if (a, b) in self.pieces:
            return
        p, q = graph.points[a], graph.points[b]
        count = int(np.ceil(np.hypot(*(q - p)) / PIECE_M))
        inner = [a]
        for i in range(1, count):
            inner.append(len(self.points))
            self.points.append(p + (q - p) * i / count)
        inner.append(b)
        self.pieces[a, b] = inner
        self.pieces[b, a] = inner[::-1]

    def _whole(self, graph, path):
        under = [graph.near[a][b][1] for a, b in zip(path, path[1:])]
        first = next(i for i, u in enumerate(under) if not u)
        last = max(i for i, u in enumerate(under) if not u)
        path = path[first : last + 2]
        whole = path[:1]
        for a, b in zip(path, path[1:]):
            whole += self.pieces[a, b][1:]
        return whole, (first > 0, last + 1 < len(under))

    def _round_off(self):
        """Rounds the corners the map draws curves with."""
        near = collections.defaultdict(set)
        for a, b in self.level:
            near[a].add(b)
        points = np.array(self.points)

        def straightest(v):
            """The two ways on from a point that a train goes straight through between."""
            pairs = [(a, b) for a in near[v] for b in near[v] if a < b]
            return min(pairs, key=lambda p: _unit(points[p[0]] - points[v]) @ _unit(points[p[1]] - points[v]))

        bends = [v for v, others in near.items() if len(others) > 1]
        sides = np.array([straightest(v) for v in bends])
        mapped = points.copy()
        for _ in range(30):
            middle = points[sides].mean(1)
            moved = points[bends] + 0.5 * (middle - points[bends]) - mapped[bends]
            away = np.hypot(*moved.T)[:, None]
            points[bends] = mapped[bends] + moved * np.minimum(1, ROUNDED_M / np.maximum(away, 1e-9))
        self.points = list(points)

    def _draw_in(self, station, hall):
        stacked = len(station["halls"]) > 1
        around = hall.line.buffer(DRAW_IN_M + 25)
        used = {v for legs in self.paths for path, _ in legs for v in path}
        used |= {v for edge in self.spare for v in edge}
        ends = hall.direction(0), hall.direction(hall.length)
        first, last = (np.array(hall.line.coords[i]) for i in (0, -1))
        kinds = collections.defaultdict(set)
        for (x, _), kind in self.level.items():
            kinds[x].add(kind[0])
        ways = collections.defaultdict(list)
        for x, y in self.level:
            ways[x].append(y)
        moved = {}
        for v in used:
            p = self.points[v]
            if not around.contains(shapely.Point(p)):
                continue
            if stacked and hall.level not in kinds[v]:
                continue
            s, t = hall.place(p)
            d, base = hall.direction(s), None
            if s <= 0.01:
                s, d, base = float((p - first) @ ends[0]), ends[0], first
            elif s >= hall.length - 0.01:
                s, d, base = hall.length + float((p - last) @ ends[1]), ends[1], last
            if base is not None:
                t = float((p - base) @ _left(d))
            # A track that only crosses the station's isn't one of its own.
            if all(abs((self.points[y] - p) @ d) < 0.93 * np.hypot(*(self.points[y] - p)) for y in ways[v]):
                continue
            track = min(hall.tracks, key=lambda k: abs(k - t))
            past = max(-s, s - hall.length, 0) / DRAW_IN_M
            if past < 1 and abs(track - t) < ASTRAY_M[station["stop"]] + 2 * past:
                share = 0.5 + 0.5 * np.cos(np.pi * past)
                moved[v] = p + _left(d) * (track - t) * share
        for v, p in moved.items():
            self.points[v] = p

    @traced
    def lengths(self, ways):
        """The lengths of track between switches, and each trip's way over them."""
        near = collections.defaultdict(set)
        since = {}
        stops = set()
        for (line, _, _), legs in zip(ways, self.paths):
            for path, _ in legs:
                stops |= {path[0], path[-1]}
                for a, b in zip(path, path[1:]):
                    near[a].add(b)
                    near[b].add(a)
                    key = min(a, b), max(a, b)
                    since[key] = min(since.get(key, 9999), line.since)
        for (a, b), year in self.spare.items():
            near[a].add(b)
            near[b].add(a)
            since[a, b] = year

        def kind(a, b):
            return *self.level[a, b], since[min(a, b), max(a, b)]

        ends = {
            v
            for v, others in near.items()
            if len(others) != 2 or v in stops or len({kind(v, o) for o in others}) > 1
        }
        lengths, known, runs = [], {}, []

        def number(path):
            """The number of the length of track over these points, below 0 the other way."""
            key = path[0], path[1]
            if key not in known:
                known[key] = len(lengths) + 1
                known[path[-1], path[-2]] = -known[key]
                lengths.append((*kind(*key), _straighten([self.points[v] for v in path])))
            return known[key]

        for legs in self.paths:
            run = []
            for path, _ in legs:
                marks = [i for i, v in enumerate(path) if v in ends]
                run.append([number(path[i : j + 1]) for i, j in zip(marks, marks[1:])])
            runs.append(run)
        for a in {v for edge in self.spare for v in edge} & ends:
            for b in near[a]:
                if tuple(sorted((a, b))) in self.spare:
                    path = [a, b]
                    while path[-1] not in ends:
                        path.append(next(v for v in near[path[-1]] if v != path[-2]))
                    number(path)
        return lengths, runs


def _straighten(points):
    """A track in as few points as follow it, none too far from the next."""
    line = shapely.LineString(points).simplify(LOOSE_M)
    return np.array(shapely.segmentize(line, SPACED_M).coords)


def _calls(router, stations, path, way, stand, points):
    """The stations a trip's leg calls at: each with its hall and track, how far along the way it
    is, and which side the platform is on, to the left (1) or the right (-1) of a train. A terminal
    that isn't one of the stations is no station's."""
    found = []
    for v in path:
        if v == stand and v not in router.back:
            found.append([round(way.project(shapely.Point(points[v])), 1), None, 0, 0, 0])
        if v not in router.back:
            continue
        stop, number, track = router.back[v]
        hall = stations[stop]["halls"][number]
        at = way.project(shapely.Point(hall.at(hall.length / 2, hall.tracks[track])))
        p, q = (np.array(way.interpolate(v).coords[0]) for v in (max(at - 1, 0), at + 1))
        on = 1 if (q - p) @ hall.direction(hall.length / 2) > 0 else -1
        sides = [k for k in (-1, 1) if hall.beside(hall.tracks[track], k * on)]
        if sides:
            found.append([round(at, 1), stop, number, track, sides[0]])
    return found


@traced
def table(router, stations, lengths, runs, ways, laid):
    """What the game reads: `timefly_core::transport::elevated::Table`."""
    order = {stop: i for i, stop in enumerate(sorted(stations))}
    tracks = []
    for level, under, since, points in lengths:
        cm = np.round(points * 100).astype(int)
        flat = np.r_[cm[:1], np.diff(cm, axis=0)].ravel().tolist()
        row = {"rise": RISE_M[max(level, 0)], "since": since, "at": flat}
        if under:
            row["under"] = True
        tracks.append(row)
    rows = []
    for (line, express, made), run, paths in zip(ways, runs, laid.paths):
        legs = []
        for signed, (path, ends), (_, stand) in zip(run, paths, made):
            points = []
            for i in signed:
                part = lengths[abs(i) - 1][3]
                points += list(part if i > 0 else part[::-1])[1 if points else 0 :]
            calls = _calls(router, stations, path, shapely.LineString(points), stand, laid.points)
            legs.append(
                {
                    "tracks": signed,
                    "calls": [[at, order.get(stop), hall, track, side] for at, stop, hall, track, side in calls],
                    "tunnels": list(ends),
                }
            )
        row = {"line": line.name, "division": line.division, "routes": line.routes, "since": line.since, "legs": legs}
        if express:
            row["express"] = True
        if line.ind:
            row["ind"] = line.ind
        rows.append(row)
    since = {}
    for row in rows:
        for call in (c for leg in row["legs"] for c in leg["calls"]):
            since[call[1]] = min(since.get(call[1], 9999), row["since"])
    places = []
    for i, stop in enumerate(order):
        s = stations[stop]
        first = s["halls"][0]
        anchor = np.round(first.line.interpolate(0.5, normalized=True).coords[0], 1)
        places.append(
            {
                "name": s["name"],
                "stop": stop,
                "division": s["division"],
                "routes": s["routes"],
                "opened": max(s["opened"], since[i]),
                "at": _numbers([anchor[1] / NORTH_M + ORIGIN[0], anchor[0] / EAST_M + ORIGIN[1]], 7),
                "halls": [
                    {
                        "axis": [_numbers(p - anchor) for p in h.points],
                        "walls": _numbers(h.walls),
                        "platforms": [_numbers(p) for p in h.platforms],
                        "tracks": _numbers(h.tracks),
                    }
                    for h in s["halls"]
                ],
                "rooms": [_numbers(r) for r in s["rooms"]],
                "stairs": [
                    {"at": _numbers(t["foot"] - anchor), "dir": _numbers(t["d"], 4)} for t in s["stairs"]
                ],
                "flights": [
                    {"at": _numbers(f["at"]), "way": f["way"], "platform": f["platform"]} for f in s["flights"]
                ],
            }
        )
    return {"stations": places, "tracks": tracks, "trips": rows}


@traced
def bake(cache, out):
    graph = read_tracks(cache)
    stations, places = read_stations(cache, graph)
    router = Router(graph, {k: s["halls"] for k, s in stations.items()}, places)
    ways = trips(router)
    laid = Laid(graph, stations, ways)
    lengths, runs = laid.lengths(ways)
    taken = []
    for row in json.loads(SUBWAY.read_text()):
        at = _position({"lat": row["at"][0], "lon": row["at"][1]}, "lat", "lon")
        for stair in row["stairs"]:
            taken.append(_strip(at + stair["at"], stair["dir"], -1.4, 5.4, 1.5))
    holders = [{"entrances": [{"p": e} for e in s["entrances"]]} for s in stations.values()]
    sidewalks = Sidewalks(read_streets(cache, holders), taken)
    for station in stations.values():
        lay_out(station, sidewalks)
    rows = table(router, stations, lengths, runs, ways, laid)
    parts = [
        f'"{name}":[\n' + ",\n".join(json.dumps(r, separators=(",", ":")) for r in rows[name]) + "\n]"
        for name in rows
    ]
    out.write_text("{" + ",\n".join(parts) + "}\n")
    print(
        f"{len(stations)} stations, {sum(len(s['stairs']) for s in stations.values())} stairs"
        f", {len(lengths)} lengths of track, {len(ways)} trips"
    )


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cache", type=Path)
    parser.add_argument("--out", type=Path, default=OUT)
    args = parser.parse_args()
    bake(args.cache, args.out)


if __name__ == "__main__":
    configure(None)
    main()
