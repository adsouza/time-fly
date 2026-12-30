#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5", "osmium==4.4.0", "pyarrow==21.0.0", "pyproj==3.7.2", "pyshp==3.2.0", "shapely==2.2.0", "zstandard==0.25.0"]
# ///
"""Old Paris: its dated buildings, and the streets and houses of the Vasserot atlas.

Two open surveys, both under ODbL, become packs of the dated OpenStreetMap layers
(`data/osm/history`), after the worldwide ones:

- **Today's buildings by date** (Apur, "Emprise bâtie Paris"): 128,175 outlines with the year or
  the period each was built and its height. They stand from that year on, before the Present.
- **The Vasserot atlas** (1810-1836, vectorised by ALPAGE): every street within the wall of the
  Farmers-General, and the houses of the middle of the city. They stand from 1700 until
  Haussmann's works (`HAUSSMANN`), but for the streets opened since and the houses on them.

Wikidata (CC0) has the year that about 2,000 of today's streets opened. Those of 1837 to 1857 join
the atlas's, and those since go to `data/roads/modern/paris.json`, for `bake_street_openings.py`.

    bake_old_paris.py fetch CACHE       # the surveys, 60 MB
    bake_old_paris.py bake CACHE [--assets DIR]

`bake` needs the worldwide packs (`packaging/fetch_osm_history.py`). It drops whatever packs an
earlier run added, so it can be run again. Sources: data/osm/history/README.md.
"""

import argparse
import collections
import concurrent.futures
import csv
import gzip
import json
import math
import re
import sys
import tempfile
import time
import unicodedata
import urllib.parse
import urllib.request
from pathlib import Path

import numpy as np
import shapefile
import shapely
import zstandard
from bake_ohm_buildings import _record, _write_pack
from bake_ohm_roads import RoadWriter, bundle_roads
from pyproj import Transformer
from shapely.strtree import STRtree

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/bake"))
from timefly_bake.log import traced  # noqa: E402

DATA = ROOT / "data/osm/history"
ASSETS = ROOT / "crates/timefly/assets"
# The packs of the worldwide bake and the Maputo survey. This bake's come after them.
WORLD = {"buildings": 2630, "roads": 1165}

# The City of Paris's server of the layer that Apur publishes (Apur's own is often down).
APUR = (
    "https://capgeo2.paris.fr/mobile/rest/services/BASEMAPS/FDC_CAPGEO_Fond_Ville"
    "/MapServer/259/query"
)
APUR_FIELDS = (
    "objectid,n_sq_eb,n_sq_pc,an_const,c_perconst,b_dalle,b_horspu,b_igh,h_med,h_max"
)
STANFORD = "https://stacks.stanford.edu/file/druid:"
VASSEROT = {
    "db591kz1574": "VASSEROT_VOIES",
    "kk239hv5615": "BATI",
    "bz020fp6123": "Vasserot_Ilots",
}
AGENT = {"User-Agent": "map-baker/1.0"}
WIKIDATA = "https://query-next.wikidata.org/sparql"
# The thoroughfares (Q83620) of Paris (Q90) with the date each was opened.
OPENED = """SELECT ?street ?label ?date WHERE {
  ?street wdt:P131*/wdt:P361* wd:Q90 ; wdt:P571 ?date ; rdfs:label ?label ; wdt:P31 ?kind .
  ?kind wdt:P279* wd:Q83620 . FILTER(LANG(?label) = "fr")
}"""
AVENUES = ROOT / "data/roads/modern/avenues.json"
STREET_YEARS = ROOT / "data/roads/modern/paris.json"

