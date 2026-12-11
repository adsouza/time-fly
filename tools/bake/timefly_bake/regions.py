"""``timefly-bake regions``: the culture regions' outlines (M5 plan, D3; Task 3).

Reads the hand-written, reviewed ``data/culture/region_outlines.json`` and Natural Earth's 1:50m
admin-0 countries and admin-1 states and provinces (version 5.1.2, public domain), and writes
``data/culture/regions.json`` (committed; the core compiles it in).

- **Outlines follow cited borders.** Each region lists *parts*: modern countries (by Natural
  Earth's ``ADM0_A3``), or states and provinces (by ``adm0_a3`` and ``name``; Natural Earth's 1:50m
  admin-1 covers nine countries), each optionally clipped to a latitude and longitude box, or a
  plain ``box`` of latitude and longitude, for a coast whose towns sit on the shore and its
  islands (the Swahili Coast), where a simplified country outline would leave them out. The
  file says why each region is drawn as it is. The culture areas don't follow modern borders, so
  these are stand-ins for the owner to review, not claims about ancient extents.
- **Polygons, not a union.** A region is the set of its parts' outer rings: overlaps are allowed
  (D3), so nothing is merged. Holes are dropped, so an enclave (Lesotho in South Africa) counts as
  inside its surroundings.
- **Simplify:** Ramer–Douglas–Peucker in degrees, :data:`SIMPLIFY_DEG` (or the region's own
  ``simplify_deg``, for the fractal Arctic and Atlantic coasts), raised step by step for a ring
  that would still hold more than :data:`MAX_VERTICES`. Rings under :data:`MIN_RING_KM2` are
  dropped (small islands), unless the ring is its country's or province's biggest.
- **Densify:** an edge longer than :data:`MAX_EDGE_DEG` gets points along it in latitude and
  longitude, so the core's great-circle edges follow the drawn line (a 30° box edge along 60° N
  would otherwise bow about 3° toward the pole; a 4° edge bows under 0.03°).
- **Fits a hemisphere:** every ring's bounding cap is under 90°, which the core's point-in-polygon
  test needs (its outside point is the cap centre's antipode).
- **Write:** coordinates rounded to :data:`ROUND_DIGITS` decimals, repeats after rounding dropped;
  ``{ "version", "source", "regions": [{ "id", "name", "area_km2", "polygons": [[[lat, lon],
  ...], ...] }] }`` in the outline file's order, at most :data:`MAX_TABLE_BYTES`. ``area_km2``
  sums the rings' spherical areas (overlaps within a region counted twice; none are large).
"""

from __future__ import annotations

import argparse
import json
import logging
import math
from pathlib import Path

from timefly_bake import log
from timefly_bake.log import traced

_log = logging.getLogger(__name__)

REGIONS_VERSION = 1
SIMPLIFY_DEG = 0.15
MAX_VERTICES = 400
MIN_RING_KM2 = 5000.0
MAX_EDGE_DEG = 4.0
ROUND_DIGITS = 2
MAX_TABLE_BYTES = 241_000
EARTH_RADIUS_KM = 6371.0
REPO = Path(__file__).resolve().parents[3]
OUTLINES_PATH = REPO / "data" / "culture" / "region_outlines.json"
OUT_PATH = REPO / "data" / "culture" / "regions.json"
ADMIN0 = "naturalearth/ne_50m_admin_0_countries.geojson"
ADMIN1 = "naturalearth/ne_50m_admin_1_states_provinces.geojson"
SOURCE = (
    "Natural Earth 1:50m cultural vectors, Admin 0 countries and Admin 1 states and provinces, "
    "version 5.1.2 (ne_50m_admin_0_countries.geojson and ne_50m_admin_1_states_provinces.geojson "
    "from github.com/nvkelso/natural-earth-vector, tag v5.1.2; public domain, "
    "naturalearthdata.com), selected and clipped per data/culture/region_outlines.json."
)

Ring = list[tuple[float, float]]  # (lon, lat), open (first point not repeated)


class OutlineError(ValueError):
    """The outline file names something Natural Earth doesn't have, or breaks a rule."""


