# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.3", "pyarrow==27.0.0", "rasterio==1.5.2", "shapely==2.2.0"]
# ///
"""Bakes data/railways/nyc_subway.json: New York's underground stations and their street stairs.

`fetch CACHE` downloads the sources (about 5 minutes, 400 MB kept): the city's lists of entrances
and stations, the platforms, tracks, streets and buildings from an Overture Maps release (OSM's,
for the most part), and the ground from USGS 3DEP. `bake CACHE` lays the stations out in about
80 seconds. Overture keeps a release for about two months, so a later run needs a newer one.
See data/README.md.
"""

import argparse
import collections
import json
import sys
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from multiprocessing import get_context
from pathlib import Path

import numpy as np
import shapely

_HERE = str(Path(__file__).resolve().parent)
if _HERE not in sys.path:
    sys.path.insert(0, _HERE)
from subway_hall import EAST_M, NORTH_M, ORIGIN, Hall, metres
from subway_joined import join
from subway_plan import ROAD_M, Ground, Streets, plan

from timefly_bake.log import configure, traced
from timefly_bake.overture import HOST, keys

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "data/railways/nyc_subway.json"
RELEASE = "2026-12-16.0"
BOX = -74.06, 40.55, -73.70, 40.92  # west, south, east, north
# "MTA Subway Entrances and Exits: 2024" and "MTA Subway Stations".
LISTS = {"entrances": "i9wp-a4ja", "stations": "39hk-dx4f"}
LIST_URL = "https://data.ny.gov/resource/{}.json?$limit=5000"
OVERTURE = {
    "infrastructure": ("base", ["class", "geometry", "level", "source_tags"]),
    "segment": (
        "transportation",
        ["subtype", "class", "geometry", "level_rules", "road_flags"],
    ),
    "building": ("buildings", ["geometry", "is_underground"]),
}
GROUND_URL = (
    "https://prd-tnm.s3.amazonaws.com/StagedProducts/Elevation/13/TIFF/current/{0}/USGS_13_{0}.tif"
)
PER_DEGREE = 10_800

# Where platforms of several stations lie together: the level and the bearing (degrees from east)
# of each station's own.
PLATFORMS = {
    "R23": (-2, 57), "Q01": (-3, 137), "M20": (-1, 59), "639": (-1, 55), "A24": (-3, 61),
    "125": (-1, 102), "R17": (-2, 82), "D17": (-3, 61), "L02": (-3, 151), "M18": (-1, 159),
    "F15": (-3, 68), "239": (-3, 165), "631": (-2, 14), "723": (-4, 152), "A32": (-2, 61),
    "D20": (-4, 61), "A12": (-2, 61), "D13": (-3, 61), "L06": (-2, 151),
}  # fmt: skip
# Bearings told apart to this many degrees, and more finely where two are nearly alike.
BEARING = collections.defaultdict(lambda: 4, {"639": 1.6, "M20": 1.6})
# One station here: the second's platforms are right under the first's.
STACKED = {"A32": "D20", "A12": "D13"}


@traced
def fetch_overture(kind, path):
    """The rows of one Overture type in the city."""
    import pyarrow as pa
    import pyarrow.compute as pc
    import pyarrow.fs as fs
    import pyarrow.parquet as pq

    theme, columns = OVERTURE[kind]
    west, south, east, north = BOX
    source = fs.S3FileSystem(anonymous=True, region="us-west-2")
    bucket = HOST.split("//")[1].split(".")[0]

    def rows(key):
        table = pq.ParquetFile(f"{bucket}/{key}", filesystem=source)
        meta, found = table.metadata, []
        names = {meta.schema.column(i).path: i for i in range(meta.num_columns)}
        for g in range(meta.num_row_groups):
            group = meta.row_group(g)
            low = {k: group.column(names[f"bbox.{k}"]).statistics for k in ("xmin", "xmax", "ymin", "ymax")}
            if (
                low["xmin"].min > east
                or low["xmax"].max < west
                or low["ymin"].min > north
                or low["ymax"].max < south
            ):
                continue
            part = table.read_row_group(g, columns=[*columns, "bbox"])
            box = part["bbox"].combine_chunks()
            inside = pc.and_(
                pc.and_(pc.less(box.field("xmin"), east), pc.greater(box.field("xmax"), west)),
                pc.and_(pc.less(box.field("ymin"), north), pc.greater(box.field("ymax"), south)),
            )
            found.append(part.filter(inside).select(columns))
        return found

    with ThreadPoolExecutor(8) as pool:
        parts = [t for found in pool.map(rows, keys(RELEASE, theme, kind)) for t in found]
    pq.write_table(pa.concat_tables(parts), path)


