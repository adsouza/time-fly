#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "shapely>=2", "pyarrow", "fsspec", "aiohttp", "requests", "zstandard", "pyproj"]
# ///
"""Bake Venice's rii (its small canals) into `canals.tfc` and their dated reaches into
`data/landmarks/canals.json` (the canal `venice-canals`), replacing any `venice-rii-` reaches.

The rii are 5 to 60 m wide and the region's texels 293 m apart, so the harbour bake leaves them
out of the shore (`min_water_m` in `data/hydrology/harbours.json`) and every reach is `painted`:
the terrain paint draws it as water at its true width
(`timefly_core::landmarks::canals::water_marks`) and the works index keeps houses and plants off
it, as Amsterdam's grachten are (`bake_amsterdam.py`). Before, the lagoon city's districts laid
generic canal strips between their blocks instead.

**Courses.** OpenStreetMap's canal centrelines (`waterway=canal`) as Overture Maps' base theme
carries them (release RELEASE, type `water`, lines inside BOX), merged per name. The Grand Canal
is `bake_venice.py`'s. The lagoon's channels and the Giudecca canal are left to the harbour
grid (LEFT_OUT): a course is kept only where the water across it is narrower than WIDE_M (the box's
`min_water_m`), what the grid leaves out.

**Widths.** A rio's width is the median, every SAMPLE_M along its centreline, of OpenStreetMap's
water across it (the piece of a cross-section ACROSS_M long that holds the centreline), so the
wide water a rio opens into doesn't count.

**Dates.** A rio is drawn from 1500, the year of Jacopo de' Barbari's view, which shows the
city's rii much as they are (builder's estimate per rio, to cite); one on land made later
(`data/hydrology/made_land.json`: Sant'Elena, Sacca Fisola, the Marittima, the Tronchetto) from
that land's year; the Rio Novo from its digging in 1933; the Rio de la Crea is filled in 1834 and
dug out again in 1998. A filled rio (a rio terà) is traced from the street laid on it (type
`segment` of the transportation theme), its longest merged run, and gone from the year it was
filled (FILLED, Conoscere Venezia's list of the rii terà, SOURCES); rii filled before 1526 are
left out.

    TRACE_CACHE=<dir> uv run --script packaging/bake_venice_rii.py crates/timefly/assets/landmarks/canals.tfc data/landmarks/canals.json data/hydrology/made_land.json
"""

import json
import math
import re
import statistics
import sys
import unicodedata
from pathlib import Path

import shapely
import shapely.ops
from shapely.geometry import LineString, Point
from shapely.ops import linemerge, unary_union

