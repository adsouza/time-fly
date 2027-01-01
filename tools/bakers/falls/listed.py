"""The falls of listed.json, which the game makes for itself as a region loads (timefly_core::falls::made): this
finds only where each one's brink lies on its river's mapped line, and the river's levels there.

Writes data/terrain/listed_falls.json, and each river's line through its falls into surveyed_reaches.json."""

import json, sys
from pathlib import Path

import numpy as np
import scipy.ndimage as nd

from followed import R, mapped, reach, tables, written
from frame import Patch
from more import ALONG, along, follow, sample
from reaches import thin
from upstream import glo
from timefly_bake.log import traced

LISTED = json.loads((Path(__file__).parent / "listed.json").read_text(encoding="utf-8"))
OUT = Path(__file__).resolve().parents[3] / "data" / "terrain" / "listed_falls.json"
RAPID, FALL = 0.02, 0.08  # a river steeper than these runs to its brink, or falls
ROUND_M, ROUND = 900.0, 16  # `ROUND_M` and `ROUND` in made.rs
UP_M, LEAST_M = 900.0, 1100.0  # how much of the river the game reworks...
LEAD_M = 700.0  # ...and how much more of its line it follows out of the patch (`LEAD_M` in made.rs)
GROUND_M, BESIDE_M = 40.0, 600.0  # how far apart a canyon's heights lie, and how far they go on beside the river
DOWN_M = 2500.0  # a pool lies no lower than its river does this far on


