"""Bake reviewed display lines separately from the drainage network."""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[4] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import csv
import json
import subprocess
from pathlib import Path

from shapely.geometry import shape


@traced
def bake_overlay(out, region, terminal_ids):
    prefix = "eurasia-" if region == "eur" else ""
    regions = {"eu", "as", "si", "au"} if region == "eur" else {region}
    source = Path(__file__).with_name(prefix + "reviewed.geojson")
    collection = json.loads(source.read_text())
    with source.with_name(prefix + "decisions.csv").open() as f:
        expected = {
            r["id"]
            for r in csv.DictReader(f)
            if r["decision"] == "include" and r["region"] in regions
        }
    lines = {}
    for feature in collection["features"]:
        props = feature["properties"]
        if props["region"] not in regions:
            continue
        key = props["id"]
        geometry = feature["geometry"]
        if int(key) not in terminal_ids or key in lines or not shape(geometry).is_valid:
            raise ValueError(f"Invalid or unmatched estuary {key}")
        lines[key] = geometry["coordinates"]
    if lines.keys() != expected:
        raise ValueError("Estuary decisions and geometries disagree")
    raw = json.dumps(lines, sort_keys=True, separators=(",", ":")).encode()
    compressed = subprocess.check_output(["brotli", "-q", "6", "-c"], input=raw)
    (out / "estuaries.json.br").write_bytes(compressed)
    (out / "estuaries-attribution.txt").write_text(collection["attribution"] + "\n")
    print(
        "reviewed display outlets",
        len(lines),
        "bytes",
        len(raw),
        "brotli",
        len(compressed),
    )
