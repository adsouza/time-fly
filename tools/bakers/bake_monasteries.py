#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["openpyxl==3.1.5", "pyarrow==22.0.0", "shapely==2.1.2"]
# ///
"""The medieval monasteries' tables (`data/landmarks/monasteries/`, see its README).

    bake_monasteries.py tables mmc2.xlsx           the authors' two sheets, whole, as CSV
    bake_monasteries.py places mmc2.xlsx divisions.parquet abbeys.txt

The dataset (Boranbay & Guerriero 2019, CC BY-NC-ND 4.0) may only be shared unaltered. `tables`
therefore changes nothing but the file format: every row, column and cell goes over as it is,
the notes under each sheet's rows too. What we know better ourselves is kept apart, in
`places.json`, by row number, and the game joins the two when it loads them.

`places` finds each friary's town in Overture's divisions (OpenStreetMap, ODbL) by its name, since
the friaries' own coordinates are their towns' to the minute of arc and a few are wrong. The
abbeys' places come from `abbeys.txt`, lines of `row latitude longitude`: the abbey's Wikidata
coordinates where it has an entry within 4 km of the published ones, else the published ones, moved
to the nearest dry and gentle ground on the game's own terrain.
"""

import collections
import csv
import json
import math
import re
import sys
import unicodedata
from pathlib import Path

ROOT = Path(__file__).parents[2]
sys.path.insert(0, str(ROOT / "tools/bake"))
from timefly_bake.log import traced  # noqa: E402

OUT = ROOT / "data/landmarks/monasteries"
SHEETS = {"Cistercians": "cistercians.csv", "Franciscans": "franciscans.csv"}
COUNTRIES = {
    "austria": "AT",
    "belgium": "BE",
    "czech republic": "CZ",
    "france": "FR",
    "germany": "DE",
    "hungary": "HU",
    "ireland": "IE",
    "italy": "IT",
    "netherlands": "NL",
    "poland": "PL",
    "portugal": "PT",
    "slovenia": "SI",
    "slovakia": "SK",
    "spain": "ES",
    "switzerland": "CH",
    "united kingdom": "GB",
}
# A place of the same name this near (km) the published position is the friary's town. Farther
# off, only a town or city whose name no other place in the country shares, within `FAR_KM`.
NEAR_KM = 5.0
FAR_KM = 150.0
AREAS = {"country", "dependency", "region", "macroregion", "county", "macrocounty"}
SMALL = {"macrohood", "microhood"}


@traced
def sheet(book: Path, name: str) -> list[tuple]:
    import openpyxl

    rows = openpyxl.load_workbook(book, read_only=True, data_only=True)[name]
    return [
        r[:9] for r in rows.iter_rows(values_only=True) if any(c is not None for c in r)
    ]


@traced
def tables(book: Path) -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    for name, file in SHEETS.items():
        with (OUT / file).open("w", newline="", encoding="utf-8") as f:
            csv.writer(f, lineterminator="\n").writerows(sheet(book, name))


@traced
def number(cell) -> float:
    """One longitude is text behind a byte-order mark."""
    return float(str(cell).strip().strip("\ufeff"))


@traced
def normal(name: str) -> str:
    name = name.replace("ł", "l").replace("Ł", "l").replace("ß", "ss").lower()
    name = "".join(
        c for c in unicodedata.normalize("NFKD", name) if not unicodedata.combining(c)
    )
    name = re.sub(
        r"\b(st|saint|sankt|san|s|sta|santa|santo|ste|sainte)\b\.?", "s", name
    )
    return re.sub("[^a-z0-9]", "", name)


@traced
def gazetteer(path: Path) -> dict:
    import pyarrow.parquet
    from shapely import wkb

    found = collections.defaultdict(dict)
    wanted = set(COUNTRIES.values())
    for r in pyarrow.parquet.read_table(path).to_pylist():
        if r["country"] not in wanted or r["subtype"] in AREAS | SMALL:
            continue
        p, names = wkb.loads(r["geometry"]), r["names"]
        every = {names["primary"], *(v for _, v in names["common"] or [])}
        every |= {rule["value"] for rule in names["rules"] or []}
        place = (p.y, p.x, r["class"] in ("city", "town"))
        for key in {normal(n) for n in every if n}:
            found[r["country"], key][r["id"]] = place
    return found


@traced
def km(a: tuple, b: tuple) -> float:
    east = (a[1] - b[1]) * math.cos(math.radians(a[0]))
    return 111.2 * math.hypot(a[0] - b[0], east)


@traced
def town(row: tuple, places: dict) -> tuple | None:
    at = (number(row[1]), number(row[2]))
    country = COUNTRIES[row[4].replace("\xa0", " ").strip().lower()]
    named = {}
    for name in {normal(str(row[0])), normal(str(row[3]))} - {""}:
        named |= places.get((country, name), {})
    if not named:
        return None
    near = min(named.values(), key=lambda p: km(at, p))
    if km(at, near) <= NEAR_KM:
        return near[:2]
    towns = [p for p in named.values() if p[2]]
    if len(towns) == 1 and km(at, towns[0]) <= FAR_KM:
        return towns[0][:2]
    return None


@traced
def places(book: Path, divisions: Path, abbeys: Path) -> None:
    gaz = gazetteer(divisions)
    houses = [
        r for r in sheet(book, "Franciscans")[1:] if isinstance(r[7], (int, float))
    ]
    towns = [
        [i, *(round(c, 4) for c in p)]
        for i, r in enumerate(houses)
        if (p := town(r, gaz))
    ]
    built = [line.split() for line in abbeys.read_text().splitlines()]
    built = sorted([int(i), float(lat), float(lon)] for i, lat, lon, *_ in built)
    rows = lambda table: ",\n".join(json.dumps(r) for r in table)  # noqa: E731
    (OUT / "places.json").write_text(
        f'{{"abbeys": [\n{rows(built)}\n],\n"towns": [\n{rows(towns)}\n]}}\n'
    )
    print(f"{len(built)} abbeys, {len(towns)} of {len(houses)} friaries' towns")


if __name__ == "__main__":
    match sys.argv[1:]:
        case ["tables", book]:
            tables(Path(book))
        case ["places", book, divisions, abbeys]:
            places(Path(book), Path(divisions), Path(abbeys))
        case _:
            sys.exit(__doc__)
