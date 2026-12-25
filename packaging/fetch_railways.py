"""Fetch the pinned railway tiles, baked by tools/bakers/bake_railways.py, from Time Fly Data.

No build bakes them itself: the bake asks OpenHistoricalMap's Overpass server for every dated
railway in the world, and the server turns a second build away while it answers the first.
"""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import argparse
from pathlib import Path

import check_railways
from check_survey_bundles import DATA
import survey_packs

SOURCE = DATA / "railways"
PINS = SOURCE / "packs.json"
# The tiles' directory in the data repository.
REMOTE = "railways"


@traced
def paths(tiles):
    """The tiles that the compiled index says are there."""
    index = (tiles / "index.bin").read_bytes()
    return [f"{i}.rail" for i, used in enumerate(index) if used]


@traced
def fetch(tiles):
    pins = survey_packs.load_pins(PINS, paths(tiles))
    survey_packs.fetch(survey_packs.revision(SOURCE), [REMOTE], {REMOTE: (tiles, pins)})
    # An older bake can have tiles that this one lacks.
    for tile in tiles.glob("*.rail"):
        if tile.stem.isdecimal() and tile.name not in pins:
            tile.unlink()


@traced
def check(tiles):
    survey_packs.check(tiles, survey_packs.load_pins(PINS, paths(tiles)))
    check_railways.check(tiles)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("tiles", type=Path, help="crates/timefly/assets/railways")
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--check", action="store_true", help="only verify the local tiles")
    modes.add_argument("--write-pins", action="store_true", help="pin the local tiles after a bake")
    args = parser.parse_args()
    if args.write_pins:
        survey_packs.write_pins(PINS, args.tiles, paths(args.tiles))
    elif args.check:
        check(args.tiles)
    else:
        fetch(args.tiles)
        check(args.tiles)
