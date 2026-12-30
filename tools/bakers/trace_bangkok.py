#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "shapely>=2", "pyarrow", "fsspec", "aiohttp", "zstandard"]
# ///
"""Trace the Chao Phraya's cuts at Bangkok, and the bends they left behind.

The kings of Ayutthaya cut the necks of the river's great bends to shorten the way up from the
sea, and the river moved into the cuts: today's broad river past the Grand Palace is the cut of
1542, and past Nonthaburi that of 1636. The old bends silted up into canals (Khlong Bangkok Noi,
Chak Phra and Bangkok Yai; Khlong Om Non and Bang Kruai). The harbour box's shore is today's, so
two tables hold what changed:

- `data/hydrology/made_land.json`: each cut is dug water (ground before its year), and each old
  bend is made land (the river, BEND_M wide, before the cut took its water).
- `data/landmarks/canal_sources/thonburi.json`: each old bend as the canal it became, drawn at its
  mapped width from the year of the cut, and the canal of 1538, which stayed a canal; and the
  canals dug round the capitals from 1771 on, dated by OpenHistoricalMap.

Courses and banks are OpenStreetMap's, by way of Overture Maps' water.

    uv run --script tools/bakers/trace_bangkok.py data/hydrology/made_land.json
    PYTHONPATH=tools/bake python3 -m timefly_bake.canal_sources
"""

import math
import sys
from pathlib import Path

import shapely
from shapely.geometry import LineString, Point
from shapely.ops import linemerge, substring, unary_union

sys.path.insert(0, str(Path(__file__).resolve().parent))
_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
import trace_made_land as made
from timefly_bake import canal_sources
from timefly_bake.log import configure, traced

BOX = (100.41, 13.64, 100.54, 13.93)
RIVER = "แม่น้ำเจ้าพระยา"
# How wide the river ran in its bends before the cuts: as in the bends it still has here.
BEND_M = 220.0
# A cut's outline reaches this far from its middle, past both of its banks.
CUT_REACH_M = 260.0
SIMPLIFY_M = 8.0
# The width of a canal whose banks aren't mapped: an estimate, from the mapped ones beside it.
UNMAPPED_M = 40
# The width of a canal dug by hand round the city, where it isn't mapped.
DUG_M = 15

WIKIPEDIA = "Wikipedia, Chao Phraya River (its shortcut canals). https://en.wikipedia.org/wiki/Chao_Phraya_River"
TANABE = (
    "S. Tanabe, Historical Geography of the Canal System in the Chao Phraya River Delta (1977), "
    "maps of the lower river. https://thesiamsociety.org/wp-content/uploads/1977/03/"
    "JSS_065_2d_Tanabe_HistoricalGeographyOfCanalSysemInChaoPhrayaRiverDelta.pdf"
)
OHM = "OpenHistoricalMap contributors: the year it was dug. https://www.openhistoricalmap.org"
OSM = f"OpenStreetMap contributors via Overture Maps {made.RELEASE}, base/water"

