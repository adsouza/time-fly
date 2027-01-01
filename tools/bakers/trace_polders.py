#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "scipy", "shapely>=2", "pyarrow", "fsspec", "aiohttp", "requests", "zstandard", "tifffile", "imagecodecs"]
# ///
"""Trace the Zuiderzee polders into made land (`data/hydrology/made_land.json`): ground the
Zuiderzee Works drained out of the sea, which the game draws as water before the year each
polder fell dry (`timefly_core::hydrology::made_land`).

Each polder's outline is its municipalities' or province's land (Overture Maps divisions,
OpenStreetMap's boundaries) less the lakes and channels inside and around it (Overture Maps
base water). The seaward side is drawn REACH_M out over the water; the landward side keeps to
the dike, never reaching into the old land beside it (the other divisions' land). East and South
Flevoland, one province, are split along the Knardijk, the dike between them (an OpenStreetMap
road from the Overture transportation theme). Urk, an island until 1939, stays land: the ground
over URK_HILL_M round its village in Copernicus GLO-90 is cut out of the Noordoostpolder, and
Schokland, an island inside it, drawn by hand, is a hole in it.

Rewrites only the pieces it traces, keeping every other piece of `made_land.json` as it is.

The Zuiderzee's dikes are pieces too: a corridor DIKE_HALF_M either side of the road along each
(OpenStreetMap via the Overture transportation theme), less the old land at its ends; the water
either side is sea at every stop anyway. So are the Marker Wadden, islands built in
the Markermeer from 2016: the hull of their land in that box, drawn REACH_M out.

    uv run --script tools/bakers/trace_polders.py data/hydrology/harbours.bin data/hydrology/made_land.json
"""

import io
import math
import os
import sys
from pathlib import Path

import numpy as np
import requests
import shapely
import tifffile
from scipy import ndimage
from shapely.geometry import LineString, Point, Polygon
from shapely.ops import split, unary_union

sys.path.insert(0, str(Path(__file__).resolve().parent))
_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
import trace_made_land as made
from timefly_bake.log import configure, traced

RELEASE = made.RELEASE
BASE = made.BASE
# The seaward side lies this far (m) out past today's shore.
REACH_M = made.REACH_M
# Outline simplification (m): the coast mask's rows lie 1.85 km apart.
SIMPLIFY_M = 75.0
# Water bodies smaller than this (km^2) stay in the polder (ditches, ponds, its own lakes).
MIN_WATER_KM2 = 0.25
WATER_CLASSES = {"sea", "ocean", "lake", "bay", "strait", "river", "fairway", "water", "lagoon"}
# A town on each side of the Knardijk, (lon, lat).
SIDE_TOWNS = {"east": (5.72, 52.525), "south": (5.22, 52.37)}
BBOX = (4.70, 52.20, 6.10, 53.15)
# Urk: the ground higher than this (m) in the DSM about its village, an island until 1939.
URK_SEED = (52.664, 5.605)
URK_HILL_M = 1.0
# Schokland, an island in the Zuiderzee until the Noordoostpolder fell dry round it in 1942
# (abandoned in 1859): drawn by hand, (lon, lat), along its ridge in Copernicus GLO-90 (the DSM's
# trees on it stand over -2 m, the polder's floor under -4 m) and OpenStreetMap's woods on it and
# wetland in the ditch along its old eastern shore, with the old village of Emmeloord (its
# cemetery at 52.6557 N, 5.7795 E) at the northern tip. Approximate; up to 500 m wide.
SCHOKLAND = [
    (5.7715, 52.6178), (5.7695, 52.6215), (5.7690, 52.6265), (5.7705, 52.6320), (5.7712, 52.6380),
    (5.7712, 52.6450), (5.7718, 52.6520), (5.7738, 52.6570), (5.7765, 52.6595), (5.7795, 52.6600),
    (5.7815, 52.6570), (5.7822, 52.6520), (5.7812, 52.6460), (5.7800, 52.6400), (5.7805, 52.6340),
    (5.7802, 52.6270), (5.7790, 52.6215), (5.7760, 52.6180), (5.7735, 52.6168),
]
SCHOKLAND_SOURCE = (
    "Schokland, an island until the Noordoostpolder fell dry round it (Wikipedia, Schokland: "
    "evacuated 1859, joined to the mainland by the polder in 1942), is left out of it; its "
    "outline is drawn by hand and approximate."
)
DEM_TILE = (
    "https://copernicus-dem-90m.s3.amazonaws.com/Copernicus_DSM_COG_30_N52_00_E005_00_DEM/"
    "Copernicus_DSM_COG_30_N52_00_E005_00_DEM.tif"
)

