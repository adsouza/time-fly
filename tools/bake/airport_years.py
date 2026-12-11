"""Opening years after 1991 for sites that only the present-day table lists.

Run `python3 tools/bake/airport_years.py RAW` from the project root, with
OurAirports' airports.csv and wikidata_after1991.csv in RAW. The CSV holds one
row per Wikidata item with an IATA code (P238), a location (P625) and an
inception (P571) or opening (P1619) after 1991, and no dissolution (P3999):
columns iata, year, property, lat, lon, item. Opening wins over inception.
A row counts for a site when its IATA code names the site in airports.csv and
its location lies within 4 km of the site's first strip. Sites in the 1991
table keep their place there: a later date (a new terminal, say) is ignored.
"""

import csv
import hashlib
import json
import math
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[2] / "data/aviation"
raw = Path(sys.argv[1])
fields = json.loads((root / "fields.json").read_text())
present = {r[1]: r for r in fields if r[0] == 2026}
earlier = {r[1] for r in fields if r[0] == 1991}
with (raw / "airports.csv").open(encoding="utf-8-sig", newline="") as f:
    iata = {
        a["iata_code"]: a["ident"]
        for a in csv.DictReader(f)
        if a["iata_code"] and a["scheduled_service"] == "yes"
    }
found = {}
with (raw / "wikidata_after1991.csv").open(newline="") as f:
    rows = sorted(csv.DictReader(f), key=lambda r: r["property"] == "P1619")
for r in rows:
    key = iata.get(r["iata"])
    year = int(r["year"])
    if key not in present or key in earlier or not 1991 < year <= 2026:
        continue
    lat, lon = float(r["lat"]), float(r["lon"])
    s = present[key][3][0]
    km = 111.195 * math.hypot(
        lat - (s[0] + s[2]) / 2,
        (lon - (s[1] + s[3]) / 2) * math.cos(math.radians(lat)),
    )
    if km < 4:
        found[key] = [year, r["item"] + "/" + r["property"]]
years = json.loads((root / "years.json").read_text())  # keeps the hand tables
years["opened_after_1991"] = dict(sorted(found.items()))
years["sources"] = {
    name: hashlib.sha256((raw / name).read_bytes()).hexdigest()
    for name in ("airports.csv", "wikidata_after1991.csv")
}
(root / "years.json").write_text(json.dumps(years, indent=1, ensure_ascii=False) + "\n")
print(len(found), "openings after 1991")