@traced
def course(row):
    """The river's line through a falls, each point ALONG from the last, with the survey's lowest ground at it."""
    la, lo = row["at"][len(row["at"]) // 2]
    p = Patch(row["id"], (la, lo, 0, 3600, 3600, 10))
    lines = mapped(row, p)
    P = along(np.vstack([follow(lines, np.zeros(2), False)[::-1], follow(lines, np.zeros(2), True)[1:]]))
    P = P[(abs(P) < 3580).all(1)]
    ground = glo(p)
    return p, P, ground, sample(p, nd.minimum_filter(ground, 5), P)


@traced
def stretch(q, i, first, last):
    """The steep stretch of the river round place i: where its rapids start and where its fall stops, over the flats
    between its steps."""
    n = int(60 / ALONG)
    slope = np.r_[(q[:-n] - q[n:]) / (n * ALONG), np.zeros(n)]
    steep = nd.binary_closing(np.pad(slope > FALL, 40), np.ones(int(150 / ALONG)))[40:-40]
    near = [k for k in range(max(first, i - 50), min(last, i + 50)) if steep[k]]
    if not near:
        return i, i
    a = b = min(near, key=lambda k: abs(k - i))
    while a > first and max(slope[a - 1] / RAPID, steep[a - 1]) >= 1:
        a -= 1
    while b < last and steep[b + 1]:
        b += 1
    return a, min(b + n, last)


@traced
def leaps(row, p, P, q):
    """Each leap's brink, its lip's level and its drop: the published one, stood on the survey's pool, or hung
    from its lip where the survey has less of a fall, no lower than the river runs further on. `lip_m` is for a
    river whose fall the survey has smoothed away."""
    at = [int(np.argmin(np.hypot(*(P - np.array(p.uv(lo, la))).T))) for la, lo in row["at"]]
    low = np.minimum.accumulate(q)
    out, cap = [], np.inf
    for k, (i, drop) in enumerate(zip(at, row["drops"])):
        first = (at[k - 1] + i) // 2 if k else max(i - 100, 0)
        last = (at[k + 1] + i) // 2 if k + 1 < len(at) else min(i + 100, len(q) - 1)
        a, b = stretch(q, i, first, last)
        lip, foot = row.get("lip_m", min(low[a], cap)), low[b]
        if lip - foot >= drop:
            lip = foot + drop
        else:
            foot = max(lip - drop, low[min(i + int(DOWN_M / ALONG), len(q) - 1)])
        i = a + int(np.argmax(low[a : b + 1] <= foot + 0.6 * (lip - foot)))
        cap = foot
        lon, lat = p.inv.transform(P[i, 0], -P[i, 1])
        print(f"  leap at {(i - at[k]) * ALONG:.0f} m of its point: {lip:.0f} to {foot:.0f}, survey {low[a]:.0f} to {low[b]:.0f}")
        out.append(dict(at=[round(lat, 5), round(lon, 5)], lip_m=round(float(lip), 1), drop_m=round(float(lip - foot), 1)))
    return out


@traced
def around(p, ground, leap):
    """The surveyed heights in a ring round the tallest leap, clockwise from north: what tells how far older ground has moved."""
    u, v = p.uv(leap["at"][1], leap["at"][0])
    a = np.arange(ROUND) * 2 * np.pi / ROUND
    ring = np.column_stack([u + ROUND_M * np.sin(a), v - ROUND_M * np.cos(a)])
    return [round(float(h)) for h in sample(p, nd.uniform_filter(ground, 19), ring)]


@traced
def country(p, ground, river):
    """Today's heights over the river's reworked line and past the patch that the game lays there."""
    P = np.array([p.uv(lo, la) for la, lo in river])
    far = np.r_[0, np.hypot(*np.diff(P, axis=0).T)].cumsum()
    P = P[(far > LEAD_M - 50) & (far < far[-1] - LEAD_M + 50)]
    (west, north), (east, south) = P.min(0) - BESIDE_M, P.max(0) + BESIDE_M
    (lon, lat), (lon2, lat2) = p.inv.transform(west, -south), p.inv.transform(east, -north)
    rows, columns = int((south - north) / GROUND_M) + 1, int((east - west) / GROUND_M) + 1
    lats, lons = np.linspace(lat, lat2, rows), np.linspace(lon, lon2, columns)
    at = np.array([p.uv(b, a) for a in lats for b in lons])
    h = sample(p, nd.uniform_filter(ground, 3), at)
    step = [round((lat2 - lat) / (rows - 1), 8), round((lon2 - lon) / (columns - 1), 8)]
    return dict(south_west=[round(lat, 5), round(lon, 5)], step_deg=step, columns=columns, heights_m=[round(float(m)) for m in h])


@traced
def line(p, P, q, L):
    """The river's line from UP_M above the first leap to where its valley has come down to the last one's pool."""
    first, last = (int(np.argmin(np.hypot(*(P - np.array(p.uv(l["at"][1], l["at"][0]))).T))) for l in (L[0], L[-1]))
    foot = L[-1]["lip_m"] - L[-1]["drop_m"]
    level = np.nonzero(np.minimum.accumulate(q)[last:] < foot + 3)[0]
    down = min(max(level[0] * ALONG + 500 if len(level) else DOWN_M, LEAST_M), DOWN_M)
    part = P[max(first - int((UP_M + LEAD_M) / ALONG), 0) : last + int((down + LEAD_M) / ALONG)]
    return thin([p.inv.transform(x, -z) for x, z in part[::3]], 8)


@traced
def listed(row):
    p, P, ground, q = course(row)
    L = leaps(row, p, P, q)
    main = max(L, key=lambda leap: leap["drop_m"])
    later = {"later": row["later"]} if "later" in row else {}  # what a dam or a power station leaves of it
    river = line(p, P, q, L)
    canyon = {"ground": country(p, ground, river)} if row.get("canyon") else {}
    return dict(
        id=row["id"], name=row["name"], to_age_years=row["to_age_years"], flow_m3s=row["flow_m3s"], width_m=row["width"], **later,
        sources=f"Height: {row['height']}. Estimated: {row['guess']}. Levels: Copernicus DEM GLO-30.",
        around_m=around(p, ground, main), leaps=L, line=river, **canyon,
    )


@traced
def store(reaches):
    """Puts the reaches in place of those of the same ids, after the rest."""
    path = R + "surveyed_reaches.json"
    text = Path(path).read_text(encoding="utf-8")
    end = "\n  ]\n}\n"
    head, *old = text[: -len(end)].split(",\n    {\n")
    mine = {f'      "id": "{r["id"]}",' for r in reaches}
    old = ["    {\n" + o for o in old if o.split("\n")[0] not in mine]
    text = ",\n".join([head, *old, *map(written, reaches)]) + end
    json.loads(text)
    Path(path).write_text(text, encoding="utf-8")


if __name__ == "__main__":
    T, out, reaches = list(tables()), [], []
    for row in LISTED:
        print(row["id"], flush=True)
        out.append(listed(row))
        if "on_reach" in row:  # another falls' reach carries the river over this one too
            continue
        at = out[-1]["leaps"][0]["at"]
        wide = dict(row, leaps=[dict(lat=at[0], lon=at[1])], half=[1500, 1500])
        got, why = reach(wide, T)
        print("  reach", why, len(got["points"]) if got else "")
        if got:
            if "joins" in row:  # a point of the bigger river's line, which the reach's own stops just short of
                got["points"].append(row["joins"])
            reaches.append(got)
    text = ",\n".join("  " + json.dumps(r, ensure_ascii=False) for r in out)
    OUT.write_text("[\n" + text + "\n]\n", encoding="utf-8")
    store(reaches)