ZUIDERZEE = (
    "Rijkswaterstaat and Wikipedia, Zuiderzee Works (the Wieringermeer fell dry in August 1930, "
    "the Noordoostpolder in September 1942, East Flevoland in June 1957, South Flevoland in May "
    "1968); outlines from OpenStreetMap boundaries and water via Overture Maps "
    f"{RELEASE}"
)

# id, name, made_ce, note, divisions ((subtype, name) whose land makes the polder), and the side
# of the Knardijk it keeps (None, "east" or "south").
POLDERS = [
    ("wieringermeer", "The Wieringermeer polder", 1930,
     "Flooded again by German troops in April 1945 and drained by December (no stop falls between).",
     [("locality", "Slootdorp"), ("locality", "Middenmeer"), ("locality", "Wieringerwerf"),
      ("locality", "Kreileroord")], None),
    ("noordoostpolder", "The Noordoostpolder, round the old island of Urk", 1942, "",
     [("county", "Noordoostpolder"), ("county", "Urk")], None),
    ("east-flevoland", "East Flevoland (Oostelijk Flevoland), to the Knardijk", 1957, "",
     [("region", "Flevoland")], "east"),
    ("south-flevoland", "South Flevoland (Zuidelijk Flevoland), from the Knardijk", 1968, "",
     [("region", "Flevoland")], "south"),
]


@traced
def cached(key, get):
    """`get()`, kept in $TRACE_CACHE (a directory) between runs when set."""
    from timefly_bake.cache import load_cache, save_cache

    cache = os.environ.get("TRACE_CACHE")
    path = cache and Path(cache) / f"{key}.json"
    if path and path.exists():
        return load_cache(path)
    got = get()
    if path:
        save_cache(path, got)
    return got


@traced
def read(theme, kind, columns):
    """Rows of an Overture theme/type whose bounding boxes meet BBOX."""
    return cached(kind, lambda: fetch(theme, kind, columns))


@traced
def fetch(theme, kind, columns):
    return made.overture(theme, kind, columns, BBOX)


@traced
def urk_island(metres):
    """Urk's old island: the DSM's ground over URK_HILL_M joined to its village, local metres."""
    tile = tifffile.imread(io.BytesIO(requests.get(DEM_TILE, timeout=120).content))
    rows, cols = tile.shape  # N53 to N52, E5 to E6
    label, _ = ndimage.label(tile > URK_HILL_M)
    lat, lon = URK_SEED
    seed = label[int((53 - lat) * rows), int((lon - 5) * cols)]
    assert seed, "Urk's village is not on high ground"
    cells = []
    for j, i in zip(*np.nonzero(label == seed)):
        x0, y0 = metres(5 + i / cols, 53 - (j + 1) / rows)
        x1, y1 = metres(5 + (i + 1) / cols, 53 - j / rows)
        cells.append(shapely.box(x0, y0, x1, y1))
    return unary_union(cells)


DIKES_SOURCE = (
    "Wikipedia, Afsluitdijk (closed 28 May 1932, Den Oever to Zurich, with Kornwerderzand), "
    "Houtribdijk (Enkhuizen to Lelystad, finished 1975) and Marker Wadden (built from 2016, "
    "opened 2018); outlines from OpenStreetMap's shore via Overture Maps "
    f"{RELEASE}"
)
DIKE_HALF_M = 250.0
# Land narrower than this (m) is a dike, not old land, when the corridor is cut back at its ends.
DIKE_WIDTH_M = 300.0
# id, name, made_ce, and the road along the dike; or, for islands, a box ((west, south), (east,
# north)) whose land in the `ijsselmeer` box of harbours.bin is the piece's hull.
DIKES = [
    ("afsluitdijk", "The Afsluitdijk, closing off the Zuiderzee", 1932, "Afsluitdijk"),
    ("houtribdijk", "The Houtribdijk, between the IJsselmeer and the Markermeer", 1975, "Markerwaarddijk"),
    ("marker-wadden", "The Marker Wadden islands", 2018, ((5.330, 52.560), (5.400, 52.612))),
]


@traced
def trace_dike(harbours_path, piece, roads, old_land, metres, degrees):
    pid, name, made_ce, along = piece
    if isinstance(along, str):
        lines = [LineString([metres(*p) for p in coords]) for road, coords in roads if road == along]
        assert lines, f"{pid}: no road {along}"
        outline = unary_union([q.buffer(DIKE_HALF_M) for q in lines]).difference(old_land)
    else:
        (w, s), (e, n) = along
        land = made.harbour_land(harbours_path, "ijsselmeer", (w - 0.01, s - 0.01, e + 0.01, n + 0.01), metres)
        area = shapely.box(*metres(w, s), *metres(e, n))
        outline = land.intersection(area).convex_hull.buffer(REACH_M)
    outline = Polygon(_largest(outline).exterior).simplify(SIMPLIFY_M / 3)
    coords = list(shapely.geometry.polygon.orient(outline, 1.0).exterior.coords)[:-1]
    ring = [[round(degrees(x, y)[1], 6), round(degrees(x, y)[0], 6)] for x, y in coords]
    print(f"{pid}: {len(ring)} points, {outline.area / 1e6:.1f} km²", file=sys.stderr)
    return {"id": pid, "name": name, "made_ce": made_ce, "source": DIKES_SOURCE, "ring": ring}


