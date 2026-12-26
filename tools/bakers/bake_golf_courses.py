# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy","pyarrow","fsspec","aiohttp","requests","shapely==2.2.0","zstandard==0.25.0"]
# ///
"""Golf courses (`modern-golf/N.glf` packs and their index, `data/golf/index.json`).

Tony, 2026-12-26: "We should add golf courses to the game." Every course OpenStreetMap maps is
here, where it is, with its own fairways, greens, tees, bunkers and ponds where those are mapped.
About half the courses are mapped as an outline alone; those get holes laid out inside it.

The shapes come from the Overture base theme's land use, subtype `golf`. The game paints strokes
(a capsule with its own half width at each end), so every shape is baked to strokes: a green, a
tee or a bunker to one, a fairway or a pond to a chain down its middle.

A course's opening year is OpenStreetMap's `start_date`, else Wikidata's opening or founding year
(by the course's `wikidata` tag, or an item of a like name at the place), else none; the years
checked by hand in `data/golf/course_years.json` win over both. Few courses have one, so each row
also says how early its country's courses were built (`COHORTS`), and the game decides from that
when an undated course appears (`crates/timefly_core/src/settlement/city/golf.rs`).

A pack is a `TRD1` pack (`crates/timefly_settlement/src/survey.rs`): its frames' 32-byte bounds
hold their courses' strokes. A frame's Zstandard payload is `GC1`, `u32` counts of its courses and
strokes, the course rows, then the strokes by column in course order (little-endian):

* course, 16 bytes: `i32` latitude and `i32` longitude (1e-7 degree) of its middle, `i16` first
  year (0 unknown), `i16` last year (0 still there), `u8` cohort, `u8` flags (bit 0: laid out
  here, not mapped), `u16` strokes.
* strokes: `u8` kinds (0 fairway, 1 green, 2 tee, 3 bunker, 4 water); then `i16` east and north of
  the first end, `i16` east and north from it to the second end (0.25 m); then `u8` half width at
  each end (0.5 m).

    uv run --script tools/bakers/bake_golf_courses.py fetch CACHE_DIR [--release R]
    uv run --script tools/bakers/bake_golf_courses.py bake CACHE_DIR ASSETS

The map data is © OpenStreetMap contributors (ODbL 1.0), via Overture Maps; years also from
Wikidata (CC0); countries from Natural Earth (public domain).
"""

import argparse
import itertools
import json
import math
import re
import struct
import sys
import time
import unicodedata
import urllib.parse
import urllib.request
from collections import Counter, defaultdict
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from pathlib import Path

import numpy as np
import shapely
import zstandard

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/bake"))
from timefly_bake.log import traced

RELEASE = "2026-11-18.0"
COUNTRIES = (
    "https://raw.githubusercontent.com/nvkelso/natural-earth-vector/v5.1.2/geojson/"
    "ne_50m_admin_0_countries.geojson"
)
SPARQL = "https://query-next.wikidata.org/sparql"
USER_AGENT = "timefly-golf-bake/1.0 (offline map bake for a game)"

FAIRWAY, GREEN, TEE, BUNKER, WATER = range(5)
CLASSES = {
    "fairway": FAIRWAY,
    "driving_range": FAIRWAY,
    "green": GREEN,
    "tee": TEE,
    "bunker": BUNKER,
    "water_hazard": WATER,
    "lateral_water_hazard": WATER,
}
# The smallest shape drawn, by kind (m²).
MIN_AREA = (300.0, 60.0, 45.0, 30.0, 80.0)
# Countries where more than half of the courses with a known year stood by 1974 (cohort 0) and by
# 1991 (cohort 1), of those with eight dated courses or more; every other country is cohort 2.
COHORTS = (
    {
        "United States of America",
        "United Kingdom",
        "Ireland",
        "Canada",
        "Australia",
        "New Zealand",
        "South Africa",
        "Argentina",
    },
    {"Japan", "France", "Sweden", "Italy", "Denmark", "India"},
)
# No undated course is drawn before this, so its frames need not load earlier.
UNDATED_FROM = 1900
END_OPEN = 9999
# Courses the game models as landmarks: (lat, lon, metres).
MODELLED = ((48.7525, 2.0755, 1500.0),)
M_PER_DEG = 111_320.0
COURSE = struct.Struct("<iihhBBH")
COURSES_PER_FRAME = 5
FRAMES_PER_PACK = 16
STOP_WORDS = {
    "golf",
    "club",
    "course",
    "courses",
    "links",
    "country",
    "and",
    "of",
    "g",
    "c",
    "gc",
    "cc",
    "de",
    "du",
    "la",
    "le",
    "les",
    "des",
    "et",
    "golfklubb",
    "golfbana",
    "golfclub",
    "golfplatz",
    "golfpark",
    "golfe",
    "parcours",
    "banan",
    "klubb",
    "association",
    "resort",
    "at",
    "the",
    "royal",
}


