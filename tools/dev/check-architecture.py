"""Fast source-level guardrails for Time Fly's dependency and write boundaries.

Check conventional Rust paths in production modules. Cargo enforces the crate
graph. This check catches common aliases and grouped imports without resolving Rust scopes or macros.
"""
import ast
from concurrent.futures import ProcessPoolExecutor
from graphlib import TopologicalSorter, CycleError
import json
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2] / "crates"
CORE = ROOT / "timefly_core"
FLOW = ROOT / "timefly_flow"
APP = ROOT / "timefly"
SHELL = ROOT / "timefly_shell"
SETTLEMENT_SCENE = ROOT / "timefly_settlement_scene"
UI = ROOT / "timefly_ui"
PLANTS = ROOT / "timefly_plants"
UNDERWATER = ROOT / "timefly_underwater"
# What carries people about, and the moving parts of the land: plugins on the shell that nothing but
# the game imports.
TRANSPORT = ROOT / "timefly_transport"
LANDFORMS = ROOT / "timefly_landforms"
BENCH = ROOT / "timefly_bench"
SHELL_CRATES = (SHELL, SETTLEMENT_SCENE, UI, PLANTS, UNDERWATER, TRANSPORT, LANDFORMS, BENCH, APP)
SHELL_CRATE_NAMES = tuple(p.name for p in SHELL_CRATES)
SHELL_PREFIX_RE = "|".join(("crate", "super", *SHELL_CRATE_NAMES))
SHELL_IMPORT_RE = re.compile(rf"\b(?:{'|'.join(('crate', *SHELL_CRATE_NAMES))})::(\w+)")
SHELL_FORBIDDEN_DEPS = (
    "timefly",
    "timefly_ui",
    "timefly_plants",
    "timefly_underwater",
    "timefly_transport",
    "timefly_landforms",
    "timefly_settlement_scene",
    "timefly_bench",
    "timefly_wildlife",
    "timefly_ships",
    "timefly_underwater_models",
    "timefly_plant_models",
)
# Shared procedural mesh primitives: pure, no ECS, no domain dependencies.
GEOM = ROOT / "timefly_geom"
GEOM_DEPS = ("bevy_asset", "bevy_color", "bevy_math", "bevy_mesh")
# The game's people as meshes: looks by place and year, bodies, poses, swimsuits. The shell's `people`
# draws them; the crate itself never touches the ECS.
PEOPLE = ROOT / "timefly_people"
PEOPLE_DEPS = ("timefly_core", "timefly_geom", "bevy_asset", "bevy_color", "bevy_math", "bevy_mesh")
# Bevy PBR and UI material structs and their MaterialPlugin registrations: no timefly_* domain
# dependencies, so MaterialPlugin<M> monomorphizations compile and cache outside the shell.
MATERIALS = ROOT / "timefly_materials"
MATERIALS_DEPS = (
    "bevy_app", "bevy_asset", "bevy_color", "bevy_derive", "bevy_ecs", "bevy_extract",
    "bevy_image", "bevy_log", "bevy_material", "bevy_math", "bevy_mesh", "bevy_pbr",
    "bevy_reflect", "bevy_render", "bevy_shader", "bevy_ui_render", "bevy_utils", "bytemuck",
    "tracing",
)
# The landmark models: pure generators from the core's typed stages to meshes and colliders. The
# shell's `landmarks` module spawns them; the crate itself never touches the ECS.
LANDMARKS = ROOT / "timefly_landmarks"
LANDMARKS_KIT = ROOT / "timefly_landmarks_kit"
LANDMARK_WORLD_CRATES = (
    "timefly_landmarks_castles",
    "timefly_landmarks_mines",
    "timefly_landmarks_sacred",
    "timefly_landmarks_frangistan",
    "timefly_landmarks_west_asia",
    "timefly_landmarks_central_asia",
    "timefly_landmarks_africa",
    "timefly_landmarks_south_asia",
    "timefly_landmarks_east_asia",
    "timefly_landmarks_southeast_asia",
    "timefly_landmarks_americas",
    "timefly_landmarks_art",
    "timefly_landmarks_engineering",
    "timefly_landmarks_civic",
)
LANDMARK_DEPS = ("timefly_core", "timefly_geom", "timefly_people", "bevy_math", "bevy_mesh", "bevy_asset", "bevy_color", "serde", "serde_json")
LANDMARK_ALL_DEPS = LANDMARK_DEPS + ("timefly_landmarks_kit",) + LANDMARK_WORLD_CRATES
LANDMARK_WORLD_DEPS = LANDMARK_DEPS + ("timefly_landmarks_kit",)
LANDMARK_MEMOS = {
    "surveyed_ground.rs": "thread-local memo of surveyed landmark seating heights",
}
# Pure railway geometry, tile decoding, bridge/approach fitting, urban beds, cuts, cable paths,
# and train motion math. The shell's `railways` module spawns meshes and runs traffic.
RAILWAYS = ROOT / "timefly_railways"
RAILWAYS_DEPS = ("timefly_core", "timefly_wording", "timefly_geom", "timefly_people", "bevy_asset", "bevy_math", "bevy_mesh", "bevy_transform", "ruzstd")
# The animal models and the shrub-tile survey: pure builders and decisions from the core's fauna.
# The shell's `wildlife` module spawns, animates and sounds them; the crate never touches the ECS.
WILDLIFE = ROOT / "timefly_wildlife"
WILDLIFE_DEPS = ("timefly_core", "timefly_geom", "bevy_math", "bevy_mesh", "bevy_color", "bevy_transform")
# The settlements apart from the ECS: the building kits (form meshes, kit materials and
# finishes, kit texture texels) and a tile's layout (placement, survey packs, roads, frontages,
# suburbs, industry, playgrounds). The shell's `settlement` module streams, loads and draws them;
# the crate never touches the ECS.
SETTLEMENT = ROOT / "timefly_settlement"
SETTLEMENT_DEPS = (
    "timefly_core", "timefly_wording", "timefly_texgen", "timefly_geom", "timefly_people", "bevy_math", "bevy_mesh", "bevy_asset",
    "bevy_transform", "serde", "serde_json", "postcard", "ruzstd",
)
SETTLEMENT_MEMOS = {
    "roads/grades.rs": "deterministic memo of fitted road grades",
    "tile_types.rs": "cached placement lookup tables",
}
# The insides of homes: rooms, furniture and the holes their open windows leave in a building's
# mesh. The settlement scene's `homes` module spawns them; the crate never touches the ECS.
HOMES = ROOT / "timefly_homes"
HOMES_DEPS = (
    "timefly_core", "timefly_wording", "timefly_settlement", "timefly_texgen", "timefly_geom", "timefly_people", "bevy_math", "bevy_mesh", "bevy_asset",
)
# The boats' models, and those under the water: pure builders from the core's tables. The game's
# `ships` module and `timefly_underwater` spawn and move them; the crates never touch the ECS.
SHIPS = ROOT / "timefly_ships"
SHIPS_DEPS = (
    "timefly_core", "timefly_geom", "timefly_people", "timefly_settlement", "timefly_texgen",
    "bevy_asset", "bevy_color", "bevy_math", "bevy_mesh", "bevy_transform",
)
SHIPS_MEMOS = {
    "ice.rs": "deterministic memo of the floes in a region's cells, dropped with its chart",
}
UNDERWATER_MODELS = ROOT / "timefly_underwater_models"
UNDERWATER_MODELS_DEPS = (
    "timefly_core", "timefly_geom", "timefly_wildlife",
    "bevy_asset", "bevy_color", "bevy_math", "bevy_mesh", "bevy_transform",
)
# The plants' models, the plant shader's steps in Rust, and the beaches' small things. `timefly_plants`
# places and draws them; the crate never touches the ECS.
PLANT_MODELS = ROOT / "timefly_plant_models"
PLANT_MODELS_DEPS = (
    "timefly_core", "timefly_geom", "timefly_people",
    "bevy_asset", "bevy_color", "bevy_math", "bevy_mesh",
)
# Procedural texture texels shared by the shell and the feature crates: plain numbers, no Bevy.
TEXGEN = ROOT / "timefly_texgen"
TEXGEN_DEPS = ()
# The game's music and the sampler that plays it: notes and recordings in, sound out. The shell's
# `audio::music` loads the recordings and runs it on the audio thread.
SCORE = ROOT / "timefly_score"
WORKER = ROOT / "timefly_worker"
SCORE_DEPS = ("midly", "serde", "serde_json")
# The words that towns show: shop names, street signs, book covers, newspapers and ads. The core
# keeps the rule for the language that a place's signs are in; nothing in the core reads a word.
WORDING = ROOT / "timefly_wording"
WORDING_DEPS = ("timefly_core", "serde")
# Region generation: the one place that puts the core's contexts together into a region's grid.
# Pure, like the core (no state but its memos, no logs); it reads the core and nothing reads it
# but the shell and the worker.
WORLDGEN = ROOT / "timefly_worldgen"
WORLDGEN_DEPS = (
    "timefly_core", "bevy_math", "ruzstd", "futures-lite", "half", "tracing", "serde", "serde_json",
)
# Files in the worldgen crate allowed a deterministic memo, as MEMOS for the core.
WORLDGEN_MEMOS = {
    "generate/fine.rs": "the era's fine heights, kept in its EraMemo",
}
ECS = re.compile(
    r"\b(?:Commands|Res|ResMut|Query|Local|Single|Assets)\s*<|\bCommands\b"
    r"|#\[derive\([^)]*\b(?:Component|Resource)\b"
)
# Allowed production edges between the core's top-level modules. Every module is listed, and
# the rules must stay acyclic. `region` is the shared kernel of a region world (frame, grid,
# coarse field, tiles, noise, biome); only region generation, the `timefly_worldgen` crate
# (WORLDGEN), may put the feature contexts together, and nothing in the core imports it.
SHARED = {"geo", "deep_time"}
CONTEXTS = {
    "geo": set(),
    "cell_map": set(),
    "cube": {"geo"},
    "deep_time": set(),
    "sha256": set(),
    "ease": set(),
    "hash": set(),
    "lookup": set(),
    "work": set(),
    "packed": {"sha256"},
    "render_scale": set(),
    "table_read": set(),
    "surface": set(),
    "geodynamics": {"geo", "cube"},
    "formats": {"geodynamics"},
    "globe": {"cube", "formats", "geo", "geodynamics", "surface"},
    "region": SHARED | {"ease", "cube", "formats", "geodynamics", "globe", "packed", "surface", "table_read"},
    "falls": SHARED | {"packed", "region", "table_read"},
    "city_ground": {"falls", "packed", "region", "table_read"},
    "aviation": SHARED | {"packed", "region"},
    "landmarks": SHARED | {"hash", "packed", "region", "table_read"},
    "works": SHARED | {"aviation", "cell_map", "hydrology", "landmarks", "lookup", "packed", "region", "transport"},
    "culture": SHARED | {"falls", "globe", "hydrology", "landmarks", "packed", "region"},
    "flight": SHARED | {"ease", "globe", "region", "voxel", "water"},
    "heavens": SHARED,
    "hydrology": SHARED | {"cube", "formats", "lookup", "packed", "region", "surface", "table_read", "work"},
    "terrain": {"geo", "ease", "hydrology", "region"},
    "transport": SHARED | {"ease", "cell_map", "packed", "region", "sha256"},
    "spatial": {"cube", "geo", "region", "terrain"},
    "landuse": SHARED | {"culture", "formats", "packed", "ranges", "region", "table_read"},
    "discoveries": SHARED | {"aviation", "falls", "fauna", "landmarks", "maritime", "region", "settlement", "transport", "voxel"},
    "fauna": SHARED | {"ease", "hash", "ranges", "region", "table_read", "terrain", "vegetation", "water"},
    "shore_walk": {"region", "terrain"},
    # Water monitors live round a park's lakes (`landmarks::pools`).
    "maritime": SHARED | {"ease", "hash", "hydrology", "landmarks", "packed", "region", "shore_walk", "spatial", "table_read", "terrain", "work"},
    "ranges": {"deep_time", "table_read"},
    "settlement": SHARED | {"cell_map", "culture", "hydrology", "landmarks", "landuse", "lookup", "maritime", "packed", "ranges", "region", "spatial", "table_read", "terrain", "work", "works"},
    "vegetation": SHARED | {"ease", "cube", "hydrology", "landuse", "maritime", "packed", "ranges", "region", "settlement", "spatial",
                            "terrain", "voxel", "water"},
    # What those who swim meet: depth, kind, light, the bed. Not the rivers' courses (`hydrology`).
    "water": {"ease", "region"},
    "voxel": SHARED | {"hydrology", "region", "settlement", "spatial", "terrain"},
}
# What each core context owns, for the bounded-context table in spec §19. The table between the
# spec's `contexts` markers is generated from this and CONTEXTS (`--context-table` prints it,
# `--write-context-table` rewrites it), and the check fails when the two drift.
OWNS = {
    "geo": "geographic and render frames",
    "cube": "the cube-map convention",
    "cell_map": "fast hash maps keyed by grid cells and other whole numbers",
    "deep_time": "game age (`YearsBp`), slider scale, snapshots, reference year, labels",
    "sha256": "naming a bake revision",
    "lookup": "the limit on what one lookup may examine",
    "work": "cooperative checkpoints for budgeted computation",
    "packed": "the large data tables: verified and published together before play",
    "table_read": "reading a shipped table: its fields, its packed rows and why it was refused",
    "render_scale": "the region view's dynamic render scale controller",
    "surface": "the timeline of frames, the bridge, sea level, frame selection",
    "geodynamics": "plates, rotations, footprints, crust positions, the resolver",
    "formats": "readers for the bake's binary formats",
    "globe": "globe sampling: rotations, endpoints, the visible surface",
    "region": "the shared kernel of a region world: frame, grid, coarse field, tiles, noise, biome",
    "falls": "the great waterfalls: surveyed ground, rivers and falling water, by date",
    "city_ground": "the surveyed ground of hilly cities",
    "aviation": "dated landing areas and movement windows",
    "landmarks": "large human-made features, their dated stages, footprints and typed model params",
    "works": "the ground built works take in a region: airport strips, landmarks and rail track",
    "culture": "the chronology, the regions it captions and the captions' wording",
    "flight": "altitudes, cloud density, the chase camera, fly speed, the landing mark, position and compass",
    "heavens": "the polar nights: where they fall, the auroras' ovals, the stars and constellations of a date",
    "hydrology": "the continental water pass: routing, rivers, lakes",
    "terrain": "region terrain geometry, detail relief and the drawn ground",
    "transport": "dated railways, streetcars, cable railways and ropeways: when each runs, its rolling stock",
    "spatial": "the shared settlement and plant lattice",
    "shore_walk": "the walk of an animal down the bank into the water and back",
    "landuse": "population, cropland, grazing and built-up shares; arrival; field crops",
    "discoveries": "what there is to find, when it counts as seen, the record of sightings and its tally",
    "fauna": "which land animal turns up at a place and date",
    "maritime": "watercraft, their routes, sea life and sea ice",
    "ranges": "hand-kept geographic ranges from `data/ecology`",
    "settlement": "where people lived at an age and what they built",
    "vegetation": "what grows where and when, cultivated plants included",
    "water": "what those who swim meet: depth and room, the kind of water, sight and daylight in it, the bed",
    "ease": "smooth steps from 0 to 1",
    "hash": "the hashes that place and vary things",
    "voxel": "the voxel tier's rock features: where they stand, their shapes and meshes",
}
# Core files allowed a deterministic memo (interior mutability over pure results, ARCHITECTURE.md
# "Deterministic memos"). Anything else in the core holds no locks, cells or leaked statics.
MEMOS = {
    "hydrology/mod.rs": "EraMemo and InletCache: an era's lazily filled answers",
    "hydrology/course_lines.rs": "running past courses' lines per era set, the last 2",
    "region/coarse/modern.rs": "SupportCache: support nodes, pure functions of their index",
    "settlement/styles.rs": "style per site cell, capped at 4,096",
    "settlement/coverage.rs": "kit family per site cell, capped at 4,096",
    "settlement/city/footprint.rs": "city footprints per region (spec, inner and apron ground revisions), the last 4",
    "settlement/city/walls.rs": "city walls per region (the footprints' key), the last 4",
}
IMPURE = re.compile(r"\b(?:Mutex|RwLock|RefCell|Cell<|thread_local!|Box::leak|static\s+mut|Atomic[A-Z]\w*)")
# Effects are forbidden even inside an approved memo. Duration arithmetic,
# in-memory codecs and explicitly seeded random generators remain available.
EFFECT = re.compile(
    r"\b(?:std::(?:fs|env|net|process|thread)\b|(?:Instant|SystemTime)::now\b"
    r"|(?:rand::(?:rng|thread_rng|random|random_range)|getrandom::fill|fastrand::\w+)\b"
    r"|(?:e?print(?:ln)?|dbg)!)"
)
# Spec §20: the functional core carries `#[instrument]` only on coarse entry points and never
# emits log statements inside function bodies.
CORE_LOG = re.compile(r"\b(?:(?:tracing|log|bevy::log)::)?(?:trace|debug|info|warn|error)!")

