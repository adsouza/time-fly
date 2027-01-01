# /// script
# requires-python = ">=3.11"
# dependencies = ["aiohttp", "fsspec", "numpy", "pyarrow", "requests", "shapely"]
# ///
"""Bake the world's power plants (`data/landmarks/power_plants/plants.json`).

    uv run --script tools/bakers/bake_power_plants.py fetch CACHE_DIR [--release R]
    uv run --script tools/bakers/bake_power_plants.py bake CACHE_DIR data/landmarks/power_plants/plants.json

Sources (see `data/landmarks/power_plants/README.md` for the licences):

- **Where a plant stands:** OpenStreetMap's outline of it, through Overture Maps'
  `base/infrastructure`, with its cooling towers where they are mapped and its generators counted.
- **How big it is and since when:** OpenStreetMap's own tags, WRI's Global Power Plant Database
  v1.3.0 and Wikidata.
- **Plants that are gone:** Wikidata's, where it gives a place and a starting year.

A plant's works are a rectangle that fits inside its outline, beside its cooling towers and as near
its generators as it goes; what fills the rectangle is the game's. Wind and solar farms have tables
of their own (`bake_wind.py`, `bake_solar.py`).
"""

from __future__ import annotations

import argparse
import csv
import hashlib
import io
import json
import math
import re
import sys
import urllib.parse
import urllib.request
import zipfile
from collections import Counter, defaultdict
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, field
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "bake"))
from timefly_bake.log import traced

ROOT = Path(__file__).resolve().parents[2]
RELEASE = "2026-12-16.0"
# WRI's database as `data/sources.json` pins it.
WRI_FILE = "power/global_power_plant_database_v_1_3.zip"
SPARQL = "https://query-next.wikidata.org/sparql"
# Wikidata's thermal, nuclear and geothermal power stations, with their subclasses.
CLASSES = {"thermal": "Q200297", "nuclear": "Q134447", "geothermal": "Q30565277"}
QUERY = """SELECT ?p ?pLabel ?c ?tl ?op ?sv ?inc ?cl ?re ?mw ?u WHERE {
 ?p wdt:P31 ?t . ?t wdt:P279* wd:%s . ?p wdt:P625 ?c .
 OPTIONAL{?t rdfs:label ?tl FILTER(LANG(?tl)="en")}
 OPTIONAL{?p wdt:P1619 ?op} OPTIONAL{?p wdt:P729 ?sv} OPTIONAL{?p wdt:P571 ?inc}
 OPTIONAL{?p wdt:P3999 ?cl} OPTIONAL{?p wdt:P730 ?re}
 OPTIONAL{?p p:P2109/psv:P2109 ?n . ?n wikibase:quantityAmount ?mw ; wikibase:quantityUnit ?u}
 OPTIONAL{?p rdfs:label ?pLabel FILTER(LANG(?pLabel)="en")}
}"""
# Wikidata's units of power, in MW.
UNITS_MW = {"Q6982035": 1.0, "Q3320608": 1e-3, "Q25236": 1e-6, "Q3225": 1e-6, "Q12789864": 1e3}
USER_AGENT = "power-plant-table-baker/1.0"
DEG_M = 111_195.0
PRESENT = 2026

