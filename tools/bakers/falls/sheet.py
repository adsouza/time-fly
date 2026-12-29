"""A look at a patch: its ground, water, flow and curtains, into png/."""

from frame import *
import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.colors import LightSource
from timefly_bake.log import traced


@traced
def view(p, h, w, cs, name, box=None, lev=10):
    b = box or (p.u[0], p.u[-1], p.v[0], p.v[-1])
    W = 12
    fig = plt.figure(figsize=(W, min(W * (b[3] - b[2]) / (b[1] - b[0]), 13)))
    ax = fig.add_axes([0.05, 0.05, 0.94, 0.94])
    ext = [p.u[0] - p.st / 2, p.u[-1] + p.st / 2, p.v[-1] + p.st / 2, p.v[0] - p.st / 2]
    rgb = LightSource(315, 45).shade(
        h, cmap=plt.cm.terrain, vert_exag=1.5, dx=p.st, dy=p.st, blend_mode="soft"
    )[..., :3]
    t = w.lvl - h
    wet = np.nan_to_num(t, nan=-1) > 0
    sp = np.hypot(w.fu, w.fv)
    rgb[wet] = np.array([0.1, 0.3, 0.8]) * (1 - np.clip(sp[wet] / 7, 0, 1))[:, None] + np.clip(
        sp[wet] / 7, 0, 1
    )[:, None] * np.array([0.9, 0.95, 1])
    ax.imshow(rgb, extent=ext)
    ax.contour(
        p.u,
        p.v,
        h,
        levels=np.arange(int(np.nanmin(h) / lev) * lev, np.nanmax(h), lev),
        colors="k",
        linewidths=0.3,
    )
    s = max(1, int((b[1] - b[0]) / p.st / 45))
    m = wet[::s, ::s] & (sp[::s, ::s] > 0)
    ax.quiver(
        p.U[::s, ::s][m],
        p.V[::s, ::s][m],
        w.fu[::s, ::s][m],
        w.fv[::s, ::s][m],
        angles="xy",
        color="orange",
        width=0.0012,
        scale=200,
    )
    for r in cs:
        q = np.array([(x * p.st + p.u[0], y * p.st + p.v[0]) for x, y, *_ in r])
        ax.plot(*q.T, "r-", lw=1.5)
        e = np.array(
            [
                (
                    (x + nx * pr[-1][0] / p.st) * p.st + p.u[0],
                    (y + ny * pr[-1][0] / p.st) * p.st + p.v[0],
                )
                for x, y, nx, ny, pr in r
            ]
        )
        ax.plot(*e.T, "m-", lw=1)
    ax.set_xlim(b[0], b[1])
    ax.set_ylim(b[3], b[2])
    plt.savefig(D + f"png/{name}.png", dpi=75)
    plt.close()
