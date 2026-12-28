#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["osmium==4.4.0", "numpy", "scipy", "shapely==2.2.0", "rasterio", "pyarrow", "fsspec", "aiohttp", "requests", "zstandard==0.25.0"]
# ///
"""Picks shore boxes for the marinas of `bake_marina_docks.py` that no box of a finer shore holds.

The coast mask fills most harbour basins in, so their docks could only be drawn in the open sea
beside them (Antibes, 2026-12-27: "Does the marina at Antibes really look like that!?"). Each box
here holds a marina by the sea, or a few neighbours: the coast mask's sea, or OpenStreetMap's where
the mask has none (Dubrovnik's lies up an inlet, Abu Dhabi's Yas Marina among islands). They go
behind the cities' in `data/hydrology/city_shores.json`, baked by `bake_city_shores.py` as those are.

A marina near the edge of a box gets another of its own (Naples, the Gold Coast), and so does one
in an island box: the ground follows a shore closely only in a harbour or city box
(`coastmask::fine_land_m`), which there takes the island box's shore.

A box counts fully only 1.5 km inside its edge, so it reaches `MARGIN_M` past its docks. Where its
own water then stops short of the open sea, because its edge cuts across an inlet that the mask
fills in, it grows until it joins; one that never does is left out, and its marina stays hidden.
The boxes already in the file stay, so those baked keep their place in the table.

    uv run --script tools/bakers/pick_marina_shores.py /tmp/marina-cache

The cache is the one `bake_marina_docks.py` fills. Then bake `city_shores.json` again.
"""

import argparse
import json
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
import shapely as sh
from bake_city_shores import bake_box, features, frame_of
from bake_islands import CoastMask
from bake_marina_docks import (
    DRAWN_SHORES,
    HYDROLOGY,
    M_PER_DEG,
    Coast,
    Harbours,
    by_the_sea,
    known,
    read,
)
from scipy import ndimage

from timefly_bake.log import configure, traced

CONFIG = HYDROLOGY / "city_shores.json"
PREFIX = "marina-"
# How far (m) a box reaches past its docks at first, by how much it grows and how often.
MARGIN_M, GROW_M, GROWTHS = 2_000.0, 2_000.0, 6
# The longest side (degrees) of a box that joins neighbours.
JOINED_DEG = 0.5
# How much of the water at the docks must join the sea: a lock or a low bridge may cut off some.
JOINED = 0.5
# The width (m) over which a box blends into the mask (`harbours::BLEND_M`).
BLEND_M = 1_500.0
# A marina this far (m) inside a box is well held by it.
HELD_M = 1_200.0
# The Caspian Sea, which the game's regions don't draw as sea: a shore box there would do nothing.
CASPIAN = (46.0, 36.0, 55.0, 47.5)
# Open sea is water of the mask this wide (cells) past the box.
AROUND = 60


@traced
def grown(box, by_m):
    """A box reaching `by_m` farther on every side, on whole cells of 3 arcseconds."""
    w, s, e, n = box
    dy = by_m / M_PER_DEG
    dx = dy / np.cos(np.radians((s + n) / 2))
    out = np.array([w - dx, s - dy, e + dx, n + dy]) * 1_200
    return (np.r_[np.floor(out[:2]), np.ceil(out[2:])] / 1_200).tolist()


@traced
def joined(boxes):
    """The boxes with neighbours joined where one box is no larger than the two."""

    def area(b):
        return (b[:, 2] - b[:, 0]) * (b[:, 3] - b[:, 1])

    boxes = np.array(sorted(map(tuple, boxes)))
    while True:
        i, j = sh.STRtree(sh.box(*boxes.T)).query(sh.box(*boxes.T), "intersects")
        i, j = i[i < j], j[i < j]
        both = np.c_[np.minimum(boxes[i, :2], boxes[j, :2]), np.maximum(boxes[i, 2:], boxes[j, 2:])]
        gain = area(boxes[i]) + area(boxes[j]) - area(both)
        gain[(both[:, 2:] - both[:, :2]).max(1) > JOINED_DEG] = -1
        left, new = np.ones(len(boxes), bool), []
        for k in np.argsort(-gain, kind="stable"):
            if gain[k] >= 0 and left[i[k]] and left[j[k]]:
                left[[i[k], j[k]]] = False
                new.append(both[k])
        if not new:
            return [b.tolist() for b in boxes]
        boxes = np.array(sorted(map(tuple, [*boxes[left], *new])))


