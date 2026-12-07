"""Fast source-level guardrails for Time Fly's dependency and write boundaries.

Check conventional Rust paths in production modules. Cargo enforces the crate
graph. This check catches common aliases and grouped imports without resolving Rust scopes or macros.
"""
from graphlib import TopologicalSorter, CycleError
import json
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2] / "crates"
CORE = ROOT / "timefly_core"
APP = ROOT / "timefly"
# Allowed production edges between contexts. Shared grid and sampling types
# live under worldgen and are checked separately from feature dependencies.
CONTEXTS = {
    "aviation": {"geo", "worldgen", "deep_time"},
    "culture": {"geo", "deep_time", "worldgen"},
    "geo": set(),
    "deep_time": set(),
    "surface": set(),
    "geodynamics": {"geo"},
    "spatial": {"geo", "worldgen"},
    "flight": {"geo", "worldgen"},
    "hydrology": {"geo", "deep_time", "surface", "worldgen"},
    "landuse": {"culture", "geo", "deep_time", "worldgen"},
    "maritime": {"geo", "deep_time", "hydrology", "spatial", "worldgen"},
    "ranges": {"deep_time"},
    "settlement": {"culture", "geo", "deep_time", "hydrology", "landuse", "maritime", "ranges", "spatial", "worldgen"},
    "vegetation": {"geo", "deep_time", "hydrology", "landuse", "ranges", "settlement", "spatial", "worldgen"},
    "worldgen": {"geo", "deep_time", "geodynamics", "hydrology", "landuse", "surface", "vegetation"},
}
# These are the existing shared worldgen APIs consulted by each feature.
WORLD_APIS = {
    "aviation": {"grid"},
    "culture": {"volcano"},
    "spatial": {"frame", "grid", "noise"},
    "flight": {"REGION_SIZE_M", "frame"},
    "hydrology": {"biome", "coarse", "frame", "generate", "tiles", "testkit"},
    "landuse": {"noise"},
    "maritime": {"frame", "generate"},
    "settlement": {"biome", "frame", "grid", "noise"},
    "vegetation": {"biome", "coarse", "frame", "grid", "noise"},
}

WRITERS = {
    "FlyPlacements": {"application/placement.rs"},
    "GlobeTime": {"time.rs"},
    "FlyState": {"application/placement.rs", "fly_camera/mod.rs"},
    "GlobeFlightState": {"application/placement.rs", "globe_flight.rs"},
}


def production(path):
    # Test modules may construct arbitrary fixtures, including cross-context examples.
    source = path.read_text()
    # Skip inline test modules without hiding production code that follows them.
    for match in reversed(list(re.finditer(r"#\[cfg\(test\)\]\s*mod tests\s*\{", source))):
        depth = 1
        for end in range(match.end(), len(source)):
            depth += (source[end] == "{") - (source[end] == "}")
            if depth == 0:
                source = source[:match.start()] + source[end + 1:]
                break
    return re.sub(r"//[^\n]*", "", source)


def imports(tree, prefix=""):
    """Flatten a Rust use tree, keeping the imported name and any explicit alias."""
    depth = start = 0
    for i, char in enumerate(tree + ","):
        if char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
        elif char == "," and depth == 0:
            item = tree[start:i].strip()
            start = i + 1
            if not item:
                continue
            if "{" in item:
                head, children = item.split("{", 1)
                yield from imports(children[:-1], prefix + head)
            else:
                path, _, alias = item.partition(" as ")
                full = (prefix + path).removesuffix("::self")
                yield full, alias or full.split("::")[-1]


def normalized(source):
    """Expose common use/type aliases to the path checks below."""
    source = re.sub(r"\s*::\s*", "::", source)
    bindings = {}
    paths = []
    for tree in re.findall(r"\buse\s+([\w\s:,*{}]+);", source):
        for path, name in imports(" ".join(tree.split())):
            paths.append(path)
            if name not in ("_", "*") and name != path:
                bindings[name] = path
    bindings.update(re.findall(r"\btype\s+(\w+)\s*=\s*([\w:]+)\s*;", source))

    def resolve(match):
        name = match.group()
        seen = set()
        while name in bindings and name not in seen:
            seen.add(name)
            name = bindings[name].split("::")[-1]
        return name

    # Expand only path heads. Qualified leaves already identify the resource.
    return re.sub(r"(?<!:)\b\w+\b", resolve, source + "\n" + "\n".join(paths))


def writes(source, state):
    ty = rf"(?:\w+::)*{state}\b"
    generic = r"\b(?:ResMut|(?:get_)?resource_mut::|remove_resource::|(?:try_)?resource_scope::|insert_resource::)\s*<\s*(?:'\w+,\s*)?"
    return (re.search(generic + ty + r"\s*[,>]", source)
            or re.search(r"\binsert_resource\s*\(\s*" + ty, source))


