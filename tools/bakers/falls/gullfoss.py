from streams import *
from sheet import view
from timefly_bake.log import traced


@traced
def gullfoss():
    p = Patch("gullfoss")
    raw = p.dem(order=1) - 66.0
    raw = np.where(np.isnan(raw), np.nanmedian(raw), raw)
    F = p.feats()
    w = Water(p)
    h = nd.gaussian_filter(raw, 0.7)
    riv = p.mask(
        [
            g
            for g, q in F
            if q["class"] in ("river", "water") and "olygon" in g.geom_type and g.area > 3000
        ]
    )
    riv = nd.binary_closing(np.pad(riv, 8, "edge"), disc(2))[8:-8, 8:-8]
    crev = p.mask(
        [
            sg.LineString(
                [
                    (54, 2),
                    (44, 22),
                    (37, 60),
                    (30, 100),
                    (12, 140),
                    (2, 170),
                    (-6, 220),
                    (-14, 260),
                    (-30, 310),
                    (-48, 345),
                ]
            ).buffer(11)
        ]
    )
    east = p.U > np.interp(p.V, [-10, 0, 20, 60, 100, 140], [75, 66, 57, 50, 43, 26])
    low = crev | (riv & (p.V > 150) & (p.U < 30))
    low = isles(low, 25)
    d = geo(p, low, edge_seed(p, low, "w") | edge_seed(p, low, "s"))
    low &= np.isfinite(d)
    LL = course_level(np.where(low, d, np.nan), raw, low, q=12)
    dm = np.nanmax(d[low])
    LL = np.minimum(LL, 157.5 + 0 * LL)
    LS = np.where(low, msmooth(np.where(low, LL, 0), low, 2), 0)
    A = isles(riv & (h > 186.4) & (p.V < 0), 25)
    shelf = riv & ~A & (p.V < 150) & east & (p.V > -60) & ~nd.binary_dilation(low, disc(1))
    shelf &= ~((h > 177.0) & (p.V > 6))
    f = nd.gaussian_filter(h, 1.0)
    B = shelf & (f > 177.5)
    # the shelf between the two falls: the cited drops are 11 m and 21 m
    t = np.where(B, np.clip(f, 178, 186), 176.0 - np.clip(p.V, 0, 120) * 0.012)
    sh = np.where(shelf, msmooth(np.where(shelf, t, 0), shelf, 1.0), 0)
    du = geo(p, A, A & nd.binary_dilation(shelf, disc(2)))
    A &= np.isfinite(du)
    U = course_level(np.where(A, du, np.nan), raw, A, q=50)
    su = np.where(A, msmooth(np.where(A, U, 0), A, 3), 0)
    pool(
        p,
        h,
        w,
        A,
        su,
        2.0,
        0.06,
        np.clip(5.0 - np.nan_to_num(du) / 70, 2.0, 5.0),
        toward(p, du, A, 4),
    )
    ds = geo(p, shelf, shelf & nd.binary_dilation(low, disc(3)))
    pool(
        p,
        h,
        w,
        shelf,
        sh,
        1.2,
        0.2,
        np.where(B, 7.0, 5.0),
        toward(p, np.where(np.isfinite(ds), ds, 0), shelf, 3),
    )
    pool(
        p,
        h,
        w,
        low,
        LS,
        6.0,
        0.3,
        np.clip(6.5 - np.clip(dm - np.nan_to_num(d), 0, None) / 500, 3.8, 6.5),
        toward(p, d, low, 2),
    )
    banks(p, h, w, cliff=5.0)
    return p, h, w, A, A | B, shelf | A


if __name__ == "__main__":
    p, h, w, A, B, S = gullfoss()
    cs = (
        curtains(p, h, w, A, mindrop=2.5, every=0.5, far=20)
        + curtains(p, h, w, B, mindrop=2.5, every=0.5, far=20)
        + curtains(p, h, w, S, mindrop=8, every=0.5, far=20)
    )
    print(len(cs), [len(c) for c in cs])
    for c in cs:
        print([(round(float(a)), round(float(b))) for a, b in c[len(c) // 2][4]])
    view(p, h, w, cs, "g1z", (-150, 450, -250, 350), 2)
    view(p, h, w, cs, "g1", None, 10)
