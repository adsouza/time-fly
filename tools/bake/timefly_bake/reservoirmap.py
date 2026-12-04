"""The reservoir map (water-fit Task 8): Natural Earth 1:10m reservoirs with their dam years,
rasterised onto the lake map's 3 arc-minute grid (:mod:`timefly_bake.lakemap`).

The terrain the game samples is today's (ETOPO), so a reservoir's flat surface and the gorge its
dam closes are in it. The lattice cannot see the gorge, holds water behind it, and drew Lake
Powell 2,000 years ago. Before a reservoir's dam year, the continental pass breaches a closed
basin that lies on it (``timefly_core::hydrology::lakes``).

Kept: the ``Reservoir`` features (``featurecla``) other than the natural lakes a dam regulates or
raised (:data:`NATURAL_LAKES`: they stood before their dams). Each keeps its ``year`` attribute,
the dam's (0 where Natural Earth gives none, ``-99``: such a reservoir is taken to postdate every
past era). Cells are the lake map's (a cell centre inside the rings), then grown by one cell in
the eight directions (:func:`grow`), since a reservoir is a drowned canyon narrower than the
lattice's 10 km spacing and its nodes stand on the canyon's rims.

The file is the lake map's format (``b"TFLM"``, version 1), with each reservoir's dam year
(CE, as f32) in place of a lake's level.
"""

from __future__ import annotations

import logging
from pathlib import Path

import numpy as np

from timefly_bake import lakemap
from timefly_bake.log import traced

_log = logging.getLogger(__name__)

RESERVOIR_CLASS = "Reservoir"

# Natural Earth reservoirs that are natural lakes, regulated or raised by a dam: Natural Earth
# names, checked against each lake's own history. They are not reservoirs for the past.
NATURAL_LAKES = frozenset(
    {
        "Akkajaure",
        "Cedar Lake",
        "Kemijärvi",
        "Koitere",
        "Lac Bermen",
        "Lac Saint-Jean",
        "Lac Seul",
        "Lake Abitibi",
        "Lake Chelan",
        "Lake Coleridge",
        "Lake Habbaniyah",
        "Lake Hawea",
        "Lake Il'Men'",
        "Lake Imandra",
        "Lake Kovdozero",
        "Lake Manapouri",
        "Lake Monowai",
        "Lake Pukaki",
        "Lake Te Anau",
        "Lake Waikaremoana",
        "Lake Zaysan",
        "Lower Arrow Lake",
        "Mjøsa",
        "Ondozero",
        "Ossokmanuan Lake",
        "Oulujärvi",
        "Ozero Kubenskoye",
        "Rikkavesi",
        "Sipiwesk Lac",
        "Southern Indian Lake",
        "Stora Lulevatten",
        "Umbozero Lake",
        "Umfreville Lake",
        "Upper Arrow Lake",
    }
)


def dam_year(attrs: dict) -> int:
    """The feature's dam year (CE), or 0 where Natural Earth gives none."""
    try:
        year = int(str(attrs.get("year", "")).strip())
    except ValueError:
        return 0
    return max(year, 0)


@traced
def reservoir_features(zip_path) -> list[tuple[dict, list[np.ndarray]]]:
    """The shapefile's reservoirs that are not natural lakes, in file order."""
    features = lakemap.read_shapefile(zip_path)
    kept = [
        (a, rings)
        for a, rings in features
        if a.get("featurecla") == RESERVOIR_CLASS and rings and a.get("name") not in NATURAL_LAKES
    ]
    _log.info("kept %d reservoirs", len(kept))
    return kept


def grow(ids: np.ndarray) -> np.ndarray:
    """``ids`` with every empty cell beside a reservoir (in the eight directions, wrapping east
    to west) taking the highest id among its neighbours. Cells already held keep their id."""
    out = ids.copy()
    padded = np.pad(ids, ((1, 1), (0, 0)))
    best = np.zeros_like(ids)
    for dr in (-1, 0, 1):
        rows = padded[1 + dr : 1 + dr + ids.shape[0]]
        for dc in (-1, 0, 1):
            if dr or dc:
                best = np.maximum(best, np.roll(rows, -dc, axis=1))
    empty = ids == 0
    out[empty] = best[empty]
    return out


@traced
def bake_reservoir_map(zip_path, out_path) -> dict:
    """Bakes the reservoir map to ``out_path`` and returns a summary. Reservoirs that hold no
    cell are left out, and the rest are numbered in file order."""
    features = reservoir_features(zip_path)
    ids = lakemap.rasterise(features)
    present = np.unique(ids[ids > 0])
    kept = [features[i - 1] for i in present]
    renumber = np.zeros(len(features) + 1, dtype=np.uint16)
    renumber[present] = np.arange(1, len(present) + 1, dtype=np.uint16)
    ids = grow(renumber[ids])
    years = np.array([dam_year(a) for a, _ in kept], dtype=np.float32)
    blob = lakemap.encode(ids, years)
    Path(out_path).write_bytes(blob)
    summary = {
        "reservoirs": len(kept),
        "undated": int(np.count_nonzero(years == 0)),
        "cells": int(np.count_nonzero(ids)),
        "bytes": len(blob),
    }
    _log.info("reservoir map: %s", summary)
    return summary


def main(argv=None) -> int:
    """``timefly-bake reservoirs --zip ne_10m_lakes.zip --out FILE``."""
    import argparse

    from timefly_bake import log

    p = argparse.ArgumentParser(
        prog="timefly-bake reservoirs",
        description="Bake the reservoir map with dam years (water-fit Task 8).",
    )
    p.add_argument("--zip", type=Path, required=True, help="ne_10m_lakes.zip")
    p.add_argument("--out", type=Path, required=True, help="output file (reservoir_map.bin)")
    p.add_argument("--log-level", default="INFO", help="stderr log level")
    args = p.parse_args(argv)
    log.configure(None, args.log_level)
    try:
        bake_reservoir_map(args.zip, args.out)
    except Exception as exc:  # already logged with its traceback by @traced
        _log.error("reservoir map bake failed: %s", exc)
        return 1
    return 0


__all__ = ["NATURAL_LAKES", "bake_reservoir_map", "dam_year", "grow", "reservoir_features"]
