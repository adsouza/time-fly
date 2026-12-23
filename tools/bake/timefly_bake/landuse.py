"""``timefly-bake arrival`` and ``timefly-bake landuse``: the human arrival table and the HYDE
land-use grids (M5 plan, D6; Task 7).

**The arrival table.** Reads the hand-drawn, reviewed ``data/culture/human_arrival_outlines.json``
and writes ``data/culture/human_arrival.json`` (committed; the core compiles it in). Each landmass
has a cited earliest-occupation age (game years) and coarse rings in latitude and longitude.

- **Densify:** an edge longer than :data:`MAX_EDGE_DEG` gets points along it in latitude and
  longitude, so the core's great-circle edges follow the drawn line. Longitudes unwrap along a
  ring, so an edge across the antimeridian takes the short way, and are wrapped back to
  [-180, 180) when written.
- **Rules:** at least three vertices per ring, every bounding cap under 90° (the core's
  point-in-polygon test needs it), an age and a source per landmass, ids unique, and no two
  landmasses overlapping (checked on a :data:`OVERLAP_STEP_DEG` grid of points).

**The land-use grids.** HYDE 3.3 (Klein Goldewijk et al.; CC BY 4.0) at 5 arc minutes, read as
ESRI ASCII grids, become one ``.tfgrid`` per step of :data:`STEPS`: lat-lon, 0.25° (1440 × 720,
row 0 at 89.875° N, column 0 at 179.875° W), four ``u8`` channels:

0. population density, ``round(log10(1 + inhabitants/km²) × DENSITY_SCALE)``, at most 254;
1. cropland share of the cell's land; 2. grazing (pasture and rangeland) share; 3. built-up
   share; each ``round(share × 254)``.

255 means unknown: HYDE's missing value, or a cell with no land (ocean). Each 0.25° cell
aggregates the 3 × 3 HYDE cells in it: areas are summed, density is weighted by land area.
The variable file names are :data:`HYDE_FILES`, checked against HYDE 3.3's zips. The archive's
host answers automated clients with a bot check, so the steps are baked once on the owner's
machine and the output committed in ``crates/timefly/assets/landuse/`` (ruling R21; data/README.md,
Land use).

**Where the grids come from.** ``--hyde`` names a folder holding the grids unpacked, or HYDE's own
zips (``2000BC_lu.zip``, ``2000BC_pop.zip`` and any others) as downloaded: a grid is read from
the plain file if there is one, else straight out of whichever zip in the folder holds a member
of that name, so a year's 700 MB of grids never has to be unpacked to disk (:class:`HydeSource`).
``--hyde`` may be given more than once (say, the year zips in one folder and
``general_files.zip``, which holds the land area, in another). ``--steps`` bakes only the named
steps; ``--skip-missing`` bakes the steps whose grids are all
present and logs the rest. The core blends between whichever steps the manifest lists, so a
skipped step only widens the gap its neighbours bridge.

**The clearing floor (KK09).** HYDE undercounts pre-industrial open land: it spreads its people
over land at roughly mid-20th-century land use per head, so medieval England and Roman Campania
come out mostly wooded, where pollen (REVEALS; Kaplan et al. 2017, *Land* 6, 91) has them largely
open. ``timefly-bake landuse-kk09`` raises each baked step's clearing (cropland + grazing +
built-up) to KK09's land-use fraction where KK09 is higher (:func:`floor_clearing`). KK09
(Kaplan & Krumhardt 2018, doi:10.1594/PANGAEA.893758, CC BY 3.0) covers Europe and its
neighbours (25° W to 88° E, 14° N to 77° N) from 1000 BCE to 1850 CE by decades, at 5′; it is the
European run of the population-to-clearing model behind KK10 (Kaplan, Krumhardt & Zimmermann
2009, *QSR* 28, 3016–3034). Each 0.25° cell takes the mean of its known 5′ cells. The new clearing
is split between cropland and grazing as HYDE splits the land round the cell (evenly where HYDE
farms nothing there),
and HYDE's density and built-up shares are kept. Steps outside KK09's span, and places outside its
grid, stay as HYDE has them. ``tools/bake/scripts/extract_kk09.py`` reads the years needed out of
KK09's 1.1 GB file by HTTP range requests and writes the small ``.npz`` this step reads; neither
file is in the repository.

**The bridge steps (1700, 1800 and 1850 CE).** KK09 ends in 1850 and HYDE's 1900 is not floored,
so after flooring them the same command holds the three steps' cropland and grazing, cell by cell,
between the floored 1600 step and HYDE's 1900 (:func:`bridge_steps`): clearing neither dips after
1600 nor overshoots 1900. Density and built-up stay as HYDE has them.
"""

