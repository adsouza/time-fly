"""The short pieces of parking aisle that join two roads.

The street packs leave out the lanes between a parking lot's rows (`service=parking_aisle`:
Tony, 2026-12-22). Where a lot's own drive or a road ended on such a lane, it then stopped short of
the next one: at Miller Field on Staten Island the lane through the lot and the drive up to it
lost the 12 m between them (Tony, 2026-12-27: "Should that road be connected to the other nearby
road?"). So the way along the aisles from a road's cut end to the nearest other road stays, where
it is at most `LINK_M` long. The other aisles stay out.

`bake_metro_roads.py` keeps these as it bakes. `restore_aisle_links.py` adds them to packs baked
before.
"""

import heapq
import math
import sys
from collections import defaultdict
from pathlib import Path

import shapely
from shapely.geometry import Point, shape

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "bake"))
from bake_ohm_roads import _road_style  # noqa: E402
from timefly_bake.log import traced  # noqa: E402

AISLE = "parking_aisle"
# The longest way along the aisles that is kept (m): a gap to drive across, not a tour of the lot.
LINK_M = 25.0
# Ways are joined where they come this close, in tile units (0.4 m in New York): the tiles round
# their vertices to the unit.
JOIN = 1.5
# The classes of road whose cut ends are joined, and to which. Footpaths end at a lot anyway.
ROADS = {
    "motorway",
    "trunk",
    "primary",
    "secondary",
    "tertiary",
    "minor",
    "residential",
    "unclassified",
    "living_street",
    "service",
    "busway",
}
EARTH_ROUND_M = 40075016.7


def _longitude(x):
    return round((x / 16384 * 360 - 180) * 1e7)


def _latitude(y):
    return round(math.degrees(math.atan(math.sinh(math.pi * (1 - 2 * y / 16384)))) * 1e7)


def _parts(geometry, kind):
    if geometry.is_empty:
        return
    if geometry.geom_type == kind:
        yield geometry
    elif hasattr(geometry, "geoms"):
        for g in geometry.geoms:
            yield from _parts(g, kind)


def _touches(a, b):
    """The points where the lines `a` and `b` meet, and the ends of what they share."""
    met = a.intersection(b)
    yield from (p.coords[0] for p in _parts(met, "Point"))
    for line in _parts(met, "LineString"):
        yield line.coords[0]
        yield line.coords[-1]


def _split(tile):
    """The tile's roads, and its aisles with their features, each as single lines."""
    roads, aisles = [], []
    for f in tile["features"]:
        props = f["properties"]
        if f["geometry"]["type"] not in ("LineString", "MultiLineString"):
            continue
        if props.get("indoor") or props.get("brunnel") == "tunnel":
            continue
        kind = props.get("class", "")
        if kind in ("path", "minor"):
            kind = props.get("subclass", kind)
        lines = _parts(shape(f["geometry"]), "LineString")
        if props.get("service") == AISLE:
            aisles += [(line, f) for line in lines]
        elif kind in ROADS:
            roads += lines
    return roads, aisles


def _cut_ends(roads, near_road, near_aisle, extent):
    """The ends of `roads` in the tile that meet an aisle and no other road: `(point, road)`."""
    for i, road in enumerate(roads):
        ends = {road.coords[0], road.coords[-1]}
        for end in sorted(ends) if len(ends) == 2 else ():
            if not all(0 <= v <= extent for v in end):
                continue
            at = Point(end)
            if all(j == i for j in near_road.query(at, "dwithin", JOIN)) and len(
                near_aisle.query(at, "dwithin", JOIN)
            ):
                yield end, i


def _node(point):
    return round(point[0]), round(point[1])


