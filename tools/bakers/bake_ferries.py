"""Bake New York's small passenger ferries: their landings, berths and routes.

    python3 tools/bakers/bake_ferries.py CACHE

writes `data/culture/ferries.json`. CACHE is a folder of its own for the Overpass answer, which is
fetched when it isn't there yet.

- **Landings** are read off aerial photographs (USDA NAIP, 2023 and 2024) over the piers that
  OpenStreetMap has there: the floating barge, its gangways, the piles boats lie between, and
  where boats put their bows. Positions are metres east and north of the ferry stop in
  OpenStreetMap; headings are degrees clockwise from north.
- **Routes** follow the ferry ways of OpenStreetMap's route relations between the landings. A
  way's last stretch to a landing only marks the stop, so it is cut off; the game steers each boat
  to its berth itself (`timefly_core::maritime::ferries`).
- **Times** (`start_s` and `layover_s`) keep the boats apart all day. They are worked out by the
  game's own sailing rules, so this script keeps the ones it finds in the file and gives a new
  route 0; then run the ignored test `rewrite_the_ferry_times` (`timefly_core`).
"""

import argparse
import heapq
import json
import math
import sys
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/bake"))
from timefly_bake.log import configure, traced

OUT = ROOT / "data/culture/ferries.json"
OVERPASS = "https://overpass-api.de/api/interpreter"
QUERY = """[out:json][timeout:180];
relation["route"="ferry"]["network"~"^(NYC Ferry|NY Waterway)$"](40.5,-74.3,40.95,-73.7);
out body geom;"""

M_PER_LAT = 111_195.0
# A route's line starts this far (m) from the landings at its ends.
CLEAR_OF_LANDING_M = 110.0
# Two ends of ways this close (m) are one place: some ways end at a stop's other side.
JOIN_M = 45.0
# The line's points may leave the way by this much (m).
TOLERANCE_M = 3.0


def _barge(at, heading, size, roof="arched"):
    """A floating landing: its middle, the heading of its length, length and width."""
    return {"at": at, "heading": heading, "size": size, "roof": roof}


def _gangway(a, b, width=3.0):
    return {"from": a, "to": b, "width": width}


