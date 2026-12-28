#!/usr/bin/env python3
"""Bake the bright stars and the constellations' figures into data/sky/stars.json.

Sources, both pinned to a commit:
  - Yale Bright Star Catalogue, 5th edition (Hoffleit & Warren 1991), as JSON by Bretton Wade
    (MIT): J2000 places, proper motions, V magnitudes and B-V colours
  - d3-celestial by Olaf Frohn (BSD-3-Clause): the lines of the 88 constellations' figures

The figures are drawn between places on the sky. Each place is matched to its star here, so that
the lines follow the stars as they drift through the ages (timefly_core::heavens::stars).

Usage:
  python3 tools/bakers/bake_stars.py --raw-dir /path/to/cache
"""

from __future__ import annotations

import argparse
import json
import math
import sys
import urllib.request
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "bake"))
from timefly_bake.log import traced  # noqa: E402

OUT_PATH = ROOT / "data" / "sky" / "stars.json"
RAW = "https://raw.githubusercontent.com"
CATALOGUE_URL = (
    f"{RAW}/brettonw/YaleBrightStarCatalog/abffb3b7223ae37e879b0a3ff5b49ad06aed5576/bsc5-all.json"
)
FIGURES_URL = (
    f"{RAW}/ofrohn/d3-celestial/7e720a3de062059d4c5400a379146a601d9010e0"
    "/data/constellations.lines.json"
)

# The faintest star kept (V), but for those the figures use. The eye sees to about 6.
FAINTEST_MAG = 5.5
# A figure's place must lie this near (degrees) a star of the catalogue.
MATCH_DEG = 0.05
# The colour of a star whose B-V the catalogue leaves out: white.
UNKNOWN_BV = 0.3

Star = tuple[float, float, float, float, float, float]


@traced
def fetch(url: str, raw_dir: Path) -> Any:
    """The JSON at `url`, kept in `raw_dir`."""
    path = raw_dir / url.rsplit("/", 1)[1]
    if not path.exists():
        with urllib.request.urlopen(url) as response:
            path.write_bytes(response.read())
    return json.loads(path.read_text(encoding="utf-8"))


@traced
def read_star(row: dict[str, Any]) -> Star:
    """(right ascension deg, declination deg, drift east and north arcsec/yr, V, B-V)."""
    hours = int(row["RAh"]) + int(row["RAm"]) / 60 + float(row["RAs"]) / 3600
    south = -1 if row["DE-"] == "-" else 1
    dec = south * (int(row["DEd"]) + int(row["DEm"]) / 60 + float(row["DEs"]) / 3600)
    return (
        round(hours * 15, 4),
        round(dec, 4),
        float(row["pmRA"]),
        float(row["pmDE"]),
        float(row["Vmag"]),
        float(row.get("B-V", UNKNOWN_BV)),
    )


@traced
def direction(ra_deg: float, dec_deg: float) -> tuple[float, float, float]:
    ra, dec = math.radians(ra_deg), math.radians(dec_deg)
    return (math.cos(dec) * math.cos(ra), math.cos(dec) * math.sin(ra), math.sin(dec))


@traced
def nearest(place: list[float], directions: list[tuple[float, float, float]]) -> tuple[int, float]:
    """The star nearest `place` (right ascension, declination) and how far off it is (degrees)."""
    p = direction(*place)
    gap, index = min((math.dist(p, d), i) for i, d in enumerate(directions))
    return index, math.degrees(2 * math.asin(gap / 2))


@traced
def bake(catalogue: list[dict[str, Any]], figures: dict[str, Any]) -> dict[str, Any]:
    stars = [read_star(row) for row in catalogue]
    directions = [direction(s[0], s[1]) for s in stars]
    drawn: dict[str, list[list[int]]] = {}
    for feature in figures["features"]:
        # Serpens comes in two parts under one name.
        lines = drawn.setdefault(feature["id"], [])
        for line in feature["geometry"]["coordinates"]:
            ends = []
            for place in line:
                index, off_deg = nearest(place, directions)
                if off_deg > MATCH_DEG:
                    raise ValueError(f"{feature['id']}: no star at {place} ({off_deg:.2f} deg off)")
                ends.append(index)
            lines.append(ends)
    used = {i for lines in drawn.values() for line in lines for i in line}
    kept = [i for i, s in enumerate(stars) if s[4] <= FAINTEST_MAG or i in used]
    kept.sort(key=lambda i: (stars[i][4], i))
    place = {old: new for new, old in enumerate(kept)}
    return {
        "stars": [stars[i] for i in kept],
        "figures": {
            name: [[place[i] for i in line] for line in lines] for name, lines in sorted(drawn.items())
        },
    }


@traced
def write(baked: dict[str, Any], path: Path) -> None:
    """A star or a figure a line, so that a change reads in a diff."""
    stars = ",\n".join(json.dumps(s) for s in baked["stars"])
    figures = ",\n".join(f"{json.dumps(k)}: {json.dumps(v)}" for k, v in baked["figures"].items())
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(f'{{"stars": [\n{stars}\n],\n"figures": {{\n{figures}\n}}}}\n', encoding="utf-8")


@traced
def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--raw-dir", type=Path, required=True)
    raw_dir = parser.parse_args().raw_dir
    raw_dir.mkdir(parents=True, exist_ok=True)
    baked = bake(fetch(CATALOGUE_URL, raw_dir), fetch(FIGURES_URL, raw_dir))
    write(baked, OUT_PATH)
    print(f"{len(baked['stars'])} stars, {len(baked['figures'])} figures -> {OUT_PATH}")


if __name__ == "__main__":
    main()
