import hashlib
import itertools
import json
import zipfile
from pathlib import Path

import numpy as np
import pytest

from timefly_bake import formats, landuse
from timefly_bake.landuse import ArrivalError, HydeError

ROOT = Path(__file__).resolve().parents[3]
OUTLINES = ROOT / "data" / "culture" / "human_arrival_outlines.json"
SHIPPED = ROOT / "data" / "culture" / "human_arrival.json"


# --- steps -------------------------------------------------------------------------------------


def test_the_step_list_is_exactly_d6s():
    bce = [f"{y}BC" for y in (10000, 9000, 8000, 7000, 6000, 5000, 4000, 3000, 2000, 1000)]
    ce = ["0AD"] + [f"{y}AD" for y in range(100, 1800, 100)]
    assert landuse.STEPS == bce + ce + ["1800AD", "1850AD", "1900AD", "1950AD", "1990AD", "2023AD"]
    ages = [landuse.step_age_years(s) for s in landuse.STEPS]
    assert ages == sorted(ages, reverse=True), "oldest first"
    assert landuse.step_age_years("10000BC") == 12025.0
    assert landuse.step_age_years("0AD") == 2026.0
    assert landuse.step_age_years("1700AD") == 326.0
    assert landuse.step_age_years("2023AD") == 3.0
    with pytest.raises(ValueError):
        landuse.step_age_years("2023")


# --- HYDE grids --------------------------------------------------------------------------------


def _esri(a: np.ndarray, nodata=-9999.0) -> str:
    rows, cols = a.shape
    head = (
        f"ncols {cols}\nnrows {rows}\nxllcorner -180\nyllcorner -90\n"
        f"cellsize {360 / cols}\nNODATA_value {nodata}\n"
    )
    body = "\n".join(" ".join(f"{v:g}" for v in row) for row in a)
    return head + body + "\n"


def test_esri_grids_parse_with_missing_values_as_nan():
    a = np.array([[1.0, -9999.0], [3.5, 0.0]])
    header, data = landuse.parse_esri_ascii(_esri(a))
    assert header["ncols"] == 2 and header["nrows"] == 2
    assert np.isnan(data[0, 1]) and data[1, 0] == 3.5 and data[1, 1] == 0.0
    with pytest.raises(HydeError):
        landuse.parse_esri_ascii("ncols 2\nnrows 2\nxllcorner 0\nyllcorner 0\ncellsize 1\n1 2 3\n")
    with pytest.raises(HydeError):
        landuse.parse_esri_ascii("ncols 1\nnrows 1\n1\n")


def _fixture():
    """Four 3 × 3 blocks: farmed land, ocean, missing values and a coast half land."""
    land = np.full((6, 6), 10.0)
    land[0:3, 3:6] = 0.0  # ocean block
    land[3:6, 3:6] = [[10, 10, 0], [10, 0, 0], [0, 0, 0]]  # coast: 30 km² of land
    popd = np.full((6, 6), 99.0)
    popd[3:6, 0:3] = np.nan  # missing block
    popd[3, 3], popd[3, 4], popd[4, 3] = 9.0, 9.0, 9.0
    crop = np.full((6, 6), 5.0)  # half of each 10 km² cell
    crop[3:6, 0:3] = np.nan
    graz = np.full((6, 6), 2.5)
    graz[3:6, 0:3] = np.nan
    built = np.zeros((6, 6))
    built[0, 0] = 9.0
    built[3:6, 0:3] = np.nan
    return {"popd": popd, "cropland": crop, "grazing": graz, "built": built}, land


def test_units_convert_to_density_and_shares():
    grids, land = _fixture()
    out = landuse.encode_step(grids, land, 3)
    assert out.shape == (2, 2, 4) and out.dtype == np.uint8
    farmed = out[0, 0]
    assert farmed[0] == round(np.log10(100.0) * landuse.DENSITY_SCALE)
    assert landuse.decode_density(int(farmed[0])) == pytest.approx(99.0, rel=0.03)
    assert farmed[1] == 127  # half cropland
    assert farmed[2] == round(0.25 * 254)
    assert farmed[3] == round(9.0 / 90.0 * 254)
    coast = out[1, 1]
    assert coast[0] == round(np.log10(10.0) * landuse.DENSITY_SCALE)
    assert coast[1] == 127, "values on cells without land are ignored"