from __future__ import annotations

import argparse
import hashlib
import itertools
import json
import logging
import math
import zipfile
from pathlib import Path

import numpy as np

from timefly_bake import formats, log
from timefly_bake.log import traced

_log = logging.getLogger(__name__)

REPO = Path(__file__).resolve().parents[3]
OUTLINES_PATH = REPO / "data" / "culture" / "human_arrival_outlines.json"
ARRIVAL_PATH = REPO / "data" / "culture" / "human_arrival.json"
ARRIVAL_VERSION = 1
MAX_EDGE_DEG = 2.0
ROUND_DIGITS = 2
OVERLAP_STEP_DEG = 0.5
PRESENT_YEAR_CE = 2026

#: HYDE time steps used (D6): every 1,000 years from 10,000 BCE to 0, every 100 years to 1700 CE,
#: then 1800, 1850 (for the 1857 stop, 2026-12-13), 1900, 1950, 2000 and 2023. HYDE's labels:
#: ``10000BC``, ``0AD``, ``1700AD``.
STEPS: list[str] = (
    [f"{y}BC" for y in range(10000, 0, -1000)]
    + ["0AD"]
    + [f"{y}AD" for y in range(100, 1800, 100)]
    + ["1800AD", "1850AD", "1900AD", "1950AD", "1990AD", "2023AD"]
)

#: The HYDE files per step, ``{label}`` filled in, plus the per-cell land area (km²).
HYDE_FILES = {
    "popd": "popd_{label}.asc",
    "cropland": "cropland{label}.asc",
    "grazing": "grazing{label}.asc",
    "built": "uopp_{label}.asc",
}
HYDE_LAND_AREA = "maxln_cr.asc"
HYDE_CELLS_PER_DEG = 12
OUT_CELLS_PER_DEG = 4
DENSITY_SCALE = 40.0
UNKNOWN = 255
LANDUSE_VERSION = 1


class ArrivalError(ValueError):
    """The arrival outlines break a rule."""


class HydeError(ValueError):
    """A HYDE grid is missing or malformed."""


# ---------------------------------------------------------------------------------------------
# Steps and ages


@traced
def step_age_years(label: str) -> float:
    """The game age (years before 2026 CE) of a HYDE step: CE n is ``2026 - n`` years ago and
    BCE n is ``2026 + n - 1``; HYDE's ``0AD`` is 1 BCE, 2026 years ago."""
    if label.endswith("BC"):
        return float(PRESENT_YEAR_CE + int(label[:-2]) - 1)
    if label.endswith("AD"):
        return float(PRESENT_YEAR_CE - int(label[:-2]))
    raise ValueError(f"not a HYDE step label: {label!r}")


# ---------------------------------------------------------------------------------------------
# The arrival table


def _unit(lat: float, lon: float) -> tuple[float, float, float]:
    la, lo = math.radians(lat), math.radians(lon)
    return (math.cos(la) * math.cos(lo), math.cos(la) * math.sin(lo), math.sin(la))


@traced
def cap_radius_deg(ring: list[tuple[float, float]]) -> float:
    """The angular radius (°) of the ring's bounding cap about its normalised vertex mean;
    ``ring`` is ``(lat, lon)``."""
    v = [_unit(lat, lon) for lat, lon in ring]
    s = [sum(c[i] for c in v) for i in range(3)]
    norm = math.sqrt(sum(x * x for x in s))
    if norm == 0.0:
        return 180.0
    c = [x / norm for x in s]
    return max(
        math.degrees(math.acos(max(-1.0, min(1.0, sum(c[i] * p[i] for i in range(3))))))
        for p in v
    )


@traced
def unwrap(ring: list[tuple[float, float]]) -> list[tuple[float, float]]:
    """``(lat, lon)`` with each longitude moved by whole turns to within 180° of the last."""
    out: list[tuple[float, float]] = []
    for lat, lon in ring:
        if out:
            prev = out[-1][1]
            lon = prev + ((lon - prev + 180.0) % 360.0 - 180.0)
        out.append((lat, lon))
    return out


@traced
def wrap_lon(lon: float) -> float:
    """``lon`` in [-180, 180)."""
    return (lon + 180.0) % 360.0 - 180.0


