#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["shapely>=2"]
# ///
"""Refresh the survey sources of the canal towns whose boats the game rows: Bruges, Wuzhen, Nanxun,
Damnoen Saduak and Xochimilco (`data/culture/maritime.json`'s boating places).

Their canals are 4 to 40 m wide and the region's texels 293 m apart, so every reach is `painted`
and `dug` (`timefly_core::landmarks::canals`), as Venice's rii are (`bake_venice_rii.py`): paint
from afar, real water close by. Those between a town's streets are `walled`, the others run
between banks.

**Courses.** OpenStreetMap's waterways of each town's KINDS inside its box, merged per name;
tunnels and culverts are left out. They are cut to the box.

**Widths.** The median, every SAMPLE_M along a course, of OpenStreetMap's water across it; where no
water is mapped its `width`, or else the town's own width (a builder's estimate).

**Levels.** A town's canals are one pound, held a little under the lowest of the game's own ground
along them (TOWNS' `level_m`), which is coarser than the survey's: not the true level.

    uv run --script tools/bakers/bake_boat_towns.py fetch CACHE [TOWN...]
    uv run --script tools/bakers/bake_boat_towns.py bake CACHE [TOWN...]
"""

import json
import math
import re
import statistics
import sys
import time
import unicodedata
import urllib.parse
import urllib.request
from pathlib import Path

import shapely
from shapely.geometry import LineString
from shapely.ops import linemerge, polygonize, unary_union

_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake import canal_sources
from timefly_bake.log import configure, traced

SERVERS = ("https://overpass-api.de/api/interpreter", "https://overpass.private.coffee/api/interpreter")
READ = "2026-12-28"
METRES_PER_DEG = 111_195.0
SIMPLIFY_M = 1.5
SAMPLE_M = 10.0
ACROSS_M = 160.0

OSM = f"OpenStreetMap contributors (ODbL), read {READ}: the course (tools/bakers/bake_boat_towns.py)"
MEASURED = "its width the median of OpenStreetMap's water across it"
GUESSED = "builder's estimate (to cite): its width, which OpenStreetMap doesn't map"

# The canals of each town. `box`: what is fetched; `within`: what is kept [south, west, north, east];
# `walled`: where canals run between quays. `width_m`: the least width, and that of a canal without a
# mapped one. `since` and `dated` (by name): the year, its caption and its sources.
BRUGES = "alle.travel, Bruges canals (the canals first built in the early 12th century). https://alle.travel/en/bruges/pages/bruges-canals"
COUPURE = "Audiala, Coupure (dug in the middle of the 18th century to join the town to the Ghent canal; the year is a call). https://audiala.com/fr/belgique/bruges/coupure"
WUZHEN = "Google Arts & Culture, Architectural Features of Wuzhen (the town founded in 872). https://artsandculture.google.com/story/cwUhm9yYS8-aIg"
NANXUN = "Wikipedia, Nanxun, Huzhou (the town of the 13th century where its river meets the old canal, its streets along the water; the year is a call). https://en.wikipedia.org/wiki/Nanxun,_Huzhou"
SADUAK = "Wikipedia, Damnoen Saduak Floating Market (the canal dug 1866 to 1868 by order of Rama IV; some 200 smaller ones dug from it by the villagers). https://en.wikipedia.org/wiki/Damnoen_Saduak_Floating_Market"
XOCHIMILCO = "data/hydrology/historical_lakes.json: the last of the open lake gone by 1905. Wikipedia, Xochimilco (the canals between its chinampas, far older, are what is left of it). https://en.wikipedia.org/wiki/Xochimilco"
KERALA = "Wikipedia, Kerala backwaters (lagoons, canals and rivers behind the coast, by which rice barges reached Alappuzha, a port from 1762; the year is a call). https://en.wikipedia.org/wiki/Kerala_backwaters"
TIGRE = "Wikipedia, Tigre, Buenos Aires (the town of the delta, founded in 1820 after floods had washed away its forerunners; the year is a call). https://en.wikipedia.org/wiki/Tigre,_Buenos_Aires"
TOWNS = [
    {
        "id": "bruges", "name": "Canals of Bruges", "kinds": ("canal",),
        "box": (51.192, 3.205, 51.222, 3.245), "within": (51.1965, 3.2145, 51.2200, 3.2415),
        "walled": (51.1975, 3.2145, 51.2185, 3.2368),
        "width_m": 8.0, "depth_m": 2.0, "level_m": 3.0, "least_m": 60.0,
        "since": (1128, "a canal of the town", BRUGES),
        "dated": {"Coupure": (1753, "cut through the town in the 1750s", COUPURE)},
    },
    {
        "id": "wuzhen", "name": "Canals of Wuzhen", "kinds": ("canal", "river"),
        "box": (30.732, 120.472, 30.757, 120.508), "within": (30.7365, 120.4720, 30.7570, 120.4915),
        "walled": (30.7365, 120.4720, 30.7570, 120.4895),
        "width_m": 9.0, "depth_m": 2.0, "level_m": 1.6, "least_m": 50.0,
        "since": (872, "a canal of the town", WUZHEN), "dated": {},
    },
    {
        "id": "nanxun", "name": "Canals of Nanxun", "kinds": ("canal", "river"),
        "box": (30.858, 120.408, 30.888, 120.442), "within": (30.8620, 120.4165, 30.8845, 120.4370),
        "walled": (30.8640, 120.4215, 30.8805, 120.4330),
        "width_m": 12.0, "depth_m": 2.0, "level_m": 1.6, "least_m": 60.0,
        "since": (1252, "a canal of the town", NANXUN), "dated": {},
    },
    {
        "id": "damnoen", "name": "Canals of Damnoen Saduak", "kinds": ("canal",),
        "box": (13.505, 99.935, 13.545, 99.985), "within": (13.5070, 99.9400, 13.5350, 99.9780),
        "walled": (13.5150, 99.9525, 13.5265, 99.9630),
        "width_m": 9.0, "depth_m": 2.0, "level_m": 2.2, "least_m": 80.0,
        "since": (1868, "a canal dug from the Damnoen Saduak", SADUAK),
        "dated": {"คลองดำเนินสะดวก": (1868, "opened in 1868", SADUAK)},
    },
    {
        "id": "xochimilco", "name": "Canals of Xochimilco", "kinds": ("canal", "ditch"),
        "box": (19.245, -99.125, 19.295, -99.065), "within": (19.2480, -99.1120, 19.2880, -99.0740),
        "walled": (0.0, 0.0, 0.0, 0.0),
        "width_m": 10.0, "depth_m": 2.0, "level_m": 2231.0, "least_m": 80.0,
        # The ditches between its fields narrower than this (m) are left out.
        "ditch_m": 6.0,
        "since": (1906, "a canal between the chinampas", XOCHIMILCO), "dated": {},
    },
    {
        "id": "kerala", "name": "Canals of the Kerala Backwaters", "kinds": ("canal", "river"),
        "box": (9.440, 76.320, 9.545, 76.430), "within": (9.4500, 76.3300, 9.5350, 76.4200),
        "walled": (0.0, 0.0, 0.0, 0.0),
        "width_m": 14.0, "depth_m": 2.5, "level_m": 0.0, "least_m": 250.0,
        "since": (1762, "a canal of the backwaters", KERALA), "dated": {},
    },
    {
        "id": "tigre", "name": "Channels of the Delta at Tigre", "kinds": ("river", "canal"),
        "box": (-34.445, -58.610, -34.365, -58.520), "within": (-34.4350, -58.6000, -34.3750, -58.5300),
        "walled": (0.0, 0.0, 0.0, 0.0),
        "width_m": 14.0, "depth_m": 3.0, "level_m": 1.2, "least_m": 250.0,
        "since": (1820, "a channel of the delta", TIGRE), "dated": {},
    },
]