# The least capacity (MW) that gets a plant of each fuel its place.
LEAST_MW = {
    "coal": 50,
    "nuclear": 10,
    "gas": 100,
    "oil": 100,
    "waste": 20,
    "biomass": 30,
    "geothermal": 10,
    "hydro": 100,
}
# The table's styles, in the order of their numbers (`PowerPlantStyle` in the game).
STYLES = (
    "brick",
    "coal",
    "steam",
    "combined_cycle",
    "gas_turbine",
    "nuclear",
    "geothermal",
    "biomass",
    "hydro",
    "boxed",
)
# A plant built before this was a brick hall with chimneys.
BRICK_UNTIL = 1946
# A plant that nobody dates stands only today, as most built since do: it is given this year.
UNDATED = 2001
# A dated plant of Wikidata's that no map shows today, with no closing year, went by this one.
GONE_BY = 2001
# The narrowest round cooling tower (m) taken for a natural-draught one when its tags don't say.
NATURAL_M = 40.0
MOST_TOWERS = 12
# A tower farther than this (m) from the works belongs to another part of the plant.
TOWERS_WITHIN_M = 900.0
# Plants that no source dates but everyone knows.
KNOWN = {"Drax Power Station": 1974}
# Reactors that stand in square buildings and not under domes: those that boil their water, those of
# graphite, and those cooled by gas; by the type on the map or, where it gives none, by name.
BOXED = re.compile(r"BWR|AGR|UNGG|RBMK|Magnox", re.I)
BOXED_NAMES = re.compile(
    r"Kashiwazaki|Fukushima|Hamaoka|Onagawa|Shika\b|Higashid|T[oō]kai|Forsmark|Oskarshamn|Olkiluoto|"
    r"Barseb|Смоленск|Ленинград|Курск|Chornobyl|Ignalina|Bilibino|Dungeness|Hinkley|Hunterston|"
    r"Heysham|Hartlepool|Torness|Oldbury|Wylfa|Bradwell|Berkeley|Trawsf|Chapelcross|Calder Hall|"
    r"Brunsb|Kr[uü]mmel|W[uü]rgassen|Gundremm|M[uü]hleberg|Caorso|Marcoule|Oyster Creek|Pilgrim|"
    r"Vermont Yankee|Duane Arnold|Browns Ferry|Peach Bottom|Brunswick|Hatch|Cooper Nuc|Monticello|"
    r"Quad Cities|Dresden|Fermi|Hope Creek|FitzPatrick|Nine Mile|Susquehanna|Limerick|LaSalle|"
    r"Columbia Gen|Laguna Verde|Tarapur|Cofrentes|Jinshan|Kuosheng",
    re.I,
)
# A plant of this size (MW) that burns wood was built for coal.
COAL_ONCE_MW = 300.0
# What a plant keeps clear round a cooling tower (m).
# A plant's site: how far out of its outline a building still counts (m), how far it grows at a
# time and at most from the works' middle (m), and the share of each step that the outline holds.
SITE_SLACK_M = 20.0
SITE_STEP_M = 10.0
SITE_MOST_M = 1_000.0
SITE_HELD = 0.85
TOWER_GAP_M = 12.0
FUEL_OF = {
    "coal": "coal",
    "petcoke": "coal",
    "lignite": "coal",
    "peat": "coal",
    "gas": "gas",
    "cogeneration": "gas",
    "abandoned_mine_methane": "gas",
    "oil": "oil",
    "diesel": "oil",
    "waste": "waste",
    "biomass": "biomass",
    "biogas": "biomass",
    "nuclear": "nuclear",
    "geothermal": "geothermal",
    "hydro": "hydro",
}
# What a reactor takes to build, and how long its buildings stand after it has closed (years).
REACTOR_YEARS = 7
REACTOR_STANDS = 25
# Before this no plant ran gas turbines on this scale: what it has now came later, at the earliest in
# `TURBINES_FROM`, in place of boilers.
TURBINES_BEFORE = 1968
TURBINES_FROM = 1995
NEVER_BUILT = re.compile(r"propos|cancel|planned|unfinished|unbuilt|project\b", re.I)


@dataclass
class Plant:
    """A plant as its sources give it; `outline` is in degrees, longitude first."""

    name: str
    fuel: str
    mw: float
    outline: object
    years: dict[str, int] = field(default_factory=dict)
    units: int = 0
    kinds: Counter = field(default_factory=Counter)
    generators: list = field(default_factory=list)
    towers: list = field(default_factory=list)
    cells: int = 0
    gone: int = 0


# --- fetch ---------------------------------------------------------------------------------------


@traced
def fetch(cache: Path, release: str) -> None:
    cache.mkdir(parents=True, exist_ok=True)
    zipped = cache / Path(WRI_FILE).name
    if not zipped.exists():
        files = json.loads((ROOT / "data/sources.json").read_text())["files"]
        pin = next(f for f in files if f["path"] == WRI_FILE)
        found = ask(pin["url"])
        if hashlib.sha256(found).hexdigest() != pin["sha256"]:
            raise SystemExit(f"{pin['url']} is not the file that data/sources.json pins")
        zipped.write_bytes(found)
    for name, cls in CLASSES.items():
        out = cache / f"wikidata-{name}.json"
        if not out.exists():
            query = urllib.parse.urlencode({"query": QUERY % cls})
            found = json.loads(ask(f"{SPARQL}?{query}", accept="application/json"))
            out.write_text(json.dumps(found["results"]["bindings"]))
    fetch_osm(cache / "osm", release)


@traced
def ask(url: str, accept: str = "*/*") -> bytes:
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT, "Accept": accept})
    with urllib.request.urlopen(request, timeout=170) as answer:
        return answer.read()


@traced
def fetch_osm(out: Path, release: str) -> None:
    """Overture's plants, generators and cooling towers, less the wind's and the sun's."""
    import fsspec
    import pyarrow as pa
    import pyarrow.compute as pc
    import pyarrow.parquet as pq
    from timefly_bake import overture

    out.mkdir(exist_ok=True)
    fs = fsspec.filesystem("https", client_kwargs={"trust_env": True})
    classes = pa.array(["plant", "generator", "cooling"])

    def one(key: str) -> None:
        done = out / f"{Path(key).stem}.parquet"
        if done.exists():
            return
        f = pq.ParquetFile(fs.open(f"{overture.HOST}/{key}", block_size=1 << 20), pre_buffer=True)
        kept = []
        for group in range(f.metadata.num_row_groups):
            t = f.read_row_group(
                group, columns=["id", "class", "names", "wikidata", "source_tags", "geometry"]
            )
            t = t.filter(pc.is_in(t["class"], classes))
            tags = [dict(s or []) for s in t["source_tags"].to_pylist()]
            kept.append(t.filter(pa.array([not of_wind_or_sun(s) for s in tags], pa.bool_())))
        part = done.with_suffix(".part")
        pq.write_table(pa.concat_tables(kept), part, compression="zstd")
        part.replace(done)

    with ThreadPoolExecutor(6) as pool:
        list(pool.map(one, overture.keys(release, "base", "infrastructure")))


