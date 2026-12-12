"""The reservoir lakes (M6 landmarks plan D8, Task 20): the reservoirs listed in
``data/hydrology/reservoir_lakes.json``, their outlines from Global Dam Watch v1.0 (GRanD v1.3
polygons, CC BY 4.0), rasterised onto the lake map's 3 arc-minute grid (:mod:`timefly_bake.lakemap`).

The lake map drops reservoirs, so today's terrain held Lake Nasser's flat surface with no lake on
it. The game draws a listed reservoir as a mapped lake from its fill year, at its table level.
The reservoir map (:mod:`timefly_bake.reservoirmap`) keeps its job for the eras before each dam.

Cells are the lake map's (a cell centre inside the rings), not grown: the lake's own nodes must
stand on its water. Entry k of the table is id k + 1, and a later entry overwrites an earlier
one where both hold a cell. The file is the lake map's format (``b"TFLM"``, version 1), with
each reservoir's table level.

The GDW archive (``GDW_v1_0_shp.zip``, figshare file 47913754) is read in place: the dBase
attributes in full, then only the listed reservoirs' shapes through the ``.shx`` index.
"""

from __future__ import annotations

import json
import logging
import struct
import zipfile
from pathlib import Path

import numpy as np

from timefly_bake import lakemap
from timefly_bake.log import traced

_log = logging.getLogger(__name__)

MEMBER_STEM = "GDW_v1_0_shp/GDW_reservoirs_v1_0"
TABLE = lakemap.DATA_DIR / "reservoir_lakes.json"
_MAX_MEMBER_BYTES = 128 * 1024 * 1024
_SHP_HEADER = 100


@traced
def read_table(path=TABLE) -> list[dict]:
    """The table's reservoirs, checked: a GDW id, a name, a fill year and a level each, with
    distinct ids."""
    rows = json.loads(Path(path).read_text(encoding="utf-8"))["reservoirs"]
    seen = set()
    for r in rows:
        for key in (
            "gdw_id",
            "name",
            "fill_year",
            "level_m",
            "fill_source",
            "level_source",
        ):
            if key not in r:
                raise ValueError(f"{r.get('name', r)}: no {key}")
        if r["gdw_id"] in seen:
            raise ValueError(f"GDW id {r['gdw_id']} listed twice")
        seen.add(r["gdw_id"])
    return rows


def _member(zf: zipfile.ZipFile, ext: str) -> bytes:
    info = zf.getinfo(f"{MEMBER_STEM}.{ext}")
    if info.file_size > _MAX_MEMBER_BYTES:
        raise ValueError(f"{info.filename} is {info.file_size} bytes")
    return zf.read(info)


def _shape(shp: bytes, shx: bytes, index: int) -> list[np.ndarray]:
    """Record ``index``'s rings, read through the ``.shx`` offset with the lake map's parser."""
    offset_words, length_words = struct.unpack_from(">ii", shx, _SHP_HEADER + 8 * index)
    record = shp[2 * offset_words : 2 * offset_words + 8 + 2 * length_words]
    header = bytearray(_SHP_HEADER)
    struct.pack_into(">i", header, 0, 9994)
    struct.pack_into(">i", header, 24, (_SHP_HEADER + len(record)) // 2)
    struct.pack_into("<ii", header, 28, 1000, 5)
    return lakemap._read_shp(bytes(header) + record)[0]


@traced
def gdw_features(zip_path, gdw_ids) -> dict[int, tuple[dict, list[np.ndarray]]]:
    """The GDW reservoirs with ids ``gdw_ids``: their attributes and rings, by id. Raises where
    one is missing."""
    want = set(gdw_ids)
    with zipfile.ZipFile(Path(zip_path)) as zf:
        records = lakemap._read_dbf(_member(zf, "dbf"))
        shx = _member(zf, "shx")
        shp = _member(zf, "shp")
    if len(shx) != _SHP_HEADER + 8 * len(records):
        raise ValueError(
            f"{len(records)} attribute records but a {len(shx)}-byte index"
        )
    out = {}
    for i, attrs in enumerate(records):
        gdw = int(float(attrs["GDW_ID"]))
        if gdw in want:
            out[gdw] = (attrs, _shape(shp, shx, i))
    missing = want - out.keys()
    if missing:
        raise ValueError(f"GDW ids not in the archive: {sorted(missing)}")
    return out


@traced
def bake_reservoir_lakes(zip_path, out_path, table_path=TABLE) -> dict:
    """Bakes the table's reservoirs to ``out_path`` and returns a summary. Every reservoir must
    hold a cell."""
    rows = read_table(table_path)
    found = gdw_features(zip_path, [r["gdw_id"] for r in rows if "outline_file" not in r])
    features = []
    for r in rows:
        if "outline_file" in r:
            # New impoundments may have a GDW barrier without a polygon.
            source = Path(table_path).parent / r["outline_file"]
            rings = json.loads(source.read_text(encoding="utf-8"))["rings"]
            features.append(({}, [np.asarray(ring, dtype=float) for ring in rings]))
            continue
        attrs, rings = found[r["gdw_id"]]
        year = int(float(attrs.get("YEAR_DAM", "-99")))
        if year != r["fill_year"]:
            _log.info(
                "%s: GDW dam year %d, table fill year %d",
                r["name"],
                year,
                r["fill_year"],
            )
        features.append((attrs, rings))
    ids = lakemap.rasterise(features)
    cells = np.bincount(ids.ravel(), minlength=len(rows) + 1)[1:]
    empty = [r["name"] for r, n in zip(rows, cells) if n == 0]
    if empty:
        raise ValueError(f"reservoirs holding no cell: {empty}")
    levels = np.array([r["level_m"] for r in rows], dtype=np.float32)
    blob = lakemap.encode(ids, levels)
    Path(out_path).write_bytes(blob)
    summary = {
        "reservoirs": len(rows),
        "cells": {r["name"]: int(n) for r, n in zip(rows, cells)},
        "bytes": len(blob),
    }
    _log.info("reservoir lakes: %s", summary)
    return summary


@traced
def main(argv=None) -> int:
    """``timefly-bake reservoir-lakes --zip GDW_v1_0_shp.zip --out FILE``."""
    import argparse

    from timefly_bake import log

    p = argparse.ArgumentParser(
        prog="timefly-bake reservoir-lakes",
        description="Bake the listed reservoirs' outlines from Global Dam Watch (M6 Task 20).",
    )
    p.add_argument("--zip", type=Path, required=True, help="GDW_v1_0_shp.zip")
    p.add_argument(
        "--out", type=Path, required=True, help="output file (reservoir_lakes.bin)"
    )
    p.add_argument(
        "--table", type=Path, default=TABLE, help="the reservoir table (JSON)"
    )
    p.add_argument("--log-level", default="INFO", help="stderr log level")
    args = p.parse_args(argv)
    log.configure(None, args.log_level)
    try:
        bake_reservoir_lakes(args.zip, args.out, args.table)
    except Exception as exc:  # already logged with its traceback by @traced
        _log.error("reservoir lake bake failed: %s", exc)
        return 1
    return 0


__all__ = ["bake_reservoir_lakes", "gdw_features", "read_table"]
