"""Bake data/culture/political/empires.json from Cliopatria.

Cliopatria (Seshat Global History Databank, CC BY 4.0) gives each polity's
borders for ranges of years. For each empire the caption rule names, this
script marks the cells of a 0.1 degree grid by the years their centre lay
inside one of the empire's polities, merges touching ranges, and run-length
encodes the grid row by row.

    python3 tools/bakers/bake_empires.py cliopatria.geojson \
        data/culture/political/empires.json

Get cliopatria.geojson from cliopatria.geojson.zip at
https://github.com/Seshat-Global-History-Databank/cliopatria (main branch).
Years are Cliopatria's: whole years, negative for BCE, both ends inclusive.
"""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import collections
import json
import math
import sys

import numpy as np
from shapely import contains_xy, prepare
from shapely.geometry import shape

RESOLUTION = 0.1

# Caption word -> Cliopatria polity names. Keep in step with EMPIRES in
# crates/timefly_core/src/culture/empires.rs.
GROUPS = {
    "Akkadian": ["Akkadian Empire"],
    "Assyrian": ["Assyria", "Neo-Assyrian Empire", "Assyrian Egypt"],
    "Carthaginian": ["Carthage"],
    "Achaemenid": ["Achaemenid Empire"],
    "Macedonian": ["Macedonian Empire", "Antigonid Macedonia"],
    "Seleucid": ["Seleucid Empire"],
    "Ptolemaic": ["Ptolemaic Kingdom"],
    "Mauryan": ["Maurya Empire"],
    "Parthian": ["Parthian Empire"],
    "Roman": ["Roman Republic", "Roman Empire", "Western Roman Empire", "Eastern Roman Empire"],
    "Sasanian": ["Sasanian Empire"],
    "Rashidun": ["Rashidun Caliphate"],
    "Umayyad": ["Umayyad Caliphate"],
    "Abbasid": ["Abbasid Caliphate"],
    "Fatimid": ["Fatimid Caliphate"],
    "Seljuk": ["Great Seljuk Empire"],
    "Mongol": ["Mongol Empire", "Yuan Dynasty", "Golden Horde", "Chagatai Khanate", "Ilkhanate", "Northern Yuan"],
    "Delhi Sultanate": ["(Delhi Sultanate)"],
    "Mamluk": ["Mamluk Sultanate"],
    "Timurid": ["Timurid Empire"],
    "Ottoman": ["Ottoman Empire"],
    "Safavid": ["Safavid Dynasty"],
    "Mughal": ["Mughal Empire"],
    "Qing": ["Qing Dynasty"],
    "Aztec": ["Aztec Triple Alliance"],
    "Inca": ["Inca Empire"],
}


@traced
def polity(properties):
    """The Cliopatria name a row counts under. Its "Ptolemaic Kingdom" rows
    before Alexander's death (331-324 BCE) draw Alexander's conquests."""
    name = properties["Name"]
    if name == "Ptolemaic Kingdom" and properties["ToYear"] < -323:
        return "Macedonian Empire"
    return name


@traced
def merged(ranges):
    runs = []
    for start, end in sorted(ranges):
        if runs and start <= runs[-1][1] + 1:
            runs[-1][1] = max(runs[-1][1], end)
        else:
            runs.append([start, end])
    return runs


@traced
def bake(features, occupier, names):
    feats = [f for f in features if polity(f["properties"]) in names]
    missing = set(names) - {polity(f["properties"]) for f in feats}
    assert not missing, f"{occupier}: no Cliopatria rows for {missing}"
    geoms = [shape(f["geometry"]) for f in feats]
    x0 = math.floor(min(g.bounds[0] for g in geoms) / RESOLUTION)
    y0 = math.floor(min(g.bounds[1] for g in geoms) / RESOLUTION)
    x1 = math.ceil(max(g.bounds[2] for g in geoms) / RESOLUTION)
    y1 = math.ceil(max(g.bounds[3] for g in geoms) / RESOLUTION)
    width, height = x1 - x0, y1 - y0
    cover = collections.defaultdict(list)
    for feature, geom in zip(feats, geoms):
        prepare(geom)
        w, s, e, n = geom.bounds
        i0, i1 = math.floor(w / RESOLUTION) - x0, math.ceil(e / RESOLUTION) - x0
        j0, j1 = math.floor(s / RESOLUTION) - y0, math.ceil(n / RESOLUTION) - y0
        ii, jj = np.meshgrid(np.arange(i0, i1), np.arange(j0, j1))
        inside = contains_xy(geom, (ii + x0 + 0.5) * RESOLUTION, (jj + y0 + 0.5) * RESOLUTION)
        years = (feature["properties"]["FromYear"], feature["properties"]["ToYear"])
        for i, j in zip(ii[inside], jj[inside]):
            cover[int(j) * width + int(i)].append(years)
    table = {(): 0}
    rle = []
    for cell in range(width * height):
        key = tuple(map(tuple, merged(cover.get(cell, []))))
        index = table.setdefault(key, len(table))
        if rle and rle[-2] == index:
            rle[-1] += 1
        else:
            rle += [index, 1]
    runs = [list(map(list, key)) for key in sorted(table, key=table.get)]
    return {"occupier": occupier, "x0": x0, "y0": y0, "width": width, "runs": runs, "rle": rle}


@traced
def main(source, target):
    features = json.load(open(source))["features"]
    empires = [bake(features, occupier, names) for occupier, names in GROUPS.items()]
    out = {
        "source": "Cliopatria (Seshat Global History Databank), CC BY 4.0",
        "resolution": RESOLUTION,
        "empires": empires,
    }
    with open(target, "w") as f:
        json.dump(out, f, separators=(",", ":"))
        f.write("\n")


if __name__ == "__main__":
    main(*sys.argv[1:])
