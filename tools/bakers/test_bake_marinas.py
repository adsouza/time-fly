"""Which marinas the table keeps, and how their outlines are widened."""

import json
import math

import bake_marinas as marinas
import numpy as np
import pytest
import shapely as sh

E7 = 10_000_000


def _area(w, s, e, n):
    return [round(v * E7) for v in (w, s, e, n)] + [2026, 2027]


def _bake(shapes, pier_areas):
    """The rings of the mapped marinas `shapes`, where the only dock lies alone, far away."""
    alone = np.array([sh.LineString([(40.0, 40.0), (40.0, 40.0002)])])
    return marinas.bake(marinas.known(alone, shapes), pier_areas)


def test_only_marinas_at_surveyed_piers_are_kept():
    near, far = sh.box(1.0, 1.0, 1.001, 1.001), sh.box(5.0, 5.0, 5.001, 5.001)
    kept = _bake([near, far, sh.Point(1.0, 1.0)], [_area(0.9, 0.9, 1.1, 1.1)])
    assert len(kept) == 1
    assert min(kept[0][::2]) == pytest.approx(100_000, abs=8)


def test_a_parks_piers_are_no_marina():
    [(lon, lat)] = marinas.NO_BOATS
    park = sh.box(lon - 0.001, lat - 0.001, lon + 0.001, lat + 0.001)
    pier_areas = [_area(lon - 0.01, lat - 0.01, lon + 0.01, lat + 0.01)]
    assert not _bake([park], pier_areas)
    assert len(_bake([sh.box(lon + 0.002, lat, lon + 0.003, lat + 0.001)], pier_areas)) == 1


def test_an_outline_grows_by_its_margin_at_any_latitude():
    for lat in (0.0, 60.0):
        ring = marinas.widened(sh.box(10.0, lat, 10.01, lat + 0.01))
        k = math.cos(math.radians(lat))
        east = (max(ring[::2]) / marinas.UNITS_PER_DEG - 10.01) * marinas.M_PER_DEG * k
        north = (
            max(ring[1::2]) / marinas.UNITS_PER_DEG - lat - 0.01
        ) * marinas.M_PER_DEG
        assert east == pytest.approx(marinas.MARGIN_M, abs=1.5)
        assert north == pytest.approx(marinas.MARGIN_M, abs=1.5)


def test_a_marina_of_two_basins_gives_two_outlines():
    two = sh.MultiPolygon([sh.box(1, 1, 1.001, 1.001), sh.box(1.01, 1, 1.011, 1.001)])
    assert len(_bake([two], [_area(0.9, 0.9, 1.1, 1.1)])) == 2


def test_the_shipped_table_holds_the_marinas_of_san_francisco():
    rings = json.loads((marinas.MODERN / "marinas.json").read_text())
    shapes = [sh.Polygon(list(zip(r[::2], r[1::2], strict=True))) for r in rings]
    # Hyde Street Harbor, Pier 39 and the East Harbor by Fort Mason.
    for lon, lat in ((-122.4190, 37.8086), (-122.4090, 37.8100), (-122.4340, 37.8070)):
        at = sh.Point(lon * marinas.UNITS_PER_DEG, lat * marinas.UNITS_PER_DEG)
        assert any(s.contains(at) for s in shapes), (lon, lat)