# --- fetch ---------------------------------------------------------------------------------------


@traced
def fetch(cache, release):
    import fsspec
    import pyarrow as pa
    import pyarrow.compute as pc
    import pyarrow.parquet as pq
    from timefly_bake import overture

    fs = fsspec.filesystem("https", client_kwargs={"trust_env": True})
    shapes = cache / "shapes"
    shapes.mkdir(parents=True, exist_ok=True)

    def one(key):
        out = shapes / (Path(key).stem + ".parquet")
        if out.exists():
            return
        file = pq.ParquetFile(
            fs.open(f"{overture.HOST}/{key}", block_size=1 << 20), pre_buffer=True
        )
        meta, tables = file.metadata, []
        names = [
            meta.row_group(0).column(i).path_in_schema for i in range(meta.num_columns)
        ]
        subtype = names.index("subtype")
        for g in range(meta.num_row_groups):
            stats = meta.row_group(g).column(subtype).statistics
            if (
                stats is not None
                and stats.has_min_max
                and not stats.min <= "golf" <= stats.max
            ):
                continue
            keep = pc.equal(
                file.read_row_group(g, columns=["subtype"]).column("subtype"), "golf"
            )
            if pc.any(keep).as_py():
                columns = [
                    "id",
                    "class",
                    "names",
                    "source_tags",
                    "wikidata",
                    "geometry",
                ]
                tables.append(file.read_row_group(g, columns=columns).filter(keep))
        tmp = out.with_suffix(".tmp")
        if tables:
            pq.write_table(pa.concat_tables(tables), tmp, compression="zstd")
        else:
            tmp.write_bytes(b"")
        tmp.replace(out)

    with ThreadPoolExecutor(4) as pool:
        list(pool.map(one, overture.keys(release, "base", "land_use")))

    (cache / "countries.geojson").write_bytes(get(COUNTRIES))
    items = """{?i wdt:P31/wdt:P279* wd:Q1048525} UNION {?i wdt:P641 wd:Q5377}
        UNION {?i wdt:P31 wd:Q14092}. ?i wdt:P625 ?c."""
    query_years(items, cache / "wikidata.json")
    tagged = {q for *_, q in load_shapes(cache)[0] if q and re.fullmatch(r"Q\d+", q)}
    values = " ".join(f"wd:{q}" for q in sorted(tagged - set(read_years(cache))))
    query_years(
        f"VALUES ?i {{{values}}} OPTIONAL{{?i wdt:P625 ?c}}",
        cache / "wikidata-tagged.json",
    )


@traced
def get(url, data=None, accept="*/*"):
    request = urllib.request.Request(
        url, data, {"User-Agent": USER_AGENT, "Accept": accept}
    )
    for attempt in range(4):
        try:
            with urllib.request.urlopen(request, timeout=120) as response:
                return response.read()
        except OSError:
            if attempt == 3:
                raise
            time.sleep(5 * 2**attempt)