def _largest(g):
    return max(getattr(g, "geoms", [g]), key=lambda q: q.area)


@traced
def main(harbours_path, out_path):
    lon0, lat0 = (BBOX[0] + BBOX[2]) / 2, (BBOX[1] + BBOX[3]) / 2
    kx = math.cos(math.radians(lat0)) * made.METRES_PER_DEG
    metres = lambda lon, lat: ((lon - lon0) * kx, (lat - lat0) * made.METRES_PER_DEG)
    degrees = lambda x, y: (lon0 + x / kx, lat0 + y / made.METRES_PER_DEG)
    def local(g):
        return shapely.transform(g, lambda c: np.column_stack(metres(c[:, 0], c[:, 1])))


    divisions = read("divisions", "division_area", ["names", "subtype", "class", "geometry"])
    water = unary_union([
        g
        for row in read("base", "water", ["class", "geometry"])
        if row["class"] in WATER_CLASSES
        for g in [local(shapely.from_wkb(row["geometry"]))]
        if g.geom_type in ("Polygon", "MultiPolygon") and g.area > MIN_WATER_KM2 * 1e6
    ])
    land = {}
    for row in divisions:
        if row["class"] != "land":
            continue
        key = (row["subtype"], (row["names"] or {}).get("primary"))
        land.setdefault(key, []).append(local(shapely.from_wkb(row["geometry"])).buffer(0))
    land = {k: unary_union(v) for k, v in land.items()}
    regions = unary_union([g for (subtype, _), g in land.items() if subtype == "region"]).difference(water)

    roads = cached("roads", lambda: made.segments(BBOX, {"Knardijk"} | {d[3] for d in DIKES if isinstance(d[3], str)}))
    knardijk = [[metres(lon, lat) for lon, lat in coords] for road, coords in roads if road == "Knardijk"]
    dike = made.extended(made.centreline([p for c in knardijk for p in c], 145.0, 60.0), 4000.0)
    urk = urk_island(metres)

    pieces = []
    for pid, name, made_ce, note, parts, side in POLDERS:
        polder = _largest(unary_union([land[p] for p in parts]).difference(water))
        polder = Polygon(polder.exterior)
        if side:
            halves = split(polder, dike).geoms
            # East Flevoland holds Dronten; South Flevoland, Almere.
            town = Point(metres(*SIDE_TOWNS[side]))
            polder = next(q for q in halves if q.contains(town))
        old_land = regions.difference(polder.buffer(1.0))
        # Old land wholly inside the outline (a sliver between boundaries) is dropped.
        piece = Polygon(_largest(polder.buffer(REACH_M).difference(old_land)).exterior)
        if polder.intersects(urk):
            piece = _largest(piece.difference(urk.buffer(REACH_M)))
        piece = piece.simplify(SIMPLIFY_M)
        assert not piece.interiors, f"{pid}: holds a hole"
        # Old islands wholly inside the polder are holes in it, drawn as they are (finer than
        # SIMPLIFY_M: Schokland is a few hundred metres wide).
        islands = [Polygon([metres(*p) for p in SCHOKLAND])]
        held = [q for q in islands if piece.contains(q)]
        for q in held:
            piece = piece.difference(q)
        orient = shapely.geometry.polygon.orient(piece, 1.0)
        latlon = lambda cs: [[round(degrees(x, y)[1], 6), round(degrees(x, y)[0], 6)] for x, y in list(cs)[:-1]]
        ring = latlon(orient.exterior.coords)
        source = (note + " " if note else "") + ZUIDERZEE + (" " + SCHOKLAND_SOURCE if held else "")
        out = {"id": pid, "name": name, "made_ce": made_ce, "source": source, "ring": ring}
        if held:
            out["holes"] = [latlon(h.coords) for h in orient.interiors]
        pieces.append(out)
        print(f"{pid}: {len(ring)} points, {piece.area / 1e6:.0f} km² (polder {polder.area / 1e6:.0f})", file=sys.stderr)

    old_land = regions.buffer(-DIKE_WIDTH_M / 2).buffer(DIKE_WIDTH_M / 2)
    pieces += [trace_dike(harbours_path, d, roads, old_land, metres, degrees) for d in DIKES]

    made.update(out_path, pieces)


if __name__ == "__main__":
    configure(None)
    main(*sys.argv[1:3])
