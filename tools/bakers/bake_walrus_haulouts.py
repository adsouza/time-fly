#!/usr/bin/env python3
"""Make data/ecology/walrus_haulouts.json from the USGS walrus haulout database.

Source: Fischbach, A.S., Kochnev, A.A., Garlich-Miller, J.M., and Jay, C.V., 2016, Pacific Walrus
Coastal Haulout Database 1852-2016, U.S. Geological Survey, https://doi.org/10.5066/F7RX994P (CC0 1.0).
Download it from https://www.sciencebase.gov/catalog/item/57bf650ce4b0f2f0ceb75bdc, then:

    python3 tools/bakers/bake_walrus_haulouts.py PacificWalrusHauloutDatabase.csv

Each record gives the haulout's name, place, largest reported herd (a power of ten) and the decade
walruses were last reported there. A haulout last reported before the 1990s is shown until ten
years after that decade, since many were seldom visited; later ones are shown to the present. The
record's notes correct this where they say more (DATED), and leave some records out (LEFT_OUT).
"""

import argparse
import csv
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "bake"))
from timefly_bake.log import traced  # noqa: E402

OUT = Path(__file__).resolve().parents[2] / "data/ecology/walrus_haulouts.json"

HERDS = {-1: "few", 0: "few", 1: "tens", 2: "hundreds", 3: "thousands", 4: "tens_of_thousands"}
HERDS[5] = "tens_of_thousands"  # Cape Serdtse-Kamen', the one haulout of more than 100,000.

STRAGGLER = "only single walruses were seen here"
ONE_AUTUMN = "used in the autumn of 1978 only"
LEFT_OUT = {
    24: STRAGGLER,
    80: STRAGGLER,
    127: STRAGGLER,
    136: STRAGGLER,
    153: STRAGGLER,
    170: STRAGGLER,
    175: STRAGGLER,
    87: "an artificial gravel island",
    124: "an artificial gravel island",
    104: ONE_AUTUMN,
    114: ONE_AUTUMN,
    151: ONE_AUTUMN,
}

# By record: each spell of use, with the fields that differ from the record.
HUNTED_OUT = "Commercial hunting left no walruses here by 1805. The size is a guess from the hunt"
DATED = {
    1: [{"note": "Some 300 walruses came ashore in June 2015, after years without a report"}],
    38: [{"until_ce": 1999, "note": "Walruses stopped coming in the 1990s"}],
    58: [
        {"until_ce": 1930, "note": "Abandoned in the first half of the 20th century"},
        {"since_ce": 1981, "note": "Used again every summer since 1981"},
    ],
    75: [
        {"until_ce": 1929, "note": "Hardly used from the 1930s to the mid 1990s"},
        {"since_ce": 1995, "note": "Used regularly since the late 1990s"},
    ],
    105: [{"until_ce": 1989, "note": "No large haulout since the 1980s"}],
    135: [
        {"until_ce": 2006, "herd": "tens", "note": "Irregular sightings until the 2000s"},
        {"since_ce": 2007, "note": "Large herds come ashore in autumns without sea ice since 2007"},
    ],
    140: [
        {"until_ce": 1919, "note": "No walruses hauled out here during the 1920s"},
        {"since_ce": 1930, "note": "Used again from the 1930s"},
    ],
    148: [{"until_ce": 1804, "herd": "hundreds", "note": HUNTED_OUT}],
    150: [{"until_ce": 1804, "herd": "hundreds", "note": HUNTED_OUT}],
    169: [{"until_ce": 1939, "herd": "hundreds", "note": "Several hundred males in the 1880s"}],
    174: [{"since_ce": 2016, "note": "Not known as a haulout before the spring of 2016"}],
}

ABOUT = (
    "Beaches where Pacific walruses haul out, made by tools/bakers/bake_walrus_haulouts.py from "
    "Fischbach, Kochnev, Garlich-Miller and Jay (2016), Pacific Walrus Coastal Haulout Database "
    "1852-2016, U.S. Geological Survey, https://doi.org/10.5066/F7RX994P (CC0 1.0). "
    "herd: the largest herd reported, as a power of ten. until_ce: the last year shown. "
    "See ecology/README.md."
)


@traced
def haulouts(records):
    """The table's rows, in the database's order."""
    for record in records:
        key = int(record["PK"])
        if key in LEFT_OUT:
            continue
        decade = int(record["DecadeOfMostRecentReportedUse"])
        for spell in DATED.get(key) or [{} if decade >= 1990 else {"until_ce": decade + 19}]:
            row = {
                "name": record["Name"].strip(),
                "lat": round(float(record["Lat"]), 4),
                "lon": round(float(record["Lon"]), 4),
                "herd": HERDS[int(record["OrderOfLargestUse"])],
            }
            yield row | spell


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("csv", type=Path, help="PacificWalrusHauloutDatabase.csv")
    source = parser.parse_args().csv
    # A few of the Russian names in the notes were cut mid-character; the fields read are ASCII.
    with source.open(encoding="utf-8-sig", errors="replace", newline="") as f:
        records = list(csv.DictReader(f))
    known = {int(r["PK"]) for r in records}
    if missing := (LEFT_OUT.keys() | DATED.keys()) - known:
        parser.error(f"records {sorted(missing)} are not in {source}")
    rows = [json.dumps(row, ensure_ascii=False) for row in haulouts(records)]
    lines = ",\n    ".join(rows)
    OUT.write_text(
        f'{{\n  "about": {json.dumps(ABOUT)},\n  "haulouts": [\n    {lines}\n  ]\n}}\n',
        encoding="utf-8",
    )
    print(f"{len(rows)} rows from {len(records)} records -> {OUT}")


if __name__ == "__main__":
    main()
