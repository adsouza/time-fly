"""Write the present-day building survey's windows, which the game loads as a table.

    python3 tools/bakers/bake_survey_windows.py

Run it after adding, moving or removing a window in `data/buildings/modern/*.json` or in the
metros' approaches. It takes no downloads. `windows.bin` holds each window's west, south, east and
north edge as little-endian 32-bit integers of ten-millionths of a degree.
"""

import json
import math
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/bake"))
from timefly_bake.log import traced

METROS = ROOT / "docs/testing/metros"
TABLES = ROOT / "data/buildings/modern"
# Half the width of a metro's windows, and the length of a degree (m), as in bake_metro_buildings.
METRO_HALF_M = 2500.0
DEGREE_M = math.pi * 6371000.0 / 180.0
# The packs' own index and audit list no windows.
NOT_WINDOWS = {"index.json", "audit.json"}


@traced
def centres():
    """Each window's centre (latitude, longitude) and half-width (m)."""
    metros = json.loads((METROS / "approaches.json").read_bytes())
    metros.append(json.loads((METROS / "atlas/historical/london-approach.json").read_bytes()))
    for metro in metros:
        for centre in metro["centres"]:
            for probe in ("target", "core", "eye"):
                yield centre[probe], METRO_HALF_M
    for path in sorted(TABLES.glob("*.json")):
        if path.name not in NOT_WINDOWS:
            for row in json.loads(path.read_bytes()):
                yield row["center"], row["half_width_m"]


@traced
def packed():
    out = bytearray()
    for (lat, lon), half_m in centres():
        dy = half_m / DEGREE_M
        dx = dy / math.cos(math.radians(lat))
        for edge in (lon - dx, lat - dy, lon + dx, lat + dy):
            out += struct.pack("<i", round(edge * 1e7))
    return bytes(out)


@traced
def write():
    table = packed()
    (TABLES / "windows.bin").write_bytes(table)
    print(len(table) // 16, "windows")


if __name__ == "__main__":
    write()
