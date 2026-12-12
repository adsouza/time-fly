"""Recheck the shipped windows and exercise the independent TMB1 reader."""

import json
import struct

import numpy as np
import shapely
from shapely.affinity import rotate, translate
import zstandard

from bake_metro_buildings import (
    METRES,
    NAMED,
    RECORD,
    ROOT,
    bounds,
    heights,
    proxies,
    windows,
)


def test_height_precedence():
    records = [
        dict(height=45, num_floors=3),
        dict(height=None, num_floors=5),
        dict(height=9999, num_floors=None),
        dict(height=0, num_floors=0),
    ]
    raster = dict(transform=[1, 0, 0, 0, -1, 1], cells=[[10, 20, 30, 0]])
    h, counts = heights(records, np.arange(4), np.ones(4), raster)
    assert h.tolist() == [45, 18, 30, 12]
    assert counts == dict(reported=1, floors=1, ghsl_2018=1, default=1)


def test_centres_bearings_overlap_and_named_sites():
    shape = rotate(shapely.box(-20 / METRES, -5 / METRES, 20 / METRES, 5 / METRES), 30)

    def row(key, x=0):
        return dict(
            id=key,
            geometry=translate(shape, xoff=x).wkb_hex,
            height=42,
            num_floors=None,
        )

    raw = [
        row("a"),
        row("a"),
        row("prior", -0.04),
        row("outside", 0.1),
        *map(row, NAMED),
    ]
    grid = dict(transform=[1, 0, -0.5, 0, -1, 0.5], cells=[[12]])
    data, counts = proxies(
        raw, grid, [(-0.05, -0.1, 0.05, 0.1)], [(-0.05, -0.1, -0.03, 0.1)]
    )
    assert data.tolist() == [(0, 0, 200, 50, 600, 420)]
    assert counts["reported"] == 1


def decode(pack):
    magic, n = struct.unpack_from("<4sI", pack)
    assert magic == b"TMB1" and 1 <= n <= 32
    offset = 8 + n * 4
    for size in struct.unpack_from(f"<{n}I", pack, 8):
        rect = struct.unpack_from("<4i2d", pack, offset)
        raw = zstandard.ZstdDecompressor().decompress(pack[offset + 32 : offset + size])
        matrix = np.frombuffer(raw, dtype="u1").reshape(16, -1).T.copy()
        records = matrix.view(RECORD).ravel()
        for field in ("lon", "lat"):
            np.cumsum(records[field], out=records[field])
        assert 1 <= len(records) <= 512
        assert bounds(records) == list(rect)
        assert np.all(records["bearing"] < 1800)
        assert np.all(
            (records["height"] > 0)
            & (records["b"] > 0)
            & (records["a"] >= records["b"])
        )
        offset += size
        yield records
    assert offset == len(pack)


def test_shipped_approaches():
    directory = ROOT / "data/buildings/modern"
    audit = json.loads((directory / "audit.json").read_bytes())
    index = json.loads((directory / "index.json").read_bytes())
    assets = ROOT / "crates/timefly/assets/modern-buildings"
    routes = list(windows())
    assert len({key.rsplit("-", 1)[0] for key, _, _ in routes}) == 104
    assert len(routes) == len(audit["approaches"]) == 109
    cursor = total = size = 0
    for key, centre, _ in routes:
        row = audit["approaches"][key]
        assert row["first_pack"] == cursor
        frames = []
        for _ in range(row["packs"]):
            pack = (assets / f"{cursor}.ohb").read_bytes()
            size += len(pack)
            rows = np.concatenate(list(decode(pack)))
            assert bounds(rows) == index[cursor]
            frames.append(rows)
            cursor += 1
        data = np.concatenate(frames)
        assert len(data) == sum(row["heights"].values())
        total += len(data)
        for probe in ("target", "core", "eye"):
            lat, lon = centre[probe]
            dx = (data["lon"] * 1e-7 - lon) * np.cos(np.radians(lat))
            dy = data["lat"] * 1e-7 - lat
            assert np.min(dx * dx + dy * dy) < (2500 / METRES) ** 2, (key, probe)
    assert cursor == len(index)
    assert total == audit["buildings"]
    assert size == audit["bytes"]
