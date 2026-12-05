"""Replace Sumatra’s two mapped courses with upstream-first HydroRIVERS courses."""

from pathlib import Path
import json
import sys
import shapefile
import shapely as s
from shapely.geometry import shape

out = Path(sys.argv[1])
land = shapefile.Reader("data/raw/naturalearth/ne_10m_land.zip")
island = next(
    g
    for sh in land.iterShapes(bbox=(100.99, -0.01, 101.01, 0.01))
    for g in s.get_parts(shape(sh.__geo_interface__))
    if g.contains(s.Point(101, 0))
)
(out / "island.wkb").write_bytes(island.wkb)
s.prepare(island)
r = shapefile.Reader(str(Path.home() / "Data/HydroRIVERS_v10_au_shp.zip"))
net = {}
for item in r.iterShapeRecords(bbox=island.bounds):
    a = item.record
    if a.DIS_AV_CMS < 20:
        continue
    g = shape(item.shape.__geo_interface__)
    if island.intersects(g):
        assert g.geom_type == "LineString"
        net[a.HYRIV_ID] = (a.NEXT_DOWN, a.DIS_AV_CMS, g)
(out / "reference.wkb").write_bytes(s.MultiLineString([v[2] for v in net.values()]).wkb)
# Outlet test: sample each main stem about 50 km upstream of a true mouth.
# Only use complete chains. A reach missing from this island subset is not a mouth.
# Continue the highest-flow branch through each junction. Keep junction vertices.
main = {}
for k in sorted(net, key=lambda k: (-net[k][1], k)):
    main.setdefault(net[k][0], k)
checks = []
for k, (nxt, q, g) in net.items():
    if nxt != 0:
        continue
    mouth = g.coords[-1]
    path = list(reversed(g.coords))
    while k in main and s.LineString(path).length < 0.46:
        k = main[k]
        path.extend(reversed(net[k][2].coords))
    line = s.LineString(path)
    if line.length >= 0.45:
        checks.append([list(line.interpolate(0.45).coords[0]), list(mouth)])
(out / "checks.json").write_text(json.dumps(checks))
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
assert sorted(r["name"] for r in removed) == ["Asahan", "Indragi"]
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
assert len(json.loads(new)["rivers"]) == len(original) - 2 + len(extra)
(out / "prototype.json").write_text(new)
print(
    len(net),
    "reaches",
    len(extra),
    "courses",
    sum(len(x["points"]) for x in extra),
    "points",
)
