from pathlib import Path

import numpy as np

from test_lakemap import _shapefile_zip, _square
from timefly_bake import lakemap, reservoirmap

SHIPPED = Path(__file__).resolve().parents[3] / "data" / "hydrology" / "reservoir_map.bin"


def test_keeps_reservoirs_but_not_lakes_or_regulated_natural_lakes(tmp_path):
    zip_path = tmp_path / "ne.zip"
    zip_path.write_bytes(
        _shapefile_zip(
            [
                ("Reservoir", "Dammed", [_square(10.0, 10.0, 0.5)]),
                ("Lake", "Natural", [_square(20.0, 10.0, 0.5)]),
                ("Reservoir", "Mjøsa", [_square(30.0, 10.0, 0.5)]),
            ]
        )
    )
    kept = reservoirmap.reservoir_features(zip_path)
    assert [a["name"] for a, _ in kept] == ["Dammed"]
    out = tmp_path / "reservoir_map.bin"
    summary = reservoirmap.bake_reservoir_map(zip_path, out)
    assert summary["reservoirs"] == 1 and summary["undated"] == 1
    ids, years = lakemap.decode(out.read_bytes())
    assert years.tolist() == [0.0]
    # Grown by one cell beyond the rings' cell centres.
    inside = np.count_nonzero(lakemap.rasterise(kept))
    assert np.count_nonzero(ids) == (np.sqrt(inside) + 2) ** 2


def test_dam_year_reads_natural_earths_year():
    assert reservoirmap.dam_year({"year": "1966"}) == 1966
    assert reservoirmap.dam_year({"year": "-99"}) == 0
    assert reservoirmap.dam_year({}) == 0


def test_grow_wraps_and_keeps_held_cells():
    ids = np.zeros((4, 6), dtype=np.uint16)
    ids[1, 0] = 2
    ids[2, 3] = 1
    grown = reservoirmap.grow(ids)
    assert grown[1, 0] == 2 and grown[2, 3] == 1
    assert grown[0, 5] == 2 and grown[2, 5] == 2  # across the antimeridian
    assert grown[1, 2] == 1 and grown[1, 1] == 2  # the higher id where both reach
    assert grown[3, 0] == 0


def test_shipped_map_dates_lake_powell_and_holds_no_great_lake():
    ids, years = lakemap.decode(SHIPPED.read_bytes())
    powell = ids[lakemap.cell_of(37.06, -111.25)]
    assert powell and years[powell - 1] == 1966
    gatun = ids[lakemap.cell_of(9.2, -79.9)]
    assert gatun and years[gatun - 1] == 1913
    assert ids[lakemap.cell_of(47.5, -87.5)] == 0  # Lake Superior
    assert ids[lakemap.cell_of(60.8, 10.7)] == 0  # Mjøsa, a natural lake