sys.path.insert(0, str(Path(__file__).resolve().parent))
_BAKE = str(Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
import bake_venice as venice
import trace_made_land as made
from timefly_bake.log import configure, traced

RELEASE = made.RELEASE
# [west, south, east, north]: the historic city, the Giudecca and Sant'Elena.
BOX = (12.300, 45.418, 12.370, 45.450)
SIMPLIFY_M = 3.0
# Courses shorter than this (m) are left out.
MIN_LENGTH_M = 60.0
# A course lying wholly within this (m) of a longer one of the same name is left out.
BESIDE_M = 20.0
# The cross-sections: one every SAMPLE_M (m) along a course, ACROSS_M (m) long.
SAMPLE_M = 10.0
ACROSS_M = 400.0
# Water this wide (m) or wider across is the harbour grid's (the box's `min_water_m`): a course
# is trimmed to where its water is narrower, and left out if less than NARROW_SHARE of it is.
WIDE_M = 200.0
NARROW_SHARE = 0.25
# Widths are kept within this (m).
WIDTH_M = (4.0, 190.0)
DEPTH_M = 2.0
# Names left out: the Grand Canal's, drawn by `bake_venice.py`, and the lagoon's channel off the
# Fondamente Nove, whose narrower stretch is between mudflats.
LEFT_OUT = {"Canal Grande", "Canale delle Fondamenta Nuove"}

DE_BARBARI = (
    "Jacopo de' Barbari, Veduta di Venezia (1500), Museo Correr: the city's rii drawn much as "
    "they run today (builder's estimate per rio, to cite: standing by 1500)"
)
FILLED_SOURCE = (
    "Conoscere Venezia, 'Elenco dei rio terà' (conoscerevenezia.it/?p=5053): the year each rio "
    "was filled; Insula, Quaderni 3 (2000) for San Polo and Santa Croce"
)
RIO_NOVO = (
    "Wikipedia, Rio Novo (Venezia): dug in 1932 and 1933 from the Piazzale Roma to the Grand "
    "Canal at Ca' Foscari, to shorten the way from the new road bridge"
)
CREA = (
    "Conoscere Venezia, 'Elenco dei rio terà': the Rio de la Crea filled in 1834 and dug out "
    "again in 1998"
)
OSM = (
    f"OpenStreetMap contributors (ODbL), surveyed through Overture Maps release {RELEASE}: the "
    "course (packaging/bake_venice_rii.py)"
)
WIDTH = "its width the median of OpenStreetMap's water across it"
FILLED_WIDTH = "builder's estimate (to cite): its width before it was filled, from the street's"

DEFAULT = (1500, "a rio of the city", DE_BARBARI)
# Open rii dated otherwise: name -> stages as (year, state, caption, source).
DATED = {
    "Rio Novo": [(1933, "water", "dug in 1933", RIO_NOVO)],
    "Rio de la Crea": [
        (1500, "water", "a rio of the city", DE_BARBARI),
        (1834, "gone", "filled in 1834", CREA),
        (1998, "water", "dug out again in 1998", CREA),
    ],
}

# Filled rii: (the street laid on it, year filled, width m).
FILLED = [
    ("Via Giuseppe Garibaldi", 1812, 16.0),
    ("Rio Terrà Sant'Isepo", 1811, 8.0),
    ("Salizada del Pignater", 1805, 7.0),
    ("Rio Terà San Paternian", 1776, 8.0),
    ("Calle de la Mandola", 1791, 7.0),
    ("Rio Terà de le Colonne", 1837, 7.0),
    ("Rio Terà dei Assassini", 1798, 7.0),
    ("Calle Priuli dei Cavaletti", 1835, 8.0),
    ("Rio Terà Barba Frutariol", 1818, 8.0),
    ("Rio Terà dei Biri o del Parsemolo", 1775, 8.0),
    ("Rio Terà dei Franceschi", 1806, 8.0),
    ("Rio Terà Istituto Manin o dei Sabioni", 1847, 8.0),
    ("Rio Terà del Bagatin", 1774, 7.0),
    ("Rio Terà del Cristo", 1818, 7.0),
    ("Rio Terà Drio la Chiesa", 1818, 7.0),
    ("Rio Terà Farsetti", 1915, 8.0),
    ("Rio Terà Lista di Spagna", 1847, 10.0),
    ("Rio Terà San Leonardo", 1818, 12.0),
    ("Rio Terà Santi Apostoli", 1776, 8.0),
    ("Calle Sechera", 1856, 6.0),
    ("Rio Terà de l'Isola", 1968, 7.0),
    ("Rio Terà dei Pensieri", 1845, 8.0),
    ("Rio Terà de le Carampane", 1847, 7.0),
    ("Rio Terà dei Nomboli", 1818, 6.0),
    ("Rio Terà Primo del Parucheta", 1806, 6.0),
    ("Rio Terà San Silvestro", 1846, 7.0),
    ("Rio Terà San Tomà", 1801, 7.0),
    ("Rio Terà Sant'Aponal", 1842, 7.0),
    ("Rio Terà Antonio Foscarini", 1863, 12.0),
    ("Rio Terà Canal", 1862, 8.0),
    ("Rio Terà de la Scoazzera", 1862, 8.0),
    ("Rio Terà de la Carità", 1817, 10.0),
    ("Rio Terà ai Saloni", 1844, 8.0),
    ("Rio Terà del Spezier", 1755, 6.0),
    ("Rio Terà Ognisanti", 1866, 8.0),
]


def _slug(name):
    ascii_ = unicodedata.normalize("NFKD", name).encode("ascii", "ignore").decode()
    return re.sub(r"[^a-z0-9]+", "-", ascii_.lower()).strip("-")


@traced
def overture_rows(theme, kind):
    columns = ["names", "class", "subtype", "geometry"]
    return made.cached(f"venice-{theme}-{kind}", lambda: made.overture(theme, kind, columns, BOX))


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
    return [g for g in (u.geoms if hasattr(u, "geoms") else [u]) if g.geom_type == "LineString"]


@traced
def surveyed():
    """Today's water: its canal centrelines by name, and its area (local metres)."""
    lines, polys = {}, []
    box = _metres(shapely.box(*BOX))
    for r in overture_rows("base", "water"):
        g = _metres(shapely.from_wkb(r["geometry"]))
        name = (r["names"] or {}).get("primary")
        if not g.intersects(box):
            continue
        if g.geom_type in ("Polygon", "MultiPolygon") and r["class"] not in ("swimming_pool", "pond"):
            polys.append(g)
        elif g.geom_type == "LineString" and name and r["class"] == "canal" and name not in LEFT_OUT:
            lines.setdefault(name, []).append(g.intersection(box))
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


@traced
def narrow(line, water):
    """`line` trimmed to where the water across it is narrower than WIDE_M, and that water's
    median width (m); None where too little of it is."""
    samples = []
    n = max(1, int(line.length // SAMPLE_M))
    for k in range(n):
        d = (k + 0.5) * line.length / n
        p = line.interpolate(d)
        q = line.interpolate(min(line.length, d + 1.0))
        r = line.interpolate(max(0.0, d - 1.0))
        tx, ty = q.x - r.x, q.y - r.y
        t = math.hypot(tx, ty)
        if t == 0:
            continue
        nx, ny = -ty / t * ACROSS_M / 2, tx / t * ACROSS_M / 2
        cut = LineString([(p.x - nx, p.y - ny), (p.x + nx, p.y + ny)]).intersection(water)
        pieces = cut.geoms if hasattr(cut, "geoms") else [cut]
        held = [g for g in pieces if not g.is_empty and g.distance(p) < 1.0]
        samples.append((d, max((g.length for g in held), default=0.0)))
    kept = [(d, w) for d, w in samples if 0.0 < w < WIDE_M]
    if len(kept) < NARROW_SHARE * len(samples) or not kept:
        return None
    lo = max(0.0, kept[0][0] - SAMPLE_M / 2)
    hi = min(line.length, kept[-1][0] + SAMPLE_M / 2)
    return shapely.ops.substring(line, lo, hi), statistics.median(w for _, w in kept)


def _course(line):
    pts = [(lat, lon) for lon, lat in _degrees(line).coords]
    return venice.simplify(pts)


def _made_years(made_path):
    """Made land around the city: (its area in local metres, the year it was made)."""
    box = _metres(shapely.box(*BOX))
    out = []
    for p in json.loads(Path(made_path).read_text())["pieces"]:
        if p.get("dug"):
            continue
        ring = _metres(shapely.Polygon([(lon, lat) for lat, lon in p["ring"]]))
        if ring.intersects(box):
            out.append((ring, p["made_ce"], p["name"]))
    return out


def _stage(year, state, caption, sources):
    return {"from": year, "state": state, "caption": caption, "sources": list(sources)}


@traced
def reaches(made_path):
    lines, water = surveyed()
    roads = streets()
    made_land = _made_years(made_path)
    out, wide = [], []
    for name in sorted(lines):
        parts = []
        for p in sorted(_parts(lines[name]), key=lambda p: -p.length):
            if p.length >= MIN_LENGTH_M and not any(p.within(q.buffer(BESIDE_M)) for q in parts):
                parts.append(p)
        k = 0
        for p in parts:
            got = narrow(p, water)
            if got is None or got[0].length < MIN_LENGTH_M:
                wide.append(name)
                continue
            p, w = got
            w = min(max(w, WIDTH_M[0]), WIDTH_M[1])
            k += 1
            osm = [OSM, f"{WIDTH}: {w:.0f} m"]
            mid = p.interpolate(0.5, normalized=True)
            land = next(((y, n) for ring, y, n in made_land if ring.contains(mid)), None)
            if name in DATED:
                stages = [_stage(y, s, c, [src, *osm] if i == 0 else [src]) for i, (y, s, c, src) in enumerate(DATED[name])]
            elif land:
                y, n = land
                stages = [_stage(y, "water", f"dug with {n.split(',')[0]}, {y}", [f"data/hydrology/made_land.json: {n}, made {y}", *osm])]
            else:
                y, c, src = DEFAULT
                stages = [_stage(y, "water", c, [src, *osm])]
            out.append((f"venice-rii-{_slug(name)}-{k}", name, round(w), stages, _course(p)))
    if wide:
        print(f"left to the harbour grid: {', '.join(sorted(set(wide)))}", file=sys.stderr)
    for street, filled, w in FILLED:
        if street not in roads:
            sys.exit(f"no street named {street!r} in {BOX}")
        line = max(_parts(roads[street]), key=lambda p: p.length)
        stages = [
            _stage(DEFAULT[0], "water", DEFAULT[1], [DEFAULT[2], OSM + f", along {street}", f"{FILLED_WIDTH}: {w:.0f} m"]),
            _stage(filled, "gone", f"filled in {filled}", [FILLED_SOURCE]),
        ]
        out.append((f"venice-rii-filled-{_slug(street)}", street, w, stages, _course(line)))
    return out


@traced
def main(tfc_path, json_path, made_path):
    venice.SIMPLIFY_M = SIMPLIFY_M
    new = reaches(made_path)
    kept = [(rid, pts) for rid, pts in venice.read_tfc(tfc_path) if not rid.startswith("venice-rii-")]
    venice.write_tfc(tfc_path, kept + [(rid, pts) for rid, _, _, _, pts in new])
    table = json.loads(Path(json_path).read_text())
    canal = next(c for c in table["canals"] if c["id"] == "venice-canals")
    canal["reaches"] = [r for r in canal["reaches"] if not r["id"].startswith("venice-rii-")] + [
        {"id": rid, "name": name, "width_m": float(w), "depth_m": DEPTH_M, "painted": True, "stages": stages}
        for rid, name, w, stages, _ in new
    ]
    Path(json_path).write_text(json.dumps(table, indent=2, ensure_ascii=False) + "\n")
    points = sum(len(pts) for *_, pts in new)
    km = sum(sum(venice._dist(a, b) for a, b in zip(pts, pts[1:])) for *_, pts in new) / 1000
    print(f"{len(new)} reaches, {points} points, {km:.1f} km", file=sys.stderr)


if __name__ == "__main__":
    configure(None)
    main(*sys.argv[1:4])
