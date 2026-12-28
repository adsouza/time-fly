#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# ///
"""Bake the sizes of the world's cities from 1950 on (`data/culture/cities/world_cities.json`).

The globe names the biggest cities in view first (`timefly_core::settlement::city_names`). The
OpenHistoricalMap survey that supplies its names has a population for one city in fifteen, and
that is today's at every date. The recorded cities (`cities.json`) stop at 1975 or before. This
takes the modern sizes from Natural Earth's populated places (public domain):

- A city with a United Nations series there (`POP1950` to `POP2025`, thousands: every urban
  area of 750,000 people or more when it was compiled) takes that series.
- Any other takes its own municipality's figure (`POP_MIN`, about 2005), at most UN_FLOOR: a
  bigger figure is a satellite of a listed urban area, or a whole prefecture or county. Where
  Natural Earth gives a village the people of its bigger namesake, `world_names.json` (`people`)
  has the right figure. Its
  earlier and later sizes follow the listed cities of its country, or the world's where its
  country has none.

Stations and historic places are left out. The name is Natural Earth's English one where that
is the same name in another spelling (its English names come from Wikidata, some from the wrong
page), else its own, else `world_names.json`'s, which also dates the names a city had since 1950
and the planned cities' founding. A name with a letter the UI's face lacks (Vietnamese, the
Romanian comma, a long o) is given without its marks, as English maps write it. `also` holds the other names a place goes by, for
matching the survey's records: Natural Earth's own, and those of the recorded city within
SAME_KM that shares one of them (Kolkata and Calcutta).

    uv run --script tools/bakers/bake_world_cities.py PLACES data/culture/cities/cities.json data/culture/cities/world_names.json data/culture/cities/world_cities.json

PLACES is ne_10m_populated_places.geojson of Natural Earth 5.1.2 (sha256 9b8e3de0...):
https://raw.githubusercontent.com/nvkelso/natural-earth-vector/v5.1.2/geojson/ne_10m_populated_places.geojson

Output: {"version", "why", "source", "years": [year, ...], "cities": [[name, lat, lon,
[people in each year, ...], [other name, ...], [[former name, until], ...], founded or null],
...], "recorded": {name: [[shown name, until or null], ...]}}, the cities biggest first.
`recorded` gives the names to show for some of `cities.json`'s cities before 1950.
"""

import difflib
import hashlib
import json
import math
import sys
import unicodedata
from collections import defaultdict
from pathlib import Path

_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)

from timefly_bake.log import configure, traced

SHA256 = "9b8e3de09048ef00dfc70357dbb9fa324493f214b5e0ae4daf1aa79a8d10116b"
YEARS = (1950, 1960, 1970, 1980, 1990, 2000, 2010, 2025)
# About when the municipal figures were counted.
COUNTED = 2005
UN_FLOOR = 750_000
SAME_KM = 30.0
KM_PER_DEG = 111.195
SKIP = {"Scientific station", "Meteorological Station", "Historic place"}
NAME_FIELDS = ("NAME", "NAME_EN", "NAMEASCII", "NAMEPAR", "NAMEALT", "MEGANAME", "LS_NAME")
# The Latin letters below U+0180 that the UI's face (Atkinson Hyperlegible Next) has not, and those
# that do not come apart into a letter and a mark.
LACKING = "\u014c\u014d\u0128\u0129\u0168\u0169"
UNMARKED = str.maketrans("\u0110\u0111\u0131\u0141\u0142", "DdiLl")
# An English name this like the other is the same name in another spelling.
ALIKE = 0.6
NOT_NAMES = ("governorate", "City", "County", "District", "Town", "Region")
WHY = (
    "How many people lived in each city from 1950 on, so the globe names the biggest in view "
    "first. Made by tools/bakers/bake_world_cities.py."
)
SOURCE = (
    "Natural Earth 1:10m populated places 5.1.2 (naturalearthdata.com), public domain; its "
    "1950-2025 series are the United Nations' World Urbanization Prospects."
)


@traced
def fold(name):
    """A name's letters and digits alone, unaccented and lower case."""
    return "".join(
        c for c in unicodedata.normalize("NFKD", name.lower()) if c.isalnum()
    )


@traced
def plain(name):
    """A name without its marks if any of its letters is outside the UI's face."""
    if all(c.isascii() or (c.isalpha() and c < "\u0180" and c not in LACKING) for c in name):
        return name
    bare = unicodedata.normalize("NFKD", name.translate(UNMARKED))
    return "".join(c for c in bare if c.isascii())


@traced
def km(a, b):
    """The distance between two [lat, lon] points, near enough for neighbours."""
    dx = ((a[1] - b[1] + 180) % 360 - 180) * math.cos(math.radians(a[0]))
    return math.hypot(dx, a[0] - b[0]) * KM_PER_DEG


@traced
def series(p):
    """The UN's figures for a place in YEARS, or None where it has none."""
    figures = [(p.get(f"POP{y}") or 0) * 1000 for y in YEARS]
    return figures if all(figures) else None


@traced
def growth(places):
    """Each country's city sizes in YEARS as shares of COUNTED's, and the world's under None."""
    totals = defaultdict(lambda: [0] * (len(YEARS) + 1))
    for p in places:
        if (figures := series(p)) and p.get(f"POP{COUNTED}"):
            for key in (p["ADM0_A3"], None):
                for i, v in enumerate([*figures, p[f"POP{COUNTED}"] * 1000]):
                    totals[key][i] += v
    return {k: [v / t[-1] for v in t[:-1]] for k, t in totals.items()}


