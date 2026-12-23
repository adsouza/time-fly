# /// script
# requires-python = ">=3.12"
# dependencies = ["duckdb==1.5.4", "numpy==2.5.5", "shapely==2.2.0", "zstandard==0.25.0"]
# ///
"""Bake today's districts for the caption line (Tony, 2026-12-23).

The OpenHistoricalMap survey names no local division in about half the world's cities, so the
line there opens with the country. This takes each country's districts (Overture `county`; the
districts of China's four municipalities, which are `localadmin` there) and first-level
divisions (`region`) from Overture Maps and packs them by 10° cell, the survey's own:

    uv run --script tools/bakers/bake_districts.py CACHE_DIR crates/timefly/assets

CACHE_DIR keeps the release's `division_area` files (4.6 GB). Each division carries its country's
code, and the game shows it only in a line that names that country (`countries.json`), so no line
can say one state's district lies in another. The United States is left out because the survey has
its counties. Israel and Palestine are left out because the game names the land there itself.

A pack is `today-districts/N.tdp`, for the Nth cell of `data/culture/districts/index.json`, in
the survey tiles' layout (`political.rs::unpack`): a JSON header `[[name, region?, country],
…]` and `[[bounds, division], …]`, then the polygons in 1e-7 degrees.

Map data © OpenStreetMap contributors (ODbL 1.0), geoBoundaries and Esri Community Maps
(CC BY 4.0), via Overture Maps.
"""

import json
import re
import struct
import subprocess
import sys
from collections import Counter, defaultdict
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import duckdb
import numpy as np
import shapely
import zstandard
from shapely.geometry import box

PROJECT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(PROJECT / "tools/bake"))
from timefly_bake.log import configure, traced
from timefly_bake.overture import HOST, keys

RELEASE = "2026-12-16.0"
OUT = PROJECT / "data/culture/districts"
# Shared borders stay shared (degrees; about 500 m). The fallback simplifies each alone.
COVERAGE_TOL = 0.005
ALONE_TOL = 0.0025
SNAP = 1e-4
MUNICIPALITIES = ("CN-BJ", "CN-CQ", "CN-SH", "CN-TJ")
LATIN = re.compile("[\x00-\u024f\u1e00-\u1eff\u2018\u2019\u02bb\u02bc\u2013]+")
# Names the rules in `_tidy` can't mend. None leaves the division out: it overlaps the division
# that runs the place, or it is a statistical or military area, not a government's.
NAMES = {
    "Administrative-territorial units of the left bank of Nistru": None,
    "Aj Jiza": "Giza",
    "Aksai Chin": None,
    "Autonomous Monastic State of the Holy Mountain": "Mount Athos",
    "Bogotá, D.c.": "Bogotá",
    "Central Serbia": None,
    "Ile-de-France": "Île-de-France",
    "Marrakech-Safi": "Marrakesh-Safi",
    "Null": None,
    "Pastoral Unincorporated Area": None,
    "South Tibet": None,
    "Special Geographic Area": None,
    "UNDOF": None,
    "Western Sahara": None,
    "Xizang": "Tibet",
    "Zemam Out": None,
    "Cockle Bay Wharf": None,
    "Halaib Triangle": None,
    "Ilemi Triangle": None,
    "Great East": "Grand Est",
    "Lake": "Beheira",
    "Rioja": "La Rioja",
    "Waterfalls": "Cascades",
    "Makkah Al Mukarramah": "Mecca",
    "Makkah Region": "Mecca Region",
    "P'yŏngyang": "Pyongyang",
    "Riyadh governorate": "Riyadh Governorate",
    "Samarqand Region": "Samarkand Region",
    "qathet Regional District": "Qathet Regional District",
    "constitucional del Callao Province": "Callao Province",
    "Aysen del General Carlos Ibanez del Campo Region": "Aysén Region",
    "imeni Poliny Osipenko Rayon": "Poliny Osipenko Rayon",
    "torghabeh shandiz County": "Torghabeh and Shandiz County",
}
# A code or a leftover, not a name; "25 de Mayo" is one.
LEFTOVER = re.compile(r"_|\d(?!\d* de )|^(Unincorporated|Unorganized|Rest of|Area Outside) ")
# The forms of a name's own government, which the line leaves out.
TIDY = (
    ("\xad", ""),
    (r"^(dell[’']|della |del |des |du |de l[’']|de la |de |d[’']|la )", ""),
    (r"^(okres|Bezirk|Landkreis|Kreis) (.*)", r"\2 District"),
    (r"^Arrondissement (?:des |du |de l[’']|de la |de |d[’'])(.*)", r"\1 Arrondissement"),
    (r"^Bashkia (.*)", r"\1 Municipality"),
    (r"^(.*) vald$", r"\1 Parish"),
    (r"^Sector de (.*)", r"\1 Sector"),
    (r"^Municipality of (.*?) / .*", r"\1"),
    (r"^WILAYAT ", ""),
    (r"^Closed administrative.territorial formation (of )?\"?(.*?)\"?$", r"\2"),
    (r"^(town district|urban okrug) of ", ""),
    (
        r"^([Tt]he )?"
        "((Council|Corporation|District|Rural|Regional|Resort|Summer|Municipal|Local Government) )?"
        "(of the )?(City|Town|Village|Villiage|Hamlet|Borough|County|District|Shire|Municipality"
        "|Muncipality|Council|Community|Region|Urban agglomeration)"
        "( Council)?( of the District)? of (?!.*(Municipality|District)$)",
        "",
    ),
    (r"^(.*), al-$", r"Al-\1"),
    (r" ?\(.*\)$|, [A-Z][\w ,]+$| Local Board Area$", ""),
)
QUERY = f"""
select geometry, subtype <> 'county' and subtype <> 'localadmin', names.primary,
    map_extract(names.common, 'en')[1]
from read_parquet(?) where country = ? and is_land and (subtype = 'county'
    or (subtype in ('region', 'dependency') and admin_level = 1)
    or (subtype = 'localadmin' and region in {MUNICIPALITIES}))
order by id"""


