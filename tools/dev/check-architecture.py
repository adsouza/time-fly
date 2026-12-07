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
# Allowed production edges between the core's top-level modules. Every module is listed, and
# the rules must stay acyclic. `region` is the shared kernel of a region world (frame, grid,
# coarse field, tiles, noise, biome); only `worldgen`, region generation, may put the feature
# contexts together, and nothing imports `worldgen`.
SHARED = {"geo", "cube", "deep_time"}
CONTEXTS = {
    "geo": set(),
    "cube": {"geo"},
    "deep_time": set(),
    "sha256": set(),
    "render_scale": set(),
    "surface": set(),
    "geodynamics": {"geo", "cube"},
    "formats": {"geodynamics"},
    "globe": {"cube", "formats", "geo", "geodynamics", "surface"},
    "region": SHARED | {"formats", "geodynamics", "globe", "surface"},
    "aviation": SHARED | {"region"},
    "culture": SHARED | {"globe", "region"},
    "flight": SHARED | {"globe", "region"},
    "hydrology": SHARED | {"formats", "region", "surface"},
    "terrain": SHARED | {"hydrology", "region"},
    "spatial": SHARED | {"region", "terrain"},
    "landuse": SHARED | {"culture", "formats", "region"},
    "maritime": SHARED | {"hydrology", "region", "spatial", "terrain"},
    "ranges": {"deep_time"},
    "settlement": SHARED | {"culture", "hydrology", "landuse", "maritime", "ranges", "region", "spatial",
                            "terrain"},
    "vegetation": SHARED | {"hydrology", "landuse", "ranges", "region", "settlement", "spatial", "terrain"},
    "worldgen": SHARED | {"formats", "geodynamics", "globe", "hydrology", "landuse", "region",
                          "surface", "terrain", "vegetation"},
}
# Core files allowed a deterministic memo (interior mutability over pure results, ARCHITECTURE.md
# "Deterministic memos"). Anything else in the core holds no locks, cells or leaked statics.
MEMOS = {
    "hydrology/mod.rs": "EraMemo and InletCache: an era's lazily filled answers",
    "region/coarse/modern.rs": "SupportCache: support nodes, pure functions of their index",
    "settlement/styles.rs": "style per site cell, capped at 4,096",
    "settlement/coverage.rs": "kit family per site cell, capped at 4,096",
    "worldgen/generate/fine.rs": "the era's fine heights, kept in its EraMemo",
}
IMPURE = re.compile(r"\b(?:Mutex|RwLock|RefCell|Cell<|thread_local!|Box::leak|static\s+mut|Atomic[A-Z]\w*)")

WRITERS = {
    "FlyPlacements": {"application/placement.rs"},
    "GlobeTime": {"time.rs"},
    "FlyState": {"application/placement.rs", "fly_camera/mod.rs"},
    "GlobeFlightState": {"application/placement.rs", "globe_flight.rs"},
}


# Message types that are not domain events, so the aspect does not log them (spec §20).
QUIET_MESSAGES = {
    # A per-frame GPU timing sample: the render-scale ladder's input, not an event.
    "GpuFrameMeasured",
    # The HUD's request for a bug shot: the shot logs where it writes its file.
    "ShotRequested",
}
# Modules that write files themselves: the storage seam, diagnostics (which records its own
# failures) and the headless tools, which report on stdout.
FILE_WRITERS = ("storage.rs", "diagnostics/", "bench/", "hydro_check.rs", "ridged_bake.rs")
FILE_WRITE = re.compile(
    r"\b(?:std::)?fs::(?:write|create_dir_all|rename|remove_file|File::create(?:_new)?|OpenOptions)\b"
)


def enclosing_fn_is_instrumented(source, offset):
    """Whether the fn whose body holds `offset` carries an `#[instrument]` attribute."""
    fns = list(re.finditer(r"\bfn\s+\w+", source[:offset]))
    if not fns:
        return False
    start = fns[-1].start()
    # The attributes directly above the fn: the lines before it that are attributes,
    # visibility or qualifiers.
    head = source[:start]
    attrs = re.search(r"((?:\s*#\[[^\]]*(?:\[[^\]]*\][^\]]*)*\])*)\s*(?:pub(?:\([\w:]+\))?\s+)?(?:async\s+)?$", head)
    return bool(attrs and "instrument" in attrs.group(1))


