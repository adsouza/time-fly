"""Surveyed reaches through the falls of falls.json, where the game's own river passes them: written into
data/hydrology/surveyed_reaches.json, after the others."""

import json, math, sys

import numpy as np
from shapely.geometry import LineString

from more import ROWS, follow, along
from frame import Patch
from reaches import R, thin
from timefly_bake.log import traced

NEAR_KM = 4.0


@traced
def tables():
    for name in ("rivers_hybrid", "rivers_today"):
        yield [np.array(r["points"], float) for r in json.load(open(R + name + ".json", encoding="utf-8"))["rivers"]]


@traced
def off(line, p, at):
    """How far (m) each of a course's points lies from a mapped river, and how far down that river its nearest place is."""
    u, v = p.uv(line[:, 1], line[:, 0])
    a = np.column_stack([u, v])
    s = np.r_[0, np.cumsum(np.hypot(*np.diff(a, axis=0).T))]
    A, B = a[:-1], a[1:]
    ab = B - A
    t = np.clip(((at[:, None] - A) * ab).sum(2) / ((ab**2).sum(1) + 1e-9), 0, 1)
    d = np.hypot(*np.moveaxis(A + t[..., None] * ab - at[:, None], 2, 0))
    k = d.argmin(1)
    i = np.arange(len(at))
    return d[i, k], s[k] + t[i, k] * np.hypot(*ab[k].T)


@traced
def mapped(row, p):
    """The mapped lines a falls' river may follow: only those called `river`, where a side stream runs further, with
    one drawn through `head` to their start, where a lake above the falls has no line."""
    lines = [g for g, q in p.feats() if g.geom_type == "LineString" and q["class"] in ("river", "stream")
             and row.get("river", q["name"]) == q["name"]]
    if "head" in row:
        at = np.column_stack(p.uv(*np.array(row["head"])[:, ::-1].T))
        ends = [np.array(g.coords)[0, :2] for g in lines]
        lines.append(LineString([*at, min(ends, key=lambda e: np.hypot(*(e - at[-1])))]))
    return lines


@traced
def reach(row, T):
    first = row["leaps"][0]
    p = Patch(row["id"], (first["lat"], first["lon"], 0, 1000, 1000, 10))
    p.k = row["id"]
    if "course" in row:
        P = np.column_stack(p.uv([c[1] for c in row["course"]], [c[0] for c in row["course"]]))
        P = along(P)
    else:
        lines = mapped(row, p)
        P = along(np.vstack([follow(lines, np.zeros(2), False)[::-1], follow(lines, np.zeros(2), True)[1:]]))
    P = P[::10]
    s = np.arange(len(P)) * 40.0
    lip = int(np.argmin(np.hypot(*P.T)))
    hu, hv = row["half"]
    centre = row.get("centre", [first["lat"], first["lon"]])
    cu, cv = p.uv(centre[1], centre[0])
    past = np.maximum(abs(P[:, 0] - cu) - hu, abs(P[:, 1] - cv) - hv) > 300
    up = max((i for i in range(lip) if past[i]), default=-1)
    dn = min((i for i in range(lip, len(P)) if past[i]), default=len(P))
    splice = row.get("splice", 0)
    best = {}
    k = math.cos(math.radians(first["lat"]))
    for t, rivers in enumerate(T):
        for r in rivers:
            near = np.hypot((r[:, 0] - first["lat"]) * 111, (r[:, 1] - first["lon"]) * 111 * k)
            if near.min() > 40:
                continue
            q = r[max(near.argmin() - 40, 0) : near.argmin() + 41]
            if len(q) < 2:
                continue
            d, down = off(q, p, P)
            ok = d < (splice - 200 if splice else 2000)
            a = [i for i in range(up, max(lip - 400, -1), -1) if ok[i]]
            b = [i for i in range(dn, min(lip + 400, len(P))) if ok[i]]
            if not a or not b:
                continue
            i, j = min(a, key=lambda i: d[i] + 0.05 * (s[lip] - s[i])), min(b, key=lambda i: d[i] + 0.05 * (s[i] - s[lip]))
            if down[i] < down[j]:
                c = (d[i] + d[j], i, j)
                best[t] = min(best.get(t, c), c)
    if not best:
        return None, "no river passes"
    i, j = min(c[1] for c in best.values()), max(c[2] for c in best.values())
    pts = thin([p.inv.transform(x, -z) for x, z in P[i : j + 1]], 10)
    la, lo = zip(*pts)
    why = "drawn by hand on the radar survey's flat water" if "course" in row else "the river's line through the falls"
    more = {"splice_reach_m": splice} if splice else {}
    return dict(
        id="falls-" + row["id"], name="The river at " + row["name"], bbox=[min(lo), min(la), max(lo), max(la)],
        source=("Copernicus DEM GLO-30: " if "course" in row else
                "OpenStreetMap contributors (ODbL), via Overture Maps Foundation release 2026-12-16.0, theme base, type water: ")
        + why + "; simplified to 10 m and rounded to 0.00001 degrees",
        points=pts,
        **more,
    ), {t: (round(c[0]), round(s[lip] - s[c[1]]), round(s[c[2]] - s[lip])) for t, c in best.items()}


@traced
def written(r):
    """One reach as the table spells it, a point to a line."""
    say = lambda x: json.dumps(x, ensure_ascii=False)
    out = [f'      "{k}": {say(r[k])},' for k in ("id", "name", "bbox", "source")]
    if "splice_reach_m" in r:
        out.append(f'      "splice_reach_m": {r["splice_reach_m"]:.1f},')
    points = ",\n".join(f"        [{a:.5f}, {b:.5f}]" for a, b in r["points"])
    return "\n".join(["    {", *out, '      "points": [', points, "      ]", "    }"])


@traced
def store(reaches):
    path = R + "surveyed_reaches.json"
    with open(path, encoding="utf-8") as f:
        s = f.read()
    end = "\n  ]\n}\n"
    assert s.endswith(end)
    mine = s.find(',\n    {\n      "id": "falls-')
    s = s[:mine] if mine > 0 else s[: -len(end)]
    s = ",\n".join([s, *map(written, reaches)]) + end
    json.loads(s)
    with open(path, "w", encoding="utf-8") as f:
        f.write(s)


if __name__ == "__main__":
    T = list(tables())
    out = []
    for row in ROWS:
        got, why = reach(row, T)
        print(row["id"], why, len(got["points"]) if got else "")
        if got:
            out.append(got)
    store(out)
