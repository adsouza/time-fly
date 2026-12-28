"""Checks the rules that choose and lay out the embedded escalators."""

import gzip
import json
import math
import struct

import pytest

pytest.importorskip("numpy")
import bake_escalators as bake

M = 1 / bake.DEGREE_M


def _way(key, *points, climb=1, **tags):
    """A way by the equator through points in metres east and north."""
    return {
        "id": key,
        "climb": climb,
        "tags": {"conveying": "yes", **tags},
        "points": [(north * M, east * M) for east, north in points],
    }


def _metres(way):
    return [(round(lon / M, 2), round(lat / M, 2)) for lat, lon in way["points"]]


def _export(path, ways, **more):
    elements = [
        {
            "id": w["id"],
            "tags": w["tags"],
            "geometry": [{"lat": a, "lon": b} for a, b in w["points"]],
        }
        for w in ways
    ]
    path.write_bytes(gzip.compress(json.dumps({"elements": elements, **more}).encode()))
    return path


def test_only_public_running_street_escalators_are_candidates(tmp_path):
    line = [(0, 0), (20, 0)]
    ways = [
        _way(1, *line),
        _way(2, *line, level="0", layer="1"),
        _way(3, *line, level="0;1"),
        _way(4, *line, level="-1"),
        _way(5, *line, layer="-1"),
        _way(6, *line, access="customers"),
        _way(7, *line, disused="yes"),
        _way(8, *line, indoor="yes"),
        _way(9, (0, 0), (5, 0)),
        _way(next(iter(bake.DROPPED)), *line),
    ]
    export = _export(tmp_path / "a.json.gz", ways)
    assert [w["id"] for w in bake.candidates(export)] == [1, 2]
    with pytest.raises(ValueError, match="Incomplete"):
        bake.candidates(_export(tmp_path / "b.json.gz", ways, remark="timeout"))


def test_a_path_keeps_its_bends_and_drops_noise():
    way = _way(1, (0, 0), (10, 0.3), (20, 0), (20, 10))
    way["points"] = bake.straighten(way["points"])
    assert _metres(way) == [(0, 0), (20, 0), (20, 10)]


def test_direction_follows_the_tags_and_a_silent_pair_runs_both_ways():
    ways = [
        _way(1, (0, 0), (0, 20), conveying="forward"),
        _way(2, (100, 20), (100, 0), climb=-1, conveying="forward"),
        _way(3, (200, 0), (200, 20), conveying="backward"),
        _way(4, (300, 0), (300, 20), conveying="reversible"),
        # Mapped 1 m apart, one uphill and one downhill.
        _way(5, (401, 0), (401, 20)),
        _way(6, (400, 20), (400, 0), climb=-1),
    ]
    by = {w["id"]: w for w in bake.banks(ways)}
    assert [bool(by[k]["down"]) for k in range(1, 7)] == [
        False,
        True,
        True,
        False,
        False,
        True,
    ]
    # Every one runs from its foot, and the pair stands apart about its middle.
    assert _metres(by[2]) == [(100, 0), (100, 20)]
    half = bake.GAUGE_M / 2
    assert _metres(by[6]) == [(400.5 - half, 0), (400.5 - half, 20)]
    assert _metres(by[5]) == [(400.5 + half, 0), (400.5 + half, 20)]


def test_records_hold_the_year_the_way_and_the_roof():
    ways = [
        {**_way(1, (0, 0), (20, 0), start_date="2018-05"), "down": True},
        {**_way(2, (0, 0), (20, 0), start_date="1906", covered="yes"), "down": None},
        {**_way(406641200, (0, 0), (20, 0)), "down": False},
    ]
    data = bake.pack(ways)
    assert len(data) == 3 * 24
    records = [struct.unpack_from("<IHBBiiii", data, 24 * i) for i in range(3)]
    assert [r[:4] for r in records] == [
        (1, 2018, 1, 2),
        (2, 0, 1 << 1, 2),
        (406641200, 2011, 2 << 1, 2),
    ]
    assert math.isclose(records[0][7] / 1e7, 20 * M, abs_tol=1e-7)