@traced
def of_wind_or_sun(tags: dict[str, str]) -> bool:
    source = tags.get("plant:source", "") + tags.get("generator:source", "")
    return "solar" in source or "wind" in source


# --- what the sources say ------------------------------------------------------------------------


@traced
def megawatts(text: str | None) -> float:
    """The capacity in a tag like `1,200 MW` or `48.5 MWe`; 0 where there is none."""
    m = re.match(r"\s*([\d.,\s]+?)\s*([kMG]?)W", text or "")
    if not m:
        return 0.0
    digits = m[1].replace(" ", "")
    # A comma before three digits parts the thousands; elsewhere it is the decimal one.
    digits = re.sub(r",(?=\d{3}(\D|$))", "", digits).replace(",", ".")
    try:
        return float(digits) * {"k": 1e-3, "M": 1.0, "G": 1e3, "": 1e-6}[m[2]]
    except ValueError:
        return 0.0


@traced
def year_of(text: str | None) -> int:
    """The first year in `text` in which a power plant can have started; 0 where there is none."""
    for found in re.findall(r"\d{4}", text or ""):
        if 1880 <= int(found) <= PRESENT:
            return int(found)
    return 0


@traced
def fuel_of(source: str | None) -> str | None:
    """The fuel a plant burns first, of a tag like `gas;oil`."""
    fuels = [FUEL_OF.get(s.strip().lower()) for s in re.split("[;,]", source or "")]
    # A plant that burns coal at all has coal's yard, boilers and chimneys.
    known = [f for f in fuels if f]
    return "coal" if "coal" in known else next(iter(known), None)


@traced
def read_wri(cache: Path) -> list[dict]:
    with zipfile.ZipFile(cache / Path(WRI_FILE).name) as z:
        inside = next(n for n in z.namelist() if n.endswith("global_power_plant_database.csv"))
        text = io.TextIOWrapper(z.open(inside), "utf-8")
        rows = []
        for r in csv.DictReader(text):
            fuel = fuel_of(r["primary_fuel"])
            if fuel is None:
                continue
            rows.append(
                {
                    "name": r["name"],
                    "fuel": fuel,
                    "mw": float(r["capacity_mw"]),
                    "lat": float(r["latitude"]),
                    "lon": float(r["longitude"]),
                    "year": year_of(r["commissioning_year"]),
                }
            )
    return rows


@traced
def read_wikidata(cache: Path) -> dict[str, dict]:
    """Wikidata's plants by their number: name, place, fuel, capacity and years."""
    out: dict[str, dict] = {}
    for cls in CLASSES:
        for b in json.loads((cache / f"wikidata-{cls}.json").read_text()):
            at = re.match(r"(?i)point\(([-\d.]+) ([-\d.]+)\)", b["c"]["value"])
            qid = b["p"]["value"].rsplit("/", 1)[1]
            name = b.get("pLabel", {}).get("value", "")
            if at is None or NEVER_BUILT.search(name):
                continue
            row = out.setdefault(
                qid,
                {"name": name, "lon": float(at[1]), "lat": float(at[2]), "mw": 0.0}
                | {"fuel": None, "start": 0, "gone": 0},
            )
            row["fuel"] = row["fuel"] or fuel_in(cls, b.get("tl", {}).get("value", ""))
            unit = UNITS_MW.get(b.get("u", {}).get("value", "").rsplit("/", 1)[-1])
            if unit and "mw" in b:
                row["mw"] = max(row["mw"], float(b["mw"]["value"]) * unit)
            starts = [year_of(b[k]["value"]) for k in ("sv", "op") if k in b]
            if not any(starts) and "inc" in b:
                # A reactor's inception is when its building began.
                begun = year_of(b["inc"]["value"])
                starts = [begun + REACTOR_YEARS if begun and cls == "nuclear" else begun]
            ends = [year_of(b[k]["value"]) for k in ("re", "cl") if k in b]
            row["start"] = earliest([row["start"], *starts])
            row["gone"] = max([row["gone"], *ends])
    return out


@traced
def fuel_in(cls: str, label: str) -> str | None:
    """The fuel that a class of Wikidata's names."""
    if cls != "thermal":
        return cls
    words = {"coal": "coal", "lignite": "coal", "gas": "gas", "combined": "gas", "oil": "oil"}
    words |= {"diesel": "oil", "biomass": "biomass", "wast": "waste", "nuclear": "nuclear"}
    words |= {"geothermal": "geothermal", "incinerat": "waste", "peat": "coal"}
    return next((fuel for word, fuel in words.items() if word in label.lower()), None)


@traced
def earliest(years: list[int]) -> int:
    return min((y for y in years if y), default=0)