def _slug(name):
    ascii_ = unicodedata.normalize("NFKD", name).encode("ascii", "ignore").decode()
    return re.sub(r"[^a-z0-9]+", "-", ascii_.lower()).strip("-")


@traced
def fetch(town, cache):
    """OpenStreetMap's waterways and water in the town's box."""
    south, west, north, east = town["box"]
    box = f"({south},{west},{north},{east})"
    query = f'[out:json][timeout:160];(way["waterway"]{box};way["natural"="water"]{box};relation["natural"="water"]{box};);out geom;'
    data = urllib.parse.urlencode({"data": query}).encode()
    for attempt in range(6):
        request = urllib.request.Request(SERVERS[attempt % 2], data=data, headers={"User-Agent": "canal-survey/1.0"})
        try:
            answer = urllib.request.urlopen(request, timeout=170).read()
            json.loads(answer)
            (cache / f"{town['id']}.json").write_bytes(answer)
            return
        except (OSError, ValueError) as error:
            print(f"{town['id']}: {error}", file=sys.stderr)
            time.sleep(10)
    sys.exit(f"{town['id']}: no answer")


class Frame:
    """Local metres east and north of the box's south-west corner."""

    def __init__(self, box):
        self.south, self.west, north, _ = box
        self.scale = math.cos(math.radians((self.south + north) / 2)) * METRES_PER_DEG

    def line(self, points):
        """The parts of a way whose points are known."""
        parts, run = [], []
        for p in [*points, None]:
            if p:
                run.append(((p["lon"] - self.west) * self.scale, (p["lat"] - self.south) * METRES_PER_DEG))
                continue
            if len(run) > 1:
                parts.append(LineString(run))
            run = []
        return parts

    def degrees(self, line):
        return [(self.south + y / METRES_PER_DEG, self.west + x / self.scale) for x, y in line.coords]


def _area(frame, element):
    """A water's area: a closed way, or a relation's outer rings less its inner ones."""
    if element["type"] == "way":
        rings = {"outer": frame.line(element.get("geometry", []))}
    else:
        rings = {"outer": [], "inner": []}
        for m in element["members"]:
            rings.get(m.get("role") or "outer", []).extend(frame.line(m.get("geometry") or []))
    outer, inner = (unary_union(list(polygonize(unary_union(rings.get(k, []))))) for k in ("outer", "inner"))
    return outer.difference(inner)