# Shared shell state and the files allowed to write it (spec §19, "time writes and HUD reads").
# Anything else that writes one goes through its owner's writer `SystemParam` or a command
# message. Where two files are listed, each writes a part the other never touches, or the comment
# says why they may share it. A resource only one file writes needs no entry; a second writer does
# (review 5 §5).
WRITERS = {
    "FlyPlacements": {"application/placement.rs"},
    "GlobeTime": {"time.rs"},
    "FlyState": {"application/placement.rs", "fly_camera/mod.rs", "fly_camera/swim.rs"},
    # The dive under the water and back, stepped before the fly's own step.
    "DiveState": {"fly_camera/swim.rs"},
    "BedHere": {"underwater/bed.rs"},
    # The years the slider and the keys may pick in the water the nymph is in.
    "OpenYears": {"navigation/water_years.rs"},
    # The sea ice as drawn, which the dive keeps clear of.
    "IceFloes": {"boulders/ice.rs"},
    "Canals": {"region/canals.rs"},
    "GlobeFlightState": {"application/placement.rs", "globe_flight.rs"},
    # Navigation owns its state; the slider sends `TimeSelectionRequested`.
    "Navigation": {"navigation/mod.rs"},
    "NavigationNotices": {"navigation/mod.rs"},
    # The keys step the throttles; navigation and the fly use `ThrottleControl`.
    "Throttles": {"flight_input/mod.rs"},
    # Only the Minecraft controls' grab system grabs and frees the mouse.
    "MouseGrab": {"flight_input/mod.rs"},
    # The region's chase camera recentres the origin on the eye; the terrain resets it to the
    # region's centre when it builds a new region.
    "RenderOrigin": {"fly_camera/chase.rs", "terrain/mod.rs"},
    # Each world writes the fly's pose and altitude while it shows the fly: the region's chase
    # camera, or the globe flight. While a dive's hourglass shows, the cloud moves the pose they
    # wrote onto a circle round it.
    "FlyPose": {"cloud/circle.rs", "fly_camera/chase.rs", "globe_flight.rs"},
    # Over the faucet the cloud also says whether the fly is a nymph.
    "FlyGuise": {"cloud/circle.rs"},
    "FlyAltitude": {"fly_camera/chase.rs", "globe_flight.rs"},
    # The read models the HUD reads.
    "FlyPlace": {"application/position.rs"},
    "FlyMotion": {"application/position.rs"},
    "MeasuredSpeeds": {"ui/measured_speed.rs"},
    # Present-day terrain tiles: written through `region::tiles::{TileCacheWriter, preload_into_world}`.
    "TileCache": {"region/tiles.rs"},
    # The globe's clipmap names the tiles it can show; the region loader's stream loads them.
    "GlobeTileWants": {"globe/clip.rs"},
    # Region state moves only through the region job's outcomes.
    "NextState<RegionState>": {"region/job.rs"},
    # The region job installs/removes the active region; terrain frees its river texels after upload.
    "ActiveRegion": {"region/job.rs", "terrain/mod.rs"},
    "PendingRegion": {"region/job.rs"},
    # Diagnostics context receives status snapshots from the session, data, globe and time systems.
    "DiagnosticsContext": {"data.rs", "diagnostics/mod.rs", "globe/mod.rs", "globe_flight.rs", "time.rs"},
    # Shared loader caches owned by the region and hydro jobs (and hydro's climate/cache cleanup).
    "FrameCache": {"hydro/job.rs", "region/early.rs", "region/job.rs"},
    "HydroCache": {"hydro/job.rs", "hydro/mod.rs"},
    "ClimateGridCache": {"hydro/climate.rs", "hydro/job.rs"},
    # Each world updates throttle bounds while it flies the creature.
    "ThrottleLimits": {"fly_camera/mod.rs", "fly_camera/swim.rs", "globe_flight.rs"},
    # Headless replay and simulation traces.
    "ReplayTrace": {"session/snapshot.rs", "region/job.rs"},
    "SimulationTrace": {"fly_camera/mod.rs", "globe_flight.rs", "navigation/mod.rs"},
    # Presentation scene & spatial obstacle stores.
    "TerrainScene": {"terrain/mod.rs"},
    "Assets<TerrainMaterial>": {"terrain/mod.rs", "terrain/overlays.rs", "warmup.rs"},
    "TerrainRailCuts": {"railways.rs"},
    # The landmarks say which of them the fly is at; `spotting` reads it.
    "AtLandmarks": {"landmarks/mod.rs"},
    # Counted from the `Sighted` messages alone.
    "Discoveries": {"discoveries.rs"},
    "TallyOpen": {"ui/tally.rs"},
    "TerrainMappedFeatures": {"settlement/mapped_roofs.rs"},
    "SettlementTiles": {"settlement/pools.rs", "settlement/tiles.rs"},
    "LandmarkObstacles": {"landmarks/mod.rs", "landmarks/wall_scene.rs"},
    # The cameras: each world's camera system aims its own; navigation hands the look from one
    # world to the other on a dive or climb; a bug shot's repro restores the captured ones; the
    # globe bench points the globe camera along its path.
    "GlobeLook": {"globe_flight.rs", "navigation/mod.rs", "session/snapshot.rs", "bench/globe.rs"},
    "GlobeChase": {"globe_flight.rs", "navigation/mod.rs", "session/snapshot.rs"},
    # A vehicle the fly is in takes its camera along.
    "FlyChase": {
        "fly_camera/chase.rs",
        "fly_camera/mod.rs",
        "navigation/mod.rs",
        "session/snapshot.rs",
    },
    # The train the fly rides says how it moved; the fly's camera takes the move.
    "FlyCarry": {"fly_camera/mod.rs", "subway.rs"},
    # The keys and pointer set the fly's intent; navigation clears it across a swap; the journey
    # bench scripts it.
    "FlightIntent": {"flight_input/mod.rs", "navigation/mod.rs", "bench/journey/mod.rs"},
    # Navigation switches views and raises cloud cover during a swap; the dive raises it as froth.
    "TerrainSettings": {"terrain/mod.rs", "navigation/mod.rs"},
    "CloudDensity": {"application/view.rs", "fly_camera/swim.rs", "navigation/mod.rs"},
    "NearObstacles": {"plants/obstacles.rs"},
    "BedObstacles": {"underwater/growth.rs"},
    "GlobeRenderStatus": {"globe/mod.rs"},
    "DrawnRegion": {"terrain/mod.rs"},
    "PlantReadiness": {"plants/tiles.rs"},
    # The region bench resets the counters it reads between regions.
    "RockStats": {"voxel.rs", "bench/region/mod.rs"},
    "PlantTiles": {"plants/tiles.rs", "bench/region/mod.rs"},
    # The world-consistency check rebuilds the scenes it compares.
    "VesselRoutes": {"ships/mod.rs", "world_consistency.rs"},
    "PlantView": {"plants/tiles.rs", "world_consistency.rs"},
    # Inserted once at startup from the launch flags or the saved window; then one owner.
    "PoliticalMap": {"globe/political.rs", "lib.rs"},
    "PendingWindowRestore": {"window_memory.rs", "lib.rs"},
    "LaunchRegion": {"region/launch.rs", "lib.rs"},
    # A notice's buttons and the status line's fields take the keyboard focus.
    "InputFocus": {"ui/status.rs", "ui/crash_notice.rs"},
    # A headless capture sets the globe's relief and debug view for its shot; the globe bench
    # turns layers off.
    "GlobeExaggeration": {"globe_flight.rs", "globe/capture.rs"},
    "GlobeDebugView": {"globe/capture.rs", "bench/globe.rs"},
    # The player's saved settings: written through `settings::SettingsWriter`.
    "Settings": {"settings.rs"},
    # The one line of toast: written through `ui::bug_shot::ToastWriter`.
    "ShotToast": {"ui/bug_shot.rs"},
    # The shot, saved flight or link to fly to: started at launch or by the player's button, stepped
    # by the session, called off with Esc.
    "ShotRestore": {"session/own_place.rs", "session/snapshot.rs", "ui/cancel_flight.rs", "lib.rs"},
    "HeldCamera": {"session/own_place.rs", "session/snapshot.rs"},
    # Each ground paint marks what it changed through `terrain::ground_tiles::GroundChangesWriter`.
    "GroundChanges": {"terrain/ground_tiles/changes.rs"},
    "ChangedParts": {"terrain/mod.rs", "terrain/patch_upload.rs"},
    # The rooms the fly may enter: each kind has a field, written by what draws it.
    "Underground": {"landmarks/mod.rs", "settlement/homes.rs", "subway.rs"},
    # One heavy generator a frame: each takes the turn through `claim_region_asset_turn`.
    "RegionAssetTurn": {
        "plants/tiles.rs", "settlement/kites.rs", "settlement/livestock.rs", "settlement/pools.rs",
        "ships/mod.rs", "wildlife/aquatic.rs", "wildlife/mod.rs",
    },
    # Caches made on first use by whichever needs the piece first.
    "AdSheet": {"settlement/ads.rs", "settlement/ads/billboards.rs", "subway.rs"},
    "KioskScreens": {"settlement/kiosks.rs", "settlement/street_detail.rs"},
    # The trucks' and the docks' one look; the birds on the wires have another of that name.
    "Looks": {"settlement/docks.rs", "settlement/trucks.rs", "wildlife/wire_birds.rs"},
    "Patterns": {"settlement/homes.rs", "settlement/shops.rs"},
    # The buttons start a climb; the keys that fly it end it.
    "AutoClimb": {"flight_input/mod.rs", "ui/climb_buttons.rs"},
    # The drawn buildings' boxes, and the furnished homes that take the place of some.
    "BoxObstacles": {"settlement/homes.rs", "settlement/pools.rs"},
    # The far names step aside for a caption.
    "Captions": {"ui/caption.rs", "ui/wider_names.rs"},
    # The player's answer turns the counting on or off.
    "Counter": {"usage/native.rs", "ui/count_question.rs"},
    # The place's sounds load the bank; the takes are drawn from it.
    "CueBank": {"audio/place.rs", "audio/takes.rs"},
    # A bus takes waiting riders off the pavement.
    "Cyclists": {"settlement/buses.rs", "settlement/cyclists.rs"},
    # Whoever used this frame's Esc says so.
    "EscapeTaken": {"ui/cancel_flight.rs", "ui/copyable.rs"},
    # The globe's own parts, each with its materials.
    "GlobeScene": {"globe/mod.rs", "globe/paint.rs", "globe/water.rs"},
    # The mirrors hang in the homes and keep their pictures there.
    "Homes": {"settlement/homes.rs", "settlement/homes/mirror.rs"},
    # Regions made early and the one shown share the worker's shelf.
    "KeptRegions": {"region/early.rs", "region/job.rs"},
    "ShippedFile": {"hydro/job.rs", "hydro/shipped.rs"},
    "Sightings": {"wildlife/mod.rs", "wildlife/sightings.rs"},
    # Put there for one reader, which takes it away.
    "PendingInGameNotice": {"diagnostics/mod.rs", "ui/crash_notice.rs"},
    "UnreadableLink": {"lib.rs", "ui/share_link.rs"},
    # The address bar follows the view, and the controls' key.
    "SharePage": {"ui/controls_key.rs", "ui/share_link.rs"},
    # The world-consistency check sets it for its scenes.
    "SettlementSettings": {"settlement/mod.rs", "world_consistency.rs"},
    "LandUse": {"landuse.rs", "world_consistency.rs"},
    # Sound that starts with the first region: the plugin makes each, its own file runs it.
    "Muffles": {"audio/mod.rs", "audio/underwater.rs"},
    "Orchestra": {"audio/mod.rs", "audio/music.rs"},
    # One region is made at a time: the one asked for, or a neighbour made early.
    "RegionJob": {"region/early.rs", "region/job.rs"},
    # Each bench names itself to the GPU timer.
    "GpuBenchmarkScope": {"bench/globe.rs", "bench/journey/mod.rs", "bench/region/mod.rs"},
}


