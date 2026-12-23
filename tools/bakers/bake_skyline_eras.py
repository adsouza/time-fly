#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy"]
# ///
"""Bake a skyline's heights at past stops (`data/culture/skylines/<plan>-<year>.json`).

A plan's `eras` (in `data/culture/skylines.json`) draw it before today's buildings stood: the
towers of Manhattan in 1929 and in 1991 (renders, 2026-12-10: the 1929 city stood flat, though
the Woolworth Building and others had risen). Each era's cells lie on the plan's own baked grid
(`<plan>.json`, from `tools/bakers/bake_skylines.py`) in the same format, from NYC Open Data's
Building Footprints (dataset 5zhs-2jue, every Manhattan building standing today with its
construction year and roof height; NYC Open Data terms of use), read as a CSV of
`lat,lon,year,height_ft,area_sqft` (centroids).

Today's buildings are not the city of a past year: what stood then and has since come down is
in no survey. So an era keeps today's cover (the city was built over by then: every cell the
bake holds was, but those an era's `unbuilt` boxes name), and takes its heights from the
buildings standing today that were built by the era's year (or its `built_by`), a cell's own where they cover
SURVIVOR_SHARE of it or more, else theirs within NEIGHBOUR_CELLS cells round it (the street's
other old buildings stand for the ones replaced). A cell with none so near stays empty, unless it
lies in the era's `built_up_m` (`[[u0, u1], [v0, v1]]` in the plan's frame): streets known to have
been built over by then, however little is left of them, take the nearest old buildings' heights
(Midtown of 1900, rebuilt so thoroughly that 200 cells of it lay bare: Tony's report,
2026-12-23). Each height is then today's baked one scaled
by the era's share of today's in the footprints' own survey (`scaled_era`) and held to the era's
`cap_m`; a building taller than any of its year (TALLEST_BY) is left out: a few rows carry the
year of the building their lot held before.

    uv run --script tools/bakers/bake_skyline_eras.py data/culture/skylines.json data/culture/skylines MANHATTAN_CSV
"""

import base64
import json
import math
import pathlib
import sys

import numpy as np