# id: (name, the stop, barges, gangways, piles, berths {id: (bow, heading)}).
LANDINGS = {
    # NYC Ferry.
    "long-island-city": (
        "Long Island City",
        (40.7483294, -73.9577842),
        [_barge((6.7, 11.9), 28.2, (26.0, 10.7))],
        [_gangway((10.8, 8.3), (23.3, 1.0))],
        [],
        {"south": ((0.2, -0.3), 28.2), "north": ((13.3, 24.1), 208.2)},
    ),
    "east-34th-street": (
        "East 34th Street",
        (40.7435089, -73.9710005),
        [
            _barge((8.6, 14.4), 29.7, (33.0, 10.6), None),
            _barge((44.5, 76.0), 29.8, (29.0, 10.4), None),
        ],
        [_gangway((14.8, 29.0), (21.5, 40.0)), _gangway((37.0, 63.0), (33.0, 56.5))],
        [],
        {
            "south": ((0.1, -0.5), 29.7),
            "south-side": ((13.8, 11.4), 299.7),
            "north": ((52.1, 89.2), 209.8),
            "north-side": ((49.6, 73.1), 299.8),
        },
    ),
    "hunters-point-south": (
        "Hunters Point South",
        (40.7418457, -73.9613465),
        [_barge((2.9, -0.7), 105.0, (7.0, 7.6), None)],
        [_gangway((6.0, 0.6), (23.5, -4.0), 2.6)],
        [],
        {"west": ((-1.1, 0.2), 105.0)},
    ),
    "greenpoint": (
        "Greenpoint",
        (40.7313641, -73.9636871),
        [_barge((5.1, 0.4), 176.3, (22.3, 10.2), None)],
        [_gangway((10.0, 1.5), (34.0, 3.4))],
        [],
        {"west": ((-0.6, 0.4), 86.3)},
    ),
    "north-williamsburg": (
        "North Williamsburg",
        (40.7209266, -73.9648885),
        [_barge((-0.8, -8.4), 45.4, (20.9, 11.3), None)],
        [_gangway((2.5, -13.0), (43.0, -50.0))],
        [(-2.5, 14.5), (-18.0, 7.0), (-13.0, 2.5), (-25.5, -8.5)],
        {"north-west": ((-0.7, 0.2), 135.4)},
    ),
    "south-williamsburg": (
        "South Williamsburg",
        (40.7087606, -73.9702642),
        [_barge((4.4, -3.6), 34.9, (27.7, 10.6))],
        [_gangway((10.0, -6.5), (29.0, -21.5))],
        [(-19.3, 14.0), (-9.7, 6.8), (1.6, 22.8)],
        {"north-west": ((3.8, 5.5), 124.9)},
    ),
    "dumbo": (
        "DUMBO",
        (40.7037337, -73.9958364),
        [_barge((13.8, -10.0), 124.6, (34.2, 10.0), None)],
        [_gangway((26.5, -18.5), (43.0, -30.5))],
        [(11.2, 11.7), (15.8, 20.0), (29.5, 12.5), (34.7, 17.5), (37.5, -6.0)],
        {"east": ((25.0, -11.2), 214.6), "west": ((11.2, -1.4), 214.6)},
    ),
    "atlantic-avenue": (
        "Atlantic Avenue",
        (40.6924305, -74.0020061),
        [_barge((-4.7, -12.1), 20.9, (25.1, 9.6))],
        [_gangway((0.2, -13.2), (16.5, -19.3))],
        [(-22.0, 11.5), (-22.0, -6.0), (-33.5, -19.0)],
        {"north": ((-6.7, -3.0), 110.9), "south": ((-12.0, -16.7), 110.9)},
    ),
    "pier-11": (
        "Pier 11, Wall Street",
        (40.7024496, -74.0055028),
        [
            _barge((-50.6, 43.4), 138.9, (32.9, 10.5), None),
            _barge((-82.4, 80.5), 139.0, (33.0, 10.5), None),
            _barge((-19.2, 74.0), 146.8, (32.9, 10.0), None),
            _barge((-57.0, 115.2), 149.0, (33.0, 10.5), None),
        ],
        [
            _gangway((-53.0, 53.0), (-49.5, 60.5)),
            _gangway((-86.0, 91.0), (-81.0, 98.0)),
            _gangway((-23.5, 72.0), (-35.0, 73.0)),
            _gangway((-61.5, 113.0), (-69.0, 111.0)),
        ],
        [],
        {
            "point": ((8.0, 5.7), 319.0),
            "south": ((-40.6, 29.2), 330.0),
            "south-side": ((-48.5, 32.6), 48.9),
            "west-a": ((-80.3, 69.7), 49.0),
            "west-b": ((-92.9, 84.2), 49.0),
            "east-side-a": ((-19.1, 83.6), 236.8),
            "east-side-b": ((-10.3, 70.2), 236.8),
            "north-side": ((-51.5, 117.6), 239.0),
        },
    ),
    "corlears-hook": (
        "Corlears Hook",
        (40.7101581, -73.9793916),
        [_barge((13.5, 2.1), 85.7, (27.1, 10.4))],
        [_gangway((12.6, 7.5), (11.0, 32.5))],
        [(-15.6, 7.0), (42.0, 12.0)],
        {"south": ((13.9, -3.7), 355.7)},
    ),
    "stuyvesant-cove": (
        "Stuyvesant Cove",
        (40.73187, -73.972893),
        [_barge((-1.8, 11.9), 169.6, (23.7, 10.4))],
        [_gangway((-7.0, 11.4), (-58.0, 1.5))],
        [(-15.6, 40.0), (-4.7, -17.0)],
        {"south": ((0.5, -0.6), 349.6), "north": ((-4.1, 24.4), 169.6)},
    ),
    "east-90th-street": (
        "East 90th Street",
        (40.7774839, -73.9420498),
        [_barge((-10.0, -0.4), 119.4, (26.9, 10.6))],
        [_gangway((-13.8, -5.0), (-19.0, -15.0))],
        [(-17.0, 23.0), (4.0, 25.0), (-2.0, 14.0), (13.0, 6.0), (-3.0, -23.0)],
        {"east": ((0.3, 0.5), 209.4), "west": ((-14.6, 8.9), 209.4)},
    ),
    "roosevelt-island": (
        "Roosevelt Island",
        (40.7567116, -73.9525825),
        [_barge((9.0, 11.4), 34.4, (28.4, 10.5))],
        [_gangway((3.6, 14.0), (-14.0, 25.8))],
        [],
        {"east": ((13.9, 8.0), 304.4), "north": ((17.3, 23.6), 214.4)},
    ),
    "astoria": (
        "Astoria",
        (40.7717123, -73.9358045),
        [_barge((8.7, 2.1), 111.2, (27.0, 10.5))],
        [_gangway((11.0, 7.0), (20.0, 30.5))],
        [(0.8, -24.0), (2.8, -18.0)],
        {"west": ((-4.3, 7.2), 111.2), "south": ((14.0, -5.8), 21.2)},
    ),
    "soundview": (
        "Soundview",
        (40.8041653, -73.8486782),
        [_barge((-0.3, 4.0), 59.0, (28.0, 9.6))],
        [_gangway((-4.0, 9.0), (-17.0, 30.5))],
        [(-29.5, -3.5), (19.8, 27.0)],
        {"south": ((2.8, -1.3), 329.0)},
    ),
    "ferry-point-park": (
        "Ferry Point Park",
        (40.8054857, -73.837455),
        [_barge((13.4, -3.3), 104.6, (27.2, 10.3))],
        [_gangway((15.5, 2.0), (34.0, 66.5))],
        [(-12.0, 13.0), (45.0, -2.5)],
        {"west": ((-0.4, 0.3), 104.6)},
    ),
    "rockaway": (
        "Rockaway",
        (40.584192, -73.8317386),
        [_barge((12.4, 4.6), 71.7, (26.0, 9.9))],
        [_gangway((13.8, -0.2), (21.0, -19.5))],
        [],
        {"west": ((-0.5, 0.3), 71.7)},
    ),
    "sunset-park": (
        "Sunset Park",
        (40.6462989, -74.0264841),
        [_barge((4.2, -3.1), 37.8, (27.9, 10.0), None)],
        [_gangway((8.2, -5.0), (24.0, -17.5))],
        [],
        {"west": ((-0.2, 0.3), 127.8)},
    ),
    "red-hook": (
        "Red Hook",
        (40.6809913, -74.0133115),
        [_barge((-2.9, -6.3), 132.2, (26.0, 10.3))],
        [_gangway((-6.5, -10.5), (-27.0, -28.5))],
        [(12.8, 13.3), (8.3, 7.5)],
        {"east": ((5.4, -6.1), 222.2)},
    ),
    "governors-island": (
        "Governors Island",
        (40.6867676, -74.0165035),
        [_barge((2.2, -13.7), 174.2, (27.8, 10.0))],
        [_gangway((-2.5, -13.2), (-31.0, -15.2))],
        [],
        {"east": ((8.1, -7.2), 264.2)},
    ),
    "st-george": (
        "St. George",
        (40.6460869, -74.0741749),
        [_barge((-7.0, -3.6), 140.7, (27.3, 10.5))],
        [
            _gangway((-10.8, -7.2), (-31.0, -21.0)),
            _gangway((-30.0, -20.3), (-70.0, -49.5), 5.5),
        ],
        [
            (3.0, 27.5),
            (-4.0, 22.0),
            (14.0, 13.0),
            (7.0, 8.0),
            (24.0, -0.5),
            (17.0, -6.0),
        ],
        {"north": ((-7.5, 6.0), 230.7)},
    ),
    "bay-ridge": (
        "Bay Ridge",
        (40.6399126, -74.0381572),
        [_barge((4.6, -5.6), 109.7, (25.7, 10.8))],
        [_gangway((5.0, -11.0), (-3.8, -34.0))],
        [(10.5, 11.5), (12.5, 16.5)],
        {"north": ((-0.4, 2.3), 199.7)},
    ),
    "brooklyn-navy-yard": (
        "Brooklyn Navy Yard",
        (40.70175, -73.97357),
        [_barge((0.7, 2.4), 48.7, (26.7, 10.6), None)],
        [_gangway((4.8, -1.2), (17.0, -14.5))],
        [(-25.0, 11.7), (-20.0, 5.3), (-16.5, 22.7), (-9.3, 14.0), (2.0, 24.0)],
        {"north": ((2.5, 11.9), 138.7), "west": ((-8.2, 2.6), 138.7)},
    ),
    # Shared, and NY Waterway's.
    "west-39th-street": (
        "Midtown, West 39th Street",
        (40.760592, -74.0039047),
        [],
        [],
        [(-21.0, 44.5), (-1.0, 33.0), (-41.0, -7.0), (-27.0, -15.0)],
        {
            "a": ((-9.1, -6.4), 118.6),
            "b": ((-2.4, 5.9), 118.6),
            "c": ((4.3, 18.2), 118.6),
            "d": ((13.4, 34.8), 118.6),
        },
    ),
    "brookfield-place": (
        "Brookfield Place",
        (40.7151567, -74.0180709),
        [_barge((25.0, -17.0), 97.8, (54.0, 53.0), "tented")],
        [],
        [],
        {
            "north-a": ((25.5, 11.0), 187.8),
            "north-b": ((10.5, 13.0), 187.8),
            "west-a": ((-1.3, -4.0), 97.8),
            "west-b": ((-3.4, -19.5), 97.8),
        },
    ),
    "port-imperial": (
        "Port Imperial",
        (40.7765607, -74.010425),
        [
            _barge((41.5, 4.3), 28.0, (32.0, 11.5)),
            _barge((15.3, -41.0), 28.0, (32.0, 11.5)),
        ],
        [
            _gangway((36.5, 7.0), (23.5, 14.5), 5.0),
            _gangway((24.5, 14.5), (2.0, 19.5), 6.0),
            _gangway((10.5, -38.0), (-3.5, -30.5), 5.0),
            _gangway((-3.5, -30.0), (-18.5, -15.5), 6.0),
            _gangway((35.0, -10.5), (26.5, -26.5), 5.0),
        ],
        [
            (56.0, -4.0),
            (67.0, -10.5),
            (29.5, -50.0),
            (39.0, -56.0),
            (41.5, -26.0),
            (53.0, -32.0),
        ],
        {
            "north-a": ((51.2, 8.2), 298.0),
            "north-b": ((43.7, -6.0), 298.0),
            "south-a": ((25.0, -37.0), 298.0),
            "south-b": ((17.5, -51.2), 298.0),
        },
    ),
    "lincoln-harbor": (
        "Lincoln Harbor",
        (40.7587207, -74.0226626),
        [_barge((-2.8, 0.4), 118.0, (7.0, 6.0), None)],
        [_gangway((-5.5, 2.0), (-13.5, 7.5), 2.6)],
        [(6.0, 9.0), (17.0, 3.5), (24.0, -1.0), (33.0, -7.5)],
        {"east": ((0.8, -1.5), 298.0)},
    ),
    "hoboken-14th-street": (
        "Hoboken 14th Street",
        (40.7529354, -74.0225196),
        [_barge((-1.0, -3.3), 14.0, (6.6, 6.4), None)],
        [_gangway((-2.0, -6.2), (-5.0, -20.5), 2.6)],
        [],
        {"east": ((2.8, -4.2), 283.0)},
    ),
    "hoboken-terminal": (
        "Hoboken Terminal",
        (40.7350368, -74.0265592),
        [_barge((14.0, -51.0), 116.5, (29.6, 9.7))],
        [_gangway((0.5, -44.2), (-13.0, -36.0))],
        [],
        {
            "end": ((27.7, -57.9), 296.5),
            "side": ((22.8, -48.9), 206.5),
            "slip": ((30.0, 50.5), 293.0),
        },
    ),
    "paulus-hook": (
        "Paulus Hook",
        (40.713823, -74.0321239),
        [],
        [],
        [],
        {
            "a": ((10.1, -0.8), 188.4),
            "b": ((-6.0, 1.7), 188.4),
            "c": ((-40.0, 6.7), 188.4),
        },
    ),
    "liberty-harbor": (
        "Liberty Harbor",
        (40.7112739, -74.0434266),
        [_barge((-2.0, 0.0), 98.0, (6.4, 5.8), None)],
        [
            _gangway((-4.8, 0.4), (-20.0, 2.6), 2.4),
            _gangway((-20.0, 2.6), (-18.0, 16.5), 2.4),
        ],
        [],
        {"south": ((1.4, -4.2), 318.0)},
    ),
    "edgewater": (
        "Edgewater",
        (40.8279124, -73.9696719),
        [_barge((-4.9, 1.0), 24.7, (19.6, 9.9))],
        [_gangway((-9.0, 3.0), (-22.0, 10.5), 3.5)],
        [],
        {"east": ((0.1, -1.3), 294.7)},
    ),
}