def _parts(lines):
    merged = unary_union(lines)
    if merged.geom_type == "MultiLineString":
        merged = linemerge(merged)
    return [g for g in getattr(merged, "geoms", [merged]) if g.geom_type == "LineString"]


@traced
def width_m(line, water):
    """The median width (m) of the water across `line`; None where most of it has none."""
    widths = []
    n = max(2, int(line.length // SAMPLE_M))
    for k in range(n):
        d = (k + 0.5) * line.length / n
        p, a, b = (line.interpolate(min(max(x, 0.0), line.length)) for x in (d, d - 1.0, d + 1.0))
        t = math.hypot(b.x - a.x, b.y - a.y) or 1.0
        x, y = -(b.y - a.y) / t * ACROSS_M / 2, (b.x - a.x) / t * ACROSS_M / 2
        cut = LineString([(p.x - x, p.y - y), (p.x + x, p.y + y)]).intersection(water)
        held = [g.length for g in getattr(cut, "geoms", [cut]) if not g.is_empty and g.distance(p) < 1.0]
        widths.extend(held[:1])
    return statistics.median(widths) if 2 * len(widths) > n else None


@traced
def reaches(town, cache):
    elements = json.loads((cache / f"{town['id']}.json").read_text())["elements"]
    frame = Frame(town["box"])
    south, west, north, east = town["within"]
    [within] = frame.line([{"lat": a, "lon": b} for a, b in ((south, west), (south, east), (north, east), (north, west), (south, west))])
    within = shapely.Polygon(within.coords)
    water = unary_union([_area(frame, e) for e in elements if e.get("tags", {}).get("natural") == "water"])
    lines, tagged, ditches = {}, {}, set()
    for e in elements:
        tags = e.get("tags", {})
        if tags.get("waterway") not in town["kinds"] or e["type"] != "way" or e["id"] in town.get("left_out", ()):
            continue
        if any(tags.get(k, "no") != "no" for k in ("tunnel", "covered")):
            continue
        name = tags.get("name:en") or tags.get("name") or ""
        if tags["waterway"] == "ditch":
            name = f"{name} ditch".strip()
            ditches.add(name)
        for part in frame.line(e["geometry"]):
            for g in _parts([part.intersection(within)]) if part.intersects(within) else []:
                lines.setdefault(name, []).append(g)
        if re.fullmatch(r"[0-9.]+", tags.get("width", "")):
            tagged[name] = float(tags["width"])
    core = shapely.box(*(c for p in (town["walled"][:2], town["walled"][2:]) for c in frame.line([{"lat": p[0], "lon": p[1]}] * 2)[0].coords[0]))
    out, seen = [], {}
    for name in sorted(lines):
        for line in sorted(_parts(lines[name]), key=lambda g: -g.length):
            if line.length < town["least_m"]:
                continue
            width = width_m(line, water)
            if name in ditches and (width or 0.0) < town["ditch_m"]:
                continue
            source = MEASURED if width else GUESSED
            width = min(max(width or tagged.get(name) or town["width_m"], town["width_m"]), 120.0)
            slug = _slug(name) or "canal"
            seen[slug] = seen.get(slug, 0) + 1
            year, caption, *cited = town["dated"].get(name, town["since"])
            out.append({
                "id": f"{town['id']}-{slug}-{seen[slug]}",
                "name": name.removesuffix("ditch").strip() or town["name"],
                "width_m": float(round(width)),
                "depth_m": town["depth_m"],
                "level_m": town["level_m"],
                "painted": True,
                "dug": True,
                "walled": core.contains(line.interpolate(0.5, normalized=True)),
                "stages": [{"from": year, "state": "water", "caption": caption, "sources": [*cited, OSM, f"{source}: {width:.0f} m"]}],
                "line": line.simplify(SIMPLIFY_M),
            })
    return out, frame


@traced
def bake(town, cache):
    found, frame = reaches(town, cache)
    path = canal_sources.SOURCES / f"{town['id']}.json"
    if not path.exists():
        path.write_text(json.dumps({"canal": {"id": f"{town['id']}-canals", "name": town["name"], "reaches": []}, "courses": []}))
    lines = [(r["id"], r.pop("line")) for r in found]
    canal_sources.update(town["id"], [(rid, frame.degrees(line)) for rid, line in lines], found)
    km = sum(line.length for _, line in lines) / 1000
    walled = sum(r["walled"] for r in found)
    print(f"{town['id']}: {len(found)} reaches ({walled} walled), {km:.1f} km, {sum(len(g.coords) for _, g in lines)} points", file=sys.stderr)


@traced
def main(what, cache, *only):
    for town in TOWNS:
        if not only or town["id"] in only:
            {"fetch": fetch, "bake": bake}[what](town, Path(cache))


if __name__ == "__main__":
    configure(None)
    main(*sys.argv[1:])
