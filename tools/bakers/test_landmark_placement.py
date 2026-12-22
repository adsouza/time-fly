"""Cross-check model origins and axes against identified structures in the shipped OHM survey."""

import json
import math
import struct
from pathlib import Path

import pytest
import zstandard
from shapely import affinity
from shapely.geometry import Point

from bake_ohm_buildings import _polygon

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "data/landmarks"


def mapped_geometry(key, year, lat, lon):
    index = json.loads((DATA / "ohm/index.json").read_bytes())
    for frame, (west, south, east, north, start, end) in enumerate(index):
        # This is only a frame lookup. The feature ID and date select the actual geometry.
        if not (west - 10000 <= lon * 1e7 <= east + 10000
                and south - 10000 <= lat * 1e7 <= north + 10000 and start <= year < end):
            continue
        bundle, slot = divmod(frame, 32)
        data = (ROOT / f"crates/timefly/assets/ohm-buildings/{bundle}.ohb").read_bytes()
        count, = struct.unpack_from("<I", data)
        lengths = struct.unpack_from(f"<{count}I", data, 4)
        offset = 4 + 4 * count + sum(lengths[:slot])
        payload = zstandard.ZstdDecompressor().decompress(data[offset:offset + lengths[slot]])
        for row in json.loads(payload):
            if row[0] == key and row[1] <= year < row[2]:
                return _polygon(row) if row[5] else Point(row[3:5])
    raise AssertionError(f"missing surveyed feature {key} in {year}")


# Where the surveyed building's middle stands in a model centred on more than the building, in
# metres along the model's +x and +z: the Lincoln Memorial's site runs down its steps.
OFF_CENTRE = {"lincoln-memorial": (0, -25)}


# axis_offset is the angle from the model's +x to the survey's long axis. A
# point alone verifies an origin. No front or back can be inferred from it.
@pytest.mark.parametrize("site,key,year,max_metres,axis_offset,max_degrees", [
    ("christ-the-redeemer", 8350684376, 2026, 1, None, None),
    ("statue-of-liberty", 795141349, 2026, 1, 0, 2),
    ("empire-state-building", 794197673, 2026, 1, 90, 1),
    ("parthenon", 794242005, 2026, 2, 0, 1),
    ("kremlin-dormition", 794177213, 2026, 2, 0, 2),
    ("kremlin-trinity", 794176077, 2026, 2.1, 90, 1.1),
    ("kremlin-middle-arsenal", 793147469, 2026, 2.1, 0, 1.1),
    ("kremlin-saviour", 793147477, 2026, 2.1, 0, 1.1),
    ("washington-monument", 794615137, 2026, 2.1, 90, 1.1),
    ("st-basil", 794690077, 2026, 2.1, 0, 1.1),
    ("alhambra-charles-v", 10768106, 2026, 2.1, 90, 1.1),
    ("arc-de-triomphe", 794275517, 2026, 2.1, 0, 1.1),
    ("lincoln-memorial", 794465405, 2026, 1, 0, 1),
])
def test_landmark_matches_identified_survey(site, key, year, max_metres, axis_offset, max_degrees):
    entries = json.loads((DATA / "landmarks.json").read_bytes())["entries"]
    e = next(entry for entry in entries if entry["id"] == site)
    lat, lon = e["anchor"]
    shape = mapped_geometry(key, year, lat, lon)
    local = affinity.translate(shape, -lon * 1e7, -lat * 1e7)
    metres = 111195 / 1e7
    local = affinity.scale(local, metres * math.cos(math.radians(lat)), metres, origin=(0, 0))
    rectangle = local.minimum_rotated_rectangle
    x, z = OFF_CENTRE.get(site, (0, 0))
    yaw = math.radians(e["yaw_deg"])
    middle = Point(x * math.sin(yaw) + z * math.cos(yaw), x * math.cos(yaw) - z * math.sin(yaw))
    assert rectangle.centroid.distance(middle) <= max_metres
    if axis_offset is not None:
        ring = list(rectangle.exterior.coords)
        a, b = max(zip(ring, ring[1:]), key=lambda edge: math.dist(*edge))
        bearing = math.degrees(math.atan2(b[0] - a[0], b[1] - a[1]))
        delta = (bearing - e["yaw_deg"] - axis_offset + 90) % 180 - 90
        assert abs(delta) <= max_degrees