@traced
def fetch_ground(path):
    """The ground's height (m) over the city, a third of an arc second apart."""
    import rasterio
    from rasterio.windows import from_bounds

    west, south, east, north = BOX
    shape = round((north - south) * PER_DEGREE), round((east - west) * PER_DEGREE)
    heights = np.full(shape, np.nan, "f4")
    for tile, (w, e) in {"n41w075": (west, -74.0), "n41w074": (-74.0, east)}.items():
        with rasterio.open(GROUND_URL.format(tile)) as source:
            part = source.read(
                1,
                window=from_bounds(w, south, e, north, source.transform),
                out_shape=(shape[0], round((e - w) * PER_DEGREE)),
            )
        part[part < -100] = np.nan
        column = round((w - west) * PER_DEGREE)
        heights[:, column : column + part.shape[1]] = part
    np.save(path, heights)


@traced
def fetch(cache):
    cache.mkdir(parents=True, exist_ok=True)
    for name, table in LISTS.items():
        with urllib.request.urlopen(LIST_URL.format(table), timeout=120) as response:
            (cache / f"{name}.json").write_bytes(response.read())
    for kind in OVERTURE:
        fetch_overture(kind, cache / f"{kind}.parquet")
    fetch_ground(cache / "ground.npy")


def _bearing(shape):
    ring = np.array(shape.minimum_rotated_rectangle.exterior.coords)
    x, y = max(np.diff(ring[:3], axis=0), key=lambda v: np.hypot(*v))
    return np.degrees(np.arctan2(y, x)) % 180


def _position(row, lat, lon):
    return np.array([(float(row[lon]) - ORIGIN[1]) * EAST_M, (float(row[lat]) - ORIGIN[0]) * NORTH_M])


@traced
def read_platforms(cache, listed):
    """The subway's platforms under the ground (shape, level), in the order of their stations."""
    import pyarrow.parquet as pq

    rows = pq.read_table(
        cache / "infrastructure.parquet", filters=[("class", "=", "platform")]
    ).to_pylist()
    ours, rest = collections.defaultdict(list), []
    for row in rows:
        tags = dict(row["source_tags"] or [])
        text = str(tags)
        network = str(tags.get("network"))
        if not (
            tags.get("subway") == "yes"
            or "gtfs:stop_id" in tags
            or "MTA" in text
            or "Subway" in network
        ):
            continue
        shape = metres(shapely.from_wkb(row["geometry"]))
        stops = (tags.get("gtfs:stop_id") or tags.get("ref:mta") or "").replace(",", ";")
        stops = {s.strip().rstrip("NS") for s in stops.split(";") if s.strip()}
        known = [s for s in stops if s in listed]
        for s in known:
            ours[s].append((tags, shape))
        if not known:
            rest.append((tags, shape))
    seen, found = set(), []
    for tags, shape in [p for of in ours.values() for p in of] + rest:
        text = str(tags)
        if (
            shape.geom_type != "Polygon"
            or shape.wkb in seen
            or shape.area < 200
            or any(other in text for other in ("Staten", "PATH", "Trans-Hudson"))
        ):
            continue
        seen.add(shape.wkb)
        try:
            level = min(int(float(v)) for v in (tags.get("level") or "").split(";"))
        except ValueError:
            level = None
        if level is None or level < 0:
            found.append((shape, level))
    return found


@traced
def share_out(platforms, listed):
    """Each station's own platforms."""
    own, taken = {s: [] for s in listed}, set()
    for stop, (level, angle) in PLATFORMS.items():
        for i, (shape, at) in enumerate(platforms):
            off = abs((_bearing(shape) - angle + 90) % 180 - 90)
            if at == level and off < BEARING[stop] and shape.distance(listed[stop]["p"]) < 110:
                own[stop].append(i)
                taken.add(i)
    others = [s for s in listed if s not in PLATFORMS]
    for i, (shape, _) in enumerate(platforms):
        if i not in taken:
            away, stop = min((shape.distance(listed[s]["p"]), s) for s in others)
            if away < 120:
                own[stop].append(i)
    return {s: [platforms[i] for i in of] for s, of in own.items()}


