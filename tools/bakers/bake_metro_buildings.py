# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy","shapely==2.2.0","pyarrow","fsspec","aiohttp","requests","rasterio","s2sphere==0.2.5","zstandard==0.25.0","pyproj","pyogrio","DracoPy"]
# ///
"""Streamable present-day building surveys for the metro flight fixture."""

import argparse
from collections import Counter, defaultdict
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import math
from pathlib import Path
import struct
import tempfile
import time

import numpy as np
import shapely
import zstandard
from shapely.affinity import rotate

import bake_survey_windows
import heights_3dbag
import heights_cnbh
import heights_ign
import heights_plateau
import metro_wings
import open_buildings
from bake_skylines import DEFAULT_HEIGHT_M, FLOORS_M, RELEASE
from timefly_bake.log import traced


ROOT = Path(__file__).resolve().parents[2]
FIXTURES = ROOT / "docs/testing/metros"
MARGIN_M = 2500
# The least height (m) at which Google's map counts as having seen a building. It misses many small
# houses, and those with a recorded height are nearly all of one storey. A larger footprint (m²)
# that it misses is usually a newer building, whose height it cannot tell.
SEEN_M = 2.0
SMALL_M2 = 250.0
# A small building of unknown height in a window that asks for `sheds`: one storey.
SHED_M = 4.0
# The map blurs a tower over its low neighbours, which would stand as needles: an estimate is at
# most this many times the footprint's narrow side, and fewer for one narrower than `NARROW_M`.
# Recorded heights have no such limit.
SLENDER = 4.0
NARROW_M = 8.0
NARROW_SLENDER = 3.0
# The skyline survey's smallest footprint (m²).
LEAST_M2 = 36.0
PART = 0x8000
METRES = math.pi * 6371000 / 180
# The last heritage group whose packs come before the Arctic cities' and the escalator towns'.
LATER_TOWNS_AFTER = "heritage-43b-mines.json"
# The last heritage group whose packs come before the second list of metro downtowns.
SECOND_DOWNTOWNS_AFTER = "heritage-44-pools.json"
# The last heritage group whose packs come before Jersey City's.
JERSEY_CITY_AFTER = "heritage-9zk-tazunu.json"


@traced
def windows(*, include_models=True):
    metros = json.loads((FIXTURES / "approaches.json").read_bytes())
    metros.append(
        json.loads((FIXTURES / "atlas/historical/london-approach.json").read_bytes())
    )
    for metro in metros:
        for i, centre in enumerate(metro["centres"], 1):
            boxes = []
            for probe in ("target", "core", "eye"):
                lat, lon = centre[probe]
                dy = MARGIN_M / METRES
                dx = dy / math.cos(math.radians(abs(lat) + dy))
                boxes.append((lon - dx, lat - dy, lon + dx, lat + dy))
            yield f"{metro['id']}-{i}", centre, boxes

    # Existing approaches always own the overlap, even when a new centre
    # lies close to an older window (La Défense and central Paris).
    tables = ROOT / "data/buildings/modern"
    files = [("districts.json", "district-")]
    heritage = sorted(p.name for p in tables.glob("heritage-*.json"))
    if include_models:
        files.extend(
            [
                ("models.json", "model-"),
                ("model-edges.json", "model-"),
                ("travel.json", "travel-"),
                ("natural.json", "natural-"),
                ("neighbourhoods.json", "neighbourhood-"),
                ("city-gaps.json", "gap-"),
                ("historic-cities.json", "historic-"),
                # Model surveys added after the packs above: last, so their numbers hold.
                ("model-additions.json", "model-"),
                ("rock-art.json", "model-"),
                ("rock-art-2.json", "model-"),
                ("rock-art-3.json", "model-"),
                ("rock-art-4.json", "model-"),
                ("waterloo.json", "model-"),
                ("pisa.json", "model-"),
                ("mines.json", "model-"),
                ("sedlec.json", "model-"),
                ("mines-2.json", "model-"),
                ("yogini.json", "model-"),
                *((name, "model-") for name in heritage if name <= LATER_TOWNS_AFTER),
                ("arctic.json", "arctic-"),
                ("escalator-towns.json", "gap-"),
                ("metro-downtowns.json", "downtown-"),
                *(
                    (name, "model-")
                    for name in heritage
                    if LATER_TOWNS_AFTER < name <= SECOND_DOWNTOWNS_AFTER
                ),
                ("metro-downtowns-2.json", "downtown-"),
                *(
                    (name, "model-")
                    for name in heritage
                    if SECOND_DOWNTOWNS_AFTER < name <= JERSEY_CITY_AFTER
                ),
                ("jersey-city.json", "gap-"),
                *((name, "model-") for name in heritage if name > JERSEY_CITY_AFTER),
            ]
        )
    for filename, prefix in files:
        for district in json.loads((tables / filename).read_bytes()):
            lat, lon = district["center"]
            dy = district["half_width_m"] / METRES
            dx = dy / math.cos(math.radians(lat))
            yield (
                prefix + district["id"],
                dict(
                    target=district["center"],
                    half_width_m=district["half_width_m"],
                    bare=district.get("bare", False),
                    sheds=district.get("sheds", False),
                ),
                [(lon - dx, lat - dy, lon + dx, lat + dy)],
            )


@traced
def cached(path, load):
    if path.exists():
        return
    for attempt in range(4):
        try:
            data = load()
            break
        except Exception:
            if attempt == 3:
                raise
            time.sleep(2**attempt)
    tmp = path.with_suffix(".tmp")
    tmp.write_bytes(
        zstandard.ZstdCompressor(level=3).compress(json.dumps(data).encode())
    )
    tmp.replace(path)


