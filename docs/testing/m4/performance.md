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