# Streets cut through the atlas's town before 1857: the year each stood open where it isn't
# Wikidata's, its width (m) from wall to wall, and the longitude it starts from.
CUTS = {
    # 13 m: fr.wikipedia.org/wiki/Rue_Rambuteau.
    "Rue Rambuteau": (None, 13, 0),
    # Opened on 10 December 1853: fr.wikipedia.org/wiki/Boulevard_de_Strasbourg_(Paris).
    "Boulevard de Strasbourg": (1853, 30, 0),
    # From the Rue de Rohan to the Rue Saint-Antoine, 1849-1855: fr.wikipedia.org/wiki/Rue_de_Rivoli.
    "Rue de Rivoli": (1855, 22, 2.3345),
}
# Those that Wikidata dates by their decree, or by a first piece: they weren't there in 1857.
LATER = {
    "Avenue de la République",
    "Boulevard Arago",
    "Boulevard Haussmann",
    "Boulevard Pasteur",
    "Boulevard Saint-Germain",
    "Boulevard de Magenta",
    "Boulevard de Sébastopol",
    "Rue de Maubeuge",
    "Rue de Rennes",
    "Rue de Turbigo",
    "Rue du Louvre",
}
# Those that only took their name or last width in the year Wikidata gives.
RENAMED = {
    "Avenue Secrétan",
    "Avenue Victor Hugo",
    "Boulevard de la Bastille",
    "Place de la République",
}
# Widths (m) from wall to wall of the other new streets. New streets had to have 9.75 m.
CUT_M = {"Boulevard": 30, "Avenue": 24, "Quai": 14, "Pont": 12, "Passage": 5, "Cité": 6}
NEW_STREET_M = 11
# A street lies along another where this share of it runs within `BESIDE_M` of it.
ALONG, BESIDE_M = 0.6, 9

# Ids beside OpenStreetMap's (from 1 << 48), as many apart as the kinds of an OSM id.
APUR_ID = 1 << 49
VASSEROT_ID = (1 << 49) + (1 << 48)
CUT_ID = VASSEROT_ID + (1 << 32)

# The first year of the atlas's town in the game, and the year its last streets had gone. Most of
# the houses and lanes of the middle were older still, but nothing says which.
ATLAS_FROM = 1700
# Its last sheets are of 1836.
ATLAS_DRAWN = 1836
HAUSSMANN = 1865
BEFORE_HAUSSMANN = 1857
# The streets keep to the plan until today's take over (`REPLANNED` in core `replanned.rs`).
STREETS_UNTIL = 1870
SIDEWALKS_FROM = 1850
# Apur's periods, first and last year. 99 is unknown.
PERIODS = {
    1: (1700, 1800),
    2: (1801, 1850),
    3: (1851, 1914),
    5: (1915, 1939),
    6: (1940, 1967),
    7: (1968, 1975),
    8: (1976, 1981),
    9: (1982, 1989),
    10: (1990, 1999),
    11: (2000, 2007),
    12: (2008, 2025),
}
PRESENT = 2026

# The atlas is drawn in Lambert I (Paris meridian); Clarke's ellipsoid of 1880, IGN.
LAMBERT = (
    "+proj=lcc +lat_1=49.5 +lat_0=49.5 +lon_0=0 +k_0=0.99987734 +x_0=600000 +y_0=200000 "
    "+a=6378249.2 +b=6356515 +towgs84=-168,-60,320,0,0,0,0 +pm=paris +units=m"
)
TO_ATLAS = Transformer.from_crs(4326, LAMBERT, always_xy=True)


def _coords(function):
    return lambda p: np.column_stack(function(p[:, 0], p[:, 1]))


@traced
def metric(geometry):
    return shapely.transform(geometry, _coords(TO_ATLAS.transform))


@traced
def degrees(geometry):
    inverse = lambda x, y: TO_ATLAS.transform(x, y, direction="INVERSE")
    return shapely.transform(geometry, _coords(inverse))


# --- fetch


def _get(url, **headers):
    for attempt in range(6):
        try:
            request = urllib.request.Request(url, headers=AGENT | headers)
            with urllib.request.urlopen(request, timeout=60) as reply:
                return reply.read()
        except OSError:
            if attempt == 5:
                raise
            time.sleep(2 * (attempt + 1))


def _query(**asked):
    reply = json.loads(_get(APUR + "?" + urllib.parse.urlencode(asked)))
    if "error" in reply:
        raise ValueError(reply["error"])
    return reply


@traced
def fetch(cache):
    cache.mkdir(parents=True, exist_ok=True)
    for druid, name in VASSEROT.items():
        for ending in ("shp", "shx", "dbf"):
            path = cache / f"{name}.{ending}"
            if not path.exists():
                path.write_bytes(_get(f"{STANFORD}{druid}/{path.name}"))
    ids = sorted(_query(where="1=1", returnIdsOnly="true", f="json")["objectIds"])

    def part(ids):
        reply = _query(
            where=f"objectid>={ids[0]} AND objectid<={ids[-1]}",
            outFields=APUR_FIELDS,
            outSR=4326,
            geometryPrecision=7,
            returnGeometry="true",
            f="geojson",
        )
        if len(reply["features"]) != len(ids):
            raise ValueError("a short page")
        return reply["features"]

    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        pages = pool.map(part, [ids[i : i + 1000] for i in range(0, len(ids), 1000)])
        with gzip.open(cache / "apur.jsonl.gz", "wt") as out:
            for page in pages:
                out.writelines(json.dumps(f) + "\n" for f in page)
    print(len(ids), "buildings")
    fetch_streets(cache)


