#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "shapely>=2", "pyarrow", "fsspec", "aiohttp", "requests", "zstandard"]
# ///
"""Trace city districts built on filled land into made land (`data/hydrology/made_land.json`):
Boston's Back Bay, South End, South Bay and Seaport, and Logan Airport; Kai Tak's runway, West
Kowloon and Chek Lap Kok in Hong Kong; Tokyo Bay's fill from Edo's to
Haneda's, grouped by stop, which the game draws as water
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
from shapely.geometry import LineString, Point, Polygon
from shapely.ops import unary_union

sys.path.insert(0, str(Path(__file__).resolve().parent))
_BAKE = str(Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
import trace_made_land as made
from timefly_bake.log import configure, traced

REACH_M = made.REACH_M
SIMPLIFY_M = 25.0
# Half-width (m) of old land kept along a street through a district.
KEEP_M = 120.0
# How far (m) an airport's ground reaches past its runways and taxiways.
AIRFIELD_M = 150.0
# A road that was the shore, widened to cut its box; and the share of today's water a side of it
# needs, against the wettest side, to count as the old sea.
ROAD_HALF_M = 12.0
SEA_SHARE = 0.5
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
    "Airport (Chek Lap Kok, opened July 1998); Wikipedia, List of reclamation works in Hong Kong "
    "and Praya Reclamation Scheme (the old shores along Queen's Road, Hennessy Road, Connaught "
    "Road, Shanghai Street and Chatham Road South); outlines from OpenStreetMap via Overture Maps "
    f"{made.RELEASE}"
)

TOKYO = (
    "Wikipedia, Landfill in Tokyo Bay and the ward histories of Chuo, Koto, Minato, Shinagawa and "
    "Ota (Edo's fill from the 1590s, Tsukishima from 1887, the Showa fill from 1931), Kawasaki "
    "and Urayasu; outlines are OpenStreetMap's neighbourhoods via Overture Maps "
    f"{made.RELEASE}, grouped by the stops between which each was filled"
)
EDO_FILL = [
    "築地", "佃", "八丁堀", "新富", "銀座", "有楽町", "内幸町", "日比谷公園", "新川", "越中島", "永代",
    "佐賀", "福住", "門前仲町", "木場", "東陽", "古石場", "牡丹", "冬木", "白河", "平野", "三好", "新橋",
    ("湊", (139.78, 35.671)), "明石町", ("入船", (139.777, 35.672)), "深川", ("富岡", (139.799, 35.671)),
    "石島", "千石", "扇橋", "猿江", "住吉", "毛利", "東新橋", "浜松町",
]
MEIJI_FILL = [
    "月島", "勝どき", "芝浦", ("海岸", (139.758, 35.645)), "白石町", "扇町", "浅野町", "大川町", "安善町", "末広町",
]
SHOWA_FILL = [
    "港南", "晴海", "豊洲", "東雲", "枝川", ("塩浜", (139.809, 35.663)), "東品川", "平和島", "昭和島", "辰巳",
    "潮見", "新砂", "夢の島", "新木場", "若洲", "有明", "台場", "青海", "八潮", "東海", "京浜島", "城南島",
    "浮島町", ("扇島", (139.712, 35.475)), ("扇島", (139.728, 35.482)), "東扇島", "水江町",
    ("千鳥町", (139.757, 35.518)), "夜光", ("塩浜", (139.742, 35.525)), "舞浜", ("日の出", (139.93, 35.645)),
    "明海", "高洲", ("入船", (139.916, 35.649)), "美浜", "今川", "鉄鋼通り", ("港", (139.908, 35.63)),
    ("千鳥", (139.9, 35.624)), ("富岡", (139.903, 35.646)), "美浜区",
    "八幡海岸通", "五井海岸", "五井南海岸", "千種海岸", "姉崎海岸", "羽田空港一丁目", "羽田空港二丁目",
]
# Ichikawa, Funabashi and Narashino seaward of their old shore (about Route 14), by hand.
FUNABASHI_FILL = [(139.925, 35.690), (139.960, 35.695), (139.990, 35.688), (140.000, 35.684), (140.000, 35.620), (139.925, 35.620)]
# Chiba's port and steelworks seaward of its old shore (about Route 16, Chiba-minato to Yawata).
CHIBA_PORT_FILL = [(140.050, 35.612), (140.095, 35.612), (140.110, 35.601), (140.118, 35.585), (140.126, 35.565), (140.121, 35.549), (140.050, 35.549)]
# Sodegaura's industrial fill seaward of its old shore (about Route 16).
SODEGAURA_FILL = [(139.900, 35.500), (140.025, 35.500), (140.025, 35.462), (140.000, 35.452), (139.960, 35.447), (139.920, 35.443), (139.900, 35.443)]
# The Central Breakwater's inner landfill (Umi-no-Mori, 1973-1987), all of the island but
# Reiwa-jima, which the Heisei piece draws.
CENTRAL_BREAKWATER = [(139.775, 35.575), (139.775, 35.605), (139.800, 35.622), (139.840, 35.622), (139.840, 35.575)]

# Each area: the harbour box, the box to read ([west, south, east, north]), and its pieces: id,
# name, made_ce, note, what outlines it (("district", macrohood name), ("airport",) or ("polygon",
# [(lon, lat), ...]) or ("corridor", [(lon, lat), ...], half-width m) drawn by hand, or ("names",
# [area name or (name, (lon, lat) near it)], [hand-drawn rings]) for neighbourhoods of every
# level grown out over the water only), and the streets on old land through it.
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
            ("hong-kong-praya", "Victoria's waterfront, Sheung Wan to Wan Chai, filled out to the Praya", 1900,
             "Queen's Road was the shore in 1841; the land out to Des Voeux Road and then Connaught Road was filled by 1904 (the Praya Reclamation, 1890-1904); any year between the 1776 and 1929 stops draws the same.",
             ("seaward", ["皇后大道西 Queen's Road West", "皇后大道中 Queen's Road Central", "金鐘道 Queensway", "皇后大道東 Queen's Road East"], (114.140, 22.270, 114.178, 22.2895)), []),
            ("hong-kong-praya-east", "The Praya East Reclamation, Wan Chai", 1930,
             "Filled 1921-1931 from Hennessy Road out to Gloucester Road.",
             ("seaward", ["軒尼詩道 Hennessy Road"], (114.1695, 22.270, 114.182, 22.2895)), []),
            ("hong-kong-harbour-front", "Central, Admiralty and Wan Chai's post-war fill", 1965,
             "Filled from the 1950s to the 1970s (City Hall and Edinburgh Place, the naval dockyard, Wan Chai North) beyond Connaught Road, Harcourt Road and Gloucester Road; any year between the 1929 and 1991 stops draws the same.",
             ("seaward", ["干諾道中 Connaught Road Central", "夏慤道 Harcourt Road", "告士打道 Gloucester Road"], (114.152, 22.275, 114.185, 22.2895)), []),
            ("hong-kong-victoria-park", "Victoria Park, Causeway Bay", 1955,
             "Filled from the old typhoon shelter in the early 1950s; Victoria Park opened in 1957.",
             ("seaward", ["高士威道 Causeway Road"], (114.1880, 22.276, 114.1915, 22.2890)), []),
            ("hong-kong-central-reclamation", "The Central Reclamation", 1997,
             "Filled from 1993 into the 2010s beyond Lung Wo Road (the IFC, Tamar); any year between the 1991 and present stops draws the same.",
             ("seaward", ["龍和道 Lung Wo Road"], (114.1600, 22.280, 114.1680, 22.2895)), []),
            ("yau-ma-tei-reclamation", "Yau Ma Tei's waterfront, filled out from Shanghai Street", 1905,
             "Shanghai Street was the shore; Reclamation Street (1870s) and Ferry Street (1900s) were filled beyond it; any year between the 1776 and 1929 stops draws the same.",
             ("seaward", ["上海街 Shanghai Street"], (114.145, 22.304, 114.175, 22.322)), []),
            ("tsim-sha-tsui-east", "Tsim Sha Tsui East", 1975,
             "Filled in the 1970s beyond Chatham Road South; any year between the 1929 and 1991 stops draws the same.",
             ("seaward", ["漆咸道南 Chatham Road South"], (114.172, 22.2965, 114.184, 22.306)), []),
            ("kwun-tong-reclamation", "Kwun Tong's industrial fill", 1965,
             "Filled from 1954 into the 1970s beyond Kwun Tong Road; any year between the 1929 and 1991 stops draws the same.",
             ("seaward", ["觀塘道 Kwun Tong Road"], (114.200, 22.312, 114.235, 22.327)), []),
            ("chek-lap-kok-airport", "Hong Kong International Airport, Chek Lap Kok", 1998,
             "The islands of Chek Lap Kok and Lam Chau, levelled into the platform, are drawn as sea before it too.",
             ("district", "赤鱲角 Chek Lap Kok"), []),
        ],
    },
    {
        "harbour": "tokyo-bay",
        "bbox": (139.70, 35.40, 140.15, 35.72),
        "source": TOKYO,
        "pieces": [
            ("tokyo-edo-fill", "Edo's fill: the Hibiya inlet, Ginza, Tsukiji and Fukagawa", 1700,
             "Filled from the 1590s through the 17th century; any year between the 1526 and 1776 stops draws the same.",
             ("names", EDO_FILL, []), []),
            ("tokyo-meiji-fill", "Tokyo Bay's Meiji and Taisho fill: Tsukishima, Shibaura, the Keihin works", 1920,
             "Filled from 1887 (Tsukishima) to 1928 (Asano's Tsurumi and Kawasaki works); any year between the 1776 and 1929 stops draws the same.",
             ("names", MEIJI_FILL, []), []),
            ("tokyo-showa-fill", "Tokyo Bay's Showa fill, Kawasaki to Sodegaura", 1970,
             "Filled from 1931 (Harumi) to the 1980s; any year between the 1929 and 1991 stops draws the same. Ichikawa, Funabashi and Narashino's fill, Chiba's port and Sodegaura's works, which the map's areas leave out, are drawn by hand seaward of their old shore, and the Central Breakwater's inner landfill round its outer one.",
             ("names", SHOWA_FILL, [FUNABASHI_FILL, CHIBA_PORT_FILL, SODEGAURA_FILL, CENTRAL_BREAKWATER]), []),
            ("tokyo-heisei-fill", "Haneda's offshore runways and the Central Breakwater's outer landfill", 2000,
             "Built from 1984 into the 2010s; any year between the 1991 and present stops draws the same.",
             ("names", ["羽田空港三丁目", "令和島"], []), []),
        ],
    },
]


@traced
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
    hoods, areas = {}, []
    key = area["harbour"]
    rows = made.cached(f"{key}-divisions", lambda: made.overture("divisions", "division_area", ["names", "subtype", "class", "geometry"], bbox))
    for row in rows:
        if row["class"] != "land" or row["subtype"] not in ("macrohood", "neighborhood", "microhood"):
            continue
        name = (row["names"] or {}).get("primary")
        g = local(shapely.from_wkb(row["geometry"])).buffer(0)
        areas.append((name, g))
        if row["subtype"] == "macrohood":
            hoods.setdefault(name, []).append(g)
    hoods = {k: unary_union(v) for k, v in hoods.items()}

    def named(name):
        """The area named `name` (a str, or (name, (lon, lat)) for the one nearest that point)."""
        name, near = (name, None) if isinstance(name, str) else name
        found = [g for n, g in areas if n == name]
        assert found, f"no area named {name}"
        if near is None:
            return unary_union(found)
        at = Point(metres(*near))
        return min(found, key=lambda g: g.distance(at))
    streets = {s for piece in area["pieces"] for s in piece[5]}
    streets |= {s for piece in area["pieces"] if piece[4][0] == "seaward" for s in piece[4][1]}
    roads = made.cached(f"{key}-roads-{len(streets)}", lambda: made.segments(bbox, streets)) if streets else []
    airfield = None
    if any(piece[4][0] == "airport" for piece in area["pieces"]):
        lines = [
            local(shapely.from_wkb(row["geometry"]))
            for row in made.cached(f"{key}-infrastructure", lambda: made.overture("base", "infrastructure", ["subtype", "class", "geometry"], bbox))
            if row["subtype"] == "airport" and row["class"] in ("runway", "taxiway")
        ]
        airfield = unary_union(lines).convex_hull.buffer(AIRFIELD_M)

    out = []
    for pid, name, made_ce, note, outline, keep in area["pieces"]:
        if outline[0] == "district":
            hood = hoods[outline[1]]
            others = unary_union([g for k, g in hoods.items() if k != outline[1]])
            shape = hood.union(hood.buffer(REACH_M).difference(others)).intersection(reach)
        elif outline[0] == "names":
            fill = unary_union([named(n) for n in outline[1]] + [Polygon([metres(*q) for q in r]) for r in outline[2]])
            # Grown out over the water only, never into the old land beside it.
            shape = fill.union(fill.buffer(REACH_M).difference(land)).intersection(reach)
        elif outline[0] == "seaward":
            # The road cuts its box in two or more; the parts holding water are the old sea.
            _, names, (w, s_, e, n) = outline
            clip = Polygon([metres(w, s_), metres(e, s_), metres(e, n), metres(w, n)])
            cut = unary_union([
                LineString([metres(*p) for p in coords]).buffer(ROAD_HALF_M)
                for street, coords in roads
                if street in names
            ])
            sides = getattr(clip.difference(cut), "geoms", [])
            share = [q.difference(land).area / q.area for q in sides]
            sea = [q for q, f in zip(sides, share) if f > SEA_SHARE * max(share, default=0.0)]
            assert sea and sum(q.area for q in sea) < 0.9 * clip.area, f"{pid}: its road does not cut its box"
            shape = unary_union(sea).intersection(reach)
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


@traced
def main(harbours_path, out_path):
    made.update(out_path, [p for area in AREAS for p in trace(area, harbours_path)])


if __name__ == "__main__":
    configure(None)
    main(*sys.argv[1:3])
