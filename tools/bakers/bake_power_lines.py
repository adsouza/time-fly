# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy","pyarrow","fsspec","aiohttp","requests","scipy","shapely==2.2.0","zstandard==0.25.0"]
# ///
"""Power lines on pylons (`modern-power/N.pwl` packs and their index, `data/power/index.json`).

Tony, 2026-12-29: "Can we add power lines strung along pylons running alongside freeways and
connected to the solar & wind farms as well as towns?" Every overhead line of 100 kV and more that
OpenStreetMap maps is here, pylon by pylon, and so is any lesser one that ends at a solar or wind
farm. A large farm that none of them comes near, as where the cable is buried or not mapped, gets a
made-up line of poles straight to the nearest one (`spurs`).

OpenStreetMap draws a line from pylon to pylon. Ways that meet end to end are joined to one line.
Where a way was drawn from corner to corner only (a span longer than any wire of its voltage hangs),
pylons are put between. A line's kind of pylon is the one most of its own towers are tagged with,
else the usual one for its country, voltage and number of wires (`_usual`).

A pack is a `TRD1` pack (`crates/timefly_settlement/src/survey.rs`). A frame's Zstandard payload is
`PL1`, a `u32` count of runs and a `u32` count of nodes, then the runs' rows, the nodes' flags (one
byte each) and the nodes' places (little-endian). A run is up to `RUN` pylons of one line.

* run, 16 bytes: `i32` latitude and `i32` longitude of its first node (1e-5 degree), `u8` kind
  (`KINDS`), `u8` voltage class (`CLASSES_KV`), with bit 7 set where only one side of a pylon for
  two circuits carries wires, `u16` first year (0 unknown), `u16` a number of the line's own, `u8`
  how early its country's lines were built (`COHORTS`), `u8` nodes.
* flags: bit 0, a node of the run before or after, there to say which way the wires come and go;
  bit 1, a pylon that another line has too, and draws; bit 2, no wire on to the next node; bit 3,
  the line ends here in a substation.
* places: each node's latitude and longitude less where the last two would have it go on to, as
  variable-length numbers with the sign in the lowest bit.

    uv run --script tools/bakers/bake_power_lines.py fetch CACHE_DIR [--release R]
    uv run --script tools/bakers/bake_power_lines.py bake CACHE_DIR ASSETS

The map data is © OpenStreetMap contributors (ODbL 1.0), via Overture Maps; countries from Natural
Earth (public domain).
"""

import argparse
import json
import math
import re
import struct
import sys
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

RELEASE = "2026-12-16.0"
COUNTRIES = (
    "https://raw.githubusercontent.com/nvkelso/natural-earth-vector/v5.1.2/geojson/"
    "ne_50m_admin_0_countries.geojson"
)
LINE_TAGS = ("voltage", "circuits", "cables", "location", "start_date", "tunnel")
TOWER_TAGS = ("design", "structure", "material")

