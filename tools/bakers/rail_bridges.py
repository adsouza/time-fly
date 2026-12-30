# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.3", "shapely==2.2.0"]
# ///
"""Lay today's railway over a bridge from the year the bridge opened.

OpenHistoricalMap dates the tracks of the past, and has none over about half the bridges that
stood at a time. A railway bridge of a known year is proof of a line there. So wherever a bridge
stood without a dated track and today's map has one over it, today's line stands on the bridge
from its opening year on, and on some way to either side: up to `REACH_M`, or to where a dated
track takes over.

Coordinates are whole hundred-thousandths of a degree, as in the tiles, and distances metres.

The bridges come from Wikidata. Run this script to fetch them again.
"""

import csv
import json
import re
import urllib.parse
import urllib.request
from pathlib import Path

import numpy as np
import shapely

# This also puts timefly_bake on the path.
from rail_joins import CLASS, CORNER, START, UNIT_M, WORD, U, V, X, Y
from timefly_bake.log import traced

DATA = Path(__file__).resolve().parents[2] / "data"
BRIDGES = DATA / "railways/bridges.csv"
# Dated tracks that the game itself adds on landmark bridges.
ROUTES = DATA / "landmarks/sites/bridge_routes/rail.json"
SPARQL = "https://query-next.wikidata.org/sparql"
# Wikidata's classes of bridges with a track, and their names there: a wrong number looks like any other.
KINDS = {
    "Q1210334": "railway bridge",
    "Q39486269": "railway viaduct",
    "Q108893042": "high-speed railway bridge",
    "Q109274653": "high-speed railway viaduct",
    "Q4291972": "metro bridge",
    "Q6636777": "road-rail bridge",
}
# The first railways. An older bridge got its track later.
EARLIEST = 1825
# How far the line runs on to each side of a bridge.
REACH_M = 10_000
# How far today's track may lie from Wikidata's point: its middle is rarely exact, least of all on
# a long bridge.
NEAR_M, PER_LENGTH, FARTHEST_M = 60, 0.25, 500
# A dated track this close along today's is the same line, drawn from another map.
SAME_LINE_M, ALONG = 60, 0.8
# Shorter gaps in time are differences between sources.
LEAST_YEARS = 3
# What still stands has no end year here, as in OpenHistoricalMap's own tracks.
STANDS = 9999
PRESENT = 2026
# Traffic classes (bake_railways._traffic): high-speed lines, Japan's apart, and what an older line
# at their place was.
FAST, SINCE, ORDINARY = (2, 5), 1964, 1


@traced
def read(path=BRIDGES):
    """Each bridge's place, length and opening year."""
    with path.open(newline="", encoding="utf-8") as rows:
        return [
            (
                round(float(r["longitude"]) * 1e5),
                round(float(r["latitude"]) * 1e5),
                float(r["length_m"] or 0),
                int(r["opened"]),
            )
            for r in csv.DictReader(rows)
        ]


@traced
def routes(path=ROUTES):
    """The game's own tracks over landmark bridges, as edges."""
    rows = []
    for route in json.loads(path.read_text()):
        tile, slot = divmod(route["cell"], 2500)
        col, row = tile % 72 * 50 + slot % 50, tile // 72 * 50 + slot // 50
        corner = np.array([col - 1800, row - 900] * 2) * 10_000
        if not route["tram"]:
            rows += [
                [*(corner + e), route["start"], route["end"], 0] for e in route["edges"]
            ]
    return np.array(rows)


def _without(span, taken):
    """The longest part of the years `span` that none of the spans `taken` has, or None."""
    start, end = span
    free = []
    for a, b in sorted(taken):
        if a > start:
            free.append((start, min(a, end)))
        start = max(start, b)
        if start >= end:
            break
    if start < end:
        free.append((start, end))
    best = max(free, key=lambda s: min(s[1], PRESENT) - s[0], default=None)
    if best and min(best[1], PRESENT) - best[0] >= LEAST_YEARS:
        return best
    return None