@traced
def query_years(items, out):
    query = f"""SELECT ?i ?iLabel ?c (MIN(?f) AS ?founded) (MIN(?o) AS ?opened) (MAX(?e) AS ?end)
        WHERE {{ {items} OPTIONAL{{?i wdt:P571 ?f}} OPTIONAL{{?i wdt:P1619 ?o}}
        OPTIONAL{{?i wdt:P576 ?e}}
        SERVICE wikibase:label {{ bd:serviceParam wikibase:language "en,fr,de,es,sv,da,ja". }} }}
        GROUP BY ?i ?iLabel ?c"""
    body = urllib.parse.urlencode({"query": query, "format": "json"}).encode()
    out.write_bytes(get(SPARQL, body, "application/sparql-results+json"))


# --- the sources ---------------------------------------------------------------------------------


@traced
def load_shapes(cache):
    """The courses `(id, polygon, name, tags, wikidata id)`, and the shapes' kinds and polygons."""
    import pyarrow.parquet as pq

    courses, kinds, shapes = [], [], []
    for path in sorted((cache / "shapes").glob("*.parquet")):
        if path.stat().st_size == 0:
            continue
        table = pq.read_table(path)
        names = np.array(table.column("class").to_pylist())
        geometry = shapely.from_wkb(
            table.column("geometry").to_numpy(zero_copy_only=False)
        )
        polygon = np.isin(shapely.get_type_id(geometry), (3, 6))
        rows = np.nonzero((names == "golf_course") & polygon)[0]
        columns = (
            table.take(rows)
            .select(["id", "names", "source_tags", "wikidata"])
            .to_pydict()
        )
        for g, i, n, t, w in zip(geometry[rows], *columns.values()):
            courses.append((i, g, (n or {}).get("primary") or "", dict(t or ()), w))
        kind = np.array([CLASSES.get(n, 255) for n in names], np.uint8)
        keep = (kind != 255) & polygon
        kinds.append(kind[keep])
        shapes.append(geometry[keep])
    return courses, np.concatenate(kinds), np.concatenate(shapes)


@traced
def read_years(cache):
    """Wikidata's items: id to `(label, (lon, lat) or None, first year, last year)`."""

    def year(row, key):
        found = re.match(r"\d{4}", row.get(key, {}).get("value", ""))
        return int(found[0]) if found else None

    items = {}
    for name in ("wikidata.json", "wikidata-tagged.json"):
        path = cache / name
        if not path.exists():
            continue
        for row in json.loads(path.read_bytes())["results"]["bindings"]:
            point = re.findall(
                r"-?[\d.]+(?:E-?\d+)?", row.get("c", {}).get("value", "")
            )
            items[row["i"]["value"].rsplit("/", 1)[1]] = (
                row["iLabel"]["value"],
                (float(point[-2]), float(point[-1])) if len(point) >= 2 else None,
                year(row, "opened") or year(row, "founded"),
                year(row, "end"),
            )
    return items


def _words(name):
    plain = (
        unicodedata.normalize("NFKD", name).encode("ascii", "ignore").decode().lower()
    )
    return set(re.findall(r"[a-z0-9]+", plain)) - STOP_WORDS


def _likeness(a, b):
    """How much of the shorter name's own words the other holds."""
    a, b = _words(a), _words(b)
    return len(a & b) / min(len(a), len(b)) if a and b else 0.0


@traced
def course_years(courses, items, reviewed):
    """Each dated course's `(first year, last year)`, 0 for unknown, by its row."""
    years, tagged = {}, defaultdict(list)
    whole = re.compile(r"\b(1[4-9]\d\d|20[0-2]\d)\b")
    for i, (_, _, _, tags, item) in enumerate(courses):
        first = whole.search(tags.get("start_date") or tags.get("opening_date") or "")
        last = whole.search(tags.get("end_date") or "")
        if first or last:
            years[i] = (int(first[0]) if first else 0, int(last[0]) if last else 0)
        if item:
            tagged[item].append(i)

    def give(rows, item):
        # A club's item names one of its courses: the best named, else the largest.
        rows = [i for i in rows if i not in years]
        if rows:
            label, _, first, last = items[item]
            best = max(
                rows,
                key=lambda i: (_likeness(courses[i][2], label), courses[i][1].area),
            )
            years[best] = (first, last or 0)

    dated = {q for q, item in items.items() if item[2]}
    for item, rows in tagged.items():
        if item in dated:
            give(rows, item)
    placed = [q for q in sorted(dated - set(tagged)) if items[q][1]]
    points = shapely.points([items[q][1] for q in placed])
    tree = shapely.STRtree([c[1] for c in courses])
    near = defaultdict(list)
    for a, b in zip(*tree.query(points, predicate="dwithin", distance=0.012)):
        near[a].append(b)
    for a, rows in near.items():
        like = [i for i in rows if _likeness(courses[i][2], items[placed[a]][0]) >= 0.5]
        inside = [i for i in rows if courses[i][1].contains(points[a])]
        give(like or [i for i in inside if not courses[i][2]], placed[a])

    for row in reviewed:
        at = shapely.Point(row["lon"], row["lat"])
        rows = tree.query(at, predicate="dwithin", distance=0.03)
        rows = [i for i in rows if row["name"].lower() in courses[i][2].lower()]
        if not rows:
            raise SystemExit(f"no course for the reviewed year of {row['name']}")
        years[min(rows, key=lambda i: courses[i][1].distance(at))] = (
            row["start"] or 0,
            0,
        )
    return years