@traced
def densify(ring: list[tuple[float, float]], max_edge_deg: float = MAX_EDGE_DEG):
    """Points along every edge longer than ``max_edge_deg`` (straight in latitude and unwrapped
    longitude), closing edge included; ``(lat, lon)`` in, wrapped and rounded out."""
    u = unwrap(ring)
    first = u[0]
    # The closing edge, from the last vertex back to the first, unwrapped from the last.
    closing = unwrap([u[-1], first])[1]
    pts = u + [closing]
    out: list[list[float]] = []
    for a, b in itertools.pairwise(pts):
        steps = max(1, math.ceil(max(abs(b[0] - a[0]), abs(b[1] - a[1])) / max_edge_deg))
        for k in range(steps):
            t = k / steps
            lat = a[0] + (b[0] - a[0]) * t
            lon = wrap_lon(a[1] + (b[1] - a[1]) * t)
            q = [round(lat, ROUND_DIGITS), round(lon, ROUND_DIGITS)]
            if q[1] == 180.0:
                q[1] = -180.0
            if not out or q != out[-1]:
                out.append(q)
    if len(out) > 1 and out[0] == out[-1]:
        out.pop()
    return out


def _inside_planar(lat: float, lon: float, ring: list[list[float]]) -> bool:
    """Even-odd test in unwrapped latitude and longitude (the dense rings' edges are short, so
    this agrees with the core's spherical test away from the edges)."""
    u = unwrap([(p[0], p[1]) for p in ring])
    centre = sum(p[1] for p in u) / len(u)
    x = centre + ((lon - centre + 180.0) % 360.0 - 180.0)
    inside = False
    n = len(u)
    for i in range(n):
        (y1, x1), (y2, x2) = u[i], u[(i + 1) % n]
        if (y1 > lat) != (y2 > lat):
            xc = x1 + (lat - y1) * (x2 - x1) / (y2 - y1)
            if xc > x:
                inside = not inside
    return inside


@traced
def containing(table: dict, lat: float, lon: float) -> list[str]:
    """The ids of the landmasses whose rings hold the point."""
    return [
        m["id"]
        for m in table["landmasses"]
        if any(_inside_planar(lat, lon, ring) for ring in m["polygons"])
    ]


@traced
def validate_arrival(table: dict) -> None:
    """Raise :class:`ArrivalError` unless the table keeps the rules in the module notes."""
    seen: set[str] = set()
    for m in table["landmasses"]:
        mid = m.get("id")
        if not mid or mid in seen:
            raise ArrivalError(f"missing or repeated landmass id {mid!r}")
        seen.add(mid)
        if not (isinstance(m.get("age_years"), (int, float)) and m["age_years"] > 0):
            raise ArrivalError(f"{mid}: no age")
        for key in ("name", "source", "evidence", "year_text"):
            if not str(m.get(key, "")).strip():
                raise ArrivalError(f"{mid}: no {key}")
        if not m["polygons"]:
            raise ArrivalError(f"{mid}: no polygons")
        for ring in m["polygons"]:
            if len(ring) < 3:
                raise ArrivalError(f"{mid}: a ring with fewer than three vertices")
            if cap_radius_deg([tuple(p) for p in ring]) >= 90.0:
                raise ArrivalError(f"{mid}: a ring wider than a hemisphere")
    # Offsets keep the points off the drawn edges, which run through round numbers.
    step = OVERLAP_STEP_DEG
    lats = np.arange(-90.0 + 0.137, 90.0, step)
    lons = np.arange(-180.0 + 0.291, 180.0, step)
    grid_lat, grid_lon = np.meshgrid(lats, lons, indexing="ij")
    owner = np.full(grid_lat.shape, -1, dtype=np.int32)
    for k, m in enumerate(table["landmasses"]):
        mask = np.zeros(grid_lat.shape, dtype=bool)
        for ring in m["polygons"]:
            mask |= _inside_grid(grid_lat, grid_lon, ring)
        clash = mask & (owner >= 0)
        if clash.any():
            i, j = np.argwhere(clash)[0]
            other = table["landmasses"][owner[i, j]]["id"]
            raise ArrivalError(
                f"landmasses overlap at {grid_lat[i, j]:.3f}, {grid_lon[i, j]:.3f}: "
                f"{[other, m['id']]}"
            )
        owner[mask] = k


def _inside_grid(lat: np.ndarray, lon: np.ndarray, ring: list[list[float]]) -> np.ndarray:
    """:func:`_inside_planar` over arrays of points."""
    u = unwrap([(p[0], p[1]) for p in ring])
    centre = sum(p[1] for p in u) / len(u)
    x = centre + ((lon - centre + 180.0) % 360.0 - 180.0)
    inside = np.zeros(lat.shape, dtype=bool)
    n = len(u)
    for i in range(n):
        (y1, x1), (y2, x2) = u[i], u[(i + 1) % n]
        if y1 == y2:
            continue
        lo, hi = min(y1, y2), max(y1, y2)
        rows = (lat[:, 0] >= lo) & (lat[:, 0] < hi)
        if not rows.any():
            continue
        la, xx = lat[rows], x[rows]
        straddles = (y1 > la) != (y2 > la)
        xc = x1 + (la - y1) * (x2 - x1) / (y2 - y1)
        inside[rows] ^= straddles & (xc > xx)
    return inside


