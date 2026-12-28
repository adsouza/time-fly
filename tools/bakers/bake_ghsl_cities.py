#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "scipy", "rasterio", "zstandard"]
# ///
"""Bake the recorded cities' modern footprints from GHSL (`data/culture/cities/ghsl_E<year>.bin`).

For each recorded city of `data/culture/cities/cities.json` still recorded from 1800 on, and
each independent city in `regional_centres.json`, and each modern metro anchor of `modern_anchors.json` beside it (`tools/bakers/bake_modern_anchors.py`:
San Jose, Dubai, Tokyo's far suburbs and the like, which the population tables miss), this
reads the European Commission JRC's Global Human Settlement Layer built-up surface (GHS-BUILT-S
R2023A, epoch `<year>`, WGS84 at 3 arcseconds, CC BY 4.0) within REACH_M of its point and
reduces it to the footprint grid the game lays (`timefly_core::settlement::city::footprint`):

1. Each 3″ pixel's built share (its built square metres over its area) is binned into
   FINE_M cells of the city's frame (east and south of its point, metres).
2. A fine cell nearer another baked city's point belongs to that city, so neighbours share no
   ground; an anchor also leaves every recorded city's whole box to it, so the recorded
   cities' outlines are the same with or without anchors. A fine cell is built where its share is
   BUILT_SHARE[epoch] or more, and only where the epoch WITHIN names builds too; built pieces under
   MIN_PIECE_HA (hamlets, which the game's villages draw) are left out, and so are pieces
   that come no nearer the point than PIECE_REACH_M unless they reach BIG_PIECE_HA (another
   town, not the city's suburb). Where `early_extents.json` says an epoch takes open ground
   for built (the bare plateau round El Alto in 1975), only the places it names are built.
3. The fine cells are gathered into the game's cells (`cell_m_for`: FINE_M, or a whole multiple
   of it so no city has more than about MAX_CELLS), built where at least half their fine cells
   are, each with a coreness from its mean share (CORE_SHARE or more is 255), rounded to
   CORE_STEP[epoch].

    uv run --script tools/bakers/bake_ghsl_cities.py data/culture/cities/cities.json EPOCH OUT [CACHE_DIR]

EPOCH is 1975, 1990 or 2020. With GHSL_ONLY (names, comma-separated), only those cities and the
cities beside them (whose ground they share, step 2) are baked again; every other city keeps
its record from the OUT already there (a moved point, `points.json`). Each epoch is one
2.3 GB file in the JRC's public Amazon bucket (https://registry.opendata.aws/ghs-built-s/);
only the blocks a city needs are read from it, four cities at once, or from a copy of the
file in CACHE_DIR.

Layout of the output (little-endian): b"TFG1", u16 epoch, u32 city count, u32 byte length, then
that many bytes of zstd holding, per city: u8 name length, the name (UTF-8), f64 lat and lon
(its point in cities.json or modern_anchors.json), u16 cell_m, u16 half, then (2 half)^2 u8 cells row by row (row j
south of the north edge, cell i east of the west edge), 0 unbuilt, else its coreness.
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
from scipy import ndimage

_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)

from timefly_bake.cities import modern_footprint_anchor
from timefly_bake.log import configure, traced

REACH_M = 25_000.0
FINE_M = 100.0
MAX_CELLS = 10_000
# The least built share of a built fine cell, by epoch. GHSL's 1990 layer rates the same
# leafy, low-density suburb lower than its 2020 layer (the median 2020-built fine cell holds
# 0.25 in Detroit's 1990 layer against 0.27 in 2020, Atlanta's 0.14 against 0.22): at 0.15,
# half of the US's footprints lost over half their ground at 1990, Detroit's suburbs and
# St. Louis's among them, which stood then. At 0.10 the cities that barely grew since keep
# about their 2020 extent (Detroit 99 %, Chicago 100 %, Birmingham 99 %, Cleveland 92 %,
# Hamburg 91 % of the fine cells at 0.15 in 2020) and the ones that grew stay smaller
# (Atlanta and Richmond 74 %), with under 2 % of them built at 1990 that 2020 leaves open.
#
# The 1975 layer rates that ground lower again (the median 2020-built fine cell holds 0.23 in
# Detroit): at 0.08 the cities that barely grew keep about their 1990 extent (Chicago and
# Detroit 98 %, Birmingham and Paris 97 %, Cleveland 91 %) where 0.10 takes a tenth of it, and
# the ones that boomed are smaller (Shanghai 82 %, Bangkok 69 %, Nairobi 58 %).
BUILT_SHARE = {1975: 0.08, 1990: 0.10, 2020: 0.15}
# An epoch builds only on ground this later one builds too. With its lower cut-off 1975 would
# otherwise reach past 1990 (Takamatsu's by a quarter), and the town shrink as years pass.
WITHIN = {1975: 1990}
MIN_PIECE_HA = 25
PIECE_REACH_M = 8_000.0
BIG_PIECE_HA = 300
CORE_SHARE = 0.4
# Coreness is rounded to this step, where an epoch names one: every player downloads the file
# before play, and 1975's takes 5.6 MB in steps of 16 and 9 MB in steps of 1. The game takes
# the mean over a district of 25 cells.
CORE_STEP = {1975: 16}
ANCHORS = "modern_anchors.json"
EXTENTS = "early_extents.json"
M_PER_DEG = 111_195.0
PIXEL_DEG = 3.0 / 3600.0
BASE = "https://s3.eu-central-1.amazonaws.com/jrc-ghsl/ghs-built-s/r2023a/4326/3asec"


@traced
def source_of(epoch, cache):
    """What rasterio opens for `epoch`: its file in `cache` if it is there, else the JRC's."""
    name = f"GHS_BUILT_S_E{epoch}_GLOBE_R2023A_4326_3ss_V1_0.tif"
    if cache and (Path(cache) / name).exists():
        return str(Path(cache) / name)
    return f"/vsicurl/{BASE}/{epoch}/{name}"


