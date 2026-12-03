"""Cache keys for baked outputs that hash only what the bake reads.

CI keyed the region tiles on ``tools/bake/**``, so any baker change (a new land-use reader, say)
threw away the tiles and spent about nine minutes baking identical ones again. A key from here
hashes instead:

* the ``timefly_bake`` modules the bake's entry module imports, directly or through each other,
  found by reading their source (every ``import`` statement counts, including those inside
  functions, so a lazy import cannot hide a dependency);
* ``pyproject.toml`` and ``uv.lock``, since library versions can change the output;
* the ``data/sources.json`` entries of the raw files the bake reads (their URL, size and SHA-256),
  not the whole manifest.

Run from anywhere with the system Python (standard library only, Python 3.10 or later, no
package imports) and print the key::

    python3 -I tools/bake/timefly_bake/cache_key.py tiles

It also lists what it hashed on stderr, so a CI log shows why a key changed.
"""

from __future__ import annotations

import argparse
import ast
import hashlib
import json
import sys
from pathlib import Path

PACKAGE = "timefly_bake"
_PACKAGE_DIR = Path(__file__).resolve().parent
_REPO = _PACKAGE_DIR.parents[2]

# name: (key prefix, entry module, raw paths in data/sources.json). The raw paths must match the
# entry module's own constants (tests/test_cache_key.py checks).
PRESETS = {
    "tiles": (
        "baked-tiles",
        "tile_bake",
        (
            "etopo/ETOPO_2022_v1_60s_N90W180_surface.nc",
            "koppen/koppen_geiger_tif.zip",
        ),
    ),
}


def _imports(path: Path, package_dir: Path) -> set[str]:
    """The sibling modules ``path`` imports, by module name (``tiles`` for ``timefly_bake.tiles``)."""
    found = set()
    for node in ast.walk(ast.parse(path.read_text(encoding="utf-8"), str(path))):
        if isinstance(node, ast.Import):
            for alias in node.names:
                parts = alias.name.split(".")
                if parts[0] == PACKAGE and len(parts) > 1:
                    found.add(parts[1])
        elif isinstance(node, ast.ImportFrom):
            if node.level == 0:
                parts = (node.module or "").split(".")
                if parts[0] != PACKAGE:
                    continue
                parts = parts[1:]
            elif node.level == 1:
                parts = node.module.split(".") if node.module else []
            else:
                raise ValueError(f"{path}: relative import beyond {PACKAGE} is not supported")
            if parts:
                found.add(parts[0])
            else:  # from timefly_bake import a, b: modules or names from __init__
                found.update(a.name for a in node.names)
    return {m for m in found if (package_dir / f"{m}.py").is_file()}


def closure(module: str, package_dir: Path = _PACKAGE_DIR) -> list[str]:
    """Sorted names of ``module``, ``__init__`` and every sibling module they import, transitively."""
    if not (package_dir / f"{module}.py").is_file():
        raise FileNotFoundError(f"no module {module} in {package_dir}")
    seen: set[str] = set()
    todo = ["__init__", module] if (package_dir / "__init__.py").is_file() else [module]
    while todo:
        name = todo.pop()
        if name in seen:
            continue
        seen.add(name)
        todo.extend(_imports(package_dir / f"{name}.py", package_dir) - seen)
    return sorted(seen)


def _sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def digest(
    module: str,
    raw_paths: tuple[str, ...],
    package_dir: Path = _PACKAGE_DIR,
    sources: Path | None = None,
    extra: tuple[Path, ...] | None = None,
) -> tuple[str, list[str]]:
    """``(hex digest, lines naming each hashed input)`` for a bake whose entry is ``module``."""
    sources = _REPO / "data" / "sources.json" if sources is None else sources
    if extra is None:
        extra = (package_dir.parent / "pyproject.toml", package_dir.parent / "uv.lock")
    lines = [
        f"{PACKAGE}/{name}.py {_sha256(package_dir / f'{name}.py')}"
        for name in closure(module, package_dir)
    ]
    lines += [f"{p.name} {_sha256(p)}" for p in extra]
    entries = {e["path"]: e for e in json.loads(sources.read_text(encoding="utf-8"))["files"]}
    for raw in raw_paths:
        if raw not in entries:
            raise KeyError(f"{raw} is not in {sources}")
        lines.append(f"sources.json[{raw}] {json.dumps(entries[raw], sort_keys=True)}")
    return hashlib.sha256("\n".join(lines).encode()).hexdigest(), lines


def main(argv=None) -> int:
    p = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    p.add_argument("preset", choices=sorted(PRESETS))
    args = p.parse_args(argv)
    prefix, module, raw_paths = PRESETS[args.preset]
    hexdigest, lines = digest(module, raw_paths)
    for line in lines:
        print(line, file=sys.stderr)
    print(f"{prefix}-{hexdigest}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
