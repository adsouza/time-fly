# /// script
# requires-python = ">=3.12"
# dependencies = [
#   "osmium==4.4.0", "numpy", "scipy", "pyarrow", "fsspec", "aiohttp",
#   "requests", "shapely==2.2.0", "contourpy==1.4.0", "zstandard==0.25.0",
# ]
# ///
"""Lay the berths of the world's big cruise ports beside the shore the game draws
(`cruise_berths.json`).

Tony, 2026-12-29, asked for ships docked at the big cruise ports.

`cruise_ports.json`, edited by hand, has the ports: about where their ships lie, how many berths
to lay, the largest kind of ship that comes, and the years. The piers are OpenStreetMap's, read
from an Overture Maps release (their public bucket's infrastructure, under a minute; Overture
keeps a release for about two months).

Only a few of those piers are drawn, and the drawn shore can lie tens of metres off the real one.
So each berth is fitted: over every heading and place about the port, a ship must have open water
under it and beside it, and as much as can be of a pier or the shore along its side (`best`). The
game lays a pier of its own there, and a causeway from it the shortest way to the drawn land
(`causeway`). A port outside the boxes of finer shores is left out.

    PYTHONPATH=tools/bake uv run --script tools/bakers/bake_cruise_berths.py /tmp/cruise-cache
"""

import argparse
import json
import math
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from pathlib import Path

import numpy as np
import shapely as sh
from bake_marina_docks import Drawn
from scipy.ndimage import map_coordinates
from timefly_bake.log import configure, traced

ROOT = Path(__file__).resolve().parents[2]
PORTS = ROOT / "data/ports"
RELEASE = "2026-12-16.0"
BUCKET = "overturemaps-us-west-2/release/{}/theme=base/type=infrastructure"
M_PER_DEG = 111_195.0
# Piers are read this far round a port, and berths laid (m).
AROUND_M, REACH_M = 2_500.0, 1_100.0
# The step of the grid that berths are fitted on (m), and of the headings tried (degrees).
STEP_M, TURN_DEG = 5.0, 5.0
# How long and wide the largest ship of each kind is (m).
SHIPS = {"giant": (362, 47), "modern": (285, 36), "expedition": (142, 18), "sail": (134, 16)}
# Open water that a ship needs past each end and beside it, and how far off the pier it lies (m).
ENDS_M, BESIDE_M, FENDER_M = 12.0, 45.0, 3.0
# How wide the band along a ship's side is where a pier or the shore counts (m), and the least
# share of the ship that has one.
BAND_M, LEAST_ALONG = 15.0, 0.3
# A pier lies no farther from land than this (m).
FARTHEST_M = 700.0
# Places tried for a port's berths.
TRIES = 12
# A berth this much farther off (m) is as good as one with all its length along a pier is to one
# with none.
FAR_M = 900.0


@traced
def _read(source, path, ports):
    """The piers and quays near the ports in one of the release's files."""
    from pyarrow import parquet

    found = []
    table = parquet.ParquetFile(source.open_input_file(path), pre_buffer=True)
    about = table.metadata
    column = {about.schema.column(i).path: i for i in range(about.num_columns)}
    around = [_bounds(port["at"]) for port in ports]
    for k in range(table.num_row_groups):
        w, s, e, n = (
            about.row_group(k).column(column[f"bbox.{side}"]).statistics
            for side in ("xmin", "ymin", "xmax", "ymax")
        )
        if not any(
            w.min <= b[2] and e.max >= b[0] and s.min <= b[3] and n.max >= b[1] for b in around
        ):
            continue
        rows = table.read_row_group(k, columns=["class", "bbox"]).to_pydict()
        hits = [
            i
            for i, (kind, box) in enumerate(zip(*rows.values(), strict=True))
            if kind in ("pier", "quay")
            and any(
                box["xmin"] <= b[2]
                and box["xmax"] >= b[0]
                and box["ymin"] <= b[3]
                and box["ymax"] >= b[1]
                for b in around
            )
        ]
        if hits:
            shapes = table.read_row_group(k, columns=["geometry"]).take(hits).to_pydict()
            found += [shape.hex() for shape in shapes["geometry"]]
    return found


@traced
def _bounds(at):
    lat, lon = at
    north = AROUND_M / M_PER_DEG
    east = north / math.cos(math.radians(lat))
    return lon - east, lat - north, lon + east, lat + north


@traced
def piers(cache, release, ports):
    """The mapped piers near the ports (degrees)."""
    kept = cache / f"cruise-piers-{release}.json"
    if not kept.exists():
        from pyarrow import fs

        source = fs.S3FileSystem(anonymous=True, region="us-west-2")
        files = source.get_file_info(fs.FileSelector(BUCKET.format(release)))
        with ThreadPoolExecutor(8) as pool:
            parts = pool.map(
                lambda f: _read(source, f.path, ports), [f for f in files if f.size]
            )
            kept.write_text(json.dumps([shape for part in parts for shape in part]))
    return [sh.from_wkb(bytes.fromhex(shape)) for shape in json.loads(kept.read_text())]


