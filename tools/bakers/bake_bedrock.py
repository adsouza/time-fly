#!/usr/bin/env python3
"""Bake a compact global bedrock geology grid (`data/terrain/bedrock.bin`) from Macrostrat.

Downloads (or reads cached) Macrostrat carto zoom-3 Mapbox Vector Tiles (`z=3`, 64 tiles) and
`defs/sources` metadata, decodes polygons with a pure-Python MVT protobuf reader, classifies each
polygon into a 16-class lithology, a carbonate flag, and an 8-band stratigraphic age, and
rasterizes onto a 0.25-degree global equirectangular WGS84 grid (1440 x 720, north to south,
west to east).

Layout of `bedrock.bin` (little-endian):
  0..4   magic b"TFB1"
  4..6   cols u16 (1440)
  6..8   rows u16 (720)
  8      flags u8 (1 = zstd-compressed payload, 0 = raw payload)
  9..12  reserved [0, 0, 0]
  12..16 raw_len u32 (cols * rows = 1,036,800)
  16..   payload (1 byte per cell):
           bits 0..=3  lithology (0..=15)
           bit  4      carbonate_flag (primary or secondary carbonate, excl. unconsolidated/pure marble)
           bits 5..=7  age_band (0..=7)

Run:
  tools/bake/.venv/bin/python tools/bakers/bake_bedrock.py --update-sources
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import re
import struct
import sys
import urllib.error
import urllib.request
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

import numpy as np
import zstandard
from rasterio.features import rasterize
from rasterio.transform import from_bounds
from shapely.geometry import Polygon

_REPO_ROOT = Path(__file__).resolve().parents[2]
_BAKE = str(_REPO_ROOT / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import configure, traced  # noqa: E402

MAGIC = b"TFB1"
COLS = 1440
ROWS = 720
RAW_LEN = COLS * ROWS
FLAG_ZSTD = 1
ZSTD_LEVEL = 19

ZOOM = 3
TILE_URL_TEMPLATE = "https://tiles.macrostrat.org/carto/3/{x}/{y}.mvt"
SOURCES_META_URL = (
    "https://macrostrat.org/api/v2/defs/sources"
    "?source_id=2,7,11,147,154,190,1087&format=json"
)
SNAPSHOT_NAME = "macrostrat-carto-z3"
FALLBACK_SOURCE_ID = 154
EXPECTED_SOURCE_IDS = frozenset({2, 7, 11, 147, 154, 190, 1087})

# Lithology enum (bits 0..=3). Must stay in lockstep with crates/timefly_core/src/region/bedrock.rs.
LITH_NONE = 0
LITH_UNCONSOLIDATED = 1
LITH_CARBONATE = 2
LITH_SANDSTONE = 3
LITH_SHALE = 4
LITH_SEDIMENTARY = 5
LITH_EVAPORITE = 6
LITH_MAFIC_VOLCANIC = 7
LITH_FELSIC_VOLCANIC = 8
LITH_VOLCANIC = 9
LITH_GRANITIC = 10
LITH_MAFIC_PLUTONIC = 11
LITH_SCHIST_SLATE = 12
LITH_GNEISS = 13
LITH_QUARTZITE_MARBLE = 14
LITH_METAMORPHIC = 15

LITH_NAMES = (
    "none",
    "unconsolidated",
    "carbonate",
    "sandstone",
    "shale",
    "sedimentary",
    "evaporite",
    "mafic-volcanic",
    "felsic-volcanic",
    "volcanic",
    "granitic",
    "mafic-plutonic",
    "schist-slate",
    "gneiss",
    "quartzite-marble",
    "metamorphic",
)

CARBONATE_FLAG = 0x10

# Stratigraphic age bands (bits 5..=7). Must stay in lockstep with Rust AgeBand.
AGE_UNKNOWN = 0
AGE_QUATERNARY = 1
AGE_CENOZOIC = 2
AGE_CRETACEOUS = 3
AGE_JURASSIC_TRIASSIC = 4
AGE_LATE_PALEOZOIC = 5
AGE_EARLY_PALEOZOIC = 6
AGE_PRECAMBRIAN = 7

AGE_NAMES = (
    "unknown",
    "quaternary",
    "cenozoic",
    "cretaceous",
    "jurassic-triassic",
    "late-paleozoic",
    "early-paleozoic",
    "precambrian",
)

UPSTREAM_SOURCES: dict[int, dict[str, Any]] = {
    2: {
        "source_id": 2,
        "name": "Geological map of the Arctic (GSC Map 2159A)",
        "citation": "Harrison, J.C., St-Onge, M.R., Petrov, O.V., Strelnikov, S.I., Lopatin, B.G., Wilson, F.H., Tella, S., Paul, D., Lynds, T., Shokalsky, S.P., Hults, C.K., Bergman, S., Jepsen, H.F., & Solli, A. (2011). Geological map of the Arctic. Geological Survey of Canada, Map 2159A, scale 1:5,000,000.",
        "doi": "https://doi.org/10.4095/287868",
        "licence": "Open Government Licence - Canada (redistributed by Macrostrat under CC BY 4.0)",
    },
    7: {
        "source_id": 7,
        "name": "Database of the Geologic Map of North America (GMNA)",
        "citation": "Garrity, C.P., & Soller, D.R. (2009). Database of the Geologic Map of North America; adapted from the map by J.C. Reed, Jr. and others (2005). U.S. Geological Survey Data Series 424.",
        "url": "https://pubs.usgs.gov/ds/424/",
        "licence": "U.S. Public Domain (redistributed by Macrostrat under CC BY 4.0)",
    },
    11: {
        "source_id": 11,
        "name": "Surface Geology of Australia, 1:2,500,000 scale",
        "citation": "Raymond, O.L., Liu, S., Gallagher, R., Zhang, W., & Highet, L.M. (2012). Surface Geology of Australia 1:2.5 million scale dataset 2012 edition. Geoscience Australia, Canberra.",
        "url": "https://pid.geoscience.gov.au/dataset/ga/73140",
        "licence": "CC BY 4.0 (Geoscience Australia; redistributed by Macrostrat under CC BY 4.0)",
    },
    147: {
        "source_id": 147,
        "name": "International Geological Map of Europe and Adjacent Areas (IGME 5000)",
        "citation": "Asch, K. (2003/2005). The 1:5 Million International Geological Map of Europe and Adjacent Areas (IGME 5000). Geologisches Jahrbuch, Sonderhefte SA 3, Bundesanstalt fuer Geowissenschaften und Rohstoffe (BGR), Hannover.",
        "url": "https://services.bgr.de/geologie/igme5000",
        "licence": "BGR IGME 5000 attribution terms (redistributed by Macrostrat under CC BY 4.0)",
    },
    154: {
        "source_id": 154,
        "name": "Generalized geology of the world (GSC Open File 5529)",
        "citation": "Chorlton, L.B. (2007). Generalized geology of the world: bedrock domains and major faults in GIS format. Geological Survey of Canada, Open File 5529.",
        "doi": "https://doi.org/10.4095/223767",
        "licence": "Open Government Licence - Canada (redistributed by Macrostrat under CC BY 4.0)",
    },
    190: {
        "source_id": 190,
        "name": "New edition of the 1:10,000,000 geological map of Africa",
        "citation": "Thieblemont, D. (ed.) (2016). Geological Map of Africa at 1:10M scale (3rd edition). Commission for the Geological Map of the World (CGMW) and BRGM.",
        "url": "https://ccgm.org/",
        "licence": "Distributed by Macrostrat under CC BY 4.0; upstream CGMW-BRGM WMS notes non-commercial use. Kept in separate table data/terrain/bedrock.bin.",
    },
    1087: {
        "source_id": 1087,
        "name": "Geological Map of South America 2018 (1:5,000,000)",
        "citation": "Gomez, J., Schobbenhaus, C., & Montes, N.E. (compilers) (2019). Geological Map of South America 2019, scale 1:5,000,000. Commission for the Geological Map of the World (CGMW), Servicio Geologico Colombiano (SGC), and Geological Survey of Brazil (CPRM/SGB).",
        "url": "https://doi.org/10.32685/10.143.2019.929",
        "licence": "CC BY 4.0 (CGMW / SGC / SGB; redistributed by Macrostrat under CC BY 4.0)",
    },
}

_NON_ROCK_EXACT = frozenset({
    "ice",
    "water",
    "ocean",
    "sea",
    "lake",
    "glacier",
    "glacial ice",
    "ice sheet",
    "ice cap",
    "permanent ice",
    "snow and ice",
    "icefield",
    "ice field",
    "inland water",
    "open water",
})

_NON_ROCK_RE = re.compile(
    r"\b(glacier|ice\s*sheet|ice\s*cap|permanent\s+ice|snow\s+and\s+ice|open\s+water|inland\s+water)\b",
    re.IGNORECASE,
)

# Ordered lithology keyword rules (specific rock names before broad class labels).
_LITH_RULES: tuple[tuple[int, re.Pattern[str]], ...] = (
    (LITH_EVAPORITE, re.compile(r"\b(evaporite|gypsum|anhydrite|halite|rock\s+salt|potash|sylvite)\b", re.I)),
    (LITH_MAFIC_VOLCANIC, re.compile(r"\b(basalt|basaltic|diabase|dolerite|komatiite|scoria|mafic\s+volcanic|trap\s+basalt|flood\s+basalt|traps|picrite|spilite|tholeiite|melaphyre)\b", re.I)),
    (LITH_FELSIC_VOLCANIC, re.compile(r"\b(rhyolite|rhyolitic|dacite|dacitic|andesite|andesitic|trachyte|ignimbrite|tuff|pumice|obsidian|felsic\s+volcanic|intermediate\s+volcanic|phonolite|latite|welded\s+tuff)\b", re.I)),
    (LITH_MAFIC_PLUTONIC, re.compile(r"\b(gabbro|gabbroic|peridotite|ultramafic|anorthosite|ophiolite|serpentinite|dunite|harzburgite|pyroxenite|norite|mafic\s+plutonic|mafic\s+intrusive|ultramafic\s+intrusive)\b", re.I)),
    (LITH_GRANITIC, re.compile(r"\b(granite|granitic|granodiorite|tonalite|diorite|syenite|monzonite|granitoid|felsic\s+plutonic|felsic\s+intrusive|intermediate\s+plutonic|intermediate\s+intrusive|aplites?|pegmatite|adamellite|trondhjemite|plutonic|intrusive)\b", re.I)),
    (LITH_QUARTZITE_MARBLE, re.compile(r"\b(quartzite|marble|hornfels|skarn|calc-?silicate)\b", re.I)),
    (LITH_GNEISS, re.compile(r"\b(gneiss|gneissic|migmatite|granulite|amphibolite|charnockite|orthogneiss|paragneiss)\b", re.I)),
    (LITH_SCHIST_SLATE, re.compile(r"\b(schist|slate|phyllite|greenschist|blueschist|micaschist|metasediment\w*|metavolcanic\w*|metabasalt|metagreywacke|meta-?arkose|greenstone|mylonite)\b", re.I)),
    (LITH_CARBONATE, re.compile(r"\b(limestone|dolostone|dolomite|dolomitic|chalk|travertine|karst|calcarenite|micrite|oolite|biomicrite|marlstone|marl|carbonat(?:e|ic)|reef\w*)\b", re.I)),
    (LITH_SANDSTONE, re.compile(r"\b(sandstone|arenite|arkose|greywacke|graywacke|conglomerate|breccia|siltstone|siliciclastic|redbed|red\s+bed|molasse|orthoquartzite|subarkose|wacke|clastic)\b", re.I)),
    (LITH_SHALE, re.compile(r"\b(shale|mudstone|claystone|argillite|flysch|pelite|oil\s+shale|mudrock|marly\s+shale)\b", re.I)),
    (LITH_VOLCANIC, re.compile(r"\b(volcanic\w*|pyroclastic|lava|ash-?flow|extrusive|agglomerate|tephra|pumiceous|volcaniclastic|porphyry)\b", re.I)),
    (LITH_METAMORPHIC, re.compile(r"\b(metamorphic|crystalline\s+basement|undivided\s+igneous\s+and\s+metamorphic|igneous\s+and\s+metamorphic|high-grade\s+metamorphic|low-grade\s+metamorphic|supracrustal)\b", re.I)),
    (LITH_UNCONSOLIDATED, re.compile(r"\b(unconsolidated|alluvium|alluvial|colluvium|sand\s+and\s+gravel|gravel|loess|till|glacial\s+drift|drift|peat|moraine|fluvial\s+deposit|lacustrine\s+deposit|aeolian|eolian|dune\s+sand|beach\s+sand|regolith|saprolite|laterite|clay\s+and\s+silt|surficial)\b", re.I)),
    (LITH_SEDIMENTARY, re.compile(r"\b(sedimentary|chert|coal|lignite|phosphorite|ironstone|banded\s+iron|bauxite|diatomite|radiolarite|turbidite|sediments?|siliceous)\b", re.I)),
)

_SECONDARY_CARBONATE_RE = re.compile(
    r"\b(limestone|dolostone|dolomite|dolomitic|chalk|karst|carbonat(?:e|ic)|travertine)\b",
    re.IGNORECASE,
)
_NON_CARBONATE_RE = re.compile(r"\bnon-?\s*carbonate\b", re.IGNORECASE)


# ---------------------------------------------------------------------------
# Pure-Python MVT protobuf decoder
# ---------------------------------------------------------------------------

def _read_varint(buf: bytes, pos: int, end: int) -> tuple[int, int]:
    """Reads an unsigned base-128 varint starting at `pos`."""
    shift = 0
    val = 0
    while pos < end:
        b = buf[pos]
        pos += 1
        val |= (b & 0x7F) << shift
        if (b & 0x80) == 0:
            return val, pos
        shift += 7
    raise ValueError("truncated varint in protobuf")


def _zigzag(n: int) -> int:
    return (n >> 1) ^ -(n & 1)


def _skip_field(buf: bytes, pos: int, end: int, wire: int) -> int:
    if wire == 0:
        _, pos = _read_varint(buf, pos, end)
        return pos
    if wire == 1:
        return pos + 8
    if wire == 2:
        length, pos = _read_varint(buf, pos, end)
        return pos + length
    if wire == 5:
        return pos + 4
    raise ValueError(f"unsupported protobuf wire type {wire}")


def _decode_mvt_value(buf: bytes, start: int, end: int) -> Any:
    pos = start
    while pos < end:
        tag, pos = _read_varint(buf, pos, end)
        field, wire = tag >> 3, tag & 7
        if field == 1 and wire == 2:
            length, pos = _read_varint(buf, pos, end)
            return buf[pos : pos + length].decode("utf-8", errors="replace")
        if field == 2 and wire == 5:
            return struct.unpack_from("<f", buf, pos)[0]
        if field == 3 and wire == 1:
            return struct.unpack_from("<d", buf, pos)[0]
        if field == 4 and wire == 0:
            v, pos = _read_varint(buf, pos, end)
            return v - (1 << 64) if v >= (1 << 63) else v
        if field == 5 and wire == 0:
            v, pos = _read_varint(buf, pos, end)
            return v
        if field == 6 and wire == 0:
            v, pos = _read_varint(buf, pos, end)
            return _zigzag(v)
        if field == 7 and wire == 0:
            v, pos = _read_varint(buf, pos, end)
            return v != 0
        pos = _skip_field(buf, pos, end, wire)
    return None


def _read_varints(buf: bytes, start: int, end: int) -> list[int]:
    out: list[int] = []
    pos = start
    while pos < end:
        v, pos = _read_varint(buf, pos, end)
        out.append(v)
    return out


def _decode_mvt_feature(buf: bytes, start: int, end: int) -> tuple[int, list[int], list[int]]:
    geom_type = 0
    tags: list[int] = []
    geometry: list[int] = []
    pos = start
    while pos < end:
        tag, pos = _read_varint(buf, pos, end)
        field, wire = tag >> 3, tag & 7
        if field == 2:
            if wire == 2:
                length, pos = _read_varint(buf, pos, end)
                tags.extend(_read_varints(buf, pos, pos + length))
                pos += length
            elif wire == 0:
                v, pos = _read_varint(buf, pos, end)
                tags.append(v)
        elif field == 3 and wire == 0:
            geom_type, pos = _read_varint(buf, pos, end)
        elif field == 4:
            if wire == 2:
                length, pos = _read_varint(buf, pos, end)
                geometry.extend(_read_varints(buf, pos, pos + length))
                pos += length
            elif wire == 0:
                v, pos = _read_varint(buf, pos, end)
                geometry.append(v)
        else:
            pos = _skip_field(buf, pos, end, wire)
    return geom_type, tags, geometry


def _decode_mvt_layer(buf: bytes, start: int, end: int) -> tuple[str, int, list[tuple[dict[str, Any], list[int]]]]:
    name = ""
    extent = 4096
    keys: list[str] = []
    values: list[Any] = []
    raw_features: list[tuple[int, list[int], list[int]]] = []
    pos = start
    while pos < end:
        tag, pos = _read_varint(buf, pos, end)
        field, wire = tag >> 3, tag & 7
        if field == 1 and wire == 2:
            length, pos = _read_varint(buf, pos, end)
            name = buf[pos : pos + length].decode("utf-8", errors="replace")
            pos += length
        elif field == 2 and wire == 2:
            length, pos = _read_varint(buf, pos, end)
            raw_features.append(_decode_mvt_feature(buf, pos, pos + length))
            pos += length
        elif field == 3 and wire == 2:
            length, pos = _read_varint(buf, pos, end)
            keys.append(buf[pos : pos + length].decode("utf-8", errors="replace"))
            pos += length
        elif field == 4 and wire == 2:
            length, pos = _read_varint(buf, pos, end)
            values.append(_decode_mvt_value(buf, pos, pos + length))
            pos += length
        elif field == 5 and wire == 0:
            extent, pos = _read_varint(buf, pos, end)
        else:
            pos = _skip_field(buf, pos, end, wire)
    features: list[tuple[dict[str, Any], list[int]]] = []
    for geom_type, tags, geometry in raw_features:
        if geom_type != 3:  # POLYGON only
            continue
        props = {
            keys[tags[i]]: values[tags[i + 1]]
            for i in range(0, len(tags) - 1, 2)
            if tags[i] < len(keys) and tags[i + 1] < len(values)
        }
        features.append((props, geometry))
    return name, extent, features


@traced
def decode_mvt_tile(data: bytes) -> dict[str, tuple[int, list[tuple[dict[str, Any], list[int]]]]]:
    """Decodes all polygon layers from a Mapbox Vector Tile v2 protobuf payload."""
    layers: dict[str, tuple[int, list[tuple[dict[str, Any], list[int]]]]] = {}
    pos = 0
    end = len(data)
    while pos < end:
        tag, pos = _read_varint(data, pos, end)
        field, wire = tag >> 3, tag & 7
        if field == 3 and wire == 2:
            length, pos = _read_varint(data, pos, end)
            name, extent, features = _decode_mvt_layer(data, pos, pos + length)
            layers[name] = (extent, features)
            pos += length
        else:
            pos = _skip_field(data, pos, end, wire)
    return layers


def _tile_px_to_lonlat(z: int, x: int, y: int, extent: int, px: float, py: float) -> tuple[float, float]:
    n = float(1 << z)
    lon = ((x + px / extent) / n) * 360.0 - 180.0
    lat_rad = math.atan(math.sinh(math.pi * (1.0 - 2.0 * (y + py / extent) / n)))
    lat = math.degrees(lat_rad)
    return (max(-180.0, min(180.0, lon)), max(-90.0, min(90.0, lat)))


def _ring_signed_area(ring: list[tuple[int, int]]) -> float:
    area = 0.0
    n = len(ring)
    for i in range(n):
        x0, y0 = ring[i]
        x1, y1 = ring[(i + 1) % n]
        area += x0 * y1 - x1 * y0
    return 0.5 * area


def _decode_polygon_rings(geometry: list[int]) -> list[list[tuple[int, int]]]:
    rings: list[list[tuple[int, int]]] = []
    ring: list[tuple[int, int]] = []
    cx, cy = 0, 0
    i = 0
    n = len(geometry)
    while i < n:
        cmd_int = geometry[i]
        i += 1
        cmd = cmd_int & 7
        count = cmd_int >> 3
        if cmd == 1:  # MoveTo
            for _ in range(count):
                if i + 1 >= n:
                    return rings
                cx += _zigzag(geometry[i])
                cy += _zigzag(geometry[i + 1])
                i += 2
                if ring:
                    rings.append(ring)
                ring = [(cx, cy)]
        elif cmd == 2:  # LineTo
            for _ in range(count):
                if i + 1 >= n:
                    return rings
                cx += _zigzag(geometry[i])
                cy += _zigzag(geometry[i + 1])
                i += 2
                ring.append((cx, cy))
        elif cmd == 7:  # ClosePath
            if ring:
                if ring[0] != ring[-1]:
                    ring.append(ring[0])
                if len(ring) >= 4:
                    rings.append(ring)
                ring = []
        else:
            break
    if ring and len(ring) >= 3:
        if ring[0] != ring[-1]:
            ring.append(ring[0])
        if len(ring) >= 4:
            rings.append(ring)
    return rings


@traced
def mvt_geometry_to_polygons(
    geometry: list[int], z: int, x: int, y: int, extent: int
) -> list[Polygon]:
    """Converts MVT polygon command integers into valid WGS84 Shapely Polygons."""
    rings = _decode_polygon_rings(geometry)
    groups: list[tuple[list[tuple[int, int]], list[list[tuple[int, int]]]]] = []
    for ring in rings:
        if _ring_signed_area(ring) > 0 or not groups:
            groups.append((ring, []))
        else:
            groups[-1][1].append(ring)
    polygons: list[Polygon] = []
    for ext, holes in groups:
        ext_ll = [_tile_px_to_lonlat(z, x, y, extent, px, py) for px, py in ext]
        holes_ll = [
            [_tile_px_to_lonlat(z, x, y, extent, px, py) for px, py in h]
            for h in holes
            if len(h) >= 4
        ]
        poly = Polygon(ext_ll, holes_ll)
        if not poly.is_valid:
            repaired = poly.buffer(0)
            if repaired.geom_type == "Polygon" and not repaired.is_empty:
                polygons.append(repaired)
            elif repaired.geom_type == "MultiPolygon":
                polygons.extend(p for p in repaired.geoms if not p.is_empty)
        elif not poly.is_empty:
            polygons.append(poly)
    return polygons


# ---------------------------------------------------------------------------
# Feature classification
# ---------------------------------------------------------------------------

def _str_val(props: dict[str, Any], key: str) -> str:
    val = props.get(key)
    return str(val).strip() if val is not None else ""


def _primary_lith_fields(props: dict[str, Any]) -> str:
    parts = [_str_val(props, f"lith_type{i}") for i in range(1, 5)]
    parts.append(_str_val(props, "lith"))
    return " ; ".join(p for p in parts if p)


def _all_lith_fields(props: dict[str, Any]) -> str:
    parts = [_str_val(props, f"lith_type{i}") for i in range(1, 14)]
    parts.extend(_str_val(props, f"lith_class{i}") for i in range(1, 4))
    parts.extend(_str_val(props, k) for k in ("lith", "descrip", "name"))
    return " ; ".join(p for p in parts if p)


def _is_non_rock(props: dict[str, Any]) -> bool:
    """Returns True for ice sheets, glaciers, and open water/ocean polygons."""
    lt1 = _str_val(props, "lith_type1").lower()
    lc1 = _str_val(props, "lith_class1").lower()
    lith = _str_val(props, "lith").lower()
    name = _str_val(props, "name").lower()
    if lt1 in _NON_ROCK_EXACT or lith in _NON_ROCK_EXACT:
        return True
    if not lt1 and not lc1 and (name in _NON_ROCK_EXACT or name == "phanerozoic ice" or _NON_ROCK_RE.search(name)):
        return True
    if _NON_ROCK_RE.search(lith) and not any(
        _str_val(props, f"lith_type{i}").lower() not in ("", "ice", "water")
        for i in range(1, 4)
    ):
        return True
    return False


def _is_ice(props: dict[str, Any]) -> bool:
    lt1 = _str_val(props, "lith_type1").lower()
    lith = _str_val(props, "lith").lower()
    name = _str_val(props, "name").lower()
    ice_exact = ("ice", "glacier", "glacial ice", "ice sheet", "ice cap", "permanent ice", "phanerozoic ice")
    return (
        lt1 in ice_exact
        or lith in ice_exact
        or (not lt1 and (name in ice_exact or "ice sheet" in name or "ice cap" in name or "glacier" in name))
    )


def _match_lith(text: str) -> int:
    for code, pat in _LITH_RULES:
        if pat.search(text):
            return code
    return LITH_NONE


@traced
def classify_age_band(props: dict[str, Any]) -> int:
    """Maps Macrostrat `(best_age_top, best_age_bottom)` midpoint (Ma) to a 3-bit AgeBand."""
    top = props.get("best_age_top")
    bot = props.get("best_age_bottom")
    vals = [float(v) for v in (top, bot) if isinstance(v, (int, float)) and not math.isnan(v) and v >= 0.0]
    if not vals:
        return AGE_UNKNOWN
    mid = sum(vals) / len(vals)
    if mid <= 2.58:
        return AGE_QUATERNARY
    if mid <= 66.0:
        return AGE_CENOZOIC
    if mid <= 145.0:
        return AGE_CRETACEOUS
    if mid <= 251.9:
        return AGE_JURASSIC_TRIASSIC
    if mid <= 358.9:
        return AGE_LATE_PALEOZOIC
    if mid <= 538.8:
        return AGE_EARLY_PALEOZOIC
    return AGE_PRECAMBRIAN


_MAJOR_RE = re.compile(r"Major\s*:?\s*\{([^}]*)\}", re.IGNORECASE)
_MINOR_RE = re.compile(r"Minor\s*:?\s*\{[^}]*\}", re.IGNORECASE)


def _major_only(text: str) -> str:
    majors = _MAJOR_RE.findall(text)
    if majors:
        return " ; ".join(majors)
    return _MINOR_RE.sub(" ", text)


@traced
def classify_feature(props: dict[str, Any]) -> tuple[int, bool, int, bool]:
    """Classifies a Macrostrat unit into `(lithology, carbonate_flag, age_band, is_ice)`."""
    if _is_non_rock(props):
        return (LITH_NONE, False, AGE_UNKNOWN, _is_ice(props))

    # Prefer the specific `lith` text (e.g. "gneiss", "sandstone, siltstone, shale") over broad
    # category labels in `lith_type1` (e.g. "metamorphic", "sedimentary"), ignoring IGME Minor{}.
    generic = {LITH_NONE, LITH_SEDIMENTARY, LITH_VOLCANIC, LITH_METAMORPHIC}
    lith = _match_lith(_major_only(_str_val(props, "lith")))
    if lith in generic:
        for candidate in (
            _str_val(props, "lith_type1"),
            _str_val(props, "name"),
            _major_only(_primary_lith_fields(props)),
            _major_only(_str_val(props, "descrip")),
            _str_val(props, "lith_class1"),
        ):
            matched = _match_lith(candidate)
            if matched not in generic:
                lith = matched
                break
            if lith == LITH_NONE and matched != LITH_NONE:
                lith = matched

    if lith == LITH_NONE or lith == LITH_UNCONSOLIDATED:
        carb = False
    elif lith == LITH_CARBONATE:
        carb = True
    else:
        all_text = _NON_CARBONATE_RE.sub(" ", _all_lith_fields(props))
        carb = bool(_SECONDARY_CARBONATE_RE.search(all_text))

    return (lith, carb, classify_age_band(props), False)


def _pack_cell(lith: int, carb: bool, age: int) -> int:
    flag = CARBONATE_FLAG if (carb and lith not in (LITH_NONE, LITH_UNCONSOLIDATED)) else 0
    return (lith & 0x0F) | flag | ((age & 0x07) << 5)


# ---------------------------------------------------------------------------
# Fetching, rasterizing, and encoding
# ---------------------------------------------------------------------------

def _sha256_hex(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def _download_bytes(url: str) -> bytes:
    req = urllib.request.Request(url, headers={"User-Agent": "time-fly-bedrock-baker/1.0"})
    try:
        with urllib.request.urlopen(req, timeout=60) as resp:
            if resp.status == 204:
                return b""
            return resp.read()
    except urllib.error.HTTPError as exc:
        if exc.code == 204:
            return b""
        raise


def _load_or_fetch(url: str, path: Path, pinned: dict[str, Any] | None = None, verify_pins: bool = False) -> bytes:
    if path.exists():
        data = path.read_bytes()
    else:
        data = _download_bytes(url)
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    if verify_pins and pinned is not None:
        got_sha = _sha256_hex(data)
        if len(data) != pinned["bytes"] or got_sha != pinned["sha256"]:
            raise ValueError(
                f"checksum mismatch for {path}: got {len(data)} bytes {got_sha}, "
                f"expected {pinned['bytes']} bytes {pinned['sha256']}"
            )
    return data


def _rasterize_layer(shapes: list[tuple[Polygon, int]], transform: Any) -> np.ndarray:
    """Rasterizes shapes with `all_touched=True`, then overwrites with exact pixel-center hits.

    Uses 255 as the miss sentinel for the center pass so a center-hit `0` value (for example a
    non-carbonate polygon) still wins over a sliver that only touches the cell edge.
    """
    if not shapes:
        return np.zeros((ROWS, COLS), dtype=np.uint8)
    touched = rasterize(
        shapes,
        out_shape=(ROWS, COLS),
        transform=transform,
        fill=0,
        dtype=np.uint8,
        all_touched=True,
    )
    centered = rasterize(
        shapes,
        out_shape=(ROWS, COLS),
        transform=transform,
        fill=255,
        dtype=np.uint8,
        all_touched=False,
    )
    return np.where(centered != 255, centered, touched)


@traced
def rasterize_features(
    pass1: list[tuple[Polygon, int, bool, int]],
    pass2: list[tuple[Polygon, int, bool, int]],
    ice_polys: list[Polygon],
) -> np.ndarray:
    """Two-pass rasterization onto the 1440 x 720 WGS84 grid.

    Pass 1 (`source_id == 154`) lays down the global fallback. Pass 2 (regional sources) overrides
    with higher-detail geology while preserving Pass 1 lithology beneath undifferentiated Pass 2
    polygons. Ice polygons clear covered cells back to 0.
    """
    transform = from_bounds(-180.0, -90.0, 180.0, 90.0, COLS, ROWS)
    lith_grid = np.zeros((ROWS, COLS), dtype=np.uint8)
    carb_grid = np.zeros((ROWS, COLS), dtype=np.uint8)
    age_grid = np.zeros((ROWS, COLS), dtype=np.uint8)

    if pass1:
        lith_grid = _rasterize_layer([(g, l) for g, l, _, _ in pass1 if l > 0], transform)
        carb_grid = _rasterize_layer([(g, 1 if c else 0) for g, l, c, _ in pass1 if l > 0], transform)
        age_grid = _rasterize_layer([(g, a) for g, _, _, a in pass1 if a > 0], transform)

    if pass2:
        p2_lith_shapes = [(g, l) for g, l, _, _ in pass2 if l > 0]
        if p2_lith_shapes:
            p2_lith = _rasterize_layer(p2_lith_shapes, transform)
            p2_carb = _rasterize_layer([(g, 1 if c else 0) for g, l, c, _ in pass2 if l > 0], transform)
            override = p2_lith > 0
            lith_grid = np.where(override, p2_lith, lith_grid)
            carb_grid = np.where(override, p2_carb, carb_grid)

        p2_age_shapes = [(g, a) for g, _, _, a in pass2 if a > 0]
        if p2_age_shapes:
            p2_age = _rasterize_layer(p2_age_shapes, transform)
            age_grid = np.where(p2_age > 0, p2_age, age_grid)

    if ice_polys:
        ice_mask = rasterize(
            [(g, 1) for g in ice_polys],
            out_shape=(ROWS, COLS),
            transform=transform,
            fill=0,
            dtype=np.uint8,
            all_touched=False,
        )
        clear = ice_mask > 0
        lith_grid = np.where(clear, 0, lith_grid)
        carb_grid = np.where(clear, 0, carb_grid)
        age_grid = np.where(clear, 0, age_grid)

    no_rock = (lith_grid == LITH_NONE) | (lith_grid == LITH_UNCONSOLIDATED)
    carb_grid = np.where(no_rock, 0, carb_grid)
    age_grid = np.where(lith_grid == LITH_NONE, 0, age_grid)

    return (lith_grid & 0x0F) | ((carb_grid & 1) << 4) | ((age_grid & 0x07) << 5)


@traced
def encode_bedrock_bin(grid: np.ndarray, compress: bool = True) -> bytes:
    """Encodes a `(ROWS, COLS)` uint8 grid into `TFB1` binary format."""
    if grid.shape != (ROWS, COLS) or grid.dtype != np.uint8:
        raise ValueError(f"expected uint8 grid of shape ({ROWS}, {COLS}), got {grid.shape} {grid.dtype}")
    raw = grid.tobytes(order="C")
    if compress:
        flags = FLAG_ZSTD
        payload = zstandard.ZstdCompressor(level=ZSTD_LEVEL).compress(raw)
    else:
        flags = 0
        payload = raw
    header = struct.pack("<4sHHB3sI", MAGIC, COLS, ROWS, flags, b"\x00\x00\x00", len(raw))
    return header + payload


@traced
def decode_bedrock_bin(blob: bytes) -> np.ndarray:
    """Decodes `TFB1` bytes back into a `(ROWS, COLS)` uint8 grid."""
    if len(blob) < 16:
        raise ValueError("truncated TFB1 header")
    magic, cols, rows, flags, _res, raw_len = struct.unpack_from("<4sHHB3sI", blob, 0)
    if magic != MAGIC:
        raise ValueError(f"bad TFB1 magic: {magic!r}")
    if raw_len != cols * rows:
        raise ValueError(f"raw_len {raw_len} != {cols * rows}")
    body = blob[16:]
    if flags == FLAG_ZSTD:
        raw = zstandard.ZstdDecompressor().decompress(body, max_output_size=raw_len)
    elif flags == 0:
        raw = body
    else:
        raise ValueError(f"unsupported TFB1 flags: {flags}")
    if len(raw) != raw_len:
        raise ValueError(f"decoded length {len(raw)} != {raw_len}")
    return np.frombuffer(raw, dtype=np.uint8).reshape((rows, cols)).copy()


def _cell_at(grid: np.ndarray, lat: float, lon: float) -> int:
    lon_w = ((lon + 180.0) % 360.0) - 180.0
    col = min(COLS - 1, max(0, int(math.floor((lon_w + 180.0) / 360.0 * COLS))))
    row = min(ROWS - 1, max(0, int(math.floor((90.0 - max(-90.0, min(90.0, lat))) / 180.0 * ROWS))))
    return int(grid[row, col])


def _print_summary(grid: np.ndarray, blob: bytes) -> None:
    lith = grid & 0x0F
    carb = (grid >> 4) & 1
    age = (grid >> 5) & 7
    print(f"bedrock.bin: {len(blob):,} bytes, sha256={_sha256_hex(blob)}")
    print(f"non-empty cells: {int((lith > 0).sum()):,} / {grid.size:,}, carbonate-flagged: {int(carb.sum()):,}")
    print("lithology counts:")
    for code, name in enumerate(LITH_NAMES):
        cnt = int((lith == code).sum())
        if cnt:
            print(f"  {code:2d} {name:18s}: {cnt:,}")
    print("age band counts:")
    for code, name in enumerate(AGE_NAMES):
        cnt = int((age == code).sum())
        if cnt:
            print(f"  {code:2d} {name:18s}: {cnt:,}")
    spots = [
        ("Grand Canyon", 36.1, -112.1),
        ("Dolomites", 46.54, 11.83),
        ("Verdon", 43.78, 6.36),
        ("Dinaric Karst", 43.8, 17.5),
        ("Iceland", 64.9, -18.5),
        ("Deccan Traps", 19.5, 75.5),
        ("Yosemite", 37.74, -119.53),
        ("Canadian Shield", 54.0, -78.0),
        ("Borneo Mulu", 4.05, 114.9),
        ("Bahamas", 24.5, -77.9),
        ("Manhattan", 40.737, -74.009),
        ("Paris", 48.0, 2.0),
        ("Mediterranean", 43.0, 5.0),
        ("Pacific", 0.0, -140.0),
        ("Greenland ice", 72.0, -40.0),
    ]
    print("spot checks:")
    for label, lat, lon in spots:
        b = _cell_at(grid, lat, lon)
        print(
            f"  {label:16s} ({lat:7.3f}, {lon:8.3f}): "
            f"lith={LITH_NAMES[b & 0x0F]:16s} carb={bool(b & CARBONATE_FLAG)!s:5s} age={AGE_NAMES[(b >> 5) & 7]}"
        )


def _update_sources_json(
    sources_path: Path,
    meta_bytes: bytes,
    tile_records: list[dict[str, Any]],
    out_path: Path,
    out_bytes: bytes,
) -> None:
    doc = json.loads(sources_path.read_text(encoding="utf-8"))
    snapshot = {
        "name": SNAPSHOT_NAME,
        "captured_utc": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "licence": "CC BY 4.0 (Macrostrat; cite both Macrostrat and each upstream source_id provider)",
        "tile_url_template": TILE_URL_TEMPLATE,
        "sources_metadata": {
            "url": SOURCES_META_URL,
            "bytes": len(meta_bytes),
            "sha256": _sha256_hex(meta_bytes),
        },
        "output": {
            "path": out_path.relative_to(_REPO_ROOT / "data").as_posix()
            if out_path.resolve().is_relative_to((_REPO_ROOT / "data").resolve())
            else out_path.name,
            "bytes": len(out_bytes),
            "sha256": _sha256_hex(out_bytes),
        },
        "upstream_sources": [UPSTREAM_SOURCES[k] for k in sorted(UPSTREAM_SOURCES)],
        "tiles": tile_records,
    }
    comment = doc.get("comment", "")
    if "tile_snapshots" not in comment:
        doc["comment"] = (
            comment.rstrip()
            + " `tile_snapshots` pins third-party vector-tile snapshots (e.g. Macrostrat) "
            "baked into committed tables without triggering `timefly-fetch`."
        )
    snaps = [s for s in doc.get("tile_snapshots", []) if s.get("name") != SNAPSHOT_NAME]
    snaps.append(snapshot)
    doc["tile_snapshots"] = snaps
    sources_path.write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")


def _load_pins(sources_path: Path) -> tuple[dict[str, Any] | None, dict[tuple[int, int], dict[str, Any]]]:
    if not sources_path.exists():
        return None, {}
    doc = json.loads(sources_path.read_text(encoding="utf-8"))
    for s in doc.get("tile_snapshots", []):
        if s.get("name") == SNAPSHOT_NAME:
            tile_map = {(t["x"], t["y"]): t for t in s.get("tiles", [])}
            return s.get("sources_metadata"), tile_map
    return None, {}


@traced
def bake(
    raw_dir: Path,
    out_path: Path,
    sources_json: Path,
    update_sources: bool = False,
    verify_pins: bool = False,
) -> np.ndarray:
    """Fetches/loads Macrostrat z=3 tiles, rasterizes bedrock geology, and writes `bedrock.bin`."""
    meta_pin, tile_pins = _load_pins(sources_json)
    meta_bytes = _load_or_fetch(
        SOURCES_META_URL,
        raw_dir / "sources.json",
        pinned=meta_pin,
        verify_pins=verify_pins,
    )

    seen_sources: set[int] = set()
    pass1: list[tuple[Polygon, int, bool, int]] = []
    pass2: list[tuple[Polygon, int, bool, int]] = []
    ice_polys: list[Polygon] = []
    tile_records: list[dict[str, Any]] = []

    for x in range(1 << ZOOM):
        for y in range(1 << ZOOM):
            url = TILE_URL_TEMPLATE.format(x=x, y=y)
            tile_path = raw_dir / f"z{ZOOM}" / f"{x}_{y}.mvt"
            data = _load_or_fetch(
                url,
                tile_path,
                pinned=tile_pins.get((x, y)),
                verify_pins=verify_pins,
            )
            tile_records.append(
                {"z": ZOOM, "x": x, "y": y, "bytes": len(data), "sha256": _sha256_hex(data)}
            )
            if not data:
                continue
            layers = decode_mvt_tile(data)
            units = layers.get("units")
            if units is None:
                continue
            extent, features = units
            for props, geom in features:
                sid = int(props.get("source_id", 0))
                seen_sources.add(sid)
                if sid not in EXPECTED_SOURCE_IDS:
                    raise ValueError(f"unexpected Macrostrat source_id {sid} in tile {ZOOM}/{x}/{y}")
                lith, carb, age, is_ice = classify_feature(props)
                if lith == LITH_NONE and age == AGE_UNKNOWN and not is_ice:
                    continue
                polys = mvt_geometry_to_polygons(geom, ZOOM, x, y, extent)
                if is_ice:
                    ice_polys.extend(polys)
                    continue
                target = pass1 if sid == FALLBACK_SOURCE_ID else pass2
                for poly in polys:
                    target.append((poly, lith, carb, age))

    print(
        f"seen source_ids: {sorted(seen_sources)}, "
        f"pass1 polys: {len(pass1):,}, pass2 polys: {len(pass2):,}, ice polys: {len(ice_polys):,}"
    )
    grid = rasterize_features(pass1, pass2, ice_polys)
    blob = encode_bedrock_bin(grid, compress=True)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(blob)
    if update_sources:
        _update_sources_json(sources_json, meta_bytes, tile_records, out_path, blob)
    _print_summary(grid, blob)
    return grid


@traced
def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Bake Macrostrat global bedrock geology grid.")
    parser.add_argument("--raw-dir", type=Path, default=_REPO_ROOT / "data" / "raw" / "macrostrat")
    parser.add_argument("--out", type=Path, default=_REPO_ROOT / "data" / "terrain" / "bedrock.bin")
    parser.add_argument("--sources-json", type=Path, default=_REPO_ROOT / "data" / "sources.json")
    parser.add_argument("--update-sources", action="store_true")
    parser.add_argument("--verify-pins", action="store_true")
    args = parser.parse_args(argv)
    configure(None)
    bake(
        raw_dir=args.raw_dir,
        out_path=args.out,
        sources_json=args.sources_json,
        update_sources=args.update_sources,
        verify_pins=args.verify_pins,
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
