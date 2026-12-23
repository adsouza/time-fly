# /// script
# requires-python = ">=3.12"
# dependencies = ["numba","numpy","scipy","pyarrow","fsspec","aiohttp","shapely==2.2.0","zstandard==0.25.0"]
# ///
"""Plazas for the mapped parking lots of city centres (`data/buildings/modern/grounds.bin`, kind 6).

Tony, 2026-12-18: "I'd prefer not to depict infrastructure dedicated to private automobiles",
then "Keep what exists, especially in suburbs, but let's use plazas over parking lots in city
cores." On 2026-12-22 he asked for the same in small centres such as Kitchener's, and kept the
suburbs' lots as they are. So a mapped parking lot (`bake_metro_grounds.py`, kind 1) in a city
centre becomes a plaza (kind 6), which the game paves with planting beds
(`crates/timefly_core/src/settlement/city/mapped_grounds.rs`); the suburbs' keep their asphalt.

A lot's surroundings are measured by their floor area ratio: the surveyed buildings' volume
within `RADIUS_M` of its centre (the pinned `modern-buildings` packs, `fetch_modern.py`), over
`STOREY_M` a storey, divided by the circle's area. A lot is in a city centre when

- the ratio is at least `CORE_FAR`, as in a big city's core, or
- it is at least `CENTRE_FAR`, and the point OpenStreetMap gives a city or a town (Overture's
  divisions, localities of class `city` and `town`) is within `CENTRE_M` of it. Those points stand
  in the old downtown: Kitchener's by its city hall, Waterloo's in its uptown.

Detached suburbs stand near 0.2, terraced inner suburbs under 1, and big cores well over: see
`README.md` beside the table for the measured places.

The grounds bake leaves out lots under 1,000 m² and fits up to three rectangles to the rest, so
that the table stays small. A city centre's lots are smaller and odder, and lawn shows where one
is missing. So every lot in a centre is fitted again here, down to `MIN_LOT_M2`, with up to
`MAX_PIECES` of the largest rectangles that lie inside it.

Run after `bake_metro_grounds.py`, with its cache; it rewrites the table in place:

    uv run --script tools/bakers/bake_metro_plazas.py data/buildings/modern/grounds.bin PACKS_DIR CACHE_DIR
"""

import argparse
import json
import math
from pathlib import Path
import struct
import sys

import numba
import numpy as np
import shapely
import zstandard
from scipy.spatial import cKDTree

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "bake"))
import bake_metro_cemeteries as cemeteries  # noqa: E402
import bake_metro_grounds as grounds  # noqa: E402

from timefly_bake import overture  # noqa: E402
from timefly_bake.log import traced  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
CAR_PARK, PLAZA = 1, 6
# The neighbourhood measured round a car park (m): a few blocks each way.
RADIUS_M = 250.0
# A storey's height (m), turning surveyed volume into floor area.
STOREY_M = 3.2
# The least floor area ratio of a city core.
CORE_FAR = 2.0
# The least one round a city's or a town's own centre, and how far from its point that reaches (m).
CENTRE_FAR = 0.4
CENTRE_M = {"city": 1000.0, "megacity": 1000.0, "town": 500.0}
# A centre's lots: the least lot and the least piece of one (m²), the most pieces, the share of a
# lot they may leave out, a piece's least side and largest half (m), and the fit's grid (m).
MIN_LOT_M2 = 500.0
MIN_PIECE_M2 = 200.0
MAX_PIECES = 4
LEFT_SHARE = 0.15
MIN_SIDE_M = 6.0
MAX_HALF_M = 150.0
GRID_M = 1.0
EARTH_M = 6371000.0


@traced
def decode(data):
    """The rows of a `TGR1` table as `(lat_e7, lon_e7, half_l, half_w, bearing, kind)` tuples."""
    assert data[:4] == grounds.MAGIC, "not a TGR1 table"
    count = struct.unpack_from("<I", data, 4)[0]
    body = zstandard.ZstdDecompressor().decompress(data[8:], max_output_size=count * grounds.ROW.size)
    return [grounds.ROW.unpack_from(body, i * grounds.ROW.size) for i in range(count)]


@traced
def encode(rows):
    """`rows` as a `TGR1` table, sorted and each once as in `bake_metro_grounds.encode`."""
    rows = sorted(set(rows))
    body = b"".join(grounds.ROW.pack(*r) for r in rows)
    return grounds.MAGIC + struct.pack("<I", len(rows)) + zstandard.ZstdCompressor(level=19).compress(body)


@traced
def unit(lat_e7, lon_e7):
    """Points on the Earth's surface in metres from its centre: the chord between two near
    points is their distance along the ground."""
    lat = np.radians(np.asarray(lat_e7, np.float64) * 1e-7)
    lon = np.radians(np.asarray(lon_e7, np.float64) * 1e-7)
    return EARTH_M * np.column_stack([np.cos(lat) * np.cos(lon), np.cos(lat) * np.sin(lon), np.sin(lat)])


