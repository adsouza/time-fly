"""Oriented, dated building proxies for skylines without a single regular street grid."""

import json
import math
from collections import Counter
from functools import cache
from pathlib import Path


import numpy as np
import rasterio
from rasterio.windows import Window
import requests
import shapely
from shapely.geometry import shape

from bake_skylines import DEFAULT_HEIGHT_M, FLOORS_M, RELEASE, Frame, fetch
from timefly_bake.log import traced

CITY_BUILDINGS = "https://data.cityofchicago.org/resource/syp8-uezg.json"


def _get_json(url, **params):
    response = requests.get(url, params=params, timeout=90)
    response.raise_for_status()
    return response.json()


@cache
def _stac(url):
    # Many windows share the same release, collection and Parquet objects.
    return _get_json(url)


def _footprints(bbox, kind="building"):
    collection = _stac(f"https://stac.overturemaps.org/{RELEASE}/buildings/{kind}/collection.json")
    links = [link["href"] for link in collection["links"] if link["rel"] == "item"]
    w, s, e, n = bbox
    files = []
    # A single-file layer (e.g. building_part) has no separate summary extent.
    boxes = collection["extent"]["spatial"]["bbox"]
    for bounds, link in zip(boxes[1:] if len(boxes) > 1 else boxes, links, strict=True):
        a, b, c, d = bounds
        if a < e and b < n and c > w and d > s:
            item = _stac(link)
            if item["bbox"] != bounds:
                raise ValueError(f"STAC extent mismatch for {link}")
            files.append(item["assets"]["aws"]["href"].split(".com/")[1])
    fields = ["id", "geometry", "height", "num_floors"]
    if kind == "building_part":
        fields.extend(["building_id", "min_height", "min_floor"])
    rows = fetch("buildings", kind, bbox, fields, files) if files else []
    for row in rows:
        row["geometry"] = row["geometry"].hex()
    return rows


def _municipal(bbox):
    w, s, e, n = bbox
    polygon = f"POLYGON (({w} {s},{e} {s},{e} {n},{w} {n},{w} {s}))"
    rows = _get_json(CITY_BUILDINGS, **{"$where": f"intersects(the_geom,'{polygon}')",
                    "$limit": 50000, "$order": "bldg_id",
                    "$select": "bldg_id,the_geom,year_built,stories,no_stories,bldg_name1,bldg_end_d,demolished"})
    if len(rows) == 50000:
        raise ValueError("municipal extract truncated")
    return rows


def _cached(cache, name, load):
    if cache is None:
        return load()
    path = Path(cache) / name
    if not path.exists():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(load()))
    return json.loads(path.read_text())


def _height_grid(bbox):
    """Read only the pilot window of JRC's 2018 mean net building height (metres)."""
    url = ("https://jrc-ghsl.s3.amazonaws.com/ghs-built-h-anbh/r2023a/4326/3asec/2018/"
           "GHS_BUILT_H_ANBH_E2018_GLOBE_R2023A_4326_3ss_V1_0.tif")
    w, s, e, n = bbox
    with rasterio.Env(GDAL_DISABLE_READDIR_ON_OPEN="EMPTY_DIR"), rasterio.open(url) as ds:
        top, left = ds.index(w, n)
        bottom, right = ds.index(e, s)
        window = Window(left, top, right-left+1, bottom-top+1)
        return dict(transform=list(ds.window_transform(window))[:6], cells=ds.read(1, window=window).tolist())


def _city_match(geom, index, records):
    # Require a majority of BOTH footprints. Touching the historical building's block
    # alone is insufficient evidence for transferring a construction date.
    best, record = 0.55, {}
    for i in index.query(geom):
        other = index.geometries[i]
        share = geom.intersection(other).area / max(geom.area, other.area)
        if share > best:
            best, record = share, records[i]
    return record


# A documented tower's facing as the game's code (skyline.rs `Facing`): a recorded pale stone or
# brick for a tower from before glass curtain walls; unrecorded towers leave the column off.
FACINGS = {"brick": 1, "stone": 2}


def _boxes(frame, entries):
    rows = []
    for r in entries:
        x, y = frame.uv(np.array([r["latlon"][::-1]]))[0]
        row = [round(x), round(y), *r["half_m"], r["yaw_deg"], r["height_m"],
               r["from_year"], r["until_year"]]
        if "facing" in r:
            row.append(FACINGS[r["facing"]])
        rows.append(row)
    return rows


