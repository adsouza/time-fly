"""Add display-only Amazon distributaries to a South America prototype bake."""

import json
from pathlib import Path
import sys
import numpy as np
from pyproj import Geod
import shapely as s
from shapely.ops import substring
from PIL import Image, ImageDraw, ImageFont
import rasterio
from rasterio.windows import Window

out = Path(sys.argv[1])
tiles = Path(sys.argv[2])
source = json.loads(Path(__file__).with_name("amazon-osm.geojson").read_text())
courses = json.loads((out / "prototype.json").read_text())["rivers"]
reach = 60443230
ids = json.loads((out / "check_ids.json").read_text())
end = json.loads((out / "checks.json").read_text())[ids.index(reach)][1]
(river,) = [
    s.LineString([(x, y) for y, x in c["points"]])
    for c in courses
    if c["points"][-1] == [round(v, 3) for v in reversed(end)]
]


def channel(name):
    parts = [
        s.geometry.shape(f["geometry"])
        for f in source["features"]
        if f["properties"]["channel"] == name
    ]
    line = s.line_merge(s.MultiLineString(parts), directed=True)
    assert line.geom_type == "LineString" and line.is_simple
    return line


north = channel("North")
south = channel("South")
junction = river.intersection(north)
assert junction.geom_type == "Point"
north = substring(north, north.project(junction), north.length)
# Connect to the nearest mapped South Channel vertex, preserving its original course.
tip = s.Point(river.coords[-1])
v = min(south.coords, key=lambda p: s.Point(p).distance(tip))
join = s.LineString([tip, v])
assert join.length < 0.02
south = substring(south, south.project(s.Point(v)), south.length)
split = river.project(junction)
geo = Geod(ellps="WGS84")
segments = [
    ("HydroRIVERS", substring(river, 0, split)),
    ("HydroRIVERS", substring(river, split, river.length)),
    ("North", north),
    ("Join", join),
    ("South", south),
]
features = []
for name, line in segments:
    km = geo.geometry_length(line) / 1000
    print(name, round(km, 2), line.coords[-1])
    features.append(
        dict(
            type="Feature",
            properties=dict(
                channel=name,
                length_km=round(km, 3),
                source={
                    "Join": "Interpolated",
                    "HydroRIVERS": "HydroRIVERS v1, baked",
                }.get(name, "OpenStreetMap"),
            ),
            geometry=line.__geo_interface__,
        )
    )
assert segments[0][1].coords[-1] == segments[1][1].coords[0]
assert junction.distance(s.Point(north.coords[0])) < 1e-10
# Make junction coordinates exactly identical for consumers using vertex equality.
features[2]["geometry"]["coordinates"] = [
    segments[0][1].coords[-1],
    *list(north.coords)[1:],
]
assert join.coords[-1] == south.coords[0]
added = s.MultiLineString([north, join, south])
points = s.get_coordinates(s.segmentize(added, 0.0002))
checked = 0
# Equirectangular, equatorial, 400 pixels per degree. Mosaic at twice output size.
S = 2
W, H = 1920, 1200
west, top = -53.55, 1.14
scale = 400 * S


def xy(x, y):
    return round((x - west) * scale), round((top - y) * scale)