@traced
def outer_rings(geometry: dict) -> list[Ring]:
    """The outer rings of a GeoJSON Polygon or MultiPolygon, open, as (lon, lat)."""
    if geometry["type"] == "Polygon":
        polys = [geometry["coordinates"]]
    elif geometry["type"] == "MultiPolygon":
        polys = geometry["coordinates"]
    else:
        raise OutlineError(f"unexpected geometry {geometry['type']}")
    rings = []
    for poly in polys:
        ring = [(float(x), float(y)) for x, y in poly[0]]
        if len(ring) > 1 and ring[0] == ring[-1]:
            ring = ring[:-1]
        rings.append(ring)
    return rings


@traced
def clip_ring(ring: Ring, lat: tuple[float, float], lon: tuple[float, float]) -> Ring:
    """Sutherland–Hodgman clip of a ring to a latitude and longitude box, in degrees."""

    def clip(points: Ring, inside, cross) -> Ring:
        out: Ring = []
        for i, cur in enumerate(points):
            prev = points[i - 1]
            if inside(cur):
                if not inside(prev):
                    out.append(cross(prev, cur))
                out.append(cur)
            elif inside(prev):
                out.append(cross(prev, cur))
        return out

    def at_lon(x: float):
        return lambda a, b: (x, a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]))

    def at_lat(y: float):
        return lambda a, b: (a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]), y)

    points = ring
    for inside, cross in (
        (lambda p: p[0] >= lon[0], at_lon(lon[0])),
        (lambda p: p[0] <= lon[1], at_lon(lon[1])),
        (lambda p: p[1] >= lat[0], at_lat(lat[0])),
        (lambda p: p[1] <= lat[1], at_lat(lat[1])),
    ):
        if not points:
            break
        points = clip(points, inside, cross)
    return points


def _point_line_deg(p, a, b) -> float:
    (px, py), (ax, ay), (bx, by) = p, a, b
    dx, dy = bx - ax, by - ay
    length2 = dx * dx + dy * dy
    if length2 == 0.0:
        return math.hypot(px - ax, py - ay)
    t = max(0.0, min(1.0, ((px - ax) * dx + (py - ay) * dy) / length2))
    return math.hypot(px - (ax + t * dx), py - (ay + t * dy))


@traced
def simplify_ring(ring: Ring, tolerance_deg: float) -> Ring:
    """Ramer–Douglas–Peucker on a closed ring in degrees: the ring is split at its first point and
    the point farthest from it, and each half is simplified on its own."""
    n = len(ring)
    if n <= 4:
        return list(ring)
    far = max(range(n), key=lambda i: math.hypot(ring[i][0] - ring[0][0], ring[i][1] - ring[0][1]))
    keep = [False] * n
    keep[0] = keep[far] = True

    def rdp(lo: int, hi: int) -> None:
        # Iterative over the index span lo..hi (hi may wrap past n).
        stack = [(lo, hi)]
        while stack:
            a, b = stack.pop()
            if b - a < 2:
                continue
            pa, pb = ring[a % n], ring[b % n]
            best, best_d = -1, -1.0
            for i in range(a + 1, b):
                d = _point_line_deg(ring[i % n], pa, pb)
                if d > best_d:
                    best, best_d = i, d
            if best_d > tolerance_deg:
                keep[best % n] = True
                stack.append((a, best))
                stack.append((best, b))

    rdp(0, far)
    rdp(far, n)
    return [p for p, k in zip(ring, keep) if k]


@traced
def densify_ring(ring: Ring, max_edge_deg: float) -> Ring:
    """Points along every edge longer than ``max_edge_deg`` (in latitude and longitude)."""
    out: Ring = []
    n = len(ring)
    for i in range(n):
        a, b = ring[i], ring[(i + 1) % n]
        out.append(a)
        steps = math.ceil(max(abs(b[0] - a[0]), abs(b[1] - a[1])) / max_edge_deg)
        for k in range(1, steps):
            t = k / steps
            out.append((a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t))
    return out


