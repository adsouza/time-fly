# /// script
# requires-python = ">=3.12"
# dependencies = ["osmium==4.4.0", "shapely==2.2.0", "numpy", "zstandard==0.25.0", "requests", "fsspec", "aiohttp", "pyarrow", "rasterio"]
# ///
"""Bake mapped waterfronts in the present-day metro survey."""

import argparse
import gzip
import hashlib
import json
import math
from concurrent.futures import ThreadPoolExecutor
from functools import cache, partial
from pathlib import Path

import requests
import shapely as sh
from bake_metro_buildings import MARGIN_M as APPROACH_M
from bake_metro_buildings import cached, read, windows
from bake_ohm_buildings import PROJECT, _record, _write_bundle, _write_pack
from bake_ohm_industry import _geometry
from bake_skylines import RELEASE, fetch
from shapely import affinity
from shapely.geometry import mapping
from timefly_bake.log import configure, traced

PILOTS = ("doha-west-bay", "san-diego", "dar-es-salaam", "auckland", "kuwait-city")
# Port neighbourhoods beyond the central city approaches.
PORTS = {
    "venice": (45.435, 12.338),
    "tokyo-bay": (35.636, 139.77),
    "los-angeles-harbour": (33.736, -118.268),
    "dubai-creek": (25.264, 55.3),
    "long-beach": (33.758, -118.196),
    "callao": (-12.055, -77.147),
}
# Points on mapped waterfront streets (longitude, latitude). Select only the
# connected dry polygon, including narrow quays the terrain grid cannot resolve.
# Ilha das Cobras and the causeway to Ilha Fiscal, opposite Praça XV.
ISLAND_STREETS = {
    "rio-de-janeiro-1": (
        (-43.1725627, -22.8982070),  # Southern quay on Ilha das Cobras
        (-43.1664455, -22.8971224),  # Ilha Fiscal at the far end of the causeway
    )
}
# Mapped bridge spans in the 2026 road survey (longitude, latitude).
# Their bank crossings select dry approaches just like pier entrances.
# Never add these lines to the deck mesh or the building support mask.
BRIDGE_BANK_REACH_M = 800
BRIDGE_SPANS = {
    "tokyo-1": (
        ((139.7910261, 35.6828689), (139.7927642, 35.6819583)),  # 1572386632
        ((139.7907364, 35.6868514), (139.7929198, 35.6878840)),  # 547864352
        ((139.7929573, 35.6878274), (139.7907794, 35.6867948)),  # 1572927972
    )
}
LAND_CLASSES = {"land", "island", "islet"}
FRAMES_PER_PACK = 32
YEAR = int(RELEASE[:4])
PORT_MARGIN_M = 1700
DISTRICT_BUFFER_M = 200  # Include approaches just beyond the surveyed buildings.


@cache
def _get(url):
    response = requests.get(url, timeout=60)
    response.raise_for_status()
    return response.json()


def _bounds(lat, lon, margin_m=PORT_MARGIN_M):
    dy = margin_m / 111195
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


def _shore_parts(decks, land, lat, lon, reach_m=220, bridge_spans=()):
    """Low surfaces behind mapped pier and bridge entrances, clipped to actual dry land."""
    sx = 111320 * math.cos(math.radians(lat))
    sy = 110574

    def local(g):
        return affinity.scale(g, sx, sy, origin=(lon, lat))

    coast = local(land)
    # A free-standing pontoon gives no evidence for a land connection.
    entrances = local(decks).intersection(coast.boundary)
    near = entrances.buffer(reach_m, quad_segs=6)
    if bridge_spans:
        # Follow the bank around the bends beyond both crossings.
        for span in bridge_spans:
            banks = local(sh.LineString(span)).intersection(coast.boundary)
            if len(sh.get_parts(banks)) != 2:
                raise ValueError(f"expected two mapped banks at {span}")
            entrances = entrances.union(banks)
            near = near.union(banks.buffer(BRIDGE_BANK_REACH_M, quad_segs=6))
    if entrances.is_empty:
        return
    # Preserve the shore all the way around a point. The inland edge is
    # buried by terrain where the coarser mesh already stands above water.
    for part in sh.get_parts(coast.intersection(near)):
        if part.area < 12 or part.distance(entrances) > 0.01:
            continue
        geographic = affinity.scale(part, 1 / sx, 1 / sy, origin=(lon, lat))
        yield from _shore_chunks(geographic, sx, sy)


