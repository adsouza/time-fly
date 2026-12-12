# /// script
# requires-python = ">=3.12"
# dependencies = ["osmium==4.4.0", "shapely==2.2.0", "numpy==2.5.5", "zstandard==0.25.0"]
# ///
"""Compile the pinned worldwide OHM settlement snapshot. Requires the osmium CLI."""

import argparse
import calendar
import gzip
import hashlib
import json
import math
import re
import sys
import subprocess
import tempfile
import unicodedata
from collections import Counter, defaultdict
from dataclasses import dataclass, field
from pathlib import Path

import numpy as np
import osmium
import shapely
import zstandard
from shapely.geometry import Point

from ohm_testbeds import historical_extract, is_test_feature

PROJECT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(PROJECT / "tools/bake"))
from timefly_bake.log import configure, traced  # noqa: E402

ROOT = PROJECT / "data/culture/sites"
SNAPSHOT = "https://planet.openhistoricalmap.org/planet/planet-261211_0000.osm.pbf"
SHA256 = "4198aff94224f345636dfb323594f564291e06b545d1c319b32d69744ef70793"
# These point identities describe the cities reconstructed across archaeological
# phases and population records. The unnamed Beirut point also spans both layers.
CURATED_GROUPS = {
    8332744176: "Camulodunum",
    8332976260: "Singidunum",
    8333266008: "Iader",
    8352418312: "Ancyra",
    8361526436: "Waset",
    8373633132: "Singidunum",
    8383793844: "Olisipo",
    8383793852: "Olisipo",
    8398065704: "Gaza",
    8398065708: "Hebron",
    8403381144: "Malaca",
    8403382836: "Malaca",
    8404609356: "Waset",
    8409922684: "Thăng Long",
    8416555376: "Thăng Long",
    8416555380: "Thăng Long",
    8438016436: "Bukhara",
    8472955496: "Cholula",
    8515309116: "Colchester",
    8515309120: "Colchester",
    8518743652: "Euesperides",
    8519634388: "Panticapaeum",
    8525732836: "Panticapaeum",
    8526115608: "Sidon",
    8526117248: "Byblos",
    8528335136: "Serdica",
    8612263068: "Multan",
    8726676420: "Sidon",
    8769314776: "Benghazi",
    8764207612: "Amida",
    8526116164: "Beirut",
    8726677520: "Beirut",
    8718510580: "Plovdiv",
    8718510584: "Plovdiv",
}
PRESENT_END = 2027
CLASSES = set(
    "city town village hamlet isolated_dwelling farm settlement homestead viillage".split()
)
CLASSES.add("human settlement")
LIFECYCLE = ("abandoned:place", "disused:place", "destroyed:place", "razed:place")
TYPES = {"n": 0, "w": 1, "r": 2}
FACTORY = osmium.geom.WKBFactory()


def _encode(obj):
    return json.dumps(
        obj, separators=(",", ":"), ensure_ascii=False, allow_nan=False
    ).encode()


def _token(kind, number):
    return int(number) * 4 + TYPES[kind]


def _classify(tags):
    for key in ("place", *LIFECYCLE, "site_type", "archaeological_site"):
        if CLASSES.intersection(tags.get(key, "").lower().split(";")):
            return key
    if tags.get("historic") in {"abandoned_village", "abandoned_town"}:
        return "historic"
    if tags.get("boundary") == "place":
        return "boundary"
    if tags.get("landuse") == "residential" and tags.get("name"):
        return "residential"
    return None


def _date_value(raw):
    """Astronomical Gregorian year, including the fraction before month/day."""
    m = re.fullmatch(
        r"([+-]?\d{1,6})(?:-(\d{2})(?:-(\d{2}))?)?", raw.strip().strip("~?%")
    )
    if not m:
        raise ValueError(raw)
    year, month, day = int(m[1]), int(m[2] or 1), int(m[3] or 1)
    if not 1 <= month <= 12 or not 1 <= day <= calendar.monthrange(year, month)[1]:
        raise ValueError(raw)
    days = sum(calendar.monthrange(year, i)[1] for i in range(1, month)) + day - 1
    return year + days / (365 + calendar.isleap(year))