@traced
def container_docks():
    """The ground and water of the container docks (degrees), where no cruise ship lies."""
    for quay in json.loads((PORTS / "quays.json").read_text()):
        lat, lon = quay["at"]
        scale = np.array([M_PER_DEG * math.cos(math.radians(lat)), M_PER_DEG])
        out = np.array([math.sin(math.radians(quay["out"])), math.cos(math.radians(quay["out"]))])
        along = np.array([-out[1], out[0]]) * quay["length"] / 2
        corners = [along - out * 330, along + out * 90, -along + out * 90, -along - out * 330]
        yield sh.Polygon([(corner / scale + [lon, lat]) for corner in corners])


@traced
def sums(grid):
    """Its running sums, from which `over` reads the sum of any block."""
    return np.pad(grid, ((1, 0), (1, 0))).cumsum(0, dtype=np.int32).cumsum(1, dtype=np.int32)


@traced
def over(total, rows, cols):
    """The sum of the block `rows` by `cols` (steps from each place) about every place that has
    all of it; elsewhere -1."""
    n, m = (size - 1 for size in total.shape)
    out = np.full((n, m), -1)
    top, bottom = max(0, -rows[0]), min(n, n - rows[1])
    left, right = max(0, -cols[0]), min(m, m - cols[1])
    r, c = np.arange(top, bottom + 1)[:n], np.arange(left, right + 1)[:m]
    r, c = r[r + rows[1] <= n], c[c + cols[1] <= m]
    r, c = r[r < n], c[c < m]
    block = (
        total[np.ix_(r + rows[1], c + cols[1])]
        - total[np.ix_(r + rows[0], c + cols[1])]
        - total[np.ix_(r + rows[1], c + cols[0])]
        + total[np.ix_(r + rows[0], c + cols[0])]
    )
    out[np.ix_(r, c)] = block
    return out