_BAKE = str(pathlib.Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import configure, traced

EARTH_RADIUS_M = 6_371_000.0
FT_M = 0.3048
SQFT_M2 = FT_M * FT_M
SURVIVOR_SHARE = 0.3
NEIGHBOUR_CELLS = 2
# In streets known to have been built over, old buildings are looked for as far as this.
BUILT_UP_NEIGHBOUR_CELLS = 12
# The tallest building in New York by the year it was finished (m, roof): a row taller than
# its year allows carries the year of the building its lot held before (one dated 1924 stands
# 435 m on West 57th Street), and is left out.
TALLEST_BY = [(1899, 119.0), (1908, 187.0), (1909, 213.0), (1913, 241.0), (1930, 319.0), (1931, 381.0), (1972, 417.0), (2009, 541.0)]


def _tallest(year):
    out = 100.0
    for y, m in TALLEST_BY:
        if year >= y:
            out = m
    return out


class Frame:
    """The plan's frame (as tools/bakers/bake_skylines.py): azimuthal equidistant at the origin,
    turned yaw east of north."""

    def __init__(self, lat, lon, yaw_deg):
        la, lo = math.radians(lat), math.radians(lon)
        self.c = np.array([math.cos(la) * math.cos(lo), math.cos(la) * math.sin(lo), math.sin(la)])
        self.north = np.array([-math.sin(la) * math.cos(lo), -math.sin(la) * math.sin(lo), math.cos(la)])
        self.east = np.array([-math.sin(lo), math.cos(lo), 0.0])
        y = math.radians(yaw_deg)
        self.s, self.co = math.sin(y), math.cos(y)

    def uv(self, lat, lon):
        la, lo = np.radians(lat), np.radians(lon)
        d = np.c_[np.cos(la) * np.cos(lo), np.cos(la) * np.sin(lo), np.sin(la)]
        cos = d @ self.c
        t = d - np.outer(cos, self.c)
        sin = np.linalg.norm(t, axis=1)
        k = np.where(sin > 1e-15, np.arctan2(sin, cos) * EARTH_RADIUS_M / np.maximum(sin, 1e-15), 0.0)
        x, y = (t @ self.east) * k, (t @ self.north) * k
        return x * self.co - y * self.s, x * self.s + y * self.co


def _weighted(h, w, p):
    order = np.argsort(h)
    h, w = h[order], w[order]
    cw = np.cumsum(w) / w.sum()
    return h[min(np.searchsorted(cw, p), len(h) - 1)]


def _within(by_cell, jj, ii, reach):
    """The buildings within `reach` cells of cell (jj, ii)."""
    return [
        q
        for dj in range(-reach, reach + 1)
        for di in range(-reach, reach + 1)
        for q in by_cell.get((jj + dj, ii + di), [])
    ]


@traced
def bake_era(plan, era, today, rows):
    frame = Frame(*plan["origin"], plan["yaw_deg"])
    cell = today["cell_m"]
    u0, v0, cols, nrows = today["u0_m"], today["v0_m"], today["columns"], today["rows"]
    now = np.frombuffer(base64.b64decode(today["cells"]), np.uint8).reshape(nrows, cols, 4)
    year, lat, lon, h, area = rows
    plausible = h <= np.vectorize(_tallest)(year) + 5.0
    keep = (year > 0) & (year <= era.get("built_by", era["year"])) & (h > 0) & plausible
    u, v = frame.uv(lat[keep], lon[keep])
    hh = np.minimum(h[keep], era["cap_m"])
    ww = area[keep]
    i = np.floor((u - u0) / cell).astype(int)
    j = np.floor((v - v0) / cell).astype(int)
    inside = (i >= 0) & (j >= 0) & (i < cols) & (j < nrows)
    i, j, hh, ww = i[inside], j[inside], hh[inside], ww[inside]
    by_cell = {}
    for k in range(len(i)):
        by_cell.setdefault((j[k], i[k]), []).append(k)
    unbuilt = [_frame_box(frame, b) for b in era.get("unbuilt", [])]
    built_up = era.get("built_up_m")
    out = np.zeros_like(now)
    step = lambda m: min(255, int(round(m / 2.0)))
    for jj in range(nrows):
        for ii in range(cols):
            cover = now[jj, ii, 0]
            if cover == 0:
                continue
            uc, vc = u0 + (ii + 0.5) * cell, v0 + (jj + 0.5) * cell
            if any(a[0] <= uc <= a[1] and a[2] <= vc <= a[3] for a in unbuilt):
                continue
            own = by_cell.get((jj, ii), [])
            # A surviving tower stands whatever else in its cell was rebuilt.
            hmax = hh[own].max() if own else 0.0
            if own and ww[own].sum() >= SURVIVOR_SHARE * cover / 250 * cell * cell:
                k = np.array(own)
            else:
                known = built_up and all(lo <= x <= hi for x, (lo, hi) in zip((uc, vc), built_up))
                for reach in range(NEIGHBOUR_CELLS, (BUILT_UP_NEIGHBOUR_CELLS if known else NEIGHBOUR_CELLS) + 1):
                    k = _within(by_cell, jj, ii, reach)
                    if k:
                        break
                if not k:
                    continue
                k = np.array(k)
                # The replaced buildings were the street's usual ones, no tower.
                hmax = max(hmax, _weighted(hh[k], ww[k], 0.9))
            out[jj, ii] = (cover, step(_weighted(hh[k], ww[k], 0.5)), step(_weighted(hh[k], ww[k], 0.9)), step(hmax))
    return out, int(keep.sum())


@traced
def scaled_era(plan, era, today, rows):
    """The era's cells: today's baked cells (cover and heights) with each height scaled by the
    era's share of today's in the footprints' own survey, so the two surveys' heights (today's
    bake reads OpenStreetMap's, often unset) never disagree and no cell stands taller in a past
    era than today, and none taller than the era's tallest (`cap_m`). With `hold_to_survey` none is
    taller than the survey's own height either: a share of today's tower is still a tower where
    only houses stood (the Empire State Building's block came out 118 m tall in 1900)."""
    then, n = bake_era(plan, era, today, rows)
    now, _ = bake_era(plan, {"year": 10_000, "cap_m": 1_000.0}, today, rows)
    base = np.frombuffer(base64.b64decode(today["cells"]), np.uint8).reshape(then.shape)
    out = np.zeros_like(base)
    out[..., 0] = np.where(then[..., 0] > 0, base[..., 0], 0)
    for k in (1, 2, 3):
        a, b = then[..., k].astype(float), now[..., k].astype(float)
        share = np.where(b > 0, np.minimum(1.0, a / np.maximum(b, 1.0)), 1.0)
        scaled = np.minimum(np.round(base[..., k] * share), era["cap_m"] / 2.0)
        if era.get("hold_to_survey"):
            scaled = np.minimum(scaled, a)
        out[..., k] = np.where(out[..., 0] > 0, scaled, 0).astype(np.uint8)
    return {
        "id": f"{plan['id']}-{era['year']}",
        "source": "NYC Open Data, Building Footprints (5zhs-2jue): construction year and roof height",
        "buildings": n,
        "cell_m": today["cell_m"],
        "u0_m": today["u0_m"],
        "v0_m": today["v0_m"],
        "columns": today["columns"],
        "rows": today["rows"],
        "cells": base64.b64encode(out.tobytes()).decode(),
    }


def _frame_box(frame, box):
    """A [west, south, east, north] box's u and v ranges in the plan's frame."""
    w, s, e, n = box
    u, v = frame.uv(np.array([s, s, n, n]), np.array([w, e, w, e]))
    return (u.min(), u.max(), v.min(), v.max())


@traced
def main(config_path, out_dir, csv_path):
    config = json.loads(pathlib.Path(config_path).read_text())
    data = np.genfromtxt(csv_path, delimiter=",", names=True)
    rows = (
        np.nan_to_num(data["year"]),
        data["lat"],
        data["lon"],
        np.nan_to_num(data["height_ft"]) * FT_M,
        np.nan_to_num(data["area_sqft"]) * SQFT_M2,
    )
    out = pathlib.Path(out_dir)
    for plan in config["skylines"]:
        today = json.loads((out / f"{plan['id']}.json").read_text())
        for era in plan.get("eras", []):
            if era.get("from_today"):
                continue  # baked with today's cells by tools/bakers/bake_skylines.py
            baked = scaled_era(plan, era, today, rows)
            (out / f"{baked['id']}.json").write_text(json.dumps(baked, indent=1) + "\n")
            print(f"{baked['id']}: {baked['buildings']} buildings by {era['year']}")


if __name__ == "__main__":
    configure(None)
    main(*sys.argv[1:])
