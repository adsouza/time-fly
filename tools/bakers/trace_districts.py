#!/usr/bin/env python3
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy", "shapely>=2", "pyarrow", "fsspec", "aiohttp", "requests", "zstandard"]
# ///
"""Trace city districts built on filled land into made land (`data/hydrology/made_land.json`):
Boston's Back Bay, South End, South Bay and Seaport, and Logan Airport; Manhattan's Hudson and
East River shores above Lower Manhattan, Governors Island, Ellis Island, LaGuardia, the Collect Pond and
Jersey City's coves; Kai Tak's runway, West
Kowloon and Chek Lap Kok in Hong Kong, and its older harbour fronts; the flats between Bombay's
seven islands, Marine Drive and Nariman Point in Mumbai; Venice's Tronchetto, Marittima, Sacca
Fisola, Sacca Sessola and Sant'Elena; Singapore's Telok Ayer, Beach Road, Marina Bay and Marine Parade fill; San Francisco's Yerba Buena Cove,
Mission Bay, Marina and Treasure Island; Seattle's Harbor Island, SoDo and waterfront; the
bay of Mont-Saint-Michel's polders; Sydney's Circular Quay, Darling Harbour and Garden Island; Istanbul's Yenikapı; Tokyo Bay's fill from Edo's to
Haneda's, grouped by stop, which the game draws as water
before the year each was filled (`timefly_core::hydrology::made_land`).

A district's outline is its neighbourhood (Overture Maps divisions, OpenStreetMap boundaries)
drawn REACH_M out over the water, kept to today's land of its harbour box (`harbours.bin`)
widened by REACH_M and off the other neighbourhoods beside it. Streets that ran on old land
through a district (Boston Neck under Washington Street) are cut out KEEP_M either side, and the
parts left become pieces of their own. An airport's outline is the hull of its runways and
taxiways (the Overture infrastructure theme), AIRFIELD_M out.

Rewrites only the pieces it traces, keeping every other piece of `made_land.json` as it is.

    uv run --script tools/bakers/trace_districts.py data/hydrology/harbours.bin data/hydrology/made_land.json [HARBOUR ...]

With harbours named (`boston tokyo`), only theirs.
"""

import math
import sys
from pathlib import Path

import numpy as np
import shapely
from shapely.geometry import LineString, Point, Polygon
from shapely.ops import unary_union

