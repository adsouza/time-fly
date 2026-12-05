"""Compare the actual simulated graph in both builds to unsimplified HydroRIVERS."""

from pathlib import Path
import sys
import subprocess
import json
import numpy as np
import shapely as s
import pyproj
from PIL import Image, ImageDraw, ImageFont

out = Path(sys.argv[1])
isle = s.from_wkb((out / "island.wkb").read_bytes())
tr = pyproj.Transformer.from_crs(
    4326, "+proj=aeqd +lat_0=0 +lon_0=100.65 +datum=WGS84 +units=km", always_xy=True
)


def proj(a):
    return s.transform(a, tr.transform, interleaved=False)


def clip(lines):
    parts = s.get_parts(s.intersection(lines, isle))
    return proj(parts[s.length(parts) > 0])


H = clip(s.get_parts(s.from_wkb((out / "reference.wkb").read_bytes())))


def graph(variant):
    lines = []
    edges = {}
    for line in (out / f"{variant}.0.tsv").read_text().splitlines():
        i, x, y, u, v, q, t = line.split(maxsplit=6)
        x, y, u, v, q = map(float, (x, y, u, v, q))
        edges[int(i)] = (
            int(t[6:-1]) if t.startswith("River") else t.split("(")[0],
            x,
            y,
            u,
            v,
            q,
        )
        if (x, y) != (u, v):
            lines.append(s.LineString([(x, y), (u, v)]))
    ends = {}
    for k, (_, x, y, *_) in edges.items():
        if not s.contains_xy(isle, x, y):
            continue
        path = set()
        while isinstance(edges[k][0], int):
            assert k not in path, "drainage loop"
            path.add(k)
            k = edges[k][0]
        ends[k] = edges[k][0]
    print(
        variant,
        "terminal nodes",
        {t: list(ends.values()).count(t) for t in set(ends.values())},
    )
    # Require a nearby channel upstream AND the right coastal destination.
    ids = list(edges)
    tree = s.STRtree(proj([s.LineString([edges[i][1:3], edges[i][3:5]]) for i in ids]))
    checks = json.loads((out / "checks.json").read_text())
    hits = near = 0
    for probe, mouth in checks:
        point = proj(s.Point(probe))
        j = tree.nearest(point)
        if s.distance(point, tree.geometries[j]) > 10:
            continue
        near += 1
        k = ids[j]
        path = set()
        while isinstance(edges[k][0], int):
            assert k not in path
            path.add(k)
            k = edges[k][0]
        if (
            edges[k][0] == "Ocean"
            and s.distance(proj(s.Point(mouth)), proj(s.Point(edges[k][3:5]))) <= 20
        ):
            hits += 1
    print("mouth checks", hits, "of", len(checks), "near channel", near)
    return clip(lines)


def compare(a, b):
    pts, idx = s.get_coordinates(s.segmentize(a, 0.25), return_index=True)
    z = np.flatnonzero(idx[1:] == idx[:-1])
    a0 = pts[z]
    a1 = pts[z + 1]
    w = np.linalg.norm(a0 - a1, axis=1)
    order, dist = s.STRtree(b).query_nearest(
        s.points((a0 + a1) / 2), return_distance=True, all_matches=False
    )
    assert np.array_equal(order[0], np.arange(len(w)))
    print(
        len(a),
        w.sum(),
        [
            (k, float(round(w[dist <= k].sum() / w.sum() * 100, 2)))
            for k in [1, 2, 5, 10, 20]
        ],
    )
    return a0, a1, np.digitize(dist, [2, 5, 10]), w


G = graph("baseline")
P = graph("prototype")
A, B = compare(G, H), compare(P, H)
compare(H, G)
compare(H, P)
for folder in [Path("data/hydrology"), out / "data/hydrology"]:
    raw = compressed = 0
    for file in ["rivers_today.json", "ridged_steps.bin", "course_floors.bin"]:
        path = folder / file
        raw += path.stat().st_size
        compressed += len(
            subprocess.check_output(["brotli", "-q", "6", "-c", str(path)])
        )
    print(folder, raw, compressed)

S = 3
im = Image.new("RGB", (1920 * S, 1200 * S), "#f7f7f2")
d = ImageDraw.Draw(im)
ink = "#132f40"
sub = "#465f6c"


def txt(x, y, t, n=20, c=ink, font="Arial", anchor="lm"):
    d.text(
        (round(x * S), round(y * S)),
        t,
        font=ImageFont.truetype(
            "/System/Library/Fonts/Supplemental/" + font + ".ttf", round(n * S)
        ),
        fill=c,
        anchor=anchor,
    )


def rect(x, y, u, v, c):
    d.rectangle(tuple(round(k * S) for k in (x, y, u, v)), c)


