# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy","pyarrow","fsspec","aiohttp","requests","scipy","shapely==2.2.0"]
# ///
"""Marina outlines (`data/industry/modern/marinas.json`), where the game moors yachts.

Tony, 2026-12-27: "there should be many small yachts & sailboats in the marina." The docks are
the modern pier survey's (`bake_metro_piers.py`); this table says which of them are a marina's.
The outlines are OpenStreetMap's `leisure=marina` areas, from the Overture base theme's land use,
class `marina`. Many a well-known harbour has its docks mapped and no marina (Marseille, Porto
Cervo, Nantucket, Barcelona's Reial Club Marítim), so a cluster of narrow piers is taken for one
(`unmarked`). Only those that reach a surveyed pier area are kept: `bake_marina_docks.py` draws the
rest.

    uv run --script tools/bakers/bake_marinas.py /tmp/marina-cache

The cache holds one file per Overture part, so an interrupted fetch goes on where it stopped.
"""

import argparse
import json
import math
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
import shapely as sh
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components

PROJECT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(PROJECT / "tools" / "bake"))
from timefly_bake.log import configure, traced

RELEASE = "2026-11-18.0"
MODERN = PROJECT / "data/industry/modern"
# Mappers draw an outline along the outermost docks, and boats lie outside those too.
MARGIN_M = 8.0
# How far (degrees, about 2 m) a simplified outline may stray.
SIMPLIFY_DEG = 2e-5
# The table's unit: 1e-5 degrees, about a metre.
UNITS_PER_DEG = 100_000
M_PER_DEG = 111_195.0
# How far (degrees, about 15 m) from a marina's outline its piers may lie.
NEAR_DEG = 1.5e-4
# Piers no more than so far (m) apart are a harbour's, if together they are so long (m) and enough
# of them are docks: at least so many, and half of them, or a great many. A dock is at least so
# long and a pier at most so wide (m), or it is a ship's quay.
APART_M, ENOUGH_M, DOCKS, MANY_DOCKS, DOCK_M, WIDE_M = 50.0, 400.0, 4, 15, 30.0, 12.0
# Places (longitude, latitude) among piers where no boats moor: Gantry Plaza State Park in New York,
# whose four piers are for walking and fishing (no boat on the aerial photograph of 2024).
NO_BOATS = [(-73.9599, 40.7443)]


@traced
def fetch(cache, release, kind, wanted):
    """Every shape of a class in the base theme's `kind`, one parquet file per part of it."""
    import fsspec
    import pyarrow as pa
    import pyarrow.compute as pc
    import pyarrow.parquet as pq

    from timefly_bake import overture

    fs = fsspec.filesystem("https", client_kwargs={"trust_env": True})
    cache.mkdir(parents=True, exist_ok=True)

    def one(key):
        out = cache / (Path(key).stem + ".parquet")
        if out.exists():
            return
        file = pq.ParquetFile(
            fs.open(f"{overture.HOST}/{key}", block_size=1 << 20), pre_buffer=True
        )
        meta, tables = file.metadata, []
        names = [
            meta.row_group(0).column(i).path_in_schema for i in range(meta.num_columns)
        ]
        column = names.index("class")
        for g in range(meta.num_row_groups):
            stats = meta.row_group(g).column(column).statistics
            if (
                stats is not None
                and stats.has_min_max
                and not stats.min <= wanted <= stats.max
            ):
                continue
            keep = pc.equal(
                file.read_row_group(g, columns=["class"]).column("class"), wanted
            )
            if pc.any(keep).as_py():
                rows = file.read_row_group(g, columns=["id", "geometry"])
                tables.append(rows.filter(keep))
        tmp = out.with_suffix(".tmp")
        if tables:
            pq.write_table(pa.concat_tables(tables), tmp, compression="zstd")
        else:
            tmp.write_bytes(b"")
        tmp.replace(out)

    with ThreadPoolExecutor(6) as pool:
        list(pool.map(one, overture.keys(release, "base", kind)))


@traced
def read(cache, kind, wanted, release=RELEASE):
    """The shapes of one class of Overture's `kind`, fetched into the cache at first."""
    import pyarrow.parquet as pq

    folder = cache if wanted == "marina" else cache / wanted
    fetch(folder, release, kind, wanted)
    parts = [p for p in sorted(folder.glob("*.parquet")) if p.stat().st_size]
    tables = (pq.read_table(p, columns=["geometry"]) for p in parts)
    return sh.from_wkb([g for t in tables for g in t["geometry"].to_pylist()])


@traced
def areas_of(shape):
    """The polygons of a shape, mended; none for a marina mapped as a point or a line."""
    parts = sh.get_parts(sh.make_valid(shape))
    return [p for q in parts for p in sh.get_parts(q) if p.geom_type == "Polygon"]


