# /// script
# requires-python = ">=3.12"
# dependencies = ["osmium==4.4.0", "shapely==2.2.0", "numpy", "zstandard==0.25.0", "requests", "fsspec", "aiohttp", "pyarrow", "rasterio"]
# ///
"""Bake the five 2026 waterfront pilots as a separate Overture pier survey."""

import json
import math
from functools import cache

import requests
import shapely as sh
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


def _piers(lat, lon):
    dy = MARGIN_M / 111195
    dx = dy / math.cos(math.radians(lat))
    w, s, e, n = lon - dx, lat - dy, lon + dx, lat + dy
    catalog = _get(
        f"https://stac.overturemaps.org/{RELEASE}/base/infrastructure/collection.json"
    )
    urls = [link["href"] for link in catalog["links"] if link["rel"] == "item"]
    files = []
    for bounds, url in zip(catalog["extent"]["spatial"]["bbox"][1:], urls, strict=True):
        left, bottom, right, top = bounds
        if left < e and right > w and bottom < n and top > s:
            item = _get(url)
            if item["bbox"] != bounds:
                raise ValueError("STAC extent mismatch")
            files.append(item["assets"]["aws"]["href"].split(".com/")[1])
    rows = fetch(
        "base",
        "infrastructure",
        (w, s, e, n),
        ["id", "class", "subtype", "geometry"],
        sorted(files),
    )
    return {r["id"]: sh.from_wkb(r["geometry"]) for r in rows if r["class"] == "pier"}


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


def _district(piers, lat, footprints):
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
    records = []
    for form, geom, height in [(15, p, 0) for p in parts] + [
        (0, g, h) for _, g, h in roofs
    ]:
        record = _record(mapping(geom))
        if not record:
            raise ValueError(f"degenerate pier geometry at {geom.bounds}")
        records.append(
            [len(records), YEAR, YEAR + 1, *record, height, 0, form, 0, 0, 0, 0]
        )
    return records, {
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
        records, sites[key] = _district(_piers(lat, lon), lat, _footprints)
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