def _network(roads, aisles, near_aisle):
    """The aisles as a graph: each node's `(node, length, aisle)`. It has a node at every bend,
    where two aisles meet and where a road meets one."""
    stops = defaultdict(list)
    for road in roads:
        for a in near_aisle.query(road, "dwithin", JOIN):
            line = aisles[a]
            stops[a] += [p for p in road.coords if line.distance(Point(p)) <= JOIN]
            stops[a] += _touches(road, line)
    graph = defaultdict(list)
    for a, line in enumerate(aisles):
        for b in near_aisle.query(line, "intersects"):
            if b != a:
                stops[a] += _touches(aisles[b], line)
        along, run = [(line.project(Point(p)), p) for p in stops[a]], 0.0
        for p, q in zip(line.coords, line.coords[1:]):
            along.append((run, p))
            run += math.dist(p, q)
        along.append((run, line.coords[-1]))
        nodes = [_node(p) for _, p in sorted(along)]
        for p, q in zip(nodes, nodes[1:]):
            if p != q:
                graph[p].append((q, math.dist(p, q), a))
                graph[q].append((p, math.dist(p, q), a))
    return graph


def _way(graph, start, reach, arrived):
    """The shortest way from `start` to a node that has `arrived`, within `reach`, as
    `(node, aisle taken to it)` from the start on; None where there is none."""
    far, back, queue = {start: 0.0}, {}, [(0.0, start)]
    while queue:
        done, node = heapq.heappop(queue)
        if done > far[node]:
            continue
        if node != start and arrived(node):
            way = [(node, back[node][1])]
            while way[-1][0] != start:
                node = back[node][0]
                way.append((node, back[node][1] if node != start else None))
            return way[::-1]
        for other, length, aisle in graph[node]:
            total = done + length
            if total <= reach and total < far.get(other, math.inf):
                far[other], back[other] = total, (node, aisle)
                heapq.heappush(queue, (total, other))
    return None


@traced
def links(tile, y, reach_m=LINK_M):
    """The pieces of aisle to keep in a decoded `transportation` layer of the level-14 row `y`:
    `(feature, points)` each, the points in tile units."""
    roads, aisles = _split(tile)
    if not roads or not aisles:
        return []
    extent = tile["extent"]
    lines = [line for line, _ in aisles]
    near_road, near_aisle = shapely.STRtree(roads), shapely.STRtree(lines)
    ends = list(_cut_ends(roads, near_road, near_aisle, extent))
    if not ends:
        return []
    graph = _network(roads, lines, near_aisle)
    latitude = math.atan(math.sinh(math.pi * (1 - 2 * (y + 0.5) / 16384)))
    unit_m = EARTH_ROUND_M / 16384 * math.cos(latitude) / extent
    steps = {}
    for end, road in ends:

        def arrived(node):
            return any(j != road for j in near_road.query(Point(node), "dwithin", JOIN))

        start = _node(end)
        if start not in graph:
            continue
        way = _way(graph, start, reach_m / unit_m, arrived)
        # Two cut ends that face each other find the same way.
        for (p, _), (q, aisle) in zip(way or (), (way or ())[1:]):
            steps.setdefault((min(p, q), max(p, q)), (p, q, aisle))
    kept = []
    for p, q, aisle in steps.values():
        if kept and kept[-1][0] == aisle and kept[-1][1][-1] == p:
            kept[-1][1].append(q)
        else:
            kept.append((aisle, [p, q]))
    return [(aisles[aisle][1], points) for aisle, points in kept]


@traced
def rows(tile, x, y):
    """The pieces kept in a decoded `transportation` layer of tile `(x, y)`, as the arguments of
    `RoadWriter.line`: a source id, the years, the style of a service road and the points in
    1e-7 degree."""
    extent = tile["extent"]
    out = []
    for feature, points in links(tile, y):
        tags = {"surface": "paved", **feature["properties"]}
        if tags.get("brunnel") in ("bridge", "ford"):
            tags[tags["brunnel"]] = "yes"
        out.append(
            (
                feature.get("id", 0),
                [2026, 2027],
                _road_style("service", tags),
                [[_longitude(x + u / extent), _latitude(y + v / extent)] for u, v in points],
            )
        )
    return out
