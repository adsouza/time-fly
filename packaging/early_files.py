"""Write into the site's page which of the world's files the globe opens with.

Usage: early_files.py SITE

The game learns of them one after the other: the engine has to start before it asks for the globe's
tables, the globe's manifest names its plates, and those come before the first pictures. So the page
asks for them all while the engine is still on its way, and they are here when the game asks. They
are `data/globe_tables.txt`'s tables, under the addresses that `table_url` gives them
(crates/timefly_shell/src/tables.rs), and what `data.rs` loads before the globe shows. One too many
or too few costs time and nothing else, and tools/dev/check-pages-startup.py fails at one that the
game doesn't ask for.
"""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import hashlib
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
MARK = '"__TIMEFLY_EARLY__"'
GLOBE = "assets/data/globe/"


@traced
def table_urls(data):
    lines = (data / "globe_tables.txt").read_text(encoding="utf-8").splitlines()
    for path in lines:
        if path and not path.startswith("#"):
            digest = hashlib.sha256((data / path).read_bytes()).hexdigest()
            yield f"assets/tables/{path}.z?v={digest[:16]}"


@traced
def globe_urls(manifest):
    """The manifest, what it names besides pictures, and the newest picture of each kind."""
    yield f"{GLOBE}manifest.json"
    yield from (GLOBE + manifest[name] for name in ("footprints", "rotations"))
    first = {}
    for frame in manifest["frames"]:
        first.setdefault(frame["source"], GLOBE + frame["file"])
    yield from first.values()


@traced
def main(site, data=ROOT / "data"):
    manifest = json.loads((site / GLOBE / "manifest.json").read_text(encoding="utf-8"))
    urls = [*globe_urls(manifest), *table_urls(data)]
    if missing := [url for url in urls if not (site / url.split("?")[0]).is_file()]:
        sys.exit(f"early_files.py: not in the site: {', '.join(missing)}")
    page = site / "index.html"
    text = page.read_text(encoding="utf-8")
    if text.count(MARK) != 1:
        sys.exit(f"early_files.py: {page} needs {MARK} once")
    page.write_text(text.replace(MARK, json.dumps(urls)), encoding="utf-8")
    size = sum((site / url.split("?")[0]).stat().st_size for url in urls)
    print(f"{len(urls)} early files, {size / 1e6:.1f} MB")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
