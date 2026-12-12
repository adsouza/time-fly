import io
import json
import struct
import zipfile
from pathlib import Path

import numpy as np
import pytest

from test_lakemap import _square
from timefly_bake import lakemap, reservoirlakes

SHIPPED = (
    Path(__file__).resolve().parents[3] / "data" / "hydrology" / "reservoir_lakes.bin"
)


def _gdw_zip(features) -> bytes:
    """A GDW-shaped archive: ``features`` is ``[(gdw_id, name, year, rings)]``, with the
    ``.shx`` index the reader seeks through."""
    records = []
    for *_, rings in features:
        points = np.concatenate(rings)
        parts = np.cumsum([0] + [len(r) for r in rings[:-1]]).astype("<i4")
        body = struct.pack(
            "<i4d2i", 5, *points.min(0), *points.max(0), len(rings), len(points)
        )
        body += parts.tobytes() + points.astype("<f8").tobytes()
        records.append(body)
    shp, shx, at = b"", b"", 100
    for k, body in enumerate(records):
        shx += struct.pack(">2i", at // 2, len(body) // 2)
        shp += struct.pack(">2i", k + 1, len(body) // 2) + body
        at += 8 + len(body)
    bounds = struct.pack("<2i4d32x", 1000, 5, -180, -90, 180, 90)
    fields = [("GDW_ID", 8), ("RES_NAME", 16), ("YEAR_DAM", 6)]
    dbf = struct.pack("<B3xI2H20x", 3, len(features), 32 + 32 * len(fields) + 1, 1 + 30)
    for name, width in fields:
        dbf += (
            name.encode().ljust(11, b"\0")
            + b"C"
            + b"\0" * 4
            + bytes([width])
            + b"\0" * 15
        )
    dbf += b"\x0d"
    for gdw, name, year, _ in features:
        dbf += b" " + str(gdw).encode().rjust(8) + name.encode().ljust(16)
        dbf += str(year).encode().rjust(6)
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w") as zf:
        stem = reservoirlakes.MEMBER_STEM
        zf.writestr(
            f"{stem}.shp",
            struct.pack(">i20xi", 9994, (100 + len(shp)) // 2) + bounds + shp,
        )
        zf.writestr(
            f"{stem}.shx",
            struct.pack(">i20xi", 9994, (100 + len(shx)) // 2) + bounds + shx,
        )
        zf.writestr(f"{stem}.dbf", dbf + b"\x1a")
    return out.getvalue()


def _table(path, rows):
    full = [{"fill_source": "test", "level_source": "test", **r} for r in rows]
    path.write_text(json.dumps({"reservoirs": full}), encoding="utf-8")
    return path


def test_bakes_only_the_listed_reservoirs_in_table_order(tmp_path):
    zip_path = tmp_path / "gdw.zip"
    zip_path.write_bytes(
        _gdw_zip(
            [
                (7, "Unlisted", 1950, [_square(0.0, 0.0, 0.5)]),
                (59, "Nasser", 1970, [_square(32.0, 22.0, 1.0)]),
                (12, "Kariba", 1959, [_square(27.0, -17.0, 0.5)]),
            ]
        )
    )
    table = _table(
        tmp_path / "t.json",
        [
            {"gdw_id": 12, "name": "Kariba", "fill_year": 1959, "level_m": 485.0},
            {"gdw_id": 59, "name": "Nasser", "fill_year": 1970, "level_m": 171.0},
        ],
    )
    out = tmp_path / "reservoir_lakes.bin"
    summary = reservoirlakes.bake_reservoir_lakes(zip_path, out, table)
    assert summary["cells"] == {"Kariba": 100, "Nasser": 400}
    ids, levels = lakemap.decode(out.read_bytes())
    assert levels.tolist() == [485.0, 171.0]
    assert ids[lakemap.cell_of(-16.8, 27.2)] == 1
    assert ids[lakemap.cell_of(22.5, 32.5)] == 2
    assert ids[lakemap.cell_of(0.2, 0.2)] == 0


def test_bakes_a_local_outline_for_a_reservoir_missing_from_gdw(tmp_path):
    zip_path = tmp_path / "gdw.zip"
    zip_path.write_bytes(_gdw_zip([(7, "Unlisted", 1950, [_square(0.0, 0.0, 0.5)])]))
    (tmp_path / "outline.json").write_text(
        json.dumps({"rings": [_square(35.0, 11.0, 0.5).tolist()]}), encoding="utf-8"
    )
    table = _table(
        tmp_path / "table.json",
        [dict(gdw_id=12, name="New lake", fill_year=2020, level_m=640, outline_file="outline.json")],
    )
    out = tmp_path / "out.bin"
    summary = reservoirlakes.bake_reservoir_lakes(zip_path, out, table)
    assert summary["cells"] == {"New lake": 100}
    ids, levels = lakemap.decode(out.read_bytes())
    assert ids[lakemap.cell_of(11.2, 35.2)] == 1
    assert levels.tolist() == [640.0]


def test_a_listed_reservoir_missing_from_the_archive_or_listed_twice_fails(tmp_path):
    zip_path = tmp_path / "gdw.zip"
    zip_path.write_bytes(_gdw_zip([(59, "Nasser", 1970, [_square(32.0, 22.0, 1.0)])]))
    row = {"gdw_id": 60, "name": "Elsewhere", "fill_year": 1970, "level_m": 1.0}
    with pytest.raises(ValueError, match="not in the archive"):
        reservoirlakes.bake_reservoir_lakes(
            zip_path, tmp_path / "o", _table(tmp_path / "a", [row])
        )
    twice = [{**row, "gdw_id": 59}, {**row, "gdw_id": 59}]
    with pytest.raises(ValueError, match="twice"):
        reservoirlakes.read_table(_table(tmp_path / "b", twice))


def test_shipped_lakes_hold_lake_nasser_at_its_surface():
    rows = reservoirlakes.read_table()
    ids, levels = lakemap.decode(SHIPPED.read_bytes())
    assert len(levels) == len(rows)
    assert levels.tolist() == [r["level_m"] for r in rows]
    nasser = next(k for k, r in enumerate(rows) if r["name"] == "Lake Nasser") + 1
    assert ids[lakemap.cell_of(22.5, 31.8)] == nasser
    assert ids[lakemap.cell_of(23.5, 32.8)] == nasser
    assert ids[lakemap.cell_of(24.1, 32.9)] == 0  # Aswan, below the High Dam
    assert 150 < np.count_nonzero(ids == nasser) < 250
