#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "pillow"]
# ///
"""Bakes what the televisions of the present show: Time Fly loading, then its globe.

    tools/bakers/bake_tv_time_fly.py <folder of globe shots>

Writes three files next to `crates/timefly_homes/src/broadcast/time_fly.rs`:

- `preview.idx`: the social preview, 240 by 120, as 256 colours (768 bytes) and an index a texel.
- `earth.idx`: today's globe unrolled, 360 by 180 from 180 W and the north pole, the same way.
- `words.a8`: the lines under the preview and the slider's label, each 200 by 14, a byte a texel.

The globe is the game's own, put together from pictures of it. Take them first, for each LAT LON
of `SHOTS`:

    cargo run -p timefly --example globe_shot -- "$PWD/crates/timefly/assets" 0 LAT LON \
        FOLDER/s_LAT_LON.png 800
"""

import sys
from pathlib import Path
from typing import Any

import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "bake"))
from timefly_bake.log import traced  # noqa: E402

OUT = ROOT / "crates/timefly_homes/src/broadcast"
FONT = ROOT / "crates/timefly/fonts/AtkinsonHyperlegibleNext-Regular.subset.ttf"
SHOTS = [(lat, lon) for lat in (0, 40, -40) for lon in range(-150, 180, 45)]
SHOTS += [(lat, lon) for lat in (80, -80) for lon in (-180, -90, 0, 90)]
# How `globe_shot` looks at the globe: from so many radii, over half so many radians of view.
EYE = 2.6
HALF_VIEW = np.pi / 8
WORDS = [
    "Loading Time Fly…",
    "Downloading the game engine…",
    "Starting the game engine…",
    "Loading Earth’s history…",
    "Present",
]
WORD_SIZE = (200, 14)


@traced
def axis(lat: Any, lon: Any) -> np.ndarray:
    """The way out of the globe's middle at a place."""
    lat, lon = np.radians(lat), np.radians(lon)
    return np.stack([np.cos(lat) * np.cos(lon), np.cos(lat) * np.sin(lon), np.sin(lat)], -1)


@traced
def earth(folder: Path) -> Image.Image:
    lat = 89.5 - np.arange(180)
    lon = -179.5 + np.arange(360)
    out = axis(*np.meshgrid(lat, lon, indexing="ij"))
    total, weights = np.zeros((180, 360, 3)), np.zeros((180, 360, 1))
    for at in SHOTS:
        shot = np.asarray(Image.open(folder / f"s_{at[0]}_{at[1]}.png").convert("RGB"), float)
        side = shot.shape[0]
        eye = axis(*at)
        right = axis(0, at[1] + 90)
        up = np.cross(eye, right)
        far = EYE - out @ eye
        scale = side / 2 / np.tan(HALF_VIEW) / far
        x = np.clip(side / 2 + (out @ right) * scale, 0, side - 1).astype(int)
        y = np.clip(side / 2 - (out @ up) * scale, 0, side - 1).astype(int)
        # Mostly what is seen from right above: the globe's rim is all haze.
        weight = np.clip(out @ eye - 0.7, 0, None)[..., None] ** 2
        total += shot[y, x] * weight
        weights += weight
    assert (weights > 0).all()
    return Image.fromarray((total / weights).round().astype(np.uint8))


@traced
def indexed(picture: Image.Image, name: str) -> None:
    small = picture.quantize(256, dither=Image.Dither.FLOYDSTEINBERG)
    colours = bytes(small.getpalette()).ljust(768, b"\0")
    (OUT / name).write_bytes(colours + small.tobytes())


@traced
def words(font: ImageFont.FreeTypeFont) -> None:
    lines = []
    for line in WORDS:
        # Drawn large first, so that the letters keep their distances.
        strip = Image.new("L", (WORD_SIZE[0] * 8, WORD_SIZE[1] * 8))
        middle = (WORD_SIZE[0] * 4, WORD_SIZE[1] * 4)
        ImageDraw.Draw(strip).text(middle, line, 255, font, anchor="mm")
        lines.append(strip.resize(WORD_SIZE, Image.Resampling.BOX).tobytes())
    (OUT / "words.a8").write_bytes(b"".join(lines))


@traced
def main() -> None:
    preview = Image.open(ROOT / ".github/social-preview.jpg").convert("RGB")
    indexed(preview.resize((240, 120), Image.Resampling.LANCZOS), "preview.idx")
    indexed(earth(Path(sys.argv[1])), "earth.idx")
    words(ImageFont.truetype(FONT, 12 * 8))


if __name__ == "__main__":
    main()
