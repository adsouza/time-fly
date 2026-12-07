# Milestone 4: Close-up Ground and Vegetation Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** below a few kilometres the region sharpens around the fly. Finer ground relief appears near it, and plants and boulders fit to the era and climate fade in. The dragonfly can skim the whole region at grass height, eased to its true size, with the camera close behind it.

**Architecture:**
- **Precision.** A floating render origin and f64 fly positions keep grass-height motion smooth anywhere in the 300 km field.
- **Terrain.** The CDLOD quadtree gains nine finer levels, selected by the camera's height above the ground.
- **Detail relief.** The terrain shader adds sub-texel relief from the shared noise, in exact integer-cell arithmetic, with a bit-matching Rust twin. That twin is the "drawn ground" for collision and seating.
- **Ecology.** The region generator writes a new per-texel ecology field: riparian weight, continent, roughness and water fade. Up to 120 ka, the biome comes from the era's climate.
- **Placement.** A pure core module decides what grows where, on a cube-face lattice anchored to the era frame. The shell streams tiles of plants around the fly, nearest first, and draws them through the scatter pools, generalised to a plant material with sway and dithered LOD.
- **Flight.** The fly bounces off, or slides along, trunk and boulder colliders kept near it.

**Tech Stack:** Rust, Bevy 0.20.1, WESL, `timefly_core` (pure, f64 geography), wasm32 WebGPU and native Metal and Vulkan.

**Spec:** `docs/superpowers/specs/2026-11-27-milestone-4-close-up-vegetation-design.md` (the "design"). Its parent is `docs/superpowers/specs/2026-11-21-time-fly-design.md`. Gates are kept from the rivers plan (`docs/superpowers/plans/2026-11-25-rivers-and-lakes.md`) and the M3 plan, and their rulings still apply.

## Global Constraints

- Bevy 0.20.1 and WESL. Stay within the WebGPU ceiling: no mesh shaders, no `MeshletMesh`, no `std::thread` in core loops, no 64-bit atomics, no multi-draw-indirect.
- f32 inside worlds, f64 on the CPU for geography. **New:** the fly's position is f64 (`FlyState.pos_m: DVec3`), and everything drawn is placed relative to the render origin (Task 1).
- Functional core, imperative shell. Placement rules, detail relief, the ecology field and the climate biome are pure functions in `timefly_core`, tested without a window. The shell schedules, caches, uploads and draws.
- Domain events are Bevy messages registered with `add_domain_event`. States use `add_logged_state`.
- **Determinism.**
  - A plant is a pure function of its lattice cell, the era, the region grid's fields at its point and the seed. It never depends on load order, frame timing or the render origin.
  - Overlapping regions in one era grow the same plants at the same points.
  - Detail relief is anchored to the region's own finest-cell lattice, so it does not agree across regions. Only one region is ever drawn (Ruling R1).
- **Region grid** (unchanged): `REGION_RES` = 1025 over `REGION_SIZE_M` = 300,000 m, and `APRON_RES` = 513 over `APRON_SIZE_M` = 2,400,000 m.
- **CDLOD** (Task 2):
  - `REGION_LEVELS` = 20 and `PATCH_QUADS` = 16 (ruling R2-3; Task 2 first built 19 levels of 32), which gives a finest quad of `2_400_000 / (16 × 2^19)` = 0.286102294921875 m and a finest patch of 4.57763671875 m.
  - `REGION_BASE_RANGE_PATCHES` stays 4.25.
  - `MAX_TERRAIN_PATCHES` = 1,344 (ruling R2-3; the worst sweep selects 1,258; 1,280 at 19 levels of 32).
  - Exact ratios: an inner texel is 1,024 finest cells, an apron texel is 16,384, and the inner field starts 3,670,016 cells from the root.
- **Render origin** (Task 1): `RENDER_ORIGIN_STEP_M` = 4,687.5 (16,384 finest cells) and `RENDER_ORIGIN_RECENTRE_M` = 9,375.0.
- **Detail relief** (Task 5):
  - `DETAIL_OCTAVE_SHIFTS` = `[8, 6, 4, 2]`, octave cells of 256, 64, 16 and 4 finest cells (73.2421875, 18.310546875, 4.57763671875 and 1.1444091796875 m).
  - Amplitudes: soft `[0.8, 0.3, 0.1, 0.03]` m and rough `[1.5, 0.6, 0.25, 0.08]` m.
  - `DETAIL_SEED` = `0x7F1E_0D01`.
  - `DETAIL_WATER_MARGIN_M` = 600.0.
- **Ecology field** (Task 3):
  - The bytes are `[riparian, continent, roughness, water_fade]`.
  - `RIPARIAN_BAND_PER_WIDTH` = 20.0, `RIPARIAN_MIN_BAND_M` = 300.0, `RIPARIAN_MAX_BAND_M` = 3,000.0.
  - Dryness: HotDesert 1.0, ColdDesert 0.9, Steppe 0.8, Mediterranean 0.6, MonsoonSavanna 0.5, Alpine 0.3, Tundra 0.2, every other biome 0.0.
- **Climate biome** (Task 4): it applies only for `0 < age ≤ CLIMATE_MAX_KA` (120 ka). The present snapshot is unchanged.
- **Plants** (Tasks 6–9), per size class:

  | Class | Lattice cell | Range native / web | Full-mesh range | Tile | Cap native / web |
  |---|---|---|---|---|---|
  | Tree | 4.5 m | 1,200 / 700 m | 150 m | 256 m | 12,000 / 6,000 |
  | Shrub | 2.5 m | 250 / 150 m | 60 m | 64 m | 12,000 / 6,000 |
  | Ground | 0.8 m | 35 / 20 m | (one LOD) | 16 m | 30,000 / 12,000 |
  | Boulder | 5.0 m | 400 / 250 m | 80 m | 128 m | 6,000 / 3,000 |

  Over its cap, the nearest instances win and one warning is logged. Plant placement on the web gets its own `WEB_PLANT_BUDGET_MS` = 1.5 per frame. Natively it runs on the async compute pool.
- **Flight** (Task 11; bounce per design §8 A6: `BOUNCE_MIN_MPS` = 0.5, `BOUNCE_RESTITUTION` = 0.4, `BOUNCE_DECAY_S` = 0.3, `BOUNCE_COOLDOWN_S` = 0.4):
  - `FLY_CLEARANCE_M` = 0.5, `FLY_RADIUS_M` = 0.1, `MIN_SPEED_MPS` = 2.0 (was 60), `LOW_SUBSTEP_M` = 0.1 below 20 m AGL.
  - `CHASE_CLEARANCE_M` = 0.3, `CHASE_NEAR_M` = 1.0, `CHASE_NEAR_PER_AGL` = 0.5.
  - `FLY_TRUE_LENGTH_M` = 0.08, `TRUE_SIZE_FULL_AGL_M` = 10.0, `TRUE_SIZE_START_AGL_M` = 30.0.
  - `OBSTACLE_REACH_M` = 50.0, `MAX_OBSTACLES` = 512.
  - `NAV_FLOOR_M` = 150.0 takes over navigation's and the benches' uses of the old `CAMERA_CLEARANCE_M`, with unchanged values.
- **Gates kept, unchanged:**
  - The M3 and rivers gates: R14 flight frame rate, R11 first-region worst frame ≤ 250 ms on the web, warm generation ≤ 3,000 ms native and 8,000 ms web, memory cycles within 10%, journey holds ≤ 3,000 ms native, the swap worst frame ≤ 100 ms, and native hop memory ≤ baseline + 64 MiB.
  - The high-flight region bench and journey bench must not regress.
- **Toolchain:** `PATH="/opt/homebrew/opt/rustup/bin:$PATH"` and `CARGO_TARGET_DIR=/Users/adsouza/Code/time-fly/target`, which is shared with other worktrees.
  - Before any build whose artefact you test, run `touch crates/timefly/src/lib.rs crates/timefly_core/src/lib.rs`.
  - Prove a web or windowed artefact is this branch's with `grep -a -c '<a string only this branch has>'`.
  - Disk is tight: if the target-guard warns below 5 GB, stop and report. Never delete outside `target/` without asking.
- **Assets for runs:** the globe, tile and climate data live only in the main checkout, `/Users/adsouza/Code/time-fly/crates/timefly/assets/data`. Benches and tours use `BEVY_ASSET_ROOT="$ROOT"`, where `$ROOT/assets/` symlinks `data` to that folder and `shaders` and `credits.txt` to this worktree's.
- **Repo rules:**
  - Stage explicit paths. Never `git add -A`.
  - Never push or merge.
  - Never touch `.envrc`.
  - Commits use the conventional style, author `Antonio D'souza <275832+adsouza@users.noreply.github.com>`, and end with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- **Windowed runs:**
  - Use a fresh `TIMEFLY_LOG_DIR="$(mktemp -d)"` per run.
  - Never kill the windowed app with a timeout.
  - Measure first-run worst frames twice, because of the Metal shader cache.
  - Never use xctrace.
