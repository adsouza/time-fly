"""Measure both routed networks on a WGS84 globe, then draw comparable maps."""

import sys
import json
import subprocess
import csv
from pathlib import Path
import numpy as np
import pyproj
from scipy.spatial import cKDTree
import shapely as s
from PIL import Image, ImageDraw, ImageFont

out = Path(sys.argv[1])
eurasia = "--eurasia" in sys.argv[2:]
africa = "--africa" in sys.argv[2:]
land = s.from_wkb((out / "island.wkb").read_bytes())
s.prepare(land)
geo = pyproj.Geod(ellps="WGS84")
earth = pyproj.Transformer.from_crs(4979, 4978, always_xy=True)
view = pyproj.Transformer.from_crs(
    4326,
    (
        "+proj=laea +lat_0=50 +lon_0=85 +datum=WGS84 +units=km"
        if eurasia
        else "+proj=laea +lat_0=1 +lon_0=18 +datum=WGS84 +units=km"
        if africa
        else "+proj=laea +lat_0=-20 +lon_0=-60 +datum=WGS84 +units=km"
    ),
    always_xy=True,
)


def xyz(p):
    return np.column_stack(earth.transform(p[:, 0], p[:, 1], np.zeros(len(p)))) / 1000


def sample(lines):
    # Selection is upstream of sampling: no second land clip at the estuary.
    lines = np.asarray(lines)
    pts, idx = s.get_coordinates(s.segmentize(lines, 0.0022), return_index=True)
    k = np.flatnonzero(idx[:-1] == idx[1:])
    left, right = pts[k], pts[k + 1]
    mid = (left + right) * 0.5
    w = np.linalg.norm(xyz(left) - xyz(right), axis=1)
    return mid, w


def graph(name):
    edges = {}
    for row in (out / f"{name}.0.tsv").read_text().splitlines():
        i, x, y, u, v, q, t = row.split(maxsplit=6)
        x, y, u, v = map(float, (x, y, u, v))
        if abs(u - x) > 180:
            u += 360 if u < x else -360
        edges[int(i)] = (
            int(t[6:-1]) if t.startswith("River") else t.split("(")[0],
            x,
            y,
            u,
            v,
        )

    def terminal(k):
        path = set()
        while isinstance(edges[k][0], int):
            assert k not in path, "routing cycle"
            path.add(k)
            k = edges[k][0]
        return k

    # Keep complete paths seeded by land, including downstream water-only links.
    west,south,east,north=land.bounds
    selected = set()
    for k, (_, x, y, u, v) in edges.items():
        if max(x,u)<west or min(x,u)>east or max(y,v)<south or min(y,v)>north:
            continue
        if not (
            s.contains_xy(land, x, y)
            or s.intersects(land, s.LineString([(x, y), (u, v)]))
        ):
            continue
        while k not in selected:
            selected.add(k)
            if not isinstance(edges[k][0], int):
                break
            k = edges[k][0]
    lines = [
        s.LineString([edges[i][1:3], edges[i][3:5]])
        for i in sorted(selected)
        if edges[i][1:3] != edges[i][3:5]
    ]
    ends = {
        terminal(k) for k, (_, x, y, *_) in edges.items() if s.contains_xy(land, x, y)
    }
    print(
        name,
        "termini",
        {
            t: sum(edges[k][0] == t for k in ends)
            for t in ["Ocean", "Lake", "Sink", "Ice"]
        },
    )
    ids = sorted(selected)
    tree = s.STRtree([s.LineString([edges[i][1:3], edges[i][3:5]]) for i in ids])
    checks = json.loads((out / "checks.json").read_text())
    reach_ids = json.loads((out / "check_ids.json").read_text())
    deltas = json.loads(
        Path(
            "crates/timefly/tests/fixtures/hydro_reference/delta_mouths.json"
        ).read_text()
    )
    targets = {
        d["reach"]: [(label, tuple(reversed(coord))) for label, coord in d["mouths"]]
        for d in deltas.values()
    }
    raw = near = 0
    audit = []
    passed = set()
    for reach, ((x, y), mouth) in zip(reach_ids, checks, strict=True):
        record = dict(reach=reach, raw=False, accepted=False)
        audit.append(record)
        # Local metric around the upstream probe, then geodesic distance at the mouth.
        candidates = tree.query(s.box(x - 0.25, y - 0.15, x + 0.25, y + 0.15))
        if not len(candidates):
            continue
        scale = np.array(
            [geo.inv(x, y, x + 0.001, y)[2], geo.inv(x, y, x, y + 0.001)[2]]
        )
        local = s.transform(tree.geometries[candidates], lambda p: (p - [x, y]) * scale)
        distances = s.distance(s.Point(0, 0), local)
        if distances.min() > 10:
            continue
        near += 1
        k = terminal(ids[candidates[distances.argmin()]])
        if edges[k][0] != "Ocean":
            continue
        endpoint = edges[k][3:5]
        raw_km = geo.inv(*mouth, *endpoint)[2] / 1000
        raw += int(raw_km <= 20)
        options = targets.get(reach, [("HydroRIVERS", mouth)])
        km, label = min(
            (geo.inv(*at, *endpoint)[2] / 1000, label) for label, at in options
        )
        record.update(
            raw=raw_km <= 20, accepted=km <= 20, raw_km=raw_km, km=km, nearest=label
        )
        if km <= 20:
            passed.add(reach)
    (out / f"{name}.outlets.json").write_text(json.dumps(audit, indent=2))
    print(
        name, "outlets", len(passed), "of", len(checks), "unadjusted", raw, "near", near
    )
    return sample(lines), passed