@traced
def location(cache, window):
    key, _, boxes = window
    west, south, east, north = zip(*boxes)
    bbox = [min(west), min(south), max(east), max(north)]
    version = hashlib.sha256(
        json.dumps([RELEASE, bbox, "ghsl-h-r2023a"]).encode()
    ).hexdigest()[:16]
    return cache / f"{key}-{version}", bbox


@traced
def estimated(folder):
    """Where a window's estimates are kept. Named by the rules that make them as well, so a changed
    rule estimates again."""
    rules = [SEEN_M, SMALL_M2, SLENDER, NARROW_M, NARROW_SLENDER, FLOORS_M, LEAST_M2]
    rules = hashlib.sha256(json.dumps(rules).encode()).hexdigest()[:8]
    return folder / f"open-buildings-{open_buildings.YEAR}-{rules}.zst"


NATIONAL_PROVIDERS = (heights_plateau, heights_3dbag, heights_ign, heights_cnbh)
NATIONAL_SOURCES = tuple(p.SOURCE for p in NATIONAL_PROVIDERS)
VECTOR_SOURCES = {heights_plateau.SOURCE, heights_3dbag.SOURCE, heights_ign.SOURCE}
VECTOR_MIN_M = 2.5
VECTOR_SLIVER_AREA_M2 = 80.0
VECTOR_SLIVER_RATIO = 8.0


@traced
def national_estimated(folder, providers=NATIONAL_PROVIDERS):
    """Where a window's national/regional height estimates are kept."""
    rules = [
        [p.SOURCE for p in providers],
        VECTOR_MIN_M,
        VECTOR_SLIVER_AREA_M2,
        VECTOR_SLIVER_RATIO,
        SEEN_M,
        SMALL_M2,
        SLENDER,
        NARROW_M,
        NARROW_SLENDER,
        FLOORS_M,
        LEAST_M2,
    ]
    digest = hashlib.sha256(json.dumps(rules).encode()).hexdigest()[:8]
    return folder / f"national-heights-{digest}.zst"


@traced
def inputs(cache, window, *, providers=NATIONAL_PROVIDERS, include_open_buildings=True):
    from bake_skyline_surveys import _footprints, _height_grid

    folder, bbox = location(cache, window)
    folder.mkdir(exist_ok=True, parents=True)
    cached(folder / "buildings.zst", lambda: _footprints(bbox))
    cached(folder / "heights.zst", lambda: _height_grid(bbox))
    cached(folder / "parts.zst", lambda: _footprints(bbox, "building_part"))
    if include_open_buildings:
        # Read last: it needs the footprints.
        cached(
            estimated(folder),
            lambda: estimates(cache, bbox, read(folder / "buildings.zst")),
        )
    if providers:
        cached(
            national_estimated(folder, providers),
            lambda: national_estimates(
                cache, bbox, read(folder / "buildings.zst"), providers=providers
            ),
        )
    return folder


@traced
def national_estimates(cache, bbox, raw, *, providers=NATIONAL_PROVIDERS):
    """Heights from open national/regional datasets for footprints with none recorded, by ID."""
    active = [p for p in providers if p.covers(bbox)]
    if not active:
        return {}
    rows = {
        row["id"]: row
        for row in raw
        if not any(
            0 < h <= 900
            for h in (row["height"] or 0, (row["num_floors"] or 0) * FLOORS_M)
        )
    }
    if not rows:
        return {}
    keys = np.array(list(rows))
    shapes = _outlines(rows.values())
    origin = np.array([(bbox[0] + bbox[2]) / 2, (bbox[1] + bbox[3]) / 2])
    scale = METRES * np.array([math.cos(math.radians(origin[1])), 1.0])
    drawn = (shapely.get_type_id(shapes) == 3) & (
        shapely.area(shapes) * scale.prod() >= LEAST_M2
    )
    if not drawn.any():
        return {}
    keys, shapes = keys[drawn], shapes[drawn]
    lat = shapely.get_y(shapely.centroid(shapes))
    area = shapely.area(shapes) * METRES**2 * np.cos(np.radians(lat))
    narrow = _rectangles(shapes, np.zeros(len(shapes)), origin, scale)["b"] * 0.2
    assigned_source = np.full(len(keys), "", dtype=object)
    assigned_height = np.full(len(keys), np.nan, dtype=np.float64)
    for provider in active:
        need = np.flatnonzero(~np.isfinite(assigned_height))
        if not len(need):
            break
        vals = np.asarray(provider.survey(cache, bbox, shapes[need]), dtype=np.float64)
        ok = np.isfinite(vals) & (vals > 0.5) & (vals <= 900.0)
        if not ok.any():
            continue
        if provider.SOURCE in VECTOR_SOURCES:
            # Guard against narrow annexes inheriting a neighbouring tower's height.
            sliver = (area[need] < VECTOR_SLIVER_AREA_M2) & (
                vals > VECTOR_SLIVER_RATIO * np.maximum(narrow[need], 0.5)
            )
            ok &= ~sliver
            clamped = np.fmax(vals, VECTOR_MIN_M)
        else:
            ok &= (vals >= SEEN_M) | (area[need] < SMALL_M2)
            tallest = np.where(narrow[need] < NARROW_M, NARROW_SLENDER, SLENDER) * narrow[need]
            clamped = np.fmax(np.minimum(vals, tallest), FLOORS_M)
        if ok.any():
            hit = need[ok]
            assigned_source[hit] = provider.SOURCE
            assigned_height[hit] = clamped[ok]
    kept = np.flatnonzero(np.isfinite(assigned_height))
    return {
        str(keys[i]): [str(assigned_source[i]), round(float(assigned_height[i]), 1)]
        for i in kept.tolist()
    }


