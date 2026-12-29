"""Every survey into one file."""

import json, struct, sys, time
from streams import *
from timefly_bake.log import traced

K = 12
HS = 0.1
# The game draws a river slower than this as silty; these run clear.
SLOWEST = 3
FLOW = dict(
    niagara=2400.0,
    victoria=3000.0,
    iguazu=1750.0,
    angel=14.0,
    kaieteur=660.0,
    yosemite=8.0,
    gullfoss=140.0,
)


@traced
def undercut(h, w, cliff):
    """The nodes under a brink. Levels are blended between nodes, so without these the river above would run
    on down the cliff's face, beside the falling sheet."""
    level = w.lvl.copy()
    under = np.zeros_like(w.wet)
    while True:
        above = nd.maximum_filter(np.nan_to_num(level, nan=-1e9), 3) > h + cliff
        more = above & ~(level <= h - 3)
        if not more.any():
            return under
        level[more] = h[more] - 3
        under |= more


@traced
def nodes(p, h, w, base):
    under = undercut(h, w, p.cliff)
    shown = ~np.isnan(w.lvl) & ~under
    L = spread(np.where(shown, w.lvl, 0), shown) if shown.any() else np.full_like(h, base)
    # A node under a brink keeps the level of the water below, which the drawn surface beside it needs. Its
    # speed of 0 tells the game that it is dry (`NodeWater::blended_m`).
    lip = shown & (nd.minimum_filter(h, 3) < w.lvl - p.cliff)
    below = shown & w.wet & ~nd.binary_dilation(lip, iterations=4)
    if under.any() and below.any():
        L = np.where(under, spread(np.where(below, w.lvl, 0), below), L)
    fu = np.where(w.wet, w.fu, 0)
    fv = np.where(w.wet, w.fv, 0)
    fu, fv = spread(fu, w.wet), spread(fv, w.wet)
    way = np.round(np.arctan2(fv, fu) / (2 * np.pi) * 64).astype(int) % 64
    sp = np.clip(np.round(np.hypot(fu, fv)), SLOWEST, 7).astype(int)
    sp = np.where(under, 0, sp)
    lv = np.clip(np.round((L - base) * 10), 0, 16383).astype(int)
    code = lv | way << 14 | sp << 20 | (shown | under).astype(int) << 23
    return np.clip(np.round((h - base) / HS), 0, 65535).astype("<u2"), code.astype("<u4")


@traced
def resample(prof):
    a = np.array(prof, float)
    d = np.r_[0, np.cumsum(np.hypot(*np.diff(a, axis=0).T))]
    # the brink's own points kept, the fall in even steps
    k = 1 if len(a) > 2 else 0
    t = np.r_[0, np.linspace(d[k], d[-1], K - 1)]
    return np.column_stack([np.interp(t, d, a[:, 0]), np.interp(t, d, a[:, 1])])


@traced
def smooth_run(run):
    x = np.array([(c[0], c[1]) for c in run], float)
    n = np.array([(c[2], c[3]) for c in run], float)
    P = np.array([resample(c[4]) for c in run])
    if len(run) > 4:
        x = nd.gaussian_filter1d(x, 0.7, axis=0, mode="nearest")
        n = nd.gaussian_filter1d(n, 1.0, axis=0, mode="nearest")
        P = nd.gaussian_filter1d(P, 0.7, axis=0, mode="nearest")
    n /= np.hypot(*n.T)[:, None] + 1e-9
    return x, n, P


@traced
def curtain_bytes(p, run, base):
    x, n, P = smooth_run(run)
    o = b""
    for i in range(len(x)):
        u, v = x[i, 0] * p.st + p.u[0], x[i, 1] * p.st + p.v[0]
        o += struct.pack(
            "<hhh",
            int(round(u * 8)),
            int(round(v * 8)),
            int(round(math.atan2(n[i, 1], n[i, 0]) * 10000)),
        )
        for s, y in P[i]:
            o += struct.pack(
                "<hH", int(round(s * 100)), int(np.clip(round((y - base) / HS), 0, 65535))
            )
    return o


@traced
def z(b):
    import zstandard

    return zstandard.ZstdCompressor(level=19).compress(b)


@traced
def planar(a):
    """Each node less what its left, upper and upper-left neighbours foretell, wrapping."""
    a = a.astype(np.int64)
    q = np.pad(a, ((1, 0), (1, 0)))
    return a - q[:-1, 1:] - q[1:, :-1] + q[:-1, :-1]


@traced
def split(a16):
    a = (a16.astype(np.int64) & 0xFFFF).astype("<u2")
    return (a & 255).astype("u1").tobytes() + (a >> 8).astype("u1").tobytes()


@traced
def zig(a):
    return np.where(a >= 0, 2 * a, -2 * a - 1)


@traced
def runs(m):
    d = np.diff(np.r_[0, m.astype(np.int8), 0])
    a = np.nonzero(d == 1)[0]
    b = np.nonzero(d == -1)[0]
    return a, b - a


