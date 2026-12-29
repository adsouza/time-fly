# /// script
# requires-python = ">=3.12"
# dependencies = [
#   "osmium==4.4.0", "numpy", "scipy", "pyarrow", "fsspec", "aiohttp",
#   "requests", "shapely==2.2.0", "contourpy==1.4.0", "zstandard==0.25.0",
# ]
# ///
"""Lay the quays of the world's container docks along the shore the game draws (`quays.json`).

Tony, 2026-12-28: "we should implement cranes loading containers off cargo ships & onto trucks at
docks in commercial ports."

The docks are the container yards of OpenStreetMap, read from an Overture Maps release (their
public bucket's land use, about 5 minutes; Overture keeps a release for about two months). Not
every mapper says what a port's yard is for, so three things count: the tags, a name with the word
container in it, and for the large ports whose yards have neither, `KNOWN` names and `PLACES`.
Where OpenStreetMap has no yard at all, or only the outline of a whole port, `terminals.json` has
the edges of the quays, marked by hand on satellite pictures; they take the place of any yard there.

The drawn shore can lie tens of metres off the real quay, and the cranes need a straight edge with
deep water before it. So yards that touch are joined, and along each long side of their outline
`Site.quay` looks for the longest straight run of the drawn shore with the yard behind it and
open water before it. A dock gets its four best that don't overlap, a marked one a quay or two
along each edge. One without any, or outside the boxes of finer shores (Gdynia), is left out.

`years.json` says when a dock opened and closed; see data/ports/README.md.

    uv run --script tools/bakers/bake_port_quays.py /tmp/port-cache
"""

import argparse
import json
import math
import re
from concurrent.futures import ThreadPoolExecutor
from itertools import pairwise
from pathlib import Path

import numpy as np
import shapely as sh
from bake_marina_docks import Drawn
from scipy.ndimage import map_coordinates
from timefly_bake.log import configure, traced

ROOT = Path(__file__).resolve().parents[2]
PORTS = ROOT / "data/ports"
RELEASE = "2026-12-16.0"
BUCKET = "overturemaps-us-west-2/release/{}/theme=base/type=land_use"
M_PER_DEG = 111_195.0

WORD = re.compile(
    r"container|konteyner|contêiner|conteneur|contenedor|contenitor|集装箱|貨櫃|コンテナ|컨테이너",
    re.IGNORECASE,
)
KINDS = ("port", "container_terminal", "harbour", "shipping", "terminal")
# Container docks mapped as a plain port under a name that doesn't say so.
KNOWN = re.compile(
    r"^(APM Term|Maher|Port Liberty|Pier [34]00|Seagirt|Dundalk Marine|Norfolk Intern|Wando"
    r"|North Charleston Term|Georgia Ports|Packer Avenue"
    r"|Port Of Oakland (Steve|Hanjin|APL|Maersk|Berths 32|Ben E)|Terminal (18|5|46|30)$"
    r"|Pierce County Term|SSA Marine|Washington United|Terminal de France|Terminal Porte Oc"
    r"|Terminal TNMSC|Graveleau|Jawaharlal|B1 Terminal|Yang Ming|PSA Panama"
    r"|Portsmouth Marine Term|Pelabuhan Selatan|Fergusson|Port of Felix|Red Hook Container)"
)
# Container docks inside a larger port's outline: what lies within a kilometre of them counts.
PLACES = {
    "Honmoku": (35.43, 139.685),
    "Miami": (25.768, -80.165),
    "Port Everglades": (26.075, -80.115),
    "Balboa": (8.965, -79.57),
    "Southampton": (50.908, -1.45),
    "Tilbury": (51.455, 0.35),
    "Chennai": (13.10, 80.30),
    "Durban": (-29.875, 31.02),
    "Swanson Dock": (-37.812, 144.92),
    "Tema": (5.63, 0.005),
    "Napoleon Avenue": (29.915, -90.115),
    "Casablanca": (33.605, -7.6),
    "Marseille": (43.34, 5.335),
    "Haifa": (32.82, 35.01),
    "Montevideo": (-34.9, -56.205),
    "San Juan": (18.43, -66.09),
    "Blount Island": (30.395, -81.545),
    "Lyttelton": (-43.608, 172.72),
    "San Antonio": (-33.593, -71.615),
}
PLACE_M, REACH_M = 1000.0, 150.0
# Yards this close to each other are one dock (m).
JOIN_M = 80.0
# The smallest dock (m²), and the shortest side of its outline to try (m).
SMALLEST_M2, SIDE_M = 40_000.0, 180.0
# The step of the grid that a quay is fitted on (m), and what it covers along the side and out.
STEP_M = 10.0
ALONG = np.arange(-1500, 1501, STEP_M)
OUT = np.arange(-450, 321, STEP_M)
# The shore of a quay may wander this much (m), has to be this long (m), and its yard so deep (m).
WANDER_M, SHORTEST_M, SHALLOWEST_M, DEEPEST_M = 30.0, 240.0, 120, 400
# So much open water lies before it (m).
CLEAR_M = 80.0
MOST_PER_DOCK = 4
# A marked edge looks to the side with more water, by these distances from it (m).
BESIDE = np.arange(20, 201, 20)