KINDS = (
    "barrel",  # lattice, three arms to each side
    "danube",  # lattice, two arms to each side, the lower one longer
    "delta",  # lattice, three wires side by side on a wide head
    "triangle",  # lattice, one circuit on three arms to either side in turn
    "h_frame",  # two wooden poles and a crossbar
    "tube",  # a steel or concrete pole, three arms to each side
    "pole",  # the same for one circuit
    "guyed",  # a V of two masts held by guys
)
BARREL, DANUBE, DELTA, TRIANGLE, H_FRAME, TUBE, POLE, GUYED = range(8)
DOUBLE = (BARREL, DANUBE, TUBE)
DESIGNS = {
    "three-level": BARREL,
    "barrel": BARREL,
    "six-level": BARREL,
    "donau": DANUBE,
    "two-level": DANUBE,
    "bipole": DELTA,
    "one-level": DELTA,
    "delta": DELTA,
    "delta_two-level": DELTA,
    "delta_three-level": BARREL,
    "y-frame": DELTA,
    "x-frame": DELTA,
    "portal": DELTA,
    "triangle": TRIANGLE,
    "asymmetric": TRIANGLE,
    "flag": TRIANGLE,
    "monopolar": TRIANGLE,
    "h-frame": H_FRAME,
    "h-frame_one-level": H_FRAME,
    "h-frame_two-level": H_FRAME,
    "guyed_h-frame": H_FRAME,
    "guyed_v-frame": GUYED,
    "guyed_mast": GUYED,
}
# The classes' least voltages (kV). A line of none given is of the first.
CLASSES_KV = (0, 100, 200, 300, 600)
# About how far apart pylons stand by class (m), and the longest span taken as mapped.
SPAN_M = (180.0, 260.0, 330.0, 380.0, 430.0)
LONGEST_M = (500.0, 750.0, 1000.0, 1200.0, 1400.0)
# Nodes in a line nearer to the last one than this (m) are a bend at one pylon.
APART_M = 45.0
# A lesser line is kept where it ends this near a farm (degrees of latitude): 400 m.
FARM_DEG = 0.0036
# A farm of this many turbines, or of panels over this much ground (m²), is large. One further than
# this from a line (m) gets a made-up one, if one is no further than that.
LARGE_TURBINES = 5
LARGE_M2 = 200_000.0
APART_FROM_LINE_M = (400.0, 6_000.0)
# Turbines and panels nearer than this (m) are one farm, and a made-up line's poles stand so far
# apart (m).
ONE_FARM_M = 900.0
SPUR_SPAN_M = 130.0
# A substation is at least this large (square degrees at the equator: about 500 m²).
YARD_DEG2 = 500.0 / 111_320.0**2
LEAD, SHARED, NO_WIRE, YARD = 1, 2, 4, 8
ONE_SIDE = 128
RUN = 32
RUNS_PER_FRAME = 40
FRAMES_PER_PACK = 32
END_OPEN = 9999
# The first year any undated line could stand (`undated_share` in the game's `power.rs`).
UNDATED_FROM = 1900
M_PER_DEG = 111_320.0
# Whose grids were mostly built by the 1970s, and whose by the 1990s; the rest came later.
COHORTS = (
    {
        *("United States of America", "Canada", "United Kingdom", "Ireland", "France"),
        *("Germany", "Netherlands", "Belgium", "Luxembourg", "Switzerland", "Austria"),
        *("Italy", "Sweden", "Norway", "Finland", "Denmark", "Poland", "Czechia"),
        *("Slovakia", "Hungary", "Russia", "Ukraine", "Belarus", "Estonia", "Latvia"),
        *("Lithuania", "Moldova", "Japan", "Australia", "New Zealand", "Romania"),
        *("Bulgaria", "Spain", "Kazakhstan", "Georgia", "Armenia", "Azerbaijan"),
    },
    {
        *("South Africa", "Portugal", "Greece", "Croatia", "Slovenia", "Serbia"),
        *("Bosnia and Herzegovina", "North Macedonia", "Montenegro", "Kosovo", "Israel"),
        *("South Korea", "North Korea", "Taiwan", "Mexico", "Argentina", "Venezuela"),
        *("Uruguay", "Cuba", "Puerto Rico", "Uzbekistan", "Tajikistan", "Kyrgyzstan"),
        *("Turkmenistan", "Zimbabwe", "Iceland", "Cyprus", "Albania", "Turkey"),
    },
)
ROW = struct.Struct("<iiBBHHBB")


