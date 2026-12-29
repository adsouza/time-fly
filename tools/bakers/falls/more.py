"""The falls of falls.json: each built the same way from its row, its survey and its mapped river.

The river's mapped line is followed through the brink. The ground along it gives the levels above and below,
the published drop the height of the fall, and the cliff the survey blurs is stood up again at the brink."""

import json
from pathlib import Path

from streams import *
from upstream import glo
from sheet import view
from scipy.spatial import cKDTree
from timefly_bake.log import traced

ALONG = 4.0  # the step (m) along a course
SHARE = 0.35
ROWS = json.loads((Path(__file__).parent / "falls.json").read_text(encoding="utf-8"))


@traced
def follow(lines, at, onward):
    """The mapped course from the vertex nearest `at`, down its river (`onward`) or up it."""
    ls = [np.array(g.coords)[:, :2] for g in lines]
    ls = ls if onward else [l[::-1] for l in ls]
    k, i = min(
        ((k, int(np.argmin(np.hypot(*(l - at).T)))) for k, l in enumerate(ls)),
        key=lambda c: np.hypot(*(ls[c[0]][c[1]] - at)),
    )
    out, used = [ls[k][i:]], {k}
    while True:
        end = out[-1][-1]
        more = []
        for k, l in enumerate(ls):
            d = np.hypot(*(l - end).T)
            j = int(np.argmin(d))
            if k not in used and d[j] < 3 and j < len(l) - 1:
                more.append((np.hypot(*np.diff(l[j:], axis=0).T).sum(), k, j))
        if not more:
            return np.vstack(out)
        _, k, j = max(more)
        used.add(k)
        out.append(ls[k][j:])


@traced
def along(points):
    d = np.r_[0, np.cumsum(np.hypot(*np.diff(points, axis=0).T))]
    keep = np.r_[True, np.diff(d) > 0]
    d, points = d[keep], points[keep]
    t = np.arange(0, d[-1], ALONG)
    return np.column_stack([np.interp(t, d, points[:, k]) for k in (0, 1)])


@traced
def course(p, row, water):
    lines = [
        g
        for g, q in water
        if g.geom_type == "LineString" and q["class"] in ("river", "stream", "canal")
    ]
    if "course" in row:
        P = np.column_stack(p.uv([c[1] for c in row["course"]], [c[0] for c in row["course"]]))
    else:
        at = np.array(p.uv(row["leaps"][0]["lon"], row["leaps"][0]["lat"]))
        P = np.vstack([follow(lines, at, False)[::-1], follow(lines, at, True)[1:]])
    P = along(P)
    inside = (abs(P[:, 0]) < p.hu - 1) & (abs(P[:, 1]) < p.hv - 1)
    mid = int(np.argmin(np.hypot(P[:, 0], P[:, 1])))
    a = b = mid
    while a > 0 and inside[a - 1]:
        a -= 1
    while b < len(P) - 1 and inside[b + 1]:
        b += 1
    P = P[a : b + 1]
    return nd.gaussian_filter1d(P, 2.0, axis=0, mode="nearest")


@traced
def sample(p, a, P, order=1):
    return nd.map_coordinates(
        a,
        [(P[:, 1] - p.v[0]) / p.st, (P[:, 0] - p.u[0]) / p.st],
        order=order,
        mode="nearest",
    )


@traced
def survey(p, row):
    """The ground, in heights over the sea, the same with its blurred cliffs steepened, and the ground whose
    rivers lie flat (the radar survey's: a fine one is noise over water)."""
    coarse = glo(p)
    if row["ground"] == "glo30":
        return coarse, shock(coarse, p.st, 12), coarse
    raw = p.dem()
    raw = np.where(np.isfinite(raw), raw, coarse)
    if row["ground"] == "arcticdem":  # over the ellipsoid
        raw = raw - np.median(raw - coarse)
        return raw, nd.gaussian_filter(raw, 0.7), coarse if row["width"] > 25 else raw
    return raw, shock(raw, p.st, 6), raw


@traced
def leaps(p, row, P, q):
    """Where along the course each leap leaves its lip, and the level there. A lip stands where the blurred cliff
    has come down SHARE of the drop, so that more of the wall is cut in than built out."""
    out = []
    n = len(q)
    cap = np.inf
    for leap in row["leaps"]:
        at = np.array(p.uv(leap["lon"], leap["lat"]))
        i = int(np.argmin(np.hypot(*(P - at).T)))
        a, b = int(max(i - 160 / ALONG, 0)), int(max(i - 40 / ALONG, 1))
        high = min(float(leap.get("lip", np.min(q[a:b]))), cap - 0.5)
        first = out[-1]["i"] + 8 if out else 0
        if not leap.get("exact"):
            a = max(int(i - 140 / ALONG), first)
            under = np.nonzero(q[a : i + int(260 / ALONG)] < high - SHARE * leap["drop"])[0]
            if len(under):
                i = a + int(under[0])
        i = int(np.clip(i, first + 1, n - 10))
        cap = high - leap["drop"]
        out.append(dict(leap, i=i, high=high, low=cap))
    return out


