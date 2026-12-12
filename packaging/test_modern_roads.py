"""Check every present-day district against the shipped road geometry and tile mask."""

import json
import math
from pathlib import Path
import struct

import pytest
import zstandard

import modern_road_codec as codec

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "data/roads/modern"
ASSETS = ROOT / "crates/timefly/assets/modern-roads"


def test_modern_roads_lossless_and_framed():
    rows = [
        [42, 2026, 2027, 6, 1, 0, 0, 0, [[100, -500], [101, -498]]],
        [2**60 + 1, 2026, 2027, 1.625, 2, 1, 0, 1, [[-99, -491], [-95, -492]]],
    ]
    data = codec.encode(rows)
    assert codec.decode(data) == rows
    for n in range(len(data)):
        with pytest.raises(ValueError):
            codec.decode(data[:n])
    with pytest.raises(ValueError):
        codec.decode(data + bytes(8))
    with pytest.raises(ValueError):
        codec.encode([[1, 1929, *rows[0][2:]]])


def _tile(lat, lon):
    return int((lon + 180) / 360 * 16384), int(
        (1 - math.asinh(math.tan(math.radians(lat))) / math.pi) * 8192
    )


def _nearby_street(index, lon, lat):
    # A surveyed tile alone doesn't guarantee streets. Require a non-tunnel
    # street vertex within 1 km, from a pack the game's index would select.
    x, y = lon * 1e7, lat * 1e7
    dy = math.degrees(1000 / 6371000) * 1e7
    dx = dy / math.cos(math.radians(lat))

    def overlaps(rect):
        w, s, e, n, start, end = rect
        return (
            w <= x + dx
            and s <= y + dy
            and e >= x - dx
            and n >= y - dy
            and (start, end) == (2026, 2027)
        )

    for i, rect in enumerate(index):
        if not overlaps(rect):
            continue
        pack = (ASSETS / f"{i}.rds").read_bytes()
        magic, count = struct.unpack_from("<4sI", pack)
        assert magic == b"TRD1" and 1 <= count <= 32
        offset = 8 + count * 4
        for size in struct.unpack_from(f"<{count}I", pack, 8):
            if overlaps(struct.unpack_from("<4i2d", pack, offset)):
                data = zstandard.decompress(pack[offset + 32 : offset + size])
                for row in codec.decode(data):
                    if (
                        row[5] != 2
                        and not row[7]
                        and any(
                            ((u - x) / dx) ** 2 + ((v - y) / dy) ** 2 <= 1
                            for u, v in row[-1]
                        )
                    ):
                        return True
            offset += size
    return False


def test_shipped_district_roads_and_coverage():
    pins = json.loads((DATA / "tiles.json").read_bytes())
    tiles = {(x, y) for x, y, _ in pins}
    assert len(tiles) == len(pins) == 2560
    assert (DATA / "coverage.bin").read_bytes() == b"".join(
        struct.pack("<I", x << 16 | y) for x, y in sorted(tiles)
    )
    index = json.loads((DATA / "index.json").read_bytes())
    districts = json.loads((ROOT / "data/buildings/modern/districts.json").read_bytes())
    for district in districts:
        lat, lon = district["center"]
        dy = math.degrees(1500 / 6371000)
        dx = dy / math.cos(math.radians(lat))
        left, top = _tile(lat + dy, lon - dx)
        right, bottom = _tile(lat - dy, lon + dx)
        for x in range(left, right + 1):
            for y in range(top, bottom + 1):
                assert (x, y) in tiles, district["id"]
        assert _nearby_street(index, lon, lat), district["id"]


def test_fringe_grid_needs_length_and_perpendicular_support():
    from bake_suburban_streets import _profile

    bins = [0.0] * 180
    bins[36] = 4000.0
    assert _profile(bins) is None
    bins[36] += 4000.0
    assert _profile(bins) == (36, 100, 0)
    bins[126] = 2000.0
    assert _profile(bins) == (36, 100, 20)
    assert _profile([100.0] * 180)[1] < 30


def test_fringe_only_contains_survey_edges():
    tiles = {(x, y) for x, y, _ in json.loads((DATA / "tiles.json").read_bytes())}
    fringe = json.loads((DATA / "fringe.json").read_bytes())
    assert fringe and len({(r[0], r[1]) for r in fringe}) == len(fringe)
    for x, y, bearing, share, weaker in fringe:
        assert (x, y) in tiles
        assert any(
            p not in tiles for p in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
        )
        assert 0 <= bearing < 90 and 0 <= weaker <= share <= 100