@traced
def reaches_the_sea(coast, bbox, cell, grid, docks):
    """Whether most of the box's water at the `docks` (places) joins the mask's open sea as the
    game draws both: the box's shore blended into the mask's over the last BLEND_M."""
    w, s, _, _ = bbox
    rows, cols = grid.shape
    lat = s + (np.arange(rows + 2 * AROUND) - AROUND) * cell
    lon = w + (np.arange(cols + 2 * AROUND) - AROUND) * cell
    mask = np.array([coast.land_m(lon, np.full(len(lon), y)) for y in lat])
    metres = cell * M_PER_DEG
    x = np.minimum(np.arange(cols), cols - 1 - np.arange(cols)) * np.cos(np.radians(lat.mean()))
    y = np.minimum(np.arange(rows), rows - 1 - np.arange(rows))
    t = np.clip(np.minimum(x, y[:, None]) * metres / BLEND_M, 0, 1)
    weight = t * t * (3 - 2 * t)
    core = (slice(AROUND, AROUND + rows), slice(AROUND, AROUND + cols))
    land = mask.copy()
    land[core] += (grid * 8.0 - land[core]) * weight
    bodies, _ = ndimage.label(land <= 0, structure=np.ones((3, 3)))
    rim = np.r_[bodies[0], bodies[-1], bodies[:, 0], bodies[:, -1]]
    sea = np.unique(rim[rim > 0])
    at = np.round((docks - [w, s]) / cell).astype(int) + AROUND
    held = bodies[at[:, 1], at[:, 0]]
    held = held[held > 0]
    return len(held) > 0 and np.isin(held, sea).mean() > JOINED


@traced
def fitted(job):
    """The box that joins its docks to the sea, or `None`. An island box's shore does already."""
    box, cell, land, areas, docks, on_island = job
    if on_island:
        return [round(v, 6) for v in grown(box, 0)]
    land, areas, docks = sh.from_wkb(land), sh.from_wkb(areas), np.array(docks)
    mask, coast = CoastMask(), Coast((HYDROLOGY / "coast_mask.bin").read_bytes())
    for step in range(GROWTHS):
        bbox = grown(box, step * GROW_M)
        grid = bake_box({"bbox": bbox, "entrances": True}, cell, land, areas, mask)[-1]
        if reaches_the_sea(coast, bbox, cell, grid, docks):
            return [round(v, 6) for v in bbox]
    return None


@traced
def boxes_of(name):
    """The bounds of a shore table's boxes."""
    return [b["bbox"] for b in json.loads((HYDROLOGY / f"{name}.json").read_text())["boxes"]]


@traced
def well_held(boxes):
    """The ground at least HELD_M inside one of the boxes."""
    return sh.union_all([sh.box(*grown(b, -HELD_M)) for b in boxes])


@traced
def by_mapped_sea(docks, release, cell, cache):
    """Which harbours, by their `docks`' places, lie in water outside OpenStreetMap's land."""
    frames = np.array([frame_of({"bbox": [*at.min(0), *at.max(0)]}, cell) for at in docks])
    land = np.array(features(release, frames, cache)[0], dtype=object)
    sh.prepare(land)
    tree = sh.STRtree(land)

    def dry(at):
        places = sh.points(at)
        return np.isin(np.arange(len(at)), tree.query(places, "intersects")[0]).mean()

    return np.array([dry(at) < JOINED for at in docks])