@traced
def levels(L, q):
    """The river's level along its course: only ever down, by the published drop at each leap."""
    lv = np.empty(len(q))
    a, cap = 0, np.inf
    for k, leap in enumerate(L):
        i = max(leap["i"], a + 1)
        g = np.minimum.accumulate(np.minimum(q[a:i], cap))
        lv[a:i] = np.maximum(g, leap["high"])
        lv[a:i] = np.minimum.accumulate(lv[a:i])
        cap = leap["low"]
        a = i
    lv[a:] = np.minimum.accumulate(np.minimum(q[a:], cap))
    for x, y in zip([0] + [l["i"] for l in L], [l["i"] for l in L] + [len(q)]):
        if y - x > 8:
            ends = lv[x], lv[y - 1]
            lv[x:y] = np.clip(nd.gaussian_filter1d(lv[x:y], 6, mode="nearest"), ends[1], ends[0])
    return lv


@traced
def stand(p, h, leap, at, reach):
    """The cliff round a lip: level ground to its edge, a wall, and scree at its foot."""
    d = np.hypot(p.U - at[0], p.V - at[1])
    w = np.clip(2 - d / reach, 0, 1)
    w = w * w * (3 - 2 * w)
    t = (h - leap["low"]) / leap["drop"]
    to = np.where(
        t > 1 - SHARE,
        np.maximum(h, leap["high"] + 0.5),
        np.minimum(h, leap["low"] + 1.0 + leap.get("scree", 0.55) * d),
    )
    m = (t > -0.2) & (t < 1.0)
    h[m] = (h + (to - h) * w)[m]


@traced
def gorge(p, h, P, lv, a, b, half):
    """The valley from the foot of a leap on, where the survey fills a narrow gorge with its walls' heights: a
    floor of scree `half` wide each side, whose head curves round the falls."""
    start = min(a + int(half / ALONG), b - 2)
    d, i = cKDTree(P[start:b]).query(np.column_stack([p.U.ravel(), p.V.ravel()]))
    d, i = d.reshape(h.shape), i.reshape(h.shape) + start
    m = d < half
    h[m] = np.minimum(h, lv[i] + 1.5 + 0.5 * d)[m]


@traced
def shoulders(p, h, w, top, run, drop):
    """The river's nodes at a brink past the ends of its sheets, made rock: else strips of the river hang there."""
    at = np.array([c[:4] for r in run for c in r])
    last = np.array([k in (0, len(r) - 1) for r in run for k in range(len(r))])
    y, x = np.nonzero(top & (nd.minimum_filter(h, 5) < w.lvl - 0.45 * drop))
    if not len(at) or not len(x):
        return
    far, k = cKDTree(at[:, :2]).query(np.column_stack([x, y]))
    aside = (x - at[k, 0]) * at[k, 3] - (y - at[k, 1]) * at[k, 2]
    past = (last[k] & (abs(aside) > 0.7)) | (far > 2.8)
    y, x = y[past], x[past]
    w.wet[y, x] = False
    h[y, x] = w.lvl[y, x] + 1.0
    w.fu[y, x] = w.fv[y, x] = 0


@traced
def settle(h, w):
    """Dry nodes beside a low pool take its level. Levels are blended between nodes, so rock that kept a higher
    one would show a wedge of water leaning on it."""
    low = nd.minimum_filter(np.where(w.wet, w.lvl, np.inf), 3)
    m = ~w.wet & np.isfinite(low)
    h[m] = np.maximum(h, low + 0.4)[m]
    w.lvl[m] = low[m]


@traced
def seat(p, h, w, run):
    """A sheet's foot set into what it lands on, and its sides into the rock beside it."""
    S = surf(h, w)
    for x, y, nx, ny, prof in run:
        s, foot = prof[-1]
        prof.append((s + 0.5, foot))
        t = np.array([q[0] for q in prof]) / p.st
        ground = nd.map_coordinates(S, [y + ny * t, x + nx * t], order=1, mode="nearest") - 0.4
        prof[2:] = [(q[0], max(q[1], float(g))) for q, g in zip(prof[2:], ground[2:])]
        prof[-1] = prof[-1][0], float(ground[-1])
    a, b = np.array(run[0][:2]), np.array(run[-1][:2])
    way = (b - a) / (np.hypot(*(b - a)) + 1e-9) * 0.6
    ends = [(*(a - way), *run[0][2:]), (*(b + way), *run[-1][2:])]
    return [ends[0], *run, ends[1]]


