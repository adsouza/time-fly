"""Cut the source records of OpenHistoricalMap's roads and borders in a staged install to credits.

Usage: trim_credits.py ASSETS

The bakes record every original tag of every feature, which the game never reads: 40 MB of a slim
install. This rewrites the two ledgers in place, in the same format, with only the sources,
licences and attributions of the features that the game uses. The full records stay in Time Fly
Data (data/tables/records.json).
"""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import gzip
import json
from pathlib import Path
import re
import sys

# `source`, `license`, `source:1:name`, `start_date:source`, `source2:date`, `dataset:attribution`.
CREDIT = re.compile(r"(?:^|:)(?:source\d*|attribution|copyright|licen[cs]e)(?:$|:)", re.IGNORECASE)


@traced
def credits_of(tags):
    return {key: value for key, value in tags.items() if CREDIT.search(key)}


@traced
def trim_roads(rows):
    """Rows of `[id, status, reason, tags, route ids]`; a road's credits include its routes'."""
    kept = [
        [key, status, reason, credits_of(tags), routes]
        for key, status, reason, tags, routes in rows
        if status != "skipped"
    ]
    credited = {int(row[0][1:]) for row in kept if row[0].startswith("r") and row[3]}
    for key, status, reason, tags, routes in kept:
        routes = [route for route in routes if route in credited]
        if tags or routes:
            yield [key, status, reason, tags, routes]


@traced
def trim_borders(rows):
    """One object for each feature; `credits.jsonl.gz` holds the credits of the pieces."""
    for row in rows:
        if tags := credits_of(row["tags"]):
            yield {"id": row["id"], "tags": tags}


@traced
def rewrite(path, trim):
    with gzip.open(path, "rt", encoding="utf-8") as ledger:
        rows = [json.dumps(row, ensure_ascii=False, separators=(",", ":"))
                for row in trim(map(json.loads, ledger))]
    if not rows:
        raise ValueError(f"{path}: no credits found")
    before = path.stat().st_size
    with path.open("wb") as raw, gzip.GzipFile(filename="", fileobj=raw, mode="wb", mtime=0) as out:
        out.write(("\n".join(rows) + "\n").encode())
    print(f"{path.name}: {before:,} bytes -> {path.stat().st_size:,}")


@traced
def main(assets):
    rewrite(assets / "historical-roads/sources.jsonl.gz", trim_roads)
    rewrite(assets / "ohm-political/features.jsonl.gz", trim_borders)


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    main(Path(sys.argv[1]))