def _interval(tags, kind):
    def endpoint(key):
        raw = tags.get(key)
        arbitrary = "arbitrary" in tags.get(key + ":fixme", "").lower()
        if arbitrary or (not raw and not tags.get(key + ":edtf")):
            if key == "start_date":
                # A dated populated-place survey establishes presence from its observation.
                for observation in ("population:date", "source:date"):
                    stamp = tags.get(observation, "")
                    if re.fullmatch(r"\d{8}(?:\d{6})?", stamp):
                        stamp = f"{stamp[:4]}-{stamp[4:6]}-{stamp[6:8]}"
                    if stamp:
                        return _date_value(stamp)
            if arbitrary:
                raise ValueError("arbitrary date")
        if raw:
            return _date_value(raw)
        edtf = tags.get(key + ":edtf", "")
        if not edtf:
            return None
        if "/" in edtf:
            # Only the inner bound guarantees occupation.
            bound = edtf.split("/")[1 if key == "start_date" else 0]
            if bound in ("", ".."):
                raise ValueError(edtf)
            return _date_value(bound)
        return _date_value(edtf)

    try:
        start, end = endpoint("start_date"), endpoint("end_date")
    except ValueError as error:
        return "arbitrary-date" if str(error) == "arbitrary date" else "unresolved-date"
    if start is None and end is None:
        return "undated"
    if start is None:
        # A closing date alone cannot date an earlier settlement footprint.
        return "unknown-start"
    if end is None and kind in (*LIFECYCLE, "historic"):
        return "unknown-abandonment"
    end = min(end, PRESENT_END) if end is not None else PRESENT_END
    return (start, end) if start < end else "empty-or-reversed"


def _norm(s):
    return "".join(
        c for c in unicodedata.normalize("NFKD", s.casefold()) if c.isalnum()
    )


def _aliases(t):
    return {
        _norm(n)
        for k in ("name", "name:en", "name:la", "alt_name", "old_name")
        for n in t.get(k, "").split(";")
        if n.strip()
    }


def _metres(a, b):
    lon = ((a.x - b.x + 180) % 360 - 180) * math.cos(math.radians((a.y + b.y) / 2))
    return math.hypot(a.y - b.y, lon) * 111195


@dataclass
class Feature:
    id: int
    tags: dict
    kind: str
    point: object = None
    polygon: object = None
    centres: list = field(default_factory=list)
    span: tuple = ()
    reason: str = ""
    group: int = 0


@traced
def compact_extract(planet, tmp):
    values = ",".join(
        sorted(
            CLASSES
            | {
                "Hamlet",
                "city;town",
                "town;city",
                "village;town",
                "city;county",
                "town;county",
            }
        )
    )
    filters = [
        f"nwr/{k}={values}"
        for k in ("place", *LIFECYCLE, "site_type", "archaeological_site")
    ]
    filters += [
        "nwr/boundary=place",
        "nwr/historic=abandoned_village,abandoned_town",
        "wr/landuse=residential",
    ]
    out = tmp / "settlements.pbf"
    subprocess.run(["osmium", "tags-filter", planet, *filters, "-o", out], check=True)
    return out


def _covers_point(poly, point):
    if poly.bounds[2] > 180 and point.x < 0:
        point = Point(point.x + 360, point.y)
    return poly.covers(point)


