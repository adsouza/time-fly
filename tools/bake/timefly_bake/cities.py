"""``timefly-bake cities``: the recorded cities and their populations by year.

Reads the historical city tables of Reba, Reitsma and Seto (2016, *Scientific Data* 3:160034,
doi:10.1038/sdata.2016.34), which digitise Chandler (1987) and Modelski (2003), and writes the
table the core compiles in (``data/culture/cities/cities.json``). The raw files are fetched by
``timefly-fetch`` (``data/sources.json``, ``cities/``):

- ``chandlerV2.csv``: 1,597 cities, 2250 BCE to 1975 CE.
- ``modelskiAncientV2.csv``: 154 cities, 3700 BCE to 1000 CE.
- ``modelskiModernV2.csv``: 293 cities in 2000 CE.

Each row is ``City, OtherName, Country, Latitude, Longitude, Certainty`` then one column per
recorded year, ``BC_n`` or ``AD_n``, holding the population where the source gives one (including explicit zero estimates). Files are Latin-1.

Rows of different tables are one city when their names match (either name, compared without
case, accents, spaces or hyphens) within ``SAME_CITY_KM``, or when they lie within
``SAME_POINT_KM`` whatever their names (Al Ahsa and Al-Hasa). Where two tables give the same
year, Chandler's figure stands. Within one table every row is its own city (Chandler's two
Londons are in England and Ontario). Years are written astronomically: ``BC_n`` is ``1 - n``.

A few rows put their city far from where it stood (a lost minus sign, a namesake elsewhere): the
hand-written ``data/culture/cities/points.json`` moves each such row, matched by name, country and
point, to the city's historic centre before the tables are joined (``move_points``); a move with
``into`` joins the row into its own table's row of that name (one city listed twice). A move that
matches no row is refused, so the list can't go stale. ``corrections.json`` mends figures and
rows after the join, and explains every sudden swing in a city's figures that stands
(``check_swings``).
"""

from __future__ import annotations

import argparse
import csv
import io
import json
import logging
import math
import sys
import unicodedata
from pathlib import Path

from timefly_bake import log
from timefly_bake.log import traced

_log = logging.getLogger(__name__)

CITIES_VERSION = 1
# Raw tables, in order of precedence: an earlier table's figure for a year stands.
TABLES = ("chandlerV2.csv", "modelskiAncientV2.csv", "modelskiModernV2.csv")
SOURCE_KEYS = {
    "chandlerV2.csv": "chandler1987",
    "modelskiAncientV2.csv": "modelski2003",
    "modelskiModernV2.csv": "modelski2003",
}
HEAD = ("City", "OtherName", "Country", "Latitude", "Longitude", "Certainty")
# A point move matches a row whose point lies this close (degrees) to its ``from``.
POINT_MATCH_DEG = 0.01
# Rows of two tables with matching names this close (km) are one city.
SAME_CITY_KM = 15.0
# Rows of two tables this close (km) are one city whatever their names.
SAME_POINT_KM = 1.0
# A figure this many times above or below both its neighbours is a slip or a disaster.
SWING = 4.0
EARTH_RADIUS_KM = 6371.0


class CitiesError(ValueError):
    """A raw table is malformed (wrong header, bad coordinates, a bad year or population)."""


@traced
def year_of(column: str) -> int:
    """The astronomical year of a ``BC_n`` or ``AD_n`` column (``BC_1`` is 0)."""
    era, _, n = column.partition("_")
    try:
        value = int(n)
    except ValueError as exc:
        raise CitiesError(f"column {column!r} is not a year") from exc
    if era == "BC":
        return 1 - value
    if era == "AD":
        return value
    raise CitiesError(f"column {column!r} is not a year")


@traced
def name_key(name: str) -> str:
    """A name compared without case, accents, spaces, hyphens or apostrophes."""
    plain = unicodedata.normalize("NFKD", name).encode("ascii", "ignore").decode()
    return "".join(ch for ch in plain.lower() if ch.isalnum())


@traced
def distance_km(a: tuple[float, float], b: tuple[float, float]) -> float:
    """Great-circle distance between two (lat, lon) points in degrees."""
    la1, lo1, la2, lo2 = map(math.radians, (a[0], a[1], b[0], b[1]))
    h = (
        math.sin((la2 - la1) / 2) ** 2
        + math.cos(la1) * math.cos(la2) * math.sin((lo2 - lo1) / 2) ** 2
    )
    return 2 * EARTH_RADIUS_KM * math.asin(min(1.0, math.sqrt(h)))