@traced
def read_osm(cache: Path, wikidata: dict[str, dict]) -> list[Plant]:
    """OpenStreetMap's plants that have an outline, each with the generators and cooling towers on
    its ground."""
    import pyarrow as pa
    import pyarrow.parquet as pq
    import shapely

    files = sorted((cache / "osm").glob("*.parquet"))
    t = pa.concat_tables([pq.read_table(f) for f in files])
    cls = np.array(t["class"].to_pylist())
    tags = [dict(s or []) for s in t["source_tags"].to_pylist()]
    names = t["names"].to_pylist()
    qids = t["wikidata"].to_pylist()
    geo = shapely.from_wkb(t["geometry"].to_numpy())
    area = np.isin(shapely.get_type_id(geo), (3, 6))
    at = [i for i in np.nonzero((cls == "plant") & area)[0] if not hidden(tags[i])]
    plants = []
    for i in at:
        known = wikidata.get(qids[i] or tags[i].get("wikidata", ""), {})
        plants.append(
            Plant(
                name=name_of(names[i]) or known.get("name", ""),
                fuel=fuel_of(tags[i].get("plant:source")) or "",
                mw=megawatts(tags[i].get("plant:output:electricity")) or known.get("mw", 0.0),
                outline=shapely.make_valid(geo[i]),
                years={
                    "osm": year_of(tags[i].get("start_date")),
                    "wikidata": known.get("start", 0),
                },
            )
        )
    tree = shapely.STRtree([p.outline for p in plants])
    centres = shapely.centroid(geo)
    for kind, take in (("generator", take_generator), ("cooling", take_tower)):
        own = np.nonzero(cls == kind)[0]
        for a, b in tree.query(centres[own], predicate="within").T:
            take(plants[b], tags[own[a]], geo[own[a]], centres[own[a]])
    return plants


@traced
def hidden(tags: dict[str, str]) -> bool:
    return tags.get("location") == "underground" or tags.get("layer", "0").startswith("-")


@traced
def name_of(names: dict | None) -> str:
    """The English name, where the map has one."""
    if not names:
        return ""
    common = dict(names.get("common") or [])
    return common.get("en") or names.get("primary") or ""


@traced
def take_generator(p: Plant, tags: dict[str, str], _shape: object, at: object) -> None:
    p.units += 1
    p.kinds[tags.get("generator:type", "")] += 1
    p.generators.append((at.x, at.y))
    p.fuel = p.fuel or fuel_of(tags.get("generator:source")) or ""


@traced
def take_tower(p: Plant, tags: dict[str, str], shape: object, at: object) -> None:
    """A cooling tower: a great round one by its place and width, any other as a cell."""
    import shapely

    size = metres(shape, at.y)
    across = 2.0 * math.sqrt(size.area / math.pi)
    round_ = size.length > 0 and 4 * math.pi * size.area / size.length**2 > 0.9
    draught = tags.get("cooling:method") or ""
    natural = draught == "natural_draft" or (not draught and across >= NATURAL_M)
    if round_ and natural and across >= 20.0:
        if not any(shapely.distance(at, shapely.Point(x, y)) * DEG_M < 20 for x, y, _ in p.towers):
            p.towers.append((at.x, at.y, across))
    else:
        p.cells += 1


@traced
def metres(shape: object, lat: float) -> object:
    """`shape` in metres east and north of the equator and Greenwich, true at `lat`."""
    import shapely

    scale = np.array([DEG_M * math.cos(math.radians(lat)), DEG_M])
    return shapely.transform(shape, lambda c: c * scale)


# --- joining them --------------------------------------------------------------------------------


@traced
def join_wri(plants: list[Plant], wri: list[dict]) -> Counter:
    """Gives each mapped plant what the database says of it: the plants on its ground and, for one
    with none, the nearest of its fuel and size within 2 km."""
    import shapely

    points = shapely.points([[r["lon"], r["lat"]] for r in wri])
    tree = shapely.STRtree(points)
    how = Counter()
    for p in plants:
        cos = max(math.cos(math.radians(p.outline.centroid.y)), 0.1)
        near = tree.query(p.outline.buffer(2000.0 / DEG_M / cos))
        best = None
        for i in near:
            r = wri[i]
            d = shapely.distance(points[i], p.outline) * DEG_M
            alike = p.mw and 0.5 <= r["mw"] / p.mw <= 2.0
            # On its own ground another fuel is what it burned before.
            other = bool(p.fuel) and kin(p.fuel) != kin(r["fuel"])
            if (d > 300 or p.fuel == "hydro" or r["fuel"] == "hydro") and (other or not alike):
                continue
            # Several rows can lie on one plant's ground: the one most like it speaks for it.
            unlike = abs(math.log(max(r["mw"], 1) / p.mw)) if p.mw else -math.log(max(r["mw"], 1))
            score = (d > 300, other, unlike, d)
            if best is None or score < best[0]:
                best = (score, r)
        if best is None:
            how["no row"] += 1
            continue
        r = best[1]
        how["row"] += 1
        p.fuel = p.fuel or r["fuel"]
        p.mw = p.mw or r["mw"]
        p.name = p.name or r["name"]
        p.years["wri"] = r["year"]
    return how


