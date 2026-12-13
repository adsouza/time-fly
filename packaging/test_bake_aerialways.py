"""Checks the source conventions used by the embedded aerialway database."""

import json
import struct

import pytest

import bake_aerialways as bake


def _way(key, **tags):
    return {
        "id": key,
        "tags": tags,
        "nodes": [1, 2, 3, 4, 5],
        "geometry": [{"lat": 0, "lon": i / 1000} for i in range(5)],
    }


def test_supports_keep_stops_and_mapped_heights_but_skip_shape_points():
    nodes = {
        2: {"aerialway": "pylon", "height": "48"},
        3: {"aerialway": "yes", "public_transport": "stop_position"},
        4: {},
    }
    assert bake._supports(_way(1), nodes, False) == [
        (0, 0, 0),
        (0, 0.001, 48),
        (0, 0.002, 0),
        (0, 0.004, 0),
    ]


def test_only_open_ways_reach_the_database(tmp_path, monkeypatch):
    monkeypatch.setattr(bake, "KINDS", ("gondola",))
    monkeypatch.setattr(bake, "OPENED", {1: 2014})
    monkeypatch.setattr(bake, "PAINT", {})
    ways = [
        _way(1),
        _way(2, start_date="2021-03-04"),
        _way(3, start_date="unknown"),
        _way(4, construction="gondola"),
        _way(5, disused="yes"),
        _way(6, proposed="yes"),
        _way(7, opening_date="2030"),
    ]
    (tmp_path / "gondola.json").write_text(json.dumps({"elements": ways}))
    nodes = tmp_path / "gondola-nodes.json"
    nodes.write_text(
        json.dumps({"elements": [{"id": 2, "tags": {"aerialway": "pylon"}}]})
    )
    data = bake.bake(tmp_path)
    assert len(data) == 3 * (12 + 3 * 9)
    assert [struct.unpack_from("<IH", data, i * 39) for i in range(3)] == [
        (1, 2014),
        (2, 2021),
        (3, 0),
    ]
    nodes.write_text('{"remark":"timeout", "elements":[]}')
    with pytest.raises(ValueError, match="Incomplete"):
        bake.bake(tmp_path)