@traced
def cell_m_for(hectares):
    """`timefly_core::settlement::city::footprint::cell_m_for`."""
    return FINE_M * max(
        1, math.ceil(math.sqrt(hectares * (FINE_M * FINE_M / 1e4) / MAX_CELLS))
    )


class City:
    def __init__(self, c, anchor=False):
        self.name, self.lat, self.lon = c["name"], c["lat"], c["lon"]
        # A modern metro anchor only takes ground no recorded city's box holds.
        self.anchor = anchor
        self.occupied_core_m = c.get("occupied_core_m", {})
        self.k = math.cos(math.radians(self.lat))
        self.n = int(2 * REACH_M / FINE_M)
        self.sums = None
        self.counts = None
        self.country = c.get("country")
        # The epoch's entry of EXTENTS for it, if there is one.
        self.extent = None
        # Where a later epoch builds (WITHIN), or None for anywhere.
        self.within = None
        dlat = REACH_M / M_PER_DEG
        dlon = REACH_M / (M_PER_DEG * self.k)
        self.box = (self.lon - dlon, self.lat - dlat, self.lon + dlon, self.lat + dlat)

    def add(self, ds):
        """Bins the part of `ds` (the world's built surface) in its box."""
        left, bottom, right, top = ds.bounds
        w, s, e, n = self.box
        w, s, e, n = max(w, left), max(s, bottom), min(e, right), min(n, top)
        if w >= e or s >= n:
            return
        win = (
            rasterio.windows.from_bounds(w, s, e, n, ds.transform)
            .round_offsets()
            .round_lengths()
        )
        data = ds.read(1, window=win).astype(np.float32)
        if data.size == 0:
            return
        t = ds.window_transform(win)
        rows, cols = data.shape
        lons = t.c + (np.arange(cols) + 0.5) * t.a
        lats = t.f + (np.arange(rows) + 0.5) * t.e
        area = (PIXEL_DEG * M_PER_DEG) ** 2 * np.cos(np.radians(lats))
        share = np.clip(data / area[:, None], 0.0, 1.0)
        x = (lons - self.lon) * self.k * M_PER_DEG
        z = -(lats - self.lat) * M_PER_DEG
        i = np.floor(x / FINE_M + self.n / 2).astype(int)
        j = np.floor(z / FINE_M + self.n / 2).astype(int)
        jj, ii = np.meshgrid(j, i, indexing="ij")
        ok = (ii >= 0) & (jj >= 0) & (ii < self.n) & (jj < self.n)
        if self.sums is None:
            self.sums = np.zeros((self.n, self.n), np.float32)
            self.counts = np.zeros((self.n, self.n), np.uint16)
        np.add.at(self.sums, (jj[ok], ii[ok]), share[ok])
        np.add.at(self.counts, (jj[ok], ii[ok]), 1)

    def share(self):
        """Each fine cell's built share."""
        return np.where(self.counts > 0, self.sums / np.maximum(self.counts, 1), 0.0)

    def fine_centres(self):
        """The fine cells' centres as (lat, lon) arrays."""
        c = (np.arange(self.n) - self.n / 2 + 0.5) * FINE_M
        lat = self.lat - c / M_PER_DEG
        lon = self.lon + c / (M_PER_DEG * self.k)
        return lat, lon


