"""Select dated OSM structures and highways, preserving full geometry for the bake."""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import argparse
from collections import Counter
from functools import lru_cache
import gzip
import json
import math
from pathlib import Path
import re
import subprocess

import shapely
import zstandard
from bake_ohm_buildings import PROJECT, LIFE, _span, _token
from bake_ohm_roads import _highway, PATHS, STREETS, LIFE as ROAD_LIFE

try:
    from orjson import loads, dumps
except ImportError:
    from bake_ohm_buildings import _encode as dumps

    loads = json.loads

DATA = PROJECT / "data/osm/history"
# Latitude, longitude and radius in kilometres. LA follows the downtown flight.
CORES = {
    "Amsterdam": (52.369, 4.895, 3.5),
    "Rotterdam": (51.917, 4.483, 2.0),
    "Utrecht": (52.091, 5.121, 1.5),
    "Nijmegen": (51.846, 5.865, 1.5),
    "Los Angeles": (34.051, -118.2542, 4.0),
}
BUILDINGS = (
    "building",
    "building:part",
    "removed:building",
    *(f"{v}:building" for v in LIFE),
)
REMOVED = tuple(
    f"{v}:{kind}"
    for kind, values in (("building", (*LIFE, "removed")), ("highway", ROAD_LIFE))
    for v in values
    if v not in ("ruins", "construction")
)


@lru_cache(maxsize=65536)
def _date(raw, start):
    """Inner limits for ranges. An unbounded observation supplies no lifetime."""
    value = raw.strip()
    m = re.fullmatch(r"(\d+)\s*BC(?:E)?", value, re.I)
    if m:
        return str(1 - int(m[1]))
    m = re.fullmatch(r"(\d{1,5})\.\.(\d{1,5})", value)
    if m and int(m[1]) <= int(m[2]):
        return m[2 if start else 1]
    m = re.fullmatch(r"(\d{3})0s", value)
    if m:
        return m[1] + ("9" if start else "0")
    m = re.fullmatch(r"C(\d{1,2})", value)
    if m:
        return str(int(m[1]) * 100 - (0 if start else 99))
    return value


def _lifetime(t):
    end = t.get("end_date") or t.get("demolished:date") or t.get("demolition_date", "")
    if not end and not t.get("end_date:edtf") and any(k in t for k in REMOVED):
        return "missing-removal"
    # Do not let survey, imagery, import or edit timestamps substitute for a start.
    result = _span(
        _date(t.get("start_date", ""), True),
        _date(end, False),
        t.get("start_date:edtf", ""),
        t.get("end_date:edtf", ""),
        t.get("start_date:fixme", ""),
        t.get("end_date:fixme", ""),
    )
    if isinstance(result, str):
        return result
    a, b = result
    if a >= 2026:
        return "present-or-future"
    return a, min(b, 2026)


@lru_cache
def _boundaries():
    regions = json.loads(gzip.decompress((DATA / "selection.json.gz").read_bytes()))
    result = {k: shapely.geometry.shape(v) for k, v in regions.items()}
    for geom in result.values():
        shapely.prepare(geom)
    return result


def _region(x, y):
    if 3.3 <= x <= 7.23 and 50.75 <= y <= 53.58:
        if shapely.contains_xy(_boundaries()["NL"], x, y):
            return "NL"
    if -118.95 <= x <= -117.64 and 32.8 <= y <= 34.83:
        if shapely.contains_xy(_boundaries()["LA"], x, y):
            return "LA"
    return "world"


def _selection(x, y, tags, start):
    region = _region(x, y)
    if region == "world":
        return region
    for city, (lat, lon, km) in CORES.items():
        if (
            abs(y - lat) <= km / 111.195
            and math.hypot((x - lon) * math.cos(math.radians(lat)), y - lat) * 111.195
            <= km
        ):
            return city
    if start <= (1776 if region == "NL" else 1900):
        return region + "-early"
    if tags.get("historic") not in (None, "no") or tags.get("wikidata"):
        return region + "-landmark"
    return None


def _candidate(f, stats, parents):
    t, geom = f["properties"], f["geometry"]
    typ, ident = t["@type"][0], t["@id"]
    if typ == "w" and ident in parents:
        t = parents[ident] | t
    if not ("start_date" in t or "start_date:edtf" in t):
        return
    if geom["type"] == "LineString":
        kind = _highway(t)
        if not kind or t.get("area") == "yes":
            return
        layer = "roads"
        if kind not in PATHS and kind not in STREETS:
            stats["roads.unsupported"] += 1
            return
    else:
        if not any(t.get(k) not in (None, "no") for k in BUILDINGS):
            return
        layer = "buildings"
    span = _lifetime(t)
    if isinstance(span, str):
        stats[layer + "." + span] += 1
        return
    coord = geom["coordinates"]
    while isinstance(coord[0], list):
        coord = coord[0]
    x, y = coord
    choice = _selection(x, y, t, span[0])
    if not choice:
        stats[layer + ".outside-selection"] += 1
        return
    stats[layer + ".selected." + choice] += 1
    return layer, choice, _token(typ, ident), span, t, geom


def _members(path):
    # Assemble tagged building relations. Multipolygon outer ways retain their
    # own dates only outside the lifetime of the assembled relation.
    import osmium

    parents, outers = {}, {}
    for r in osmium.FileProcessor(path, osmium.osm.RELATION):
        tags = dict(r.tags)
        if tags.get("type") == "building":
            for m in r.members:
                if m.type == "w" and m.role in ("outline", "part"):
                    key = "building:part" if m.role == "part" else "building"
                    parents[m.ref] = {key: "yes", **tags}
        elif tags.get("type") == "multipolygon":
            outers[r.id] = [
                _token("w", m.ref)
                for m in r.members
                if m.type == "w" and m.role in ("", "outer")
            ]
    return parents, outers


@traced
def select(path, out):
    out.mkdir(parents=True, exist_ok=True)
    parents, outers = _members(path)
    stats = Counter()
    cmd = [
        "osmium",
        "export",
        "-i",
        "sparse_mem_array",
        "-a",
        "type,id",
        "-f",
        "geojsonseq",
        path,
    ]
    with (
        subprocess.Popen(cmd, stdout=subprocess.PIPE) as proc,
        zstandard.ZstdCompressor(level=3).stream_writer(
            (out / "buildings.zst").open("wb")
        ) as buildings,
        zstandard.ZstdCompressor(level=3).stream_writer(
            (out / "roads.zst").open("wb")
        ) as roads,
    ):
        for n, line in enumerate(proc.stdout, 1):
            if n % 2_000_000 == 0:
                print(n, stats.most_common(6), flush=True)
            record = _candidate(loads(line[1:]), stats, parents)
            if record:
                layer, choice, key, span, t, geom = record
                members = outers.get(key // 4, []) if key % 4 == 2 else []
                dest = buildings if layer == "buildings" else roads
                dest.write(dumps([choice, key, span, t, geom, members]) + b"\n")
        if proc.wait():
            raise RuntimeError("osmium export failed")
    (out / "selection.json").write_text(
        json.dumps(stats, indent=2, sort_keys=True) + "\n"
    )
    print(stats)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    select(args.input, args.output)
