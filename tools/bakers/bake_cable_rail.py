"""Build passenger funicular and street cable car paths. See data/README.md."""

import argparse
import heapq
import json
import math
import re
import struct
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/bake"))
from timefly_bake.log import traced  # noqa: E402

OUTPUT = ROOT / "data/railways/cable.bin"
# Supplement missing opening dates using the references in data/README.md.
OPENED = {
    4338940: 1888,  # Peak Tram
    4643680: 1889,  # Polybahn
    16551175: 1902,  # Wellington Cable Car
    27254600: 1901,  # Angels Flight
    28555379: 1929,  # Monserrate
    29403578: 1900,  # Montmartre (two tracks)
    334709716: 1900,
    236455747: 1906,  # Vallvidrera
    32430658: 1901,  # Tibidabo
    37769328: 1928,  # Montjuïc
    555462519: 2017,  # Vadistanbul F3 funicular
}

# Muni's tracks include untagged switches and interlaced rails. Follow the
# directed ways in route order rather than switching branches at a crossing.
POWELL_OUT = [
    680987100,
    772766521,
    144344606,
    775883291,
    775883299,
    775883293,
    144344604,
]
POWELL_IN = [
    144801045,
    772506993,
    775883301,
    775883298,
    775883297,
    144344607,
    772766520,
    775883295,
    680987099,
]
STREETS = [
    (
        1878,
        [144783747, 775883305, 142961076, 775883303, 775883309],
        [775883311, 142961070, 775883312, 680987092],
    ),
    (
        1888,
        POWELL_OUT + [144801036, 706527723, 775883277, 144779083, 775883282, 680987097],
        [680987096, 144779080, 775883280] + POWELL_IN,
    ),
    (
        1957,
        POWELL_OUT
        + [
            144346228,
            706527727,
            775883278,
            775883289,
            706527720,
            197979146,
            197979148,
            775883285,
            680987101,
        ],
        [
            680987098,
            775883284,
            142961078,
            144346227,
            197979147,
            197979143,
            770522067,
            144346225,
            775883287,
        ]
        + POWELL_IN,
    ),
]


def _distance(a, b):
    return 111195 * math.hypot(
        a[0] - b[0], (a[1] - b[1]) * math.cos(math.radians(a[0]))
    )


def _eligible(way):
    t = way["tags"]
    return (
        t.get("railway") == "funicular"
        and not any(
            t.get(k, "no") != "no"
            for k in (
                "construction",
                "disused",
                "abandoned",
                "proposed",
                "demolished",
                "end_date",
                "area",
            )
        )
        and "abandoned:railway" not in t
        # Glória is marked temporarily suspended. As with the aerialways
        # layer, we show its normal service rather than temporary closures.
        and ("disused:railway" not in t or way["id"] == 1378927509)
        and t.get("access") not in ("private", "no", "permit")
        and t.get("usage") not in ("industrial", "private", "goods", "military", "test")
        and t.get("railway:traffic_mode") != "freight"
        and t.get("passenger") != "no"
        and t.get("service") in (None, "main", "passenger")
        and t.get("funicular")
        not in ("sledge", "elevator", "inclined_elevator", "miniature")
        and t.get("name") != "Funicular da Graça"  # inclined elevator
    )


def _year(tags):
    match = re.fullmatch(
        r"(\d{4})(?:-\d\d){0,2}", tags.get("start_date") or tags.get("opening_date", "")
    )
    return int(match[1]) if match else 0


def _street(ways, ids):
    points = []
    last = None
    for key in ids:
        w = ways[key]
        tags = w["tags"]
        if (
            tags.get("railway") != "tram"
            or tags.get("gauge") != "1067"
            or tags.get("electrified") != "no"
        ):
            raise ValueError(f"Unexpected street track {key}")
        if last is not None and last != w["nodes"][0]:
            raise ValueError(f"Disconnected street track {key}")
        last = w["nodes"][-1]
        segment = w["geometry"][1:] if points else w["geometry"]
        points.extend((p["lat"], p["lon"], 0) for p in segment)
    return points