class Port:
    """A port on the shore the game draws, in metres east and north of its middle."""

    def __init__(self, port, shore, shapes):
        self.port = port
        lat, lon = port["at"]
        self.middle = np.array([lon, lat])
        self.scale = np.array([M_PER_DEG * math.cos(math.radians(lat)), M_PER_DEG])
        reach = REACH_M + 700
        self.axis = np.arange(-reach, reach + 1, STEP_M)
        x, y = np.meshgrid(self.axis, self.axis, indexing="ij")
        west, south, cell, heights = shore
        at = [(y / self.scale[1] + lat - south) / cell, (x / self.scale[0] + lon - west) / cell]
        self.land = map_coordinates(heights, at, order=1, mode="nearest") > 0
        near = []
        for shape in shapes:
            shape = sh.transform(shape, lambda q: (q - self.middle) * self.scale)
            near.append(shape.buffer(1.0 if sh.get_dimensions(shape) == 2 else 4.0))
        self.solid = self.land | self._holds(near, x, y)
        self.x, self.y = x, y

    @staticmethod
    def _holds(shapes, x, y):
        if not shapes:
            return np.zeros(x.shape, bool)
        whole = sh.union_all(shapes)
        sh.prepare(whole)
        return sh.contains_xy(whole, x, y)

    def close(self, shapes):
        """Closes places (degrees) to ships and to piers."""
        shapes = [sh.transform(s, lambda q: (q - self.middle) * self.scale) for s in shapes]
        self.taken = self._holds(shapes, self.x, self.y)

    def _sample(self, grid, u, v, along, out):
        x, y = (u * along[k] + v * out[k] for k in (0, 1))
        at = [(x - self.axis[0]) / STEP_M, (y - self.axis[0]) / STEP_M]
        return map_coordinates(grid.astype(np.uint8), at, order=0, mode="constant", cval=1)

    def best(self, ship):
        """The best berth for `ship`: the middle of its pier's edge, the way out over the water,
        and how good it is."""
        long, wide = SHIPS[ship]
        half = math.ceil((long / 2 + ENDS_M) / STEP_M)
        side = math.ceil((FENDER_M + wide + BESIDE_M) / STEP_M)
        band, ship_half = int(BAND_M / STEP_M), int(long / 2 / STEP_M)
        spots = np.arange(-REACH_M, REACH_M + 1, STEP_M)
        u, v = np.meshgrid(spots, spots, indexing="ij")
        near = np.hypot(u, v)
        found = None
        for turn in np.radians(np.arange(0, 360, TURN_DEG)):
            out = np.array([math.sin(turn), math.cos(turn)])
            along = np.array([-out[1], out[0]])
            solid = self._sample(self.solid, u, v, along, out)
            taken = self._sample(self.taken, u, v, along, out)
            water = over(sums(solid | taken), (-half, half), (1, side)) == 0
            if not water.any():
                continue
            # Each step along the ship that has a pier or the shore beside it.
            beside = over(sums(solid), (0, 1), (-band, 1)) > 0
            share = over(sums(beside), (-ship_half, ship_half), (0, 1)) / (2 * ship_half)
            free = over(sums(taken), (-ship_half, ship_half), (-band, 1)) == 0
            good = water & free & (share >= LEAST_ALONG) & (near < REACH_M)
            score = np.where(good, share - near / FAR_M, -np.inf)
            i, k = np.unravel_index(np.argmax(score), score.shape)
            if score[i, k] > (found[0] if found else -np.inf):
                edge = along * spots[i] + out * (spots[k] + STEP_M / 2)
                found = float(score[i, k]), edge, out, along
        return found

    def causeway(self, edge, out, along, long):
        """The shortest way from a pier to the drawn land, clear of other berths: which way
        it goes (`back` from the middle, or on past the end, `ahead` or `astern`), how far (m),
        and its start and direction."""
        ways = {
            "back": (edge - out * BAND_M / 2, -out),
            "ahead": (edge - out * BAND_M / 2 + along * long / 2, along),
            "astern": (edge - out * BAND_M / 2 - along * long / 2, -along),
        }
        best = None
        for way, (start, towards) in ways.items():
            far = np.arange(0, FARTHEST_M, STEP_M)
            at = start[:, None] + towards[:, None] * far
            at = (at - self.axis[0]) / STEP_M
            land, taken = (
                map_coordinates(grid.astype(np.uint8), at, order=0, mode="nearest") > 0
                for grid in (self.land, self.taken)
            )
            length = float(far[land.argmax()])
            clear = land.any() and not taken[: land.argmax() + 1].any()
            if clear and (best is None or length < best[1]):
                best = way, length, start, towards
        return best

    def seaward(self, edge, out, along, long):
        """Whether a ship lies with its bow `along`: to the more open water."""
        beside = edge + out * 40
        far = np.arange(long / 2, long / 2 + 900, STEP_M)
        room = []
        for towards in (along, -along):
            at = (beside[:, None] + towards[:, None] * far - self.axis[0]) / STEP_M
            solid = map_coordinates(self.solid.astype(np.uint8), at, order=0, mode="nearest") > 0
            room.append(far[solid.argmax()] if solid.any() else far[-1] + 1)
        return room[0] >= room[1]

    def berths(self):
        """The port's berths as the table has them."""
        rows, ship, tries = [], self.port["ship"], 0
        while len(rows) < self.port["berths"] and tries < TRIES:
            tries += 1
            found = self.best(ship)
            if found is None:
                if ship != "giant":
                    break
                ship = "modern"
                continue
            _, edge, out, along = found
            long, wide = SHIPS[ship]
            way = self.causeway(edge, out, along, long)
            # The next berth keeps off this one's water, and may share its pier.
            half = along * (long / 2 + 20)
            sea = out * (FENDER_M + wide + 25)
            hold = [sh.Polygon([edge - half, edge + half, edge + half + sea, edge - half + sea])]
            if way:
                _, length, start, towards = way
                hold.append(sh.LineString([start, start + towards * (length + 1)]).buffer(10))
            self.taken |= self._holds(hold, self.x, self.y)
            if way is None:
                continue
            lon, lat = edge / self.scale + self.middle
            rows.append(
                {
                    "at": [round(float(lat), 6), round(float(lon), 6)],
                    "out": round(math.degrees(math.atan2(*out)) % 360, 1),
                    "ship": ship,
                    "prow": 1 if self.seaward(edge, out, along, long) else -1,
                    "way": way[0],
                    "reach": round(way[1]),
                    "from": self.port["from"],
                    "until": self.port["until"],
                    "name": self.port["name"],
                }
            )
        return rows


@traced
def lay(job):
    """A port's berths, or None where the game has no fine shore."""
    port, shore, shapes, docks = job
    if shore is None:
        return None
    here = Port(port, shore, shapes)
    here.close(docks)
    return here.berths()


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cache", type=Path)
    parser.add_argument("--release", default=RELEASE)
    args = parser.parse_args()
    args.cache.mkdir(parents=True, exist_ok=True)
    ports = json.loads((PORTS / "cruise_ports.json").read_text())
    shore = Drawn()
    mapped, docks = piers(args.cache, args.release, ports), list(container_docks())
    trees = [(shapes, sh.STRtree(shapes)) for shapes in (mapped, docks)]
    jobs = []
    for port in ports:
        around = sh.box(*_bounds(port["at"]))
        near = [[shapes[i] for i in tree.query(around)] for shapes, tree in trees]
        lat, lon = port["at"]
        jobs.append((port, shore.grid(lon, lat), *near))
    with ProcessPoolExecutor() as pool:
        laid = list(pool.map(lay, jobs))
    rows = [row for berths in laid for row in berths or []]
    lines = ",\n".join(json.dumps(row, ensure_ascii=False) for row in rows)
    (PORTS / "cruise_berths.json").write_text(f"[\n{lines}\n]\n")
    print(len(rows), "berths at", sum(bool(b) for b in laid), "of", len(ports), "ports")
    for port, berths in zip(ports, laid, strict=True):
        if berths is None:
            print("no finer shore at", port["name"])
        elif len(berths) < port["berths"]:
            print(len(berths), "of", port["berths"], "berths at", port["name"])


if __name__ == "__main__":
    configure(None)
    main()