# id: (network, name, OpenStreetMap's route refs, boats an hour, the calls out). The way back
# calls at the same berths in reverse. A second berth is the one used on the way back.
ROUTES = {
    "east-river": (
        "nyc-ferry",
        "East River",
        ("ER",),
        3,
        [
            ("pier-11", "east-side-a"),
            ("dumbo", "west", "east"),
            ("south-williamsburg", "north-west"),
            ("north-williamsburg", "north-west"),
            ("greenpoint", "west"),
            ("hunters-point-south", "west"),
            ("east-34th-street", "south"),
        ],
    ),
    "astoria": (
        "nyc-ferry",
        "Astoria",
        ("AST",),
        2,
        [
            ("pier-11", "north-side"),
            ("brooklyn-navy-yard", "west", "north"),
            ("east-34th-street", "south-side", "north"),
            ("long-island-city", "south", "north"),
            ("roosevelt-island", "east", "north"),
            ("astoria", "west", "south"),
            ("east-90th-street", "west"),
        ],
    ),
    "rockaway-soundview": (
        "nyc-ferry",
        "Rockaway to Soundview",
        ("RWS",),
        2,
        [
            ("rockaway", "west"),
            ("sunset-park", "west"),
            ("pier-11", "point"),
            ("stuyvesant-cove", "south", "north"),
            ("east-34th-street", "north-side"),
            ("east-90th-street", "east"),
            ("soundview", "south"),
            ("ferry-point-park", "west"),
        ],
    ),
    "south-brooklyn": (
        "nyc-ferry",
        "South Brooklyn",
        ("SBK",),
        2,
        [
            ("governors-island", "east"),
            ("red-hook", "east"),
            ("atlantic-avenue", "south"),
            ("pier-11", "east-side-b"),
            ("corlears-hook", "south"),
            ("east-34th-street", "south-side"),
        ],
    ),
    "st-george": (
        "nyc-ferry",
        "St. George",
        ("STG",),
        2,
        [
            ("west-39th-street", "a"),
            ("brookfield-place", "west-b"),
            ("st-george", "north"),
            ("bay-ridge", "north"),
            ("atlantic-avenue", "north"),
            ("pier-11", "south"),
        ],
    ),
    "lincoln-harbor-midtown": (
        "ny-waterway",
        "Lincoln Harbor to Midtown",
        ("LH-H14-M",),
        2,
        [
            ("lincoln-harbor", "east"),
            ("hoboken-14th-street", "east"),
            ("west-39th-street", "b"),
        ],
    ),
    "hoboken-pier-11": (
        "ny-waterway",
        "Hoboken Terminal to Pier 11",
        ("HT-11",),
        3,
        [("hoboken-terminal", "end"), ("pier-11", "west-a")],
    ),
    "hoboken-brookfield-place": (
        "ny-waterway",
        "Hoboken Terminal to Brookfield Place",
        ("HT-BPC",),
        4,
        [("hoboken-terminal", "side"), ("brookfield-place", "north-a")],
    ),
    "liberty-harbor-pier-11": (
        "ny-waterway",
        "Liberty Harbor to Pier 11",
        ("MB-PH-11",),
        2,
        [("liberty-harbor", "south"), ("paulus-hook", "a"), ("pier-11", "west-b")],
    ),
    "paulus-hook-midtown": (
        "ny-waterway",
        "Paulus Hook to Midtown",
        ("PH-HT-M",),
        2,
        [("paulus-hook", "b"), ("hoboken-terminal", "slip"), ("west-39th-street", "c")],
    ),
    "paulus-hook-brookfield-place": (
        "ny-waterway",
        "Paulus Hook to Brookfield Place",
        ("PH-BPC",),
        3,
        [("paulus-hook", "c"), ("brookfield-place", "north-b")],
    ),
    "port-imperial-midtown": (
        "ny-waterway",
        "Port Imperial to Midtown",
        ("PI-M",),
        4,
        [("port-imperial", "north-b"), ("west-39th-street", "d")],
    ),
    "port-imperial-pier-11": (
        "ny-waterway",
        "Port Imperial to Pier 11",
        ("PI-H14-BPC-11",),
        2,
        [
            ("port-imperial", "south-a"),
            ("hoboken-14th-street", "east"),
            ("brookfield-place", "west-a"),
            ("pier-11", "south-side"),
        ],
    ),
    "edgewater-midtown": (
        "ny-waterway",
        "Edgewater to Midtown",
        ("E-PI-M",),
        2,
        [
            ("edgewater", "east"),
            ("port-imperial", "north-a"),
            ("west-39th-street", "c"),
        ],
    ),
}