@traced
def bake_arrival(outlines: dict) -> dict:
    """The arrival table from the outlines: rings densified, everything else carried over."""
    out = {"version": ARRIVAL_VERSION, "about": outlines["about"], "landmasses": []}
    for m in outlines["landmasses"]:
        rings = [densify([tuple(p) for p in ring]) for ring in m["polygons"]]
        entry = {k: m[k] for k in ("id", "name", "age_years", "year_text", "evidence", "source")}
        entry["polygons"] = rings
        out["landmasses"].append(entry)
    validate_arrival(out)
    return out


@traced
def dump_arrival(table: dict) -> str:
    """One landmass per block and one ring per line, so diffs stay readable."""
    lines = ["{", f'  "version": {table["version"]},', f'  "about": {json.dumps(table["about"])},']
    lines.append('  "landmasses": [')
    for i, m in enumerate(table["landmasses"]):
        lines.append("    {")
        for key in ("id", "name", "age_years", "year_text", "evidence", "source"):
            lines.append(f"      {json.dumps(key)}: {json.dumps(m[key], ensure_ascii=False)},")
        lines.append('      "polygons": [')
        for j, ring in enumerate(m["polygons"]):
            comma = "," if j + 1 < len(m["polygons"]) else ""
            lines.append("        " + json.dumps(ring, separators=(",", ":")) + comma)
        lines.append("      ]")
        lines.append("    }" + ("," if i + 1 < len(table["landmasses"]) else ""))
    lines.append("  ]")
    lines.append("}")
    return "\n".join(lines) + "\n"


# ---------------------------------------------------------------------------------------------
# HYDE grids


@traced
def parse_esri_ascii(text: str) -> tuple[dict, np.ndarray]:
    """An ESRI ASCII grid as ``(header, float64 array)``, the missing value as NaN."""
    lines = text.splitlines()
    header: dict = {}
    i = 0
    while i < len(lines) and lines[i].strip() and lines[i].split()[0][0].isalpha():
        key, value = lines[i].split()[:2]
        header[key.lower()] = float(value)
        i += 1
    for key in ("ncols", "nrows", "xllcorner", "yllcorner", "cellsize"):
        if key not in header:
            raise HydeError(f"ESRI grid without {key}")
    rows, cols = int(header["nrows"]), int(header["ncols"])
    data = np.array(" ".join(lines[i:]).split(), dtype=np.float64)
    if data.size != rows * cols:
        raise HydeError(f"ESRI grid has {data.size} values, not {rows} × {cols}")
    data = data.reshape(rows, cols)
    nodata = header.get("nodata_value")
    if nodata is not None:
        data[data == nodata] = np.nan
    return header, data


