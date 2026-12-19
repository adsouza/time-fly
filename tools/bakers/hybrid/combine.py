"""Combine three independent ≥20 m³/s bakes with the curated regional exceptions."""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[3] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import json
import subprocess
from pathlib import Path
import sys
import numpy as np
import shapely as s
from scipy.spatial import cKDTree

root = Path(sys.argv[1])
original = json.loads(Path("data/hydrology/rivers_today.json").read_text())
names = set(
    "Lena|Trofimovskaya Protoka|Tumatskaya Protoka|Bykovskaya Protoka|Olenekskaya Protoka|Mekong|Indus|Jhelum|Ganges|Brahmaputra|Pearl|Yangtze|Chang Jiang|Nile|Rosetta Branch|Damietta Branch|Niger|Orinoco|Paraná".split(
        "|"
    )
)
names.update(
    r["name"]
    for r in json.loads(Path("data/hydrology/rivers_extra.json").read_text())["rivers"]
)


@traced
def key(r):
    return json.dumps(r, separators=(",", ":"))


common = set(map(key, original["rivers"]))
new = []
for label in ["af", "sa", "eur"]:
    folder = root / label
    rivers = json.loads((folder / "prototype.json").read_text())["rivers"]
    common.intersection_update(map(key, rivers))
    new.extend(r for r in rivers if not r["name"] and r["scalerank"] == 8)
basekeys = set(map(key, original["rivers"]))
new = [r for r in new if key(r) not in basekeys]
keep = [r for r in original["rivers"] if key(r) in common or r["name"] in names]


@traced
def xyz(p):
    lat, lon = np.radians(p).T
    return 6371 * np.column_stack(
        (np.cos(lat) * np.cos(lon), np.cos(lat) * np.sin(lon), np.sin(lat))
    )


curated = [s.LineString(r["points"]) for r in keep if r["name"] in names]
tree = cKDTree(xyz(s.get_coordinates(s.segmentize(curated, 0.02))))
# Keep the first vertex inside a curated corridor for joining tributaries.
hybrid = keep.copy()
for r in new:
    p = r["points"]
    near = tree.query(xyz(p))[0] < 12
    start = 0
    for j in np.flatnonzero(near[:-1] & near[1:]):
        if j > start:
            hybrid.append(dict(r, points=p[start : j + 1]))
        start = int(j) + 1
    if start < len(p) - 1:
        hybrid.append(dict(r, points=p[start:]))
print(len(common), len(keep), len(new), len(hybrid))
header = dict(
    comment="Hybrid present-day routing. Natural Earth and cited hand-added channels take precedence within 12 km. Coordinates are latitude, longitude.",
    source="HydroRIVERS v1, HydroSHEDS, Lehner & Grill (2013). "
    + str(original["source"]),
)
(root / "prototype.json").write_text(
    json.dumps(header, ensure_ascii=False)[:-1]
    + ',\n"rivers": [\n'
    + ",\n".join(map(key, hybrid))
    + "\n]}\n"
)

# Keep ODbL display geometry separate from terrain and runoff.
lines = {}
credits = []
for label in ("af", "sa", "eur"):
    folder = root / label
    channels = json.loads(
        subprocess.check_output(["brotli", "-dc", folder / "estuaries.json.br"])
    )
    if lines.keys() & channels.keys():
        raise ValueError("Duplicate estuary IDs")
    lines.update(channels)
    credits.append((folder / "estuaries-attribution.txt").read_text())
raw = json.dumps(lines, sort_keys=True, separators=(",", ":")).encode()
packed = subprocess.check_output(["brotli", "-q", "6", "-c"], input=raw)
(root / "estuaries.json.br").write_bytes(packed)
(root / "estuaries-attribution.txt").write_text("".join(dict.fromkeys(credits)))
print(len(lines), "display channels, compressed bytes", len(packed))
