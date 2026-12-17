"""``timefly-bake tiles``: bake the region-world tiles from ETOPO 2022 and Koppen-Geiger.

Reads ``etopo/`` and ``koppen/`` under the raw tree and writes the tiles and overview described
in ``data/README.md`` (Region tiles). The pure transforms are in :mod:`timefly_bake.tiles`.

CI caches this bake's output under a key that hashes only the ``timefly_bake`` modules this
module imports, directly or not (``timefly_bake.cache_key``), so keep the tile bake's code
reachable from here and do not import :mod:`timefly_bake.cli`, which pulls in every other bake.
"""

from __future__ import annotations

import argparse
import errno
import hashlib
import json
import logging
import tempfile
import time
from collections import deque
from concurrent.futures import Future, ThreadPoolExecutor
from pathlib import Path

from timefly_bake import etopo, formats, koppen, log, tiles
from timefly_bake.log import traced

_log = logging.getLogger(__name__)
MANIFEST_NAME = "manifest.json"

TILES_MANIFEST_VERSION = 2
ETOPO_RAW = "etopo/ETOPO_2022_v1_60s_N90W180_surface.tif"
KOPPEN_RAW = "koppen/koppen_geiger_tif.zip"
OVERVIEW_NAME = "overview.tfgrid"


@traced
def write_tiles(elev, koppen_codes, out, sources: dict, per_deg: int = tiles.PER_DEG) -> dict:
    """Publish a complete tile generation, with manifest replacement as the commit point."""
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix=".tile-bake-", dir=out) as tmp:
        stage = Path(tmp)
        payloads = stage / "payloads"
        payloads.mkdir()
        manifest = _write_tile_payloads(elev, koppen_codes, payloads, sources, per_deg)
        generation = hashlib.sha256(json.dumps(manifest, sort_keys=True).encode()).hexdigest()
        manifest["generation"] = generation
        destination = out / generation
        # Concurrent identical bakes can publish the same immutable directory.
        try:
            payloads.rename(destination)
        except OSError as error:
            if error.errno not in (errno.EEXIST, errno.ENOTEMPTY) or not destination.is_dir():
                raise
            # A directory left by a partial copy can have the correct name.
            # Only reuse it if all newly baked payloads are already intact.
            for entry in manifest["tiles"]:
                name = f"r{entry['row']:02}c{entry['col']:02}.tfgrid"
                _verify_existing(destination / name, entry)
            _verify_existing(destination / OVERVIEW_NAME, manifest["overview"])
        staged = stage / MANIFEST_NAME
        staged.write_text(json.dumps(manifest, indent=1) + "\n", encoding="utf-8")
        staged.replace(out / MANIFEST_NAME)
        return manifest


def _verify_existing(path: Path, entry: dict) -> None:
    if not path.is_file() or path.stat().st_size != entry["bytes"] or _sha256(path) != entry["sha256"]:
        raise ValueError(f"damaged tile generation at {path}, cannot reuse it")


def _write_tile(out, row, col, tile) -> dict:
    path = out / f"r{row:02}c{col:02}.tfgrid"
    formats.write_terrain_grid(path, tile)
    blob = path.read_bytes()
    return {"row": row, "col": col, "bytes": len(blob), "sha256": hashlib.sha256(blob).hexdigest()}


def _write_tile_payloads(elev, koppen_codes, out, sources, per_deg):
    # zstd releases the GIL while it compresses, so the tiles compress on tiles.WORKERS threads.
    # At most a few tiles per thread wait in memory, and the entries keep split_tiles' order.
    entries = []
    pending: deque[Future] = deque()
    with ThreadPoolExecutor(tiles.WORKERS) as pool:
        for row, col, tile in tiles.split_tiles(elev, koppen_codes, per_deg):
            pending.append(pool.submit(_write_tile, out, row, col, tile))
            if len(pending) >= 4 * tiles.WORKERS:
                entries.append(pending.popleft().result())
        entries.extend(f.result() for f in pending)
    path = out / OVERVIEW_NAME
    formats.write_terrain_grid(path, tiles.overview(elev, koppen_codes, per_deg))
    blob = path.read_bytes()
    manifest = {
        "version": TILES_MANIFEST_VERSION,
        "tile_deg": tiles.TILE_DEG,
        "samples": tiles.TILE_DEG * per_deg + 1,
        "sources": dict(sources),
        "tiles": entries,
        "overview": {"bytes": len(blob), "sha256": hashlib.sha256(blob).hexdigest()},
    }
    return manifest


@traced
def bake_tiles(raw, out) -> dict:
    """Bake the ETOPO 2022 and Koppen-Geiger tiles from ``raw`` into ``out``; returns the manifest."""
    raw, out = Path(raw), Path(out)
    etopo_path, koppen_path = raw / ETOPO_RAW, raw / KOPPEN_RAW
    for p in (etopo_path, koppen_path):
        if not p.is_file():
            raise FileNotFoundError(f"missing {p}")
    started = time.perf_counter()
    sources = {"etopo": _sha256(etopo_path), "koppen": _sha256(koppen_path)}
    for name, digest in sources.items():
        _log.debug("input %s sha256 %s", name, digest)
    elev = etopo.load(etopo_path)
    kop = koppen.load(koppen_path)
    manifest = write_tiles(elev, kop, out, sources)
    sizes = [t["bytes"] for t in manifest["tiles"]]
    _log.info(
        "tiles done in %.1f s: %d tiles, %.2f MB, largest %d bytes; overview %d bytes",
        time.perf_counter() - started,
        len(sizes),
        sum(sizes) / 1e6,
        max(sizes),
        manifest["overview"]["bytes"],
    )
    return manifest


@traced
def main(argv) -> int:
    p = argparse.ArgumentParser(
        prog="timefly-bake tiles", description="Bake 5 degree ETOPO 2022 + Koppen-Geiger tiles."
    )
    p.add_argument("--raw", type=Path, required=True, help="raw download tree (data/raw)")
    p.add_argument("--out", type=Path, required=True, help="output directory")
    p.add_argument("--log-level", default="INFO", help="stderr log level (bake.log is DEBUG)")
    args = p.parse_args(argv)
    log.configure(args.out, args.log_level)
    try:
        try:
            bake_tiles(args.raw, args.out)
        except Exception as exc:  # already logged with its traceback by @traced
            _log.error("tile bake failed: %s", exc)
            return 1
        return 0
    finally:
        log.configure(None, args.log_level)


def _sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()