@traced
def fetch_streets(cache):
    """Today's streets by name (Overture Maps), and the years they opened (Wikidata)."""
    from bake_street_openings import _named

    table = json.loads(AVENUES.read_bytes())
    (town,) = (t for t in table["towns"] if t["id"] == "paris")
    named = sorted(
        json.dumps([name, shapely.to_wkt(line, rounding_precision=7)]) + "\n"
        for name, line in _named(table["release"], town["box"])
    )
    (cache / "names.jsonl").write_text("".join(named))
    url = WIKIDATA + "?" + urllib.parse.urlencode({"query": OPENED, "format": "csv"})
    (cache / "opened.csv").write_bytes(_get(url, Accept="text/csv"))


# --- what a survey holds


def _polygons(geometry):
    """The sound polygons of `geometry`, its walls straightened within 15 cm."""
    if not geometry.is_valid:
        geometry = shapely.make_valid(geometry)
    geometry = shapely.make_valid(geometry.simplify(0.15))
    parts = shapely.get_parts(geometry)
    if geometry.geom_type == "GeometryCollection":
        parts = [q for p in parts for q in shapely.get_parts(p)]
    return [p for p in parts if p.geom_type == "Polygon" and p.area > 4]


@traced
def atlas(cache, name):
    reader = shapefile.Reader(
        cache / f"{name}.shp", encoding="latin1", encodingErrors="replace"
    )
    for item in reader.iterShapeRecords():
        if item.shape.points:
            yield (
                item.record.as_dict(),
                shapely.geometry.shape(item.shape.__geo_interface__),
            )


@traced
def apur(cache):
    """Today's buildings: (id, year built, height, metric polygons)."""
    rows = []
    with gzip.open(cache / "apur.jsonl.gz", "rt") as lines:
        for line in lines:
            f = json.loads(line)
            p = f["properties"]
            if f["geometry"] and p["b_horspu"] != "O" and p["h_med"]:
                rows.append((p, metric(shapely.geometry.shape(f["geometry"]))))
    middles = np.array([g.centroid.coords[0] for _, g in rows])
    years = built(rows, middles)
    out, skipped = [], collections.Counter()
    for (p, g), year in zip(rows, years):
        if year is None:
            skipped["undated"] += 1
        elif p["h_med"] < 2:
            skipped["low"] += 1
        elif parts := _polygons(g):
            out.append((p["n_sq_eb"], year, round(float(p["h_med"]), 1), parts))
        else:
            skipped["empty"] += 1
    print("Apur:", len(out), "used,", dict(skipped))
    return out


@traced
def built(rows, middles):
    """Each building's year. One known by its period alone takes the year of a dated building of
    that period on its own plot, else of the nearest. One without a period takes its plot's."""
    known = collections.defaultdict(list)
    plots = collections.defaultdict(list)
    for i, (p, _) in enumerate(rows):
        year, period = p["an_const"], p["c_perconst"]
        if year and 900 < year < PRESENT:
            known[period].append(i)
            if p["n_sq_pc"]:
                plots[p["n_sq_pc"]].append(i)
    trees = {k: STRtree(shapely.points(middles[v])) for k, v in known.items()}
    years = []
    for i, (p, _) in enumerate(rows):
        year, period = p["an_const"], p["c_perconst"]
        if year and 900 < year < PRESENT:
            years.append(year)
            continue
        plot = plots.get(p["n_sq_pc"], [])
        same = [k for k in plot if rows[k][0]["c_perconst"] == period]
        if same or (plot and period not in PERIODS):
            near = min(same or plot, key=lambda k: math.dist(middles[k], middles[i]))
        elif period in PERIODS and period in trees:
            near = known[period][trees[period].nearest(shapely.Point(middles[i]))]
        else:
            years.append(None)
            continue
        first, last = PERIODS.get(period, (900, PRESENT - 1))
        years.append(min(max(rows[near][0]["an_const"], first), last))
    return years


