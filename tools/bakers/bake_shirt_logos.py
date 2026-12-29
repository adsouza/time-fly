#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "pillow", "resvg-py"]
# ///
"""Bakes the logos that people wear on their shirts: Time Fly's, Tijara Tides' and Megawatt
Mogul's icons.

    tools/bakers/bake_shirt_logos.py <tijara-tides checkout> <megawatt-mogul checkout>

Writes an `.idx` for each to `crates/timefly_texgen/src/logos/`: 256 colours (768 bytes), then an
index a texel of 128 by 128, then how solid each texel is.
"""

import io
import sys
from pathlib import Path

import numpy as np
import resvg_py
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "bake"))
from timefly_bake.log import traced  # noqa: E402

OUT = ROOT / "crates/timefly_texgen/src/logos"
ICON = ROOT / "packaging/linux/io.github.adsouza.TimeFly.svg"
SIDE = 128


@traced
def bake(name: str, picture: Image.Image) -> None:
    """Trims `picture` to what is seen of it, with a clear edge around it, and packs it."""
    left, top, right, bottom = picture.getchannel("A").point(lambda a: 255 * (a > 8)).getbbox()
    middle, half = ((left + right) / 2, (top + bottom) / 2), max(right - left, bottom - top) / 2
    half *= SIDE / (SIDE - 6)
    box = (middle[0] - half, middle[1] - half, middle[0] + half, middle[1] + half)
    picture = picture.convert("RGBa").transform(
        (SIDE * 8, SIDE * 8), Image.Transform.EXTENT, box, Image.Resampling.BICUBIC
    )
    small = np.asarray(picture.resize((SIDE, SIDE), Image.Resampling.BOX).convert("RGBA"))
    solid = small[..., 3]
    # What is clear has the colour of the edges, for where the two are blended.
    edge = small[(solid > 40) & (solid < 220)][:, :3].mean(0).astype(np.uint8)
    colours = np.where(solid[..., None] > 0, small[..., :3], edge)
    indexed = Image.fromarray(colours).quantize(256, Image.Quantize.MEDIANCUT, dither=0)
    palette = bytes(indexed.getpalette() or []).ljust(768, b"\0")
    (OUT / f"{name}.idx").write_bytes(palette + indexed.tobytes() + solid.tobytes())


@traced
def main(tijara: Path, megawatt: Path) -> None:
    icon = bytes(resvg_py.svg_to_bytes(svg_path=str(ICON), width=1024, height=1024))
    bake("time_fly", Image.open(io.BytesIO(icon)).convert("RGBA"))
    ship = tijara / "src-tauri/icons/1024x1024.png"
    bake("tijara_tides", Image.open(ship).convert("RGBA"))
    tower = megawatt / "packaging/linux/icon.png"
    bake("megawatt_mogul", Image.open(tower).convert("RGBA"))


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]))
