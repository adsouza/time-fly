#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "pillow"]
# ///
"""Bakes the letters on the screens of computers, and the name of their maker, from the game's font.

    tools/bakers/bake_screen_letters.py

Writes, a byte a texel:

- `crates/timefly_homes/src/broadcast/letters.a8`: how wide each letter from ' ' to '~' is, and
  then the letters, 14 by 13 each.
- `crates/timefly_homes/src/pear.a8`: "Pear", 120 by 44.
"""

import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "bake"))
from timefly_bake.log import traced  # noqa: E402

OUT = ROOT / "crates/timefly_homes/src"
FONT = ROOT / "crates/timefly/fonts/AtkinsonHyperlegibleNext-Regular.subset.ttf"
CELL = (14, 13)
SIZE = 10.5
FINER = 8


@traced
def drawn(text: str, size: tuple[int, int], font: ImageFont.FreeTypeFont, x: float) -> bytes:
    """`text` from `x` on in a picture of `size`, drawn larger first."""
    large = Image.new("L", (size[0] * FINER, size[1] * FINER))
    foot = size[1] * FINER * 0.78
    ImageDraw.Draw(large).text((x * FINER, foot), text, 255, font, anchor="ls")
    return large.resize(size, Image.Resampling.BOX).tobytes()


@traced
def main() -> None:
    font = ImageFont.truetype(FONT, SIZE * FINER)
    letters = [chr(c) for c in range(ord(" "), ord("~") + 1)]
    wide = [min(CELL[0], max(2, round(font.getlength(c) / FINER + 0.3))) for c in letters]
    cells = [drawn(c, CELL, font, 0.3) for c in letters]
    (OUT / "broadcast/letters.a8").write_bytes(bytes(wide) + b"".join(cells))
    large = ImageFont.truetype(FONT, 46 * FINER)
    left = (120 - large.getlength("Pear") / FINER) / 2
    (OUT / "pear.a8").write_bytes(drawn("Pear", (120, 44), large, left))


if __name__ == "__main__":
    main()
