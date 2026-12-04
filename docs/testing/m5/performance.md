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
