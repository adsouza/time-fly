#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "shapely>=2", "pyarrow", "fsspec", "aiohttp", "requests", "zstandard"]
# ///
"""Trace Amsterdam's shores by date into made land (`data/hydrology/made_land.json`), which the
game draws as water before the year each was made (`timefly_core::hydrology::made_land`), and
the canals dug since as dug pieces, ground before their year (2026-12-11, the owner asked
whether Amsterdam's waterways show: the IJ was today's at every stop).

**The IJ.** Until the North Sea Canal was dug (1865 to 1876) the IJ was an arm of the Zuiderzee
from Amsterdam to Velsen, 2 to 5 km wide, the Wijkermeer north of it at Beverwijk; the canal
was cut through what was left of it, and the rest drained as the IJ polders. Amsterdam's own
front grew out over it: the western islands (1611 to 1615), the eastern islands (1650s), the
Westerdok (1834), the station islands (1870s, the station opened 1889), the docks east of them
(1875 to 1904), the north bank (Buiksloterham 1832 to 1851, Nieuwendammerham 1879, Zeeburg
about 1900). Every year from the IJ polders to Zeeburg but the Westerdok's and Buiksloterham's
falls between the 1857 and 1929 stops, so OLD_IJ is one piece (water before IJ_DRAINED; those
two, small beside it and with no outline of their own on the map, are drawn with it); the islands are pieces of their own, and IJburg
(raised from the IJmeer from 1999) another. The IJ's old shore is drawn by hand along its dikes
as OpenStreetMap still names them (the Spaarndammerdijk, the Slaperdijk, the Zeedijk, the
Westzanerdijk, the Noorder IJ- en Zeedijk, the Buiksloterdijk, the Nieuwendammerdijk, the
Zeeburgerdijk) and is approximate, to about 100 m.

**The lakes.** The lakes drained round Amsterdam are their ring canals' insides (the Purmer and
the Haarlemmermeer: OpenStreetMap's centrelines of each `Ringvaart`, polygonised) or, where
OpenStreetMap's ring canal has gaps, the villages laid out on the polder (the Beemster's four,
the Wijdewormer). The Schermer (1635) is left out: neither closes round it.

**Dug.** The North Sea Canal through the dunes at IJmuiden (opened 1876) and the Merwede Canal
from Amsterdam to Utrecht (1892; its bed widened into the Amsterdam-Rhine Canal, 1952) are the
harbour grid's water (`harbours.bin`) inside their outlines, BUFFER_M out over the banks.

Rewrites only the pieces it traces, keeping every other piece of `made_land.json` as it is.

    uv run --script tools/bakers/trace_amsterdam.py data/hydrology/harbours.bin data/hydrology/made_land.json
"""

import math
import sys
from pathlib import Path

import numpy as np
import shapely
from shapely.geometry import LineString, Polygon
from shapely.ops import polygonize, unary_union

sys.path.insert(0, str(Path(__file__).resolve().parent))
_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
import trace_made_land as made
from timefly_bake.log import configure, traced

HARBOUR = "ijsselmeer"
# [west, south, east, north]: Amsterdam, the IJ to the sea, and the lakes drained round them.
BBOX = (4.50, 52.20, 5.10, 52.68)
SIMPLIFY_M = 25.0
# How far (m) a dug piece reaches out over its banks.
BUFFER_M = 20.0
OSM = f"OpenStreetMap via Overture Maps {made.RELEASE}"