@traced
def fetch(cache, release):
    import fsspec
    import pyarrow as pa
    import pyarrow.compute as pc
    import pyarrow.parquet as pq
    from timefly_bake import overture

    fs = fsspec.filesystem("https", client_kwargs={"trust_env": True})
    out = cache / "overture"
    out.mkdir(parents=True, exist_ok=True)
    wanted = pa.array(["power_line", "power_tower", "substation"])

    def one(key):
        done = out / (Path(key).stem + ".parquet")
        if done.exists():
            return
        file = pq.ParquetFile(
            fs.open(f"{overture.HOST}/{key}", block_size=1 << 20), pre_buffer=True
        )
        rows = []
        for g in range(file.metadata.num_row_groups):
            table = file.read_row_group(g, columns=["class", "source_tags", "geometry"])
            table = table.filter(pc.is_in(table["class"], wanted))
            columns = (table[c].to_pylist() for c in table.column_names)
            for kind, tags, shape in zip(*columns):
                keep = {
                    "power_line": LINE_TAGS,
                    "power_tower": TOWER_TAGS,
                    "substation": (),
                }[kind]
                tags = {k: v for k, v in tags or () if k in keep}
                if kind != "power_tower" or "design" in tags or "structure" in tags:
                    rows.append((kind, json.dumps(tags), shape))
        names = ("class", "tags", "geometry")
        types = (pa.string(), pa.string(), pa.binary())
        columns = [pa.array([r[k] for r in rows], types[k]) for k in range(3)]
        part = done.with_suffix(".tmp")
        pq.write_table(
            pa.table(dict(zip(names, columns))), part, compression="zstd"
        )
        part.replace(done)

    with ThreadPoolExecutor(8) as pool:
        list(pool.map(one, overture.keys(release, "base", "infrastructure")))
    if not (cache / "countries.geojson").exists():
        with urllib.request.urlopen(COUNTRIES, timeout=120) as page:
            (cache / "countries.geojson").write_bytes(page.read())


def _voltage_class(text):
    """The place in `CLASSES_KV` of a `voltage` tag, which may list several (volts)."""
    kv = max((int(v) for v in re.findall(r"\d+", text or "")), default=0) / 1000
    return sum(kv >= least for least in CLASSES_KV[1:])


def _least_number(text):
    found = re.findall(r"\d+", text or "")
    return sum(map(int, found)) if found else 0


def _year_of(text):
    found = re.match(r"~?(\d{4})\b", text or "")
    return int(found[1]) if found and 1880 <= int(found[1]) <= 2100 else 0


def _key_of(xy):
    """One number for a place, from degrees."""
    e7 = np.round(np.asarray(xy) * 1e7).astype(np.int64)
    return (e7[..., 0] + 1_800_000_000) * 4_000_000_000 + e7[..., 1] + 900_000_000


@traced
def load(cache):
    """The overhead lines `(places, class, cables, year)`, the tagged towers' places and kinds,
    and the substations' outlines."""
    import pyarrow.compute as pc
    import pyarrow.parquet as pq

    lines, tower_keys, tower_kinds, yards = [], [], [], []
    for path in sorted((cache / "overture").glob("*.parquet")):
        whole = pq.read_table(path)

        def of(kind, whole=whole):
            table = whole.filter(pc.equal(whole["class"], kind))
            shapes = shapely.from_wkb(np.array(table["geometry"].to_pylist(), object))
            return [json.loads(t) for t in table["tags"].to_pylist()], shapes

        tags, shapes = of("power_line")
        flat, owner = shapely.get_coordinates(shapes, return_index=True)
        cut = np.split(flat, np.searchsorted(owner, np.arange(1, len(shapes))))
        for t, xy, shape in zip(tags, cut, shapes):
            hidden = t.get("location") in ("underground", "underwater", "indoor")
            if hidden or t.get("tunnel", "no") != "no" or len(xy) < 2:
                continue
            if shapely.get_type_id(shape) != 1:
                continue
            cables = _least_number(t.get("cables")) or 3 * _least_number(t.get("circuits"))
            lines.append(
                (xy, _voltage_class(t.get("voltage")), cables, _year_of(t.get("start_date")))
            )
        tags, shapes = of("power_tower")
        points = shapely.get_type_id(shapes) == 0
        kinds = np.array([_tower_kind(t) for t in tags], np.int8)
        keep = points & (kinds >= 0)
        tower_keys.append(_key_of(shapely.get_coordinates(shapes[keep])))
        tower_kinds.append(kinds[keep])
        _, shapes = of("substation")
        yards.append(shapes[shapely.area(shapes) > YARD_DEG2])
    return (
        lines,
        np.concatenate(tower_keys),
        np.concatenate(tower_kinds),
        np.concatenate(yards),
    )


def _tower_kind(tags):
    kind = DESIGNS.get(tags.get("design", "").split(";")[0], -1)
    tube = tags.get("structure") in ("tubular", "solid")
    if tube and kind in (-1, TRIANGLE, DELTA):
        return POLE
    if tube and kind in (BARREL, DANUBE):
        return TUBE
    return kind


