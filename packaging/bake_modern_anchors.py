#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "pyogrio", "shapely>=2", "pyproj"]
# ///
"""Place the modern metro anchors (`data/culture/cities/modern_anchors.json`) for the GHSL bake.

The city fabric's modern outlines (`packaging/bake_ghsl_cities.py`) are cut round points: the
recorded cities of `cities.json` still recorded from 1800 on, each reading GHSL's built-up
surface within 25 km. Metros that grew after the population tables stop (San Jose, Las
Vegas, Dubai, Lagos's satellites) or that spread far past their historic city's 25 km (Tokyo,
Shanghai, the Bay Area, Los Angeles) would keep painted farmland where they now stand. This
script adds anchors so every big modern urban centre is covered.

It reads the European Commission JRC's Urban Centre Database (GHS-UCDB R2024A, general
characteristics theme: each urban centre's outline and its 2025 population; CC BY 4.0) and,
for each centre of MIN_PEOPLE or more, samples its outline every SAMPLE_M and covers every
sample with a point no more than COVER_M from it: first the recorded cities, then anchors,
the centre's own middle first (unless a covering point lies within GAP_M of it), then
wherever covers the most uncovered samples, keeping GAP_M from the other points where it can. An anchor
takes the centre's name; a second or later one adds its compass side ("San Francisco SE").

    uv run --script packaging/bake_modern_anchors.py UCDB_GPKG data/culture/cities/cities.json data/culture/cities/modern_anchors.json

UCDB_GPKG is GHS_UCDB_THEME_GENERAL_CHARACTERISTICS_GLOBE_R2024A.gpkg from the V1-2 zip at
https://jeodpp.jrc.ec.europa.eu/ftp/jrc-opendata/GHSL/GHS_UCDB_GLOBE_R2024A/GHS_UCDB_THEME_GLOBE_R2024A/GHS_UCDB_THEME_GENERAL_CHARACTERISTICS_GLOBE_R2024A/V1-2/
"""

import json
import math
import sys
from pathlib import Path

import numpy as np
import pyogrio
import shapely
from pyproj import Transformer

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools" / "bake"))
from timefly_bake.log import configure, traced

MIN_PEOPLE = 500_000
COVER_M = 20_000.0
GAP_M = 10_000.0
SAMPLE_M = 2_000.0
RECORDED_FROM = 1800
M_PER_DEG = 111_195.0
LAYER = "GHSL_UCDB_THEME_GENERAL_CHARACTERISTICS_GLOBE_R2024A"
COMPASS = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"]


@traced
def recorded(c):
    years = [y for y, p in c["pop"] if p > 0]
    return bool(years) and max(years) >= RECORDED_FROM


@traced
def centres(gpkg):
    """The urban centres of MIN_PEOPLE or more: (id, name, people, outline in lon/lat)."""
    meta, _, geom, cols = pyogrio.raw.read(gpkg, layer=LAYER)
    col = {n: cols[i] for i, n in enumerate(meta["fields"])}
    to_ll = Transformer.from_crs("ESRI:54009", "EPSG:4326", always_xy=True)
    out = []
    for k, wkb in enumerate(geom):
        people = float(col["GC_POP_TOT_2025"][k])
        if people < MIN_PEOPLE:
            continue
        outline = shapely.transform(
            shapely.from_wkb(wkb),
            lambda xy: np.column_stack(to_ll.transform(xy[:, 0], xy[:, 1])),
        )
        out.append(
            (int(col["ID_UC_G0"][k]), str(col["GC_UCN_MAI_2025"][k]), people, outline)
        )
    out.sort(key=lambda c: -c[2])
    return out


def _local(lat0, lon0):
    k = math.cos(math.radians(lat0)) * M_PER_DEG
    to_m = lambda lon, lat: (
        (np.asarray(lon) - lon0) * k,
        (np.asarray(lat) - lat0) * M_PER_DEG,
    )
    to_deg = lambda x, y: (lat0 + y / M_PER_DEG, lon0 + x / k)
    return to_m, to_deg


