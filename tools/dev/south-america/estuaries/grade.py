import collections
import csv
import itertools
import json
import math
from collections import defaultdict
from pathlib import Path

import numpy as np
import shapely as s
from pyproj import Geod

from scan import tile

eurasia = Path("eurasia").exists()
D = Path.home() / ("Downloads/Eurasia-rivers" if eurasia else "Downloads/Estuary714")
D.mkdir(exist_ok=True)
geod = Geod(ellps="WGS84")
rows = json.load(open("rows"))
up = json.load(open("upstream"))
matches = json.load(open("matches"))
water = defaultdict(dict)
for f in Path(".").glob("[NS]??[WE]???.json"):
    for i, j, v in json.load(open(f)):
        water[i][j] = v
amazon = (
    []
    if eurasia
    else json.load(open(Path.home() / "Downloads/amazon-supplemented.geojson"))[
        "features"
    ]
)
records = []
routes = {}
for region, num, q, g in rows:
    i = str(num)
    x, y = g[-1]
    rec = dict(
        region=region,
        id=i,
        discharge=q,
        lon=round(x, 5),
        lat=round(y, 5),
        status="Unresolved",
        name="",
        km="",
        water_pct="",
        max_dry_m="",
        gap_km="",
        alignment="",
        score="",
        reason="No qualifying line in named tile network",
    )
    records.append(rec)
    if i == "60443230":
        routes[i] = [a["geometry"]["coordinates"] for a in amazon[2:]]
        rec.update(
            status="Reference",
            name="Amazon",
            km=round(sum(a["properties"]["length_km"] for a in amazon[2:]), 2),
            water_pct=100,
            max_dry_m=0,
            gap_km=1.91,
            score=100,
            reason="Previously checked two-branch OSM overlay",
        )
        continue
    if i not in matches:
        continue
    opts = matches[i]
    b = max(opts, key=lambda a: a["score"])
    pts = b["coords"]
    line = s.LineString(pts)
    routes[i] = [pts]
    km = geod.geometry_length(line) / 1000
    a = s.get_coordinates(line.segmentize(0.0004))
    vals = water[i]
    valid = len(vals) == len(a)
    wet = np.array([vals.get(j, -1) == 80 for j in range(len(a))])
    dist = geod.inv(*a[:-1].T, *a[1:].T)[2]
    dry = max(
        [
            sum(dist[list(j for j, _ in group)])
            for state, group in itertools.groupby(enumerate(wet[:-1]), lambda p: p[1])
            if not state
        ]
        or [0]
    )
    pct = 100 * wet.mean()
    end = tile(*pts[-1], b["z"])
    boundary = any(abs(t - round(t)) < 0.00015 for t in end)
    other = any(v["name"] != b["name"] and v["score"] > b["score"] - 8 for v in opts)
    factor = np.array([111.32 * math.cos(math.radians(y)), 110.57])
    h = s.LineString((np.array(up[i]) - [x, y]) * factor)
    tail = s.LineString((np.array(pts) - [x, y]) * factor)
    retrace = (
        sum(
            h.distance(tail.interpolate(t)) < 1
            for t in np.linspace(3, min(20, tail.length), 15)
        )
        > 7
    )
    score = round(
        min(
            99,
            max(
                0,
                45 * wet.mean()
                + 25 * b["angle"]
                + 15 * min(b["span"] / 3, 1)
                + 15 * max(0, 1 - b["gap"] / 2)
                - 15 * boundary
                - 20 * other
                - 30 * retrace
                - min(25, dry / 50),
            ),
        )
    )
    flags = [
        msg
        for cond, msg in [
            (not valid, "incomplete raster"),
            (km < 10, "short"),
            (pct < 99, "water below 99%"),
            (dry > 200, "dry crossing"),
            (boundary, "tile edge"),
            (other, "ambiguous name"),
            (retrace, "possible backtracking"),
            (b["angle"] < 0.9, "poor direction"),
            (b["span"] < 1, "short overlap"),
            (b["gap"] > 1, "gap above 1 km"),
            ("Canal" in b["name"], "canal"),
            (num == 61504467, "name conflicts with Paraná"),
            (not line.is_simple, "loop"),
        ]
        if cond
    ]
    status = (
        "Unverified"
        if not valid
        else "Reject"
        if pct < 90 or dry > 1000 or retrace or km < 10
        else "Review"
        if flags or score < 85
        else "High"
    )
    rec.update(
        status=status,
        name=b["name"],
        km=round(km, 2),
        water_pct=round(pct, 3) if valid else "",
        max_dry_m=round(dry) if valid else "",
        gap_km=round(b["gap"], 3),
        alignment=round(b["angle"], 3),
        score=score if valid else "",
        reason=", ".join(flags) or "passed geometric screen",
    )
records.sort(
    key=lambda a: (
        ["Reference", "High", "Review", "Reject", "Unverified", "Unresolved"].index(
            a["status"]
        ),
        -int(a["score"] or 0),
    )
)
if __name__ == "__main__":
    with (D / "ranked.csv").open("w", encoding="utf-8-sig") as f:
        w = csv.DictWriter(f, fieldnames=records[0])
        w.writeheader()
        w.writerows(records)
    for region in sorted(set(r["region"] for r in records)):
        print(
            region,
            collections.Counter(r["status"] for r in records if r["region"] == region),
        )
    for r in records:
        if r["status"] == "High":
            print(r["id"], r["name"], r["km"], r["score"])