def _unit(p) -> tuple[float, float, float]:
    lon, lat = math.radians(p[0]), math.radians(p[1])
    return (math.cos(lat) * math.cos(lon), math.cos(lat) * math.sin(lon), math.sin(lat))


def _cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def _dot(a, b) -> float:
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


@traced
def ring_area_km2(ring: Ring) -> float:
    """The ring's spherical area (km²), its great-circle edges fanned from its first vertex
    (Van Oosterom and Strackee's triangle formula)."""
    if len(ring) < 3:
        return 0.0
    v = [_unit(p) for p in ring]
    a = v[0]
    total = 0.0
    for i in range(1, len(v) - 1):
        b, c = v[i], v[i + 1]
        num = _dot(a, _cross(b, c))
        den = 1.0 + _dot(a, b) + _dot(b, c) + _dot(c, a)
        total += 2.0 * math.atan2(num, den)
    return abs(total) * EARTH_RADIUS_KM**2


@traced
def cap_radius_deg(ring: Ring) -> float:
    """The angular radius (°) of the ring's bounding cap about its normalised vertex mean."""
    v = [_unit(p) for p in ring]
    s = [sum(c[i] for c in v) for i in range(3)]
    norm = math.sqrt(_dot(s, s))
    if norm == 0.0:
        return 180.0
    centre = (s[0] / norm, s[1] / norm, s[2] / norm)
    return max(math.degrees(math.acos(max(-1.0, min(1.0, _dot(centre, p))))) for p in v)


def _round_ring(ring: Ring) -> list[list[float]]:
    out: list[list[float]] = []
    for lon, lat in ring:
        q = [round(lat, ROUND_DIGITS), round(lon, ROUND_DIGITS)]
        if not out or q != out[-1]:
            out.append(q)
    if len(out) > 1 and out[0] == out[-1]:
        out.pop()
    return out


@traced
def finish_ring(ring: Ring, tolerance: float = SIMPLIFY_DEG) -> list[list[float]] | None:
    """Simplify, densify and round one clipped ring; ``None`` if it collapses."""
    while True:
        simple = simplify_ring(ring, tolerance)
        dense = densify_ring(simple, MAX_EDGE_DEG)
        rounded = _round_ring(dense)
        if len(rounded) <= MAX_VERTICES:
            break
        tolerance *= 1.5
    if len(rounded) < 3:
        return None
    return rounded


def _features(path: Path) -> list[dict]:
    return json.loads(path.read_text(encoding="utf-8"))["features"]


@traced
def part_rings(part: dict, admin0: list[dict], admin1: list[dict]) -> list[Ring]:
    """The clipped outer rings one outline part selects, small islands dropped: a ring under
    :data:`MIN_RING_KM2` stays only when it is its country's or province's biggest (Tonga,
    Samoa, Bahrain)."""
    if "box" in part:
        if set(part) != {"box"}:
            raise OutlineError(f"part {part}: a box stands alone")
        (s, n), (w, e) = part["box"]["lat"], part["box"]["lon"]
        if not (-90.0 <= s < n <= 90.0 and -180.0 <= w < e <= 180.0):
            raise OutlineError(f"part {part}: a bad box")
        return [[(w, s), (e, s), (e, n), (w, n)]]
    features: list[dict] = []
    for code in part.get("countries", []):
        found = [f for f in admin0 if f["properties"]["ADM0_A3"] == code]
        if not found:
            raise OutlineError(f"no Natural Earth country {code}")
        features += found
    for code, names in part.get("admin1", {}).items():
        for name in names:
            found = [
                f
                for f in admin1
                if f["properties"]["adm0_a3"] == code and f["properties"]["name"] == name
            ]
            if not found:
                raise OutlineError(f"no Natural Earth province {code}/{name}")
            features += found
    clip = part.get("clip")
    lat = tuple(clip.get("lat", (-90.0, 90.0))) if clip else None
    lon = tuple(clip.get("lon", (-180.0, 180.0))) if clip else None
    rings: list[Ring] = []
    for f in features:
        own = outer_rings(f["geometry"])
        if clip:
            own = [clip_ring(r, lat, lon) for r in own]
        own = [r for r in own if len(r) >= 3]
        if not own:
            continue
        areas = [ring_area_km2(r) for r in own]
        biggest = max(areas)
        rings += [r for r, a in zip(own, areas) if a >= MIN_RING_KM2 or a == biggest]
    if not rings:
        raise OutlineError(f"part {part} selects nothing")
    return rings


