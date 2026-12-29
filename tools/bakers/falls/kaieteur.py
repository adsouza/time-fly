from streams import *
from sheet import view
from timefly_bake.log import traced


@traced
def kaieteur():
    p = Patch("kaieteur")
    raw = p.dem()
    F = p.feats()
    w = Water(p)
    h = shock(raw, p.st, 14)
    riv = p.mask(
        [
            g
            for g, q in F
            if q["class"] in ("river", "water") and "olygon" in g.geom_type and g.area > 3000
        ]
    )
    up = isles(riv & (p.V > 507) & (p.U < 300) & (p.U > -300), 25)
    up |= (abs(p.U + 70) < 57) & (p.V > 507) & (p.V < 580)
    up = nd.binary_closing(up, disc(1))
    upl = np.nanmedian(raw[up & (p.V > 800)])
    print("up", upl)
    low = riv & (p.V < 470)
    plunge = p.mask(
        [
            sg.Point(-68, 452).buffer(75),
            sg.LineString([(-60, 440), (20, 330), (50, 150)]).buffer(32),
        ]
    )
    low = isles(low | plunge, 25)
    low = isles(nd.binary_closing(low, disc(2)), 25) & (p.V < 494)
    seed = edge_seed(p, low, "e") | edge_seed(p, low, "n")
    d = geo(p, low, seed)
    low &= np.isfinite(d)
    LL = course_level(np.where(low, d, np.nan), raw, low, q=10)
    foot = upl - 226.0
    print(
        "levels",
        [
            round(float(LL[low][np.argmin(abs(d[low] - x))]))
            for x in range(0, int(np.nanmax(d[low])), 300)
        ],
        "foot",
        foot,
    )
    LL = np.minimum(LL, foot)
    LS = np.where(low, msmooth(np.where(low, LL, 0), low, 2), 0)
    # the amphitheatre behind the plunge pool stands upright: scree by the water, then the wall
    head = np.hypot(p.U + 60, p.V - 440) < 330
    h = talus(p, h, low, LS, 0.75, 150, head & (p.V < 520) & (h < upl - 8))
    # the radar survey reads the forest's crowns: beside the river the rock lies near its level
    dr = nd.distance_transform_edt(~up) * p.st
    m = (h > upl) & (~up) & (dr < 700)
    h[m] = np.minimum(h, upl + 2.5 + 0.045 * dr)[m]
    du = geo(p, up, up & (p.V < 518))
    su = np.where(up, upl + np.nan_to_num(du) * 0.0008, 0)
    pool(
        p,
        h,
        w,
        up,
        su,
        3.0,
        0.08,
        np.clip(4.5 - np.nan_to_num(du) / 60, 1.2, 4.5),
        toward(p, du, up, 3),
    )
    pool(
        p,
        h,
        w,
        low,
        LS,
        6.0,
        0.25,
        np.clip(5.5 - np.clip(p.V * -1 + 470, 0, None) / 400, 3.4, 5.5),
        toward(p, d, low, 2),
    )
    banks(p, h, w)
    return p, h, w, up


if __name__ == "__main__":
    p, h, w, up = kaieteur()
    cs = curtains(p, h, w, up, mindrop=40, v0=5.0, far=40)
    print(len(cs), [len(c) for c in cs])
    c = cs[0][len(cs[0]) // 2]
    print([(round(float(a)), round(float(b))) for a, b in c[4]])
    view(p, h, w, cs, "k1", lev=25)
    view(p, h, w, cs, "k1z", (-400, 400, -100, 700), 25)
