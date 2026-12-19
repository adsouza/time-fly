"""Find clashes with the same ground-level street strips as timefly_settlement/src/roads.rs."""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


from functools import cache
import json
from pathlib import Path
import struct

import numpy as np
import shapely
import zstandard
from shapely.affinity import rotate

import modern_road_codec

ROOT = Path(__file__).resolve().parents[2]
LARGE_M2 = 2500
MIN_COVERAGE = 0.60


@cache
def _road_index():
    return json.loads((ROOT / "data/roads/modern/index.json").read_bytes())


def _segments(region):
    def overlaps(bounds):
        w, s, e, n, start, end = bounds
        return (
            w <= region[2]
            and e >= region[0]
            and s <= region[3]
            and n >= region[1]
            and start <= 2026 < end
        )

    for i, extent in enumerate(_road_index()):
        if not overlaps(extent):
            continue
        data = (ROOT / f"crates/timefly/assets/modern-roads/{i}.rds").read_bytes()
        magic, n = struct.unpack_from("<4sI", data)
        if magic != b"TRD1":
            raise ValueError("unexpected modern road pack")
        offset = 8 + n * 4
        for length in struct.unpack_from(f"<{n}I", data, 8):
            end = offset + length
            if overlaps(struct.unpack_from("<4i2d", data, offset)):
                rows = modern_road_codec.decode(
                    zstandard.decompress(data[offset + 32 : end])
                )
                for _, _, _, width, _, crossing, _, path, points in rows:
                    if width > 0 and not path and crossing not in (1, 2):
                        for a, b in zip(points, points[1:]):
                            if a != b:
                                yield *a, *b, width
            offset = end


@traced
def streets(footprints, origin, scale):
    # The road pack bounds cover centrelines. Include nearby strips whose
    # centreline lies just outside a candidate's envelope.
    region = shapely.total_bounds(footprints) + [-50, -50, 50, 50]
    region = (region.reshape(2, 2) / scale + origin).ravel() * 1e7
    segments = np.asarray(list(_segments(region)))
    if not len(segments):
        return shapely.STRtree([])
    a = (segments[:, :2] * 1e-7 - origin) * scale
    b = (segments[:, 2:4] * 1e-7 - origin) * scale
    d = b - a
    side = (
        d[:, ::-1]
        * [-1, 1]
        * (segments[:, 4] / (2 * np.linalg.norm(d, axis=1)))[:, None]
    )
    return shapely.STRtree(
        shapely.polygons(np.stack([a - side, a + side, b + side, b - side], axis=1))
    )


@traced
def rectangles(rows, origin, scale):
    """Decode packed centres and half axes in the survey's local metre frame."""
    centres = (np.stack([rows["lon"], rows["lat"]], axis=1) * 1e-7 - origin) * scale
    angle = np.radians(rows["bearing"] * 0.1)
    axis = np.stack([np.sin(angle), np.cos(angle)], axis=1)
    u = axis * (rows["a"][:, None] * 0.1)
    v = axis[:, ::-1] * [-1, 1] * (rows["b"][:, None] * 0.1)
    return shapely.polygons(
        centres[:, None, :] + np.stack([-u - v, u - v, u + v, -u + v], axis=1)
    )


def _largest(free):
    """Largest free rectangle at least two cells across in each direction."""
    # For each pair of rows, the minimum run ending at this column over
    # all those rows gives the widest possible rectangle ending here.
    y, x = free.shape
    col = np.arange(1, x + 1)
    runs = col - np.maximum.accumulate(np.where(free, 0, col), axis=1)
    runs[runs < 2] = 0
    best = 0
    bounds = None
    for start in range(y - 1):
        if not runs[start].any():
            continue
        widths = np.minimum.accumulate(runs[start:], axis=0)[1:]
        area = widths * np.arange(2, y - start + 1)[:, None]
        index = area.argmax()
        if area.flat[index] > best:
            best = area.flat[index]
            dy, end = divmod(index, x)
            bounds = (end + 1 - widths.flat[index], start, end + 1, start + dy + 2)
    return best, bounds


@traced
def pack(poly, step, limit=None, *, inset=0):
    """Pack facade-aligned wings. Keep the grid bounded for very large sites."""
    x0, y0, x1, y1 = poly.bounds
    xs = np.arange(x0 + step / 2, x1, step)
    ys = np.arange(y0 + step / 2, y1, step)
    x, y = np.meshgrid(xs, ys)
    if inset:
        poly = poly.buffer(-inset)
    shapely.prepare(poly)
    free = shapely.covers(poly, shapely.box(x, y, x + step, y + step))
    wings = []
    while limit is None or len(wings) < limit:
        best, bounds = _largest(free)
        if best * step**2 < 90:
            break
        a, i, b, j = bounds
        free[i:j, a:b] = False
        wings.append(shapely.box(xs[a], ys[i], xs[b - 1] + step, ys[j - 1] + step))
    return wings


@traced
def recover(shape, proxy, bearing, tree):
    """Fit only where the simplified rectangle runs into a street."""
    # Include streets in the original recesses even if they miss the
    # simplified rectangle, and vice versa. Ignore rounding grazes and
    # substantial conflicts already present in the original footprint.
    ids = tree.query(shapely.box(*shapely.total_bounds([shape, proxy])))
    cut = shapely.union_all(tree.geometries[np.sort(ids)])
    if proxy.difference(shape).intersection(cut).area < 0.5:
        return []
    usable = shape.difference(cut)
    if usable.area < 0.95 * shape.area:
        return []

    angle = 90 - bearing
    rotated = rotate(usable, -angle, origin=(0, 0))
    x0, y0, x1, y1 = rotated.bounds
    # Bound the search and the number of extra volumes for a single site.
    # Keep whole cells inset for angle, extent and coordinate rounding.
    span = max(x1 - x0, y1 - y0)
    step = max(1.8, span / 60)
    poly = rotated.buffer(-max(0.5, span * 0.002))
    if poly.is_empty:
        return []
    result = pack(poly, step, 12)
    if sum(r.area for r in result) < shape.area * MIN_COVERAGE:
        return []
    return [rotate(r, angle, origin=(0, 0)) for r in result]
