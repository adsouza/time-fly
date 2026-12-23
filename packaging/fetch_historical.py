"""Stage pinned OpenHistoricalMap packs, and today's districts beside them, for offline play, packaging and tests."""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import argparse
import gzip
import json
from pathlib import Path

from check_survey_bundles import DATA, LAYERS
import survey_packs

SOURCE = DATA / "historical"
POLITICAL = DATA / "culture/political"
PACKS = SOURCE / "packs.json"
INPUTS = SOURCE / "political-inputs.json"
LAYERS_OHM = [
    row
    for row in LAYERS
    if row[0] in ("historical-roads", "ohm-buildings", "ohm-industry", "today-districts")
]


@traced
def paths():
    for directory, index_dir, extension, per_pack in LAYERS_OHM:
        index = json.loads((DATA / index_dir / "index.json").read_bytes())
        for i in range((len(index) + per_pack - 1) // per_pack):
            yield f"{directory}/{i}.{extension}"
    for key, _, _ in json.loads((POLITICAL / "cells.json").read_bytes()):
        yield f"ohm-political/{key % 36}-{key // 36}.opm"
    yield "ohm-political/globe.opg"


@traced
def inputs():
    with gzip.open(POLITICAL / "blocks.jsonl.gz") as blocks:
        shards = {json.loads(line)[0] for line in blocks}
    return [f"areas-{i:02d}.bin" for i in sorted(shards)]


@traced
def targets(assets, with_inputs=False):
    result = {"": (assets, survey_packs.load_pins(PACKS, paths()))}
    if with_inputs:
        result["sources/historical/political"] = (
            POLITICAL,
            survey_packs.load_pins(INPUTS, inputs()),
        )
    return result


@traced
def check(assets, with_inputs=False):
    for root, pins in targets(assets, with_inputs).values():
        survey_packs.check(root, pins)


@traced
def fetch(assets, with_inputs=False):
    dirs = [row[0] for row in LAYERS_OHM] + ["ohm-political"]
    if with_inputs:
        dirs.append("sources/historical/political")
    survey_packs.fetch(
        survey_packs.revision(SOURCE), dirs, targets(assets, with_inputs)
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("assets", type=Path)
    parser.add_argument(
        "--with-inputs",
        action="store_true",
        help="also stage the political polygon shards for baking",
    )
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--check", action="store_true")
    modes.add_argument("--write-pins", action="store_true")
    args = parser.parse_args()
    if args.write_pins:
        survey_packs.write_pins(PACKS, args.assets, sorted(paths()))
        if args.with_inputs:
            survey_packs.write_pins(INPUTS, POLITICAL, inputs())
    elif args.check:
        check(args.assets, args.with_inputs)
    else:
        fetch(args.assets, args.with_inputs)