@traced
def bake_regions(outlines_path: Path, raw: Path, out: Path) -> dict:
    """Bake ``regions.json`` from the outline file and Natural Earth under ``raw``."""
    outlines = json.loads(outlines_path.read_text(encoding="utf-8"))
    admin0 = _features(raw / ADMIN0)
    admin1 = _features(raw / ADMIN1)
    regions = []
    seen: set[str] = set()
    for region in outlines["regions"]:
        rid = region["id"]
        if rid in seen:
            raise OutlineError(f"region {rid} twice")
        seen.add(rid)
        polygons: list[list[list[float]]] = []
        area = 0.0
        tolerance = float(region.get("simplify_deg", SIMPLIFY_DEG))
        for part in region["parts"]:
            for ring in part_rings(part, admin0, admin1):
                finished = finish_ring(ring, tolerance)
                if finished is None:
                    continue
                radius = cap_radius_deg([(p[1], p[0]) for p in finished])
                if radius >= 90.0:
                    raise OutlineError(f"region {rid}: a ring's cap is {radius:.1f}°")
                polygons.append(finished)
                area += ring_area_km2([(p[1], p[0]) for p in finished])
        if not polygons:
            raise OutlineError(f"region {rid} has no polygons")
        regions.append(
            {"id": rid, "name": region["name"], "area_km2": round(area), "polygons": polygons}
        )
        _log.info(
            "region %s: %d polygons, %d vertices, %.0f km2",
            rid,
            len(polygons),
            sum(len(p) for p in polygons),
            area,
        )
    table = {"version": REGIONS_VERSION, "source": SOURCE, "regions": regions}
    text = _dump(table)
    if len(text.encode()) > MAX_TABLE_BYTES:
        raise OutlineError(f"regions.json is {len(text.encode())} bytes, over {MAX_TABLE_BYTES}")
    out.write_text(text, encoding="utf-8")
    _log.info("wrote %s: %d regions, %d bytes", out, len(regions), len(text.encode()))
    return table


def _dump(table: dict) -> str:
    """One region per block and one polygon per line, so diffs stay readable."""
    lines = ["{", f'  "version": {table["version"]},', f'  "source": {json.dumps(table["source"])},']
    lines.append('  "regions": [')
    for i, r in enumerate(table["regions"]):
        lines.append("    {")
        lines.append(f'      "id": {json.dumps(r["id"])},')
        lines.append(f'      "name": {json.dumps(r["name"])},')
        lines.append(f'      "area_km2": {r["area_km2"]},')
        lines.append('      "polygons": [')
        for j, poly in enumerate(r["polygons"]):
            comma = "," if j + 1 < len(r["polygons"]) else ""
            lines.append("        " + json.dumps(poly, separators=(",", ":")) + comma)
        lines.append("      ]")
        lines.append("    }" + ("," if i + 1 < len(table["regions"]) else ""))
    lines.append("  ]")
    lines.append("}")
    return "\n".join(lines) + "\n"


@traced
def main(argv=None) -> int:
    """``timefly-bake regions --raw <data/raw> [--outlines PATH] [--out PATH]``."""
    parser = argparse.ArgumentParser(prog="timefly-bake regions", description=__doc__)
    parser.add_argument("--raw", type=Path, required=True, help="the fetched raw data folder")
    parser.add_argument("--outlines", type=Path, default=OUTLINES_PATH)
    parser.add_argument("--out", type=Path, default=OUT_PATH)
    parser.add_argument("--log-level", default="INFO")
    args = parser.parse_args(argv)
    log.configure(None, args.log_level)
    try:
        bake_regions(args.outlines, args.raw, args.out)
    except OutlineError as exc:
        _log.error("%s", exc)
        return 1
    return 0