@traced
def bake_dated(plan):
    """A city's documented towers alone, each an oriented box with its own years.

    There is no complete observation behind it, so the bake has no survey year: the
    city's own fabric stays everywhere but on the towers' footprints."""
    frame = Frame(*plan["origin"], 0)
    rows = _boxes(frame, plan["dated"])
    reach = [max(r[2], r[3]) for r in rows]
    bounds = [[min(r[0] - d for r, d in zip(rows, reach)), min(r[1] - d for r, d in zip(rows, reach)),
               max(r[0] + d for r, d in zip(rows, reach)), max(r[1] + d for r, d in zip(rows, reach))]]
    return dict(id=plan["id"], origin=plan["origin"], bounds=bounds,
                sources={"documented": len(rows)}, buildings=sorted(rows))


@traced
def bake_survey(plan, cache):
    if "dated" in plan:
        return bake_dated(plan)
    bbox = plan["bbox"]
    key = f"{plan['id']}-{'_'.join(map(str, bbox))}"
    raw = _cached(cache, f"{key}-{RELEASE}.json", lambda: _footprints(bbox))
    city = []
    if plan.get("municipal"):
        city = _cached(cache, f"{key}-municipal.json", lambda: _municipal(bbox))
    index = shapely.STRtree([shapely.make_valid(shape(r["the_geom"])) for r in city])
    frame = Frame(*plan["origin"], 0)
    controls = {r["id"]: r for r in plan["towers"]}
    areas = {name: shapely.box(*bounds) for name, bounds in plan["areas"].items()}
    grid = _cached(cache, f"{key}-ghsl-h-r2023a.json", lambda: _height_grid(bbox))
    pixel_at = ~rasterio.Affine(*grid["transform"])
    counts = {area: Counter() for area in areas}
    rows = []
    for row in sorted(raw, key=lambda r: r["id"]):
        geom = shapely.make_valid(shapely.from_wkb(bytes.fromhex(row["geometry"])))
        if geom.geom_type == "MultiPolygon":
            geom = max(geom.geoms, key=lambda g: g.area)
        if geom.geom_type != "Polygon":
            continue
        area = next((a for a, region in areas.items() if region.covers(geom.centroid)), None)
        if area is None:
            continue
        g = shapely.transform(geom, frame.uv)
        if g.area < 36:
            continue
        rect = g.minimum_rotated_rectangle
        edges = np.diff(np.array(rect.exterior.coords)[:3], axis=0)
        half = np.linalg.norm(edges, axis=1) * (0.5 * math.sqrt(g.area / rect.area))
        centre = g.centroid if g.covers(g.centroid) else g.representative_point()
        x, y = round(centre.x), round(centre.y)
        yaw = round(math.degrees(math.atan2(edges[0, 1], edges[0, 0]))) % 180
        match = _city_match(geom, index, city) if city else {}
        year = int(match.get("year_built") or 0)
        if not 1800 <= year <= int(RELEASE[:4]):
            year = int(RELEASE[:4])
        floors = row["num_floors"] or float(match.get("stories") or 0)
        h, source = row["height"], "reported"
        if not h or h <= 0:
            h, source = (floors * FLOORS_M, "floors") if floors > 0 else (None, "default")
        if row["id"] in controls:
            tower = controls.pop(row["id"])
            year, h, source = tower["from_year"], tower["height_m"], "documented"
            half = tower.get("half_m", half)
        if h is None:
            col, line = pixel_at * (geom.centroid.x, geom.centroid.y)
            block_height = grid["cells"][math.floor(line)][math.floor(col)]
            # One height is used throughout a building's occupation. An undated modern
            # observation can use the 2018 raster; an older occupation cannot inherit it.
            if year >= 2018 and block_height > 0:
                h, source = block_height, "ghsl_2018"
            else:
                h = DEFAULT_HEIGHT_M
        counts[area][source] += 1
        rows.append([x, y, *[max(1, round(v)) for v in half], yaw, max(1, round(h)), year, 0])
    if controls:
        raise ValueError(f"Missing tower footprints: {list(controls)}")
    rows.extend(_boxes(frame, plan.get("retired", [])))
    bounds = []
    for region in areas.values():
        xy = frame.uv(np.array(region.exterior.coords))
        bounds.append([*np.floor(xy.min(axis=0)).astype(int).tolist(),
                       *np.ceil(xy.max(axis=0)).astype(int).tolist()])
    return dict(id=plan["id"], origin=plan["origin"], survey_year=int(RELEASE[:4]),
                bounds=bounds, sources=counts, buildings=sorted(rows))
