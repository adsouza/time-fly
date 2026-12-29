"""Surveyed reaches through the falls, and the Niagara above them, from OSM (Overture 2026-12-16)."""

import json, math, sys
from pathlib import Path

from shapely.geometry import LineString, Point

from frame import D
from timefly_bake.log import traced

R = str(Path(__file__).resolve().parents[3] / "data" / "hydrology") + "/"


@traced
def lines(f, name):
    out = []
    for x in json.load(open(D + f"osm/ov_{f}_water.json"))["features"]:
        g, q = x["geometry"], x["properties"]
        if q["class"] == "river" and "Line" in g["type"] and name in str(q.get("name")):
            for c in [g["coordinates"]] if g["type"] == "LineString" else g["coordinates"]:
                out.append([tuple(p[:2]) for p in c])
    return out


@traced
def chain(ls, start):
    ls = list(ls)
    cur = min((l for l in ls), key=lambda l: math.dist(l[0], start))
    out = list(cur)
    ls.remove(cur)
    while True:
        n = [l for l in ls if math.dist(l[0], out[-1]) < 2e-4]
        if not n:
            return out
        l = max(n, key=len)
        ls.remove(l)
        out += l[1:]


@traced
def cut(p, a, b):
    L = LineString(p)
    s, t = (L.project(Point(q)) for q in (a, b))
    from shapely.ops import substring

    return list(substring(L, s, t).coords)


@traced
def thin(p, m):
    k = math.cos(math.radians(p[0][1]))
    L = LineString([(x * k * 111320, y * 111320) for x, y in p]).simplify(m)
    return [[round(y / 111320, 5), round(x / k / 111320, 5)] for x, y in L.coords]


@traced
def niagara_line():
    """The river from Lake Erie by the Chippawa Channel, the Horseshoe Falls and the gorge to Lake Ontario, and
    the index of the point where Natural Earth's own line takes over."""
    L = lines("niagara", "Niagara")
    up = chain([l for l in L if len(l) == 44], (-78.927, 42.953))
    down = chain([l for l in L if len(l) in (8, 4, 5, 2, 3, 68, 38)], (-79.0145, 43.0711))
    erie = [
        (-78.925, 42.875),
        (-78.912, 42.893),
        (-78.9055, 42.9069),
        (-78.9088, 42.9305),
        (-78.918, 42.945),
    ]
    full = erie + up + down[1:]
    j = min(range(len(full)), key=lambda k: math.dist(full[k], (-79.066, 43.106)))
    return full, j, len(erie)


if __name__ == "__main__":

    def dump(id, name, pts, why):
        la = [p[0] for p in pts]
        lo = [p[1] for p in pts]
        return dict(
            id=id,
            name=name,
            bbox=[min(lo), min(la), max(lo), max(la)],
            source=f"OpenStreetMap contributors (ODbL), via Overture Maps Foundation release 2026-12-16.0, theme base, type water: {why}; simplified to 10 m and rounded to 0.00001 degrees",
            points=pts,
        )

    out = []
    c = chain(lines("victoria", "Zambezi"), (25.74, -17.845))
    out.append(
        dump(
            "victoria-falls",
            "The Zambezi past Victoria Falls and down the first gorges of the Batoka",
            thin(c, 10),
            "the lines named 'Zambezi' of class river",
        )
    )
    c = cut(
        chain(lines("iguazu", "Iguaz"), (-54.294, -25.558)),
        (-54.294, -25.558),
        (-54.4873, -25.6229),
    )
    out.append(
        dump(
            "iguazu-falls",
            "The Iguazu round its great bend and over its falls",
            thin(c, 10),
            "the lines named 'Río Iguazú' of class river",
        )
    )
    c = chain(lines("kaieteur", "Potaro"), (-59.5419, 5.0689))
    out.append(
        dump(
            "kaieteur-falls",
            "The Potaro over Kaieteur Falls and down its gorge",
            thin(c, 10),
            "the lines named 'Potaro River' of class river. The mapped course cut the gorge's bends by up to 3 km",
        )
    )
    c = chain(lines("gullfoss", "Hvít"), (-19.74, 64.53))
    c = [p for p in c if 64.20 < p[1] < 64.42]
    out.append(
        dump(
            "gullfoss",
            "The Hvítá over Gullfoss and down its canyon",
            thin(c, 10),
            "the line named 'Hvítá' of class river",
        )
    )
    full, j, _ = niagara_line()
    k = max(i for i in range(j) if full[i][1] < 42.97)
    out.append(
        dump(
            "niagara-falls",
            "The Niagara past Grand Island and over the Horseshoe Falls to the Whirlpool Rapids",
            thin(full[k : j + 1], 10),
            "the lines named 'Niagara River', by the Chippawa Channel and the Horseshoe Falls",
        )
    )
    out.append(
        dump(
            "niagara-gorge",
            "The Niagara down its gorge from the Whirlpool Rapids past Queenston to Lake Ontario",
            thin(full[j:], 10),
            "the lines named 'Niagara River'",
        )
    )
    json.dump(out, open(D + "work/reaches.json", "w"), ensure_ascii=False)
    for r in out:
        print(r["id"], r["bbox"], len(r["points"]))
    # The upper Niagara into the river tables, once. work/extra.json holds its cited row for
    # rivers_extra.json and work/reaches.json those of surveyed_reaches.json.
    if "--write" in sys.argv:
        line = [[round(y, 3), round(x, 3)] for x, y in full[: j + 1]]
        k = math.cos(math.radians(43))
        S = LineString([(x * k, y) for y, x in line]).simplify(0.002)
        pts = [[round(y, 3), round(x / k, 3)] for x, y in S.coords]
        pts[-1] = [round(full[j][1], 3), round(full[j][0], 3)]
        E = dict(
            name="Niagara above the falls",
            scalerank=3,
            mouth=[43.106, -79.066],
            source="OpenStreetMap contributors (ODbL), via Overture Maps Foundation release 2026-12-16.0, theme base, type water: the lines named 'Niagara River', by the Chippawa Channel and the Horseshoe Falls, from 42.953 N down; above that drawn by hand from Lake Erie's outlet through the middles of the Peace Bridge (42.907 N, 78.906 W) and the International Railway Bridge (42.930 N, 78.909 W). Simplified to 0.002 degrees, points rounded to 0.001 degrees.",
            note="Owner, 2026-12-29: 'build all 7 of the big water falls'. Natural Earth's 1:10m Niagara starts at the Whirlpool Rapids, below the falls, so the river left Lake Erie 10 km west of its channel.",
            points=pts,
        )
        row = json.dumps(
            dict(name=E["name"], scalerank=3, points=pts), ensure_ascii=False, separators=(",", ":")
        )
        for f in ("rivers_today.json", "rivers_hybrid.json"):
            t = open(R + f, encoding="utf-8").read().split("\n")
            i = [n for n, l in enumerate(t) if l.startswith('{"name":"Little Colorado"')][0]
            last = not t[i].endswith(",")
            if last:
                t[i] += ","
                t.insert(i + 1, row)
            else:
                t.insert(i + 1, row + ",")
            open(R + f, "w", encoding="utf-8").write("\n".join(t))
        json.dump(E, open(D + "work/extra.json", "w"), ensure_ascii=False)