colors = ["#00665c", "#38a99d", "#e99620", "#b72f54"]
txt(48, 52, "Sumatra’s rivers", 46, ink, "Georgia")
txt(
    49,
    102,
    "Time Fly and HydroRIVERS v1.0   /   Present day   /   Mean discharge ≥ 20 m³/s",
    21,
    sub,
)
txt(1090, 39, "DISTANCE TO THE NEAREST HYDRORIVERS CHANNEL", 17, sub, "Arial Bold")
for i, (col, name) in enumerate(
    zip(colors, ["0–2 km", "2–5 km", "5–10 km", "Over 10 km"])
):
    x = 1090 + i * 199
    rect(x, 79, x + 35, 87, col)
    txt(x + 47, 83, name, 21)
for j, (aa, bb, cat, w) in enumerate([A, B]):
    x = 40 + 930 * j
    cx = x + 455
    cy = 638
    rect(x, 143, x + 910, 1092, "#e3edf0")

    def xy(q):
        return np.round((np.asarray(q) * [0.678, -0.678] + [cx, cy]) * S).astype(int)

    poly = proj(isle)
    d.polygon(
        list(map(tuple, xy(poly.exterior.coords))),
        fill="#fffef8",
        outline="#91abb3",
        width=S,
    )

    def at(lon, lat):
        return tuple(xy(tr.transform(lon, lat)) / S)

    for i in [0, 1, 2, 3]:
        for a, b in zip(xy(aa[cat == i]), xy(bb[cat == i])):
            d.line([tuple(a), tuple(b)], colors[i], width=6)
            d.ellipse((b[0] - 2, b[1] - 2, b[0] + 2, b[1] + 2), fill=colors[i])
    txt(
        x + 884,
        181,
        ["Current simulation", "HydroRIVERS prototype"][j],
        29,
        ink,
        "Georgia",
        "rm",
    )
    txt(x + 884, 222, f"{w.sum():,.0f} km of channels", 21, sub, "Arial", "rm")
    pct = 100 * w[cat < 2].sum() / w.sum()
    txt(x + 28, 835, f"{pct:.1f}%", 51, ink, "Georgia")
    txt(x + 30, 881, "of length within 5 km of", 21)
    txt(x + 30, 909, "a HydroRIVERS channel", 21)
    xp = x + 30
    for i, col in enumerate(colors):
        length = 320 * w[cat == i].sum() / w.sum()
        rect(xp, 943, xp + length, 955, col)
        xp += length
    for lon, lat, name, off in [
        (95.32, 5.55, "Banda Aceh", (16, -9)),
        (100.36, -0.95, "Padang", (-12, 16)),
        (104.75, -2.99, "Palembang", (12, 0)),
        (98.67, 3.59, "Medan", (16, -12)),
    ]:
        xx, yy = at(lon, lat)
        d.ellipse(
            ((xx - 4) * S, (yy - 4) * S, (xx + 4) * S, (yy + 4) * S),
            fill=ink,
            outline="white",
            width=S,
        )
        d.text(
            ((xx + off[0]) * S, (yy + off[1]) * S),
            name,
            font=ImageFont.truetype(
                "/System/Library/Fonts/Supplemental/Arial.ttf", 17 * S
            ),
            fill=ink,
            anchor="rm" if off[0] < 0 else "lm",
            stroke_width=2 * S,
            stroke_fill="#f8faf6",
        )
    rect(x + 30, 1043, x + 165.6, 1046, ink)
    txt(x + 178, 1044, "200 km", 17, sub)
txt(
    43,
    1129,
    "Both maps show simulated channels. The prototype uses the reference data for routing, so proximity measures fit to the input, not independent accuracy.",
    20,
)
txt(
    43,
    1168,
    "Sumatra mainland only   ·   Time Fly continental river graph, including mapped courses   ·   HydroRIVERS v1.0 (HydroSHEDS, Lehner & Grill)   ·   Natural Earth coastline",
    18,
    sub,
)
im = im.resize((1920, 1200), Image.Resampling.LANCZOS)
im.save(out / "sumatra-prototype.png")


def stats(variant):
    rows = []
    for i in range(1, 13):
        t, b, _ = map(float, (out / f"{variant}.{i}.stats").read_text().split())
        report = (out / f"{variant}.{i}.time").read_text().splitlines()

        def field(key):
            return int(next(line for line in report if key in line).split()[0])

        rows.append(
            [
                t,
                b * 1000,
                field("maximum resident set size") / 2**20,
                field("peak memory footprint") / 2**20,
                field("instructions retired") / 1e9,
            ]
        )
    a = np.array(rows)
    print(
        variant, "pass s, course ms, peak RSS MiB, footprint MiB, billion instructions"
    )
    print("median", np.median(a, axis=0), "range", a.min(axis=0), a.max(axis=0))
    return a


base = stats("baseline")
proto = stats("prototype")
print("paired median %", np.median(100 * (proto / base - 1), axis=0))
