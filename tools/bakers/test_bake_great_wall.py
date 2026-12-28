"""The Great Wall's course is cut where a modelled fort stands."""

import bake_great_wall as wall

FORT = {
    "id": "jiayuguan-fort",
    "anchor": [40.0, 98.0],
    "yaw_deg": 90,
    "footprint": {"rect": [200, 100]},
}
# A degree of longitude at 40 N is about 85.3 km, so 0.001 is 85 m.
WEST, EAST = (40.0, 97.99), (40.0, 98.01)


def test_a_wall_through_the_fort_is_cut_in_two():
    out = wall.clear_forts([(7, 1, 1474, [WEST, EAST])], [FORT])
    assert [len(s[3]) for s in out] == [2, 2]
    at, _ = wall._model_frame(FORT)
    assert abs(at(out[0][3][-1])[0] + 100) < 0.5
    assert abs(at(out[1][3][0])[0] - 100) < 0.5
    assert out[0][3][0] == WEST and out[1][3][-1] == EAST


def test_a_wall_inside_the_fort_goes_and_one_beside_it_stays():
    inside = (7, 1, 1474, [(40.0001, 97.9995), (40.0002, 98.0005), (40.0, 98.0006)])
    beside = (7, 1, 1474, [(40.001, 97.99), (40.001, 98.0), (40.001, 98.01)])
    assert wall.clear_forts([inside, beside], [FORT]) == [beside]


def test_a_wall_that_ends_in_the_fort_ends_at_its_edge():
    out = wall.clear_forts([(7, 1, 1474, [WEST, (40.0, 97.995), (40.0, 98.0)])], [FORT])
    assert len(out) == 1 and len(out[0][3]) == 3
    at, _ = wall._model_frame(FORT)
    assert abs(at(out[0][3][-1])[0] + 100) < 0.5


def test_other_landmarks_do_not_cut_the_wall():
    section = (7, 1, 1474, [WEST, EAST])
    assert wall.clear_forts([section], [{**FORT, "id": "elsewhere"}]) == [section]
