from streams import *
from sheet import view
from timefly_bake.log import traced


@traced
def iguazu():
    p = Patch("iguazu")
    raw = p.dem()
    F = p.feats()
    w = Water(p)
    h = shock(raw, p.st, 12)
    polys = [
        (g, q)
        for g, q in F
        if q["class"] in ("river", "water") and "olygon" in g.geom_type and g.area > 3000
    ]
    lm = p.mask([g for g, q in polys if q["class"] == "river"])
    um = p.mask([g for g, q in polys if q["class"] == "water"])
    fl_ = [g for g, q in F if q["class"] == "waterfall" and g.geom_type == "LineString"]
    fm = p.mask([g.buffer(12) for g in fl_])
    throat = (
        lm & (p.V > 330) & (p.U > 300)
    )  # the Devil's Throat: too narrow for the radar survey, which reads it full
    throat |= p.mask(
        [
            sg.Polygon(
                [
                    (330, 300),
                    (420, 300),
                    (520, 420),
                    (560, 640),
                    (560, 800),
                    (470, 740),
                    (400, 610),
                    (350, 520),
                ]
            )
        ]
    ) & (h < 163)
    g0 = (h < 150) | throat
    L = measure.label(g0)
    gorge = L == np.bincount(L[g0]).argmax()
    terr = (
        nd.binary_dilation(lm, disc(2))
        & (h >= 135)
        & (h < 164)
        & (p.U < -120)
        & (p.V > -290)
        & (p.V < 40)
    )  # San Martin's middle shelf
    terr = isles(terr | (gorge & (h > 138) & (p.U < -180) & (p.V > -270) & (p.V < 30)), 20)
    basin = gorge & ~terr
    basin |= nd.binary_erosion(throat, disc(1))
    low = isles((lm & basin) | (basin & (p.V > 150)), 25)
    low = nd.binary_opening(low, disc(1))
    up = (um | (lm & (h > 162)) | fm) & ~nd.binary_dilation(basin | terr, disc(1)) & (h > 160)
    up = isles(up, 25)
    up = isles(nd.binary_opening(up, disc(1)), 25) & ~nd.binary_dilation(basin | terr, disc(1))
    # between the mapped falls the brink is wooded rock, not water
    nearfall = nd.distance_transform_edt(~fm) * p.st
    up &= ~(nd.binary_dilation(basin | terr, disc(4)) & (nearfall > 38))
    up = isles(up, 25)
    low &= ~nd.binary_dilation(up, disc(1))
    d = geo(p, low, edge_seed(p, low, "n"))
    low &= np.isfinite(d)
    LL = course_level(np.where(low, d, np.nan), raw, low, q=20)
    LL = np.minimum(LL, 108.5 + 0.0012 * np.nan_to_num(d))
    lip = up & nd.binary_dilation(basin | terr, disc(3))
    du = geo(p, up, lip)
    up &= np.isfinite(du)
    U = course_level(np.where(up, du, np.nan), raw, up, q=50)
    U = np.maximum(U, 170)
    su = np.where(up, msmooth(np.where(up, U, 0), up, 2), 0)
    dn = np.nan_to_num(du)
    pool(p, h, w, up, su, 2.5, 0.05, np.clip(5.5 - dn / 70, 1.2, 5.5), toward(p, du, up, 4))
    LS = np.where(low, msmooth(np.where(low, LL, 0), low, 2), 0)
    pool(
        p,
        h,
        w,
        low,
        LS,
        12.0,
        0.3,
        np.where(nd.binary_dilation(throat, disc(3)), 5.5, 3.2),
        toward(p, d, low, 2),
    )
    # carve the throat's walls upright, down to a strip of talus
    talus(p, h, low, LS, 0.7, 60, basin & ~low)
    tl = nd.gaussian_filter(h, 1.0)
    w.lvl[terr] = (tl + 0.5)[terr]
    h[terr] = tl[terr]
    w.wet |= terr
    f = downhill(tl, 2)
    n = np.hypot(*f) + 1e-9
    w.fu[terr] = (f[0] / n * 6)[terr]
    w.fv[terr] = (f[1] / n * 6)[terr]
    banks(p, h, w, cliff=5.0)
    return p, h, w, up, terr, nearfall < 60


if __name__ == "__main__":
    p, h, w, up, terr, wh = iguazu()
    cs = curtains(p, h, w, up, mindrop=9, where=wh) + curtains(p, h, w, terr, mindrop=9)
    print(len(cs), [len(c) for c in cs])
    view(p, h, w, cs, "i1")
    view(p, h, w, cs, "i1z", (-700, 900, -700, 1100), 5)
