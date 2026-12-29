from yosemite import *
from timefly_bake.log import traced


@traced
def angel():
    p = Patch("angel")
    raw = p.dem()
    h = raw.copy()
    F = p.feats()
    w = Water(p)
    q = [g for g, a in F if a.get("name") == "Quebrada Gauya" and g.geom_type == "LineString"]
    pts = [c[:2] for g in q for c in g.coords]
    lip = (-446.0, 12.0)
    foot = (-408.0, 12.0)
    near = np.clip(1 - (np.abs(p.V - 12) - 250) / 200, 0, 1)
    near = near * near * (3 - 2 * near)
    # The radar survey smears the wall over 250 m. The measured plunge is 807 m: the rim stands at the lip and the wall falls sheer to a cut at its foot.
    west = nd.map_coordinates(
        raw, [(p.V - p.v[0]) / p.st, (p.U - 75 - p.u[0]) / p.st], order=1, mode="nearest"
    )
    r = raw >= 1440
    h[r] = (h + (np.maximum(h, west) - h) * near)[r]
    low = [foot] + [c for c in pts if c[0] > -300 and c[0] < 1480]
    low = [c for c in low if abs(c[1]) < 1480]
    L = sg.LineString(low)
    n = int(L.length / 6) + 1
    P = np.array([L.interpolate(i * 6.0).coords[0][:2] for i in range(n)])
    g = nd.map_coordinates(
        nd.gaussian_filter(raw, 1.0),
        [(P[:, 1] - p.v[0]) / p.st, (P[:, 0] - p.u[0]) / p.st],
        order=1,
        mode="nearest",
    )
    s = np.arange(n) * 6.0
    lv = np.minimum.accumulate(np.minimum(g, np.where(s < 900, 690 - s * 0.055, 1e9)))
    from scipy.spatial import cKDTree

    d, i = cKDTree(P).query(np.column_stack([p.U.ravel(), p.V.ravel()]))
    d = d.reshape(p.U.shape)
    i = i.reshape(p.U.shape)
    e = (raw < 1440) & (p.U > -660)
    cap = lv[i] + 1.5 + 0.32 * d + 0.0011 * d * d
    h[e] = np.minimum(h, cap)[e]
    top = [c for c in pts if c[0] < -430 and c[0] > -1480] + [lip]
    Pt, lt = walk(p, h, top)
    lt = np.maximum(np.minimum(lt, 1476.0 + (len(lt) - 1 - np.arange(len(lt))) * 4 * 0.03), 1476.0)
    print("lip", lt[-1], "foot", lv[0], "drop", lt[-1] - lv[0], "end", lv[-1])
    m = stream(p, h, w, Pt, lt, 9, 1.0)
    lo = stream(p, h, w, P, lv, 9, 1.0)
    pl = np.hypot(p.U - foot[0] - 6, p.V - 12) < 34
    w.lvl[pl] = lv[0]
    w.wet |= pl
    h[pl] = lv[0] - 2.0
    w.fu[pl] = 5
    w.fv[pl] = 0
    banks(p, h, w, rise=0.6, cliff=12.0)
    return (
        p,
        h,
        w,
        [
            jet(
                p,
                h,
                w,
                -442,
                6,
                1,
                0,
                25,
                lt[-1] + 0.1,
                v0=2.6,
                far=70,
                spread_=0.25,
                stop=lv[0],
                cols=9,
            )
        ],
    )


if __name__ == "__main__":
    p, h, w, cs = angel()
    for c in cs:
        print([(round(float(a)), round(float(b))) for a, b in c[len(c) // 2][4]][::4])
    view(p, h, w, cs, "a1", None, 50)
    view(p, h, w, cs, "a1z", (-600, 500, -500, 500), 50)