# The shell's layers (ARCHITECTURE.md "Layers in the game crate"): state and use cases, adapters,
# presentation, plus diagnostics/CLI/tools support. Every top-level Rust module in `timefly/src`
# belongs to one of these layers. Presentation may import state and adapters; state and adapters
# may not import presentation, except for the seams below, each with its reason. The list only shrinks.
# The state layer, bottom to top: a module imports only the ones before it. What two of them share
# (state, system sets, the pure flight step) lives in `application`.
STATE_LAYER = ("clock", "time", "render_origin", "application", "region", "flight_input", "fly_camera",
               "globe_flight", "navigation", "session")
ADAPTERS = ("asset_retry", "data", "device_tilt", "discoveries", "downloads", "geolocation", "grid_load", "hydro", "landuse", "resume", "settings",
            "storage", "updates", "usage", "web_startup", "window_memory", "work")
PRESENTATION = ("aerialways", "airports", "airships", "art", "audio", "balloons", "bathers", "boulders", "caulkers", "cloud", "clusters", "creature", "escalators",
                "globe", "gpu_table", "idle_views", "landmarks", "night", "people", "plants", "railways", "scatter", "scene", "settlement", "ships", "signs", "sky", "spotting", "subway", "swings", "tanks", "terrain",
                "textures", "ui", "ui_bridge", "underwater", "volcano", "voxel", "voxel_bridge", "warmup", "warplanes", "water", "waterfalls", "webgl", "wildlife", "wildlife_bridge")
SHELL_SUPPORT = ("args", "bench", "build_features", "check_data", "diagnostics", "gpu", "hydro_check",
                 "ridged_bake", "tables", "task_pools", "world_consistency")
SHELL_LAYERS = set(STATE_LAYER) | set(ADAPTERS) | set(PRESENTATION) | set(SHELL_SUPPORT)
LAYER_SEAMS = {
    # Reproduction records the renderer's noise quality and scale.
    "session/snapshot.rs": {"terrain"},
    # Input yields to UI focus and shortcut keys.
    "flight_input/mod.rs": {"ui_bridge"},
    # Both cameras animate the fly. Long steps query individual scene chunks.
    "fly_camera/mod.rs": {"creature"},
    "fly_camera/path.rs": {"scene"},
    "globe_flight.rs": {"creature"},
}

# The parts of one module, or of one crate, may import each other in a small knot. A bigger one
# can't be read, moved or built apart, and grows by an import at a time (review 5 §2), so the
# largest cycle of each is held at KNOT_LIMIT, or at the size listed here. The sizes only shrink:
# when you loosen one, lower its number. Move what the new part shares into a part below both.
KNOT_LIMIT = 5
KNOTS = {
    "timefly_core/fauna": 7,
    "timefly_core/hydrology": 9,
    "timefly_core/settlement": 14,
    "timefly_core/vegetation": 11,
    "timefly_landmarks_kit": 7,
    "timefly_settlement": 16,
}
# The web worker is a small shell of its own; all it keeps and reads for itself is here.
WORKER_SHELL = {
    # A job's progress, watched from the page, and the clock its steps are timed by.
    "lib.rs": {"AtomicU32", "Instant::now"},
    # The page's side: the engine between messages and the memory count.
    "web.rs": {"AtomicUsize", "Cell<", "RefCell", "thread_local!"},
}

# Every crate speaks the ubiquitous language: a game age is a `YearsBp`, and dates go through
# `YearsBp::date` / `YearsBp::of_year`, not calendar maths (review §1.1, §3.1). The UI
# formats ages and the launch flags parse raw input, so they may use bare numbers.
RAW_AGES = re.compile(
    r"\b(?:age|years|age_years|age_bp|years_bp)\s*:\s*f64\b"
    r"|\bPRESENT_YEAR_CE(?:\s+as\s+f64)?\s*-"
    r"|\bf64::from\(\s*(?:[\w:]+::)*PRESENT_YEAR_CE\s*\)\s*-"
)
RAW_AGE_FILES = ("ui/", "args.rs")

# A calendar year is a `deep_time::CalendarYear`, made by `YearsBp::year` (the one rounding rule:
# floor) or read from a table (`chronology_year` for tables with no year zero). No bare `i32`
# year fields or parameters, no hand rounding of `calendar_year()`, no sums with
# `PRESENT_YEAR_CE` outside `deep_time` (review 3 §1). The UI and the launch flags format and
# parse raw input.
RAW_YEARS = re.compile(
    r"\b[a-z_]*year[a-z_]*\s*:\s*(?:Option<\s*)?(?:&\s*)?i32\b"
    r"|calendar_year\(\)\s*\.\s*(?:floor|round|ceil|trunc)\(\)\s*as\s+i32"
    r"|\bPRESENT_YEAR_CE(?:\s+as\s+f64)?\s*-"
    r"|\bf64::from\(\s*(?:[\w:]+::)*PRESENT_YEAR_CE\s*\)\s*-"
)
# Where the types themselves are made from plain numbers.
RAW_YEAR_FILES = ("deep_time.rs",)

# A date with a fraction is a `YearCe` (or a whole `CalendarYear`) in every crate, never a bare
# scalar. Spans of years (`lead_years`, `step_years`) are plain numbers.
RAW_DATES = re.compile(
    r"\b(?:[a-z_]+_)?(?:year|year_ce|date)\s*:\s*(?:Option<\s*)?(?:&\s*)?f(?:32|64)\b"
    r"|\b[a-z_]+_ce\s*:\s*(?:Option<\s*)?(?:&\s*)?(?:f32|f64|[iu](?:16|32|64))\b"
)

# A constant that says from or until when, in years CE (`*_CE`) or by its name (`*_FROM`, `*_SINCE`,
# `*_UNTIL`), says which count it is in by its type: `YearCe`, `CalendarYear` or `YearsBp`. Two
# `BRICK_FROM`s, one of them 1667 CE and the other 157 years ago, were both `f64` (review 5 §1). A
# share or a distance under 100 is no date.
RAW_DATE_CONSTS = re.compile(
    r"\b(?:const|static)\s+(?:"
    r"(?:\w+_)?CE(?:_\w+)?\s*:\s*[\[(&]*\s*(?:f32|f64|[iu](?:16|32|64))\b"
    r"|(?:\w+_)?(?:FROM|SINCE|UNTIL)\s*:\s*(?:f64|i32|i64|u16)\s*=\s*-?\d[\d_]{2,}"
    r")"
)

# A typed date doesn't compare with a plain number, so it is the number that needs its type
# (`year >= YearCe(1950.0)`), not the date that needs taking out of one (`year.0 >= 1950.0`).
UNTYPED_COMPARISONS = re.compile(
    r"\b(?:year|year_ce|from_ce|since_ce|until_ce|date\(\)|year\(\))\.(?:0|get\(\))\s*(?:[<>]=?|[=!]=)\s*-?\d[\d_.]*"
    r"|\.contains\(\s*&(?:\w+\.)*(?:year|year_ce|date\(\)|year\(\))\.(?:0|get\(\))\s*\)"
)

# A landmark's dates are its stages' and its site files' (`data/landmarks`), once. The models ask
# for a stage's phase (`params::phases`) or a site's dated `Feature`, and hold no year of their own.
LANDMARK_DATES = re.compile(
    r"\b(?:year|from|until|phase|y)\s*(?:[<>]=?|[!=]=)\s*-?\d{3,4}\b(?!\.)"
    r"|\(-?\d{3,4}\.\.=?-?\d{3,4}\)\s*\.contains\(&"
    r"|\bCalendarYear\(\s*-?\d+"
    r"|\bconst\s+\w+\s*:\s*(?:i32|CalendarYear)\s*=\s*-?\d{3,4}\b"
)

# An error keeps its type up to the place that shows, logs or sends it, so a caller can tell the
# cases apart. No `Result<_, String>` and no error that only wraps a string in the pure crates,
# the web worker, or the shell's state and adapters. The core's table readers share
# `table_read::ReadError`.
TEXT_ERRORS = re.compile(r"\bstruct\s+\w*Error\s*\(\s*(?:pub\s+)?String\s*\)")

# A shell system gathers from the ECS, hands the data to a decide fn that unit tests reach
# without an App, and applies what it returns (review 3 §2.2). A system whose own body has more
# than FAT_SYSTEM_BRANCHES branches (`if`, `match` arms, loops, `&&`, `||`, `?`) has grown a
# decide step back inside it. The benches are scripted drivers and may run long; the list only
# shrinks, and a listed system that slims down must leave it.
FAT_SYSTEM_BRANCHES = 40
FAT_SYSTEMS = {
    "bench/journey/mod.rs::measure_journey",
    "bench/region/mod.rs::drive_region_bench",
}
SYSTEM_PARAM = re.compile(
    r"\b(?:Commands|Res|ResMut|Query|Local|MessageReader|MessageWriter|Single)\s*<|\bCommands\b"
)
BRANCH = re.compile(r"\b(?:if|match|while|for|loop)\b|=>|&&|\|\||\?")

# A landmark stage's params are parsed once, by the core, into the typed
# `timefly_core::landmarks::params::Params`; a stage that doesn't parse fails the table load. The
# shell builds from the typed struct and never looks params up by name (review 3 §1.3). Survey
# site files that are not stage params (`blocks.rs`) may read their own JSON.
UNTYPED_PARAMS = re.compile(
    r"\.params\s*(?:\[|\.\s*get\()"
    r"|\bMap<\s*String\s*,\s*(?:serde_json::)?Value\s*>"
)
UNTYPED_PARAM_DIRS = ("landmarks/", "railways", "settlement/", "region/")
UNTYPED_PARAM_FILES = ("landmarks/blocks.rs",)
# The same in the landmark models crate, where every file is a landmark's.
UNTYPED_PARAM_LANDMARK_FILES = ("blocks.rs",)

# Presentation reads where the fly is through `application::flight::FlyEye`, the read side of the
# flight's write model `FlyState`, never `FlyState` itself (review 3, F9).
FLY_WRITE_MODEL = re.compile(r"\bFlyState\b")

# City fabric is a part of `settlement` with a door (review 3 F8): the rest of the core reaches
# it only through the names `settlement::city` re-exports, never a path into one of its modules.
# The city reads the settlement's site model freely; the shell, a different crate, is not held.
CITY = "settlement/city/"
CITY_DOOR = re.compile(r"\b(?:super|settlement)::city::(\w+)::")

# Region jobs, worker, navigation, hydrology and terrain report through domain events, each logged
# by the logger registered with it (spec §20, review 3 F9): no hand-written `info!`, `warn!` or
# `error!` in them outside their event files. `debug!` and `trace!` stay, as traces.
EVENT_LOGGED = ("region/job.rs", "region/worker.rs", "navigation/", "hydro/", "terrain/")
EVENT_LOGGERS = {
    "region/job_events.rs",
    "region/worker_events.rs",
    "navigation/events.rs",
    "hydro/events.rs",
    "terrain/events.rs",
    # `TerrainParams::new` warns of a grid whose texels are not whole cells: a constructor, not
    # a system, so it has nothing to send an event through.
    "terrain/material.rs",
}
LOUD_LOG = re.compile(r"\b(?:(?:tracing|log|bevy::log)::)?(?:info|warn|error)!")

# Presentation imports are acyclic. Shared pieces live in scene, which imports no feature.
SHARED_PRESENTATION = "scene"

# The benches drive the game from outside: production code never reads them (review 3 §2.1).
BENCH_IMPORTERS = ("bench/", "lib.rs", "main.rs", "args.rs")

SPEC = ROOT.parent / "docs" / "superpowers" / "specs" / "2026-11-21-time-fly-design.md"
TABLE_BEGIN = "<!-- contexts: generated from tools/dev/check-architecture.py, do not edit by hand -->"
TABLE_END = "<!-- /contexts -->"
ARCHITECTURE = ROOT.parent / "ARCHITECTURE.md"
LAYERS_BEGIN = "<!-- layers: generated from tools/dev/check-architecture.py, do not edit by hand -->"
LAYERS_END = "<!-- /layers -->"

# Message types that are not domain events, so the aspect does not log them (spec §20).
QUIET_MESSAGES = {
    # A per-frame GPU timing sample: the render-scale ladder's input, not an event.
    "GpuFrameMeasured",
    # The HUD's request for a bug shot: the shot logs where it writes its file.
    "ShotRequested",
    # The slider's time pick, as often as every frame of a drag: the `TimeChanged` it leads
    # to is the logged event.
    "TimeSelectionRequested",
    # A request to play a sound at a place, as often as animals notice the fly: the sound is
    # the outcome, and nothing else reacts to it.
    "SoundAt",
    # The same for a big animal's step as its foot lands, several a second in a herd.
    "Footfall",
}
# Modules that write files themselves: the storage seam, diagnostics (which records its own
# failures) and the headless tools, which report on stdout.
FILE_WRITERS = ("storage.rs", "diagnostics/", "bench/", "hydro_check.rs", "ridged_bake.rs")
# Reads and downloads are seams too: a file read or a network request outside the support tools
# happens in an `#[instrument]`ed fn, so a slow or failed read shows in the log (review 3 §2.4).
# Diagnostics reads its own records (logging them would recurse); the tools are run by hand.
FILE_READERS = ("storage.rs", "diagnostics/", "bench/", "hydro_check.rs", "ridged_bake.rs")
FILE_READ = re.compile(
    r"\b(?:std::)?fs::(?:read|read_to_string|read_dir|File::open)\b|\bFile::open\b"
    r"|\.get\([^;]*?\)\s*\.call\(\)"
)
FILE_WRITE = re.compile(
    r"\b(?:std::)?fs::(?:write|create_dir_all|rename|remove_file|File::create(?:_new)?|OpenOptions)\b"
)


# One rule says how long an asset load may take, which failures pass and when the file is asked for
# again. The globe's own data drives a state machine under it, and the data check runs by hand.
LOAD_FAILURE = re.compile(r"\bLoadState::Failed\s*\(")
LOAD_RULE = ("asset_retry.rs", "data.rs", "check_data.rs")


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


