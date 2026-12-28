#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "rasterio", "zstandard"]
# ///
"""Bake how many people live in each modern city footprint (`data/culture/cities/ghsl_people.json`).

The footprints (`ghsl_E1975.bin`, `ghsl_E1990.bin`, `ghsl_E2020.bin`, made by `tools/bakers/bake_ghsl_cities.py`)
give each city's built cells. This sums the European Commission JRC's Global Human Settlement
Layer population grid (GHS-POP R2023A, WGS84 at 3 arcseconds, CC BY 4.0) over them: each 3″
pixel's people go to the footprint cell its centre falls in, and count where that cell is
built. The 1975 and 1990 footprints take their own year's; the 2020 footprints, which the game
draws at the Present stop, take the 2025 population.

The game divides these people by the footprint's area for its density
(`timefly_core::settlement::city::footprint`), in place of its style's: Karachi's built cells hold
about 450 people a hectare, Houston's about 30, so Karachi's blocks fill with houses and
Houston's suburbs keep their gardens.

    uv run --script tools/bakers/bake_ghsl_people.py data/culture/cities OUT [CACHE_DIR]

Each population epoch is one 9 GB file in the JRC's public Amazon bucket
(https://registry.opendata.aws/ghs-pop/); only the blocks a city needs are read from it, four
cities at once, or from a copy of the file in CACHE_DIR. With GHSL_EPOCHS (footprint epochs,
comma-separated, e.g. 1990), only those epochs are counted again; the others keep their counts
from the OUT already there. With GHSL_ONLY (names, comma-separated), only those cities and the
ones OUT has no count for are counted, as after a bake of the footprints with the same names.

Output: {"version", "why", "source", "epochs": {"1975": {"population": 1975, "cities":
[[name, lat, lon, people], ...]}, "1990": {...}, "2020": {...}}}, the cities in the footprint file's order.
"""

import json
import math
import os
import struct
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
import rasterio
import rasterio.windows
import zstandard

_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)

from timefly_bake.log import configure, traced

M_PER_DEG = 111_195.0
BASE = "https://s3.eu-central-1.amazonaws.com/jrc-ghsl/ghs-pop/r2023a/4326/3asec"
# Footprint epoch -> population epoch.
EPOCHS = {1975: 1975, 1990: 1990, 2020: 2025}
SOURCE = (
    "Schiavina M., Freire S., Carioli A., MacManus K. (2023): GHS-POP R2023A - GHS population "
    "grid multitemporal (1975-2030). European Commission, Joint Research Centre (JRC). "
    "doi:10.2905/2FF68A52-5B5B-4A22-8F40-C41DA8332CFE. CC BY 4.0."
)


@traced
def source_of(epoch, cache):
    """What rasterio opens for `epoch`: its file in `cache` if it is there, else the JRC's."""
    name = f"GHS_POP_E{epoch}_GLOBE_R2023A_4326_3ss_V1_0.tif"
    if cache and (Path(cache) / name).exists():
        return str(Path(cache) / name)
    return f"/vsicurl/{BASE}/{epoch}/{name}"


@traced
def read_footprints(path):
    """The footprint file's cities: (name, lat, lon, cell_m, half, cells)."""
    data = Path(path).read_bytes()
    assert data[:4] == b"TFG1", path
    _, count, length = struct.unpack("<HII", data[4:14])
    raw = zstandard.ZstdDecompressor().decompressobj().decompress(data[14 : 14 + length])
    out, at = [], 0
    for _ in range(count):
        n = raw[at]
        name = raw[at + 1 : at + 1 + n].decode()
        at += 1 + n
        lat, lon, cell_m, half = struct.unpack("<ddHH", raw[at : at + 20])
        at += 20
        side = 2 * half
        cells = np.frombuffer(raw[at : at + side * side], np.uint8).reshape(side, side)
        at += side * side
        out.append((name, lat, lon, cell_m, half, cells))
    return out


