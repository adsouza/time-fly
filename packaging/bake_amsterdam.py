#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "shapely>=2", "pyarrow", "fsspec", "aiohttp", "requests", "zstandard", "pyproj"]
# ///
"""Bake Amsterdam's canals into `canals.tfc` and their dated reaches into
`data/landmarks/canals.json` (the canal `amsterdam-canals`), replacing any `amsterdam-` reaches.

The canals of the ring are 10 to 35 m wide and run 100 m apart, finer than the region's 293 m
texels can hold, so every reach is `painted`: the terrain paint draws it as water at its true
width (`timefly_core::landmarks::canals::water_marks`), and the works index keeps houses and
plants off it and its quays.

**Courses.** OpenStreetMap's canal centrelines (`waterway=canal`, and the Amstel's
`waterway=river`) as Overture Maps' base theme carries them (release RELEASE, type `water`, lines
inside BOX; the Amstel's on south to Amstelhoek inside AMSTEL_BOX), merged per name. The Amstel,
60 to 90 m wide, is painted all the way: the harbour grid's water along a painted reach is left
out (`bake_harbours.py`, the box's `painted_canals`), where its 293 m texels drew it as a chain
of pools three times too wide. The canals filled in since (the Nieuwezijds Voorburgwal, the
Jordaan's Rozengracht, Lindengracht and the rest) are traced from the streets laid on them
(type `segment` of the transportation theme), their longest merged run.

**Widths.** A canal's mean width is the area of OpenStreetMap's water within 45 m of its
centreline over the centreline's length; a filled canal's is the builder's estimate (FILLED).

**Dates.** Each canal's first year is its expansion's (the medieval city's burgwallen about
1380, the moat of about 1420, the Lastage of 1593 and the Oudeschans of 1516, the canal ring's
north-western sector from 1613 to the Leidsegracht and its fourth expansion from 1662; the
canal museum's history, SOURCES). The ring's canals, the Singelgracht and the Lijnbaansgracht
are cut where the Leidsegracht meets them (RING_CUT): the part north of it dug from 1613, the
rest from 1662. A filled canal is gone from the year it was filled (Bakker's survey of filled
canals, SOURCES).

    uv run --script packaging/bake_amsterdam.py crates/timefly/assets/landmarks/canals.tfc data/landmarks/canals.json
"""

import json
import math
import re
import sys
from pathlib import Path

import shapely
from shapely.geometry import LineString, MultiLineString
from shapely.ops import linemerge, split, unary_union

