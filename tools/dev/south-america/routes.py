"""Cross-check the three South America routes specified in timefly/src/hydro_check.rs."""

from pathlib import Path
import sys
import json
import shapely as s
import pyproj
import numpy as np

deltas = json.loads(
    Path("crates/timefly/tests/fixtures/hydro_reference/delta_mouths.json").read_text()
)
ROUTES = [
    ("Amazon", (-73.25, -3.75), None, (-50.08944, 0.70778), 160),
    (
        "Orinoco",
        (-66.16666667, 7.65),
        (-63.548266, 8.13793),
        (-60.41083333, 8.60722222),
        150,
    ),
    (
        "Paraná",
        (-58.81666667, -27.48333333),
        (-60.63944444, -32.9575),
        (-58.39361111, -34.00138889),
        150,
    ),
]
geo = pyproj.Geod(a=6371000, b=6371000)
for name in ["baseline", "prototype"]:
    edges = {}
    for row in (Path(sys.argv[1]) / f"{name}.0.tsv").read_text().splitlines():
        i, x, y, u, v, q, t = row.split(maxsplit=6)
        edges[int(i)] = (float(x), float(y), float(u), float(v), float(q), t)
    xy = np.array([e[:2] for e in edges.values()])
    ids = list(edges)
    for river, start, via, mouth, limit in ROUTES:
        distances = geo.inv(*np.broadcast_to(start, xy.shape).T, *xy.T)[2]
        k = max(
            (ids[i] for i in np.flatnonzero(distances <= 30000)),
            key=lambda k: edges[k][4],
        )
        path = []
        seen = set()
        while True:
            assert k not in seen
            seen.add(k)
            x, y, u, v, q, t = edges[k]
            path.append((x, y))
            if not t.startswith("River"):
                break
            k = int(t[6:-1])
        path.append((u, v))
        assert tuple(reversed(deltas[river]["mouths"][0][1])) == mouth
        distance, branch = min(
            (geo.inv(u, v, lon, lat)[2] / 1000, label)
            for label, (lat, lon) in deltas[river]["mouths"]
        )
        via_distance = 0
        if via:
            trans = pyproj.Transformer.from_crs(
                4326,
                f"+proj=aeqd +lat_0={via[1]} +lon_0={via[0]} +R=6371000 +units=km",
                always_xy=True,
            )
            via_distance = s.LineString(
                np.column_stack(trans.transform(*np.array(path).T))
            ).distance(s.Point(0, 0))
        print(
            name,
            river,
            t,
            "primary km",
            round(geo.inv(u, v, *mouth)[2] / 1000, 2),
            branch,
            "km",
            round(distance, 2),
            "via km",
            round(via_distance, 2),
            "pass"
            if t.startswith("Ocean") and distance <= limit and via_distance <= 15
            else "fail",
        )