@traced
def cohorts(cache, middles):
    features = json.loads((cache / "countries.geojson").read_bytes())["features"]
    tree = shapely.STRtree(
        [shapely.from_geojson(json.dumps(f["geometry"])) for f in features]
    )
    names = [features[i]["properties"]["ADMIN"] for i in tree.nearest(middles)]
    return [
        next((k for k, group in enumerate(COHORTS) if n in group), 2) for n in names
    ]


# --- shapes to strokes ---------------------------------------------------------------------------


def _capsule(shape):
    """The stroke over a compact shape: along its longest side, with the shape's area."""
    ring = shapely.get_coordinates(shapely.minimum_rotated_rectangle(shape))
    if len(ring) < 4:
        return None
    a, b = ring[1] - ring[0], ring[2] - ring[1]
    if np.hypot(*a) < np.hypot(*b):
        a, b = b, a
    length, width = np.hypot(*a), np.hypot(*b)
    if width < 0.5:
        return None
    middle = (ring[0] + ring[2]) / 2
    half = width / 2
    run = max(length - width, 0.0)
    # An ellipse or a bean fills less than its box.
    scale = math.sqrt(min(shape.area / (math.pi * half * half + 2 * half * run), 1.0))
    reach = a / length * run / 2 * scale
    return middle - reach, middle + reach, half * scale, half * scale


def _outline(strokes):
    ends = shapely.points(np.array([[a, b] for a, b, _, _ in strokes]).reshape(-1, 2))
    halves = np.array([[p, q] for *_, p, q in strokes]).reshape(-1)
    discs = shapely.buffer(ends, halves, quad_segs=4).reshape(-1, 2)
    pairs = shapely.union(discs[:, 0], discs[:, 1])
    return shapely.union_all(shapely.convex_hull(pairs))


STEP_M = 35.0


def _chain(shape):
    """The strokes down the middle of a long shape, cut across its longest axis."""
    points = shapely.get_coordinates(shapely.minimum_rotated_rectangle(shape))
    a, b = points[1] - points[0], points[2] - points[1]
    axis = a if np.hypot(*a) >= np.hypot(*b) else b
    length = float(np.hypot(*axis))
    axis = axis / length
    across = np.array([-axis[1], axis[0]])
    own = shapely.get_coordinates(shape) @ axis
    low, high = own.min(), own.max()
    side = shapely.get_coordinates(shape) @ across
    n = max(3, round(length / STEP_M) + 1)
    inset = min(length * 0.06, 6.0)
    at = np.linspace(low + inset, high - inset, n)
    spans = shapely.linestrings(
        np.stack(
            [
                at[:, None] * axis + (side.min() - 1) * across,
                at[:, None] * axis + (side.max() + 1) * across,
            ],
            1,
        )
    )
    middles, halves = [], []
    for cut in shapely.intersection(shape, spans):
        parts = [p for p in shapely.get_parts(cut) if p.length > 1.0]
        if not parts:
            continue
        best = max(parts, key=lambda p: p.length)
        ends = shapely.get_coordinates(best)
        middles.append((ends[0] + ends[-1]) / 2)
        halves.append(best.length / 2)
    if len(middles) < 2:
        return None
    middles, halves = np.array(middles), np.array(halves)
    # A cut across a bend is wider than the fairway there.
    along = np.gradient(middles, axis=0)
    along /= np.maximum(np.hypot(along[:, 0], along[:, 1]), 1e-6)[:, None]
    halves *= np.clip(np.abs(along @ axis), 0.5, 1.0)
    # The round ends stay inside the shape's.
    for end, beyond in ((0, 1), (-1, -2)):
        gap = middles[beyond] - middles[end]
        run = np.hypot(*gap)
        if run > 1.0:
            middles[end] += gap / run * min(max(halves[end] - inset, 0.0), run * 0.8)
    keep = _thin(middles, halves)
    return [
        (middles[i], middles[j], halves[i], halves[j])
        for i, j in itertools.pairwise(keep)
    ]