def violations(core_root=CORE, app_root=APP):
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"],
        cwd=CORE,
    ))
    flow = next(p for p in metadata["packages"] if p["name"] == "timefly_flow")
    for dep in flow["dependencies"]:
        if dep["kind"] != "dev" and dep["name"] != "serde":
            yield f"flow decisions cannot depend on {dep['name']}"
    core = next(p for p in metadata["packages"] if p["name"] == "timefly_core")
    for dep in core["dependencies"]:
        if dep["kind"] == "dev":
            continue
        package = dep["name"]
        if package in ("timefly", "timefly_flow", "bevy") or (
            package.startswith("bevy_") and package != "bevy_math"
        ):
            yield f"core cannot depend on {package}"
    try:
        tuple(TopologicalSorter({
            owner: allowed - {"worldgen"} for owner, allowed in CONTEXTS.items()
        }).static_order())
    except CycleError as error:
        yield f"cyclic context rules: {error.args[1]}"
    for crate in (core_root, app_root):
        for path in sorted((crate / "src").rglob("*.rs")):
            relative = path.relative_to(crate / "src")
            if "tests" in relative.parts or path.stem == "tests":
                continue
            module = relative.parts[0].removesuffix(".rs")
            source = normalized(production(path))
            denied = ()
            if crate == core_root and module in CONTEXTS:
                denied = sorted(CONTEXTS.keys() - CONTEXTS[module] - {module})
                if module in WORLD_APIS:
                    for api in sorted(set(re.findall(r"\bworldgen::(\w+|\*)", source))):
                        if api not in WORLD_APIS[module]:
                            yield f"{relative} cannot import worldgen::{api}"
            if crate == app_root and module in ("application", "resume"):
                denied = ("ui",)
            if crate == app_root and module in ("asset_retry", "grid_load", "work", "storage"):
                denied = ("ui", "region", "hydro", "landuse", "application")
            for target in denied:
                if re.search(rf"\b(?:crate|super)::{target}\b", source):
                    yield f"{relative} cannot import {target}"
            if crate == app_root:
                for state, allowed in WRITERS.items():
                    if relative.as_posix() in allowed:
                        continue
                    if writes(source, state):
                        yield f"{relative} must use the application writer for {state}"


def check_negative_examples():
    """Exercise the scanner against tiny fixtures, independent of the real source tree."""
    from tempfile import TemporaryDirectory
    with TemporaryDirectory() as temp:
        core, app = Path(temp) / "core", Path(temp) / "app"
        for root in (core, app):
            (root / "src").mkdir(parents=True)
        (core / "src/hydrology.rs").write_text("use crate::settlement::Tier;")
        (core / "src/flight.rs").write_text("use crate::worldgen::generate::RegionPrep;")
        (app / "src/application.rs").write_text("use crate::ui::position;")
        (app / "src/other.rs").write_text(
            "fn step(time: ResMut<GlobeTime>) { world.resource_mut::<FlyState>(); }"
        )
        (core / "src/culture.rs").write_text(
            "use crate::{geo::GeoDir, worldgen::{volcano, generate::RegionPrep}, settlement::Tier};"
        )
        (core / "src/spatial.rs").write_text("use crate::worldgen as wg; use wg::generate;")
        (app / "src/alias.rs").write_text(
            "use crate::fly_camera::{FlyState as Pilot}; type Alias = Pilot; "
            "use bevy::prelude::ResMut as Write; fn step(state: Write<Alias>) {}"
        )
        (app / "src/direct.rs").write_text(
            "#[cfg(test)] mod tests { fn test() { world.resource_mut::<FlyState>(); } } "
            "world.insert_resource(GlobeTime::default()); world.remove_resource::<FlyPlacements>();"
        )
        (app / "src/scope.rs").write_text(
            "world.resource_scope::<crate::globe_flight::GlobeFlightState, _>(update);"
        )
        (app / "src/read.rs").write_text("fn step(state: Res<FlyState>) {}")
        expected = {
            "culture.rs cannot import settlement",
            "culture.rs cannot import worldgen::generate",
            "spatial.rs cannot import worldgen::generate",
            "scope.rs must use the application writer for GlobeFlightState",
            "alias.rs must use the application writer for FlyState",
            "direct.rs must use the application writer for GlobeTime",
            "direct.rs must use the application writer for FlyPlacements",
            "hydrology.rs cannot import settlement",
            "flight.rs cannot import worldgen::generate",
            "application.rs cannot import ui",
            "other.rs must use the application writer for GlobeTime",
            "other.rs must use the application writer for FlyState",
        }
        actual = set(violations(core, app))
        if actual != expected:
            sys.exit(f"Architecture check fixture mismatch: {actual ^ expected}")


if __name__ == "__main__":
    errors = list(violations())
    if errors:
        sys.exit("\n".join(errors))
    check_negative_examples()
    print("Time Fly dependency and write boundaries checked")
