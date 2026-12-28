"""Measure the sections of a skyline plan's mapped buildings from public lidar.

The building maps give each building one height. A tower with a lower wing along the avenue has
one outline and its tower's height, so every piece `bake_skylines` cuts from it stood as tall as
the tower. This step reads the lidar survey the plan names (`lidar` in `skylines.json`), lays
its highest returns on a 1 m grid over each building and cuts the building where the roof steps.

- `tree` splits the outline's bounding box with straight cuts along the building's own axes, each
  where it best separates one height from another. Ground outside the outline counts as height 0,
  so the same cuts find an L's inner corner.
- A building keeps its old pieces unless the sections fit the survey clearly better (`better`),
  and where the survey's tallest section is far from the recorded height: the building is then
  newer than the survey, or its record is wrong, and the lidar cannot tell which.
- The tallest section keeps the recorded height. The others take the survey's.
- A building with mapped parts keeps its old pieces, as the present-day survey draws the parts.
"""

import base64
import http.client
import io
import json
import math
import sys
import urllib.request
from collections import Counter
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path

import numpy as np
import shapely

_BAKE = str(Path(__file__).resolve().parents[1] / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402

# One rectangle of `footprints.rectangles_dm`. The bearing's high bit joins a row to the building
# of the row before it.
RECORD = np.dtype([("u", "<i4"), ("v", "<i4"), ("a", "<u2"), ("b", "<u2"), ("yaw", "<u2"), ("height", "<u2")])
JOINED = 0x8000

# The surveyed surface's cells, and the finer ones the cuts are placed on (m).
SURFACE_M = 1.0
CELL_M = 0.5
GROUND_CELL_M = 10
# The narrowest section kept, and the narrowest strip a cut may set aside to be dropped (m).
SECTION_M = 4.0
STRIP_M = 1.5
MAX_SECTIONS = 12
# A cut must explain this much of the squared height (m⁴), and this share of the building's own:
# about 60 m² of roof standing 10 m off the rest.
CUT_M4 = 6000.0
CUT_SHARE = 0.004
# Sections closer in height than this (m), a storey, are one roof.
STOREY_M = 3.0
# The smallest outline measured (m²), and the least share of it the survey must have seen.
LEAST_M2 = 100.0
LEAST_SEEN = 0.7
# A section's box this full of its building stands as it is.
FILLED = 0.93
# The sections replace the old pieces when those miss the surveyed roof by more than this on
# average (m), and the sections by at most this share of it.
WORST_M = 3.0
BETTER = 0.6
# The survey and the record speak of the same building when their heights agree this closely.
SAME_BUILDING = 0.25


def _integral(a):
    return np.pad(a.cumsum(0).cumsum(1), ((1, 0), (1, 0)))


def _box_sum(i, x0, y0, x1, y1):
    return i[y1, x1] - i[y0, x1] - i[y1, x0] + i[y0, x0]


@traced
def tree(h, narrowest, limit=MAX_SECTIONS):
    """The boxes (x0, y0, x1, y1), in cells of `h`, that best split its heights: greedily, one
    straight cut at a time, each no nearer than `narrowest` cells to its box's edges."""
    total, square = _integral(h), _integral(h * h)

    def spread(x0, y0, x1, y1):
        n = (x1 - x0) * (y1 - y0)
        return _box_sum(square, x0, y0, x1, y1) - _box_sum(total, x0, y0, x1, y1) ** 2 / n

    def cut(x0, y0, x1, y1):
        whole, best = spread(x0, y0, x1, y1), (0.0, None)
        for axis, (lo, hi) in enumerate(((x0, x1), (y0, y1))):
            at = np.arange(lo + narrowest, hi - narrowest + 1)
            if not len(at):
                continue
            if axis == 0:
                gain = whole - spread(x0, y0, at, y1) - spread(at, y0, x1, y1)
            else:
                gain = whole - spread(x0, y0, x1, at) - spread(x0, at, x1, y1)
            k = int(gain.argmax())
            if gain[k] > best[0]:
                best = (float(gain[k]), (axis, int(at[k])))
        return best

    whole = (0, 0, h.shape[1], h.shape[0])
    least = max(CUT_M4 / CELL_M**2, CUT_SHARE * _box_sum(square, *whole))
    boxes = [(whole, cut(*whole))]
    while len(boxes) < limit:
        i = max(range(len(boxes)), key=lambda i: boxes[i][1][0])
        (x0, y0, x1, y1), (gain, where) = boxes[i]
        if where is None or gain < least:
            break
        axis, at = where
        halves = [(x0, y0, at, y1), (at, y0, x1, y1)] if axis == 0 else [(x0, y0, x1, at), (x0, at, x1, y1)]
        boxes[i : i + 1] = [(b, cut(*b)) for b in halves]
    return [box for box, _ in boxes]


def _merged(sections):
    """Join neighbours of one height that make a rectangle together."""
    sections = list(sections)
    i = 0
    while i < len(sections):
        for j in range(i + 1, len(sections)):
            (ax0, ay0, ax1, ay1, ah), (bx0, by0, bx1, by1, bh) = sections[i], sections[j]
            beside = ay0 == by0 and ay1 == by1 and (ax1 == bx0 or bx1 == ax0)
            above = ax0 == bx0 and ax1 == bx1 and (ay1 == by0 or by1 == ay0)
            if abs(ah - bh) < STOREY_M and (beside or above):
                a, b = (ax1 - ax0) * (ay1 - ay0), (bx1 - bx0) * (by1 - by0)
                joined = min(ax0, bx0), min(ay0, by0), max(ax1, bx1), max(ay1, by1)
                sections[i] = (*joined, (a * ah + b * bh) / (a + b))
                del sections[j]
                i = -1
                break
        i += 1
    return sections


def _drawn(shape, sections):
    out = np.zeros(shape)
    for x0, y0, x1, y1, height in sections:
        box = out[y0:y1, x0:x1]
        np.maximum(box, height, out=box)
    return out


@traced
def sections(h, inside):
    """The sections (x0, y0, x1, y1, height), in cells, of a roof `h` (0 outside `inside`)."""
    least = round(SECTION_M / CELL_M)
    best = None
    for narrowest in (SECTION_M, STRIP_M):
        found = []
        for x0, y0, x1, y1 in tree(h, round(narrowest / CELL_M)):
            seen = inside[y0:y1, x0:x1]
            if min(x1 - x0, y1 - y0) >= least and seen.mean() >= 0.5:
                found.append((x0, y0, x1, y1, float(np.median(h[y0:y1, x0:x1][seen]))))
        found = [s for s in _merged(found) if s[4] >= STOREY_M]
        miss = np.abs(_drawn(h.shape, found) - h).mean()
        if best is None or miss < best[0]:
            best = miss, found
    return best[1]


@traced
def better(old_miss, new_miss):
    """Whether sections that miss the roof by `new_miss` (m) replace pieces that miss it by
    `old_miss`."""
    return old_miss > WORST_M and new_miss <= BETTER * old_miss


@traced
def measure(local, height, old, roof_at, fit):
    """The sections (x, y, half x, half y, height) of the outline `local`, in its own axes, or
    None to keep its `old` pieces (x, y, half x, half y). `roof_at(x, y)` is the surveyed roof
    above the ground, NaN where unseen. `height` is the recorded one, if any. `fit(polygon)` gives
    the rectangles (x, y, half x, half y) of a part a section's box covers badly."""
    if local.area < LEAST_M2:
        return None
    x0, y0, x1, y1 = local.bounds
    nx, ny = math.ceil((x1 - x0) / CELL_M), math.ceil((y1 - y0) / CELL_M)
    x = x0 + (np.arange(nx) + 0.5) * CELL_M
    y = y0 + (np.arange(ny) + 0.5) * CELL_M
    xx, yy = np.meshgrid(x, y)
    inside = shapely.contains_xy(local, xx, yy)
    roof = roof_at(xx, yy)
    seen = inside & np.isfinite(roof)
    if not inside.any() or seen.sum() < LEAST_SEEN * inside.sum():
        return None
    # A gap in the returns, often a glass roof, takes the building's own middle height.
    h = np.where(inside, np.where(seen, roof, np.median(roof[seen])), 0.0).clip(min=0.0)
    found = sections(h, inside)
    if not found:
        return None
    top = max(s[4] for s in found)
    if height is not None and abs(top - height) > SAME_BUILDING * height:
        return None
    recorded = height if height is not None else top
    new = []
    for a, b, c, d, z in found:
        # A roof within a storey of the tallest is the one the record measures.
        z = recorded if top - z < STOREY_M else z
        box = x0 + a * CELL_M, y0 + b * CELL_M, x0 + c * CELL_M, y0 + d * CELL_M
        if inside[b:d, a:c].mean() >= FILLED:
            half = (box[2] - box[0]) / 2, (box[3] - box[1]) / 2
            new.append((box[0] + half[0], box[1] + half[1], *half, z))
        else:
            # Round a courtyard or a slant, keep to the outline.
            new.extend((*r, z) for r in fit(local.intersection(shapely.box(*box))))

    def miss(pieces):
        out = np.zeros_like(h)
        for cx, cy, hx, hy, z in pieces:
            out[(abs(xx - cx) < hx) & (abs(yy - cy) < hy)] = z
        return np.abs(out - h).mean()

    return new if better(miss([(*r, recorded) for r in old]), miss(new)) else None


class Lidar:
    """An Entwine point tile survey in Web Mercator, such as those of USGS's public lidar."""

    def __init__(self, config):
        self.url = config["url"].rstrip("/")
        self.depth = config["depth"]
        self.ground = config["ground_classes"]
        self.noise = config["noise_classes"]
        about = json.loads(self._get("ept.json"))
        if about["srs"].get("horizontal") != "3857" or about["dataType"] != "laszip":
            raise ValueError(f"{self.url}: not a Web Mercator laszip survey")
        self.origin = about["bounds"][:3]
        self.span = about["bounds"][3] - about["bounds"][0]

    def _get(self, path):
        for attempt in range(4):
            try:
                with urllib.request.urlopen(f"{self.url}/{path}", timeout=60) as r:
                    return r.read()
            except (OSError, http.client.HTTPException):
                if attempt == 3:
                    raise

    def tiles(self, wanted):
        """The tiles down to `depth` whose (w, s, e, n) box, in Mercator metres, is `wanted`."""
        counts, read, out, todo = {}, set(), [], ["0-0-0-0"]
        while todo:
            key = todo.pop()
            if key not in counts or (counts[key] == -1 and key not in read):
                read.add(key)
                counts.update(json.loads(self._get(f"ept-hierarchy/{key}.json")))
            d, x, y, z = map(int, key.split("-"))
            side = self.span / 2**d
            w, s = self.origin[0] + x * side, self.origin[1] + y * side
            if not wanted((w, s, w + side, s + side)):
                continue
            out.append(key)
            if d < self.depth:
                kids = (f"{d + 1}-{2 * x + i}-{2 * y + j}-{2 * z + k}" for i in (0, 1) for j in (0, 1) for k in (0, 1))
                todo.extend(k for k in kids if counts.get(k))
        return out

    def points(self, key):
        """A tile's longitude, latitude and height (m), and which are ground."""
        import laspy

        las = laspy.read(io.BytesIO(self._get(f"ept-data/{key}.laz")))
        kind = np.asarray(las.classification)
        keep = ~np.isin(kind, self.noise)
        r = 6378137.0
        lon = np.degrees(np.asarray(las.x)[keep] / r)
        lat = np.degrees(2 * np.arctan(np.exp(np.asarray(las.y)[keep] / r)) - math.pi / 2)
        return np.c_[lon, lat], np.asarray(las.z)[keep], np.isin(kind[keep], self.ground)


class Surface:
    """The survey's highest return in each 1 m cell of the plan's frame, and its ground."""

    def __init__(self, origin, shape):
        self.origin = origin
        self.top = np.full(shape, -np.inf, np.float32)
        coarse = tuple(math.ceil(n / GROUND_CELL_M) for n in shape)
        self._sum, self._count = np.zeros(coarse), np.zeros(coarse)

    def add(self, uv, z, ground):
        cell = np.floor((uv - self.origin) / SURFACE_M).astype(np.int64)
        rows, columns = self.top.shape
        # Birds, cranes' cables and returns from under the street stand far off any real height.
        ok = ((cell >= 0) & (cell < [columns, rows])).all(axis=1) & (z > -10) & (z < 600)
        cell, z, ground = cell[ok], z[ok], ground[ok]
        np.maximum.at(self.top.reshape(-1), cell[:, 1] * columns + cell[:, 0], z.astype(np.float32))
        wide = self._sum.shape[1]
        at = (cell[ground] // GROUND_CELL_M) @ [1, wide]
        self._sum += np.bincount(at, z[ground], self._sum.size).reshape(self._sum.shape)
        self._count += np.bincount(at, minlength=self._sum.size).reshape(self._sum.shape)

    def finish(self):
        """The cells no return fell in become NaN, and the ground's sums its mean levels."""
        self.top[~np.isfinite(self.top)] = np.nan
        with np.errstate(invalid="ignore", divide="ignore"):
            self.ground = self._sum / self._count

    def ground_near(self, u, v, reach):
        """The typical ground level within `reach` metres of (u, v), or NaN."""
        i, j = (int((p - o) // GROUND_CELL_M) for p, o in zip((u, v), self.origin))
        r = math.ceil(reach / GROUND_CELL_M) + 2
        near = self.ground[max(0, j - r) : j + r + 1, max(0, i - r) : i + r + 1]
        near = near[np.isfinite(near)]
        return float(np.median(near)) if len(near) else math.nan

    def roof(self, u, v):
        i, j = (np.floor((p - o) / SURFACE_M).astype(int) for p, o in zip((u, v), self.origin))
        rows, columns = self.top.shape
        ok = (i >= 0) & (i < columns) & (j >= 0) & (j < rows)
        return np.where(ok, self.top[j.clip(0, rows - 1), i.clip(0, columns - 1)], np.nan)


@traced
def surface(plan, frame, baked, outlines, cache=None):
    """The plan's lidar over its grid, reading only tiles near `outlines` (lon, lat)."""
    kept = cache and Path(cache) / f"{plan['id']}-lidar.npz"
    if kept and kept.exists():
        out = Surface(np.array([baked["u0_m"], baked["v0_m"]]), (1, 1))
        with np.load(kept) as saved:
            out.top, out.ground = saved["top"], saved["ground"]
        return out
    lidar = Lidar(plan["lidar"])
    boxes = shapely.bounds(outlines)
    x = np.radians(boxes[:, [0, 2]]) * 6378137.0
    y = np.log(np.tan(np.pi / 4 + np.radians(boxes[:, [1, 3]]) / 2)) * 6378137.0
    near = shapely.STRtree(shapely.box(x[:, 0] - 60, y[:, 0] - 60, x[:, 1] + 60, y[:, 1] + 60))
    keys = lidar.tiles(lambda box: len(near.query(shapely.box(*box))) > 0)
    cell = baked["cell_m"]
    out = Surface(
        np.array([baked["u0_m"], baked["v0_m"]]),
        (round(baked["rows"] * cell / SURFACE_M), round(baked["columns"] * cell / SURFACE_M)),
    )

    def load(key):
        lonlat, z, ground = lidar.points(key)
        return frame.uv(lonlat), z, ground

    with ThreadPoolExecutor(12) as pool:
        for done in as_completed([pool.submit(load, key) for key in keys]):
            out.add(*done.result())
    out.finish()
    if kept:
        np.savez(kept, top=out.top, ground=out.ground)
    return out


@traced
def unpack(footprints):
    return np.frombuffer(base64.b64decode(footprints["rectangles_dm"]), RECORD)


@traced
def join(rows, buildings):
    """`rows` again, with each of `buildings`, its old rows and those that replace them, in one
    run: tallest piece first, the rest marked as joined to it. Rows of no building stay single, as
    do those of a building whose old rows are not all there."""
    left = Counter(rows.tolist())
    runs = []
    for old, new in buildings:
        if any(left.get(row, 0) < n for row, n in Counter(old).items()):
            continue
        for row in old:
            left[row] -= 1
        first, *rest = sorted(new, key=lambda r: (-r[5], -r[2] * r[3], r))
        runs.append([first, *((*r[:4], r[4] | JOINED, r[5]) for r in rest)])
    runs.extend([row] for row, n in left.items() for _ in range(n))
    runs.sort()
    return np.array([row for run in runs for row in run], RECORD)
