"""Niagara: three patches, and the brink at every date."""

from niagara_axis import *
from niagara_today import niagara
from streams import course_level, toward, geo, isles, edge_seed
from sheet import view
from timefly_bake.log import traced

# The brink's way down the gorge from today's crest (km) by age (thousands of calendar years). From
# Tinkler et al. 1994 (Quaternary Research 42:20-29, doi:10.1006/qres.1994.1050): the falls crept round
# the Niagara Glen from 10,500 to 5,500 radiocarbon years ago (12.4 to 6.3 calendar), while the upper
# lakes drained elsewhere, cut into the Whirlpool's buried gorge about 4,500 (5.2), and have gone back at
# about the rate of the first surveys since: 1 m a year. The places are read off the map, to a few
# hundred metres; the last three centuries follow that rate, slowing to nothing as hydropower took the
# water (from 1905).
KA = [
    (0, 0),
    (0.055, 0.004),
    (0.12, 0.03),
    (0.169, 0.075),
    (0.206, 0.115),
    (0.25, 0.16),
    (0.298, 0.21),
    (0.371, 0.29),
    (0.426, 0.345),
    (0.576, 0.5),
    (0.676, 0.61),
    (0.826, 0.77),
    (1.0, 1.0),
    (4.2, 3.7),
    (5.2, 5.0),
    (6.3, 5.6),
    (12.4, 7.5),
]


@traced
def brink(age):
    return 1000 * np.interp(age / 1000, [a for a, _ in KA], [b for _, b in KA])


@traced
def river_level(S, s):
    """The river's level (m) at s above a brink at S: it keeps to the rims of its day, so it changes only where they do."""
    if S < 700:
        return np.interp(S, [0, 300, 700], [151.5, 154, 156.0]) + 0.0006 * np.clip(S - s, 0, None)
    if S < 1400:
        return 157.0 + 0.0006 * np.clip(1400 - s, 0, None)
    if S < 2200:
        return 160.5 + 0.0006 * np.clip(2200 - s, 0, None)
    return 163.6 - 0.0002 * s


@traced
def lower_today(k):
    p = Patch(k)
    h = p.dem()
    s, y = along(p)
    g = (h < 140) & (y < 450)
    L = measure.label(g)
    g = L == np.bincount(L[g]).argmax()
    # canals, reservoirs and quarries off the gorge are later than the river: closed over
    far = nd.distance_transform_edt(~g) * p.st > 90
    n = int(420 / p.st) | 1
    c = nd.grey_closing(nd.gaussian_filter(h, 1), size=(n, n))
    hole = far & (c - h > 5) & (s < 10300)
    hole = nd.binary_dilation(hole, disc(2)) & far
    h = np.where(hole, nd.gaussian_filter(np.where(hole, c - 1, h), 3), h)
    riv = p.mask(
        [
            g_
            for g_, q in p.feats()
            if q["class"] == "river" and "olygon" in g_.geom_type and g_.area > 2e4
        ]
    )
    low = isles(riv & (h < 112) & (y < 500), 40)
    w = Water(p)
    raw = p.dem()
    LL = course_level(13000 - s, raw, low, q=30)
    LL = np.where(low, msmooth(np.where(low, LL, 0), low, 2), 0)
    t = toward(p, np.where(low, 14000 - s, np.nan), low, 3)
    rapid = np.interp(
        s,
        [3200, 3500, 4900, 5100, 5500, 5900, 6800, 7300, 9000],
        [1.8, 5.5, 6.0, 3.0, 2.2, 3.0, 3.5, 2.2, 1.6],
    )
    pool(p, h, w, low, LL, 12.0, 0.3, rapid, t)
    banks(p, h, w)
    return p, h, w, np.zeros_like(low)


