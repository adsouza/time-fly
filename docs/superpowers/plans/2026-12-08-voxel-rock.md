# Voxel Tier: Rock On Top (Plan)

> **Status:** plan, written 2026-12-08 from the
> [voxel and underwater survey](2026-12-01-remaining-work/voxel-underwater.md) §B. Owner request
> of 2026-12-08: "Let's do the 5 'rock on top' tasks now." Where this file and the survey
> disagree, this file wins; where this file and an owner ruling disagree, the ruling wins and
> this file is corrected.

**Goal:** real 3D rock within about 256 m of the fly where the height field can't show it: sea
stacks, sea arches and desert arches, overhangs, ledges and karst towers. The rock stands on the
ground (or the seabed) and may lean over it; nothing is carved out of the ground.

**Order:** the owner moved the voxel tier ahead of underwater (2026-12-08). Underwater still
comes before Airports. Reefs and a rough seafloor wait for underwater (below).

## Owner rulings

- **V-R1, scope: rock on top only** *(owner, 2026-12-08, choosing between "rock on top only"
  and "carving too")*. The voxel tier adds rock above the height field and never removes
  ground. No caves, tunnels, undercuts below the ground or ways into volcanoes. The fly's floor
  stays the drawn ground (or the water over it), and every system keyed on height above the
  ground (floor, speed, patch selection, camera lift, view ranges) is unchanged. The CDLOD
  terrain gets no clip and no blend band, so there is no voxel–terrain seam to z-fight. Carving
  (the survey's V5) is out of scope; asking for it later reopens this plan.
- **V-R2, the five tasks** *(owner, 2026-12-08)*: shapes placed by local geology and era,
  meshing, streaming and drawing near the fly, collision, then checks and benches.
- **V-R3, reefs and the seafloor wait for underwater** *(owner, 2026-12-08)*. Nothing below
  the water is shaped for its own sake: a stack or an arch stands on the seabed only so that
  its foot never shows.

## Builder's calls (recorded, not asked)

The coordinator passed these on as "make the recommended call and record it". Each is the
most reversible option.

- **C1, feature size, no far version.** Features are 3–40 m across and at most 40 m tall (`MAX_FEATURE_HEIGHT_M`)
  (karst towers are the "stone forest" pinnacles of Shilin, not Guilin's 100–300 m peaks).
  They are placed within 256 m of the camera and fade out by dither from 192 m to 256 m
  along the ground, through the scatter material's own fade, so they never pop. A larger
  feature or a far proxy can be added later without changing the near tier.
- **C2, CPU meshing.** A pure surface-nets mesher in the core, the same signed distance the
  collision reads, so what the fly hits is what is drawn. It runs on the async compute pool
  natively and in time-boxed slices on the web. The owner's GPU shader
  (`reference/draft/voxel_surface_nets.wesl`) stays a reference: it is only needed if the CPU
  route misses the web budget (the survey's V6).
- **C3, one mesh per feature, not chunks.** A feature's signed distance is bounded by a small
  box, so each feature is meshed alone in its own grid and closed at its foot. There are no
  chunk borders to stitch and no voxel LOD cracks. Two features that overlap draw as two
  intersecting rocks, as boulders do.
- **C4, web.** The web gets the same window, cell sizes and features, meshed within a
  per-frame budget (`WEB_ROCK_BUDGET_MS`). If the Chrome bench shows it over budget, the first
  fallback is a coarser cell on the web, then a smaller window.
- **C5, no plants on rock.** Plants and field boulders keep off a feature's footprint (the
  ground under any part of it, overhangs included). Nothing grows on ledges or tops.
- **C6, no shadows.** Rock draws with the boulders' scatter material: the terrain palette's
  rock for its texel's biome and era, the natural rock detail up close, PBR light with the
  terrain's shade floor, fog and the curvature drop. Like boulders it casts no shadow
  (main pass only). Shadows can be added with a prepass later.
- **C7, geology is inferred.** The grid has no lithology and its 293 m texels hold no real
  cliff, so every feature is generated. They follow what the region knows: the era's coast,
  biome, ice, rock exposure, slope and vegetation era. Karst needs limestone, which the data
  doesn't record, so karst towers appear only inside a planet-fixed noise "carbonate
  province" mask. That is invented, and it is written as such in the module docs.

## Placement rules (Task 1)

Every feature comes from a cube-face lattice cell (`spatial::lattice_cells_salted`, one salt
per kind), so overlapping regions list the same candidates with the same seeds, as plants do.
A cell keeps a feature where its keep value is below the kind's probability at its point.

| Kind | Cell | Where | Era |
|---|---|---|---|
| Sea stack | 160 m | Sea 0.5–14 m deep, within 60–360 m of a cliffed coast (land rising at least 12 m) | Any; follows the era's coast and sea level |
| Arch (coast) | 400 m | As a stack, 0–6 m deep, across the coast | Any |
| Arch (desert) | 400 m | Dry land in a hot or cold desert or steppe, rough ground (roughness ≥ 0.35) | The era's own deserts |
| Overhang | 96 m | Dry land on a slope of at least 0.55 (29°) with rock showing (rock exposure or roughness ≥ 0.3) | Any |
| Ledges | 64 m | Dry land on a slope of at least 0.35 with rock showing | Any |
| Karst tower | 128 m | Dry land or sea under 14 m deep, in a humid warm biome (rainforest, monsoon savanna, temperate broadleaf), inside the carbonate province | From the first forests on (rooted plants' soil CO₂ drives karst dissolution) |

Nothing stands on ice (more than `MAX_ICE`), in a river or a lake, on a settlement's
reserved, cultivated or built-up ground, or above 6,000 m.

## Tasks

1. **Shapes and placement (core, `timefly_core::voxel`).** `RockFeature` (kind, seat,
   yaw, sizes, seed) with a signed distance in its own frame: an analytic shape per kind,
   displaced by two octaves of the shared gradient noise sampled in feature-local metres
   (small numbers, so f32 is exact enough), and closed at its foot below the ground.
   `place::features_in(field, tile)` applies the table. Tests: determinism, overlapping
   regions agree, each rule (coast, desert, slope, biome and era, ice, water, settlements),
   distance bounds.
2. **Meshing (core).** Naive surface nets per feature over its bounding box, the cell
   `clamp(extent / 36, 0.3 m, 1.0 m)`. Cells far from the shape's analytic surface skip the
   noise. Normals from the signed distance's gradient. Resumable in steps for the web. Tests:
   watertight (every edge in two triangles), outward winding, vertices on the surface,
   counts bounded, deterministic.
3. **Streaming and drawing (shell, `crate::voxel`).** `VoxelRockPlugin` lists the 128 m tiles
   within the window around the camera (none when the camera is more than 600 m above the
   ground), places and meshes them (async natively, budgeted on the web), and draws each
   feature as one entity with the scatter material (dry rock in field mode; rock standing in
   water in solid mode with the region's rock, wet below the waterline and depth-pulled as the
   rapids rocks are). A new grid or snapshot clears everything. Each tile anchors at its own
   corner (a `ScatterAnchor`, as plant tiles do), so a recentre moves no vertex.
4. **Collision and placement exclusion.** `Obstacle::Rock` in `flight::obstacles`: contact from
   the signed distance and its gradient, sweeps by sphere tracing, `clear_height_m` by stepping
   up. The plugin publishes its drawn features (`RockObstacles`) and `NearObstacles` takes the
   nearest. Plants and field boulders skip points under a feature's footprint.
5. **Checks and benches.** Core tests above; a shell test that a fly flown into a stack is
   pushed out and never ends inside; the region bench reports rock meshing time and counts;
   `wasm32` check; a manual-checks doc (`docs/testing/voxel/manual-checks.md`) with Mac renders
   of a sea-stack coast, a desert arch, karst towers and a rocky slope.

## Done when

- The five tasks' tests pass in CI, and the architecture check knows the `voxel` context.
- Renders on the Mac show each kind seated on its ground with no float, no gap and no pop as
  the camera closes in.
- Flying into rock bounces as boulders do, the chase camera never sees through it, and the
  fly can pass under an arch.
