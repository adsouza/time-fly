"""``timefly-bake sites``: a documented site table into the core's compiled site list.

Reads a cited site table such as ``data/culture/sites/indus.csv`` (M5 plan D7, O15) and writes
the JSON the core compiles in (``data/culture/sites/indus.json``). One row per site:

- ``name``: the site's usual name, unique in the table.
- ``lat``, ``lon``: decimal degrees (WGS84).
- ``area_ha``: the excavated or surveyed extent, in hectares.
- ``phases_bce``: occupation phases as ``start-end`` years BCE, older first, separated by ``;``
  (``3200-2600;2600-1900``). ``EH``, ``MH`` and ``LH`` stand for Possehl's (2002) Early
  (3200-2600), Mature (2600-1900) and Late (1900-1300) Harappan when no report dates the site
  more closely.
- ``culture``: the culture whose kit it builds with (``Harappan``).
- ``source``: the keys of the sources in ``sites/README.md`` for its coordinates, area and dates.

Every row needs coordinates in range, a positive area, at least one phase (start no later than
end) and a source; the bake refuses the table otherwise, naming the row.
"""

from __future__ import annotations

import argparse
import csv
import io
import json
import logging
import subprocess
import sys
from pathlib import Path

from timefly_bake import log
from timefly_bake.log import traced

_log = logging.getLogger(__name__)

SITES_VERSION = 1
COLUMNS = ("name", "lat", "lon", "area_ha", "phases_bce", "culture", "source")
# Possehl (2002)'s default phases, years BCE.
NAMED_PHASES = {"EH": (3200, 2600), "MH": (2600, 1900), "LH": (1900, 1300)}


class SitesError(ValueError):
    """A row of the site table is malformed (bad coordinates, no area, no phase, no source)."""


@traced
def parse_phases(text: str) -> list[list[float]]:
    """The phases of a ``phases_bce`` cell, as ``[start, end]`` years BCE, in the cell's order."""
    phases = []
    for part in (p.strip() for p in text.split(";")):
        if not part:
            continue
        if part in NAMED_PHASES:
            start, end = NAMED_PHASES[part]
        else:
            bits = part.split("-")
            if len(bits) != 2:
                raise SitesError(f"phase {part!r} is not start-end")
            try:
                start, end = float(bits[0]), float(bits[1])
            except ValueError as exc:
                raise SitesError(f"phase {part!r} is not start-end") from exc
        if start < end:
            raise SitesError(f"phase {part!r} ends before it starts")
        phases.append([float(start), float(end)])
    if not phases:
        raise SitesError("no phase")
    return phases


@traced
def read_table(csv_text: str) -> list[dict]:
    """The checked sites of a table, in its row order."""
    reader = csv.DictReader(io.StringIO(csv_text))
    if tuple(reader.fieldnames or ()) != COLUMNS:
        raise SitesError(f"columns {reader.fieldnames} are not {list(COLUMNS)}")
    sites = []
    names = set()
    for row_no, row in enumerate(reader, start=2):
        name = (row["name"] or "").strip()
        where = f"row {row_no} ({name or 'unnamed'})"
        if not name:
            raise SitesError(f"{where}: no name")
        if name in names:
            raise SitesError(f"{where}: a second row with this name")
        names.add(name)
        try:
            lat, lon = float(row["lat"]), float(row["lon"])
        except (TypeError, ValueError) as exc:
            raise SitesError(f"{where}: coordinates") from exc
        if not (-90.0 <= lat <= 90.0 and -180.0 <= lon <= 180.0):
            raise SitesError(f"{where}: coordinates out of range")
        try:
            area = float(row["area_ha"])
        except (TypeError, ValueError) as exc:
            raise SitesError(f"{where}: area") from exc
        if not area > 0.0:
            raise SitesError(f"{where}: area")
        try:
            phases = parse_phases(row["phases_bce"] or "")
        except SitesError as exc:
            raise SitesError(f"{where}: {exc}") from exc
        source = (row["source"] or "").strip()
        if not source:
            raise SitesError(f"{where}: no source")
        sites.append(
            {
                "name": name,
                "lat": lat,
                "lon": lon,
                "area_ha": area,
                "phases": phases,
                "culture": (row["culture"] or "").strip(),
                "source": source,
            }
        )
    return sites


@traced
def sites_json(sites: list[dict]) -> str:
    """The committed file's text: one site per line, stable key order, UTF-8."""
    lines = [json.dumps(s, ensure_ascii=False) for s in sites]
    body = ",\n  ".join(lines)
    return f'{{"version": {SITES_VERSION}, "sites": [\n  {body}\n]}}\n'


@traced
def bake_sites(csv_path: Path, out: Path) -> list[dict]:
    """Reads and checks the table and writes the compiled site list."""
    sites = read_table(csv_path.read_text(encoding="utf-8"))
    out.write_text(sites_json(sites), encoding="utf-8")
    _log.info("sites: %d sites from %s to %s", len(sites), csv_path, out)
    return sites


def _parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(prog="timefly-bake sites", description=__doc__.splitlines()[0])
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--csv", type=Path, help="the cited site table")
    source.add_argument("--pleiades", type=Path, help="checkout of the pinned Pleiades release")
    parser.add_argument("--audit", type=Path, help="Pleiades counts and exclusions by ID")
    parser.add_argument("--out", type=Path, required=True, help="the compiled JSON to write")
    parser.add_argument("--log-level", default="INFO")
    return parser


@traced
def main(argv=None) -> int:
    """``timefly-bake sites --csv ... --out ...``."""
    args = _parser().parse_args(sys.argv[1:] if argv is None else argv)
    log.configure(None, args.log_level)
    try:
        if args.pleiades:
            from timefly_bake import pleiades

            if not args.audit:
                raise SitesError("--pleiades requires --audit")
            report = pleiades.bake(args.pleiades, args.out, args.audit)
            _log.info("Pleiades: %s", {k: v for k, v in report.items() if k != "reasons"})
        else:
            bake_sites(args.csv, args.out)
    except (ValueError, OSError, subprocess.CalledProcessError) as exc:
        _log.error("sites: %s", exc)
        return 1
    return 0
