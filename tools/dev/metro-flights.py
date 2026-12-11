"""Write region_tour --batch input for the dated metro approaches."""
import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("out", type=Path, help="existing screenshot directory")
parser.add_argument("--years", type=int, nargs="+", default=[2026])
parser.add_argument("--metros", nargs="+", help="fixture IDs; default is every metro")
args = parser.parse_args()
metros = json.loads((ROOT / "docs/testing/metros/approaches.json").read_text())
ids = {m["id"] for m in metros}
if args.metros and set(args.metros) - ids:
    parser.error("unknown metro ID")
if not args.out.is_dir() or any(c.isspace() for c in str(args.out.resolve())):
    parser.error("choose an existing output directory without spaces")
for metro in metros:
    if args.metros and metro["id"] not in args.metros:
        continue
    for i, centre in enumerate(metro["centres"], start=1):
        lat, lon = centre["eye"]
        for year in args.years:
            prefix = f"{metro['id']}-{i}-{year}"
            print(f"{args.out.resolve()} 960x600 {lat},{lon},{2026-year} {prefix} high 800 --require-water --heading={centre['heading']}")
