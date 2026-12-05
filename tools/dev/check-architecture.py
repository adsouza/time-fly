"""Fast source-level guardrails for Time Fly's dependency and write boundaries.

Check conventional Rust paths in production modules. Cargo enforces the crate
graph. This check catches direct imports, not every possible alias or macro.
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
    "geo": set(),
    "deep_time": set(),
    "surface": set(),
    "geodynamics": {"geo"},
    "spatial": {"geo", "worldgen"},
    "flight": {"geo", "worldgen"},
    "hydrology": {"geo", "deep_time", "surface", "worldgen"},
    "landuse": {"geo", "deep_time", "worldgen"},
    "maritime": {"geo", "deep_time", "hydrology", "worldgen"},
    "settlement": {"geo", "deep_time", "hydrology", "landuse", "maritime", "spatial", "worldgen"},
    "vegetation": {"geo", "deep_time", "hydrology", "landuse", "settlement", "spatial", "worldgen"},
    "worldgen": {"geo", "deep_time", "geodynamics", "hydrology", "landuse", "surface", "vegetation"},
}
# These are the existing shared worldgen APIs consulted by each feature.
WORLD_APIS = {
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
    source = re.split(r"#\[cfg\(test\)\]\s*mod tests\s*\{", source, maxsplit=1)[0]
    return re.sub(r"//[^\n]*", "", source)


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
            source = production(path)
            denied = ()
            if crate == core_root and module in CONTEXTS:
                denied = sorted(CONTEXTS.keys() - CONTEXTS[module] - {module})
                if module in WORLD_APIS:
                    for api in re.findall(r"\bcrate::worldgen::(\w+)", source):
                        if api not in WORLD_APIS[module]:
                            yield f"{relative} cannot import worldgen::{api}"
            if crate == app_root and module in ("application", "resume"):
                denied = ("ui",)
            if crate == app_root and module in ("asset_retry", "grid_load", "work", "storage"):
                denied = ("ui", "region", "hydro", "landuse", "application")
            for target in denied:
                if re.search(rf"\b(?:crate|super)::(?:\{{[^;}}]*?\b)?{target}\b", source):
                    yield f"{relative} cannot import {target}"
            if crate == app_root:
                for state, allowed in WRITERS.items():
                    if relative.as_posix() in allowed:
                        continue
                    if re.search(rf"\b(?:ResMut|(?:get_)?resource_mut::)\s*<\s*(?:'\w+,\s*)?(?:\w+::)*{state}\s*>", source):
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
        expected = {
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