def path_is_tests(relative):
    return relative.stem.endswith("_tests")


def aspect_violations(app_roots):
    """Spec §20 in the shell: plugin setup, loaders and file I/O are instrumented, and
    every domain event is registered through `DiagnosticsAppExt`, which registers its logger."""
    if isinstance(app_roots, Path):
        app_roots = (app_roots,)
    sources = []
    for app_root in app_roots:
        if not (app_root / "src").exists():
            continue
        for path in sorted((app_root / "src").rglob("*.rs")):
            relative = path.relative_to(app_root / "src")
            if "tests" in relative.parts or path.stem == "tests":
                continue
            sources.append((relative, production(path)))
    everything = "\n".join(source for _, source in sources)
    for relative, source in sources:
        for plugin in re.finditer(r"\bimpl\s+(?:[\w:]+::)?Plugin\s+for\s+(\w+)[^{]*\{", source):
            end = block_end(source, plugin.end())
            build = re.search(r"\bfn\s+build\b", source[plugin.end():end])
            if build:
                attrs = source[plugin.end():plugin.end() + build.start()]
                name = rf'\bname\s*=\s*"{plugin[1]}::build"'
                if not any(re.search(name, args) and re.search(r"\bskip_all\b", args)
                           for args in re.findall(r"#\[(?:tracing::)?instrument\(([^]]*)\)\]", attrs)):
                    yield f"{relative}: {plugin[1]}::build needs a named #[instrument] with skip_all (spec §20)"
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
        if not relative.as_posix().startswith(FILE_READERS) and not path_is_tests(relative):
            for read in FILE_READ.finditer(source):
                if not enclosing_fn_is_instrumented(source, read.start()):
                    yield f"{relative}: {read.group()} (a read or download) needs an #[instrument]ed fn"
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
        if relative.as_posix() != "diagnostics/aspects.rs":
            for state in re.finditer(r"\.init_state::<\s*([^>]+?)\s*>\s*\(", source):
                yield f"{relative}: state {state.group(1)} must be registered through DiagnosticsAppExt::add_logged_state"


def block_end(source, start):
    """The index of the `}` closing the block opened just before `start`, or `None`. Braces in
    comments, strings and character literals don't count."""
    depth, i, n = 1, start, len(source)
    while i < n:
        char = source[i]
        if source.startswith("//", i):
            i = source.find("\n", i)
            i = n if i < 0 else i
            continue
        if source.startswith("/*", i):
            j = source.find("*/", i + 2)
            i = n if j < 0 else j + 2
            continue
        raw = None
        if char in "rb" and (i == 0 or not (source[i - 1].isalnum() or source[i - 1] == "_")):
            raw = re.match(r'b?r(#*)"', source[i:i + 12])
        if raw:
            close = '"' + raw.group(1)
            j = source.find(close, i + raw.end())
            i = n if j < 0 else j + len(close)
            continue
        if char == '"':
            i += 1
            while i < n and source[i] != '"':
                i += 2 if source[i] == "\\" else 1
            i += 1
            continue
        if char == "'":
            literal = re.match(r"'(?:\\[^']{1,8}|[^\\'])'", source[i:i + 12])
            if literal:
                i += literal.end()
                continue
        depth += (char == "{") - (char == "}")
        if depth == 0:
            return i
        i += 1
    return None


def code_only(source):
    """`source` with comments removed and string and character literals emptied."""
    out, i, n = [], 0, len(source)
    while i < n:
        char = source[i]
        if source.startswith("//", i):
            j = source.find("\n", i)
            i = n if j < 0 else j
            continue
        if source.startswith("/*", i):
            j = source.find("*/", i + 2)
            i = n if j < 0 else j + 2
            continue
        raw = None
        if char in "rb" and (i == 0 or not (source[i - 1].isalnum() or source[i - 1] == "_")):
            raw = re.match(r'b?r(#*)"', source[i:i + 12])
        if raw:
            close = '"' + raw.group(1)
            j = source.find(close, i + raw.end())
            i = n if j < 0 else j + len(close)
            out.append('""')
            continue
        if char == '"':
            i += 1
            while i < n and source[i] != '"':
                i += 2 if source[i] == "\\" else 1
            i += 1
            out.append('""')
            continue
        if char == "'":
            literal = re.match(r"'(?:\\[^']{1,8}|[^\\'])'", source[i:i + 12])
            if literal:
                i += literal.end()
                out.append("' '")
                continue
        out.append(char)
        i += 1
    return "".join(out)


def system_branches(source):
    """(name, branches) of each fn in `source` that takes a Bevy system parameter."""
    code = code_only(source)
    for match in re.finditer(r"\bfn\s+(\w+)\s*(?:<[^{;]*?>)?\s*\(", code):
        body = code.find("{", match.end())
        semi = code.find(";", match.end())
        if body < 0 or 0 <= semi < body or not SYSTEM_PARAM.search(code[match.end():body]):
            continue
        end = block_end(code, body + 1)
        if end is not None:
            yield match.group(1), len(BRANCH.findall(code[body:end]))


def production(path):
    # Test modules may construct arbitrary fixtures, including cross-context examples.
    source = path.read_text()
    # Skip inline test modules (`#[cfg(test)]` and `#[cfg(all(test, ...))]`, including nested parens).
    for match in reversed(list(re.finditer(
        r"#\[cfg\((?:test|all\([^)]*(?:\([^)]*\)[^)]*)*\))\)\]\s*(?:pub(?:\([\w:]+\))?\s+)?mod\s+\w+\s*\{", source
    ))):
        if "test" in re.findall(r"\b\w+\b", match.group().split("]", 1)[0]):
            end = block_end(source, match.end())
            if end is not None:
                source = source[:match.start()] + source[end + 1:]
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


def absolute_siblings(source, depth):
    """Resolve a chain of super paths only when it reaches the crate root."""
    if "super" not in source:
        return source
    inline = []
    for module in re.finditer(r"\bmod\s+\w+\s*\{", source):
        end = block_end(source, module.end())
        if end is not None:
            inline.append((module.end(), end))

    def resolve(match):
        levels = depth + sum(start <= match.start() < end for start, end in inline)
        return "crate::" if match.group().count("super") == levels else match.group()

    return re.sub(r"(?<!:)\b(?:super\s*::\s*)+", resolve, source)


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


def text_errors(source):
    """The `Result` types whose error is a `String`, and the error structs that only wrap one."""
    for start in re.finditer(r"\bResult<", source):
        depth, last = 1, start.end()
        for at in range(start.end(), len(source)):
            c = source[at]
            if c in "<([":
                depth += 1
            elif c == ">" and source[at - 1] == "-":
                continue
            elif c in ">)]":
                depth -= 1
                if depth == 0:
                    if source[last:at].strip() == "String":
                        yield source[start.start():at + 1]
                    break
            elif c == "," and depth == 1 and source[at + 1:at + 2] != ">":
                last = at + 1
            elif c in ";{}":
                break
    for found in TEXT_ERRORS.finditer(source):
        yield found.group()


TYPE_NAME = r"((?:\w+::)*\w+(?:\s*<\s*(?:\w+::)*\w+\s*>)?)"
WRITE = re.compile(
    r"\b(?:ResMut|(?:get_)?resource_mut::|remove_resource::|(?:try_)?resource_scope::|insert_resource::)"
    rf"\s*<\s*(?:'\w+,\s*)?{TYPE_NAME}\s*[,>]"
    r"|\binsert_resource\s*\(\s*((?:[a-z]\w*::)*[A-Z]\w*(?:\s*<\s*(?:\w+::)*\w+\s*>)?)"
)
RESOURCE = re.compile(
    r"#\[derive\(([^)]*)\)\]\s*(?:#\[[^\]]*\]\s*)*(pub(?:\([\w:]+\))?\s+)?(?:struct|enum)\s+(\w+)"
)


def written(source):
    """The resources `source` writes. A generic one (`NextState<RegionState>`) may be spaced or
    path-qualified inside."""
    return {re.sub(r"\w+::|\s", "", m[1] or m[2]) for m in WRITE.finditer(source)}


def unlisted_writers(resources, writers, listed=None):
    """The resources more than one file writes that WRITERS leaves out. `resources` maps a name
    (or `crate::Name` for `pub(crate)` resources) to the files that define it, `writers` maps that
    same key to the files that write it, each with whether it is a private one of that file's own."""
    listed = WRITERS if listed is None else listed
    for name in sorted(resources):
        if name in listed or name.split("::", 1)[-1] in listed:
            continue
        files = writers.get(name, {})
        if len(resources[name]) > 1:
            files = [file for file, own in files.items() if not own]
        if len(files) > 1:
            yield (f"{name} is written by {', '.join(sorted(files))}; leave it one writer, or list them "
                   "in WRITERS with the reason")


def part_of(relative, inside):
    """The part of a module (`inside` it) or of a crate that a file belongs to, and how many
    modules deep the file is."""
    path = list(relative.with_suffix("").parts)
    if path[-1] in ("mod", "lib", "main"):
        path.pop()
    path = path[1:] if inside else path
    return (path[0] if path else None), len(path)


def largest_cycle(graph):
    """The most nodes of `graph` that all reach each other."""
    order, low, stack, held = {}, {}, [], set()
    best = []

    def visit(node):
        nonlocal best
        order[node] = low[node] = len(order)
        stack.append(node)
        held.add(node)
        for target in sorted(graph.get(node, ())):
            if target not in order:
                visit(target)
                low[node] = min(low[node], low[target])
            elif target in held:
                low[node] = min(low[node], order[target])
        if low[node] == order[node]:
            cycle = stack[stack.index(node):]
            del stack[stack.index(node):]
            held.difference_update(cycle)
            if len(cycle) > max(1, len(best)):
                best = cycle

    for node in sorted(graph):
        if node not in order:
            visit(node)
    return sorted(best)


def named_modules(source, crate, depth):
    """The paths, two names long, that `source` takes from the root of its crate or from the
    module `depth` levels above it: `(from the root, first, second)`."""
    for start, up, first, second in PATH_START.findall(source):
        if start == "crate" or start == crate:
            yield True, first, second
        elif up.count("super") == depth:
            yield False, first, second


PATH_START = re.compile(r"(?<!:)\b(?:(crate|timefly\w*)|((?:super::)*super))::(\w+)(?:::(\w+))?")


def knots(files):
    """The largest import cycle inside each module of the core and the shell, and inside each
    other crate. `files` lists (crate name, path in it, normalized source)."""
    units = {}
    for crate, relative, source in files:
        inside = crate in ("timefly_core", *SHELL_CRATE_NAMES)
        if inside and len(relative.parts) < 2:
            continue
        module = relative.parts[0] if inside else ""
        units.setdefault((crate, module), []).append((relative, source))
    for (crate, module), sources in sorted(units.items()):
        parts = {part_of(relative, module)[0] for relative, _ in sources} - {None}
        graph = {}
        for relative, source in sources:
            part, depth = part_of(relative, module)
            if part is None:
                continue
            found = {
                second if from_root and module else first
                for from_root, first, second in named_modules(source, crate, depth)
                if not (from_root and module) or first == module
            }
            graph.setdefault(part, set()).update(found & parts - {part})
        yield f"{crate}/{module}".rstrip("/"), largest_cycle(graph)


def knot_violations(sizes, limits=None):
    limits = KNOTS if limits is None else limits
    for unit, cycle in sizes.items():
        limit = limits.get(unit, KNOT_LIMIT)
        if len(cycle) > limit:
            yield (f"{unit}: {len(cycle)} of its parts import each other in one cycle (at most {limit}): "
                   f"{', '.join(cycle)}; move what they share into a part below them")


def scanned(job):
    """The normalized source of a file and, for the shell's, its systems' branches."""
    path, relative, shell = job
    source = production(path)
    if shell:
        depth = len(relative.parts)
        if path.stem == "mod" or (depth == 1 and path.stem in ("main", "lib")):
            depth -= 1
        source = absolute_siblings(source, depth)
    source = normalized(source)
    systems = list(system_branches(source)) if shell and not path.stem.endswith("_tests") else []
    return source, systems


def impurities(label, source, allowed=()):
    for found in sorted(set(IMPURE.findall(source)) - set(allowed)):
        yield f"{label} holds mutable state ({found}); keep it in the shell"
    for found in sorted(set(EFFECT.findall(code_only(source))) - set(allowed)):
        yield f"{label} uses {found} in pure code; supply inputs from the shell"


