"""Name what the site's ready rivers are made from, so a build can take an earlier build's.

`ready_rivers` works every stop's rivers out in about nine minutes, and most changes to the game
leave them as they were. This prints one key for all that can change them; `pages.yml` keeps the
finished rivers under it and works them out again only when it is new.

The game's own generation digest changes with every landmark, plant and house, which the rivers'
pass never sees. The key takes instead:

- the core's modules that `hydrology` may read, directly or through each other, by the rules in
  `tools/dev/check-architecture.py`, which CI holds the sources to;
- the modules of the game and of `timefly_worldgen` that `ready_rivers` runs the pass with;
- each folder of `data/` that those sources compile in or fetch, with the pins of its files kept
  in Time Fly Data;
- the globe, tile and climate bakes, by their own cache keys;
- the crates' manifests, the lock file and the toolchain.

Files count as they are committed. What was counted goes to stderr, so a log tells why a key is new.
"""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import hashlib
import importlib.util
import json
from pathlib import Path
import re
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]
CORE = "crates/timefly_core/src"
EXAMPLES = (
    "crates/timefly_worldgen/examples/ready_rivers.rs",
    "crates/timefly_worldgen/examples/stop_passes",
)
BUILD = (
    "Cargo.lock", "rust-toolchain.toml", ".cargo",
    "crates/timefly_core/Cargo.toml", "crates/timefly_core/build.rs",
    "crates/timefly_worldgen/Cargo.toml",
    "packaging/rivers_key.py",
)
BAKES = ("globe", "tiles", "climate")
# A table compiled in (`include_str!("../../../../data/hydrology/gorges.json")`) or fetched
# (`packed_bytes!("hydrology/islands.bin")`), by its folder.
DATA = re.compile(
    r"\binclude_(?:bytes|str)!\s*\(\s*(?:concat!\s*\(\s*)?\"(?:\.\./)+data/(\w+)/"
    r"|\bpacked(?:_(?:bytes|text)!|::(?:bytes|text))\s*\(\s*\"(\w+)/"
)


def _architecture():
    path = ROOT / "tools/dev/check-architecture.py"
    spec = importlib.util.spec_from_file_location("check_architecture", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


@traced
def reached(contexts, start="hydrology"):
    """The core's modules that `start` may read, and itself."""
    seen, todo = set(), [start]
    while todo:
        module = todo.pop()
        if module not in seen:
            seen.add(module)
            todo.extend(contexts[module])
    return sorted(seen)


@traced
def module_files(folder, root=ROOT):
    """The files of a module at `folder`: `<folder>.rs` and what lies in it."""
    file, folder = root / f"{folder}.rs", root / folder
    return [p for p in [file, *sorted(folder.rglob("*.rs"))] if p.is_file()]


CRATE_ROOTS = {
    "timefly": (
        "timefly",
        "timefly_shell",
        "timefly_settlement_scene",
        "timefly_ui",
        "timefly_plants",
        "timefly_underwater",
        "timefly_transport",
        "timefly_landforms",
        "timefly_bench",
    ),
}


@traced
def named_modules(crate, sources):
    """The modules of `crate` (`crate::hydro::job`) that `sources` name, as paths in its `src`."""
    paths = {
        match.replace("::", "/")
        for source in sources
        for match in re.findall(rf"\b{crate}((?:::[a-z]\w*)+)", source.read_text())
    }
    roots = CRATE_ROOTS.get(crate, (crate,))
    found = set()
    for path in paths:
        # The last names may be a function's: the longest part that is a module's file.
        best = None
        for root in roots:
            base = path.strip("/").split("/")
            while base and not module_files(f"crates/{root}/src/{'/'.join(base)}"):
                base.pop()
            if base and (best is None or len(base) > len(best[0])):
                best = (base, root)
        if best is None:
            raise ValueError(f"no module of {crate} for {path}")
        base, root = best
        found.add(f"crates/{root}/src/{'/'.join(base)}")
    return sorted(found)


@traced
def data_folders(sources):
    """The folders of `data/` that `sources` compile in or fetch."""
    return sorted({a or b for text in sources for a, b in DATA.findall(text)})


@traced
def cargo_manifest_config(path=ROOT / "Cargo.toml"):
    """Hash only the root Cargo.toml settings that affect `timefly_worldgen --release`."""
    doc = tomllib.loads(path.read_text())
    selected = {}
    ws = doc.get("workspace", {})
    ws_selected = {k: ws[k] for k in ("resolver", "dependencies") if k in ws}
    if ws_selected:
        selected["workspace"] = ws_selected
    if doc.get("patch"):
        selected["patch"] = doc["patch"]
    all_profiles = doc.get("profile", {})
    profiles = {}
    todo = ["release"]
    while todo:
        name = todo.pop()
        if name in profiles or name not in all_profiles:
            continue
        prof = all_profiles[name]
        profiles[name] = prof
        parent = prof.get("inherits")
        if isinstance(parent, str):
            todo.append(parent)
    if profiles:
        selected["profile"] = profiles
    digest = hashlib.sha256(json.dumps(selected, sort_keys=True).encode()).hexdigest()
    return f"Cargo.toml:release {digest}"


@traced
def sources():
    """The paths, from the repository root, that the rivers are made from."""
    architecture = _architecture()
    modules = [f"{CORE}/{name}" for name in reached(architecture.CONTEXTS)]
    examples = [p for e in EXAMPLES for p in module_files(e.removesuffix(".rs"))]
    worldgen = named_modules("timefly_worldgen", examples)
    modules += worldgen
    files = [p for module in modules for p in module_files(module)]
    folders = data_folders([architecture.production(p) for p in files])
    names = [p.relative_to(ROOT).as_posix() for p in files]
    return [*EXAMPLES, *names, *BUILD, *(f"data/{f}" for f in folders)]


@traced
def committed(paths):
    """Each committed file at `paths` but the notes, with the hash Git knows it by."""
    out = subprocess.run(["git", "ls-files", "-s", "--", *paths], cwd=ROOT, check=True,
                         capture_output=True, text=True).stdout.splitlines()
    for path in paths:
        if not any(line.split("\t")[1] == path or line.split("\t")[1].startswith(f"{path}/")
                   for line in out):
            raise FileNotFoundError(f"{path} is not committed")
    return [line for line in out if not line.endswith(".md")]


@traced
def pins(paths):
    """The pins of the tables kept in Time Fly Data that belong at `paths`."""
    tables = json.loads((ROOT / "data/tables/packs.json").read_bytes())
    return [f"data/{name} {pin['sha256']}" for name, pin in sorted(tables.items())
            if any(f"data/{name}".startswith(f"{path}/") for path in paths)]


@traced
def bakes():
    script = ROOT / "tools/bake/timefly_bake/cache_key.py"
    return [subprocess.run([sys.executable, "-I", script, name], check=True, text=True,
                           stdout=subprocess.PIPE, stderr=subprocess.DEVNULL).stdout.strip()
            for name in BAKES]


@traced
def inputs():
    paths = sources()
    return [*committed(paths), cargo_manifest_config(), *pins(paths), *bakes()]


@traced
def key(lines):
    return hashlib.sha256("\n".join(lines).encode()).hexdigest()[:32]


if __name__ == "__main__":
    counted = inputs()
    print("\n".join(counted), file=sys.stderr)
    print(key(counted))
