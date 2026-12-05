"""Fast source-level guardrails for Time Fly's dependency and write boundaries.

Check conventional Rust paths in production modules. Cargo enforces the crate
graph. This check catches direct imports, not every possible alias or macro.
"""
import json
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2] / "crates"
CORE = ROOT / "timefly_core"
APP = ROOT / "timefly"
FORBIDDEN = {
    "spatial": ("vegetation", "settlement", "maritime"),
    "maritime": ("settlement", "vegetation"),
    "settlement": ("vegetation",),
    "deep_time": ("settlement", "maritime", "vegetation"),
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


def violations():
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
    for crate in (CORE, APP):
        for path in sorted((crate / "src").rglob("*.rs")):
            relative = path.relative_to(crate / "src")
            if "tests" in relative.parts or path.stem == "tests":
                continue
            module = relative.parts[0].removesuffix(".rs")
            source = production(path)
            denied = FORBIDDEN.get(module, ()) if crate == CORE else ()
            if crate == APP and module in ("application", "resume"):
                denied = ("ui",)
            if crate == APP and module in ("asset_retry", "grid_load", "work", "storage"):
                denied = ("ui", "region", "hydro", "landuse", "application")
            for target in denied:
                if re.search(rf"\b(?:crate|super)::(?:\{{[^;}}]*?\b)?{target}\b", source):
                    yield f"{relative} cannot import {target}"
            if crate == APP:
                for state, allowed in WRITERS.items():
                    if relative.as_posix() in allowed:
                        continue
                    if re.search(rf"\bResMut\s*<\s*(?:'\w+,\s*)?(?:\w+::)*{state}\s*>", source):
                        yield f"{relative} must use the application writer for {state}"


if __name__ == "__main__":
    errors = list(violations())
    if errors:
        sys.exit("\n".join(errors))
    print("Time Fly dependency and write boundaries checked")