def violations(
    core_root=CORE, app_root=APP, flow_root=FLOW, check_shell_modules=True, landmarks_root=LANDMARKS,
    wildlife_root=WILDLIFE, settlement_root=SETTLEMENT, worldgen_root=WORLDGEN,
    geom_root=GEOM, people_root=PEOPLE, railways_root=RAILWAYS, texgen_root=TEXGEN,
    score_root=SCORE, wording_root=WORDING, worker_root=WORKER, materials_root=MATERIALS, shell_roots=None,
):
    if shell_roots is None:
        shell_roots = tuple(r for r in SHELL_CRATES if (r / "src").exists()) if app_root == APP else (app_root,)
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"],
        cwd=CORE,
    ))
    shell_pkg = next((p for p in metadata["packages"] if p["name"] == "timefly_shell"), None)
    if shell_pkg is not None:
        for dep in shell_pkg["dependencies"]:
            if dep["kind"] != "dev" and dep["name"] in SHELL_FORBIDDEN_DEPS:
                yield f"timefly_shell cannot depend on {dep['name']}"
    # A stand-alone feature stays one: nothing but the game puts it in.
    for package in metadata["packages"]:
        for dep in package["dependencies"]:
            if dep["name"] in (TRANSPORT.name, LANDFORMS.name) and package["name"] != "timefly":
                yield f"{package['name']} cannot depend on {dep['name']}; only the game puts it in"
    flow = next(p for p in metadata["packages"] if p["name"] == "timefly_flow")
    # Flow holds pure application decisions: the core's domain and math, never Bevy's ECS or
    # the shell.
    for dep in flow["dependencies"]:
        if dep["kind"] != "dev" and dep["name"] not in ("serde", "timefly_core", "bevy_math"):
            yield f"flow decisions cannot depend on {dep['name']}"
    models = next(p for p in metadata["packages"] if p["name"] == "timefly_landmarks")
    for dep in models["dependencies"]:
        if dep["kind"] != "dev" and dep["name"] not in LANDMARK_ALL_DEPS:
            yield f"landmark models cannot depend on {dep['name']}"
    kit = next(p for p in metadata["packages"] if p["name"] == "timefly_landmarks_kit")
    for dep in kit["dependencies"]:
        if dep["kind"] != "dev" and dep["name"] not in LANDMARK_DEPS:
            yield f"timefly_landmarks_kit cannot depend on {dep['name']}"
    for name in LANDMARK_WORLD_CRATES:
        pkg = next(p for p in metadata["packages"] if p["name"] == name)
        for dep in pkg["dependencies"]:
            if dep["kind"] != "dev" and dep["name"] not in LANDMARK_WORLD_DEPS:
                yield f"{name} cannot depend on {dep['name']}"
    animals = next(p for p in metadata["packages"] if p["name"] == "timefly_wildlife")
    for dep in animals["dependencies"]:
        if dep["kind"] != "dev" and dep["name"] not in WILDLIFE_DEPS:
            yield f"animal models cannot depend on {dep['name']}"
    for crate, allowed in (
        ("timefly_geom", GEOM_DEPS), ("timefly_people", PEOPLE_DEPS), ("timefly_materials", MATERIALS_DEPS),
        ("timefly_railways", RAILWAYS_DEPS),
        ("timefly_settlement", SETTLEMENT_DEPS), ("timefly_texgen", TEXGEN_DEPS),
        ("timefly_homes", HOMES_DEPS),
        ("timefly_ships", SHIPS_DEPS), ("timefly_underwater_models", UNDERWATER_MODELS_DEPS),
        ("timefly_plant_models", PLANT_MODELS_DEPS),
        ("timefly_score", SCORE_DEPS),
        ("timefly_wording", WORDING_DEPS),
        ("timefly_worldgen", WORLDGEN_DEPS),
        ("timefly_worker", {"timefly_core", "timefly_settlement", "timefly_worldgen", "wasm-bindgen", "js-sys"}),
    ):
        package = next(p for p in metadata["packages"] if p["name"] == crate)
        for dep in package["dependencies"]:
            if dep["kind"] != "dev" and dep["name"] not in allowed:
                yield f"{crate} cannot depend on {dep['name']}"
    core = next(p for p in metadata["packages"] if p["name"] == "timefly_core")
    for dep in core["dependencies"]:
        if dep["kind"] == "dev":
            continue
        package = dep["name"]
        if package in ("timefly", "timefly_flow", "timefly_worldgen", "bevy") or (
            package.startswith("bevy_") and package != "bevy_math"
        ):
            yield f"core cannot depend on {package}"
    try:
        tuple(TopologicalSorter(CONTEXTS).static_order())
    except CycleError as error:
        yield f"cyclic context rules: {error.args[1]}"
    # `testkit` is the core's test fixtures (feature test-tables), not a context.
    modules = {p.stem if p.is_file() else p.name for p in (core_root / "src").iterdir()} - {"lib", "testkit"}
    for module in sorted(modules - CONTEXTS.keys()):
        yield f"core module {module} needs a CONTEXTS entry"
    if check_shell_modules:
        shell_modules = set()
        for sroot in shell_roots:
            if (sroot / "src").exists():
                shell_modules |= {
                    p.stem if p.is_file() else p.name
                    for p in (sroot / "src").iterdir()
                    if p.is_dir() or p.suffix == ".rs"
                }
        shell_modules -= {"lib", "main", "tests"}
        for module in sorted(shell_modules - SHELL_LAYERS):
            yield f"shell module {module} needs a layer entry (STATE_LAYER/ADAPTERS/PRESENTATION/SHELL_SUPPORT)"
    pure_roots = [root for root in (core_root, flow_root, worldgen_root, texgen_root, score_root, wording_root)
                  if root and (root / "src").exists()]
    shell_imports = {}
    seams_used = set()
    fat_slimmed = set()
    landmark_roots = [
        root for root in (
            landmarks_root,
            LANDMARKS_KIT,
            *(ROOT / name for name in LANDMARK_WORLD_CRATES),
        )
        if root and (root / "src").exists()
    ]
    wildlife_roots = [wildlife_root] if wildlife_root and (wildlife_root / "src").exists() else []
    settlement_roots = [settlement_root] if settlement_root and (settlement_root / "src").exists() else []
    people_roots = [people_root] if people_root and (people_root / "src").exists() else []
    geom_roots = [geom_root] if geom_root and (geom_root / "src").exists() else []
    railways_roots = [railways_root] if railways_root and (railways_root / "src").exists() else []
    homes_roots = [HOMES] if (HOMES / "src").exists() else []
    ships_roots = [SHIPS] if (SHIPS / "src").exists() else []
    underwater_models_roots = [UNDERWATER_MODELS] if (UNDERWATER_MODELS / "src").exists() else []
    plant_models_roots = [PLANT_MODELS] if (PLANT_MODELS / "src").exists() else []
    feature_roots = (
        *landmark_roots, *wildlife_roots, *settlement_roots, *homes_roots, *ships_roots, *underwater_models_roots, *plant_models_roots, *geom_roots, *people_roots, *railways_roots,
    )
    context_edges_used = set()
    resources, writers = {}, {}
    sources = {}
    for crate in (*pure_roots, *shell_roots, *feature_roots):
        for path in sorted((crate / "src").rglob("*.rs")):
            relative = path.relative_to(crate / "src")
            if "tests" not in relative.parts and path.stem not in ("tests", "testkit", "fixtures"):
                sources[path] = (path, relative, crate in shell_roots)
    if len(sources) > 200:
        with ProcessPoolExecutor() as pool:
            sources = dict(zip(sources, pool.map(scanned, sources.values(), chunksize=16)))
    else:
        sources = {path: scanned(job) for path, job in sources.items()}
    for crate in (*pure_roots, *shell_roots, *feature_roots):
        for path in sorted((crate / "src").rglob("*.rs")):
            if path not in sources:
                continue
            relative = path.relative_to(crate / "src")
            module = relative.parts[0].removesuffix(".rs")
            source, systems = sources[path]
            denied = ()
            if crate == core_root and module in CONTEXTS:
                denied = sorted(CONTEXTS.keys() - CONTEXTS[module] - {module})
            if crate in pure_roots or crate in feature_roots:
                if crate == core_root:
                    memos = MEMOS
                elif crate == worldgen_root:
                    memos = WORLDGEN_MEMOS
                elif crate in landmark_roots:
                    memos = LANDMARK_MEMOS
                elif crate in settlement_roots:
                    memos = SETTLEMENT_MEMOS
                elif crate in ships_roots:
                    memos = SHIPS_MEMOS
                else:
                    memos = {}
                if relative.as_posix() not in memos:
                    for found in sorted(set(IMPURE.findall(source))):
                        yield f"{relative} holds mutable state ({found}); pure core code keeps none"
                if not path_is_tests(relative) and EFFECT.search(source):
                    for found in sorted(set(EFFECT.findall(code_only(source)))):
                        yield f"{relative} uses {found} in pure code; supply inputs from the shell"
                for found in sorted(set(CORE_LOG.findall(source))):
                    yield f"{relative} logs in pure core ({found}); return data to the shell instead"
            if crate == core_root and module in CONTEXTS:
                for target in CONTEXTS[module]:
                    if re.search(rf"\b(?:crate|super)::{target}\b", source):
                        context_edges_used.add((module, target))
            if crate in shell_roots and module in ("application", "resume", "region"):
                denied = ("ui",)
            if crate in shell_roots and module in ("asset_retry", "grid_load", "work", "storage"):
                denied = ("ui", "region", "hydro", "landuse", "application")
            for target in denied:
                pat = rf"\b(?:{SHELL_PREFIX_RE})::{target}\b" if crate in shell_roots else rf"\b(?:crate|super)::{target}\b"
                if re.search(pat, source):
                    yield f"{relative} cannot import {target}"
            if crate in shell_roots:
                imported = {
                    target for target in SHELL_IMPORT_RE.findall(source) if target != module
                }
                if not path.stem.endswith("_tests") and relative.as_posix() not in ("lib.rs", "main.rs"):
                    shell_imports.setdefault(module, set()).update(imported & SHELL_LAYERS)
                for target in LAYER_SEAMS.get(relative.as_posix(), ()):
                    if re.search(rf"\b(?:{SHELL_PREFIX_RE})::{target}\b", source):
                        seams_used.add((relative.as_posix(), target))
                if "bench" in imported and not relative.as_posix().startswith(BENCH_IMPORTERS):
                    yield f"{relative} cannot import bench; a bench drives the game, the game never reads it"
            if crate in shell_roots and module in STATE_LAYER:
                for target in PRESENTATION:
                    if target in denied or target in LAYER_SEAMS.get(relative.as_posix(), ()):
                        continue
                    if re.search(rf"\b(?:{SHELL_PREFIX_RE})::{target}\b", source):
                        yield f"{relative} (state) cannot import {target} (presentation)"
            if crate in shell_roots and module in STATE_LAYER and not path.stem.endswith("_tests"):
                above = STATE_LAYER[STATE_LAYER.index(module) + 1:]
                for target in sorted(imported & set(above)):
                    yield f"{relative} imports {target}, which is above it in the state layer; move what they share into application"
            if crate in shell_roots and module in ADAPTERS:
                for target in PRESENTATION:
                    if target in denied:
                        continue
                    if re.search(rf"\b(?:{SHELL_PREFIX_RE})::{target}\b", source):
                        yield f"{relative} (adapter) cannot import {target} (presentation)"
            if crate in landmark_roots and not path.stem.endswith("_tests"):
                for found in sorted(set(ECS.findall(source))):
                    yield f"timefly_landmarks/{relative} uses the ECS ({found.strip()}); spawn in the shell's landmarks"
                if relative.as_posix() not in UNTYPED_PARAM_LANDMARK_FILES:
                    for raw in UNTYPED_PARAMS.finditer(source):
                        yield (
                            f"timefly_landmarks/{relative}: `{raw.group()}` reads landmark params untyped; "
                            "build from the core's Params"
                        )
            if crate in wildlife_roots and not path.stem.endswith("_tests"):
                for found in sorted(set(ECS.findall(source))):
                    yield f"timefly_wildlife/{relative} uses the ECS ({found.strip()}); spawn in the shell's wildlife"
            if crate in settlement_roots and not path.stem.endswith("_tests"):
                for found in sorted(set(ECS.findall(source))):
                    yield f"timefly_settlement/{relative} uses the ECS ({found.strip()}); spawn in the shell's settlement"
            if crate in homes_roots and not path.stem.endswith("_tests"):
                for found in sorted(set(ECS.findall(source))):
                    yield f"timefly_homes/{relative} uses the ECS ({found.strip()}); spawn in the settlement scene's homes"
            if crate in ships_roots and not path.stem.endswith("_tests"):
                for found in sorted(set(ECS.findall(source))):
                    yield f"timefly_ships/{relative} uses the ECS ({found.strip()}); spawn in the game's ships"
            if crate in underwater_models_roots and not path.stem.endswith("_tests"):
                for found in sorted(set(ECS.findall(source))):
                    yield f"timefly_underwater_models/{relative} uses the ECS ({found.strip()}); spawn in timefly_underwater"
            if crate in plant_models_roots and not path.stem.endswith("_tests"):
                for found in sorted(set(ECS.findall(source))):
                    yield f"timefly_plant_models/{relative} uses the ECS ({found.strip()}); spawn in timefly_plants"
            if crate in geom_roots and not path.stem.endswith("_tests"):
                for found in sorted(set(ECS.findall(source))):
                    yield f"timefly_geom/{relative} uses the ECS ({found.strip()}); keep geometry pure"
            if crate in people_roots and not path.stem.endswith("_tests"):
                for found in sorted(set(ECS.findall(source))):
                    yield f"timefly_people/{relative} uses the ECS ({found.strip()}); spawn in the shell's people"
            if crate in railways_roots and not path.stem.endswith("_tests"):
                for found in sorted(set(ECS.findall(source))):
                    yield f"timefly_railways/{relative} uses the ECS ({found.strip()}); spawn in the shell's railways"
            if not path.stem.endswith("_tests") and not relative.as_posix().startswith(RAW_YEAR_FILES) and not (
                crate in shell_roots and relative.as_posix().startswith(RAW_AGE_FILES)
            ):
                for raw in RAW_AGES.finditer(source):
                    yield f"{relative}: `{raw.group()}` should be a YearsBp (or YearsBp::date)"
                for raw in RAW_DATES.finditer(source):
                    yield f"{relative}: `{raw.group()}` should be a YearCe or CalendarYear"
                for raw in RAW_DATE_CONSTS.finditer(source):
                    yield f"{relative}: `{raw.group()}` should be a YearCe, CalendarYear or YearsBp"
                for raw in UNTYPED_COMPARISONS.finditer(source):
                    yield f"{relative}: `{raw.group()}` compares a date with a plain number; give the number its type"
                for raw in RAW_YEARS.finditer(source):
                    # Sums with the present are already ages done by hand (above).
                    if RAW_AGES.fullmatch(raw.group()):
                        continue
                    yield f"{relative}: `{raw.group()}` should be a CalendarYear (YearsBp::year)"
            if not path.stem.endswith("_tests") and (crate not in shell_roots or module in STATE_LAYER + ADAPTERS):
                for found in text_errors(source):
                    yield f"{relative}: `{found}` is an error as text; give it a type"
            if crate in landmark_roots and not path.stem.endswith("_tests"):
                for raw in LANDMARK_DATES.finditer(source):
                    yield f"{relative}: `{raw.group()}` dates a landmark in code; name a phase or a Feature in data/landmarks"
            if crate in shell_roots and not path.stem.endswith("_tests"):
                for name, branches in systems:
                    key = f"{relative.as_posix()}::{name}"
                    if branches > FAT_SYSTEM_BRANCHES and key not in FAT_SYSTEMS:
                        yield (
                            f"{relative}: system {name} has {branches} branches; gather, decide in "
                            f"a tested fn, apply (at most {FAT_SYSTEM_BRANCHES})"
                        )
                    elif branches <= FAT_SYSTEM_BRANCHES and key in FAT_SYSTEMS:
                        fat_slimmed.add(key)
            if (
                crate in shell_roots
                and not path.stem.endswith("_tests")
                and relative.as_posix().startswith(UNTYPED_PARAM_DIRS)
                and relative.as_posix() not in UNTYPED_PARAM_FILES
            ):
                for raw in UNTYPED_PARAMS.finditer(source):
                    yield f"{relative}: `{raw.group()}` reads landmark params untyped; build from the core's Params"
            if crate == core_root and not relative.as_posix().startswith(CITY):
                city_modules = {
                    p.stem if p.is_file() else p.name for p in (core_root / "src" / CITY).iterdir()
                } - {"mod"} if (core_root / "src" / CITY).is_dir() else set()
                for found in sorted({m for m in CITY_DOOR.findall(source) if m in city_modules}):
                    yield f"{relative} reaches into city::{found}; use the names settlement::city re-exports"
            if (
                crate in shell_roots
                and relative.as_posix().startswith(EVENT_LOGGED)
                and relative.as_posix() not in EVENT_LOGGERS
            ):
                for found in sorted(set(LOUD_LOG.findall(source))):
                    yield f"{relative} logs by hand ({found}); send a domain event with its own logger"
            if (
                crate in shell_roots
                and not path.stem.endswith("_tests")
                and relative.as_posix() not in LOAD_RULE
                and LOAD_FAILURE.search(source)
            ):
                yield f"{relative} reads a load's failure itself; use asset_retry (load_step, WaitedLoad, LateLoads)"
            if crate in shell_roots and module in PRESENTATION and not path.stem.endswith("_tests"):
                if FLY_WRITE_MODEL.search(source):
                    yield f"{relative} reads FlyState; read the fly through application::flight::FlyEye"
            if crate in shell_roots:
                own = set()
                for derived, public, name in RESOURCE.findall(source):
                    if re.search(r"\bResource\b", derived):
                        vis = (public or "").strip()
                        if vis.startswith("pub(crate"):
                            resources.setdefault(f"{crate.name}::{name}", set()).add(relative.as_posix())
                        else:
                            resources.setdefault(name, set()).add(relative.as_posix())
                            if not vis:
                                own.add(name)
                for state in sorted(written(source)):
                    # A file's private resource is its own, whatever others share its name.
                    if state in WRITERS and state not in own and relative.as_posix() not in WRITERS[state]:
                        yield f"{relative} must use the application writer for {state}"
                    if not path_is_tests(relative):
                        entry = (crate.name, relative.as_posix())
                        writers.setdefault(state, {})[entry] = state in own
    scoped_writers = {}
    for state, entries in writers.items():
        for (crate_name, rel), is_own in entries.items():
            scoped = f"{crate_name}::{state}"
            key = scoped if scoped in resources else state
            scoped_writers.setdefault(key, {})[rel] = is_own
    yield from unlisted_writers(resources, scoped_writers)
    yield from knot_violations(dict(knots([
        (crate.name, path.relative_to(crate / "src"), sources[path][0])
        for crate in (*pure_roots, *shell_roots, *feature_roots)
        for path in sorted((crate / "src").rglob("*.rs"))
        if path in sources and not path.stem.endswith("_tests") and path.stem != "test_support"
    ])))
    # The web worker sends its errors to the page as text, and only there. What it computes is as
    # pure as the core it calls.
    if worker_root and (worker_root / "src").exists():
        for path in sorted((worker_root / "src").rglob("*.rs")):
            relative = path.relative_to(worker_root / "src")
            source = normalized(production(path))
            for found in text_errors(source):
                yield f"timefly_worker/{relative}: `{found}` is an error as text; give it a type"
            if not path_is_tests(relative):
                yield from impurities(f"timefly_worker/{relative}", source, WORKER_SHELL.get(relative.as_posix(), ()))
    # The materials know Bevy's renderer but keep no state and read nothing by themselves.
    if materials_root and (materials_root / "src").exists():
        for path in sorted((materials_root / "src").rglob("*.rs")):
            relative = path.relative_to(materials_root / "src")
            if not path_is_tests(relative) and "tests" not in relative.parts:
                yield from impurities(f"timefly_materials/{relative}", normalized(production(path)))
    cycles = {
        (a, b)
        for a in PRESENTATION
        for b in shell_imports.get(a, ())
        if a < b and b in PRESENTATION and a in shell_imports.get(b, ())
    }
    for a, b in sorted(cycles):
        yield f"presentation modules {a} and {b} import each other; move what they share into {SHARED_PRESENTATION}"
    graph = {
        a: sorted(b for b in shell_imports.get(a, ()) if b in PRESENTATION
                  and a not in shell_imports.get(b, ()))
        for a in PRESENTATION
    }
    try:
        tuple(TopologicalSorter(graph).static_order())
    except CycleError as error:
        yield "presentation cycle through " + ", ".join(sorted(set(error.args[1])))
    for target in sorted(shell_imports.get(SHARED_PRESENTATION, set()) & set(PRESENTATION)):
        yield f"{SHARED_PRESENTATION} imports {target}; the shared module imports no feature (move the piece into it)"
    # Acyclicity across SHELL_SUPPORT (including two-node and longer cycles).
    support_set = set(SHELL_SUPPORT)
    support_graph = {
        a: sorted(b for b in shell_imports.get(a, ()) if b in support_set)
        for a in SHELL_SUPPORT
    }
    try:
        tuple(TopologicalSorter(support_graph).static_order())
    except CycleError as error:
        yield "SHELL_SUPPORT cycle through " + ", ".join(sorted(set(error.args[1])))
    if check_shell_modules:
        for mod, deps in sorted(CONTEXTS.items()):
            for dep in sorted(deps):
                if (mod, dep) not in context_edges_used:
                    yield f"CONTEXTS[{mod!r}] lists unused edge {dep!r}; remove it"
        for key in sorted(fat_slimmed):
            yield f"FAT_SYSTEMS lists {key}, which is no longer fat; remove it"
        for file, targets in LAYER_SEAMS.items():
            for target in sorted(targets):
                if (file, target) not in seams_used:
                    yield f"the seam {file} -> {target} is no longer used; remove it"
    if any(r.exists() for r in shell_roots):
        yield from aspect_violations(shell_roots)


