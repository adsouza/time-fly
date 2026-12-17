"""Run with the directory containing OurAirports airports.csv and runways.csv."""

from collections import Counter
import csv
import hashlib
import json
import math
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[2] / "data/aviation"
raw = Path(sys.argv[1])
report = {}


def rows(name):
    file = raw / (name + ".csv")
    report[name] = hashlib.sha256(file.read_bytes()).hexdigest()
    with file.open(encoding="utf-8-sig", newline="") as f:
        yield from csv.DictReader(f)


sites = {
    a["ident"]: a
    for a in rows("airports")
    if a["type"] in ("large_airport", "medium_airport", "small_airport")
    and (a["scheduled_service"] == "yes" or a["type"] != "small_airport")
}
runways = {}
for r in rows("runways"):
    key = r["airport_ident"]
    if key not in sites or r["closed"] != "0":
        continue
    try:
        a, b, c, d = [
            float(r[end + "_" + axis + "_deg"])
            for end in ("le", "he")
            for axis in ("latitude", "longitude")
        ]
        length = float(r["length_ft"]) * 0.3048
        width = float(r["width_ft"] or 98) * 0.3048
        height = float(sites[key]["elevation_ft"]) * 0.3048
    except ValueError:
        continue
    distance = 111195 * math.hypot(c - a, (d - b) * math.cos(math.radians(a)))
    if not (
        450 <= length <= 6000
        and 0.78 * length <= distance <= 1.15 * length
        and max(abs(a), abs(c)) <= 90
        and max(abs(b), abs(d)) <= 180
        and 6 <= width <= 100
    ):
        continue
    surface = r["surface"].upper()
    if any(k in surface for k in ("WATER", "WTR", "SNOW", "ICE")):
        continue
    grass = any(
        k in surface for k in ("GRASS", "GRS", "TURF", "DIRT", "GRVL", "GRAVEL")
    )
    runways.setdefault(key, {})[tuple(sorted(((a, b), (c, d))))] = (
        length,
        [a, b, c, d, round(width), round(height), int(grass)],
    )

# Reported annual counts override estimates. Historical sites with only
# opening evidence use a single modern strip as a layout proxy.
europe = json.loads((root / "europe2025.json").read_text())
uk = json.loads((root / "uk1991.json").read_text())
hubs = {
    "KORD": 857392,
    "KATL": 807625,
    "KDFW": 743394,
    "KDEN": 701335,
    "KLAS": 586871,
    "KLAX": 580996,
    "KCLT": 574193,
    "ZSPD": 557043,
    "ZGGG": 550512,
    "LTFM": 549309,
}
out = []
for key in sorted(runways):
    site = sites[key]
    strips = [x[1] for x in sorted(runways[key].values(), reverse=True)]
    daily = (
        6
        if site["scheduled_service"] != "yes"
        else (
            240
            if site["type"] == "large_airport"
            else 24
            if site["type"] == "medium_airport"
            else 4
        )
    )
    if key in europe:
        daily = europe[key] / 365
    if key in hubs:
        daily = hubs[key] / 365
    if key == "EGLL":
        daily = 477894 / 365
    out.append([2026, key, daily, strips])
# US Statistical Abstract 1993, table 1060. Scheduled carriers' departures
# in thousands. Estimate arrivals at parity, as for the 1929 landing counts.
departures = {
    "KATL": 206,
    "KORD": 329,
    "KDFW": 269,
    "STAPLETON": 151,
    "KDTW": 132,
    "KLAX": 199,
    "KEWR": 128,
    "KPHX": 145,
    "KSFO": 168,
    "KSTL": 160,
}
annual = {
    **uk,
    **{key: value * 2000 for key, value in departures.items()},
    "KAI": 54863 + 54855,
}
for year, key, daily, strips in json.loads((root / "history.json").read_text()):
    if isinstance(strips, int):
        strips = [x[1] for x in sorted(runways[key].values(), reverse=True)[:strips]]
    out.append(
        [
            year,
            key,
            annual[key] / 365 if year == 1991 and key in annual else daily,
            strips,
        ]
    )