class Lines:
    """Tracks near the bridges, to be found by place and followed from end to end."""

    def __init__(self, edges):
        self.edges = edges
        ends = edges[:, [X, Y, U, V]].reshape(-1, 2, 2)
        self.tree = shapely.STRtree(shapely.linestrings(ends))
        self.at = {}
        for i, (a, b) in enumerate(ends.tolist()):
            self.at.setdefault(tuple(a), []).append((i, False))
            self.at.setdefault(tuple(b), []).append((i, True))

    def near(self, p, reach):
        """The tracks within `reach` of a point, the nearest first, with their distances."""
        scale = np.cos(np.radians(p[1] * 1e-5))
        r = reach / UNIT_M
        x = r / scale
        found = np.sort(
            self.tree.query(shapely.box(p[0] - x, p[1] - r, p[0] + x, p[1] + r))
        )
        e = self.edges[found]
        a = (e[:, [X, Y]] - p) * [scale, 1]
        d = (e[:, [U, V]] - e[:, [X, Y]]) * [scale, 1]
        t = np.clip(-(a * d).sum(1) / np.maximum((d * d).sum(1), 1), 0, 1)
        far = np.hypot(*(a + d * t[:, None]).T) * UNIT_M
        order = np.argsort(far, kind="stable")
        order = order[far[order] <= reach]
        return found[order], far[order]

    def way(self, i, back=False):
        """The unit vector along a track, and its length in metres."""
        e = self.edges[i]
        d = np.array([e[U] - e[X], e[V] - e[Y]], float)
        d[0] *= np.cos(np.radians(e[Y] * 1e-5))
        size = np.hypot(*d)
        return d / size * (-1 if back else 1), size * UNIT_M

    def onward(self, i, back):
        """The straightest track on from the far end of track `i`, and whether it is taken
        backwards."""
        e = self.edges[i]
        end = (e[X], e[Y]) if back else (e[U], e[V])
        way, _ = self.way(i, back)
        ways = [
            (float(way @ self.way(j, other)[0]), -j, other)
            for j, other in self.at[tuple(end)]
            if j != i
        ]
        turn, j, other = max(ways, default=(-1, 0, False))
        return (-j, other) if turn >= CORNER else None


def _dated(past, today, i):
    """The years in which a dated track runs along today's track `i`."""
    e = today.edges[i]
    found, _ = past.near((e[[X, Y]] + e[[U, V]]) / 2, SAME_LINE_M)
    way, _ = today.way(i)
    along = [j for j in found if abs(way @ past.way(j)[0]) >= ALONG]
    return [tuple(past.edges[j, [START, WORD]].tolist()) for j in along]


def _follow(today, past, i, back, span, laid):
    """Lay today's line from track `i` on, one way, for the years `span`."""
    gone = 0
    while gone < REACH_M and (step := today.onward(i, back)):
        i, back = step
        if not (span := _without(span, _dated(past, today, i))):
            return
        if span in laid.setdefault(i, set()):
            return
        laid[i].add(span)
        gone += today.way(i)[1]


def _lay(today, past, bridge, laid):
    """Lay today's line over one bridge, if it stood without a track. Whether it did."""
    x, y, length, opened = bridge
    at = np.array([x, y])
    reach = min(NEAR_M + length * PER_LENGTH, FARTHEST_M)
    found, _far = today.near(at, reach)
    if not len(found):
        return False
    i = int(found[0])
    span = _without((opened, STANDS), _dated(past, today, i))
    if not span:
        return False
    laid.setdefault(i, set()).add(span)
    _follow(today, past, i, False, span, laid)
    _follow(today, past, i, True, span, laid)
    return True


