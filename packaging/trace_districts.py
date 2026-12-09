#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "shapely>=2", "pyarrow", "fsspec", "aiohttp", "requests", "zstandard"]
# ///
"""Trace city districts built on filled land into made land (`data/hydrology/made_land.json`):
Boston's Back Bay, South End, South Bay and Seaport, and Logan Airport; Kai Tak's runway, West
Kowloon and Chek Lap Kok in Hong Kong, which the game draws as water
before the year each was filled (`timefly_core::hydrology::made_land`).

A district's outline is its neighbourhood (Overture Maps divisions, OpenStreetMap boundaries)
drawn REACH_M out over the water, kept to today's land of its harbour box (`harbours.bin`)
widened by REACH_M and off the other neighbourhoods beside it. Streets that ran on old land
through a district (Boston Neck under Washington Street) are cut out KEEP_M either side, and the
parts left become pieces of their own. An airport's outline is the hull of its runways and
taxiways (the Overture infrastructure theme), AIRFIELD_M out.

Rewrites only the pieces it traces, keeping every other piece of `made_land.json` as it is.

    uv run --script packaging/trace_districts.py data/hydrology/harbours.bin data/hydrology/made_land.json
"""

import math
import sys
from pathlib import Path

import numpy as np
import shapely
from shapely.geometry import LineString, Polygon
from shapely.ops import unary_union

sys.path.insert(0, str(Path(__file__).resolve().parent))
import trace_made_land as made

REACH_M = made.REACH_M
SIMPLIFY_M = 25.0
# Half-width (m) of old land kept along a street through a district.
KEEP_M = 120.0
# How far (m) an airport's ground reaches past its runways and taxiways.
AIRFIELD_M = 150.0
# Parts smaller than this (km^2) left by a cut are dropped.
MIN_PART_KM2 = 0.05

SEASHOLES = (
    "Nancy S. Seasholes, Gaining Ground: A History of Landmaking in Boston (MIT Press, 2003): the "
    "South End filled either side of the Neck from the 1830s to the 1870s, the Back Bay from "
    "1857 to 1882, the South Boston (Commonwealth) Flats from the 1870s into the 1910s, and "
    "Logan Airport from 1923, mostly from the 1940s to the 1970s; outlines from OpenStreetMap "
    f"via Overture Maps {made.RELEASE}"
)

HONG_KONG = (
    "Wikipedia, Kai Tak Airport (the runway into Kowloon Bay 1956-1958, lengthened 1974), West "
    "Kowloon Reclamation (1990s, for the Airport Core Programme) and Hong Kong International "
    "Airport (Chek Lap Kok, opened July 1998); outlines from OpenStreetMap via Overture Maps "
    f"{made.RELEASE}"
)

# Each area: the harbour box, the box to read ([west, south, east, north]), and its pieces: id,
# name, made_ce, note, what outlines it (("district", macrohood name), ("airport",) or ("polygon",
# [(lon, lat), ...]) or ("corridor", [(lon, lat), ...], half-width m) drawn by hand), and the
# streets on old land through it.
AREAS = [
    {
        "harbour": "boston",
        "bbox": (-71.12, 42.30, -70.95, 42.40),
        "source": SEASHOLES,
        "pieces": [
            ("boston-south-end", "Boston's South End, filled either side of the Neck", 1870,
             "Any year between the 1776 and 1929 stops draws the same.",
             ("district", "South End"), ["Washington Street"]),
            ("boston-back-bay", "Boston's Back Bay", 1882, "", ("district", "Back Bay"), []),
            ("boston-south-bay", "The South Bay, between the Neck and South Boston", 1900,
             "Filled from the 1830s into the 20th century; its outline is drawn by hand after Seasholes' maps (the South Boston neighbourhood west of Dorchester Avenue); any year between the 1776 and 1929 stops draws the same.",
             ("polygon", [(-71.0700, 42.3465), (-71.0548, 42.3465), (-71.0560, 42.3380), (-71.0585, 42.3260), (-71.0700, 42.3260)]), []),
            ("boston-seaport", "The South Boston Flats, now the Seaport", 1915,
             "Any year between the 1776 and 1929 stops draws the same.",
             ("district", "Seaport"), []),
            ("logan-airport", "Logan Airport", 1970,
             "The first airfield of 1923 was a sliver of today's; any year between the 1929 and 1991 stops draws the same.",
             ("airport",), []),
        ],
    },
    {
        "harbour": "hong-kong",
        "bbox": (113.88, 22.20, 114.30, 22.38),
        "source": HONG_KONG,
        "pieces": [
            ("kai-tak-runway", "Kai Tak's runway in Kowloon Bay", 1958,
             "Built out into the bay from 1956 and lengthened in 1974; drawn by hand along the runway; any year between the 1929 and 1991 stops draws the same.",
             ("corridor", [(114.1990, 22.3220), (114.2185, 22.2995)], 230.0), []),
            ("west-kowloon", "The West Kowloon Reclamation", 1995,
             "Its old shore drawn by hand west of Ferry Street.",
             ("polygon", [(114.1655, 22.2995), (114.1640, 22.3080), (114.1610, 22.3160), (114.1600, 22.3250),
                          (114.1400, 22.3250), (114.1400, 22.2995)]), []),
            ("chek-lap-kok-airport", "Hong Kong International Airport, Chek Lap Kok", 1998,
             "The islands of Chek Lap Kok and Lam Chau, levelled into the platform, are drawn as sea before it too.",
             ("district", "赤鱲角 Chek Lap Kok"), []),
        ],
    },
]