@traced
def floor_area_ratios(centres, packs):
    """Each of `centres`' (`[lat_e7, lon_e7]`) floor area ratio within `RADIUS_M`."""
    index = json.loads((ROOT / "data/buildings/modern/index.json").read_text())
    centres = np.asarray(centres, np.int64)
    tree = cKDTree(unit(centres[:, 0], centres[:, 1]))
    floor = np.zeros(len(centres))
    for i, (lon0, lat0, lon1, lat1, *_) in enumerate(index):
        # The car parks the pack's buildings can reach: within its bounding circle and the radius.
        mid = unit([(lat0 + lat1) // 2], [(lon0 + lon1) // 2])[0]
        corner = unit([lat0], [lon0])[0]
        near = tree.query_ball_point(mid, np.linalg.norm(corner - mid) + RADIUS_M + 50.0)
        if not near:
            continue
        rows = cemeteries.unpack_pack((packs / f"{i}.ohb").read_bytes())
        if not len(rows):
            continue
        lat, lon, hl, hs, base, top = (rows[:, k] for k in range(6))
        volume = 0.04 * hl * hs * np.maximum(top - (base & ~cemeteries.PART), 0) * 0.1
        built = cKDTree(unit(lat, lon))
        for c, found in zip(near, built.query_ball_point(tree.data[near], RADIUS_M)):
            floor[c] += volume[found].sum() / STOREY_M
    return floor / (math.pi * RADIUS_M**2)


@traced
def places(cache):
    """The cities' and towns' own points, `[class, lat, lon]` each, from Overture's divisions."""
    path = cache / "places.json"
    if path.exists():
        return json.loads(path.read_text())
    import fsspec
    import pyarrow as pa
    import pyarrow.compute as pc
    import pyarrow.parquet as pq

    fs = fsspec.filesystem("https", client_kwargs={"trust_env": True})
    out = []
    for key in overture.keys(grounds.RELEASE, "divisions", "division"):
        f = pq.ParquetFile(fs.open(f"{overture.HOST}/{key}", block_size=8 << 20))
        for g in range(f.metadata.num_row_groups):
            t = f.read_row_group(g, columns=["class", "bbox"])
            t = t.filter(pc.is_in(t["class"], value_set=pa.array(sorted(CENTRE_M))))
            out += [[r["class"], r["bbox"]["ymin"], r["bbox"]["xmin"]] for r in t.to_pylist()]
    path.write_text(json.dumps(out))
    return out


@traced
def in_centres(centres, ratios, towns):
    """Which of `centres` (`[lat_e7, lon_e7]`) are in a city centre (module docs)."""
    centres = np.asarray(centres, np.int64)
    points = unit(centres[:, 0], centres[:, 1])
    near = np.zeros(len(centres), bool)
    for reach in sorted(set(CENTRE_M.values())):
        at = np.array([(lat, lon) for kind, lat, lon in towns if CENTRE_M[kind] == reach])
        if len(at):
            near |= cKDTree(unit(at[:, 0] * 1e7, at[:, 1] * 1e7)).query(points)[0] <= reach
    return (ratios >= CORE_FAR) | ((ratios >= CENTRE_FAR) & near)


@numba.njit(cache=True)
def _largest_rectangle(free):
    """The largest all-true rectangle of a grid, `(cells, row0, row1, col0, col1)`, ends past it."""
    rows, cols = free.shape
    height = np.zeros(cols + 1, np.int64)
    stack = np.zeros(cols + 2, np.int64)
    best = (0, 0, 0, 0, 0)
    for r in range(rows):
        top = 0
        for c in range(cols + 1):
            height[c] = height[c] + 1 if c < cols and free[r, c] else 0
            while top and height[stack[top - 1]] >= height[c]:
                h = height[stack[top - 1]]
                top -= 1
                left = stack[top - 1] + 1 if top else 0
                if h * (c - left) > best[0]:
                    best = (h * (c - left), r + 1 - h, r + 1, left, c)
            stack[top] = c
            top += 1
    return best


@traced
def lot_rects(lot):
    """A centre's lot (a polygon in lon/lat) as rows of the table."""
    lat0, lon0 = lot.centroid.y, lot.centroid.x
    scale = np.array([grounds.METRES * math.cos(math.radians(lat0)), grounds.METRES])
    local = shapely.make_valid(shapely.transform(lot, lambda c: (c - [lon0, lat0]) * scale))
    if local.area < MIN_LOT_M2:
        return []
    # Square to the way most of its outline runs.
    ring = shapely.get_coordinates(max(shapely.get_parts(local), key=lambda p: p.area))
    edge = np.diff(ring, axis=0)
    quarter = (np.hypot(*edge.T) * np.exp(4j * np.arctan2(edge[:, 1], edge[:, 0]))).sum()
    turn = np.angle(quarter) / 4
    cos, sin = math.cos(turn), math.sin(turn)
    square = shapely.transform(local, lambda c: c @ np.array([[cos, -sin], [sin, cos]]))
    x0, y0, x1, y1 = square.bounds
    # A lot too large for the grid is a mapping slip or an airport's, not a city centre's.
    if (x1 - x0) * (y1 - y0) > 4e6:
        return []
    xs, ys = np.arange(x0 + GRID_M / 2, x1, GRID_M), np.arange(y0 + GRID_M / 2, y1, GRID_M)
    shapely.prepare(square)
    free = shapely.contains_xy(square, *np.meshgrid(xs, ys))
    whole, out = free.sum(), []
    while whole and len(out) < MAX_PIECES and free.sum() > LEFT_SHARE * whole:
        cells, r0, r1, c0, c1 = _largest_rectangle(free)
        a, b = (c1 - c0) * GRID_M / 2, (r1 - r0) * GRID_M / 2
        if cells * GRID_M**2 < MIN_PIECE_M2 or 2 * min(a, b) < MIN_SIDE_M:
            break
        free[r0:r1, c0:c1] = False
        x, y = x0 + c0 * GRID_M + a, y0 + r0 * GRID_M + b
        east, north = x * cos - y * sin, x * sin + y * cos
        bearing = turn if a >= b else turn + math.pi / 2
        a, b = (min(h, MAX_HALF_M) for h in (max(a, b), min(a, b)))
        out.append(
            (
                round((lat0 + north / scale[1]) * 1e7),
                round((lon0 + east / scale[0]) * 1e7),
                round(a * 100),
                round(b * 100),
                round(bearing / math.pi * 65536) % 65536,
                PLAZA,
            )
        )
    return out


@traced
def lots(cache):
    """The mapped parking lots of the grounds bake's cache, largest first, without those that lie
    mostly in a larger one."""
    found = {}
    for path in sorted(cache.glob("*.json")):
        # The places and the ball field bake's own files share the directory.
        if path.name != "places.json" and not path.name.startswith("ball-"):
            found.update({k: wkb for k, (kind, wkb) in json.loads(path.read_text()).items() if kind == CAR_PARK})
    shapes = shapely.from_wkb([bytes.fromhex(found[k]) for k in sorted(found)])
    parts = shapely.get_parts(shapes)
    parts = shapely.make_valid(parts[shapely.get_type_id(parts) == 3])
    parts = parts[np.argsort(-shapely.area(parts), kind="stable")]
    inner, outer = shapely.STRtree(parts).query(shapely.point_on_surface(parts), predicate="within")
    larger = outer < inner
    inner, outer = inner[larger], outer[larger]
    inside = shapely.area(shapely.intersection(parts[inner], parts[outer])) > 0.5 * shapely.area(parts[inner])
    return np.delete(parts, np.unique(inner[inside]))


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("table", type=Path)
    parser.add_argument("packs", type=Path)
    parser.add_argument("cache", type=Path)
    parser.add_argument("--probe", nargs=2, type=float, action="append", default=[], metavar=("LAT", "LON"))
    args = parser.parse_args()
    rows = decode(args.table.read_bytes())
    parks = [r for r in rows if r[5] in (CAR_PARK, PLAZA)]
    others = [r for r in rows if r[5] not in (CAR_PARK, PLAZA)]
    mapped = lots(args.cache)
    middle = shapely.get_coordinates(shapely.centroid(mapped))
    middle = np.round(middle[:, ::-1] * 1e7).astype(np.int64)
    probes = np.array([(round(lat * 1e7), round(lon * 1e7)) for lat, lon in args.probe], np.int64).reshape(-1, 2)
    at = np.concatenate([np.array([r[:2] for r in parks], np.int64), middle, probes])
    ratios = floor_area_ratios(at, args.packs)
    central = in_centres(at, ratios, places(args.cache))
    for (lat, lon), far, yes in zip(args.probe, ratios[len(at) - len(probes) :], central[len(at) - len(probes) :]):
        print(f"probe {lat:.4f},{lon:.4f}: floor area ratio {far:.2f}{', in a centre' if yes else ''}")
    chosen = mapped[central[len(parks) : len(parks) + len(mapped)]]
    fitted = [lot_rects(lot) for lot in chosen]
    # The rectangles of the lots fitted again give way to the new ones.
    done = shapely.STRtree([lot for lot, got in zip(chosen, fitted) if got])
    centres = shapely.points(at[: len(parks), 1] * 1e-7, at[: len(parks), 0] * 1e-7)
    again = set(done.query(centres, predicate="within")[0].tolist())
    kept = [
        r[:5] + (PLAZA if yes else CAR_PARK,)
        for i, (r, yes) in enumerate(zip(parks, central))
        if i not in again
    ]
    plazas = [r for got in fitted for r in got]
    data = encode(others + kept + plazas)
    args.table.write_bytes(data)
    print(f"{len(chosen)} of {len(mapped)} lots are in centres, {len(plazas)} pieces; {len(kept)} other rows; {len(data):,} bytes")


if __name__ == "__main__":
    main()