@traced
def read_openings(cache):
    """The year each station opened, by the city's number for it, from OSM."""
    import pyarrow.parquet as pq

    rows = pq.read_table(
        cache / "infrastructure.parquet", filters=[("class", "=", "subway_station")]
    ).to_pylist()
    years = {}
    for row in rows:
        tags = dict(row["source_tags"])
        for number in (tags.get("railway:ref") or "").split(";"):
            if tags.get("start_date"):
                years.setdefault(number.strip(), tags["start_date"][:4])
    return years


def _away(station, entrance):
    p = shapely.Point(entrance["p"])
    return min(h.line.distance(p) for h in station["halls"])


@traced
def correct_entrances(stations, complexes):
    """Mends the city's list where it can't be right."""
    # A few entrances are filed under a station that is nowhere near them.
    for station in stations:
        for entrance in list(station["entrances"]):
            if _away(station, entrance) < 330:
                continue
            station["entrances"] = [e for e in station["entrances"] if e is not entrance]
            reach, i = min((_away(o, entrance), i) for i, o in enumerate(stations))
            if reach < 150:
                stations[i]["entrances"].append(entrance)

    # A station that shares all its entrances with others takes the nearest of theirs.
    def stairs(station):
        return [e for e in station["entrances"] if e["kind"].startswith("Stair")]

    for station in stations:
        if station["entrances"]:
            continue
        line = station["halls"][0].line
        near = sorted(
            (line.distance(shapely.Point(e["p"])), i, k)
            for i, o in enumerate(stations)
            if complexes[o["number"]] == complexes[station["number"]] and o is not station
            for k, e in enumerate(o["entrances"])
            if e["kind"].startswith("Stair")
        )
        near = [(stations[i], stations[i]["entrances"][k]) for _, i, k in near]
        for other, entrance in near:
            if len(station["entrances"]) < 4 and len(stairs(other)) > 2:
                other["entrances"] = [e for e in other["entrances"] if e is not entrance]
                station["entrances"].append(entrance)


@traced
def read_stations(cache):
    """Every underground station with its halls and its entrances."""
    import pyarrow.parquet as pq

    rows = json.loads((cache / "stations.json").read_text())
    listed = {r["gtfs_stop_id"]: r for r in rows if r["structure"] == "Subway"}
    for row in listed.values():
        row["p"] = shapely.Point(_position(row, "gtfs_latitude", "gtfs_longitude"))
    entrances = collections.defaultdict(list)
    for row in json.loads((cache / "entrances.json").read_text()):
        entrances[row["station_id"]].append(
            {
                "p": _position(row, "entrance_latitude", "entrance_longitude"),
                "kind": row["entrance_type"],
                "exit": row["entry_allowed"] != "YES",
            }
        )
    tracks = [
        (
            metres(shapely.from_wkb(r["geometry"])),
            [(rule["value"], rule["between"]) for rule in r["level_rules"] or []],
        )
        for r in pq.read_table(
            cache / "segment.parquet", filters=[("class", "=", "subway")]
        ).to_pylist()
    ]
    years = read_openings(cache)
    found = {}
    for stop, own in share_out(read_platforms(cache, listed), listed).items():
        row = listed[stop]
        # Wilson Avenue has a platform in the open.
        if not own:
            print("not under the ground:", row["stop_name"], row["line"])
            continue
        levels = collections.defaultdict(list)
        for shape, level in own:
            levels[-2 if level is None else level].append(shape)
        found[stop] = {
            "name": row["stop_name"],
            "stop": stop,
            "number": row["station_id"],
            "division": row["division"],
            "routes": row["daytime_routes"].split(),
            "opened": int(years[row["station_id"]]),
            "halls": [Hall(levels[v], tracks, v) for v in sorted(levels, reverse=True)],
            "entrances": entrances[row["station_id"]],
        }
    for top, under in STACKED.items():
        upper, lower = found[top], found.pop(under)
        upper["halls"] += lower["halls"]
        upper["routes"] += [r for r in lower["routes"] if r not in upper["routes"]]
        upper["entrances"] += lower["entrances"]
        upper["opened"] = min(upper["opened"], lower["opened"])
    stations = list(found.values())
    correct_entrances(stations, {r["station_id"]: r["complex_id"] for r in listed.values()})
    return stations


