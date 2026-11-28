# Milestone 4 performance notes

Measurements for M4 (close-up ground and vegetation), task by task. Reported, not gated, unless a
section says otherwise.

## Task 2: nineteen terrain levels selected by height above the ground

Branch `m4-close-up-vegetation`, the working tree that became the Task 2 commit, on 2026-11-28.

### Patch counts (pure selection, `select_patches`)

These are worst and best counts over 200 camera positions in the inner field
(`terrain::tests::the_patch_budget_holds_over_a_sweep`). They do not depend on the ground's own
height:

| Height above the ground | Over 0 m ground | Over a 5,000 m plateau |
|---|---|---|
| 0.5 m | 1,096–1,171 | 1,090–1,180 |
| 2 m | 1,093–1,162 | 1,078–1,165 |
| 20 m | 1,081–1,144 | 1,081–1,159 |
| 300 m | 805–874 | 799–883 |
| 2,000 m | 622–691 | 622–682 |
| 50,000 m | 304–337 | 307–334 |

The budget `MAX_TERRAIN_PATCHES` is 1,280. The worst case seen is 1,180.

For comparison, a camera over the region centre at M3's ten levels, measured from sea level as M3
measured it:

| Camera height | Now (19 levels) | M3 (10 levels) |
|---|---|---|
| 2 m | 1,144 | 496 |
| 167.5 m | 904 | 496 |
| 2,000 m | 652 | 496 |
| 8,000 m | 508 | 472 |

M3 measured the vertical term from sea level. Over high ground its selection therefore coarsened
further: a fly 300 m over a 5,000 m plateau counted as 5,300 m up. Task 2 measures from the ground
under the camera, so low flight over mountains now selects the full ring of fine levels.

### Terrain GPU time over the Himalayas (native)

- **Command:** `region_tour <out> 1280x720 28,86.9,0 <prefix> time 150`, a debug build of the
  example (dev profile: opt-level 1, dependencies at 3).
  - Assets came from `BEVY_ASSET_ROOT=<scratch m4-root>` and each run had a fresh `TIMEFLY_LOG_DIR`.
  - The display was an Apple M4 (Metal) with vsync off. Each run timed 30 s after the settle.
- **Height:** 2 m is not reachable before Task 11. The tour and the fly both stop at the 150 m
  clearance (`CAMERA_CLEARANCE_M`), so this is the lowest reachable pose. The fly was 150 m above
  the centre and the region camera, behind it, was 167.5 m above the ground under it (logged by the
  tour's new `region tour terrain patches` line).
- **Baseline:** M4 Task 1's `region_tour` build (the render origin with M3's ten levels, which
  contains "render origin recentred" but not the new patch line). It ran the same command, pose
  and assets.

| Build | Patches drawn | GPU frame time median / p95 / worst (ms) | CPU frame median (ms) |
|---|---|---|---|
| Task 2, run 1 | 904 | 8.32 / 8.45 / 14.07 | 8.42 |
| Task 2, run 2 | 904 | 8.28 / 8.61 / 22.90 | 8.39 |
| M3 levels (Task 1), run 1 | (not logged; 496 by selection) | 4.05 / 4.25 / 15.80 | 4.11 |
| M3 levels (Task 1), run 2 | (not logged) | 4.05 / 4.49 / 31.06 | 4.13 |

The terrain's share of the GPU frame about doubles at this pose: +4.25 ms for +408 patches,
roughly 0.010 ms per patch. Every terrain pass (the main pass, prepass and shadow cascades) draws
every patch. At 2 m above the ground the selection has 1,093–1,165 patches. Extrapolating linearly,
that would be about 10.5–11 ms of GPU time on this machine. This is an estimate, not a measurement;
measure it once Task 11 allows 2 m.

**Consequence for the gates kept from M3.** The region bench flies 300–6,000 m above the ground
(`bench::region::path`). Under Task 2 its low pass over high ground selects 800–880 patches where M3
selected under 500, so its GPU time will rise. The "high-flight region bench must not regress" gate
needs checking before the milestone closes. The obvious lever is the patch count in the shadow
passes: fine patches far below the shadow map's texel size need not be drawn there.