def _thin(middles, halves, slack=3.0):
    """The points of a chain the straight tapered strokes between them don't give (m)."""
    rows = np.column_stack([middles, halves])
    keep = {0, len(rows) - 1}
    todo = [(0, len(rows) - 1)]
    while todo:
        a, b = todo.pop()
        if b - a < 2:
            continue
        run = rows[b, :2] - rows[a, :2]
        t = np.clip(
            (rows[a + 1 : b, :2] - rows[a, :2]) @ run / max(run @ run, 1e-6), 0, 1
        )
        off = rows[a + 1 : b] - (rows[a] + t[:, None] * (rows[b] - rows[a]))
        off = np.maximum(np.hypot(off[:, 0], off[:, 1]), np.abs(off[:, 2]))
        worst = int(off.argmax())
        if off[worst] > slack:
            middle = a + 1 + worst
            keep.add(middle)
            todo += [(a, middle), (middle, b)]
    return sorted(keep)


def _strokes_of(shape, depth=0):
    """A fairway's or a pond's strokes. A shape its strokes fill badly (a sharp dogleg, a pond
    with an arm) is halved, and each half stroked."""
    single = _capsule(shape)
    if single is None:
        return []
    out = [single]
    fill = _overlap(shape, out)
    if fill < 0.82:
        long = _chain(shape)
        if long:
            filled = _overlap(shape, long)
            if filled > fill:
                out, fill = long, filled
    if fill < 0.72 and depth < 3 and shape.area > 1200.0:
        ring = shapely.get_coordinates(shapely.minimum_rotated_rectangle(shape))
        a, b = ring[1] - ring[0], ring[2] - ring[1]
        if np.hypot(*a) < np.hypot(*b):
            ring, a, b = np.roll(ring[:4], -1, 0), b, -a
        halves = [
            shapely.Polygon([o, o + a / 2, o + a / 2 + b, o + b])
            for o in (ring[0], ring[0] + a / 2)
        ]
        parts = [
            p
            for h in halves
            for p in shapely.get_parts(shape.intersection(h))
            if p.area > 150
        ]
        cut = [
            s
            for p in parts
            if p.geom_type == "Polygon"
            for s in _strokes_of(p, depth + 1)
        ]
        if cut and _overlap(shape, cut) > fill + 0.05:
            return cut
    return out


def _overlap(shape, strokes):
    drawn = _outline(strokes)
    both = shape.intersection(drawn).area
    return both / (shape.area + drawn.area - both)


