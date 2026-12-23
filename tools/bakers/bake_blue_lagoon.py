#!/usr/bin/env python3
"""The Blue Lagoon's shores, lava, barrier and buildings, with the Svartsengi power plant
(`data/landmarks/sites/blue-lagoon.json`).

    PY="uv run --with pyarrow --with shapely --with rasterio --with pillow --with scipy --with requests"
    $PY tools/bakers/bake_blue_lagoon.py fetch CACHE
    $PY tools/bakers/bake_blue_lagoon.py bake CACHE

`fetch` saves one Overture release's water, buildings, paths and pipelines, the Copernicus
30 m heights, and one Landsat scene (May 1992: the old bathing lagoon beside the plant).
`bake` samples them on one 5 m lattice and cuts it into the landmark's adjoining sites.

A stage's ground is four grids of characters, a row to a string from north to south:
`shore` is the signed distance (m) to the nearest shoreline, water negative; `height` the land's
height over the water; `pale` the white silica, land above `PALE` being white; `kind` a letter
for the lava or the water (see `KINDS`). The model cuts its triangles along `shore` and `pale`,
so shores run smoothly through a coarse lattice. Everything is in metres east and south of
ORIGIN; each site's own lists are from its centre.
"""

import argparse
import json
import math
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/bake"))
from timefly_bake.log import traced  # noqa: E402

RELEASE = "2026-12-16.0"
LAYERS = {"buildings": ("building",), "base": ("water", "infrastructure", "land_use"),
          "transportation": ("segment",)}
OUT = ROOT / "data/landmarks/sites/blue-lagoon.json"
ORIGIN = (63.8804, -22.4495)
STEP_M = 5
# [x0, z0, x1, z1] and the stages whose ground the site has.
SITES = {
    "blue-lagoon": ((-210, -335, 530, 285), ("1987", "today")),
    "svartsengi": ((530, -95, 1010, 425), ("1987", "today")),
    "blue-lagoon-north-barrier": ((-390, -535, 330, -335), ("today",)),
    "blue-lagoon-west-barrier": ((-390, -335, -210, 385), ("today",)),
}
WINDOW = (-450, -600, 1070, 490)  # the lattice all sites are cut from
LANDSAT = "LT05_L2SP_220015_19920509_02_T1"
STAC = "https://planetarycomputer.microsoft.com/api/data/v1/item/bbox"
DEM = ("https://copernicus-dem-30m.s3.amazonaws.com/Copernicus_DSM_COG_10_N63_00_W023_00_DEM/"
       "Copernicus_DSM_COG_10_N63_00_W023_00_DEM.tif")
# Characters: 0 to 90 from this one on, leaving out the quote and the backslash.
CODE = [chr(c) for c in range(35, 127) if chr(c) != "\\"]
SHORE_M, HEIGHT_M, SUNK_M, PALE = 0.25, 0.15, 0.6, 45
# m mossy lava, l bare lava, d dark ash and cinders, g the plant's gravel, f the lava of 2023 to
# 2025, e the earth barrier; b the bathing lagoons, w milky blue water, s the whitest pond, a the
# green shallows of the 1990s.
KINDS = "mldgfebwsa"
WATERLINE_DEM_M = 23.2
YARD_M = 2.5
FIRST_STAGE = 1987
# The barrier's crest as the Sentinel-2 pictures of 2025 and 2026 show it.
BARRIER = [(-330, 420), (-300, 350), (-255, 210), (-215, 60), (-190, -40), (-150, -140), (-110, -225),
           (-60, -335), (-10, -405), (70, -470), (190, -528), (340, -575)]
BARRIER_M, CREST_M, FOOT_M = 9.0, 5.0, 24.0
BATHING = ("r17214399", "w947621803")
# The bathing lagoon inside the lake's outline.
BATHING_AT = [(8, 10), (160, 18), (120, 82), (137, 142), (130, 172), (22, 172), (8, 92)]
WHITE_POND = [(120, 40), (345, 40), (345, 280), (120, 280)]