@traced
def kin(fuel: str) -> str:
    """Fuels that one plant may burn by turns, as one."""
    return {"oil": "gas", "biomass": "coal", "waste": "coal"}.get(fuel, fuel)


@traced
def join_wikidata(plants: list[Plant], wikidata: dict[str, dict]) -> list[dict]:
    """Dates the mapped plants by the Wikidata plants on their ground, and returns those that no map
    shows today."""
    import shapely

    rows = [r for r in wikidata.values() if r["start"]]
    tree = shapely.STRtree([p.outline for p in plants])
    lost = []
    for r in rows:
        at = shapely.Point(r["lon"], r["lat"])
        on = tree.query(at.buffer(400.0 / DEG_M), predicate="intersects")
        for i in on:
            p = plants[i]
            fits = not (p.fuel and r["fuel"]) or kin(p.fuel) == kin(r["fuel"])
            # An older plant that closed on the same ground is not this one.
            if fits and not r["gone"]:
                p.years["wikidata"] = earliest([p.years.get("wikidata", 0), r["start"]])
        if len(on) == 0:
            lost.append(r)
    return lost


@traced
def big_enough(p: Plant) -> bool:
    return p.fuel in LEAST_MW and p.mw >= LEAST_MW[p.fuel]


@traced
def drop_nested(plants: list[Plant]) -> list[Plant]:
    """Of plants mapped one in another (a station and its units), the biggest."""
    import shapely

    order = sorted(plants, key=lambda p: (-p.mw, p.outline.centroid.x))
    shapes = [p.outline for p in order]
    tree = shapely.STRtree(shapes)
    gone = set()
    for i, p in enumerate(order):
        if i in gone:
            continue
        for j in tree.query(p.outline, predicate="intersects"):
            shared = shapely.intersection(p.outline, shapes[j]).area if j > i else 0.0
            if shared > 0.4 * min(p.outline.area, shapes[j].area):
                gone.add(int(j))
    return [p for i, p in enumerate(order) if i not in gone]


# --- the works -----------------------------------------------------------------------------------


@traced
def style_of(p: Plant, built: int) -> str:
    if p.fuel == "nuclear":
        kinds = [k for k in p.kinds if "WR" in k.upper() or BOXED.search(k)]
        boxed = [BOXED.search(k) for k in kinds] or [BOXED_NAMES.search(p.name)]
        return "boxed" if all(boxed) else "nuclear"
    if p.fuel in ("geothermal", "hydro"):
        return p.fuel
    if built < BRICK_UNTIL:
        return "brick"
    if p.fuel in ("waste", "biomass") and p.mw < COAL_ONCE_MW:
        return "biomass"
    if p.fuel in ("coal", "waste", "biomass"):
        return "coal"
    turbines = p.kinds["gas_turbine"] + p.kinds["reciprocating_engine"]
    if p.kinds["combined_cycle"]:
        return "combined_cycle"
    if turbines and turbines >= p.kinds["steam_turbine"] + p.kinds["steam_generator"]:
        # Gas turbines with a steam turbine beside them share its boilers' heat.
        return "combined_cycle" if p.kinds["steam_turbine"] else "gas_turbine"
    if built < 1990 or p.fuel == "oil":
        return "steam"
    return "combined_cycle"


@traced
def units_of(p: Plant, style: str) -> int:
    """How many boilers, reactors or blocks: as many as are mapped, else as its size asks."""
    each = {"brick": 30, "coal": 350, "steam": 250, "combined_cycle": 400, "gas_turbine": 90}
    each |= {"nuclear": 1000, "boxed": 1000, "geothermal": 40, "biomass": 60, "hydro": 150}
    guess = max(1, round(p.mw / each[style]))
    mapped = p.units if 0 < p.units <= 4 * guess else 0
    return min(mapped or guess, 4 if style in ("brick", "biomass", "geothermal") else 8)


@traced
def works_sizes(style: str, mw: float, units: int) -> list[tuple[float, float]]:
    """The works' length and width (m), the wished for first, then what a tighter ground allows."""
    big = min(1.0, mw / max(units, 1) / 600.0)
    if style == "brick":
        best = (min(60 + 0.5 * mw, 170), min(55 + 0.15 * mw, 90))
        return [best, (0.7 * best[0], 0.8 * best[1]), (45, 40)]
    if style in ("coal", "steam"):
        bay = (46 if style == "coal" else 40) + 34 * big
        length = max(units * bay + 40, 110)
        deep = 130 + 60 * big
        yard = 120 if style == "coal" else 60
        full = [(length, deep + yard), (length, deep), (0.8 * length, 0.8 * deep)]
        return [*full, (0.6 * length, 0.7 * deep), (90, 80), (60, 55)]
    if style == "combined_cycle":
        full = (max(units * 62, 70), 140)
        return [full, (0.75 * full[0], 110), (0.5 * full[0] + 15, 90), (60, 55)]
    if style == "gas_turbine":
        full = (max(units * 26, 50), 60)
        return [full, (0.7 * full[0], 50), (45, 35)]
    if style in ("nuclear", "boxed"):
        full = (max(units * 95 + 30, 150), 210)
        return [full, (0.8 * full[0], 170), (0.65 * full[0], 130), (90, 90)]
    if style == "geothermal":
        return [(60 + 35 * units, 85), (60, 60), (40, 35)]
    return [(150, 75), (115, 60), (80, 45), (55, 35)]