@traced
def name_of(bbox):
    lon, lat = (bbox[0] + bbox[2]) / 2, (bbox[1] + bbox[3]) / 2
    return f"{PREFIX}{abs(lat):.3f}{'ns'[lat < 0]}-{abs(lon):.3f}{'ew'[lon < 0]}"


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cache", type=Path)
    args = parser.parse_args()
    configure(args.cache)
    config = json.loads(CONFIG.read_text())
    cell = config["cell_arcsec"] / 3600.0
    kept = config["boxes"]
    held = sh.union_all([well_held(b for n in DRAWN_SHORES for b in boxes_of(n)), sh.box(*CASPIAN)])
    islands = well_held(boxes_of("islands"))
    sh.prepare([held, islands])
    piers = read(args.cache, "infrastructure", "pier")
    marinas = known(piers, read(args.cache, "land_use", "marina"))
    piers = piers[sh.get_dimensions(piers) > 0]
    coast = Coast((HYDROLOGY / "coast_mask.bin").read_bytes())
    near, far = [], []
    for group in Harbours(piers, marinas).groups:
        shapes = piers[group]
        middle = sh.centroid(sh.union_all(shapes))
        if held.intersects(middle):
            continue
        at = sh.get_coordinates(sh.segmentize(shapes, 100 / M_PER_DEG))
        reach = coast.LIMIT / coast.UNITS_PER_DEG * M_PER_DEG * np.cos(np.radians(middle.y))
        if by_the_sea(coast, shapes):
            near.append(at)
        elif coast.land_m(*at.T).min() < reach - 1:
            far.append(at)
    cache = str(args.cache / "shores")
    found = by_mapped_sea(far, config["release"], cell, cache)
    print(f"{found.sum()} of {len(far)} harbours farther inland lie by OpenStreetMap's sea")
    docks = near + [at for at, sea in zip(far, found, strict=True) if sea]
    boxes = joined([grown([*at.min(0), *at.max(0)], MARGIN_M) for at in docks])
    middles = np.array([at.mean(0) for at in docks])
    shapes = sh.box(*np.array(boxes).T)
    of = [[] for _ in boxes]
    for number, box in sh.STRtree(shapes).query(sh.points(middles), "intersects").T.tolist():
        at = docks[number]
        inner = shapes[box].buffer(-MARGIN_M * 0.9 / M_PER_DEG)
        if inner.covers(sh.points(at.mean(0))):
            of[box].append(at)
    frames = np.array([frame_of({"bbox": grown(b, GROWTHS * GROW_M)}, cell) for b in boxes])
    land, water = features(config["release"], frames, cache)
    trees = [(np.array(g, dtype=object), sh.STRtree(g)) for g in (land, water)]

    def jobs():
        for box, frame, at in zip(boxes, frames, of, strict=True):
            near = [sh.to_wkb(g[np.sort(tree.query(sh.box(*frame)))]) for g, tree in trees]
            at = np.concatenate(at) if at else np.array([box[:2]])
            on_island = sh.intersects(islands, sh.points(at)).mean() > JOINED
            yield box, cell, *near, at.tolist(), on_island

    with ProcessPoolExecutor() as pool:
        found = list(pool.map(fitted, jobs(), chunksize=4))
    picked = [{"id": name_of(b), "name": "Marina", "entrances": True, "bbox": b} for b in found if b]
    print(f"{len(docks)} harbours by the sea in {len(boxes)} boxes, {len(picked)} of them joined to it")
    print("Not joined:", *(name_of(b) for b, f in zip(boxes, found, strict=True) if not f))
    lines = ",\n".join("    " + json.dumps(b, ensure_ascii=False) for b in kept + picked)
    text = CONFIG.read_text()
    start = '"boxes": [\n'
    CONFIG.write_text(text[: text.index(start) + len(start)] + lines + "\n  ]\n}\n")


if __name__ == "__main__":
    main()