# Survey id: what it is in the model, the height of its walls (m), and the year it opened.
# Heights and the plant's years are read from photographs: data/landmarks/README.md.
BUILDINGS = {
    "w69991144": ("spa", 7.5, 1999), "w660099198": ("retreat", 6.0, 2018),
    "w249143720": ("hotel", 5.0, 2005), "w660096737": ("hotel", 5.0, 2018),
    "w430360950": ("hotel", 4.4, 2005), "w430360951": ("hotel", 5.0, 2005),
    "w430360952": ("hotel", 4.4, 2005), "w422318671": ("lab", 7.0, 2005),
    "w430360953": ("hall", 17.0, 2008), "w430360946": ("hall", 15.0, 1999),
    "w1222687647": ("cooler", 9.0, 1999), "w504839658": ("cooler", 9.0, 2008),
    "w1222687664": ("tank", 9.0, 1999), "w1222687665": ("tank", 9.0, 1999), "w1222687666": ("tank", 9.0, 1999),
    "w504839662": ("hall", 9.0, 1980), "w430360948": ("hall", 10.0, 1977),
    "w430360949": ("hall", 9.0, 1977), "w504839659": ("vault", 10.0, 1980),
}
SMALL = {"spa": ("hut", 3.2, 2007), "plant": ("shed", 4.5, 1980)}
STEPPED_ON = ("footway", "path", "steps")
PATH_M, DECK_M = 2.4, 3.0


def _scale():
    return 111_320 * math.cos(math.radians(ORIGIN[0])), 111_320


def _bounds():
    kx, ky = _scale()
    x0, z0, x1, z1 = WINDOW
    return (ORIGIN[1] + x0 / kx, ORIGIN[0] - z1 / ky, ORIGIN[1] + x1 / kx, ORIGIN[0] - z0 / ky)


def _anchor(site):
    kx, ky = _scale()
    x0, z0, x1, z1 = SITES[site][0]
    return round(ORIGIN[0] - (z0 + z1) / 2 / ky, 6), round(ORIGIN[1] + (x0 + x1) / 2 / kx, 6)


@traced
def fetch(cache):
    import numpy as np
    import pyarrow.compute as pc
    import pyarrow.fs as pafs
    import pyarrow.parquet as pq
    import rasterio
    import requests
    import shapely.wkb
    from rasterio.windows import from_bounds
    from shapely.geometry import mapping

    cache.mkdir(parents=True, exist_ok=True)
    west, south, east, north = _bounds()
    fs = pafs.S3FileSystem(anonymous=True, region="us-west-2")

    def rows(path):
        f = pq.ParquetFile(fs.open_input_file(path))
        names = {f.metadata.schema.column(i).path: i for i in range(f.metadata.num_columns)}
        found = []
        for g in range(f.metadata.num_row_groups):
            group = f.metadata.row_group(g)
            edge = lambda n: group.column(names[f"bbox.{n}"]).statistics
            if (edge("xmin").min > east or edge("xmax").max < west
                    or edge("ymin").min > north or edge("ymax").max < south):
                continue
            t = f.read_row_group(g)
            b = t.column("bbox").combine_chunks()
            mask = pc.and_(
                pc.and_(pc.less_equal(b.field("xmin"), east), pc.greater_equal(b.field("xmax"), west)),
                pc.and_(pc.less_equal(b.field("ymin"), north), pc.greater_equal(b.field("ymax"), south)))
            found += [{"record": (r["sources"][0].get("record_id") or "").split("@")[0], "class": r.get("class"),
                       "geom": mapping(shapely.wkb.loads(r["geometry"]))} for r in t.filter(mask).to_pylist()]
        return found

    for theme, kinds in LAYERS.items():
        for kind in kinds:
            root = f"overturemaps-us-west-2/release/{RELEASE}/theme={theme}/type={kind}"
            files = sorted(i.path for i in fs.get_file_info(pafs.FileSelector(root)) if i.path.endswith("parquet"))
            with ThreadPoolExecutor(24) as pool:
                found = [r for part in pool.map(rows, files) for r in part]
            (cache / f"{kind}.json").write_text(json.dumps(found))
            print(kind, len(found), flush=True)
    with rasterio.open(f"/vsicurl/{DEM}") as d:
        w = from_bounds(west - 0.002, south - 0.001, east + 0.002, north + 0.001, d.transform)
        w = w.round_offsets().round_lengths()
        t = d.window_transform(w)
        np.savez(cache / "dem.npz", h=d.read(1, window=w), t=[t.a, t.c, t.e, t.f])
    box = ",".join(map(str, _bounds()))
    size = f"{WINDOW[2] - WINDOW[0]}x{WINDOW[3] - WINDOW[1]}"
    for name, assets in (("visible", ("red", "green", "blue")), ("infrared", ("swir16", "nir08", "red"))):
        url = (f"{STAC}/{box}/{size}.png?collection=landsat-c2-l2&item={LANDSAT}&"
               + "&".join(f"assets={a}" for a in assets) + "&rescale=7000,25000&nodata=0&resampling=nearest")
        r = requests.get(url, timeout=120)
        r.raise_for_status()
        (cache / f"{name}.png").write_bytes(r.content)