known = {key for year, key, _, _ in out if year == 1991}
assert departures.keys() <= known
report["us1991_reported_departures"] = len(departures)
openings = json.loads((root / "openings.json").read_text())
# Wikidata's 1989 inception for Denver International predates its 1995 opening.
for key in sorted(((set(openings) | set(uk)) & set(runways)) - known - {"KDEN"}):
    strip = max(runways[key].values())[1]
    daily = (
        uk[key] / 365
        if key in uk
        else (90 if sites[key]["type"] == "large_airport" else 10)
    )
    out.append([1991, key, daily, [strip]])
# Keep earlier location evidence separate from the December 1929 field list.
us = json.loads((root / "us1929.json").read_text())
weekly = us["movements_per_week"]
landings = us["annual_landings"]
points = json.loads((root / "us-mail1926.json").read_text())["fields"]
points.update(us["fields"])
early = json.loads((root / "early.json").read_text())
for key in sorted(weekly.keys() - {"CANDLER"}):
    if key not in early:
        early[key] = [*points[key], "US", "us1929"]
assert set(weekly) == {k for k, row in early.items() if row[3] == "US"} | {"CANDLER"}
assert landings.keys() <= weekly.keys()
assert (us["trimotor_shares"].keys() | us["ryan_shares"].keys()) <= weekly.keys()
report["us1929_reported_landings"] = len(landings)
report["us1929_estimated"] = len(weekly) - len(landings)
# Undated grass landing directions are estimates centred on the recorded field.
for key, (lat, lon, height, country, ref) in early.items():
    dx = 0.004 / math.cos(math.radians(lat))
    out.append(
        [
            1929,
            key,
            2,
            [[lat, round(lon - dx, 6), lat, round(lon + dx, 6), 140, height, 1]],
        ]
    )
for row in out:
    year, key = row[:2]
    if year == 1929 and key in weekly:
        row[2] = 2 * landings[key] / 365 if key in landings else weekly[key] / 7
        mix = [us[name].get(key, 0) for name in ("trimotor_shares", "ryan_shares")]
        assert min(mix) >= 0 and sum(mix) <= 1
        row.append(mix)
report["uk1991_measured"] = len(set(uk) & (known | set(runways)))
report["europe2025_measured"] = len((set(europe) - set(hubs)) & set(runways))
report["unmatched_uk"] = sorted(set(uk) - set(runways) - known)
for year in (1929, 1950, 1991, 2026):
    group = [x for x in out if x[0] == year]
    assert all(x[2] >= 0 for x in group)
    assert len(group) == len({x[1] for x in group})
    countries = {sites[x[1]]["iso_country"] for x in group if x[1] in sites}
    if year == 1991:
        countries.update(["HK", "DE", "GB"])
    if year == 1929:
        countries.update(["GB", "HK", "FR", "DE", "BE", "AU", "US", "MX", "MA"])
        countries.update(x[3] for x in early.values())
    continents = {key: site["continent"] for key, site in sites.items()}
    continents.update(
        {
            "KAI": "AS",
            "EGBE": "EU",
            "TEGEL": "EU",
            "STAPLETON": "NA",
            "RIEM": "EU",
            "CROYDON": "EU",
            "ANFA": "AF",
            "CAP-JUBY": "AF",
            "BOURGET": "EU",
            "TEMPELHOF": "EU",
            "HAREN": "EU",
            "CANDLER": "NA",
            "DINNER": "NA",
            "ESSENDON": "OC",
            "MASCOT": "OC",
            "BALBUENA": "NA",
        }
    )
    for key, (_, _, _, country, _) in early.items():
        continents[key] = {
            "US": "NA",
            "AU": "OC",
            "AR": "SA",
            "IR": "AS",
            "KR": "AS",
        }.get(country, "EU")
    regions = Counter(continents[x[1]] for x in group)
    report[year] = dict(
        sites=len(group),
        strips=sum(len(x[3]) for x in group),
        countries=len(countries),
        by_continent=dict(sorted(regions.items())),
    )
report["modern_candidates"] = len(sites)
(root / "coverage.json").write_text(json.dumps(report, indent=2) + "\n")
(root / "fields.json").write_text(
    "[\n" + ",\n".join(json.dumps(x, separators=(",", ":")) for x in out) + "\n]\n"
)