def test_missing_values_and_ocean_are_unknown_never_zero():
    grids, land = _fixture()
    out = landuse.encode_step(grids, land, 3)
    assert (out[0, 1] == 255).all(), "ocean"
    assert (out[1, 0] == 255).all(), "HYDE's missing value"
    assert landuse.decode_density(255) is None
    assert landuse.decode_density(0) == 0.0


def _write_hyde(folder: Path, labels):
    grids, land = _fixture()
    for label in labels:
        for name, pattern in landuse.HYDE_FILES.items():
            (folder / pattern.format(label=label)).write_text(_esri(grids[name]))
    (folder / landuse.HYDE_LAND_AREA).write_text(_esri(land))


def test_output_files_are_byte_identical_across_runs(tmp_path, monkeypatch):
    monkeypatch.setattr(landuse, "HYDE_CELLS_PER_DEG", 12)
    monkeypatch.setattr(landuse, "OUT_CELLS_PER_DEG", 4)
    hyde = tmp_path / "hyde"
    hyde.mkdir()
    _write_hyde(hyde, ["1000BC", "1990AD"])
    a = landuse.bake_landuse(hyde, tmp_path / "a", ["1000BC", "1990AD"])
    b = landuse.bake_landuse(hyde, tmp_path / "b", ["1000BC", "1990AD"])
    assert a == b
    for step in a["steps"]:
        assert (tmp_path / "a" / step["file"]).read_bytes() == (
            tmp_path / "b" / step["file"]
        ).read_bytes()
    assert [s["age_years"] for s in a["steps"]] == [3025.0, 36.0]
    _, data = formats.read_tfgrid(tmp_path / "a" / "l1000BC.tfgrid")
    assert data.dtype == np.uint8 and data.shape == (2, 2, 4)
    manifest = json.loads((tmp_path / "a" / "manifest.json").read_text())
    assert manifest["channels"] == ["density", "cropland", "grazing", "built"]


def test_a_missing_hyde_file_is_an_error(tmp_path):
    with pytest.raises(HydeError, match="missing HYDE file"):
        landuse.bake_landuse(tmp_path, tmp_path / "out", ["0AD"])


def _zip_hyde(folder: Path, labels):
    """The fixture as HYDE ships it: per step a land-use zip and a population zip (members
    in a sub-folder, as some archives have), and the land area in a zip of its own."""
    grids, land = _fixture()
    for label in labels:
        for kind, names in (("lu", ["cropland", "grazing"]), ("pop", ["popd", "built"])):
            with zipfile.ZipFile(folder / f"{label}_{kind}.zip", "w", zipfile.ZIP_DEFLATED) as z:
                for name in names:
                    member = landuse.HYDE_FILES[name].format(label=label)
                    z.writestr(f"{label}/{member}", _esri(grids[name]))
    with zipfile.ZipFile(folder / "general_files.zip", "w") as z:
        z.writestr(f"general_files/{landuse.HYDE_LAND_AREA}", _esri(land))


def test_grids_are_read_straight_from_hydes_zips(tmp_path, monkeypatch):
    monkeypatch.setattr(landuse, "HYDE_CELLS_PER_DEG", 12)
    monkeypatch.setattr(landuse, "OUT_CELLS_PER_DEG", 4)
    plain, zipped = tmp_path / "plain", tmp_path / "zipped"
    plain.mkdir()
    zipped.mkdir()
    _write_hyde(plain, ["1000BC", "1990AD"])
    _zip_hyde(zipped, ["1000BC", "1990AD"])
    a = landuse.bake_landuse(plain, tmp_path / "a", ["1000BC", "1990AD"])
    b = landuse.bake_landuse(zipped, tmp_path / "b", ["1000BC", "1990AD"])
    assert a == b
    for step in a["steps"]:
        assert (tmp_path / "a" / step["file"]).read_bytes() == (
            tmp_path / "b" / step["file"]
        ).read_bytes()
    # Nothing was unpacked next to the zips.
    assert sorted(p.suffix for p in zipped.iterdir()) == [".zip"] * 5


