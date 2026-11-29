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