IJ_DRAINED = 1877
IJ_SOURCE = (
    "Wikipedia, North Sea Canal (dug from 8 March 1865, opened 1 November 1876; the Oranje Locks "
    "closed the IJ off from the Zuiderzee in 1872; what was left of the IJ was reclaimed as "
    "polders); Laag Holland, 'Wijkermeer and IJpolders' (drained as the canal was dug); "
    "Wikipedia, Stationseiland (the three station islands made in the IJ between 1870 and 1880), "
    "Westerdok (1830 to 1834), Eastern Docklands (the Oostelijke Handelskade 1875 to 1883, the "
    "Java and KNSM islands from 1890 to 1904), Amsterdam-Noord (Buiksloterham 1832 to 1851, "
    "Nieuwendammerham 1879); Zeeburgereiland's historical survey (Commissie m.e.r. 1422, its "
    "northern shore made about 1900). The old shore drawn by hand along its dikes ("
    + OSM + "); approximate."
)
# The IJ before the IJ polders and Amsterdam's harbour fronts, (lon, lat), clockwise from the
# Zeeburgerdijk's east end: Amsterdam's waterfront of 1776 west along the Prins Hendrikkade
# (through the islands, which are pieces of their own), the Spaarndammerdijk and the
# Spaarnwouderdijk to Halfweg and Spaarndam, the Slaperdijk to Velsen, round the Wijkermeer
# (Velserdijk, Sint Aagtendijk, the Zeedijk), east along the Noorder Y en Zeedijk, the
# Westzanerdijk and the Noorder IJ- en Zeedijk past Zaandam, the Oostzanerdijk and the
# Buiksloterdijk to the Volewijck, the Nieuwendammerdijk, and back across the IJ east of Zeeburg.
OLD_IJ = [
    (4.9650, 52.3660), (4.9375, 52.3665), (4.9330, 52.3700), (4.9150, 52.3765),
    (4.9040, 52.3772), (4.9000, 52.3770), (4.8950, 52.3790), (4.8920, 52.3812),
    (4.8890, 52.3835), (4.8830, 52.3845), (4.8790, 52.3870), (4.8720, 52.3890),
    (4.8600, 52.3888), (4.8400, 52.3895), (4.8300, 52.3910), (4.8100, 52.3900),
    (4.7900, 52.3890), (4.7600, 52.3880), (4.7500, 52.3895), (4.7350, 52.3980),
    (4.7100, 52.4060), (4.6900, 52.4125), (4.6800, 52.4180), (4.6600, 52.4250),
    (4.6450, 52.4290), (4.6400, 52.4400), (4.6450, 52.4500), (4.6550, 52.4620),
    (4.6650, 52.4750), (4.6750, 52.4840), (4.7000, 52.4870), (4.7100, 52.4800),
    (4.7050, 52.4650), (4.7150, 52.4450), (4.7250, 52.4370), (4.7500, 52.4330),
    (4.7800, 52.4330), (4.8100, 52.4320), (4.8250, 52.4310), (4.8450, 52.4270),
    (4.8650, 52.4250), (4.8800, 52.4180), (4.8950, 52.4160), (4.9030, 52.4100),
    (4.9080, 52.4000), (4.9100, 52.3950), (4.9050, 52.3890), (4.9000, 52.3875),
    (4.9050, 52.3860), (4.9150, 52.3870), (4.9250, 52.3900), (4.9500, 52.3880),
    (4.9600, 52.3850), (4.9850, 52.3840), (4.9850, 52.3680),
]
# The western islands (Bickerseiland, Realeneiland, Prinseneiland) and the Haarlemmer Houttuinen
# north of the Haarlemmerdijk, made 1611 to 1615, (lon, lat); approximate.
WESTERN_ISLANDS = [
    (4.8785, 52.3830), (4.8920, 52.3812), (4.8935, 52.3835), (4.8935, 52.3880),
    (4.8885, 52.3925), (4.8815, 52.3925), (4.8780, 52.3885),
]
WESTERN_SOURCE = (
    "Wikipedia, Westelijke Eilanden (Bickerseiland, Realeneiland and Prinseneiland made as "
    "artificial islands between 1611 and 1615); drawn by hand, approximate."
)
# The eastern islands (Kattenburg, Wittenburg, Oostenburg) and the Navy yard, made in the 1650s.
EASTERN_NAMES = ["Oostelijke Eilanden"]
EASTERN_SOURCE = (
    "Wikipedia, Oostelijke Eilanden and Walls of Amsterdam (the eastern islands Kattenburg, "
    "Wittenburg and Oostenburg made for the Navy and the East India Company with the fourth "
    f"expansion from 1658); outline the neighbourhood's ({OSM})."
)
IJBURG_SOURCE = (
    "Wikipedia, IJburg (islands raised from the IJmeer: Steigereiland and Haveneiland lived on "
    f"from 2002, Rieteilanden 2008, Centrumeiland and Strandeiland from 2016); outline the "
    f"neighbourhood's ({OSM})."
)