def _paths(graph, start, avoid=()):
    # A second pass penalizes the outbound edges, choosing the other side
    # of a passing loop without inventing a second track on single sections.
    distances = {start: 0}
    previous = {}
    queue = [(0, start)]
    while queue:
        cost, node = heapq.heappop(queue)
        if cost != distances[node]:
            continue
        for other, (length, *_) in graph[node].items():
            new = cost + length * (10 if (other, node) in avoid else 1)
            if new < distances.get(other, math.inf):
                distances[other] = new
                previous[other] = node
                heapq.heappush(queue, (new, other))
    return distances, previous


def _trace(previous, end):
    path = [end]
    while path[-1] in previous:
        path.append(previous[path[-1]])
    return path[::-1]


def _funiculars(ways):
    graph = defaultdict(dict)
    coords = {}
    for way in sorted(ways, key=lambda w: w["id"]):
        tags = way["tags"]
        if not _eligible(way):
            continue
        hidden = tags.get("tunnel", "no") != "no" or tags.get("location") in (
            "underground",
            "tunnel",
        )
        kind = 255 if hidden else int(tags.get("bridge", "no") != "no")
        for node, p in zip(way["nodes"], way["geometry"], strict=True):
            coords[node] = p["lat"], p["lon"]
        for a, b in zip(way["nodes"], way["nodes"][1:]):
            length = _distance(coords[a], coords[b])
            if length > 0:
                graph[a][b] = graph[b][a] = (length, kind, _year(tags), way["id"])

    def points(path):
        return [(*coords[path[0]], False)] + [
            (*coords[b], graph[a][b][1]) for a, b in zip(path, path[1:])
        ]

    seen = set()
    for node in graph:
        if node in seen:
            continue
        component, _ = _paths(graph, node)
        seen.update(component)
        ends = [p for p in component if len(graph[p]) == 1]
        if len(ends) < 2:
            continue
        start = max(ends, key=component.get)
        distances, prev = _paths(graph, start)
        end = max(ends, key=distances.get)
        path = _trace(prev, end)
        edges = list(zip(path, path[1:]))
        data = [graph[a][b] for a, b in edges]
        if sum(length for length, kind, *_ in data if kind != 255) < 40:
            continue
        _, other = _paths(graph, end, set(edges))
        back = _trace(other, start)
        year = max(graph[a][b][2] for a in component for b in graph[a])
        if year > 2026:
            continue
        key = min(item[3] for item in data)
        yield (
            key,
            OPENED.get(key, year),
            0,
            points(path),
            points(back) if back != path[::-1] else [],
        )


def _read(path):
    response = json.loads(path.read_bytes())
    if response.get("remark") or not response["elements"]:
        raise ValueError(f"Incomplete Overpass export {path}")
    return response["elements"]


@traced
def bake(folder):
    ways = {w["id"]: w for w in _read(folder / "sf.json")}
    routes = list(_funiculars(_read(folder / "funicular.json")))
    for kind, (opened, out, back) in enumerate(STREETS, 1):
        routes.append((out[-1], opened, kind, _street(ways, out), _street(ways, back)))
    ids = {r[0] for r in routes}
    if len(ids) != len(routes) or not OPENED.keys() <= ids:
        raise ValueError("Duplicate route or missing featured funicular")
    result = bytearray()
    for key, year, kind, out, back in sorted(routes):
        result.extend(struct.pack("<IHBHH", key, year, kind, len(out), len(back)))
        for lat, lon, span in out + back:
            result.extend(struct.pack("<iiB", round(lat * 1e7), round(lon * 1e7), span))
    print(len(routes), "routes,", sum(bool(r[1]) for r in routes), "dated")
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("exports", type=Path)
    OUTPUT.write_bytes(bake(parser.parse_args().exports))