@traced
def in_ring(la, lo, ring):
    """Which of the points `la`, `lo` lie inside `ring`, a closed line of [lat, lon] corners."""
    inside = np.zeros(la.shape, bool)
    for (a_lat, a_lon), (b_lat, b_lon) in zip(ring, ring[1:] + ring[:1]):
        if a_lat == b_lat:
            continue
        crosses = (a_lat > la) != (b_lat > la)
        inside ^= crosses & (lo < a_lon + (la - a_lat) * (b_lon - a_lon) / (b_lat - a_lat))
    return inside


@traced
def open_ground(extent, share, la, lo):
    """Where `extent` (an entry of EXTENTS) says the points `la`, `lo` were still open ground. A
    place reaches `reach_m` or so: farther over well-built cells (`share`), so its edge follows
    them instead of a circle."""
    reach_m = extent["reach_m"] * (0.5 + 0.6 * np.minimum(share / CORE_SHARE, 1.0))
    near = np.zeros(la.shape, bool)
    for _, lat, lon in extent["places"]:
        east = (lo - lon) * math.cos(math.radians(lat))
        near |= np.hypot(la - lat, east) * M_PER_DEG < reach_m
    return in_ring(la, lo, extent["doubtful"]) & ~near


@traced
def finish(city, others, epoch):
    """The city's game cells: (cell_m, half, cells) or None if it has too little built."""
    if city.sums is None:
        return None
    share = city.share()
    # Fine cells nearer another city's point are that city's. Recorded cities split among
    # themselves alone; an anchor splits with the other anchors and leaves every recorded
    # city's whole box to it.
    lat, lon = city.fine_centres()
    la, lo = np.meshgrid(lat, lon, indexing="ij")
    k = city.k * M_PER_DEG
    own = ((la - city.lat) * M_PER_DEG) ** 2 + ((lo - city.lon) * k) ** 2
    for o in others:
        if o.anchor != city.anchor:
            if city.anchor:
                w, s, e, n = o.box
                share[(lo >= w) & (lo <= e) & (la >= s) & (la <= n)] = 0.0
            continue
        d = ((la - o.lat) * M_PER_DEG) ** 2 + ((lo - o.lon) * k) ** 2
        share[d < own] = 0.0
    built = share >= BUILT_SHARE[epoch]
    if city.within is not None:
        built &= city.within
    if city.extent is not None and city.extent["epoch"] == epoch:
        built &= ~open_ground(city.extent, share, la, lo)
    labels, count = ndimage.label(built, structure=np.ones((3, 3)))
    if count == 0:
        return None
    index = np.arange(1, count + 1)
    sizes = ndimage.sum(built, labels, index=index)
    # Each piece's nearest fine cell to the point (m).
    c = (np.arange(city.n) - city.n / 2 + 0.5) * FINE_M
    dist = np.hypot(c[None, :], c[:, None])
    near = ndimage.minimum(dist, labels, index=index)
    keep = (sizes >= MIN_PIECE_HA * 1e4 / FINE_M**2) & (
        (near <= PIECE_REACH_M) | (sizes >= BIG_PIECE_HA * 1e4 / FINE_M**2)
    )
    # Within an independently documented contemporary town, separate clusters of
    # buildings belong to the same settlement even when streets split the mask.
    core_m = city.occupied_core_m.get(str(epoch))
    if core_m is not None:
        keep |= near <= core_m
    keep = np.concatenate([[False], keep])
    built = keep[labels]
    hectares = built.sum() * FINE_M**2 / 1e4
    if hectares < MIN_PIECE_HA:
        return None
    cell_m = cell_m_for(hectares)
    g = int(round(cell_m / FINE_M))
    # Game cell (I, J) of a grid `half` wide covers fine cells from (I - half) g + n/2.
    n = city.n
    reach = math.ceil(n / 2 / g)
    side = 2 * reach
    pad = side * g
    off = (pad - n) // 2
    b = np.zeros((pad, pad), bool)
    s = np.zeros((pad, pad), np.float32)
    b[off : off + n, off : off + n] = built
    s[off : off + n, off : off + n] = np.where(built, share, 0.0)
    frac = b.reshape(side, g, side, g).mean(axis=(1, 3))
    mean = s.reshape(side, g, side, g).sum(axis=(1, 3)) / np.maximum(
        b.reshape(side, g, side, g).sum(axis=(1, 3)), 1
    )
    cells = np.where(
        frac >= 0.5,
        np.clip(np.round(255 * np.minimum(mean / CORE_SHARE, 1.0)), 1, 255),
        0,
    ).astype(np.uint8)
    step = CORE_STEP.get(epoch, 1)
    if step > 1:
        whole = np.clip(np.round(cells / step) * step, step, 255)
        cells = np.where(cells > 0, whole, 0).astype(np.uint8)
    jj, ii = np.nonzero(cells)
    if len(ii) == 0:
        return None
    half = int(
        max(
            np.abs(ii - reach).max(),
            np.abs(ii + 1 - reach).max(),
            np.abs(jj - reach).max(),
            np.abs(jj + 1 - reach).max(),
        )
    )
    cells = cells[reach - half : reach + half, reach - half : reach + half]
    return cell_m, half, cells