def _shore(lat, lon, reach_m, features, decks, *, island_streets=(), bridge_spans=()):
    # Overture land is cut at the coast. Remove mapped basins and inland
    # water too, before any smoothing or widening for the terrain grid.
    # Longitude degrees get shorter poleward.
    pad = max(0.004, reach_m / (100000 * math.cos(math.radians(lat))))
    frame = decks.envelope.buffer(pad).envelope

    def shapes(kind, select):
        result = {}
        for row in features[kind]:
            if select(row):
                g = sh.from_wkb(row["geometry"])
                if g.geom_type in ("Polygon", "MultiPolygon") and g.intersects(frame):
                    result[row["id"]] = sh.make_valid(g).intersection(frame)
        return result

    land = shapes(
        "land", lambda r: r["subtype"] == "land" and r["class"] in LAND_CLASSES
    )
    # The coastal mask does not have to cut out Lake Michigan or Lake
    # Ontario. A local land overlay does, including smaller inland basins.
    # Named bays can span mapped land (e.g. Manama). Use the actual
    # coastline and water polygons to trace their banks.
    water = shapes(
        "water",
        lambda r: r["subtype"]
        in {"ocean", "river", "water", "lake", "pond", "reservoir", "stream", "canal"},
    )
    coast = sh.difference(
        sh.union_all([land[k] for k in sorted(land)]),
        sh.union_all([water[k] for k in sorted(water)]),
        grid_size=1e-7,
    )
    pieces = []
    for island_street in island_streets:
        # This island has no pier entrance. Never buffer a road into water or
        # accept a mainland polygon clipped by the survey window.
        point = sh.Point(island_street)
        island = next((g for g in sh.get_parts(coast) if g.contains(point)), None)
        if island is None or not frame.buffer(-1e-6).contains(island):
            raise ValueError(f"missing or clipped waterfront island at {island_street}")
        pieces.extend(
            _shore_chunks(island, 111320 * math.cos(math.radians(lat)), 110574)
        )
        if island.intersects(decks):
            coast = coast.difference(island)
    pieces.extend(_shore_parts(decks, coast, lat, lon, reach_m, bridge_spans))
    pieces.sort(key=lambda p: p.bounds)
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
        if geom.is_empty or not geom.is_valid:
            raise ValueError(f"invalid pier {key}")
        if geom.geom_type in ("Polygon", "MultiPolygon"):
            polygons[key] = geom
        elif geom.geom_type in ("LineString", "MultiLineString"):
            lines[key] = sh.union_all(
                [_geometry(g, "pier", {}) for g in sh.get_parts(geom)]
            )
        else:
            raise ValueError(f"unsupported geometry for {key}")
    surveyed = sh.union_all(list(polygons.values()))
    # Buffer lines for drawing only. A line-only marina needs no building query.
    decks = sh.union_all([*polygons.values(), *lines.values()], grid_size=1e-7)
    parts = sorted(sh.get_parts(decks), key=lambda p: p.bounds)
    roofs = (
        list(_supported(footprints(surveyed.bounds), surveyed, lat)) if polygons else []
    )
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
    # A terminal samples exactly the same water as its supporting deck.
    # group is a frame-local row index, after the optional roof/style fields.
    for row, (_, shape, _) in zip(
        records[len(parts) + len(shores) :], roofs, strict=True
    ):
        deck = next(
            i
            for i, part in enumerate(parts)
            if part.covers(shape.representative_point())
        )
        row.extend([0, 0, 0, deck])
    return records, {
        **extra,
        "shore_polygons": len(shores),
        "polygon_ids": list(polygons),
        "centreline_ids": list(lines),
        "deck_polygons": len(parts),
        "building_ids": [key for key, _, _ in roofs],
    }


def _windows():
    # Preserve pilot ownership. Flights can have three disjoint windows.
    regions = {}
    for name, centre, boxes in windows(include_models=False):
        key = name.removeprefix("district-")
        point = centre["target"]
        if name.startswith("district-"):
            boxes = [_bounds(*point, centre["half_width_m"] + DISTRICT_BUFFER_M)]
        regions[key] = (point, boxes)
    for key, point in PORTS.items():
        regions[key] = (point, [_bounds(*point)])
    return {
        key: regions[key] for key in [*PILOTS, *sorted(regions.keys() - set(PILOTS))]
    }


def _infrastructure(boxes):
    mask = sh.union_all([sh.box(*box) for box in boxes])
    result = []
    for row in _rows("infrastructure", mask.bounds):
        if row["class"] == "pier":
            g = sh.from_wkb(row["geometry"])
            if mask.intersects(g):
                result.append(dict(row, geometry=g.wkb_hex))
    return result


def _inputs(folder, boxes):
    """Cache only the local geometries needed to regenerate a survey."""
    from bake_skyline_surveys import _footprints

    folder.mkdir(parents=True, exist_ok=True)
    cached(folder / "piers.zst", lambda: _infrastructure(boxes))
    shapes = [sh.from_wkb(r["geometry"]) for r in read(folder / "piers.zst")]
    shapes = [
        g
        for g in shapes
        if not g.is_empty
        and g.geom_type in {"Polygon", "MultiPolygon", "LineString", "MultiLineString"}
    ]
    if not shapes:
        return
    west, south, east, north = sh.GeometryCollection(shapes).bounds
    pad = 0.007 / max(0.15, math.cos(math.radians(max(abs(north), abs(south)))))
    frame = sh.box(west - pad, south - 0.007, east + pad, north + 0.007)

    def features(kind):
        for row in _rows(kind, frame.bounds):
            if kind == "land" and row["class"] not in LAND_CLASSES:
                continue
            g = sh.from_wkb(row["geometry"])
            if g.geom_type in ("Polygon", "MultiPolygon") and g.intersects(frame):
                yield dict(row, geometry=sh.make_valid(g).intersection(frame).wkb_hex)

    def roofs():
        areas = [sh.make_valid(g) for g in shapes if "Polygon" in g.geom_type]
        if not areas:
            return []
        survey = sh.union_all(areas)
        sh.prepare(survey)
        return [
            r
            for r in _footprints(survey.bounds)
            if survey.covers(sh.from_wkb(r["geometry"]))
        ]

    for kind in ("water", "land"):
        cached(folder / f"{kind}.zst", lambda kind=kind: list(features(kind)))
    cached(folder / "buildings.zst", roofs)