@traced
def farms():
    """Places of the solar farms (their outlines' corners) and the wind turbines, as degrees
    `(lon, lat)`, and how much of a large farm each makes up."""
    raw = (ROOT / "data/industry/wind.bin").read_bytes()
    count = struct.unpack_from("<I", raw, 4)[0]
    rows = zstandard.ZstdDecompressor().decompress(raw[8:], max_output_size=15 * count)
    wind = np.frombuffer(
        rows, [("lat", "<i4"), ("lon", "<i4"), ("kind", "u1"), ("rest", "V6")]
    )
    # Kinds 0 and 1 are turbines, the others windmills (`bake_wind.py`).
    wind = wind[wind["kind"] < 2]
    places = [np.stack([wind["lon"], wind["lat"]], 1) * 1e-5]
    shares = [np.full(len(wind), 1 / LARGE_TURBINES)]
    for name in ("solar_osm.bin", "solar_sam.bin"):
        for ring in _solar_outlines((ROOT / "data/industry" / name).read_bytes()):
            x, y = (ring - ring[0]).T
            twice = abs(np.dot(x, np.roll(y, 1)) - np.dot(y, np.roll(x, 1)))
            east = math.cos(math.radians(ring[0, 1]))
            area = twice / 2 * M_PER_DEG**2 * east
            places.append(ring)
            shares.append(np.full(len(ring), area / LARGE_M2 / len(ring)))
    return np.concatenate(places), np.concatenate(shares)


def _solar_outlines(raw):
    """The outlines of a `TFSO` table's plants (`bake_solar.py` gives the layout), in degrees."""
    count = struct.unpack_from("<I", raw, 4)[0]
    start = 8 + 24 * count
    for c in range(count):
        *_, at, size = struct.unpack_from("<4i2I", raw, 8 + 24 * c)
        frame = zstandard.ZstdDecompressor().decompress(
            raw[start + at : start + at + size], max_output_size=1 << 26
        )
        k = 0
        while k < len(frame):
            corner = list(struct.unpack_from("<ii", frame, k))
            corners = frame[k + 12]
            k += 13
            ring = [corner[::-1]]
            for _ in range(corners - 1):
                for axis in range(2):
                    shift = value = 0
                    while True:
                        byte = frame[k]
                        k += 1
                        value |= (byte & 127) << shift
                        shift += 7
                        if byte < 128:
                            break
                    corner[axis] += (value >> 1) ^ -(value & 1)
                ring.append(corner[::-1])
            yield np.array(ring) * 1e-5


# --- ways to lines -------------------------------------------------------------------------------


def _join(lines):
    """The ways that meet end to end, and nowhere else, and have the same voltage and as many
    wires, as one: lists of (way, whether it is turned round)."""
    ends = defaultdict(list)
    for i, (xy, group, *_) in enumerate(lines):
        for end, key in enumerate(_key_of(xy[[0, -1]])):
            ends[int(key)].append((i, end))
    follows = {}
    for at in ends.values():
        if len(at) != 2 or at[0][0] == at[1][0]:
            continue
        a, b = (lines[i] for i, _ in at)
        if a[1] == b[1] and (a[2] == b[2] or not a[2] or not b[2]):
            follows[at[0]], follows[at[1]] = at[1], at[0]
    seen = np.zeros(len(lines), bool)
    # From the free ends first; what is left goes round in rings.
    starts = [(i, e) for i in range(len(lines)) for e in (0, 1) if (i, e) not in follows]
    starts += [(i, 0) for i in range(len(lines))]
    out = []
    for i, end in starts:
        chain = []
        while not seen[i]:
            seen[i] = True
            chain.append((i, end == 1))
            onward = follows.get((i, 1 - end))
            if onward is None:
                break
            i, end = onward
        if chain:
            out.append(chain)
    return out