@traced
def read_streets(cache, stations):
    """The buildings, roads and mapped stairs that tell where a stair can stand."""
    import pyarrow.parquet as pq

    table = pq.read_table(cache / "building.parquet")
    under = table["is_underground"].fill_null(False).to_numpy(zero_copy_only=False)
    buildings = shapely.from_wkb(np.array(table["geometry"].to_pylist(), dtype=object)[~under])
    points = np.array([e["p"] for s in stations for e in s["entrances"]])
    points = points / [EAST_M, NORTH_M] + [ORIGIN[1], ORIGIN[0]]
    near = shapely.STRtree(buildings).query(
        shapely.points(points), predicate="dwithin", distance=60 / EAST_M
    )[1]
    roads, steps = [], []
    for row in pq.read_table(
        cache / "segment.parquet", filters=[("subtype", "=", "road")]
    ).to_pylist():
        flags = {v for flag in row["road_flags"] or [] for v in flag["values"]}
        shape = shapely.from_wkb(row["geometry"])
        if row["class"] == "steps":
            levels = [rule["value"] for rule in row["level_rules"] or []]
            if "is_tunnel" in flags or min(levels, default=0) < 0:
                steps.append(metres(shape))
        elif row["class"] in ROAD_M and not flags & {"is_tunnel", "is_bridge"}:
            roads.append((shape, row["class"]))
    return Streets([metres(g) for g in buildings[np.unique(near)]], roads, steps)


def _numbers(p, digits=2):
    return [round(float(v), digits) for v in p]


@traced
def table(stations):
    """The rows the game reads: `timefly_core::transport::subway::Station`."""
    rows = []
    for s in sorted(stations, key=lambda s: s["stop"]):
        datum, first = s["datum"], s["halls"][0]
        anchor = np.round(first.line.interpolate(0.5, normalized=True).coords[0], 1)
        stairs = []
        for t in s["stairs"]:
            row = {"at": _numbers(t["top"] - anchor), "dir": _numbers(t["d"], 4), "run": round(t["length"], 2)}
            if t["exit"]:
                row["exit"] = True
            if t["passage"]:
                row["to"] = _numbers(t["passage"]["end"] - anchor)
            stairs.append(row)
        rows.append(
            {
                "name": s["name"],
                "stop": s["stop"],
                "division": s["division"],
                "routes": s["routes"],
                "opened": s["opened"],
                "at": _numbers([anchor[1] / NORTH_M + ORIGIN[0], anchor[0] / EAST_M + ORIGIN[1]], 7),
                "floor": round(datum - s["floor"], 2),
                "direct": s["direct"],
                "halls": [
                    {
                        "depth": round(datum - h.y, 2),
                        "axis": [_numbers(p - anchor) for p in h.points],
                        "walls": _numbers(h.walls),
                        "platforms": [_numbers(p) for p in h.platforms],
                        "tracks": _numbers(h.tracks),
                    }
                    for h in s["halls"]
                ],
                "rooms": [_numbers(r) for r in s["rooms"]],
                "stairs": stairs,
                "flights": [
                    {
                        "at": _numbers(f["top"] - anchor),
                        "dir": _numbers(f["d"], 4),
                        "hall": f["hall"],
                        "drop": round(f["drop"], 2),
                    }
                    for f in s["flights"]
                ],
            }
        )
    return rows


@traced
def bake(cache, out):
    stations = read_stations(cache)
    ground = Ground(np.load(cache / "ground.npy"), BOX[0], BOX[3], PER_DEGREE)
    streets = read_streets(cache, stations)
    with get_context("fork").Pool() as pool:
        log = plan(
            stations,
            ground,
            streets,
            lambda job, *of: pool.starmap(job, zip(*of), chunksize=16),
        )
    rows = join(table(stations), ground)
    lines = [json.dumps(row, separators=(",", ":")) for row in rows]
    out.write_text("[\n" + ",\n".join(lines) + "\n]\n")
    print(len(lines), "stations:", ", ".join(f"{n} {what}" for what, n in log.items()))


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=["fetch", "bake"])
    parser.add_argument("cache", type=Path)
    parser.add_argument("--out", type=Path, default=OUT)
    args = parser.parse_args()
    if args.step == "fetch":
        fetch(args.cache)
    else:
        bake(args.cache, args.out)


if __name__ == "__main__":
    configure(None)
    main()