@traced
def prepare():
    out = []
    for k in ("niagara", "niagara-gorge", "niagara-lower"):
        p, h, w, up = niagara() if k == "niagara" else lower_today(k)
        s, y = along(p)
        g = (h < 149) & (y < 520) & ~up
        L = measure.label(g)
        g = L == np.bincount(L[g]).argmax()
        horse = up & (p.U < -1500) & (p.V > -520) if k == "niagara" else up
        dl = nd.distance_transform_edt(~horse) * p.st if horse.any() else s
        a = np.clip((s - 120) / 250, 0, 1)
        sn = dl * (1 - a) + (s - np.minimum(y, 260) ** 2 / 260.0) * a
        out.append(
            dict(k=k, p=p, h=h, w=w, up=up, s=s, y=y, g=nd.binary_dilation(g, disc(1)), sn=sn)
        )
    return out


@traced
def phase(o, S):
    p = o["p"]
    w = Water(p)
    w.lvl, w.wet, w.fu, w.fv = [x.copy() for x in (o["w"].lvl, o["w"].wet, o["w"].fu, o["w"].fv)]
    if S <= 0:
        return o["h"].copy(), w, o["up"]
    s, g, up0, sn = o["s"], o["g"], o["up"], o["sn"]
    h = o["h"].copy()
    L = river_level(S, s)
    fill = g & (sn < S) & (s > -400)
    if not fill.any() and S > s.max() + 500 and not up0.any():
        pass
    lv = np.where(up0, np.fmax(o["w"].lvl, L), L)
    base = fill | up0
    near = nd.distance_transform_edt(~base) * p.st if base.any() else np.full_like(h, 1e9)
    cand = base | ((h < lv - 0.3) & (near < 420) & (s < S - 30) & ~(g & ~fill) & (o["y"] < 900))
    lab = measure.label(cand, connectivity=1)
    keep = np.unique(lab[base])
    keep = keep[keep > 0]
    C = np.isin(lab, keep) if base.any() else base
    C = isles(C, 12) if C.any() else C
    dd = np.clip(S - s, 0, None)
    a = 0.5 + 0 * h
    lv = np.where(C, msmooth(np.where(C, lv, 0), C, 2.0), 0) if C.any() else lv
    if C.any():
        h[fill] = (lv - 3.0)[fill]
        f = toward(p, np.where(C, 14000 - s, np.nan), C, 5)
        t0 = (np.nan_to_num(o["w"].fu), np.nan_to_num(o["w"].fv))
        n0 = np.hypot(*t0)
        k = nd.gaussian_filter((~up0).astype(float), 3)
        fl = (f[0] * k + (1 - k) * t0[0] / (n0 + 1e-9), f[1] * k + (1 - k) * t0[1] / (n0 + 1e-9))
        amer = (p.V < -560) & (p.U < -600)
        calm = np.where(amer, np.clip((S - 650) / 200, 0, 1), np.clip(S / 700, 0, 1))
        near_lip = np.clip(5.5 - np.clip(S - sn, 0, None) / 60, 1.5, 5.5)
        sp = np.where(
            up0,
            np.maximum(
                n0 * (1 - calm) + np.minimum(n0, 1.8) * calm, np.where(o["y"] < 330, near_lip, 0)
            ),
            near_lip,
        )
        w2 = Water(p)
        keepw = o["w"].wet & ~up0 & ~nd.binary_dilation(C, disc(1))
        for n in ("lvl", "fu", "fv"):
            getattr(w2, n)[keepw] = getattr(w, n)[keepw]
        w2.wet = keepw.copy()
        pool(p, h, w2, C, lv, 3.0, 0.05, sp, fl)
        banks(p, h, w2)
        w = w2
    return h, w, C


if __name__ == "__main__":
    import sys, time

    t = time.time()
    O = prepare()
    print("prep", round(time.time() - t))
    for S in [float(x) for x in sys.argv[1:]]:
        for o in O:
            h, w, top = phase(o, S)
            cs = curtains(o["p"], h, w, top, mindrop=25) if top.any() else []
            print(S, o["k"], [len(c) for c in cs], round(time.time() - t))
            view(o["p"], h, w, cs, f"N{int(S)}-{o['k']}")
