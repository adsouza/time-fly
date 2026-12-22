#!/usr/bin/env python3
"""The University of Waterloo's surveyed buildings, water, trees and paths
(`data/landmarks/sites/waterloo.json`), from OpenStreetMap through Overture Maps.

    uv run --with pyarrow --with shapely tools/bakers/bake_waterloo.py fetch CACHE
    uv run --with pyarrow --with shapely tools/bakers/bake_waterloo.py bake CACHE

`fetch` saves the campus's features of one Overture release as JSON; `bake` turns them into the
site file. The campus is five landmarks on one grid (the core buildings' own, 26.6 degrees off
north), each a rectangle of `SITES` with its features in metres from its own centre.

A building is a list of blocks, `{"lo", "hi", "at": [[x, z, base], ...]}`: a flat-roofed prism
between two heights. `base` is how high a taller or equal neighbour block of the same building
covers the wall that runs from that corner to the next, so the model draws windows only on wall
in the open air. Floors come from the survey where it has them; `BUILDINGS` holds what it lacks
(opening years, facades, and floors for the buildings mapped without them).
"""

import argparse
import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/bake"))
from timefly_bake.log import traced  # noqa: E402

RELEASE = "2026-11-18.0"
BBOX = (-80.5600, 43.4630, -80.5330, 43.4810)
LAYERS = {
    "buildings": ("building", "building_part"),
    "base": ("water", "land"),
    "transportation": ("segment",),
}
OUT = ROOT / "data/landmarks/sites/waterloo.json"

ORIGIN = (43.4715, -80.5430)
YAW_DEG = 63.4
# Each landmark's rectangle on the campus grid: [x0, z0, x1, z1] in metres from the origin.
SITES = {
    "university-of-waterloo": (-250, -406, 298, 502),
    "waterloo-east-campus": (298, -160, 486, 44),
    "waterloo-lakeside": (-352, -406, -250, 30),
    "waterloo-church-colleges": (-506, 30, -250, 478),
    "waterloo-student-village": (-614, -366, -352, -160),
}
ACADEMIC_FLOOR_M = 4.0
RESIDENCE_FLOOR_M = 3.1

# The survey's name (or a prefix of it): the year it opened, its facade in the model, and its
# floors where the survey has none. Sources and estimates: data/landmarks/README.md.
BUILDINGS = {
    "Douglas Wright Engineering": (1958, "buff", None),
    "Physics": (1960, "buff", None),
    "Engineering 2": (1961, "buff", None),
    "Engineering 3": (1962, "buff", None),
    "Modern Languages": (1962, "buff", None),
    "Earth Sciences & Chemistry": (1965, "buff", None),
    "Biology 1": (1965, "buff", None),
    "Biology 2": (1968, "buff", None),
    "Dana Porter Library": (1965, "library", None),
    "Arts Lecture Hall": (1965, "buff", 2),
    "Environment 1": (1967, "buff", None),
    "J. R. Coutts": (1967, "concrete", None),
    "Mathematics & Computer": (1968, "fins", None),
    "Student Life Centre": (1968, "brown", None),
    "South Campus Hall": (1968, "concrete", 3),
    "Physical Activities Complex": (1968, "brown", None),
    "Health Services": (1968, "buff", None),
    "Central Services": (1966, "buff", 2),
    "General Services Complex": (1966, "buff", None),
    "Commisary": (1966, "buff", None),
    "Energy Research Centre": (1983, "brown", 2),
    "J. G. Hagey Hall": (1969, "brown", None),
    "Carl A. Pollock Hall": (1971, "brown", None),
    "Chemistry 2": (1971, "buff", None),
    "University Club": (1971, "brown", 1),
    "Ira G. Needles Hall": (1972, "brown", None),
    "B.C. Matthews Hall": (1972, "brown", None),
    "Psychology, Anthropology": (1973, "brown", None),
    "Environment 2": (1981, "brown", None),
    "Federation Hall": (1985, "steel", None),
    "William G. Davis": (1988, "panel", None),
    "East Campus": (1990, "steel", None),
    "Tatham Centre": (2003, "stone", 3),
    "Lyle S. Hallman": (2003, "brick", None),
    "Centre for Environmental": (2003, "stone", None),
    "Engineering 5": (2010, "frit", None),
    "Mathematics 3": (2011, "brick", None),
    "Environment 3": (2011, "glass", None),
    "Engineering 6": (2011, "glass", None),
    "Mike & Ophelia": (2012, "honeycomb", None),
    "Science Teaching Complex": (2015, "glass", None),
    "Applied Health Sciences Expansion": (2016, "brick", None),
    "Pearl Sullivan": (2018, "frit", None),
    "Autonomous Vehicle": (2019, "steel", None),
    "SLC/PAC expansion": (2021, "glass", None),
    "Skén:nen": (2023, "timber", 1),
    # The church colleges.
    "St. Jerome's University Residence": (2016, "stone", None),
    "St. Jerome's Academic Centre": (2016, "stone", 2),
    "St. Jerome's": (1962, "buff", 3),
    "Renison": (1962, "brown", 3),
    "United College Graduate": (1990, "brown", None),
    "United College Green Wing": (2017, "stone", None),
    "United College": (1963, "buff", None),
    "Conrad Grebel": (1964, "buff", 3),
    # Student Village 1 and its houses.
    "Student Village": (1965, "brown", 2),
    **{f"{q} {n}": (1965, "brown", 4) for q in ("North", "East", "South", "West") for n in range(1, 7)},
}
# The year a building's last floors were done, where they followed its opening.
TOPPED = {"Dana Porter Library": 1970}
RESIDENCES = ("St. Jerome's University Residence", "United College G", "Student Village",
              "North ", "East 1", "East 2", "East 3", "East 4", "East 5", "East 6", "South 1",
              "South 2", "South 3", "South 4", "South 5", "South 6", "West ")
