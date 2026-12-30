"""The dating and the heights of old Paris's houses."""

import bake_old_paris as paris
import numpy as np
import shapefile
import shapely


def _row(year, period, plot="A"):
    return ({"an_const": year, "c_perconst": period, "n_sq_pc": plot}, None)


def test_a_building_known_by_its_period_takes_a_dated_neighbours_year():
    rows = [
        _row(1878, 3),
        _row(1905, 3, "B"),
        _row(None, 3),  # on the first one's plot, though nearer to the second
        _row(None, 3, "C"),  # on no dated plot: the nearest of its period
        _row(None, 2, "B"),  # none of its period is dated
        _row(None, 99, "B"),  # without a period: its plot's
        _row(0, 99, "D"),
    ]
    middles = np.array([(0, 0), (100, 0), (90, 0), (95, 0), (100, 5), (101, 0), (0, 9)])
    assert paris.built(rows, middles) == [1878, 1905, 1878, 1905, None, 1905, None]


def test_a_wrong_year_stays_within_the_period():
    rows = [_row(1700, 2), _row(None, 2)]
    assert paris.built(rows, np.array([(0, 0), (1, 0)])) == [1700, 1801]


def test_walls_keep_to_the_law_of_1784():
    assert [paris.cornice_m(m) for m in (4, 7.7, 7.8, 9.6, 9.8, 20)] == [
        11.7,
        11.7,
        14.6,
        14.6,
        17.5,
        17.5,
    ]


def test_a_street_is_as_wide_as_the_gap_between_its_blocks():
    blocks = [shapely.box(0, -20, 100, -3), shapely.box(0, 3, 100, 20)]
    walls = [b.boundary for b in blocks]
    line = shapely.LineString([(0, 0), (100, 0)])
    assert paris.measure(line, walls, shapely.STRtree(walls)) == 6
    alone = shapely.LineString([(0, 90), (100, 90)])
    assert paris.measure(alone, walls, shapely.STRtree(walls)) is None


def test_pavements_come_off_wide_streets_alone():
    assert paris.carriageway("Rue", 14, kerbed=True) == 7
    assert paris.carriageway("Rue", 14, kerbed=False) == 12.6
    assert paris.carriageway("Rue", 6, kerbed=True) == 5.4
    assert paris.carriageway("Pont", None, kerbed=True) == 12


def test_the_atlas_lies_where_the_town_is():
    # The Pont Neuf's king, from the grid of the atlas and back.
    point = shapely.Point(2.34083, 48.85711)
    back = paris.degrees(paris.metric(point))
    assert back.distance(point) < 1e-7
    x, y = paris.metric(point).coords[0]
    assert 599_000 < x < 601_000 and 128_000 < y < 129_500


def test_a_courtyard_stays_open():
    ring = shapely.box(0, 0, 30, 30).difference(shapely.box(10, 10, 20, 20))
    (part,) = paris._polygons(ring)
    assert part.area == 800
    assert paris._polygons(shapely.box(0, 0, 1, 1)) == []


def test_reads_the_atlas(tmp_path):
    with shapefile.Writer(tmp_path / "BATI") as out:
        out.field("ROWID", "N")
        out.field("BATI", "N")
        out.poly([[(0, 0), (0, 9), (9, 9), (9, 0), (0, 0)]])
        out.record(7, 1)
    ((record, shape),) = paris.atlas(tmp_path, "BATI")
    assert record["ROWID"] == 7 and shape.area == 81


def _way(ident, *points):
    return (ident, "Rue", shapely.LineString(points), None)


def _streets(**lines):
    return {name.replace("_", " "): shapely.LineString(p) for name, p in lines.items()}


def test_street_names_match_whatever_their_spelling():
    assert paris._key("Rue de l'Échelle") == paris._key("rue de l’Echelle")
    assert paris._key("Rue Saint-Honoré (Paris)") == paris._key("Rue Saint Honoré")


def test_opening_years_take_the_first_of_a_name(tmp_path):
    (tmp_path / "opened.csv").write_text(
        "street,label,date\n"
        "a,rue Duphot,1807-01-01T00:00:00Z\n"
        "b,Rue Duphot,1850-01-01T00:00:00Z\n"
        "c,rue Perdue,t123\n"
    )
    assert paris.opened(tmp_path) == {"rue duphot": 1807}


def test_an_atlas_street_opens_with_todays_on_its_line():
    ways = [
        _way(1, (0, 0), (100, 0)),
        _way(2, (0, 50), (100, 50)),
        _way(3, (0, 0), (0, 100)),
        _way(4, (0, 200), (100, 200)),
    ]
    now = _streets(
        Rue_Neuve=[(0, 3), (100, 3)],
        Rue_Vieille=[(0, 48), (100, 48)],
        Rue_Haute=[(0, 201), (100, 201)],
    )
    years = {"rue neuve": 1784, "rue vieille": 1550, "rue haute": 1880}
    assert paris.first_years(now, years, ways) == {1: 1784}


def test_new_streets_are_those_the_atlas_lacks(monkeypatch):
    monkeypatch.setattr(paris, "degrees", lambda g: g)
    ways = [_way(1, (0, 0), (400, 0)), _way(2, (0, 300), (400, 300))]
    now = _streets(
        Rue_Coupée=[(100, 0), (100, 300)],
        Rue_Doublée=[(0, 2), (400, 2)],
        Rue_Tardive=[(200, 10), (200, 290)],
        Boulevard_Arago=[(300, 10), (300, 290)],
    )
    years = {"rue coupee": 1844, "rue doublee": 1844, "rue tardive": 1862}
    years["boulevard arago"] = 1857
    ((_, year, wide, line),) = paris.cuts(now, years, ways)
    assert (year, wide) == (1844, paris.NEW_STREET_M)
    assert 275 < line.length < 290  # what lies outside the two old streets


def test_a_street_among_older_houses_only_took_its_name():
    ways = [_way(1, (0, 0), (400, 0))]
    now = _streets(
        Avenue_Neuve=[(0, 100), (90, 100)],
        Rue_Rebaptisée=[(200, 100), (290, 100)],
        Rue_Ancienne=[(0, 1), (300, 1)],
    )
    years = {"avenue neuve": 1905, "rue rebaptisee": 1905, "rue ancienne": 1905}
    today = [
        (1, 1906, 18, [shapely.box(0, 105, 40, 120)]),
        (2, 1780, 12, [shapely.box(210, 105, 250, 120)]),
    ]
    assert paris.later_streets(now, years, ways, today) == {1905: ["Avenue Neuve"]}


def test_a_bridge_runs_straight_on_to_its_street():
    ways = [
        (1, "Pont", shapely.LineString([(0, 0), (0, 100)]), None),
        _way(2, (0, 100), (5, 130)),
        _way(3, (0, 100), (40, 100)),  # along the quay
        _way(4, (0, 0), (0, -90)),  # too long to be a bridge's end
        _way(5, (0, -20), (1, 0)),
        _way(6, (5, 130), (5, 150)),  # not at the bridge
    ]
    assert paris.approaches(ways) == {2, 5}