def _by(edges, bridges):
    """The edges in reach of the bridges."""
    cell = 10_000
    near = {
        (x // cell + i, y // cell + j)
        for x, y, *_ in bridges
        for i in range(-3, 4)
        for j in range(-2, 3)
    }
    keys = np.array([(i << 32) + j for i, j in near])
    cells = edges[:, [X, Y]] // cell
    return edges[np.isin((cells[:, 0] << 32) + cells[:, 1], keys)]


@traced
def before(today, past, bridges):
    """Tracks of the past, as copies of today's: over each of the `bridges` that has none."""
    today, past = (
        Lines(_by(e, bridges)) for e in (today, np.concatenate([past, routes()]))
    )
    laid = {}
    count = sum([_lay(today, past, b, laid) for b in bridges])
    print(f"laid today's line over {count} of {len(bridges)} bridges")
    rows = []
    for i, spans in sorted(laid.items()):
        for start, end in _joined(spans):
            row = today.edges[i].copy()
            row[[START, WORD]] = start, end
            row[CLASS] = _older(int(row[CLASS]), start)
            rows.append(row)
    return np.array(rows).reshape(-1, 7)


def _joined(spans):
    """Spans of years with those that touch made one."""
    out = []
    for a, b in sorted(spans):
        if out and a <= out[-1][1]:
            out[-1][1] = max(out[-1][1], b)
        else:
            out.append([a, b])
    return out


def _older(kind, year):
    """The traffic class of a track in `year`, from today's."""
    service = kind & 15
    if service in FAST and year < SINCE:
        return kind & ~15 | ORDINARY
    return kind


def _ask(query):
    """Wikidata's answer to a query, as rows of values without the address of items."""
    data = urllib.parse.urlencode({"query": query}).encode()
    headers = {"Accept": "text/csv", "User-Agent": "bridge-years/1.0"}
    with urllib.request.urlopen(
        urllib.request.Request(SPARQL, data, headers), timeout=90
    ) as r:
        lines = r.read().decode().splitlines()
    return [[v.rsplit("/entity/", 1)[-1] for v in row] for row in csv.reader(lines[1:])]


def _bridges():
    """Wikidata's railway bridges with a place and a year, in the order of their numbers."""
    names = " ".join(f"wd:{k}" for k in KINDS)
    theirs = _ask(
        f'SELECT ?k ?n WHERE {{ VALUES ?k {{ {names} }} ?k rdfs:label ?n FILTER(LANG(?n)="en") }}'
    )
    if dict(theirs) != KINDS:
        raise ValueError(f"Wikidata has other names for these classes: {theirs}")
    found = {}
    for key, what in (
        ("at", "?b wdt:P625 ?v"),
        ("made", "?b wdt:P571 ?v"),
        ("opened", "?b wdt:P1619 ?v"),
        ("length", "?b p:P2043/psn:P2043/wikibase:quantityAmount ?v"),
        ("name", '?b rdfs:label ?v FILTER(LANG(?v)="en")'),
    ):
        for b, v in _ask(
            f"SELECT DISTINCT ?b ?v WHERE {{ VALUES ?k {{ {names} }} ?b wdt:P31 ?k . {what} }}"
        ):
            found.setdefault(b, {}).setdefault(key, []).append(v)
    for b in sorted(found, key=lambda b: int(b[1:])):
        d = found[b]
        # The day it opened counts before the day it was made.
        dates = [re.match(r"\d{4}", v) for v in d.get("opened") or d.get("made", ())]
        years = [int(m[0]) for m in dates if m]
        place = re.match(r"point\((\S+) (\S+)\)", min(d.get("at", [""])), re.IGNORECASE)
        if place and years and EARLIEST <= min(years) < PRESENT:
            lon, lat = (round(float(v), 5) for v in place.groups())
            length = round(max(map(float, d.get("length", [0]))))
            # A few items give their year as their length.
            length = "" if abs(length - min(years)) <= 1 else length or ""
            yield b, d.get("name", [""])[0], lat, lon, length, min(years)


if __name__ == "__main__":
    with BRIDGES.open("w", newline="", encoding="utf-8") as out:
        rows = csv.writer(out, lineterminator="\n")
        rows.writerow(
            ["wikidata", "name", "latitude", "longitude", "length_m", "opened"]
        )
        rows.writerows(_bridges())
