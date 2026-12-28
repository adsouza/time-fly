# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy","pyarrow","fsspec","aiohttp","requests","shapely==2.2.0"]
# ///
"""Marina outlines (`data/industry/modern/marinas.json`), where the game moors yachts.

Tony, 2026-12-27: "there should be many small yachts & sailboats in the marina." The docks are
the modern pier survey's (`bake_metro_piers.py`); this table says which of them are a marina's.
The outlines are OpenStreetMap's `leisure=marina` areas, from the Overture base theme's land use,
class `marina`. Only those that reach a surveyed pier area are kept, since no docks are drawn
anywhere else.

    uv run --script tools/bakers/bake_marinas.py /tmp/marina-cache

The cache holds one file per Overture part, so an interrupted fetch goes on where it stopped.
"""

import argparse
import json
import math
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import shapely as sh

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


@traced
def bake(shapes, pier_areas):
    """The rings of the marinas that reach a pier area, in west-to-east order."""
    areas = sh.STRtree([sh.box(*(v * 1e-7 for v in b[:4])) for b in pier_areas])
    kept = [p for s in shapes for p in areas_of(s) if len(areas.query(p, "intersects"))]
    rings = {tuple(widened(p)) for p in kept}
    return sorted(list(r) for r in rings if len(r) >= 6)


@traced
def main():
    import pyarrow.parquet as pq

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cache", type=Path)
    parser.add_argument("--release", default=RELEASE)
    args = parser.parse_args()
    configure(args.cache)
    fetch(args.cache, args.release, "land_use", "marina")
    shapes = [
        sh.from_wkb(g)
        for part in sorted(args.cache.glob("*.parquet"))
        if part.stat().st_size
        for g in pq.read_table(part, columns=["geometry"])["geometry"].to_pylist()
    ]
    rings = bake(shapes, json.loads((MODERN / "index.json").read_text()))
    lines = ",\n".join(json.dumps(r, separators=(",", ":")) for r in rings)
    (MODERN / "marinas.json").write_text(f"[\n{lines}\n]\n")
    print(f"{len(rings)} marinas of {len(shapes)}, {sum(map(len, rings)) // 2} corners")


if __name__ == "__main__":
    main()
