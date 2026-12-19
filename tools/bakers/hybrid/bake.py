"""Build an isolated continental table from the official HydroRIVERS v1 archive."""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[3] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


from pathlib import Path
import json
import sys
import zipfile
import struct
import numpy as np
import shapefile
from estuaries.archive_reader import river_reader
from estuaries.overlay import bake_overlay
import shapely as s
from shapely.geometry import shape

out = Path(sys.argv[1])
africa = "--africa" in sys.argv[2:]
eurasia = "--eurasia" in sys.argv
continent = "Africa" if africa else "South America"
region = "af" if africa else "sa"
units = shapefile.Reader(str(out / "units.zip"))
island = s.union_all(
    [
        s.make_valid(shape(item.shape.__geo_interface__))
        for item in units.iterShapeRecords()
        if item.record.CONTINENT in (["Europe", "Asia"] if eurasia else [continent])
    ]
)
s.prepare(island)
candidates = {}
seeds = set()
closed = set()
for region in ["eu", "as", "si", "au", "af"] if eurasia else [region]:
    archive = Path.home() / f"Data/HydroRIVERS_v10_{region}_shp.zip"
    # Filter the DBF before decoding the much larger geometry stream.
    with zipfile.ZipFile(archive) as z:
        d = z.read(next(f for f in z.namelist() if f.endswith(".dbf")))
    n, h, w = struct.unpack_from("<IHH", d, 4)
    pos = 1
    for i in range(32, h - 1, 32):
        width = d[i + 16]
        if d[i : i + 10] == b"DIS_AV_CMS":
            break
        pos += width
    else:
        raise ValueError("missing discharge")
    ids = np.flatnonzero(
        np.ndarray(n, dtype=f"S{width}", buffer=d, offset=h + pos, strides=(w,)).astype(
            float
        )
        >= 20
    )
    del d
    print(n, len(ids), flush=True)
    r = river_reader(archive)
    for i in ids:
        item = r.shapeRecord(int(i))
        a = item.record
        assert a.DIS_AV_CMS >= 20
        g = shape(item.shape.__geo_interface__)
        assert g.geom_type == "LineString"
        candidates[a.HYRIV_ID] = (a.NEXT_DOWN, a.DIS_AV_CMS, g)
        if island.intersects(g):
            seeds.add(a.HYRIV_ID)
        if a.ENDORHEIC:
            closed.add(a.HYRIV_ID)

# Land selects catchments. It must never sever a downstream chain in open water.
keep = set(seeds)
pending = list(seeds)
while pending:
    nxt = candidates[pending.pop()][0]
    if nxt in candidates and nxt not in keep:
        keep.add(nxt)
        pending.append(nxt)
net = {k: v for k, v in candidates.items() if k in keep}
print("restored downstream reaches", len(keep - seeds), flush=True)
assert all(nxt not in candidates or nxt in net for nxt, _, _ in net.values())

print("in region", len(net), flush=True)
# Continue the highest-flow branch through each junction. Keep junction vertices.
main = {}
for k in sorted(net, key=lambda k: (-net[k][1], k)):
    main.setdefault(net[k][0], k)
courses = []
seen = set()
for start in net.keys() - main.keys():
    k = start
    points = []
    while True:
        assert k not in seen
        seen.add(k)
        nxt, q, line = net[k]
        for x, y in line.simplify(0.009, preserve_topology=False).coords:
            pt = [round(y, 3), round(x, 3)]
            if not points or points[-1] != pt:
                points.append(pt)
        if nxt not in net or main[nxt] != k:
            break
        assert (
            s.distance(s.Point(line.coords[-1]), s.Point(net[nxt][2].coords[0]))
            < 0.0001
        )
        k = nxt
    if len(points) > 1:
        courses.append((q, start, points))
assert seen == net.keys()
extra = [
    dict(name="", scalerank=8, points=p) for q, k, p in sorted(courses, reverse=True)
]
base = Path("data/hydrology/rivers_today.json").read_text()
original = json.loads(base)["rivers"]
removed = [
    r
    for r in original
    if island.intersects(s.LineString([(x, y) for y, x in r["points"]]))
]
print("removed", len(removed))
head, tail = base.rsplit("]", 1)
head = "\n".join(
    line
    for line in head.splitlines()
    if not (
        line.strip().startswith('{"name"') and json.loads(line.rstrip(",")) in removed
    )
)

new = (
    head.rstrip()
    + ",\n"
    + ",\n".join(json.dumps(x, separators=(",", ":")) for x in extra)
    + "\n]"
    + tail
)
assert len(json.loads(new)["rivers"]) == len(original) - len(removed) + len(extra)
(out / "prototype.json").write_text(new)
print(
    len(net),
    "reaches",
    len(extra),
    "courses",
    sum(len(x["points"]) for x in extra),
    "points",
)


bake_overlay(
    out,
    "eur" if eurasia else region,
    {k for k, (nxt, _, _) in net.items() if nxt == 0 and k not in closed},
)