SOURCES = [
    "OpenStreetMap contributors: ferry route relations, stops and piers (ODbL). https://www.openstreetmap.org/copyright",
    "USDA National Agriculture Imagery Program, 2023 and 2024 (public domain), through Microsoft's Planetary Computer: the landings' shapes, piles and berths.",
    "NYC Ferry (2025). Systemwide, route-specific changes now in effect. https://ferry.nyc/blog/systemwide-route-specific-changes-now-in-effect",
]


def _metres(a, b):
    """How far (m) east and north of `a` the point `b` is."""
    lon = M_PER_LAT * math.cos(math.radians(a[0]))
    return (b[1] - a[1]) * lon, (b[0] - a[0]) * M_PER_LAT


def _moved(stop, at):
    lon = M_PER_LAT * math.cos(math.radians(stop[0]))
    return [round(stop[0] + at[1] / M_PER_LAT, 7), round(stop[1] + at[0] / lon, 7)]


def _distance(a, b):
    return math.hypot(*_metres(a, b))


@traced
def fetch(cache):
    cache.mkdir(parents=True, exist_ok=True)
    path = cache / "ferries.json"
    if not path.exists():
        data = urllib.parse.urlencode({"data": QUERY}).encode()
        request = urllib.request.Request(OVERPASS, data, {"User-Agent": "timefly-bake"})
        with urllib.request.urlopen(request, timeout=200) as answer:
            path.write_bytes(answer.read())
    return json.loads(path.read_text())["elements"]