@traced
def estimates(cache, bbox, raw):
    """Heights from Google's map for the footprints with none recorded, by Overture ID."""
    rows = {
        row["id"]: row
        for row in raw
        if not any(0 < h <= 900 for h in (row["height"] or 0, (row["num_floors"] or 0) * FLOORS_M))
    }
    if not rows:
        return {}
    keys = np.array(list(rows))
    shapes = _outlines(rows.values())
    origin = np.array([(bbox[0] + bbox[2]) / 2, (bbox[1] + bbox[3]) / 2])
    scale = METRES * np.array([math.cos(math.radians(origin[1])), 1.0])
    drawn = (shapely.get_type_id(shapes) == 3) & (shapely.area(shapes) * scale.prod() >= LEAST_M2)
    if not drawn.any():
        return {}
    keys, shapes = keys[drawn], shapes[drawn]
    plain, height, _ = open_buildings.survey(cache, bbox, shapes)
    lat = shapely.get_y(shapely.centroid(shapes))
    area = shapely.area(shapes) * METRES**2 * np.cos(np.radians(lat))
    narrow = _rectangles(shapes, np.zeros(len(shapes)), origin, scale)["b"] * 0.2
    # `plain` is NaN off the map. `height` is also NaN where the map gives no chance of a building.
    known = np.isfinite(plain) & ((height >= SEEN_M) | (area < SMALL_M2))
    tallest = np.where(narrow < NARROW_M, NARROW_SLENDER, SLENDER) * narrow
    height = np.fmax(np.minimum(height, tallest), FLOORS_M)
    return {
        str(k): round(float(h), 1) for k, h in zip(keys[known], height[known])
    }


# Named models in the CN Tower group have their own dated reservations.
NAMED = {"85d3f0d4-b629-41ae-b0b4-dee28937732c", "f8848705-3eb8-47b3-b30e-52f44e9d1195"}
# Reviewed concave parents at Victoria Basin whose single rectangles cross
# streets. Principal facade angle (degrees CCW from east) and fitting step
# (metres). Each wing inherits its parent's height and source, never PART.
FITTED_WINGS = {
    "d3163e6b-9e27-45e6-af6d-7d35a1104ed9": (38, 3.6),  # Victoria Wharf
    "686a1ed1-0fc4-4062-be35-8f57258b5b9a": (-8, 3.6),  # adjoining complex
}
# Heights (m) of buildings the maps leave out or get wrong, read from photographs. They count
# as reported.
REVIEWED_HEIGHTS = {
    # Bahla's old Friday mosque: one storey. The raster gives it the fort's height.
    "d9ff62c4-c368-483c-99cf-5fb6ecf3c90c": 6.0,
    # The visitors' buildings at Sumhuram, one storey each, on no height map.
    **dict.fromkeys(
        (
            "8b2b6112-5858-45d2-a165-c7a2ed124d2e",
            "cdea307a-b11a-4e1e-95d0-7f3caa0e1769",
            "5fecc867-766e-4bbd-9ba9-ea8fb04141d1",
            "4cdc854f-ed95-490c-80d5-36f64a597953",
            "8e76c1d3-4110-4a16-bd61-a045e0474c7a",
            "55eb5e18-2067-4bc5-88d5-0571db5097c7",
            "9f4cf0cf-d23b-46ff-b020-a2173330f413",
            "46a7f007-a2ea-469e-a951-ef9bce689075",
        ),
        4.0,
    ),
}
RECORD = np.dtype(
    [
        ("lon", "<i4"),
        ("lat", "<i4"),
        ("a", "<u2"),
        ("b", "<u2"),
        ("bearing", "<u2"),
        ("height", "<u2"),
        ("base", "<u2"),
    ]
)
YEAR = int(RELEASE[:4])
# A building's height comes from the first of these to have one.
SOURCES = (
    "reported",
    "floors",
    *NATIONAL_SOURCES,
    f"open_buildings_{open_buildings.YEAR}",
    "ghsl_2018",
    "default",
)


def _outlines(rows):
    """Each row's largest polygon."""
    shapes = np.array(shapely.from_wkb([bytes.fromhex(row["geometry"]) for row in rows]))
    invalid = ~shapely.is_valid(shapes)
    shapes[invalid] = shapely.make_valid(shapes[invalid])
    for i in np.flatnonzero(shapely.get_type_id(shapes) == 6):
        shapes[i] = max(shapes[i].geoms, key=lambda g: g.area)
    return shapes


@traced
def heights(rows, lon, lat, grid, default=DEFAULT_HEIGHT_M):
    # The 2018 GHS-BUILT-H layer is north-up. A zero is a missing observation.
    a, b, x, d, e, y = grid["transform"]
    if b or d or a <= 0 or e >= 0:
        raise ValueError("unexpected GHSL transform")
    block = np.asarray(grid["cells"])[
        np.floor((lat - y) / e).astype(int), np.floor((lon - x) / a).astype(int)
    ]
    reported = np.array(
        [REVIEWED_HEIGHTS.get(row.get("id"), row["height"]) for row in rows], dtype=float
    )
    floors = np.array([row["num_floors"] for row in rows], dtype=float) * FLOORS_M
    national = [
        np.array(
            [
                row.get("national_height") if row.get("national_source") == src else 0
                for row in rows
            ],
            dtype=float,
        )
        for src in NATIONAL_SOURCES
    ]
    # Google's map measures the building itself, and the raster only its neighbourhood.
    mapped = np.array([row.get("estimate") or 0 for row in rows], dtype=float)
    # Reject impossible heights, including elevations accidentally tagged as heights.
    sources = [reported, floors, *national, mapped, block]
    masks = [(h > 0) & (h <= 900) for h in sources]
    fallback_idx = len(sources)
    selected = np.select(masks, sources, default=default)
    counts = np.bincount(
        np.select(masks, range(fallback_idx), default=fallback_idx),
        minlength=len(SOURCES),
    )
    base_keys = {"reported", "floors", f"open_buildings_{open_buildings.YEAR}", "ghsl_2018", "default"}
    return selected, {
        name: count
        for name, count in zip(SOURCES, counts.tolist())
        if name in base_keys or count > 0
    }