@traced
def fit(
    ground: object, wanted: list[tuple[float, float]], near: tuple[float, float]
) -> tuple[float, float, float, float, float] | None:
    """The first of the `wanted` rectangles that goes inside `ground` (m), as near `near` as it
    goes: its middle, its length's turn clockwise from north (radians), its length and width."""
    import shapely

    frame = np.array(shapely.minimum_rotated_rectangle(ground).exterior.coords)
    sides = np.diff(frame[:3], axis=0)
    long = sides[np.argmax(np.hypot(*sides.T))]
    turn = math.atan2(long[0], long[1])
    x0, y0, x1, y1 = ground.bounds
    step = max((x1 - x0) / 24, (y1 - y0) / 24, 5.0)
    xs, ys = np.meshgrid(np.arange(x0, x1 + step, step), np.arange(y0, y1 + step, step))
    at = np.vstack([np.column_stack([xs.ravel(), ys.ravel()]), [near]])
    at = at[np.argsort(np.hypot(*(at - near).T), kind="stable")]
    shapely.prepare(ground)
    at = at[shapely.contains_xy(ground, at)]
    for length, width in wanted:
        found = []
        for yaw in (turn, turn + math.pi / 2, turn + math.pi / 4, turn - math.pi / 4):
            boxes = rectangles(at, yaw, length, width)
            inside = np.nonzero(shapely.covers(ground, boxes))[0]
            if len(inside):
                # Askew to its own ground only where that brings it much nearer.
                askew = 0.0 if yaw in (turn, turn + math.pi / 2) else 60.0
                found.append((math.dist(at[inside[0]], near) + askew, yaw, inside[0]))
        if found:
            _, yaw, i = min(found)
            return (*at[i], yaw, length, width)
    return None


@traced
def rectangles(at: np.ndarray, yaw: float, length: float, width: float) -> np.ndarray:
    import shapely

    along = np.array([math.sin(yaw), math.cos(yaw)]) * length / 2
    across = np.array([math.cos(yaw), -math.sin(yaw)]) * width / 2
    corners = [along + across, along - across, -along - across, -along + across, along + across]
    return shapely.polygons(at[:, None, :] + np.array(corners)[None, :, :])


@traced
def place(p: Plant, style: str, units: int) -> tuple | None:
    """Where a mapped plant's works and cooling towers stand: latitude, longitude, yaw (degrees),
    length, width, the towers as (along, across, width) from the works' middle, and the plant's
    whole site as `site` gives it."""
    import shapely

    c = p.outline.centroid
    scale = np.array([DEG_M * math.cos(math.radians(c.y)), DEG_M])
    local = lambda pts: (np.array(pts, float).reshape(-1, 2) - [c.x, c.y]) * scale  # noqa: E731
    ground = shapely.transform(p.outline, lambda a: (a - [c.x, c.y]) * scale)
    ground = max(shapely.get_parts(ground), key=shapely.area)
    if ground.geom_type != "Polygon" or ground.area < 400:
        return None
    towers = [(*local([t[:2]])[0], t[2]) for t in p.towers[:MOST_TOWERS]]
    if style == "hydro":
        found = powerhouse(ground)
    else:
        free = ground.buffer(6.0)
        for x, y, d in towers:
            free = free.difference(shapely.Point(x, y).buffer(d / 2 + TOWER_GAP_M))
        free = max(shapely.get_parts(free), key=shapely.area)
        middle = free.representative_point() if not free.contains(free.centroid) else free.centroid
        near = np.median(local(p.generators), axis=0) if p.generators else (middle.x, middle.y)
        found = fit(free, works_sizes(style, p.mw, units), tuple(near))
    if found is None:
        return None
    x, y, yaw, length, width = found
    along, across = (math.sin(yaw), math.cos(yaw)), (math.cos(yaw), -math.sin(yaw))
    placed = [
        (
            round((tx - x) * along[0] + (ty - y) * along[1]),
            round((tx - x) * across[0] + (ty - y) * across[1]),
            round(d),
        )
        for tx, ty, d in towers
        if math.hypot(tx - x, ty - y) < TOWERS_WITHIN_M
    ]
    lon, lat = c.x + x / scale[0], c.y + y / scale[1]
    whole = site(ground, (x, y), yaw, (length, width))
    return lat, lon, math.degrees(yaw) % 360, length, width, placed, whole