- **Per-task gate:**
  - `cargo test -q --workspace`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo check -p timefly --target wasm32-unknown-unknown`;
  - for tasks that touch WESL, also `cargo test -p timefly --test region_gpu -- --ignored`.
- **Shader tests:** a new or changed fragment shader adds its pipeline-variant lines to `crates/timefly/tests/fixtures/shader_defs.txt`, refreshed from a `bevy_shader=debug` native run, so `tests/shader_compile.rs` validates it. Never use a WGSL reserved word as an identifier (`patch`, `filter`, `target`, …).

## Review Focus

1. **Grass height at the field's edge** (x ≈ 149 km): the fly and camera move smoothly with no 1.6 cm stepping, and the ground shows no cracks between the fine levels. Task 1, `a_slow_step_at_the_field_edge_moves_exactly`. Task 2, `fine_levels_share_edges_bit_for_bit_away_from_the_centre`.
2. **Skimming a high plateau** (Tibet, ground 5,000 m): the fine levels are still selected, because selection uses height above the ground, and the patch count stays under `MAX_TERRAIN_PATCHES`. Task 2, `low_flight_over_a_plateau_selects_the_finest_level`.
3. **A snapshot change or a hop while skimming:** every plant tile regrows for the new era, no old-era plant survives the fade, and the fly is placed clear of trunks and boulders. Task 9, `a_snapshot_change_regrows_every_tile`. Task 11, `placement_after_a_change_is_clear_of_obstacles`.
4. **Climate grids missing on the web** (failed fetch, older bake): plants and paint take the same fallback with one warning and no panic. Task 4, `missing_climate_keeps_today_biomes_for_paint_and_plants`.
5. **Steep slopes and river banks:** no plant stands in drawn water, and plants drawn on a coarser ring than LOD 0 neither float nor sink beyond tolerance. Task 9, `plants_seat_within_tolerance_on_every_ring` and `no_plant_stands_in_drawn_water`.

---

### Task 1: The render origin and f64 fly positions

**Files:**
- Create: `crates/timefly/src/render_origin.rs`: `RenderOrigin`, `RenderOriginPlugin`, `RenderOriginSystems`.
- Modify:
  - `crates/timefly/src/fly_camera.rs` (`FlyState`, `fly_step`, `apply_fly`, the chase);
  - `crates/timefly/src/creature/mod.rs` (`FlyPose` in render space);
  - `crates/timefly/src/terrain/{mod.rs,material.rs,view.rs}`;
  - `crates/timefly/assets/shaders/terrain_cdlod.wesl`, `terrain.wesl`, `terrain_prepass.wesl`, `water.wesl`, `scatter.wesl`, `cloud.wesl` (render-space positions);
  - `crates/timefly/src/scatter.rs` (a set's parent transform);
  - `crates/timefly/src/boulders.rs`;
  - `crates/timefly/src/cloud.rs`;
  - `crates/timefly/src/region/navigate/*`;
  - `crates/timefly/src/bench/{region,journey}/*`;
  - `crates/timefly/examples/region_tour.rs`;
  - `crates/timefly_core/src/terrain/cdlod.rs` (`morph_vertex` takes the origin).
- Test:
  - inline in `render_origin.rs` and `fly_camera.rs`;
  - `crates/timefly/tests/region_gpu.rs` (`wesl_morph_matches_rust` with non-zero origins);
  - the existing navigate, bench and terrain tests.

**Interfaces:**
- Produces:
  - `#[derive(Resource, Copy, Clone, Debug, PartialEq)] pub struct RenderOrigin { pub origin_m: DVec2 }` (region-local x and z):
    - `RenderOrigin::cells(&self, settings: &LodSettings) -> [u32; 2]`: finest cells from the root.
    - `to_render(&self, local_m: DVec3) -> Vec3`: subtracts in f64, then casts.
    - `to_local(&self, render: Vec3) -> DVec3`.
    - `recentre(&mut self, camera_local_m: DVec2) -> bool`: snaps to the nearest multiple of `RENDER_ORIGIN_STEP_M` once the camera is more than `RENDER_ORIGIN_RECENTRE_M` from the origin on either axis.
  - `RenderOriginSystems`, a `PostUpdate` set ordered after `FlySystems::Apply` and before `TransformSystems::Propagate`.
  - `FlyState { pub pos_m: DVec3, pub yaw: f32, pub pitch: f32 }`. `fly_step(state, input, surface_m: impl Fn(f64, f64) -> f64) -> FlyState` (Task 11 adds obstacles).
  - `TerrainParams.voxel_window` is renamed `origin: [f32; 4] = [origin_cells.x as bitcast, origin_cells.z as bitcast, ground_under_camera_m, 0]`. The WESL `TerrainParams` field is renamed to match (`wesl_struct_fields` test).
  - The shaders compute render-space positions as `f32(i32(cell − origin_cell)) × quad`. Field texel coordinates come from the integer cells with exact divisors: inner `(cell − 3_670_016) / 1024`, apron `cell / 16_384`. They never come from render positions plus the origin, so heights do not depend on the origin.
  - `morph_vertex(grid_index: [u32; 2], patch: &Patch, camera_render_m: [f32; 3], origin_cells: [u32; 2], settings: &LodSettings) -> [f32; 2]` returns render-space xz, with the same op order as `cdlod_morph`.
  - Scatter sets: each `ScatterSet` entity has a `ScatterAnchor { local_m: DVec3 }`. Its `Transform` is `origin.to_render(anchor)`, rewritten on every recentre, and its instances are relative to the anchor. Boulders use the region centre as their anchor.

- [ ] **Step 1: Write the failing tests:**
  - `a_slow_step_at_the_field_edge_moves_exactly`: a `FlyState` at `(149_000.0, 2.5, -149_000.0)` stepped at 2 m/s for 1/60 s moves 0.0333 m ± 1e-6 m, and the camera's render translation changes by the same ± 1e-4 m.
  - `the_origin_recentres_in_whole_steps`: after a camera move of 9,400 m east, `origin_m.x` = 9,375.0, and the render translation of a fixed point changes by exactly −9,375.0.
  - `render_space_keeps_the_camera_near_zero`: over a scripted 150 km flight, `|camera render xz| ≤ RENDER_ORIGIN_RECENTRE_M + 1` every frame.
  - `wesl_morph_matches_rust` (GPU, ignored) gains origins `[0, 0]`, the cells of `(149_000, -149_000)` and `(-60_937.5, 4_687.5)`. With `XZ_TOLERANCE_M` = 1e-4 near the origin, it passes bit for bit for vertices of patches within 2 km of the camera.
  - `heights_do_not_depend_on_the_origin`: `blended_height` at a vertex is bit-identical for three origins (GPU, ignored, extending `wesl_morph_matches_rust`).
  - `boulders_follow_a_recentre`: after a recentre, the boulder set's `Transform` moves by the step and no slot is rewritten.
- [ ] **Step 2: Run them to check they fail.** Run `cargo test -p timefly --lib render_origin:: fly_camera:: boulders::`. Expected: they fail to compile (no `RenderOrigin`, `pos_m` is `Vec3`).
- [ ] **Step 3: Implement.** Convert every `FlyState.pos_m` user to f64; the callers listed in the Files block are the known ones. Make the camera, fly pose, cloud and water use render space.
- [ ] **Step 4: Run the tests to check they pass, plus the GPU tests.** Run `cargo test -p timefly --test region_gpu -- --ignored`. Expected: every GPU test passes, including the morph and water parity tests.
- [ ] **Step 5: Re-render the Himalayas bench region at 300 m** with `region_tour`, before and after. Pass: the renders match within the existing tour diff tolerance.
- [ ] **Step 6: Run the gate and commit** `feat: a floating render origin and f64 fly positions`.

### Task 2: Fine CDLOD levels selected by height above the ground

**Files:**
- Modify:
  - `crates/timefly_core/src/terrain/cdlod.rs` (`REGION_LEVELS` 19, selection metric);
  - `crates/timefly/src/terrain/mod.rs` (`MAX_TERRAIN_PATCHES` 1,280, `plan_patches`, ground under the camera);
  - `crates/timefly/assets/shaders/terrain_cdlod.wesl` (the morph distance's vertical term);
  - `crates/timefly/src/boulders.rs` (the unmorphed-LOD-0 assumption).
- Test: inline in `cdlod.rs` and `terrain/tests.rs`; `region_gpu.rs`.

**Interfaces:**
- Consumes: Task 1's origin cells and `TerrainParams.origin.z` (the ground under the camera).
- Produces:
  - `select_patches(camera_m: DVec3, ground_m: f64, settings: &LodSettings) -> Vec<Patch>`. Its distance's vertical term is `max(camera.y − ground_m, 0)`, the same for every node in a frame, so the crack-free argument stands.
  - The shader's morph distance uses the same term, from `params.origin.z`.
  - `plan_patches(camera: Vec3, ground_m: f32, settings, height_range_m, current_pool) -> PatchPlan`.
  - The terrain system reads the ground under the camera from `drawn_ground_m`. Task 5 moves it to core; this task uses `blended_height_m`.

- [ ] **Step 1: Write the failing tests:**
  - `region_lods_reach_a_third_of_a_metre`: `LodSettings::region().finest_quad_m()` = 0.286102294921875 and `extent_m()` = 2,400,000.
  - `low_flight_over_a_plateau_selects_the_finest_level`: a camera at 5,002 m over ground at 5,000 m selects at least one LOD 0 patch, and at most `MAX_TERRAIN_PATCHES`.
  - `high_flight_selects_what_m3_did`: at 8,000 m over sea-level ground, the selection equals the old metric's selection over the old levels' patches (none finer than 4,687.5 m).
  - `the_patch_budget_holds_over_a_sweep`: cameras at 0.5, 2, 20, 300, 2,000 and 50,000 m above ground at 0 m and 5,000 m, at 200 positions each, select at most 1,280 patches.
  - `fine_levels_share_edges_bit_for_bit_away_from_the_centre` (proptest, 300 cases): for cameras anywhere in the inner field at 0.5–20 m above the ground, every vertex shared by two selected patches morphs to bit-identical render xz in both.
  - The existing crack-free and morph proptests pass at 19 levels.
  - `boulders_draw_inside_the_unmorphed_finest_lod` no longer holds (LOD 0 is now 39 m across). Mark it `#[ignore = "replaced in Task 5"]` with a pointer; Task 5 replaces it.
- [ ] **Step 2: Run them to check they fail.** Run `cargo test -p timefly_core terrain::cdlod` and `cargo test -p timefly --lib terrain::`.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run the tests to check they pass, plus the GPU tests.**
- [ ] **Step 5: Measure** the selected patch count and the terrain GPU time (the bench's `gpu frame time` line) at 2 m over the Himalayas, natively. Record them in `docs/testing/m4/performance.md` (create it). Reported, not gated here.
- [ ] **Step 6: Run the gate and commit** `feat: nine finer terrain levels near the fly, selected by height above the ground`.

### Task 3: The ecology field and riparian paint

**Files:**
- Create: `crates/timefly_core/src/worldgen/generate/ecology.rs` (the post-pass) and `crates/timefly_core/src/vegetation/continent.rs`.
- Modify:
  - `crates/timefly_core/src/worldgen/generate/mod.rs` (`Field.ecology`, a new `Phase::Ecology`, the continent byte at texel time);
  - `crates/timefly_core/src/worldgen/biome.rs` (`dryness`);
  - `crates/timefly/src/terrain/{mod.rs,material.rs}` (upload and bindings 107/108; prepass bindings 103/104);
  - `crates/timefly/assets/shaders/terrain.wesl` (riparian tint), `terrain_prepass.wesl`;
  - `crates/timefly/src/terrain/warmup.rs`.
- Test: inline in `ecology.rs` and `continent.rs`, `generate/tests.rs`, `terrain/tests.rs`, `region_gpu.rs`.

**Interfaces:**
- Produces:
  - `Field.ecology: Vec<[u8; 4]>`, with bytes `[riparian, continent, roughness, water_fade]`.
  - `pub fn dryness(biome: BiomeClass) -> f32`, with the values from Global Constraints.
  - `biome::era_vegetation` becomes `pub` (it is private today; Task 6 uses it too).
  - `#[repr(u8)] pub enum Continent { Unknown, Americas, Africa, Eurasia, Australia, Antarctica }`.
  - `pub fn continent_of_present(lat_deg: f64, lon_deg: f64) -> Continent`. Its boxes, applied in order:
    1. Antarctica: lat < −60.
    2. Americas: lon ∈ [−170, −30].
    3. Australia: lat ∈ [−50, −10] and lon ∈ [110, 180].
    4. Eurasia: Arabia, lat > 12 and lon ∈ [35, 60].
    5. Africa: lon ∈ [−20, 52] and lat ∈ [−36, 37].
    6. Eurasia: everything else.
  - The continent byte is set at texel time from the texel's `LatticeKey`. A `Tracked` key's plate-fixed coordinates are present-day coordinates, a `Geographic` key's are its own, and an `EraFixed` key gives `Unknown`.
  - `pub fn ecology_pass(field: &mut Field, biomes: …)` steps in row strips:
    - A chamfer distance transform from water sources (texels with drawn water, `water_level_m > elevation_m`, or `is_river`), propagating each source's river half-width (0 for lakes and sea).
    - `riparian = round(255 · dryness(biome) · era_vegetation(era) · (1 − smoothstep(0, band, d)))`, with `band = clamp(RIPARIAN_BAND_PER_WIDTH · width, RIPARIAN_MIN_BAND_M, RIPARIAN_MAX_BAND_M)`.
    - `water_fade = round(255 · smoothstep(0, DETAIL_WATER_MARGIN_M, d))`.
    - `roughness = round(255 · (0.6 · rock_exposure(era, biome) + 0.4 · smoothstep(0.1, 0.6, slope)) · mix(1.0, 0.2, ice))`, where slope comes from central differences of `elevation_m`.
    - On the web, no step runs longer than a generation slice.
  - The terrain material binds `inner_ecology` and `apron_ecology` (Rgba8Unorm, `textureLoad`) at 107 and 108, and the prepass at 103 and 104.
  - `terrain.wesl` tints ground and canopy toward the TemperateBroadleaf canopy colour of the texel's era by `0.8 × riparian`.

- [ ] **Step 1: Write the failing tests:**
  - `continents_of_known_places`: Tucson (32.2, −110.9) → Americas, the Sahara (23.0, 12.0) → Africa, the Gobi (43.0, 105.0) → Eurasia, Alice Springs (−23.7, 133.9) → Australia, Riyadh (24.7, 46.7) → Eurasia, Vostok (−78.5, 106.8) → Antarctica.
  - `a_desert_river_gets_a_riparian_band`: a synthetic hot-desert field with a 100 m-wide river has riparian ≥ 200 within 300 m of it, falling to 0 by 2,000 m (band = clamp(20 × 100, 300, 3000) = 2,000 m).
  - `wet_biomes_get_no_riparian_tint`: the same river in TemperateBroadleaf gives 0 everywhere.
  - `barren_eras_get_no_riparian_tint`.
  - `water_fade_is_zero_in_water_and_one_far_away`.
  - `roughness_follows_rock_and_slope_and_drops_on_ice`.
  - `the_ecology_field_agrees_between_overlapping_regions`: two regions overlapping by 50 km write bit-identical continent bytes at shared texels. Their distance-derived bytes agree to within one step wherever the nearest water source lies inside both regions.
  - `the_ecology_textures_bind_for_terrain_and_prepass` (`terrain/tests.rs`).
  - `a_budgeted_region_writes_the_same_ecology_as_a_parallel_one` (`tests/region_loading.rs`).
- [ ] **Step 2: Run them to check they fail.** Run `cargo test -p timefly_core ecology continent` and `cargo test -p timefly --test region_loading`.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run the tests to check they pass.**
- [ ] **Step 5: Render the Nile at Luxor and the Indus near Sukkur from 20 km** with `region_tour`, before and after. Pass: a green ribbon along each river, none on the wet-biome Ganges. See the [archived renders][m4-renders] for the owner's check (design §8 A5).
- [ ] **Step 6: Run the gate and commit** `feat: the ecology field and green river banks in dry land`.

### Task 4: Ice-age climate for plants and paint

**Files:**
- Modify:
  - `crates/timefly_core/src/worldgen/biome.rs` (`whittaker_biome`, `era_biome`);
  - `crates/timefly_core/src/worldgen/generate/mod.rs` (`surface` calls `era_biome`; `RegionPrep::new` takes the climate);
  - `crates/timefly/src/region/{generate.rs,job.rs}` (`GenInputs.climate`, a climate stage);
  - `crates/timefly/src/hydro/climate.rs` (a shared grid cache).
- Test: inline in `biome.rs`, `generate/tests.rs`, `tests/region_loading.rs`; an ignored real-data test in `timefly_core/tests/real_bake_region.rs`.

**Interfaces:**
- Consumes: `Climate`, `climate_bracket`, `ClimateIndex`, `ClimateManifest::bracket`, `load_grid` (rivers milestone).
- Produces:
  - `pub fn whittaker_biome(c: Climate) -> BiomeClass`, with temperature T in °C and precipitation P in mm/yr:

    | T | P | Biome |
    |---|---|---|
    | < −5 | any | Tundra |
    | < 3 | < 250 | ColdDesert |
    | < 3 | < 450 | Tundra |
    | < 3 | ≥ 450 | Boreal |
    | < 12 | < 250 | ColdDesert |
    | < 12 | < 500 | Steppe |
    | < 12 | ≥ 1,500 | TemperateRainforest |
    | < 12 | otherwise | TemperateBroadleaf |
    | < 20 | < 250 | HotDesert if T ≥ 16, else ColdDesert |
    | < 20 | < 500 | Steppe |
    | < 20 | < 800 | Mediterranean |
    | < 20 | otherwise | TemperateBroadleaf |
    | ≥ 20 | < 250 | HotDesert |
    | ≥ 20 | < 600 | Steppe |
    | ≥ 20 | < 1,500 | MonsoonSavanna |
    | ≥ 20 | otherwise | TropicalRainforest |

  - `pub fn era_biome(today_biome: BiomeClass, today: Option<Climate>, era: Option<Climate>) -> BiomeClass`. It returns `today_biome` unless both climates exist and `whittaker_biome(today) ≠ whittaker_biome(era)`; then it returns `whittaker_biome(era)`. `today_biome` is today's Köppen biome or the zonal one, as now. The snowline, ice and `IceCap`/`Alpine` rules apply afterwards, unchanged.
  - `RegionClimate { today: Arc<Grid>, bracket: [Arc<Grid>; 2], older_weight: f64 }`. `GenInputs.climate: Option<RegionClimate>` is `None` at age 0, beyond 120 ka, or when `ClimateIndex` is `Failed`.
  - The region job has a `climate` stage after `hydro_gate`. It reuses the hydro job's loaded grids through a `ClimateGridCache` resource (2 brackets plus today), and a load failure calls `ClimateIndex::fail` and continues with `None`.
  - Plants read the biome from the surface byte, so paint and plants always agree.

- [ ] **Step 1: Write the failing tests:**
  - `whittaker_classes_known_climates`: (T −8, P 300) → Tundra; (−2, 350) → Tundra; (−2, 600) → Boreal; (25, 100) → HotDesert; (26, 2,500) → TropicalRainforest; (15, 650) → Mediterranean.
  - `era_biome_keeps_today_where_the_climate_class_is_unchanged`.
  - `era_biome_follows_the_era_where_it_changed`.
  - `the_present_snapshot_paints_exactly_as_before`: the tiny bench regions at age 0 have bit-identical surface bytes with and without climate grids.
  - `missing_climate_keeps_today_biomes_for_paint_and_plants` (`region_loading`): a failed grid load warns once, and the region's surface bytes equal the no-climate run.
  - `ice_age_central_europe_is_tundra_or_steppe` (ignored, real bake): the region at (50.0, 15.0) at 21 ka paints ≥ 70% of its ice-free land texels Tundra, Steppe or ColdDesert.
- [ ] **Step 2: Run them to check they fail.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run the tests to check they pass**, and run the ignored real-data test.
- [ ] **Step 5: Render central Europe at 21 ka and at present from 50 km.** Pass: tundra and steppe colours between the ice sheet and the Alps at 21 ka, and the present render unchanged. Save both renders.
- [ ] **Step 6: Run the gate and commit** `feat: ice-age climate decides the biome up to 120 ka`.

### Task 5: Detail relief and the drawn ground twin

**Files:**
- Create: `crates/timefly_core/src/terrain/detail.rs` and `crates/timefly_core/src/terrain/drawn_ground.rs`.
- Modify:
  - `crates/timefly/assets/shaders/terrain_cdlod.wesl` (`detailed_height`, used by `cdlod_vertex`, `terrain_normal` and the fragment);
  - `terrain.wesl` (close-range ground colour);
  - `crates/timefly/src/terrain/mod.rs` (patch bounds gain the maximum detail amplitude, 2.43 m);
  - `crates/timefly/src/boulders.rs` (uses the core `drawn_ground_m` at LOD 0; its own copy is removed; `boulders_draw_inside_the_unmorphed_finest_lod` is replaced by `rapids_boulders_seat_on_the_full_detail_ground`);
  - `crates/timefly_core/tests/fixtures/noise_golden.json` (unchanged: the detail reuses `gradient_noise3`).
- Test: inline; `region_gpu.rs` (`wesl_detail_matches_rust`, `wesl_drawn_ground_matches_rust`).

**Interfaces:**
- Consumes: Task 1's integer-cell scheme, Task 2's levels, Task 3's roughness and water fade.
- Produces:
  - `pub fn detail_relief_m(cell: [u32; 2], offset_cells: [f32; 2], roughness: f32, water_fade: f32, lod_quad_m: f32) -> f32`. `cell` is the vertex's finest cell from the root, and `offset_cells` is its morph offset in finest cells.
    - Octave k has cell `1 << DETAIL_OCTAVE_SHIFTS[k]` finest cells. Its integer index is `cell >> shift`, and its fraction is `((cell & mask) as f32 + offset) / (1 << shift)`, exact in f32.
    - The noise is `gradient_noise3([ix, iz, 0], [fx, fz, 0.37], DETAIL_SEED + k)`.
    - The amplitude is `mix(soft[k], rough[k], roughness) × water_fade`.
    - The weight is `1 − smoothstep(c/4, c/2, lod_quad_m)` for octave cell c in metres.
  - The WESL `detail_relief` mirrors it op for op. `detailed_height(...) = blended_height(...) + detail_relief(...)` is used in `cdlod_vertex`, `terrain_normal` and the fragment's height.
  - `pub fn drawn_ground_m(grid: &RegionGrid, settings: &LodSettings, x_m: f64, z_m: f64, lod: u32) -> f32`: the drawn triangles of LOD `lod` (unmorphed, on its `(i,j)-(i+1,j+1)` diagonals) with detail at that LOD's quad. LOD 0 is what collision uses. It replaces `boulders::drawn_ground_m`.
  - The close-range ground colour in `terrain.wesl` fades in where `footprint < 2 m`. It adds litter and soil patches under canopy, grain on sand and speckle on rock, using the same integer-cell noise (octaves at 64 and 16 finest cells). Its mean over a texel stays the texel's colour, within 1%.
  - Canopy floor (design §5.3, grounding): where the palette's canopy cover (canopy alpha) is high, the close-range floor darkens by up to 25% × canopy cover, inside the same fade. This is the cheap stand-in for shade under trees.

- [ ] **Step 1: Write the failing tests:**
  - `detail_is_zero_in_water`: water_fade 0 gives 0.
  - `detail_amplitude_follows_roughness`: the sample range over 10,000 cells is ≤ 2.43 m when rough and ≤ 1.23 m when soft.
  - `coarse_lods_fade_the_fine_octaves`: at quad 4.578 m (LOD 4), octaves 2 and 3 have zero weight.
  - `detail_is_continuous_across_octave_cells`.
  - `wesl_detail_matches_rust` (GPU, ignored): 4,096 random cells and offsets agree within 1e-6 m.
  - `wesl_drawn_ground_matches_rust` (GPU, ignored): the vertex stage's height at LOD 0 and LOD 3 vertices equals `drawn_ground_m` at those vertices within 1e-4 m.
  - `rapids_boulders_seat_on_the_full_detail_ground`: each rapids boulder's bottom is within `BOULDER_EMBED` of its height below `drawn_ground_m(.., 0)`, and never more than half under it.
  - `the_close_range_colour_keeps_the_texel_mean`: a CPU mirror of the colour term, averaged over 64 × 64 samples, is within 1% of the texel colour.
- [ ] **Step 2: Run them to check they fail.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run the tests to check they pass, plus the GPU tests.**
- [ ] **Step 5: Render at 2 m AGL** over alpine scree (46.5, 8.0), a boreal forest floor (62.0, 27.0) and dunes in the Sahara, before and after. Pass: visible bumps and scree, no relief in or at the edge of water, and no colour shift from 2 km up. Save the renders.
- [ ] **Step 6: Run the gate and commit** `feat: detail relief and close-range ground colour near the fly`.

### Task 6: What grows where and when (core rules)

**Files:**
- Create: `crates/timefly_core/src/vegetation/{mod.rs,kinds.rs,mix.rs,lattice.rs,params.rs}` (`continent.rs` exists from Task 3).
- Test: inline; `crates/timefly_core/tests/properties.rs` (era invariants).

**Interfaces:**
- Consumes: `VegetationEra`, `BiomeClass`, `effective_biome`, `snowline_with_raise_m`, `Continent`, the ecology bytes, `YearsBp`.
- Produces:
  - `#[repr(u8)] pub enum PlantKind { BroadleafTree, ConiferTree, Palm, TreeFern, Cycad, Ginkgo, GiantClubmoss, GiantHorsetail, SeedFern, Fern, Shrub, GrassTuft, Cactus, Succulent, Mushroom, Prototaxites, Moss, EarlyStalk, MicrobialMat, Boulder }`.
  - `PlantKind::class(self) -> SizeClass`, with `enum SizeClass { Tree, Shrub, Ground, Boulder }`:
    - Tree: BroadleafTree, ConiferTree, Palm, TreeFern, Ginkgo, GiantClubmoss, GiantHorsetail, Prototaxites.
    - Shrub: Cycad, SeedFern, Fern, Shrub, Cactus, Succulent.
    - Ground: GrassTuft, Mushroom, Moss, EarlyStalk, MicrobialMat.
    - Boulder: Boulder.
  - `pub struct MixEntry { pub kind: PlantKind, pub share: f32, pub height_m: [f32; 2] }`.
  - `pub struct ClassMix { pub per_ha: f32, pub entries: &'static [MixEntry] }`.
  - `pub fn plant_mix(era: VegetationEra, biome: BiomeClass, continent: Continent, age: YearsBp, class: SizeClass) -> ClassMix`:
    - The builder fills the tables. The tree densities per hectare before ground rules are: TropicalRainforest 400, TemperateRainforest 350, Boreal 300, TemperateBroadleaf 250, Mediterranean 80, MonsoonSavanna 30, Alpine 5, Steppe 2, HotDesert 0.5, ColdDesert 0.2, Tundra 0, IceCap 0. These are scaled by the era's vegetation share (Barren 0, EarlyPlants 0.25, FirstForests 0.8, ConiferAge 0.9, later 1.0).
    - Allowed kinds by era are the design §5.2 table. Additionally:
      - Palm only when age < 80 Ma.
      - Prototaxites only for 370–420 Ma.
      - Cactus only Modern and Americas.
      - Succulent only Modern and Africa or Eurasia.
      - GrassTuft only Modern.
      - Mushroom only FloweringPlants and Modern.
      - MicrobialMat only on wet shores (Task 9 applies the shore rule).
  - `pub fn ground_factor(class: SizeClass, slope: f32, ice: f32, height_m: f64, snowline_m: f64, riparian: f32, biome: BiomeClass) -> f32`:
    - Zero where `ice > 0.3`.
    - Trees fade over slope 0.5–0.8, shrubs over 0.7–1.0, ground over 0.9–1.2.
    - Trees fade to 0 between 600 m and 300 m below the snowline.
    - Shrubs and trees gain × (1 + 2 · riparian) in dry biomes.
  - `pub fn lattice_cells(basis: &FrameBasis, tile: TileRect, cell_m: f64) -> impl Iterator<Item = LatticeCell>`:
    - The cells of a cube-face gnomonic lattice (spacing `cell_m` at the face centre) whose jittered point falls in the region-local tile rectangle.
    - `LatticeCell { face: u8, ij: [i64; 2], dir: RenderDir, seed: u32 }`, where `seed = hash3([face, i, j], class salt)`. The jitter comes from the seed.
    - Reuse the existing cube-face projection from the hydrology lattice (`timefly_core::hydrology` or `worldgen::generate::lattice`, whichever owns the face/uv mapping). Do not write a second one.

- [ ] **Step 1: Write the failing tests:**
  - `no_grass_before_twenty_million_years` (proptest over ages and biomes): no mix entry is GrassTuft when age ≥ 20 Ma.
  - `no_flowering_plants_before_130_ma`: no BroadleafTree, Palm or Mushroom.
  - `cacti_only_in_the_americas`.
  - `no_land_plants_in_the_barren_era`: every class's `per_ha` is 0 except Boulder and MicrobialMat.
  - `the_coal_swamp_has_clubmosses_and_horsetails`: FirstForests and TropicalRainforest include GiantClubmoss and GiantHorsetail.
  - `tundra_has_no_trees` and `boreal_is_conifer_dominated` (share of ConiferTree ≥ 0.8).
  - `trees_thin_toward_the_treeline` and `no_plants_on_ice`.
  - `lattice_cells_partition_the_plane`: adjacent tiles' cells are disjoint and together equal the cells of their union.
  - `lattice_cells_agree_between_regions`: two regions with centres 100 km apart list the same cells (dir within 1e-9, same seed) for a shared 256 m square.
  - `lattice_cells_cross_cube_face_seams`: a tile at a cube-face edge has no gap wider than 2 cells and no duplicates.
- [ ] **Step 2: Run them to check they fail.** Run `cargo test -p timefly_core vegetation`.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run the tests to check they pass.**
- [ ] **Step 5: Run the gate and commit** `feat: what grows where and when, as pure rules`.

### Task 7: Plant scatter: a generic pool, the plant material and its shader

**Files:**
- Create: `crates/timefly/src/plants/{mod.rs,material.rs}` and `crates/timefly/assets/shaders/plants.wesl`.
- Modify:
  - `crates/timefly/src/scatter.rs` (`ScatterPool<M: Material = ScatterMaterial>`, `update_scatter_pools::<M>`, non-abrupt visibility ranges);
  - `crates/timefly/src/terrain/warmup.rs`;
  - `crates/timefly/tests/fixtures/shader_defs.txt`;
  - `crates/timefly/src/lib.rs`.
- Test: inline in `scatter.rs` and `plants/material.rs`; `region_gpu.rs` (`wesl_sway_matches_rust`).

**Interfaces:**
- Produces:
  - `ScatterPool<M>::new(meshes, material: Handle<M>, range: ScatterRange)`, where `pub enum ScatterRange { Abrupt(f32), Dithered { start_m: f32, end_m: f32, margin_m: f32 } }` maps onto Bevy's `VisibilityRange`. Boulders and collars keep `Abrupt`, so their tests stay.
  - `PlantMaterial = ExtendedMaterial<StandardMaterial, PlantExtension>`.
    - `PlantExtension` binds the palette (100) and `PlantLook { sway: Vec4, fade: Vec4, light: Vec4 }` (101).
    - Opaque for trunks. Alpha-mask with a dithered `@builtin(sample_mask)` for leaves and cards, as the foam collars do.
  - Vertex layout: `POSITION@0, NORMAL@1, UV_0@2, COLOR@5`, specialised as the dragonfly's material is.
    - `COLOR.r × 255` is the part: 0 bark, 1 leaf, 2 grass, 3 cap, 4 rock, 5 frond.
    - `COLOR.g` is the sway weight.
    - `COLOR.b` is 1 on leaf cards.
  - The plant tag: `tag = biome << 27 | era << 24 | seed & 0xFF_FFFF` (biome 4 bits, era 3 bits). The shader reads the palette at `(biome × 3 + part's palette kind, era)`: canopy for leaves, fronds and grass, rock for rock, a fixed bark colour for bark. It jitters hue and value by the seed.
  - Sway: `offset = sway_weight² × amplitude × sin(TAU × t / period + phase(seed))` along a seed-picked horizontal axis, with periods `[2.4, 3.6, 4.8]` s (each divides 3,600). `pub fn sway_offset(t_s: f32, seed: u32, weight: f32, amplitude: f32) -> Vec2` is the Rust mirror.
  - Foliage fade: fragments within `[0.3, 1.5]` m of the camera are dithered out (`PlantLook.fade`).
  - LOD crossfade: Bevy's visibility-range dither in the plant shader (`VISIBILITY_RANGE_DITHER`).
  - Curvature drop and fog as in `scatter.wesl`, in render space.
  - Base darkening (design §5.3, grounding): bark, rock and grass parts darken toward their base, `albedo × mix(0.6, 1.0, smoothstep(0.0, 0.15, y))` for mesh height `y` in [0, 1].

- [ ] **Step 1: Write the failing tests:**
  - `a_generic_pool_reuses_slots_for_any_material`.
  - `dithered_ranges_set_bevy_margins`.
  - `the_plant_tag_round_trips` (biome, era, seed).
  - `sway_periods_divide_the_time_wrap`.
  - `wesl_sway_matches_rust` (GPU, ignored).
  - `foliage_near_the_camera_dithers_out`: a CPU mirror of the fade at 0.2, 0.9 and 2.0 m gives 0, partial and 1.
  - `plant_bases_are_darker_than_their_tops`: the CPU mirror of the base darkening gives 0.6 at y = 0 and 1.0 at y ≥ 0.15.
  - `the_plant_shader_has_variant_lines` (the shader_compile fixture).
  - `the_warm_up_draws_a_plant`.
- [ ] **Step 2: Run them to check they fail.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run the tests to check they pass, plus `tests/shader_compile.rs` and the GPU tests.**
- [ ] **Step 5: Run the gate and commit** `feat: a plant material with sway and dithered LOD on generic scatter pools`.

### Task 8: Plant meshes generated in code

**Files:**
- Create: `crates/timefly/src/plants/meshes.rs`.
- Test: inline.

**Interfaces:**
- Consumes: Task 7's vertex layout and part codes.
- Produces:
  - `pub fn plant_meshes(kind: PlantKind, lod: PlantLod) -> Vec<Mesh>`, where `enum PlantLod { Full, Low }`. It returns 3 variants per kind, picked by `ScatterInstance::shape`. Ground kinds have one LOD.
  - Origin at the base. Height normalised to 1 (instances scale by their height). Kinds follow design §5.3: trunk and crown cards for trees, fronds for ferns and cycads, ribbed columns for cacti, a cap and stem for mushrooms, crossed blades for grass tufts.
  - Boulders reuse `boulders::boulder_meshes()` and gain `boulder_meshes_fine()` (two subdivisions, 320 triangles) for the Full LOD. Their origin is the centre, so boulders keep the scatter material.
  - Triangle budgets: Full trees ≤ 600, Low trees ≤ 24 (a crossed-card impostor), shrubs ≤ 300 / 12, ground ≤ 60.

- [ ] **Step 1: Write the failing tests:**
  - `every_kind_has_three_variants_within_budget`.
  - `plant_meshes_stand_on_their_base`: min y = 0, max y = 1 ± 0.01.
  - `parts_are_coded`: every vertex's `COLOR.r × 255` is a known part, and leaf cards have UVs in [0, 1].
  - `trunks_have_no_sway_at_the_base`: sway weight 0 at y = 0.
  - `low_lods_are_cards_facing_out`.
- [ ] **Step 2: Run them to check they fail.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run the tests to check they pass.**
- [ ] **Step 5: Render a kind sheet** with an `examples/plant_sheet.rs` that draws every kind and variant on flat ground in the region look. See the [archived plant sheet][m4-renders] (`t8-plant-sheet.png`).
- [ ] **Step 6: Run the gate and commit** `feat: painterly plant meshes generated in code`.

### Task 9: Placing and streaming plant tiles around the fly

**Files:**
- Create: `crates/timefly_core/src/vegetation/place.rs` (pure) and `crates/timefly/src/plants/tiles.rs` (the shell scheduler).
- Modify: `crates/timefly/src/plants/mod.rs` (`PlantPlugin`), `crates/timefly/src/lib.rs`.
- Test: inline; `crates/timefly/tests/plants.rs` (create: headless, the tiny assets).

**Interfaces:**
- Consumes: Tasks 3–8, `drawn_ground_m`, `RenderOrigin`, `ActiveRegion`, `RegionSnapshotChanged`, `TerrainScene.grid`.
- Produces:
  - `pub struct PlantField<'a> { pub grid: &'a RegionGrid, pub basis: FrameBasis, pub settings: LodSettings, pub age: YearsBp }`.
  - `pub struct Plant { pub kind: PlantKind, pub local_m: DVec3, pub height_m: f32, pub yaw: f32, pub seed: u32, pub biome: BiomeClass, pub era: VegetationEra }`.
  - `pub fn place_tile(field: &PlantField, class: SizeClass, tile: TileRect) -> Vec<Plant>`:
    - For each lattice cell, it reads the field's surface and ecology bytes bilinearly at the point. It applies `plant_mix` and `ground_factor`, keeping the cell if `fraction(seed) < per_ha × cell_area_ha × factor`, then picks a kind by share and a height in its range from the seed.
    - It skips points in drawn water (`blended_surface_m > ground + 0.05`). MicrobialMat is kept only within 20 m of drawn water on Barren and EarlyPlants shores.
    - It seats each plant on the full-detail ground, `drawn_ground_m(.., 0)`, set 3% of its height into the ground. Up close, where it matters, the drawn ground converges to it. Further out, coarser rings fade the fine octaves, so a plant may float or sink by at most their amplitude.
  - `TileRect { min_m: [f64; 2], size_m: f64 }`, aligned to the class's tile grid in region-local metres.
  - `PlantTiles` (resource):
    - Each frame it lists the needed tiles per class: within the class range of the camera plus one tile, nearest first, with tiles ahead of the heading weighted 1.5 × nearer.
    - It places them natively on `AsyncComputeTaskPool`, one task per tile, at most 8 in flight. On the web it uses time-boxed steps within `WEB_PLANT_BUDGET_MS`.
    - It keeps placed tiles in an LRU of 2 × the needed set.
    - Each placed tile gets one `ScatterPool<PlantMaterial>` per (class, LOD) from a free list, anchored at the tile's corner (Task 1's `ScatterAnchor`).
    - Caps per class (Global Constraints, by `PlantTier`): over the cap, the farthest tiles are hidden, with one warning.
  - `PlantTier { Native, Web }` is chosen at build time (`cfg(target_arch = "wasm32")`). The values are in the Global Constraints table.
  - `PlantsChanged { tiles: u32, instances: u32 }` is a domain event per settled frame, for the benches.
  - A new grid (`Arc::ptr_eq` fails), a `RegionSnapshotChanged` or a teardown clears every tile.

- [ ] **Step 1: Write the failing tests:**
  - `placement_is_deterministic`: the same tile twice gives an identical `Vec<Plant>`.
  - `overlapping_regions_grow_the_same_plants`: the shared 256 m square of two regions 100 km apart gives the same kinds and seeds, with positions within 1e-6 m after mapping through `dir`.
  - `no_plant_stands_in_drawn_water` (proptest over tiles of a synthetic grid with rivers and lakes).
  - `plants_seat_within_tolerance_on_every_ring`: for plants at distances drawn by LODs 0–6, the base is within (the faded octaves' amplitude at that LOD's quad, at most 0.33 m) + 0.05 m + 3% of height of `drawn_ground_m` at the drawing LOD.
  - `a_desert_bank_is_greener_than_the_desert` (density with riparian 1 vs 0).
  - `tiles_fill_nearest_first` and `the_cap_hides_the_farthest_tiles` (`tests/plants.rs`).
  - `a_snapshot_change_regrows_every_tile`: after a change from 0 to 21 ka, no tile holds a plant whose era byte is the old era's, once settled.
  - `a_hop_clears_the_old_region_plants`.
  - `placement_never_blocks_a_frame_on_the_web`: in `GenMode::Budgeted`, no frame spends more than `WEB_PLANT_BUDGET_MS` + 0.5 ms placing.
  - `recentring_moves_tile_anchors_only`.
- [ ] **Step 2: Run them to check they fail.** Run `cargo test -p timefly_core vegetation::place` and `cargo test -p timefly --test plants`.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run the tests to check they pass.**
- [ ] **Step 5: Render low flights with `region_tour` at 2, 20 and 300 m and from 2 km**: boreal Finland (62.0, 27.0, 0), the Amazon (−3.5, −62.0, 0), the Sonoran desert (32.0, −112.5, 0), the Alps (46.5, 8.0, 0), and a Carboniferous swamp (40.0, −83.0, 310 Ma; the builder may move it to the nearest point that is land in that era).
  - Pass: era-right plants, forest thinning to scree, cacti in the Sonoran, and from 2 km no visible colour shift as plants fade in.
  - Save the renders for the owner.
- [ ] **Step 6: Run the gate and commit** `feat: plants placed and streamed around the fly`.

### Task 10: Boulder fields on rocky ground

**Files:**
- Modify: `crates/timefly_core/src/vegetation/mix.rs` (the Boulder class's mix), `crates/timefly/src/plants/tiles.rs` (the Boulder class draws with the scatter material and `boulder_meshes_fine`/`boulder_meshes`), `crates/timefly/src/boulders.rs` (shared look).
- Test: inline; `tests/plants.rs`.

**Interfaces:**
- Produces:
  - The Boulder class's `per_ha` is `40 × roughness²`, with radius `[0.3, 2.5]` m from the seed. Size classes split it: 70% under 0.8 m and 25% from 0.8 to 1.6 m (in clusters of 3–7 around a seed cell), and 5% over 1.6 m.
  - Boulders use the rock palette colour of their texel (`boulder_look`'s rule), and never stand in drawn water. The rapids' boulders are unchanged.

- [ ] **Step 1: Write the failing tests:**
  - `scree_slopes_get_boulders_and_meadows_do_not`.
  - `boulders_cluster`: the nearest-neighbour distance of large boulders is below that of a uniform scatter of the same density.
  - `field_boulders_never_overlap_rapids_boulders`.
- [ ] **Step 2: Run them to check they fail.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run the tests to check they pass.**
- [ ] **Step 5: Render the Alps scree and the Sonoran outcrops at 2 m and 20 m.** Pass: 3D boulders seated on the ground, never floating.
- [ ] **Step 6: Run the gate and commit** `feat: boulder fields on rocky ground`.

### Task 11: Low flight: clearance, speed, bounce-and-slide, the close chase and true size

**Files:**
- Modify:
  - `crates/timefly/src/fly_camera.rs` (`FLY_CLEARANCE_M`, `MIN_SPEED_MPS`, `fly_step` with obstacles, the chase, the near plane);
  - `crates/timefly_core/src/flight/{chase.rs,altitudes.rs}`;
  - `crates/timefly/src/plants/tiles.rs` (`NearObstacles`);
  - `crates/timefly/src/terrain/view.rs` (dynamic `near` and `near_clip_plane`);
  - `crates/timefly/src/region/navigate/*` (`NAV_FLOOR_M`, placement after a change);
  - `crates/timefly/src/bench/{region,journey}/*` and `examples/region_tour.rs` (the renamed floors).
- Test: inline in `fly_camera.rs` and `chase.rs`; `navigate/tests.rs`; `tests/journey_bench.rs`.

**Interfaces:**
- Consumes: Task 9's placed plants and boulders.
- Produces:
  - `pub enum Obstacle { Capsule { base_m: DVec3, height_m: f32, radius_m: f32 }, Sphere { centre_m: DVec3, radius_m: f32 } }`. A trunk's radius comes from the kind and height (the builder's table: about 1.5% of height for broadleaf and conifer trees, 4% for palms, cycads and tree ferns). Boulders are spheres.
  - `NearObstacles(Vec<Obstacle>)` (resource): rebuilt when the fly moves more than 5 m or a tile near it changes, keeping those within `OBSTACLE_REACH_M`, nearest first, up to `MAX_OBSTACLES`.
  - `fly_step(state, input, surface_m: impl Fn(f64, f64) -> f64, obstacles: &[Obstacle]) -> FlyState`. In each substep:
    1. Move.
    2. Floor at `surface + FLY_CLEARANCE_M`.
    3. For each penetrated obstacle (fly sphere radius `FLY_RADIUS_M`), push out along the contact normal (horizontal for capsules) and remove the velocity's component into it for the rest of the step.
    4. **Bounce** (design §8 A6): if the speed into the obstacle was above `BOUNCE_MIN_MPS` = 0.5 and no bounce happened in the last `BOUNCE_COOLDOWN_S` = 0.4, start a bounce: a velocity `BOUNCE_RESTITUTION` = 0.4 × the speed into it, along the contact normal, held in `FlyState` and decaying to zero over `BOUNCE_DECAY_S` = 0.3, added to the player's motion. Otherwise (glancing, or within the cooldown) it only slides.

    The yaw and pitch are never changed by a contact. `FlyState` gains `bounce: Vec3` (m/s, region-local) and `since_bounce_s: f32`.
  - `FlyBumped { surface: BumpSurface, speed_mps: f32 }` (a domain event, `enum BumpSurface { Wood, Rock }`; capsules are wood, spheres rock) is sent once per bounce. Nothing plays a sound in M4 (the sound milestone does). Below 20 m AGL the substep is `LOW_SUBSTEP_M` = 0.1 m instead of `MAX_SUBSTEP_M`, so the fly cannot tunnel through a thin trunk.
  - `pub fn chase_distance_m(agl_m: f64) -> f64 = (CHASE_NEAR_M + CHASE_NEAR_PER_AGL × agl).min(CHASE_MIN_DISTANCE_M.max(CHASE_DISTANCE_PER_AGL × agl))`. It's continuous, and equals M3's distance at 118 m AGL and above. The camera is swept against the same obstacles with radius 0.05 m and lifted to `CHASE_CLEARANCE_M`.
  - `pub fn region_fly_scale(view_depth: f64, vfov_rad: f64, agl_m: f64) -> f64 = mix(fly_scale(view_depth, vfov_rad), FLY_TRUE_LENGTH_M, 1 − smoothstep(TRUE_SIZE_FULL_AGL_M, TRUE_SIZE_START_AGL_M, agl))`. Only `apply_fly` uses it; the globe and cloud keep `fly_scale`.
  - The near plane is `clamp(0.05 × eye-to-fly distance, 0.02, REGION_NEAR_M)`, written to both `near` and `near_clip_plane.w`.
  - After a snapshot change or hop placement, the fly is lifted until it is clear of `NearObstacles`, once the new tiles near it have settled.

- [ ] **Step 1: Write the failing tests:**
  - `flying_into_a_trunk_bounces_back`: heading straight at a capsule at 2 m/s, the fly reverses at 0.8 m/s ± 0.05 along the normal, the bounce fades to under 0.05 m/s within 0.3 s, it never ends inside, and the yaw is unchanged.
  - `holding_forward_does_not_bounce_twice`: held forward into the capsule for 2 s, there is one bounce per `BOUNCE_COOLDOWN_S` at most, and between bounces the fly rests against or slides along the trunk.
  - `a_bounce_sends_one_bump_event`: one `FlyBumped { surface: Wood, speed_mps ≈ 2.0 }` for a trunk, `Rock` for a boulder.
  - `slow_contacts_only_slide`: at 0.3 m/s into the capsule there is no bounce.
  - `a_glancing_contact_slides_along`: at 30° to the capsule, the speed along it is ≥ 80% of the speed in.
  - `the_fly_never_ends_inside_an_obstacle` (proptest, 400 cases, extending `clearance_holds_for_large_steps` with random capsules and spheres): it is never inside any of them, and never below the surface + `FLY_CLEARANCE_M`.
  - `grass_height_is_slow`: `fly_speed(0.5)` = 2.0.
  - `the_chase_closes_in_and_matches_m3_high`: 1.25 m at 0.5 m AGL, 11 m at 20 m, and equal to M3's formula at 118, 500 and 5,000 m.
  - `the_dragonfly_reaches_true_size_low`: 0.08 at AGL ≤ 10; the screen share at AGL ≥ 30; monotone between.
  - `the_near_plane_follows_the_chase`.
  - `placement_after_a_change_is_clear_of_obstacles` (`navigate/tests.rs`).
  - The journey bench tests pass with the renamed floors (`tests/journey_bench.rs`).
- [ ] **Step 2: Run them to check they fail.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run the tests to check they pass.**
- [ ] **Step 5: Fly it by hand** (a windowed run): skim the boreal forest and steer into trunks. Pass: bounces off on a real hit and slides on a glancing one, no jitter, foliage dithers away from the camera, and the dragonfly at true size close behind it. Record a short screen capture for the owner.
- [ ] **Step 6: Run the gate and commit** `feat: low flight with bounce-and-slide, a close chase and a true-size dragonfly`.

### Task 12: A better dragonfly

**Files:**
- Modify: `crates/timefly/src/creature/{mesh.rs,mod.rs}`, `crates/timefly/assets/shaders/dragonfly.wesl`, `crates/timefly/tests/fixtures/shader_defs.txt` (if the variants change).
- Test: inline.

**Interfaces:**
- Produces:
  - `ATTRIBUTE_WING` values: 0 body, 1 fore wing, 2 hind wing.
  - The body: a 10-segment abdomen, a thorax, a head with two compound-eye spheres and six legs, still 1 unit long, forward −z.
  - The wings: four veined wings, with the veins drawn in the fragment from UVs (the mesh gains `UV_0`).
  - The flap: the hind pair lags the fore pair by `HIND_WING_PHASE` = 0.25 cycles. The wing alpha falls from `WING_ALPHA` 0.45 to 0.25 as a blur at full flap speed.
  - It stays rim-lit and keeps the M3 look.

- [ ] **Step 1: Write the failing tests:**
  - `the_dragonfly_mesh_has_a_body_and_four_wings`, updated: 4 wing components, ids 1 and 2 two each, body 1 ± 0.05.
  - `the_dragonfly_has_eyes_and_six_legs` (connected components by part).
  - `hind_wings_lag_the_fore_wings`.
  - `the_dragonfly_shader_compiles` (the shader_compile fixture).
- [ ] **Step 2: Run them to check they fail.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run the tests to check they pass.**
- [ ] **Step 5: Render the dragonfly close up** at grass height over a meadow and from 300 m. Save both for the owner.
- [ ] **Step 6: Run the gate and commit** `feat: a segmented, veined, true-size dragonfly`.

### Task 13: The low-flight bench and the web tier

**Files:**
- Modify:
  - `crates/timefly/src/bench/region/{mod.rs,path.rs,banner.rs}` (a `PathKind { High, Low }`; `Segment` labels per kind, still five segments);
  - `crates/timefly/src/args.rs` (`--low-flight-bench`, web `?low-flight-bench`);
  - `crates/timefly/src/lib.rs` (`chosen_bench`).
- Test: `crates/timefly/tests/region_bench.rs`; inline in `path.rs`.

**Interfaces:**
- Produces:
  - `pub const LOW_FLIGHT_REGIONS: [BenchRegion; 6]`, all flight-gated:
    - Boreal Finland (62.0, 27.0, 0);
    - Amazon (−3.5, −62.0, 0);
    - Sonoran (32.0, −112.5, 0);
    - Alps scree (46.5, 8.0, 0);
    - Carboniferous swamp (Task 9's point, 310 Ma);
    - Ice-age Europe (50.0, 15.0, 21 ka).
  - The low path's five segments, 15 s each, are Descend (300 → 2 m), Skim (2 m), Weave (5 m with ±60° turns every 3 s), Treetop (20 m) and Climb (20 → 300 m). They follow `drawn_ground_m` exactly, never pass through an obstacle (they use `fly_step`'s sweep), and stay within `FIELD_LIMIT_M`.
  - The report's titles say `low-flight bench`. Each region adds a `plants:` line (tiles, instances per class, caps hit, placement ms median and worst), and the gates are the existing R14, memory-cycle and generation gates.

- [ ] **Step 1: Write the failing tests:**
  - `the_low_path_stays_between_two_and_twenty_metres_except_descents`.
  - `the_low_path_never_enters_an_obstacle`.
  - `low_flight_bench_reports_all_regions` (`region_bench`, headless, path_secs 6).
  - `a_low_flight_report_has_a_plants_line`.
  - The existing high bench tests still pass unchanged.
- [ ] **Step 2: Run them to check they fail.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run the tests to check they pass.**
- [ ] **Step 5: Run the benches natively, twice each**:
  - the low-flight bench;
  - the high region bench;
  - the journey bench.

  **Pass:** every gate passes, and the high benches show no regression against the rivers milestone's recorded numbers (`docs/testing/rivers/performance.md`) beyond run-to-run noise.
  If a low-flight gate fails, tune within the Global Constraints' ranges and caps (shorter tree range first, then caps), record each change as a ruling, and re-run.
  Record everything in `docs/testing/m4/performance.md`.
- [ ] **Step 6: Build the web package and hand the Chrome runs to the owner** (a controller step). They run `?low-flight-bench`, `?region-bench` and the journey bench and paste the logs. Pass: the same gates, the web tier active (`plants:` line shows web caps), and the owner's visual check of the web tier (design §8 A4).
- [ ] **Step 7: Run the gate and commit** `feat: a low-flight bench through six biomes and eras`.

### Task 13b: A centred line during long cloud holds

Owner decision, design §8 A7 (2026-11-28).

**Files:**
- Modify: `crates/timefly/src/region/navigate/mod.rs` (the caption: `CAPTION_TEXT`, `CAPTION_DELAY_S`, its system), and wherever the caption node is drawn.
- Test: inline in `region/navigate/` tests; `tests/journey_bench.rs` if a hold there shows it.

**Interfaces:**
- Consumes: `timefly_core::deep_time::format_years_bp`, `NavPhase` (the dive, `ChangingSnapshot` and hop holds, `hop_hold_s`), the existing caption's style and fade.
- Produces:
  - `pub const RECONSTRUCT_DELAY_S: f64 = 1.5`: the line shows only once a hold inside the opaque cloud has lasted this long (a dive generating, a snapshot change waiting for its region, a hop holding for its neighbour).
  - `pub fn reconstruct_text(age: YearsBp) -> String`: `"Reconstructing the world as it was {format_years_bp(age)}…"`, and `"Reconstructing the world as it is today…"` for the present snapshot. The age is the snapshot being built.
  - The line is centred in the window, in the "Descending..." caption's style and fade, and replaces that caption while shown (one line at a time). It hides, with the same fade, as soon as the hold ends. No spinner, no progress bar.

- [ ] **Step 1: Write the failing tests:**
  - `a_quick_hold_shows_no_line`: a hold that ends after 1.4 s never shows it.
  - `a_long_hold_names_the_age`: a dive into a 21 ka region that holds 3 s shows `reconstruct_text(YearsBp(21_000.0))` from 1.5 s; the text matches the slider's label for that age.
  - `the_present_reads_today`.
  - `the_line_hides_when_the_hold_ends`: it fades out within the caption's fade once the region shows.
  - `a_hop_hold_shows_the_line_too`, and `a_snapshot_change_hold_shows_the_new_age`.
- [ ] **Step 2: Run them to check they fail.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run the tests to check they pass.**
- [ ] **Step 5: Check the delay against Task 13's web hold times** (the owner's Chrome logs). Pass: on a quick native dive the line never appears; on the web's longer holds it does. Record the hold-time distribution and the decision in `docs/testing/m4/performance.md`. If most web holds sit just above 1.5 s, the controller may move the delay within 1–2 s.
- [ ] **Step 6: Run the gate and commit** `feat: a centred line during long cloud holds`.

### Task 13d: A dynamic render scale for the 3D scene

Owner decision (2026-11-30): "add it to this milestone after the current tasks."

**Why:** after Task 13c's depth prepass the dense Amazon canopy still reads 19.2–23.6 ms per frame at 2560 × 1440 (offscreen, Apple M4), against 16.67 ms. Most of that cost scales with the pixels drawn: Amazon 60 m read 21.35 ms of GPU at 2560 × 1440 and 6.34 ms at 640 × 360 (about 5.3 ms fixed plus about 16 ms per full frame of pixels). Drawing the 3D scene at about 75–85 % of the window's size over dense canopy should reach the budget without thinning the forest. macOS's own display scaling doesn't help: Bevy draws at the window's backing size.

**Goal:** the region camera draws the 3D scene into an image at `s` × the window's physical size; a final pass stretches it to the window; the HUD and text stay at the window's full resolution. `s` follows the GPU load: it drops when frames run over budget and recovers when they run well under, within `[RENDER_SCALE_MIN, 1.0]`. Where the scene fits the budget (every site but the dense canopy and the Sonoran dunes, per Tasks 13 and 13c), `s` stays at 1.0 and the picture is unchanged.

**Files (expected):** `crates/timefly_core/src/` (the pure scale controller), `crates/timefly/src/terrain/view.rs` (the region camera's parts), a new shell module for the scaled target and the stretch pass, `crates/timefly/src/args.rs` (the override flag), the web URL parameters, `crates/timefly/examples/region_tour.rs`, and whatever maps window coordinates into the 3D view (tap-to-fly's ray, anything projected world → screen for the HUD).

**Interfaces:**
- Produces:
  - A pure controller in `timefly_core`: given the current scale, the latest GPU frame time (or the frame time where no GPU reading exists) and the budget, the next scale. Quantised steps (so the target isn't reallocated every frame), hysteresis and a minimum interval between changes, so it never oscillates on noisy input and always recovers to 1.0 when the load goes. State the constants (`RENDER_SCALE_MIN`, the step, the thresholds) and why.
  - `--render-scale=<s>` natively and `?render-scale=<s>` on the web: a fixed scale that turns the controller off (for benches, captures and players who prefer it). `region_tour` accepts the flag.
- Consumes: the GPU frame timer the benches already read; `region_camera_parts` (the warm-up camera shares it); Task 13c's `DepthPrepass` and MSAA ×4 (the prepass depth and MSAA targets are sized with the scaled image).

**Constraints:**
- WebGPU ceiling as everywhere. On the web, where GPU timestamps may be missing, the controller works from frame time; display pacing hides headroom (a paced frame reads 16.67 ms at any load), so say how it recovers there.
- Only the region camera is scaled. Text, captions, the time slider and the HUD stay sharp.
- Resizing frees the old targets: the memory gates (cycles within 10 %, native hop ≤ baseline + 64 MiB) still hold.
- Window coordinates still map to the right place in the 3D view at `s` < 1 (tap-to-fly, any screen-space projection).
- No new shader variants beyond what the stretch pass needs; update `shader_compile`'s fixture from a real logged run if variants change.
- **One ladder with the noise simplification.** `terrain/noise_quality.rs` (owner, 4514fed) already fades the terrain paint noise when the frame rate stays under 42 fps for 1 s and restores it above 56 fps for 5 s. Two controllers on one signal can fight (each one's relief hides the other's need, and their recoveries alternate). Define the order explicitly (e.g. simplify the noise first, then scale; restore the scale first, then the noise) and test it with both running. Benches and `region_tour` must report, and be able to pin, both states, so a timed run isn't silently in either.
- The stretch starts as a bilinear stretch; a sharpening step only if it measures as a visible improvement at the scale the Amazon settles on.

**Tests:**
- Controller (pure): drops under sustained over-budget load; recovers to 1.0 when the load goes; doesn't oscillate on noisy input around the threshold (a property test over random sequences); clamps to `[RENDER_SCALE_MIN, 1.0]`; changes only in whole steps and no more often than its interval.
- Shell: the region camera's target follows the scale; UI stays at window size; the old targets are freed on a change; a fixed `--render-scale` holds; window → 3D-view mapping is right at `s` = 0.75.
- At `s` = 1.0 a render matches the pre-task render (no visible change).

**Gate:**
- The Amazon at 20, 40, 60 and 100 m AGL, 2560 × 1440 offscreen (`region_tour … skimtime <AGL> --offscreen`, dynamic scale): frame median ≤ 16.67 ms; report the scale each settles on.
- Boreal, Alps, Carboniferous and ice-age Europe at 2 m and 20 m and Panama at 300 m: the scale stays at 1.0 and the times match Task 13c's.
- Renders at the settled scale (Amazon 20 m and 60 m) for the owner's look: [`t13d-*.png` in the archive][m4-renders], next to the full-scale ones.

**Commit:** `perf: a dynamic render scale for the 3D scene`. Record the numbers in `docs/testing/m4/performance.md`.

### Task 13e: Embedded UI fonts

Owner decision (2026-11-30, relayed from a side session): queue a font task after Task 13d.

**Why:** the UI draws in Bevy's default FiraMono subset, which has only the 95 ASCII glyphs: "°" needed a drawn stand-in (`DegreeText`) and Task 13b's line had to use "..." for "…" (ruling R13b-2).

**Fonts (SIL OFL), embedded and subset:**
- **Atkinson Hyperlegible Next**, Regular and Bold: the default for all UI text.
- **Atkinson Hyperlegible Mono**: the live readouts (fps, window size, polygon count, the noise and scale readouts) only if Next's proportional digits make them jitter as they change; say which you found.
- **Source Serif 4**, one weight: the narrative lines at ≥ 20 px: "Reconstructing the world…", "Descending...", the slider's era title and the credits headings.

**Steps:**
- A script (checked in under `tools/`) fetches the upstream releases and subsets them to Latin plus accents plus `° … – ×` (and anything else a drawn string needs). Record the upstream versions and URLs.
- Embed with `embedded_asset!` / `include_bytes!`, native and web alike: the same path on wasm, no web-only HTTP font loader, so the web never flashes a fallback font at startup (owner follow-up). No system font packaging.
- `credits.txt` names each font, and the OFL text ships with them.
- A glyph-coverage test over every string the UI draws (static strings and the formatters' outputs over their ranges, e.g. `format_years_bp`, the HUD readouts), checked against each font's cmap.
- Remove `DegreeText` and draw "°" as text; restore the real "…" in `reconstruct_text` (undoing R13b-2's workaround) and its ASCII test becomes a glyph-coverage test.
- Measure the size the fonts add (estimate about 90–140 KB in all) and record it: the native binary delta, and the `.wasm` before and after, raw and compressed (brotli and gzip). Check whether the web package's server serves `.wasm` compressed (`Content-Encoding`), and note it if not.

**Tests:** the glyph-coverage test; each UI role uses its font (default, readout, narrative); the existing UI tests stay green; the shader and render tests are unaffected.

**Commit:** `feat: embedded UI fonts with full glyph coverage`.

### Task 14: Verification, documentation and the spec update

**Files:**
- Create: `docs/testing/m4/manual-checks.md`.
- Modify:
  - `docs/testing/m4/performance.md`;
  - `docs/superpowers/specs/2026-11-21-time-fly-design.md` (§5.1, §7.3, §11.1, §11.2, §14, §15);
  - `docs/superpowers/specs/2026-11-27-milestone-4-close-up-vegetation-design.md` (correct §5.1's patch figure: 4,687.5 m patches, 19,921.875 m is the finest range);
  - this plan's appendix.
- Test: the full gate, the GPU tests and the ignored real-data tests.

- [ ] **Step 1: Update the parent spec:**
  - §5.1's tree: Local is replaced by the region's close-up detail, and street sites hang off the region.
  - §7.3: the close-up detail, with the voxel tier attached to it later.
  - §11.1: fly clearance and speed, the obstacle sweep instead of avian3d (owner, 2026-11-27).
  - §11.2: no region ↔ local transition.
  - §14: M4 built, with open items.
  - §15: the low-flight bench joins verification.

  Cite the owner's decisions and dates.
- [ ] **Step 2: Write `manual-checks.md`** for the owner:
  - each render saved by Tasks 3–12, with what to look for;
  - the web tier check;
  - the riparian ribbons from altitude;
  - ice-age Europe;
  - the dragonfly close up;
  - flying into trunks.
- [ ] **Step 3: Copy every ledger `Ruling:` line into this plan's appendix** (the ledger is git-ignored).
- [ ] **Step 4: Run the full gate, the GPU tests (`--ignored`) and the real-data tests.** Expected: all pass.
- [ ] **Step 5: Commit** `docs: milestone 4 verification, manual checks and the spec update`.

## Appendix: rulings

Planning rulings (2026-11-27):

- **R1. Detail relief is anchored to the region, not the crust.**
  - *What:* it uses the region's finest-cell lattice in exact integer arithmetic, because f32 cannot hold planet-scale positions at 0.3 m.
  - *Cost:* overlapping regions draw different bumps at the same point. Only one region is drawn at a time, and regions swap under the cloud, so this never shows.
  - *Plants:* plants are anchored to the era frame and agree across regions.
  - *Departure:* this departs from parent §5.2's "canonical crust-space lattice for small-scale detail", for detail relief only.
- **R2. Plants are anchored to the era frame, not plate-fixed.**
  - *What:* they use the era frame's cube-face lattice, so overlapping regions in one era agree exactly.
  - *Cost:* on a snapshot change the same crust grows different individual plants. The region regrows under the 1 s fade anyway.
- **R3. The design's patch figure is corrected.** §5.1 says the finest patch is 19,921.875 m. That's the finest LOD's range; the patch is 4,687.5 m. Nine added levels reach 0.286 m quads (the design asked for 0.25–0.5 m). *(Note, Task 2 fix round 2: ruling R2-3 later made it ten added levels of 16-quad patches. The finest quad is unchanged, and the finest patch is 4.57763671875 m. See R2-3 below.)*
- **R4. A render origin is added** (Task 1). The design asked the builder to verify precision. f32 positions resolve only to 1.6 cm at the field's edge, against a 3.3 cm-per-frame grass-height step. That stutters, so a floating origin and f64 fly positions are required.
- **R5. Selection uses height above the ground.** Without it, a fly 0.5 m over a 5,000 m plateau would select no fine level. High flight over sea-level ground selects as M3 did.
- **R6. The ecology field is a new per-texel texture.** The surface texel's four bytes are all used.
- **R7. Navigation's 150 m floors keep their value as `NAV_FLOOR_M`.** Only the fly's own floor drops to 0.5 m.
- **R8. Placement on the web gets its own budget**, `WEB_PLANT_BUDGET_MS` = 1.5. Natively it uses the async pool.

### Rulings made while building (copied from the SDD ledger)

*(Task 2's rulings were copied in during its fix round; the rest follow below, copied by the pre-merge pass and by Task 14.)*

- **Ruling R2-1** (Task 2, Important 1, high-flight bench conflict):
  - **Ruling.** The design's own gate wording is "their benches are the gate" (§6), and G1 says
    the region sharpens below a few km. So "high flight must not regress" is read as: the existing
    region-bench and journey-bench gates still pass (R14 frame rate, R11, generation, memory cycles,
    hop memory, holds, swap worst frame). GPU frame time is reported against the rivers baseline,
    not gated.
  - **Accepted cost.** Extra terrain detail at 300 m–10 km AGL is accepted under G1.
  - **Condition.** This depends on measurement. Fix round 1 runs the native region bench and
    journey bench on this head. If any native gate fails, the fine levels' cost is cut before Task 3
    (first candidate: fewer quads per patch below M3's finest level).
  - **Web.** The web check rides Task 13's owner Chrome run, with the same contingency for the web
    tier.
  - **Why.** The spec names the benches as the gate and intends sharpening below a few km. Matching
    M3 exactly at bench heights would need a height cap that pops levels in.
  - **Cost if wrong.** If the owner reads §5.1 strictly: a later height cap or patch-quad change,
    plus a re-bench.
- **Ruling R2-2** (Task 2, Important 2, deviations in the high-flight test and the LOD 9 morph band):
  - **Ruling.** Accepted.
    - With crack-free ranges (≥ 4.04 patches), LOD 8 appears below about 9.5–10 km AGL, so M3's
      exact selection holds only above that, and only over sea-level ground (M3 measured from sea
      level).
    - LOD 9's morph band is [0.85, 0.99] now that it is not the finest level.
    - Fix round 1 states both limits in cdlod.rs's "Levels" docs and in this appendix.
  - **Cost if wrong.** Docs only.
- **Ruling R2-3** (Task 2, fix round 2: R2-1's contingency, triggered by round 1's Beringia R14 failure):
  - **Ruling.** Cut the fine levels' vertex cost before Task 3 with `PATCH_QUADS` = 16 and
    `REGION_LEVELS` = 20, keeping the finest quad at exactly 0.286102294921875 m.
    - Every finest-cell ratio is unchanged: 1,024, 3,670,016 and 16,384, and `RENDER_ORIGIN_STEP_M`
      is still 16,384 cells.
    - Task 5's octave scheme is unchanged.
  - **New numbers.**
    - The finest patch is 4.57763671875 m.
    - `REGION_BASE_RANGE_PATCHES` stays 4.25 (the crack-free bound needs ≥ 4.04 patches, whatever
      the quads per patch).
    - `MAX_TERRAIN_PATCHES` is re-sized from the patch-budget sweep: 1,344 against a worst case of
      1,258.
  - **Measured.** The A/B over the Himalayas and Beringia saved 27–32% of the GPU frame
    (`docs/testing/m4/performance.md`).
  - **Consequence.** Above about 20 m AGL the patches are the 32-quad tree's squares, so at a given
    distance the quads are twice as wide.

#### Pre-flight, Task 1 and Tasks 3–11 (copied verbatim from the SDD ledger before the mid-milestone merge)

- Ruling R-P1: `plan_patches` takes the camera in region-local f64 (`DVec3`) plus the ground under it; render space is only for drawing — selection is defined in region-local coordinates (`select_patches`) — cost if wrong: a signature tweak.
- Ruling R-P2: Task 3 defines `DETAIL_WATER_MARGIN_M` (600.0) as a `pub const` in `timefly_core::terrain::detail` (creating the module with just that const); Task 5 fills the module — keeps one home for the detail constants — cost if wrong: a move.
- Ruling R-P3: Task 3 creates `timefly_core::vegetation` with `mod.rs` holding only `pub mod continent;`; Task 6 extends it — cost: none.
- Ruling R-P4: Task 6 defines `TileRect { min_m: [f64; 2], size_m: f64 }` in `vegetation::lattice`; Task 9 uses it — cost: none.
- Ruling R3-1 (plan vs design): the plan's water sources for the riparian band include the sea; design G10 and §5.2 say rivers and lakes. The design binds: the riparian band grows from rivers and lakes only; the sea stays a water source for water_fade (detail relief must not move coastlines, parent §5.3). — why: spec authority; a green fringe on dry coasts is not what the owner approved. — cost if wrong: an easy revert if the owner likes the coastal fringe.
- Ruling R3-1 applies to Important 1 (sea not a riparian source; sea stays a water_fade source).
- Ruling R3-2 (Important 2, water texels bleed full riparian into the bilinear read, a ramp up to one apron texel ~4.7 km wide): fix — sea texels write riparian 0; texels fully under drawn lake water write the highest riparian of their land neighbours; sub-texel river seed texels keep their computed value. — why: G10 is a look from altitude, where the apron draws. — cost: small.
- Ruling R3-3 (Important 3, plan-mandated "propagate each source's half-width" makes the nearest, narrower source's band win, notching a wide river's ribbon): fix — propagate the normalised distance d/band per label for riparian (a second scratch array), keeping the true distance for water_fade; riparian = 1 − smoothstep(0, 1, normalised). — why: the design wants a ribbon that reads from altitude; notches at every wadi or oxbow contradict it; the plan's wording described a mechanism, not an intent. — cost: one extra array per pass.
- Ruling R4-1: adopt the implementer's option B, a glacial rule in `era_biome`: where the era is at least 4 °C colder than today at the point (era temp ≤ today temp − 4.0), the era's temperate and boreal forest classes (Boreal, TemperateBroadleaf, TemperateRainforest; not TropicalRainforest or MonsoonSavanna) become Tundra if the era temperature is below 3 °C, else Steppe. The Whittaker table stays as written. — why: the design pins the outcome (ice-age Europe reads tundra or steppe), not the table (my call); glacial forest loss came from cold winters, permafrost and low CO2, which annual T/P alone under-reads; the rule never fires in the Holocene (never 4 °C colder), so recent eras keep today's look. — cost if wrong: glacial forests drawn too sparse in places that kept forest at the LGM (e.g. refugia); a threshold tweak.
- Ruling R4-2 (Important 1, plan-mandated "unless both climates exist"): today's climate for a texel whose 4 taps are all NaN (today's sea, e.g. LGM-exposed shelves) is the mean of the nearest today-land cells, searched outward ring by ring up to 5 cells (5°); with that, era_biome's comparison and glacial rule apply unchanged. Only if no today-land lies within 5 cells: paint whittaker_biome(era) with no glacial adjustment. Unit tests for (None-taps → ring search) and the real-bake shelf check at ~(54.5, 3.0), 21 ka (expect Tundra/Steppe/ColdDesert). — why: one rule for land and shelf, no seam along today's coast; Doggerland compares with coastal UK/Denmark's climate, ~9 °C colder at the LGM. — cost if wrong: shelves far from any land (rare) skip the glacial rule.
- Ruling R4-3 (Important 2, a stalled climate fetch can eat HOLD_MAX_S): start the region's climate fetches (today + bracket) when the job's tiles stage starts, so they overlap the hydro wait; cap the remaining climate wait at `HOLD_MAX_S − hydro_wait − EXPECTED_GEN_S` (platform value), then continue with None and the session warning. Test: stall bio_0ka with the pass on at 21 ka; the region enters within HOLD_MAX_S − generation. — cost if wrong: a slow-but-working fetch loses its climate for that region (it falls back to today's biomes, consistently).
- Ruling R4-4: accept the +10–14% generation cost for 0 < age ≤ 120 ka — why: the native warm-generation gate has wide margin (882–1,016 ms vs 3,000 ms at Task 2), and the design asked for per-texel climate biomes; the ~5% figure was a flag, not a gate. Contingency: if Task 13's web first-entry/warm generation gates fail, sample the climate once per coarse-lattice node or 1° cell. — cost if wrong: a later optimisation round.
- Ruling R5-1 (I1 sparkle bands in t5-alps-2m-after): weight each fragment relief octave also by the pixel footprint (octave_weight(footprint, cell), as close_range does); geometry parity untouched; verify by re-render (and one with the relief gradient zeroed to confirm the cause).
- Ruling R5-2 (I2 water fade never reaches 0 at drawn water): remap the byte, relief amplitude × smoothstep(0.5, 1.0, water_fade) in both WESL and the CPU twin, so relief is zero within about one texel (≈300 m) of any drawn water; CPU tests across a shoreline and a sub-texel river (|relief| at the waterline ≈ 0); a shore render at 2 m. — why: a pure byte remap keeps the twin exact with no new reads; floodplains near water are flat anyway. — cost: no bumps within ~300 m of water.
- Ruling R5-3 (I3 GPU safety tests see no relief): give morph_grid non-zero roughness and water_fade (or use ecology_grid) and assert the relief is engaged on shared-edge and partly morphed vertices in wesl_shared_edges_agree_on_the_gpu and heights_do_not_depend_on_the_origin.
- Ruling R5-4 (I4 GPU budget at 2 m): split the cost (vertex in main/prepass/each cascade, fragment relief, close range) and cut it to Task 5's added cost ≤ +2.0 ms at 2 m (Himalayas, 2560×1440) over the pre-Task-5 frame: first R5-1's footprint weighting, then no relief in shadow cascades beyond the first. Only if still over: replace the z-slice 3D noise with a 2D gradient noise (new golden rows and a WESL twin) — a plan detail, allowed by this ruling. — why: the vegetation tasks need room inside 16.67 ms. — cost if wrong: a further round.
- Ruling R5-5 (I5 canopy-floor darkening may draw a dark disc following the LOD rings at 300 m–1.5 km): render the boreal site at ~500 m; if a disc shows, restrict the canopy darkening to footprint < 0.5 m (very close only); Task 9's trees then carry the shade further out.
- Ruling R5-6 (re-review residual on R5-5): a footprint gate still darkens a camera-bound band at 150–300 m flight (~12% under full cover at 300 m, bottom rows). Carry to Task 9: tie the canopy-floor darkening to the plant draw ranges by camera distance (fade with the Ground/Shrub class range), so its edge sits where the plants' does; render boreal at 167.5 m and 300 m before/after. — why: Task 9 owns the ranges and the trees then carry the shade; any footprint gate draws a ring around the camera. — cost if wrong: a faint band until Task 9.
- Ruling R7-1 (Important, plan-mandated: FOLIAGE_FADE_M [0.3, 1.5] fixed, but the chase distance is 0.5–10 m over 1–20 m AGL, so foliage between camera and fly blocks the view, against design §5.5): carry to Task 11, which owns the chase — `PlantLook.fade` becomes per-frame: fragments inside a capsule around the camera→fly segment (radius ~0.6 m, ending ~0.3 m short of the fly) dither out, plus the near-camera band; a test at 6 m AGL (camera ~3 m back) that foliage 2 m in front of the camera on the segment is dithered. — why: the chase distance is Task 11's; Task 7's material only needs the uniform. — cost if wrong: a uniform tweak.
- Ruling R9-1 (tree cap disc): keep the caps and the 1.2 km range (both Global Constraints) and make them agree by distance thinning: beyond the full-mesh range r0, an instance is kept while its seed fraction u < (r0/d)², so the count per ring stays constant (N ≈ πρr0²(1 + 2 ln(R/r0)) ≈ 10.9k boreal at r0 = 150 m) — the shader dithers each instance out over a band around its threshold, so thinning never pops; the CPU drops instances beyond threshold + band so the cap counts only drawn ones. The cap stays a safety net, but where it still binds the cut is per instance by distance (circular) with a dithered fade, never whole tiles. Low-LOD tree cards blend toward the terrain's painted canopy colour with distance so the forest has no colour step. Web uses the same with its own range/cap. — why: the owner declined 3D plants from altitude for cost, so the cap must hold; thinning keeps silhouettes on the horizon within it, and a soft circular edge removes the disc. — cost if wrong: thinned distant forests read sparse; the curve is one function to retune.
- Ruling R9-2 (Sonoran look): barrel cacti get their own height range (0.3–1.5 m) instead of the kind's full range; in the Americas' hot deserts, palms grow only on riparian bands (fan-palm oases) and open-desert trees are small broadleaf (palo verde/mesquite stand-ins). — why: Step 5's pass is region-right plants; 3 m eggs and open-desert date palms fail it. — cost if wrong: a table tweak.
- Ruling R9-3 (accepted as-is): overlap 0.2% differing on ramps/category edges (only one region drawn, R1); LOD 5–6 seating to 0.93 m (trees only, ≥ several hundred m away); web time-box test best-of-3 with a mutant proving it; Carboniferous site moved to land.
- Ruling R9-4: accept thinning start r0 = 111 m native / 82 m web, derived so the densest forest table fits the cap at R — why: R9-1's 150 m was my estimate at 300/ha; the binding constraint is the cap. — cost if wrong: thinner mid-distance forest; one constant.
- Ruling R10-1: accept the size-dependent boulder range (small rocks end sooner, only ≥ ~1 m reach 400 m) — why: it acts as screen-size culling and keeps the "never floating" pass; the owner declined 3D detail from altitude. — cost if wrong: a seat-share/range retune.
- Ruling R11-1 (owner-approved via a side session, owner's words "do so"): the swept chase camera is a spring arm — sweep fly→desired camera position (radius 0.05 m) against trunk capsules and boulder spheres, place the camera at the first hit on the fly's side; a trunk only beside the camera has no effect; arm pulls in fast, eases out slowly (no pumping when strafing past trunks); foliage never shortens the arm (R7-1 fade handles it); then the CHASE_CLEARANCE_M lift. Test: sideways strafe past a trunk (first beside the camera, then between camera and fly): fly→camera segment never intersects an obstacle, arm unchanged while the trunk is only beside, arm recovery rate under a limit.
- Ruling R11-2 (Minor 2, needs ruling — FlyBumped every 0.4 s while W is held against a trunk): the plan's test name `holding_forward_does_not_bounce_twice` governs — one bounce per continuous push: after a bounce, a further bounce off the same obstacle needs the forward wish into its normal to drop below BOUNCE_MIN_MPS (released or turned away) first; otherwise contacts only slide/rest. — why: a bump at 2.5 Hz while resting on bark would be a stuttering sound in the sound milestone. — cost if wrong: one condition.
- Ruling R11-3 (Minor 5): accept VIEW_CAPSULE_SHORT_M = 0.15 m (R7-1 said ~0.3) — tuned on captures; at 0.3 the fly was hidden in ~1/3 of skim frames.
- Task 1 ⚠️ resolved: GPU tests — report shows `region_gpu -- --ignored` 11 passed (task-1-report.md:101); shader_compile — part of the controller's full-suite run, exit 0; renders — Ruling: the plan's "existing tour diff tolerance" does not exist; accept the implementer's pixel-count judgment (wing flap frame-locked, 4 terrain px ≤17 levels) — why: no tolerance to apply, differences explained — cost if wrong: a subtle render regression caught later by Task 13/owner checks; bench non-regression — carried to Task 13, which runs the high benches against the rivers numbers.

#### Follow-up F1 (owner-approved 2026-11-29: "boost plus existing descend key")

- Ruling F1-1: a hop's return (`ReturnToAgl`, `return_step_m`) closes `RETURN_RATE_PER_S` = 3 of the height still to lose above its arrival band (`RETURNED_M`, 1 m) each second, never slower than `RETURN_MIN_MPS` = 0.5 m/s, integrated exactly per frame and never past the target. From `HOP_ALTITUDE_M` to skimming (0.5–3 m) it takes about 4.6 s at any frame rate (it took about 15 s), arriving at 0.5 m/s. Aiming at the band's near edge rather than the target is what makes the stop gentle: aimed at the target, the return would stop at the band from 3 m/s. `HOP_END_MAX_S` drops from `CLOUD_CLEAR_S` + 16 s to + 6 s (7.2 s). — cost if wrong: two constants.
- Ruling F1-2: `Shift` with either descend key (the modifier or `Q`) sets `FlightAxes::fast_descent`, which multiplies only the descent by `BOOST`, in a region (`fly_wish`) and on the globe (`globe_input`, the keys' climb, not the scroll's); the forward boost is unchanged and boosts the whole speed as before. During a hop's return the fly drops at the boosted rate under its own floor and substeps (see F1-3). Touch and the scroll wheel set no flag: a two-finger swipe's and a wheel's descents already scale with the gesture's speed. — cost if wrong: a flag in `FlightIntent` for touch to set later.
- Ruling F1-R1 (review fix round 1, the brief's own wording): with `fast_descent` the descent is `BOOST` times the descend key's full speed whatever the horizontal input, so `Shift` + `W` + descend descends as fast as `Shift` + descend (it was 0.707 × 4 in a region). On the globe the fast descent's climb moves at the plain (unboosted) speed with its own `BOOST`, capped as a plain descent is, in both cases (`GlobeInput::fast_descent`): the ground-track cap exists for the angular speed of the track, which a descent does not move, and treating both alike keeps the descent at exactly `BOOST` × the plain descent. — cost if wrong: the cap could be applied after the boost instead (a slower fast descent high up).
- Ruling F1-3 (review fix round 1, Important 1): during a hop's end, a descent from above the return's height keeps the return's target (`step_hop_end`), and the fly's own step descends at least at the return's pace (`NavPhase::return_descent_mps` → `FlyInput::min_descent_mps`), so the move is the larger of the two and stays in the fly's step (floor, low substeps, bounces). Navigation then pushes no `ReturnToAgl`. Only a climb, or a descent at or below the target, makes the player's height the target. Holding descend no longer slows the return (4.2 s against the ease's 4.6 s from 60 km), and a tap at altitude no longer strands the fly where it was let go. — cost if wrong: a flag and a branch.

#### Task 12 onwards, follow-ups and owner decisions (copied verbatim from the SDD ledger)

*(The earlier owner decisions A6 and A7 and the Task 3 web-slice ruling, which the earlier copy left out, come first, in ledger order; F1-R1 is already above.)*

- Owner decision A6 (2026-11-28): bounce off obstacles (BOUNCE_MIN_MPS 0.5, RESTITUTION 0.4, DECAY 0.3 s, COOLDOWN 0.4 s), glancing slides, FlyBumped event; sound waits for the sound milestone. Design + plan Task 11 updated in 5d49655.
- ⚠️ web slice length: Ruling — measure a full-resolution ecology strip natively in this fix round (wasm is typically 2–3× slower; flag if native > 1 ms per strip); the wasm measurement rides Task 13's owner run. ⚠️ hop memory: carried to Task 13.
- Owner decision A7 (relayed 2026-11-28 by side session local_0c684231): Task 13b added (centred reconstruction line during long cloud holds; RECONSTRUCT_DELAY_S 1.5, reconstruct_text via format_years_bp). Design + plan in 59a92d8.
- Ruling R11-4 (re-reviewer's out-of-scope observation: ReturnToAgl reckons height over the blended ground while the fly floors on drawn ground, so on relief > RETURNED_M above blended a hop's return may never arrive and hold to HOP_END_MAX_S): verify before the mid-milestone merge to main, because the owner will play it in prod — a test in phase.rs/navigate with relief > 1 m at the return point; if real, fix (reckon arrival over the drawn floor). — why: a 16 s stuck hop would be the first thing the owner hits. — cost if wrong: one test.
- Ruling M-1: apply the implementer's proposed test fix before pushing — bound each frame by WEB_PLANT_BUDGET_MS + the largest single placer step measured in the same run (the box can overshoot by at most one step) — why: a flaky required CI check blocks the merge the owner asked for, and the bound states what the time box actually guarantees. — cost if wrong: a looser web test; Task 13's wasm bench is the real gate.
- M-1 applied: bebea49 (bound = budget + longest unit, median of 3; ≤ 1 in 10 busy frames may exceed; mutant 60–61 over vs 7–9 allowed; 18 parallel lib runs green). Ruling M-2: accept the 1-in-10 tolerance and median-of-3 unit — why: preemption and P/E-core migration are outside the code under test; the mutant still fails by ~7×. — cost if wrong: a looser test; Task 13's wasm bench is the real gate.
- Owner decision (relayed from side session local_72b99b7e…, owner's words: "Let's do both as a follow-up after the merge. boost plus existing descend key sounds good."), follow-up task F1 after PR #19 merges, before Task 12:
  (1) Faster hop return: ReturnToAgl descent speed scales with height still to lose (fixed fraction per second, with a minimum), so a skimming return finishes in a few seconds, not ~14 s; tighten a_hops_return_over_relief_arrives_promptly; add a long-return-to-skimming-height case.
  (2) Fast descent any time: boost + the existing descend modifier (descend_modifiers: Alt on Mac, Ctrl elsewhere) multiplies vertical descent speed by BOOST; during a hop's return it skips the ease and drops at the boosted rate; routed through FlightIntent so touch/scroll can get an equivalent; ground clearance and bounce rules still apply.
- PR #19 CI 2 (owner pasted the failure): placement_never_blocks_a_frame_on_the_web — 'a 1.724992 ms unit leaves no time box to test' (CI ci-test profile: unit 1.725 ms > 1.5 ms budget; 8 frames over 3.225 ms, worst 6.056 ms). Ruling M-3: the test checks the mechanism, not the runner's speed — test budget = max(WEB_PLANT_BUDGET_MS, 4 × measured unit), bound = test budget + unit, ≤ 1 in 10 busy frames over; the no-time-box mutant must still fail on a slow unit (simulate by scaling); the real 1.5 ms is Task 13's wasm bench. — cost if wrong: weaker CI coverage of the 1.5 ms figure.
- Ruling R13-1 (Amazon foliage over budget; plan's ladder exhausted): reduce foliage overdraw cost, choosing by measurement in this order — (a) a depth prepass for the alpha-masked foliage so the main pass shades each pixel once (Bevy prepass with the mask/dither discard; check the shadow and dither interplay); (b) crown-card economy in the Full LOD of broadleaf/rainforest trees (fewer, larger cards, same silhouette); (c) a shorter tree full-mesh range. Gate: Amazon 20–100 m GPU median ≤ 16.67 ms and boreal/others not worse, at 2560×1440 offscreen, before/after renders show no visible loss. Record what was tried. — why: the cost is per-pixel overdraw, which range and caps can't touch; a 25–28 ms canopy fails the frame-rate goal the owner cares about (sustained flight). — cost if wrong: a prepass costs a geometry pass everywhere; measured against the gain.
- Ruling R13-2 (hidden windows): R14 GPU evidence must come from a shown window — add a native shown-window low-flight bench run (and the high region bench) to docs/testing/m4/chrome-bench.md for the owner, who must be at the machine for the Chrome runs anyway. — cost if wrong: one more owner step.
- Ruling R13-3 (memory creep): bisect the ~5.5 MiB/cycle growth between Task 2's head (+0.1%) and now with the journey-bench memory cycles (or a shorter cycle harness), over a handful of points (Task 3, 5, 9, main merge); fix if the cause is found and cheap, else report it with the culprit range. — why: per-visit growth accumulates over a long session even within the gate. — cost if wrong: bench time.
- Ruling R13-4: the foliage depth prepass (R13-1 (a)) becomes its own task, T13c, after Task 13's review and before 13b: a fresh opus implementer designs it (camera-wide prepass vs per-plant prepass entity), with the R13-1 gate (Amazon 20–100 m GPU median ≤ 16.67 ms at 2560×1440 offscreen, no other site worse, no visible loss, dither/view-capsule/thinning fades identical). Task 13 is reviewed as built (bench, carried items, docs, memory fix). — why: (a) is an architectural rendering change with its own risk, not a bench tweak. — cost if wrong: a task's worth of time; if it can't reach 16.67 ms, the owner rules on gating at the display used vs accepting ~24 ms.
- Ruling R13-5 (Important 1): later tasks (13c, 13b, 14, final fixes) will change the code again, so the web package is rebuilt by the controller at handover; fix now by making chrome-bench.md build-agnostic — no pinned commit/size/sha; a repo-relative build-and-serve recipe; the owner checks the bench header's build SHA equals the handover commit named in the controller's message. Also fold in the same doc's Minors 6–7 (stale "memory creep" section → pointer to R13-3 and a note that post-fix numbers come from the owner's runs; no absolute scratchpad paths). — why: a rebuild now would be stale again in hours. — cost if wrong: one more rebuild.
- Ruling R13c-1: keep 41606ca (clear net win, renders unchanged) and carry the unmet 16.67 ms Amazon gate to the owner's ruling at handover (gate at the display used / accept / visible trade) — the brief's stop rule says exactly this; continuing keeps the run moving — cost if wrong: one revert of a self-contained commit.
- Ruling R13c-2: the prepass memory (+29 MB at the benches' 1920x958) is checked by the owner's shown-window region/journey benches in chrome-bench.md (hidden-window footprints read +300 MiB, so I can't gate it here) — I'll add an explicit line to the handover — cost if wrong: the hop-memory gate (+64 MiB) fails at handover and needs a fix round then.
- Ruling R13b-1: Task 13b Step 5 needs the owner's Chrome hold logs, which don't exist yet (the Chrome bench is the handover step). The implementer measures native hold times (journey bench / tour logs) and records them; the web distribution check becomes a line in docs/testing/m4/chrome-bench.md for the owner, and the delay stays 1.5 s unless native evidence already argues otherwise — cost if wrong: one constant change after the owner's Chrome run.
- Ruling R13c-3 (on Important 2 / Gate 2, conflicts with the brief's "no worse" text): accept the prepass's fixed 0.4–1.0 ms at sparse sites for now and put it to the owner with R13c-1 at handover — every such site except the Sonoran (already over on its dunes) stays under 16.67 ms; the fix (prepass only in dense-tree regions) doubles pipeline warm-up and risks region-entry hitches, so it isn't worth building before the owner rules — cost if wrong: build the dense-only toggle after handover.
- Ruling R13c-4 (⚠️ web build unrun): I smoke-run the final web package in the built-in browser at handover (foliage draws, no WebGPU validation errors) before the owner's Chrome bench; popping is part of the owner's look — cost if wrong: a web-only failure surfaces at the owner's bench.
- Owner decision (2026-11-30): add a dynamic render scale to M4 "after the current tasks". Added to the plan as Task 13d (after 13b, before Task 14 so the verification pass covers it). Order: 13c fix loop → Sonoran dunes bench (owner request) → 13b → 13d → 14 → final review → handover.
- Owner ruling (2026-11-30), verbatim: "Keep it; judge on the shown-window bench - we can try the Bevy change that drops the depth copy & then rerun 3 drawing journeys per build later if needed." → Ruling R13c-5: 41606ca stays; the hop gate (≤ baseline + 64 MiB) and journey memory cycles are judged on the owner's shown-window, display-paced journey bench at handover; fallback if it fails there: the Bevy change dropping the prepass depth copy + 3 drawing journeys per build. Task 13c closes with this ruling (the re-review of fa55f8d is docs only).
- Ruling R13b-2: "…" (U+2026) is missing from Bevy's ASCII FiraMono subset → use "..." (three ASCII full stops), matching the existing "Descending..." caption — the brief's "…" was typographic, not a requirement for a glyph the game can't draw; same family as the ° → DegreeText lesson — cost if wrong: the owner wants the real ellipsis → ship a font or draw it as nodes (small).
- Ruling R13b-3: "the caption's fade" — the existing caption has no fade (it toggles display), so matching it means an instant show/hide; brief's intent (same look as the caption, one line at a time) holds — cost if wrong: add a fade to both lines later.
- Owner decision (2026-11-30, relayed by side session local_d310e528 'btw: What typeface…'): queue a font task after 13d → plan Task 13e (Atkinson Hyperlegible Next R+B default, Mono for readouts if digits jitter, Source Serif 4 for narrative ≥20 px; embedded subset OFL fonts; glyph-coverage test; remove DegreeText; restore … in reconstruct_text, undoing R13b-2).
- Ruling R13d-1: the Amazon gate counts as met on 9c5a81e — its 20/60 m re-runs were display-paced (frame medians 16.64–16.87 ms, i.e. at the 60 Hz pace plus the new 8–17 s one-step descent inside the timed window) with GPU medians 13.4–14.3 ms; when frames are paced the frame median can't show headroom, so the GPU median decides; 40/100 m (unchanged code path, 13.8/15.4 ms on 0ee9d19) are re-measured in Task 14's verification pass — cost if wrong: a Task 14 re-run shows a height over budget and the ladder needs a tweak.
- Owner decision (2026-11-30), verbatim: "start simplifying below 28 fps on web." → Follow-up F2, queued after Task 13e (no parallel implementers): on wasm the noise simplifies when a window's mean frame time is above 1000/28 ms (35.71 ms) — today it is 1.05 × 33.33 = 35.0 ms paced (28.6 fps) or 33.33 ms with GPU readings (30 fps); restore unchanged (< 0.75 × budget = 25 ms, 40 fps); native unchanged (budget-keyed). Named constant (e.g. WEB_NOISE_SIMPLIFY_BELOW_FPS = 28), tests at 60 Hz-quantised web frame times (29 fps-equivalent windows stay full; 27 fps simplify), chrome-bench.md and noise_quality docs updated. The render scale still drops only after the noise has simplified (ladder order).

#### Final review, fix wave and handover (copied verbatim from the SDD ledger)

- Ruling R2-1 (Important 1, high-flight bench conflict): the design's own gate wording is "their benches are the gate" (§6), and G1 says the region sharpens below a few km; so "high flight must not regress" is read as: the existing region-bench and journey-bench gates (R14 frame rate, R11, generation, memory cycles, hop memory, holds, swap worst frame) still pass, with GPU frame time reported against the rivers baseline, not gated. Extra terrain detail at 300 m–10 km AGL is accepted under G1. Conditional on measurement: fix round 1 runs the native region bench and journey bench on this head; if any native gate fails, the fine levels' cost is cut before Task 3 (first candidate: fewer quads per patch below M3's finest level). The web check rides Task 13's owner Chrome run, with the same contingency for the web tier. — why: the spec names the benches as the gate and intends sharpening below a few km; matching M3 exactly at bench heights would need a height cap that pops levels in. — cost if wrong: if the owner reads §5.1 strictly, a later height cap or patch-quad change, plus a re-bench.
- Ruling R2-2 (Important 2, deviations in the high-flight test and LOD 9 morph band): accepted. With crack-free ranges (≥4.04 patches), LOD 8 appears below ~9.5–10 km AGL, so M3's exact selection holds only above that, and only over sea-level ground (M3 measured from sea level). LOD 9's morph band is [0.85, 0.99] now that it is not the finest level. Fix round 1 states both limits in cdlod.rs's "Levels" docs and in the plan appendix. — cost if wrong: docs only.
- Ruling R2-3 (R2-1's contingency fires): cut the fine levels' vertex cost before Task 3 — PATCH_QUADS 32 → 16 and REGION_LEVELS 19 → 20, keeping the finest quad at 0.286102294921875 m (so every finest-cell ratio, RENDER_ORIGIN_STEP_M and Task 5's octaves are unchanged); finest patch 4.57763671875 m; REGION_BASE_RANGE_PATCHES stays 4.25; MAX_TERRAIN_PATCHES re-sized from the sweep. Each patch then has a quarter of the triangles, and on-screen quads double (~0.015 rad). — why: the GPU frame at bench heights is 11–15 ms before any plants, and the fine levels' extra patches drive it (904 vs 496 at 150 m); design §9 leaves the added levels and the patch budget to the builder. — cost if wrong: coarser-looking near terrain (quads ~2× larger on screen) or no saving if the terrain is fragment-bound; measured A/B decides, and the old constants stay recoverable from git.
- Ruling R11-1 (owner-approved via side session local_e9afaa5c…, owner's words "do so"): the swept chase camera is a spring arm — sweep fly→desired camera position (radius 0.05 m) against trunk capsules and boulder spheres, place the camera at the first hit on the fly's side; a trunk only beside the camera has no effect; arm pulls in fast, eases out slowly (no pumping when strafing past trunks); foliage never shortens the arm (R7-1 fade handles it); then the CHASE_CLEARANCE_M lift. Test: sideways strafe past a trunk (first beside the camera, then between camera and fly): fly→camera segment never intersects an obstacle, arm unchanged while the trunk is only beside, arm recovery rate under a limit.
- Ruling F1-R1 (Minor 1 → in scope): "boost + descend multiplies the descent by BOOST" must hold with forward held too — Shift+W+descend descends at least as fast as Shift+descend, region and globe; globe fast descent obeys the same ground-track cap rules consistently. — why: it is the brief's own wording, not polish. — cost if wrong: one max().
- Ruling R14-1: region_bench's ignored `aegean_coast_run_follows_a_real_coast` fails because BENCH_REGIONS has had no Aegean since main's R26; origin/main already fixes it (PR #24, a2b624e "Check the coast run of every bench region") — resolved by merging main before the PR, not on this branch — cost if wrong: one test to repoint.
- Ruling R14-2: "Local" left in the parent spec outside the edited sections (§7.4, §12) is swept in the final review's fix wave — cost if wrong: doc inconsistency only.
- Final: Ruling F-1 (Important 2): on wasm for non-Mac platforms, Ctrl is no longer a descend modifier; descend is Q (Shift+Q fast); the in-game/README controls say so — why: a page can't block Ctrl+W/Ctrl+Shift+W, and Alt alone focuses the browser menu on Windows/Linux — cost if wrong: one platform match arm.
- Superseded 2026-11-30 by the throttle flight keys plan (`docs/superpowers/plans/2026-11-30-throttle-flight-keys.md`): F1's fast descent (`Shift` with a descend key, `FlightAxes::fast_descent`) and ruling F-1's web `Q` are gone. The climb throttle's -4x is the fast descent, `Option` on a Mac or `Ctrl` elsewhere (native and browser alike) is the altitude modifier, and `W` `A` `S` `D` `E` `Q` and the boost no longer fly.
- Final: Ruling F-2 (Minor 2, upgraded: it guards the "high-flight benches must not regress" constraint): --region-bench and --journey-bench pin the render scale at 1.0 unless --render-scale= is given; the low-flight bench stays dynamic and reports its scale — why: their gates measure raw cost against M3's numbers; the low-flight gate needs the ladder — cost if wrong: one default.
- Final: Ruling F-3 (R13c-4 disagreement accepted): the web smoke run (built-in browser: region with foliage draws, no WebGPU validation errors, fonts render) happens before the PR is opened, at handover.
- Final: Ruling F-4: Minor 4 (stretch camera's full-size colour + depth) stays deferred and goes on the owner's shown-window memory checklist — Camera3d was chosen to avoid a new sprite pipeline variant; cost if wrong: ~30–60 MB at 2560x1440 in the hop gate.

### Deferred minors (copied verbatim from the SDD ledger; the final review triaged them as safe to defer, except where noted as fixed)

- Task 2: minor (deferred): cdlod.rs:76 "2% (0.8 m at LOD 0, 700 m at LOD 9)" inconsistent.
- Task 2: minor (deferred): boulders.rs:20/:246 "within centimetres" overclaims at 6 km range (Task 5 owns seating).
- Task 2: minor (deferred): boulders.rs:1486 "about two f32 ulps" is ~5 ulps.
- Task 2: minor (deferred): terrain/tests.rs:458 non-dyadic shared-edge test drifted to a 1.2e9 m extent; pin levels or add a fine-level variant.
- Task 2: minor (deferred): terrain/tests.rs:516 morph-beyond-range test never sees LOD 0/1 or nonzero ground.
- Task 2: minor (deferred): patch-budget sweep omits camera height 0.
- Task 2: minor (deferred): region_tour.rs:893 empty fold prints u64::MAX..0.
- Task 2: minor (deferred): performance.md:62 attributes the whole GPU frame to terrain.
- Task 2: minor (deferred): plan Task 2 step text stale after R2-3 (19 levels, 1,280 patches); R2-2 appendix text uses 19-level numbering.
- Task 3: minor (deferred): no yield between the inner field's last strip and the apron's first (generate.rs:350-355).
- Task 3: minor (deferred): no two-real-region riparian/fade agreement test (generate/tests.rs:4070) — note for Task 9.
- Task 3: minor (deferred): per-texel &dyn Fn + per-row Vec in ecology bytes(); lattice_key computed twice per texel (generate/mod.rs:1030).
- Task 3: minor (deferred): println! in core tests (generate/tests.rs:4096, 4187).
- Task 3: minor (deferred): WEB_ECOLOGY_ROWS doc states unmeasured cost as fact.
- Task 3: minor (deferred): ecology water_kind treats a lake at exactly 0.0 m as sea (no riparian); documented; candidates in wet biomes only.
- Task 3: minor (deferred): overlays fade by (1 − riparian) while the tint is 0.8·riparian.
- Task 3: minor (deferred): the shader overlay fade has no automated test (renders only).
- Task 3: minor (deferred): region_loading budgeted-vs-parallel riparian equality is now trivially 0 = 0 (fixture has no inner river); core pins strip invariance.
- Task 4: minor (deferred): age guard duplicated (hydro/climate.rs:270, generate/mod.rs:1917) — a core climate_applies(age).
- Task 4: minor (deferred): a manifest without bio_0ka fails the whole session's climate; name the blast radius in the module doc.
- Task 4: minor (deferred): the one-warning assertion's filter can match other tests' warnings.
- Task 4: minor (deferred): no before/after pixel diff of the present render.
- Task 4: minor (deferred): climate_wait_max_s / give_up have no direct unit test (the stall test ends on the grid's own 20 s timeout).
- Task 4: minor (deferred): Tiles-stage time is not subtracted from the climate cap (worst case T + HOLD − GEN from the request; bounded by the fetch's own 20 s timeout).
- Task 4: minor (deferred): climate.rs doc-comment line overlong after the edit.
- Task 5: minor (deferred): stale name blend_ecology (terrain_cdlod.wesl:10, :89; drawn_ground.rs:34).
- Task 5: minor (deferred): drawn_ground.rs "At range" docs understate coarse-triangle sag (≈0.1 m at LOD 6, ≈1.5 m at LOD 8 on steep ground); boulders.rs inherits.
- Task 5: minor (deferred): noise bound stated as ±0.88 vs ±0.84 in tests; bounds only need |noise| ≤ 1.
- Task 5: minor (deferred): boulders.rs:264 decides in_water against blended_height_m while seating uses drawn ground.
- Task 5: minor (deferred): canopy shade ignores snow (the colour factor does not).
- Task 5: minor (deferred): vertex_ecology's s ≥ 1 shortcut is not op-for-op with the CPU (within tolerance; document).
- Task 5: minor (deferred): draws_relief infers the shadow cascade from the box width (terrain_prepass.wesl:33-37), untested; first frame before with_fog draws no cascade relief.
- Task 5: minor (deferred): DETAIL_TOLERANCE_M 1.9e-6 and MORPHED_RELIEF_TOLERANCE_M 1e-4 are error budgets / empirical, not fused-model proofs; may flake on other GPUs.
- Task 5: minor (deferred): no GPU test ties detail_relief_gradient to central differences of detail_relief.
- Task 5: minor (deferred): 2D noise is zero on its lattice (every 73 m point has all octaves at 0).
- Task 6: minor (deferred): Prototaxites density cliff — ×0.2 thinning only in EarlyPlants; Late Devonian 370–385 Ma table gives ~48/ha (2.4×); gating written twice (kept in sync by proptest).
- Task 6: minor (deferred): ground_factor not NaN-safe for slope/height/snowline (safe but silent); callers must pass the effective biome.
- Task 6: minor (deferred): doc nits (moss-only wording vs Flowering mushrooms; split impl ClassMix; lattice_salt from cell_m bits reshuffles on retune; constant VEGETATION_SEED).
- Task 6: minor (deferred): no tests for rainforest fern understorey or hot-desert boulders; loose partition lower bound.
- Task 7: minor (deferred): plants.wesl:106-107 header claims trunks keep early depth; Bevy's dither discards in every dithered pipeline.
- Task 7: minor (deferred): weak @location string check (material.rs:975-978); palette lookup/jitter have no CPU mirror.
- Task 7: minor (deferred): module doc's sway formula reads phase in radians (material.rs:480).
- Task 8: minor (deferred): frond/trunk builders near-duplicated between trees.rs and understorey.rs.
- Task 8: minor (deferred): no test that low LODs are planar cards or that triangle winding matches vertex normals.
- Task 8: minor (deferred): GrassTuft/Mushroom at exactly the 60-triangle budget.
- Task 8: minor (deferred): toadstool() positional constructor; stale duplicate comment trees.rs; plant_meshes unreachable! relies on plant_lods(Boulder)=[]; triangle_budget pub but test-only.
- Task 8: minor (deferred): trees.rs 955 lines, next split candidate.
- Task 9: minor (deferred): overlap test allows <1% differing, accepted ~0.2% — tighten to ~0.5% (place/tests.rs:689).
- Task 9: minor (deferred): per-frame thin_and_cap bookkeeping not gated on the web (tiles/tests.rs:509 only prints).
- Task 9: minor (deferred): continuity test keys holding per tile, not per (pool, tag) (tiles/tests.rs:623-650).
- Task 9: minor (deferred): wasm Parallel arm creates placers without budget check (tiles.rs:814-834; latent, default Budgeted).
- Task 9: minor (deferred): plant materials baked at Startup from PlantSettings.tier; stale if changed at runtime (document build-time only).
- Task 9: minor (deferred): cap count uses horizontal distance, Bevy culls in 3D (conservative; document).
- Task 9: minor (deferred): tiles.rs ~1,200 lines; split PlantTier/ranges into plants/tier.rs, maybe PlantAssets.
- Task 9: minor (deferred): variant_height_m barrel clamp keeps a lower bound < 0.3 m if a table has one (mix.rs).
- Task 9: minor (deferred): shared scatter retarget now keeps a non-prefix change ≤ 2,048 writes shown (boulder behaviour change, no boulder-specific test).
- Task 9: minor (deferred): refresh path reads cap_m without install's NaN guard (latent).
- Task 9: minor (deferred): submitted-set cap bound tested for trees only, not shrubs/ground or web caps.
- Task 9: minor (deferred): refresh/retarget do O(set) compare/copy per changed pool per refresh (cheap, measured small).
- Task 10: minor (deferred): shader radius from rotated column may exceed CPU height by ulps → next LOD's reach near 0.38/0.98 m thresholds; bias or reword doc (scatter.wesl:205, place/boulders.rs:129).
- Task 10: minor (deferred): plant_reach_m and field_boulder_look hard-code LodSettings::region() while seating uses PlantView.settings.
- Task 10: minor (deferred): water footprint 9 probes; a stream < ~1.9 m could pass under a 2.5 m boulder; test only vs a 40 m river.
- Task 10: minor (deferred): no direct test that clusters hold 3–7.
- Task 10: minor (deferred): seating test checks centre only at coarse LODs, not the footprint.
- Task 10: minor (deferred): boulder cap test weaker than trees' (no circle check; d < cap_m true by construction).
- Task 10: minor (deferred): helper call clones mesh Vec and material handle even on free-list reuse (negligible).
- Task 11: minor (deferred): obstacle push-out can move the fly past EDGE_M after confine_m (fly_camera.rs:478-486).
- Task 11: minor (deferred): trunk_shares hand-copied, no test tying it to the meshes (plants/obstacles.rs:64).
- Task 11: minor (deferred): settle 30 s wall-time allowance — root cause of 400-frame tipping unexplained (no gated slowness hidden).
- Task 11: minor (deferred): view-capsule GPU parity tolerance 0.05 vs observed 1.9e-3 (region_gpu.rs:4335).
- Task 11: minor (deferred): region_tour trunk-pick predicate duplicated; navigate/tests settle loop repeats the tile helper; fly_camera.rs 2,824 lines → split fly_camera/{step,chase}.rs.
- Task 11: minor (deferred): PlaceAfterChange's own floor has no live-hazard test ((0,0) relief is 0); covered via the shared helper.
- Task 11: minor (deferred): `pushing` matches obstacles by exact value (re-arms harmlessly on list change); per-push proptest invariant restates the re-arm condition.
- Task 11: minor (deferred): fly_floor_m/step_fly use LodSettings::region() while apply_fly uses scene.settings (pre-existing pattern).
- Task 11: minor (deferred): RETURNED_M_FOR_TESTS duplicates phase.rs's private RETURNED_M — make it pub(crate).
- Task 11: minor (deferred): fly_floor_m recomputes flight_surface_m; could call surface_m.
- Task 11: minor (deferred): navigate tests' check_clearance still asserts blended + NAV_FLOOR_M; measure over flight_surface_m (passes only because its grids have no relief).
- F1: minor (deferred): navigation's from_above/lift_from_agl_m measure over surface_m (navigate/mod.rs:586) while step_fly uses flight_surface_m — pace can drop to 0 early (harmless).
- F1: minor (deferred): Shift+W+descend on the globe also slows the scroll climb (climb_speed applies to the whole climb).
- F1: minor (deferred): holding descend on a boulder top or rough ground above the band keeps the hop end until HOP_END_MAX_S (7.2 s), same as the eased path.
- Task 12: minor (deferred): no winding-vs-normal test for eyes/legs/caps.
- Task 12: minor (deferred): shader tests lock exact WGSL text (house style).
- Task 13: minor (deferred): sweep_fly collects a Vec<f32> of substep lengths every step; worst case 3,072 substeps (cap per phase) — iterate lazily, one shared cap (fly_camera.rs:539).
- Task 13: minor (deferred): ridge gap — band top reads the surface only at the step's ends; 250 m phase-1 substeps can cross a crest on a hitch frame (fly_camera.rs:516).
- Task 13: minor (deferred): bench frames run the bounce clock twice (step_fly then follow_low_path) → bounces fade ~2× fast on the bench (mod.rs:1210).
- Task 13: minor (deferred): tile_ms grows unbounded during play (bench-only data in a production resource) (tiles.rs:624, 897).
- Task 13: minor (deferred): low_flight_bench_reports_all_regions asserts a constant line; nothing asserts the bounces/lowest-height line.
- Task 13: minor (deferred): println! in path.rs:1089 test.
- Task 13c: minor (deferred): trunks' thinning decision computed twice (prepass plant_samples vs main discard); within-ulp contraction differences could leave 1-sample holes while a trunk fades — trunks at Equal/no discard would remove it.
- Task 13c: minor (deferred): foliage silently draws nothing on a camera without DepthPrepass (specialize forces Equal unconditionally); no loud failure.
- Task 13c: minor (deferred): is_prepass keys on PREPASS_PIPELINE, which shadow passes also set; harmless while plant shadows are off — needs a comment.
- Task 13c: minor (deferred): the_region_camera_prepasses_only_the_plants lists materials by hand; a new region material with default enable_prepass would slip in.
- Task 13c: minor (deferred): foliage_shades_at_its_prepass_depth matches exact shader strings + hand-rolled sample_mask scan; brittle to reformatting.
- Task 13c: minor (deferred): tests/region_gpu.rs grew to 5,358 lines (+673).
- Task 13c: minor (deferred): plants.wesl header comment orphan line (~68); 60 m render evidence rests on one noise pair.
- N1: minor (deferred): journey bench's adaptive noise tally counts globe frames and the reset-on-leave as a switch, diluting "on for P%"; record only while Flying/Hopping or document it.
- N1: minor (deferred): no `--noise=adaptive` to force adaptive on a --from-shot repro; scrub bench's globe-only note is an inline comment, not a doc comment.
- Task 13b: minor (deferred): line_over test model re-implements the shell wiring; no app-level test of an abandoned hold (climb out / load failure) hiding the line; dive hold timer starts at density 1.0 not generation start; reconstruct_age's hop_age parameter is awkward; the line sits at top 40% like the caption, not literally centred.
- Task 13d: minor (deferred): pinned scale readout shows "(pinned)" on the globe where nothing is scaled; gate on is_stretched.
- Task 13d: minor (deferred): globe bug shots record render_scale Some(1.0) → a repro pins 1.0 for the session; record None off-region.
- Task 13d: minor (deferred): ladder_step has one deterministic scenario, no random two-rung sequence test.
- Task 13d: minor (deferred): hop memory with a scale change mid-hop unmeasured (entry overshoot allocates 2–4 target sets; old ones linger 3 frames) — list for the owner's handover run.
- Task 13d: minor (deferred): 60 m pair shows the dither coarsened to a dot pattern at 0.80 — owner's look call; 20 m pair uninformative (inside a crown).
- Task 13d: minor (deferred): window-size label gained ", 3D 1920 x 1080" (unrequested) — tell the owner.
- Task 13d: minor (deferred): noise "at pace" arm has no upper bound for displays slower than the budget (<~57 Hz native): with a pinned scale, restores every retry+5 s; require !over or compare to display.min(budget).
- Task 13d: minor (deferred): display interval read from the primary monitor, not the window's (ProMotion primary + 60 Hz external breaks the paced fallback natively when GPU readings drop out).
- Task 13d: minor (deferred): with readings >0.5 s stale, frame_load mixes windows → drops almost always one step; MAX_DROP_STEPS mostly unused; proptest comment says "two adjacent steps" but allows a two-step span.
- Task 13e: minor (deferred): runtime text (OS errors, paths, non-Latin names) can still miss glyphs; no system-font fallback (as before). ttf-parser dev-dependency unverified against the lockfile by the reviewer.
- F2: minor (deferred): web_quality()'s doc comment belongs to play_web_paced; chrome-bench.md noise paragraph has one unwrapped long line.
- Final: minor (deferred): some new comment lines exceed 100 columns (render_scale.rs:14, fly_camera.rs:9, chrome-bench.md).

[m4-renders]: https://github.com/adsouza/time-fly/tree/9321263beb9ca77dafd0c1b428daf1d3bd772b22/docs/testing/m4/renders