@traced
def proxies(raw, grid, boxes, previous, *, parts=(), street_audit=None, bare=False, sheds=False):
    # One owner per parent GERS ID. Only overlapping earlier windows can own
    # the same centroid. Keep the first in fixture order regardless of fetch order.
    rows = {row["id"]: row for row in raw if row["id"] not in NAMED}
    shapes = _outlines(rows.values())
    centre = shapely.centroid(shapes)
    lon, lat = shapely.get_x(centre), shapely.get_y(centre)
    keep = np.zeros(len(lon), dtype=bool)
    for w, s, e, n in boxes:
        keep |= (w <= lon) & (lon <= e) & (s <= lat) & (lat <= n)
    for w, s, e, n in previous:
        keep &= ~((w <= lon) & (lon <= e) & (s <= lat) & (lat <= n))
    # Match the skyline survey's 36 m² threshold and preserve mapped area.
    origin = np.mean(np.array(boxes).reshape(-1, 2), axis=0)
    scale = METRES * np.array([math.cos(math.radians(origin[1])), 1.0])
    keep &= (shapely.get_type_id(shapes) == 3) & (
        shapely.area(shapes) * scale.prod() >= LEAST_M2
    )
    if bare:
        # A reviewed desert site: the survey is still there, with nothing in it.
        if keep.any():
            raise ValueError("bare survey window has buildings")
        if street_audit is not None:
            street_audit.update(large=0, conflicts=0, fitted=0, wings=0)
        return np.empty(0, dtype=RECORD), {}, 0
    if not keep.any():
        raise ValueError("empty survey window")
    selected = np.array(list(rows.values()), dtype=object)[keep]
    shapes, lon, lat = shapes[keep], lon[keep], lat[keep]
    h, counts = heights(selected, lon, lat, grid)
    if sheds:
        # Far from any town no map gives a height, and a hut came out as a tower of four storeys.
        unknown = heights(selected, lon, lat, grid, default=0)[0] == 0
        h[unknown & (shapely.area(shapes) * scale.prod() < SMALL_M2)] = SHED_M
    output = _rectangles(shapes, h, origin, scale)
    parents = {part["building_id"] for part in parts}
    related = {
        row["id"]: (i, row) for i, row in enumerate(selected) if row["id"] in parents
    }
    retained = np.ones(len(output), dtype=bool)
    volumes, counts = _with_parts(output, counts, related, parts, boxes, grid, retained)
    fits = {}
    if FITTED_WINGS.keys() & rows.keys():
        for i, row in enumerate(selected):
            if retained[i] and row["id"] in FITTED_WINGS:
                pieces = _fit_wings(shapes[i], origin, scale, *FITTED_WINGS[row["id"]])
                fits[i] = _rectangles(pieces, np.full(len(pieces), h[i]), origin, scale)
    large = retained & (output["a"] * 0.04 * output["b"] >= metro_wings.LARGE_M2)
    large[list(fits)] = False
    fits.update(
        _street_fits(
            output,
            shapes,
            np.flatnonzero(large),
            origin,
            scale,
            {} if street_audit is None else street_audit,
        )
    )
    if fits:
        retained[list(fits)] = False
        # Each parent already contributed once to the original height counts.
        extra = np.repeat(list(fits), [len(w) - 1 for w in fits.values()])
        if len(extra):
            _, additions = heights(selected[extra], lon[extra], lat[extra], grid)
            for name, count in additions.items():
                counts[name] += count
    return (
        np.concatenate([output[retained], volumes, *fits.values()]),
        counts,
        len(selected),
    )


def _street_fits(rows, shapes, indices, origin, scale, audit):
    audit.update(large=len(indices), conflicts=0, fitted=0, wings=0)
    if not len(indices):
        return {}
    proxies = metro_wings.rectangles(rows[indices], origin, scale)
    metres = shapely.transform(shapes[indices], lambda xy: (xy - origin) * scale)
    tree = metro_wings.streets(np.concatenate([proxies, metres]), origin, scale)
    hits = np.unique(tree.query(proxies, predicate="intersects")[0])
    audit["conflicts"] = len(hits)
    fits = {}
    for j in hits:
        i = indices[j]
        shape = metres[j]
        pieces = metro_wings.recover(shape, proxies[j], rows[i]["bearing"] * 0.1, tree)
        if not pieces:
            continue
        polys = shapely.transform(np.array(pieces), lambda xy: xy / scale + origin)
        wings = _rectangles(
            polys, np.full(len(pieces), rows[i]["height"] * 0.1), origin, scale
        )
        packed = metro_wings.rectangles(wings, origin, scale)
        if (
            shapely.area(packed).sum() < shape.area * metro_wings.MIN_COVERAGE
            or not shapely.covers(shape, packed).all()
            or len(tree.query(packed, predicate="intersects")[0])
        ):
            continue
        fits[i] = wings
    audit.update(fitted=len(fits), wings=sum(map(len, fits.values())))
    return fits