sys.path.insert(0, str(Path(__file__).resolve().parent))
_BAKE = str(Path(__file__).resolve().parents[2] / "tools" / "bake")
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
ROAD_HALF_M = 25.0
SEA_SHARE = 0.5
# Half-width (m) of the line that cuts an outline in two (see "cut" in AREAS).
CUT_M = 1.0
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
# Edo's fill by when it was made: the Hibiya inlet and the shore south of it before the 1655 stop,
# Tsukuda-jima on its flat, then Tsukiji's shore and Fukagawa after the great fire of 1657.
HIBIYA_FILL = [
    "八丁堀", "銀座", "有楽町", "内幸町", "日比谷公園", "新川", "新橋", "東新橋", "浜松町",
]
TSUKUDA_FILL = ["佃"]
TSUKIJI_FILL = [
    "築地", "新富", ("湊", (139.78, 35.671)), "明石町", ("入船", (139.777, 35.672)),
]
FUKAGAWA_FILL = [
    "越中島", "永代", "佐賀", "福住", "門前仲町", "木場", "東陽", "古石場", "牡丹", "冬木", "白河", "平野", "三好",
    "深川", ("富岡", (139.799, 35.671)), "石島", "千石", "扇橋", "猿江", "住吉", "毛利",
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
    ("千鳥", (139.9, 35.624)), ("富岡", (139.903, 35.646)), "美浜区", "臨海町", "清新町", "南葛西",
    ("富士見", (139.889, 35.648)), ("東野", (139.896, 35.647)), ("弁天", (139.895, 35.640)),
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

MUMBAI = (
    "Wikipedia, Seven Islands of Bombay, Hornby Vellard (the Great Breach closed 1784), Colaba "
    "Causeway (1838) and Back Bay (the Back Bay Reclamation, Marine Drive 1920-1940; Nariman Point "
    "and Cuffe Parade, 1970s); the islands' outlines are drawn by hand after the 18th-century maps "
    "and pinned to the forts and hills on them (Mahim, Worli, Sewri, Sion, Mazagaon, Malabar Hill); "
    f"today's shore is OpenStreetMap's via Overture Maps {made.RELEASE}"
)
# The seven islands before the fill joined them, [(lon, lat), ...], by hand.
SEVEN_ISLANDS = [
    # Colaba and Old Woman's Island.
    [(72.811, 18.893), (72.807, 18.900), (72.814, 18.908), (72.821, 18.912), (72.829, 18.911), (72.828, 18.905), (72.820, 18.897)],
    [(72.823, 18.912), (72.827, 18.918), (72.831, 18.921), (72.833, 18.916), (72.829, 18.911)],
    # Bombay: the Fort and Dongri, Girgaon and the Malabar Hill ridge to Mahalaxmi round Back Bay.
    [(72.831, 18.920), (72.836, 18.921), (72.840, 18.932), (72.842, 18.950), (72.841, 18.958), (72.838, 18.963),
     (72.830, 18.958), (72.818, 18.958), (72.812, 18.965), (72.808, 18.978), (72.803, 18.978), (72.800, 18.965),
     (72.794, 18.952), (72.792, 18.944), (72.799, 18.947), (72.812, 18.954), (72.820, 18.948), (72.825, 18.936),
     (72.827, 18.927)],
    # Mazagaon.
    [(72.840, 18.962), (72.849, 18.966), (72.851, 18.975), (72.847, 18.982), (72.840, 18.978), (72.838, 18.968)],
    # Parel, with Sewri, Wadala and Sion.
    [(72.838, 18.985), (72.849, 18.990), (72.859, 19.000), (72.864, 19.020), (72.867, 19.040), (72.866, 19.048),
     (72.856, 19.045), (72.848, 19.030), (72.840, 19.015), (72.835, 19.000)],
    # Worli.
    [(72.815, 18.995), (72.811, 19.005), (72.814, 19.020), (72.818, 19.026), (72.822, 19.015), (72.822, 19.000)],
    # Mahim.
    [(72.834, 19.025), (72.836, 19.045), (72.842, 19.050), (72.852, 19.046), (72.848, 19.032), (72.842, 19.025)],
]

NEW_YORK = (
    "Wikipedia, Manhattan's shoreline (the Hudson shore near Greenwich Street and Washington Street "
    "and the East River near First Avenue in 1776, filled out to Twelfth Avenue and the East River "
    "bulkheads through the 19th century), Governors Island (its south half filled 1901-1912 from "
    "the subway's spoil), Ellis Island (3.3 acres grown to 27.5, 1890-1934) and LaGuardia Airport "
    "(built out into Bowery and Flushing bays, opened 1939); Collect Pond (Fresh Water Pond, about "
    "48 acres, filled 1803-1813; outline after the Ratzer (1767) and Viele (1865) maps, drawn by "
    "hand); Jersey City's Harsimus Cove (the Erie and Pennsylvania railroads' yards, filled from the "
    "1850s to the 1890s) and Communipaw Cove (the Central Railroad of New Jersey's terminal, from "
    "1864, and the flats now Liberty State Park, into the 1920s), drawn by hand; East River Park "
    "(opened 1939, partly on landfill beyond the FDR Drive, Montgomery to 12th Street); the Brooklyn "
    "Navy Yard (Wallabout Bay filled north of Flushing Avenue through the 19th century, approximate); "
    "Red Hook's Atlantic Basin (built in the 1840s, dredged 1850) and Erie Basin (dredged 1864, its "
    "breakwater filled after), approximate; Rikers Island (about 90 acres, filled out to about 415 "
    "acres with ash and refuse until 1943; Wikipedia, Rikers Island), its old shore traced by hand "
    "from the USGS Harlem 1:62,500 quadrangle of 1891 (public domain); street lines from "
    f"OpenStreetMap via Overture Maps {made.RELEASE}"
)

VENICE = (
    "Wikipedia, Tronchetto (an artificial island built 1957-1961 for the car parks), Venezia "
    "Marittima (the cruise and passenger port, filled from 1869), Sacca Fisola (built up from "
    "dredging spoil from the 1960s), Sant'Elena (filled out round the old monastery island "
    "from the 1870s into the 1920s) and Sacca Sessola (built 1860-1870 of the spoil of the port "
    "works at Santa Marta, 16 ha); outlines drawn by hand over OpenStreetMap's shore via "
    f"Overture Maps {made.RELEASE}"
)

SAN_FRANCISCO = (
    "Wikipedia, Yerba Buena Cove (the 1849 shore along Montgomery Street, filled through the "
    "1850s and 1860s), Mission Bay (filled from the 1870s into the 1910s), Marina District (the "
    "Harbor View marsh and cove filled for the 1915 Panama-Pacific Exposition) and Treasure Island "
    "(built 1936-1937 for the Golden Gate International Exposition); street lines from "
    f"OpenStreetMap via Overture Maps {made.RELEASE}"
)

SEATTLE = (
    "Wikipedia, Harbor Island (built from Duwamish dredge spoil 1903-1909), SoDo (the tideflats "
    "south of King Street filled from 1895 into the 1930s, out from the foot of Beacon Hill) and "
    "Elliott Bay Seawall (Railroad Avenue on trestles beyond Western Avenue, filled behind the "
    "seawall built 1916-1936); street lines from OpenStreetMap via Overture Maps "
    f"{made.RELEASE}"
)

MONT_SAINT_MICHEL = (
    "Wikipedia (fr), Polders de la baie du Mont-Saint-Michel (salt meadows diked from 1856 to 1934 "
    "out from the old Duchess Anne dike and the hills of Roz-sur-Couesnon and Moidrey, west of the "
    "Couesnon canalised in 1863 first, then east of it), drawn by hand"
)

SYDNEY = (
    "Wikipedia, Circular Quay (the head of Sydney Cove at the Tank Stream's mouth filled for the "
    "semicircular quay, 1837-1847), Darling Harbour (Cockle Bay's head filled for the railway "
    "goods yards from the 1850s to the 1880s) and Captain Cook Graving Dock (Garden Island joined "
    "to Potts Point in 1940-1945); drawn by hand"
)

ISTANBUL = (
    "Wikipedia, Yenikapı (the event area filled out into the Sea of Marmara in 2013-2016, south of "
    "Kennedy Avenue and the old sea walls), Port of Haydarpaşa (reclaimed quay and port breakwater "
    "built 1899-1903 for the Anatolian Railway terminus) and Maltepe Sahil Parkı (Orhangazi City "
    "Park, filled out into the Sea of Marmara southwest of Turgut Özal Bulvarı in 2012-2014); "
    "drawn by hand"
)

SINGAPORE = (
    "Wikipedia, Land reclamation in Singapore (the shore along Telok Ayer Street and Beach Road in "
    "the 1820s; the Telok Ayer Reclamation 1879-1890s out to Robinson Road and Raffles Quay; "
    "Nicoll Highway and Marina Centre from the 1950s to the 1970s; Marina South and Marina Bay "
    "from the 1970s to 1992; Marine Parade and East Coast Park from 1966); street lines from "
    f"OpenStreetMap via Overture Maps {made.RELEASE}"
)

# Each area: the harbour box, the box to read ([west, south, east, north]), and its pieces: id,
# name, made_ce, note, what outlines it (("district", macrohood name), ("airport",) or ("airport", box) for one airport of several, ("polygon",
# [(lon, lat), ...]) or ("except", box, [old island rings]) for the box's land but the islands, or ("corridor", [(lon, lat), ...], half-width m) drawn by hand, or ("names",
# [area name or (name, (lon, lat) near it)], [hand-drawn rings]) for neighbourhoods of every
# level grown out over the water only), or ("seaward", [road names], box) for the parts of the box
# the roads cut off that hold today's water, or ("seaward", [road names], box, (lon, lat)) for the
# part holding that point where the sea beyond is all filled, or ("cut", outline, [(line, (lon,
# lat)), ...]) for the side of each line holding its point, a line being [road names] or
# [(lon, lat), ...] drawn by hand, where a fill was made in stages), or ("rest", outline,
# [outline, ...]) for the first but the others, its earlier stages, and the streets on old land
# through it.
# Rikers Island's shore in 1891 (USGS Harlem 1:62,500, NAD27, read as WGS84: within about 20 m
# here), (lon, lat), clockwise from its northern tip, its marsh included.
RIKERS_1891 = [
    (-73.8878, 40.7986), (-73.8868, 40.7984), (-73.8858, 40.7976), (-73.8848, 40.7966),
    (-73.8843, 40.7958), (-73.8843, 40.7950), (-73.8850, 40.7945), (-73.8854, 40.7938),
    (-73.8856, 40.7928), (-73.8856, 40.7918), (-73.8853, 40.7910), (-73.8847, 40.7902),
    (-73.8843, 40.7893), (-73.8845, 40.7885), (-73.8852, 40.7879), (-73.8862, 40.7877),
    (-73.8872, 40.7881), (-73.8878, 40.7890), (-73.8885, 40.7900), (-73.8893, 40.7905),
    (-73.8898, 40.7909), (-73.8897, 40.7913), (-73.8888, 40.7915), (-73.8880, 40.7920),
    (-73.8878, 40.7930), (-73.8876, 40.7940), (-73.8873, 40.7950), (-73.8875, 40.7957),
    (-73.8882, 40.7963), (-73.8887, 40.7972), (-73.8886, 40.7980),
]

# The South End's sides of Tremont and Washington streets ((lon, lat)): between them, beyond
# Tremont Street, and east of Washington Street.
SOUTH_END_INSIDE = (-71.0718, 42.3420)
SOUTH_END_OUTSIDE = (-71.0790, 42.3443)
SOUTH_END_EAST = (-71.0637, 42.3430)
# The East River shore out from Avenue C, and Yerba Buena Cove out from Montgomery Street.
AVENUE_C = ("seaward", ["Avenue C"], (-73.985, 40.7220, -73.968, 40.7350))
# East 14th Street, which stops short of the river, drawn on along its bearing.
FOURTEENTH_STREET = [(-73.9790, 40.72997), (-73.9680, 40.72540)]
YERBA_BUENA = ("seaward", ["Montgomery Street"], (-122.4045, 37.7895, -122.3880, 37.7985))
# Front Street and Fremont Street, its line across Market Street (OpenStreetMap's Front Street has
# a gap at the Embarcadero Center), straightened.
FRONT_STREET = [(-122.40026, 37.80062), (-122.39830, 37.79173), (-122.39208, 37.78677)]

# Boston's first airfield, opened in 1923 on 189 acres of the Jeffries Point flats: a rectangle of
# that size round the field's recorded place, out from the old shore.
BOSTON_AIRFIELD = ("polygon", [(-71.0300, 42.3603), (-71.0150, 42.3603), (-71.0150, 42.3658), (-71.0300, 42.3658)])
# Haneda's move out into the bay: its first stage carried the new A runway (16R/34L), opened in
# July 1988, so the line runs beside that runway, 450 m on its seaward side.
HANEDA_OFFSHORE = ("names", ["羽田空港三丁目"], [])
HANEDA_1988 = ("cut", HANEDA_OFFSHORE, [([(139.75680, 35.58537), (139.80655, 35.51526)], (139.77737, 35.54829))])

AREAS = [
    {
        "harbour": "boston",
        "bbox": (-71.12, 42.30, -70.95, 42.40),
        "source": SEASHOLES,
        "pieces": [
            ("boston-south-end-tremont", "Boston's South End between the Neck and Tremont Street", 1851,
             "Shawmut Avenue was filled on the Back Bay side of the Neck early in the century, the land round Tremont Street from about 1830 to the mid-1830s and the city's land round Union Park, laid out in 1851, by the early 1850s (Seasholes, after whenandwhereinboston.org); any year between the 1776 and 1857 stops draws the same.",
             ("cut", ("district", "South End"), [(["Tremont Street"], SOUTH_END_INSIDE), (["Washington Street"], SOUTH_END_INSIDE)]), ["Washington Street"]),
            ("boston-south-end-columbus", "Boston's South End beyond Tremont Street, out to the railway", 1870,
             "Filled by the Boston Water Power Company, a strip by Berkeley Street in 1846-1851 and the rest from 1855 into the 1870s, so the 1857 stop draws it as water (Seasholes, after whenandwhereinboston.org); any year between the 1857 and 1929 stops draws the same.",
             ("cut", ("district", "South End"), [(["Tremont Street"], SOUTH_END_OUTSIDE)]), []),
            ("boston-south-end-albany", "Boston's South End east of the Neck, out to the South Bay", 1862,
             "The city's South Bay lands beyond the Neck's old shore between Harrison Avenue and Albany Street, filled 1845-1862, so the 1857 stop, five years before they were finished, still draws the bay (Seasholes, after whenandwhereinboston.org); any year between the 1857 and 1929 stops draws the same.",
             ("cut", ("district", "South End"), [(["Washington Street"], SOUTH_END_EAST)]), ["Washington Street"]),
            ("boston-back-bay", "Boston's Back Bay", 1882, "", ("district", "Back Bay"), []),
            ("boston-south-bay", "The South Bay, between the Neck and South Boston", 1900,
             "Filled from the 1830s into the 20th century; its outline is drawn by hand after Seasholes' maps (the South Boston neighbourhood west of Dorchester Avenue); any year between the 1857 and 1929 stops draws the same.",
             ("polygon", [(-71.0700, 42.3465), (-71.0548, 42.3465), (-71.0560, 42.3380), (-71.0585, 42.3260), (-71.0700, 42.3260)]), ["Washington Street"]),
            ("boston-seaport", "The South Boston Flats, now the Seaport", 1915,
             "Any year between the 1857 and 1929 stops draws the same.",
             ("district", "Seaport"), []),
            ("boston-airfield", "Boston's first airfield, now part of Logan Airport", 1923,
             "Opened in 1923 on 189 acres of the Jeffries Point flats; drawn as a rectangle of that size.",
             BOSTON_AIRFIELD, []),
            ("logan-airport", "Logan Airport", 1970,
             "Any year between the 1950 and 1991 stops draws the same.",
             ("rest", ("airport",), [BOSTON_AIRFIELD]), []),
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
             "Queen's Road was the shore in 1841; the land out to Des Voeux Road and then Connaught Road was filled by 1904 (the Praya Reclamation, 1890-1904); any year between the 1857 and 1929 stops draws the same.",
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
             "Shanghai Street was the shore; Reclamation Street (1870s) and Ferry Street (1900s) were filled beyond it; any year between the 1857 and 1929 stops draws the same.",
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
        "harbour": "new-york",
        "bbox": (-74.06, 40.665, -73.85, 40.80),
        "source": NEW_YORK,
        "pieces": [
            ("manhattan-washington-street", "The Village's Hudson shore, Washington Street out to West Street", 1835,
             "Filled out to West Street by the 1830s, when Thirteenth Avenue was built on fill beyond it at Gansevoort Street in 1837 (approximate; Wikipedia, Gansevoort Peninsula); any year between the 1776 and 1857 stops draws the same.",
             ("seaward", ["Washington Street"], (-74.020, 40.7220, -74.000, 40.7385)), []),
            ("manhattan-eleventh-avenue", "Chelsea and Hell's Kitchen's Hudson shore, Eleventh Avenue out to Twelfth", 1870,
             "Filled from the 1830s to the 1890s, so the 1857 stop, partway through, draws the river at Eleventh Avenue (approximate); any year between the 1857 and 1929 stops draws the same.",
             ("seaward", ["11th Avenue"], (-74.014, 40.7425, -73.985, 40.7712)), []),
            ("manhattan-avenue-c", "The East River shore from the East Village to 14th Street, Avenue C out", 1840,
             "The marshes east of Avenue C were raised 10-12 feet between 1820 and 1840, and by the early 1840s the shipyards stood in a solid line along the river from Corlears Hook to 13th Street (Wikipedia, Alphabet City); any year between the 1776 and 1857 stops draws the same.",
             ("cut", AVENUE_C, [(FOURTEENTH_STREET, (-73.9765, 40.7245))]), []),
            ("manhattan-stuyvesant-cove", "Stuyvesant Cove, Avenue C out from 14th Street", 1870,
             "Filled later in the 19th century than the shipyards' shore south of it (approximate); any year between the 1857 and 1929 stops draws the same.",
             ("cut", AVENUE_C, [(FOURTEENTH_STREET, (-73.9730, 40.7320))]), []),
            ("manhattan-first-avenue", "The East River shore from Kips Bay to Turtle Bay, First Avenue out", 1870,
             "Kips Bay and Turtle Bay were filled through the 19th century, so the 1857 stop, partway through, draws them as water (approximate); any year between the 1857 and 1929 stops draws the same.",
             ("seaward", ["1st Avenue"], (-73.985, 40.7400, -73.962, 40.7593)), []),
            ("governors-island-south", "Governors Island's south half", 1910,
             "Filled 1901-1912 with spoil from the subway's tunnels; its old shore drawn by hand south of Fort Jay; any year between the 1857 and 1929 stops draws the same.",
             ("polygon", [(-74.0270, 40.6878), (-74.0135, 40.6898), (-74.0135, 40.6845), (-74.0270, 40.6830)]), []),
            ("ellis-island", "Ellis Island, grown from 3.3 acres", 1900,
             "Filled from 1890 to 1934; its first 3.3 acres drawn by hand under the main building; any year between the 1857 and 1929 stops draws the same.",
             ("except", (-74.0445, 40.6965, -74.0375, 40.7015), [[(-74.0402, 40.6985), (-74.0388, 40.6985), (-74.0388, 40.6996), (-74.0402, 40.6996)]]), []),
            ("laguardia-airport", "LaGuardia Airport", 1939,
             "Built out from North Beach into Bowery and Flushing bays, 1937-1939, and lengthened on piers in the 1960s; the hull of its runways and taxiways, which takes in North Beach's old shore too.",
             ("airport", (-73.895, 40.762, -73.850, 40.790)), []),
            ("collect-pond", "Collect Pond", 1811,
             "Fresh Water Pond, filled 1803-1813 where Foley Square and Collect Pond Park are today; any year between the 1776 and 1857 stops draws the same.",
             ("polygon", [(-73.99883, 40.71680), (-73.99901, 40.71769), (-73.99952, 40.71845), (-74.00029, 40.71896),
                          (-74.00120, 40.71914), (-74.00211, 40.71896), (-74.00288, 40.71845), (-74.00339, 40.71769),
                          (-74.00357, 40.71680), (-74.00339, 40.71591), (-74.00288, 40.71515), (-74.00211, 40.71464),
                          (-74.00120, 40.71446), (-74.00029, 40.71464), (-73.99952, 40.71515), (-73.99901, 40.71591)]), []),
            ("jersey-city-harsimus", "Harsimus Cove, Jersey City", 1880,
             "Filled for the Erie and Pennsylvania railroads' yards from 1856, when the Erie began building its terminal (Wikipedia, Pavonia Terminal), to the 1890s, north of Paulus Hook and east of the old Harsimus shore; much of it filled by 1870 (Wikipedia, Harsimus), so the 1857 stop draws the cove; any year between the 1857 and 1929 stops draws the same.",
             ("polygon", [(-74.0385, 40.7185), (-74.0280, 40.7185), (-74.0280, 40.7340), (-74.0330, 40.7340), (-74.0385, 40.7290)]), []),
            ("jersey-city-communipaw", "Communipaw Cove, now Liberty State Park", 1900,
             "The Central Railroad of New Jersey's terminal from 1864 and the flats filled south of it into the 1920s; any year between the 1857 and 1929 stops draws the same.",
             ("polygon", [(-74.0598, 40.6900), (-74.0490, 40.6880), (-74.0470, 40.6930), (-74.0460, 40.7030), (-74.0415, 40.7040),
                          (-74.0330, 40.7045), (-74.0330, 40.7105), (-74.0480, 40.7108), (-74.0560, 40.7110), (-74.0598, 40.7060)]), []),
            ("rikers-island-fill", "Rikers Island's landfill, round the old island", 1935,
             "Filled with ash and refuse by convict labour from the 1890s until 1943 (the penitentiary on the new ground was finished in 1935); drawn whole from 1935 (approximate), and any year between the 1929 and 1991 stops draws the same.",
             ("except", (-73.8935, 40.7860, -73.8670, 40.8000), [RIKERS_1891]), []),
            ("east-river-park", "East River Park, beyond the FDR Drive", 1939,
             "Built out on landfill and the old bulkheads for the park that opened in 1939, Montgomery Street to 12th Street; any year between the 1929 and 1991 stops draws the same.",
             ("seaward", ["FDR Drive"], (-73.985, 40.7105, -73.9708, 40.7265)), []),
            ("brooklyn-navy-yard", "The Brooklyn Navy Yard, over Wallabout Bay", 1900,
             "Wallabout Bay reached south to about Flushing Avenue; the yard filled it from 1801 into the 1900s, so the 1857 stop, partway through, draws the bay (approximate); any year between the 1857 and 1929 stops draws the same.",
             ("seaward", ["Flushing Avenue"], (-73.976, 40.6960, -73.963, 40.7075)), []),
            ("red-hook-atlantic-basin", "Red Hook's Atlantic Basin piers, beyond Imlay Street", 1850,
             "Built out by the Atlantic Dock Company in the 1840s round the basin dredged in 1850 (approximate); any year between the 1776 and 1857 stops draws the same.",
             ("seaward", ["Imlay Street"], (-74.0165, 40.6796, -74.0055, 40.6834)), []),
            ("red-hook-erie-basin", "Red Hook's Erie Basin, beyond Beard Street", 1870,
             "The Erie Basin was dredged in 1864 and its breakwater and piers filled after (approximate); any year between the 1857 and 1929 stops draws the same.",
             ("seaward", ["Beard Street"], (-74.0164, 40.6680, -74.0113, 40.6757)), []),
        ],
    },
    {
        "harbour": "venice",
        "bbox": (12.29, 45.40, 12.38, 45.45),
        "source": VENICE,
        "pieces": [
            ("venezia-marittima", "Venezia Marittima", 1880,
             "Filled from 1869; any year between the 1857 and 1929 stops draws the same.",
             ("polygon", [(12.3085, 45.4310), (12.3140, 45.4310), (12.3140, 45.4370), (12.3085, 45.4370)]), []),
            ("sant-elena", "Sant'Elena, filled out round its old monastery island", 1900,
             "Filled from the 1870s into the 1920s; any year between the 1857 and 1929 stops draws the same.",
             ("except", (12.3585, 45.4255, 12.3700, 45.4320), [[(12.3628, 45.4266), (12.3652, 45.4266), (12.3652, 45.4286), (12.3628, 45.4286)]]), []),
            ("tronchetto", "Tronchetto", 1961, "Any year between the 1929 and 1991 stops draws the same.",
             ("polygon", [(12.3000, 45.4385), (12.3115, 45.4385), (12.3115, 45.4460), (12.3000, 45.4460)]), []),
            ("sacca-fisola", "Sacca Fisola, off the Giudecca", 1965, "Any year between the 1929 and 1991 stops draws the same.",
             ("polygon", [(12.3080, 45.4230), (12.3170, 45.4230), (12.3170, 45.4285), (12.3080, 45.4285)]), []),
            ("sacca-sessola", "Sacca Sessola", 1870,
             "Built from 1860 to 1870 of the spoil of the port works at Santa Marta; any year between the 1857 and 1929 stops draws the same.",
             ("polygon", [(12.3160, 45.4030), (12.3260, 45.4030), (12.3260, 45.4090), (12.3160, 45.4090)]), []),
        ],
    },
    {
        "harbour": "san-francisco",
        "bbox": (-122.46, 37.76, -122.35, 37.835),
        "source": SAN_FRANCISCO,
        "pieces": [
            ("san-francisco-yerba-buena-cove", "Yerba Buena Cove, Montgomery Street out to Front Street", 1854,
             "Montgomery Street was the shore in 1849; the cove's inner half was filled out to about Front and Fremont streets by the mid-1850s, round the ships beached in it (approximate); any year between the 1776 and 1857 stops draws the same.",
             ("cut", YERBA_BUENA, [(FRONT_STREET, (-122.4010, 37.7935))]), []),
            ("san-francisco-yerba-buena-front", "Yerba Buena Cove, Front Street out to the Embarcadero", 1865,
             "Filled beyond Front and Fremont streets out to East Street, now the Embarcadero, from the late 1850s; mostly filled by 1860 (Wikipedia, Yerba Buena Cove) and done by the later 1860s, before the seawall of 1878 (approximate); any year between the 1857 and 1929 stops draws the same.",
             ("cut", YERBA_BUENA, [(FRONT_STREET, (-122.3930, 37.7945))]), []),
            ("san-francisco-mission-bay", "Mission Bay", 1900,
             "Filled from the 1870s into the 1910s between Rincon Hill and Potrero Point; any year between the 1857 and 1929 stops draws the same.",
             ("polygon", [(-122.3990, 37.7790), (-122.3870, 37.7790), (-122.3830, 37.7640), (-122.3985, 37.7640)]), []),
            ("san-francisco-marina", "The Marina, beyond Chestnut Street", 1915,
             "The Harbor View marsh and cove, filled in 1912-1915 for the Panama-Pacific Exposition; any year between the 1857 and 1929 stops draws the same.",
             ("seaward", ["Chestnut Street"], (-122.4480, 37.7995, -122.4290, 37.8100)), []),
            ("treasure-island", "Treasure Island", 1937,
             "Built on the shoals north of Yerba Buena Island in 1936-1937; any year between the 1929 and 1991 stops draws the same.",
             ("polygon", [(-122.3800, 37.8150), (-122.3600, 37.8150), (-122.3600, 37.8330), (-122.3800, 37.8330)]), []),
        ],
    },
    {
        "harbour": "seattle",
        "bbox": (-122.38, 47.555, -122.31, 47.62),
        "source": SEATTLE,
        "pieces": [
            ("seattle-harbor-island", "Harbor Island", 1909,
             "Built from Duwamish dredge spoil in 1903-1909, between the West and East Waterways; any year between the 1857 and 1929 stops draws the same.",
             ("polygon", [(-122.3585, 47.5725), (-122.3462, 47.5700), (-122.3462, 47.5905), (-122.3585, 47.5905)]), []),
            ("seattle-sodo", "SoDo, the tideflats south of King Street", 1915,
             "Filled out from the foot of Beacon Hill from 1895 into the 1930s; any year between the 1857 and 1929 stops draws the same.",
             ("polygon", [(-122.3460, 47.5700), (-122.3220, 47.5700), (-122.3220, 47.5960), (-122.3460, 47.5960)]), []),
            ("seattle-waterfront", "The waterfront beyond Western Avenue", 1934,
             "Railroad Avenue stood on trestles over the bay until it was filled behind the seawall of 1916-1936; any year between the 1929 and 1991 stops draws the same.",
             ("seaward", ["Western Avenue"], (-122.3500, 47.6030, -122.3360, 47.6120)), []),
        ],
    },
    {
        "harbour": "mont-saint-michel",
        "bbox": (-1.70, 48.55, -1.35, 48.72),
        "source": MONT_SAINT_MICHEL,
        "pieces": [
            ("mont-saint-michel-west-polders", "The polders west of the Couesnon", 1880,
             "Diked out from Roz-sur-Couesnon after the Couesnon was canalised in 1863; any year between the 1857 and 1929 stops draws the same.",
             ("polygon", [(-1.6600, 48.6100), (-1.6200, 48.6020), (-1.5150, 48.6000), (-1.5150, 48.6300), (-1.6600, 48.6300)]), []),
            ("mont-saint-michel-east-polders", "The polders east of the Couesnon", 1900,
             "Diked out from Moidrey and Beauvoir in the later 19th century and the 1930s; any year between the 1857 and 1929 stops draws the same.",
             ("polygon", [(-1.5080, 48.5970), (-1.4600, 48.6050), (-1.4600, 48.6250), (-1.5080, 48.6250)]), []),
        ],
    },
    {
        "harbour": "sydney",
        "bbox": (151.17, -33.88, 151.24, -33.85),
        "source": SYDNEY,
        "pieces": [
            ("sydney-circular-quay", "Circular Quay, the head of Sydney Cove", 1845,
             "The Tank Stream's mouth, filled for the semicircular quay in 1837-1847; any year between the 1776 and 1857 stops draws the same.",
             ("polygon", [(151.2075, -33.8635), (151.2135, -33.8635), (151.2135, -33.8612), (151.2075, -33.8612)]), []),
            ("sydney-darling-harbour", "The head of Darling Harbour", 1880,
             "Cockle Bay's head, filled for the railway goods yards after the goods line reached Darling Harbour in 1855, into the 1880s, so the 1857 stop draws the bay; any year between the 1857 and 1929 stops draws the same.",
             ("polygon", [(151.1985, -33.8790), (151.2050, -33.8790), (151.2050, -33.8740), (151.1985, -33.8740)]), []),
            ("sydney-garden-island", "Captain Cook Graving Dock, joining Garden Island to Potts Point", 1945,
             "Garden Island was an island until the dock filled the water to Potts Point in 1940-1945; any year between the 1929 and 1991 stops draws the same.",
             ("polygon", [(151.2225, -33.8660), (151.2290, -33.8660), (151.2290, -33.8625), (151.2225, -33.8625)]), []),
        ],
    },
    {
        "harbour": "istanbul",
        "bbox": (28.92, 40.90, 29.16, 41.02),
        "source": ISTANBUL,
        "pieces": [
            ("istanbul-yenikapi", "The Yenikapı event area", 2015,
             "Filled out into the Sea of Marmara in 2013-2016; any year between the 1991 stop and Present draws the same.",
             ("polygon", [(28.9375, 40.9960), (28.9540, 40.9960), (28.9540, 41.0025), (28.9375, 41.0020)]), []),
            ("istanbul-haydarpasa-port", "Haydarpaşa port and quay fill", 1903,
             "Reclaimed quay and port breakwater basin built 1899-1903 for the Anatolian Railway terminus.",
             ("polygon", [(29.0155, 40.9960), (29.0195, 40.9960), (29.0195, 41.0050), (29.0155, 41.0050)]), []),
            ("istanbul-maltepe", "Maltepe Orhangazi coastal park", 2014,
             "Filled out into the Sea of Marmara southwest of Turgut Özal Bulvarı in 2012-2014.",
             ("polygon", [
                 (29.1074, 40.9435), (29.1097, 40.9409), (29.1135, 40.9361), (29.1161, 40.9330),
                 (29.1195, 40.9293), (29.1211, 40.9274), (29.1234, 40.9247), (29.1259, 40.9221),
                 (29.1284, 40.9192), (29.1200, 40.9160), (29.1000, 40.9400),
             ]), []),
        ],
    },
    {
        "harbour": "singapore",
        "bbox": (103.80, 1.24, 103.99, 1.34),
        "source": SINGAPORE,
        "pieces": [
            ("singapore-telok-ayer", "The Telok Ayer Reclamation, Singapore", 1890,
             "Telok Ayer Street was the shore; filled out to Robinson Road and Raffles Quay from 1879; any year between the 1857 and 1929 stops draws the same.",
             ("seaward", ["Telok Ayer Street"], (103.8440, 1.2782, 103.8530, 1.2834), (103.8515, 1.2790)), []),
            ("singapore-marina-bay", "Marina Bay, beyond Shenton Way and Raffles Quay", 1985,
             "Filled from the 1970s to 1992 beyond Shenton Way and Raffles Quay; any year between the 1929 and 1991 stops draws the same.",
             ("seaward", ["Shenton Way", "Raffles Quay"], (103.8460, 1.2730, 103.8555, 1.2818), (103.8530, 1.2760)), []),
            ("singapore-marina-south", "Marina South, Marina East and Marina Centre", 1985,
             "Filled from the 1970s to 1992 across the old roads beyond the Singapore River's mouth; any year between the 1929 and 1991 stops draws the same.",
             ("polygon", [(103.8555, 1.2650), (103.8800, 1.2650), (103.8800, 1.2935), (103.8555, 1.2935)]), []),
            ("singapore-beach-road", "Nicoll Highway and Marina Centre, beyond Beach Road", 1965,
             "Beach Road was the shore until the 1930s; filled from the 1950s to the 1970s; any year between the 1929 and 1991 stops draws the same.",
             ("seaward", ["Beach Road"], (103.8530, 1.2930, 103.8700, 1.3040), (103.8650, 1.2960)), []),
            ("singapore-marine-parade", "Marine Parade and East Coast Park", 1975,
             "East Coast Road was the shore; filled from 1966 into the 1980s; any year between the 1929 and 1991 stops draws the same.",
             ("seaward", ["East Coast Road", "Mountbatten Road", "Upper East Coast Road"], (103.8850, 1.2900, 103.9550, 1.3200)), []),
        ],
    },
    {
        "harbour": "mumbai",
        "bbox": (72.77, 18.88, 72.90, 19.07),
        "source": MUMBAI,
        "pieces": [
            ("bombay-flats", "The flats and breaches between Bombay's seven islands", 1845,
             "Filled from the Hornby Vellard (1784) to the Colaba Causeway (1838) and the 1840s; any year between the 1776 and 1857 stops draws the same.",
             ("except", (72.785, 18.885, 72.870, 19.046), SEVEN_ISLANDS), []),
            ("back-bay-marine-drive", "Marine Drive, filled out into Back Bay", 1940,
             "The Back Bay Reclamation, 1920-1940; its old shore drawn by hand along the railway.",
             ("polygon", [(72.8160, 18.9545), (72.8195, 18.9500), (72.8245, 18.9430), (72.8262, 18.9350), (72.8255, 18.9280),
                          (72.8170, 18.9255), (72.8150, 18.9400), (72.8120, 18.9500)]), []),
            ("nariman-point-cuffe-parade", "Nariman Point and Cuffe Parade", 1975,
             "Filled from the late 1960s into the 1970s; any year between the 1929 and 1991 stops draws the same.",
             ("polygon", [(72.8245, 18.9290), (72.8262, 18.9240), (72.8245, 18.9180), (72.8215, 18.9120), (72.8160, 18.9100),
                          (72.8120, 18.9180), (72.8120, 18.9290)]), []),
        ],
    },
    {
        "harbour": "tokyo-bay",
        "bbox": (139.70, 35.40, 140.15, 35.72),
        "source": TOKYO,
        "pieces": [
            ("tokyo-hibiya-fill", "Edo's first fill: the Hibiya inlet, Ginza's shore and Shiodome", 1620,
             "Filled for the castle town from the 1590s, the inlet mostly by the 1620s, and its last piece, Hama-rikyu's garden, in 1654; any year between the 1600 and 1655 stops draws the same. https://en.wikipedia.org/wiki/Hama-riky%C5%AB_Gardens",
             ("names", HIBIYA_FILL, []), []),
            ("tokyo-tsukuda-fill", "Tsukuda-jima, the fishermen's island", 1644,
             "Raised on the flat at the Sumida's mouth by fishermen from Settsu and finished in 1644. https://ja.wikipedia.org/wiki/%E4%BD%83_(%E6%9D%B1%E4%BA%AC%E9%83%BD%E4%B8%AD%E5%A4%AE%E5%8C%BA)",
             ("names", TSUKUDA_FILL, []), []),
            ("tokyo-tsukiji-fill", "Tsukiji's shore, filled after the great fire of 1657", 1658,
             "Filled from 1657 for the Hongan-ji the Meireki fire burned out of Asakusa. https://ja.wikipedia.org/wiki/%E7%AF%89%E5%9C%B0",
             ("names", TSUKIJI_FILL, []), []),
            ("tokyo-fukagawa-fill", "Fukagawa, filled east of the Sumida", 1700,
             "Mostly filled after the Meireki fire of 1657, by about 1700; any year between the 1655 and 1776 stops draws the same.",
             ("names", FUKAGAWA_FILL, []), []),
            ("tokyo-meiji-fill", "Tokyo Bay's Meiji and Taisho fill: Tsukishima, Shibaura, the Keihin works", 1920,
             "Filled from 1887 (Tsukishima) to 1928 (Asano's Tsurumi and Kawasaki works); any year between the 1857 and 1929 stops draws the same.",
             ("names", MEIJI_FILL, []), []),
            ("tokyo-showa-fill", "Tokyo Bay's Showa fill, Kawasaki to Sodegaura", 1970,
             "Filled from 1931 (Harumi) to the 1980s; any year between the 1929 and 1991 stops draws the same. Ichikawa, Funabashi and Narashino's fill, Chiba's port and Sodegaura's works, which the map's areas leave out, are drawn by hand seaward of their old shore, and the Central Breakwater's inner landfill round its outer one.",
             ("names", SHOWA_FILL, [FUNABASHI_FILL, CHIBA_PORT_FILL, SODEGAURA_FILL, CENTRAL_BREAKWATER]), []),
            ("tokyo-haneda-fill", "Haneda's first offshore runway", 1988,
             "The first stage of the airport's move into the bay, begun in 1984; its A runway (16R/34L) opened in July 1988.",
             HANEDA_1988, []),
            ("tokyo-heisei-fill", "Haneda's later offshore runways and the Central Breakwater's outer landfill", 2000,
             "Built from the late 1980s into the 2010s; any year between the 1991 and present stops draws the same.",
             ("rest", ("names", ["羽田空港三丁目", "令和島"], []), [HANEDA_1988]), []),
        ],
    },
]


def _outline_streets(outline):
    """The road names `outline` (see AREAS) is drawn from."""
    if outline[0] == "seaward":
        return set(outline[1])
    if outline[0] == "cut":
        names = {n for line, _ in outline[2] if isinstance(line[0], str) for n in line}
        return names | _outline_streets(outline[1])
    if outline[0] == "rest":
        return set().union(*(_outline_streets(o) for o in [outline[1], *outline[2]]))
    return set()


def _uses_divisions(outline):
    """Whether `outline` (see AREAS) needs Overture division areas."""
    if outline[0] in ("district", "names"):
        return True
    if outline[0] == "cut":
        return _uses_divisions(outline[1])
    if outline[0] == "rest":
        return any(_uses_divisions(o) for o in [outline[1], *outline[2]])
    return False


def _uses_airport(outline):
    """Whether `outline` (see AREAS) needs the Overture runways and taxiways."""
    if outline[0] in ("cut", "rest"):
        return _uses_airport(outline[1])
    return outline[0] == "airport"


def _holeless(shape):
    """`shape`'s polygons with no holes (made land rings have none): a polygon round a hole (an
    old island inside the fill) is cut in two by a 2 m slit north-south through the hole."""
    out = []
    todo = list(getattr(shape, "geoms", [shape]))
    while todo:
        q = todo.pop()
        if q.is_empty or q.geom_type != "Polygon":
            todo += [g for g in getattr(q, "geoms", []) if g.geom_type == "Polygon"]
            continue
        if not q.interiors:
            out.append(q)
            continue
        x = Polygon(q.interiors[0]).representative_point().x
        _, s, _, n = q.bounds
        slit = shapely.box(x - 1.0, s - 1.0, x + 1.0, n + 1.0)
        todo += list(getattr(q.difference(slit), "geoms", [q.difference(slit)]))
    return out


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
    rows = (
        made.cached(f"{key}-divisions", lambda: made.overture("divisions", "division_area", ["names", "subtype", "class", "geometry"], bbox))
        if any(_uses_divisions(piece[4]) for piece in area["pieces"])
        else []
    )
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
    streets |= {s for piece in area["pieces"] for s in _outline_streets(piece[4])}
    roads = made.cached(f"{key}-roads-{len(streets)}", lambda: made.segments(bbox, streets)) if streets else []
    airfield = None
    if any(_uses_airport(piece[4]) for piece in area["pieces"]):
        lines = [
            local(shapely.from_wkb(row["geometry"]))
            for row in made.cached(f"{key}-infrastructure", lambda: made.overture("base", "infrastructure", ["subtype", "class", "geometry"], bbox))
            if row["subtype"] == "airport" and row["class"] in ("runway", "taxiway")
        ]
        airfield = unary_union(lines).convex_hull.buffer(AIRFIELD_M)

    def airport(w, s_, e, n):
        """The hull of the runways and taxiways inside [w, s, e, n] (an area holding more than one)."""
        inside = Polygon([metres(w, s_), metres(e, s_), metres(e, n), metres(w, n)])
        return unary_union([g for g in lines if g.within(inside)]).convex_hull.buffer(AIRFIELD_M)

    def shape_of(outline):
        """The outline's shape, in metres (see AREAS)."""
        if outline[0] == "district":
            hood = hoods[outline[1]]
            others = unary_union([g for k, g in hoods.items() if k != outline[1]])
            shape = hood.union(hood.buffer(REACH_M).difference(others)).intersection(reach)
        elif outline[0] == "names":
            fill = unary_union([named(n) for n in outline[1]] + [Polygon([metres(*q) for q in r]) for r in outline[2]])
            # Grown out over the water only, never into the old land beside it.
            shape = fill.union(fill.buffer(REACH_M).difference(land)).intersection(reach)
        elif outline[0] == "seaward":
            # The road cuts its box in two or more; the parts holding water, or the part holding
            # the given point where today's shore is past the box, are the old sea.
            _, names, (w, s_, e, n), *at = outline
            clip = Polygon([metres(w, s_), metres(e, s_), metres(e, n), metres(w, n)])
            cut = unary_union([
                LineString([metres(*p) for p in coords]).buffer(ROAD_HALF_M)
                for street, coords in roads
                if street in names
            ])
            sides = getattr(clip.difference(cut), "geoms", [])
            share = [
                float(q.contains(Point(metres(*at[0])))) if at else q.difference(land).area / q.area
                for q in sides
            ]
            sea = [q for q, f in zip(sides, share) if f > SEA_SHARE * max(share, default=0.0)]
            assert sea and sum(q.area for q in sea) < 0.9 * clip.area, f"{pid}: its road does not cut its box"
            shape = unary_union(sea).intersection(reach)
        elif outline[0] == "except":
            # The box's land but the old islands in it, drawn by hand.
            _, (w, s_, e, n), islands = outline
            clip = Polygon([metres(w, s_), metres(e, s_), metres(e, n), metres(w, n)])
            old = unary_union([Polygon([metres(*q) for q in r]) for r in islands])
            shape = clip.difference(old).intersection(reach)
        elif outline[0] == "corridor":
            line = LineString([metres(*p) for p in outline[1]])
            shape = line.buffer(outline[2], cap_style="flat").intersection(reach)
        elif outline[0] == "polygon":
            shape = Polygon([metres(*p) for p in outline[1]]).intersection(reach)
        elif outline[0] == "cut":
            # The base outline's side of each line (a road by its names, or a line drawn by hand
            # as [(lon, lat), ...]) that holds the given point.
            _, base, cuts = outline
            shape = shape_of(base)
            for line, at in cuts:
                if isinstance(line[0], str):
                    cut = unary_union([LineString([metres(*p) for p in coords]) for street, coords in roads if street in line])
                else:
                    cut = LineString([metres(*p) for p in line])
                sides = list(getattr(shape.difference(cut.buffer(CUT_M)), "geoms", []))
                big = sorted((q.area for q in sides), reverse=True)
                assert len(big) > 1 and big[1] > 0.05 * shape.area, f"{outline}: {line} does not cut it"
                side = min(sides, key=lambda q: q.distance(Point(metres(*at))))
                shape = shape.intersection(side.buffer(2 * CUT_M))
        elif outline[0] == "rest":
            shape = shape_of(outline[1]).difference(unary_union([shape_of(o) for o in outline[2]]))
        else:
            shape = (airport(*outline[1]) if len(outline) > 1 else airfield).intersection(reach)
        return shape

    out = []
    for pid, name, made_ce, note, outline, keep in area["pieces"]:
        shape = shape_of(outline)
        if keep:
            old = unary_union([
                LineString([metres(*p) for p in coords]).buffer(KEEP_M)
                for street, coords in roads
                if street in keep
            ])
            shape = shape.difference(old)
        # Holes inside a district (its canals and docks) are filled; only old islands are kept.
        polygons = _holeless(shape) if outline[0] == "except" else [Polygon(q.exterior) for q in getattr(shape, "geoms", [shape])]
        parts = sorted(
            (q for q in polygons if q.area > MIN_PART_KM2 * 1e6),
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
def main(harbours_path, out_path, only=()):
    made.update(out_path, [p for area in AREAS if not only or area["harbour"] in only for p in trace(area, harbours_path)])


if __name__ == "__main__":
    configure(None)
    main(*sys.argv[1:3], only=sys.argv[3:])
