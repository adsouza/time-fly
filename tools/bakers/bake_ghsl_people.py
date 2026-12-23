#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "rasterio", "zstandard"]
# ///
"""Bake how many people live in each modern city footprint (`data/culture/cities/ghsl_people.json`).

The footprints (`ghsl_E1990.bin`, `ghsl_E2020.bin`, made by `tools/bakers/bake_ghsl_cities.py`)
give each city's built cells. This sums the European Commission JRC's Global Human Settlement
Layer population grid (GHS-POP R2023A, WGS84 at 3 arcseconds, CC BY 4.0) over them: each 3″
pixel's people go to the footprint cell its centre falls in, and count where that cell is
built. The 1990 footprints take the 1990 population; the 2020 footprints, which the game
draws at the Present stop, take the 2025 population.

The game divides these people by the footprint's area for its density
(`timefly_core::settlement::city::footprint`), in place of its style's: Karachi's built cells hold
about 450 people a hectare, Houston's about 30, so Karachi's blocks fill with houses and
Houston's suburbs keep their gardens.

    uv run --script tools/bakers/bake_ghsl_people.py data/culture/cities OUT [CACHE_DIR]

Tiles (10 degrees square, up to about 90 MB) are fetched from jeodpp.jrc.ec.europa.eu into
CACHE_DIR/E<epoch> unless already there; four tiles are read at once. With GHSL_EPOCHS
(footprint epochs, comma-separated, e.g. 1990), only those epochs are counted again; the others
keep their counts from the OUT already there (a re-baked 1990 footprint file without fetching
the 2025 population).

Output: {"version", "why", "source", "epochs": {"1990": {"population": 1990, "cities":
[[name, lat, lon, people], ...]}, "2020": {...}}}, the cities in the footprint file's order.
"""

import json
import math
import os
import struct
import sys
import tempfile
import urllib.request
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
BASE = "https://jeodpp.jrc.ec.europa.eu/ftp/jrc-opendata/GHSL/GHS_POP_GLOBE_R2023A"
# Footprint epoch -> population epoch.
EPOCHS = {1990: 1990, 2020: 2025}
SOURCE = (
    "Schiavina M., Freire S., Carioli A., MacManus K. (2023): GHS-POP R2023A - GHS population "
    "grid multitemporal (1975-2030). European Commission, Joint Research Centre (JRC). "
    "doi:10.2905/2FF68A52-5B5B-4A22-8F40-C41DA8332CFE. CC BY 4.0."
)


@traced
def tile_of(lat, lon):
    """The (row, column) of the 10-degree tile holding (lat, lon); rows count down from 89.1 N."""
    return int((89.0996 - lat) // 10) + 1, int((lon + 180.0079) // 10) + 1


@traced
def tile_name(epoch, r, c):
    return f"GHS_POP_E{epoch}_GLOBE_R2023A_4326_3ss_V1_0_R{r}_C{c}"


@traced
def tile_url(epoch, r, c):
    name = f"GHS_POP_E{epoch}_GLOBE_R2023A_4326_3ss"
    return f"{BASE}/{name}/V1-0/tiles/{tile_name(epoch, r, c)}.zip"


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
def fetch(epoch, tile, cache):
    path = Path(cache) / f"E{epoch}" / f"R{tile[0]}_C{tile[1]}.zip"
    if not path.exists():
        path.parent.mkdir(parents=True, exist_ok=True)
        for attempt in range(5):
            try:
                urllib.request.urlretrieve(tile_url(epoch, *tile), f"{path}.part")
                os.replace(f"{path}.part", path)
                break
            except OSError:
                if attempt == 4:
                    raise
    return path


@traced
def tile_people(job):
    """The people of each city (by index) that `tile` holds within the city's built cells."""
    epoch, tile, cities, cache = job
    path = fetch(epoch, tile, cache)
    out = {}
    with rasterio.open(f"zip://{path}!/{tile_name(epoch, *tile)}.tif") as ds:
        left, bottom, right, top = ds.bounds
        for index, city in cities:
            _, lat, lon, cell_m, half, cells = city
            w, s, e, n = box(city)
            w, s, e, n = max(w, left), max(s, bottom), min(e, right), min(n, top)
            if w >= e or s >= n:
                continue
            win = (
                rasterio.windows.from_bounds(w, s, e, n, ds.transform)
                .round_offsets()
                .round_lengths()
            )
            data = ds.read(1, window=win).astype(np.float64)
            if data.size == 0:
                continue
            data[~np.isfinite(data) | (data < 0)] = 0.0
            t = ds.window_transform(win)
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
            out[index] = out.get(index, 0.0) + float(data[built].sum())
    return out


@traced
def main():
    configure(None)
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    cities_dir, out_path = Path(sys.argv[1]), Path(sys.argv[2])
    cache = sys.argv[3] if len(sys.argv) > 3 else tempfile.mkdtemp()
    only = os.environ.get("GHSL_EPOCHS")
    epochs = {}
    if only:
        epochs = json.loads(out_path.read_text())["epochs"]
    for built, pop in EPOCHS.items():
        if only and str(built) not in only.split(","):
            continue
        cities = read_footprints(cities_dir / f"ghsl_E{built}.bin")
        tiles = {}
        for index, city in enumerate(cities):
            w, s, e, n = box(city)
            for la in (s, n):
                for lo in (w, e):
                    tiles.setdefault(tile_of(la, lo), set()).add(index)
        jobs = [
            (pop, tile, [(i, cities[i]) for i in sorted(members)], cache)
            for tile, members in sorted(tiles.items())
        ]
        people = [0.0] * len(cities)
        with ProcessPoolExecutor(4) as pool:
            for done, part in enumerate(pool.map(tile_people, jobs), 1):
                for index, n in part.items():
                    people[index] += n
                print(f"E{built}: tile {done} of {len(jobs)}", file=sys.stderr)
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
        "epochs": epochs,
    }
    out_path.write_text(json.dumps(out, ensure_ascii=False, separators=(",", ":")) + "\n")


if __name__ == "__main__":
    main()
