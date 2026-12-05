import functools
from pathlib import Path

import shapely as s
from PIL import Image, ImageDraw, ImageFont
from shapely.ops import substring

from grade import D, amazon, records, routes, up
from read import decode
from scan import get, tile


@functools.lru_cache(20)
def getwater(x, y):
    f = Path(f"9-{x}-{y}.pbf")
    if not f.exists():
        get((9, x, y))
    a = decode(f).get("water", {})
    return [
        s.geometry.shape(e["geometry"])
        for e in a.get("features", [])
        if e["geometry"]["type"].endswith("Polygon")
    ]


ink = "#123449"
blue = "#15569c"
red = "#c53d15"
bg = "#f9f8f3"


def font(size, bold=False):
    return ImageFont.truetype(
        "/System/Library/Fonts/Supplemental/Arial" + (" Bold" if bold else "") + ".ttf",
        size,
    )


def panels(r):
    i = r["id"]
    extra = routes[i]
    old = up[i]
    if i == "60443230":
        old = (
            amazon[0]["geometry"]["coordinates"][-70:]
            + amazon[1]["geometry"]["coordinates"]
        )

    def project(line):
        return s.LineString([tile(x, y, 9) for x, y in line])

    lines = [project(line) for line in extra]
    base = project(old)
    length = max(line.length for line in lines)
    base = substring(base, max(0, base.length - length * 0.62), base.length)
    x0, y0, x1, y1 = s.MultiLineString([base] + lines).bounds
    W, H = 1600, 536
    scale = min((W - 210) / (x1 - x0), (H - 95) / (y1 - y0))
    left = (x0 + x1) / 2 - W / 2 / scale
    top = (y0 + y1) / 2 - H / 2 / scale
    im = Image.new("RGB", (W, H), "#dce6cf")
    d = ImageDraw.Draw(im)

    def pix(x, y):
        return round((x - left) * scale), round((y - top) * scale)

    for x in range(int(left), int(left + W / scale) + 1):
        for y in range(int(top), int(top + H / scale) + 1):
            for g in getwater(x, y):
                for p in s.get_parts(g):
                    for ring, col in [(p.exterior, "#accfdd")] + [
                        (a, "#dce6cf") for a in p.interiors
                    ]:
                        d.polygon(
                            [pix(x + u / 4096, y + v / 4096) for u, v in ring.coords],
                            fill=col,
                        )

    def path(g, c):
        pts = [pix(x, y) for x, y in g.coords]
        for w, col in [(16, "white"), (9, c)]:
            d.line(pts, col, w, joint="curve")

    def dot(g, col):
        a, b = pix(*g.coords[-1])
        d.ellipse((a - 13, b - 13, a + 13, b + 13), col, "white", 4)

    path(base, blue)
    dot(base, blue)
    before = im.resize((800, 268), Image.Resampling.LANCZOS)
    for line in lines:
        path(line, red)
    for line in lines:
        if line.length > length * 0.05:
            dot(line, red)
    dot(base, blue)
    return before, im.resize((800, 268), Image.Resampling.LANCZOS)


def render(group, region, page):
    im = Image.new("RGB", (1920, 1200), bg)
    d = ImageDraw.Draw(im)

    def txt(x, y, msg, size, b=False, c=ink):
        face = (
            ImageFont.truetype(
                "/System/Library/Fonts/Supplemental/Arial Unicode.ttf", size
            )
            if any(ord(ch) > 1024 for ch in msg)
            else font(size, b)
        )
        d.text((x, y), msg, fill=c, font=face)

    txt(54, 27, region + "   /   Estuary extensions", 44, True)
    txt(55, 97, "BEFORE    •    HydroRIVERS ≥ 20 m³/s", 23, True, blue)
    txt(1010, 97, "AFTER    •    Proposed channels in red", 23, True, red)
    for j, r in enumerate(group):
        y = 146 + j * 327
        txt(55, y, r["name"] + "   ·   +" + str(r["km"]) + " km", 24, True)
        txt(
            1010,
            y,
            f"{r['status']}   /   {r['water_pct']}% permanent water   /   ID {r['id']}",
            21,
        )
        for k, m in enumerate(panels(r)):
            im.paste(
                m.resize((857, 287), Image.Resampling.LANCZOS), (55 + 955 * k, y + 34)
            )
    txt(
        55,
        1149,
        "Independent scales per row   •   HydroRIVERS v1   •   OpenFreeMap © OpenMapTiles © OpenStreetMap contributors   •   ESA WorldCover 2021",
        19,
    )
    im.save(D / (region.replace(" ", "-") + f"-{page}.png"))


if __name__ == "__main__":
    for r in records:
        if r["id"] in routes:
            f = Path(r["id"] + ".png")
            if f.exists():
                continue
            a, b = panels(r)
            im = Image.new("RGB", (1610, 268), bg)
            im.paste(a)
            im.paste(b, (810, 0))
            im.save(f)