@traced
def _read(source, path):
    """The port areas of one of the release's files."""
    from pyarrow import parquet

    found = []
    table = parquet.ParquetFile(source.open_input_file(path), pre_buffer=True)
    for k in range(table.num_row_groups):
        rows = table.read_row_group(k, columns=["class", "source_tags", "names"]).to_pydict()
        hits = {}
        for i, (kind, tags, names) in enumerate(zip(*rows.values(), strict=True)):
            tags, name = dict(tags or []), (names or {}).get("primary") or ""
            if (
                tags.get("industrial") in KINDS
                or tags.get("landuse") in ("port", "harbour")
                or "cargo" in tags
                or (WORD.search(name) and kind in ("industrial", "port", "commercial"))
            ):
                hits[i] = {"tags": tags, "name": name}
        if hits:
            shapes = table.read_row_group(k, columns=["geometry"]).take(list(hits)).to_pydict()
            for area, shape in zip(hits.values(), shapes["geometry"], strict=True):
                found.append({**area, "shape": shape.hex()})
    return found


@traced
def ports(cache, release):
    """The release's port areas."""
    kept = cache / f"ports-{release}.json"
    if not kept.exists():
        from pyarrow import fs

        source = fs.S3FileSystem(anonymous=True, region="us-west-2")
        files = source.get_file_info(fs.FileSelector(BUCKET.format(release)))
        with ThreadPoolExecutor(6) as pool:
            parts = pool.map(lambda f: _read(source, f.path), [f for f in files if f.size])
            kept.write_text(json.dumps([area for part in parts for area in part]))
    return json.loads(kept.read_text())


@traced
def for_containers(tags, name):
    """Whether a port area is a container yard by its tags or its name."""
    kind = tags.get("industrial")
    return (
        kind == "container_terminal"
        or "cont" in tags.get("cargo", "")
        or bool(WORD.search(name) and kind != "depot")
        or bool(kind == "port" and (WORD.search(" ".join(tags.values())) or KNOWN.search(name)))
    )


@traced
def _near(lat, lon, by_m):
    """A disc of `by_m` metres in degrees."""
    scale = [M_PER_DEG * math.cos(math.radians(lat)), M_PER_DEG]
    return sh.transform(sh.Point(0, 0).buffer(by_m), lambda q: q / scale + [lon, lat])


@traced
def yards(areas):
    """The container yards among the port areas: their shapes and names."""
    for area in areas:
        tags, name = area["tags"], area["name"]
        shape = sh.from_wkb(bytes.fromhex(area["shape"]))
        if sh.get_dimensions(shape) < 2:
            continue
        shape = sh.make_valid(shape)
        if for_containers(tags, name):
            yield shape, name
        elif tags.get("industrial") == "port" or tags.get("landuse") == "port":
            for place, (lat, lon) in PLACES.items():
                if shape.distance(sh.Point(lon, lat)) < REACH_M / M_PER_DEG:
                    yield shape.intersection(_near(lat, lon, PLACE_M)), name or place