# id, name, year, the cut's river (its name), the two ends of the cut (lon, lat).
CUTS = [
    ("bangkok-cut", "The Chao Phraya's cut at Bangkok, past the Grand Palace", 1542, RIVER,
     (100.4892, 13.7599), (100.4919, 13.7424)),
    ("nonthaburi-cut", "The Chao Phraya's cut below Nonthaburi", 1636, RIVER,
     (100.4795, 13.8547), (100.5021, 13.8195)),
    ("ko-kret-cut", "The Chao Phraya's cut that made Ko Kret an island", 1722, "แม่น้ำลัดเกร็ด",
     None, None),
]
# id, name, year the cut took its river, OpenStreetMap's names of the canals along it.
BENDS = [
    ("bangkok-old-bend", "The Chao Phraya's old bend round Thonburi", 1542,
     ["คลองบางกอกน้อย", "คลองชักพระ", "คลองบางกอกใหญ่"]),
    ("nonthaburi-old-bend", "The Chao Phraya's old bend west of Nonthaburi", 1636,
     ["คลองอ้อมนนท์", "คลองบางกรวย"]),
]
# Where Khlong Bangkok Noi's younger half (dug in 1538) meets the old bend at Taling Chan.
TALING_CHAN = (100.4675, 13.7797)
# id, name, first year, caption, OpenStreetMap's name.
CANALS = [
    ("thonburi-bangkok-noi", "Khlong Bangkok Noi", 1542, "the Chao Phraya's old bend round Thonburi", "คลองบางกอกน้อย"),
    ("thonburi-chak-phra", "Khlong Chak Phra", 1542, "the Chao Phraya's old bend round Thonburi", "คลองชักพระ"),
    ("thonburi-bangkok-yai", "Khlong Bangkok Yai", 1542, "the Chao Phraya's old bend round Thonburi", "คลองบางกอกใหญ่"),
    ("thonburi-khlong-lat", "Khlong Bangkok Noi, the cut of 1538", 1538, "a shortcut dug for King Chairacha", "คลองบางกอกน้อย"),
    ("nonthaburi-om-non", "Khlong Om Non", 1636, "the Chao Phraya's old bend at Nonthaburi", "คลองอ้อมนนท์"),
    ("bangkok-inner-moat", "Khlong Khu Mueang Doem", 1771, "the moat of Taksin's capital", "คลองคูเมืองเดิม"),
    ("bangkok-moat", "Khlong Rop Krung", 1783, "the moat of Rattanakosin", "คลองรอบกรุง"),
    ("bangkok-lot-north", "Khlong Lot Wat Ratchanatda", 1783, "a canal between Bangkok's moats", "คลองหลอดวัดราชนัดดา"),
    ("bangkok-lot-south", "Khlong Lot Wat Ratchabophit", 1783, "a canal between Bangkok's moats", "คลองหลอดวัดราชบพิธ"),
    ("bangkok-maha-nak", "Khlong Maha Nak", 1783, "a canal dug for boat songs at festivals", "คลองมหานาค"),
    ("bangkok-outer-moat", "Khlong Phadung Krung Kasem", 1851, "Bangkok's outer moat", "คลองผดุงกรุงเกษม"),
    ("bangkok-lat-luang", "Khlong Lat Luang", 1874, "a shortcut across the bend at Bang Krachao", "คลองลัดหลวง"),
    ("nonthaburi-bang-kruai", "Khlong Bang Kruai", 1636, "the Chao Phraya's old bend at Nonthaburi", "คลองบางกรวย"),
]

LON0, LAT0 = (BOX[0] + BOX[2]) / 2, (BOX[1] + BOX[3]) / 2
KX = math.cos(math.radians(LAT0)) * made.METRES_PER_DEG


@traced
def metres(shape):
    return shapely.transform(shape, lambda c: (c - (LON0, LAT0)) * (KX, made.METRES_PER_DEG))


@traced
def degrees(points):
    return [[round(LAT0 + y / made.METRES_PER_DEG, 6), round(LON0 + x / KX, 6)] for x, y in points]


@traced
def water():
    """The box's water in metres: lines by name, and its areas."""
    rows = made.cached("bangkok-water", lambda: made.overture("base", "water", ["names", "geometry"], BOX))
    lines, areas = {}, []
    for row in rows:
        g = metres(shapely.from_wkb(row["geometry"]))
        if g.geom_type in ("Polygon", "MultiPolygon"):
            areas.append(shapely.make_valid(g))
        elif "Line" in g.geom_type:
            lines.setdefault((row["names"] or {}).get("primary"), []).append(g)
    return lines, unary_union(areas)


@traced
def course(lines):
    """The longest line the parts make."""
    joined = unary_union(lines)
    merged = linemerge(joined) if joined.geom_type == "MultiLineString" else joined
    return max(getattr(merged, "geoms", [merged]), key=lambda g: g.length)


@traced
def between(line, a, b):
    a, b = sorted(line.project(metres(Point(p))) for p in (a, b))
    return substring(line, a, b)


@traced
def ring(shape):
    shape = max(getattr(shape, "geoms", [shape]), key=lambda q: q.area).simplify(SIMPLIFY_M)
    return degrees(list(shape.exterior.coords)[:-1])