@traced
def box(city):
    _, lat, lon, cell_m, half, _ = city
    reach = cell_m * half
    dlat = reach / M_PER_DEG
    dlon = reach / (M_PER_DEG * math.cos(math.radians(lat)))
    return lon - dlon, lat - dlat, lon + dlon, lat + dlat


@traced
def people_of(job):
    """The people living in `city`'s built cells, from the population file `source`."""
    city, source = job
    _, lat, lon, cell_m, half, cells = city
    # Without this, opening a file in the bucket lists its whole directory first.
    with (
        rasterio.Env(GDAL_DISABLE_READDIR_ON_OPEN="EMPTY_DIR", GDAL_HTTP_MAX_RETRY=8),
        rasterio.open(source) as ds,
    ):
        left, bottom, right, top = ds.bounds
        w, s, e, n = box(city)
        w, s, e, n = max(w, left), max(s, bottom), min(e, right), min(n, top)
        if w >= e or s >= n:
            return 0.0
        win = (
            rasterio.windows.from_bounds(w, s, e, n, ds.transform).round_offsets().round_lengths()
        )
        data = ds.read(1, window=win).astype(np.float64)
        t = ds.window_transform(win)
    data[~np.isfinite(data) | (data < 0)] = 0.0
    rows, cols = data.shape
    lons = t.c + (np.arange(cols) + 0.5) * t.a
    lats = t.f + (np.arange(rows) + 0.5) * t.e
    x = (lons - lon) * math.cos(math.radians(lat)) * M_PER_DEG
    z = -(lats - lat) * M_PER_DEG
    i = np.floor(x / cell_m + half).astype(int)
    j = np.floor(z / cell_m + half).astype(int)
    side = 2 * half
    ii, jj = np.meshgrid(i, j)
    ok = (ii >= 0) & (jj >= 0) & (ii < side) & (jj < side)
    built = np.zeros(data.shape, bool)
    built[ok] = cells[jj[ok], ii[ok]] > 0
    return float(data[built].sum())


@traced
def main():
    configure(None)
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    cities_dir, out_path = Path(sys.argv[1]), Path(sys.argv[2])
    cache = sys.argv[3] if len(sys.argv) > 3 else None
    only = os.environ.get("GHSL_EPOCHS")
    names = os.environ.get("GHSL_ONLY")
    epochs = {}
    if only or names:
        epochs = json.loads(out_path.read_text())["epochs"]
    for built, pop in EPOCHS.items():
        if only and str(built) not in only.split(","):
            continue
        cities = read_footprints(cities_dir / f"ghsl_E{built}.bin")
        source = source_of(pop, cache)
        kept = {}
        if names:
            again = set(names.split(","))
            rows = epochs[str(built)]["cities"]
            kept = {tuple(r[:3]): r[3] for r in rows if r[0] not in again}
        todo = [city for city in cities if city[:3] not in kept]
        with ProcessPoolExecutor(4) as pool:
            jobs = [(city, source) for city in todo]
            for n, (city, count) in enumerate(
                zip(todo, pool.map(people_of, jobs, chunksize=4)), 1
            ):
                kept[city[:3]] = count
                if n % 100 == 0:
                    print(f"E{built}: {n} of {len(todo)} cities", file=sys.stderr)
        people = [kept[city[:3]] for city in cities]
        epochs[str(built)] = {
            "population": pop,
            "cities": [
                [c[0], c[1], c[2], round(p)] for c, p in zip(cities, people)
            ],
        }
    out = {
        "version": 1,
        "why": (
            "People living in each modern city footprint's built cells (ghsl_E<epoch>.bin), "
            "for the footprint's density. Made by tools/bakers/bake_ghsl_people.py."
        ),
        "source": SOURCE,
        "epochs": dict(sorted(epochs.items())),
    }
    out_path.write_text(json.dumps(out, ensure_ascii=False, separators=(",", ":")) + "\n")


if __name__ == "__main__":
    main()
