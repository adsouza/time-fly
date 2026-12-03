"""Pure transforms for the region-world tiles: lattice, tile split, Koppen mode resample.

Everything here works on arrays held in memory; the loaders (``etopo``, ``koppen``) and the
writer (``tile_bake.write_tiles``) do the I/O.

Lattice. The ETOPO 2022 60 arc-second product is cell-registered (cell centres half a step in
from the edges). Tiles are sampled on the *node* lattice instead, with both tile edges included,
so :func:`cell_to_node_mean` and :func:`mode_resample_nodes` move cell grids onto nodes. Node
arrays are ordered south to north, ``180 * per_deg + 1`` rows by ``360 * per_deg`` columns from
lon -180 (the 180 E column is the -180 column, so longitude wraps).

Overview. One global grid at 5 arc-minutes (1/12 degree) for region aprons: each node is the
mean (elevation) and mode (Koppen) of the 5 x 5 block of 60 arc-second nodes centred on it, with
longitude wrapping and pole rows clamped as in :func:`cell_to_node_mean`. It is a node lattice
like the tiles: rows from 90 N to 90 S and columns from lon -180 to +180, both edges included.

Tiles. Tile ``(row, col)`` covers ``TILE_DEG`` x ``TILE_DEG`` degrees; row 0 is the northernmost
(lat 85..90 N), column 0 starts at lon -180. Inside a tile row 0 is the northern edge. Channel 0
is elevation in metres and channel 1 the Koppen code, both float16.
"""

from __future__ import annotations

import os
from collections.abc import Iterator
from concurrent.futures import ThreadPoolExecutor

import numpy as np

from timefly_bake.log import traced

TILE_DEG = 5
TILE_ROWS = 180 // TILE_DEG
TILE_COLS = 360 // TILE_DEG
PER_DEG = 60  # 60 arc-second lattice
_CHUNK_ROWS = 512
OVERVIEW_FACTOR = 5  # 60 arc-second nodes per overview step: 5 arc-minutes
OVERVIEW_ROWS = 180 * PER_DEG // OVERVIEW_FACTOR + 1
OVERVIEW_COLS = 360 * PER_DEG // OVERVIEW_FACTOR + 1
_OVERVIEW_CHUNK = 64  # overview rows per chunk
# Threads for the chunked transforms; numpy releases the GIL in the array operations they use.
WORKERS = os.cpu_count() or 1


@traced
def tile_bounds(row: int, col: int) -> tuple[int, int, int, int]:
    """``(lat_n, lat_s, lon_w, lon_e)`` in degrees of tile ``(row, col)``."""
    if not (0 <= row < TILE_ROWS and 0 <= col < TILE_COLS):
        raise ValueError(f"tile ({row}, {col}) is outside the {TILE_ROWS} x {TILE_COLS} grid")
    lat_n = 90 - TILE_DEG * row
    lon_w = -180 + TILE_DEG * col
    return lat_n, lat_n - TILE_DEG, lon_w, lon_w + TILE_DEG


@traced
def split_tiles(
    elev: np.ndarray, koppen: np.ndarray, per_deg: int = PER_DEG
) -> Iterator[tuple[int, int, np.ndarray]]:
    """Yield ``(row, col, tile)`` for all 36 x 72 tiles; ``tile`` is float16 ``(n, n, 2)`` with
    ``n = 5 * per_deg + 1``. Neighbouring tiles share their edge samples, and column 71 wraps to
    column 0 across the antimeridian. ``elev`` and ``koppen`` are node lattices (see module doc).
    """
    shape = (180 * per_deg + 1, 360 * per_deg)
    if elev.shape != shape or koppen.shape != shape:
        raise ValueError(f"expected node lattices of {shape}, got {elev.shape} and {koppen.shape}")
    step = TILE_DEG * per_deg
    for row in range(TILE_ROWS):
        south = (TILE_ROWS - 1 - row) * step
        e_band = elev[south : south + step + 1][::-1]
        k_band = koppen[south : south + step + 1][::-1]
        for col in range(TILE_COLS):
            cols = np.arange(col * step, col * step + step + 1) % shape[1]
            tile = np.empty((step + 1, step + 1, 2), dtype=np.float16)
            tile[..., 0] = e_band[:, cols]
            tile[..., 1] = k_band[:, cols]
            yield row, col, tile


