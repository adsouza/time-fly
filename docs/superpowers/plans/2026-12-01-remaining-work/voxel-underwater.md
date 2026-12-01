# Voxel tier and underwater: scoping survey

Survey of `main` at 923a799 (read only; nothing built or run). Paths are relative to
`/Users/adsouza/Code/time-fly`. "Spec" means `docs/superpowers/specs/2026-11-21-time-fly-design.md`
and "M4 spec" means `docs/superpowers/specs/2026-11-27-milestone-4-close-up-vegetation-design.md`.
The owner's draft and shader are in the repo as `reference/draft/bevy-hybrid-lod-architecture-v4.md`
and `reference/draft/voxel_surface_nets.wesl`. They are byte-identical to the copies in `~/Downloads`.

## Bottom line

- **Neither feature has any code.** A grep for voxel, underwater, swim, surface_nets, cave and
  overhang under `crates/` finds only comments saying underwater is out of scope
  (`crates/timefly/src/water.rs:52-55`). The old `voxel_window` uniform slot was renamed `origin`
  in M4 (M4 plan line 127), so the CDLOD shader has no clip hook any more.
- **Underwater should come first.** It sits on systems that are already built: real
  bathymetry in the height fields, the water textures, a WESL `blended_water` with a golden
  test, and `DistanceFog`. It mostly changes flight rules and shading. The voxel tier is new
  geometry, possibly the app's first compute pipeline, and it brings a new collision model.
  Two of its five named uses (reefs and seafloor) need underwater shading before anyone can see them.
- **The owner has to decide how big the voxel tier is.** If voxels only add rock on top of the
  height field (overhangs, arches, sea stacks, reefs, ledges), there is no CDLOD–voxel seam to
  fight, and the fly's height-field floor stays valid. If they also carve (caves, undercuts below
  the ground, tunnels), the CDLOD terrain has to be clipped inside a blend band. Every system
  keyed on height above ground would also need rework: flight floor, patch selection, speed,
  camera lift and view ranges. That roughly doubles the work.

---

## A. Underwater

### A1. What the spec asks for

- §1: "You fly through the air and swim through water". The session is to "drift, dive, surface".
- §7 preamble: every level shares "the **underwater pipeline** (§7.6)".
- §7.6: "Beer–Lambert depth absorption and animated caustics on terrain, voxels and buildings
  below the water surface." Also: "When the camera is underwater, switch to dense underwater fog,
  colour grading and drifting particles."
- §11.1: the creature "flies in air and swims underwater (it tucks its wings and changes how it
  moves)".
- §7.5: the water plane has Fresnel, a depth tint and foam. Lakes and rivers are built (rivers and
  lakes milestone).
- §5.1 and §14 item 4: underwater attaches to the region's close-up detail, after M4.
- Draft §4: when `camera.y < sea_level`, switch `DistanceFog` to dense exponential scattering and
  add grading and particulates. Draft §5.4: buoyancy and drag through avian3d. The spec overrides
  avian3d with a hand-rolled step (§11.1, M4 design §8 A3).