@traced
def read_table(text: str, source: str) -> list[dict]:
    """The rows of one raw table as cities: name, other names, country, point, certainty and
    ``pop`` as ``[year, people]`` pairs in year order."""
    reader = csv.reader(io.StringIO(text))
    header = next(reader, None)
    if header is None or tuple(header[: len(HEAD)]) != HEAD:
        raise CitiesError(
            f"{source}: header {header[:6] if header else None} is not {list(HEAD)}"
        )
    years = [year_of(c) for c in header[len(HEAD) :]]
    cities = []
    for row_no, row in enumerate(reader, start=2):
        if not any(cell.strip() for cell in row):
            continue
        name = row[0].strip()
        where = f"{source} row {row_no} ({name or 'unnamed'})"
        if not name:
            raise CitiesError(f"{where}: no name")
        try:
            lat, lon = float(row[3]), float(row[4])
        except (IndexError, ValueError) as exc:
            raise CitiesError(f"{where}: coordinates") from exc
        if not (-90.0 <= lat <= 90.0 and -180.0 <= lon <= 180.0):
            raise CitiesError(f"{where}: coordinates out of range")
        try:
            certainty = int(row[5])
        except ValueError as exc:
            raise CitiesError(f"{where}: certainty") from exc
        pop = []
        for year, cell in zip(years, row[len(HEAD) :]):
            cell = cell.strip()
            if not cell:
                continue
            try:
                people = float(cell)
            except ValueError as exc:
                raise CitiesError(f"{where}: population {cell!r} in {year}") from exc
            if not people >= 0.0:
                raise CitiesError(f"{where}: population {cell!r} in {year}")
            pop.append([year, round(people)])
        if not pop:
            continue
        pop.sort()
        others = [o.strip() for o in row[1].split(",") if o.strip()]
        cities.append(
            {
                "name": name,
                "other": others,
                "country": row[2].strip(),
                "lat": round(lat, 5),
                "lon": round(lon, 5),
                "certainty": certainty,
                "pop": pop,
                "source": [SOURCE_KEYS.get(source, source)],
            }
        )
    return cities


@traced
def read_points(text: str) -> list[dict]:
    """The point moves of ``points.json``: name, country, ``from`` and ``to`` as (lat, lon)."""
    moves = json.loads(text)["points"]
    for m in moves:
        where = f"points.json ({m.get('name')})"
        if not m.get("why"):
            raise CitiesError(f"{where}: no reason")
        for key in ("from", "to"):
            lat, lon = m[key]
            if not (-90.0 <= lat <= 90.0 and -180.0 <= lon <= 180.0):
                raise CitiesError(f"{where}: {key} out of range")
    return moves


@traced
def move_points(tables: list[list[dict]], moves: list[dict]) -> None:
    """Moves each row a point move matches (every table's) to its ``to``; refuses a move that
    matches no row. A namesake's country and other names go with it (``country_to``, ``other_to``)."""
    for m in moves:
        hits = 0
        for table in tables:
            for city in list(table):
                if (
                    city["name"] == m["name"]
                    and city["country"] == m["country"]
                    and abs(city["lat"] - m["from"][0]) <= POINT_MATCH_DEG
                    and abs(city["lon"] - m["from"][1]) <= POINT_MATCH_DEG
                ):
                    city["lat"], city["lon"] = (
                        round(m["to"][0], 5),
                        round(m["to"][1], 5),
                    )
                    city["country"] = m.get("country_to", city["country"])
                    city["other"] = m.get("other_to", city["other"])
                    hits += 1
                    if m.get("into"):
                        _join_into(table, city, m["into"])
        if not hits:
            raise CitiesError(
                f"points.json: {m['name']} ({m['country']}) matches no row"
            )


def _join_into(table: list[dict], city: dict, into: str) -> None:
    """Joins ``city`` into the row of its own table named ``into`` (the same city under another
    name, as Chandler's Sverdlovs'k and Yekaterinburg): its years that row lacks and its names."""
    target = next((c for c in table if c is not city and c["name"] == into), None)
    if target is None:
        raise CitiesError(
            f"points.json: {city['name']} joins {into!r}, which no row names"
        )
    have = {y for y, _ in target["pop"]}
    target["pop"] = sorted(target["pop"] + [p for p in city["pop"] if p[0] not in have])
    known = {name_key(n) for n in [target["name"], *target["other"]]}
    for other in [city["name"], *city["other"]]:
        if name_key(other) not in known:
            target["other"].append(other)
            known.add(name_key(other))
    table.remove(city)


def _same(a: dict, b: dict) -> bool:
    d = distance_km((a["lat"], a["lon"]), (b["lat"], b["lon"]))
    if d <= SAME_POINT_KM:
        return True
    if d > SAME_CITY_KM:
        return False
    names_a = {name_key(n) for n in [a["name"], *a["other"]]}
    names_b = {name_key(n) for n in [b["name"], *b["other"]]}
    return bool(names_a & names_b)


