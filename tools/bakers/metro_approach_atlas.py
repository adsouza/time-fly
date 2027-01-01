#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "shapely>=2", "pyarrow", "fsspec", "aiohttp", "requests", "rasterio", "Pillow>=11"]
# ///
"""Pair native metro approach images with north-up samples from the skyline survey bake."""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402

import argparse
import csv
import json
import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

from bake_skyline_surveys import bake_survey

FIXTURE = Path(__file__).resolve().parents[2] / "docs/testing/metros/approaches.json"
HEIGHT_COLOURS = ("#c7c9c4", "#94aa96", "#558e8a", "#386878", "#653e78")
HEIGHT_BREAKS = (8, 18, 45, 120)


@traced
def reference(key, centre, cache):
    lat, lon = centre["target"]
    dlat = 0.0033
    dlon = dlat / math.cos(math.radians(lat))
    box = [round(v, 6) for v in (lon - dlon, lat - dlat, lon + dlon, lat + dlat)]
    return bake_survey(dict(id=key, origin=[lat, lon], bbox=box, areas={key: box}, towers=[]), cache)


@traced
def district_map(buildings):
    side = 172
    scale = side / 740
    img = Image.new("RGB", (side, side), "#e1dfd8")
    draw = ImageDraw.Draw(img)
    for east, north, width, depth, angle, height, _, _ in buildings:
        yaw = math.radians(angle)
        corners = [
            (side / 2 + (east + u * math.cos(yaw) - v * math.sin(yaw)) * scale,
             side / 2 - (north + u * math.sin(yaw) + v * math.cos(yaw)) * scale)
            for u, v in [(-width, -depth), (-width, depth), (width, depth), (width, -depth)]
        ]
        draw.polygon(corners, fill=HEIGHT_COLOURS[sum(height >= n for n in HEIGHT_BREAKS)])
    centre = side // 2
    draw.line((centre - 5, centre, centre + 5, centre), fill="#b14739", width=2)
    draw.line((centre, centre - 5, centre, centre + 5), fill="#b14739", width=2)
    draw.line((5, side - 7, 5 + 100 * scale, side - 7), fill="#272a2a", width=2)
    return img


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("images", type=Path, help="directory of 960 × 600 named metro-flight captures")
    parser.add_argument("cache", type=Path, help="raw Overture and GHSL bake cache")
    parser.add_argument("index", type=Path, help="CSV with region and component columns")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    centres = {
        f"{metro['id']}-{i}": centre
        for metro in json.loads(FIXTURE.read_text())
        for i, centre in enumerate(metro["centres"], 1)
    }
    groups = {}
    with args.index.open(newline="") as stream:
        for row in csv.DictReader(stream):
            groups.setdefault(row["region"], []).append(row["component"])
    requested = [key for group in groups.values() for key in group]
    if len(set(requested)) != len(requested) or set(requested) - centres.keys():
        parser.error("the index must contain unique component IDs from the metro fixture")
    args.output.mkdir(exist_ok=True, parents=True)
    coverage = []
    for region, keys in groups.items():
        sheet = Image.new("RGB", (1000, 48 + 204 * math.ceil(len(keys) / 2)), "#f1eee7")
        draw = ImageDraw.Draw(sheet)
        draw.text((12, 10), region, fill="#292b2b", font=ImageFont.load_default(size=23))
        for i, key in enumerate(keys):
            centre = centres[key]
            x, y = i % 2 * 500, i // 2 * 204 + 48
            label = f"{centre['name']} · {centre['feature']}"
            label_font = ImageFont.load_default(size=15)
            if draw.textlength(label, font=label_font) > 480:
                label_font = ImageFont.load_default(size=13)
            draw.text((x + 8, y + 1), label, fill="#292b2b", font=label_font)
            with Image.open(args.images / f"{key}-2026-shaded.png") as pic:
                if pic.size != (960, 600):
                    raise ValueError(f"wrong capture dimensions for {key}: {pic.size}")
                sheet.paste(pic.resize((291, 182), Image.Resampling.LANCZOS), (x + 8, y + 22))
            survey = reference(key, centre, args.cache)
            counts = survey["sources"][key]
            coverage.append({
                "component": key, "feature": centre["feature"], "buildings": len(survey["buildings"]),
                **{source: counts.get(source, 0) for source in (
                    "reported", "floors", "plateau_lod1", "bag3d_2025", "ign_bdtopo", "cnbh_10m",
                    "open_buildings_2023", "ghsl_2018", "default",
                )},
            })
            sheet.paste(district_map(survey["buildings"]), (x + 309, y + 23))
        slug = "-".join(region.lower().replace(",", "").split())
        sheet.save(args.output / f"{slug}.jpg", quality=78, optimize=True)

    with (args.output / "height-sources.csv").open("w", newline="") as stream:
        writer = csv.DictWriter(stream, fieldnames=[
            "component", "feature", "buildings", "reported", "floors",
            "plateau_lod1", "bag3d_2025", "ign_bdtopo", "cnbh_10m",
            "open_buildings_2023", "ghsl_2018", "default",
        ], lineterminator="\n")
        writer.writeheader()
        writer.writerows(coverage)


if __name__ == "__main__":
    main()