@traced
def site(
    ground: object, at: tuple[float, float], yaw: float, works: tuple[float, float]
) -> list[int]:
    """The rectangle round the works that the plant's outline holds, with their turn: how far its
    middle lies along and across from theirs, and its length and width (m). The buildings mapped on
    it are the plant's own."""
    import shapely
    from shapely import affinity

    # In the works' frame, along `x` and across `y`.
    turned = affinity.translate(ground.buffer(SITE_SLACK_M), -at[0], -at[1])
    turned = affinity.rotate(turned, math.degrees(yaw), origin=(0, 0))
    turned = affinity.affine_transform(turned, [0, 1, 1, 0, 0, 0])
    shapely.prepare(turned)
    half = np.array(works) / 2
    sides = [-half[0], -half[1], half[0], half[1]]
    growing = [0, 1, 2, 3]
    while growing:
        for k in list(growing):
            strip = list(sides)
            strip[(k + 2) % 4] = sides[k]
            strip[k] = grown = sides[k] + (SITE_STEP_M if k > 1 else -SITE_STEP_M)
            box = shapely.box(*strip)
            held = turned.intersection(box).area > SITE_HELD * box.area
            if held and abs(grown) < SITE_MOST_M:
                sides[k] = grown
            else:
                growing.remove(k)
    x0, y0, x1, y1 = sides
    return [round(v) for v in ((x0 + x1) / 2, (y0 + y1) / 2, x1 - x0, y1 - y0)]


@traced
def powerhouse(ground: object) -> tuple | None:
    """A hydro plant's outline, where it is the powerhouse's own and not the whole works': the
    rectangle round it."""
    import shapely

    box = shapely.minimum_rotated_rectangle(ground)
    sides = np.diff(np.array(box.exterior.coords)[:3], axis=0)
    size = np.hypot(*sides.T)
    i = int(np.argmax(size))
    length, width = float(size[i]), float(size[1 - i])
    if ground.area < 0.6 * box.area or not (12 <= width <= 90 and 25 <= length <= 450):
        return None
    c = box.centroid
    return c.x, c.y, math.atan2(sides[i][0], sides[i][1]), length, width


@traced
def dams() -> list[tuple[float, float, float]]:
    """The dams the game builds itself, whose models have their own powerhouses or leave no room for
    one: latitude, longitude and reach (m)."""
    walls = json.loads((ROOT / "data/landmarks/dam_walls.json").read_text())["walls"]
    out = [(*w["anchor"], w["length_m"] / 2 + 500.0) for w in walls]
    text = (ROOT / "data/hydrology/gorges.json").read_text()
    for g in json.loads(text)["gorges"]:
        for lat, lon in points_in(g):
            out.append((lat, lon, 500.0))
    for e in json.loads((ROOT / "data/landmarks/landmarks.json").read_text())["entries"]:
        if re.search(r"\bdams?\b", e["name"], re.I):
            out.append((*e["anchor"], max(e["footprint"]["rect"]) / 2 + 800.0))
    return out


@traced
def points_in(value: object) -> list[tuple[float, float]]:
    """Every `[lat, lon]` pair somewhere in a gorge."""
    if isinstance(value, dict):
        return [p for v in value.values() for p in points_in(v)]
    if isinstance(value, list):
        if len(value) >= 2 and all(isinstance(v, float) for v in value[:2]):
            return [(value[0], value[1])] if abs(value[0]) <= 90 else []
        return [p for v in value for p in points_in(v)]
    return []


@traced
def stages(p: Plant) -> tuple[int, int]:
    """When a plant was built and, for an old one rebuilt since on its ground, when that was."""
    dated = [y for y in (*p.years.values(), KNOWN.get(p.name, 0)) if y]
    built = min(dated, default=UNDATED)
    rebuilt = p.years.get("wri", 0)
    if p.fuel in ("hydro", "geothermal", "nuclear"):
        return built, 0
    if built < TURBINES_BEFORE and style_of(p, PRESENT) in ("combined_cycle", "gas_turbine"):
        return built, max(rebuilt, TURBINES_FROM)
    if built >= BRICK_UNTIL:
        return built, 0
    if rebuilt >= BRICK_UNTIL:
        return built, rebuilt
    # No brick hall held this much: its plant is a later one.
    return built, 1965 if p.mw >= 250 else 0


@traced
def row(p: Plant, built: int, rebuilt: int, units: int, style: str, spot: tuple) -> list:
    lat, lon, yaw, length, width, towers, whole = spot
    name = re.sub(r"\s+", " ", p.name).strip() or "Power plant"
    return [
        name[:60],
        STYLES.index(style),
        round(lat, 5),
        round(lon, 5),
        round(yaw, 1) % 360,
        round(length),
        round(width),
        round(p.mw),
        units,
        built,
        rebuilt,
        p.gone,
        min(p.cells, 20),
        [n for t in towers for n in t],
        whole,
    ]


