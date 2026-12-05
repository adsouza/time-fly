import gzip
import json
import math
from collections import defaultdict
from pathlib import Path

import mapbox_vector_tile as m
import numpy as np
import shapely as s
from mapbox_vector_tile.Mapbox import vector_tile_pb2
from shapely.ops import substring


def lines(z):
    by = defaultdict(list)
    for f in sorted(Path(".").glob(f"{z}-*.pbf")):
        _, x, y = map(int, f.stem.split("-"))
        b = f.read_bytes()
        if b[:2] == b"\x1f\x8b":
            b = gzip.decompress(b)
        t = vector_tile_pb2.tile()
        t.ParseFromString(b)
        for layer in t.layers:
            if layer.name != "waterway":
                continue
            u = vector_tile_pb2.tile()
            u.layers.add().CopyFrom(layer)
            a = m.decode(u.SerializeToString(), default_options={"y_coord_down": True})[
                "waterway"
            ]
            n = a["extent"]
            for e in a["features"]:
                p = e["properties"]
                name = p.get("name", "")
                if p.get("class") != "river" or not name:
                    continue
                g = s.geometry.shape(e["geometry"]).intersection(s.box(0, 0, n, n))
                for line in s.get_parts(g):
                    if line.is_empty or line.geom_type != "LineString":
                        continue
                    coords = [
                        (
                            round((x + i / n) * 360 / 2**z - 180, 5),
                            round(
                                math.degrees(
                                    math.atan(
                                        math.sinh(
                                            math.pi * (1 - 2 * (y + j / n) / 2**z)
                                        )
                                    )
                                ),
                                5,
                            ),
                        )
                        for i, j in line.coords
                    ]
                    by[name].append(s.LineString(coords))
    names = []
    gs = []
    for name, parts in by.items():
        for g in s.get_parts(s.line_merge(s.MultiLineString(parts))):
            if g.length > 0.003:
                names.append(name)
                gs.append(g)
    return names, gs, s.STRtree(gs)


rows = json.load(open("rows"))
result = defaultdict(list)
for z in [9, 8]:
    names, gs, tree = lines(z)
    for r, i, q, g in rows:
        x, y = g[-1]
        factor = np.array([111.32 * math.cos(math.radians(y)), 110.57])

        def local(line):
            return s.transform(line, lambda a: (a - [x, y]) * factor)

        h = local(s.LineString(g))
        p = s.Point(0, 0)
        for k in tree.query(s.Point(x, y).buffer(0.085)):
            line = local(gs[k])
            gap = line.distance(p)
            if gap > 5:
                continue
            for l1 in [line, s.reverse(line)]:
                at = l1.project(p)
                length = l1.length - at
                if length < 9.99 or at < 0.5:
                    continue
                old = substring(l1, 0, at)
                tail = substring(l1, at, l1.length)
                span = min(h.length, at, 10)
                up = h.interpolate(-span)
                check = old.interpolate(-span)
                err = up.distance(check)
                angle = np.dot(
                    np.array(up.coords[0]),
                    np.array(check.coords[0]) - np.array(old.coords[-1]),
                ) / max(
                    0.00001, up.distance(p) * check.distance(s.Point(old.coords[-1]))
                )
                if angle < 0.3 or err > 5.5 or s.Point(tail.coords[-1]).distance(p) < 7:
                    continue
                coords = [g[-1]] + [
                    (a / factor[0] + x, b / factor[1] + y) for a, b in tail.coords
                ]
                result[i].append(
                    dict(
                        name=names[k],
                        gap=gap,
                        km=length,
                        span=span,
                        err=err,
                        angle=angle,
                        z=z,
                        coords=coords,
                        score=angle * 30
                        + min(span, 7) * 3
                        - err * 4
                        - gap * 5
                        + 5 * (z == 9),
                    )
                )
    print(z, len(gs), len(result), flush=True)
json.dump(result, open("matches", "w"))
for i, a in result.items():
    b = max(a, key=lambda b: b["score"])
    print(
        i,
        b["name"],
        *[round(b[x], 1) for x in ["km", "gap", "angle", "span", "score"]],
        b["z"],
    )
