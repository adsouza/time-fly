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