def context_table(contexts=CONTEXTS, owns=OWNS):
    """The §19 table of core contexts, in dependency order (a context's rules come first)."""
    depth = {}

    def level(name):
        if name not in depth:
            depth[name] = 1 + max((level(d) for d in contexts[name]), default=-1)
        return depth[name]

    rows = ["| Context | Owns | May use |", "|---|---|---|"]
    for name in sorted(contexts, key=lambda n: (level(n), n)):
        uses = sorted(contexts[name])
        if SHARED <= contexts[name] and SHARED != contexts[name]:
            uses = ["shared"] + sorted(contexts[name] - SHARED)
        rows.append(f"| `{name}` | {owns[name]} | {', '.join(uses) or '–'} |")
    return "\n".join(rows)


def layer_table():
    """ARCHITECTURE.md's table of the game crate's layers, from the lists above."""
    rows = ["| Layer | Modules |", "|---|---|"]
    for name, modules in (
        ("State and use cases", STATE_LAYER),
        ("Adapters", ADAPTERS),
        ("Presentation", PRESENTATION),
        ("Support & tools", SHELL_SUPPORT),
    ):
        # The state layer's order is its rule: bottom to top.
        listed = modules if modules is STATE_LAYER else sorted(modules)
        rows.append(f"| {name} | {', '.join(f'`{m}`' for m in listed)} |")
    return "\n".join(rows)


def between(text, begin, end):
    try:
        start = text.index(begin) + len(begin)
        return text[start:text.index(end, start)].strip("\n")
    except ValueError:
        return None


def architecture_violations(architecture=ARCHITECTURE):
    if not architecture.exists():
        return
    table = between(architecture.read_text(), LAYERS_BEGIN, LAYERS_END)
    if table is None:
        yield f"{architecture.name}: the layer table markers are missing"
    elif table != layer_table():
        yield (f"{architecture.name}: the layer table is out of date; run "
               "tools/dev/check-architecture.py --write-context-table")


def spec_table(text):
    """The text between the spec's table markers, or None if they are missing."""
    try:
        start = text.index(TABLE_BEGIN) + len(TABLE_BEGIN)
        return text[start:text.index(TABLE_END, start)].strip("\n")
    except ValueError:
        return None


def packaging_bake_violations(
    packaging_root=ROOT.parent / "packaging",
    bakers_root=ROOT.parent / "tools" / "bakers",
):
    """Spec §20: non-test Python scripts under `packaging/` and `tools/bakers/` share
    `timefly_bake.log.@traced` on every public top-level function, matching `test_log.py`."""
    scripts = []
    for base in (packaging_root, bakers_root):
        if base and base.exists():
            scripts.extend(
                p for p in sorted(base.rglob("*.py"))
                if not p.name.startswith("test_") and "__pycache__" not in p.parts
            )
    repo_root = ROOT.parent
    for path in scripts:
        try:
            label = path.relative_to(repo_root).as_posix()
        except ValueError:
            label = f"{path.parent.name}/{path.name}"
        tree = ast.parse(path.read_text(), filename=str(path))
        imports_traced = any(
            isinstance(node, ast.ImportFrom)
            and node.module == "timefly_bake.log"
            and any(alias.name == "traced" for alias in node.names)
            for node in tree.body
        )
        if not imports_traced:
            yield f"{label}: must import `traced` from timefly_bake.log (spec §20)"
        for node in tree.body:
            if not isinstance(node, ast.FunctionDef) or node.name.startswith("_"):
                continue
            decorated = any(
                (isinstance(d, ast.Name) and d.id == "traced")
                or (isinstance(d, ast.Attribute) and d.attr == "traced")
                for d in node.decorator_list
            )
            if not decorated:
                yield f"{label}: public function `{node.name}` needs @traced (spec §20)"


# A script of `packaging/` or `tools/` named by its path from the repository root, or by a link up to it.
SCRIPT_PATH = re.compile(r"(?<![\w/.-])(?:\.\./)*((?:packaging|tools)/[\w./-]*\w\.(?:py|sh|mjs))\b")


def script_path_violations(repo_root=ROOT.parent):
    """Every script a README, a script or a source comment names must exist, so that the commands
    the documents give still run after a script moves. docs/ is left out: its plans and reports
    describe the repository as it was."""
    files = [repo_root / "README.md", repo_root / "ARCHITECTURE.md"]
    for folder, suffixes in (
        ("data", {".md"}), ("packaging", {".md", ".py", ".sh"}), ("tools", {".md", ".py", ".sh", ".mjs"}),
        ("crates", {".md", ".rs"}),
    ):
        for directory, below, names in os.walk(repo_root / folder):
            below[:] = sorted(d for d in below if d not in {"node_modules", "__pycache__", "target", "assets", ".venv", "raw"})
            files.extend(Path(directory) / name for name in sorted(names) if Path(name).suffix in suffixes)
    for path in files:
        # This file's own examples name scripts that don't exist.
        if not path.is_file() or path.resolve() == Path(__file__).resolve():
            continue
        for number, line in enumerate(path.read_text().splitlines(), 1):
            for named in SCRIPT_PATH.findall(line):
                if not (repo_root / named).is_file():
                    yield f"{path.relative_to(repo_root).as_posix()}:{number}: names {named}, which doesn't exist"


# A link to a file of the repository: a path with a folder and an ending, not a URL or an example.
LINK = re.compile(r"\]\((?!\w+:|[#/<])([^)\s#,]+/[^)\s#,]*\.\w+)(?:#[^)]*)?\)")


def ignored(path):
    """Whether Git ignores `path`: a downloaded table, which a fresh clone doesn't have yet."""
    return subprocess.run(["git", "check-ignore", "-q", str(path)], cwd=ROOT.parent,
                          capture_output=True).returncode == 0


def link_violations(repo_root=ROOT.parent, ignored=ignored):
    """Every file the architecture guide or a README links to must exist, or be one of the tables
    that packaging/fetch_tables.py downloads."""
    for path in (repo_root / "README.md", repo_root / "ARCHITECTURE.md", *sorted((repo_root / "data").rglob("README.md"))):
        if not path.is_file():
            continue
        for number, line in enumerate(path.read_text().splitlines(), 1):
            for link in LINK.findall(line):
                if not (path.parent / link).exists() and not ignored(path.parent / link):
                    yield f"{path.relative_to(repo_root).as_posix()}:{number}: links to {link}, which doesn't exist"


def spec_violations(spec=SPEC, contexts=CONTEXTS, owns=OWNS):
    for name in sorted(contexts.keys() - owns.keys()):
        yield f"context {name} has no OWNS entry for the spec §19 table"
    for name in sorted(owns.keys() - contexts.keys()):
        yield f"OWNS lists {name}, which is not a context"
    if contexts.keys() != owns.keys():
        return
    table = spec_table(spec.read_text())
    if table is None:
        yield f"{spec.name}: the §19 context table markers are missing"
    elif table != context_table(contexts, owns):
        yield (f"{spec.name}: the §19 context table is out of date; run "
               "tools/dev/check-architecture.py --write-context-table")


def write_context_table(spec=SPEC, architecture=ARCHITECTURE):
    """Rewrites the generated tables: spec §19's contexts and ARCHITECTURE.md's layers."""
    for path, begin, end, table in (
        (spec, TABLE_BEGIN, TABLE_END, context_table()),
        (architecture, LAYERS_BEGIN, LAYERS_END, layer_table()),
    ):
        text = path.read_text()
        start = text.index(begin) + len(begin)
        stop = text.index(end, start)
        path.write_text(text[:start] + "\n" + table + "\n" + text[stop:])