def _spaced(xy, group):
    """The places of a line's pylons: bends at one pylon made one, and long spans cut."""
    scale = np.array([math.cos(math.radians(xy[0, 1])), 1.0]) * M_PER_DEG
    keep = [0]
    for k in range(1, len(xy)):
        far = np.hypot(*((xy[k] - xy[keep[-1]]) * scale))
        if k == len(xy) - 1 and far < APART_M and len(keep) > 1:
            keep[-1] = k
        elif far >= APART_M or k == len(xy) - 1:
            keep.append(k)
    xy = xy[keep]
    step = np.hypot(*((xy[1:] - xy[:-1]) * scale).T)
    if (step <= LONGEST_M[group]).all():
        return xy
    out = [xy[:1]]
    for a, b, far in zip(xy, xy[1:], step):
        cuts = round(far / SPAN_M[group]) if far > LONGEST_M[group] else 1
        out.append(a + (b - a) * (np.arange(1, cuts + 1) / cuts)[:, None])
    return np.concatenate(out)


@traced
def chains(lines, near_farm):
    """Each line: `(places, class, cables, year)`, the lesser ones only where they end at a farm."""
    out = []
    for chain in _join(lines):
        parts, cables, years = [], 0, []
        for i, turned in chain:
            xy = lines[i][0][::-1] if turned else lines[i][0]
            parts.append(xy if not parts else xy[1:])
            cables = max(cables, lines[i][2])
            years.append(lines[i][3])
        xy = np.concatenate(parts)
        group = lines[chain[0][0]][1]
        if group == 0 and not near_farm(xy[[0, -1]]):
            continue
        dated = [y for y in years if y]
        year = max(set(dated), key=dated.count) if 2 * len(dated) > len(years) else 0
        out.append((xy, group, cables, year))
    return out


def _sphere(degrees):
    """Places on a ball of the Earth's size (m)."""
    lon, lat = np.radians(degrees).T
    round_y = np.stack([np.cos(lat) * np.cos(lon), np.cos(lat) * np.sin(lon), np.sin(lat)], 1)
    return round_y * M_PER_DEG * 180 / math.pi


@traced
def spurs(chained, places, shares, land):
    """Made-up lines of poles from the large farms that none reaches to the nearest line."""
    from scipy.sparse import coo_matrix
    from scipy.sparse.csgraph import connected_components
    from scipy.spatial import cKDTree

    # One place to every few hundred metres is enough.
    _, first, own = np.unique(
        np.round(places / 0.003).astype(np.int64),
        axis=0,
        return_index=True,
        return_inverse=True,
    )
    shares = np.bincount(own.ravel(), weights=shares)
    places = places[first]
    at = _sphere(places)
    pairs = cKDTree(at).query_pairs(ONE_FARM_M, output_type="ndarray")
    joined = coo_matrix((np.ones(len(pairs), bool), pairs.T), shape=(len(at),) * 2)
    count, farm = connected_components(joined, directed=False)
    large = np.bincount(farm, weights=shares, minlength=count) >= 1.0
    pylons = np.concatenate([xy for xy, *_ in chained])
    far, nearest = cKDTree(_sphere(pylons)).query(
        at, distance_upper_bound=2 * APART_FROM_LINE_M[1], workers=-1
    )
    first = {}
    for i in np.argsort(far, kind="stable"):
        first.setdefault(farm[i], i)
    out = []
    least, most = APART_FROM_LINE_M
    for f, i in sorted(first.items()):
        if not large[f] or not least < far[i] < most:
            continue
        a, b = places[i], pylons[nearest[i]]
        # Not from out at sea, whose cable lies on the bed.
        if len(land.query(shapely.linestrings([a, b]), predicate="covered_by")) == 0:
            continue
        cuts = max(round(far[i] / SPUR_SPAN_M), 2)
        xy = a + (b - a) * (np.arange(cuts + 1) / cuts)[:, None]
        out.append((xy, 0, 3, 0))
    return out


@traced
def lands(cache):
    features = json.loads((cache / "countries.geojson").read_bytes())["features"]
    parts = [
        (part, f["properties"]["ADMIN"])
        for f in features
        for part in shapely.get_parts(shapely.from_geojson(json.dumps(f["geometry"])))
    ]
    return shapely.STRtree([p for p, _ in parts]), [name for _, name in parts]


def _usual(country, group, cables):
    """The kind of a line in a country none of whose own towers of its voltage are tagged."""
    if group == 4:
        return GUYED
    if cables >= 6:
        return BARREL
    wooden = country in ("United States of America", "Canada", "Sweden", "Finland")
    if group <= 2 and wooden:
        return H_FRAME
    return TRIANGLE if group <= 1 else DELTA