@traced
def read_records(path, epoch):
    """The records of an OUT already baked, by (name, lat, lon): (cell_m, half, cells)."""
    raw = open(path, "rb").read()
    assert raw[:4] == b"TFG1", path
    got_epoch, count, length = struct.unpack("<HII", raw[4:14])
    assert got_epoch == epoch, f"{path} holds epoch {got_epoch}"
    body = zstandard.ZstdDecompressor().decompress(raw[14 : 14 + length], max_output_size=1 << 31)
    out, o = {}, 0
    for _ in range(count):
        n = body[o]
        name = body[o + 1 : o + 1 + n].decode("utf-8")
        o += 1 + n
        lat, lon, cell_m, half = struct.unpack("<ddHH", body[o : o + 20])
        o += 20
        side = 2 * half
        cells = np.frombuffer(body[o : o + side * side], np.uint8).reshape(side, side)
        o += side * side
        out[name, lat, lon] = (cell_m, half, cells)
    return out


@traced
def bake(job):
    """One city's record ([`finish`]) from the epoch's file in `cache` or the bucket. A recorded
    town too small or scattered for a WITHIN epoch's coarser satellites to see stood all the
    same, so it takes the later outline (Siem Reap at 1975); a metro anchor, a suburb found by
    its people today, is left out."""
    city, others, epoch, cache = job
    # Without this, opening a file in the bucket lists its whole directory first.
    with rasterio.Env(GDAL_DISABLE_READDIR_ON_OPEN="EMPTY_DIR", GDAL_HTTP_MAX_RETRY=8):
        outline = None
        later = WITHIN.get(epoch)
        if later is not None:
            with rasterio.open(source_of(later, cache)) as ds:
                city.add(ds)
            outline = None if city.anchor else finish(city, others, later)
            if city.sums is None:
                return None
            city.within = city.share() >= BUILT_SHARE[later]
            city.sums = city.counts = None
        with rasterio.open(source_of(epoch, cache)) as ds:
            city.add(ds)
    return finish(city, others, epoch) or outline