@traced
def read_features(path):
    # Preserve libosmium's area stream for genuine features. Repacking before
    # with_areas() changes which relations arrive before their assembled area.
    rows, points = {}, {}
    centres = {
        m.ref
        for r in osmium.FileProcessor(path, osmium.osm.RELATION)
        for m in r.members
        if m.type == "n" and m.role in ("admin_centre", "label")
    }
    for obj in osmium.FileProcessor(path).with_locations().with_areas():
        k = obj.type_str()
        if k == "a":
            key = _token("w" if obj.from_way() else "r", obj.orig_id())
            if f := rows.get(key):
                try:
                    poly = shapely.from_wkb(
                        bytes.fromhex(FACTORY.create_multipolygon(obj))
                    )
                except RuntimeError:
                    continue  # libosmium emits empty areas for broken member rings.
                if poly.is_valid and not poly.is_empty:
                    f.polygon = poly
            continue
        if is_test_feature(f"{k}{obj.id}", obj.tags):
            continue
        t = dict(obj.tags)
        if k == "n" and obj.id in centres and obj.location.valid():
            points[obj.id] = (obj.lon, obj.lat)
        kind = _classify(t)
        if not kind:
            continue
        key = _token(k, obj.id)
        f = Feature(key, t, kind)
        rows[key] = f
        if k == "n" and obj.location.valid():
            f.point = Point(obj.lon, obj.lat)
        if k == "r":
            f.centres = [
                m.ref
                for m in obj.members
                if m.type == "n" and m.role in ("admin_centre", "label")
            ]
    named_points = defaultdict(list)
    for f in rows.values():
        if f.point is not None and f.kind == "place":
            for name in _aliases(f.tags):
                named_points[name].append(f)
    for f in rows.values():
        if f.centres:
            f.point = next((Point(points[i]) for i in f.centres if i in points), None)
        if f.polygon is not None and f.polygon.bounds[2] - f.polygon.bounds[0] > 180:
            f.polygon = shapely.transform(
                f.polygon, lambda x, y: (x % 360, y), interleaved=False
            )
        if (
            f.tags.get("boundary") not in (None, "place")
            or "admin_level" in f.tags
            or f.kind == "boundary"
        ):
            if f.polygon is not None and f.point is None:
                anchors = {
                    g.id: g
                    for n in _aliases(f.tags)
                    for g in named_points[n]
                    if _covers_point(f.polygon, g.point)
                }
                if len(anchors) == 1:
                    anchor = next(iter(anchors.values()))
                    f.point = anchor.point
                    f.centres.append(anchor.id // 4)
            f.polygon = None
        if f.polygon is not None:
            if f.point is None:
                p = f.polygon.representative_point()
                f.point = Point((p.x + 180) % 360 - 180, p.y)
        span = _interval(f.tags, f.kind)
        license_tag = f.tags.get("license", "CC0").upper()
        if not any(
            k in license_tag for k in ("CC0", "PUBLIC DOMAIN", "CC-BY", "CC BY", "ODBL")
        ):
            f.reason = "unresolved-licence"
        elif f.id == _token("n", 2094799854):
            # The 1410 attestation of the name does not locate a village at the
            # modern Civic Centre. Dongmen and Nantou have independent records.
            f.reason = "unverified-historical-location"
        elif isinstance(span, str):
            f.reason = span
        elif f.point is None:
            f.reason = "no-settlement-centre-or-footprint"
        elif f.kind == "boundary" and f.tags.get("place"):
            f.reason = "nonsettlement-boundary"
        else:
            # This Wikidata-linked point is the new capital. The date on the raw
            # feature belongs to the separate emirate seat at present-day Suleja.
            if f.id == _token("n", 2150919736):
                span = (max(span[0], 1979), span[1])
            f.span = span
    return rows


@traced
def group_features(rows, chronologies):
    parent = {}

    def root(i):
        while i in parent:
            ancestor = parent[i]
            if ancestor in parent:
                parent[i] = parent[ancestor]
            i = ancestor
        return i

    def join(a, b):
        a, b = root(a), root(b)
        if a != b:
            parent[max(a, b)] = min(a, b)

    by_key = defaultdict(list)
    # Index all classified places, including undated anchors for residential polygons.
    for f in rows.values():
        if f.point is None or f.kind in ("boundary", "residential"):
            continue
        for name in _aliases(f.tags):
            by_key[name].append(f)
    for f in rows.values():
        if f.reason:
            continue
        matches = []
        for i in f.centres:
            anchor = rows.get(_token("n", i))
            if (
                anchor
                and anchor.kind not in ("boundary", "residential")
                and (not _aliases(f.tags) or _aliases(f.tags) & _aliases(anchor.tags))
            ):
                matches.append(anchor.id)
        named = {
            g.id: g for name in _aliases(f.tags) for g in by_key[name] if g.id != f.id
        }
        for g in named.values():
            if (
                f.tags.get("wikidata")
                and g.tags.get("wikidata")
                and f.tags["wikidata"] != g.tags["wikidata"]
            ):
                continue
            if (
                _metres(f.point, g.point) <= 350
                or (f.polygon is not None and _covers_point(f.polygon, g.point))
                or (g.polygon is not None and _covers_point(g.polygon, f.point))
            ):
                matches.append(g.id)
        if f.kind in ("boundary", "residential") and not matches:
            f.reason = "unidentified-settlement"
            continue
        for other in matches:
            join(f.id, other)
    wikidata = defaultdict(list)
    for f in rows.values():
        # place:wikidata can identify a class, e.g. a rancho.
        q = f.tags.get("wikidata", "")
        if not f.reason and re.fullmatch(r"Q\d+", q):
            for g in wikidata[q]:
                if _metres(f.point, g.point) < 25000:
                    join(f.id, g.id)
            wikidata[q].append(f)
    for members in chronologies:
        valid = [i for i in members if i in rows and not rows[i].reason]
        for i in valid[1:]:
            if _metres(rows[valid[0]].point, rows[i].point) < 25000:
                join(valid[0], i)
    groups = defaultdict(list)
    for f in rows.values():
        if not f.reason:
            f.group = root(f.id)
            groups[f.group].append(f)
    return groups


def _catalogue_index():
    index, ids = defaultdict(list), defaultdict(list)
    for file in sorted(ROOT.glob("*.json")):
        if (
            file.name.startswith("ohm")
            or "audit" in file.name
            or "reviewed" in file.name
        ):
            continue
        for s in json.loads(file.read_text())["sites"]:
            pid = s.get("pleiades_id")
            periods = s.get("years_ce") or [
                (1 - a, 2 - b if pid else math.nextafter(1 - b, math.inf))
                for a, b in s["phases"]
            ]
            label = f"pleiades/{pid}" if pid else f"{file.stem}/{s['name']}"
            item = (
                Point(s["lon"], s["lat"]),
                periods,
                label,
                not pid or bool(s.get("area_ha")),
            )
            if pid:
                ids[str(pid)].append(item)
            for name in {s["name"], *(n[2] for n in s.get("names", []))}:
                for part in name.split("/"):
                    index[_norm(part)].append(item)
    return index, ids


def _existing(f, index, ids):
    names = _aliases(f.tags)
    candidates = [
        v
        for name in names
        for v in index.get(name, [])
        if _metres(v[0], f.point) <= 1500
    ]
    ref = re.search(r"\d+", f.tags.get("pleiades", f.tags.get("ref:pleiades", "")))
    if ref:
        candidates.extend(ids.get(ref[0], []))
    return candidates


def _mask(poly):
    # The renderer's tangent axes are east and south. Rasterise holes and separate parts together.
    p = poly.representative_point()
    sx, sy = 111195 * math.cos(math.radians(p.y)), 111195
    local = shapely.transform(
        poly, lambda x, y: ((x - p.x) * sx, (p.y - y) * sy), interleaved=False
    )
    cell = max(
        10,
        min(100, math.ceil(math.sqrt(local.area) / 10)),
        math.ceil(max(abs(x) for x in local.bounds) / 100),
    )
    half = max(1, math.ceil(max(abs(x) for x in local.bounds) / cell))
    axis = (np.arange(2 * half) - half + 0.5) * cell
    occupied = np.flatnonzero(shapely.contains_xy(local, axis[None, :], axis[:, None]))
    if not len(occupied):
        return None
    return [
        round(p.y, 7),
        round((p.x + 180) % 360 - 180, 7),
        cell,
        half,
        occupied.tolist(),
    ]


@traced
def compile_groups(groups):
    index, ids = _catalogue_index()
    sites, shapes, links, overrides = [], {}, {}, defaultdict(list)
    for group, features in sorted(groups.items()):
        if group in CURATED_GROUPS:
            links[group] = [f"curated/{CURATED_GROUPS[group]}"]
            continue
        matches = {v[2]: [] for f in features for v in _existing(f, index, ids)}
        surveyed = {}
        for f in features:
            for _, periods, key, measured in _existing(f, index, ids):
                matches[key].extend(periods)
                surveyed[key] = measured
        if matches:
            links[group] = sorted(matches)
        blocked = [p for periods in matches.values() for p in periods]
        bounds = sorted(
            {v for f in features for v in f.span}
            | {
                v
                for p in blocked
                for v in p
                if any(f.span[0] < v < f.span[1] for f in features)
            }
        )
        intervals = []
        for a, b in zip(bounds, bounds[1:]):
            active = [f for f in features if f.span[0] <= a < f.span[1]]
            if not active:
                continue
            overlap = [
                key
                for key, periods in matches.items()
                if any(lo <= a < hi for lo, hi in periods)
            ]
            if overlap:
                if any(surveyed[key] for key in overlap) or not any(
                    f.polygon is not None for f in active
                ):
                    continue
                for key in overlap:
                    overrides[int(key.split("/")[1])].append((a, b))
            best = max(active, key=lambda f: (f.polygon is not None, f.span[0], -f.id))
            point = best.point
            name = best.tags.get("name") or next(
                (f.tags["name"] for f in active if f.tags.get("name")),
                "Unnamed settlement",
            )
            polys = tuple(sorted(f.id for f in active if f.polygon is not None))
            entry = (group, name, round(point.y, 7), round(point.x, 7), polys)
            if intervals and intervals[-1][1] == a and intervals[-1][2] == entry:
                intervals[-1][1] = b
            else:
                intervals.append([a, b, entry])
        for a, b, (key, name, lat, lon, polys) in intervals:
            shape = None
            if polys:
                if polys not in shapes:
                    geom = shapely.union_all(
                        [f.polygon for f in features if f.id in polys]
                    )
                    shapes[polys] = _mask(geom)
                shape = shapes[polys]
            if shape:
                lat, lon = shape[:2]
            sites.append([key, name, lat, lon, a, b, shape[2:] if shape else None])
    return sites, links, overrides


@traced
def bake(planet, out):
    with planet.open("rb") as f:
        if hashlib.file_digest(f, "sha256").hexdigest() != SHA256:
            raise ValueError("planet SHA-256 differs from pinned snapshot")
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        rows = read_features(compact_extract(planet, tmp))
        relations = tmp / "chronology.pbf"
        historical_extract(planet, ["r/type=chronology"], relations, references=False)
        chronology = [
            [_token(m.type, m.ref) for m in o.members if m.type in TYPES]
            for o in osmium.FileProcessor(relations)
        ]
        groups = group_features(rows, chronology)
    sites, links, overrides = compile_groups(groups)
    out.mkdir(parents=True, exist_ok=True)
    packed = zstandard.ZstdCompressor(level=16).compress(
        _encode([sites, dict(sorted(overrides.items()))])
    )
    (out / "ohm.json.zst").write_bytes(packed)
    counts = Counter()
    with (
        (out / "ohm-sources.jsonl.gz").open("wb") as raw,
        gzip.GzipFile(filename="", fileobj=raw, mode="wb", mtime=0) as audit,
    ):
        for f in sorted(rows.values(), key=lambda r: r.id):
            if f.reason:
                result = f.reason
            elif f.group in links or f.id != min(v.id for v in groups[f.group]):
                result = "merged"
            else:
                result = "included"
            counts[result] += 1
            audit.write(
                _encode([f.id, result, f.group, links.get(f.group, []), f.tags]) + b"\n"
            )
    summary = dict(
        snapshot=SNAPSHOT,
        sha256=SHA256,
        candidates=len(rows),
        counts=counts,
        identities=len(groups),
        placements=len(sites),
        mapped_phases=sum(bool(s[-1]) for s in sites),
    )
    (out / "ohm-audit.json").write_text(
        json.dumps(summary, indent=2, sort_keys=True) + "\n"
    )
    print(summary)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("planet", type=Path)
    parser.add_argument("--out", type=Path, default=ROOT)
    args = parser.parse_args()
    configure(None)
    bake(args.planet, args.out)
