# /// script
# requires-python = ">=3.11"
# dependencies = ["osmium==4.4.0","shapely==2.2.0","numpy==2.5.5","zstandard==0.25.0","mapbox-vector-tile==2.3.0","requests>=2.32"]
# ///
"""Add the alleys, drives and footpaths of old city centres that have a building survey now.

The packs of the old city centres (`data/roads/modern/old-cities.json`) hold only the streets,
because no buildings were surveyed there and the ways between buildings kept the game's own houses
off. A later building survey stands real buildings along those ways. This adds them in packs of
their own after the others, so every published pack keeps its number. A new bake of all the streets
(`bake_metro_roads.py`) puts them in with the streets and needs no such packs.

    uv run --script tools/bakers/restore_ways_between.py TILE_CACHE ASSETS_DIR NEW_PACK

Run it after each such survey's own street packs, which start at NEW_PACK, are in ASSETS_DIR and in
`data/roads/modern/index.json`, with their tiles in TILE_CACHE. `audit.json` keeps the tiles done. It also solves the freeways'
heights again over the new packs and the old centres' together: the old ones were solved on their
own, and an overpass by their edge would end in a step. Only the frames whose freeways are all in
the tiles read here change.
"""

import argparse
import json
import shutil
import struct
import sys
import tempfile
from collections import Counter
from pathlib import Path

import zstandard

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bake_metro_roads as roads  # noqa: E402
import metro_flyovers  # noqa: E402
import modern_road_codec as codec  # noqa: E402

from timefly_bake.log import traced  # noqa: E402

AUDIT_KEY = "ways_between_packs"


def _missing(audit):
    """The tiles baked with only their streets that a building survey covers now."""
    done = {tile for run in audit.get(AUDIT_KEY, []) for tile in _coords(run["tiles"])}
    return sorted(roads._streets_only(first_baked=True) - roads._streets_only() - done)


def _coords(names):
    return [tuple(map(int, name.split("-"))) for name in names]


def _whole_centres(missing):
    """The tiles of every old centre that has one of `missing`."""
    found = set()
    for row in json.loads(roads.OLD_CITIES.read_bytes()):
        tiles = roads._window_tiles([(row["center"], row["half_width_m"])])
        if not tiles.isdisjoint(missing):
            found |= tiles
    return sorted(found)


def _over(index, tiles, before):
    """The packs numbered under `before` whose bounds touch one of `tiles`."""
    boxes = []
    for x, y in tiles:
        west, east = ((k / 16384 * 360 - 180) * 1e7 for k in (x, x + 1))
        boxes.append((west, roads._latitude(y + 1), east, roads._latitude(y)))
    return [
        i
        for i, (w, s, e, n, *_) in enumerate(index[:before])
        if any(w <= b[2] and e >= b[0] and s <= b[3] and n >= b[1] for b in boxes)
    ]


def _freeways(raw):
    """The ids of the freeways that a frame gives heights for."""
    body, extra = codec.split_profiles(raw)
    rows = codec.decode(body)
    return {rows[i][0] for i in codec.profiles(body, extra)}


@traced
def add_ways(cache, assets, missing):
    """Writes the packs and their empty street detail; returns the audit's entry."""
    index = json.loads((roads.DATA / "index.json").read_bytes())
    first = len(index)
    empty = zstandard.ZstdCompressor(level=19).compress(b"MS1" + bytes(8))
    with tempfile.TemporaryDirectory() as temp:
        folder = Path(temp)
        _, frames, counts = roads._bake_group(
            cache, missing, folder, None, between_only=True
        )
        for k, bounds in enumerate(json.loads((folder / "index.json").read_bytes())):
            shutil.copyfile(folder / f"{k}.rds", assets / f"modern-roads/{len(index)}.rds")
            body = struct.pack("<4i2d", *bounds) + empty
            (assets / f"modern-streets/{len(index)}.sds").write_bytes(
                b"TRD1" + struct.pack("<II", 1, len(body)) + body
            )
            index.append(bounds)
    (roads.DATA / "index.json").write_text(json.dumps(index, separators=(",", ":")) + "\n")
    packs = len(index) - first
    return frames, {"first": first, "packs": packs, "tiles": [f"{x}-{y}" for x, y in missing], "lines": counts}


@traced
def join_freeways(cache, assets, tiles, new, old):
    """Solves the freeways of the packs `new` and `old` together; returns the old ones changed."""
    folder = assets / "modern-roads"
    pins = roads._fetch(cache, tiles)
    known = metro_flyovers._tags(cache, pins)
    changed = []
    with tempfile.TemporaryDirectory() as temp:
        temp = Path(temp)
        for i in [*new, *old]:
            shutil.copyfile(folder / f"{i}.rds", temp / f"{i}.rds")
        metro_flyovers.enrich(cache, temp, pins)
        for i in new:
            shutil.copyfile(temp / f"{i}.rds", folder / f"{i}.rds")
        for i in old:
            was = [b + z for b, z in metro_flyovers._frames(folder / f"{i}.rds")]
            now = [b + z for b, z in metro_flyovers._frames(temp / f"{i}.rds")]
            kept = [
                n if _freeways(zstandard.decompress(w[32:])) <= known.keys() else w
                for w, n in zip(was, now, strict=True)
            ]
            if kept != was:
                (folder / f"{i}.rds").write_bytes(
                    struct.pack(f"<4sI{len(kept)}I", b"TRD1", len(kept), *map(len, kept))
                    + b"".join(kept)
                )
                changed.append(i)
    return changed


def _layers(folder):
    """The rows with freeway heights in every pack, by layer, as the audit keeps them."""
    levels = Counter()
    for path in folder.glob("*.rds"):
        for _, packed in metro_flyovers._frames(path):
            body, extra = codec.split_profiles(zstandard.decompress(packed))
            if extra:
                levels.update(str(flags & 7) for flags, _ in codec.profiles(body, extra).values())
    return dict(levels)


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cache", type=Path)
    parser.add_argument("assets", type=Path)
    parser.add_argument("new_pack", type=int, help="the first of the new survey's street packs")
    args = parser.parse_args()
    audit = json.loads((roads.DATA / "audit.json").read_bytes())
    index = json.loads((roads.DATA / "index.json").read_bytes())
    missing = _missing(audit)
    if not missing:
        raise ValueError("every surveyed old centre has its ways between buildings already")
    centres = _whole_centres(missing)
    frames, entry = add_ways(args.cache, args.assets, missing)
    survey = set(_coords(p.stem for p in args.cache.glob("*.pbf")))
    changed = join_freeways(
        args.cache,
        args.assets,
        sorted(survey | set(centres)),
        range(args.new_pack, len(index)),
        _over(index, centres, args.new_pack),
    )
    audit.setdefault(AUDIT_KEY, []).append(entry | {"freeways_solved_again": changed})
    audit["frames"] += frames
    # Solving a freeway again can move one of its rows to another layer.
    audit["freeway_rows_by_layer"] = _layers(args.assets / "modern-roads")
    (roads.DATA / "audit.json").write_text(json.dumps(audit, indent=2, sort_keys=True) + "\n")
    print(f"{entry['packs']} packs from {entry['first']}; freeways changed in {len(changed)} older")


if __name__ == "__main__":
    main()
