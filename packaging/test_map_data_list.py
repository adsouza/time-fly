"""The list that gives an installed game newer map data."""

import json
from pathlib import Path

import map_data_list
import pytest
from fetch_osm_history import digest

ROOT = Path(__file__).resolve().parents[1]
DAY = "28 December 2026"
TABLES = ("hydrology/sea.bin", "roads/modern/index.json", "golf/index.json")


def checkout(root, version):
    """A repository whose every file says `version`. The golf table is kept elsewhere."""
    data = root / "data"
    for folder in ("tables", *map_data_list.PACKS):
        (data / folder).mkdir(parents=True)
        (data / folder / "revision.txt").write_text(version[0] * 40 + "\n")
        (data / folder / "packs.json").write_text(json.dumps({"0.rds": digest(version.encode())}))
    (data / "tables/packs.json").write_text(
        json.dumps({"golf/index.json": digest(version.encode())})
    )
    (data / "fetched_tables.txt").write_text("# The tables\n" + "\n".join(TABLES) + "\n")
    for table in TABLES[:2]:
        (data / table).parent.mkdir(parents=True, exist_ok=True)
        (data / table).write_text(version)
    return root


def test_surveys_are_the_newer_ones_and_all_else_is_the_packages(tmp_path):
    package, newer = checkout(tmp_path / "p", "a package"), checkout(tmp_path / "n", "newer")
    made = map_data_list.build(package, newer, "c" * 40, DAY)
    old, new = digest(b"a package"), digest(b"newer")
    assert (made["commit"], made["date"]) == ("c" * 40, DAY)
    assert made["tables_revision"] == "n" * 40
    assert made["tables"] == {
        "hydrology/sea.bin": {**old, "data_repo": False},
        "roads/modern/index.json": {**new, "data_repo": False},
        "golf/index.json": {**new, "data_repo": True},
    }
    revisions = {folder: pin["revision"][0] for folder, pin in made["packs"].items()}
    assert revisions == dict.fromkeys(map_data_list.PACKS, "n")
    pins = (newer / "data/modern/packs.json").read_bytes()
    assert made["packs"]["modern"] == {"revision": "n" * 40, **digest(pins)}


def test_the_packages_own_tables_are_all_that_count(tmp_path):
    package, newer = checkout(tmp_path / "p", "a package"), checkout(tmp_path / "n", "newer")
    listed = newer / "data/fetched_tables.txt"
    listed.write_text(listed.read_text() + "roads/modern/new.bin\n")
    (newer / "data/roads/modern/new.bin").write_text("for newer code")
    assert set(map_data_list.build(package, newer, "c" * 40, DAY)["tables"]) == set(TABLES)
    listed.write_text("golf/index.json\nhydrology/sea.bin\n")
    with pytest.raises(ValueError, match="roads/modern/index.json"):
        map_data_list.build(package, newer, "c" * 40, DAY)


def test_only_other_data_is_written_with_what_there_is_to_try(tmp_path):
    package, newer = checkout(tmp_path / "p", "a package"), checkout(tmp_path / "n", "newer")
    (newer / "data/golf").mkdir()
    (newer / "data/golf/index.json").write_text("newer")
    (package / "data/golf").mkdir()
    packs = newer / "data/modern/packs.json"
    same = json.loads((package / "data/modern/packs.json").read_text())
    border = {"ohm-political/globe.opg": digest(b"a border")}
    packs.write_text(json.dumps({**same, "1.rds": digest(b"1"), **border}))
    out = tmp_path / "out"
    assert not map_data_list.write(package, package, out, "c" * 40, DAY)
    assert not out.exists()

    assert map_data_list.write(package, newer, out, "c" * 40, DAY)
    made = json.loads((out / "list.json").read_text())
    assert made == map_data_list.build(package, newer, "c" * 40, DAY)
    # One each in `historical` and `osm/history`, the one that `modern` adds, and a railway.
    assert (out / "changed-packs.txt").read_text().split() == ["0.rds", "0.rds", "1.rds", "railways/0.rds"]
    tables = {table: (package / "data" / table).read_text() for table in TABLES}
    assert tables == {TABLES[0]: "a package", TABLES[1]: "newer", TABLES[2]: "newer"}
    # The package's build refuses a table that is not the one pinned beside it.
    assert map_data_list.tables(package) == made["tables"]

    assert not map_data_list.write(package, newer, tmp_path / "again", "d" * 40, "29 December 2026", made)


def test_a_changed_table_can_move_into_or_out_of_the_data_repository(tmp_path):
    package, newer = checkout(tmp_path / "p", "a package"), checkout(tmp_path / "n", "newer")
    for root in (package, newer):
        (root / "data/golf").mkdir()
        (root / "data/golf/index.json").write_text("newer")
    pin = {"roads/modern/index.json": digest(b"newer")}
    (newer / "data/tables/packs.json").write_text(json.dumps(pin))
    assert map_data_list.write(package, newer, tmp_path / "out", "c" * 40, DAY)
    assert json.loads((package / "data/tables/packs.json").read_text()) == pin
    made = json.loads((tmp_path / "out/list.json").read_text())
    assert map_data_list.tables(package) == made["tables"]


def test_a_checkout_gives_itself_its_own_data():
    made = map_data_list.build(ROOT, ROOT, "c" * 40, DAY)
    listed = (ROOT / "data/fetched_tables.txt").read_text().splitlines()
    assert list(made["tables"]) == [line for line in listed if line and line[0] != "#"]
    for folder in map_data_list.PACKS:
        assert len(made["packs"][folder]["revision"]) == 40
    # The game reads at most 1 MB of it.
    assert len(json.dumps(made, indent=1)) < 100_000