@traced
def mode_resample(codes: np.ndarray, factor: int) -> np.ndarray:
    """Most frequent non-zero code in each ``factor`` x ``factor`` block of ``codes`` (0 means
    no data). A block of only zeros gives 0; equal counts go to the smaller code.

    Row chunks run on :data:`WORKERS` threads. Each chunk either counts every class over the
    block (cost grows with the number of classes) or, for ``uint8`` codes with fewer cells per
    block than classes, compares each cell with the others in its block; both give the same
    answer."""
    codes = np.asarray(codes)
    h, w = codes.shape
    if factor < 1 or h % factor or w % factor:
        raise ValueError(f"shape {codes.shape} is not a multiple of factor {factor}")
    classes = [int(c) for c in np.unique(codes) if c != 0]
    out = np.zeros((h // factor, w // factor), dtype=codes.dtype)
    if not classes:
        return out
    pairwise = codes.dtype == np.uint8 and factor * factor < len(classes)
    step = max(1, _CHUNK_ROWS // factor) * factor

    def chunk(r0: int) -> None:
        block = codes[r0 : r0 + step].reshape(-1, factor, w // factor, factor)
        pick = _block_mode_pairwise(block) if pairwise else _block_mode_by_class(block, classes)
        out[r0 // factor : (r0 + step) // factor] = pick

    starts = range(0, h, step)
    if WORKERS > 1 and len(starts) > 1:
        with ThreadPoolExecutor(min(WORKERS, len(starts))) as pool:
            list(pool.map(chunk, starts))
    else:
        for r0 in starts:
            chunk(r0)
    return out


def _block_mode_by_class(block: np.ndarray, classes: list[int]) -> np.ndarray:
    """:func:`mode_resample` of ``block`` (``rows, f, cols, f``) by counting each class."""
    best = np.zeros(block.shape[:3:2], dtype=np.int32)
    pick = np.zeros(block.shape[:3:2], dtype=block.dtype)
    for c in classes:
        count = (block == c).sum(axis=(1, 3), dtype=np.int32)
        better = count > best  # strict: ascending classes keep the smaller code on a tie
        best = np.where(better, count, best)
        pick = np.where(better, np.asarray(c, dtype=block.dtype), pick)
    return pick


def _block_mode_pairwise(block: np.ndarray) -> np.ndarray:
    """:func:`mode_resample` of a ``uint8`` ``block`` (``rows, f, cols, f``) by counting, for
    each cell, the cells in its block that equal it. The winner maximises
    ``count * 256 + (255 - code)``: the highest count, then the smaller code. Zero cells score
    nothing, so a block with no non-zero cell keeps 0."""
    rows, f, cols, _ = block.shape
    cells = block.transpose(0, 2, 1, 3).reshape(rows, cols, f * f)
    best = np.zeros((rows, cols), dtype=np.int32)
    count = np.empty((rows, cols), dtype=np.int32)
    for k in range(f * f):
        code = cells[..., k]
        count.fill(0)
        for j in range(f * f):
            count += cells[..., j] == code
        score = count * 256 + (255 - code.astype(np.int32))
        score[code == 0] = 0
        np.maximum(best, score, out=best)
    return (255 - (best & 255)).astype(np.uint8) * (best > 0)


@traced
def mode_resample_nodes(codes: np.ndarray, factor: int) -> np.ndarray:
    """Mode-resample a cell grid onto the lattice nodes at every ``factor``-th cell boundary.

    ``codes`` is south to north, ``h`` x ``w`` cells with longitude wrapping; ``factor`` must be
    even. Node ``(i, j)`` takes the mode of the ``factor`` cells centred on it, so the result is
    ``(h / factor + 1)`` x ``(w / factor)`` and pole rows see only the nearest cells."""
    if factor % 2:
        raise ValueError(f"factor must be even to centre windows on nodes, got {factor}")
    half = factor // 2
    padded = np.pad(codes, ((half, half), (0, 0)), mode="edge")
    padded = np.roll(padded, half, axis=1)
    return mode_resample(padded, factor)


@traced
def cell_to_node_mean(cells: np.ndarray) -> np.ndarray:
    """Move a cell-registered grid (south to north, longitude wrapping) onto the node lattice
    by averaging the four cells around each node; pole rows average their two nearest cells."""
    h, w = cells.shape
    out = np.empty((h + 1, w), dtype=np.float32)
    for i0 in range(0, h + 1, _CHUNK_ROWS):
        idx = np.arange(i0, min(i0 + _CHUNK_ROWS, h + 1))
        band = 0.5 * (cells[np.clip(idx - 1, 0, h - 1)] + cells[np.clip(idx, 0, h - 1)])
        out[idx] = 0.5 * (band + np.roll(band, 1, axis=1))
    return out


@traced
def overview(
    elev: np.ndarray, koppen: np.ndarray, per_deg: int = PER_DEG, factor: int = OVERVIEW_FACTOR
) -> np.ndarray:
    """The global overview grid: float16 ``(h, w, 2)``, north first, both longitude edges
    included (column 0 equals the last column). ``elev`` and ``koppen`` are node lattices (see
    module doc); ``factor`` must be odd so blocks centre on nodes. Elevation is the block mean,
    the Koppen code the block mode under :func:`mode_resample`'s rules."""
    rows, cols = 180 * per_deg + 1, 360 * per_deg
    if elev.shape != (rows, cols) or koppen.shape != (rows, cols):
        raise ValueError(f"expected node lattices of {(rows, cols)}, got {elev.shape} and {koppen.shape}")
    if factor % 2 == 0 or (rows - 1) % factor or cols % factor:
        raise ValueError(f"factor {factor} must be odd and divide the lattice {(rows, cols)}")
    half = factor // 2
    out_rows, out_cols = (rows - 1) // factor + 1, cols // factor
    out = np.empty((out_rows, out_cols + 1, 2), dtype=np.float16)
    for i0 in range(0, out_rows, _OVERVIEW_CHUNK):
        i1 = min(i0 + _OVERVIEW_CHUNK, out_rows)
        # Source rows of each block, pole rows clamped; columns rolled so blocks start at 0.
        src = np.clip(np.arange(i0 * factor - half, i1 * factor - half), 0, rows - 1)
        e = np.roll(elev[src].astype(np.float64), half, axis=1)
        k = np.roll(koppen[src], half, axis=1)
        mean = e.reshape(i1 - i0, factor, out_cols, factor).mean(axis=(1, 3))
        mode = mode_resample(k, factor)
        # Node row i counts from the south; the output is north first.
        dst = slice(out_rows - i1, out_rows - i0)
        out[dst, :out_cols, 0] = mean[::-1]
        out[dst, :out_cols, 1] = mode[::-1]
    out[:, out_cols, :] = out[:, 0, :]
    return out
