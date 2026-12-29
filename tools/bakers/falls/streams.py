"""More tools: levels and flow along a stream's course, talus under a cliff, jets over a narrow lip."""

from carve import *
from skimage.graph import MCP_Geometric
from timefly_bake.log import traced


@traced
def geo(p, mask, seeds):
    """Distance (m) through the mask from the seed nodes; nan where they don't join."""
    c = np.where(mask | seeds, 1.0, -1.0)
    m = MCP_Geometric(c)
    d, _ = m.find_costs(list(zip(*np.nonzero(seeds))))
    d = np.where(np.isfinite(d), d * p.st, np.nan)
    return d


@traced
def toward(p, d, mask, sig=2.0):
    """Unit flow down the distance d, smoothed inside the mask."""
    D = spread(np.nan_to_num(d), mask & np.isfinite(d))
    gy, gx = np.gradient(nd.gaussian_filter(D, sig))
    n = np.hypot(gx, gy) + 1e-9
    return -gx / n, -gy / n


@traced
def course_level(d, h, mask, binw=60.0, q=30, cap=None):
    """A level that only falls toward d=0: the ground's q-th percentile per step of d, made monotone."""
    ok = mask & np.isfinite(d)
    n = int(np.nanmax(d[ok]) / binw) + 1
    c = np.arange(n) * binw + binw / 2
    k = d / binw
    lv = np.array(
        [
            np.percentile(h[ok & (k >= i) & (k < i + 1)], q)
            if (ok & (k >= i) & (k < i + 1)).sum() > 3
            else np.nan
            for i in range(n)
        ]
    )
    if np.isnan(lv).any():
        g = ~np.isnan(lv)
        lv = np.interp(c, c[g], lv[g])
    if cap is not None:
        lv = np.minimum(lv, cap)
    mono = np.minimum.accumulate(lv[::-1])[
        ::-1
    ]  # upstream never below downstream... from the top down
    up = np.maximum.accumulate(lv)
    lv = 0.5 * (mono + up)
    lv = nd.gaussian_filter1d(lv, 1.5, mode="nearest")
    return np.interp(np.nan_to_num(d), c, lv)


@traced
def talus(p, h, low, lvl, k, reach, where=None, foot=2.0):
    """Ground beside the low water rises no steeper than k out to reach (m): the wall stands behind it, upright."""
    i = nd.distance_transform_edt(~low, return_distances=True, return_indices=True)
    d = i[0] * p.st
    L = lvl[i[1][0], i[1][1]] if np.ndim(lvl) else lvl
    m = (~low) & (d <= reach) & (True if where is None else where)
    c = np.minimum(h, L + foot + k * d)
    h[m] = c[m]
    return h


@traced
def jet(
    p,
    h,
    w,
    x,
    z,
    dirx,
    dirz,
    width,
    y0,
    v0=3.0,
    far=60.0,
    spread_=0.06,
    face=1.0,
    cols=None,
    stop=None,
):
    """A narrow fall: columns across `width` at (x,z) (m in the patch) leaving toward (dirx,dirz)."""
    S = surf(h, w)
    q = math.hypot(dirx, dirz)
    dx, dz = dirx / q, dirz / q
    n = cols or max(3, int(width / 3) + 1)
    run = []
    at = lambda u, v: float(
        nd.map_coordinates(
            S, [[(v - p.v[0]) / p.st], [(u - p.u[0]) / p.st]], order=1, mode="nearest"
        )[0]
    )
    for t in np.linspace(-0.5, 0.5, n):
        a = t * spread_ * 2
        nx, nz = dx * math.cos(a) - dz * math.sin(a), dz * math.cos(a) + dx * math.sin(a)
        X, Z = x - dz * t * width, z + dx * t * width
        prof = [(-5.0, y0 + 0.3), (0.0, y0 + 0.1)]
        cur = y0
        ss = np.arange(1.0, far, 1.0)
        g = [at(X + nx * s, Z + nz * s) for s in ss]
        for i, s in enumerate(ss):
            yy = y0 - 0.5 * G * (s / v0) ** 2
            gg = g[i]
            if yy > gg + face:
                cur = yy
            else:
                cur = min(cur, gg + face)
                if stop is not None and cur <= stop + face + 1:
                    prof.append((s, cur))
                    break
                nxt = g[min(i + 6, len(g) - 1)]
                if gg - nxt < 3.0 and stop is None:
                    prof.append((s, cur))
                    break
            prof.append((s, cur))
        run.append(((X - p.u[0]) / p.st, (Z - p.v[0]) / p.st, nx, nz, prof))
    return run


@traced
def isles(m, n):
    """The mask without specks: pieces under n nodes dropped, holes under n filled."""
    L = measure.label(m, connectivity=1)
    c = np.bincount(L.ravel())
    keep = c >= n
    keep[0] = False
    m = keep[L]
    L = measure.label(~m, connectivity=1)
    c = np.bincount(L.ravel())
    keep = c >= n
    keep[0] = False
    return ~keep[L]


@traced
def edge_seed(p, mask, side):
    s = np.zeros_like(mask)
    if side == "n":
        s[:4] = mask[:4]
    if side == "s":
        s[-4:] = mask[-4:]
    if side == "w":
        s[:, :4] = mask[:, :4]
    if side == "e":
        s[:, -4:] = mask[:, -4:]
    return s