def _blocks(a: np.ndarray, f: int) -> np.ndarray:
    h, w = a.shape
    return a.reshape(h // f, f, w // f, f)


@traced
def encode_step(grids: dict[str, np.ndarray], land_km2: np.ndarray, factor: int) -> np.ndarray:
    """The ``(h, w, 4)`` u8 grid for one step from HYDE's fine grids (see the module notes):
    ``grids`` holds ``popd`` (inhabitants/km²) and ``cropland``, ``grazing`` and ``built``
    (km² per cell), ``land_km2`` each fine cell's land area, ``factor`` fine cells per side of an
    output cell."""
    land = np.where(np.isfinite(land_km2), land_km2, 0.0)
    land_b = _blocks(land, factor)
    land_sum = land_b.sum(axis=(1, 3))
    has_land = land_sum > 0.0
    out = np.full((*land_sum.shape, 4), UNKNOWN, dtype=np.uint8)

    def aggregate(values: np.ndarray, weighted: bool) -> tuple[np.ndarray, np.ndarray]:
        b = _blocks(values, factor)
        known = np.isfinite(b) & (land_b > 0.0)
        known_land = np.where(known, land_b, 0.0).sum(axis=(1, 3))
        v = np.where(known, b, 0.0)
        total = (v * land_b).sum(axis=(1, 3)) if weighted else v.sum(axis=(1, 3))
        ok = has_land & (known_land > 0.0)
        with np.errstate(invalid="ignore", divide="ignore"):
            value = total / np.where(ok, known_land, 1.0)
        return value, ok

    density, ok = aggregate(grids["popd"], weighted=True)
    code = np.minimum(254, np.round(np.log10(1.0 + np.maximum(density, 0.0)) * DENSITY_SCALE))
    out[..., 0] = np.where(ok, code, UNKNOWN).astype(np.uint8)
    for ch, name in ((1, "cropland"), (2, "grazing"), (3, "built")):
        share, ok = aggregate(grids[name], weighted=False)
        code = np.round(np.clip(share, 0.0, 1.0) * 254.0)
        out[..., ch] = np.where(ok, code, UNKNOWN).astype(np.uint8)
    return out


@traced
def decode_density(code: int) -> float | None:
    """Inhabitants per km² from a density byte; ``None`` for 255."""
    if code == UNKNOWN:
        return None
    return 10.0 ** (code / DENSITY_SCALE) - 1.0


class HydeSource:
    """The HYDE grids in one or more folders: plain files, and the members of every zip in them,
    found by file name (a member's folders inside the zip are ignored). A plain file wins over a
    member of the same name; two zips holding the same name is an error."""

    def __init__(self, folders: Path | list[Path]):
        self.folders = [folders] if isinstance(folders, Path) else list(folders)
        self.members: dict[str, tuple[Path, str]] = {}
        for zpath in [z for f in self.folders for z in sorted(f.glob("*.zip"))]:
            try:
                names = zipfile.ZipFile(zpath).namelist()
            except zipfile.BadZipFile as exc:
                raise HydeError(f"{zpath.name} is not a readable zip: {exc}") from exc
            for member in names:
                base = member.rsplit("/", 1)[-1]
                if not base:
                    continue
                if base in self.members:
                    raise HydeError(
                        f"{base} is in both {self.members[base][0].name} and {zpath.name}"
                    )
                self.members[base] = (zpath, member)

    def _plain(self, name: str) -> Path | None:
        return next((f / name for f in self.folders if (f / name).is_file()), None)

    def has(self, name: str) -> bool:
        return self._plain(name) is not None or name in self.members

    def read_text(self, name: str) -> str:
        path = self._plain(name)
        if path is not None:
            return path.read_text()
        if name in self.members:
            zpath, member = self.members[name]
            with zipfile.ZipFile(zpath) as z:
                return z.read(member).decode("ascii")
        raise HydeError(f"missing HYDE file {name}")


def _step_files(label: str) -> list[str]:
    return [pattern.format(label=label) for pattern in HYDE_FILES.values()] + [HYDE_LAND_AREA]


@traced
def read_step(hyde: Path | list[Path] | HydeSource, label: str) -> tuple[dict[str, np.ndarray], np.ndarray]:
    """One step's four HYDE grids and the land area, from the folder (or source) ``hyde``."""
    src = hyde if isinstance(hyde, HydeSource) else HydeSource(hyde)
    grids = {}
    for name, pattern in HYDE_FILES.items():
        grids[name] = parse_esri_ascii(src.read_text(pattern.format(label=label)))[1]
    return grids, parse_esri_ascii(src.read_text(HYDE_LAND_AREA))[1]


@traced
def bake_landuse(
    hyde: Path | list[Path],
    out: Path, steps: list[str] | None = None, skip_missing: bool = False
) -> dict:
    """Write ``out/l<label>.tfgrid`` per step and ``out/manifest.json``; return the manifest.
    With ``skip_missing``, a step whose grids aren't all present is logged and left out (at
    least one step must be baked); otherwise it is an error."""
    src = HydeSource(hyde)
    labels = list(steps or STEPS)
    for label in labels:
        step_age_years(label)
    if skip_missing:
        kept = []
        for label in labels:
            missing = [f for f in _step_files(label) if not src.has(f)]
            if missing:
                _log.warning("skipping HYDE step %s: missing %s", label, ", ".join(missing))
            else:
                kept.append(label)
        if not kept:
            raise HydeError("no HYDE step has all its grids")
        labels = kept
    out.mkdir(parents=True, exist_ok=True)
    factor = HYDE_CELLS_PER_DEG // OUT_CELLS_PER_DEG
    entries = []
    for label in labels:
        _log.info("baking HYDE step %s", label)
        grids, land = read_step(src, label)
        data = encode_step(grids, land, factor)
        name = f"l{label}.tfgrid"
        blob = formats.encode_tfgrid("latlon", data)
        (out / name).write_bytes(blob)
        entries.append(
            {
                "label": label,
                "age_years": step_age_years(label),
                "file": name,
                "sha256": hashlib.sha256(blob).hexdigest(),
                "bytes": len(blob),
            }
        )
    manifest = {
        "version": LANDUSE_VERSION,
        "cells_per_deg": OUT_CELLS_PER_DEG,
        "density_scale": DENSITY_SCALE,
        "channels": ["density", "cropland", "grazing", "built"],
        "steps": entries,
    }
    (out / "manifest.json").write_text(json.dumps(manifest, indent=1) + "\n")
    return manifest


# ---------------------------------------------------------------------------------------------
# The clearing floor (KK09)

#: KK09's calendar span (astronomical years: 1 BCE is 0): 2950 BP to 1850 CE, by decades.
KK09_FIRST_YEAR = -1000
KK09_LAST_YEAR = 1850
#: The furthest a HYDE step may sit from the KK09 year it is floored with.
KK09_YEAR_TOLERANCE = 5
#: The cropland share of new clearing where HYDE farms nothing in the cell.
KK09_EVEN_SPLIT = 0.5
#: How far (in 0.25° cells) round a cell HYDE's cropland-to-grazing split is read for its new
#: clearing: 2, a 1.25° square.
KK09_SPLIT_RADIUS = 2
KK09_SOURCE = (
    "KK09, Kaplan & Krumhardt (2018), doi:10.1594/PANGAEA.893758, CC BY 3.0; "
    "method: Kaplan, Krumhardt & Zimmermann (2009), QSR 28, 3016-3034"
)
#: The floored steps between the last pre-industrial step and HYDE's unfloored 1900 that are then
#: held between those two (:func:`bridge_steps`), and the two steps that bound them.
BRIDGE_STEPS = ("1700AD", "1800AD", "1850AD")
BRIDGE_BOUNDS = ("1600AD", "1900AD")
#: The channels a bridge step holds between its bounds: cropland and grazing.
BRIDGE_CHANNELS = (1, 2)


@traced
def step_year(label: str) -> int:
    """A HYDE step's astronomical year: ``0AD`` (1 BCE) is 0, ``1000BC`` is -999."""
    if label.endswith("BC"):
        return 1 - int(label[:-2])
    if label.endswith("AD"):
        return int(label[:-2])
    raise ValueError(f"not a HYDE step label: {label!r}")


@traced
def kk09_to_quarter_degree(code: np.ndarray, lat: np.ndarray, lon: np.ndarray) -> np.ndarray:
    """KK09's land-use fraction (``round(fraction × 254)`` bytes, 255 unknown, on its own 5′
    grid with cell-centre ``lat`` and ``lon``) as the mean of the known fine cells in each 0.25°
    cell of the land-use grid (720 × 1440, row 0 at 90° N); NaN where none is known."""
    rows = np.floor((90.0 - np.asarray(lat, np.float64)) * OUT_CELLS_PER_DEG).astype(np.int64)
    cols = np.floor((np.asarray(lon, np.float64) + 180.0) * OUT_CELLS_PER_DEG).astype(np.int64)
    h, w = 180 * OUT_CELLS_PER_DEG, 360 * OUT_CELLS_PER_DEG
    rows = np.clip(rows, 0, h - 1)
    cols = np.mod(cols, w)
    rr, cc = np.meshgrid(rows, cols, indexing="ij")
    known = code != UNKNOWN
    total = np.zeros((h, w))
    count = np.zeros((h, w))
    np.add.at(total, (rr[known], cc[known]), code[known].astype(np.float64) / 254.0)
    np.add.at(count, (rr[known], cc[known]), 1.0)
    with np.errstate(invalid="ignore", divide="ignore"):
        return np.where(count > 0, total / np.maximum(count, 1.0), np.nan)


def _box_sum(a: np.ndarray, r: int) -> np.ndarray:
    """Each cell's sum over the (2r + 1)² cells round it, wrapping east-west and clipped at the
    poles."""
    padded = np.pad(a, ((r, r), (0, 0)))
    padded = np.concatenate([padded[:, -r:], padded, padded[:, :r]], axis=1) if r else padded
    c = np.cumsum(np.cumsum(padded, axis=0), axis=1)
    c = np.pad(c, ((1, 0), (1, 0)))
    n = 2 * r + 1
    return c[n:, n:] - c[:-n, n:] - c[n:, :-n] + c[:-n, :-n]


@traced
def floor_clearing(grid: np.ndarray, cleared: np.ndarray) -> np.ndarray:
    """``grid`` (a step, ``(h, w, 4)`` bytes) with each cell's clearing (cropland + grazing +
    built, at most 254) raised to ``cleared`` (a fraction, NaN where unknown) where it is lower.
    The new clearing goes to cropland and grazing in HYDE's proportion over the cells within
    :data:`KK09_SPLIT_RADIUS` of the cell (HYDE's own split can be odd cell by cell: by Pompeii it
    grazes 39 parts to 1 of crops), or evenly (:data:`KK09_EVEN_SPLIT`) where HYDE farms nothing
    there; density and built-up are kept, and so is every cell where a share is unknown. Worked in
    bytes, so a floored cell needs nothing more and applying it twice changes nothing."""
    out = grid.copy()
    crop, graze, built = (grid[..., ch].astype(np.int64) for ch in (1, 2, 3))
    known = (crop != UNKNOWN) & (graze != UNKNOWN) & (built != UNKNOWN) & np.isfinite(cleared)
    target = np.round(np.clip(np.nan_to_num(cleared), 0.0, 1.0) * 254.0).astype(np.int64)
    have = np.minimum(254, crop + graze + built)
    extra = np.where(known, np.maximum(0, target - have), 0)
    shares_known = (crop != UNKNOWN) & (graze != UNKNOWN)
    crop_sum = _box_sum(np.where(shares_known, crop, 0), KK09_SPLIT_RADIUS)
    graze_sum = _box_sum(np.where(shares_known, graze, 0), KK09_SPLIT_RADIUS)
    farmed = crop_sum + graze_sum
    with np.errstate(invalid="ignore", divide="ignore"):
        ratio = np.where(farmed > 0, crop_sum / np.maximum(farmed, 1), KK09_EVEN_SPLIT)
    add_crop = np.round(extra * ratio).astype(np.int64)
    out[..., 1] = np.where(extra > 0, crop + add_crop, crop).astype(np.uint8)
    out[..., 2] = np.where(extra > 0, graze + extra - add_crop, graze).astype(np.uint8)
    return out


@traced
def apply_kk09(landuse_dir: Path, kk09: dict, scenario: str) -> dict:
    """Floor the clearing of every step in ``landuse_dir`` that KK09 covers (within
    :data:`KK09_YEAR_TOLERANCE` years) with KK09's ``scenario``; rewrite those steps and the
    manifest (hashes, sizes and a ``clearing_floor`` note); return the manifest. ``kk09`` holds
    ``years`` (astronomical), ``lat``, ``lon`` and the scenario's ``(years, lat, lon)`` bytes,
    as ``tools/bake/scripts/extract_kk09.py`` writes them."""
    if scenario not in kk09:
        raise HydeError(f"KK09 has no scenario {scenario!r}")
    years = [int(y) for y in kk09["years"]]
    data = kk09[scenario]
    manifest = json.loads((landuse_dir / "manifest.json").read_text())
    floored = []
    # A bridge step was floored before it was held: flooring it again would undo the hold.
    already_bridged = set(manifest.get("bridge", {}).get("steps", []))
    for entry in manifest["steps"]:
        year = step_year(entry["label"])
        if not KK09_FIRST_YEAR - KK09_YEAR_TOLERANCE <= year <= KK09_LAST_YEAR:
            continue
        if entry["label"] in already_bridged:
            floored.append(entry["label"])
            continue
        k = min(range(len(years)), key=lambda i: abs(years[i] - year))
        if abs(years[k] - year) > KK09_YEAR_TOLERANCE:
            raise HydeError(f"KK09 has no year near {entry['label']} ({year})")
        path = landuse_dir / entry["file"]
        _, grid = formats.read_tfgrid(path)
        cleared = kk09_to_quarter_degree(data[k], kk09["lat"], kk09["lon"])
        blob = formats.encode_tfgrid("latlon", floor_clearing(grid, cleared))
        path.write_bytes(blob)
        entry["sha256"] = hashlib.sha256(blob).hexdigest()
        entry["bytes"] = len(blob)
        floored.append(entry["label"])
        _log.info("floored %s with KK09 %s at %d", entry["label"], scenario, years[k])
    if not floored:
        raise HydeError("no land-use step falls in KK09's span")
    manifest["clearing_floor"] = {"source": KK09_SOURCE, "scenario": scenario, "steps": floored}
    (landuse_dir / "manifest.json").write_text(json.dumps(manifest, indent=1) + "\n")
    return bridge_steps(landuse_dir)


@traced
def clamp_between(grid: np.ndarray, older: np.ndarray, younger: np.ndarray) -> np.ndarray:
    """``grid`` with each cell's :data:`BRIDGE_CHANNELS` held between that cell's values in
    ``older`` and ``younger`` (whichever is lower to whichever is higher), where all three are
    known; every other value is kept. Clamping twice changes nothing."""
    out = grid.copy()
    for ch in BRIDGE_CHANNELS:
        x, a, b = (g[..., ch].astype(np.int64) for g in (grid, older, younger))
        known = (x != UNKNOWN) & (a != UNKNOWN) & (b != UNKNOWN)
        held = np.clip(x, np.minimum(a, b), np.maximum(a, b))
        out[..., ch] = np.where(known, held, x).astype(np.uint8)
    return out


@traced
def bridge_steps(landuse_dir: Path) -> dict:
    """Hold each :data:`BRIDGE_STEPS` step in ``landuse_dir`` between the :data:`BRIDGE_BOUNDS`
    steps, cell by cell (:func:`clamp_between`); rewrite them and the manifest (hashes, sizes and
    a ``bridge`` note); return the manifest. Unfloored, HYDE's 1800 and 1850 CE would dip below the
    floored 1600 step in Europe by a third; floored, they overshoot HYDE's (unfloored) 1900 by up
    to a quarter. Held between the two, they lie between their neighbours in every cell. The
    command floors a bridge step once: :func:`apply_kk09` leaves the steps the ``bridge`` note
    lists as they are. A manifest with no bridge step is returned unchanged."""
    manifest = json.loads((landuse_dir / "manifest.json").read_text())
    by_label = {e["label"]: e for e in manifest["steps"]}
    bridged = [label for label in BRIDGE_STEPS if label in by_label]
    if not bridged:
        return manifest
    missing = [label for label in BRIDGE_BOUNDS if label not in by_label]
    if missing:
        raise HydeError(f"bridging {', '.join(bridged)} needs the {', '.join(missing)} step")
    older, younger = (
        formats.read_tfgrid(landuse_dir / by_label[label]["file"])[1] for label in BRIDGE_BOUNDS
    )
    for label in bridged:
        entry = by_label[label]
        path = landuse_dir / entry["file"]
        _, grid = formats.read_tfgrid(path)
        blob = formats.encode_tfgrid("latlon", clamp_between(grid, older, younger))
        path.write_bytes(blob)
        entry["sha256"] = hashlib.sha256(blob).hexdigest()
        entry["bytes"] = len(blob)
        _log.info("held %s between %s and %s", label, *BRIDGE_BOUNDS)
    manifest["bridge"] = {
        "steps": bridged,
        "between": list(BRIDGE_BOUNDS),
        "channels": ["cropland", "grazing"],
    }
    (landuse_dir / "manifest.json").write_text(json.dumps(manifest, indent=1) + "\n")
    return manifest


# ---------------------------------------------------------------------------------------------
# Entry points


@traced
def arrival_main(argv=None) -> int:
    """``timefly-bake arrival [--outlines PATH] [--out PATH]``."""
    parser = argparse.ArgumentParser(prog="timefly-bake arrival", description=__doc__)
    parser.add_argument("--outlines", type=Path, default=OUTLINES_PATH)
    parser.add_argument("--out", type=Path, default=ARRIVAL_PATH)
    parser.add_argument("--log-level", default="INFO")
    args = parser.parse_args(argv)
    log.configure(None, args.log_level)
    try:
        table = bake_arrival(json.loads(args.outlines.read_text()))
    except ArrivalError as exc:
        _log.error("%s", exc)
        return 1
    args.out.write_text(dump_arrival(table))
    return 0


@traced
def landuse_main(argv=None) -> int:
    """``timefly-bake landuse --hyde DIR [--hyde DIR ...] --out DIR [--steps A,B,...] [--skip-missing]``."""
    parser = argparse.ArgumentParser(prog="timefly-bake landuse", description=__doc__)
    parser.add_argument(
        "--hyde",
        type=Path,
        action="append",
        required=True,
        help="a folder of HYDE grids, unpacked or as HYDE's zips (may be given more than once)",
    )
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument(
        "--steps", default=None, help="comma-separated step labels (default: every step)"
    )
    parser.add_argument(
        "--skip-missing", action="store_true", help="leave out steps whose grids are missing"
    )
    parser.add_argument("--log-level", default="INFO")
    args = parser.parse_args(argv)
    log.configure(None, args.log_level)
    steps = [s.strip() for s in args.steps.split(",") if s.strip()] if args.steps else None
    try:
        bake_landuse(args.hyde, args.out, steps, args.skip_missing)
    except ValueError as exc:  # HydeError, or a bad step label
        _log.error("%s", exc)
        return 1
    return 0


@traced
def kk09_main(argv=None) -> int:
    """``timefly-bake landuse-kk09 --kk09 FILE.npz --scenario NAME [--landuse DIR]``."""
    parser = argparse.ArgumentParser(prog="timefly-bake landuse-kk09", description=__doc__)
    parser.add_argument("--kk09", type=Path, required=True, help="extract_kk09.py's .npz")
    parser.add_argument("--scenario", required=True, help="the KK09 land_use variable to use")
    parser.add_argument("--landuse", type=Path, default=REPO / "crates/timefly/assets/landuse")
    parser.add_argument("--log-level", default="INFO")
    args = parser.parse_args(argv)
    log.configure(None, args.log_level)
    try:
        with np.load(args.kk09) as z:
            kk09 = {k: z[k] for k in z.files if k != "info"}
        apply_kk09(args.landuse, kk09, args.scenario)
    except (OSError, ValueError) as exc:
        _log.error("%s", exc)
        return 1
    return 0
