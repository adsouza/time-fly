"""Build a separate ODbL render asset from the two reviewed outlet sets."""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[3] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import csv
import json
from pathlib import Path

source = Path(__file__).resolve().parent / "estuaries"
channels = {}
for prefix in ("", "eurasia-"):
    with (source / (prefix + "decisions.csv")).open() as f:
        flows = {
            r["id"]: float(r["discharge"])
            for r in csv.DictReader(f)
            if r["decision"] == "include"
        }
    for feature in json.loads((source / (prefix + "reviewed.geojson")).read_text())[
        "features"
    ]:
        key = feature["properties"]["id"]
        geom = feature["geometry"]
        if key in channels or geom["type"] != "MultiLineString":
            raise ValueError(key)
        channels[key] = [flows.pop(key), geom["coordinates"]]
    if flows:
        raise ValueError(flows)
Path("data/hydrology/estuaries.json").write_text(
    json.dumps(channels, sort_keys=True, separators=(",", ":")) + "\n"
)