@traced
def inside_later(p, q, x, z_):
    """Whether a point of patch p lies well inside the later patch q."""
    lon, lat = p.inv.transform(
        x * math.cos(p.yaw) - z_ * math.sin(p.yaw), -(x * math.sin(p.yaw) + z_ * math.cos(p.yaw))
    )
    u, v = q.uv(lon, lat)
    return abs(u) < q.hu - SH and abs(v) < q.hv - SH


SH = 150.0
FRAMES = []


@traced
def frame(b):
    FRAMES.append(z(b))
    return len(FRAMES) - 1


@traced
def grid(H, C):
    return (
        split(zig(planar(H)))
        + split(zig(planar(C & 16383)))
        + (((C >> 14) & 63) | ((C >> 23) << 6)).astype("u1").tobytes()
        + ((C >> 20) & 7).astype("u1").tobytes()
    )


@traced
def line(H, C):
    f = lambda a: split(zig(np.diff(a.astype(np.int64), prepend=0)))
    return (
        f(H)
        + f(C & 16383)
        + (((C >> 14) & 63) | ((C >> 23) << 6)).astype("u1").tobytes()
        + ((C >> 20) & 7).astype("u1").tobytes()
    )


@traced
def entry(id, name, to_age, phases, shoulder, src, lat, lon, flow=None):
    """phases: [(to_age, [(p,h,w,curtains)...])], youngest first; each keeps what it changes of the one before."""
    ps = phases[0][1]
    bases = [
        max(math.floor(min(np.nanmin(x[1][i][1]) for x in phases)) - 20.0, 0.0)
        for i in range(len(ps))
    ]
    e = dict(
        id=id,
        name=name,
        lat=lat,
        lon=lon,
        to_age_years=to_age,
        flow_m3s=flow or FLOW[id],
        sources=src,
        patches=[],
        phases=[],
    )
    prev = []
    g = b""
    ch = b""
    cu = b""
    for (p, h, w, _), b in zip(ps, bases):
        H, C = nodes(p, h, w, b)
        prev.append((H, C))
        g += grid(H, C)
        e["patches"].append(
            dict(
                lat=p.lat,
                lon=p.lon,
                yaw_deg=round(math.degrees(p.yaw), 4),
                step_m=float(p.st),
                shoulder_m=shoulder,
                base_m=b,
                columns=p.nu,
                rows=p.nv,
            )
        )
    for age, pl in phases:
        ph = dict(to_age_years=age, changes=[], curtains=[])
        for i, (p, h, w, cs) in enumerate(pl):
            H, C = nodes(p, h, w, bases[i])
            m = ((H != prev[i][0]) | (C != prev[i][1])).ravel()
            a, n = runs(m)
            if len(a):
                ph["changes"].append(dict(patch=i, runs=len(a), nodes=int(m.sum())))
                ch += (
                    a.astype("<u4").tobytes()
                    + n.astype("<u4").tobytes()
                    + line(H.ravel()[m], C.ravel()[m])
                )
            prev[i] = (H, C)
            for r in cs:
                keep = [
                    c
                    for c in r
                    if not any(
                        inside_later(p, q[0], c[0] * p.st + p.u[0], c[1] * p.st + p.v[0])
                        for q in pl[i + 1 :]
                    )
                ]
                if len(keep) < 2:
                    continue
                ph["curtains"].append(dict(patch=i, columns=len(keep)))
                cu += curtain_bytes(p, keep, bases[i])
        e["phases"].append(ph)
    e.update(ground=frame(g), curtains=frame(cu))
    if ch:
        e["changes"] = frame(ch)
    print(
        id,
        "nodes",
        len(g) // 6,
        "ground",
        len(FRAMES[e["ground"]]),
        "curtains",
        len(FRAMES[e["curtains"]]),
        "changes",
        len(FRAMES[e["changes"]]) if ch else 0,
    )
    return e


@traced
def stops():
    return [0, 35, 52, 76, 97, 126, 169, 206, 250, 298, 371, 426, 500, 576, 676, 826] + [
        1000 * (11.995) ** (k / 30) for k in range(31)
    ]


