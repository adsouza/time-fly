"""Survey conversion needs no live Overpass service or writes to the published tables."""
import copy
import json

import pytest

import bake_canals
import bake_panama
from timefly_bake import canal_sources, overpass


def way(key, *points):
    return {"type": "way", "id": key, "geometry": [{"lat": a, "lon": b} for a, b in points]}


def test_relation_join_keeps_member_order_and_uses_typed_ids():
    a, b, c = (30, 110), (31, 111), (32, 112)
    osm = {"elements": [way(1, c, b), way(2, a, b), {"type": "way", "id": 99}]}
    members = [
        {"type": "node", "ref": 1},
        {"type": "way", "ref": 2, "role": "main_stream"},
        {"type": "way", "ref": 99, "role": "side"},
        {"type": "way", "ref": 1, "role": "main_stream"},
    ]
    relations = {"elements": [{"type": "relation", "id": 1, "members": members}, way(1)]}
    lines = overpass.relation_lines(osm, relations, {1: "main_stream"})
    assert lines == {1: [(a, b), (c, b)]}
    assert bake_canals.chains(lines[1]) == [[a, b, c]]
    with pytest.raises(ValueError, match="way 99"):
        overpass.relation_lines(osm, relations, {1: None})
    with pytest.raises(ValueError, match="relation 2"):
        overpass.relation_lines(osm, relations, {2: None})


@pytest.mark.parametrize("bad", [(True, 30), (0, 181), (91, 0), (float("nan"), 0), ("40", 0)])
def test_bad_coordinates_are_reported_at_the_way(bad):
    with pytest.raises(ValueError, match="way 42.*point 1"):
        overpass.way_lines({"elements": [way(42, (0, 0), bad)]}, [42])


def test_grand_courses_keep_cut_direction_and_join_the_two_halves():
    cuts = bake_canals.GRAND_CANAL_CUTS
    main = list(dict.fromkeys(point for _, a, b in cuts for point in (a, b)))
    tongzhou = cuts[-1][-1]
    lines = {
        1112801: [tuple(reversed(main))],
        19773466: [((40., 116.), tongzhou)],
        8144666: [((30., 121.), (30., 120.))],
        8144665: [((30., 122.), (30., 121.))],
    }
    before = copy.deepcopy(lines)
    courses = dict(bake_canals.courses(lines))
    for rid, start, end in cuts:
        assert (courses[rid][0], courses[rid][-1]) == (start, end)
    assert courses["tonghui"][0] == tongzhou
    assert courses["zhedong"] == [(30., 120.), (30., 122.)]
    assert lines == before


def test_panama_turns_ways_without_mutating_the_survey_and_rejects_gaps():
    a, b, c = (9, -79), (9.01, -79), (9.02, -79)
    lines = {1: (b, a), 2: (c, b)}
    assert bake_panama.chain(lines, [1, 2]) == [a, b, c]
    assert lines[1] == (b, a)
    with pytest.raises(ValueError, match="way 3"):
        bake_panama.chain({**lines, 3: ((10., -79), (11., -79))}, [1, 3])


def test_all_survey_sources_round_trip_to_the_shipped_catalogue():
    surveys = [canal_sources.source(name) for name in canal_sources.SURVEYS]
    before = copy.deepcopy(surveys)
    for survey in surveys:
        courses = [(rid, [(lat / 1e6, lon / 1e6) for lat, lon in points])
                   for rid, points in survey["courses"]]
        assert json.loads(canal_sources.survey_bytes(survey, courses)) == survey
    assert canal_sources.catalogue_bytes(surveys) == canal_sources.BUNDLE.read_bytes()
    assert surveys == before


def test_failed_refresh_preserves_existing_survey(tmp_path, monkeypatch):
    original = canal_sources.source("grand")
    path = tmp_path / "grand.json"
    data = json.dumps(original).encode()
    path.write_bytes(data)
    monkeypatch.setattr(canal_sources, "SOURCES", tmp_path)
    reaches = original["canal"]["reaches"]
    courses = [(reach["id"], [(0, 1), (2, 3)]) for reach in reaches]
    reaches[0]["stages"][0]["from"] = 0
    with pytest.raises(ValueError, match="year"):
        canal_sources.update("grand", courses, reaches)
    assert path.read_bytes() == data
    with pytest.raises(ValueError, match="coordinate"):
        canal_sources.update("grand", [("li", [(90.0000001, 1), (0, 1)])])
    assert path.read_bytes() == data


def test_catalogue_rejects_duplicate_courses_and_invalid_source_history():
    grand = canal_sources.source("grand")
    with pytest.raises(ValueError, match="duplicate course"):
        canal_sources.catalogue_bytes([grand, grand])
    reach = grand["canal"]["reaches"][0]
    reach["stages"][0]["sources"] = []
    with pytest.raises(ValueError, match="missing sources"):
        canal_sources.catalogue_bytes([grand])


def test_panama_courses_split_the_summit_and_orient_both_lock_approaches():
    lat, lon = bake_panama.GAMBOA
    # A short synthetic route with a vertex at Gamboa and reversed access channels.
    ways = {}
    for _, ids in bake_panama.ROUTE:
        for i, key in enumerate(ids):
            a = lat + (i - len(ids) // 2) * .001
            ways[key] = ((a, lon), (a + .001, lon))

    def lock(key, centre):
        return bake_panama.Lock({
            "id": key, "anchor": centre, "yaw_deg": 0,
            "footprint": {"rect": [100, 100]}, "stages": [{"params": {}}],
        })

    locks = {key: lock(key, (lat, lon + 1)) for key in bake_panama.ROUTE_LOCKS}
    for key, name, _, _ in bake_panama.ACCESS:
        ways[key] = ((lat + .01, lon), (lat - .01, lon))
        locks[name] = lock(name, (lat, lon))
    reaches = canal_sources.source("panama")["canal"]["reaches"]
    courses = dict(bake_panama.courses(ways, locks, reaches))
    assert len(courses) == 9
    assert courses["panama-gatun-lake"][-1] == courses["panama-culebra"][0]
    for _, _, lower, upper in bake_panama.ACCESS:
        assert all(y < lat for y, _ in courses[lower])
        assert all(y > lat for y, _ in courses[upper])