@traced
def lost_row(r: dict) -> list | None:
    """A plant that no map shows today, at its point."""
    start, gone, fuel = r["start"], r["gone"], r["fuel"] or "coal"
    if fuel == "nuclear":
        if not gone and start > GONE_BY:
            return None
        gone = gone + REACTOR_STANDS if gone else PRESENT + 1
        gone = 0 if gone > PRESENT else gone
    else:
        gone = gone or GONE_BY
    if gone and gone <= start or start > PRESENT:
        return None
    mw = r["mw"] or (30 if start < 1930 else 80 if start < 1950 else 200)
    if mw < (10 if start < 1950 else LEAST_MW[fuel]):
        return None
    p = Plant(r["name"], fuel, mw, None, gone=gone)
    style = style_of(p, start)
    units = units_of(p, style)
    sizes = works_sizes(style, mw, units)
    length, width = sizes[min(1, len(sizes) - 1)]
    # Nothing says how it lay: along the compass.
    spot = (r["lat"], r["lon"], 90.0, length, width, [], [])
    return row(p, start, 0, units, style, spot)


@traced
def apart(rows: list[list]) -> list[list]:
    """`rows` less those whose works would stand on an earlier one's."""
    grid = defaultdict(list)
    kept = []
    for r in rows:
        lat, lon, reach = r[2], r[3], math.hypot(r[5], r[6]) / 2
        cell = (round(lat * 50), round(lon * 50))
        near = [o for dy in (-1, 0, 1) for dx in (-1, 0, 1) for o in grid[cell[0] + dy, cell[1] + dx]]
        cos = math.cos(math.radians(lat))

        def clash(o: list) -> bool:
            d = math.hypot((o[2] - lat) * DEG_M, (o[3] - lon) * DEG_M * cos)
            over = r[9] < (o[11] or 9999) and o[9] < (r[11] or 9999)
            return over and d < 0.8 * (reach + math.hypot(o[5], o[6]) / 2)

        if not any(clash(o) for o in near):
            grid[cell].append(r)
            kept.append(r)
    return kept


@traced
def bake(cache: Path, out: Path) -> None:
    wikidata = read_wikidata(cache)
    plants = read_osm(cache, wikidata)
    print(f"{len(plants)} mapped plants, {len(wikidata)} of Wikidata's")
    print("WRI:", dict(join_wri(plants, read_wri(cache))))
    lost = join_wikidata(plants, wikidata)
    plants = drop_nested([p for p in plants if big_enough(p)])
    print("big enough:", dict(Counter(p.fuel for p in plants)))
    rows, why = [], Counter()
    walls = np.array(dams())
    for p in plants:
        c = p.outline.centroid
        if p.fuel == "hydro" and at_dam(c.y, c.x, walls):
            why["hydro at a dam of the game's"] += 1
            continue
        built, rebuilt = stages(p)
        why["undated"] += not any(p.years.values())
        style = style_of(p, rebuilt or built)
        units = units_of(p, style)
        spot = place(p, style, units)
        if spot is None:
            why[f"no room: {style}"] += 1
            continue
        rows.append(row(p, built, rebuilt, units, style, spot))
    mapped = len(rows)
    rows += [r for r in map(lost_row, lost) if r]
    print(f"{mapped} placed in outlines, {len(rows) - mapped} gone since;", dict(why))
    rows = apart(rows)
    rows.sort(key=lambda r: (r[2], r[3]))
    write(out, rows)
    report(rows)


@traced
def at_dam(lat: float, lon: float, walls: np.ndarray) -> bool:
    north = (walls[:, 0] - lat) * DEG_M
    east = (walls[:, 1] - lon) * DEG_M * math.cos(math.radians(lat))
    return bool((np.hypot(north, east) < walls[:, 2]).any())


@traced
def write(out: Path, rows: list[list]) -> None:
    head = {
        "version": 1,
        "licence": "ODbL 1.0",
        "sources": [
            "OpenStreetMap contributors (ODbL 1.0), through Overture Maps " + RELEASE,
            "Global Power Plant Database v1.3.0, World Resources Institute (CC BY 4.0)",
            "Wikidata (CC0)",
        ],
        "columns": "name, style, lat, lon, yaw, length, width, mw, units, built, rebuilt, gone, "
        "cells, towers (along, across, width), site (along, across, length, width)",
    }
    body = ",\n".join(json.dumps(r, ensure_ascii=False, separators=(",", ":")) for r in rows)
    text = json.dumps(head, ensure_ascii=False, indent=1)[:-2]
    out.write_text(f'{text},\n "plants": [\n{body}\n]}}\n', encoding="utf-8")


@traced
def report(rows: list[list]) -> None:
    print(f"{len(rows)} plants")
    for year in (1900, 1929, 1950, 1974, 1991, PRESENT):
        up = [r for r in rows if r[9] <= year and not (r[11] and r[11] <= year)]
        print(year, len(up), dict(Counter(STYLES[r[1]] for r in up)))
    print("cooling towers:", sum(len(r[13]) // 3 for r in rows))


@traced
def main() -> None:
    parser = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    sub = parser.add_subparsers(dest="command", required=True)
    get = sub.add_parser("fetch")
    get.add_argument("cache", type=Path)
    get.add_argument("--release", default=RELEASE)
    make = sub.add_parser("bake")
    make.add_argument("cache", type=Path)
    make.add_argument("out", type=Path)
    args = parser.parse_args()
    if args.command == "fetch":
        fetch(args.cache, args.release)
    else:
        bake(args.cache, args.out)


if __name__ == "__main__":
    main()