# --- when streets opened


def _key(name):
    """`name` without its accents, case, hyphens and what stands in brackets."""
    plain = unicodedata.normalize("NFKD", name.split(" (")[0].replace("’", "'").lower())
    return re.sub(r"[^a-z0-9]+", " ", plain.encode("ascii", "ignore").decode()).strip()


@traced
def opened(cache):
    """The year that each street opened, by the key of its name; the first of several."""
    years = {}
    with (cache / "opened.csv").open() as rows:
        for row in csv.DictReader(rows):
            if row["date"][:4].isdigit():
                key, year = _key(row["label"]), int(row["date"][:4])
                years[key] = min(year, years.get(key, year))
    return years


@traced
def today_streets(cache):
    """Today's streets: the metric lines by name."""
    lines = collections.defaultdict(list)
    with (cache / "names.jsonl").open() as rows:
        for row in rows:
            name, line = json.loads(row)
            lines[name].append(metric(shapely.from_wkt(line)))
    return {name: shapely.union_all(of) for name, of in lines.items()}


@traced
def cuts(streets, years, ways):
    """The streets opened between the atlas and Haussmann that it doesn't have: (id, year, width,
    metric line)."""
    whole = shapely.union_all([line for _, _, line, _ in ways])
    beside = whole.buffer(BESIDE_M)
    shapely.prepare(beside)
    wall = shapely.convex_hull(whole)
    out = []
    for name, line in sorted(streets.items()):
        kind = name.split(" ")[0]
        year, wide, west = CUTS.get(name, (None, CUT_M.get(kind, NEW_STREET_M), 0))
        year = year or years.get(_key(name), 0)
        if name in LATER or not ATLAS_DRAWN < year <= BEFORE_HAUSSMANN:
            continue
        if not wall.contains(line.centroid):
            continue
        if name not in CUTS:
            if line.intersection(beside).length > ALONG * line.length:
                continue
            line = line.difference(beside)
        for part in shapely.get_parts(shapely.line_merge(line)):
            at = degrees(part.centroid).x
            if part.length > 25 and at >= west:
                out.append((len(out), year, wide, part.simplify(0.2)))
    return out


@traced
def first_years(streets, years, ways):
    """The year that each of the atlas's streets opened, where it is known and before the atlas."""
    dated = [
        (years[key], line)
        for name, line in sorted(streets.items())
        if ATLAS_FROM < years.get(key := _key(name), 0) <= ATLAS_DRAWN
    ]
    older = [
        line
        for name, line in streets.items()
        if years.get(_key(name), 9999) <= ATLAS_FROM
    ]
    tree = STRtree([line for _, line in dated])
    old = shapely.union_all(older).buffer(BESIDE_M)
    out = {}
    for ident, _, line, _ in ways:
        if line.intersection(old).length > ALONG * line.length:
            continue
        for k in tree.query(line.buffer(BESIDE_M), predicate="intersects"):
            year, street = dated[k]
            if line.intersection(street.buffer(BESIDE_M)).length > ALONG * line.length:
                out[ident] = min(year, out.get(ident, year))
    return out


@traced
def later_streets(streets, years, ways, today):
    """The names of today's streets by the year they opened, for those opened since 1870. One
    that the atlas has, or whose buildings are mostly older, only took its name then."""
    beside = shapely.union_all([line for _, _, line, _ in ways]).buffer(BESIDE_M)
    shapely.prepare(beside)
    tree = STRtree([shapely.union_all(parts) for *_, parts in today])
    out = collections.defaultdict(list)
    for name, line in sorted(streets.items()):
        year = years.get(_key(name), 0)
        if name in RENAMED or year <= STREETS_UNTIL:
            continue
        if line.intersection(beside).length > ALONG * line.length:
            continue
        fronts = tree.query(line.buffer(14), predicate="intersects")
        older = sum(today[k][1] < year - 3 for k in fronts)
        if older <= len(fronts) / 2:
            out[year].append(name)
    return out


# --- heights of 1784


@traced
def cornice_m(street_m):
    """The tallest wall (m) of a private house by its street's width: 54, 45 and 36 feet of the
    king's letters patent of 25 August 1784, on streets of 30 feet, of 24 to 29 and narrower."""
    return 17.5 if street_m >= 9.7 else 14.6 if street_m >= 7.8 else 11.7


# --- bake