def compare(name, a, b):
    pts, w = a
    tree = cKDTree(xyz(b[0]))
    dist = np.concatenate(
        [tree.query(xyz(chunk))[0] for chunk in np.array_split(pts, 32)]
    )
    print(
        name,
        round(w.sum(), 1),
        [
            (k, round(float(100 * w[dist <= k].sum() / w.sum()), 2))
            for k in (1, 2, 5, 10, 20)
        ],
        flush=True,
    )
    if africa:
        x, y = pts.T
        west = (x >= -18) & (x <= 10) & (y >= 4) & (y <= 12)
        print(
            "West Africa",
            name,
            "km",
            round(w[west].sum(), 1),
            "within 5 km",
            round(100 * w[west & (dist <= 5)].sum() / w[west].sum(), 2),
        )
    return np.digitize(dist, [2, 5, 10])


ref = sample(s.get_parts(s.from_wkb((out / "reference.wkb").read_bytes())))
results = []
for name in ["baseline", "prototype"]:
    sim, passed = graph(name)
    if name == "baseline":
        previous = passed
    else:
        print("outlet gains", len(passed - previous), "losses", len(previous - passed))
    cat = compare(name, sim, ref)
    compare("coverage", ref, sim)
    results.append((*sim, cat))
baseline_tables=out/"baseline_tables"
for folder in [baseline_tables if baseline_tables.exists() else Path("data/hydrology"), out / "data/hydrology"]:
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
txt(
    48,
    52,
    "Eurasia’s rivers"
    if eurasia
    else "Africa’s rivers"
    if africa
    else "South America’s rivers",
    46,
    ink,
    "Georgia",
)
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
for j, (mid, w, cat) in enumerate(results):
    x = 40 + 930 * j
    rect(x, 143, x + 910, 1092, "#e3edf0")

    scale, dx, dy = (
        (0.061, 468, 537)
        if eurasia
        else (0.099, 455, 656)
        if africa
        else (0.108, 424, 652)
    )

    def xy(q):
        return np.round((np.asarray(q) * [scale, -scale] + [x + dx, dy]) * S).astype(
            int
        )

    for poly in s.get_parts(land):
        if poly.area < 0.0005 or (not eurasia and poly.bounds[2] < -95):
            continue
        d.polygon(
            list(map(tuple, xy(np.column_stack(view.transform(*poly.exterior.xy))))),
            fill="#fffef8",
            outline="#91abb3",
            width=2,
        )
    # Sample spacing is under 0.03 output pixels. Draw each occupied subpixel once.
    px = xy(np.column_stack(view.transform(*mid.T)))
    for i, c in enumerate(colors):
        ix = np.unique(px[cat == i] @ np.array([1, 1920 * S]))
        for z in ix.tolist():
            yy, xx = divmod(z, 1920 * S)
            d.ellipse((xx - 1, yy - 1, xx + 1, yy + 1), fill=c)
    txt(
        x + 28,
        184,
        ["Curated baseline", "Hybrid routing"][j] if "--hybrid" in sys.argv else ["Current simulation", "HydroRIVERS prototype"][j],
        31,
        ink,
        "Georgia",
    )
    txt(x + 28, 222, f"{w.sum():,.0f} km of channels", 21, sub)
    pct = 100 * w[cat < 2].sum() / w.sum()
    label_x = x + 30 if africa or eurasia else x + 596
    txt(label_x, 862, f"{pct:.1f}%", 52, ink, "Georgia")
    txt(label_x, 911, "of length within 5 km of", 21)
    txt(label_x, 939, "a HydroRIVERS channel", 21)
    xp = label_x
    for i, c in enumerate(colors):
        length = 265 * w[cat == i].sum() / w.sum()
        rect(xp, 973, xp + length, 985, c)
        xp += length
    rect(x + 30, 1043, x + 30 + 1000 * scale, 1046, ink)
    txt(x + 152, 1044, "1,000 km", 17, sub)
