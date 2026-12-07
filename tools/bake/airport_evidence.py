"""Reduce Wikidata/FAA location evidence and Eurostat commercial movements."""

import csv
import json
import math
from pathlib import Path
import sys

raw = Path(sys.argv[1])
root = Path(__file__).resolve().parents[2] / "data/aviation"
with (raw / "airports.csv").open(encoding="utf-8-sig") as f:
    sites = {
        a["ident"]: a for a in csv.DictReader(f) if a["scheduled_service"] == "yes"
    }
iata = {a["iata_code"]: key for key, a in sites.items() if a["iata_code"]}
evidence = {}


def record(key, lat, lon, date, source):
    if key not in sites or not date[:4].isdigit() or not 1900 <= int(date[:4]) <= 1980:
        return
    site = sites[key]
    km = 111.195 * math.hypot(
        lat - float(site["latitude_deg"]),
        (lon - float(site["longitude_deg"])) * math.cos(math.radians(lat)),
    )
    if km < 4:
        evidence[key] = [int(date[:4]), source]


for prop in ("P571", "P1619"):
    for row in json.loads((raw / (prop + ".json")).read_text())["results"]["bindings"]:
        if "end" in row and row["end"]["value"][:4] <= "1980":
            continue
        lon, lat = map(float, row["loc"]["value"].split("(")[1].rstrip(")").split())
        record(
            iata.get(row["iata"]["value"]),
            lat,
            lon,
            row["start"]["value"],
            row["item"]["value"].split("/")[-1] + "/" + prop,
        )
for offset in [0, 2000]:
    for feature in json.loads((raw / f"us{offset}.json").read_text())["features"]:
        a = feature["attributes"]
        record(
            a["ICAO_ID"],
            a["LAT_DECIMAL"],
            a["LONG_DECIMAL"],
            a["ACTIVATION_DATE"],
            "FAA/" + a["ARPT_ID"],
        )
stat = json.loads((raw / "stat.json").read_text())
totals = {}
for airport in stat["dimension"]["rep_airp"]["category"]["index"]:
    offset = 0
    values = ["A", "MOVE", "CACM", "TOTAL", airport, "2025"]
    assert stat["id"] == ["freq", "unit", "tra_meas", "airline", "rep_airp", "time"]
    for dim, size, value in zip(stat["id"], stat["size"], values, strict=True):
        offset = offset * size + stat["dimension"][dim]["category"]["index"][value]
    if str(offset) in stat["value"]:
        totals[airport.split("_")[-1]] = stat["value"][str(offset)]
for name, data in [("openings", evidence), ("europe2025", totals)]:
    (root / (name + ".json")).write_text(
        "{\n"
        + ",\n".join(
            json.dumps(k) + ":" + json.dumps(v) for k, v in sorted(data.items())
        )
        + "\n}\n"
    )
