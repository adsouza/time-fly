"""Stage selected directories from a pinned Time Fly Data commit."""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
from time import sleep

from fetch_osm_history import digest

REPO = "https://github.com/adsouza/time-fly-data.git"
# How long (s) to wait after each failed download before the next. A runner loses GitHub for a
# few seconds now and then, and one lost connection failed a whole check.
RETRY_DELAYS_S = (5, 15, 30)


@traced
def revision(source):
    value = (source / "revision.txt").read_text().strip()
    if not re.fullmatch("[0-9a-f]{40}", value):
        raise ValueError(f"Expected a full Git commit in {source}")
    return value


@traced
def load_pins(manifest, paths):
    pins = json.loads(manifest.read_bytes())
    if set(paths) != pins.keys():
        raise ValueError(f"Download pins in {manifest} do not match the indexes")
    return pins


@traced
def check(root, pins):
    for name, pin in pins.items():
        path = root / name
        if path.is_symlink() or not path.is_file():
            raise ValueError(f"Missing or invalid pack: {name}")
        if digest(path.read_bytes()) != pin:
            raise ValueError(f"Pack differs from its pin: {name}")


@traced
def write_pins(manifest, root, paths):
    entries = [f'  "{p}": {json.dumps(digest((root / p).read_bytes()))}' for p in paths]
    manifest.write_text("{\n" + ",\n".join(entries) + "\n}\n")


@traced
def remove_unpinned(root, pins):
    """Deletes the packs beside the pinned ones that no pin names, such as those of a newer bake."""
    kinds = {(Path(name).parent, Path(name).suffix) for name in pins}
    for folder, suffix in kinds:
        for path in (root / folder).glob(f"*{suffix}"):
            if path.relative_to(root).as_posix() not in pins:
                path.unlink()


def _download(root, commit, folders, targets):
    def git(*args):
        subprocess.run(["git", *args], cwd=root, check=True, timeout=300)

    git("init", "-q")
    git("remote", "add", "origin", REPO)
    git("fetch", "--no-tags", "--depth=1", "--filter=blob:none", "origin", commit)
    # Switching trees with sparse checkout batches the missing blobs. A path
    # checkout can issue a separate request per file. Never fetch screenshots.
    if folders is None:
        files = [Path("/") / prefix / name for prefix, (_, pins) in targets.items() for name in pins]
        git("sparse-checkout", "set", "--no-cone", *map(str, files))
    else:
        git("sparse-checkout", "set", "--cone", *folders)
    git("checkout", "-q", "--detach", commit)


@traced
def download(work, commit, folders, targets):
    """The data repository at `commit`, checked out in a new directory under `work`.

    A try that fails is made again after each of RETRY_DELAYS_S, from nothing: git can leave a
    lock or half a checkout behind."""
    for attempt, delay in enumerate((*RETRY_DELAYS_S, None)):
        root = work / str(attempt)
        root.mkdir()
        try:
            _download(root, commit, folders, targets)
            return root
        except (subprocess.CalledProcessError, subprocess.TimeoutExpired) as error:
            if delay is None:
                raise
            print(error, f"Trying Time Fly Data again in {delay} s", sep="\n", file=sys.stderr, flush=True)
            shutil.rmtree(root)
            sleep(delay)


def _differs(path, pin):
    return path.is_symlink() or not path.is_file() or digest(path.read_bytes()) != pin


@traced
def fetch(commit, folders, targets):
    """Each target maps a repository prefix to (local directory, verified pins).

    Only the files that are missing here or differ from their pins are downloaded: `folders`, the
    repository directories that hold them all, or just those files if `folders` is None or few of
    them are out of date."""
    pinned = sum(len(pins) for _, pins in targets.values())
    targets = {
        prefix: (local, {name: pin for name, pin in pins.items() if _differs(local / name, pin)})
        for prefix, (local, pins) in targets.items()
    }
    wanted = sum(len(pins) for _, pins in targets.values())
    if not wanted:
        return
    if wanted * 10 < pinned:
        folders = None
    with tempfile.TemporaryDirectory() as work:
        root = download(Path(work), commit, folders, targets)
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