def test_the_land_area_can_sit_in_another_folder(tmp_path, monkeypatch):
    monkeypatch.setattr(landuse, "HYDE_CELLS_PER_DEG", 12)
    monkeypatch.setattr(landuse, "OUT_CELLS_PER_DEG", 4)
    years, general = tmp_path / "years", tmp_path / "general"
    years.mkdir()
    general.mkdir()
    _zip_hyde(years, ["1990AD"])
    (years / "general_files.zip").rename(general / "general_files.zip")
    with pytest.raises(HydeError, match="missing HYDE file maxln_cr.asc"):
        landuse.bake_landuse(years, tmp_path / "a", ["1990AD"])
    out = tmp_path / "out"
    args = ["--hyde", str(years), "--hyde", str(general), "--out", str(out), "--steps", "1990AD"]
    assert landuse.landuse_main(args) == 0
    assert (out / "l1990AD.tfgrid").is_file()


def test_tab_separated_lower_case_headers_parse():
    """HYDE's garea_cr.asc separates its header with tabs and writes ``nodata_value``."""
    text = "ncols\t2\nnrows\t1\nxllcorner\t-180\nyllcorner\t-90\ncellsize\t180\nnodata_value\t-9999\n1 -9999\n"
    header, data = landuse.parse_esri_ascii(text)
    assert header["ncols"] == 2 and data[0, 0] == 1.0 and np.isnan(data[0, 1])


def test_a_name_in_two_zips_is_an_error(tmp_path):
    _zip_hyde(tmp_path, ["0AD"])
    with zipfile.ZipFile(tmp_path / "extra.zip", "w") as z:
        z.writestr(landuse.HYDE_LAND_AREA, "x")
    with pytest.raises(HydeError, match="is in both"):
        landuse.HydeSource(tmp_path)


def test_skip_missing_bakes_only_the_complete_steps(tmp_path, monkeypatch, caplog):
    monkeypatch.setattr(landuse, "HYDE_CELLS_PER_DEG", 12)
    monkeypatch.setattr(landuse, "OUT_CELLS_PER_DEG", 4)
    hyde = tmp_path / "hyde"
    hyde.mkdir()
    _zip_hyde(hyde, ["1000BC", "1990AD"])
    with zipfile.ZipFile(hyde / "1500AD_lu.zip", "w") as z:  # its population zip never came
        z.writestr("cropland1500AD.asc", "x")
    steps = ["1000BC", "1500AD", "1990AD"]
    with pytest.raises(HydeError, match="missing HYDE file"):
        landuse.bake_landuse(hyde, tmp_path / "strict", steps)
    m = landuse.bake_landuse(hyde, tmp_path / "out", steps, skip_missing=True)
    assert [s["label"] for s in m["steps"]] == ["1000BC", "1990AD"]
    assert "skipping HYDE step 1500AD" in caplog.text
    assert not (tmp_path / "out" / "l1500AD.tfgrid").exists()
    with pytest.raises(HydeError, match="no HYDE step"):
        landuse.bake_landuse(hyde, tmp_path / "none", ["1500AD"], skip_missing=True)


def test_the_landuse_command_takes_steps_and_skip_missing(tmp_path, monkeypatch):
    monkeypatch.setattr(landuse, "HYDE_CELLS_PER_DEG", 12)
    monkeypatch.setattr(landuse, "OUT_CELLS_PER_DEG", 4)
    hyde = tmp_path / "hyde"
    hyde.mkdir()
    _zip_hyde(hyde, ["1990AD"])
    out = tmp_path / "out"
    args = ["--hyde", str(hyde), "--out", str(out), "--steps", "1900AD, 1990AD"]
    assert landuse.landuse_main(args) == 1
    assert landuse.landuse_main(args + ["--skip-missing"]) == 0
    manifest = json.loads((out / "manifest.json").read_text())
    assert [s["label"] for s in manifest["steps"]] == ["1990AD"]
    assert landuse.landuse_main(["--hyde", str(hyde), "--out", str(out), "--steps", "1900"]) == 1


