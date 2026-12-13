# Milestone 4 performance notes

The [three tree comparisons in Time Fly Data](https://github.com/adsouza/time-fly-data/tree/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/m4/renders) show distant forests and tree pop-in. The earlier images named below remain in the [M4 render archive](https://github.com/adsouza/time-fly/tree/9321263beb9ca77dafd0c1b428daf1d3bd772b22/docs/testing/m4/renders).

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

### The region bench under the nineteen levels (fix round 1, ruling R2-1)

Ruling R2-1 reads "high flight must not regress" as: the existing region-bench and journey-bench
gates still pass, with GPU frame time reported against the rivers baseline, not gated.

- **Build.** `e663a68`, the `release` profile, copied into a scratch `.app` and launched with
  `open -n -W`, so the window started in front. The binary holds this task's shader string
  (`grep -a -c 'max(cam.y - params.origin.z, 0.0)'` = 1).
- **Machine and display.** Apple M4 (Metal), macOS 27.2.1, the 3840 × 2160 monitor at 1×. The
  2560 × 1440 window rendered in full.
- **Runs.** Each run had a fresh `TIMEFLY_LOG_DIR`, with
  `TIMEFLY_LOG=warn,timefly=info,timefly::hop_memory=trace` and `BEVY_ASSET_ROOT` set to the m4
  scratch root.
- **Load.** The 1-minute load averages at the starts were 11.8 for run 1 (right after the release
  build) and 2.7 for run 2. Run 2 is the one judged.

```sh
open -n -W --env TIMEFLY_LOG_DIR="$(mktemp -d)" --env TIMEFLY_LOG=warn,timefly=info,timefly::hop_memory=trace \
  --env BEVY_ASSET_ROOT=<m4-root> --stdout <out> --stderr <err> <scratch>/TimeflyBench.app \
  --args --region-bench --keep-going --target-fps 60 --window 2560x1440
```

**Result: run 2 FAILS one native gate.** Beringia's R14 flight read an uncapped p95 of
**17.11 ms against the 16.67 ms rule, 0.44 ms (2.6%) over**, with 2 stalls and a 70.80 ms worst
frame. Every other gate passes. Run 1 passed every gate, Beringia at a p95 of 14.91 ms. Per the
fix round's instruction the journey bench was not run after this failure, and nothing was tuned.

| | Run 1 (first launch) | Run 2 (judged) | Rivers Task 12 run 2 (`9814212`) |
|---|---|---|---|
| Exit, result | 0, **PASS** | **FAIL**: Beringia's R14 flight | 0, PASS |
| Pacing | uncapped throughout, 2560 × 1440 | uncapped through Beringia. The Rockies and Panama were display-paced (16.69 / 16.70 ms) with GPU 1.6–1.7 ms, so the window was covered and no main pass drew there | uncapped from the Red Sea on, 2560 × 1440; the last three regions at 1920 × 951 |
| R14 per region (gated) | all seven PASS | six PASS, **Beringia FAIL** | all seven PASS |
| Pangaea and Red Sea (reported only) | both FAIL | both FAIL | both FAIL |
| R11 first-region worst frame (native: reported) | 26.34 ms | 28.71 ms | 41.45 ms |
| Himalayas load-window worst frame | — | 24.69 ms | 33.10 ms |
| Warm generation (≤ 3,000 ms) | median 1,016, max 1,029 ms: PASS | median 882, max 899 ms: PASS | median 531, max 540 ms |
| Memory cycles (≤ +10%) | +0.1%: PASS | +0.1%: PASS | +0.7% |

**Flights, run 2** (median / p95 / worst, ms) **and GPU frame time** (median / p95):

| Region | Flight, run 2 | GPU, run 2 | GPU, run 1 |
|---|---|---|---|
| Pangaea interior (reported only) | 19.65 / 21.72 / 36.13 | 19.81 / 21.51 | 18.62 / 20.25 |
| Red Sea (reported only) | 11.09 / 18.50 / 25.86 | 11.06 / 18.57 | 10.71 / 17.75 |
| Himalayas | 12.50 / 15.13 / 59.63 | 12.44 / 14.91 | 12.04 / 14.48 |
| Indus tributaries | 14.65 / 16.54 / 21.09 | 14.78 / 16.53 | 14.41 / 16.17 |
| Sundaland | 12.87 / 15.16 / 36.91 | 12.85 / 15.00 | 12.64 / 14.79 |
| Japan | 11.21 / 14.69 / 24.41 | 11.27 / 14.58 | 11.10 / 14.43 |
| **Beringia** | **12.87 / 17.11 / 70.80** (FAIL) | 12.39 / 14.94 | 12.21 / 14.80 |
| Rockies ice margin | 16.69 / 17.89 / 20.67 (paced) | 1.64 / 2.23 (no main pass) | 12.97 / 14.63 |
| Panama | 16.70 / 18.46 / 29.27 (paced) | 1.74 / 2.33 (no main pass) | 9.83 / 11.93 |

Run 2's Beringia, segment by segment:

| Segment | Frames | Median | Worst |
|---|---|---|---|
| Low pass | 1,016 | 14.84 ms | 30.33 ms |
| Climb | 1,115 | 12.79 ms | 70.80 ms |
| Coast run | 1,181 | 12.74 ms | 21.02 ms |
| Apron sweep | 1,417 | 10.38 ms | 21.07 ms |
| High pass | 950 | 16.58 ms | 51.90 ms |

**Reading it** (reported, not ruled):

- **Beringia is close to the rule.** Its GPU frame time matched between the runs: medians 12.39 and
  12.21 ms, p95s 14.94 and 14.80 ms. So run 2's frame p95 of 17.11 ms carries more than the GPU
  cost. The 51.9 ms and 70.8 ms frames point to a host disturbance during the climb and high pass,
  and the window was covered later in the same run. That attribution is inferred, not shown; on the
  gate's terms it is a gated failure in the judged run.
- **Rivers' run 2 is not a like-for-like baseline.** It recorded no per-region GPU frame times, so
  there is no GPU baseline to set these against. Its flight figures are also not comparable region
  for region: its last three regions rendered at 1920 × 951 on a display that changed mid-run.
  Rivers' fix-round journey runs, on this same 4K monitor, read GPU 8–15 ms.
- **Warm generation is up.** It rose from 531 ms (rivers) to 882–1,016 ms, still far inside the
  3,000 ms gate. Generation runs on the CPU while the uncapped render runs too. The likely cause is
  the CPU side of about 900 drawn patches (selection, the buffer write, visibility and bounds for
  each pooled entity, extraction). That cause was not measured here.

### Ruling R2-3's A/B: 16 quads per patch and 20 levels against 32 and 19 (fix round 2)

Round 1's measurement triggered ruling R2-1's contingency, so R2-3 halves the quads per patch to
16 and adds a level (20), keeping the finest quad at 0.286102294921875 m. Below the finest level
the patches are the same squares with the same ranges; each draws a quarter of the triangles (512
in place of 2,048).

- **Builds.** Two `release` builds of `examples/region_tour`, from one tree differing only in
  `PATCH_QUADS` and `REGION_LEVELS`:
  - A: 32 quads, 19 levels (`e663a68`'s constants).
  - B: 16 quads, 20 levels.
- **Launch.** Each build ran in a scratch `.app` through `open -n -W`, window in front, at
  2560 × 1440 on the 4K monitor at 1×, with a fresh `TIMEFLY_LOG_DIR` per run.
- **Order.** The runs were interleaved A, B, A, B: `region_tour <out> 2560x1440 <place> <prefix> time <AGL>`.
- **Discarded runs.** The first Himalayan pair ran display-paced at GPU 1.8–2.3 ms, with no main
  pass drawn because the window was covered. They are left out; the pair was re-run.

| Place | Camera above the ground | Patches | A GPU median / p95 (ms) | B GPU median / p95 (ms) | Saved (median) |
|---|---|---|---|---|---|
| Himalayas (28, 86.9, 0 ka), fly at 150 m | 150–199 m | 886–931 (both) | 16.27 / 16.38, 17.30 / 18.18 | 11.50 / 11.91, 11.79 / 11.96 | **29%, 32%** |
| Beringia (62, −175, 21 ka), fly at 300 m | 351.3 m | 826 (both) | 15.51 / 15.65, 15.94 / 16.29 | 11.18 / 11.31, 11.67 / 12.09 | **28%, 27%** |

- **Pacing.** Every kept run was uncapped. Frame medians were A 15.5–17.2 ms and B 11.2–11.8 ms,
  each within 0.3 ms of its GPU median, so these frames are GPU-bound.
- **Himalayas.** The camera there moved between runs (150–199 m above the ground, 886–931 patches);
  the A and B ranges overlap.
- **Patch counts.** They match between A and B because the squares are the same; the extra level
  only appears below about 20 m above the ground.
- **Decision.** B saves 27–32% of the whole GPU frame, above the 25% bar, so R2-3 is adopted.
  At 2560 × 1440 the A frame (16–17 ms) is about twice the 1280 × 720 figure (8.3 ms) above, so a
  large share of the frame scales with pixels.

**Patch counts at 20 levels of 16 quads** (the same sweep as above,
`terrain::tests::the_patch_budget_holds_over_a_sweep`):

| Height above the ground | Over 0 m ground | Over a 5,000 m plateau |
|---|---|---|
| 0.5 m | 1,165–1,249 | 1,162–1,258 |
| 2 m | 1,162–1,234 | 1,147–1,240 |
| 20 m | 1,081–1,144 | 1,081–1,159 |
| 300 m | 805–874 | 799–883 |
| 2,000 m | 619–691 | 628–682 |
| 50,000 m | 304–334 | 307–331 |

- **Below 20 m** the extra level adds about 70–80 patches, each of 512 triangles.
- **From 20 m up** the counts match the 19-level tree's.
- **The budget.** `MAX_TERRAIN_PATCHES` is now **1,344** (21 pool chunks) against a worst case of
  1,258: a margin of 86 (6.8%), within two chunks of the worst case as the test requires. 1,280
  would have left 22.
- **Triangles drawn at 2 m.** About 1,240 × 512 = 0.63 M, against 1,165 × 2,048 = 2.4 M at
  32 quads.

### The benches at 16 quads and 20 levels (fix round 2, `f9348bd`)

- **Build.** `release`, label `f9348bd`, byte-identical to the release build of the clean tree at
  that commit.
- **Launch.** As in round 1: the scratch `.app` with `open -n -W`, 2560 × 1440 on the 4K monitor
  at 1×, a fresh `TIMEFLY_LOG_DIR` each, `--keep-going --target-fps 60 --window 2560x1440`.
- **Load.** The 1-minute load averages at the starts were 9.3 (region run 1, right after the
  build), 3.2, 1.7 and 2.4. Run 2 of each bench is the one judged.

**Region bench.**

| | Run 1 | Run 2 (judged) | Round 1 run 2 (`e663a68`, 32 quads) |
|---|---|---|---|
| Exit, result | FAIL: Sundaland's R14, uncapped p95 17.19 ms (+0.52 ms); its GPU p95 was 11.06 ms | **PASS**, every gate | FAIL: Beringia's R14, p95 17.11 ms |
| Pacing | uncapped through Sundaland, then display-paced with GPU 1.6 ms (window covered: no main pass) | display-paced with no main pass for Pangaea and the Red Sea (GPU 1.6 ms), then uncapped from the Himalayas on | uncapped through Beringia, then covered |
| R14, gated regions | six PASS, Sundaland FAIL | all seven PASS | six PASS, Beringia FAIL |
| Pangaea and Red Sea (reported only) | PASS | PASS | FAIL |
| R11 (native: reported) | 31.37 ms | 35.99 ms | 28.71 ms |
| Warm generation (≤ 3,000 ms) | median 866, max 882 ms | median 926, max 942 ms | median 882, max 899 ms |
| Memory cycles (≤ +10%) | +0.1% | +0.1% | +0.1% |

**Region bench flights** (median / p95 ms) **and GPU frame time** (median / p95 ms):

| Region | Run 2 flight | Run 2 GPU | Round 1 run 2 GPU (32 quads) |
|---|---|---|---|
| Himalayas | 9.14 / 11.97 | 8.84 / 11.15 | 12.44 / 14.91 |
| Indus tributaries | 10.39 / 12.68 | 10.21 / 12.22 | 14.78 / 16.53 |
| Sundaland | 10.02 / 11.67 | 10.04 / 11.12 | 12.85 / 15.00 |
| Japan | 9.30 / 11.12 | 9.44 / 10.29 | 11.27 / 14.58 |
| Beringia | 9.97 / 11.50 | 10.03 / 10.93 | 12.39 / 14.94 |
| Rockies ice margin | 9.60 / 11.96 | 9.45 / 11.45 | (covered) |
| Panama | 9.07 / 10.89 | 8.84 / 10.35 | (covered) |
| Pangaea, run 1 | 13.71 / 15.59 | 13.85 / 15.45 | 19.81 / 21.51 |
| Red Sea, run 1 | 9.91 / 13.43 | 9.53 / 13.04 | 11.06 / 18.57 |

The GPU medians fell by 19–31% from round 1 to round 2 (Himalayas −29%, Indus −31%, Beringia
−19%), and every gated flight's p95 is 10.9–12.7 ms against the 16.67 ms rule.

**Journey bench.**

| Gate | Run 1 | Run 2 (judged) |
|---|---|---|
| Exit, result | 0, PASS | **0, PASS** |
| Pacing | uncapped, median 9.90 ms | uncapped, median 9.98 ms |
| Holds (≤ 3,000 ms) | dives 409–738, hops 41–67, climbs 24–33 ms: PASS | dives 412–727, hops 42–59, climbs 24–33 ms: PASS |
| Flight per route (uncapped p95 ≤ 16.67 ms) | Andes 10.29 / 14.09, Grand Canyon 9.84 / 12.00, Mt Fuji 8.44 / 14.55: PASS; Pangaea 12.82 / 16.76, FAIL reported only | Andes 10.25 / 14.35, Grand Canyon 9.83 / 14.59, Mt Fuji 8.70 / 10.60: **PASS**; Pangaea 13.06 / 14.67, PASS reported only |
| GPU frame time per route (median / p95) | Andes 9.77 / 12.11, Pangaea 12.78 / 14.19, Grand Canyon 9.92 / 11.45, Mt Fuji 7.88 / 9.78 | Andes 9.97 / 12.70, Pangaea 13.36 / 14.24, Grand Canyon 9.71 / 11.51, Mt Fuji 8.36 / 9.76 |
| Swap worst frame (≤ 100 ms) | 18.40 ms | 18.68 ms |
| Hop memory (≤ +64 MiB over the leg's flight) | worst +51.8 MiB | **worst +29.5 MiB** |
| Route checks | PASS | PASS |
| Journey memory cycles (≤ +10%) | Andes −8.5% | Andes +7.4% |
| Continental pass, 0 ka / 250 Ma (wall ms, reported) | 1,141 / 648 | 1,158 / 651 |

**Against the rivers baseline** (`385bdfc`'s journey runs on the same 4K monitor, uncapped):

- Rivers read Andes 12.85–12.89 / p95 15.52–16.81 ms; R2-3 reads 10.25–10.29 / 14.09–14.35 ms.
- Rivers' swap worst frames were 20.20–23.01 ms; here they are 18.40–18.68 ms.
- Rivers' worst hop memory was +30.5 to +41.5 MiB; here it is +29.5 to +51.8 MiB.
- Holds are within a few milliseconds of rivers'.

**Native verdict under R2-1:** every native region-bench and journey-bench gate passes on the
judged runs. The web check stays with Task 13's owner Chrome run.

## Task 5: detail relief and the close-range colour

Branch `m4-close-up-vegetation`, the working tree that became the Task 5 commit, on 2026-11-28.

- **Builds.** Two debug builds of `examples/region_tour` (dev profile), each copied into a
  scratch `.app` and launched with `open -n -W`, with a fresh `TIMEFLY_LOG_DIR` per run and the m4
  scratch asset root:
  - Before: HEAD `48bf83d` plus only the tour's new `--eye-agl` override (no relief).
  - After: this task's tree (`grep -a -c gradient_from_derivatives` = 3; 0 in the before build).
- **Pose.** The Task 2 point, `region_tour <out> 2560x1440 28,86.9,0 <prefix> time 150`: the
  region camera 167.5 m above the ground (904 patches). Then the same with `--eye-agl=2`, which
  lowers the region camera to 2 m above the drawn ground (1,222 patches, every octave drawn).
- **`--offscreen`.** The judged runs render into the offscreen image, so the main pass always
  draws. A windowed round was discarded: its window was covered (GPU 1.6–1.9 ms, no main pass).
- **Order.** Interleaved before, after, before, after.

| Pose | Before GPU median / p95 (ms) | After GPU median / p95 (ms) | Cost |
|---|---|---|---|
| 167.5 m (Task 2 point) | 11.94 / 12.40, 12.06 / 12.70 | 12.97 / 13.95, 13.59 / 14.04 | +1.0–1.5 ms (+8–13%) |
| 2 m (`--eye-agl=2`) | 11.88 / 12.70, 11.71 / 12.67 | 15.77 / 16.66, 16.66 / 17.22 | +3.9–5.0 ms (+33–42%) |

How it got there (windowed rounds, same pose, before ≈ 11.6–12.2 ms throughout):

| Build | 167.5 m | 2 m |
|---|---|---|
| First cut: the fragment's relief gradient by forward differences (three reliefs per pixel), close range wherever the footprint is under 2 m | 14.42, 15.00 | 20.78, 20.90 |
| The gradient from screen-space derivatives of one relief per pixel; coarse vertices skip the ecology reads | 13.68, 13.92 | 16.23, 16.22 |
| …and the close-range colour off (attribution only) | 12.68 | 14.87 |

The shipped build also gates the close-range colour by the relief's LOD weight (it is gone where
no relief is drawn); its offscreen numbers are the first table. **Reading it:** at 2 m the relief
and close range cost about 4–5 ms of a 2560 × 1440 frame on the M4, which puts the frame near the
16.67 ms line. Levers left for Task 13's low-flight bench: no relief in the shadow cascades past the
first, analytic noise derivatives in the fragment, fewer octaves per pixel.

### Fix round 1 (ruling R5-4): the cost split and the cut

The method is the same as above: debug `region_tour` builds in scratch `.app` wrappers,
`--offscreen`, 2560 × 1440, the Himalayas, interleaved runs. **Variants** are the same tree with one
stage switched off in the shader, used only to split the cost:

- no fragment relief: the shading gradient multiplied by zero;
- no close-range colour;
- no relief in the prepass: every shadow cascade drawn without relief (an earlier split only).

**The split at 2 m, before the cut** (the commit `9fa6583` design with the round's fade and footprint
changes; GPU medians, two rounds):

| Build | Run 1 | Run 2 | Its stage's cost |
|---|---|---|---|
| Before Task 5 | 11.68 | 11.91 | — |
| Task 5 as reviewed | 15.30 | 16.15 | +3.9 ms all told |
| …relief in no shadow cascade at all | 15.79 | 16.25 | shadows: about 0 |
| …no fragment relief (screen-space gradient) | 13.05 | 13.28 | fragment relief: 2.5 ms |
| …no close-range colour | 14.36 | 14.72 | close range: 1.2 ms |

So the vertex relief (main pass and shadows) costs about 0.2 ms, and almost all of the cost is
per pixel. The shadow cascades past the first now skip the relief (`draws_relief`, by cascade
width), but that saves nothing measurable here.

**The cut.** The relief's noise is now 2D gradient noise: `gradient_noise2`, with 4 corners, a
2D PCG hash and a new golden table `noise2_golden.json`, which the ruling allowed. The relief's
shading gradient is now analytic (`gradient_noise2_grad`, value and gradient in one pass). That
replaces the screen-space derivatives, which also drew round 0's sparkle (see the fix report).

**Result at 2 m** (the final tree; five interleaved pairs over two rounds):

| Pair | Before | After | Cost |
|---|---|---|---|
| 1 | 11.78 | 13.33 | +1.55 |
| 2 | 11.41 | 13.73 | +2.32 |
| 3 | 11.96 | 13.75 | +1.79 |
| 4 | 11.97 | 13.60 | +1.63 |
| 5 | 12.11 | 13.89 | +1.78 |
| **Mean** | 11.85 | 13.66 | **+1.81 ms** (median +1.78) |

- **The final split** (rounds 1–2): no fragment relief gives 12.04 and 11.93; no close range
  gives 12.87 and 12.91. The fragment gradient now costs about 1.5 ms (analytic, all four octaves
  close up) and the close range about 0.6 ms.
- **At the Task 2 point** (camera 167.5 m up): before 11.96 and 12.02, after 12.66 and 13.15, a
  cost of about +0.9 ms.

## Task 13: the low-flight bench, the high benches and the web tier

Branch `m4-close-up-vegetation`, commit `fe6d9ff` (the low-flight bench), measured 2026-11-30.

### How it was run

- **Build.** `release`, copied out of the shared target dir. `grep -a -c 'low-flight bench'` finds 1
  in it. The bench label reads `fe6d9ff`.
- **Launch.** Through a scratch `.app` wrapper with `open -n -W`, each run with a fresh
  `TIMEFLY_LOG_DIR`, `TIMEFLY_LOG=warn,timefly=info,timefly::hop_memory=trace` and the m4 scratch
  asset root: `--<bench> --keep-going --target-fps 60 --window 2560x1440`.
- **Display.** Only the 1920 × 1080 laptop display was attached, so every run rendered
  **1920 × 958**, not Task 2's 2560 × 1440 on the 4K monitor.
- **The bench window was never shown.** Every run was display-paced (median 16.6–16.8 ms) with
  GPU frame times of 1.1–1.8 ms in every region, which is the signature of a covered window: no
  main pass draws. `open` started it, but the session's own window stayed in front. So:
  - the CPU-side figures (generation, memory, plant placement and streaming, pool writes,
    frame pacing under display pacing) are real;
  - **the R14 verdicts below say nothing about the GPU cost of the scene.** That was measured
    separately, offscreen (below).
- **Load.** 1-minute load averages at the starts: low 1 6.5 (right after the release build), then
  1.8–2.9.
- Run 2 of each bench is the one judged.

### Results

| Bench | Run 1 | Run 2 (judged) |
|---|---|---|
| `--low-flight-bench` | PASS | **PASS** |
| `--region-bench` | PASS | **PASS** |
| `--journey-bench` | FAIL: journey memory cycles, Andes +13.1% | **PASS** |

**Low-flight bench, per region** (run 2; run 1 agrees within a few tenths of a ms).

| Region | Flight median / p95 / worst (ms) | First-entry generation | Trees / shrubs / ground / boulders drawn (peak) | Bounces; lowest height |
|---|---|---|---|---|
| Boreal Finland | 16.68 / 18.99 / 28.02 | 582 ms | 8,265 / 1,671 / 2,464 / 0 | 10; 1.98 m |
| Amazon | 16.65 / 19.67 / 38.47 | 567 ms | 11,070 / 3,273 / 776 / 0 | 62; 1.93 m |
| Sonoran | 16.70 / 18.47 / 20.60 | 515 ms | 21 / 158 / 169 / 439 | 0; 2.00 m |
| Alps scree | 16.71 / 18.32 / 20.46 | 816 ms | 5,060 / 1,482 / 3,888 / 381 | 0; 2.00 m |
| Carboniferous swamp (310 Ma) | 16.69 / 18.78 / 21.82 | 565 ms | 5,544 / 1,746 / 824 / 0 | 11; 1.97 m |
| Ice-age Europe (21 ka) | 16.70 / 18.42 / 21.04 | 716 ms | 0 / 1,670 / 3,873 / 75 | 0; 2.00 m |

- **R14:** every region PASS (display-paced rule).
- **R11 first-region worst frame:** 45.07 ms (run 1: 45.87 ms). Native: reported only.
- **Warm generation:** median 599 ms, max 615 ms (10 Boreal Finland re-entries), against 3,000 ms:
  PASS.
- **Memory cycles:** +7.9% (run 1 +3.9%): PASS, but see the memory note below.
- No cap was hit in any region. Ice-age Europe grows no trees at 21 ka (glacial steppe and tundra,
  Task 4's climate biome).
- The low path's lowest point over the flight surface was 1.93 m. That is the push-outs and
  bounces off trunks; the path itself never goes below 2 m.

**High region bench** (run 2): all nine regions PASS R14. Pangaea's and the Red Sea's flights are
reported only, and both pass.

| | This task, run 2 | This task, run 1 | Task 2 fix round 2 (`f9348bd`), run 2 | Rivers Task 12 run 2 |
|---|---|---|---|---|
| R11 (native: reported) | 42.76 ms | 44.34 ms | 35.99 ms | 41.45 ms |
| Himalayas load-window worst | 51.47 ms | 52.00 ms | — | 33.10 ms |
| Warm generation (Himalayas) | median 884, max 899 ms | median 882, max 899 ms | median 926, max 942 ms | median 531, max 540 ms |
| First entries | 401–899 ms, Japan 1,965 ms | 400–899 ms, Japan 1,968 ms | — | 402–855 ms, Japan 2,098 ms |
| Memory cycles | +4.4% | +3.5% | +0.1% | +0.7% |
| Continental pass, 0 ka / 21 ka | 982–998 / 1,065 ms | 999 / 1,066 ms | — | 1,144–1,364 / 1,231 ms |

**Against the rivers baseline:**

- Generation is unchanged from Task 2: warm 884 ms against Task 2's 926 ms. It is up on rivers'
  531 ms; Task 2 explained that rise, and it was R2-1's accepted cost. It is well inside 3,000 ms.
- R11 and first entries are within run-to-run noise of rivers'.
- The continental pass is a little faster than rivers'.
- The GPU comparison could not be made here, because no main pass drew (above). The offscreen
  numbers below stand in for it.

**Journey bench** (run 2):

- Holds: dives 487–766 ms, hops 68–82 ms, climbs 31–37 ms. All PASS against 3,000 ms.
- Swap worst frame: 43.78 ms against 100 ms (run 1: 44.12 ms).
- Hop memory: worst **+44.3 MiB** against +64 (run 1: +43.5).
- Route checks: PASS. Flight per route: PASS.
- Journey memory cycles: Andes −0.7%.

Run 1 failed only the journey memory cycles: Andes was 793.4 MiB on its first visit and 897.0 MiB
on its second (+13.1%). Run 2 read 826.1 and 820.1 MiB. The hop-memory trace splits run 1's
globe-side growth by component. Between journeys:

| Component | Change |
|---|---|
| Graphics | flat at 439 MiB |
| GPU images | flat at 162 (86 MiB) |
| `malloc` in use | +31 MiB (247 → 278) |
| Internal | +159 MiB (289 → 448) |

So nothing was left on the GPU. The rise is freed-but-resident CPU memory, and Andes' first visit
in run 1 sat in a trough: the baseline trough known from rivers Task 12. Task 2's runs read
Andes −8.5% and +7.4%.

### The memory cycles creep (reported; gates pass)

> **Superseded: the hypotheses in this section are wrong.** The creep was found and fixed in the
> pre-review fix round: see "Pre-review fix round, ruling R13-3" below. It came from main's PR #21
> (the terrain height texture's river-floor mips, built through a grown clone), not from Task 3/4's
> per-region data or the window state. The fix is `d7e8ec9`. The figures here are from before the
> fix; the post-fix full-bench numbers (both benches' memory cycles on the native and web tiers)
> will come from the owner's runs ([`chrome-bench.md`](chrome-bench.md)).

In both benches, memory on the globe after each cycle grows about **5.5 MiB per enter/leave**:

- Himalayas run 2: 1,059 → 1,105 MiB over 10 cycles (+4.4%);
- Boreal Finland run 2: 1,199 → 1,294 MiB (+7.9%).

Region run 1 shows the same creep, then macOS handed back about 200 MiB at cycle 8 (1,055 → 860
MiB), and the creep resumed from there. Task 2 read +0.1% on the same bench, but those runs were
uncapped with the window shown, so pacing differs. The journey trace above points at allocator
retention, not a GPU leak.

- **Not plant-specific.** The Himalayas cycles poise at 8 km, where no plants are placed, and creep
  as much as the low bench's cycles.
- **Possibly Task 3/4's per-region CPU data** (the ecology field and climate). The rise per cycle
  matches Task 3's estimate of about +5 MiB per region, but that is inferred, not shown.
- **Margin.** The low bench's +7.9% is 2.1 points under the +10% gate. A Chrome run's linear-memory
  check would show a real leak as growth.

### The scene's GPU cost, offscreen (stands in for the hidden window)

- **Tool.** `region_tour <out> 2560x1440 <place> <prefix> skimtime <AGL> --offscreen`: the
  release example from the same tree. `skimtime` flies forward through the real controls at that
  height, with plants streamed around the camera.
- **Why offscreen.** The main pass always draws offscreen, so the GPU timestamps are real.
- **Runs.** 30 s timed after the settle. A warm-up run of the first pose was taken and discarded
  (the Metal shader cache).

| Place, fly height | Plants drawn | GPU median / p95 (ms) | Frame median |
|---|---|---|---|
| Boreal Finland, 2 m (twice) | 11,939 | 13.19 / 14.49; 13.15 / 14.33 | 16.65 (paced) |
| Boreal Finland, 5 m | — | 13.34 / 14.67 | 16.65 |
| Boreal Finland, 20 m | 11,929 | 13.14 / 14.08 | 16.62 |
| Amazon, 2 m | 14,711 | 13.40 / 14.41 | 16.71 |
| Amazon, 10 m | — | 13.50 / 15.48 | 16.69 |
| **Amazon, 20 m (twice)** | 14,585 | **GPU-bound, no readings** | **24.77, 24.90** |
| **Amazon, 40 m** | — | GPU-bound | **26.41** |
| **Amazon, 80 m** | — | GPU-bound | **28.26** |
| Amazon, 150 m | — | 15.51 / 16.30 | 16.74 |
| Amazon, 300 m | — | 12.61 / 13.55 | 16.58 |
| Alps scree, 5 m | 5,043 | 14.74 / 15.04 | 16.67 |
| **Sonoran, 2 m** | 665 | GPU-bound | **20.29** |
| Sonoran, 2 m, `--no-dunes` | — | 13.80 / 14.04 | 16.73 |
| Panama, 300 m (the high bench's low pass) | — | 11.34 / 12.52 | 16.69 |

"No readings" means the GPU timer found no free query slot frame after frame: the GPU was behind,
so the frame time is the GPU's.

**Reading it.**

- **Low flight mostly fits.** Skimming and weaving at 2–10 m costs 13.2–14.7 ms of GPU at
  2560 × 1440 in every biome: Task 5's 13.7 ms for the ground, plus little for the plants.
- **The Sonoran desert's 20 ms is the dune shading**, not the plants (13.8 ms with `--no-dunes`).
  That is the same terrain cost the owner already ungated for Pangaea and the Red Sea (2026-11-25).
- **Dense rainforest seen from just above the canopy, 20–100 m, is over budget: 25–28 ms.**
  - The trees cause it. With the tree cap at 1 (a scratch build), Amazon at 60 m reads GPU
    **12.39 ms**, against 28.8 ms with trees: about 16 ms of tree foliage.
  - The ruled tuning ladder does not fix it (scratch builds, Amazon at 2560 × 1440, frame medians;
    all GPU-bound):

    | Variant | 20 m | 60 m | Trees drawn |
    |---|---|---|---|
    | As built (range 1,200 m, cap 12,000) | 24.8–24.9 ms | 28.8 ms | 14,000–14,600 |
    | Tree range 700 m | 25.3 ms | 29.8 ms | the cap distance (about 310 m) binds before 700 m |
    | Tree cap 6,000 | 23.9 ms | 23.9 ms | 8,500–9,200 |

  - So the cost is per pixel (overdraw of masked foliage cards and crowns near the camera), not
    the instance count or the range.
  - At this display's 1920 × 958 (the size the benches rendered at), Amazon at 20 m reads GPU 14.48
    / p95 17.14 ms, and at 60 m it is just GPU-bound (frame median 16.97 ms). It is borderline even
    there.
- **What it means for the gate.** In a shown window at 2560 × 1440, the low-flight bench's Amazon
  treetop segment (20 m), and its descent and climb through 20–100 m, would fail R14's uncapped p95
  rule. That outcome is inferred from these offscreen numbers; no shown-window bench run was
  possible here. **Not tuned** (left to a ruling): the ruled levers (a shorter tree range, then the
  caps) don't reach 16.67 ms. Other levers:
  - halve the native tree cap and accept about 24 ms;
  - cheaper far foliage: fewer card quads per crown, an earlier switch to the low LOD, a shorter
    full-mesh range than 150 m;
  - an opaque-cutout or early-depth path for crowns;
  - gate the low bench at the display it runs on.

### Carried items

1. **Plant placement and pool writes, natively** (main thread, every flight frame, low bench run
   2):
   - Placement: median 0.034–0.050 ms, worst 0.14–1.47 ms.
   - Whole streaming (needed tiles, thinning prefixes, caps, cache): median 0.16–0.34 ms, p95
     0.34–1.09 ms, worst 0.57–2.57 ms.
   - Pool writes: median 0.026–0.055 ms, worst 0.13–1.42 ms.
   - The block's `plants` lines carry all of it per region.
2. **The tile install burst.** The most slots written in one frame was 22,569 (Amazon run 2; run 1
   8,211). That frame took 16.31 ms, display-paced, so it did not stand out. The pools' own worst
   write was 1.42 ms. Boreal: 2,285–2,894 slots, frame 14.1–15.4 ms. No install burst made a
   missed frame.
3. **Boulder seating.** Boulder tiles' worker placement time, which includes up to 63 ground
   lookups per boulder:

   | Region | Median | Worst |
   |---|---|---|
   | Sonoran (densest fields; 439 drawn) | 0.88–0.90 ms | 2.01–2.05 ms |
   | Alps scree | 0.53–0.54 ms | 1.50–1.52 ms |
   | Boreal (no boulders) | 0.13 ms | — |

   This runs off the main thread natively. On the web it runs inside the 1.5 ms time box, so a
   Sonoran boulder tile takes about one to two frames' boxes.
4. **Streaming during F1's fast drop.** An ignored real-data test,
   `plant_tiles_after_a_hops_fast_drop` (`tests/region_bench.rs`): Boreal Finland from the real
   bake; the camera follows `return_step_m` from 1,600 m to 1 m at 60 frames a second, in real
   time, in the test profile.
   - **Native:** at arrival (4.49 s), all 340 needed tiles were placed and settled (8,005 trees,
     1,561 shrubs, 2,395 ground plants). The drop arrives into a complete scene.
   - **Web tier, time-boxed 1.5 ms** (native CPU, so the web will be slower): at arrival (4.46 s),
     123 of 180 tiles were placed and 7 in flight. Every shrub (1,099) and ground plant (788) near
     the fly was already there. Trees were at 3,098 of 4,050, and the far ones filled in over the
     next **9.97 s**. Near field complete, far trees late.
   - Close terrain: the region is whole once the hop swaps, and CDLOD selects patches per frame,
     so nothing streams there.
5. **The web tier's MSAA.** The region camera sets no `Msaa`, so it runs Bevy's default, 4 samples,
   on every backend. WebGPU guarantees 4× for the formats used. Every block now prints an `msaa:`
   line, and natively it reads `msaa: 4 samples`; the Chrome run will show the web's. If a browser
   ever ran with 1 sample:
   - `sample_mask` keeps only bit 0, so a fragment draws whole when `floor(4c + dither) ≥ 1`, that
     is with probability `min(1, 4c)`.
   - Foliage from coverage 0.25 up would draw solid, and the fade would squeeze into coverage
     0–0.25 as a hard screen-door.
   - Leaf-card edges and the near-camera fade would look harder and noisier. Nothing would vanish.
6. **High-bench non-regression.** The CPU-side gates and figures match Task 2 and rivers within
   noise (tables above). The GPU side could not be compared from the hidden window. Offscreen, the
   high bench's lowest leg (Panama at 300 m) reads GPU 11.3 ms at 2560 × 1440; Task 2 measured
   8.8–10.2 ms per region in flight, before plants. Plants at 300 m are in range for trees, about
   9,600 in Panama.
7. **Hop memory with the ecology and biome textures.** Worst +44.3 MiB (run 1 +43.5) against the
   +64 MiB gate. Task 2 measured +29.5 and +51.8 MiB; rivers +30.5 to +41.5. Within the range seen
   before. The per-region textures' +5 MiB is not separable from noise here.
8. **A hitch frame's fast descent onto a boulder.**
   - The new test `a_hitch_frames_fast_descent_never_tunnels_through_a_boulder` covers 300 m and
     1,000 m, 0.3–2.5 m boulders, from the crown out to 99.5% of the catch width.
   - It **failed** at 1,000 m on the flanks: through it to the floor, 1.56 m substeps against a
     0.2–0.5 m chord.
   - Fixed: `fly_step`'s substeps are descent-aware. They are long down to the low band's top,
     short from there to the floor, and only horizontal after, each phase sized by its own distance.
     The test now passes.

### Pre-review fix round, ruling R13-1: the Amazon canopy's foliage cost

**Method.** As above: `region_tour <out> 2560x1440 -3.5,-62,0 <prefix> skimtime <AGL> --offscreen`,
release, one variant per scratch build. Each variant is the tree with one change, built, copied out,
and reverted with `git checkout`; nothing here is committed. Each figure is the frame median over
30 s (ms). A frame is GPU-bound wherever the GPU timer reads "no readings"; where it has readings,
the GPU median is given instead (marked GPU). The gate is ≤ 16.67 ms at 20–100 m.

**Splitting the cost first** (what each candidate can save):

| Variant | 20 m | 40 m | 60 m | What it isolates |
|---|---|---|---|---|
| As built | 24.8, 24.9 | 26.4, 27.8 | 28.3–28.8 | — |
| No trees (tree cap 1) | 17.1 (a hitch; GPU no readings) | GPU 12.51 | GPU 12.39 | the scene without trees |
| Foliage lit flat (no `apply_pbr_lighting`) | 19.4 | — | 22.6 | the PBR lighting: about 5–6 ms |
| Foliage returns after its coverage (no shading at all) | GPU 14.31 | GPU 15.39 | 17.2 | coverage and rasterisation of every layer: about 2–5 ms over the scene |

So the trees cost about 16 ms at 60 m:

- about 2–5 ms is rasterising and computing coverage for every foliage layer;
- about 11–12 ms is shading the fragments that survive coverage, every layer: the albedo, Bevy's
  `pbr_input_from_standard_material`, the PBR lighting, fog.

**(a) A depth prepass for the masked foliage.** It would shade each pixel once. Its floor is the
coverage-only row, 14–17 ms at 20–60 m, plus one shaded layer (about 1–2 ms full screen): about
16–19 ms. That is borderline at 60 m on its own, and it would reach the gate combined with (b).
**Not built in this round**, for two reasons:

1. Bevy 0.20's forward pass keeps `GreaterEqual` with a depth prepass. Saving the shading needs
   the foliage's main pipeline at `Equal`, with no depth write and no discard.
2. Bevy's camera prepass is all or nothing (`DepthPrepass` on the region camera). Every other
   material in the region was built prepass-free and relies on it:
   - the terrain's prepass shader is the shadow pass's, and its relief would have to match the
     main pass bit for bit or the terrain gets holes;
   - the sea pulls its depth in the main pass only;
   - the dragonfly and the scatter opt out.

   The alternative, a second depth-only foliage material in the opaque phase, needs a second
   draw entity per instance, because Bevy 0.20 keeps one material per entity. That doubles the
   ~14,000 slot entities.

Either is a render change of its own (see the report's recommendation), with the
holes and halos that ruling R13-1 warned of to test.

**(b) Crown-card economy and (c) a shorter tree full-mesh range** (scratch builds; trees drawn in
brackets):

| Variant | 20 m | 40 m | 60 m | 100 m | Visible |
|---|---|---|---|---|---|
| As built: 14 cards per lobe, full mesh to 150 m | 24.8 | 26.4–27.8 | 28.8 | — | — |
| (b) 7 cards per lobe | 19.4 | — | 25.2 | — | crowns thinner (same count, 14,587) |
| (c) full mesh to 60 m | 23.0 | — | 18.4 | — | see below (7,046–7,721) |
| (c) full mesh to 90 m, with (b) | 19.2 | 24.4 | 26.2 | 18.0 | (10,713–11,445) |
| (b) + (c) 60 m | 17.4 | 27.4, 28.7 | 19.0 | GPU 14.19 | see below |
| (b) 5 cards + (c) 60 m | 16.8 | 27.5 | 19.5 | GPU 14.43 | |
| (b) + (c) 60 m + the low LOD's crown 3 → 2 upright cards | 17.0 | 23.5 | GPU 16.43 | GPU 13.63 | **visible loss** |

- **No combination reaches ≤ 16.67 ms at 40 m.** The best, the last row, still reads 23.5 ms
  there. At 20–40 m the camera sits in or just over the tallest crowns (15–40 m rainforest trees),
  and the nearest crowns' cards fill the screen in many layers. The foliage fade only removes cards
  within 0.3–1.5 m of the camera.
- **Shortening the full-mesh range loses visibly.** `thin_start_m` keys each class's thinning start
  to its full-mesh range, so (c) also halves the trees drawn (14,600 → 7,000). The 60 m renders
  show:
  - a sparse forest with gaps, trunks and ground showing through;
  - boxy low-LOD card crowns from about 60 m out;
  - a bare horizon where the as-built canopy is closed.

  The renders: `t13-amazon-60m-before.png` (as built) and
  `t13-amazon-60m-after-rejected.png` (the best combination, the last row).
- **The 20 m renders are not informative.** `t13-amazon-20m-*` place the static camera
  inside a crown: both are a screen of near cards and the view-capsule tunnel.
- **Nothing is committed for R13-1.** The best measured combination misses the gate at 40 m and
  shows a visible loss at 60 m, so ruling R13-1's "no visible loss" rules it out. Caps and ranges
  are unchanged from the Global Constraints.

### Pre-review fix round, ruling R13-3: the memory cycles' creep, bisected and fixed

**Harness.** Each point is a scratch worktree of the commit (`git worktree add --detach` in the
session scratch folder, removed afterwards), with two lines of `RegionBenchConfig::new` patched:
the regions are the Himalayas only, and the path plays in 5 s. It runs a `release` build of
`--region-bench --keep-going --target-fps 60 --window 2560x1440` (hidden window, as before) with
its own asset root (the main checkout's data, the commit's own shaders). The output is the 10
memory cycles: memory on the globe after each leave, in MiB.

- **A creep** is a steady rise of about 5.5 MiB per cycle from cycle 3 on.
- **Flat** means a plateau after cycle 3 or 4, within a few MiB.

| Point | Commit | Cycles 3 → 8 (MiB) | Verdict |
|---|---|---|---|
| Task 2 (`f9348bd`) | fewer quads per patch | 865.9 → 872.0, then 874.8 | flat |
| Task 4 (`9b198a5`) | ice-age climate | 821.8 → 833.6 | flat |
| Task 9 (`0424114`) | plants placed and streamed | 857.0 → 869.7, then 868.1 | flat |
| Task 11 (`d1efa3b`) | low flight, bounce | 886.3 → 893.3 | flat |
| PR #19 merged (`76b0f3c`) | | 898.6 → 901.9 | flat |
| main `72a46e9` | shader work | 869.8 → 885.8, then 886.3 | flat |
| main `448800b` | half-resolution clouds | 882.2 → 888.2 | flat |
| main `5a7f3f1` | river flow from the air | 862.1 → 868.3, then 873.8 | flat |
| main `6b514bf` | river dashes past mouths | 900.3 → 907.8 | flat |
| **main `4e1ffe9`** | **PR #21, river-aware vertices** | **908.6 → 942.2, then 953.2** | **creeps, about 5.6 MiB a cycle** |
| main `9fdbb40` | the branch's base | 897.4 → 933.0, then 941.3 | creeps |
| head `6490fc6` | | 919.9 → 948.0 (then macOS returned memory) | creeps |

**The culprit: PR #21 (`4e1ffe9`, "river-aware vertices").**

- **What it changed.** It gave the terrain's height textures their river floors as mip levels
  (`terrain::material::height_image`). The new code cloned the heights, grew the clone by
  appending the mips (a reallocation to about twice the heights), then copied the lot into the
  image.
- **Counted.** For a 1,025-texel field that peaks at **15.4 MB** of allocations for **5.6 MB** of
  texture data.
- **Why it creeps.** macOS's allocator keeps freed large blocks resident and reuses them only for
  the same size, so each region entered left
  about 5.5 MiB more footprint behind.

**Confirmed at the head:**

| Variant | Cycles 3 → 10 (MiB) | Verdict |
|---|---|---|
| Without the river-floor mips | 892.0 → 903.8 | flat |
| Computing the mips but not uploading them | 910.2 → 915.1 | flat |
| Uploading them from one allocation of exactly the data's size | 905.3 → 908.5 | flat |

**The fix** (that last variant): `height_image` builds its data once, with exactly the capacity
it needs. A counting-allocator test, `tests/height_image_alloc.rs`, holds the peak to the data
plus the mips' own vectors:

- before the fix: 15,403,952 bytes at the peak for 5,600,600 bytes of data (RED);
- after: within 7.0 MB (GREEN).

The texture's contents are unchanged, byte for byte.

## Task 13c: a depth prepass for the plants (ruling R13-4)

**Method.** As above: `region_tour <out> 2560x1440 <place> <prefix> skimtime <AGL> --offscreen`,
release, 30 s timed, the same asset root, Apple M4. One variant per scratch build, copied out and
told apart by its stamped `git_sha` label in the session file. A frame median is GPU-bound wherever
the GPU timer reads "no readings"; where it has readings the GPU median is given. **Offscreen GPU
medians drift by up to 1.4 ms between sessions on the same binary** (ice-age 20 m read 14.22 and
12.78 ms ten minutes apart), so the gate runs below are interleaved: old build, then new, per site.

### Candidates (frame medians, ms; Amazon)

| Candidate | 20 m | 40 m | 60 m | 100 m |
|---|---|---|---|---|
| Baseline (`3fcf501`) | 25.08 | 27.17 | 27.70 | 22.12 |
| **B1**: foliage twin entities, depth only in the opaque phase, then foliage at `Equal` | 27.44 | 22.24 (GPU 20.32) | 23.85 (GPU 21.35) | 24.63 (GPU 17.83) |
| **E1**: B1 with the twins in the alpha-mask phase (after the terrain) | 27.13 | — | 27.57 | — |
| **A**: Bevy's camera `DepthPrepass`, only the plants drawn in it, foliage at `Equal` | **22.98** | **19.66** | **21.35** | **19.24** |

- **B1 is CPU-bound.** Its 14,000 extra entities cost about 5 ms of CPU a frame: at 640 × 360 the
  old build is display-paced (16.68 ms, GPU 10.41) and B1 reads 21.94 ms with GPU 5.85. A stays
  display-paced there (GPU 6.34).
- **The win is the ground, not the leaves' overdraw.** E1, the same depth draws placed after the
  terrain, gains nothing. Rasterising every card layer a second time costs about what shading only
  the nearest layer saves on this tile-based GPU. What pays is the canopy's depth being down
  before the terrain, so the ground under it fails the depth test before its shader runs. B1 got
  that order only by pipeline-id luck (Bevy sorts opaque bins by pipeline); Bevy's camera prepass
  guarantees it.
- **What is left after A** (A-based diagnostic builds, Amazon 20 / 60 m): flat-coloured foliage
  20.56 / 18.26; no foliage main pass at all (prepass only) GPU 16.35 / 16.83. So foliage's main
  pass costs 1.4–4.2 ms of raster for every layer and 2.4–3.1 ms of shading for the visible one.
  Neither goes without changing the picture.
- **Tried and dropped:** a prepass vertex stage without unused outputs (23.02 / 20.92 at 20 / 60
  m, noise); trees only in the prepass, shrubs and ground plants in one pass as before (no better
  than A within noise, ice-age 20 m GPU 13.80 and 13.49 against the empty-prepass build's 13.81 and
  13.38).

### The gate (interleaved runs; frame medians, GPU medians where read)

| Place, height | Old build | New build | Change |
|---|---|---|---|
| Amazon 20 m (two rounds) | 24.97, 25.01 | **23.08, 23.56** | −1.7 |
| Amazon 40 m | 28.35, 28.00 | **20.82, 20.63** | −7.5 |
| Amazon 60 m | 28.81, 29.30 | **21.71, 21.68** | −7.4 |
| Amazon 100 m | 22.45, 22.49 | **19.22, 19.23** | −3.2 |
| Boreal 2 m | GPU 13.09 | GPU 12.42 | −0.7 |
| Boreal 20 m | GPU 14.09 | GPU 13.60 | −0.5 |
| Sonoran 2 m (dunes, GPU-bound) | 20.22 | 20.69 | +0.5 |
| Sonoran 20 m (dunes, GPU-bound) | 22.89 | 23.52 | +0.6 |
| Alps 2 m | GPU 13.90 | GPU 14.44 | +0.5 |
| Alps 20 m | GPU 15.07 | GPU 15.72 | +0.7 |
| Carboniferous 2 m | GPU 13.24 | GPU 13.63 | +0.4 |
| Carboniferous 20 m | GPU 13.12 | GPU 14.10 | +1.0 |
| Ice-age Europe 2 m | GPU 12.82 | GPU 13.30 | +0.5 |
| Ice-age Europe 20 m | GPU 12.68 | GPU 13.43 | +0.8 |
| Panama 300 m | GPU 12.25 | GPU 11.86 | −0.4 |

- **The Amazon gate (≤ 16.67 ms at 20–100 m) is not met:** 19.2–23.6 ms, against 25.0–29.3
  before. Every height gains 1.7–7.5 ms.
- **Elsewhere:** the forests gain a little. Sites with few trees pay about 0.4–1.0 ms, the prepass
  pass's own cost (a 4× MSAA depth stored, copied for the bindings, and loaded again by the main
  pass). Every one of them stays under 16.67 ms except the Sonoran, which was already over on its
  dunes.
- **Memory:** Bevy keeps that copy of the depth: one more 4× MSAA `Depth32Float` texture at the
  window's size (59 MB at 2560 × 1440).
- **Renders** (`t13c-{amazon-20m,amazon-60m,boreal-2m}-{before,after}.png`, 1280 × 720,
  `shaded`): no holes or halos. Pixel differences are the size of the old build's run-to-run
  differences (sway and frame timing): at 60 m 1.08% of pixels differ by more than 8 levels
  against 0.61% between two old-build runs; at 20 m 1.69% against 8.52%; boreal 2 m 0.07%
  against 0.11%. The 20 m shot puts the static camera inside a crown, as Task 13's did.

### Fix round 1: the memory gates on `41606ca` (review finding Important 1)

**Method.** Release builds of `3fcf501` (old) and `41606ca` (new), each run through its own `.app`
wrapper with `open -n -W --env …` (fresh `TIMEFLY_LOG_DIR`, `TIMEFLY_LOG=…,timefly::hop_memory=trace`),
`--keep-going --target-fps 60 --window 2560x1440` (render resolution 1920 × 958), old and new
interleaved. Each block's `build:` line names its commit. Round 1 ran with the session locked (the
windows did not draw: GPU 1.4–1.8 ms, display-paced); rounds 2–4 with the session unlocked and the
windows drawing (GPU 4.4–4.7 ms in the Andes) but uncapped (flight median 4.5–4.8 ms).

**Journey bench** (hop memory gate: peak ≤ the leg's highest flying sample + 64 MiB):

| Run | Build | Flight median | Hop memory worst | Journey memory cycles | Swap worst | Worst hold | Result |
|---|---|---|---|---|---|---|---|
| 1 (locked) | old | 16.75 ms | +32.7 MiB | −5.4% | 44.10 ms | 785 ms | PASS |
| 1 (locked) | new | 16.73 ms | +29.0 MiB | +0.4% | 43.49 ms | 784 ms | PASS |
| 2 (drawing) | old | 4.61 ms | +56.6 MiB | −15.5% | 31.33 ms | 921 ms | PASS |
| 2 (drawing) | new | 4.76 ms | **+70.9 MiB** | −11.2% | 31.15 ms | 865 ms | **FAIL** |
| 3 (drawing) | new | 4.74 ms | +61.8 MiB | +5.8% | 30.59 ms | 864 ms | PASS |
| 3 (drawing) | old | 4.60 ms | +51.1 MiB | +5.5% | 32.31 ms | 858 ms | PASS |
| 4 (drawing) | new | 4.74 ms | **+78.7 MiB** | **+11.6%** | 31.61 ms | 869 ms | **FAIL** |
| 4 (drawing) | old | 4.52 ms | +56.3 MiB | +7.5% | 30.20 ms | 819 ms | PASS |

**Region bench:**

| Run | Build | Warm generation (median / max) | Memory cycles, worst of 2–10 | Result |
|---|---|---|---|---|
| 1 (locked) | old | 882 / 899 ms | +0.0% (1,062.8 → 858.5 MiB) | PASS |
| 1 (locked) | new | 884 / 899 ms | +0.5% (1,408.2 → 1,104.5 MiB) | PASS |
| 2 (drawing) | old | 1,082 / 1,106 ms | +2.2% | PASS |
| 2 (drawing) | new | 1,082 / 1,088 ms | −0.1% | PASS |

**What the prepass costs in memory** (the `hop_memory` trace, `graphics` = GPU allocations):
in flight the new build holds **+66 MiB** of graphics (paced, 559 → 625 MiB) and **+91 MiB** with
the window drawing (647 → 738 MiB). Bevy's copy of the depth for the bindings is 28 MiB at
1920 × 958; the rest is not accounted for here. It is present before every hop (the leg) and
during it alike: the graphics rise across a hop is the same in both builds (mean +18.5 to +40.8
MiB new, +20.7 to +38.7 old).

**Why the hop gate fails anyway.** The two failing hops are macOS compressing memory mid-hop:
run 2's worst hop has +32.2 MiB of compressed memory, run 4's +71.8 MiB (its graphics *fell* 27
MiB). None of the old build's worst hops compressed. With the windows drawing, the new build's
footprint sits 60–90 MiB higher, and on this 16 GB machine (other applications open) that tips
hops into the compressor. So the failures follow from the prepass's memory, indirectly, and the
old build passes every run (worst +57.5 MiB by the trace). **Not fixed in this round:** see the
report's fix round 1.

## Sonoran dunes × noise simplification (owner request, 2026-11-30)

**Method.** `region_tour <out> 2560x1440 32,-112.5,0 <prefix> skimtime <AGL> --offscreen`, release
build of `674ffce` (the noise pin), Apple M4, 30 s timed, the same asset root. `--noise=full` or
`--noise=simple` pins the terrain paint noise; `--no-dunes` turns the dunes off. One warm-up per dune
setting discarded, then two interleaved rounds. Every run's `region tour noise:` line confirmed its
pinned state (0 % or 100 % simplified, 0 switches). Frame medians, ms; "paced" = at the display's
16.67 ms, so the GPU had headroom (the GPU timer gave readings in only two runs).

| Fly height | Dunes, full noise | Dunes, simplified | No dunes, full | No dunes, simplified |
|---|---|---|---|---|
| 2 m (rounds 1, 2) | 20.99, 21.87 | 17.86, 18.30 (GPU 18.64) | 16.67, 16.65 (paced) | 16.62, 16.65 (paced) |
| 20 m (rounds 1, 2) | 23.22, 23.43 | 19.75, 20.40 | 16.66 (GPU 16.04), 16.66 (paced) | 16.59, 16.64 (paced) |

- **The simplification saves about 3.3 ms on the dunes** at both heights (21.4 → 18.1 ms at 2 m,
  23.3 → 20.1 ms at 20 m): roughly half of the dunes' cost (Task 13: 13.8 ms GPU with `--no-dunes`
  at 2 m). With the dunes it still doesn't reach 16.67 ms here.
- **Without dunes it changes nothing measurable**: both settings sit at the display's pace.
- **The adaptive controller never engages here.** It simplifies below 42 fps (23.8 ms); the dunes at
  full noise run at 21.4 ms (47 fps) and 23.3 ms (43 fps), inside its 42–56 fps dead band, so a
  player on this machine at this resolution keeps the full noise and the slower frame. Task 13d's
  one ladder (noise, then render scale) should key on the frame budget instead.
- Round 2 read 0.2–0.9 ms slower than round 1 for the dune runs (warming).

## Task 13d: a dynamic render scale for the 3D scene

**Method.** `region_tour <out> 2560x1440 <place> <prefix> skimtime <AGL> --offscreen`, release,
30 s timed, Apple M4, the same asset root, a fresh `TIMEFLY_LOG_DIR` per run. Old = BASE `0799242`
(stamped `t13d-base`); new = the final build (`t13d-new5`), each binary copied out and checked by
its stamp in the session log. Old and new interleaved per site. Every run pins `--noise=full`
except the "ladder" runs (noise adaptive, scale dynamic: the whole ladder). Each run's
`region tour noise:` and `region tour scale:` lines are quoted in the tables ("simpl." = share of
the timed frames simplified; the scale's min / median / max over the timed frames and switches).
Frame medians, ms; GPU medians where the timer read (`none`: no readings, GPU-bound). **A frame
median of 16.6–16.7 is the offscreen window's pacing**, not load: the old build reads the same at
Boreal 2 m with 12.2 ms of GPU.

### The Amazon gate (final build, round 4)

| AGL | Old, `--noise=full` | New, `--noise=full`, scale dynamic | New, whole ladder |
|---|---|---|---|
| 20 m | 22.97 (GPU none) | **15.43** (GPU 13.10); scale 0.60 / 0.70 / 0.70, 2 switches | **15.11** (GPU 12.84); noise 100 % simpl.; scale 0.60 / 0.70 / 0.70, 2 switches |
| 40 m | 19.73 (none) | **13.80** (13.19); 0.65 / 0.75 / 0.75, 2 | **13.65** (13.29); 100 %; 0.65 / 0.75 / 0.85, 3 |
| 60 m | 21.19 (none) | **14.43** (13.84); 0.60 / 0.75 / 0.75, 3 | **14.57** (13.66); 100 %; 0.60 / 0.75 / 0.80, 4 |
| 100 m | 19.06 (none) | **15.39** (13.89); 0.70 / 0.80 / 0.80, 2 | **16.31** (13.45); 100 %; 0.80 / 0.90 / 0.90, 2 |

- **The gate is met:** every height ≤ 16.67 ms, by both the scale alone (noise pinned full) and
  the whole ladder. The scale settles at **0.70 (20 m), 0.75 (40 m, 60 m), 0.80–0.90 (100 m)**.
- **Switches during the timed frames** are the end of the settle: the region's first seconds
  (plants and tiles streaming, frames CPU-bound, the GPU timer reading nothing) read as over
  budget, the scale overshoots to 0.60–0.65 and climbs back one step per 2 s or more. The
  timed window starts 6 s after the region appears; the scale is steady by about 15 s.

**Earlier rounds** (the same method; they led to two changes):

| AGL | Round 1 (`t13d-new1`): full / ladder | Round 2 (`new2`) | Round 3 (`new4`) |
|---|---|---|---|
| 20 m | 14.11 / 14.40 | 14.30 / 15.15 | 14.98 / 14.63 |
| 40 m | 14.28 / 13.46 | 16.60 / 16.48 | 13.89 / 13.89 |
| 60 m | 14.06 / 13.96 | 16.63 / 16.70 | 14.16 / 16.64 |
| 100 m | 16.62 / 16.68 | 16.68 / 16.71 | 16.68 / **17.12** |

- Old build in the same rounds: 20 m 22.89–22.97, 40 m 19.60–20.00, 60 m 20.82–21.56, 100 m
  19.06–19.26.
- Round 2's 16.6–16.7 readings are the window's pacing (GPU 13.3–15.4 ms).
- **Round 3, 100 m ladder: 17.12 ms (GPU 16.78) for 28 s at 0.90.** Over-budget windows never
  came six in a row, so the "1.5 s of consecutive over-budget windows" rule never fired. Fixed
  with a leaky score (`OVER_DECAY`: a window under budget takes back half its length): a load over
  budget in most windows drops, one under it in most (the Alps at 20 m, 16.2 ms) does not.
- Between rounds 1 and 2 a drop's aim was changed to round up to the step at or above it (round
  1 dropped 0.80 → 0.65 on a settle-time frame). Between rounds 2 and 3 the stretch camera became a
  `Camera3d` (no new shader variant).

### The sites that fit (scale stays 1.0)

`--noise=full`, old then new per site. Round 4 (`t13d-new5`); round 1 (`t13d-new1`, the same code
at 1.0) in brackets. Every new run's scale line read `min 1.00, median 1.00, max 1.00, 0 switches`.

| Place, height | Old, round 4 (round 1) | New, round 4 (round 1) |
|---|---|---|
| Boreal 2 m | 11.52, GPU 9.44 (16.68 paced, GPU 12.24) | 11.81, GPU 9.67 (16.69 paced, GPU 12.35) |
| Boreal 20 m | 11.77, GPU 9.50 (GPU 12.55) | 11.42, GPU 9.35 (GPU 13.06) |
| Alps 2 m | 14.16, none (GPU 14.45) | 14.25, none (GPU 14.78) |
| Alps 20 m | 14.88, none (GPU 16.18) | 14.94, none (GPU 16.23) |
| Carboniferous 2 m | 11.06, none (GPU 12.83) | 11.04, none (GPU 12.96) |
| Carboniferous 20 m | 10.93, none (GPU 12.83) | 11.18, GPU 11.09 (GPU 12.30) |
| Ice-age Europe 2 m | 13.00, none (GPU 13.40) | 16.61 paced, GPU 13.80 (GPU 13.55) |
| Ice-age Europe 20 m | 16.66 paced, GPU 13.83 (GPU 13.55) | 16.69 paced, GPU 13.80 (GPU 13.62) |
| Panama 300 m | 16.66 paced, GPU 11.66 (9.81) | 16.66 paced, GPU 11.48 (9.79) |

- **The scale stays at 1.0 everywhere, and the times match the old build's** within the
  session's noise (largest gaps: Boreal 2 m +0.29 ms, Carboniferous 20 m +0.25 ms, the others
  under 0.2 ms; ice-age 2 m's new run caught the window's 60 Hz pacing, its GPU time matches).
- Round 4 ran ~3 ms faster than round 1 on the same binaries (Boreal GPU 9.4 against 12.2), and
  pacing came and went within the session: this is why every comparison is old and new
  back to back.
- The Alps at 20 m (GPU 16.2 ms in round 1, the nearest site to the budget) stayed at 1.0 in both
  rounds, before and after the leaky over-budget score.

### At 1.0 the picture is unchanged

Shaded renders, `region_tour … shaded 2 --noise=full`, Boreal 2 m, 2560 × 1440: the new build at
`--render-scale=1` against the old build differs in **0.021 %** of pixels by more than 8 levels
(mean 0.014); two old-build runs differ in 0.033 % (mean 0.015). At 1.0 no scaled image, stretch
camera or extra pass exists.

### Renders at the settled scale

`t13d-amazon-20m-{full,s075}-crop.png` and `t13d-amazon-60m-{full,s080}-crop.png`:
the centre 1280 × 720 of 2560 × 1440 shaded renders (`--noise=full`, `--render-scale=1` against
0.75 at 20 m and 0.80 at 60 m), at 1:1 pixels so the softness shows as a player sees it.
`t13d-amazon-20m-s075-frame.png`: the whole 0.75 frame, downscaled, with the HUD (sharp,
`Render scale 75% (pinned)` under the noise row, `2560 x 1440, 3D 1920 x 1080`). The bilinear
stretch softens the leaf edges and **magnifies the plants' dithered fade (the screen-door
pattern) into a coarser dot pattern** at 60 m; no sharpening was added (the brief allows one only
if it measures as a visible improvement; that is the owner's call on these renders).

### Memory

At 0.75 the region camera's view textures (MSAA ×4 colour, depth, prepass depth and its copy)
are 56 % of their full size; the stretch camera adds a full-size single-sample colour pair and
depth. The memory gates run on the journey and region benches, where the scale stays at 1.0 (the
Andes and the bench regions fit the budget), so they take nothing of this path; the owner's
shown-window journey bench at handover covers it (ruling R13c-5).

### Fix round 1: one-step drops on paced or frame-time evidence, pending probes, the noise's paced dead band

**Method.** As above, Amazon 20 m and 60 m, two interleaved rounds: `0ee9d19`'s controller
(binary `t13d-new5`, the same code) against the fix (`t13d-fix1`), each with `--noise=full`
(scale alone) and the whole ladder. **This session was display-paced throughout** (both builds'
frame medians at 16.6–16.9 ms, the window's 60 Hz pace), so the GPU medians carry the load.

| Run | `0ee9d19`: frame / GPU; scale min / median / max, switches | Fix: frame / GPU; scale |
|---|---|---|
| 20 m full, round 1 | 16.69 / 13.45; 0.65 / 0.70 / 0.70, 1 | 16.73 / 13.40; 0.70 / 0.70 / 0.85, 3 |
| 20 m full, round 2 | 16.69 / 12.78; **0.55** / 0.65 / 0.70, 4 | 16.77 / 13.52; 0.70 / 0.70 / 0.90, 4 |
| 20 m ladder, round 1 | 16.71 / 12.53; **0.60 / 0.60** / 0.85, 2 | 16.78 / 13.59; 0.70 / 0.70 / 0.90, 4 |
| 20 m ladder, round 2 | 16.73 / 12.12; **0.60 / 0.60** / 0.80, 1 | 16.82 / 13.50; 0.70 / 0.70 / 0.95, 5 |
| 60 m full, round 1 | 16.64 / 14.09; 0.70 / 0.75 / 0.80, 3 | 16.64 / 13.97; 0.75 / 0.75 / 0.80, 1 |
| 60 m full, round 2 | 16.63 / 12.99; 0.65 / 0.65 / 0.70, 1 | 16.67 / 14.19; 0.75 / 0.75 / 0.85, 2 |
| 60 m ladder, round 1 | 16.63 / 13.60; 0.65 / 0.75 / 0.85, 3 | 16.87 / 14.27; 0.75 / 0.80 / 0.95, 4 |
| 60 m ladder, round 2 | 16.71 / 13.57; 0.65 / 0.75 / 0.90, 4 | 16.84 / 14.09; 0.75 / 0.75 / 0.95, 4 |

Every run's noise line read `mode full (pinned), simplified 0%` (full) or `mode adaptive,
simplified 100%` (ladder).

**Entry (seconds from the start of the timed window; the region appears 6 s before):**

- `0ee9d19`: 1.00 → 0.80–0.90 → **0.55–0.70** within 3 s (aimed drops on frame-time and capped
  readings: 28–31 ms), then raises; in three of eight runs it **stayed** under its settled
  scale for the whole run (20 m ladder at 0.60 twice, 60 m full at 0.65).
- Fix: 1.00 → 0.95 → 0.90 → … one step per drop, **never below the scale it settles at**
  (0.70 at 20 m, 0.75 at 60 m): e.g. 20 m ladder `-1.3 s 1.00→0.95, +0.3 s →0.90, +1.9 s →0.85,
  +3.4 s →0.80, +5.0 s →0.75, +8.1 s →0.70`, then nothing. The descent takes 8–17 s instead of
  3 s, so its last steps fall inside the timed window (the switch counts above); every switch
  is a drop of one step.
- The fix settles one or two steps higher (sharper) with GPU 13.4–14.3 ms against the 16.67 ms
  budget; frame medians in this paced session sit at the pace for both builds (fix +0.0 to
  +0.16 ms).

## Task 13b: the delay of the "Reconstructing the world as it was ..." line

The line shows once a hold inside the opaque cloud has lasted `RECONSTRUCT_DELAY_S` (1.5 s). The
owner's Chrome hold logs don't exist yet (ruling R13b-1), so the evidence below is native, from
the journey bench's hold report (cloud density exactly 1, first frame to first frame below 1)
recorded earlier in this file.

| Hold | Native, warm (journey bench, runs above) |
|---|---|
| Dive | 409–921 ms (worst per run 785–921 ms) |
| Hop | 41–82 ms |
| Climb | 24–37 ms |
| First entry generation (region bench, cold tiles) | 400–899 ms, Japan 1,965–2,098 ms |

- On a quick native dive the line never appears: every warm hold is under 1 s, and only a cold
  first entry that reads many tiles (Japan, about 2 s) crosses 1.5 s, which is the case the line
  is for. The design's expected native generation is 3 s (`EXPECTED_GEN_S_NATIVE`) and the web's
  8 s (`EXPECTED_GEN_S_WEB`), so a web hold sits well above 1.5 s.
- Nothing here argues for a different delay: warm native holds clear it by 0.6 s or more and
  slow ones exceed it. **Decision: keep `RECONSTRUCT_DELAY_S` = 1.5.** The web check is the
  owner's Chrome journey run (see `chrome-bench.md`); if most web holds land just above 1.5 s, the
  controller may move the delay within 1–2 s.
- The line replaces "Descending..." (delay 1.0 s) while shown, so a hold between 1.0 and 1.5 s
  still shows "Descending..." first and the line takes its place at 1.5 s.

## Task 14: the Amazon on the final code (ruling R13d-1)

**Method.** The same as Task 13d's gate: `region_tour <out> 2560x1440 -3.5,-62,0 <prefix> skimtime
<AGL> --offscreen`, release, 30 s timed, Apple M4, the same asset root, a fresh `TIMEFLY_LOG_DIR`
per run, `--noise=` unpinned (the dynamic ladder: noise first, then render scale). One warm-up run
(40 m, discarded; it read 16.73 ms, GPU 14.47) before the four timed runs. The build is `695c3d4`
(the head of the branch before Task 14's documentation commits), release, stamped in every
session log (`build: … (695c3d4, release, aarch64-apple-darwin; …)`); the binary was copied out of
the shared target directory first. Run order: 40 m, 100 m, 40 m, 100 m.

**Every run's frame median is the display's 60 Hz pace** (16.68–16.75 ms), so by R13d-1 the GPU
median decides.

| AGL | Run | Frame median / p95 / worst (ms) | GPU median / p95 / worst (ms) | `region tour noise:` | `region tour scale:` |
|---|---|---|---|---|---|
| 40 m | 1 | 16.72 / 19.51 / 41.06 | **14.71** / 16.41 / 17.28 (1,154 frames) | mode adaptive, simplified 100% of timed frames, mean reduction 1.00, 0 switches | mode dynamic, min 0.80, median 0.80, max 0.95, 3 switches |
| 40 m | 2 | 16.74 / 19.40 / 22.22 | **14.77** / 16.50 / 20.93 (656 frames) | mode adaptive, simplified 100% of timed frames, mean reduction 1.00, 0 switches | mode dynamic, min 0.80, median 0.85, max 0.95, 3 switches |
| 100 m | 1 | 16.68 / 19.27 / 24.63 | **15.04** / 15.98 / 16.61 (1,273 frames) | mode adaptive, simplified 100% of timed frames, mean reduction 1.00, 0 switches | mode dynamic, min 0.85, median 0.85, max 0.95, 2 switches |
| 100 m | 2 | 16.75 / 19.16 / 41.55 | **15.79** / 17.18 / 17.87 (1,632 frames) | mode adaptive, simplified 100% of timed frames, mean reduction 1.00, 0 switches | mode dynamic, min 0.85, median 0.85, max 0.90, 1 switches |

- **The gate holds on the final code:** all four GPU medians are under 16.67 ms (14.71–15.79),
  at a render scale of 0.80–0.85 (median), with the noise simplified for the whole timed window.
  Task 13d's round 4 on `9c5a81e` read 13.19 / 13.29 ms GPU at 40 m and 13.89 / 13.45 at 100 m,
  at 0.75 and 0.80–0.90: this session's GPU medians are 1.4–2.3 ms higher and its settled scales
  one step higher (the ladder aims at the budget, so a higher scale at a higher GPU time is the
  same load), within the session-to-session spread that 13d saw between its own rounds (Boreal's GPU
  read 9.4 in round 4 and 12.2 in round 1 on the same binaries).
- The 40 m runs' worst GPU frames (17.3 and 20.9 ms) and the frame worsts (22–42 ms) are the
  settle at the start of the timed window (the scale's switches), as in 13d. The p95 frame time of
  about 19.2–19.5 ms is the display's pacing, not GPU load (the GPU p95 is 16.0–17.2 ms).
- The session was display-paced throughout, as 13d's fix round was; the shown-window, display-paced
  journey bench is the owner's (`chrome-bench.md`, "Before merging").

## Final ladder at the Sonoran and Amazon poses, 2026-12-01

Release `59d602e`, Apple M4 / Metal. Each offscreen `region_tour skimtime` run
used 2560 × 1440, adaptive noise, dynamic render scale and a 30 s timed window.
After a discarded 2 m Sonoran warm-up, the tour ran Sonoran 2 m, Amazon 40 m,
Sonoran 20 m and Amazon 100 m twice in that order. Sonoran was at 32° N, 112.5° W
and Amazon at 3.5° S, 62° W, both at 0 years. The final scale is the last scale
transition in the session log. The GPU columns use timestamp queries.

| Pose | Run | Frame median / p95 (ms) | GPU median / p95 (ms) | Scale min / median / max | Final scale | Changes |
|---|---:|---:|---:|---:|---:|---:|
| Sonoran 2 m | 1 | 16.67 / 17.62 | 15.09 / 16.04 | 0.85 / 0.85 / 0.95 | 0.85 | 2 |
| Sonoran 2 m | 2 | 16.69 / 17.82 | 14.90 / 16.04 | 0.85 / 0.85 / 1.00 | 0.85 | 3 |
| Sonoran 20 m | 1 | 16.71 / 18.84 | 13.65 / 14.58 | 0.75 / 0.75 / 0.95 | 0.75 | 4 |
| Sonoran 20 m | 2 | 16.71 / 18.71 | 14.91 / 15.75 | 0.80 / 0.80 / 0.95 | 0.80 | 3 |
| Amazon 40 m | 1 | 16.64 / 19.20 | 14.23 / 16.00 | 0.80 / 0.80 / 0.95 | 0.80 | 3 |
| Amazon 40 m | 2 | 16.67 / 19.49 | 14.30 / 16.06 | 0.80 / 0.80 / 0.95 | 0.80 | 3 |
| Amazon 100 m | 1 | 16.75 / 18.78 | 15.75 / 17.11 | 0.85 / 0.85 / 0.90 | 0.85 | 1 |
| Amazon 100 m | 2 | 16.64 / 18.78 | 15.96 / 17.17 | 0.85 / 0.90 / 0.90 | 0.85 | 1 |

The 2 m Sonoran pose settled at the A2 target of 0.85 in both runs. At 20 m
it finished below target both times (0.75 and 0.80). The Amazon finished at
0.80 at 40 m and 0.85 at 100 m both times. Every timed run used simplified noise
throughout. Sitting 1 judges the resulting image, and A2 remains open for the
20 m dunes.