# The survey gives these a wrong floor count.
FLOORS = {"Dana Porter Library": 10, "Student Village": 2, "East Campus Hall": 1,
          "Conrad Grebel": 3, "United College Green Wing": 4}
UNNAMED = (1968, "buff", 1)
# Survey parts younger than their building: the footbridge from Engineering 3 over the railway.
PART_YEARS = {"fd7520b0-cab9-3a9e-b128-3f78d4689674": 2018}
# Free-standing roofs: the canopies of the light rail stop and its bus platforms.
CANOPY = (2019, "steel", 1)
# Metres a line is drawn wide in a stage before the street survey's Present.
PATH_WIDTH_M = {"unclassified": 7.6, "tertiary": 7.6, "secondary": 13.0, "service": 4.6,
                "cycleway": 2.8, "footway": 2.4, "path": 2.0, "steps": 2.4}
MIN_BLOCK_M2 = 9.0
CREEK_M = 4.5
TREE_SPACING_M = 10.0


def _grid():
    a = math.radians(YAW_DEG)
    return math.sin(a), math.cos(a)


def _scale():
    return 111_320 * math.cos(math.radians(ORIGIN[0])), 111_132


def _anchor(site):
    """The latitude and longitude of a site's centre."""
    x0, z0, x1, z1 = SITES[site]
    x, z = (x0 + x1) / 2, (z0 + z1) / 2
    s, c = _grid()
    east, north = x * s + z * c, x * c - z * s
    kx, ky = _scale()
    return round(ORIGIN[0] + north / ky, 6), round(ORIGIN[1] + east / kx, 6)


@traced
def fetch(cache):
    import pyarrow.compute as pc
    import pyarrow.fs as pafs
    import pyarrow.parquet as pq
    import shapely.wkb
    from shapely.geometry import mapping

    fs = pafs.S3FileSystem(anonymous=True, region="us-west-2")
    keep = ("id", "names", "class", "subclass", "subtype", "height", "num_floors", "min_floor",
            "building_id")

    def rows(path):
        f = pq.ParquetFile(fs.open_input_file(path))
        names = {f.metadata.schema.column(i).path: i for i in range(f.metadata.num_columns)}
        for g in range(f.metadata.num_row_groups):
            group = f.metadata.row_group(g)
            edge = lambda n: group.column(names[f"bbox.{n}"]).statistics
            if (edge("xmin").min > BBOX[2] or edge("xmax").max < BBOX[0]
                    or edge("ymin").min > BBOX[3] or edge("ymax").max < BBOX[1]):
                continue
            t = f.read_row_group(g)
            b = t.column("bbox").combine_chunks()
            mask = pc.and_(
                pc.and_(pc.less_equal(b.field("xmin"), BBOX[2]), pc.greater_equal(b.field("xmax"), BBOX[0])),
                pc.and_(pc.less_equal(b.field("ymin"), BBOX[3]), pc.greater_equal(b.field("ymax"), BBOX[1])))
            for r in t.filter(mask).to_pylist():
                out = {k: r[k] for k in keep if r.get(k) is not None}
                if "names" in out:
                    out["names"] = {"primary": out["names"].get("primary")}
                yield {**out, "geom": mapping(shapely.wkb.loads(r["geometry"]))}

    cache.mkdir(parents=True, exist_ok=True)
    for theme, kinds in LAYERS.items():
        for kind in kinds:
            root = f"overturemaps-us-west-2/release/{RELEASE}/theme={theme}/type={kind}"
            files = [i.path for i in fs.get_file_info(pafs.FileSelector(root)) if i.path.endswith("parquet")]
            found = [r for path in sorted(files) for r in rows(path)]
            (cache / f"{kind}.json").write_text(json.dumps(found))
            print(kind, len(found), flush=True)