@traced
def kinds_of(chained, places, tower_keys, tower_kinds):
    """Each line's kind of pylon."""
    order = np.argsort(tower_keys)
    tower_keys, tower_kinds = tower_keys[order], tower_kinds[order]
    own, votes = [], defaultdict(Counter)
    for (xy, group, cables, _), country in zip(chained, places):
        keys = _key_of(xy)
        at = np.minimum(np.searchsorted(tower_keys, keys), len(tower_keys) - 1)
        found = tower_kinds[at[tower_keys[at] == keys]]
        kind = int(np.bincount(found).argmax()) if 4 * len(found) >= len(xy) else -1
        own.append(kind)
        if kind >= 0:
            votes[country, group, cables >= 6][kind] += len(xy)
    out = []
    for kind, (_, group, cables, _), country in zip(own, chained, places):
        if kind < 0:
            tally = votes[country, group, cables >= 6]
            # A handful of tagged lines doesn't speak for a country.
            if tally.total() >= 200:
                kind = tally.most_common(1)[0][0]
            else:
                kind = _usual(country, group, cables)
        out.append(kind)
    return out


# --- packs ---------------------------------------------------------------------------------------


def _varints(values):
    out = bytearray()
    for v in values:
        v = v << 1 if v >= 0 else (-v << 1) - 1
        while v > 127:
            out.append(v & 127 | 128)
            v >>= 7
        out.append(v)
    return bytes(out)


def _runs(e5, flags, head, first, last):
    """A line of places (1e-5 degrees of latitude and longitude) as rows of up to `RUN` pylons."""
    out = []
    n = len(e5)
    for at in range(0, n, RUN):
        lo, hi = max(at - 1, 0), min(at + RUN + 2, n)
        some = e5[lo:hi].astype(np.int64)
        own = flags[lo:hi].copy()
        own[: at - lo] |= LEAD
        own[at - lo + RUN :] |= LEAD
        step = np.diff(some, axis=0, prepend=some[:1])
        bend = np.diff(step, axis=0, prepend=np.zeros((1, 2), np.int64))
        row = ROW.pack(int(some[0, 0]), int(some[0, 1]), *head, len(some))
        low, high = some.min(0), some.max(0)
        out.append(
            (
                row,
                own.astype(np.uint8).tobytes(),
                _varints(bend[1:].ravel().tolist()),
                np.array([low[1], low[0], high[1], high[0]]) * 100,
                first,
                last,
            )
        )
    return out


def _frame(rows):
    body = b"PL1" + struct.pack("<II", len(rows), sum(len(r[1]) for r in rows))
    body += b"".join(b"".join(r[k] for r in rows) for k in range(3))
    edges = np.array([r[3] for r in rows])
    bounds = [
        *map(int, edges[:, :2].min(0)),
        *map(int, edges[:, 2:].max(0)),
        min(r[4] for r in rows),
        max(r[5] for r in rows),
    ]
    packed = zstandard.ZstdCompressor(level=19, write_content_size=True).compress(body)
    return bounds, struct.pack("<4i2d", *bounds) + packed


def _spread(middles, rows, size):
    """The rows in groups of up to `size` neighbours: halved across the wider way."""
    if len(rows) <= size:
        return [rows]
    here = middles[rows]
    reach = np.ptp(here, 0) * [math.cos(math.radians(here[:, 1].mean() * 1e-7)), 1.0]
    order = rows[np.argsort(here[:, int(reach.argmax())], kind="stable")]
    cut = math.ceil(len(rows) / size) // 2 * size
    return _spread(middles, order[:cut], size) + _spread(middles, order[cut:], size)