@traced
def main(cities_path, epoch, out_path, cache=None):
    epoch = int(epoch)
    cities = [
        City(c)
        for c in json.load(open(cities_path, encoding="utf-8"))["cities"]
        if modern_footprint_anchor(c)
    ]
    # Independently located modern towns also share pixels by nearest city centre.
    regional = Path(cities_path).with_name("regional_centres.json")
    if regional.exists():
        cities.extend(City(c) for c in json.loads(regional.read_text())["cities"])
    # The modern metro anchors beside it (tools/bakers/bake_modern_anchors.py), if there are any.
    anchors = Path(cities_path).with_name(ANCHORS)
    if anchors.exists():
        with open(anchors, encoding="utf-8") as f:
            cities += [City(a, anchor=True) for a in json.load(f)["anchors"]]
    extents = json.loads(Path(cities_path).with_name(EXTENTS).read_text(encoding="utf-8"))
    for extent in extents["extents"]:
        if extent["epoch"] == epoch:
            [city] = [
                c for c in cities if (c.name, c.country) == (extent["city"], extent["country"])
            ]
            city.extent = extent
    neighbours = {
        id(c): [
            o
            for o in cities
            if o is not c
            and abs(o.lat - c.lat) * M_PER_DEG < 2 * REACH_M
            and abs(o.lon - c.lon) * M_PER_DEG * c.k < 2 * REACH_M
        ]
        for c in cities
    }
    kept = {}
    baked = cities
    only = os.environ.get("GHSL_ONLY")
    if only:
        names = set(only.split(","))
        moved = [c for c in cities if c.name in names]
        baked = [c for c in cities if c in moved or any(o in moved for o in neighbours[id(c)])]
        kept = read_records(out_path, epoch)
        print(f"baking {len(baked)} cities again: {', '.join(c.name for c in baked)}", flush=True)
    print(f"{len(baked)} cities from {source_of(epoch, cache)}", flush=True)
    jobs = [(c, neighbours[id(c)], epoch, cache) for c in baked]
    done = {}
    with ProcessPoolExecutor(4) as pool:
        for n, (c, record) in enumerate(zip(baked, pool.map(bake, jobs, chunksize=4)), 1):
            done[c.name, c.lat, c.lon] = record
            if n % 100 == 0:
                print(f"{n} of {len(baked)} cities", flush=True)
    # Every record of OUT keeps its place, also one whose city has since moved or changed its name;
    # new cities follow.
    records = {**kept, **{k: r for k, r in done.items() if r is not None}}
    for key, record in done.items():
        if record is None:
            records.pop(key, None)
    body = bytearray()
    count = 0
    for (city, lat, lon), (cell_m, half, cells) in records.items():
        name = city.encode("utf-8")
        body += struct.pack("<B", len(name)) + name
        body += struct.pack("<ddHH", lat, lon, int(cell_m), half)
        body += cells.tobytes()
        count += 1
        built = int((cells > 0).sum())
        print(
            f"{city:24} cell {int(cell_m):5} m half {half:4} built {built:6} cells "
            f"{built * cell_m * cell_m / 1e6:8.1f} km2"
        )
    packed = zstandard.ZstdCompressor(level=19).compress(bytes(body))
    out = b"TFG1" + struct.pack("<HII", epoch, count, len(packed)) + packed
    open(out_path, "wb").write(out)
    print(f"{count} cities, {len(body)} bytes raw, {len(out)} bytes -> {out_path}")


if __name__ == "__main__":
    configure(None)
    main(*sys.argv[1:])
