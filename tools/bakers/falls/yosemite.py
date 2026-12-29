from streams import *
from sheet import view
from timefly_bake.log import traced


@traced
def line_of(F, test):
    return [g for g, q in F if g.geom_type == "LineString" and test(g, q)]


@traced
def walk(p, h, pts, st=4.0, drop=0.0008):
    """The stream's course resampled, with a level that only falls: [(u,v,level,along)]."""
    L = sg.LineString(pts)
    n = int(L.length / st) + 1
    P = np.array([L.interpolate(i * st).coords[0][:2] for i in range(n)])
    g = nd.map_coordinates(
        nd.gaussian_filter(h, 0.8),
        [(P[:, 1] - p.v[0]) / p.st, (P[:, 0] - p.u[0]) / p.st],
        order=1,
        mode="nearest",
    )
    lv = np.minimum.accumulate(g) - np.arange(n) * st * drop
    return P, lv


@traced
def stream(p, h, w, P, lv, r, depth=0.6, speed=None, skip=None):
    """Lays a brook of half-width r (m) along its course: a wet strip with its own level at every step."""
    from scipy.spatial import cKDTree

    d, i = cKDTree(P).query(np.column_stack([p.U.ravel(), p.V.ravel()]))
    d = d.reshape(p.U.shape)
    i = i.reshape(p.U.shape)
    m = d <= r
    if skip is not None:
        m &= ~skip(i)
    T = np.gradient(P, axis=0)
    T /= np.hypot(*T.T)[:, None] + 1e-9
    g = np.abs(np.gradient(lv)) / 4.0
    sp = np.clip(1.0 + 9 * g, 1.0, 7.0) if speed is None else np.full(len(P), speed)
    h[m] = (lv[i] - depth)[m]
    w.lvl[m] = lv[i][m]
    w.wet |= m
    w.fu[m] = (T[i, 0] * sp[i])[m]
    w.fv[m] = (T[i, 1] * sp[i])[m]
    return m


from skimage.graph import route_through_array


@traced
def thalweg(p, h, a, b, sm=1.5):
    """The lowest way over the ground from a to b (m), smoothed."""
    ij = lambda q: (int(round((q[1] - p.v[0]) / p.st)), int(round((q[0] - p.u[0]) / p.st)))
    c = 1 + np.clip(h - nd.minimum_filter(h, 7), 0, 60) ** 1.3
    r = np.array(
        route_through_array(c, ij(a), ij(b), fully_connected=True, geometric=True)[0], float
    )
    r = nd.gaussian_filter1d(r, sm, axis=0, mode="nearest")
    return [(x * p.st + p.u[0], y * p.st + p.v[0]) for y, x in r]


@traced
def yosemite():
    p = Patch("yosemite")
    raw = p.dem()
    h = raw.copy()
    F = p.feats()
    w = Water(p)
    creek = [
        g
        for g, q in F
        if q["class"] == "stream"
        and q.get("name") == "Yosemite Creek"
        and g.geom_type == "LineString"
    ]
    mer = p.mask([g for g, q in F if q["class"] == "river" and "olygon" in g.geom_type])
    top = thalweg(p, h, (-280, -1396), (-64, -540))
    lowr = [c[:2] for g in creek for c in g.coords if c[1] > 110 and c[1] < 1200 and c[0] > -140]
    # the wall behind the Upper Fall: upright, as it is, not the survey's 10 m average of it
    d = np.hypot(p.U + 66, p.V + 478)
    m = (raw < 1962) & (p.V > -545) & (d < 150)
    h[m] = np.minimum(h, 1562 + 1.1 * d)[m]
    d = np.hypot(p.U + 112, p.V - 88)
    m = (raw < 1352) & (d < 75) & (p.V > 40)
    h[m] = np.minimum(h, 1263 + 0.8 * d)[m]
    mid = thalweg(p, h, (-66, -478), (-86, 47))
    P0, l0 = walk(p, nd.maximum_filter(raw, 3), top)
    l0 = np.maximum(l0 - 5, 1978.0 + 0.02 * 4 * (len(l0) - 1 - np.arange(len(l0))))
    P1, l1 = walk(p, h, mid)
    low = [(-110, 86)] + [c for c in lowr]
    P2, l2 = walk(p, h, low)
    print("top end", l0[-1], "mid", l1[0], l1[-1], "low", l2[0], l2[-1], low[:3], low[-1])
    up = stream(p, h, w, P0, l0, 7)
    md = stream(p, h, w, P1, l1, 7.5)
    lo = stream(p, h, w, P2, l2, 6)
    pl = np.hypot(p.U + 68, p.V + 474) < 15
    w.lvl[pl] = l1[0]
    w.wet |= pl
    h[pl] = np.minimum(h, l1[0] - 1)[pl]
    pl = np.hypot(p.U + 110, p.V - 90) < 14
    w.lvl[pl] = l2[0]
    w.wet |= pl
    h[pl] = np.minimum(h, l2[0] - 1)[pl]
    dm = geo(p, mer, edge_seed(p, mer, "s") & (p.U < -200))
    mer &= np.isfinite(dm)
    LM = course_level(np.where(mer, dm, np.nan), raw, mer, q=30)
    LM = np.where(mer, msmooth(np.where(mer, LM, 0), mer, 2), 0)
    pool(p, h, w, mer, LM, 2.0, 0.1, 1.3, toward(p, dm, mer, 2))
    banks(p, h, w, rise=0.5, cliff=9.0)
    S = surf(h, w)
    cs = [
        jet(p, h, w, -64, -543, 0, 1, 9, l0[-1] + 0.1, v0=3.5, far=80, spread_=0.12, stop=l1[0]),
        jet(
            p, h, w, -88, 52, -0.45, 0.89, 11, l1[-1] + 0.1, v0=3.5, far=60, spread_=0.1, stop=l2[0]
        ),
    ]
    return p, h, w, cs


if __name__ == "__main__":
    p, h, w, cs = yosemite()
    for c in cs:
        print([(round(float(a)), round(float(b))) for a, b in c[len(c) // 2][4]][::4])
    view(p, h, w, cs, "y1", None, 50)
    view(p, h, w, cs, "y1z", (-300, 200, -650, 250), 20)