def _noise(xs, zs, size, seed):
    """Smooth value noise in [0, 1] with features about `size` metres wide."""
    import numpy as np

    def at(i, j):
        n = (i.astype(np.int64) * 374761393 + j.astype(np.int64) * 668265263 + seed * 974634777) & 0xFFFFFFFF
        n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF
        return ((n ^ (n >> 16)) & 0xFFFF) / 65535.0

    u, v = xs / size, zs / size
    i, j = np.floor(u), np.floor(v)
    s, t = u - i, v - j
    s, t = s * s * (3 - 2 * s), t * t * (3 - 2 * t)
    return ((at(i, j) * (1 - s) + at(i + 1, j) * s) * (1 - t)
            + (at(i, j + 1) * (1 - s) + at(i + 1, j + 1) * s) * t)


@traced
def bake(cache):
    import numpy as np
    from PIL import Image
    from scipy.ndimage import distance_transform_edt, gaussian_filter, map_coordinates
    from shapely import contains_xy, distance, points, prepare
    from shapely.affinity import affine_transform
    from shapely.geometry import LineString, Polygon, box, shape
    from shapely.ops import unary_union

    kx, ky = _scale()
    lat, lon = ORIGIN

    def layer(kind):
        m = [kx, 0, 0, -ky, -lon * kx, lat * ky]
        return [(r, affine_transform(shape(r["geom"]), m)) for r in json.loads((cache / f"{kind}.json").read_text())]

    def pieces(g, kind):
        return [g] if g.geom_type == kind else [q for p in getattr(g, "geoms", ()) for q in pieces(p, kind)]

    x0, z0, x1, z1 = WINDOW
    xs, zs = np.meshgrid(np.arange(x0, x1 + 1, STEP_M, dtype=float), np.arange(z0, z1 + 1, STEP_M, dtype=float))
    spots = points(xs, zs)

    def signed(g):
        """Metres to the edge of `g`, negative inside."""
        prepare(g)
        return np.where(contains_xy(g, xs, zs), -1.0, 1.0) * distance(g.boundary, spots)

    def beyond(g):
        prepare(g)
        return distance(g, spots)

    def smooth(v, lo, hi):
        t = np.clip((v - lo) / (hi - lo), 0, 1)
        return t * t * (3 - 2 * t)

    window = box(*WINDOW)
    waters = [(r, g) for r, g in layer("water") if r["record"].startswith(("w", "r")) and g.area > 200
              and g.within(window) and g.geom_type.endswith("Polygon")]
    lakes = unary_union([g for _, g in waters])
    plant = unary_union([g for r, g in layer("land_use") if r["record"] == "r9091413"])
    halls = [(r["record"], g) for r, g in layer("building") if g.within(window) and g.area > 40
             and r["record"].startswith(("w", "r"))]

    # The lava's own relief: Copernicus heights over the water, with hummocks it is too coarse for.
    d = np.load(cache / "dem.npz")
    a, c, e, f = d["t"]
    dem = map_coordinates(d["h"], [(lat - zs / ky - f) / e - 0.5, (lon + xs / kx - c) / a - 0.5], order=3, mode="nearest")
    base = np.clip(dem - WATERLINE_DEM_M, 0.0, 7.0) * np.where(xs > 590, 0.45, 1.0)
    humps = 2.6 * _noise(xs, zs, 13, 1) ** 1.6 + 1.9 * _noise(xs + 0.6 * zs, zs, 34, 2) ** 1.5
    fine = 0.5 * _noise(xs, zs, 5.5, 3)

    def old(g):
        return g.centroid.y > 205 and g.within(plant.buffer(5))

    def ground(stage):
        today = stage == "today"
        standing = [g for i, g in halls if today or (BUILDINGS[i][2] <= FIRST_STAGE if i in BUILDINGS else old(g))]
        if today:
            shore = np.clip(signed(lakes), -11, 11)
            white = np.zeros_like(shore)
        else:
            see = lambda n: [gaussian_filter(np.asarray(Image.open(cache / f"{n}.png").convert("RGB"), dtype=float)[..., k], 13)
                             [::STEP_M, ::STEP_M] for k in range(3)]
            (red, _, blue), (far, _, _) = see("visible"), see("infrared")
            pad = lambda v: np.pad(v, ((0, xs.shape[0] - v.shape[0]), (0, xs.shape[1] - v.shape[1])), mode="edge")
            red, blue, far = pad(red), pad(blue), pad(far)
            score = (blue - red) + 0.5 * (90 - far) - 21 + 16 * (_noise(xs, zs, 22, 9) - 0.5)
            score[(zs > 260) | (zs < -130) | (xs < 0) | (xs > 900)] = -20
            wet = score > 0
            # Distance to the contour of `score`, straight from the lattice.
            slope = np.maximum(np.hypot(*np.gradient(score, STEP_M)), 0.4)
            near = -score / slope
            far_off = np.where(wet, -distance_transform_edt(wet), distance_transform_edt(~wet)) * STEP_M
            shore = np.where(np.abs(far_off) <= 1.5 * STEP_M, np.sign(near) * np.minimum(np.abs(near), 7), far_off)
            shore = np.clip(shore, -11, 11)
            white = np.clip((red - 74) * 2.2, 0, 45)
        rim = 1.0 + 6.5 * _noise(xs, zs, 27, 4) ** 2
        pale = np.maximum(PALE + (rim - shore) * 6, white * 2)
        yard = smooth(-signed(plant), -14, 6)
        if not today:
            yard = yard * smooth(zs + 50 * _noise(xs, zs, 40, 17), 185, 200)
        flat = np.clip((pale - PALE) / 25, 0, 1)
        height = (base + humps * (1 - 0.8 * yard) + fine) * (1 - 0.85 * flat)
        height = height * (1 - yard) + YARD_M * yard
        kind = np.where(_noise(xs, zs, 46, 5) + 0.35 * _noise(xs, zs, 9, 6) > 0.62, "l", "m")
        kind = np.where(xs + 150 * _noise(xs, zs, 70, 7) + 0.4 * zs > 690, "d", kind)
        kind = np.where(yard > 0.5, "g", kind)
        pale = np.where((yard > 0.3) & (shore > 5), 0, pale)
        # The hollow round each building, and level ground under the paths.
        if standing:
            off = beyond(unary_union(standing))
            keep = np.where(yard > 0.5, YARD_M, 0.7)
            height = np.where(yard > 0.5, height, keep + (height - keep) * smooth(off, 2, 15))
        trail = [g for _, g in walks] if today else []
        if trail:
            t = smooth(beyond(unary_union(trail)), 2.5, 9)
            level = gaussian_filter(height, 2.4)
            height = level + (height - level) * t
        if today:
            crest = LineString(BARRIER)
            off = beyond(crest) + 3.0 * (_noise(xs, zs, 30, 11) - 0.5)
            outer = contains_xy(Polygon([*BARRIER, (340, -900), (-900, -900), (-900, 420)]), xs, zs)
            flow = 3.4 + 2.4 * _noise(xs, zs, 24, 12) + 1.9 * _noise(xs, zs, 8, 13)
            height = np.where(outer, flow, height)
            kind = np.where(outer, "f", kind)
            wall = BARRIER_M * (1 - np.clip((off - CREST_M) / (FOOT_M - CREST_M), 0, 1)) + 0.4 * _noise(xs, zs, 7, 14)
            on = (wall > height) & (off < FOOT_M)
            height = np.where(on, wall, height)
            kind = np.where(on, "e", kind)
            pale = np.where((on | outer) & (shore > 3), 0, pale)
        # The land climbs from the shore, and sinks into the plain by a ragged outer edge.
        height = np.minimum(height, 0.12 + np.where(shore < 11, np.clip(shore, 0, 11), 99) * (0.55 if today else 0.4) * (1 - 0.75 * flat))
        shoreward = beyond(lakes) if today else np.where(shore < 11, shore, far_off)
        whole = unary_union([box(*r) for r, stages in SITES.values() if stage in stages])
        rag = 4 + (95 * _noise(xs, zs, 85, 8) ** 1.4 + 26 * _noise(xs, zs, 24, 10)) * smooth(shoreward, 14, 70)
        inward = -signed(whole) - rag
        t = smooth(inward, 0, 30)
        # Moss closes over the old lava there, so its colour runs out into the plain's.
        kind = np.where(((kind == "l") | (kind == "d")) & (inward < 12 + 45 * _noise(xs, zs, 18, 18)), "m", kind)
        height = np.where(shore > 0, height * t - SUNK_M * (1 - t), 0)
        water = np.full(xs.shape, "w")
        if today:
            for r, g in waters:
                if r["record"] in BATHING:
                    water = np.where(beyond(g) < 4, "b", water)
            water = np.where(contains_xy(Polygon(WHITE_POND), xs, zs), "s", water)
            water = np.where(contains_xy(Polygon(BATHING_AT), xs, zs), "b", water)
        else:
            water = np.where((xs + 40 * _noise(xs, zs, 25, 15) < 460) & (zs + 60 * _noise(xs, zs, 32, 16) > 135), "a", water)
        kind = np.where(shore > 0, kind, water)
        return shore, height, pale, kind

    walks = []
    for r, g in layer("segment"):
        if r["class"] in STEPPED_ON:
            walks += [(r, l) for l in pieces(g, "LineString") if l.length > 8]
    grids = {s: ground(s) for s in ("1987", "today")}
    encode = lambda v, unit, lo=0.0: np.clip(np.round((v - lo) / unit), 0, 90).astype(int)

    sites = {}
    for site, (rect, stages) in SITES.items():
        ax, az, bx, bz = rect
        cx, cz = (ax + bx) / 2, (az + bz) / 2
        at = lambda x, z: [round(x - cx, 1), round(z - cz, 1)]
        rows = slice((az - z0) // STEP_M, (bz - z0) // STEP_M + 1)
        cols = slice((ax - x0) // STEP_M, (bx - x0) // STEP_M + 1)
        frame = box(*rect)
        out = {"size": [bx - ax, bz - az], "ground": {}, "buildings": [], "paths": [], "pipes": []}
        for stage in stages:
            shore, height, pale, kind = (v[rows, cols] for v in grids[stage])
            text = lambda n: ["".join(CODE[k] for k in row) for row in n]
            # No character may sit on the wrong side of the shore.
            tide = encode(shore, SHORE_M, -11.25)
            tide = np.where((shore > 0) & (tide <= 45), 46, np.where((shore <= 0) & (tide >= 45), 44, tide))
            out["ground"][stage] = {"shore": text(tide), "height": text(encode(height, HEIGHT_M, -SUNK_M)),
                                    "pale": text(encode(pale, 1.0)), "kind": ["".join(r) for r in kind]}
        for record, g in halls:
            if not frame.contains(g.centroid):
                continue
            where = "plant" if g.within(plant.buffer(8)) else "spa"
            kind, high, year = BUILDINGS.get(record) or SMALL[where]
            if record not in BUILDINGS and where == "plant" and not old(g):
                year = 1999
            row = {"kind": kind, "early": year <= FIRST_STAGE, "high": high}
            whole = g.minimum_rotated_rectangle
            if kind in ("hall", "vault", "cooler", "shed", "tank"):
                p = list(whole.exterior.coords)
                long, side = sorted(((p[0], p[1], p[2]), (p[1], p[2], p[3])), key=lambda q: -math.dist(q[0], q[1]))
                turn = math.degrees(math.atan2(long[1][1] - long[0][1], long[1][0] - long[0][0]))
                row["box"] = [*at(whole.centroid.x, whole.centroid.y), round(math.dist(*long[:2]), 1),
                              round(math.dist(*side[:2]), 1), round(turn % 180, 1)]
            else:
                row["blocks"] = []
                for p in pieces(g.simplify(0.4), "Polygon"):
                    parts = [p]
                    if p.interiors:
                        mid = Polygon(p.interiors[0]).centroid.x
                        parts = [q for lo, hi in ((ax - 99, mid), (mid, bx + 99))
                                 for q in pieces(p.intersection(box(lo, az - 99, hi, bz + 99)), "Polygon")]
                    row["blocks"] += [[at(*q) for q in list(q.exterior.coords)[:-1]] for q in parts if q.area > 6]
            out["buildings"].append(row)
        out["buildings"].sort(key=lambda b: (not b["early"], b["kind"], str(b)))
        if "today" in stages:
            for r, g in walks:
                for l in pieces(g.intersection(frame.buffer(-3)), "LineString"):
                    if l.length < 4:
                        continue
                    n = max(1, round(l.length / 4))
                    line = [l.interpolate(k / n, normalized=True) for k in range(n + 1)]
                    wet = [lakes.buffer(0.5).contains(p) for p in line]
                    out["paths"].append({"at": [[*at(p.x, p.y), int(w)] for p, w in zip(line, wet)]})
        for r, g in layer("infrastructure"):
            if r["class"] == "pipeline":
                for l in pieces(g.intersection(frame.buffer(-3)), "LineString"):
                    if l.length > 12:
                        out["pipes"].append([at(*p) for p in l.simplify(0.5).coords])
        out["pipes"].sort()
        sites[site] = out
        print(site, "anchor", _anchor(site), "size", out["size"], "buildings", len(out["buildings"]),
              "paths", len(out["paths"]), "pipes", len(out["pipes"]))
    OUT.write_text(json.dumps({
        "source": f"OpenStreetMap contributors (ODbL 1.0) through Overture Maps {RELEASE}; Copernicus DEM GLO-30 "
                  f"(DLR, Airbus, ESA); Landsat 5 {LANDSAT} (USGS)",
        "sites": sites}, separators=(",", ":"), ensure_ascii=False) + "\n")
    print(OUT, OUT.stat().st_size)


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("step", choices=("fetch", "bake"))
    parser.add_argument("cache", type=Path)
    args = parser.parse_args()
    (fetch if args.step == "fetch" else bake)(args.cache)


if __name__ == "__main__":
    main()
