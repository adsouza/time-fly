from streams import *
from sheet import view
from timefly_bake.log import traced


@traced
def victoria():
    p = Patch("victoria")
    raw = p.dem()
    h = shock(raw, p.st, 10)
    F = p.feats()
    w = Water(p)
    riv = p.mask([g for g, q in F if q["class"] == "river" and g.geom_type != "LineString"])
    low0 = h < 855
    L = measure.label(low0)
    gorge = L == np.bincount(L[low0]).argmax()
    up = isles(riv & ~nd.binary_dilation(gorge, disc(1)), 25) & (p.V < -250)
    up = isles(nd.binary_opening(up, disc(1)), 25)
    dev = p.mask([sg.LineString([(-890, -790), (-884, -640)]).buffer(17)]) & ~nd.binary_dilation(
        gorge, disc(1)
    )
    up |= dev  # the Devil's Cataract, through a gap at the western end
    # the first gorge is river from the falls' foot to its far wall
    low = isles(riv & gorge, 25)
    low = nd.binary_opening(low, disc(1)) & ~nd.binary_dilation(up, disc(1))
    d = geo(p, low, edge_seed(p, low, "s"))
    low &= np.isfinite(d)
    LL = course_level(np.where(low, d, np.nan), raw, low, q=15)
    s = np.clip((np.nan_to_num(d) - 3500) / 2000, 0, 1)
    LL = LL - 14 * s * s * (
        3 - 2 * s
    )  # a 30 m radar survey can't see the bottom of the first gorge: the cited drop is 108 m
    lip = up & nd.binary_dilation(gorge, disc(3))
    du = geo(p, up, lip)
    U = np.minimum(course_level(du, raw, up, q=50), 882.5 + np.nan_to_num(du) * 0.0006)
    su = msmooth(np.where(up, U, 0), up, 2)
    su = np.where(up, su, 0)
    fl = toward(p, du, up, 4)
    pool(p, h, w, up, su, 2.5, 0.05, np.clip(5.5 - np.nan_to_num(du) / 60, 1.3, 5.5), fl)
    LS = msmooth(np.where(low, LL, 0), low, 2.0)
    pool(
        p,
        h,
        w,
        low,
        np.where(low, LS, 0),
        12.0,
        0.3,
        np.where(s > 0.8, 3.2, 3.8),
        toward(p, d, low, 2),
    )
    front = nd.binary_dilation(up, disc(9)) & gorge
    talus(p, h, low, np.where(low, LS, 0), 0.35, 110, front)
    banks(p, h, w)
    return p, h, w, up


if __name__ == "__main__":
    p, h, w, up = victoria()
    cs = curtains(p, h, w, up, mindrop=25)
    print(len(cs), [len(c) for c in cs])
    for c in cs:
        m = c[len(c) // 2]
        print(
            round(m[0] * p.st + p.u[0]),
            round(m[1] * p.st + p.v[0]),
            [(round(a, 1), round(b, 1)) for a, b in m[4]],
        )
    view(p, h, w, cs, "v1")
    view(p, h, w, cs, "v1z", (-1000, 900, -1000, 0))
