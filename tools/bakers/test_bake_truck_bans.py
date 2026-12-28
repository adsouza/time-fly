"""Which restrictions keep a truck off a highway, and how the table holds its ways."""

import bake_truck_bans as bans


def rule(mode, access="denied", **when):
    return {"access_type": access, "when": {"mode": mode, **when}}


def test_only_a_ban_on_trucks_at_all_hours_counts():
    assert bans.bans([rule(None), rule(["hgv", "bus"])])
    weight = [{"dimension": "weight", "comparison": "greater_than", "value": 7.5}]
    assert bans.bans([rule(["hgv"], vehicle=weight)])
    assert not bans.bans(None)
    assert not bans.bans([{"access_type": "denied", "when": None}])
    assert not bans.bans([rule(["bicycle"]), rule(["hgv"], "designated")])
    assert not bans.bans([rule(["hgv"], during="22:00-06:00")])
    assert not bans.bans([rule(["hgv"], heading="backward")])


def test_a_piece_names_the_ways_it_comes_from():
    sources = [{"record_id": r} for r in ("w12@3", "w7", None, "n5@1")]
    assert bans.ways(sources) == {12, 7}


def test_the_table_holds_steps_in_base_128():
    assert bans.packed({133, 5, 133 + 16_383}) == bytes([5, 0x80, 1, 0xFF, 0x7F])