@traced
def pieces(lines):
    bends = {}
    out = []
    for pid, name, year, names in BENDS:
        line = course(thonburi_bend(lines) if pid == "bangkok-old-bend" else [g for n in names for g in lines[n]])
        bends[pid] = line.buffer(BEND_M / 2)
        source = f"{WIKIPEDIA} {TANABE} The bend's middle is that of the canal it became ({OSM}); its width, {BEND_M:.0f} m, is an estimate from the bends the river still has."
        out.append({"id": pid, "name": name, "made_ce": year, "source": source, "river": True, "ring": ring(bends[pid])})
    open_bends = unary_union(list(bends.values()))
    for pid, name, year, river, start, end in CUTS:
        line = course(lines[river])
        line = between(line, start, end) if start else line
        cut = line.buffer(CUT_REACH_M if start else 110.0, cap_style="flat").difference(open_bends)
        source = f"{WIKIPEDIA} {TANABE} Its outline is today's river there ({OSM})."
        out.append({"id": pid, "name": name, "made_ce": year, "source": source, "dug": True, "ring": ring(cut)})
    return out


@traced
def thonburi_bend(lines):
    """The bend's three canals end to end, without the half of Khlong Bangkok Noi dug in 1538."""
    noi, _ = halves(lines)
    rest = course(lines["คลองชักพระ"] + lines["คลองบางกอกใหญ่"])
    # From the river to Taling Chan, and from there on.
    if noi.coords[0][0] < noi.coords[-1][0]:
        noi = noi.reverse()
    if noi.distance(Point(rest.coords[-1])) < 50:
        rest = rest.reverse()
    return [LineString([*noi.coords, *rest.coords[1:]])]


@traced
def halves(lines):
    """Khlong Bangkok Noi's old bend, and the canal of 1538 north of it."""
    noi = course(lines["คลองบางกอกน้อย"])
    at = noi.project(metres(Point(TALING_CHAN)))
    a, b = substring(noi, 0, at), substring(noi, at, noi.length)
    return (a, b) if a.centroid.y < b.centroid.y else (b, a)


@traced
def width_m(line, areas, unmapped_m):
    """The canal's usual width in the mapped water, or `unmapped_m` where less than half is mapped."""
    widths = []
    for at in range(0, int(line.length) - 20, 50):
        (ax, ay), (bx, by) = line.interpolate(at).coords[0], line.interpolate(at + 20).coords[0]
        nx, ny = (ay - by) / 20, (bx - ax) / 20
        across = LineString([(ax - 60 * nx, ay - 60 * ny), (ax + 60 * nx, ay + 60 * ny)])
        widths.append(across.intersection(areas).length)
    wet = sorted(w for w in widths if 10 < w < 119)
    return round(wet[len(wet) // 2]) if len(wet) > len(widths) / 2 else unmapped_m


@traced
def canals(lines, areas):
    old, new = halves(lines)
    reaches, courses = [], []
    for rid, name, year, caption, osm in CANALS:
        line = {"thonburi-bangkok-noi": old, "thonburi-khlong-lat": new}.get(rid) or course(lines[osm])
        line = line.simplify(4.0)
        width = width_m(line, areas, UNMAPPED_M if year < 1771 else DUG_M)
        print(f"{rid}: {line.length / 1000:.1f} km, {width} m wide", file=sys.stderr)
        dated = [WIKIPEDIA, TANABE] if year < 1771 else [OHM]
        sources = [*dated, f"{OSM}: its course and its width today. Nominal depth 3 m."]
        stage = {"from": year, "state": "water", "caption": caption, "sources": sources}
        reaches.append({"id": rid, "name": name, "width_m": width, "depth_m": 3, "painted": True, "stages": [stage]})
        courses.append((rid, degrees(line.coords)))
    canal = {"id": "thonburi-canals", "name": "The canals of Bangkok", "reaches": reaches}
    path = canal_sources.SOURCES / "thonburi.json"
    path.write_bytes(canal_sources.survey_bytes({"canal": canal, "courses": []}, courses))


@traced
def main(out_path):
    lines, areas = water()
    made.update(out_path, pieces(lines))
    canals(lines, areas)


if __name__ == "__main__":
    configure(None)
    main(sys.argv[1])