def _fit_wings(shape, origin, scale, angle, step):
    """Pack rectangles wholly inside a reviewed footprint, leaving its holes clear."""
    metres = shapely.transform(shape, lambda xy: (xy - origin) * scale)
    poly = rotate(metres, -angle, origin=(0, 0))
    wings = [
        rotate(r, angle, origin=(0, 0)) for r in metro_wings.pack(poly, step, inset=0.4)
    ]
    if not wings:
        raise ValueError("reviewed footprint no longer fits any wings")
    return shapely.transform(np.array(wings), lambda xy: xy / scale + origin)


def _rectangles(shapes, h, origin, scale):
    g = shapely.transform(shapes, lambda xy: (xy - origin) * scale)
    with np.errstate(invalid="ignore", divide="ignore"):
        rect = shapely.minimum_rotated_rectangle(g)
    xy = shapely.get_coordinates(rect).reshape(-1, 5, 2)
    edges = np.diff(xy[:, :3], axis=1)
    length = np.linalg.norm(edges, axis=2)
    longest = edges[np.arange(len(g)), length.argmax(axis=1)]
    half = (
        np.sort(length, axis=1)[:, ::-1]
        * (0.5 * np.sqrt(shapely.area(g) / shapely.area(rect)))[:, None]
    )
    bearing = np.degrees(np.arctan2(longest[:, 0], longest[:, 1]))
    points = shapely.centroid(shapes)
    outside = ~shapely.covers(shapes, points)
    points[outside] = shapely.point_on_surface(shapes[outside])
    output = np.zeros(len(g), dtype=RECORD)
    output["lon"] = np.rint(shapely.get_x(points) * 1e7)
    output["lat"] = np.rint(shapely.get_y(points) * 1e7)
    if not np.all((half > 0) & (half < 6553.5)):
        raise ValueError("invalid extent")
    output["a"], output["b"] = np.maximum(1, np.rint(half * 10)).T
    output["bearing"] = np.rint(bearing * 10) % 1800
    output["height"] = np.maximum(1, np.rint(h * 10))
    return output


def _part_height(row):
    # Overture height is the top above ground, not the thickness of the slab.
    # A floor estimate is only useful if it reaches above the recorded base.
    top = row["height"]
    source = "part_height"
    if top is None:
        top = (row["num_floors"] or 0) * FLOORS_M
        source = "part_floors"
    bottom = row["min_height"]
    if bottom is None:
        bottom = (row.get("min_floor") or 0) * FLOORS_M
    if not 0 <= bottom < top <= 900 or round(bottom * 10) >= round(top * 10):
        return None
    return bottom, top, source


def _with_parts(output, counts, related, parts, boxes, grid, retained):
    # Match by GERS, never by proximity. The parent owns the complete stack,
    # including intersecting parts whose own centres lie in a different window.
    groups = defaultdict(dict)
    for row in parts:
        parent = row["building_id"]
        if parent in related and _part_height(row):
            groups[parent][row["id"]] = row
    if not groups:
        return output[:0], counts

    origin = np.mean(np.array(boxes).reshape(-1, 2), axis=0)
    scale = METRES * np.array([math.cos(math.radians(origin[1])), 1.0])
    pieces, levels, sources, replaced = [], [], [], []
    totals = Counter(counts)
    for parent, group in sorted(groups.items()):
        i, building = related[parent]
        outline = shapely.from_wkb(bytes.fromhex(building["geometry"]))
        if not outline.is_valid:
            outline = shapely.make_valid(outline)
        if outline.geom_type == "MultiPolygon":
            outline = max(outline.geoms, key=lambda p: p.area)
        candidates = []
        floor_tops = {}
        for _, row in sorted(group.items()):
            shape = shapely.from_wkb(bytes.fromhex(row["geometry"]))
            if not shape.is_valid:
                shape = shapely.make_valid(shape)
            elevated = bool(row.get("min_height") or row.get("min_floor"))
            min_area = 0.1 if elevated else 12.0
            for poly in shapely.get_parts(shape):
                # Preserve narrow elevated pinnacles/masts, while rejecting ground-level slivers
                # (facade fins, mullions, cornice strips) and detached shapes.
                poly_area = poly.area * scale.prod()
                if (
                    poly.geom_type == "Polygon"
                    and poly_area >= min_area
                    and poly.intersects(outline)
                ):
                    if not elevated:
                        mrr = poly.minimum_rotated_rectangle
                        if mrr.geom_type == "Polygon":
                            c = np.array(mrr.exterior.coords) * scale
                            min_w = min(
                                float(np.linalg.norm(c[1] - c[0])),
                                float(np.linalg.norm(c[2] - c[1])),
                            )
                            part_h = float(row.get("height") or 0)
                            if min_w < 2.2 or (part_h >= 24.0 and min_w < 4.0):
                                continue
                    candidates.append((poly, row))
                    floors = row["num_floors"]
                    if floors and floors > 0 and row["height"]:
                        floor_tops[floors] = max(
                            floor_tops.get(floors, 0), row["height"]
                        )
        usable = []
        for poly, row in candidates:
            base, top, source = _part_height(row)
            if source == "part_floors":
                # Use the nearest surveyed section with at least as many
                # floors. A 38-storey wing shouldn't overtop a measured 39th.
                floors = row["num_floors"]
                ref = min((n for n in floor_tops if n >= floors), default=None)
                if ref:
                    metres = floor_tops[ref] / ref
                    top = metres * floors
                    if row["min_height"] is None:
                        base = (row.get("min_floor") or 0) * metres
                    if round(top * 10) <= round(base * 10):
                        continue
            usable.append((poly, base, top, source))
        if not usable:
            continue
        # A few annotated low annexes should not demote a known high-rise.
        reported = building["height"] or 0
        if 0 < reported <= 900:
            measured = [p[2] for p in usable if p[3] == "part_height"]
            if not measured or reported > max(measured) + 1:
                continue
            # Estimated floors must not overrule a surveyed top.
            usable = [
                p for p in usable if p[3] == "part_height" or p[2] <= max(measured)
            ]
        ground = [p for p, base, _, _ in usable if base == 0]
        cover = shapely.union_all(ground).intersection(outline).area if ground else 0
        if cover < 0.85 * outline.area:
            # Incomplete floor plan. Retain a low podium, bounded by the first
            # mapped roof or elevated floor. Never use a tower top for its base.
            first = min(base or top for _, base, top, _ in usable)
            base_h = min(output["height"][i] * 0.1, first, DEFAULT_HEIGHT_M)
            if not ground:
                base_h = first
            if round(base_h * 10) > 0:
                pieces.append(outline)
                levels.append((0, base_h))
                sources.append("podium")
        for poly, base, top, source in usable:
            pieces.append(poly)
            levels.append((base, top))
            sources.append(source)
        replaced.append((building, outline.centroid))
        retained[i] = False
    if not replaced:
        return output[:0], counts

    # Remove the old parent from its original height-source category.
    buildings, pts = zip(*replaced)
    _, old = heights(buildings, shapely.get_x(pts), shapely.get_y(pts), grid)
    totals.subtract(old)
    bottom, top = np.array(levels).T
    wings = _rectangles(np.array(pieces), top, origin, scale)
    wings["base"] = np.rint(bottom * 10).astype(np.uint16) | PART
    # Several source IDs can describe coincident solids. A shorter one at
    # the same base is wholly hidden. Keep distinct floors of a stack.
    unique = {}
    for i, (lon, lat, a, b, bearing, top_dm, base_dm) in enumerate(wings.tolist()):
        key = lon, lat, a, b, bearing, base_dm
        prior = unique.get(key)
        if (
            prior is None
            or top_dm > wings["height"][prior]
            or (top_dm == wings["height"][prior] and sources[i] == "part_height")
        ):
            unique[key] = i
    keep = list(unique.values())
    totals.update(sources[i] for i in keep)
    return wings[keep], dict(totals)


