"""The broad river above a falls, on a coarser patch: its real banks and islands from the map, drawn in to the
width the game's own river has by the time it reaches the patch's far edge."""

from streams import *
from reaches import lines, chain, niagara_line
import glob
from timefly_bake.log import traced


@traced
def glo(p):
    """Copernicus GLO-30 at a patch's nodes, over as many tiles as it takes."""
    out = np.full(p.LON.shape, np.nan)
    for t in glob.glob(D + "tiles/*.tif"):
        with rasterio.open(t) as d:
            b = d.bounds
            m = (p.LON >= b.left) & (p.LON < b.right) & (p.LAT > b.bottom) & (p.LAT <= b.top)
            if not m.any():
                continue
            c, r = (~d.transform) * (p.LON[m], p.LAT[m])
            r0, r1 = int(max(r.min() - 3, 0)), int(min(r.max() + 4, d.height))
            c0, c1 = int(max(c.min() - 3, 0)), int(min(c.max() + 4, d.width))
            out[m] = map_coordinates(
                d.read(1, window=((r0, r1), (c0, c1))).astype(float),
                [r - 0.5 - r0, c - 0.5 - c0],
                order=1,
                mode="nearest",
            )
    return out


@traced
def tapered(p, mask, far, line, width, length):
    """The mask less what lies past a width growing from `width` at the seed `far` to the whole river `length` (m) on."""
    s = geo(p, mask, far)
    q = p.mask([line.buffer(p.st * 0.75)]) & mask
    c = nd.distance_transform_edt(~q) * p.st
    t = np.clip(np.nan_to_num(s, nan=1e9) / length, 0, 1)
    t = t * t * (3 - 2 * t)
    return mask & (c <= 0.5 * width + np.where(t < 1, t * t * 2500, 1e9))


@traced
def wide(k, over, finek, fine, rivers, length, slope, site_flat=False):
    """fine: the fine patch's (p,h,w), whose level the coarse river runs on from; rivers: [(line, the patch's side it comes in by, its width there)]."""
    p = Patch(k, over)
    p.k = finek
    F = p.feats()
    p.k = k
    raw = glo(p)
    h = raw.copy()
    w = Water(p)
    riv = p.mask(
        [
            g
            for g, q in F
            if q["class"] in ("river", "water") and "olygon" in g.geom_type and g.area > 2e4
        ]
    )
    R = []
    flat = (
        isles(np.hypot(*np.gradient(nd.gaussian_filter(raw, 1.0), p.st)) < 0.0006, 30)
        if site_flat
        else np.zeros_like(riv)
    )
    for line, side, width in rivers:
        L = sg.LineString(np.column_stack(p.uv(*np.array(line).T)))
        riv |= p.mask([L.buffer(max(width / 2, p.st * 0.75))]) | (flat & p.mask([L.buffer(700)]))
        R.append((L, side, width))
    fp, fh, fw = fine
    u, v = fp.uv(p.LON, p.LAT)
    inn = (abs(u) < fp.hu - 60) & (abs(v) < fp.hv - 60)
    at = lambda a: nd.map_coordinates(
        a, [(v - fp.v[0]) / fp.st, (u - fp.u[0]) / fp.st], order=0, mode="nearest"
    )
    lvl = np.nan_to_num(fw.lvl)
    hi = fw.wet & (lvl > np.nanmax(lvl[fw.wet]) - 9)
    top = inn & (at(hi.astype(float)) > 0.5)
    gorge = inn & ~top
    riv = isles((riv & ~inn) | top, 12)
    drop = nd.binary_dilation(
        gorge & (at(lvl) < at(np.where(hi, lvl, 0)).max() - 20) & (at(fw.wet.astype(float)) > 0.5),
        disc(2),
    )
    riv &= ~drop
    for L, side, width in R:
        if width < 100:
            L = L.buffer(1).intersection(sg.box(-9e9, -9e9, 9e9, -2500))
        riv = tapered(p, riv, edge_seed(p, riv, side), L, width, length)
    riv = isles(riv, 12)
    d = geo(p, riv, top & riv)
    riv &= np.isfinite(d)
    d = np.nan_to_num(d)
    lv = np.where(top, at(lvl), 0)
    e = top & riv & (nd.distance_transform_edt(inn) * p.st < 200)
    lv = np.where(top, lv, np.median(lv[e]) + slope * d)
    lv = np.where(riv, msmooth(np.where(riv, lv, 0), riv, 2), 0)
    # What the taper leaves dry was river: a low bank, not water's own level.
    L0 = spread(lv, riv)
    r = nd.distance_transform_edt(~riv) * p.st
    m = ~riv & ~inn & (r < 7000) & (h < L0 + 2.5 + 0.002 * r)
    h[m] = (L0 + np.minimum(1.2 + 0.006 * r, 3.5))[m]
    pool(p, h, w, riv, lv, 3.0, 0.02, 3.0, toward(p, d, riv, 3))
    banks(p, h, w)
    print(k, h.shape, "level", lv[riv].min().round(1), lv[riv].max().round(1))
    return p, h, w


@traced
def above(site, fine):
    if site == "victoria":
        return wide(
            "victoria-above",
            (-17.8830, 25.8260, 0, 5000, 4900, 40),
            site,
            fine,
            [(chain(lines(site, "Zambezi"), (25.74, -17.845)), "w", 200)],
            2500,
            0.0002,
        )
    if site == "iguazu":
        return wide(
            "iguazu-above",
            (-25.6640, -54.4060, 0, 2900, 5200, 40),
            site,
            fine,
            [(chain(lines(site, "Iguaz"), (-54.294, -25.558)), "n", 210)],
            2500,
            0.0003,
        )
    full, j, _ = niagara_line()
    T = [l for l in lines(site, "Tonawanda")][0]
    return wide(
        "niagara-above",
        (43.0050, -78.9720, 0, 5200, 7400, 40),
        site,
        fine,
        [(full[:j], "s", 380), (T, "e", 40)],
        3000,
        0.00012,
        True,
    )


if __name__ == "__main__":
    from sheet import view
    from victoria import victoria
    from iguazu import iguazu
    from niagara_today import niagara

    for s, f in (("victoria", victoria), ("iguazu", iguazu), ("niagara", niagara)):
        if len(sys.argv) < 2 or s in sys.argv[1:]:
            a = above(s, f()[:3])
            view(*a, [], "w-" + s)