@traced
def download(cache):
    cache.mkdir(parents=True, exist_ok=True)
    jobs = []
    for i, key in enumerate(keys(RELEASE, "divisions", "division_area")):
        path = cache / f"{i}.parquet"
        if not path.exists():
            part = path.with_suffix(".part")
            get = ["curl", "-sSf", "--retry", "8", "--retry-all-errors", "-C", "-"]
            jobs.append((subprocess.Popen([*get, "-o", part, f"{HOST}/{key}"]), part, path))
    for job, part, path in jobs:
        if job.wait():
            raise RuntimeError(f"Could not download {path.name}")
        part.replace(path)


def _english(country, name, given):
    """The name on the English map, or None where the source has none in Latin letters."""
    if given and LATIN.fullmatch(given):
        name = given
    elif not name or not LATIN.fullmatch(name):
        return None
    return _tidy(country, name)


def _tidy(country, name):
    if re.search("[\x80-\x9f]", name):
        name = name.encode("latin-1").decode()  # UTF-8 read as Latin-1
    name = NAMES.get(name, name)
    if not name or LEFTOVER.search(name):
        return None
    for pattern, kept in TIDY:
        name = re.sub(pattern, kept, name)
    if country == "CN":
        name = re.sub(r" (City|Prefecture)$", "", name)
    return name.title() if name.isupper() else name


def _polygons(geometry):
    if geometry.geom_type == "Polygon":
        return [] if geometry.is_empty else [geometry]
    return [p for g in getattr(geometry, "geoms", ()) for p in _polygons(g)]


def _simplified(shapes):
    try:
        out = shapely.coverage_simplify(shapes, COVERAGE_TOL)
        if shapely.is_valid(out).all():
            return out
    except shapely.GEOSException:
        pass
    return shapely.make_valid(shapely.simplify(shapes, ALONE_TOL))


