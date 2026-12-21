"""Count dated OSM features outside the selective regions in the published bake."""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.fetch import load_sources  # noqa: E402
from timefly_bake.regions import ADMIN0  # noqa: E402
from timefly_bake.log import traced  # noqa: E402


import csv
import hashlib
import json
import math
import struct
from pathlib import Path
import argparse
import numpy as np
import shapely
import zstandard

from select_dated_osm import PROJECT

YEARS = (1776, 1929, 1991)
HEADER = ["all", *(str(y) for y in YEARS)]


def _countries(path):
    sources = {s.path: s for s in load_sources(PROJECT / "data/sources.json")}
    if ADMIN0 not in sources:
        raise ValueError(f"missing source pin for {ADMIN0}")
    pin = sources[ADMIN0]
    raw = path.read_bytes()
    if len(raw) != pin.bytes or hashlib.sha256(raw).hexdigest() != pin.sha256:
        raise ValueError("unexpected Natural Earth release")
    for f in json.loads(raw)["features"]:
        p = f["properties"]
        # The detailed Dutch polygon already excluded domestic records.
        # Leave coastal or border discrepancies unassigned.
        if p["ADM0_A3"] != "NLD":
            yield p["ADMIN"], shapely.geometry.shape(f["geometry"])


def _metros():
    folder = PROJECT / "docs/testing/metros"
    cities = json.loads((folder / "approaches.json").read_bytes())
    cities.append(
        json.loads((folder / "atlas/historical/london-approach.json").read_bytes())
    )
    for city in cities:
        if city["id"] == "los-angeles":
            continue
        boxes = []
        for centre in city["centres"]:
            for key in ("eye", "target", "core"):
                lat, lon = centre[key]
                dy = 2500 / (math.pi * 6371000 / 180)
                dx = dy / math.cos(math.radians(abs(lat) + dy))
                boxes.append(shapely.box(lon - dx, lat - dy, lon + dx, lat + dy))
        yield city["name"], shapely.union_all(boxes)


def _ohm_buildings(regions):
    """Compare the existing building and landmark layer in the same windows."""
    frames = json.loads((PROJECT / "data/landmarks/ohm/index.json").read_bytes())
    assets = PROJECT / "crates/timefly/assets/ohm-buildings"
    tree = shapely.STRtree(list(regions.values()))
    names = list(regions)
    counts = {name: [0] * len(YEARS) for name in names}
    decoder = zstandard.ZstdDecompressor()
    previous = None
    for i, (x0, y0, x1, y1, a, b) in enumerate(frames):
        if not any(a <= year < b for year in YEARS):
            continue
        windows = tree.query(shapely.box(x0 * 1e-7, y0 * 1e-7, x1 * 1e-7, y1 * 1e-7))
        if not len(windows):
            continue
        pack, slot = divmod(i, 32)
        if pack != previous:
            raw = (assets / f"{pack}.ohb").read_bytes()
            (count,) = struct.unpack_from("<I", raw)
            sizes = struct.unpack_from(f"<{count}I", raw, 4)
            previous = pack
        start = 4 + 4 * count + sum(sizes[:slot])
        rows = json.loads(decoder.decompress(raw[start : start + sizes[slot]]))
        anchors = shapely.points(np.array([r[3:5] for r in rows]) * 1e-7)
        for index in windows:
            name = names[index]
            for j in np.flatnonzero(shapely.covers(regions[name], anchors)):
                for k, year in enumerate(YEARS):
                    if rows[j][1] <= year < rows[j][2]:
                        counts[name][k] += 1
    return counts


def _coverage(path, directory):
    groups = {"countries": dict(_countries(path)), "metros": dict(_metros())}
    for group, regions in groups.items():
        entries = {name: [] for name in regions}
        if group == "countries":
            entries["Unassigned"] = []
        for layer in ("buildings", "roads"):
            counts = {k: np.zeros(len(HEADER), dtype=int) for k in entries}
            table = np.fromfile(
                directory / (layer + ".coords"),
                dtype=[("lon", "<i4"), ("lat", "<i4"), ("a", "<f8"), ("b", "<f8")],
            )
            for start in range(0, len(table), 200000):
                chunk = table[start : start + 200000]
                tree = shapely.STRtree(
                    shapely.points(chunk["lon"] * 1e-7, chunk["lat"] * 1e-7)
                )
                active = np.array(
                    [
                        np.ones(len(chunk), dtype=bool),
                        *((chunk["a"] <= y) & (y < chunk["b"]) for y in YEARS),
                    ]
                )
                seen = np.zeros(len(chunk), dtype=bool)
                for name, polygon in regions.items():
                    ids = tree.query(polygon, predicate="covers")
                    if group == "countries":
                        ids = ids[~seen[ids]]
                        seen[ids] = True
                    counts[name] += active[:, ids].sum(axis=1)
                if group == "countries":
                    counts["Unassigned"] += active[:, ~seen].sum(axis=1)
            for name, count in counts.items():
                entries[name].extend(count)
        header = [group, *(k + "_" + s for k in ("buildings", "roads") for s in HEADER)]
        if group == "metros":
            header.extend(f"ohm_buildings_{y}" for y in YEARS)
            for name, counts in _ohm_buildings(regions).items():
                entries[name].extend(counts)
        with (directory / (group + ".csv")).open("w", newline="") as file:
            writer = csv.writer(file, lineterminator="\n")
            writer.writerow(header)
            for k in sorted(entries):
                writer.writerow([k, *entries[k]])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("countries", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    _coverage(args.countries, args.output)