def trace(area, harbours_path):
    bbox = area["bbox"]
    lon0, lat0 = (bbox[0] + bbox[2]) / 2, (bbox[1] + bbox[3]) / 2
    kx = math.cos(math.radians(lat0)) * made.METRES_PER_DEG
    metres = lambda lon, lat: ((lon - lon0) * kx, (lat - lat0) * made.METRES_PER_DEG)
    degrees = lambda x, y: (lon0 + x / kx, lat0 + y / made.METRES_PER_DEG)

    def local(g):
        return shapely.transform(g, lambda c: np.column_stack(metres(c[:, 0], c[:, 1])))

    land = made.harbour_land(harbours_path, area["harbour"], bbox, metres)
    reach = land.buffer(REACH_M)
    hoods = {}
    for row in made.overture("divisions", "division_area", ["names", "subtype", "class", "geometry"], bbox):
        if row["class"] == "land" and row["subtype"] == "macrohood":
            name = (row["names"] or {}).get("primary")
            hoods.setdefault(name, []).append(local(shapely.from_wkb(row["geometry"])).buffer(0))
    hoods = {k: unary_union(v) for k, v in hoods.items()}
    streets = {s for piece in area["pieces"] for s in piece[5]}
    roads = made.segments(bbox, streets) if streets else []
    airfield = None
    if any(piece[4][0] == "airport" for piece in area["pieces"]):
        lines = [
            local(shapely.from_wkb(row["geometry"]))
            for row in made.overture("base", "infrastructure", ["subtype", "class", "geometry"], bbox)
            if row["subtype"] == "airport" and row["class"] in ("runway", "taxiway")
        ]
        airfield = unary_union(lines).convex_hull.buffer(AIRFIELD_M)

    out = []
    for pid, name, made_ce, note, outline, keep in area["pieces"]:
        if outline[0] == "district":
            hood = hoods[outline[1]]
            others = unary_union([g for k, g in hoods.items() if k != outline[1]])
            shape = hood.union(hood.buffer(REACH_M).difference(others)).intersection(reach)
        elif outline[0] == "corridor":
            line = LineString([metres(*p) for p in outline[1]])
            shape = line.buffer(outline[2], cap_style="flat").intersection(reach)
        elif outline[0] == "polygon":
            shape = Polygon([metres(*p) for p in outline[1]]).intersection(reach)
        else:
            shape = airfield.intersection(reach)
        if keep:
            old = unary_union([
                LineString([metres(*p) for p in coords]).buffer(KEEP_M)
                for street, coords in roads
                if street in keep
            ])
            shape = shape.difference(old)
        parts = sorted(
            (q for q in getattr(shape, "geoms", [shape]) if q.area > MIN_PART_KM2 * 1e6),
            key=lambda q: -q.area,
        )
        for k, part in enumerate(parts):
            part = Polygon(part.exterior).simplify(SIMPLIFY_M)
            coords = list(shapely.geometry.polygon.orient(part, 1.0).exterior.coords)[:-1]
            ring = [[round(degrees(x, y)[1], 6), round(degrees(x, y)[0], 6)] for x, y in coords]
            source = (note + " " if note else "") + area["source"]
            suffix = f"-{k + 1}" if len(parts) > 1 else ""
            out.append({"id": pid + suffix, "name": name, "made_ce": made_ce, "source": source, "ring": ring})
            print(f"{pid}{suffix}: {len(ring)} points, {part.area / 1e6:.2f} km²", file=sys.stderr)
    return out


def main(harbours_path, out_path):
    made.update(out_path, [p for area in AREAS for p in trace(area, harbours_path)])


if __name__ == "__main__":
    main(*sys.argv[1:3])