canvas = Image.new("RGB", (W * S, H * S), "white")
for tag in ["S03W054", "S03W051", "N00W054", "N00W051"]:
    with rasterio.open(tiles / (tag + ".tif")) as ds:
        x, y = points.T
        i, j = map(np.array, rasterio.transform.rowcol(ds.transform, x, y))
        inside = (i >= 0) & (j >= 0) & (i < ds.height) & (j < ds.width)
        i, j = i[inside], j[inside]
        # Read only blocks touched by the route at native resolution.
        for block in np.unique(i // 1024):
            mask = i // 1024 == block
            rows, cols = i[mask], j[mask]
            win = Window.from_slices(
                (rows.min(), rows.max() + 1), (cols.min(), cols.max() + 1)
            )
            values = ds.read(1, window=win)[rows - rows.min(), cols - cols.min()]
            assert np.all(values == 80), (tag, np.unique(values, return_counts=True))
            checked += len(values)
        z = ds.read(
            1,
            out_shape=(3 * scale, 3 * scale),
            resampling=rasterio.enums.Resampling.nearest,
        )
        rgb = np.full((*z.shape, 3), [221, 231, 210], dtype=np.uint8)
        for code, color in [
            (0, [188, 221, 233]),
            (80, [188, 221, 233]),
            (10, [202, 221, 197]),
            (95, [164, 203, 181]),
            (90, [181, 211, 191]),
            (50, [176, 164, 149]),
            (60, [229, 218, 186]),
        ]:
            rgb[z == code] = color
        canvas.paste(Image.fromarray(rgb), xy(ds.bounds.left, ds.bounds.top))
assert checked == len(points)
print(checked, "added vertices and samples on permanent water")
(out / "amazon-supplemented.geojson").write_text(
    json.dumps(
        dict(
            type="FeatureCollection",
            features=features,
            attribution="HydroRIVERS v1 © HydroSHEDS, Lehner and Grill (2013). "
            + source["attribution"],
        )
    )
)
draw = ImageDraw.Draw(canvas)
ink = "#123244"
blue = "#124f96"
red = "#c3401c"
paper = "#fffdf5"


def text(x, y, msg, size, font="Arial", color=ink, anchor="mm", halo=0):
    draw.text(
        (x * S, y * S),
        msg,
        font=ImageFont.truetype(
            "/System/Library/Fonts/Supplemental/" + font + ".ttf", size * S
        ),
        fill=color,
        anchor=anchor,
        stroke_width=halo * S,
        stroke_fill=paper,
    )


def label(x, y, msg, size=24, font="Georgia Italic", color=ink):
    a, b = xy(x, y)
    text(a / S, b / S, msg, size, font, color, halo=2)


def dot(p, r, color):
    x, y = xy(*p)
    draw.ellipse(
        (x - r * S, y - r * S, x + r * S, y + r * S),
        fill=color,
        outline=paper,
        width=3 * S,
    )


for width in [10, 5]:
    for line, c in [(river, blue), (north, red), (south, red), (join, red)]:
        draw.line(
            [xy(*p) for p in line.coords],
            paper if width == 10 else c,
            width * S,
            joint="curve",
        )
for p, c in [
    (north.coords[-1], red),
    (south.coords[-1], red),
    (river.coords[-1], blue),
    (north.coords[0], ink),
]:
    dot(p, 10, c)
label(-52.36, -0.16, "A M A P Á", 26, "Georgia Bold", "#466b57")
label(-50.06, -0.94, "M A R A J Ó", 27, "Georgia Bold", "#466b57")
label(-49.27, 0.48, "Atlantic Ocean", 28, "Georgia Italic", "#285c76")
label(-50.43, 0.17, "Canal do Norte")
label(-49.88, -0.34, "Canal do Sul")
label(-50.89, -0.82, "HydroRIVERS end", 20, "Arial Bold", blue)
label(-52.26, -1.30, "Channel split", 20, "Arial Bold")
label(-52.81, -1.39, "Amazon River", 24, "Georgia Italic", blue)
for x, y, msg in [(-51.05, 0.035, "Macapá"), (-51.178, -0.058, "Santana")]:
    dot((x, y), 6, ink)
    a, b = xy(x, y)
    text(a / S - 10, b / S - 12, msg, 19, "Arial Bold", ink, "rm", 2)
draw.rounded_rectangle((40 * S, 38 * S, 812 * S, 242 * S), radius=16 * S, fill=paper)
text(68, 71, "BRAZIL    /    PRESENT DAY", 17, "Arial Bold", "#447362", "lm")
text(66, 125, "The Amazon estuary", 52, "Georgia Bold", ink, "lm")
for x, c, msg in [
    (69, blue, "HydroRIVERS course"),
    (394, red, "Added estuary channels"),
]:
    draw.line([(x * S, 194 * S), ((x + 50) * S, 194 * S)], c, 6 * S)
    text(x + 65, 194, msg, 21, "Arial Bold", ink, "lm")
draw.rectangle((0, 1150 * S, W * S, H * S), fill=paper)
text(
    30,
    1175,
    "HydroRIVERS v1  ·  © OpenStreetMap contributors (ODbL)  ·  ESA WorldCover 2021 v200  ·  Display geometry only",
    18,
    "Arial",
    ink,
    "lm",
)
draw.line([(1630 * S, 1176 * S), (1810 * S, 1176 * S)], ink, 4 * S)
text(1824, 1176, "50 km", 18, "Arial Bold", ink, "lm")
canvas.resize((W, H), Image.Resampling.LANCZOS).save(out / "amazon-estuary.png")
