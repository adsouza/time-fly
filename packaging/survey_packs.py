"""Stage selected directories from a pinned Time Fly Data commit."""

import json
from pathlib import Path
import re
import subprocess
import tempfile

from fetch_osm_history import digest

REPO = "https://github.com/adsouza/time-fly-data.git"


def revision(source):
    value = (source / "revision.txt").read_text().strip()
    if not re.fullmatch("[0-9a-f]{40}", value):
        raise ValueError(f"Expected a full Git commit in {source}")
    return value


def load_pins(manifest, paths):
    pins = json.loads(manifest.read_bytes())
    if set(paths) != pins.keys():
        raise ValueError(f"Download pins in {manifest} do not match the indexes")
    return pins


def check(root, pins):
    for name, pin in pins.items():
        path = root / name
        if path.is_symlink() or not path.is_file():
            raise ValueError(f"Missing or invalid pack: {name}")
        if digest(path.read_bytes()) != pin:
            raise ValueError(f"Pack differs from its pin: {name}")


def write_pins(manifest, root, paths):
    entries = [f'  "{p}": {json.dumps(digest((root / p).read_bytes()))}' for p in paths]
    manifest.write_text("{\n" + ",\n".join(entries) + "\n}\n")


def fetch(commit, folders, targets):
    """Each target maps a repository prefix to (local directory, verified pins)."""
    with tempfile.TemporaryDirectory() as work:
        root = Path(work)

        def git(*args):
            subprocess.run(["git", *args], cwd=root, check=True, timeout=300)

        git("init", "-q")
        git("remote", "add", "origin", REPO)
        git("fetch", "--no-tags", "--depth=1", "--filter=blob:none", "origin", commit)
        # Switching trees with sparse checkout batches the missing blobs. A path
        # checkout can issue a separate request per file. Never fetch screenshots.
        git("sparse-checkout", "set", "--cone", *folders)
        git("checkout", "-q", "--detach", commit)
        # Reject an incomplete download before replacing any installed files.
        for prefix, (_, pins) in targets.items():
            check(root / prefix, pins)
        for prefix, (local, pins) in targets.items():
            for name in pins:
                path = local / name
                path.parent.mkdir(parents=True, exist_ok=True)
                # The system temporary directory can be on another volume.
                with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as tmp:
                    tmp.write((root / prefix / name).read_bytes())
                Path(tmp.name).replace(path)
                path.chmod(0o644)
