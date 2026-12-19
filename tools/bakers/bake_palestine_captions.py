# /// script
# requires-python = ">=3.12"
# dependencies = ["osmium==4.4.0", "shapely==2.2.0", "numpy==2.5.5", "zstandard==0.25.0"]
# ///
"""Extract caption footprints from the pinned OHM survey, including periods before tile coverage."""

import json

import zstandard
from shapely.geometry import Point

from bake_political_map import DATA, _pieces, _poly, _rings, _rows

from timefly_bake.log import configure, traced

SOURCES = {
    "mandate": "r2848316",
    "gaza": "r2734967",
    "west_bank": "r2734973",
    "jerusalem": "r2744261",
    "prewar_district": "r2744262",
    "prewar_jordan": "r2744318",
}


@traced
def bake():
    wanted = set(SOURCES.values())
    features = {
        row["id"]: row["areas"]
        for row in _rows("features.jsonl.gz")
        if row["id"] in wanted
    }
    blocks = list(_rows("blocks.jsonl.gz"))
    areas = list(_rows("areas.jsonl.gz"))
    shapes = {}
    for key, relation in SOURCES.items():
        # Check the single-component assumption when refreshing the source snapshot.
        (area,) = features[relation]
        block, offset, size, *_ = areas[area]
        shard, start, length = blocks[block]
        with (DATA / f"areas-{shard:02d}.bin").open("rb") as file:
            file.seek(start)
            raw = zstandard.ZstdDecompressor().decompress(file.read(length))
        shapes[key] = _poly(raw[offset : offset + size])

    # Keep the component around the Old City. Independent simplification of the
    # two district boundaries also leaves tiny slivers elsewhere along the line.
    east = shapes.pop("jerusalem").difference(shapes.pop("prewar_district"))
    east = east.intersection(shapes.pop("prewar_jordan"))
    (shapes["east_jerusalem"],) = (
        p for p in _pieces(east) if p.contains(Point(35.234, 31.778))
    )
    rings = {key: [r.tolist() for r in _rings(p, 1e7)] for key, p in shapes.items()}
    (DATA / "palestine.json").write_text(
        json.dumps(rings, separators=(",", ":")) + "\n", encoding="utf-8"
    )


if __name__ == "__main__":
    configure(None)
    bake()