@traced
def build(row):
    """One row's survey: (patch, ground, water, curtains)."""
    first = row["leaps"][0]
    hu, hv = row["half"]
    centre = row.get("centre", [first["lat"], first["lon"]])
    p = Patch(row["id"], (*centre, 0, hu, hv, row["step"]))
    p.k = row["id"]
    p.cliff = min(p.cliff, 0.5 * min(leap["drop"] for leap in row["leaps"]))
    raw, h, still = survey(p, row)
    F = p.feats()
    w = Water(p)
    P = course(p, row, F)
    r = row["width"] / 2
    lowest = nd.minimum_filter(still, max(3, int(min(r, 40) / p.st) | 1))
    q = sample(p, lowest, P)
    L = leaps(p, row, P, q)
    lv = levels(L, q)
    cuts = np.array([l["i"] for l in L])
    n = len(P)

    d, i = cKDTree(P).query(np.column_stack([p.U.ravel(), p.V.ravel()]))
    d, i = d.reshape(h.shape), i.reshape(h.shape)
    wide = [
        g
        for g, a in F
        if a["class"] in ("river", "water", "stream", "canal", "lake")
        and "olygon" in g.geom_type
        and g.area > 2000
    ]
    own = d <= max(min(r, row.get("least", 14.0)), 0.8 * p.st)
    mapped = p.mask(wide) if row.get("mapped", True) else np.zeros_like(own)
    if row.get("flat"):  # the radar survey levels its water: the river the map leaves out
        mapped |= isles(np.hypot(*np.gradient(nd.gaussian_filter(raw, 1.0), p.st)) < 0.001, 60)
    mapped = isles(nd.binary_closing(np.pad(mapped, 4, "edge"), disc(1))[4:-4, 4:-4], 12)
    names = measure.label(mapped | own, connectivity=1)
    river = np.isin(names, np.unique(names[own])) & (names > 0)
    river &= d < row.get("reach", 1e9)
    aside = mapped & ~river

    part = np.searchsorted(cuts, i, side="right")
    for k, l in enumerate(L):
        at = P[l["i"]]
        reach = l.get("reach", max(120.0, 0.9 * row["width"]))
        stand(p, h, l, at, reach)
        if row["width"] >= 25 and not l.get("exact"):
            near = (np.hypot(p.U - at[0], p.V - at[1]) < 2 * reach) & (abs(part - k - 0.5) < 1)
            over = nd.gaussian_filter(h, 1.5) > l["low"] + (1 - SHARE) * l["drop"]
            over = isles(over, 200)
            part = np.where(near, np.where(over, k, k + 1), part)
        if row["ground"] == "glo30" and row["width"] < 60:
            gorge(p, h, P, lv, l["i"], int(np.r_[cuts, n][k + 1]), min(max(0.3 * l["drop"], 40.0), 120.0))
    for name, k in (("above", 0), ("below", 1)):
        if name in row:
            ring = np.column_stack(p.uv([c[1] for c in row[name]], [c[0] for c in row[name]]))
            m = p.mask([sg.Polygon(ring)])
            part = np.where(m, k, part)
            river |= m
    masks = []
    for k in range(len(L) + 1):
        m = river & (part == k)
        a, b = np.r_[0, cuts][k], np.r_[cuts, n][k]
        seed = own & (part == k) & (i >= a) & (i < b)
        c = measure.label(m, connectivity=1)
        masks.append(np.isin(c, np.unique(c[seed])) & (c > 0))
    level = np.full(h.shape, np.nan)
    T = np.gradient(nd.gaussian_filter1d(P, 4, axis=0, mode="nearest"), axis=0)
    T /= np.hypot(*T.T)[:, None] + 1e-9
    slope = np.abs(np.gradient(lv)) / ALONG
    slope[np.clip(np.r_[cuts, cuts - 1], 0, n - 1)] = 0
    speed = np.clip(1.5 + 60 * nd.gaussian_filter1d(slope, 5), 1.5, 6.5)
    for l in L:
        away = (l["i"] - np.arange(n)) * ALONG
        speed = np.maximum(speed, np.where(abs(away) < 200, 5.5 - abs(away) / 60, 0))
    for k, m in enumerate(masks):
        a, b = np.r_[0, cuts][k], np.r_[cuts, n][k] - 1
        j = np.clip(i, a, max(a, b))
        s = lv[j]
        if k < len(L) and row["width"] >= 25:  # its brink is level, wherever its course runs
            s = np.minimum(s, L[k]["high"] + 0.05 * p.st * nd.distance_transform_edt(~masks[k + 1]))
        if k and row["width"] >= 25:
            s = np.maximum(s, L[k - 1]["low"] - 0.05 * p.st * nd.distance_transform_edt(~masks[k - 1]))
        s = np.where(m, msmooth(np.where(m, s, 0), m, 2.0 if r > 12 else 0.7), 0)
        level[m] = s[m]
        flow = T[j, 0], T[j, 1]
        if row["width"] >= 25:
            flow = tuple(msmooth(np.where(m, f, 0), m, 3.0) for f in flow)
            flow = tuple(np.nan_to_num(f) for f in flow)
        deep = row.get("deep", 0.6 if row["width"] < 25 else 3.0)
        if k < len(L):  # shallow over the brink, or the water's cut edge shows past the sheet
            at = P[L[k]["i"]]
            brink = nd.binary_dilation(masks[k + 1], disc(3)) | (np.hypot(p.U - at[0], p.V - at[1]) < 3 * p.st)
            deep = np.where(brink, 0.4, deep)
            h[m & brink] = np.maximum(h, s - 0.4)[m & brink]
        pool(p, h, w, m, np.where(m, s, 0), deep, 0.06, speed[j], flow)
    if aside.any():
        s = np.nan_to_num(msmooth(nd.minimum_filter(raw, 3), aside, 3))
        pool(p, h, w, aside, s, 2.0, 0.06, 3.0, (T[i, 0], T[i, 1]))
    made = []
    throws = []
    for k, l in enumerate(L):
        out = P[min(l["i"] + 9, n - 1)] - P[max(l["i"] - 3, 0)]
        out = out / (np.hypot(*out) + 1e-9)
        if "toward" in l:
            a = math.radians(l["toward"])
            out = np.array([math.sin(a), -math.cos(a)])
        throws.append(out)
        if row["width"] < 25:
            # the pool that the jet strikes
            far = 3.0 * math.sqrt(2 * l["drop"] / G)
            at = P[l["i"]] + out * min(far, 28.0)
            m = np.hypot(p.U - at[0], p.V - at[1]) < max(1.6 * p.st, 0.8 * row["width"] + 4)
            m &= ~masks[k]
            pool(p, h, w, m, np.full(h.shape, l["low"]), 1.5, 0.1, 5.0, tuple(np.full(h.shape, o) for o in out))
    banks(p, h, w, rise=0.6, cliff=min(6.0, 0.4 * min(l["drop"] for l in L)))
    for k, l in enumerate(L):
        at = P[l["i"]]
        if row["width"] < 25:
            a = at - throws[k] * 2
            sheets = [
                jet(p, h, w, *a, *throws[k], l.get("width", row["width"]), l["high"] + 0.1, v0=3.0,
                    far=70, spread_=0.12, stop=l["low"], cols=max(4, int(row["width"] / 2.5)))
            ]
        else:
            reach = l.get("reach", max(120.0, 0.9 * row["width"]))
            near = np.hypot(p.U - at[0], p.V - at[1]) < 2.2 * reach
            sheets = falling(p, h, w, masks[k], mindrop=max(0.45 * l["drop"], 2.0), where=near,
                             every=0.5 if row["width"] < 60 else 1, far=60 if l["drop"] > 15 else 24)
        shoulders(p, h, w, masks[k], sheets, l["drop"])
        made.append(sheets)
    settle(h, w)
    cs = [seat(p, h, w, run) for sheets in made for run in sheets]
    return p, h, w, cs, L


if __name__ == "__main__":
    for row in ROWS:
        if len(sys.argv) > 1 and row["id"] not in sys.argv[1:]:
            continue
        try:
            p, h, w, cs, L = build(row)
        except Exception as x:
            import traceback

            print(row["id"], "FAILED", traceback.format_exc()[-600:])
            continue
        got = [round(max(c[4][0][1] - c[4][-1][1] for c in r)) for r in cs]
        print(row["id"], h.shape, [(l["i"], round(l["high"]), round(l["low"])) for l in L],
              "sheets", [len(c) for c in cs], got, flush=True)
        R = max(250, 2.5 * row["width"], 1.2 * max(l["drop"] for l in L))
        view(p, h, w, cs, "m-" + row["id"], None, 25)
        view(p, h, w, cs, "mz-" + row["id"], (-R, R, -R, R), max(2, int(row["leaps"][0]["drop"] / 8)))
