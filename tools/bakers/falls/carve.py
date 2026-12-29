"""One site's rasters: ground, water level (or none), flow, curtains."""

import sys
from frame import *
from scipy import ndimage as nd
from skimage import measure
from timefly_bake.log import traced

G = 9.81


@traced
def shock(h, st, n=14, sig=1.5, lo=0.25):
    """Shock filter: cliffs a 30 m radar survey smears stand up again; gentle ground stays."""
    o = h.copy()
    k = h.copy()
    for _ in range(n):
        s = nd.gaussian_filter(k, sig)
        gy, gx = np.gradient(s)
        gyy, gyx = np.gradient(gy)
        gxy, gxx = np.gradient(gx)
        eta = (gxx * gx * gx + 2 * gxy * gx * gy + gyy * gy * gy) / (
            gx * gx + gy * gy + 1e-9
        )  # second derivative up the slope

        def mm(a, b):
            return np.where(a * b > 0, np.sign(a) * np.minimum(abs(a), abs(b)), 0)

        pd = np.pad(k, 1, "edge")
        dx = mm(pd[1:-1, 2:] - k, k - pd[1:-1, :-2])
        dy = mm(pd[2:, 1:-1] - k, k - pd[:-2, 1:-1])
        k = k - 0.45 * np.sign(eta) * np.hypot(dx, dy)
    gy, gx = np.gradient(nd.gaussian_filter(o, 2), st)
    w = np.clip((np.hypot(gx, gy) - lo) / 0.25, 0, 1)
    w = nd.gaussian_filter(nd.maximum_filter(w, 5), 1.5)
    return o + (k - o) * w


@traced
def msmooth(a, m, s):
    """Gaussian mean of a over the mask, spread past it."""
    w = nd.gaussian_filter(m.astype(float), s)
    return np.where(
        w > 1e-6, nd.gaussian_filter(np.where(m, a, 0.0), s) / np.maximum(w, 1e-6), np.nan
    )


@traced
def spread(a, m):
    """a's value at the nearest node of the mask, everywhere."""
    i = nd.distance_transform_edt(~m, return_indices=True)[1]
    return a[i[0], i[1]]


@traced
def disc(r):
    y, x = np.ogrid[-r : r + 1, -r : r + 1]
    return x * x + y * y <= r * r + 0.5


class Water:
    def __init__(s, p):
        s.p = p
        s.lvl = np.full((p.nv, p.nu), np.nan)
        s.wet = np.zeros((p.nv, p.nu), bool)
        s.fu = np.zeros((p.nv, p.nu))
        s.fv = s.fu.copy()


@traced
def pool(p, h, w, mask, lvl, depth, shelf, speed, flow):
    """Lays a body of water over the ground: its level, its bed and its flow (du,dv)."""
    d = nd.distance_transform_edt(np.pad(mask, 1, "edge"))[1:-1, 1:-1] * p.st
    bed = lvl - np.minimum(depth, 0.6 + shelf * d)
    h[mask] = np.minimum(bed, np.maximum(h, lvl - depth))[mask]
    w.lvl[mask] = lvl[mask]
    w.wet |= mask
    sp = np.broadcast_to(speed, h.shape)
    n = np.hypot(*flow) + 1e-9
    w.fu[mask] = (flow[0] / n * sp)[mask]
    w.fv[mask] = (flow[1] / n * sp)[mask]


@traced
def banks(p, h, w, rise=0.8, cliff=6.0):
    """Dry nodes beside water: no lower than it where they are its bank; the level runs on under the bank, or thins out over an edge."""
    near = nd.binary_dilation(w.wet, disc(2)) & ~w.wet
    L = spread(w.lvl, w.wet)
    edge = nd.binary_dilation(w.wet, disc(1)) & ~w.wet
    bank = near & (h > L - cliff)
    h[bank] = np.maximum(h[bank], (L + np.where(edge, rise, 1.4 * rise))[bank])
    w.lvl[bank] = L[bank]
    over = edge & (h <= L - cliff)
    w.lvl[over] = h[over] - 0.4


@traced
def downhill(s, sig):
    gy, gx = np.gradient(nd.gaussian_filter(s, sig))
    return -gx, -gy


@traced
def surf(h, w):
    return np.where(w.wet, np.maximum(h, w.lvl), h)