txt(
    43,
    1129,
    "Both maps show simulated channels. The second map uses HydroRIVERS for routing, so the distances measure agreement with its input.",
    20,
)
txt(
    43,
    1168,
    "Time Fly continental graph including mapped courses   ·   HydroRIVERS v1.0 (HydroSHEDS, Lehner & Grill)   ·   Natural Earth   ·   Lambert azimuthal equal-area",
    18,
    sub,
)
im = im.resize((1920, 1200), Image.Resampling.LANCZOS)
im.save(
    out
    / (
        "eurasia-prototype.png"
        if eurasia
        else "africa-prototype.png"
        if africa
        else "south-america-prototype.png"
    )
)
if africa:
    # The original West Africa window, with the unsimplified reference underneath.
    im = Image.new("RGB", (1920 * S, 1200 * S), "#f7f7f2")
    d = ImageDraw.Draw(im)
    txt(44, 45, "West Africa’s coastal rivers", 40, ink, "Georgia")
    txt(
        44,
        92,
        "Gray lines show HydroRIVERS. Color shows the distance from each simulated channel to the reference.",
        19,
        sub,
    )
    for i, (col, label) in enumerate(
        zip(colors, ["0–2 km", "2–5 km", "5–10 km", "Over 10 km"])
    ):
        x = 1110 + i * 192
        rect(x, 50, x + 33, 57, col)
        txt(x + 44, 54, label, 20)
    region = s.intersection(land, s.box(-18, 4, 10, 12))

    def within(p):
        xx, yy = p.T
        return (xx >= -18) & (xx <= 10) & (yy >= 4) & (yy <= 12)

    for j, (mid, w, cat) in enumerate(results):
        top = 138 + j * 522
        rect(40, top, 1880, top + 510, "#e3edf0")

        def local(p):
            return np.rint(
                ((np.asarray(p) - [-18, 12]) * [1840 / 28, -510 / 8] + [40, top]) * S
            ).astype(int)

        for poly in s.get_parts(region):
            if poly.geom_type == "Polygon":
                d.polygon(
                    list(map(tuple, local(poly.exterior.coords))),
                    fill="#fffef8",
                    outline="#91abb3",
                    width=2,
                )

        def dots(pts, c, r):
            for z in np.unique(local(pts) @ np.array([1, 1920 * S])).tolist():
                yy, xx = divmod(z, 1920 * S)
                d.ellipse((xx - r, yy - r, xx + r, yy + r), fill=c)

        dots(ref[0][within(ref[0])], "#a7adb7", 2)
        subset = within(mid)
        for i, c in enumerate(colors):
            dots(mid[subset & (cat == i)], c, 3)
        pct = 100 * w[subset & (cat < 2)].sum() / w[subset].sum()
        txt(
            70,
            top + 396,
            ["Curated baseline", "Hybrid routing"][j] if "--hybrid" in sys.argv else ["Current simulation", "HydroRIVERS prototype"][j],
            29,
            ink,
            "Georgia",
        )
        txt(70, top + 442, f"{pct:.1f}% within 5 km of HydroRIVERS", 22, sub)
        for lon, lat, label in [
            (-13.23, 8.48, "Freetown"),
            (-10.8, 6.31, "Monrovia"),
            (-4.02, 5.32, "Abidjan"),
            (-0.19, 5.56, "Accra"),
            (3.39, 6.45, "Lagos"),
        ]:
            xx, yy = local([lon, lat])
            d.ellipse(
                (xx - 10, yy - 10, xx + 10, yy + 10), fill=ink, outline="white", width=3
            )
            d.text(
                (xx, yy + 20),
                label,
                font=ImageFont.truetype(
                    "/System/Library/Fonts/Supplemental/Arial.ttf", S * 17
                ),
                fill=ink,
                anchor="mt",
                stroke_width=4,
                stroke_fill="#e3edf0",
            )
    im.resize((1920, 1200), Image.Resampling.LANCZOS).save(
        out / "west-africa-prototype.png"
    )
with (out / "measurements.csv").open("w") as f:
    writer = csv.writer(f)
    writer.writerow(
        "pair variant pass_seconds course_seconds global_nodes peak_rss_bytes peak_footprint_bytes instructions".split()
    )
    for i in range(13):
        for v in ["prototype", "baseline"] if i % 2 else ["baseline", "prototype"]:
            report = (out / f"{v}.{i}.time").read_text().splitlines()
            writer.writerow(
                [
                    i,
                    v,
                    *(out / f"{v}.{i}.stats").read_text().split(),
                    *[
                        next(row.split()[0] for row in report if key in row)
                        for key in [
                            "maximum resident",
                            "peak memory footprint",
                            "instructions retired",
                        ]
                    ],
                ]
            )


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