def _lay_out(shape, seed):
    """Holes laid side by side in a course mapped as its outline alone."""
    rng = np.random.default_rng(seed)
    inner = shapely.buffer(shape, -22.0)
    area = shape.area / 1e4
    if area < 1.5 or inner.is_empty:
        return []
    holes = 9 * max(1, round(area / 32)) if area > 14 else max(3, int(area / 1.6))
    ring = shapely.get_coordinates(shapely.minimum_rotated_rectangle(shape))
    a, b = ring[1] - ring[0], ring[2] - ring[1]
    if np.hypot(*a) < np.hypot(*b):
        ring, a, b = np.roll(ring[:4], -1, 0), b, -a
    long, wide = np.hypot(*a), np.hypot(*b)
    ahead, across = a / long, b / wide
    lane = min(max(math.sqrt(shape.area / holes / 4.6), 38.0), 85.0)
    runs = []
    for k in range(max(1, int(wide // lane))):
        start = ring[0] + across * (lane * (k + 0.5) + (wide % lane) / 2)
        cut = shapely.intersection(inner, shapely.LineString([start, start + a]))
        for part in shapely.get_parts(cut):
            if part.geom_type != "LineString" or part.length < 95:
                continue
            p, q = shapely.get_coordinates(part)[[0, -1]]
            n = max(1, round(part.length / 390))
            for i in range(n):
                runs.append((k + i, p + (q - p) * i / n, p + (q - p) * (i + 1) / n))
    if len(runs) > holes:
        runs = [runs[int(i * len(runs) / holes)] for i in range(holes)]
    out = []
    for turn, p, q in runs:
        if turn % 2:
            p, q = q, p
        length = np.hypot(*(q - p)) - 24
        if length < 80:
            continue
        ahead = (q - p) / np.hypot(*(q - p))
        side = np.array([-ahead[1], ahead[0]])
        tee = p + ahead * 6
        green = tee + ahead * length + side * rng.uniform(-6, 6)
        out.append((TEE, tee - ahead * 7, tee + ahead * 7, 4.0, 4.0))
        radius = rng.uniform(9, 13)
        turn = side * rng.uniform(-5, 5) + ahead * rng.uniform(-3, 3)
        out.append(
            (GREEN, green - turn, green + turn, radius, radius * rng.uniform(0.8, 1.0))
        )
        if length > 210:
            first = tee + ahead * min(length * 0.35, 130)
            last = green - ahead * (radius + 14)
            bend = (first + last) / 2 + side * rng.uniform(-14, 14)
            w = rng.uniform(13, 17, 3)
            out.append((FAIRWAY, first, bend, w[0] * 0.8, w[1]))
            out.append((FAIRWAY, bend, last, w[1], w[2] * 0.75))
            if rng.random() < 0.5:
                edge = bend + side * (w[1] + 5) * rng.choice([-1, 1])
                out.append((BUNKER, edge - ahead * 4, edge + ahead * 4, 4.0, 3.0))
        for way in (-1, 1)[: rng.integers(1, 3)]:
            spot = green - ahead * rng.uniform(0, radius) + side * way * (radius + 6)
            out.append((BUNKER, spot - ahead * 3, spot + ahead * 4, 3.5, 2.8))
    return out


# --- a course ------------------------------------------------------------------------------------


def _to_metres(lat, lon):
    scale = np.array([math.cos(math.radians(lat)) * M_PER_DEG, M_PER_DEG])
    return lambda xy: (xy - np.array([lon, lat])) * scale


def _bake_course(job):
    """One course's packed row, strokes, and bounds; `None` if it draws nothing."""
    outline_wkb, shapes, kinds, first, last, cohort, seed, may_lay_out = job
    course = shapely.from_wkb(outline_wkb)
    middle = course.centroid
    lat, lon = round(middle.y, 7), round(middle.x, 7)
    local = _to_metres(lat, lon)
    out = []
    if len(kinds):
        for kind, shape in zip(
            kinds, shapely.transform(shapely.from_wkb(shapes), local)
        ):
            for part in shapely.get_parts(shapely.make_valid(shape)):
                if part.geom_type != "Polygon" or part.area < MIN_AREA[kind]:
                    continue
                if kind in (FAIRWAY, WATER) or (part.area > 1500 and kind != TEE):
                    strokes = _strokes_of(part)
                else:
                    strokes = [s for s in [_capsule(part)] if s]
                out += [(kind, *s) for s in strokes]
    laid = may_lay_out and not any(k in (FAIRWAY, GREEN) for k, *_ in out)
    if laid:
        out += _lay_out(shapely.transform(shapely.make_valid(course), local), seed)
    rows = []
    for kind, a, b, p, q in sorted(
        out, key=lambda s: (s[0], round(s[1][0] / 60), s[1][1])
    ):
        a4, b4 = np.round(np.asarray(a) * 4), np.round(np.asarray(b) * 4)
        half = [min(max(round(h * 2), 1), 255) for h in (p, q)]
        if max(np.abs(a4).max(), np.abs(b4 - a4).max(), np.abs(b4).max()) < 32767:
            rows.append((kind, *a4.astype(int), *(b4 - a4).astype(int), *half))
    if not rows:
        return None
    rows = np.array(rows[:65535], np.int32)
    ends = np.concatenate([rows[:, 1:3], rows[:, 1:3] + rows[:, 3:5]]) / 4
    pad = rows[:, 5:].max() / 2
    low, high = ends.min(0) - pad, ends.max(0) + pad
    scale = np.array([math.cos(math.radians(lat)) * M_PER_DEG, M_PER_DEG])
    bounds = np.concatenate([[lon, lat] + low / scale, [lon, lat] + high / scale])
    head = COURSE.pack(
        round(lat * 1e7), round(lon * 1e7), first, last, cohort, int(laid), len(rows)
    )
    return head, rows, bounds, first or UNDATED_FROM, last or END_OPEN


def _frame(courses):
    rows = np.concatenate([c[1] for c in courses])
    body = (
        b"GC1"
        + struct.pack("<II", len(courses), len(rows))
        + b"".join(c[0] for c in courses)
    )
    body += rows[:, 0].astype(np.uint8).tobytes()
    body += b"".join(rows[:, c].astype("<i2").tobytes() for c in range(1, 5))
    body += b"".join(rows[:, c].astype(np.uint8).tobytes() for c in (5, 6))
    low = np.floor(np.min([c[2][:2] for c in courses], 0) * 1e7).astype(int)
    high = np.ceil(np.max([c[2][2:] for c in courses], 0) * 1e7).astype(int)
    bounds = [
        *map(int, low),
        *map(int, high),
        min(c[3] for c in courses),
        max(c[4] for c in courses),
    ]
    packed = zstandard.ZstdCompressor(level=19, write_content_size=True).compress(body)
    return bounds, struct.pack("<4i2d", *bounds) + packed


def _spread(items, size):
    """Neighbouring courses in groups of up to `size`: halved across the wider way."""
    if len(items) <= size:
        return [items]
    middles = np.array([(c[2][:2] + c[2][2:]) / 2 for c in items])
    reach = np.ptp(middles, 0) * [math.cos(math.radians(middles[:, 1].mean())), 1.0]
    order = np.argsort(middles[:, int(reach.argmax())], kind="stable")
    groups = math.ceil(len(items) / size)
    cut = groups // 2 * size if groups > 1 else len(items) // 2
    halves = order[:cut], order[cut:]
    return [g for h in halves for g in _spread([items[i] for i in h], size)]


# --- bake ----------------------------------------------------------------------------------------


@traced
def assign(courses, shapes):
    """Each shape's course (the smallest that holds it, or the nearest within 200 m), and the
    outlines of the courses made for the shapes that have none."""
    tree = shapely.STRtree([c[1] for c in courses])
    areas = np.array([c[1].area for c in courses])
    points = shapely.point_on_surface(shapes)
    owner = np.full(len(shapes), -1)
    a, b = tree.query(points, predicate="within")
    order = np.argsort(-areas[b], kind="stable")
    owner[a[order]] = b[order]
    lost = np.nonzero(owner < 0)[0]
    a, b = tree.query_nearest(points[lost], max_distance=0.0022, all_matches=False)
    owner[lost[a]] = b
    lost = np.nonzero(owner < 0)[0]
    # What is left stands in clumps with no outline: each becomes a course.
    clumps = shapely.get_parts(
        shapely.union_all(shapely.buffer(shapes[lost], 0.002, quad_segs=1))
    )
    a, b = shapely.STRtree(clumps).query(points[lost], predicate="within")
    owner[lost[a]] = len(courses) + b
    return owner, list(clumps)


@traced
def bake(cache, assets):
    courses, kinds, shapes = load_shapes(cache)
    reviewed = json.loads((ROOT / "data/golf/course_years.json").read_bytes())[
        "courses"
    ]
    years = course_years(courses, read_years(cache), reviewed)
    owner, clumps = assign(courses, shapes)
    outlines = np.array([c[1] for c in courses] + clumps)
    middles = shapely.centroid(outlines)
    groups = cohorts(cache, middles)
    order = np.argsort(owner, kind="stable")
    order = order[owner[order] >= 0]
    starts = np.searchsorted(owner[order], np.arange(len(outlines) + 1))
    # An outline round other courses that are mapped (a resort's, a club's) has holes already.
    holes = np.isin(kinds, (FAIRWAY, GREEN))
    mapped = shapely.STRtree(shapely.point_on_surface(shapes[holes]))
    a, _ = mapped.query(outlines, predicate="contains")
    busy = set(a.tolist())
    tree = shapely.STRtree(outlines)
    within = defaultdict(set)
    a, b = tree.query(middles, predicate="within")
    for inner, outer in zip(a, b):
        if inner != outer:
            within[outer].add(inner)

    def jobs():
        for i, shape in enumerate(outlines):
            x, y = middles[i].x, middles[i].y
            if any(
                math.hypot((x - lon) * math.cos(math.radians(lat)), y - lat) * M_PER_DEG
                < r
                for lat, lon, r in MODELLED
            ):
                continue
            rows = order[starts[i] : starts[i + 1]]
            # Ponds and sand by themselves, in no outline, are not a course to look at.
            if i >= len(courses) and np.isin(kinds[rows], (BUNKER, WATER)).all():
                continue
            twin = any(
                shape.area > outlines[j].area
                or (shape.area == outlines[j].area and i > j)
                for j in within[i]
            )
            first, last = years.get(i, (0, 0))
            free = i < len(courses) and i not in busy and not twin
            seed = int(abs(x) * 1e5) * 1_000_003 + int(abs(y) * 1e5)
            yield (
                shapely.to_wkb(shape),
                shapely.to_wkb(shapes[rows]),
                kinds[rows],
                first,
                last,
                groups[i],
                seed,
                free,
            )

    with ProcessPoolExecutor() as pool:
        done = [c for c in pool.map(_bake_course, jobs(), chunksize=32) if c]
    frames = [_frame(g) for g in _spread(done, COURSES_PER_FRAME)]
    out = assets / "modern-golf"
    out.mkdir(parents=True, exist_ok=True)
    for old in out.glob("*.glf"):
        old.unlink()
    index = []
    for n, at in enumerate(range(0, len(frames), FRAMES_PER_PACK)):
        some = frames[at : at + FRAMES_PER_PACK]
        head = b"TRD1" + struct.pack(
            f"<{len(some) + 1}I", len(some), *(len(f) for _, f in some)
        )
        (out / f"{n}.glf").write_bytes(head + b"".join(f for _, f in some))
        low, high = np.min([b for b, _ in some], 0), np.max([b for b, _ in some], 0)
        index.append(
            [*map(int, low[:2]), *map(int, high[2:4]), int(low[4]), int(high[5])]
        )
    text = ",\n".join(json.dumps(row) for row in index)
    (ROOT / "data/golf/index.json").write_text(f"[{text}]\n")
    laid = sum(c[0][13] & 1 for c in done)
    strokes = Counter()
    for c in done:
        strokes.update(c[1][:, 0].tolist())
    size = sum(p.stat().st_size for p in out.glob("*.glf"))
    print(
        f"{len(done)} courses ({laid} laid out, {sum(1 for y in years.values() if y[0])} dated), "
        f"{dict(sorted(strokes.items()))} strokes, {len(index)} packs, {size / 1e6:.1f} MB"
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    command = commands.add_parser("fetch")
    command.add_argument("cache", type=Path)
    command.add_argument("--release", default=RELEASE)
    command = commands.add_parser("bake")
    command.add_argument("cache", type=Path)
    command.add_argument("assets", type=Path)
    args = parser.parse_args()
    if args.command == "fetch":
        fetch(args.cache, args.release)
    else:
        bake(args.cache, args.assets)
