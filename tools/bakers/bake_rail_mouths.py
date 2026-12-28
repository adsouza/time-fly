# /// script
# requires-python = ">=3.12"
# dependencies = ["duckdb==2.0.1", "ijson==3.6.0", "numpy==2.5.3", "pyarrow==27.0.0", "shapely==2.2.0", "zstandard==0.25.0"]
# ///
"""Find where today's railway tracks run into tunnels, which the detailed tracks leave out.

Reads the tunnel pieces of OpenStreetMap's railways from an Overture Maps release (their public
bucket, about 8 GB of it) and keeps the ends that one of our tracks stops at. Overture keeps a
release for about two months, so another run needs a newer one. bake_railways.py reads the
result. See data/README.md.
"""

import argparse
import hashlib
import json
import sys
import tempfile
import zlib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
import shapely
import shapely.ops

_HERE = str(Path(__file__).resolve().parent)
if _HERE not in sys.path:
    sys.path.insert(0, _HERE)
from bake_railways import (
    MODERN,
    MODERN_SHA,
    MOUTHS,
    ROOT,
    download,
    modern_edges,
)
from rail_joins import MOUTH_M, UNIT_M, _Ends
from timefly_bake.log import configure, traced

RELEASE = "2026-12-16.0"
BUCKET = "overturemaps-us-west-2/release/{}/theme=transportation/type=segment"
# The urban networks: metro, light rail, monorail and suspended railway.
URBAN = 6


@traced
def stops(modern):
    """The ends of the detailed tracks. Elsewhere the source draws tunnels as track."""
    ends = _Ends(modern_edges(modern, ROOT / "data/railways"))
    dead, _, _ = ends.dead()
    at, net = ends.at[dead], ends.net[dead]
    detailed = net >= URBAN
    for box in json.loads((ROOT / "data/railways/boxes.json").read_text()).values():
        west, south, east, north = (v * 1e5 for v in box)
        detailed |= ((at > [west, south]) & (at < [east, north])).all(1)
    return at[detailed]


@traced
def groups(source, fragment, at):
    """The row groups of one file that can hold a tunnel by one of the points."""
    import pyarrow.parquet as pq

    order = at[np.argsort(at[:, 0])] / 1e5
    meta = pq.ParquetFile(fragment, filesystem=source).metadata
    names = {meta.schema.column(i).path: i for i in range(len(meta.schema))}
    found = []

    def span(group, name):
        stats = meta.row_group(group).column(names[name]).statistics
        return stats.min, stats.max

    for g in range(meta.num_row_groups):
        low, high = span(g, "subtype")
        if not low <= "rail" <= high:
            continue
        west, east = span(g, "bbox.xmin")[0], span(g, "bbox.xmax")[1]
        south, north = span(g, "bbox.ymin")[0], span(g, "bbox.ymax")[1]
        lo, hi = np.searchsorted(order[:, 0], [west - 1e-3, east + 1e-3])
        y = order[lo:hi, 1]
        if ((y >= south - 1e-3) & (y <= north + 1e-3)).any():
            found.append(g)
    return fragment, found


@traced
def tunnels(source, fragment, chosen):
    """The tunnel pieces in some of a file's row groups, as lines."""
    import pyarrow.parquet as pq

    columns = ["subtype", "rail_flags", "geometry"]
    table = pq.ParquetFile(fragment, filesystem=source, pre_buffer=True)
    rows = table.read_row_groups(chosen, columns=columns).to_pydict()
    lines = []
    for subtype, flags, shape in zip(*(rows[c] for c in columns)):
        for flag in flags or [] if subtype == "rail" else []:
            if "is_tunnel" not in (flag["values"] or []):
                continue
            line = shapely.from_wkb(shape)
            if flag["between"]:
                line = shapely.ops.substring(line, *flag["between"], normalized=True)
            if line.geom_type == "LineString" and line.length > 0:
                lines.append(line)
    return lines


@traced
def mouths(lines, at):
    """The ends of the tunnels by one of the points, with the way in as 1/256 turns from east."""
    coords = [np.array(line.coords)[:, :2] * 1e5 for line in lines]
    spot = np.array([p for c in coords for p in (c[0], c[-1])])
    on = np.array([p for c in coords for p in (c[1], c[-2])])
    scale = np.cos(np.radians(spot[:, 1] * 1e-5))
    way = np.arctan2(on[:, 1] - spot[:, 1], (on[:, 0] - spot[:, 0]) * scale)
    tree = shapely.STRtree(shapely.points(at))
    reach = MOUTH_M / UNIT_M
    pad = np.stack([reach / scale, np.full(len(spot), reach)], 1)
    near = np.unique(
        tree.query(shapely.box(*np.concatenate([spot - pad, spot + pad], 1).T))[0]
    )
    out = np.empty(len(near), [("x", "<i4"), ("y", "<i4"), ("way", "u1")])
    out["x"], out["y"] = np.rint(spot[near]).T
    out["way"] = np.rint(way[near] * 128 / np.pi).astype(int) % 256
    return np.unique(out)


@traced
def main():
    from pyarrow import fs

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--release", default=RELEASE)
    parser.add_argument(
        "--modern", type=Path, help="The pinned RailGlobe file, if at hand"
    )
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        modern = args.modern or Path(tmp) / "railroads.parquet"
        if not args.modern:
            download(modern, MODERN)
        if hashlib.sha256(modern.read_bytes()).hexdigest() != MODERN_SHA:
            raise ValueError("unexpected RailGlobe snapshot")
        at = stops(modern)
    source = fs.S3FileSystem(anonymous=True, region="us-west-2")
    folder = fs.FileSelector(BUCKET.format(args.release))
    files = [f.path for f in source.get_file_info(folder)]
    with ThreadPoolExecutor(8) as pool:
        found = pool.map(lambda f: groups(source, f, at), files)
        jobs = [(f, g[i : i + 8]) for f, g in found for i in range(0, len(g), 8)]
        lines = [
            line
            for part in pool.map(lambda j: tunnels(source, *j), jobs)
            for line in part
        ]
    ends = mouths(lines, at)
    MOUTHS.write_bytes(zlib.compress(ends.tobytes(), 9))
    print(len(at), "track ends,", len(lines), "tunnels,", len(ends), "mouths")


if __name__ == "__main__":
    configure(None)
    main()
