from carve import *
from sheet import view
from timefly_bake.log import traced


@traced
def niagara():
    p = Patch("niagara")
    h = p.dem()
    F = p.feats()
    riv = p.mask(
        [g for g, q in F if q["class"] == "river" and g.geom_type != "LineString" and g.area > 2e4]
    )
    fall = p.mask([g for g, q in F if q["class"] == "waterfall" and g.geom_type != "Point"])
    # the power canals' cuts and shafts are filled
    gorge = nd.binary_dilation(
        measure.label(h < 150)
        == np.bincount(measure.label(h < 150)[(p.U < -900) & (p.V < -100) & (h < 150)]).argmax(),
        disc(4),
    )
    hole = nd.binary_dilation(h < 158, disc(6)) & ~gorge & (p.V > 600)
    h[hole] = spread(h, ~hole)[hole]
    h = np.where(hole, nd.gaussian_filter(h, 3), h)
    comp = measure.label(riv)
    keep = [i for i in range(1, comp.max() + 1) if (comp == i).sum() > 400]
    riv = np.isin(comp, keep) & ~hole
    up = (riv | fall) & (h > 140)
    up = nd.binary_opening(up, disc(1))
    lo = riv & (h < 105)
    w = Water(p)
    su = msmooth(h, up, 2.5)
    su = np.where(up, su, 0)
    # upstream of the survey's seam the pool stands level
    dist = nd.distance_transform_edt(~(gorge & (h < 140))) * p.st
    rapid = np.clip(1 - (dist - 100) / 900, 0, 1)
    sp = 1.2 + 4.3 * rapid
    sp = np.maximum(sp, np.clip(7 - (dist) / 25, 0, 7))
    a = np.where(up, su, np.nan)
    base = msmooth(np.where(up, su, 0), up, 14)
    fl = downhill(
        np.where(np.isnan(base), 170, base)
        - 0.004 * np.clip(1500 - dist, 0, None)
        - 0.002 * (-p.U) * 0,
        4,
    )
    west = np.clip((dist - 900) / 900, 0, 1)
    n = np.hypot(*fl) + 1e-9
    fl = (fl[0] / n * (1 - west) - west, fl[1] / n * (1 - west) + west * (-0.12))
    pool(p, h, w, up, su, 3.0, 0.06, sp, fl)
    foot = nd.distance_transform_edt(~(up | fall)) * p.st
    ll = np.full_like(h, 98.0)
    sl = np.maximum(1.1, np.clip(6.5 - foot / 28, 0, 6))
    away = downhill(-foot, 3)
    n = np.hypot(*away) + 1e-9
    k = np.clip(1 - foot / 250, 0, 1)
    down = (0.55, -0.83)
    fl = (away[0] / n * k + down[0] * (1 - k), away[1] / n * k + down[1] * (1 - k))
    pool(p, h, w, lo, ll, 14.0, 0.35, sl, fl)
    banks(p, h, w)
    return p, h, w, up


if __name__ == "__main__":
    p, h, w, up = niagara()
    cs = curtains(p, h, w, up)
    print(len(cs), [len(c) for c in cs])
    for c in cs:
        m = c[len(c) // 2]
        print(
            round(m[0] * p.st + p.u[0]),
            round(m[1] * p.st + p.v[0]),
            [(round(a, 1), round(b, 1)) for a, b in m[4]],
        )
    view(p, h, w, cs, "n1")
    view(p, h, w, cs, "n1z", (-2300, -900, -1400, 300))
