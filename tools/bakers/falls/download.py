"""What the falls are baked from, into the working folder: the ground (USGS 3DEP 1/3 arc-second, Copernicus
GLO-30, ArcticDEM) and OpenStreetMap's water and land (Overture 2026-12-16)."""

import json, os, sys, urllib.request

import numpy as np, rasterio
import pyarrow.compute as pc, pyarrow.dataset as ds, pyarrow.fs as fs
from rasterio.warp import transform_bounds
from rasterio.windows import from_bounds
from shapely import from_wkb
from shapely.geometry import mapping

from frame import D
from timefly_bake.log import traced

os.environ.update(
    AWS_NO_SIGN_REQUEST="YES",
    GDAL_DISABLE_READDIR_ON_OPEN="EMPTY_DIR",
    GDAL_HTTP_MAX_RETRY="5",
    GDAL_HTTP_RETRY_DELAY="3",
)
if "SSL_CERT_FILE" in os.environ:
    os.environ["CURL_CA_BUNDLE"] = os.environ["SSL_CERT_FILE"]


@traced
def glo(lat, lon):
    """The GLO-30 tile whose south-west corner is lat, lon."""
    ns = f"{'N' if lat >= 0 else 'S'}{abs(lat):02d}_00"
    ew = f"{'E' if lon >= 0 else 'W'}{abs(lon):03d}_00"
    n = f"Copernicus_DSM_COG_10_{ns}_{ew}_DEM"
    return f"https://copernicus-dem-30m.s3.amazonaws.com/{n}/{n}.tif"


@traced
def usgs(n):
    return f"https://prd-tnm.s3.amazonaws.com/StagedProducts/Elevation/13/TIFF/current/{n}/USGS_13_{n}.tif"


ARCTIC = "https://pgc-opendata-dems.s3.us-west-2.amazonaws.com/arcticdem/mosaics/v4.1/2m/"
# name: (url, west, south, east, north)
GROUND = {
    "niagara": (usgs("n44w080"), -79.10, 43.04, -79.0005, 43.19),
    "yosemite": (usgs("n38w120"), -119.70, 37.68, -119.50, 37.80),
    "victoria": (glo(-18, 25), 25.76, -18.00, 25.92, -17.86),
    "iguazu": (glo(-26, -55), -54.52, -25.76, -54.38, -25.60),
    "angel": (glo(5, -63), -62.65, 5.80, -62.40, 5.9995),
    "kaieteur": (glo(5, -60), -59.55, 5.10, -59.40, 5.28),
    "gullfoss": (None, -20.20, 64.28, -20.05, 64.36),
}
# Whole tiles for the broad rivers above Niagara, Victoria and Iguazu (upstream.py).
TILES = [(42, -79), (42, -80), (43, -79), (43, -80)]
TILES += [(-18, 25), (-18, 26), (-19, 25), (-19, 26), (-26, -55)]
OVERTURE = "overturemaps-us-west-2/release/2026-12-16.0/theme=base/type="
BOX = {
    "iguazu": (-54.52, -25.78, -54.36, -25.52),
    "angel": (-62.62, 5.88, -62.42, 6.10),
    "yosemite": (-119.72, 37.68, -119.50, 37.78),
    "gullfoss": (-20.20, 64.24, -20.05, 64.38),
    "niagara": (-79.10, 42.98, -78.98, 43.27),
    "victoria": (25.75, -18.05, 25.98, -17.80),
    "kaieteur": (-59.56, 5.10, -59.40, 5.28),
}


@traced
def arctic(b):
    """The ArcticDEM tile holding a box of EPSG:3413: 100 km tiles from -4,000 km, each split in 2 x 2."""
    (col, x), (row, y) = (divmod(v + 4e6, 1e5) for v in b[:2])
    n = f"{int(row) + 1:02d}_{int(col) + 1:02d}"
    return ARCTIC + f"{n}/{n}_{int(y // 5e4) + 1}_{int(x // 5e4) + 1}_2m_v4.1_dem.tif"


@traced
def ground(n):
    url, *box = GROUND[n]
    if url is None:
        url = arctic(transform_bounds("EPSG:4326", "EPSG:3413", *box))
    with rasterio.open("/vsicurl/" + url) as d:
        if d.crs.to_epsg() == 3413:
            box = transform_bounds("EPSG:4326", d.crs, *box)
        win = from_bounds(*box, d.transform).round_offsets().round_lengths()
        win = win.intersection(rasterio.windows.Window(0, 0, d.width, d.height))
        a = d.read(1, window=win).astype("float32")
        how = dict(driver="GTiff", height=a.shape[0], width=a.shape[1], count=1, dtype="float32")
        how.update(crs=d.crs, transform=d.window_transform(win), compress="deflate")
        with rasterio.open(D + f"dem/{n}.tif", "w", **how) as o:
            o.write(a, 1)
    print(n, a.shape, np.nanmax(a), flush=True)


@traced
def within(box):
    w, s, e, n = box
    f = pc.field
    return (
        (f("bbox", "xmin") < e)
        & (f("bbox", "xmax") > w)
        & (f("bbox", "ymin") < n)
        & (f("bbox", "ymax") > s)
    )


@traced
def overture(t):
    s3 = fs.S3FileSystem(anonymous=True, region="us-west-2")
    d = ds.dataset(OVERTURE + t + "/", filesystem=s3, format="parquet")
    some = None
    for box in BOX.values():
        some = within(box) if some is None else some | within(box)
    cols = ["id", "geometry", "subtype", "class", "names", "source_tags", "sources", "bbox"]
    out = {k: [] for k in BOX}
    for r in d.to_table(filter=some, columns=cols).to_pylist():
        b = r["bbox"]
        q = dict(subtype=r["subtype"], name=(r["names"] or {}).get("primary"))
        q.update({"class": r["class"], "tags": dict(r["source_tags"] or [])})
        q["src"] = (r["sources"] or [{}])[0].get("record_id")
        f = dict(type="Feature", geometry=mapping(from_wkb(r["geometry"])), properties=q)
        for k, (w, s, e, n) in BOX.items():
            if b["xmin"] < e and b["xmax"] > w and b["ymin"] < n and b["ymax"] > s:
                out[k].append(f)
    for k, v in out.items():
        with open(D + f"osm/ov_{k}_{t}.json", "w") as o:
            json.dump({"type": "FeatureCollection", "features": v}, o)
        print(t, k, len(v), flush=True)


if __name__ == "__main__":
    for f in ("dem", "tiles", "osm", "work", "png"):
        os.makedirs(D + f, exist_ok=True)
    for name in sys.argv[1:] or GROUND:
        ground(name)
    if len(sys.argv) < 2:
        for at in TILES:
            url = glo(*at)
            urllib.request.urlretrieve(url, D + "tiles/" + url.rsplit("/", 1)[1])
        overture("water")
        overture("land")