def _survey(folder, key, point, seen):
    rows = {}
    skipped = []
    for r in read(folder / "piers.zst"):
        if r["id"] in seen:
            continue
        g = sh.from_wkb(r["geometry"])
        if g.geom_type in ("Point", "MultiPoint"):
            skipped.append(r["id"])
            continue
        rows[r["id"]] = r
    if not rows:
        return [], {}, sorted(skipped)
    seen.update(rows)
    lat, lon = point
    piers = {k: sh.from_wkb(r["geometry"]) for k, r in rows.items()}
    # Include the Kivukoni market streets behind the widened ferry channel.
    reach = 550 if key == "dar-es-salaam" else 220
    features = {k: read(folder / f"{k}.zst") for k in ("land", "water")}
    records, stats = _district(
        piers,
        lat,
        lambda _: read(folder / "buildings.zst"),
        partial(
            _shore,
            lat,
            lon,
            reach,
            features,
            bridge_spans=BRIDGE_SPANS.get(key, ()),
            island_streets=ISLAND_STREETS.get(key, ()),
        ),
    )
    stats["shore_reach_m"] = reach
    osm = {
        k: source["record_id"]
        for k in sorted(rows)
        for source in rows[k]["sources"]
        if source["dataset"] == "OpenStreetMap"
    }
    # Keep one copy of each Overture ID beside the versioned source.
    for field in ("polygon_ids", "centreline_ids"):
        stats[field] = {k: osm[k] for k in stats[field]}
    return records, stats, sorted(skipped)


def _folder(cache_dir, key, boxes):
    digest = hashlib.sha256(json.dumps([RELEASE, boxes]).encode()).hexdigest()[:16]
    return cache_dir / f"{key}-{digest}"


@traced
def bake(cache_dir):
    data = PROJECT / "data/industry/modern"
    assets = PROJECT / "crates/timefly/assets/modern-piers"
    regions = _windows()
    folders = {k: _folder(cache_dir, k, boxes) for k, (_, boxes) in regions.items()}
    with ThreadPoolExecutor(3) as pool:
        list(pool.map(lambda k: _inputs(folders[k], regions[k][1]), regions))

    index, frames, sites, skipped, empty = [], [], {}, {}, []
    seen = set()
    for key, (point, _) in regions.items():
        records, stats, points = _survey(folders[key], key, point, seen)
        if points:
            skipped[key] = points
        if not records:
            empty.append(key)
            continue
        sites[key] = stats
        frames.append(_write_pack(records, assets, index))
    # Only the index loads at startup. Keep the per-feature provenance
    # separately downloadable, as with the road and waterway surveys.
    data.mkdir(parents=True, exist_ok=True)
    summary = {}
    with (
        (data / "sources.jsonl.gz").open("wb") as raw,
        gzip.GzipFile(filename="", fileobj=raw, mode="wb", mtime=0) as ledger,
    ):
        for key, stats in sites.items():
            sources = {k: v for k, v in stats.items() if k.endswith("_ids")}
            line = json.dumps({"site": key, **sources}, separators=(",", ":"))
            ledger.write((line + "\n").encode())
            summary[key] = {
                "areas": len(stats["polygon_ids"]),
                "centrelines": len(stats["centreline_ids"]),
                "buildings": len(stats["building_ids"]),
                "deck_polygons": stats["deck_polygons"],
                "shore_polygons": stats["shore_polygons"],
                "shore_reach_m": stats["shore_reach_m"],
            }
            if key in BRIDGE_SPANS:
                summary[key]["bridge_bank_reach_m"] = BRIDGE_BANK_REACH_M
    audit = {
        "overture": RELEASE,
        "approach_margin_m": APPROACH_M,
        "district_buffer_m": DISTRICT_BUFFER_M,
        "port_margin_m": PORT_MARGIN_M,
        "sites": summary,
        "without_unique_geometry": empty,
        "unshaped_points": skipped,
    }
    assets.mkdir(parents=True, exist_ok=True)
    for i in range(0, len(frames), FRAMES_PER_PACK):
        _write_bundle(assets, i // FRAMES_PER_PACK, frames[i : i + FRAMES_PER_PACK])
    for stale in assets.glob("*.ohb"):
        if stale.stem.isdigit() and int(stale.stem) * FRAMES_PER_PACK >= len(frames):
            stale.unlink()
    for stem, value in [("index", index), ("audit", audit)]:
        (data / f"{stem}.json").write_text(json.dumps(value, indent=2) + "\n")


if __name__ == "__main__":
    configure(None)
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cache_dir", type=Path)
    bake(parser.parse_args().cache_dir)
