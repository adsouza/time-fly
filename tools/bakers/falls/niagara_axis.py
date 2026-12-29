from carve import *
from scipy.spatial import cKDTree
from timefly_bake.log import traced

P0 = Patch("niagara")


@traced
def axis():
    F = P0.feats()
    L = [
        g
        for g, q in F
        if q["class"] == "river" and g.geom_type == "LineString" and 9000 < g.length < 9200
    ][0]
    a = np.array(
        [(-1765, -150), (-1800, -363), (-1800, -503), (-1640, -840), (-1485, -1074)]
        + [c[:2] for c in L.coords][1:]
    )
    b = [
        g
        for g, q in F
        if q["class"] == "river"
        and g.geom_type == "LineString"
        and 13000 < g.length < 13300
        and abs(g.coords[0][0] - 762) < 5
    ][0]
    a = np.vstack([a, np.array([c[:2] for c in b.coords][1:14])])
    ls = sg.LineString(a)
    n = int(ls.length / 10)
    q = np.array([ls.interpolate(i * 10.0).coords[0] for i in range(n)])
    q = nd.gaussian_filter1d(q, 6, axis=0, mode="nearest")
    return q


AX = axis()
AS = np.r_[0, np.cumsum(np.hypot(*np.diff(AX, axis=0).T))]
TR = cKDTree(AX)


@traced
def along(p):
    """Each node's distance down the gorge from today's crest and off its middle (m)."""
    x, z = P0.uv(p.LON, p.LAT)
    d, i = TR.query(np.column_stack([x.ravel(), z.ravel()]))
    s = AS[i].reshape(p.U.shape)
    t = AX[1] - AX[0]
    t /= np.hypot(*t)
    back = (x - AX[0, 0]) * t[0] + (z - AX[0, 1]) * t[1]
    s = np.where((s < 1) & (back < 0), back, s)
    return s, d.reshape(p.U.shape)


if __name__ == "__main__":
    print(len(AX), AS[-1])
    for k in ("niagara", "niagara-gorge", "niagara-lower"):
        p = Patch(k)
        h = p.dem()
        s, y = along(p)
        g = (h < 140) & (y < 450)
        L = measure.label(g)
        g = L == np.bincount(L[g]).argmax()
        d = nd.distance_transform_edt(~g) * p.st
        r = (d > 40) & (d < 110) & (y < 500)
        lo = g & (y < 60)
        print(k, round(s.min()), round(s.max()))
        for a in range(0, 12000, 400):
            m = r & (s >= a) & (s < a + 400)
            q = lo & (s >= a) & (s < a + 400)
            if m.sum() > 60 and q.sum() > 10:
                print(
                    a,
                    np.percentile(h[m], [5, 15, 30, 50]).round(),
                    "floor",
                    np.percentile(h[q], [20, 50]).round(),
                    "width",
                    round((g & (s >= a) & (s < a + 400)).sum() * p.st**2 / 400),
                )