def aspect_violations(app_root):
    """Spec §20 in the shell: loaders and file writes are instrumented at their seam, and
    every domain event is registered through `DiagnosticsAppExt`, which registers its logger."""
    sources = {}
    for path in sorted((app_root / "src").rglob("*.rs")):
        relative = path.relative_to(app_root / "src")
        if "tests" in relative.parts or path.stem == "tests":
            continue
        sources[relative] = production(path)
    everything = "\n".join(sources.values())
    for relative, source in sources.items():
        for loader in re.finditer(r"impl\s+AssetLoader\s+for\s+(\w+)", source):
            body = source[loader.end():]
            load = re.search(r"\bfn\s+load\b", body)
            if not load:
                continue
            offset = loader.end() + load.end()
            if enclosing_fn_is_instrumented(source, offset):
                continue
            # Or the load delegates to an instrumented function in the same file.
            block = body[load.end():load.end() + 1500]
            callees = set(re.findall(r"\b(\w+)\s*\(", block))
            if not any(
                re.search(rf"#\[(?:tracing::)?instrument[^\n]*\]\s*(?:pub(?:\([\w:]+\))?\s+)?(?:async\s+)?fn\s+{name}\b", source)
                for name in callees
            ):
                yield f"{relative}: {loader.group(1)}::load needs #[instrument] (spec §20)"
        if not relative.as_posix().startswith(FILE_WRITERS):
            for write in FILE_WRITE.finditer(source):
                if not enclosing_fn_is_instrumented(source, write.start()):
                    yield f"{relative}: {write.group()} outside storage needs an #[instrument]ed fn"
        for message in re.finditer(r"#\[derive\([^)]*\bMessage\b[^)]*\)\]\s*(?:#\[[^\]]*\]\s*)*pub(?:\([\w:]+\))?\s+(?:struct|enum)\s+(\w+)", source):
            name = message.group(1)
            if name in QUIET_MESSAGES:
                continue
            registered = re.search(
                rf"add_(?:leveled_)?domain_event::<\s*(?:\w+::)*{name}\s*>|add_structured_domain_event\(\s*(?:\w+::)*{name}::",
                everything,
            )
            if not registered:
                yield f"{relative}: domain event {name} must be registered through DiagnosticsAppExt"


def production(path):
    # Test modules may construct arbitrary fixtures, including cross-context examples.
    source = path.read_text()
    # Skip inline test modules without hiding production code that follows them.
    for match in reversed(list(re.finditer(
        r"#\[cfg\(test\)\]\s*(?:pub(?:\([\w:]+\))?\s+)?mod\s+\w+\s*\{", source
    ))):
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
        tuple(TopologicalSorter(CONTEXTS).static_order())
    except CycleError as error:
        yield f"cyclic context rules: {error.args[1]}"
    modules = {p.stem if p.is_file() else p.name for p in (core_root / "src").iterdir()} - {"lib"}
    for module in sorted(modules - CONTEXTS.keys()):
        yield f"core module {module} needs a CONTEXTS entry"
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
            if crate == core_root and relative.as_posix() not in MEMOS:
                for found in sorted(set(IMPURE.findall(source))):
                    yield f"{relative} holds mutable state ({found}); pure core code keeps none"
            if crate == app_root and module in ("application", "resume", "region"):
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
    if app_root.exists():
        yield from aspect_violations(app_root)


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
        (core / "src/aviation.rs").write_text(
            "static CACHE: Mutex<Vec<u8>> = Mutex::new(Vec::new()); "
            "#[cfg(test)] pub(crate) mod tests { static T: Mutex<u8> = Mutex::new(0); }"
        )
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
        (app / "src/region.rs").write_text("use crate::ui::TEXT_COLOR;")
        (app / "src/loader.rs").write_text(
            "impl AssetLoader for Bare { async fn load(&self) -> R { parse(b) } }"
        )
        (app / "src/traced.rs").write_text(
            "impl AssetLoader for Traced { #[instrument(err)] async fn load(&self) -> R { x } }"
        )
        (app / "src/write.rs").write_text(
            "fn save() { std::fs::write(p, b); } "
            "#[tracing::instrument(err)] fn kept() { std::fs::write(p, b); }"
        )
        (app / "src/event.rs").write_text(
            "#[derive(Message, Debug)] pub struct Lost; "
            "#[derive(Message, Debug)] pub struct Logged; "
            "fn build(app: &mut App) { app.add_domain_event::<Logged>(); }"
        )
        expected = {
            "culture.rs cannot import settlement",
            "culture.rs cannot import worldgen",
            "spatial.rs cannot import worldgen",
            "aviation.rs holds mutable state (Mutex); pure core code keeps none",
            "scope.rs must use the application writer for GlobeFlightState",
            "alias.rs must use the application writer for FlyState",
            "direct.rs must use the application writer for GlobeTime",
            "direct.rs must use the application writer for FlyPlacements",
            "hydrology.rs cannot import settlement",
            "flight.rs cannot import worldgen",
            "application.rs cannot import ui",
            "other.rs must use the application writer for GlobeTime",
            "other.rs must use the application writer for FlyState",
            "region.rs cannot import ui",
            "loader.rs: Bare::load needs #[instrument] (spec §20)",
            "write.rs: std::fs::write outside storage needs an #[instrument]ed fn",
            "event.rs: domain event Lost must be registered through DiagnosticsAppExt",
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
