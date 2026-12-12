# /// script
# requires-python = ">=3.12"
# dependencies = ["osmium==4.4.0", "shapely==2.2.0", "numpy", "scipy", "zstandard==0.25.0", "requests", "fsspec", "aiohttp", "pyarrow", "rasterio"]
# ///
"""Bake the five 2026 waterfront pilots as a separate Overture pier survey."""

import json
import math
from functools import cache, partial

import requests
import shapely as sh
from shapely import affinity
from shapely.geometry import mapping

from bake_ohm_buildings import PROJECT, _record, _write_bundle, _write_pack
from bake_ohm_industry import _geometry
from bake_skylines import RELEASE, fetch
from timefly_bake.log import configure, traced

SITES = ("doha-west-bay", "san-diego", "dar-es-salaam", "auckland", "kuwait-city")
YEAR = int(RELEASE[:4])
MARGIN_M = 1700  # Include approaches just beyond the 1,500 m skyline half-width.


@cache
def _get(url):
    response = requests.get(url, timeout=60)
    response.raise_for_status()
    return response.json()


def _bounds(lat, lon):
    dy = MARGIN_M / 111195
    dx = dy / math.cos(math.radians(lat))
    return lon - dx, lat - dy, lon + dx, lat + dy


def _rows(kind, bounds):
    w, s, e, n = bounds
    catalog = _get(
        f"https://stac.overturemaps.org/{RELEASE}/base/{kind}/collection.json"
    )
    urls = [link["href"] for link in catalog["links"] if link["rel"] == "item"]
    files = []
    boxes = catalog["extent"]["spatial"]["bbox"]
    for bounds, url in zip(boxes[1:] if len(boxes) > 1 else boxes, urls, strict=True):
        left, bottom, right, top = bounds
        if left < e and right > w and bottom < n and top > s:
            item = _get(url)
            if item["bbox"] != bounds:
                raise ValueError("STAC extent mismatch")
            files.append(item["assets"]["aws"]["href"].split(".com/")[1])
    return fetch(
        "base",
        kind,
        (w, s, e, n),
        ["id", "class", "subtype", "geometry"]
        + (["sources"] if kind == "infrastructure" else []),
        sorted(files),
    )


def _shore_chunks(part, sx, sy):
    # A continuous quay can be kilometres long. Each mesh loads at its
    # anchor, so keep it within a settlement chunk of that point.
    w, s, e, n = part.bounds
    cols = max(1, math.ceil((e - w) * sx / 400))
    rows = max(1, math.ceil((n - s) * sy / 400))
    for i in range(cols):
        for j in range(rows):
            tile = sh.box(
                w + (e - w) * i / cols,
                s + (n - s) * j / rows,
                w + (e - w) * (i + 1) / cols,
                s + (n - s) * (j + 1) / rows,
            )
            for piece in sh.get_parts(sh.intersection(part, tile, grid_size=1e-7)):
                if piece.area * sx * sy >= 1:
                    yield piece


def _shore_parts(decks, land, lat, lon, reach_m=220):
    """Low surfaces behind mapped pier entrances, clipped to actual dry land."""
    sx = 111320 * math.cos(math.radians(lat))
    sy = 110574

    def local(g):
        return affinity.scale(g, sx, sy, origin=(lon, lat))

    coast = local(land)
    # A free-standing pontoon gives no evidence for a land connection.
    entrances = local(decks).intersection(coast.boundary)
    if entrances.is_empty:
        return
    near = entrances.buffer(reach_m, quad_segs=6)
    # Preserve the shore all the way around a point. The inland edge is
    # buried by terrain where the coarser mesh already stands above water.
    for part in sh.get_parts(coast.intersection(near)):
        if part.area < 12 or part.distance(entrances) > 0.01:
            continue
        geographic = affinity.scale(part, 1 / sx, 1 / sy, origin=(lon, lat))
        yield from _shore_chunks(geographic, sx, sy)


def _shore(lat, lon, reach_m, decks):
    from bake_harbours import LAND_CLASSES, WATER

    # Overture land is cut at the coast. Remove mapped basins and inland
    # water too, before any smoothing or widening for the terrain grid.
    frame = decks.envelope.buffer(max(0.004, reach_m / 100000)).envelope

    def shapes(kind, select):
        result = {}
        for row in _rows(kind, frame.bounds):
            if select(row):
                g = sh.from_wkb(row["geometry"])
                if g.geom_type in ("Polygon", "MultiPolygon") and g.intersects(frame):
                    result[row["id"]] = sh.make_valid(g).intersection(frame)
        return result

    land = shapes(
        "land", lambda r: r["subtype"] == "land" and r["class"] in LAND_CLASSES
    )
    water = shapes("water", lambda r: (r["subtype"], r["class"]) in WATER)
    coast = sh.difference(
        sh.union_all(list(land.values())),
        sh.union_all(list(water.values())),
        grid_size=1e-7,
    )
    pieces = sorted(_shore_parts(decks, coast, lat, lon, reach_m), key=lambda p: p.bounds)
    return pieces, {"land_ids": sorted(land), "water_ids": sorted(water)}