# id, name, made_ce, outline (("ring", ring canal name) or ("localities", [names])), source.
LAKES = [
    ("beemster", "The Beemster, drained 1612", 1612,
     ("localities", ["Westbeemster", "Middenbeemster", "Zuidoostbeemster", "Noordbeemster"]),
     "Wikipedia, Beemster (the lake pumped dry by windmills from 1608, dry in 1612)"),
    ("purmer", "The Purmer, drained 1622", 1622, ("ring", "Purmerringvaart"),
     "Wikipedia, Purmer (drained 1618 to 1622)"),
    ("wijde-wormer", "The Wijde Wormer, drained 1626", 1626, ("localities", ["Wijdewormer"]),
     "Wikipedia, Wijde Wormer (drained 1624 to 1626)"),
    ("haarlemmermeer", "The Haarlemmermeer, drained 1852", 1852, ("ring", "Ringvaart van de Haarlemmermeerpolder"),
     "Wikipedia, Haarlemmermeer (pumped dry by three steam engines from 1849, dry on 1 July 1852; "
     "drawn at its last extent at every stop before, though in 1526 it was still several lakes)"),
]

# id, name, made_ce, note, outline (lon, lat): the harbour grid's water inside it is the dig.
DUG = [
    ("north-sea-canal-ijmuiden", "The North Sea Canal through the dunes at IJmuiden", 1876,
     "Wikipedia, North Sea Canal (the cut through the dunes of Breesaap begun 8 March 1865, the "
     "canal opened 1 November 1876)",
     [(4.5650, 52.4500), (4.6450, 52.4500), (4.6450, 52.4800), (4.5650, 52.4800)]),
    ("merwede-canal", "The Merwede Canal, later the Amsterdam-Rhine Canal", 1892,
     "Wikipedia, Amsterdam-Rhine Canal (the Merwede Canal dug from 1883, in use by 1892; its "
     "Amsterdam-Utrecht reach widened into the Amsterdam-Rhine Canal, opened 21 May 1952). Its "
     "outline is today's: the narrower Merwede Canal of the 1929 stop is drawn at the later width",
     "Amsterdam-Rijnkanaal"),
]
# How far (m) from the Amsterdam-Rhine Canal's centreline its water is taken, and its north end
# (the old shore at the Zeeburgerdijk, where OLD_IJ takes over).
CANAL_REACH_M = 250.0
CANAL_NORTH = 52.3665


@traced
def water_rows():
    return made.cached(
        "amsterdam-shore-water",
        lambda: made.overture("base", "water", ["names", "subtype", "class", "geometry"], BBOX),
    )


@traced
def division_rows():
    return made.cached(
        "amsterdam-shore-divisions",
        lambda: made.overture("divisions", "division_area", ["names", "subtype", "class", "geometry"], BBOX),
    )