@traced
def curtains(
    p,
    h,
    w,
    top,
    v0=4.0,
    mindrop=8.0,
    every=1,
    wide=None,
    far=60.0,
    smooth=1.2,
    face=1.0,
    where=None,
):
    """Sheets of water leaving the edge of the mask `top` where the land past it falls away."""
    S = surf(h, w)
    f = nd.gaussian_filter(top.astype(float), smooth)
    fy, fx = np.gradient(f)
    lv = np.where(top, w.lvl, np.nan)
    L = spread(np.where(top, w.lvl, 0), top)
    out = []
    at = lambda a, x, y, o=1: float(nd.map_coordinates(a, [[y], [x]], order=o, mode="nearest")[0])
    for c in measure.find_contours(f, 0.5):
        d = np.r_[0, np.cumsum(np.hypot(*np.diff(c, axis=0).T))] * p.st
        n = max(int(d[-1] / (every * 8)), 2)
        t = np.linspace(0, d[-1], n)
        c = np.column_stack([np.interp(t, d, c[:, 0]), np.interp(t, d, c[:, 1])])
        run = []
        for y, x in c:
            if not (1 < x < p.nu - 2 and 1 < y < p.nv - 2) or (
                where is not None and not where[int(round(y)), int(round(x))]
            ):
                if len(run) > 1:
                    out.append(run)
                run = []
                continue
            nx, ny = -at(fx, x, y), -at(fy, x, y)
            q = math.hypot(nx, ny) + 1e-9
            nx /= q
            ny /= q
            y0 = at(L, x, y, 0)
            ss = np.arange(0, far + 0.1, 2.0)
            g = [at(S, x + nx * s / p.st, y + ny * s / p.st) for s in ss]
            if y0 - min(g[: int(24 / 2) + 1]) < mindrop:
                if len(run) > 1:
                    out.append(run)
                run = []
                continue
            prof = [(-5.0, y0 + 0.35), (0.0, y0 + 0.15)]
            cur = y0
            land = None
            for s, gg in zip(ss[1:], g[1:]):
                yy = y0 - 0.5 * G * (s / v0) ** 2
                if yy > gg + face:
                    cur = yy
                    prof.append((s, cur))
                    continue
                begun = y0 - min(cur, gg) > 3.5 or s > 26
                if begun and cur - gg < 1.0 and len(prof) > 3 and (prof[-1][1] - gg) < 1.0:
                    break
                cur = min(cur, gg + face)
                prof.append((s, cur))
                if land is None:
                    land = s
                k = int(s / 2)
                nxt = g[min(k + 4, len(g) - 1)]
                if begun and gg - nxt < 3.5:
                    break
            if prof[0][1] - prof[-1][1] < 0.6 * mindrop:
                if len(run) > 1:
                    out.append(run)
                run = []
                continue
            run.append((x, y, nx, ny, prof))
        if len(run) > 1:
            out.append(run)
    return [r for r in out if len(r) > 3]


@traced
def clear(p, h, w, cs, v0, reach=14.0, under=2.5, most=9.0):
    """The rock just past the brink that the bank rule stood up in the water's path, put back under it."""
    was = h.copy()
    for r in cs:
        for x, y, nx, ny, prof in r:
            y0 = prof[1][1] - 0.15
            for s in np.arange(p.st * 0.5, reach + 0.1, p.st * 0.5):
                for a, b in (
                    (math.floor, math.floor),
                    (math.floor, math.ceil),
                    (math.ceil, math.floor),
                    (math.ceil, math.ceil),
                ):
                    j, i = a(x + nx * s / p.st), b(y + ny * s / p.st)
                    if not (0 <= i < p.nv and 0 <= j < p.nu) or w.wet[i, j]:
                        continue
                    off = (j - x) * nx + (i - y) * ny
                    off *= p.st
                    if off <= 0:
                        continue
                    to = max(y0 - under - 0.5 * G * (off / v0) ** 2, was[i, j] - most)
                    if h[i, j] > to:
                        h[i, j] = to
                        w.lvl[i, j] = to - 0.4


@traced
def falling(p, h, w, top, v0=4.0, **k):
    """`curtains`, over a brink cleared for them."""
    clear(p, h, w, curtains(p, h, w, top, v0=v0, **k), v0)
    return curtains(p, h, w, top, v0=v0, **k)