def _supported(footprints, decks, lat):
    # Only surveyed areas can support a building. Never rely on an estimated
    # centreline width or extend a deck to rescue an offshore rectangle.
    scale = 111195**2 * math.cos(math.radians(lat))
    for row in sorted(footprints, key=lambda r: r["id"]):
        shape = sh.from_wkb(row["geometry"])
        if (
            shape.geom_type != "Polygon"
            or not shape.is_valid
            or shape.area * scale < 36
        ):
            continue
        if not decks.covers(shape):
            continue
        height = row["height"] or (row["num_floors"] or 0) * 3.6
        yield row["id"], shape, round(height, 2) if height > 0 else 4.0


def _district(piers, lat, footprints, shore=None):
    polygons, lines = {}, {}
    for key, geom in sorted(piers.items()):
        if (
            geom.is_empty
            or not geom.is_valid
            or geom.geom_type not in ("Polygon", "LineString")
        ):
            raise ValueError(f"invalid pier {key}")
        if geom.geom_type == "Polygon":
            polygons[key] = geom
        else:
            lines[key] = _geometry(geom, "pier", {})
    surveyed = sh.union_all(list(polygons.values()))
    if surveyed.is_empty:
        raise ValueError("no mapped pier areas")
    # Merge connecting fingers before triangulation to avoid coplanar faces.
    decks = sh.union_all([surveyed, *lines.values()], grid_size=1e-7)
    parts = sorted(sh.get_parts(decks), key=lambda p: p.bounds)
    roofs = list(_supported(footprints(surveyed.bounds), surveyed, lat))
    shores, extra = shore(decks) if shore else ([], {})
    records = []
    for form, geom, height in (
        [(15, p, 0) for p in parts]
        + [(18, p, 0) for p in shores]
        + [(0, g, h) for _, g, h in roofs]
    ):
        record = _record(mapping(geom))
        if not record:
            raise ValueError(f"degenerate pier geometry at {geom.bounds}")
        records.append(
            [len(records), YEAR, YEAR + 1, *record, height, 0, form, 0, 0, 0, 0]
        )
    return records, {
        **extra,
        "shore_polygons": len(shores),
        "polygon_ids": list(polygons),
        "centreline_ids": list(lines),
        "deck_polygons": len(parts),
        "building_ids": [key for key, _, _ in roofs],
    }


@traced
def bake():
    from bake_skyline_surveys import _footprints

    data = PROJECT / "data/industry/modern"
    assets = PROJECT / "crates/timefly/assets/modern-piers"
    districts = json.loads(
        (PROJECT / "data/buildings/modern/districts.json").read_bytes()
    )
    centres = {row["id"]: row["center"] for row in districts}
    index, frames, sites = [], [], {}
    for key in SITES:
        lat, lon = centres[key]
        rows = {
            r["id"]: r
            for r in _rows("infrastructure", _bounds(lat, lon))
            if r["class"] == "pier"
        }
        piers = {k: sh.from_wkb(r["geometry"]) for k, r in rows.items()}
        # The widened ferry channel erases both sides of the headland
        # as far as the Kivukoni fish market. Include the whole approach.
        reach_m = 550 if key == "dar-es-salaam" else 220
        records, sites[key] = _district(
            piers, lat, _footprints, partial(_shore, lat, lon, reach_m)
        )
        sites[key]["shore_reach_m"] = reach_m
        sites[key]["osm_records"] = {
            k: source["record_id"]
            for k in sorted(rows)
            for source in rows[k]["sources"]
            if source["dataset"] == "OpenStreetMap"
        }
        frames.append(_write_pack(records, assets, index))
    audit = {"overture": RELEASE, "margin_m": MARGIN_M, "sites": sites}
    data.mkdir(parents=True, exist_ok=True)
    assets.mkdir(parents=True, exist_ok=True)
    _write_bundle(assets, 0, frames)
    for stem, value in [("index", index), ("audit", audit)]:
        (data / f"{stem}.json").write_text(json.dumps(value, indent=2) + "\n")


if __name__ == "__main__":
    configure(None)
    bake()
