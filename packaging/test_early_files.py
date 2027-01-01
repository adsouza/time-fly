"""The page asks early for the files that the globe opens with."""

import json
from pathlib import Path
import re
import sys

import pytest

sys.path.insert(0, str(Path(__file__).parent))
import early_files  # noqa: E402


@pytest.fixture
def site(tmp_path):
    """A site with a globe of three pictures and one early table, and its data folder."""
    site, data = tmp_path / "site", tmp_path / "data"
    frames = [
        {"file": "frames/new.tfgrid", "source": "ice6g"},
        {"file": "frames/old.tfgrid", "source": "ice6g"},
        {"file": "frames/deep.tfgrid", "source": "paleodem"},
    ]
    manifest = {"footprints": "p.tfplates", "rotations": "r.tfrot", "frames": frames}
    globe = site / "assets/data/globe"
    (globe / "frames").mkdir(parents=True)
    (globe / "manifest.json").write_text(json.dumps(manifest))
    for name in ("p.tfplates", "r.tfrot", *(frame["file"] for frame in frames)):
        (globe / name).write_bytes(b"x")
    (site / "assets/tables/falls").mkdir(parents=True)
    (site / "assets/tables/falls/a.bin.z").write_bytes(b"z")
    (site / "index.html").write_text('const early = "__TIMEFLY_EARLY__";')
    (data / "falls").mkdir(parents=True)
    (data / "falls/a.bin").write_bytes(b"abc")
    (data / "globe_tables.txt").write_text("# Ours.\nfalls/a.bin\n")
    return site, data


def test_the_page_names_the_globes_files(site):
    site, data = site
    early_files.main(site, data)
    urls = json.loads(re.search(r"= (.*);", (site / "index.html").read_text())[1])
    assert urls == [
        "assets/data/globe/manifest.json",
        "assets/data/globe/p.tfplates",
        "assets/data/globe/r.tfrot",
        "assets/data/globe/frames/new.tfgrid",
        "assets/data/globe/frames/deep.tfgrid",
        # The first 16 digits of the SHA-256 of "abc", as `table_url` has them.
        "assets/tables/falls/a.bin.z?v=ba7816bf8f01cfea",
    ]


def test_a_file_that_the_site_lacks_fails(site):
    site, data = site
    (site / "assets/tables/falls/a.bin.z").unlink()
    with pytest.raises(SystemExit, match="a.bin.z"):
        early_files.main(site, data)