sys.path.insert(0, str(Path(__file__).resolve().parent))
_BAKE = str(Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
import bake_venice as venice
import trace_made_land as made
from timefly_bake.log import configure, traced

RELEASE = made.RELEASE
# [west, south, east, north]: the city inside the Singelgracht and the islands east of it.
BOX = (4.865, 52.352, 4.935, 52.386)
# The Amstel south of BOX to Amstelhoek, where it becomes the Drecht.
AMSTEL_BOX = (4.855, 52.250, 4.930, 52.360)
SIMPLIFY_M = 3.0
# How far (m) either side of a centreline OpenStreetMap's water counts toward its width.
WIDTH_REACH_M = 45.0
# Courses shorter than this (m) are left out (locks, culverts).
MIN_LENGTH_M = 90.0
# A course lying wholly within this (m) of a longer one of the same name is left out.
BESIDE_M = 60.0
# Widths are kept within this (m).
WIDTH_M = (8.0, 90.0)
DEPTH_M = 2.5

MUSEUM = (
    "Het Grachtenmuseum Amsterdam, 'The canals' (grachten.museum/en/history): the Oudezijds "
    "Achterburgwal dug about 1380 as the Old Side's second canal; about 1420 a moat dug on the "
    "west (the Singel) and a fortification along today's Geldersekade and Kloveniersburgwal on "
    "the east; the Third Expansion, decided 1613, dug the Herengracht, Keizersgracht and "
    "Prinsengracht from the Brouwersgracht to the Leidsegracht; the Fourth Expansion, from 1662, "
    "carried them from the Leidsegracht to the Amstel and on almost to the IJ"
)
BAKKER = (
    "Bakker, T. 'De drooglegging van Amsterdam: een onderzoek naar gedempt stadswater' "
    "(theobakker.net/pdf/drooglegging.pdf): the years each canal was filled"
)
OSM = (
    f"OpenStreetMap contributors (ODbL), surveyed through Overture Maps release {RELEASE}: the "
    "course (packaging/bake_amsterdam.py)"
)
WIDTH = "its width the mean of OpenStreetMap's water along it"

# Expansions: (first year, caption, source).
MEDIEVAL_EARLY = (1350, "a burgwal of the medieval town", MUSEUM + " (the Voorburgwallen before the Achterburgwallen of about 1380; builder's estimate, to cite: by 1350)")
MEDIEVAL = (1380, "a burgwal of the medieval town, about 1380", MUSEUM)
MOAT = (1420, "the town's moat, about 1420", MUSEUM)
AMSTEL = (1270, "the Amstel, dammed at the Dam about 1270", "Wikipedia, Amsterdam (history): a dam across the Amstel about 1270 gave the town its name; " + MUSEUM)
SCHANS = (1516, "dug 1515 to 1518 to defend the Lastage", "Wikipedia, Oudeschans, Amsterdam: between 1515 and 1518 an arm of the Amstel was dug out, the Zwanenburgwal, leading to the Nieuwe Gracht, as the Oudeschans was then called")
LASTAGE = (1593, "the Lastage, walled in 1593", "Wikipedia, Walls of Amsterdam: the Second Expansion of 1593 took the Lastage and its islands (Uilenburg, Marken, Rapenburg) into the city; builder's estimate, to cite, for the islands' canals")
FIRST = (1585, "the First Expansion of 1585", MUSEUM + " (1585: a new canal at the site of the current Herengracht)")
THIRD = (1613, "dug from 1613", MUSEUM)
LEIDSE = (1615, "the city's southern edge from 1615", "Wikipedia, Leidsegracht: from 1615 to 1658 the Leidsegracht was the southern boundary of the city")
FOURTH = (1662, "dug from 1662", MUSEUM)

# Open canals: OpenStreetMap name -> expansion. Names on the ring cut at the Leidsegracht carry
# a pair (north of it, the rest).
OPEN = {
    "Amstel": AMSTEL,
    "Damrak": AMSTEL,
    "Rokin": AMSTEL,
    "Oudezijds Voorburgwal": MEDIEVAL_EARLY,
    "Oudezijds Achterburgwal": MEDIEVAL,
    "Oudezijds Kolk": MEDIEVAL,
    "Grimburgwal": MEDIEVAL,
    "Singel": MOAT,
    "Kloveniersburgwal": MOAT,
    "Geldersekade": MOAT,
    "Oudeschans": SCHANS,
    "Zwanenburgwal": SCHANS,
    "Waalseilandgracht": LASTAGE,
    "Krom Boomssloot": LASTAGE,
    "Recht Boomssloot": LASTAGE,
    "Uilenburgergracht": LASTAGE,
    "Snoekjesgracht": LASTAGE,
    "Rapenburgwal": LASTAGE,
    "Raamgracht": LASTAGE,
    "Groenburgwal": LASTAGE,
    "Beulingsloot": FIRST,
    "Brouwersgracht": THIRD,
    "Leliegracht": THIRD,
    "Blauwburgwal": THIRD,
    "Korte Prinsengracht": THIRD,
    "Bloemgracht": THIRD,
    "Egelantiersgracht": THIRD,
    "Lauriergracht": THIRD,
    "Looiersgracht": THIRD,
    "Passeerdersgracht": THIRD,
    "Bickersgracht": THIRD,
    "Eilandsgracht": THIRD,
    "Leidsegracht": LEIDSE,
    "Herengracht": (THIRD, FOURTH),
    "Keizersgracht": (THIRD, FOURTH),
    "Prinsengracht": (THIRD, FOURTH),
    "Singelgracht": (THIRD, FOURTH),
    "Lijnbaansgracht": (THIRD, FOURTH),
    "Reguliersgracht": FOURTH,
    "Spiegelgracht": FOURTH,
    "Nieuwe Herengracht": FOURTH,
    "Nieuwe Keizersgracht": FOURTH,
    "Nieuwe Prinsengracht": FOURTH,
    "Onbekendegracht": FOURTH,
    "Achtergracht": FOURTH,
    "Nieuwe Achtergracht": FOURTH,
    "Plantage Muidergracht": FOURTH,
    "Schippersgracht": FOURTH,
    "Entrepotdok": FOURTH,
    "Nieuwe Vaart": FOURTH,
    "Kattenburgervaart": FOURTH,
    "Wittenburgervaart": FOURTH,
    "Oostenburgervaart": FOURTH,
    "Oostenburgerdwarsvaart": FOURTH,
}

# Filled canals: (id, name, the street laid on it, expansion, year filled, width m, the
# street's part to keep as [west, south, east, north] or None).
FILLED = [
    ("nieuwezijds-voorburgwal", "Nieuwezijds Voorburgwal", "Nieuwezijds Voorburgwal", MEDIEVAL_EARLY, 1884, 20.0, None),
    ("nieuwezijds-achterburgwal", "Nieuwezijds Achterburgwal", "Spuistraat", MEDIEVAL, 1866, 14.0, None),
    ("spui", "Spui", "Spui", MOAT, 1882, 20.0, None),
    ("martelaarsgracht", "Martelaarsgracht", "Martelaarsgracht", MEDIEVAL, 1884, 20.0, None),
    ("goudsbloemgracht", "Goudsbloemgracht", "Willemsstraat", THIRD, 1857, 12.0, None),
    ("anjeliersgracht", "Anjeliersgracht", "Westerstraat", THIRD, 1861, 15.0, None),
    ("rozengracht", "Rozengracht", "Rozengracht", THIRD, 1889, 16.0, None),
    ("elandsgracht", "Elandsgracht", "Elandsgracht", THIRD, 1891, 14.0, None),
    ("lindengracht", "Lindengracht", "Lindengracht", THIRD, 1895, 14.0, None),
    ("palmgracht", "Palmgracht", "Palmgracht", THIRD, 1895, 10.0, None),
    ("vijzelgracht", "Vijzelgracht", "Vijzelgracht", FOURTH, 1933, 20.0, None),
    # The Damrak from the Dam down to the Oudebrugsteeg (1883) and the Rokin up from the Dam
    # (1933 to the Sint Pieterspoortsteeg, 1936 on), along the streets on their old water.
    ("damrak-filled", "Damrak", "Damrak", AMSTEL, 1883, 45.0, (4.890, 52.3728, 4.900, 52.3752)),
    ("rokin-filled", "Rokin", "Rokin", AMSTEL, 1936, 35.0, (4.889, 52.3690, 4.899, 52.3726)),
]
FILLED_WIDTH = "builder's estimate (to cite): its width before it was filled, from the street's"

# The Leidsegracht's centreline, carried on this far (m) past both ends, cuts the ring.
RING_CUT_REACH_M = 260.0


def _slug(name):
    return re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-")


@traced
def overture_rows(theme, kind, box=BOX, key="amsterdam"):
    columns = ["names", "class", "subtype", "geometry"]
    return made.cached(f"{key}-{theme}-{kind}", lambda: made.overture(theme, kind, columns, box))


# Local metres east and north (the box's middle latitude's scale).
SCALE = (math.cos(math.radians((BOX[1] + BOX[3]) / 2)) * made.METRES_PER_DEG, made.METRES_PER_DEG)


def _metres(g):
    return shapely.transform(g, lambda c: c * SCALE)


def _degrees(g):
    return shapely.transform(g, lambda c: c / SCALE)


def _parts(lines):
    u = unary_union(lines)
    if u.geom_type == "MultiLineString":
        u = linemerge(u)
    return list(u.geoms) if hasattr(u, "geoms") else [u]


@traced
def surveyed():
    """Today's water: its centrelines by name, and its area (local metres)."""
    lines, polys = {}, []
    city = _metres(shapely.box(*BOX))
    amstel = city.union(_metres(shapely.box(*AMSTEL_BOX)))
    rows = overture_rows("base", "water") + overture_rows("base", "water", AMSTEL_BOX, "amsterdam-amstel")
    seen = set()
    for r in rows:
        g = _metres(shapely.from_wkb(r["geometry"]))
        name = (r["names"] or {}).get("primary")
        # Water areas count toward the widths wherever the Amstel runs.
        is_area = g.geom_type in ("Polygon", "MultiPolygon")
        clip = amstel if name == "Amstel" or is_area else city
        if g.wkb in seen or not g.intersects(clip):
            continue
        seen.add(g.wkb)
        if g.geom_type in ("Polygon", "MultiPolygon") and r["subtype"] in ("canal", "water", "river"):
            polys.append(g)
        elif g.geom_type == "LineString" and name and r["class"] in ("canal", "river"):
            lines.setdefault(name, []).append(g.intersection(clip))
    return lines, unary_union(polys)


@traced
def streets():
    out = {}
    for r in overture_rows("transportation", "segment"):
        name = (r["names"] or {}).get("primary")
        if r["subtype"] != "road" or not name:
            continue
        out.setdefault(name, []).append(_metres(shapely.from_wkb(r["geometry"])))
    return out


def _cut(part, cutter):
    """`part` cut by `cutter` into the piece north of the Leidsegracht and the rest."""
    pieces = list(split(part, cutter).geoms) if part.intersects(cutter) else [part]
    north, rest = [], []
    mid = cutter.interpolate(0.5, normalized=True)
    for p in pieces:
        # North of the cut: the piece reaching farther north than the cut's middle, through
        # the ring's western arm.
        c = p.interpolate(0.5, normalized=True)
        (north if c.y > mid.y + 150.0 or (c.x < mid.x - 150.0 and c.y > mid.y - 200.0) else rest).append(p)
    return _parts(north) if north else [], _parts(rest) if rest else []


def _course(line):
    pts = [(lat, lon) for lon, lat in _degrees(line).coords]
    return venice.simplify(pts)


def _stage(first, extra_sources=()):
    year, caption, source = first
    return {"from": year, "state": "water", "caption": caption, "sources": [source, *extra_sources]}


@traced
def reaches():
    lines, water = surveyed()
    roads = streets()
    leidse = _parts(lines["Leidsegracht"])
    lg = max(leidse, key=lambda p: p.length)
    a, b = shapely.Point(lg.coords[0]), shapely.Point(lg.coords[-1])
    d = (b.x - a.x, b.y - a.y)
    n = math.hypot(*d)
    u = (d[0] / n, d[1] / n)
    cutter = LineString([
        (a.x - u[0] * RING_CUT_REACH_M, a.y - u[1] * RING_CUT_REACH_M),
        (b.x + u[0] * RING_CUT_REACH_M, b.y + u[1] * RING_CUT_REACH_M),
    ])
    out = []
    for name, when in OPEN.items():
        if name not in lines:
            sys.exit(f"no canal named {name!r} in {BOX}")
        parts = []
        for p in sorted(_parts(lines[name]), key=lambda p: -p.length):
            # A short run beside a longer one of the same name (a lock's second lane, a
            # side arm) is the same water.
            if p.length >= MIN_LENGTH_M and not any(p.within(q.buffer(BESIDE_M)) for q in parts):
                parts.append(p)
        groups = []
        if isinstance(when[0], tuple):
            north, rest = [], []
            for p in parts:
                nn, rr = _cut(p, cutter)
                north += nn
                rest += rr
            groups = [(when[0], [p for p in north if p.length >= MIN_LENGTH_M]),
                      (when[1], [p for p in rest if p.length >= MIN_LENGTH_M])]
        else:
            groups = [(when, parts)]
        k = 0
        for first, ps in groups:
            for p in sorted(ps, key=lambda p: (-p.length)):
                k += 1
                area = water.intersection(p.buffer(WIDTH_REACH_M, cap_style="flat")).area
                width = min(max(area / p.length, WIDTH_M[0]), WIDTH_M[1])
                stage = _stage(first, [OSM, f"{WIDTH}: {width:.0f} m"])
                out.append((f"amsterdam-{_slug(name)}-{k}", name, round(width), [stage], _course(p)))
    for rid, name, street, first, filled, width, keep in FILLED:
        if street not in roads:
            sys.exit(f"no street named {street!r} in {BOX}")
        parts = _parts(roads[street])
        if keep:
            clip = _metres(shapely.box(*keep))
            parts = [q for p in parts for q in _parts([p.intersection(clip)]) if not q.is_empty]
        line = max(parts, key=lambda p: p.length)
        stages = [
            _stage(first, [OSM + f", along {street}", f"{FILLED_WIDTH}: {width:.0f} m"]),
            {"from": filled, "state": "gone", "caption": f"filled in {filled}", "sources": [BAKKER]},
        ]
        out.append((f"amsterdam-{rid}", name, width, stages, _course(line)))
    return out


@traced
def main(tfc_path, json_path):
    venice.SIMPLIFY_M = SIMPLIFY_M
    new = reaches()
    kept = [(rid, pts) for rid, pts in venice.read_tfc(tfc_path) if not rid.startswith("amsterdam-")]
    venice.write_tfc(tfc_path, kept + [(rid, pts) for rid, _, _, _, pts in new])
    table = json.loads(Path(json_path).read_text())
    canal = {
        "id": "amsterdam-canals",
        "name": "Canals of Amsterdam",
        "reaches": [
            {"id": rid, "name": name, "width_m": float(width), "depth_m": DEPTH_M, "painted": True, "stages": stages}
            for rid, name, width, stages, _ in new
        ],
    }
    table["canals"] = [c for c in table["canals"] if c["id"] != "amsterdam-canals"] + [canal]
    Path(json_path).write_text(json.dumps(table, indent=2, ensure_ascii=False) + "\n")
    points = sum(len(pts) for *_, pts in new)
    km = sum(sum(venice._dist(a, b) for a, b in zip(pts, pts[1:])) for *_, pts in new) / 1000
    print(f"{len(new)} reaches, {points} points, {km:.1f} km", file=sys.stderr)


if __name__ == "__main__":
    configure(None)
    main(*sys.argv[1:3])
