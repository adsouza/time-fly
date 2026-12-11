"""Evidence belongs to an individual settlement and location, even on a mixed record."""

import json
from collections import defaultdict

from timefly_bake import pleiades as p


def location(
    slug, xy, periods, feature="settlement", role="representative", certainty="certain"
):
    return dict(
        id=slug,
        title=slug,
        uri=f"https://pleiades.stoa.org/places/1/{slug}",
        locationType=[role],
        featureType=[feature],
        associationCertainty=certainty,
        attestations=[{"timePeriod": k} for k in periods],
        accuracy_value=100,
        geometry=dict(type="Point", coordinates=xy),
    )


def place(*locations, types=("settlement",), names=()):
    return dict(
        id="1",
        title="Untitled",
        placeTypes=types,
        names=names,
        locations=locations,
        reprPoint=[10, 20],
        features=[
            dict(id=loc["id"], properties=dict(location_precision="precise"))
            for loc in locations
        ],
    )


def test_dated_locations_do_not_borrow_the_modern_town_or_tomb_or_fill_a_gap():
    early = location("west", [10, 20], ["early"], certainty="less-certain")
    late = location("east", [12, 21], ["late"])
    town = location("town", [11, 20], ["modern"], role="associated_modern")
    tomb = location("tomb", [11, 21], ["gap"], feature="tomb")
    periods = dict(early=(-99, 0), late=(50, 149), gap=(1, 49), modern=(1700, 2100))
    record = place(early, late, town, tomb, types=("settlement", "tomb"))
    rows, why = p.compile_place(record, periods, {})
    assert why is None
    assert [(r["lon"], r["phases"]) for r in rows] == [
        (10, [[100, 1]]),
        (12, [[-49, -148]]),
    ]
    assert all(r["ambiguous"] and r["accuracy_m"] == 100 for r in rows)
    assert rows[0]["name"] == "Unnamed settlement 1"
    record["features"][0]["properties"]["location_precision"] = "rough"
    assert len(p.compile_place(record, periods, {})[0]) == 1
    assert p.compile_place(place(town), periods, {}) == ([], "modern proxy")


def test_locations_from_different_eras_and_sources_can_overlap_only_once():
    periods = dict(early=(-10, 10), late=(0, 50))
    west = location("west", [10, 20], ["early"])
    east = location("east", [12, 20], ["late"])
    east["accuracy_value"] = 5
    rows, _ = p.compile_place(place(west, east), periods, {})
    assert [(r["lon"], r["phases"]) for r in rows] == [
        (10, [[11, 2]]),
        (12, [[1, -49]]),
    ]
    # The better location of a second record subsumes the overlap, with the
    # original ID still traceable. The periods unique to either record survive.
    rows[0].update(pleiades_id=638769, phases=[[11, -9]])
    rows[1].update(pleiades_id=638770)
    merged, pairs = p.merge_aliases(rows)
    assert pairs == [(638769, 638770)]
    assert [(r["lon"], r["phases"]) for r in merged] == [
        (10, [[11, 2]]),
        (12, [[1, -49]]),
    ]
    assert all(r["also_identified_as"] == [638769] for r in merged)


def test_a_modern_name_does_not_date_ancient_occupation():
    periods = dict(early=(-399, -299), modern=(1700, 2100))
    loc = location("hill", [10, 20], [], feature="unknown")
    name = dict(
        romanized="Modern name",
        attested="",
        associationCertainty="certain",
        nameType="geographic",
        attestations=[dict(timePeriod="modern")],
    )
    record = place(loc, names=[name])
    assert p.compile_place(record, periods, {}) == (
        [],
        "no matched dated settlement evidence",
    )
    record["names"].append(
        dict(name, romanized="Ancient name", attestations=[dict(timePeriod="early")])
    )
    rows, _ = p.compile_place(record, periods, {})
    assert rows[0]["names"] == [[400, 300, "Ancient name"]]
    assert rows[0]["phases"] == [[400, 300]]
    assert p.calendar_year("1 BC") == 0 and p.calendar_year("AD 1") == 1


def test_a_polygon_location_stays_on_the_site_outside_a_hole():
    outer = [[0, 0], [6, 0], [6, 6], [0, 6], [0, 0]]
    hole = [[1, 1], [5, 1], [5, 5], [1, 5], [1, 1]]
    x, y = p.point_on_geometry(dict(type="Polygon", coordinates=[outer, hole]))
    assert 0 < x < 1 and y == 3


def test_shipped_catalogue_and_release_audit_agree():
    rows = json.loads((p.SITES / "pleiades.json").read_text())["sites"]
    audit = json.loads((p.SITES / "pleiades-audit.json").read_text())
    assert audit["places"] == 41_480 == audit["candidate"] + audit["outside"]
    assert audit["candidate"] == audit["imported"] + audit["merged"] + audit["skipped"]
    assert (
        sum(map(len, audit["reasons"].values())) == audit["merged"] + audit["skipped"]
    )
    assert [r["lat"] for r in rows] == sorted(r["lat"] for r in rows)
    spans = defaultdict(list)
    for r in rows:
        assert r["source"].startswith("https://pleiades.stoa.org/places/")
        assert (
            r["periods"]
            and r["phases"]
            and -180 <= r["lon"] <= 180
            and -90 <= r["lat"] <= 90
        )
        spans[r["pleiades_id"]].extend(r["phases"])
    assert len(spans) == audit["imported"]
    for i, phases in spans.items():
        assert i not in p.CURATED
        ordered = sorted(phases, reverse=True)
        assert all(start >= end for start, end in ordered)
        assert all(end > nxt for (_, end), (nxt, _) in zip(ordered, ordered[1:]))