@traced
def strip(terminal):
    """The ground on both sides of a marked terminal's edge (degrees)."""
    line = sh.LineString([(lon, lat) for lat, lon in terminal["edge"]])
    scale = [M_PER_DEG * math.cos(math.radians(line.centroid.y)), M_PER_DEG]
    ground = sh.transform(line, lambda q: q * scale)
    ground = sh.buffer(ground, terminal.get("depth", DEEPEST_M), cap_style="flat")
    return sh.transform(ground, lambda q: q / scale)


@traced
def together(shapes):
    """Which shapes (degrees) touch or nearly do, as lists of their numbers."""
    wide = sh.buffer(np.array(shapes), JOIN_M / 2 / M_PER_DEG)
    root = list(range(len(shapes)))

    def top(i):
        while root[i] != i:
            i = root[i]
        return i

    for i, j in sh.STRtree(wide).query(wide, "intersects").T:
        root[top(i)] = top(j)
    groups = {}
    for i in range(len(shapes)):
        groups.setdefault(top(i), []).append(i)
    return list(groups.values())


@traced
def docks(found):
    """The yards that touch as one shape each (degrees), with their names."""
    shapes, names = zip(*found, strict=True)
    for held in together(shapes):
        yield (
            sh.union_all([shapes[i] for i in held]),
            " / ".join(sorted({names[i] for i in held} - {""})),
        )


@traced
def longest(shore, good):
    """The longest run of a shore (m out, one for each step along) that wanders little and holds
    only `good` steps: its first and last step, and how far out it goes there, where the quay's
    edge is laid: no land may be left before the ships."""
    best = None
    for i in good.nonzero()[0]:
        low = high = shore[i]
        k = i
        while k + 1 < len(shore) and good[k + 1]:
            low, high = min(low, shore[k + 1]), max(high, shore[k + 1])
            if high - low > WANDER_M:
                break
            k += 1
        run = shore[i : k + 1]
        score = (k - i) * STEP_M - (run.max() - run.min()) / 2
        if best is None or score > best[0]:
            best = score, i, k, run.max()
    return best and best[1:]


@traced
def yard_depth(wet, inside, edge):
    """How deep the yard behind a quay is dry ground (m); both grids hold the quay's steps along
    it, and `edge` is the step out where it stands. Water in the first 40 m is filled in."""
    step = int(40 / STEP_M)
    depth = 0
    while depth < DEEPEST_M:
        end = edge - depth // 40 * step
        band = slice(end - step, end)
        if band.start < 0 or inside[:, band].mean() < 0.7:
            break
        if depth and wet[:, band].mean() > 0.08:
            break
        depth += 40
    return depth


