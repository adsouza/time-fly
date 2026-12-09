# Milestone 5 performance notes

Measurements for M5 (cultural stops, land use and settlements). Gated where a bench's summary
says so; the gates are the plan's (`docs/superpowers/plans/2026-12-02-milestone-5.md`, Budgets).

## Task 15: the native benches on the M4 (checkpoint B)

Measured on 2026-12-04, as `manual-checks.md` describes.

### How they were run

- **Machine.** Apple M4 (Metal), macOS 27.2.1, the 3840 × 2160 monitor at 1×. Every run rendered
  2560 × 1440.
- **Builds.** `release`, copied out of `target/`: `430ca43` (Task 15's regions) and `0950257`
  (#116, the low path hops roofs). The bench header's `build:` line names the commit.
- **Launch.** Through a scratch `.app` with `open -n -W`, so the window opened in front, each run
  with a fresh `TIMEFLY_LOG_DIR`, `TIMEFLY_LOG=warn,timefly=info,timefly::hop_memory=trace`,
  `--keep-going --target-fps 60 --window 2560x1440`. A run waited until no `cargo` or `rustc` was
  running, and was sampled for builds while it ran.
- **The screen locked** at about 13:25 UTC, 15 minutes after the last input. From then on every
  run is display-paced (frame medians at 16.7 ms with GPU medians of 2–3 ms: nothing drew), so
  those runs' frame times are left out below: the second journey run from its Mt Fuji leg on,
  and both region-bench runs on `0950257`. Their memory figures stand.
- **Not run:** Chrome. It is the owner's run (`manual-checks.md`).

### The Indus poses alone

`--region=` runs of one region (its flight gated). Second runs; GPU from timestamp queries.

| Pose | Build | Flight p95 / median / worst (ms) | Stalls > 33 ms | GPU median / p95 (ms) | Bounces |
|---|---|---|---|---|---|
| Region bench, Mohenjo-daro | 430ca43 | 17.39 / 13.79 / 73.68 | 20 | 13.76 / 16.19 | |
| Region bench, Harappa | 430ca43 | 20.47 / 11.81 / 103.25 | 32 | 12.09 / 18.64 | |
| Low-flight, the village | 0950257 | 18.03 / 14.19 / 42.59 | 24 | 14.30 / 16.25 | 0 |
| Low-flight, Mohenjo-daro town | 430ca43 (run 1) | 17.25 / 8.65 / 60.01 | 9 | 7.65 / – | 13 |
| Low-flight, Mohenjo-daro town | 0950257 | 17.13 / 8.63 / 41.34 | 6 | 7.68 / 15.82 | 0 |

- **The town skim slammed into walls** on `430ca43`: its path held 2–5 m over the ground and ran
  through houses, and the fly's sweep pinned it against a wall until the path had passed (Tony
  saw it). `0950257` (#116) climbs over roofs and dips into the gaps it can reach at no more than
  5 m/s: no bounces, the same frame times. The town's p95 tail is in the treetop run and the
  climb (segment medians 9.97 and 15.70 ms), not the skim through the town (7.10 ms).
- **Render scale** stayed at 1.00 in every run. The ladder keys on the GPU time, whose p95 was
  under 16.67 ms at both town poses, so the frame-time tail over it is the CPU's (stalls), which
  a lower scale would not cut.

### The region bench (430ca43, run 1, uncapped)

**FAIL on one gate.** Every region passes R14 except **Indus at Mohenjo-daro, Mature Harappan**:
flight p95 **16.74 ms** against 16.67 (0.4% over), median 14.23, worst 47.85, 6 stalls; GPU
median 14.19, p95 16.56. Harappa's flight is over too (reported only). Every other gate passes:

- GPU medians 9.9–14.2 ms over the eleven regions (the Indus regions the highest).
- First-region worst frame 27.45 ms; warm generation median 1338 ms (10 re-entries of the
  Himalayas); first entries 600–2262 ms.
- Memory cycles: +0.4% (1800.3 → 1797.5 MiB on the globe).
- Continental pass at 4.3 ka (2260 BCE): 1922 ms wall (reported; the target is 1000 ms).

### The low-flight bench (0950257, run 2, before the lock)

**FAIL in all eight regions** on R14. Run 1 read the same within noise.

| Region | Median | p95 | Worst | Stalls | GPU median / p95 | Bounces / lowest |
|---|---|---|---|---|---|---|
| Boreal Finland | 15.09 | 20.62 | 42.90 | 16 | 12.11 / 17.35 | 9 / 1.98 m |
| Amazon | 17.96 | 23.75 | 90.46 | 50 | 14.38 / 18.66 | 40 / 1.92 m |
| Sonoran | 17.33 | 21.84 | 52.25 | 49 | 15.59 / 16.59 | 0 / 2.00 m |
| Alps scree | 16.31 | 21.59 | 56.79 | 23 | 14.88 / 16.78 | |
| Carboniferous swamp | 12.76 | 17.21 | 86.38 | 13 | 12.18 / 16.31 | 9 / 1.97 m |
| Ice-age Europe | 15.29 | 17.66 | 42.87 | 23 | 15.20 / 16.32 | |
| Village near Mohenjo-daro | 14.26 | 18.83 | 43.84 | 24 | 14.39 / 16.54 | 0 |
| Mohenjo-daro town | 8.67 | 16.90 | 42.65 | 5 | 7.66 / 15.67 | 0 / 3.51 m |

- M4 never measured this bench in a shown window (`docs/testing/m4/performance.md`, Task 13: its
  windows were covered, and the GPU cost was measured offscreen), so there is no shown-window
  baseline to call this a regression against.
- Memory cycles +0.0%; warm generation median 869 ms; the forests' bounces are trunks (the
  path runs through them by design and the sweep slides round).

### The journey bench (430ca43, run 1, uncapped)

**FAIL on two memory gates; every frame-time and hold gate passes.**

- Flight p95 14.00 ms pooled, every route under 16.67 (Indus 15.12). The Indus route's six date
  steps hold 2.16–2.22 s each (gate 3 s, ruling R13).
- **Hop memory:** worst **+104.5 MiB** (Mt Fuji hop 1) against +64; 8 of 12 hops over.
- **Journey memory cycles:** Andes **1392.2 → 2099.8 MiB (+50.8%)** against +10%.

### What held the journey's memory

From the run's `hop_memory` trace, then `vmmap -summary` and `heap` during a diagnostic run:

- **The settlements.** Every placed building had a full-tier and a block-tier entity, drawn or
  not: Mt Fuji's region (today's Japan) has about 89,000 buildings, so about 180,000 entities. Bevy
  never returns an entity table's memory, so about 240 MiB of malloc stayed in use after leaving.
  A headless test of 89,000 buildings spawned and despawned left 50–75 MiB in the main world
  alone. Mt Fuji's hop 1 peak is the same load, 3 s after the swap. **Fixed in #121:** a building
  has an entity only while it is drawn in a tier (within the tier's reach and cap).
- **The date steps were not retained memory.** Each continental pass allocates and frees about
  180 MB of working buffers; macOS's malloc keeps freed large blocks cached and dirty ("Malloc
  Large (empty)"), so the footprint rose by about 27 MiB a step, and fell back to 13 MiB of such
  blocks once the system was under pressure. It counts against the footprint while memory is
  free, so the journey's figures depend on the Mac's free memory.

### After #121 (30b90ea)

Two journey-bench runs on `30b90ea` (#121 and #122 on main). Both ran with the screen locked, so
their frame times are display-paced and left out, and with the Mac under memory pressure (about
2.6 GB of swap in use), which drains malloc's cache of freed blocks.

| Run | Result | Hop memory, worst | Hops over +64 | Memory cycles |
|---|---|---|---|---|
| 1 | PASS | +63.0 MiB | 0 of 12 | **−6.9%** (Andes 1340.0 → 1246.9 MiB) |
| 2 | FAIL | **+135.3 MiB** (Mt Fuji hop 1) | 3 of 12 (also Andes +79.4, +97.4) | **−6.4%** (Andes 1341.2 → 1254.9 MiB) |

- **Memory cycles pass** in both runs, from +50.8%: the settlements no longer leave their
  entities behind. On the globe after Mt Fuji the footprint read 1448 and 1490 MiB, against 1664
  in the diagnostic run before #121.
- **Hop memory passes in one run of two.** The peaks fall a few seconds after the swap, while the
  new region's settlement tiles and the continental pass's buffers are both live; under pressure
  how much of that macOS keeps in the footprint varies from run to run. Trimming that spike (the
  tiles' load, or a continental pass that reuses its buffers) is left as a follow-up.
- The date steps' cached blocks were not chased further: with the settlements fixed, the memory
  cycles gate passes without it.

## Task 18: the densest town worldwide, and the web's placement budget

Measured on 2026-12-04 in the cloud (release build, the real bake), with
`tests/region_loading.rs`'s `dense_town_poses` and `web_settlement_budget` (both ignored; run
with `--ignored --nocapture`).

### The densest town pose

At today's stop (the youngest), the 12 × 12 settlement tiles (48 km square) round ten of the
densest plains of HYDE's 2023 grid. "Within 2 km" counts the buildings round each market town,
the block tier's reach of the camera skimming it.

| Centre | Buildings | Market towns | Slowest tile | Densest market town | Within 2 km | Within 600 m |
|---|---|---|---|---|---|---|
| Ganges plain, Patna (25.6, 85.1) | 217,076 | 599 | 80 ms | 25.72242, 85.09301 | **5,080** | 408 |
| Kanto (35.9, 139.7) | 249,676 | 284 | 83 ms | 35.79566, 139.80649 | 4,736 | 493 |
| Nile delta (30.8, 31.0) | 278,451 | 422 | 95 ms | 30.81321, 31.22005 | 4,316 | 484 |
| Dhaka (23.7, 90.4) | 195,617 | 528 | 285 ms (the first) | 23.52481, 90.56550 | 4,219 | 447 |
| Henan (34.7, 113.6) | 178,200 | 65 | 80 ms | 34.89980, 113.68567 | 3,851 | 498 |
| Sichuan (30.7, 104.0) | 169,871 | 275 | 64 ms | 30.60014, 104.06983 | 3,669 | 329 |
| Kerala (10.0, 76.3) | 115,962 | 438 | 58 ms | 10.12974, 76.20277 | 3,509 | 362 |
| Central Java (−7.8, 110.4) | 112,653 | 79 | 35 ms | −7.94064, 110.26725 | 2,195 | 163 |
| Netherlands (52.1, 4.9) | 95,384 | 145 | 43 ms | 51.91632, 4.57873 | 2,082 | 233 |

The Ganges town near Patna is the town pose for the budgets: the low-flight bench's ninth region,
centred 3.95 km south of it as Mohenjo-daro town's is (`LOW_FLIGHT_REGIONS`). Mohenjo-daro town
(7,708 buildings in reach, most of them its own 7,200) stays as the densest documented city.

### The town pose on the M4 (#142, 9c77084)

`--low-flight-bench --region=25.68683,85.09301,0`, shown window, 2560 × 1440, MSAA 4, second run
(the first had a cold Metal cache). 39–41 settlement tiles in reach, 63,063–78,537 buildings.

| Flight median / p95 / worst | Stalls > 33 ms | Missed > 25 ms | GPU median / p95 | Render scale | Bounces |
|---|---|---|---|---|---|
| 16.66 / 26.29 / 46.68 ms (display-paced) | 66 | 328 (7.3%) | 2.69 / 4.14 ms | 1.00 throughout | 1 |

- **The GPU holds the budget with room to spare:** 2.7 ms median at the densest town worldwide,
  so the caps, the block tier and the far merge need no tuning, and the draw calls are not
  what costs (a Metal capture to count them was not taken).
- **The frame time fails on the CPU,** as every low-flight region did at Task 15: the plants'
  streaming on the main thread (p95 12.97 ms, worst 39.29 ms; one frame wrote 467 pool slots in
  20.11 ms) lines up with the stalls. That is the plants' streaming, not the settlements', and
  is left to the end-of-M5 playtest with the other regions' R14 failures.

### The web's placement (`WEB_SETTLEMENT_BUDGET_MS` = 1 ms)

**Before:** the web placed the nearest tile whole on the main thread, whatever the budget: a tile
of these plains took 15–40 ms (median), up to 95 ms, and the session's first 240 ms, all in one
frame. Where the time went in a 58 ms tile: the lattice scan 10 ms, the layouts 1.6 ms, fitting
them to the water 23.5 ms, carrying them into the region 3 ms, seating the buildings on the ground
20 ms.

**After (R36):** tiles are placed a step at a time (`TileJob`), and the tables the first tile
paid for are worked out at startup (200 ms). Natively the tiles stay on the async pool, the same
code run to the end. Replaying the web's loop over the 6 × 6 tiles round each pose (a step the
cloud's shared CPU interrupted timed again on copies, keeping the least), two runs:

| Pose | Buildings | Frames | Frame p95 | Worst frame | Longest step |
|---|---|---|---|---|---|
| Ganges town near Patna, today | 72,100 | 1,379 / 1,294 | 0.892 / 0.900 ms | 0.994 / 0.984 ms | 0.363 / 0.259 ms |
| Mohenjo-daro, 2260 BCE | 7,708 | 200 / 202 | 0.942 / 0.930 ms | 0.953 / 0.945 ms | 2.577 / 2.476 ms (its city's plan) |

- Every frame stays within 1 ms but the one that lays out Mohenjo-daro's plan (7,200 buildings),
  2.6 ms once per region entry (R36).
- A dense tile of today takes about 36 frames on the web (0.6 s at 60 fps), so the 12 km of tiles
  round the fly fill over about 20 s at the Ganges pose. The nearest tiles come first.
- The cloud's CPU is not the M4's, nor a browser's: wasm runs slower than native, the M4 faster
  than the cloud, so these are a guide. The owner's Chrome bench (`manual-checks.md`) is the real
  figure.

## Task 21: the harbour and open-sea poses

Measured on 2026-12-05 on the M4, report-only (ruling R47).

### How they were run

- **Build.** `release` at `e260de6` (this branch's first commit, on `fd92385`), copied out of
  `target/`; the bench header's `build:` line names it.
- **Machine.** Apple M4 (Metal), macOS 27.2.1, the 3840 × 2160 monitor; every run rendered
  2560 × 1440 with MSAA 4. No `cargo` or `rustc` ran; ChatGPT's Codex helpers used about 17% of
  a core throughout.
- **Launch.** As Task 15: a scratch `.app` with `open -n -W`, so the window opened in front, a
  fresh `TIMEFLY_LOG_DIR` per run, `TIMEFLY_LOG=warn,timefly=info,timefly::hop_memory=trace`,
  `--keep-going --target-fps 60 --window 2560x1440`, under `caffeinate -dimsu`. The screen stayed
  unlocked (`CGSSessionScreenIsLocked` absent before and after every run).
- **Poses.** `--region-bench --region=29.95,-90.07,100` (New Orleans harbour, 1926),
  `--region-bench --region=51.0,1.4,0` (Strait of Dover, today),
  `--low-flight-bench --region=29.91442,-90.07,100` and `--low-flight-bench --region=51.0,1.4,0`.
  Each ran twice in turn; the tables are the second runs. The first runs read the same within
  noise, except for a cold-cache 712 ms worst frame in New Orleans' first region-bench run.
- **Pacing.** Every run was display-paced (`AutoNoVsync` requested, 60 Hz, flight medians 16.67
  ms), unlike Task 15's uncapped shown-window runs, so the pass rule is the missed-frame one.
  GPU medians of 13–15 ms show that the main pass drew.

### The region bench

| Pose | Generation | Load (worst frame) | Flight median / p95 / worst | Stalls | Missed > 25 ms | GPU median / p95 | Memory before → peak | Result |
|---|---|---|---|---|---|---|---|---|
| New Orleans, 1926 | 1017 ms (+1584 ms continental pass wait) | 5.63 s (106.11 ms) | 16.67 / 17.15 / 65.65 ms | 6 | 144 (3.26%) | 14.86 / 17.85 ms | 1204.8 → 1679.0 MiB | FAIL |
| Dover, today | 583 ms (+383 ms) | 4.00 s (545.46 ms) | 16.67 / 16.93 / 68.88 ms | 3 | 6 (0.13%) | 14.39 / 15.80 ms | 1208.0 → 1597.2 MiB | PASS |

Segments (frames, median, worst in ms):

| Pose | Low pass | Climb | Coast run | Apron sweep | High pass |
|---|---|---|---|---|---|
| New Orleans | 843, 16.67, 65.65 | 899, 16.66, 33.62 | 877, 16.68, 46.75 | 896, 16.67, 32.91 | 901, 16.66, 19.09 |
| Dover | 894, 16.67, 68.88 | 900, 16.67, 18.81 | 900, 16.67, 19.29 | 900, 16.67, 17.57 | 900, 16.67, 33.02 |

### The low-flight bench

| Pose | Generation | Load (worst frame) | Flight median / p95 / worst | Stalls | Missed > 25 ms | GPU median / p95 | Render scale | Memory before → peak | Bounces | Result |
|---|---|---|---|---|---|---|---|---|---|---|
| New Orleans, 1926 | 1016 ms (+1601 ms) | 5.64 s (100.37 ms) | **17.46 / 33.58** / 41.87 ms | 709 | **1443 (47.03%)** | 13.32 / 20.84 ms | 0.55–1.00, median 0.65, 8 switches | 1210.8 → 1869.3 MiB | 1 | FAIL |
| Dover, today | 584 ms (+383 ms) | 4.00 s (545.81 ms) | 16.67 / 16.93 / 65.29 ms | 4 | 5 (0.11%) | 14.31 / 14.94 ms | 1.00 | 1205.4 → 1593.6 MiB | 0 | PASS |

Segments (frames, median, worst in ms):

| Pose | Descend | Skim | Weave | Treetop | Climb |
|---|---|---|---|---|---|
| New Orleans | 687, 16.87, 35.25 | 595, **32.31**, 33.85 | 480, **33.30**, 35.73 | 747, 16.77, 41.87 | 559, **33.14**, 37.44 |
| Dover | 896, 16.67, 43.22 | 900, 16.68, 18.60 | 900, 16.67, 17.29 | 900, 16.66, 17.20 | 898, 16.67, 65.29 |

### The boats

From each run's session log. The route lines cover the era's whole table; the drawn-water lines
are the region's; harbours are summed over the distinct settlement tiles the run loaded, each
counted once.

| Pose | Era's routes | Drawn in the region | Harbours: tiles, with boats, boats |
|---|---|---|---|
| New Orleans, region bench | 55 (Amazon canoe refused: no river) | Mississippi steamboat: 8 stretches, 417.2 km, 14 boats (the longest 283.9 km, 7 boats) | 201, 42, 192 |
| New Orleans, low flight | 55 | Mississippi steamboat: 7 stretches, 457.0 km, 14 boats (the longest 364.8 km, 8 boats) | 47, 20, 120 |
| Dover, region bench | 53 (none refused) | Mediterranean container 355.2 km, 4; Hanse west cargo 355.1 km, 2; Dover–Calais ferry 29.7 km, 4; Thames motor barge 2 stretches, 46.0 km, 4 | 674, 19, 135 |
| Dover, low flight | 53 | the same | 10, 6, 50 |

- **Every stretch the hull fits is drawn.** Before this branch (`3e5777a`, `region_tour` at the
  same centres) the Thames barge drew 11.1 km with 1 boat at Dover and the Mississippi steamboat
  one 364.2 km stretch with 8 boats at New Orleans; now the barge draws 36.7 + 9.3 km with 4
  boats, and the steamboat 8 stretches (283.9 km with 7 boats and seven short reaches of 1 each).
- **The New Orleans skim is held by the GPU.** The skim, weave and climb ran at every other
  vsync (medians 32–33 ms) while the render-scale ladder dropped to 0.55; even at a median scale
  of 0.65 the GPU's p95 was 20.84 ms. The main thread was not the limit (plant streaming p95 3.03
  ms, worst 6.27 ms). The first run read the same (median 18.58, p95 33.59 ms; GPU 13.32 / 20.81
  ms). What draws there (the delta's water, its plants, the boats) was not split out.
- **The New Orleans region bench misses 3.26% of frames** against the 1% rule, with a GPU p95 of
  17.85 ms. Dover passes both benches.
- **Dover's load has a 545 ms frame** (R11 is gated only in Chrome) and New Orleans' a 1.6 s
  continental-pass wait for 1926 (1566 ms wall, reported against 1000 ms).

## Task 22: final benches

Measured on 2026-12-09 (UTC) on the M4: the region bench, the low-flight bench and the journey
bench, every region, one run each.

**These runs rendered 1920 × 958, not 2560 × 1440.** The monitor was off, so the Mac had only a
virtual display with one mode (1920 × 1080 at 1×), and the window was clamped to it. That is half
the pixels of Tasks 15, 18 and 21 and of the budgets (`manual-checks.md`: 16.67 ms p95 at
2560 × 1440). A PASS below is a pass at 1920 × 958 only; a FAIL at half the pixels is not expected
to pass at the full size. The 2560 × 1440 runs are still to do, with the monitor on.

| Check | Result at 1920 × 958 | What failed |
|---|---|---|
| Metal start-up | PASS | nothing: the first launch came up on `Apple M4 (Metal)`, with no error or panic in any run's log |
| Region bench | **FAIL** in 1 of 8 gated regions | Indus tributaries (p95 17.35 ms) |
| Low-flight bench | **FAIL** in 6 of 11 gated regions | Boreal Finland, Sonoran, Alps scree, the village near Mohenjo-daro, the Ganges town, Fuji crater |
| Journey bench | **FAIL** on two memory gates | hop memory (+349.2 MiB against +64) and memory cycles (+18.1% against +10%) |

### How they were run

- **Build.** `release` at `64bb871` (main after #292), copied out of `target/`; every block's
  `build:` line names it. Built with `--config 'profile.release.package.timefly.codegen-units=15'`
  (the default is 16). Main has since gained #293 and #294, which this build lacks.
- **Machine.** Apple M4 (Metal), macOS 27.2.1 (26B131), 16 GiB; MSAA 4;
  `render resolution: 1920x958` in every block. No `cargo` or `rustc` ran during any run (sampled
  every 20 s). After the three runs 59% of memory was free, with 1.9 GB of swap in use.
- **Launch.** As Task 21: a scratch `.app` with `open -n -W`, a fresh `TIMEFLY_LOG_DIR` per run,
  `TIMEFLY_LOG=warn,timefly=info,timefly::hop_memory=trace`,
  `--keep-going --target-fps 60 --window 2560x1440`, under `caffeinate -dimsu`. The screen stayed
  unlocked (`CGSSessionScreenIsLocked` absent before and after every run).
- **Runs.** `--region-bench` (19 min 49 s), `--low-flight-bench` (19 min 24 s) and
  `--journey-bench` (7 min 31 s), in that order; none hung or crashed. The tables are these runs.
  The region bench was this binary's first launch, so it ran on a cold Metal cache. Two repeats
  followed, to see whether the two new failures repeat: the journey bench once more, and
  `--region-bench --region=32.5,74.5,0` (Indus tributaries alone).
- **Pacing.** Uncapped (`AutoNoVsync` requested; flight medians 8–16 ms), as Task 15 and unlike
  Task 21, so the pass rule is p95 ≤ 16.67 ms. GPU medians of 8–16 ms show that the main pass
  drew. Two low-flight regions, the Amazon and the Sonoran, had medians within 5% of 16.67 ms, so
  the bench called them display-paced and judged them by the missed-frame rule. Nothing about the
  window had changed, so they are more likely slow uncapped flights than paced ones.

### The region bench

**FAIL on one gate.** Seven of the eight gated regions pass R14; **Indus tributaries** fails.

| Pose | Generation | Load (worst frame) | Flight median / p95 / worst | Stalls | Missed > 25 ms | GPU median / p95 | Memory before → peak | Result |
|---|---|---|---|---|---|---|---|---|
| Pangaea interior | 428 ms (+545 ms continental pass wait) | 4.00 s (88.00 ms) | 11.93 / 14.87 / 694.32 ms | 1 | 20 (0.29%) | 11.95 / 14.51 ms | 1584.3 → 1771.5 MiB | PASS, reported only |
| Red Sea | 873 ms | 3.89 s (187.75 ms) | 9.40 / 14.26 / 1375.01 ms | 5 | 18 (0.23%) | 9.45 / 13.76 ms | 1558.7 → 1844.1 MiB | PASS, reported only |
| Himalayas | 1383 ms | 4.39 s (32.46 ms) | 11.73 / 13.95 / 31.91 ms | 0 | 21 (0.32%) | 11.68 / 13.69 ms | 1442.1 → 1967.9 MiB | PASS |
| Indus tributaries | 1258 ms | 4.27 s (35.32 ms) | 12.26 / **17.35** / 486.62 ms | **173** | 195 (3.51%) | 12.15 / 15.18 ms | 1322.3 → 2085.7 MiB | **FAIL** |
| Sundaland | 1126 ms (+2111 ms) | 6.25 s (25.90 ms) | 9.86 / 12.23 / 27.56 ms | 0 | 17 (0.21%) | 10.01 / 11.92 ms | 1614.7 → 2067.8 MiB | PASS |
| Japan | 468 ms (+1982 ms) | 5.47 s (43.99 ms) | 10.38 / 14.01 / 36.18 ms | 1 | 12 (0.16%) | 10.43 / 12.39 ms | 1519.0 → 1971.2 MiB | PASS |
| Beringia | 1162 ms | 4.17 s (25.25 ms) | 10.88 / 12.91 / 27.78 ms | 0 | 11 (0.15%) | 10.81 / 12.43 ms | 1750.7 → 2040.1 MiB | PASS |
| Rockies ice margin | 770 ms | 3.79 s (24.15 ms) | 10.16 / 11.68 / 27.40 ms | 0 | 10 (0.13%) | 10.23 / 11.44 ms | 1746.9 → 2024.8 MiB | PASS |
| Panama | 1153 ms (+443 ms) | 4.62 s (24.87 ms) | 8.83 / 12.53 / 48.30 ms | 2 | 7 (0.08%) | 8.81 / 12.24 ms | 1608.4 → 2006.1 MiB | PASS |
| Indus at Mohenjo-daro, Mature Harappan | 1056 ms (+2156 ms) | 6.23 s (57.71 ms) | 12.83 / 16.33 / 646.64 ms | 4 | 46 (0.73%) | 12.83 / 16.07 ms | 1763.3 → 2183.6 MiB | PASS |
| Harappa on the Ravi, Mature Harappan | 1203 ms | 4.21 s (30.34 ms) | 11.89 / 18.62 / 34.14 ms | 1 | 30 (0.45%) | 12.05 / 17.79 ms | 1968.9 → 2233.1 MiB | FAIL, reported only |
| New Orleans harbour, 1929 | 1339 ms (+2388 ms) | 6.73 s (70.16 ms) | 11.04 / 16.72 / 31.82 ms | 0 | 16 (0.23%) | 11.07 / 16.52 ms | 1784.3 → 2206.5 MiB | FAIL, reported only (R47) |
| Strait of Dover | 950 ms (+2322 ms) | 6.28 s (709.60 ms) | 10.63 / 16.47 / 59.50 ms | 2 | 13 (0.18%) | 10.74 / 15.88 ms | 1986.7 → 2721.1 MiB | PASS, reported only |

Segments (frames, median, worst in ms):

| Pose | Low pass | Climb | Coast run | Apron sweep | High pass |
|---|---|---|---|---|---|
| Pangaea interior | 1005, 14.47, 694.32 | 1210, 12.20, 30.57 | 1097, 13.98, 30.82 | 1223, 12.01, 30.53 | 2456, 5.46, 24.37 |
| Red Sea | 1368, 9.98, 1375.01 | 1672, 8.88, 25.65 | 1404, 10.74, 28.40 | 1095, 11.21, 537.53 | 2255, 5.91, 27.17 |
| Himalayas | 1187, 12.35, 31.91 | 1225, 12.23, 28.99 | 1146, 13.10, 28.82 | 1312, 11.21, 30.14 | 1779, 8.24, 26.83 |
| Indus tributaries | **338**, 16.91, 486.62 | 1091, 13.00, 114.52 | 1054, 14.49, 29.73 | 1201, 12.13, 29.71 | 1873, 7.45, 27.00 |
| Sundaland | 1285, 11.72, 27.55 | 1434, 10.36, 27.24 | 1371, 11.04, 27.56 | 1639, 8.91, 23.77 | 2251, 6.37, 25.80 |
| Japan | 1241, 12.18, 28.78 | 1412, 10.61, 28.64 | 1301, 11.98, 36.18 | 1423, 10.43, 25.34 | 2224, 6.37, 24.33 |
| Beringia | 1273, 11.92, 26.05 | 1368, 10.92, 27.69 | 1267, 12.16, 26.22 | 1381, 10.72, 25.75 | 2010, 6.97, 27.78 |
| Rockies ice margin | 1405, 10.63, 26.75 | 1432, 10.45, 27.40 | 1358, 11.00, 26.92 | 1568, 9.38, 24.73 | 2060, 7.06, 24.58 |
| Panama | 1431, 10.54, 23.94 | 1652, 8.98, 25.58 | 1373, 11.60, 48.30 | 1527, 9.22, 24.67 | 2528, 5.63, 23.63 |
| Mohenjo-daro | 1087, 12.67, 646.64 | 1155, 13.04, 28.40 | 983, 15.76, 33.34 | 1076, 13.59, 28.89 | 2037, 6.61, 25.63 |
| Harappa | 878, 16.40, 34.14 | 1085, 13.07, 28.53 | 1160, 13.04, 27.30 | 1302, 11.38, 31.31 | 2211, 6.21, 24.77 |
| New Orleans | 945, 16.36, 31.82 | 1293, 11.14, 26.15 | 1069, 14.98, 31.36 | 1326, 11.32, 29.73 | 2203, 6.55, 23.41 |
| Dover | 1362, 11.16, 24.65 | 1408, 10.54, 28.27 | 1077, 14.83, 59.50 | 1235, 11.95, 28.65 | 2124, 6.60, 24.20 |

- **Indus tributaries stalls through its low pass, and that repeats.** Its low pass drew 338
  frames where the other regions drew 878–1431, with 173 stalls in the flight. The plants' tiles
  first settled 16.10 s into the path (2.4–3.8 s elsewhere), one plant placement took 64.5 ms on
  the main thread, and the settlements' block tier sat at its cap (20,106 blocks against 20,000).
  The GPU's p95 was 15.18 ms, so the tail is the CPU's. Run alone afterwards it read p95
  **15.33 ms, a PASS**, with the same stalls: 183 of them, 185 missed frames (3.25%), 348 frames
  in the low pass, the first tiles settled at 16.08 s and a 64.1 ms placement. So the p95 falls
  either side of the gate and the stalls are steady. The region passed at Task 15. What stalls was
  not split out.
- **Mohenjo-daro passes** at p95 16.33 ms (GPU 12.83 / 16.07 ms). At Task 15 it failed at 16.74 ms
  (GPU 14.19 / 16.56 ms) with twice the pixels, so 0.34 ms of room here does not show that it
  passes at 2560 × 1440.
- **Reported only.** Harappa's p95 is 18.62 ms (20.47 ms alone at Task 15). New Orleans' is
  16.72 ms, 0.05 ms over, with 0.23% of frames missed; at Task 21 it missed 3.26% at 2560 × 1440
  (R47). Dover passes at 16.47 ms, as it did at Task 21.
- **Single long frames** in the low passes of Pangaea (694 ms), the Red Sea (1375 ms, which the
  bench counts as a host stall, and 538 ms in its apron sweep) and Mohenjo-daro (647 ms); Dover's
  load has a 710 ms frame (545 ms at Task 21). This was the binary's first launch. Not chased.
- **Every other gate passes.** GPU medians 8.8–12.8 ms, little under Task 15's 9.9–14.2 ms at
  twice the pixels. First-region worst frame 88.00 ms (27.45 ms at Task 15); warm generation
  median 1348 ms, the slowest 1360 ms (1338 ms); first entries 428–1383 ms; the globe pan from
  Beringia 2.47 / 2.87 ms. Memory cycles +1.3% (2381.7 MiB on the globe after the first, 2413.0
  the highest; +0.4% at about 1800 MiB at Task 15).
- **Continental passes** took 397–2385 ms wall (4.3 ka: 2153 ms, against 1922 ms at Task 15;
  the target is 1000 ms, reported). The session's first, for today, took 8415 ms wall for 1504 ms
  of CPU while the app was starting.

### The low-flight bench

**FAIL in 6 of the 11 gated regions** on R14, and the Amazon passes only by the paced rule.

| Pose | Generation | Load (worst frame) | Flight median / p95 / worst | Stalls | Missed > 25 ms | GPU median / p95 | Render scale | Memory before → peak | Bounces / lowest | Result |
|---|---|---|---|---|---|---|---|---|---|---|
| Boreal Finland | 949 ms (+1034 ms) | 5.00 s (60.61 ms) | 13.99 / 17.34 / 634.07 ms | 6 | 16 (0.31%) | 10.82 / 17.05 ms | 0.90–1.00, median 1.00, 2 switches | 1269.2 → 2251.3 MiB | 9 / 1.97 m | **FAIL** |
| Amazon | 1414 ms | 4.42 s (25.91 ms) | 16.20 / 18.51 / 191.46 ms | 3 | 12 (0.26%) | 13.17 / 17.05 ms | 0.90–1.00, median 0.95, 4 switches | 1962.4 → 2583.4 MiB | 43 / 1.94 m | PASS (paced rule) |
| Sonoran | 900 ms | 3.93 s (30.21 ms) | 15.83 / 19.30 / 51.42 ms | 4 | 108 (2.27%) | 15.39 / 16.99 ms | 0.70–1.00, median 0.70, 2 switches | 1898.1 → 2294.3 MiB | 0 / 2.00 m | **FAIL** (paced rule) |
| Alps scree | 1210 ms | 4.22 s (65.16 ms) | 15.26 / 17.65 / 35.78 ms | 2 | 23 (0.47%) | 15.09 / 17.15 ms | 0.85–1.00, median 0.90, 6 switches | 1977.6 → 2433.7 MiB | 0 / 2.00 m | **FAIL** |
| Carboniferous swamp | 741 ms (+644 ms) | 4.41 s (26.43 ms) | 11.93 / 15.92 / 30.48 ms | 0 | 12 (0.20%) | 10.73 / 15.84 ms | 1.00 | 2247.9 → 2527.4 MiB | 6 / 1.98 m | PASS |
| Ice-age Europe | 769 ms (+2167 ms) | 5.95 s (29.17 ms) | 14.70 / 15.79 / 59.96 ms | 2 | 31 (0.60%) | 14.71 / 15.47 ms | 1.00 | 2303.0 → 2434.1 MiB | 0 / 2.00 m | PASS |
| Village near Mohenjo-daro | 1046 ms (+2094 ms) | 6.15 s (51.84 ms) | 15.56 / 17.32 / 62.52 ms | 3 | 27 (0.53%) | 15.61 / 16.81 ms | 0.95–1.00, median 1.00, 2 switches | 1985.3 → 2492.3 MiB | 0 / 2.00 m | **FAIL** |
| Mohenjo-daro town | 1049 ms | 4.07 s (50.54 ms) | 8.46 / 15.89 / 31.18 ms | 0 | 14 (0.18%) | 8.45 / 15.59 ms | 1.00 | 2156.1 → 2416.7 MiB | 0 / 3.10 m | PASS |
| Ganges town near Patna | 1383 ms (+2120 ms) | 6.51 s (104.97 ms) | 13.78 / **36.79** / 178.09 ms | **276** | **470 (11.11%)** | 13.36 / 18.28 ms | **0.55**–1.00, median **0.70**, 16 switches | 1875.0 → 2768.7 MiB | 0 / 2.00 m | **FAIL** |
| New Orleans harbour, 1929 | 1296 ms (+2342 ms) | 6.66 s (64.25 ms) | 12.42 / 18.16 / 36.70 ms | 2 | 15 (0.26%) | 12.39 / 17.47 ms | 0.80–1.00, median 1.00, 7 switches | 2511.2 → 2679.8 MiB | 3 / 2.00 m | FAIL, reported only (R47) |
| Strait of Dover | 923 ms | 3.94 s (676.53 ms) | 14.36 / 16.24 / 30.95 ms | 0 | 20 (0.38%) | 14.35 / 15.56 ms | 1.00 | 1949.6 → 2713.6 MiB | 0 / 2.00 m | PASS, reported only |
| Fuji crater | 1200 ms | 4.22 s (183.41 ms) | 15.35 / 18.01 / 33.18 ms | 0 | 45 (0.91%) | 15.13 / 17.05 ms | 0.85–1.00, median 0.85, 6 switches | 2450.1 → 2820.1 MiB | 0 / 2.00 m | **FAIL** |
| Crater Lake | 1041 ms | 4.06 s (27.20 ms) | 12.02 / 16.46 / 34.13 ms | 1 | 9 (0.15%) | 9.70 / 16.09 ms | 0.95–1.00, median 1.00, 1 switch | 2296.4 → 2731.2 MiB | 10 / 1.99 m | PASS |

Segments (frames, median, worst in ms):

| Pose | Descend | Skim | Weave | Treetop | Climb |
|---|---|---|---|---|---|
| Boreal Finland | 938, 14.65, 634.07 | 1111, 13.36, 20.97 | 1056, 13.99, 33.55 | 1072, 13.81, 25.44 | 970, 15.36, 40.97 |
| Amazon | 868, 16.82, 191.46 | 905, 16.20, 20.41 | 932, 16.04, 19.77 | 980, 15.54, 32.24 | 917, 16.44, 33.83 |
| Sonoran | 861, 16.66, 51.42 | 1085, 13.80, 28.86 | 972, 15.41, 29.26 | 917, 16.32, 30.95 | 918, 16.37, 33.75 |
| Alps scree | 930, 15.98, 35.78 | 977, 15.37, 31.94 | 975, 15.34, 33.95 | 1073, 13.93, 26.81 | 974, 15.78, 29.85 |
| Carboniferous swamp | 1101, 12.84, 30.48 | 1318, 11.29, 13.50 | 1268, 11.74, 24.31 | 1222, 12.13, 24.15 | 1038, 15.18, 30.17 |
| Ice-age Europe | 1005, 15.11, 59.96 | 1112, 13.44, 48.24 | 1030, 14.51, 28.69 | 1018, 14.72, 30.67 | 990, 15.16, 29.51 |
| Village near Mohenjo-daro | 958, 15.95, 33.74 | 1199, 12.40, 27.09 | 1105, 13.70, 62.52 | 929, 15.93, 33.35 | 936, 16.03, 29.37 |
| Mohenjo-daro town | 1434, 8.98, 27.92 | 1865, 7.76, 30.25 | 1862, 7.87, 28.27 | 1560, 8.72, 26.86 | 977, 15.33, 31.18 |
| Ganges town near Patna | 532, 14.64, 178.09 | 1147, 12.98, 121.87 | 975, 13.43, 102.47 | 854, 15.21, 107.36 | 721, 17.64, 72.23 |
| New Orleans | 1120, 12.34, 33.47 | 1200, 12.49, 25.62 | 1115, 14.21, 29.12 | 1317, 10.94, 28.52 | 999, 16.01, 36.70 |
| Dover | 1044, 14.30, 28.67 | 1133, 13.13, 24.38 | 1074, 13.95, 26.51 | 1001, 14.96, 27.99 | 997, 15.00, 30.95 |
| Fuji crater | 964, 15.44, 31.71 | 1019, 15.08, 29.45 | 1075, 14.01, 27.93 | 925, 16.08, 30.98 | 982, 15.50, 33.18 |
| Crater Lake | 1220, 12.14, 27.02 | 1320, 11.20, 20.01 | 1268, 11.70, 15.69 | 1165, 12.92, 21.97 | 985, 15.46, 34.13 |

- **Against Task 15** (`0950257`, 2560 × 1440), where all eight regions failed: at half the pixels
  the Carboniferous swamp, Ice-age Europe and Mohenjo-daro town pass (p95 15.92, 15.79 and
  15.89 ms, from 17.21, 17.66 and 16.90 ms); Boreal Finland, the Sonoran, the Alps scree and the
  village still fail (17.34, 19.30, 17.65 and 17.32 ms, from 20.62, 21.84, 21.59 and 18.83 ms).
- **The Amazon's PASS is the rule's, not the frame times'.** Its median of 16.20 ms put it under
  the display-paced rule (0.26% of frames missed). Its p95 of 18.51 ms (23.75 ms at Task 15) fails
  the p95 rule the other regions were judged by, which would make 7 of 11.
- **The town pose fails both of its budgets.** The Ganges town's p95 is 36.79 ms with 276 stalls
  and 11.11% of frames missed, and its render scale fell to 0.55 (median 0.70) against 0.85. The
  main thread stalls as it did at Task 18, and by more: the plants' streaming has a p95 of
  23.39 ms and a worst of 65.82 ms (12.97 and 39.29 ms then), the rock's a p95 of 7.57 ms. The GPU
  is short too: median 13.36 ms, p95 18.28 ms, at a median scale of 0.70 and half the pixels.
  Task 18 read 2.69 / 4.14 ms at 2560 × 1440 and took the GPU to have room to spare. The two do
  not fit. A frame median at 16.7 ms with a GPU median of 2–3 ms is what Task 15's runs read
  once the screen had locked and nothing drew, so that run may not have measured the GPU; or
  the scene has grown since #142. Which was not checked. Mohenjo-daro town passes, at scale
  1.00.
- **The two volcano poses** (new, both gated): Fuji crater fails at p95 18.01 ms, held by the GPU
  (15.13 / 17.05 ms with the scale down to 0.85). Crater Lake passes at 16.46 ms, 0.21 ms under.
- **The render scale fell below 1.00 in 9 of the 13 regions** at half the pixels. Where the GPU's
  median is within a millisecond of the flight's (the Sonoran, the Alps scree, the village, Fuji
  crater) the GPU sets the frame time.
- **Reported only (R47).** New Orleans fails at p95 18.16 ms with 0.26% of frames missed and a
  median scale of 1.00; at Task 21 it missed 47.03% at 2560 × 1440 with a median scale of 0.65.
  Dover passes at 16.24 ms.
- **Every other gate passes.** Warm generation median 874 ms (869 ms at Task 15); memory cycles
  +0.5%; first-region worst frame 60.61 ms. Boreal Finland's descent has a 634 ms frame and
  Dover's load a 677 ms one.
- **Colliders** were not read: the summary prints the bounces, not the obstacle count that
  `manual-checks.md` asks for (the list is cut at `MAX_OBSTACLES`, 512, in code).

### The journey bench

**FAIL on two memory gates in the run; every frame-time, hold and swap gate passes.** The repeat
failed on hop memory alone.

| Run | Flight p95, pooled (Indus) | Indus step holds | Swap worst frame | Hop memory, worst | Hops over +64 | Memory cycles | Result |
|---|---|---|---|---|---|---|---|
| 1 | 12.99 ms (13.60) | 2044–2086 ms | 49.55 ms | **+349.2 MiB** (Mt Fuji hop 1) | 9 of 12 | **+18.1%** (Andes 1527.4 → 1803.2 MiB) | FAIL |
| 2 (the repeat) | 12.95 ms (13.52) | 2067–2189 ms | 54.18 ms | **+262.8 MiB** (Mt Fuji hop 1) | 9 of 12 | −9.5% (Andes 1575.3 → 1425.8 MiB) | FAIL |

- **Hop memory fails in both runs, by more than before:** +104.5 MiB at Task 15, +63.0 and
  +135.3 MiB after #121. Mt Fuji's first hop is the worst in every failing run. The other hops
  over the gate read +68 to +98 MiB in run 1 and +85 to +122 MiB in the repeat.
- **Memory cycles fail in one run of two** (+18.1%, then −9.5%), after −6.9% and −6.4%
  following #121 and +50.8% before it. As "What held the journey's memory" says, the footprint
  counts malloc's cached freed blocks while memory is free. Here 59% of it was free and the
  window drew; the #121 runs had the Mac under pressure and the screen locked. The gate does
  not read the same from run to run on this Mac.
- **Frame time.** Every route is under 16.67 ms (p95 11.87–13.60 ms; 14.00 ms pooled at Task 15
  with twice the pixels). Route medians are 2.8–10.1 ms.
- **Holds.** Dives 548–1154 ms, hops 30–192 ms, climbs 25–35 ms; the Indus route's six date
  steps 2044–2086 ms each (2.16–2.22 s at Task 15) against 3 s (R13). The route checks pass.
- **Continental passes** took 590–2103 ms wall, the Indus date steps about 1.69 s each (reported
  against 1000 ms).

### The journey bench before and after #311 (screen locked)

On 2026-12-09, between 14:16 and 14:32 UTC, the journey bench ran once on `64bb871` (this
section's binary) and then once on `0a68ac77`. `0a68ac77` is the head of #311, which was
squashed into main as `3ec8fd91`. The pair was run to check whether #311 caused a 139.6 ms swap
frame. That frame came at the first Andes dive in a run of #311's branch earlier that morning.

- **Launch.** As above, back to back. No `cargo`, `rustc`, screen capture or `xctrace` ran
  during either run (checked every 20 s).
- **Locked screen.** The screen stayed locked for both runs (`CGSSessionScreenIsLocked=Yes`
  before, during and after). The bench therefore called both runs display-paced (flight
  medians 16.63 and 16.65 ms), and the GPU worked only 1.8–3.1 ms a frame. Compare these
  frame times with each other only, not with the uncapped runs above.
- **Resolution.** Both runs rendered 2560 × 1440.
- **Memory.** Before the runs, 3.4 GB of swap was in use and the compressor held 2.1 GB.

| Build | Flight median / p95 / worst | Swap worst frame (first Andes dive) | Hop memory, worst | Hops over +64 | Memory cycles | Result |
|---|---|---|---|---|---|---|
| `64bb871` | 16.63 / 18.26 / 54.21 ms | 45.27 ms, Indus dive (42.27 ms) | **+278.0 MiB** (Mt Fuji hop 1) | 5 of 12 | +3.0% | FAIL |
| `0a68ac77` (#311) | 16.65 / 18.19 / 78.68 ms | 79.83 ms, Indus dive (45.48 ms) | +51.6 MiB (Andes hop 2) | 0 of 12 | +1.2% | PASS |

- **The 139.6 ms Andes frame did not repeat.** The Andes dive took 42.27 ms before #311 and
  45.48 ms with it.
- **The same kind of frame came at #311's Indus dive instead.** It took 84 ms, on the frame
  after the swap:
  - That is the frame that first draws the region's field textures (20 → 29 of them, 79 →
    131 MB).
  - Nothing was logged during the stall, and GPU memory rose 105 MiB, then 147 MiB, over two
    frames.
  - Which dive it falls on, and how long it lasts, changes from run to run. The morning run had
    128 MiB compressed at its Andes dive; these runs had none at theirs.
  - Every swap stays under the 100 ms gate.
- **#311 brings hop memory under its gate in this run.** Mt Fuji's first hop measured
  +49.8 MiB, against +278.0 MiB before #311. The globe after each climb was 50–80 MiB lower.
  There was one run of each build, both on a locked screen, so the 2560 × 1440 runs will show
  whether this holds.

### Still to do

- The three benches at 2560 × 1440, with the monitor on and the screen unlocked. On
  2026-12-09 the monitor was on, but the screen stayed locked with nobody at the Mac.
- What stalls Indus tributaries' low pass, the plants' streaming at the Ganges town, the GPU's
  cost at Fuji crater and in the dry regions, and the hop peak at Mt Fuji. None was looked into
  here.
- The frame that first draws a region's field textures after a dive. On 2026-12-09 it took:
  - 140 ms (Andes) and 89 ms (Indus) in the morning run of #311's branch;
  - 84 ms (Indus) in the #311 run above.

  The day's other four journey runs stayed under 55 ms.
