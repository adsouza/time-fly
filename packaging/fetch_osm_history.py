"""Stage pinned OSM surveys for full offline builds from a single GitHub archive."""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tarfile
import tempfile

SOURCE = Path(__file__).resolve().parents[1] / "data/osm/history"
PINS = SOURCE / "packs.json"


@traced
def paths():
    for layer, extension in (("buildings", "ohb"), ("roads", "rds")):
        index = json.loads((SOURCE / layer / "index.json").read_bytes())
        for i in range(len(index)):
            yield f"osm-{layer}/{i}.{extension}"


@traced
def digest(data):
    return {"bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}


@traced
def load_pins():
    pins = json.loads(PINS.read_bytes())
    if set(paths()) != pins.keys():
        raise ValueError("OSM download pins do not match the pack indexes")
    return pins


@traced
def check(assets):
    for name, pin in load_pins().items():
        if digest((assets / name).read_bytes()) != pin:
            raise ValueError(f"OSM pack differs from its pin: {name}")


@traced
def fetch(assets):
    pins = load_pins()
    revision = (SOURCE / "revision.txt").read_text().strip()
    if not re.fullmatch("[0-9a-f]{40}", revision):
        raise ValueError("Expected a full Git commit for the OSM data")
    url = f"https://codeload.github.com/adsouza/time-fly-data/tar.gz/{revision}"
    with tempfile.TemporaryDirectory() as work:
        archive = Path(work) / "packs.tar.gz"
        subprocess.run(
            # Without --retry-all-errors, curl gives up at once on a dropped connection.
            ["curl", "-fsSL", "--retry", "3", "--retry-delay", "5", "--retry-all-errors",
             "--connect-timeout", "30", "--max-time", "300", "-o", archive, url],
            check=True,
        )
        # Only unpack known regular files. Check each before replacing a local pack.
        with tarfile.open(archive, "r|gz") as tar:
            for member in tar:
                name = member.name.removeprefix(f"time-fly-data-{revision}/")
                if not member.isfile() or name not in pins:
                    continue
                pin = pins.pop(name)
                if member.size != pin["bytes"]:
                    raise ValueError(f"Unexpected length for {name}")
                data = tar.extractfile(member).read()
                if digest(data) != pin:
                    raise ValueError(f"Unexpected digest for {name}")
                path = assets / name
                path.parent.mkdir(parents=True, exist_ok=True)
                with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as tmp:
                    tmp.write(data)
                Path(tmp.name).replace(path)
                path.chmod(0o644)
    if pins:
        raise ValueError(f"Missing {len(pins)} OSM packs")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("assets", type=Path)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--check", action="store_true")
    modes.add_argument("--write-pins", action="store_true")
    args = parser.parse_args()
    if args.write_pins:
        entries = [f'  "{p}": {json.dumps(digest((args.assets / p).read_bytes()))}' for p in paths()]
        PINS.write_text("{\n" + ",\n".join(entries) + "\n}\n")
    elif args.check:
        check(args.assets)
    else:
        fetch(args.assets)
