"""Extract surface elevations for the Natural Earth lakes that occupy a game map cell.

Run this optional source-preparation step with Shapely 2 installed. Only the
small CSV is needed for subsequent bakes. Neither dataset's polygons are shipped.
"""

import argparse
import csv
import io
import re
import struct
import unicodedata
from collections import defaultdict
from math import floor
from pathlib import Path
from zipfile import ZipFile

import numpy as np

from timefly_bake import lakemap
from timefly_bake.log import traced


def _attributes(dbf):
    header = dbf.read(32)
    count, header_size, row_size = struct.unpack_from("<IHH", header, 4)
    fields = dbf.read(header_size - 32)
    offsets = {}
    offset = 1
    for i in range(0, len(fields) - 1, 32):
        name = fields[i : i + 11].split(b"\0")[0].decode().lower()
        width = fields[i + 16]
        offsets[name] = slice(offset, offset + width)
        offset += width
    if offset != row_size:
        raise ValueError("inconsistent HydroLAKES attribute row size")
    for _ in range(count):
        row = dbf.read(row_size)
        if len(row) != row_size or row[:1] != b" ":
            raise ValueError("missing or deleted HydroLAKES attribute row")
        yield (
            int(row[offsets["hylak_id"]]),
            int(row[offsets["elevation"]]),
            row[offsets["lake_name"]].strip().decode("latin1"),
        )


def _polygon(rings):
    from shapely import MultiLineString, build_area, node

    # Build shells, islands and holes by nesting, independent of winding order.
    # Node self-touching shores before polygonising them. Without this the
    # outer ring can vanish, leaving only the islands (e.g. Lake Superior).
    return build_area(node(MultiLineString(rings)))


def _rings(body):
    count, points = struct.unpack_from("<ii", body, 36)
    if count < 1 or points < 4 or 44 + 4 * count + 16 * points != len(body):
        raise ValueError("invalid polygon parts")
    offsets = np.frombuffer(body, "<i4", count, 44)
    xy = np.frombuffer(body, "<f8", 2 * points, 44 + 4 * count).reshape(-1, 2)
    return np.split(xy, offsets[1:])


def _name(text):
    text = (
        unicodedata.normalize("NFKD", text).encode("ascii", "ignore").decode().lower()
    )
    return "".join(
        re.findall(r"[a-z0-9]+", re.sub(r"\b(lake|lago|lac|ozero)\b", "", text))
    )


@traced
def extract(natural_earth, hydrolakes, output):
    from shapely import STRtree, box, union_all

    features = lakemap.lake_features(natural_earth)
    present = np.unique(lakemap.rasterise(features))
    kept = [features[i - 1] for i in present if i]
    names = [_name(properties.get("name", "")) for properties, _ in kept]
    polygons = [_polygon(rings) for _, rings in kept]
    tree = STRtree(polygons)
    # First filter using one-degree bins. Most HydroLAKES shapes are tiny and
    # far from any mapped lake. Only construct geometry for plausible matches.
    bins = set()
    for polygon in polygons:
        x0, y0, x1, y1 = np.floor(polygon.bounds).astype(int)
        bins.update((x, y) for x in range(x0, x1 + 1) for y in range(y0, y1 + 1))

    base = "HydroLAKES_polys_v10_shp/HydroLAKES_polys_v10"
    overlaps = defaultdict(list)
    with ZipFile(hydrolakes) as archive, archive.open(
        base + ".shp"
    ) as shapes, archive.open(base + ".dbf") as attrs:
        shp = io.BufferedReader(shapes, 1024 * 1024)
        dbf = io.BufferedReader(attrs, 1024 * 1024)
        header = shp.read(100)
        if (
            struct.unpack_from(">i", header)[0] != 9994
            or struct.unpack_from("<i", header, 32)[0] != 5
        ):
            raise ValueError("expected a polygon shapefile")
        for record, (lake_id, elevation, name) in enumerate(_attributes(dbf), 1):
            number, words = struct.unpack(">ii", shp.read(8))
            body = shp.read(2 * words)
            if number != record or len(body) != 2 * words:
                raise ValueError("geometry and attribute records differ")
            if elevation == -9999 or struct.unpack_from("<i", body)[0] == 0:
                continue
            bounds = struct.unpack_from("<4d", body, 4)
            x0, y0, x1, y1 = map(floor, bounds)
            if not any(
                (x, y) in bins for x in range(x0, x1 + 1) for y in range(y0, y1 + 1)
            ):
                continue
            candidates = tree.query(box(*bounds))
            if not len(candidates):
                continue
            shape = _polygon(_rings(body))
            for i in candidates:
                polygon = polygons[i]
                # The parent lake can contain several separately mapped bays.
                # Keep the intersection so related source basins can be grouped.
                if not shape.intersects(polygon):
                    continue
                overlap = shape.intersection(polygon)
                share = overlap.area / polygon.area
                if share > 0.01:
                    overlaps[i].append(
                        (
                            share,
                            lake_id,
                            elevation,
                            overlap,
                            bool(name) and names[i] == _name(name),
                        )
                    )
        if shp.read(1):
            raise ValueError("extra polygon records")
    matches = {}

    for i, parts in overlaps.items():
        share, lake_id, elevation, _, same_name = max(
            parts, key=lambda p: (p[0], -p[1])
        )
        # A mapped lake may span several HydroLAKES basins. Use the largest
        # contributor when polygons at its level cover most of the footprint,
        # or its name agrees and at least a tenth of the footprint overlaps.
        if share <= 0.5 and not (share >= 0.1 and same_name):
            peers = [g for _, _, z, g, _ in parts if abs(z - elevation) <= 2]
            if union_all(peers).area <= 0.5 * polygons[i].area:
                continue
        matches[i] = (lake_id, elevation)
    with Path(output).open("w", newline="") as stream:
        writer = csv.writer(stream, lineterminator="\n")
        writer.writerow(["ne_id", "hylak_id", "elevation_m"])
        for i, (lake_id, elevation) in sorted(matches.items()):
            writer.writerow([kept[i][0]["ne_id"], lake_id, elevation])
    print(f"{len(matches)} of {len(kept)} mapped lake footprints matched")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("natural_earth", type=Path)
    parser.add_argument("hydrolakes", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    extract(args.natural_earth, args.hydrolakes, args.output)