# --- the arrival table -------------------------------------------------------------------------


def _outlines():
    return json.loads(OUTLINES.read_text())


def test_the_shipped_arrival_table_is_baked_from_the_outlines():
    assert SHIPPED.read_text() == landuse.dump_arrival(landuse.bake_arrival(_outlines()))


def test_the_arrival_table_validates_and_cites_every_age():
    table = json.loads(SHIPPED.read_text())
    landuse.validate_arrival(table)
    for m in table["landmasses"]:
        assert m["source"].strip() and m["age_years"] > 0
        for ring in m["polygons"]:
            assert len(ring) >= 3 and ring[0] != ring[-1], "open rings"


@pytest.mark.parametrize(
    ("lat", "lon", "want"),
    [
        (30.0, 31.2, "africa"),
        (27.33, 68.14, "eurasia"),
        (35.7, 139.7, "japan"),
        (-33.9, 151.2, "sahul"),
        (40.7, -74.0, "americas"),
        (-12.05, -77.04, "americas"),
        (64.1, -21.9, "iceland"),
        (-36.85, 174.76, "new-zealand"),
        (21.3, -157.9, "hawaii"),
        (-17.6, -149.4, "east-polynesia"),
        (-18.1, 178.4, "remote-oceania"),
        (-18.9, 47.5, "madagascar"),
        (71.2, -179.5, "arctic-eurasia"),
        (71.1, 25.8, "arctic-eurasia"),
        (71.3, -156.8, "arctic-alaska"),
        (69.1, -105.1, "arctic-canada"),
        (66.4, 112.3, "eurasia"),
        (64.5, -165.4, "americas"),
    ],
)
def test_places_fall_in_their_landmass(lat, lon, want):
    assert landuse.containing(json.loads(SHIPPED.read_text()), lat, lon) == [want]


def test_open_ocean_and_antarctica_are_in_no_landmass():
    table = json.loads(SHIPPED.read_text())
    for lat, lon in [(-45.0, -20.0), (0.0, -140.0), (-80.0, 0.0), (35.0, -40.0)]:
        assert landuse.containing(table, lat, lon) == []


def test_bad_tables_are_refused():
    good = _outlines()

    def bad(change):
        t = json.loads(json.dumps(good))
        change(t)
        with pytest.raises(ArrivalError):
            landuse.bake_arrival(t)

    bad(lambda t: t["landmasses"][1].update(id="africa"))
    bad(lambda t: t["landmasses"][0].update(source=""))
    bad(lambda t: t["landmasses"][0].update(age_years=0))
    bad(lambda t: t["landmasses"][0]["polygons"].append([[0, 0], [1, 1]]))
    # A box straddling Africa and Eurasia overlaps both.
    bad(lambda t: t["landmasses"][-1]["polygons"].append([[35, 25], [35, 40], [25, 40], [25, 25]]))
    # Wider than a hemisphere: a band all the way round the equator.
    bad(
        lambda t: t["landmasses"][-1]["polygons"].append(
            [[5, 0], [5, 120], [5, -120], [-5, -120], [-5, 120], [-5, 0]]
        )
    )


def test_densify_takes_the_short_way_across_the_antimeridian():
    ring = landuse.densify([(50.0, 170.0), (50.0, -170.0), (40.0, -170.0), (40.0, 170.0)])
    lons = [p[1] for p in ring]
    assert all(abs(lon) >= 169.99 for lon in lons), lons
    steps = [abs(a[1] - b[1]) for a, b in itertools.pairwise(ring)]
    assert max(min(d, 360.0 - d) for d in steps) <= 2.0 + 1e-9


# --- the KK09 clearing floor -------------------------------------------------------------------


def test_step_years_are_astronomical():
    assert landuse.step_year("0AD") == 0
    assert landuse.step_year("1000BC") == -999
    assert landuse.step_year("1300AD") == 1300
    with pytest.raises(ValueError):
        landuse.step_year("1300")