@traced
def merge(tables: list[list[dict]]) -> list[dict]:
    """One list of cities from tables in order of precedence: a later table's row joins the
    first earlier city it matches, adding the years that city lacks; else it is a new city."""
    merged: list[dict] = []
    for t, table in enumerate(tables):
        earlier = list(merged)
        for city in table:
            match = next((c for c in earlier if _same(c, city)), None) if t else None
            if match is None:
                merged.append({**city, "pop": [list(p) for p in city["pop"]]})
                continue
            have = {y for y, _ in match["pop"]}
            match["pop"] = sorted(
                match["pop"] + [p for p in city["pop"] if p[0] not in have]
            )
            for other in [city["name"], *city["other"]]:
                if name_key(other) not in {
                    name_key(n) for n in [match["name"], *match["other"]]
                }:
                    match["other"].append(other)
            for key in city["source"]:
                if key not in match["source"]:
                    match["source"].append(key)
    merged.sort(key=lambda c: (c["name"], c["lat"], c["lon"]))
    return merged


@traced
def modern_footprint_anchor(city: dict) -> bool:
    """A dated series ending before satellite footprints start belongs to the historical view."""
    end = city.get("years", [None, None])[1]
    return (end is None or end > 1950) and any(
        year >= 1800 and people > 0 for year, people in city["pop"]
    )


@traced
def apply_histories(cities: list[dict], histories: list[dict]) -> list[dict]:
    """Apply sourced population revisions and split each city into dated locations."""
    by_city = {(h["city"], h["country"]): h for h in histories}
    if len(by_city) != len(histories):
        raise CitiesError("duplicate city history")
    result = []
    for city in cities:
        history = by_city.pop((city["name"], city["country"]), None)
        if history is None:
            result.append(city)
            continue
        remaining = dict(city["pop"])
        for year in history.get("drop_years", []):
            if remaining.pop(year, None) is None:
                raise CitiesError(f"{city['name']}: no observation in {year}")
        for year, people in history.get("add_pop", []):
            if year in remaining or people < 0:
                raise CitiesError(f"{city['name']}: invalid additional observation for {year}")
            remaining[year] = people
        previous_end = -float("inf")
        for phase in history["phases"]:
            start, end = phase["years"]
            lower = -float("inf") if start is None else start
            upper = float("inf") if end is None else end
            if lower < previous_end or lower >= upper:
                raise CitiesError(f"{city['name']}: overlapping or inverted phase {phase['years']}")
            previous_end = upper
            pop = [[y, p] for y, p in sorted(remaining.items())
                   if (start is None or y >= start) and (end is None or y < end)]
            if not pop:
                raise CitiesError(f"{city['name']}: empty phase {phase['years']}")
            for year, _ in pop:
                del remaining[year]
            site = {**city, **phase, "pop": pop}
            if phase.get("grow_from_start") and (start is None or start >= pop[0][0]):
                raise CitiesError(f"{city['name']}: growth must start before the first observation")
            result.append(site)
        if remaining:
            raise CitiesError(f"{city['name']}: unassigned observations {list(remaining)}")
    if by_city:
        raise CitiesError(f"unmatched city histories: {list(by_city)}")
    return sorted(result, key=lambda c: (c["name"], c["lat"], c["lon"]))


def _early_london(cities: list[dict], history: dict) -> None:
    """Replace the pre-Roman outlier with dated, independently located settlements."""
    london = next(
        (
            c
            for c in cities
            if (c["name"], c["country"]) == (history["name"], history["country"])
        ),
        None,
    )
    if london is None or london["pop"][:1] != [history["omit"]]:
        raise CitiesError("London's early source records have changed")
    if (
        len(london["pop"]) < 2
        or history["additional_pop"][-1][0] >= london["pop"][1][0]
    ):
        raise CitiesError("London's early source records have changed")
    london["pop"] = history["additional_pop"] + london["pop"][1:]
    london["occupation"] = history["continuation"]
    for phase in history["phases"]:
        cities.append(
            {**phase, "other": [], "country": london["country"], "certainty": 2}
        )


