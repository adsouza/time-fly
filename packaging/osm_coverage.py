"""Count dated OSM features outside the selective regions in the published bake."""

import csv
import hashlib
import json
import math
from pathlib import Path
import argparse
import numpy as np
import shapely

from select_dated_osm import PROJECT

YEARS = (1776, 1929, 1991)
HEADER = ["all", *(str(y) for y in YEARS)]


def _countries(path):
    pin = next(
        s
        for s in json.loads((PROJECT / "data/sources.json").read_bytes())["files"]
        if s["path"].endswith("ne_50m_admin_0_countries.geojson")
    )
    raw = path.read_bytes()
    if hashlib.sha256(raw).hexdigest() != pin["sha256"]:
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
        with (directory / (group + ".csv")).open("w", newline="") as file:
            writer = csv.writer(file, lineterminator="\n")
            writer.writerow(
                [group, *(k + "_" + s for k in ("buildings", "roads") for s in HEADER)]
            )
            for k in sorted(entries):
                writer.writerow([k, *entries[k]])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("countries", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    _coverage(args.countries, args.output)