@traced
def bake(cache):
    from shapely import STRtree, prepare
    from shapely.affinity import affine_transform
    from shapely.geometry import LineString, Point, Polygon, box, shape
    from shapely.ops import unary_union

    s, c = _grid()
    kx, ky = _scale()
    lat, lon = ORIGIN

    def layer(kind):
        m = [s * kx, c * ky, c * kx, -s * ky, -s * lon * kx - c * lat * ky, -c * lon * kx + s * lat * ky]
        return [(r, affine_transform(shape(r["geom"]), m))
                for r in json.loads((cache / f"{kind}.json").read_text())]

    def polygons(g):
        if g.geom_type == "Polygon":
            return [g]
        return [q for p in getattr(g, "geoms", ()) for q in polygons(p)]

    def lines(g):
        if g.geom_type == "LineString":
            return [g] if g.length > 1.0 else []
        return [q for p in getattr(g, "geoms", ()) for q in lines(p)]

    def solid(g):
        """`g` as polygons without holes: a courtyard is cut open by a line through it."""
        out = []
        for p in polygons(g):
            if not p.interiors:
                out.append(p)
                continue
            x = Polygon(p.interiors[0]).centroid.x
            x0, z0, x1, z1 = p.bounds
            out += solid(p.intersection(box(x0 - 1, z0 - 1, x, z1 + 1)))
            out += solid(p.intersection(box(x, z0 - 1, x1 + 1, z1 + 1)))
        return out

    def tidy(g):
        return g.buffer(-0.4, join_style="mitre").buffer(0.4, join_style="mitre")

    def of(name, table):
        return next((v for k, v in table.items() if (name or "").startswith(k)), None)

    def massing(record, shape_, parts):
        """The building's flat blocks, `(polygon, lo, hi, year or name of the part)`,
        that share no ground."""
        name = (record.get("names") or {}).get("primary")
        fact = of(name, BUILDINGS) or (CANOPY if record.get("class") == "roof" else UNNAMED)
        storey = RESIDENCE_FLOOR_M if (name or "").startswith(RESIDENCES) else ACADEMIC_FLOOR_M
        floors = of(name, FLOORS) or record.get("num_floors") or fact[2]
        whole = floors * storey if floors else max(record.get("height") or 0, storey)
        if parts:
            whole = min([whole] + [(p.get("num_floors") or floors or 1) * storey
                                    for p, _ in parts if not p.get("min_floor")])
        raised = [(PART_YEARS.get(p["id"]) or (p.get("names") or {}).get("primary"), g, (p.get("min_floor") or 0) * storey,
                   (p.get("num_floors") or floors or 1) * storey) for p, g in parts]
        on_ground = sorted((r for r in raised if not r[2]), key=lambda r: (-r[3], -r[1].area))
        # What no part covers; the ground under a raised part (a bridge, an overhang) stays open.
        rest = shape_.difference(unary_union([r[1] for r in raised if r[2]]).buffer(0.05))
        on_ground.append((None, rest, 0.0, whole))
        taken, out = Polygon(), []
        for part, g, lo, hi in on_ground:
            free = tidy(g.difference(taken.buffer(0.05)))
            taken = unary_union([taken, g])
            out += [(q, lo, hi, part) for q in solid(free) if q.area > MIN_BLOCK_M2]
        out += [(q, lo, hi, part) for part, g, lo, hi in raised if lo and hi > lo for q in solid(g)]
        return name, storey, fact, out

    def corners(block, blocks, tree):
        """The block's outline with each wall's covered height, split where that changes."""
        polygon, lo, hi, _ = block
        ring = list(polygon.simplify(0.35).exterior.coords)[:-1]
        if Polygon(ring).exterior.is_ccw:
            ring.reverse()
        out = []
        for a, b in zip(ring, ring[1:] + ring[:1]):
            length = math.dist(a, b)
            if length < 0.05:
                continue
            along = ((b[0] - a[0]) / length, (b[1] - a[1]) / length)
            n = max(1, round(length / 1.5))
            covered = []
            for i in range(n):
                t = (i + 0.5) / n * length
                p = Point(a[0] + along[0] * t, a[1] + along[1] * t)
                side = [Point(p.x + k * along[1], p.y - k * along[0]) for k in (0.7, -0.7)]
                outside = next((q for q in side if not polygon.contains(q)), side[0])
                covered.append(max((min(blocks[k][2], hi) for k in tree.query(outside)
                                    if blocks[k] is not block and blocks[k][1] <= lo + 0.1
                                    and blocks[k][0].contains(outside)), default=lo))
            start = 0
            for i in range(1, n + 1):
                if i == n or covered[i] != covered[start]:
                    t = start / n * length
                    out.append([a[0] + along[0] * t, a[1] + along[1] * t, covered[start]])
                    start = i
        return out

    def plant(polygon):
        """A machine room: the largest box of the grid's own axes well inside the roof."""
        best = None
        inner = polygon.buffer(-3.5)
        if polygon.area < 420 or inner.is_empty:
            return None
        for p in (inner.representative_point(), inner.centroid):
            for w, d in ((26, 11), (11, 26), (18, 9), (9, 18), (11, 7), (7, 11)):
                if inner.contains(box(p.x - w / 2, p.y - d / 2, p.x + w / 2, p.y + d / 2)) and (
                        best is None or w * d > best[2] * best[3]):
                    best = [p.x, p.y, w, d]
        return best

    parts = {}
    for r, g in layer("building_part"):
        parts.setdefault(r["building_id"], []).append((r, g))
    buildings = [(r, g) for r, g in layer("building") if g.area > 30]
    # The survey also holds outlines round whole clusters of the village's named houses.
    houses = unary_union([g for r, g in buildings if (r.get("names") or {}).get("primary")])
    everything = [massing(r, g, parts.get(r["id"], ())) for r, g in buildings
                  if (r.get("names") or {}).get("primary") or g.intersection(houses).area < 0.3 * g.area]
    # An unnamed link stands from the year of the newest building it joins.
    named = [(unary_union([b[0] for b in blocks]), fact[0]) for name, _, fact, blocks in everything
             if name and blocks]
    near_named = STRtree([g for g, _ in named])
    for k, (name, storey, fact, blocks) in enumerate(everything):
        if not name and blocks:
            here = unary_union([b[0] for b in blocks]).buffer(1.0)
            year = max([fact[0]] + [named[i][1] for i in near_named.query(here, "intersects")])
            everything[k] = name, storey, (year, *fact[1:]), blocks
    built = unary_union([q for *_, blocks in everything for q, lo, _, _ in blocks if not lo])
    paths = [(r, g) for r, g in layer("segment")
             if r.get("subtype") == "road" and r.get("class") in PATH_WIDTH_M
             and r.get("subclass") not in ("parking_aisle", "sidewalk", "crosswalk", "driveway")]
    water = [g for _, g in layer("water") if g.geom_type in ("Polygon", "MultiPolygon") and g.area > 200]
    water += [g.buffer(CREEK_M / 2, cap_style="flat") for r, g in layer("water")
              if (r.get("names") or {}).get("primary") == "Laurel Creek" and g.geom_type == "LineString"]
    water = unary_union(water).difference(built.buffer(1.0))
    land = layer("land")
    trees = [(g.x, g.y) for r, g in land if g.geom_type == "Point" and r.get("class") == "tree"]
    woods = unary_union([g for r, g in land if r.get("class") in ("wood", "forest")])

    sites = {}
    for site, rect in SITES.items():
        frame = box(*rect).buffer(-0.5, join_style="mitre")
        x0, z0, x1, z1 = rect
        cx, cz = (x0 + x1) / 2, (z0 + z1) / 2
        at = lambda x, z: [round(x - cx, 1), round(z - cz, 1)]
        out = {"buildings": [], "water": [], "trees": [], "paths": []}
        for name, storey, (year, facade, _), blocks in everything:
            here = [b for b in blocks if b[0].intersection(frame).area > MIN_BLOCK_M2]
            if not here or max(b[0].intersection(frame).area / b[0].area for b in here) < 0.5:
                continue
            tree = STRtree([b[0] for b in blocks])
            rows = []
            for b in here:
                ring = corners(b, blocks, tree)
                if not frame.contains(b[0]):
                    cut = [q for q in solid(b[0].intersection(frame)) if q.area > MIN_BLOCK_M2]
                    ring = [[*p, b[1]] for q in cut[:1] for p in list(q.exterior.coords)[:-1]]
                row = {"lo": round(b[1], 1), "hi": round(b[2], 1),
                       "at": [[*at(x, z), round(base, 1)] for x, z, base in ring]}
                if b[3] == "SLC/PAC expansion":
                    row["from"], row["facade"] = BUILDINGS[b[3]][:2]
                elif isinstance(b[3], int):
                    row["from"] = b[3]
                if not b[1] and (p := plant(b[0].intersection(frame))):
                    row["plant"] = [*at(p[0], p[1]), p[2], p[3]]
                rows.append(row)
            topped = {"topped": TOPPED[name]} if name in TOPPED else {}
            out["buildings"].append({"name": name or "", "from": year, **topped, "facade": facade,
                                     "storey": storey, "blocks": rows})
        out["buildings"].sort(key=lambda b: (b["from"], b["name"], b["blocks"][0]["at"][0]))
        for p in solid(water.intersection(frame)):
            ring = list(p.simplify(0.8).exterior.coords)[:-1]
            if p.area > 30 and len(ring) > 2:
                out["water"].append([at(*q) for q in ring])
        near = built.intersection(frame.buffer(20))
        keep_off = unary_union([near.buffer(2.5), water.intersection(frame).buffer(1.0)])
        wood, indoors = woods.intersection(frame), near.buffer(0.3)
        inner = frame.buffer(-6)
        for g in (inner, wood, keep_off):
            prepare(g)
        spots = [p for p in trees if inner.contains(Point(p)) and not keep_off.contains(Point(p))]
        for j in range(int((z1 - z0) / TREE_SPACING_M)):
            for i in range(int((x1 - x0) / TREE_SPACING_M)):
                wobble = ((i * 7 + j * 13) % 9 - 4) * 0.7, ((i * 11 + j * 5) % 9 - 4) * 0.7
                p = (x0 + (i + 0.5) * TREE_SPACING_M + wobble[0], z0 + (j + 0.5) * TREE_SPACING_M + wobble[1])
                if wood.contains(Point(p)) and inner.contains(Point(p)) and not keep_off.contains(Point(p)):
                    spots.append(p)
        out["trees"] = [at(*p) for p in sorted(spots)]
        for r, g in paths:
            width = PATH_WIDTH_M[r["class"]]
            clear = g.intersection(frame.buffer(-width)).difference(indoors)
            for l in lines(clear):
                out["paths"].append({"width": width, "at": [at(*p) for p in l.simplify(0.8).coords]})
        out["paths"].sort(key=lambda p: (-p["width"], p["at"]))
        sites[site] = out
        faces = sum(len(b["at"]) for f in out["buildings"] for b in f["blocks"])
        print(site, "anchor", _anchor(site), "size", (x1 - x0, z1 - z0), "buildings", len(out["buildings"]),
              "walls", faces, "trees", len(out["trees"]), "paths", len(out["paths"]), "water", len(out["water"]))
    OUT.write_text(json.dumps({
        "source": f"OpenStreetMap contributors (ODbL 1.0) through Overture Maps {RELEASE}",
        "sites": sites}, separators=(",", ":")) + "\n")
    print(OUT, OUT.stat().st_size)


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("step", choices=("fetch", "bake"))
    parser.add_argument("cache", type=Path)
    args = parser.parse_args()
    (fetch if args.step == "fetch" else bake)(args.cache)


if __name__ == "__main__":
    main()