@traced
def place_key(p):
    """What `world_names.json` knows one of several namesakes by: its name and rounded point."""
    return p["NAME"], round(p["LATITUDE"], 2), round(p["LONGITUDE"], 2)


@traced
def shown(p, corrections):
    """The name the globe shows for a place."""
    own = " ".join(p["NAME"].split())
    if (fixed := corrections.get(p["NAME"])) is not None:
        return fixed
    english = " ".join((p.get("NAME_EN") or "").split())
    if not english or english.endswith(NOT_NAMES) or len(english.split()) > len(own.split()):
        return own
    if fold(own) == fold(english):
        # The same letters: English drops macrons, and otherwise the fuller spelling stands.
        plain = any("MACRON" in unicodedata.name(c, "") for c in own)
        marks = [sum(not c.isascii() or c in "'-" for c in n) for n in (own, english)]
        return english if plain or marks[1] > marks[0] else own
    alike = difflib.SequenceMatcher(None, fold(own), fold(english)).ratio()
    return english if alike >= ALIKE else own


@traced
def names(p):
    """Every name Natural Earth has for a place."""
    out = []
    for field in NAME_FIELDS:
        # The older fields cut some names off at an accent ("S", "Ciudad de M").
        for name in (p.get(field) or "").split("|"):
            name = " ".join(name.split())
            if name and name not in out and (not out or len(fold(name)) > 2):
                out.append(name)
    return out


@traced
def also_recorded(at, known, recorded):
    """The names of the recorded city at a place, if one near it shares a name with it."""
    keys = {fold(n) for n in known}
    for c in recorded:
        if abs(c["lat"] - at[0]) > 0.5 or km(at, (c["lat"], c["lon"])) > SAME_KM:
            continue
        former = c.get("former_names") or [c[k] for k in ("former_name",) if k in c]
        theirs = [c["name"], *c["other"], *(f["name"] for f in former)]
        if keys & {fold(n) for n in theirs}:
            return theirs
    return []


@traced
def main(places, cities, corrections, out):
    raw = Path(places).read_bytes()
    if hashlib.sha256(raw).hexdigest() != SHA256:
        sys.exit(f"{places} is not Natural Earth 5.1.2's populated places")
    recorded = json.loads(Path(cities).read_bytes())["cities"]
    found = [f["properties"] for f in json.loads(raw)["features"]]
    found = [p for p in found if p["FEATURECLA"] not in SKIP]
    fixed = json.loads(Path(corrections).read_bytes())
    known_names = {p["NAME"] for p in found}
    for table in ("shown", "former", "founded"):
        if strangers := set(fixed[table]) - known_names:
            sys.exit(f"{corrections}: no such place: {sorted(strangers)}")
    if strangers := set(fixed["recorded"]) - {c["name"] for c in recorded}:
        sys.exit(f"{corrections}: no such recorded city: {sorted(strangers)}")
    counted = {(r["name"], *r["at"]): r["people"] for r in fixed["people"]}
    if strangers := set(counted) - {place_key(p) for p in found}:
        sys.exit(f"{corrections}: no such place: {sorted(strangers)}")
    shares = growth(found)
    rows, kept = [], defaultdict(list)
    for p in found:
        figures = series(p)
        if figures is None:
            people = counted.get(place_key(p), min(max(p["POP_MIN"] or 0, 0), UN_FLOOR))
            share = shares.get(p["ADM0_A3"], shares[None])
            figures = [people * s for s in share]
        at = (round(p["LATITUDE"], 3), round(p["LONGITUDE"], 3))
        # Natural Earth holds a few cities twice, some kilometres apart.
        twice = any(km(at, other) < 2 * SAME_KM for other in kept[p["NAME"]])
        if figures[-1] < 1 or twice:
            continue
        kept[p["NAME"]].append(at)
        name = shown(p, fixed["shown"])
        former = [list(f) for f in fixed["former"].get(p["NAME"], [])]
        if former and former[-1][1] is None:
            name = former.pop()[0]
        name, former = plain(name), [[plain(n), until] for n, until in former]
        known = names(p)
        keys, also = {fold(name)}, []
        for other in known + [f[0] for f in former] + also_recorded(at, known, recorded):
            if fold(other) not in keys:
                keys.add(fold(other))
                also.append(other)
        people = [int(float(f"{v:.3g}")) for v in figures]
        rows.append([name, *at, people, also, former, fixed["founded"].get(p["NAME"])])
    rows.sort(key=lambda r: (-r[3][-1], r[0]))
    head = {"version": 1, "why": WHY, "source": SOURCE, "years": YEARS}
    body = ",\n".join(json.dumps(r, ensure_ascii=False, separators=(",", ":")) for r in rows)
    early = {c: [[plain(n), until] for n, until in v] for c, v in fixed["recorded"].items()}
    early = json.dumps(early, ensure_ascii=False, separators=(",", ":"))
    text = json.dumps(head, ensure_ascii=False)[:-1] + f', "cities": [\n{body}\n],\n"recorded": {early}}}\n'
    json.loads(text)
    Path(out).write_text(text, encoding="utf-8")
    print(f"{len(rows)} cities, {len(text.encode()):,} bytes")


if __name__ == "__main__":
    if len(sys.argv) != 5:
        sys.exit(__doc__)
    configure(None)
    main(*sys.argv[1:])