def _kk09_patch():
    """KK09 bytes on a 5′ patch of 6 × 6 cells: 52.5° to 52° N, 0° to 0.5° E, so 2 × 2 of the
    land-use grid's 0.25° cells; the north-west block is half unknown."""
    lat = 52.5 - (np.arange(6) + 0.5) / 12.0
    lon = (np.arange(6) + 0.5) / 12.0
    code = np.full((6, 6), 127, np.uint8)  # 0.5
    code[3:, 3:] = 254  # south-east: 1.0
    code[:3, :3] = 0  # north-west: 0, ...
    code[0, :] = 255  # ... with its top row unknown
    code[0:3, 0] = 255
    return code, lat, lon


def test_kk09_averages_its_known_fine_cells_into_quarter_degrees():
    code, lat, lon = _kk09_patch()
    q = landuse.kk09_to_quarter_degree(code, lat, lon)
    assert q.shape == (720, 1440)
    r, c = int((90 - 52.5) * 4), 180 * 4
    assert q[r, c] == 0.0  # the north-west block's known cells are all 0
    assert q[r, c + 1] == pytest.approx(127 / 254)
    assert q[r + 1, c] == pytest.approx(127 / 254)
    assert q[r + 1, c + 1] == 1.0
    assert np.isnan(q[r - 1, c]) and np.isnan(q[0, 0])
    assert np.count_nonzero(np.isfinite(q)) == 4


def _step(cells, gap=6):
    """A 1-row step grid holding ``cells`` of (density, crop, graze, built) bytes ``gap`` columns
    apart (beyond the split's reach of each other), unknown between them."""
    g = np.full((1, gap * len(cells), 4), 255, np.uint8)
    for i, cell in enumerate(cells):
        g[0, i * gap] = cell
    return g


def test_the_floor_raises_clearing_in_hydes_proportion_round_the_cell():
    grid = _step([(50, 30, 10, 0), (50, 0, 0, 4), (50, 200, 54, 0), (50, 20, 20, 0)])
    cleared = np.full(grid.shape[:2], np.nan)
    cleared[0, ::6] = [0.8, 0.5, 0.3, np.nan]
    out = landuse.floor_clearing(grid, cleared)
    # Clearing 40 → 203 (0.8 × 254): cropland keeps three quarters of it.
    assert out[0, 0].tolist() == [50, 30 + 122, 10 + 41, 0]
    # Nothing farmed: the 123 new bytes split evenly; built-up stays and counts.
    assert out[0, 6, 0] == 50 and out[0, 6, 3] == 4
    assert int(out[0, 6, 1]) + int(out[0, 6, 2]) == 127 - 4
    assert abs(int(out[0, 6, 1]) - int(out[0, 6, 2])) <= 1
    # Already more cleared than KK09: unchanged; KK09 unknown or HYDE unknown: unchanged.
    assert (out[0, 12:] == grid[0, 12:]).all()
    assert (out[0, 1:6] == 255).all()


def test_the_split_follows_the_land_round_the_cell():
    """By Pompeii HYDE grazes 39 parts to 1 of crops in one cell while its neighbours are mostly
    crops: the new clearing follows the neighbourhood."""
    grid = np.full((5, 5, 4), 255, np.uint8)
    grid[..., :] = (80, 120, 10, 0)
    grid[2, 2] = (100, 1, 39, 0)
    cleared = np.full((5, 5), np.nan)
    cleared[2, 2] = 0.9
    out = landuse.floor_clearing(grid, cleared)
    crop, graze = int(out[2, 2, 1]), int(out[2, 2, 2])
    assert crop + graze == round(0.9 * 254)
    assert crop > 3 * graze
    assert (np.delete(out.reshape(25, 4), 12, axis=0) == np.delete(grid.reshape(25, 4), 12, axis=0)).all()