class Site:
    """A dock on the shore the game draws, in metres east and north of its middle."""

    def __init__(self, shape, shore):
        self.middle = np.array(sh.get_coordinates(sh.centroid(shape))[0])
        lon, lat = self.middle
        self.scale = np.array([M_PER_DEG * math.cos(math.radians(lat)), M_PER_DEG])
        self.shape = sh.make_valid(sh.transform(shape, lambda q: (q - self.middle) * self.scale))
        self.wide = sh.buffer(self.shape, 60)
        sh.prepare(self.wide)
        # The quays laid so far, and the most there may be.
        self.kept, self.most = [], MOST_PER_DOCK
        self.shore = shore.grid(lon, lat)

    def wet(self, x, y):
        """Whether the game draws water at these places."""
        west, south, cell, land = self.shore
        lon, lat = (np.stack([x, y], -1) / self.scale + self.middle).T
        at = [(lat.T - south) / cell, (lon.T - west) / cell]
        return map_coordinates(land, at, order=1, mode="nearest") <= 0

    def sides(self):
        """The long sides of its outline: the middle, the way out to sea and the yard's ground."""
        outline = sh.simplify(sh.buffer(sh.buffer(self.shape, 40), -40), 15)
        for part in sh.get_parts(outline):
            if part.geom_type != "Polygon":
                continue
            ring = sh.get_coordinates(sh.Polygon(part.exterior).normalize().exterior)
            for a, b in pairwise(ring):
                long = np.hypot(*(b - a))
                if long < SIDE_M:
                    continue
                east, north = (b - a) / long
                middle = (a + b) / 2
                for out in np.array([(north, -east), (-north, east)]):
                    ahead, behind = (
                        self.wide.contains(sh.Point(middle + out * d)) for d in (100, -100)
                    )
                    if behind or not ahead:
                        yield middle, out, self.wide

    def quay(self, middle, out, yard):
        """The best straight quay about `middle` that looks `out`, with `yard` behind it: its two
        ends and its depth."""
        along = np.array([-out[1], out[0]])
        u, v = np.meshgrid(ALONG, OUT, indexing="ij")
        x, y = (middle[k] + u * along[k] + v * out[k] for k in (0, 1))
        wet = self.wet(x, y)
        inside = sh.contains_xy(yard, x, y)
        # The shore: from where on the next steps out are all water.
        clear = np.lib.stride_tricks.sliding_window_view(wet, int(CLEAR_M / STEP_M) + 1, axis=1)
        first = int((-120 - OUT[0]) / STEP_M)
        open_water = clear.mean(2)[:, first:] >= 0.95
        shore = np.argmax(open_water, 1) + first
        steps = np.arange(len(ALONG))
        good = open_water.any(1) & (shore > first) & inside[steps, np.maximum(shore - 8, 0)]
        # No other quay's ground behind it, however far in.
        behind = np.arange(len(OUT)) < shore[:, None]
        behind &= np.arange(len(OUT)) >= shore[:, None] - int(DEEPEST_M / STEP_M)
        for other in self.kept:
            good &= ~(sh.contains_xy(other["ground"], x, y) & behind).any(1)
        run = longest(OUT[shore], good)
        if run is None or (run[1] - run[0]) * STEP_M < SHORTEST_M:
            return None
        start, end, edge = run
        held = slice(start, end + 1)
        depth = yard_depth(wet[held], inside[held], round((edge - OUT[0]) / STEP_M))
        if depth < SHALLOWEST_M:
            return None
        a, b = (middle + along * ALONG[k] + out * edge for k in (start, end))
        wander = float(np.ptp(OUT[shore[held]]))
        score = (end - start) * STEP_M * min(depth, 320) ** 0.5 - 10 * wander
        ground = sh.Polygon([a, b, b - out * depth, a - out * depth])
        return {
            "score": score,
            "a": a,
            "b": b,
            "middle": middle,
            "out": out,
            "yard": yard,
            "depth": depth,
            "ground": ground,
            # So many quays had their ground already.
            "given": len(self.kept),
        }

    def overlaps(self, quay):
        """Whether it lies on ground that another quay has."""
        return any(quay["ground"].intersection(k["ground"]).area > 200 for k in self.kept)

    def quays(self):
        """Its best quays. One that runs into a better one is laid anew on the ground left."""
        tries = []
        for middle, out, yard in self.sides():
            for turn in np.radians([0, -1.5, 1.5, -3, 3]):
                sin, cos = math.sin(turn), math.cos(turn)
                turned = np.array([out[0] * cos - out[1] * sin, out[0] * sin + out[1] * cos])
                if quay := self.quay(middle, turned, yard):
                    tries.append(quay)
        while tries and len(self.kept) < self.most:
            tries.sort(key=lambda q: q["score"])
            best = tries.pop()
            if not self.overlaps(best):
                self.kept.append(best)
            elif best["given"] < len(self.kept):
                again = self.quay(best["middle"], best["out"], best["yard"])
                tries += [again] if again else []
        return self.kept

    def row(self, quay, name):
        """A quay as the table has it."""
        lon, lat = (quay["a"] + quay["b"]) / 2 / self.scale + self.middle
        return {
            "at": [round(float(lat), 6), round(float(lon), 6)],
            "out": round(math.degrees(math.atan2(*quay["out"])) % 360, 1),
            "length": round(float(np.hypot(*(quay["b"] - quay["a"])))),
            "depth": quay["depth"],
            "from": None,
            "until": None,
            "name": name[:60],
        }