def _country(job):
    cache, code = job
    db = duckdb.connect()
    db.sql("set threads = 1")
    rows = db.execute(QUERY, [str(cache / "*.parquet"), code]).fetchall()
    out = []
    for region in (False, True):
        kind = [r for r in rows if r[1] == region]
        if not kind:
            continue
        shapes = np.array([shapely.from_wkb(r[0]) for r in kind], dtype=object)
        for (_, _, name, given), shape in zip(kind, _simplified(shapes)):
            shown = _english(code, name, given)
            parts = _polygons(shape)
            if shown and parts:
                out.append((shown, region, code, parts))
    return out


def _cells(bounds):
    w, s, e, n = bounds
    x0, x1 = (min(35, max(0, int((v + 180) // 10))) for v in (w, e))
    y0, y1 = (min(17, max(0, int((v + 90) // 10))) for v in (s, n))
    return [(x, y) for x in range(x0, x1 + 1) for y in range(y0, y1 + 1)]


def _packed(parts):
    """Ring counts and deltas, as the survey tiles hold them."""
    out = [struct.pack("<I", 1 + len(parts.interiors))]
    for ring in (parts.exterior, *parts.interiors):
        xy = np.rint(np.asarray(ring.coords)[:-1] * 1e7).astype("<i4")
        xy[1:] -= xy[:-1].copy()
        out += [struct.pack("<I", len(xy)), xy.tobytes()]
    return b"".join(out)


@traced
def bake(cache, assets):
    download(cache)
    labels = json.loads((OUT / "countries.json").read_bytes())
    db = duckdb.connect()
    codes = db.execute(
        "select country from read_parquet(?) where country is not null "
        "and subtype in ('county', 'region', 'dependency') group by 1 order by count(*) desc, 1",
        [str(cache / "*.parquet")],
    ).fetchall()
    with ProcessPoolExecutor() as pool:
        jobs = [(cache, code) for (code,) in codes if code in labels]
        divisions = [d for r in pool.map(_country, jobs) for d in r]
    tiles = defaultdict(list)
    for i, d in enumerate(divisions):
        for shape in d[3]:
            over = _cells(shape.bounds)
            for x, y in over:
                rect = box(x * 10 - 180, y * 10 - 90, x * 10 - 170, y * 10 - 80)
                piece = shape if len(over) == 1 else shape.intersection(rect)
                for p in _polygons(shapely.set_precision(piece, SNAP)):
                    tiles[y * 36 + x].append((i, p))
    folder = assets / "today-districts"
    folder.mkdir(parents=True, exist_ok=True)
    for old in folder.glob("*.tdp"):
        old.unlink()
    squeeze = zstandard.ZstdCompressor(level=19)
    for number, cell in enumerate(sorted(tiles)):
        used = sorted({i for i, _ in tiles[cell]})
        at = {i: n for n, i in enumerate(used)}
        header = [
            [divisions[i][:3] for i in used],
            [[[round(v, 4) for v in p.bounds], at[i]] for i, p in tiles[cell]],
        ]
        head = json.dumps(header, ensure_ascii=False, separators=(",", ":")).encode()
        body = b"".join(_packed(p) for _, p in tiles[cell])
        raw = struct.pack("<I", len(head)) + head + body
        (folder / f"{number}.tdp").write_bytes(squeeze.compress(raw))
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "index.json").write_text(json.dumps(sorted(tiles)) + "\n")
    count = Counter(d[1] for d in divisions)
    audit = {
        "release": RELEASE,
        "districts": count[False],
        "regions": count[True],
        "countries": len({d[2] for d in divisions}),
    }
    (OUT / "audit.json").write_text(json.dumps(audit, ensure_ascii=False, indent=2) + "\n")


if __name__ == "__main__":
    configure(None)
    bake(Path(sys.argv[1]), Path(sys.argv[2]))