def _lines_of(elements, refs):
    """The ferry ways of the route relations `refs`, each a list of [lat, lon]."""
    ways = {
        e["id"]: e["geometry"]
        for e in elements
        if e["type"] == "way" and "geometry" in e
    }
    found = {}
    for relation in elements:
        if relation["type"] != "relation" or relation["tags"].get("ref") not in refs:
            continue
        for m in relation["members"]:
            if m["type"] == "way" and m["role"] == "":
                line = m.get("geometry") or ways[m["ref"]]
                found[m["ref"]] = [(p["lat"], p["lon"]) for p in line]
    if not found:
        raise SystemExit(f"no route {refs} in OpenStreetMap")
    return list(found.values())


def _course(lines, a, b):
    """The shortest way along `lines` from near `a` to near `b`."""
    points, ends = [], []
    links = {}

    def link(i, j, far):
        links.setdefault(i, []).append((j, far))
        links.setdefault(j, []).append((i, far))

    for line in lines:
        first = len(points)
        points.extend(line)
        for k in range(first + 1, len(points)):
            link(k - 1, k, _distance(points[k - 1], points[k]))
        ends += [first, len(points) - 1]
    for i, p in enumerate(ends):
        for q in ends[i + 1 :]:
            far = _distance(points[p], points[q])
            if far < JOIN_M:
                # A little dearer than sailing it, so that a way is kept to where there is one.
                link(p, q, far * 1.5 + 0.1)
    nearest = [
        min(range(len(points)), key=lambda k: _distance(points[k], end))
        for end in (a, b)
    ]
    best, queue = {nearest[0]: (0.0, None)}, [(0.0, nearest[0])]
    while queue:
        far, k = heapq.heappop(queue)
        if k == nearest[1]:
            break
        if far > best[k][0]:
            continue
        for j, more in links[k]:
            if far + more < best.get(j, (math.inf,))[0]:
                best[j] = (far + more, k)
                heapq.heappush(queue, (far + more, j))
    if nearest[1] not in best:
        raise SystemExit(f"no way from {a} to {b}")
    out, k = [], nearest[1]
    while k is not None:
        out.append(points[k])
        k = best[k][1]
    return out[::-1]