def check_negative_examples():
    """Exercise the scanner against tiny fixtures, independent of the real source tree."""
    from tempfile import TemporaryDirectory
    assert absolute_siblings("use super::ships::Hull;", 1) == "use crate::ships::Hull;"
    assert absolute_siblings("use super::ships::Hull;", 2) == "use super::ships::Hull;"
    assert absolute_siblings("mod m { use super::super::ships; }", 1) == "mod m { use crate::ships; }"
    with TemporaryDirectory() as temp:
        core, app, lm = Path(temp) / "core", Path(temp) / "app", Path(temp) / "landmarks"
        wl = Path(temp) / "wildlife"
        st = Path(temp) / "settlement"
        wg = Path(temp) / "worldgen"
        wk = Path(temp) / "worker"
        for root in (core, app, lm, wl, st, wg, wk):
            (root / "src").mkdir(parents=True)
        (core / "src/hydrology.rs").write_text("use crate::settlement::Tier;")
        (core / "src/flight.rs").write_text("use crate::settlement::sites::SiteOrigin;")
        (app / "src/application.rs").write_text("use crate::ui::position;")
        (wg / "src/generate").mkdir()
        (wg / "src/fine.rs").write_text("thread_local! { static F: RefCell<u8> = RefCell::new(0); }")
        (wg / "src/lib.rs").write_text("fn run() { info!(\"generated\"); }")
        (app / "src/other.rs").write_text(
            "fn step(time: ResMut<GlobeTime>) { world.resource_mut::<FlyState>(); }"
        )
        (core / "src/culture.rs").write_text(
            "use crate::{geo::GeoDir, vegetation::{kinds, place::PlantField}, settlement::Tier};"
        )
        (core / "src/spatial.rs").write_text("use crate::vegetation as wg; use wg::place;")
        (core / "src/aviation.rs").write_text(
            "static CACHE: Mutex<Vec<u8>> = Mutex::new(Vec::new()); "
            "fn bad() { tracing::warn!(\"nope\"); } "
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
        (app / "src/time.rs").write_text("use crate::water::WaterScene;")
        (app / "src/flight_input").mkdir()
        (app / "src/flight_input/keys.rs").write_text(
            "use crate::{application::view, navigation::Navigation}; use super::super::fly_camera::FlyState; "
            "#[cfg(test)] mod tests { use crate::session::snapshot; }"
        )
        (app / "src/data.rs").write_text("use crate::water::WaterScene;")
        (app / "src/dates.rs").write_text(
            "fn shown(age: f64, age_years: f64) -> f64 { "
            "f64::from(PRESENT_YEAR_CE - 1500) + f64::from(PRESENT_YEAR_CE) - age_years } "
            "const BRICK_FROM: f64 = 157.0; const LAMPS_CE: [f64; 2] = [1950.0, 1990.0]; "
            "const TILE_FROM: YearsBp = YearsBp(157.0); const FADE_FROM: f64 = 3.0; "
            "fn a(year: YearCe) -> bool { year.0 >= 1950.0 || (1800.0..1900.0).contains(&year.0) || year > YearCe(1.0) }"
        )
        (core / "src/landmarks.rs").write_text(
            "pub struct Site { pub from_year: i32, until_year: Option<i32> } "
            "fn at(age: YearsBp, year_ce: f64, year: f64, made_ce: i32, lead_years: f64) -> i32 { let y = age.calendar_year().round() as i32; "
            "f64::from(PRESENT_YEAR_CE) - 3.0; PRESENT_YEAR_CE as f64 - 3.0; y } "
            "#[cfg(test)] mod tests { fn t(year: i32) {} }"
        )
        (app / "src/railways.rs").write_text(
            "fn active(year: i32) -> bool { true } "
            "fn now(s: YearsBp) -> i32 { s.calendar_year().floor() as i32 } "
            "use crate::{terrain::Scene, bench::region::RegionBench};"
        )
        (app / "src/landmarks").mkdir()
        (app / "src/landmarks/towers.rs").write_text(
            "fn tower(p: &Map<String, Value>) { let h = s.params[\"height_m\"]; s.params.get(\"x\"); } "
            "#[cfg(test)] mod tests { fn t(p: &Map<String, Value>) {} }"
        )
        (app / "src/landmarks/blocks.rs").write_text("fn site(b: &Map<String, Value>) {}")
        (lm / "src/towers.rs").write_text(
            "fn tower(p: &Map<String, Value>) { let h = s.params[\"height_m\"]; s.params.get(\"x\"); } "
            "#[cfg(test)] mod tests { fn t(p: &Map<String, Value>) {} }"
        )
        (lm / "src/blocks.rs").write_text("fn site(b: &Map<String, Value>) {}")
        (lm / "src/eye.rs").write_text(
            "#[derive(Component, Clone)] pub struct Motion; "
            "fn animate(time: Res<Time>, q: Query<&mut Transform>) {} "
            "fn add(meshes: &mut Assets<Mesh>) {} "
            "#[cfg(test)] mod tests { fn t(q: Query<&A>) {} }"
        )
        (lm / "src/dated.rs").write_text(
            "const TOPPED: i32 = 1970; fn keep(m: &mut Model, year: CalendarYear, y: f32) { "
            "if year >= 1685 && y < 360.0 { wings(m); } if (1806..1814).contains(&year) { bare(m); } "
            "if year < CalendarYear(1134) { early(m); } }"
        )
        (wl / "src/table.rs").write_text(
            "pub struct TableError(pub String); "
            "fn parse(t: &str) -> Result<Vec<(u8, String)>, String> { x } "
            "fn names() -> Result<HashMap<u8, String>, Fault> { x } "
            "#[cfg(test)] mod tests { fn t() -> Result<(), String> { x } }"
        )
        (wk / "src/lib.rs").write_text("fn setup() -> Result<(), String> { x }")
        (lm / "src/ages.rs").write_text("fn shown(age: f64, survey_year: Option<f32>) -> f64 { age }")
        (app / "src/args.rs").write_text("use crate::diagnostics::probe;")
        (app / "src/diagnostics").mkdir()
        (app / "src/diagnostics/probe.rs").write_text("use crate::args::LaunchArgs;")
        for name in ("chairs", "tables"):
            (app / f"src/{name}.rs").write_text(
                "#[derive(Resource, Default)] struct Legs; fn count(l: ResMut<Legs>, t: ResMut<Tally>) {}"
            )
        (app / "src/tally.rs").write_text(
            "#[derive(Resource)] pub struct Tally(u8); #[derive(Resource)] pub struct Lone; "
            "fn start(app: &mut App, l: ResMut<Lone>) { app.insert_resource(crate::tally::Tally::new()); }"
        )
        (wk / "src/shelf.rs").write_text("static KEPT: Mutex<u8> = Mutex::new(0);")
        mt = Path(temp) / "materials"
        (mt / "src").mkdir(parents=True)
        (mt / "src/glass.rs").write_text("fn shader() { std::fs::read(p); }")
        (app / "src/mat.rs").write_text("fn paint(m: ResMut<Assets<TerrainMaterial>>) {}")
        (app / "src/cfg_all.rs").write_text(
            "#[cfg(all(test, not(target_arch = \"wasm32\")))] mod tests { fn t() { std::fs::write(p, b); } }"
        )
        (lm / "src/impure.rs").write_text(
            "static X: Mutex<u8> = Mutex::new(0); fn f() { warn!(\"loud\"); }"
        )
        (wl / "src/herd.rs").write_text(
            "fn graze(q: Query<&mut Transform>) {} "
            "#[cfg(test)] mod tests { fn t(q: Query<&A>) {} }"
        )
        (wl / "src/herd_tests.rs").write_text("fn t(mut commands: Commands) {}")
        (st / "src/kit.rs").write_text("fn place(mut commands: Commands, kits: Res<Kits>) {}")
        (st / "src/kit_tests.rs").write_text("fn t(q: Query<&Transform>) {}")
        (app / "src/fat.rs").write_text(
            "fn sync(mut commands: Commands, q: Query<&A>) { "
            + "if a && b { x?; } " * 15
            + "let s = \"if if if if\"; /* if if */ } "
            "fn lean(q: Query<&A>) { if a { } }"
        )
        (app / "src/ships.rs").write_text("use super::cloud::Cloud;")
        (app / "src/cloud").mkdir()
        (app / "src/cloud/mod.rs").write_text("mod bank;")
        (app / "src/cloud/bank.rs").write_text("use super::super::plants::{Tree, Leaf};")
        (app / "src/plants.rs").write_text("use crate::ships::Hull;")
        (app / "src/airports.rs").write_text("use crate::art::Palette;")
        (app / "src/art.rs").write_text("fn hangar() -> crate::airports::Hangar { todo!() }")
        (app / "src/scene.rs").write_text("use crate::ships::Hull;")
        (core / "src/settlement/city").mkdir(parents=True)
        (core / "src/settlement/city/mod.rs").write_text("pub mod fabric; pub use fabric::grain;")
        (core / "src/settlement/city/fabric.rs").write_text("use super::super::sites::Site;")
        (core / "src/settlement/sites.rs").write_text(
            "fn s() { super::city::grain(); super::city::fabric::layout(); } "
            "#[cfg(test)] mod tests { use crate::settlement::city::fabric::layout; }"
        )
        (app / "src/terrain").mkdir()
        (app / "src/terrain/patches.rs").write_text(
            "fn plan() { debug!(\"traced\"); bevy::log::warn!(\"loud\"); } "
            "#[cfg(test)] mod tests { fn t() { info!(\"test\"); } }"
        )
        (app / "src/terrain/events.rs").write_text("fn log(e: &E) { info!(\"logged\"); }")
        (app / "src/sky.rs").write_text(
            "fn glow(fly: Res<FlyState>) {} fn lost(s: LoadState) { if let LoadState::Failed(e) = s {} } #[cfg(test)] mod tests { fn t(f: FlyState) {} }"
        )
        (app / "src/braces.rs").write_text(
            "#[cfg(test)] mod tests { fn t() { let open = \"{\"; let c = '{'; /* { */ } } "
            "fn go(next: ResMut<NextState< crate::region::RegionState >>) {}"
        )
        (app / "src/region.rs").write_text("use crate::ui::TEXT_COLOR;")
        (app / "src/loader.rs").write_text(
            "impl AssetLoader for Bare { async fn load(&self) -> R { parse(b) } }"
        )
        (app / "src/traced.rs").write_text(
            "impl AssetLoader for Traced { #[instrument(err)] async fn load(&self) -> R { x } }"
        )
        (app / "src/read.rs").write_text(
            "fn step(state: Res<FlyState>) {} fn load() { std::fs::read_to_string(p); } "
            "fn get(a: &Agent) { a.get(url).call(); } "
            "#[tracing::instrument(err)] fn kept() { std::fs::read(p); }"
        )
        (app / "src/write.rs").write_text(
            "fn save() { std::fs::write(p, b); } "
            "#[tracing::instrument(err)] fn kept() { std::fs::write(p, b); }"
        )
        (app / "src/plugin.rs").write_text(
            "impl Plugin for BarePlugin { fn build(&self, app: &mut App) {} } "
            'impl Plugin for LoggedPlugin { #[tracing::instrument(name = "LoggedPlugin::build", skip_all)] '
            'fn build(&self, app: &mut App) {} } '
            'impl Plugin for Nameless { #[instrument(skip_all)] fn build(&self, app: &mut App) {} }'
        )
        (wg / "src/generate/fine.rs").write_text(
            "static FINE: Mutex<u8> = Mutex::new(0); use std::{fs as files, time::Instant as Clock}; "
            "fn run() { let _ = Clock::now(); files::read(path); rand::rng(); } "
            "#[cfg(test)] mod tests { fn t() { std::env::var(key); } }"
        )
        (app / "src/event.rs").write_text(
            "#[derive(Message, Debug)] pub struct Lost; "
            "#[derive(Message, Debug)] pub struct Logged; "
            "fn build(app: &mut App) { app.add_domain_event::<Logged>(); app.init_state::<Mode>(); }"
        )
        expected = {
            "plugin.rs: BarePlugin::build needs a named #[instrument] with skip_all (spec §20)",
            "plugin.rs: Nameless::build needs a named #[instrument] with skip_all (spec §20)",
            "generate/fine.rs uses std::fs in pure code; supply inputs from the shell",
            "generate/fine.rs uses Instant::now in pure code; supply inputs from the shell",
            "generate/fine.rs uses rand::rng in pure code; supply inputs from the shell",
            *(
                f"flight_input/keys.rs imports {target}, which is above it in the state layer; move what they share into application"
                for target in ("fly_camera", "navigation")
            ),
            "table.rs: `struct TableError(pub String)` is an error as text; give it a type",
            "table.rs: `Result<Vec<(u8, String)>, String>` is an error as text; give it a type",
            "timefly_worker/lib.rs: `Result<(), String>` is an error as text; give it a type",
            "culture.rs cannot import settlement",
            "culture.rs cannot import vegetation",
            "spatial.rs cannot import vegetation",
            "aviation.rs holds mutable state (Mutex); pure core code keeps none",
            "aviation.rs logs in pure core (tracing::warn!); return data to the shell instead",
            "scope.rs must use the application writer for GlobeFlightState",
            "alias.rs must use the application writer for FlyState",
            "direct.rs must use the application writer for GlobeTime",
            "direct.rs must use the application writer for FlyPlacements",
            "braces.rs must use the application writer for NextState<RegionState>",
            "hydrology.rs cannot import settlement",
            "flight.rs cannot import settlement",
            "fine.rs holds mutable state (RefCell); pure core code keeps none",
            "fine.rs holds mutable state (thread_local!); pure core code keeps none",
            "lib.rs logs in pure core (info!); return data to the shell instead",
            "application.rs cannot import ui",
            "other.rs must use the application writer for GlobeTime",
            "other.rs must use the application writer for FlyState",
            "region.rs cannot import ui",
            "time.rs (state) cannot import water (presentation)",
            "data.rs (adapter) cannot import water (presentation)",
            "dates.rs: `age: f64` should be a YearsBp (or YearsBp::date)",
            "dates.rs: `age_years: f64` should be a YearsBp (or YearsBp::date)",
            "dates.rs: `PRESENT_YEAR_CE -` should be a YearsBp (or YearsBp::date)",
            "dates.rs: `f64::from(PRESENT_YEAR_CE) -` should be a YearsBp (or YearsBp::date)",
            "dates.rs: `const BRICK_FROM: f64 = 157` should be a YearCe, CalendarYear or YearsBp",
            "dates.rs: `const LAMPS_CE: [f64` should be a YearCe, CalendarYear or YearsBp",
            "dates.rs: `year.0 >= 1950.0` compares a date with a plain number; give the number its type",
            "dates.rs: `.contains(&year.0)` compares a date with a plain number; give the number its type",
            "loader.rs: Bare::load needs #[instrument] (spec §20)",
            "write.rs: std::fs::write outside storage needs an #[instrument]ed fn",
            "read.rs: std::fs::read_to_string (a read or download) needs an #[instrument]ed fn",
            "read.rs: .get(url).call() (a read or download) needs an #[instrument]ed fn",
            "event.rs: domain event Lost must be registered through DiagnosticsAppExt",
            "event.rs: state Mode must be registered through DiagnosticsAppExt::add_logged_state",
            "landmarks.rs: `from_year: i32` should be a CalendarYear (YearsBp::year)",
            "landmarks.rs: `until_year: Option<i32` should be a CalendarYear (YearsBp::year)",
            "landmarks.rs: `calendar_year().round() as i32` should be a CalendarYear (YearsBp::year)",
            "landmarks.rs: `f64::from(PRESENT_YEAR_CE) -` should be a YearsBp (or YearsBp::date)",
            "railways.rs: `year: i32` should be a CalendarYear (YearsBp::year)",
            "railways.rs: `calendar_year().floor() as i32` should be a CalendarYear (YearsBp::year)",
            "railways.rs cannot import bench; a bench drives the game, the game never reads it",
            "presentation cycle through cloud, plants, ships",
            "presentation modules airports and art import each other; move what they share into scene",
            "scene imports ships; the shared module imports no feature (move the piece into it)",
            "sky.rs reads FlyState; read the fly through application::flight::FlyEye",
            "sky.rs reads a load's failure itself; use asset_retry (load_step, WaitedLoad, LateLoads)",
            "terrain/patches.rs logs by hand (bevy::log::warn!); send a domain event with its own logger",
            "settlement/sites.rs reaches into city::fabric; use the names settlement::city re-exports",
            "landmarks/towers.rs: `Map<String, Value>` reads landmark params untyped; build from the core's Params",
            "landmarks/towers.rs: `.params[` reads landmark params untyped; build from the core's Params",
            "landmarks/towers.rs: `.params.get(` reads landmark params untyped; build from the core's Params",
            "timefly_landmarks/towers.rs: `Map<String, Value>` reads landmark params untyped; build from the core's Params",
            "timefly_landmarks/towers.rs: `.params[` reads landmark params untyped; build from the core's Params",
            "timefly_landmarks/towers.rs: `.params.get(` reads landmark params untyped; build from the core's Params",
            "timefly_landmarks/eye.rs uses the ECS (#[derive(Component); spawn in the shell's landmarks",
            "timefly_landmarks/eye.rs uses the ECS (Res<); spawn in the shell's landmarks",
            "timefly_landmarks/eye.rs uses the ECS (Query<); spawn in the shell's landmarks",
            "timefly_landmarks/eye.rs uses the ECS (Assets<); spawn in the shell's landmarks",
            "impure.rs holds mutable state (Mutex); pure core code keeps none",
            "impure.rs logs in pure core (warn!); return data to the shell instead",
            "landmarks.rs: `year_ce: f64` should be a YearCe or CalendarYear",
            "landmarks.rs: `year: f64` should be a YearCe or CalendarYear",
            "landmarks.rs: `PRESENT_YEAR_CE as f64 -` should be a YearsBp (or YearsBp::date)",
            "landmarks.rs: `made_ce: i32` should be a YearCe or CalendarYear",
            "mat.rs must use the application writer for Assets<TerrainMaterial>",
            "Tally is written by chairs.rs, tables.rs, tally.rs; leave it one writer, or list them in WRITERS with the reason",
            "timefly_worker/shelf.rs holds mutable state (Mutex); keep it in the shell",
            "timefly_materials/glass.rs uses std::fs in pure code; supply inputs from the shell",
            "SHELL_SUPPORT cycle through args, diagnostics",
            *(
                f"dated.rs: `{raw}` dates a landmark in code; name a phase or a Feature in data/landmarks"
                for raw in ("const TOPPED: i32 = 1970", "year >= 1685", "(1806..1814).contains(&", "CalendarYear(1134")
            ),
            "ages.rs: `age: f64` should be a YearsBp (or YearsBp::date)",
            "ages.rs: `survey_year: Option<f32` should be a YearCe or CalendarYear",
            "timefly_wildlife/herd.rs uses the ECS (Query<); spawn in the shell's wildlife",
            "timefly_settlement/kit.rs uses the ECS (Commands); spawn in the shell's settlement",
            "timefly_settlement/kit.rs uses the ECS (Res<); spawn in the shell's settlement",
            "fat.rs: system sync has 45 branches; gather, decide in a tested fn, apply (at most 40)",
        }
        actual = set(violations(
            core, app, flow_root=None, check_shell_modules=False, landmarks_root=lm, wildlife_root=wl,
            settlement_root=st, worldgen_root=wg, worker_root=wk, materials_root=mt,
        ))
        if actual != expected:
            sys.exit(f"Architecture check fixture mismatch: {actual ^ expected}")
        knot = [
            ("timefly_core", Path("farms/mod.rs"), "pub mod barns; use crate::farms::barns::Barn;"),
            ("timefly_core", Path("farms/barns.rs"), "use super::fields::Row; use crate::geo::x;"),
            ("timefly_core", Path("farms/fields.rs"), "use crate::farms::mills::Mill;"),
            ("timefly_core", Path("farms/mills/mod.rs"), "mod stone;"),
            ("timefly_core", Path("farms/mills/stone.rs"), "use super::super::barns::Barn; use super::fields;"),
            ("timefly_core", Path("farms/wells.rs"), "use super::barns::Barn;"),
        ]
        if dict(knots(knot)) != {"timefly_core/farms": ["barns", "fields", "mills"]}:
            sys.exit(f"Architecture check fixture mismatch (knots): {dict(knots(knot))}")
        sizes = dict(knots(knot))
        if list(knot_violations(sizes, {"timefly_core/farms": 3})) or not list(knot_violations(sizes, {"timefly_core/farms": 2})):
            sys.exit("Architecture check fixture mismatch: a knot is held at the wrong size")
        unclassified = Path(temp) / "unclassified"
        (unclassified / "src").mkdir(parents=True)
        (unclassified / "src/mystery.rs").write_text("pub fn x() {}")
        got = list(violations(core, unclassified, flow_root=None, check_shell_modules=True))
        if "shell module mystery needs a layer entry (STATE_LAYER/ADAPTERS/PRESENTATION/SHELL_SUPPORT)" not in got:
            sys.exit(f"Architecture check fixture mismatch: unclassified shell module passed: {got}")
        pkg = Path(temp) / "packaging"
        pkg.mkdir()
        (pkg / "bake_demo.py").write_text("def run():\n    pass\n")
        bakers = Path(temp) / "tools" / "bakers"
        bakers.mkdir(parents=True)
        (bakers / "helper.py").write_text("def work():\n    pass\n")
        pkg_got = set(packaging_bake_violations(pkg, bakers))
        pkg_expected = {
            "packaging/bake_demo.py: must import `traced` from timefly_bake.log (spec §20)",
            "packaging/bake_demo.py: public function `run` needs @traced (spec §20)",
            "bakers/helper.py: must import `traced` from timefly_bake.log (spec §20)",
            "bakers/helper.py: public function `work` needs @traced (spec §20)",
        }
        if pkg_got != pkg_expected:
            sys.exit(f"Architecture check fixture mismatch (packaging): {pkg_got ^ pkg_expected}")
        (Path(temp) / "README.md").write_text(
            "Run `python3 packaging/bake_demo.py`, then `tools/dev/moved.sh`.\n"
            "See [the baker](../tools/bakers/helper.py) and https://example.com/tools/elsewhere.py.\n"
        )
        named = list(script_path_violations(Path(temp)))
        if named != ["README.md:1: names tools/dev/moved.sh, which doesn't exist"]:
            sys.exit(f"Architecture check fixture mismatch (script paths): {named}")
        (Path(temp) / "README.md").write_text(
            "[a](packaging/bake_demo.py) [b](packaging/gone.py#L3) [c](https://example.com/x/y.py) [d](#here) [e](1.5,2.5) [f](data/fetched.bin)\n"
        )
        linked = list(link_violations(Path(temp), lambda path: path.name == "fetched.bin"))
        if linked != ["README.md:1: links to packaging/gone.py, which doesn't exist"]:
            sys.exit(f"Architecture check fixture mismatch (links): {linked}")
        spec = Path(temp) / "spec.md"
        small, owns = {"geo": set(), "region": {"geo"}}, {"geo": "frames", "region": "kernel"}
        spec.write_text(f"x\n{TABLE_BEGIN}\n| stale |\n{TABLE_END}\n")
        stale = ["spec.md: the §19 context table is out of date; run "
                 "tools/dev/check-architecture.py --write-context-table"]
        if list(spec_violations(spec, small, owns)) != stale:
            sys.exit("Architecture check fixture mismatch: a stale spec table passed")
        spec.write_text(f"x\n{TABLE_BEGIN}\n{context_table(small, owns)}\n{TABLE_END}\n")
        if list(spec_violations(spec, small, owns)):
            sys.exit("Architecture check fixture mismatch: a current spec table failed")
        if list(spec_violations(spec, small, {"geo": "frames"})) != [
            "context region has no OWNS entry for the spec §19 table"
        ]:
            sys.exit("Architecture check fixture mismatch: a context without OWNS passed")
        prop_crates = Path(temp) / "prop_crates"
        (prop_crates / "demo/src").mkdir(parents=True)
        (prop_crates / "demo/src/active.rs").write_text("proptest! { }")
        (prop_crates / "demo/proptest-regressions").mkdir(parents=True)
        (prop_crates / "demo/proptest-regressions/active.txt").write_text("cc deadbeef\n")
        (prop_crates / "demo/proptest-regressions/orphan.txt").write_text("cc deadbeef\n")
        prop_got = list(proptest_regression_violations(prop_crates))
        prop_expected = [
            "demo/proptest-regressions/orphan.txt: orphaned proptest regression file (demo/src/orphan.rs missing or has no proptest)"
        ]
        if prop_got != prop_expected:
            sys.exit(f"Architecture check fixture mismatch (proptest): {prop_got} != {prop_expected}")
        magic_core = Path(temp) / "magic_core"
        (magic_core / "src").mkdir(parents=True)
        (magic_core / "src/a.rs").write_text('const MAGIC: &[u8; 4] = b"TFX1";')
        (magic_core / "src/b.rs").write_text('const MAGIC: &[u8; 4] = b"TFX1";')
        (magic_core / "src/c.rs").write_text('const MAGIC: &[u8; 4] = b"TFO1";')
        magic_got = list(magic_header_violations(magic_core, {"TFO1": {"c.rs", "gone.rs"}}))
        magic_expected = [
            "binary magic header 'TFX1' collides across a.rs, b.rs; pick an unused TF* tag",
            "LEGACY_MAGIC_COLLISIONS['TFO1'] no longer collides (['c.rs', 'gone.rs']); remove it",
        ]
        if magic_got != magic_expected:
            sys.exit(f"Architecture check fixture mismatch (magic): {magic_got} != {magic_expected}")


def proptest_regression_violations(crates_root=ROOT):
    """Every checked-in proptest regression file must correspond to an existing .rs file
    containing a `proptest!` block or `TestRunner::new` so moved seeds are never silently dropped."""
    files = sorted(set(
        list(crates_root.glob("**/proptest-regressions/**/*.txt"))
        + list(crates_root.glob("**/*.proptest-regressions"))
    ))
    for rf in files:
        if not rf.is_file():
            continue
        rel = rf.relative_to(crates_root)
        if rf.suffix == ".proptest-regressions":
            src = rf.with_suffix(".rs")
        else:
            parts = rel.parts
            crate = parts[0]
            idx = parts.index("proptest-regressions")
            inner = Path(*parts[idx + 1:]).with_suffix(".rs")
            src = crates_root / crate / "src" / inner
        has_prop = False
        if src.is_file():
            text = src.read_text()
            has_prop = "proptest!" in text or "TestRunner::new" in text
        if not has_prop:
            src_label = src.relative_to(crates_root).as_posix()
            yield f"{rel.as_posix()}: orphaned proptest regression file ({src_label} missing or has no proptest)"


MAGIC_HEADER = re.compile(r'\bconst\s+\w*MAGIC\w*\s*:\s*&\s*\[\s*u8\s*(?:;\s*\d+\s*)?\]\s*=\s*b"(TF[^"]+)"')
# Existing binary header collisions kept until their pinned files in time-fly-data are migrated.
# (`TFC2` also collides in tools/bake/timefly_bake/{canal_sources,coastmask}.py, outside const MAGIC.)
LEGACY_MAGIC_COLLISIONS = {
    "TFC1": {"hydrology/coastmask/cities.rs", "landmarks/canals.rs"},
    "TFH1": {"hydrology/coastmask.rs", "vegetation/tree_heights.rs"},
    "TFI1": {"hydrology/coastmask.rs", "region/glaciers.rs"},
    "TFS1": {"hydrology/lakemap.rs", "region/shore.rs"},
}


def magic_header_violations(core_root=CORE, legacy=None):
    """Refuse new TF* binary magic-header collisions in timefly_core and ratchet down legacy ones."""
    legacy = LEGACY_MAGIC_COLLISIONS if legacy is None else legacy
    by_magic = {}
    for path in sorted((core_root / "src").rglob("*.rs")):
        relative = path.relative_to(core_root / "src")
        if "tests" in relative.parts or path.stem in ("tests", "testkit", "fixtures"):
            continue
        source = production(path)
        for match in MAGIC_HEADER.finditer(source):
            by_magic.setdefault(match.group(1), set()).add(relative.as_posix())
    for magic, files in sorted(by_magic.items()):
        if len(files) > 1 and legacy.get(magic) != files:
            yield (
                f"binary magic header {magic!r} collides across {', '.join(sorted(files))}; "
                "pick an unused TF* tag"
            )
    for magic, expected in sorted(legacy.items()):
        actual = by_magic.get(magic, set())
        if len(actual) <= 1:
            yield f"LEGACY_MAGIC_COLLISIONS[{magic!r}] no longer collides ({sorted(expected)}); remove it"


if __name__ == "__main__":
    if "--context-table" in sys.argv:
        print(context_table())
        sys.exit()
    if "--write-context-table" in sys.argv:
        write_context_table()
    errors = (list(violations()) + list(spec_violations()) + list(architecture_violations())
              + list(packaging_bake_violations()) + list(script_path_violations()) + list(link_violations())
              + list(proptest_regression_violations()) + list(magic_header_violations()))
    if errors:
        sys.exit("\n".join(errors))
    check_negative_examples()
    print("Time Fly dependency and write boundaries checked")