@traced
def trace(harbours_path):
    lon0, lat0 = (BBOX[0] + BBOX[2]) / 2, (BBOX[1] + BBOX[3]) / 2
    kx = math.cos(math.radians(lat0)) * made.METRES_PER_DEG
    metres = lambda lon, lat: ((lon - lon0) * kx, (lat - lat0) * made.METRES_PER_DEG)
    degrees = lambda x, y: (lon0 + x / kx, lat0 + y / made.METRES_PER_DEG)

    def local(g):
        return shapely.transform(g, lambda c: np.column_stack(metres(c[:, 0], c[:, 1])))

    def hand(points):
        return Polygon([metres(*p) for p in points])

    def piece(pid, name, made_ce, source, shape, dug=False):
        parts = sorted((q for q in getattr(shape, "geoms", [shape]) if q.area > 0.05e6), key=lambda q: -q.area)
        out = []
        for k, part in enumerate(parts):
            part = shapely.geometry.polygon.orient(part.simplify(SIMPLIFY_M), 1.0)
            ll = lambda ring: [[round(degrees(x, y)[1], 6), round(degrees(x, y)[0], 6)] for x, y in list(ring.coords)[:-1]]
            p = {"id": pid + (f"-{k + 1}" if len(parts) > 1 else ""), "name": name, "made_ce": made_ce, "source": source, "ring": ll(part.exterior)}
            if dug:
                p["dug"] = True
            if part.interiors:
                p["holes"] = [ll(h) for h in part.interiors]
            print(f"{p['id']}: {len(p['ring'])} points, {part.area / 1e6:.2f} km²", file=sys.stderr)
            out.append(p)
        assert out, f"{pid}: nothing traced"
        return out

    out = []
    # The islands, then the IJ less them.
    areas, localities = {}, {}
    for row in division_rows():
        name = (row["names"] or {}).get("primary")
        if row["subtype"] in ("macrohood", "neighborhood", "microhood") and name:
            areas.setdefault(name, []).append(local(shapely.from_wkb(row["geometry"])).buffer(0))
        elif row["subtype"] == "locality" and name:
            localities.setdefault(name, []).append(local(shapely.from_wkb(row["geometry"])).buffer(0))
    eastern = unary_union([g for n in EASTERN_NAMES for g in areas[n]])
    western = hand(WESTERN_ISLANDS)
    out += piece("amsterdam-western-islands", "Amsterdam's western islands and the Haarlemmer Houttuinen", 1615, WESTERN_SOURCE, western)
    out += piece("amsterdam-eastern-islands", "Amsterdam's eastern islands: Kattenburg, Wittenburg and Oostenburg", 1658, EASTERN_SOURCE, eastern)
    ij = hand(OLD_IJ).difference(western.union(eastern).buffer(1.0))
    out += piece("amsterdam-old-ij", "The IJ before the North Sea Canal, its polders and Amsterdam's docks", IJ_DRAINED,
                 "Any year between the 1857 and 1929 stops draws the same; the Westerdok (1834) and Buiksloterham (1851), made before the 1857 stop, are drawn with the rest (approximate). " + IJ_SOURCE, ij)
    ijburg = unary_union(areas["IJburg"])
    out += piece("amsterdam-ijburg", "IJburg's islands in the IJmeer", 2005,
                 "Any year between the 1991 stop and Present draws the same. " + IJBURG_SOURCE, ijburg)

    # The lakes: their ring canals' insides.
    rings = {}
    for row in water_rows():
        name = (row["names"] or {}).get("primary")
        g = shapely.from_wkb(row["geometry"])
        if name and g.geom_type in ("LineString", "MultiLineString"):
            rings.setdefault(name, []).append(local(g))
    for pid, name, made_ce, (kind, what), source in LAKES:
        if kind == "localities":
            lake = unary_union([g for n in what for g in localities[n]])
            outline = f"the villages {', '.join(what)}" if len(what) > 1 else f"the village {what[0]}"
        else:
            faces = list(polygonize(unary_union(rings[what])))
            assert faces, f"{pid}: {what} closes no ring"
            lake = max(faces, key=lambda q: q.area)
            outline = f"the inside of the {what}"
        lake = unary_union([Polygon(q.exterior) for q in getattr(lake, "geoms", [lake])])
        out += piece(pid, name, made_ce, f"{source}; outline {outline} ({OSM}).", lake)

    # Dug: the harbour grid's water inside each outline.
    w, s, e, n = BBOX
    for pid, name, made_ce, source, outline in DUG:
        if isinstance(outline, str):
            line = unary_union(rings[outline])
            frame = line.buffer(CANAL_REACH_M).intersection(Polygon([metres(w, s), metres(e, s), metres(e, CANAL_NORTH), metres(w, CANAL_NORTH)]))
        else:
            frame = hand(outline)
        bw, bs = degrees(*frame.bounds[:2])
        be, bn = degrees(*frame.bounds[2:])
        land = made.harbour_land(harbours_path, HARBOUR, (bw, bs, be, bn), metres)
        wet = frame.difference(land)
        shape = unary_union([q for q in getattr(wet, "geoms", [wet]) if q.area > 0.02e6]).buffer(BUFFER_M).intersection(frame.buffer(BUFFER_M))
        shape = unary_union([Polygon(q.exterior) for q in getattr(shape, "geoms", [shape]) if q.geom_type == "Polygon"])
        out += piece(pid, name, made_ce, f"{source}; outline the harbour grid's water ({OSM}).", shape, dug=True)
    return out


@traced
def main(harbours_path, out_path):
    made.update(out_path, trace(harbours_path))


if __name__ == "__main__":
    configure(None)
    main(*sys.argv[1:3])