@traced
def place(centres, points, taken):
    """Anchors covering every centre's samples, given the covering `points` ([lat, lon]).

    Names never repeat one in `taken` (every name in cities.json) or each other.
    """
    anchors = []
    names = set(taken)
    for uc_id, name, people, outline in centres:
        c = outline.centroid
        to_m, to_deg = _local(c.y, c.x)
        local = shapely.transform(
            outline, lambda xy, to_m=to_m: np.column_stack(to_m(xy[:, 0], xy[:, 1]))
        )
        x0, y0, x1, y1 = local.bounds
        gx, gy = np.meshgrid(
            np.arange(x0, x1 + SAMPLE_M, SAMPLE_M),
            np.arange(y0, y1 + SAMPLE_M, SAMPLE_M),
        )
        grid = shapely.points(gx.ravel(), gy.ravel())
        samples = np.array(
            [(p.x, p.y) for p in grid[shapely.contains(local, grid)]]
            + [shapely.get_coordinates(local.representative_point())[0]]
        )
        near = [
            np.array(to_m(lon, lat))
            for lat, lon in points + [[a["lat"], a["lon"]] for a in anchors]
        ]
        near = np.array(near).reshape(-1, 2)
        within = lambda q, samples=samples: np.hypot(*(samples - q).T) <= COVER_M
        left = np.ones(len(samples), bool)
        for q in near:
            left &= ~within(q)
        near = [q for q in near if np.abs(q).max() < 200_000]
        apart = lambda q, near=near: all(np.hypot(*(q - n)) >= GAP_M for n in near)
        first = True
        while left.any():
            if first:
                # The centre's middle, inside its outline.
                inner = (
                    local.representative_point()
                    if not local.contains(shapely.points(0.0, 0.0))
                    else shapely.points(0.0, 0.0)
                )
                q = shapely.get_coordinates(inner)[0]
                if not (within(q)[left].any() and apart(q)):
                    first = False
                    continue
            else:
                gain = np.array([(within(s) & left).sum() for s in samples], float)
                ok = np.array([apart(s) for s in samples])
                if (gain[ok] > 0).any():
                    gain[~ok] = 0
                q = samples[int(np.argmax(gain))]
            lat, lon = to_deg(*q)
            label = name if name not in names else f"{name} metro"
            if not first:
                side = COMPASS[round(math.degrees(math.atan2(q[0], q[1])) / 45.0) % 8]
                label = f"{name} {side}"
            k = 2
            base = label
            while label in names:
                label = f"{base} {k}"
                k += 1
            names.add(label)
            anchors.append(
                {
                    "name": label,
                    "lat": round(float(lat), 5),
                    "lon": round(float(lon), 5),
                    "uc": uc_id,
                    "people_2025": round(people),
                }
            )
            left &= ~within(q)
            near.append(np.asarray(q))
            first = False
    return anchors


@traced
def main(gpkg, cities_path, out_path):
    with open(cities_path, encoding="utf-8") as f:
        cities = json.load(f)["cities"]
    points = [[c["lat"], c["lon"]] for c in cities if recorded(c)]
    anchors = place(centres(gpkg), points, {c["name"] for c in cities})
    doc = {
        "version": 1,
        "why": (
            "Anchors for the city fabric's modern outlines (packaging/bake_ghsl_cities.py) "
            "beside the recorded cities: every urban centre of the JRC's GHS-UCDB R2024A "
            f"(V1-2, 2025 population {MIN_PEOPLE:,} or more) is covered by recorded cities "
            f"and anchors no more than {COVER_M / 1000:.0f} km from any of its points. "
            "Made by packaging/bake_modern_anchors.py; uc is the centre's ID_UC_G0."
        ),
        "source": (
            "Mari Rivero, I., Melchiorri, M., Florio, P., Schiavina, M., Goch, K., Politis, P., "
            "Uhl, J. H., Pesaresi, M., Maffenini, L., Sulis, P., Crippa, M., Guizzardi, D., "
            "Pisoni, E., Belis, C., Jacome Felix Oom, D., Branco, A., Mwaniki, D., Kochulem, E., "
            "Githira, D., Carioli, A., Ehrlich, D., Tommasi, P., Kemper, T., Dijkstra, L. "
            "(2024): GHS-UCDB R2024A - GHS Urban Centre Database 2025. European Commission, "
            "Joint Research Centre (JRC), doi:10.2905/1a338be6-7eaf-480c-9664-3a8ade88cbcd. "
            "Reused under the Commission's reuse notice (CC BY 4.0)."
        ),
        "anchors": anchors,
    }
    with open(out_path, "w", encoding="utf-8") as f:
        f.write(
            json.dumps(
                {k: v for k, v in doc.items() if k != "anchors"}, ensure_ascii=False
            )[:-1]
        )
        f.write(', "anchors": [\n')
        f.write(",\n".join("  " + json.dumps(a, ensure_ascii=False) for a in anchors))
        f.write("\n]}\n")
    print(f"{len(anchors)} anchors -> {out_path}")


if __name__ == "__main__":
    configure(None)
    main(*sys.argv[1:])