if __name__ == "__main__":
    import upstream, niagara as N, victoria, iguazu, kaieteur, angel, yosemite, gullfoss, contextlib, io

    E = []
    O = N.prepare()
    A = stops()
    ph = []
    S = [N.brink(a) for a in A]
    S = [0 if s < 25 else round(s) for s in S]
    i = 0
    up_ = upstream.above("niagara", (O[0]["p"], O[0]["h"].copy(), O[0]["w"]))
    while i < len(A):
        j = i
        while j + 1 < len(A) and S[j + 1] - S[i] < 12:
            j += 1
        to = 0.5 * (A[j] + A[j + 1]) if j + 1 < len(A) else 12500
        pl = [(*up_, [])]
        for o in O:
            h, w, top = N.phase(o, S[i])
            pl.append((o["p"], h, w, falling(o["p"], h, w, top, mindrop=14) if top.any() else []))
        ph.append((round(to), pl))
        i = j + 1
    print("niagara phases", [(a, s) for a, s in zip([x[0] for x in ph], S)][:3], len(ph))
    osm = "rivers, islands and brinks: OpenStreetMap contributors (ODbL), by way of Overture Maps 2026-12-16"
    E.append(
        entry(
            "niagara",
            "Niagara Falls",
            12500,
            ph,
            150.0,
            "ground: USGS 3D Elevation Program, 1/3 arc-second (public domain); " + osm,
            43.0775,
            -79.0757,
        )
    )

    def one(id, name, to, p, h, w, cs, sh, src, la, lo, above=()):
        E.append(
            entry(
                id,
                name,
                to,
                [(to, [(*a, []) for a in above] + [(p, h, w, cs)])],
                sh,
                src + osm,
                la,
                lo,
            )
        )
        print(id, [len(c) for c in cs])

    glo = "ground: Copernicus DEM GLO-30 (© DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018, provided under COPERNICUS by the European Union and ESA), its cliffs steepened; "
    p, h, w, up = victoria.victoria()
    a = upstream.above("victoria", (p, h, w))
    one(
        "victoria",
        "Victoria Falls",
        26000,
        p,
        h,
        w,
        falling(p, h, w, up, mindrop=25),
        150.0,
        glo,
        -17.9243,
        25.8559,
        [a],
    )
    p, h, w, up, terr, wh = iguazu.iguazu()
    a = upstream.above("iguazu", (p, h, w))
    one(
        "iguazu",
        "Iguazu Falls",
        26000,
        p,
        h,
        w,
        falling(p, h, w, up, mindrop=9, where=wh)
        + falling(p, h, w, terr, mindrop=9, where=(p.U < 0) & (p.U > -260) & (p.V < 20)),
        150.0,
        glo,
        -25.6953,
        -54.4367,
        [a],
    )
    p, h, w, cs = angel.angel()
    one("angel", "Angel Falls", 26000, p, h, w, cs, 220.0, glo, 5.9689, -62.5370)
    p, h, w, up = kaieteur.kaieteur()
    one(
        "kaieteur",
        "Kaieteur Falls",
        26000,
        p,
        h,
        w,
        falling(p, h, w, up, mindrop=40, v0=5.0, far=40),
        200.0,
        glo,
        5.1753,
        -59.4806,
    )
    p, h, w, cs = yosemite.yosemite()
    one(
        "yosemite",
        "Yosemite Falls",
        14000,
        p,
        h,
        w,
        cs,
        160.0,
        "ground: USGS 3D Elevation Program, 1/3 arc-second (public domain); ",
        37.7568,
        -119.5967,
    )
    p, h, w, A_, B, S_ = gullfoss.gullfoss()
    one(
        "gullfoss",
        "Gullfoss",
        10000,
        p,
        h,
        w,
        falling(p, h, w, A_, mindrop=2.5, every=0.5, far=20)
        + falling(p, h, w, B, mindrop=2.5, every=0.5, far=20)
        + falling(p, h, w, S_, mindrop=8, every=0.5, far=20),
        120.0,
        "ground: ArcticDEM, Polar Geospatial Center (CC BY 4.0), 2 m; ",
        64.3271,
        -20.1210,
    )
    import concurrent.futures, more

    ground = dict(
        glo30=glo,
        usgs10="ground: USGS 3D Elevation Program, 1/3 arc-second (public domain); ",
        arcticdem="ground: ArcticDEM, Polar Geospatial Center (CC BY 4.0), 2 m; ",
    )
    with concurrent.futures.ProcessPoolExecutor(4) as pool_:
        for row, (p, h, w, cs, _) in zip(more.ROWS, pool_.map(more.build, more.ROWS)):
            lip = max(row["leaps"], key=lambda leap: leap["drop"])
            E.append(
                entry(
                    row["id"],
                    row["name"],
                    row["to_age_years"],
                    [(row["to_age_years"], [(p, h, w, cs)])],
                    row.get("shoulder", 180.0),
                    ground[row["ground"]] + osm,
                    lip["lat"],
                    lip["lon"],
                    flow=float(row["flow_m3s"]),
                )
            )
    at = 0
    T = []
    for f in FRAMES:
        T.append([at, len(f)])
        at += len(f)
    head = json.dumps(
        dict(profile_points=K, height_step_m=HS, frames=T, falls=E),
        ensure_ascii=False,
        separators=(",", ":"),
    ).encode()
    raw = b"TFFL" + struct.pack("<I", len(head)) + head + b"".join(FRAMES)
    open(D + "work/falls.bin", "wb").write(raw)
    print("bytes", len(raw), "head", len(head))