@traced
def widen(area):
    """An outline with its margin, simplified and without holes."""
    k = math.cos(math.radians(area.centroid.y))
    metres = sh.transform(area, lambda p: p * [M_PER_DEG * k, M_PER_DEG])
    grown = metres.buffer(MARGIN_M, join_style="mitre")
    degrees = sh.transform(grown, lambda p: p / [M_PER_DEG * k, M_PER_DEG])
    return sh.Polygon(degrees.exterior).simplify(SIMPLIFY_DEG)


@traced
def widened(area):
    """The outline with its margin as the table's flat ring of coordinates."""
    ring = [
        (round(x * UNITS_PER_DEG), round(y * UNITS_PER_DEG))
        for x, y in widen(area).exterior.coords
    ]
    return [v for i, p in enumerate(ring[:-1]) if p != ring[i - 1] or i == 0 for v in p]


def _mercator(at):
    """Places (degrees) on a conformal map, in metres at the equator."""
    lat = np.log(np.tan(np.pi / 4 + np.radians(at[:, 1]) / 2))
    return np.c_[at[:, 0], np.degrees(lat)] * M_PER_DEG


def _degrees(at):
    lat = 2 * np.arctan(np.exp(np.radians(at[:, 1] / M_PER_DEG))) - np.pi / 2
    return np.c_[at[:, 0] / M_PER_DEG, np.degrees(lat)]


@traced
def unmarked(piers, marinas):
    """The outlines of the harbours that `piers` make up away from any of the mapped `marinas`."""
    lone = sh.get_dimensions(piers) > 0
    lone[np.unique(sh.STRtree(sh.buffer(marinas, NEAR_DEG)).query(piers, "intersects")[0])] = False
    piers = piers[lone]
    scale = np.cos(np.radians(sh.get_y(sh.centroid(piers))))
    piers = sh.transform(piers, _mercator)
    area = sh.get_dimensions(piers) == 2
    length = np.where(area, sh.length(piers) / 2, sh.length(piers)) * scale
    narrow = sh.area(piers) * scale**2 < WIDE_M * length
    piers, scale, length = piers[narrow], scale[narrow], length[narrow]
    near = sh.STRtree(piers).query(piers, "dwithin", distance=APART_M / scale)
    links = coo_matrix((np.ones(near.shape[1]), near), (len(piers), len(piers)))
    of = connected_components(links)[1]
    docks = np.bincount(of, length >= DOCK_M)
    enough = (docks >= DOCKS) & (docks >= np.bincount(of) / 2) | (docks >= MANY_DOCKS)
    enough &= np.bincount(of, length) >= ENOUGH_M
    order = np.argsort(of, kind="stable")
    outlines = []
    for cluster in np.split(order, np.flatnonzero(np.diff(of[order])) + 1):
        if enough[of[cluster[0]]]:
            wide = sh.union_all(sh.buffer(piers[cluster], (APART_M / 2 + 1) / scale[cluster]))
            for part in sh.get_parts(wide):
                outline = sh.Polygon(part.exterior).simplify(2 / scale[cluster[0]])
                outlines.append(sh.transform(outline, _degrees))
    return np.array(outlines, dtype=object)


@traced
def known(piers, marinas):
    """The mapped `marinas`' outlines and those of the `unmarked` harbours."""
    mapped = np.array([p for m in marinas for p in areas_of(m)])
    others = unmarked(piers, mapped)
    print(f"{len(mapped)} marinas and {len(others)} harbours of piers alone")
    return np.concatenate([mapped, others])


@traced
def bake(marinas, pier_areas):
    """The rings of the marinas that reach a pier area, in west-to-east order."""
    areas = sh.STRtree([sh.box(*(v * 1e-7 for v in b[:4])) for b in pier_areas])
    reaching = np.unique(areas.query(marinas, "intersects")[0])
    rings = {
        tuple(widened(p))
        for p in marinas[reaching]
        if not sh.intersects_xy(p, *np.transpose(NO_BOATS)).any()
    }
    return sorted(list(r) for r in rings if len(r) >= 6)


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cache", type=Path)
    parser.add_argument("--release", default=RELEASE)
    args = parser.parse_args()
    configure(args.cache)
    marinas = read(args.cache, "land_use", "marina", args.release)
    piers = read(args.cache, "infrastructure", "pier", args.release)
    cities = len(json.loads((MODERN / "audit.json").read_text())["sites"])
    index = json.loads((MODERN / "index.json").read_text())[:cities]
    rings = bake(known(piers, marinas), index)
    lines = ",\n".join(json.dumps(r, separators=(",", ":")) for r in rings)
    (MODERN / "marinas.json").write_text(f"[\n{lines}\n]\n")
    print(f"{len(rings)} marinas, {sum(map(len, rings)) // 2} corners")


if __name__ == "__main__":
    main()