@traced
def measure(line, blocks, tree):
    """The street's width (m) between the blocks on either side: the median of its cross
    sections, or None where it runs in the open."""
    gaps = []
    steps = max(1, int(line.length // 12))
    for k in range(steps):
        at = (k + 0.5) / steps * line.length
        a, b = line.interpolate(max(at - 1, 0)), line.interpolate(at + 1)
        length = a.distance(b)
        if length == 0:
            continue
        nx, ny = -(b.y - a.y) / length, (b.x - a.x) / length
        middle = line.interpolate(at)
        sides = []
        for side in (-1, 1):
            ray = shapely.LineString(
                [middle, (middle.x + side * 30 * nx, middle.y + side * 30 * ny)]
            )
            hits = [
                ray.intersection(blocks[i]).distance(middle)
                for i in tree.query(ray, predicate="intersects")
            ]
            sides.append(min(hits, default=None))
        if None not in sides:
            gaps.append(sum(sides))
    return float(np.median(gaps)) if gaps else None


# Widths (m) of ways the blocks don't measure.
# The longest piece of street behind a bridge that is drawn as part of it (m).
APPROACH_M = 60
OPEN_M = {"Pont": 12, "Boulevard": 14, "Avenue": 12, "Quai": 9, "Chemin": 5}


@traced
def carriageway(kind, gap, kerbed):
    """The width (m) that a way is drawn: from wall to wall, less its pavements."""
    if gap is None:
        return OPEN_M.get(kind, 6)
    if kerbed and gap >= 11:
        return round(min(gap - 7, 16), 1)
    return round(min(max(gap * 0.9, 1.5), 20), 1)


@traced
def streets(cache):
    """The atlas's streets: (id, kind, metric line, width between the walls or None)."""
    blocks = [g.boundary for _, g in atlas(cache, "Vasserot_Ilots")]
    tree = STRtree(blocks)
    out = []
    for record, geometry in atlas(cache, "VASSEROT_VOIES"):
        for line in shapely.get_parts(geometry):
            line = line.simplify(0.2)
            if line.length > 1:
                kind = record["TYPE"].replace("Petit Pont", "Pont")
                out.append((record["ROWID"], kind, line, measure(line, blocks, tree)))
    return out


@traced
def approaches(ways):
    """The ids of the short pieces that carry a bridge straight on into the street behind it. The
    game's Seine is wider than the atlas's in places, so those are bridges too, and none of
    them stops short of the bank."""
    ends = []
    for _, kind, line, _ in ways:
        if kind == "Pont":
            points = np.array(line.coords)
            ends += [(points[0], points[0] - points[-1]), (points[-1], points[-1] - points[0])]
    found = set()
    for ident, kind, line, _ in ways:
        if kind == "Pont" or line.length > APPROACH_M:
            continue
        points = np.array(line.coords)
        for near, far in ((points[0], points[-1]), (points[-1], points[0])):
            for end, along in ends:
                on = far - near
                straight = np.dot(on, along) > np.linalg.norm(on) * np.linalg.norm(along) * 0.82
                if straight and np.hypot(*(near - end)) < 1.5:
                    found.add(ident)
    return found


@traced
def atlas_houses(cache, ways, first):
    """The atlas's buildings: (id, first year, height, metric polygons). One that stands only on
    streets opened since (`first`) came with them."""
    tree = STRtree([line for _, _, line, _ in ways])
    out = []
    for record, geometry in atlas(cache, "BATI"):
        if record["BATI"] != 1:
            continue
        parts = _polygons(geometry)
        if not parts:
            continue
        ident = record["ROWID"]
        area = sum(p.area for p in parts)
        roll = (ident * 2654435761 % 2**32) / 2**32
        reach = shapely.union_all(parts).buffer(9)
        near = tree.query(reach, predicate="intersects")
        fronts = [ways[i][3] or OPEN_M.get(ways[i][1], 6) for i in near]
        start = min(
            (first.get(ways[i][0], ATLAS_FROM) for i in near), default=ATLAS_FROM
        )
        if fronts and area > 25:
            # Most houses of the middle stood to the limit, under a roof of a storey or two.
            height = cornice_m(max(fronts)) * (0.78 + 0.22 * roll) + 3.5
        elif area > 25:
            height = 6 + 7 * roll
        else:
            height = 3 + 3 * roll
        out.append((ident, start, round(height, 1), parts))
    return out


def _spread(x, y):
    """A key that keeps places near each other together (a Z curve of 40 m squares)."""
    a, b = int(x // 40), int(y // 40)
    return sum(((a >> i & 1) | ((b >> i & 1) << 1)) << (2 * i) for i in range(20))


@traced
def building_frames(rows):
    """`rows` of (id, start, end, height, metric polygons) in frames of near neighbours."""
    frames, batch = [], []

    def flush():
        bounds = []
        payload = _write_pack(batch, None, bounds)
        frames.append((bounds[0], payload))
        batch.clear()

    middle = lambda r: r[4][0].centroid
    for ident, start, end, height, parts in sorted(
        rows, key=lambda r: _spread(middle(r).x, middle(r).y)
    ):
        geometry = degrees(shapely.MultiPolygon(parts))
        shape = _record(json.loads(shapely.to_geojson(geometry)))
        if shape is None:
            continue
        batch.append([ident, start, end, *shape, height, 0, 0, 0, 0, 0, 0, 0, 0])
        if len(batch) == 256:
            flush()
    if batch:
        flush()
    return frames


@traced
def append(layer, bake):
    """Runs `bake(assets, data)` in a scratch folder and appends its packs to the layer's."""
    ending = {"buildings": "ohb", "roads": "rds"}[layer]
    index_path = DATA / layer / "index.json"
    index = json.loads(index_path.read_bytes())[: WORLD[layer]]
    folder = ARGS.assets / f"osm-{layer}"
    for old in folder.glob(f"*.{ending}"):
        if int(old.stem) >= WORLD[layer]:
            old.unlink()
    with tempfile.TemporaryDirectory() as scratch:
        scratch = Path(scratch)
        for assets in bake(scratch):
            new = json.loads((assets / "index.json").read_bytes())
            for k in range(len(new)):
                pack = (assets / f"{k}.{ending}").read_bytes()
                (folder / f"{len(index) + k}.{ending}").write_bytes(pack)
            index += new
    index_path.write_bytes(json.dumps(index, separators=(",", ":")).encode() + b"\n")
    print(layer, len(index) - WORLD[layer], "packs")


@traced
def standing(box):
    """The dated OpenStreetMap buildings already in the worldwide packs, metric, as one tree."""
    index = json.loads((DATA / "buildings/index.json").read_bytes())
    shapes, spans = [], []
    unpack = zstandard.ZstdDecompressor()
    from bake_street_detail import _road_frames

    for k, b in enumerate(index[: WORLD["buildings"]]):
        if b[0] > box[2] or b[2] < box[0] or b[1] > box[3] or b[3] < box[1]:
            continue
        pack = (ARGS.assets / f"osm-buildings/{k}.ohb").read_bytes()
        for _, _, raw in _road_frames(pack):
            for r in json.loads(unpack.stream_reader(raw).read()):
                x, y = r[3], r[4]
                if not (box[0] < x < box[2] and box[1] < y < box[3]):
                    continue
                for rings in r[5]:
                    ring = [((x + a) / 1e7, (y + b) / 1e7) for a, b in rings[0]]
                    shape = shapely.Polygon(ring)
                    if shape.is_valid:
                        shapes.append(metric(shape))
                        spans.append((r[1], r[2]))
    print(len(shapes), "dated OpenStreetMap outlines in Paris")
    return shapes, spans


@traced
def bake(cache):
    ways = streets(cache)
    now, years = today_streets(cache), opened(cache)
    first = first_years(now, years, ways)
    new_streets = cuts(now, years, ways)
    print(len(first), "atlas lines dated,", len(new_streets), "pieces of new streets")
    houses = atlas_houses(cache, ways, first)
    shapes, spans = standing([22200000, 488000000, 24800000, 489200000])
    tree = STRtree(shapes)

    def taken(parts, start, end):
        """Whether dated OpenStreetMap outlines of these years cover half of `parts`."""
        whole = shapely.MultiPolygon(parts)
        if not whole.is_valid:
            whole = shapely.union_all(parts)
        found = [
            i
            for i in tree.query(whole, predicate="intersects")
            if spans[i][0] < end and spans[i][1] > start
        ]
        cover = shapely.union_all([shapes[i] for i in found]) if found else None
        return cover is not None and whole.intersection(cover).area > whole.area / 2

    today = apur(cache)
    late = later_streets(now, years, ways, today)
    print(sum(map(len, late.values())), "streets opened since", STREETS_UNTIL)
    lines = ",\n".join(
        f'"{year}": {json.dumps(names, ensure_ascii=False)}'
        for year, names in sorted(late.items())
    )
    STREET_YEARS.write_text("{\n" + lines + "\n}\n")
    whole = [shapely.union_all(parts) for *_, parts in today]
    survivors = STRtree(whole)
    paths = [
        line.buffer(wide / 2, cap_style="flat") for _, _, wide, line in new_streets
    ]
    path_tree = STRtree(paths)
    old = []
    for i, start, height, parts in houses:
        if taken(parts, start, HAUSSMANN):
            continue
        shape = shapely.union_all(parts)
        # One that still stands has its measured height. One that made way for a new house or
        # street before Haussmann's went then.
        end, standing_m2, clear = HAUSSMANN, 0, None
        for k in survivors.query(shape, predicate="intersects"):
            _, year, h, _ = today[k]
            shared = shape.intersection(whole[k]).area / shape.area
            if year <= ATLAS_DRAWN and shared > max(0.6, standing_m2):
                height, standing_m2 = h, shared
            elif ATLAS_DRAWN < year <= BEFORE_HAUSSMANN and shared > 0.3:
                end = min(end, year)
        for k in path_tree.query(shape, predicate="intersects"):
            end = min(end, new_streets[k][1])
            clear = paths[k] if clear is None else clear.union(paths[k])
        old.append((VASSEROT_ID + 4 * i, start, end, height, parts))
        if clear is not None:
            rest = _polygons(shape.difference(clear))
            if sum(p.area for p in rest) > 40:
                old.append((VASSEROT_ID + 4 * i, end, HAUSSMANN, height, rest))
    drawn = shapely.union_all([p for *_, parts in houses for p in parts]).buffer(0)
    # The ground the atlas draws the houses of, courts and all.
    middle = drawn.buffer(15).buffer(-15)
    shapely.prepare(middle)
    dated = []
    for i, year, h, parts in today:
        start = max(year, ATLAS_FROM)
        early = start <= ATLAS_DRAWN or BEFORE_HAUSSMANN < start < HAUSSMANN
        if early and middle.contains(parts[0].representative_point()):
            start = HAUSSMANN
        if not taken(parts, start, PRESENT):
            dated.append((APUR_ID + 4 * (i % 10**9), start, PRESENT, h, parts))
    print(len(old), "houses of the atlas,", len(dated), "of today's")

    def buildings(scratch):
        for name, rows in (("old", old), ("today", dated)):
            out = scratch / name
            out.mkdir()
            bundle_roads(building_frames(rows), out, out, extension="ohb")
            yield out

    def roads(scratch):
        out = scratch / "roads"
        writer = RoadWriter(scratch / "rows.db")
        carried = approaches(ways)
        print(len(carried), "pieces of street carry a bridge on")
        for ident, kind, line, gap in ways:
            points = [[round(x * 1e7), round(y * 1e7)] for x, y in degrees(line).coords]
            crossing = int(kind == "Pont" or ident in carried)
            start = first.get(ident, ATLAS_FROM)
            for span in ((start, SIDEWALKS_FROM), (SIDEWALKS_FROM, STREETS_UNTIL)):
                width = carriageway(kind, gap, span[0] >= SIDEWALKS_FROM)
                # Set in stone but for the lanes and roads of the outskirts.
                tone = 4 if kind in ("Chemin", "Sentier") else 2
                style = [width, tone, crossing, 0, 0]
                writer.line(VASSEROT_ID + 4 * ident, span, style, points)
        for ident, year, wide, line in new_streets:
            points = [[round(x * 1e7), round(y * 1e7)] for x, y in degrees(line).coords]
            span = (year, STREETS_UNTIL)
            writer.line(
                CUT_ID + 4 * ident,
                span,
                [carriageway("", wide, True), 2, 0, 0, 0],
                points,
            )
        writer.finish(out, out)
        yield out

    append("buildings", buildings)
    append("roads", roads)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=["fetch", "bake"])
    parser.add_argument("cache", type=Path)
    parser.add_argument("--assets", type=Path, default=ASSETS)
    ARGS = parser.parse_args()
    {"fetch": fetch, "bake": bake}[ARGS.step](ARGS.cache)