@traced
def bake(cache, assets):
    lines, tower_keys, tower_kinds, yards = load(cache)
    print(f"{len(lines)} ways, {len(tower_keys)} towers of a known kind, {len(yards)} yards")
    farm_places, farm_shares = farms()
    farm_tree = shapely.STRtree(shapely.points(farm_places))
    land, land_names = lands(cache)

    def near_farm(ends):
        return any(
            len(farm_tree.query(shapely.box(x - r, y - FARM_DEG, x + r, y + FARM_DEG)))
            for x, y in ends
            for r in [FARM_DEG / max(math.cos(math.radians(y)), 0.05)]
        )

    chained = chains(lines, near_farm)
    del lines
    middles = shapely.points([xy[len(xy) // 2] for xy, *_ in chained])
    places = [land_names[i] for i in land.nearest(middles)]
    kinds = kinds_of(chained, places, tower_keys, tower_kinds)
    made_up = spurs(chained, farm_places, farm_shares, land)
    print(f"{len(made_up)} made-up lines to farms")
    chained += made_up
    places += [""] * len(made_up)
    kinds += [POLE] * len(made_up)
    ends = np.array([xy[k] for xy, *_ in chained for k in (0, -1)])
    counted = Counter(_key_of(ends).tolist())
    in_yard = np.zeros(len(ends), bool)
    a, _ = shapely.STRtree(yards).query(
        shapely.points(ends), predicate="dwithin", distance=0.0004
    )
    in_yard[a] = True

    drawn, strung = set(), set()
    rows, stats = [], Counter()
    for c, ((xy, group, cables, year), kind, country) in enumerate(
        zip(chained, kinds, places)
    ):
        if c < len(chained) - len(made_up):
            xy = _spaced(xy, group)
        keys = _key_of(xy).tolist()
        flags = np.zeros(len(xy), np.uint8)
        for k, key in enumerate(keys):
            if key in drawn:
                flags[k] |= SHARED
            drawn.add(key)
            if k + 1 < len(keys):
                span = (min(key, keys[k + 1]), max(key, keys[k + 1]))
                if span in strung:
                    flags[k] |= NO_WIRE
                strung.add(span)
        flags[-1] |= NO_WIRE
        for end, k in enumerate((0, -1)):
            if in_yard[2 * c + end] and counted[keys[k]] == 1:
                flags[k] |= YARD
        if (flags & (SHARED | NO_WIRE) == SHARED | NO_WIRE).all():
            continue
        cohort = next((k for k, g in enumerate(COHORTS) if country in g), 2)
        own = keys[0] * 2_654_435_761 % 2**32 >> 16
        one_side = ONE_SIDE if kind in DOUBLE and 0 < cables < 6 else 0
        e5 = np.round(xy[:, ::-1] * 1e5).astype(np.int64)
        head = (kind, group | one_side, year, own, cohort)
        rows += _runs(e5, flags, head, year or UNDATED_FROM, END_OPEN)
        stats[KINDS[kind]] += len(xy)
        stats["yards"] += int((flags & YARD > 0).sum())
        stats["dated"] += year > 0
        stats[f"class {group}"] += len(xy)
    middles = np.array([(r[3][:2] + r[3][2:]) / 2 for r in rows])
    groups = _spread(middles, np.arange(len(rows)), RUNS_PER_FRAME)
    with ProcessPoolExecutor() as pool:
        frames = list(
            pool.map(_frame, ([rows[i] for i in g] for g in groups), chunksize=16)
        )
    out = assets / "modern-power"
    out.mkdir(parents=True, exist_ok=True)
    for old in out.glob("*.pwl"):
        old.unlink()
    index = []
    for n, at in enumerate(range(0, len(frames), FRAMES_PER_PACK)):
        some = frames[at : at + FRAMES_PER_PACK]
        head = b"TRD1" + struct.pack(
            f"<{len(some) + 1}I", len(some), *(len(f) for _, f in some)
        )
        (out / f"{n}.pwl").write_bytes(head + b"".join(f for _, f in some))
        low, high = np.min([b for b, _ in some], 0), np.max([b for b, _ in some], 0)
        index.append(
            [*map(int, low[:2]), *map(int, high[2:4]), int(low[4]), int(high[5])]
        )
    text = ",\n".join(json.dumps(row) for row in index)
    (ROOT / "data/power").mkdir(exist_ok=True)
    (ROOT / "data/power/index.json").write_text(f"[{text}]\n")
    size = sum(p.stat().st_size for p in out.glob("*.pwl"))
    print(
        f"{len(chained)} lines, {len(rows)} runs, {dict(stats)}, "
        f"{len(index)} packs, {size / 1e6:.1f} MB"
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