def _dated_towns(cities: list[dict], history: dict) -> None:
    """Apply dated archaeological estimates after the source tables have been joined.

    A historic centre can stand close to a later namesake. Keep its independent dates
    and point. Revisions to a continuous series instead identify its existing source row
    (``at`` its point where two rows share a name); ``drop`` takes the row out.
    """
    for revision in history["revisions"]:
        at = revision.get("at")
        matches = [
            c
            for c in cities
            if [c["name"], c["country"]] == revision["match"]
            and (at is None or [c["lat"], c["lon"]] == at)
        ]
        if len(matches) != 1:
            raise CitiesError(f"expected one city for {revision['match']}")
        if not (revision.get("source") or revision.get("why")):
            raise CitiesError(f"{revision['match']}: no source or reason")
        city = matches[0]
        if revision.get("drop"):
            cities.remove(city)
            continue
        for point in revision.get("remove_pop", []):
            if point not in city["pop"]:
                raise CitiesError(f"{city['name']} has no population record {point}")
            city["pop"].remove(point)
        city["pop"] = sorted(city["pop"] + revision.get("add_pop", []))
        if len({y for y, _ in city["pop"]}) != len(city["pop"]):
            raise CitiesError(f"{city['name']} has overlapping population records")
        city.update(revision.get("set", {}))
        city["source"].extend(revision.get("source", []))
    for town in history["towns"]:
        if any(
            c["name"] == town["name"] and c["country"] == town["country"]
            for c in cities
        ):
            raise CitiesError(f"duplicate city {town['name']}")
        cities.append({"other": [], "certainty": 2, **town})


@traced
def swings(cities: list[dict]) -> list[tuple[str, str, int]]:
    """Each figure more than ``SWING`` times above or below both its neighbours in time, as
    (name, country, year)."""
    out = []
    for city in cities:
        for (_, a), (year, b), (_, c) in zip(
            city["pop"], city["pop"][1:], city["pop"][2:]
        ):
            if min(a, b, c) > 0 and (b > SWING * max(a, c) or b * SWING < min(a, c)):
                out.append((city["name"], city["country"], year))
    return out


@traced
def check_swings(cities: list[dict], known: list[dict]) -> None:
    """Refuses a swing (:func:`swings`) ``corrections.json`` doesn't explain, and an
    explanation no figure needs any more."""
    found = set(swings(cities))
    listed = {(k["city"], k["country"], k["year"]) for k in known if k.get("why")}
    if found != listed:
        raise CitiesError(
            f"population swings: unexplained {sorted(found - listed)}, "
            f"explained but absent {sorted(listed - found)}"
        )


@traced
def cities_json(cities: list[dict]) -> str:
    """The committed file's text: one city per line, stable key order, UTF-8."""
    keys = ("name", "other", "country", "lat", "lon", "certainty", "pop", "source")
    keys += ("years", "occupation", "grow_from_start", "historical_at", "former_name", "former_names", "earlier_centres")
    lines = [json.dumps({k: c[k] for k in keys if k in c}, ensure_ascii=False)
             for c in cities]
    body = ",\n  ".join(lines)
    return f'{{"version": {CITIES_VERSION}, "cities": [\n  {body}\n]}}\n'


@traced
def bake_cities(raw: Path, out: Path, points: Path | None = None) -> list[dict]:
    """Reads the raw tables under ``raw``, moves the points ``points`` lists (by default
    ``points.json`` beside ``out``) and writes the compiled city table."""
    tables = [
        read_table((raw / name).read_text(encoding="latin-1"), name) for name in TABLES
    ]
    points = points or out.parent / "points.json"
    if points.exists():
        move_points(tables, read_points(points.read_text(encoding="utf-8")))
    cities = merge(tables)
    histories = points.with_name("histories.json")
    if histories.exists():
        cities = apply_histories(cities, json.loads(histories.read_text("utf-8"))["histories"])
    history = points.with_name("early_london.json")
    if history.exists():
        _early_london(cities, json.loads(history.read_text(encoding="utf-8")))
    for name in ("ancient_towns.json", "historical_towns.json", "corrections.json"):
        towns = points.with_name(name)
        if towns.exists():
            _dated_towns(cities, json.loads(towns.read_text(encoding="utf-8")))
    corrections = points.with_name("corrections.json")
    if corrections.exists():
        check_swings(cities, json.loads(corrections.read_text("utf-8"))["swings"])
    cities.sort(key=lambda c: (c["name"], c["lat"], c["lon"]))
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(cities_json(cities), encoding="utf-8")
    _log.info("cities: %d cities from %s to %s", len(cities), raw, out)
    return cities


def _parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="timefly-bake cities", description=__doc__.splitlines()[0]
    )
    parser.add_argument(
        "--raw", type=Path, required=True, help="the fetched cities/ directory"
    )
    parser.add_argument(
        "--out", type=Path, required=True, help="the compiled JSON to write"
    )
    parser.add_argument("--log-level", default="INFO")
    return parser


@traced
def main(argv=None) -> int:
    """``timefly-bake cities --raw ... --out ...``."""
    args = _parser().parse_args(sys.argv[1:] if argv is None else argv)
    log.configure(None, args.log_level)
    try:
        bake_cities(args.raw, args.out)
    except CitiesError as exc:
        _log.error("cities: %s", exc)
        return 1
    return 0