def test_the_floor_never_lowers_and_applies_once():
    rng = np.random.default_rng(3)
    grid = rng.integers(0, 120, size=(40, 40, 4)).astype(np.uint8)
    grid[::7, ::5, 1] = 255
    cleared = rng.uniform(0, 1, size=(40, 40))
    cleared[::3, ::4] = np.nan
    once = landuse.floor_clearing(grid, cleared)
    twice = landuse.floor_clearing(once, cleared)
    assert (twice == once).all()
    shares = lambda g: g[..., 1:].astype(int).sum(axis=-1)
    known = (grid[..., 1:] != 255).all(axis=-1)
    assert (shares(once)[known] >= shares(grid)[known]).all()
    assert (once[..., 0] == grid[..., 0]).all() and (once[..., 3] == grid[..., 3]).all()
    want = np.round(np.nan_to_num(cleared) * 254)
    raised = known & np.isfinite(cleared) & (want > shares(grid))
    assert (shares(once)[raised] == want[raised]).all()


def _landuse_dir(root: Path, labels) -> Path:
    root.mkdir(parents=True)
    grid = np.full((720, 1440, 4), 255, np.uint8)
    grid[150:152, 720:722] = (40, 25, 25, 0)  # about 52.4° N, 0.1° E: clearing 50 of 254
    steps = []
    for label in labels:
        blob = formats.encode_tfgrid("latlon", grid)
        name = f"l{label}.tfgrid"
        (root / name).write_bytes(blob)
        steps.append({"label": label, "age_years": landuse.step_age_years(label), "file": name,
                      "sha256": "x", "bytes": len(blob)})
    manifest = {"version": 1, "cells_per_deg": 4, "density_scale": 40.0,
                "channels": ["density", "cropland", "grazing", "built"], "steps": steps}
    (root / "manifest.json").write_text(json.dumps(manifest, indent=1) + "\n")
    return root


def _kk09(years):
    code, lat, lon = _kk09_patch()
    return {"years": np.array(years), "lat": lat, "lon": lon,
            "land_use_high": np.stack([code] * len(years))}


def test_kk09_floors_only_the_steps_in_its_span(tmp_path):
    root = _landuse_dir(tmp_path / "landuse", ["2000BC", "1000BC", "1100AD", "1900AD"])
    before = {p.name: p.read_bytes() for p in root.glob("*.tfgrid")}
    manifest = landuse.apply_kk09(root, _kk09([-1000, 0, 1100, 1850]), "land_use_high")
    assert manifest["clearing_floor"]["steps"] == ["1000BC", "1100AD"]
    assert manifest["clearing_floor"]["scenario"] == "land_use_high"
    assert "PANGAEA.893758" in manifest["clearing_floor"]["source"]
    assert json.loads((root / "manifest.json").read_text()) == manifest
    for entry in manifest["steps"]:
        blob = (root / entry["file"]).read_bytes()
        changed = blob != before[entry["file"]]
        assert changed == (entry["label"] in ("1000BC", "1100AD")), entry["label"]
        if changed:
            assert entry["sha256"] == hashlib.sha256(blob).hexdigest()
            assert entry["bytes"] == len(blob)
    _, g = formats.read_tfgrid(root / "l1100AD.tfgrid")
    # The south-east KK09 block (fully used) sits on the farmed cell at row 151, column 721.
    assert g[151, 721].tolist() == [40, 127, 127, 0]
    # Where KK09 is 0.5 (127 bytes) the clearing rises from 50 to 127, half each.
    assert g[150, 721].tolist() == [40, 64, 63, 0] or g[150, 721].tolist() == [40, 63, 64, 0]
    # Where KK09 says 0 the cell keeps HYDE's 50.
    assert g[150, 720].tolist() == [40, 25, 25, 0]
    # Applying it again changes nothing.
    again = landuse.apply_kk09(root, _kk09([-1000, 0, 1100, 1850]), "land_use_high")
    assert again == manifest


def test_kk09_refuses_a_missing_scenario_or_year(tmp_path):
    root = _landuse_dir(tmp_path / "landuse", ["1100AD"])
    with pytest.raises(HydeError):
        landuse.apply_kk09(root, _kk09([1100]), "land_use_low")
    with pytest.raises(HydeError):
        landuse.apply_kk09(root, _kk09([1000, 1200]), "land_use_high")