- Earlier milestones put it out of scope explicitly: M2 design line 293 ("The camera never goes
  below `max(terrain, 0) + clearance`, so underwater stays out of scope"), M3 design line 71
  ("Swimming … out of scope") and M4 spec line 30 (a non-goal).

### A2. What exists today (hooks and modules it would attach to)

| What | Where | Relevance |
|---|---|---|
| Fly floor = max(drawn ground, drawn water) | `crates/timefly/src/fly_camera.rs:835` `flight_surface_m`; rule in module docs `:18-25`; `FLY_CLEARANCE_M` `:108` | **The one gate that keeps the fly out of the water.** Underwater swaps this floor for the seabed while the fly is submerged. |
| Pure flight step | `crates/timefly/src/fly_camera.rs:422` `fly_step`, `:414` `fly_speed` (speed proportional to height above ground) | The swim mode goes here (pure, property-testable). |
| Chase camera lift | `crates/timefly_core/src/flight/chase.rs:208` `lift_above_ground`; used at `fly_camera.rs:304` (`region_chase_pose` `:292`); `CHASE_CLEARANCE_M` `crates/timefly_core/src/flight/altitudes.rs:33` | Today the camera is lifted above `flight_surface_m`, so it cannot go under the water. |
| Water surface | `crates/timefly/src/water.rs` (1,934 lines): single-sided, `AlphaMode::Mask(0.0)` opaque (`:609`, asserted by the test at `:1819-1824`); depth pulled *toward* the camera (`WATER_DEPTH_PULL` `:79`, `WATER_PULL_M`); no prepass and no shadows (`:575-590`) | Seen from below the surface is back-face culled. The depth pull assumes a camera above. |
| Waves, CPU side | `water.rs:510` `water_waves`, `:332` `SWELL_FADE_AGL_M`, `:375` `swash_amplitude_m`, `:426` `water_tint(depth_m)` | A CPU height for the surface under the camera, needed for the crossing test. |
| Water sampler, both copies | `timefly_core::terrain::blended_water` (`crates/timefly_core/src/terrain/mod.rs:146`), `blended_surface_m` `:272`; WESL `blended_water` `crates/timefly/assets/shaders/terrain_cdlod.wesl:597`; GPU golden test `wesl_water_matches_rust` (`crates/timefly/tests/region_gpu.rs:3517`) | Gives the water level and thickness at any fragment, which absorption and caustics need. |
| Terrain material | `crates/timefly/src/terrain/material.rs:1-40` binding table (100–109). The terrain does **not** bind the water textures (`:19-20`). `TerrainParams.camera.w` is sea level (`:284`) | Caustics and absorption on terrain need the water textures bound (`Rgba32Uint`, `u_int`). |
| Seabed geometry | Heights carry real bathymetry (the water tint is keyed by floor depth). Detail relief is **faded to zero in and near water** (`crates/timefly_core/src/terrain/detail.rs:19-26`, `DETAIL_WATER_MARGIN_M` = 600 m) | The seabed is the bare 293 m-texel bilinear surface, so it would look like a smooth plain from below. |
| Fog | `crates/timefly/src/sky.rs:198` `distance_fog`, `:106` `fog_visibility_m`, `:379` `tint_camera`. The terrain shader remaps fog distance (`TerrainParams.shading`, `terrain/view.rs:71` `ViewRanges`, `:122` `fly_view_ranges` keyed by height above sea level) | Hook for underwater fog. The view ranges could also shrink the far plane underwater, which saves frame time. |
| Plants and boulders | `crates/timefly_core/src/vegetation/place.rs:26,437-447`: no plant in drawn water. Boulders exist only in rapids (`crates/timefly/src/boulders.rs`) | Nothing grows on the seabed. Instanced pools (`crates/timefly/src/scatter.rs:236` `ScatterPool`) can carry particles and seabed scatter. |
| Creature | `crates/timefly/src/creature/mod.rs` (wing flap in `dragonfly.wesl`, bank, pitch and bob are visual only) | Needs a swim pose (wings tucked, no flap). |
| Navigation | `crates/timefly/src/region/navigate/phase.rs` (hops and snapshot changes keep "height above the ground", `:33-34`, `:244`, `:284`) | A swimming fly that hops or changes snapshot needs a rule. |
| Test tooling | `crates/timefly/tests/region_gpu.rs` (headless compute golden tests), `crates/timefly/examples/region_tour.rs`, `bench::region` / `bench::journey` | Underwater bench paths and goldens can reuse these. |

### A3. What building it would involve

**Components**
1. **Swim flight (core).** Add a pure submerged mode to `fly_step`. Under water the floor becomes
   the drawn seabed (`drawn_ground_m`) plus clearance. Add a ceiling at the surface with a
   crossing rule (dive in, break out), a maximum depth, drag and buoyancy feel, and speed scaled by
   depth or height above the seabed. Split `flight_surface_m` into "ground" and "water surface".
   Navigation needs rules for climbing out (a hop lift from under water surfaces first), for
   snapshot changes (the new era's sea level may leave the fly in rock or in air), and for the
   throttle limits.
2. **Camera.** The camera's "underwater" state is keyed on the eye, not the fly: the 1 m chase
   offset means the camera crosses later than the fly. Never let the near plane straddle the
   surface. Either push the eye out of a ±near-plane band around the swell-displaced surface
   (a CPU twin of `waves.wesl` exists in Rust), or draw a waterline split in post. Allow the
   camera below the surface in `lift_above_ground` when the fly is submerged.
3. **The surface from below.** Draw the water double-sided, or add an underside entity with
   Snell's window and total internal reflection tinting. Invert or disable the depth pull when the
   camera is under the surface. **Owner decision:** does the water stay opaque from above?
   (Caustics on a shallow seabed are only visible from above if the water becomes partly
   transparent.)
4. **Submerged shading.** In `terrain.wesl`, and later the voxel, boulder and building shaders:
   Beer–Lambert absorption over the view path in water, and animated caustics (two scrolling
   layers, on `globals.time`, which is virtual time) wherever a fragment is below `blended_water`'s
   level. This means binding the two water textures into the terrain material.
5. **Underwater look.** Switch `DistanceFog` to dense, short, blue-green fog. Feed the terrain's
   fog remap (`ViewRanges`) from a negative height. Add `ColorGrading` on the region camera, hide
   or retint the sky dome, attenuate the sun and ambient light with depth, and add drifting
   particles (a small instanced pool around the eye).
6. **Seabed content.** Let detail relief and close-range colour appear on the seabed. Keep the
   shoreline fade so the coastline never moves (§5.3), but fade back in with depth. Add sand
   ripples, a seabed palette per era and biome, and optionally era-correct seabed scatter
   (stromatolites before about 540 Ma, then reefs and seagrass and kelp, with no fauna, §2).
   Without this the dive reveals a smooth, featureless plain.
7. **Creature.** A swim pose: wings folded back, no flap, a slight body undulation.
8. **Web budget.** Underwater should be *cheaper* than flight: short fog lets the far plane and
   view ranges shrink. Patch selection already keys on height above the seabed
   (`terrain/mod.rs:417` `ground_under_m`). Shadows can be cut or faded at depth. Caustics are
   per-pixel ALU work on the terrain, so the render-scale ladder covers them.

**Existing modules that change:** `fly_camera.rs` (step, floor, chase), `timefly_core::flight::{chase, altitudes}`,
`region/navigate/{phase,mod}.rs`, `water.rs` plus `water.wesl` and `waves.wesl`, `terrain/material.rs`
plus `terrain.wesl` and `terrain_prepass.wesl` (new bindings), `terrain/view.rs` (ranges),
`sky.rs` (fog, dome, ambient), `creature/` plus `dragonfly.wesl`, `scatter.rs` (particles),
`timefly_core::terrain::detail` and its WESL mirror (seabed relief), `vegetation/place.rs`
(only if seabed scatter is in scope), and the benches and `region_tour`.

**Main technical risks**
- **The surface-crossing frame.** The camera straddles a moving swell surface, and
  `SWELL_FADE_AGL_M` displaces the surface only below 500–1,000 m. The CPU and GPU waves must
  agree, or the fog switches a frame early or late (a visible pop).
- **The water's depth tricks.** The water wins depth ties by pulling toward the camera, and rocks
  poking less than 1.2 m above the surface are hidden by that pull (memory note "depth-pulled
  surfaces hide what pokes through"). From below, the pull pushes the surface the wrong way.
  `DRY_SINK_M` and `AlphaMode::Mask` ordering ("order a draw after opaque to depth-cull it") were
  tuned for a camera above. Expect z-fighting and shoreline regressions; render-diff both sides.
- **Bevy `DistanceFog` is per camera and the terrain remaps fog distance itself.** The terrain's
  fog position offset breaks at under 1 m from the eye (memory note "Bevy fog start offset via
  the fog position": NaN gives black). Dense underwater fog with a near start lands right in that
  regime.
- **Binding the water textures into the terrain.** `u_int` textures cannot be `filterable`, and a
  default handle is a float image (memory note "Bevy u32 texture bindings"). Check the WebGPU
  per-stage texture and storage-buffer limits against the terrain's current 7 textures and 2
  storage buffers.
- **Seabed fidelity.** Past eras use 1° PaleoDEM bathymetry, and today uses ETOPO with known
  flooded estuaries, polders and lagoons (memory note "DEM-sign ocean tests flood estuaries";
  the open rivers item "a coastline mask for polders, lagoons and New Orleans"). A player could
  swim through "sea" over drained land. That would be a confidently wrong fact (§2).
- **Deep water.** Ocean floors at 3–5 km would mean a minutes-long dark dive. A depth cap or a
  "photic zone" rule is needed (owner).
- **Rivers.** The surfaces slope and are a few metres deep, so swimming in a river under a
  sloping, flowing surface is a separate case (owner).

### A4. Milestone-sized breakdown (underwater)

| # | Task | Size |
|---|---|---|
| U1 | Swim flight core: a pure submerged mode in `fly_step` (seabed floor, surface crossing, depth cap, drag and buoyancy, speed by depth) plus navigation rules (hop and snapshot change from under water), with property tests. | L |
| U2 | Underwater chase camera: eye-keyed underwater state, keeping the near plane off the surface (CPU wave twin), lift and spring arm below the surface, near plane. | M |
| U3 | The water surface from below: double-sided or underside draw, Snell's window and total internal reflection tint, the depth pull reversed under the surface; the owner's transparency-from-above decision applied. | L |
| U4 | Underwater look: fog swap through `DistanceFog` and `ViewRanges`, colour grading, sky and sun attenuation, drifting particles, shrunk view ranges. | M |
| U5 | Submerged shading: water textures bound into the terrain material, Beer–Lambert absorption and caustics in `terrain.wesl` (and boulders), GPU golden for the new WESL. | M |
| U6 | Seabed detail: depth-faded detail relief and close colour on the seabed (coastline preserved), sand ripples, a seabed palette per era; optional era-correct seabed scatter. | M (L with scatter) |
| U7 | Swim pose for the dragonfly. | S |
| U8 | Verification: an underwater path in the region bench (native and Chrome), `wasm32` check, a manual-checks doc, render-diffs of shore and surface-crossing frames. | M |

### A5. Open questions only the owner can answer (underwater)

1. **Does the dragonfly itself swim** (spec §11.1: wings tucked), or does a swimming creature take
   over below the surface? (A diving beetle or a nymph would be era- and scale-plausible.)
2. **How deep can it go:** a fixed cap (for example 30–50 m), the photic zone (about 200 m), or
   the real floor at any depth with fog darkening to black?
3. **From above, does the water stay opaque**, or does it turn partly transparent in the shallows
   so the seabed and caustics show?
4. **Do lakes and rivers count**, or only the sea? Rivers have sloping, flowing surfaces.
5. **Is there seabed life:** none (rock and sand only), era-correct plants and reefs (stromatolites,
   archaeocyathids, corals, kelp, seagrass), or reefs only through the voxel tier? Fauna stays
   deferred (§2).
6. **Do polders, lagoons and flooded estuaries need the coastline mask first**, so the game never
   lets you swim over drained land?
7. **What happens on a snapshot change** that puts a submerged fly on land, or a flying fly under
   the sea (for example 21 ka to the present over the Sunda Shelf)?
8. **What does the surface crossing look like:** a hard switch, a split waterline view, or a
   short dissolve?

---

## B. Voxel tier

### B1. What the spec asks for

- §7.3, "Voxel tier": "The owner's `voxel_surface_nets.wesl` attaches to this close-up detail later,
  inside a sliding window (~128–256 m) around the creature, for cliffs, overhangs, arches, reefs
  and seafloor." It lists three fixes: replace the placeholder `sample_macro_height` with the real
  generator height; "Make the voxel blend edge and the CDLOD surface agree … either sample
  identically on both sides or overlap within the blend margin"; and "Clamp the indirect draw
  counts to buffer capacity when the atomic counters overflow".
- §7.3: "Voxel dispatch is skipped in flat terrain and in street-site footprints." And: "The voxel
  tier is the last tier to build (§14). The close-up detail works without it."
- §5.1: "The voxel tier and underwater attach to the region's close-up detail when they are built."
- §3 and §15: no mesh shaders, no `MeshletMesh`, no 64-bit atomics, only 32-bit atomics, no
  `std::thread` in core loops. "No z-fighting at the voxel–terrain blend edge."
- §15: the collider count stays bounded.
- §2 anti-goal: "Visible cracks, popping or z-fighting".
- §8.3: one noise family, implemented in Rust and WESL, held together by golden tests. The
  draft's own `hash31` value noise breaks this rule.
- §11.1: the creature never clips through terrain; the collision radius is about 0.1 m.
- §16 suggests a `VoxelDetailPlugin`.
- Draft tier 2: density `D = H(x,z) − y + Noise3D × Mask`. The mask is attenuated to 0 at the
  window's edge, so voxels meet `H` flush. Three compute passes (density, vertices, quads) write
  into indirect draw pools. Draft tier 1: CDLOD `discard` inside `inner_clip_radius`. Draft
  physics §5.2: trimesh colliders in a 32–48 m radius, which the spec overrides with the
  hand-rolled sweep.
- M4 spec line 30: the voxel tier is a non-goal of M4, scoped to "cliffs, overhangs, arches, reefs".

### B2. What exists today (hooks and modules it would attach to)

| What | Where | Relevance |
|---|---|---|
| Draft shader | `reference/draft/voxel_surface_nets.wesl` (280 lines) | Must be rewritten rather than ported (see B3). |
| Shared 3D noise, both copies | `crates/timefly_core/src/worldgen/noise.rs:62` `gradient_noise3`, `:33` `hash3`; `crates/timefly/assets/shaders/noise.wesl:60`; golden fixture `noise_golden.json`, GPU test `wesl_noise_matches_golden` (`tests/region_gpu.rs:94`) | Ready to use for a density field that collision can mirror on the CPU. |
| Integer-cell lattice scheme | `crates/timefly_core/src/terrain/detail.rs:7-15` (ruling R1); `FINEST_QUAD_M` `:69` = 0.286 m | The pattern for f32-exact noise 150 km from the centre. A 3D version is needed. |
| Drawn ground, CPU and GPU | `crates/timefly_core/src/terrain/drawn_ground.rs:76` `drawn_ground_m` (LOD 0 with relief, river floors); WESL `cdlod_vertex` `terrain_cdlod.wesl:660`, `field_height_at` `:174` (`textureLoad` plus hand bilinear, **no hardware filtering anywhere**, `material.rs:22-23`); GPU golden `wesl_drawn_ground_matches_rust` (`region_gpu.rs:1528`) | The real `H` for the density. The spec's worry about hardware versus hand bilinear filtering is moot here: both sides already do the same integer-cell `textureLoad` maths. |
| Curvature and render origin | `terrain_cdlod.wesl` (a `d²/2R` drop), `crates/timefly/src/render_origin.rs` | Voxel vertices must be drawn in render space with the same drop. |
| Masks | ecology bytes (roughness, water fade; `drawn_ground.rs:37` `detail_ecology`), `crates/timefly_core/src/worldgen/biome.rs:504` `rock_exposure`, slope from `terrain_normal` | Inputs for where voxel detail appears. The data's 293 m texels hold no real cliffs, so every voxel feature is generated. |
| CDLOD clip | **None.** M2 removed the voxel-window clip and M4 renamed the slot (`material.rs:283-305` `TerrainParams`) | A clip has to be added back only if voxels carve. |
| Streaming pattern | `crates/timefly/src/plants/tiles.rs` (tiles around the fly, a 1.5 ms web placement budget per frame), `crates/timefly_core/src/flight/altitudes.rs:48` `WEB_FLIGHT_GEN_BUDGET_MS` | The model for chunk streaming and its web time-slicing. |
| Collision | `crates/timefly_core/src/flight/obstacles.rs` (`Obstacle::{Capsule, Sphere}`, `sweep_share`, `clear_height_m`), `crates/timefly/src/plants/obstacles.rs`, `fly_camera.rs` substeps | A voxel SDF push-out slots in beside these shapes. |
| Compute | **No compute pipeline in the app.** Compute appears only in the headless test harness (`tests/region_gpu.rs`). The render graph is touched only by GPU timing (`crates/timefly/src/diagnostics/gpu_time.rs:753-762`) | A GPU mesher would add the app's first render-world compute plumbing. |
| Vertex pulling precedent | The terrain material reads a read-only storage buffer in the vertex stage, indexed by `MeshTag` (`material.rs:13`, binding 100), and this works in Chrome WebGPU | A route for drawing compute-generated vertices through Bevy's material system (PBR, shadows, prepass) without a custom render phase. |
| Plant seating | `crates/timefly_core/src/vegetation/place.rs` | Plants must not grow inside or under voxel rock. |

### B3. What building it would involve

**First, the shape decision (owner).** There are two options:
- **(a) Additive only:** `D_v = shape(noise3, mask)`, meshed on its own and unioned with the
  terrain visually. The rock stands on or leans over the CDLOD ground, like boulders do. The
  ground is never clipped and no surface is coplanar with it, so the blend edge cannot z-fight.
  The fly's height-field floor stays, plus an SDF push-out.
- **(b) The draft's full density** `H − y + noise × mask`: carving below `H` (caves, undercuts,
  tunnels). The CDLOD terrain needs a clip, and a blend band where both meshes approximate `H`.
  Surface-nets vertices only approximate `H` (an average of edge crossings) and will not match
  CDLOD's 0.29 m triangles, so the band needs a dither crossfade or a depth-ordered overlap. A fly
  or camera inside a cave sits *below* `H`. That breaks `flight_surface_m`, `fly_speed`,
  `ground_under_m` and patch selection, `lift_above_ground` and `fly_view_ranges`, all of which
  assume a single ground height per (x, z).

**Components**
1. **Density field (core, pure).** Integer-cell 3D noise on `gradient_noise3` (not the draft's
   `hash31` value noise). `H` comes from `drawn_ground_m` LOD 0. The mask comes from rock
   exposure, slope, roughness, coast distance (sea stacks, arches) and depth (reefs). The street
   exclusion is a stub until M6. Overlapping regions must agree (§15).
2. **Meshing.** Naive surface nets per chunk (for example 32³ cells at 0.25–0.5 m), with chunks
   overlapping by one cell so their borders are watertight. Dispatch only chunks whose mask is
   above zero and where the surface crosses (skip flat ground, §7.3). Clamp vertex and index
   counts. Normals come from the density gradient. LOD out to 128–256 m needs coarser chunks
   with crack-free joins (skirts or dithered crossfade).
3. **Route.** Two options:
   - **CPU first** (recommended): the same pure mesher as the collision twin, golden-tested. It
     runs on the task pool and is time-sliced on the web (no threads there). It draws as an
     ordinary Bevy `Mesh` plus `ExtendedMaterial`, so PBR, shadows, prepass and render scale
     come free.
   - **GPU compute** (the owner's shader): needs render-world compute dispatch. It can be drawn
     either by vertex pulling through a material with a capacity-sized dummy mesh (degenerate
     triangles past the counter) or by a custom phase item with `draw_indexed_indirect`. WebGPU
     has no multi-draw-indirect, so this means one call per chunk.
4. **Material.** Triplanar painterly rock and sand matching the terrain's palette, ramp, hue
   shift and close-range speckle (`terrain.wesl`). Underwater absorption and caustics come from
   U5. Fog follows the terrain's remap.
5. **Collision, camera and placement.** Push the fly's sphere out of the SDF (sample `D` and its
   gradient at the fly's position; the CPU density twin, with no GPU readback). The chase spring
   arm ray-marches `D`. Plants and boulders reject points inside or under voxel rock.
   `clear_height_m` accounts for the voxels.
6. **Popping.** Features only exist inside a 128–256 m window. An arch or sea stack that is tall
   enough to see from 1 km pops in as the fly descends (an anti-goal). Either keep features small
   (metre to 10 m scale, under the far fade), or fade them in by distance with the plants'
   dithered crossfade, or give large features a far proxy.
7. **Web budget.** On the CPU route, density for a 34³ chunk is about 39k evaluations of four
   octaves of 3D noise plus the height. That is probably 1–3 ms per chunk in wasm on the main
   thread, so it has to be sliced like plants (1.5 ms per frame). On the GPU route there is no CPU
   cost, but compute has to fit inside a frame that already misses budget in the Amazon canopy
   and on the Sonoran dunes (§14 item 4, open). Chunk buffers must be pooled: wgpu on the web
   leaks buffers that are dropped without `destroy()` (memory note "WebGPU buffers leak without
   destroy()").

**Fixes the draft shader needs, beyond the spec's three**
- Use `noise.wesl`'s `gradient_noise3` (§8.3 golden tests), not `hash31`/`value_noise_3d` (`:52-88`).
- Use integer-cell positions, not `world_pos` in f32 metres (`:128`, `:185`): f32 holds only
  1.6 cm at 150 km and shifts by an ulp each time the origin recentres.
- `sample_macro_height` (`:91-96`) becomes `cdlod_vertex` LOD 0 (river floors, detail relief).
- The overflow at `:260-262`: `atomicAdd` advances the counter even when the write is skipped, so
  the count used as the draw count exceeds capacity. This is the spec's clamp fix.
- `estimate_normal` (`:112-119`) does six extra full density evaluations per vertex (each
  re-reading `H`). Use central differences from `density_grid` instead.
- Pass 3 (`:209-213`) skips the borders, which leaves gaps between chunks unless chunks overlap.
- The material id is `y < 0` (`:196`), which is the sea only; lakes have their own levels.
- `atomicAdd` makes the vertex order nondeterministic. That is harmless for drawing but blocks
  a bit-exact CPU/GPU mesh comparison, so tests should compare surfaces, not buffers.
- Check identifiers against WGSL's reserved words (memory note: `patch`, `filter` and `target`
  fail only at pipeline creation), and add a CPU naga validation test, because shaders reached
  only by `#[ignore]` GPU tests go unchecked.

**Existing modules that change:** new `crates/timefly/src/voxel/` (plugin, chunks, material) and
`crates/timefly_core/src/terrain/voxel.rs` (density, mesher); `fly_camera.rs` (SDF push-out;
with carving, the whole floor model); `timefly_core::flight::{obstacles, chase}`; `plants/tiles.rs`
and `vegetation/place.rs` (exclusion); `terrain/material.rs` and `terrain.wesl` (only with
carving: a clip and blend band); `terrain/render_scale.rs` and `noise_quality.rs` (add a voxel
rung to the quality ladder); `lib.rs` plugin order; benches and `region_tour`; `region_gpu.rs`
(goldens for the density WESL).

**Main technical risks**
1. Feature popping at the window edge (above).
2. The CDLOD–voxel seam if carving is chosen. Surface nets do not reproduce CDLOD triangles, so
   "sample identically" is not enough; a crossfade or overlap is needed, and depth ties go to the
   last-drawn primitive (memory note).
3. Multi-resolution surface-nets cracks between voxel LODs.
4. Web CPU time (single-threaded task pool) or GPU time (frames already over budget).
5. The app's first render-world compute plumbing, if the GPU route is chosen.
6. Collision under overhangs. The fly can sit between `H` and an overhang, so the substep and
   push-out logic needs a property test (memory note "State-machine whack-a-mole needs a property
   test").
7. Data honesty. There are no real cliffs below 293 m, so where arches and caves appear is
   invented. They must follow the geology and era plausibly (karst, sea cliffs, sandstone),
   because §2 forbids confidently wrong facts.

### B4. Milestone-sized breakdown (voxel tier)

| # | Task | Size |
|---|---|---|
| V0 | Design spec with the owner's rulings: additive versus carving, feature list and scale, window, CPU versus GPU route. | S |
| V1 | Pure density field in core: integer-cell `gradient_noise3`, `H` = drawn ground, masks (rock exposure, slope, coast, depth), street-exclusion stub; determinism and overlap-agreement tests. | M |
| V2 | Surface-nets mesher in core (CPU): watertight chunk borders, count clamps, gradient normals, coarser LOD with crack-free joins; property tests. | L |
| V3 | Chunk streaming and drawing: a `VoxelDetailPlugin` streaming chunks around the fly on the task pool with a web time slice; a painterly triplanar `ExtendedMaterial` (render origin, curvature, shadows, prepass); distance fade against popping; buffer pooling. | L |
| V4 | Collision and placement: SDF push-out in the fly step, chase spring-arm ray-march, plant and boulder exclusion, `clear_height_m`. | M |
| V5 | *Only with carving:* a CDLOD clip and blend band, plus the height-field rework (floor, speed, patch selection, camera lift and view ranges below `H`). | L |
| V6 | *Conditional:* a GPU compute mesher from `voxel_surface_nets.wesl` with every fix above, render-world dispatch, vertex pulling or indirect draw, and a golden test against the CPU mesher. Only if V3 misses the web budget. | L |
| V7 | Verification: bench sites (a sea-cliff coast, karst, a reef with U5 shading), a Chrome WebGPU run, a no-z-fighting render diff, a popping check on descent, and a `wasm32` check. | M |

### B5. Open questions only the owner can answer (voxel tier)

1. **Where do voxels appear:** sea cliffs and stacks, arches, overhangs and ledges on rocky
   slopes, karst towers, reefs, a rough seafloor? Which ones does the owner most want?
2. **Additive only, or carving too** (caves, undercuts, tunnels the fly can enter)? Carving adds
   about two large tasks (V5) and touches the flight core.
3. **What scale should features have:** metre-scale texture (ledges, undercuts) that can live
   inside the window, or landmark-scale (tens of metres) that needs a far representation so it
   does not pop?
4. **CPU meshing first, or the owner's GPU compute shader?** §7.3 names the shader. The CPU
   route reuses the collision twin and Bevy's material path, and goes to the GPU only if it misses
   the budget.
5. **Should voxel features follow real geology**, at least the region's biome, rock exposure and
   era (for example no coral reefs before corals existed), or are they plausible decoration?
6. **What does the web tier get:** a smaller window, coarser voxels, or no voxels at all?
7. **Can plants grow on voxel ledges** and tops, or only on the height-field ground?

---

## C. Ordering and dependencies

**Recommended order: underwater (U1–U8), then the voxel tier (V0–V7).**
- Underwater reuses systems that are already built and golden-tested (bathymetry, `blended_water`
  in Rust and WESL, the water textures, fog), and its main change is in the pure flight step.
- The voxel tier is new geometry with a new collision model, possibly new GPU plumbing, and the
  popping and seam risks. The spec already lists it last (§7.3: "the last tier to build").
- Two of the voxel tier's five named uses (reefs, seafloor) are underwater. Its material needs
  U5's absorption and caustics, so building underwater first avoids building that shading twice.
- U6 (seabed relief) and V1 (density masks) both edit `timefly_core::terrain::detail` and the
  ecology masks. Doing U6 first gives V1 a seabed to sit on.

**Dependencies on open work**
- **Rivers and lakes (built, with open items):** underwater depends on the water rendering in
  `water.rs`, which is done. The open **coastline mask for polders, lagoons and New Orleans**
  becomes more visible once you can swim, because you could dive into "sea" over drained land.
  Fix it before or alongside underwater, or have the owner accept it. Swimming would also expose
  the water slivers and the Andes valley steps (`docs/testing/rivers/manual-checks.md`) from new
  angles.
- **M4 (built, with open items):** both features attach to M4's close-up detail and build on its
  drawn ground, detail relief, render origin, obstacles and quality ladder. Neither needs the
  open M4 items closed first. But the open frame-budget items (the Amazon canopy at 0.70–0.90
  render scale, the Sonoran dunes over budget) leave no headroom for voxel compute. The voxel
  tier should wait until the owner rules on those, or ship with a ladder rung that drops voxels
  first. Underwater is likely frame-time neutral or positive (short fog range).
- **Not dependent on M5 or M6.** Street-footprint exclusion (§7.3) is a stub until M6.
  Underwater shading for buildings (§7.6) and ships' hulls seen from below arrive with M5 and M6,
  which reuse U5.

**Rough total:** underwater is 1 S, 5 M and 2 L tasks (about one M4-sized milestone). The voxel
tier is 1 S, 3 M and 2 L tasks, plus up to 2 more L tasks if the owner chooses carving or the GPU
route.

---

### Note for the caller

A candidate insight for the owner's memory, not saved here because this survey was read only: *on
a height-field world, additive 3D detail (overhangs, arches) needs only an SDF push-out, but
subtractive detail (caves) breaks every system keyed on height above ground (floor, speed, LOD
selection, camera lift, view ranges). Scope that choice before estimating any voxel tier.*