@traced
def spread(bits):
    # Interleave the low 16 bits of each axis for spatially local frames.
    bits = (bits | bits << 8) & 0x00FF00FF
    bits = (bits | bits << 4) & 0x0F0F0F0F
    bits = (bits | bits << 2) & 0x33333333
    return (bits | bits << 1) & 0x55555555


@traced
def bounds(records):
    x, y = records["lon"].astype(float), records["lat"].astype(float)
    r = (np.hypot(records["a"].astype(float), records["b"]) / 10 + 1) * 1e7 / METRES
    dx = r / np.cos(np.radians((np.abs(y) + r) / 1e7))
    return [
        math.floor(min(x - dx)),
        math.floor(min(y - r)),
        math.ceil(max(x + dx)),
        math.ceil(max(y + r)),
        YEAR,
        YEAR + 1,
    ]


@traced
def encode(frame):
    # Delta coding the two coordinates and grouping equal byte positions puts
    # the high zeros and repeated heights together for Zstandard.
    coded = frame.copy()
    for name in ("lon", "lat"):
        coded[name][1:] = np.diff(frame[name])
    return coded.view("u1").reshape(-1, RECORD.itemsize).T.tobytes()


@traced
def bundles(records, target_packs=None):
    if not len(records):
        return

    def axis(name):
        a = records[name]
        return spread(
            ((a - a.min()).astype(float) * 65535 / max(1, int(np.ptp(a)))).astype(
                np.uint32
            )
        )

    morton = axis("lon") | (axis("lat") << 1)
    records = records[np.lexsort((records, morton))]
    compress = zstandard.ZstdCompressor(level=9).compress
    cap = 32 * 512
    default_packs = math.ceil(len(records) / cap)
    if target_packs is not None and 0 < default_packs < target_packs <= len(records):
        groups = [
            records[i * len(records) // target_packs : (i + 1) * len(records) // target_packs]
            for i in range(target_packs)
        ]
    else:
        groups = [records[start : start + cap] for start in range(0, len(records), cap)]
    for group in groups:
        frames = []
        for i in range(0, len(group), 512):
            frame = group[i : i + 512]
            frames.append(
                struct.pack("<4i2d", *bounds(frame)) + compress(encode(frame))
            )
        header = struct.pack(
            f"<4sI{len(frames)}I", b"TMB2", len(frames), *map(len, frames)
        )
        yield bounds(group), header + b"".join(frames)


@traced
def read(path):
    return json.loads(zstandard.ZstdDecompressor().decompress(path.read_bytes()))


def _prepare(
    window,
    prior,
    cache,
    street_audit=None,
    *,
    providers=NATIONAL_PROVIDERS,
    include_open_buildings=True,
):
    _, centre, boxes = window
    folder = inputs(
        cache,
        window,
        providers=providers,
        include_open_buildings=include_open_buildings,
    )
    parts = read(folder / "parts.zst")
    buildings = read(folder / "buildings.zst")
    mapped = read(estimated(folder)) if include_open_buildings else {}
    national = read(national_estimated(folder, providers)) if providers else {}
    for row in buildings:
        row["estimate"] = mapped.get(row["id"])
        nat = national.get(row["id"])
        if nat is not None:
            row["national_source"], row["national_height"] = nat
    return proxies(
        buildings,
        read(folder / "heights.zst"),
        boxes,
        prior,
        parts=parts,
        street_audit=street_audit,
        bare=centre.get("bare", False),
        sheds=centre.get("sheds", False),
    )


def _jobs():
    prior = []
    for window in windows():
        boxes = window[2]
        overlaps = [
            (w, s, e, n)
            for w, s, e, n in prior
            if any(
                w <= right and s <= top and e >= left and n >= bottom
                for left, bottom, right, top in boxes
            )
        ]
        yield window, overlaps
        prior.extend(boxes)


def _window_bbox(window):
    west, south, east, north = zip(*window[2])
    return (min(west), min(south), max(east), max(north))


@traced
def patch_run(
    cache,
    jobs,
    *,
    selected_keys=None,
    national=False,
    provider_names=None,
    skip_done=False,
):
    assets = ROOT / "crates/timefly/assets/modern-buildings"
    tables = ROOT / "data/buildings/modern"
    index = json.loads((tables / "index.json").read_bytes())
    audit = json.loads((tables / "audit.json").read_bytes())

    by_name = {p.SOURCE: p for p in NATIONAL_PROVIDERS}
    if provider_names:
        providers = tuple(by_name[name] for name in provider_names)
    else:
        providers = NATIONAL_PROVIDERS

    all_jobs = list(_jobs())
    targets = []
    for window, overlaps in all_jobs:
        key = window[0]
        if selected_keys is not None and key not in selected_keys:
            continue
        old_row = audit["approaches"][key]
        if skip_done and any(old_row["heights"].get(p.SOURCE, 0) > 0 for p in providers):
            continue
        if national:
            if old_row["heights"].get("ghsl_2018", 0) <= 0:
                continue
            bbox = _window_bbox(window)
            if not any(
                getattr(p, "has_coverage", lambda _c, b: p.covers(b))(cache, bbox)
                for p in providers
            ):
                continue
        targets.append((window, overlaps))

    if selected_keys is not None:
        found = {w[0] for w, _ in targets}
        if not skip_done:
            missing = sorted(selected_keys - found)
            if missing:
                raise ValueError(f"unknown window keys: {missing}")

    if not targets:
        print("no matching windows to patch", flush=True)
        return

    print(
        f"patching {len(targets)} windows with providers {[p.SOURCE for p in providers]}",
        flush=True,
    )

    # Group targets by CNBH tile / IGN department to keep temporary disk usage small.
    use_ign = heights_ign in providers
    use_cnbh = heights_cnbh in providers
    if use_cnbh:
        targets.sort(key=lambda item: (heights_cnbh.tiles_for(cache, _window_bbox(item[0])), item[0][0]))
    elif use_ign:
        targets.sort(key=lambda item: (heights_ign.departments_for(cache, _window_bbox(item[0])), item[0][0]))

    def process(job):
        window, overlaps = job
        key = window[0]
        old_row = audit["approaches"][key]
        include_ob = old_row["heights"].get(f"open_buildings_{open_buildings.YEAR}", 0) > 0
        street_audit = {}
        rows, counts, buildings = _prepare(
            window,
            overlaps,
            cache,
            street_audit,
            providers=providers,
            include_open_buildings=include_ob,
        )
        packs = list(bundles(rows, target_packs=old_row["packs"]))
        if buildings != old_row["buildings"]:
            raise ValueError(
                f"{key}: building count changed {old_row['buildings']} -> {buildings}"
            )
        if len(packs) != old_row["packs"]:
            raise ValueError(
                f"{key}: pack count changed {old_row['packs']} -> {len(packs)}"
            )
        old_ghsl = old_row["heights"].get("ghsl_2018", 0)
        new_ghsl = counts.get("ghsl_2018", 0)
        print(
            f"  {key}: {buildings} bldgs, ghsl {old_ghsl} -> {new_ghsl}, "
            f"{sum(len(b) for _, b in packs)} bytes",
            flush=True,
        )
        return key, packs, counts, buildings, street_audit

    nat_meta = dict(audit.get("national_heights", {}))
    for p in providers:
        nat_meta[p.SOURCE] = p.ATTRIBUTION
    audit["national_heights"] = nat_meta

    # Process in chunks of 5 windows, checkpointing assets, index, and audit atomically per chunk.
    chunk_size = 5
    total_patched = 0
    with ThreadPoolExecutor(jobs) as pool:
        for start in range(0, len(targets), chunk_size):
            chunk = targets[start : start + chunk_size]
            results = []
            with tempfile.TemporaryDirectory(dir=cache) as tmp:
                staging = Path(tmp)
                for key, packs, counts, buildings, street_audit in pool.map(process, chunk):
                    old_row = audit["approaches"][key]
                    first = old_row["first_pack"]
                    boxes = []
                    for j, (box, blob) in enumerate(packs):
                        pack_idx = first + j
                        (staging / f"{pack_idx}.ohb").write_bytes(blob)
                        boxes.append((pack_idx, box))
                    results.append((key, first, len(packs), boxes, counts, buildings, street_audit))

                for path in staging.iterdir():
                    dest = assets / path.name
                    tmp_dest = dest.with_suffix(".tmp")
                    tmp_dest.write_bytes(path.read_bytes())
                    tmp_dest.replace(dest)

            for key, first, pack_count, boxes, counts, buildings, street_audit in results:
                for pack_idx, box in boxes:
                    index[pack_idx] = box
                audit["approaches"][key] = dict(
                    first_pack=first,
                    packs=pack_count,
                    buildings=buildings,
                    heights=counts,
                    street_fits=street_audit,
                )

            audit["buildings"] = sum(a["buildings"] for a in audit["approaches"].values())
            audit["records"] = sum(
                sum(a["heights"].values()) for a in audit["approaches"].values()
            )
            audit["bytes"] = sum(
                p.stat().st_size for p in assets.glob("*.ohb") if p.stem.isdecimal()
            )
            audit["street_fits"] = dict(
                minimum_area_m2=metro_wings.LARGE_M2,
                minimum_coverage=metro_wings.MIN_COVERAGE,
                **sum(
                    (Counter(a["street_fits"]) for a in audit["approaches"].values()),
                    Counter(),
                ),
            )

            tmp_idx = tables / "index.json.tmp"
            tmp_idx.write_text(json.dumps(index, separators=(",", ":")) + "\n")
            tmp_idx.replace(tables / "index.json")

            tmp_aud = tables / "audit.json.tmp"
            tmp_aud.write_text(json.dumps(audit, indent=2) + "\n")
            tmp_aud.replace(tables / "audit.json")

            total_patched += len(results)
            print(
                f"checkpointed {total_patched}/{len(targets)} windows; "
                f"total records={audit['records']} bytes={audit['bytes']}",
                flush=True,
            )

    print(
        f"patched {total_patched} windows; total records={audit['records']} bytes={audit['bytes']}",
        flush=True,
    )


@traced
def run(cache, jobs, discard_inputs=False):
    index = []
    audit = dict(
        overture=RELEASE,
        height_grid="GHS-BUILT-H ANBH 2018 R2023A",
        open_buildings=f"Open Buildings 2.5D Temporal V1, {open_buildings.YEAR}",
        national_heights={p.SOURCE: p.ATTRIBUTION for p in NATIONAL_PROVIDERS},
        margin_m=MARGIN_M,
        district_margins_m=sorted(
            {c["half_width_m"] for _, c, _ in windows() if "half_width_m" in c}
        ),
        named_exclusions=sorted(NAMED),
        approaches={},
    )
    assets = ROOT / "crates/timefly/assets/modern-buildings"
    tables = ROOT / "data/buildings/modern"
    with (
        ThreadPoolExecutor(jobs) as pool,
        tempfile.TemporaryDirectory(dir=cache) as tmp,
    ):
        staging = Path(tmp)

        def process(job):
            window, overlaps = job
            key = window[0]
            street_audit = {}
            if discard_inputs:
                with tempfile.TemporaryDirectory(dir=cache) as scratch:
                    rows, counts, buildings = _prepare(
                        window, overlaps, Path(scratch), street_audit
                    )
            else:
                rows, counts, buildings = _prepare(
                    window, overlaps, cache, street_audit
                )
            packs = list(bundles(rows))
            print(key, len(rows), sum(len(blob) for _, blob in packs), flush=True)
            return key, packs, counts, buildings, street_audit

        for key, packs, sources, buildings, street_audit in pool.map(process, _jobs()):
            audit["approaches"][key] = dict(
                first_pack=len(index),
                packs=len(packs),
                buildings=buildings,
                heights=sources,
                street_fits=street_audit,
            )
            for box, blob in packs:
                (staging / f"{len(index)}.ohb").write_bytes(blob)
                index.append(box)
        audit["buildings"] = sum(a["buildings"] for a in audit["approaches"].values())
        audit["records"] = sum(
            sum(a["heights"].values()) for a in audit["approaches"].values()
        )
        audit["bytes"] = sum(p.stat().st_size for p in staging.iterdir())
        audit["street_fits"] = dict(
            minimum_area_m2=metro_wings.LARGE_M2,
            minimum_coverage=metro_wings.MIN_COVERAGE,
            **sum(
                (Counter(a["street_fits"]) for a in audit["approaches"].values()),
                Counter(),
            ),
        )
        print(
            len(index),
            "packs",
            audit["records"],
            "records",
            audit["bytes"],
            "bytes",
        )
        # Publish only after all inputs have been processed.
        assets.mkdir(parents=True, exist_ok=True)
        tables.mkdir(parents=True, exist_ok=True)
        for path in staging.iterdir():
            (assets / path.name).write_bytes(path.read_bytes())
        for path in assets.glob("*.ohb"):
            if path.stem.isdecimal() and int(path.stem) >= len(index):
                path.unlink()
        (tables / "index.json").write_text(
            json.dumps(index, separators=(",", ":")) + "\n"
        )
        (tables / "audit.json").write_text(json.dumps(audit, indent=2) + "\n")
        bake_survey_windows.write()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cache", type=Path)
    parser.add_argument("--jobs", type=int, default=3)
    parser.add_argument(
        "--discard-inputs",
        action="store_true",
        help="Use temporary per-job input caches, discarding each after processing",
    )
    parser.add_argument(
        "--patch",
        action="store_true",
        help="Re-bake selected windows in place while preserving pack numbering",
    )
    parser.add_argument(
        "--windows",
        help="Comma-separated window keys (or path to file with one key per line) for --patch",
    )
    parser.add_argument(
        "--national",
        action="store_true",
        help="With --patch, select all windows covered by national providers with ghsl_2018 > 0",
    )
    parser.add_argument(
        "--providers",
        help="Comma-separated national provider names to enable (default: all)",
    )
    parser.add_argument(
        "--skip-done",
        action="store_true",
        help="With --patch, skip windows that already have >0 heights from a requested provider",
    )
    args = parser.parse_args()
    args.cache.mkdir(exist_ok=True, parents=True)
    if args.patch:
        selected = None
        if args.windows:
            p = Path(args.windows)
            if p.exists():
                selected = {line.strip() for line in p.read_text().splitlines() if line.strip()}
            else:
                selected = {s.strip() for s in args.windows.split(",") if s.strip()}
        prov = [s.strip() for s in args.providers.split(",") if s.strip()] if args.providers else None
        patch_run(
            args.cache,
            args.jobs,
            selected_keys=selected,
            national=args.national,
            provider_names=prov,
            skip_done=args.skip_done,
        )
    else:
        run(args.cache, args.jobs, args.discard_inputs)