def test_the_kk09_command_reads_the_extract(tmp_path):
    root = _landuse_dir(tmp_path / "landuse", ["1100AD"])
    npz = tmp_path / "kk09.npz"
    np.savez_compressed(npz, info=np.array("{}"), **_kk09([1100]))
    assert landuse.kk09_main(["--kk09", str(npz), "--scenario", "land_use_high",
                              "--landuse", str(root)]) == 0
    assert "clearing_floor" in json.loads((root / "manifest.json").read_text())
    assert landuse.kk09_main(["--kk09", str(npz), "--scenario", "nope",
                              "--landuse", str(root)]) == 1


def test_a_bridge_step_is_held_between_its_neighbours_cell_by_cell():
    older = np.zeros((2, 3, 4), np.uint8)
    younger = np.zeros((2, 3, 4), np.uint8)
    grid = np.zeros((2, 3, 4), np.uint8)
    older[..., 1:3] = 100
    younger[0, :, 1] = [50, 150, 50]
    younger[0, :, 2] = [150, 50, 50]
    younger[1, :, 1] = [50, 50, 255]
    younger[1, :, 2] = [50, 50, 50]
    grid[..., 0] = 7
    grid[..., 3] = 9
    grid[0, :, 1] = [30, 200, 80]
    grid[0, :, 2] = [200, 30, 80]
    grid[1, :, 1] = [120, 20, 200]
    grid[1, :, 2] = [255, 60, 70]
    held = landuse.clamp_between(grid, older, younger)
    assert held[0, :, 1].tolist() == [50, 150, 80]
    assert held[0, :, 2].tolist() == [150, 50, 80]
    # Above both, at the higher; an unknown value or bound keeps the step's own byte.
    assert held[1, :, 1].tolist() == [100, 50, 200]
    assert held[1, :, 2].tolist() == [255, 60, 70]
    assert (held[..., 0] == 7).all() and (held[..., 3] == 9).all()
    assert (landuse.clamp_between(held, older, younger) == held).all()


def test_kk09_floors_then_holds_the_bridge_steps(tmp_path):
    labels = ["1600AD", "1700AD", "1800AD", "1850AD", "1900AD"]
    root = _landuse_dir(tmp_path / "landuse", labels)
    kk09 = _kk09([1600, 1700, 1800, 1850])
    manifest = landuse.apply_kk09(root, kk09, "land_use_high")
    assert manifest["clearing_floor"]["steps"] == ["1600AD", "1700AD", "1800AD", "1850AD"]
    assert manifest["bridge"] == {
        "steps": ["1700AD", "1800AD", "1850AD"],
        "between": ["1600AD", "1900AD"],
        "channels": ["cropland", "grazing"],
    }
    grids = {label: formats.read_tfgrid(root / f"l{label}.tfgrid")[1] for label in labels}
    # Floored to KK09's full use like 1600, then held back to HYDE's 1900 share.
    assert grids["1600AD"][151, 721].tolist() == [40, 127, 127, 0]
    assert grids["1800AD"][151, 721].tolist() == [40, 127, 127, 0]
    lo = np.minimum(grids["1600AD"], grids["1900AD"])
    hi = np.maximum(grids["1600AD"], grids["1900AD"])
    for label in ("1700AD", "1800AD", "1850AD"):
        g = grids[label][..., 1:3]
        assert ((g >= lo[..., 1:3]) & (g <= hi[..., 1:3])).all(), label
    for entry in manifest["steps"][:4]:
        blob = (root / entry["file"]).read_bytes()
        assert entry["sha256"] == hashlib.sha256(blob).hexdigest()
    # Applying it again changes nothing: a held step is not floored twice.
    assert landuse.apply_kk09(root, kk09, "land_use_high") == manifest
    assert landuse.bridge_steps(root) == manifest


def test_bridging_needs_both_bounds(tmp_path):
    root = _landuse_dir(tmp_path / "landuse", ["1600AD", "1850AD"])
    with pytest.raises(HydeError):
        landuse.bridge_steps(root)
    plain = _landuse_dir(tmp_path / "plain", ["1600AD", "1900AD"])
    assert "bridge" not in landuse.bridge_steps(plain)