def _trimmed(line, a, b):
    """`line` without its ends within [`CLEAR_OF_LANDING_M`] of `a` and `b`."""
    fine = [line[0]]
    for p in line[1:]:
        last = fine[-1]
        steps = max(1, math.ceil(_distance(last, p) / 10.0))
        fine += [
            (
                last[0] + (p[0] - last[0]) * k / steps,
                last[1] + (p[1] - last[1]) * k / steps,
            )
            for k in range(1, steps + 1)
        ]
    clear = min(CLEAR_OF_LANDING_M, _distance(a, b) * 0.4)
    from_a = max((k for k, p in enumerate(fine) if _distance(p, a) < clear), default=-1)
    rest = fine[from_a + 1 :]
    to_b = next((k for k, p in enumerate(rest) if _distance(p, b) < clear), len(rest))
    return rest[:to_b] or [fine[len(fine) // 2]]


def _simplified(line):
    if len(line) < 3:
        return line
    (dx, dy) = _metres(line[0], line[-1])
    length = math.hypot(dx, dy) or 1e-9

    def off(p):
        x, y = _metres(line[0], p)
        return abs(x * dy - y * dx) / length

    far, k = max((off(p), k) for k, p in enumerate(line))
    if far < TOLERANCE_M:
        return [line[0], line[-1]]
    return _simplified(line[: k + 1])[:-1] + _simplified(line[k:])


def _landing_row(key):
    name, stop, barges, gangways, piles, berths = LANDINGS[key]
    return {
        "id": key,
        "name": name,
        "barges": [
            {
                "at": _moved(stop, b["at"]),
                "heading_deg": b["heading"],
                "size_m": list(b["size"]),
                "roof": b["roof"],
            }
            for b in barges
        ],
        "gangways": [
            {
                "from": _moved(stop, g["from"]),
                "to": _moved(stop, g["to"]),
                "width_m": g["width"],
            }
            for g in gangways
        ],
        "piles": [_moved(stop, p) for p in piles],
        "berths": [
            {"id": k, "bow": _moved(stop, bow), "heading_deg": heading}
            for k, (bow, heading) in berths.items()
        ],
    }


def _route_row(key, elements, times):
    network, name, refs, per_hour, out = ROUTES[key]
    lines = _lines_of(elements, refs)
    # Out by the first berth and back by the last, the ends called at once.
    calls = [(c[0], c[1]) for c in out] + [(c[0], c[-1]) for c in out[-2:0:-1]]
    rows = []
    for k, (landing, berth) in enumerate(calls):
        a, b = LANDINGS[landing][1], LANDINGS[calls[(k + 1) % len(calls)][0]][1]
        line = _simplified(_trimmed(_course(lines, a, b), a, b))
        rows.append(
            {
                "landing": landing,
                "berth": berth,
                "then": [[round(p[0], 6), round(p[1], 6)] for p in line],
            }
        )
    return {
        "id": key,
        "network": network,
        "name": name,
        "headway_s": 3600 // per_hour,
        "start_s": times[0],
        "layover_s": times[1],
        "calls": rows,
    }


@traced
def written(table):
    """The table as JSON, one landing or call a line."""
    dumps = json.dumps
    out = ["{", '  "sources": [']
    out.append(
        ",\n".join(f"    {dumps(s, ensure_ascii=False)}" for s in table["sources"])
    )
    out += ["  ],", '  "landings": [']
    out.append(",\n".join(f"    {dumps(row)}" for row in table["landings"]))
    out += ["  ],", '  "routes": [']
    routes = []
    for r in table["routes"]:
        head = {k: v for k, v in r.items() if k != "calls"}
        calls = ",\n".join(f"      {dumps(c)}" for c in r["calls"])
        routes.append(f'    {dumps(head)[:-1]}, "calls": [\n{calls}\n    ]}}')
    out.append(",\n".join(routes))
    out += ["  ]", "}"]
    return "\n".join(out) + "\n"


@traced
def bake(elements, times):
    return {
        "sources": SOURCES,
        "landings": [_landing_row(k) for k in LANDINGS],
        "routes": [_route_row(k, elements, times.get(k, (0, 0))) for k in ROUTES],
    }


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("cache", type=Path)
    cache = parser.parse_args().cache
    configure(cache)
    times = {}
    if OUT.exists():
        routes = json.loads(OUT.read_text())["routes"]
        times = {r["id"]: (r["start_s"], r.get("layover_s", 0)) for r in routes}
    OUT.write_text(written(bake(fetch(cache), times)))
    print(f"wrote {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