class Marked(Site):
    """Neighbouring terminals of which the edges are marked by hand."""

    def __init__(self, terminals, shore):
        strips = [strip(terminal) for terminal in terminals]
        super().__init__(sh.union_all(strips), shore)
        self.terminals = terminals
        self.strips = [
            sh.transform(ground, lambda q: (q - self.middle) * self.scale) for ground in strips
        ]
        self.most = 2 * len(terminals)

    def sides(self):
        """The marked edges, each with its own strip of ground."""
        for terminal, ground in zip(self.terminals, self.strips, strict=True):
            a, b = (np.array(terminal["edge"])[:, ::-1] - self.middle) * self.scale
            east, north = (b - a) / np.hypot(*(b - a))
            out = np.array([north, -east])
            along = np.linspace(a, b, 9)[:, None]
            right, left = (
                self.wet(*np.moveaxis(along + side * BESIDE[:, None], -1, 0)).mean()
                for side in (out, -out)
            )
            yield (a + b) / 2, out if right > left else -out, ground

    def rows(self):
        """Its quays as the table has them, and the terminals without any."""
        rows, empty = [], []
        quays = self.quays()
        for terminal, ground in zip(self.terminals, self.strips, strict=True):
            own = [self.row(q, terminal["name"]) for q in quays if q["yard"] is ground]
            rows += own
            empty += [] if own else [terminal["name"]]
        return rows, empty


@traced
def by_hand(terminals, shore):
    """The quays of the terminals marked by hand, one line for each."""
    rows = []
    for held in together([strip(terminal) for terminal in terminals]):
        laid, empty = Marked([terminals[i] for i in held], shore).rows()
        rows += laid
        for name in empty:
            print("no quay fits", name)
    return rows


@traced
def date(rows, years):
    """Give the quays their docks' years, and name the docks that no quay took: a shore moved."""
    missed = []
    for dock in years:
        lat, lon = dock["at"]
        east = math.cos(math.radians(lat))
        hits = [
            row
            for row in rows
            if math.hypot(row["at"][0] - lat, (row["at"][1] - lon) * east) * M_PER_DEG
            < dock["within_m"]
        ]
        if not hits:
            missed.append(dock["name"])
        for row in hits:
            row["from"], row["until"] = dock["from"], dock.get("until")
    return missed


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cache", type=Path)
    parser.add_argument("--release", default=RELEASE)
    args = parser.parse_args()
    args.cache.mkdir(parents=True, exist_ok=True)
    shore = Drawn()
    terminals = json.loads((PORTS / "terminals.json").read_text())
    rows, count, outside = by_hand(terminals, shore), 0, 0
    print(len(rows), "quays of", len(terminals), "terminals marked by hand")
    taken = sh.union_all([strip(terminal) for terminal in terminals])
    found = [
        yard for yard in yards(ports(args.cache, args.release)) if not taken.intersects(yard[0])
    ]
    for shape, name in docks(found):
        site = Site(shape, shore)
        if site.shape.area < SMALLEST_M2:
            continue
        if site.shore is None:
            outside += 1
            continue
        quays = [site.row(quay, name) for quay in site.quays()]
        rows += quays
        count += bool(quays)
    missed = date(rows, json.loads((PORTS / "years.json").read_text()))
    lines = ",\n".join(json.dumps(row, ensure_ascii=False) for row in rows)
    (PORTS / "quays.json").write_text(f"[\n{lines}\n]\n")
    print(
        len(rows),
        "quays in all;",
        count,
        "docks from OpenStreetMap;",
        outside,
        "docks have no finer shore",
    )
    if missed:
        raise SystemExit("no quay at " + ", ".join(missed))


if __name__ == "__main__":
    configure(None)
    main()
