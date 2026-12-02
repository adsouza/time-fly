# M4 Chrome WebGPU runs: the owner's steps

For the final pre-M5 build, start with the [three owner sessions](../pre-m5.md).

Milestone 4, Task 13, Step 6. The native runs are in [`performance.md`](performance.md) ("Task 13").
This page is for the owner's Chrome run. The in-app browser pane throttles
`requestAnimationFrame`, so it can't host a bench.

## The build

The coordinator builds the web package at handover and names the **handover commit** in the
handover message. Build it yourself the same way if you need to.

From the repository root, checked out at the handover commit, with the toolchain on the `PATH`
(`PATH="/opt/homebrew/opt/rustup/bin:$PATH"`):

```sh
git rev-parse --short HEAD          # must print the handover commit
# Stamp the commit explicitly: build.rs reads TIMEFLY_GIT_SHA first and reruns when it changes.
# (Its own git lookup goes stale in a worktree, and touching sources doesn't rerun it.)
TIMEFLY_GIT_SHA=$(git rev-parse --short HEAD) \
  cargo build --locked --profile web-release --target wasm32-unknown-unknown -p timefly
```

- `web-release` builds wasm32 with no features, so system spans are off (ruling R29).
- The wasm lands in `<target dir>/wasm32-unknown-unknown/web-release/timefly.wasm`. The target dir
  is `target/` at the repository root, or `$CARGO_TARGET_DIR` if that is set.

**The check that the build is the right one.** Every block and summary the bench prints starts
with a header whose `build:` line names the commit it was built from: the first item in its
brackets, `build: <version> (<sha>, …)`. **That SHA must equal the commit the controller names
when it hands over the rebuilt web build** (the branch tip after the plan's final review). No string in the binary tells one build of this branch from the next, so the SHA is
the check. If it differs, rebuild with the `TIMEFLY_GIT_SHA=…` prefix above; that prefix is
what sets the stamp.

## Before the run

1. Close other heavy apps and tabs. Plug the laptop in.
2. Optional: turn on "WebGPU Developer Features" (`chrome://flags/#enable-webgpu-developer-features`,
   then relaunch Chrome) for exact GPU timestamps. With it off, timestamps are rounded to 100 µs,
   which is fine for medians of several milliseconds. Note which you used.
3. Try the throttle keys in Chrome: `Space`, `Shift` + arrows and `Ctrl` / `Option` + arrows must
   not scroll or select the page.

## Serve it

`wasm-server-runner` serves the wasm, and the `./assets` folder of the directory it is started
in. Start it in `crates/timefly`, whose `assets/` holds `shaders`, `credits.txt` and `data`:

```sh
cd crates/timefly
wasm-server-runner ../../target/wasm32-unknown-unknown/web-release/timefly.wasm
# with CARGO_TARGET_DIR set: wasm-server-runner "$CARGO_TARGET_DIR/wasm32-unknown-unknown/web-release/timefly.wasm"
```

`assets/data` (the globe, tile and climate data) is only in the main checkout. In any other
checkout, a git worktree for example, link it in first:

```sh
ln -s <main checkout>/crates/timefly/assets/data crates/timefly/assets/data
```

It prints `http://127.0.0.1:1334`. Leave it running.

## The three runs

Run each in its own Incognito window, sized as you like, **in front and hands off** (don't switch
away: a hidden tab stalls `requestAnimationFrame`). No other tabs. `&keep-going` makes every gate
report instead of stopping at the first failure.

All three benches end on a banner at the top of the page with the result
(`... bench finished: PASS` or `FAIL`), as well as the summary block in the console.

| # | URL | Takes about | What it does |
|---|---|---|---|
| 1 | `http://127.0.0.1:1334/?low-flight-bench&keep-going` | 15 minutes | the low path (descend 300 → 2 m, skim 2 m, weave 5 m, treetop 20 m, climb) in Boreal Finland, the Amazon, the Sonoran desert, Alps scree, a Carboniferous swamp at 310 Ma and ice-age Europe at 21 ka, then 10 memory cycles over Boreal Finland |
| 2 | `http://127.0.0.1:1334/?region-bench&keep-going` | 15 minutes | the high bench, unchanged: nine regions, the Rockies' globe pan, 10 memory cycles over the Himalayas |
| 3 | `http://127.0.0.1:1334/?journey-bench&keep-going` | about 6 minutes | the dive, two hops and the climb, five journeys |

**The terrain's noise simplification.** The terrain fades its paint noise when the load (the
GPU frame time, or the frame time without GPU timestamps) stays over the frame budget for 1 s
(natively; on the web it is above 35.7 ms, i.e. below 28 fps, whatever the load source: the
owner's decision of 2026-11-30, the web's budget being 33.3 ms at its 30 fps target) and restores
it, once the render scale is back at 1.0, under three quarters of the budget (25 ms on the web)
for 5 s (M4 Task 13d; it was 42 / 56 fps before). The render scale drops only after the noise is
simplified, so on the web it waits for 28 fps too. Add `&noise=full` or `&noise=simple` to any URL above to pin
the state (full detail, or always simplified); without it the run adapts. Every block and summary
now says which: a `noise: adaptive` / `noise: full (pinned)` / `noise: simple (pinned)` header line
right after `dunes:`, and each region's block has a `noise simplification: on for <P>% of flight
frames, mean <M>, <N> switches` line (the journey bench has one for the whole run). The native
benches print the same lines (`--noise=full|simple`).

**The render scale (M4 Task 13d).** Over budget, after the noise is simplified, the region's 3D
scene draws at a lower resolution (down to 0.5 × the window's size, in steps of 0.05) and is
stretched to the window; the HUD stays sharp. Add `&render-scale=1` to any URL above to pin full
resolution (or `&render-scale=0.75`, any value from 0.25 to 1, to pin another); without it the
scale adapts in play and the low-flight bench, while the region and journey benches pin it at
1.0 (ruling F-2: their gates compare raw cost with M3's numbers). Every block says which: a `render scale: dynamic` / `render scale: pinned at 1.00`
header line after `noise:`, and each region's block has a `render scale over flight frames: min
<A>, median <B>, max <C>, <N> switches` line (the journey bench one for the whole run). On a
60 Hz display the 30 fps budget leaves the frame time room to read, so the scale comes back up
from the frame time alone where Chrome gives no GPU timestamps. On a frame time (paced by
`requestAnimationFrame`) a drop takes one step at a time: a frame just over 33.3 ms reads 50 ms,
which says nothing of how far over it is. A simplified frame at 33.3 ms is not room to restore
the noise (it needs frames under 25 ms, i.e. at the display's 16.7 ms); `noise simplification`
should read 0 or 1 switches per region on a steady stop, not a flip every ~20 s.

A banner at the top names the stop. Each run ends with `… bench finished: PASS` (or `FAIL`) in
the banner.

## What to paste back

After each run, open DevTools (⌥⌘I) → Console and paste the matching line. It copies that run's
whole log, every block included, to the clipboard:

```js
// run 1
copy(Object.keys(localStorage).filter(k => k.startsWith('timefly.log.')).map(k => localStorage.getItem(k)).filter(t => t.includes('low-flight bench summary')).pop())
// run 2
copy(Object.keys(localStorage).filter(k => k.startsWith('timefly.log.')).map(k => localStorage.getItem(k)).filter(t => t.includes('region bench summary')).pop())
// run 3
copy(Object.keys(localStorage).filter(k => k.startsWith('timefly.log.')).map(k => localStorage.getItem(k)).filter(t => t.includes('journey bench summary')).pop())
```

Paste each log into the chat (or save each to a file and give its path). Also report:

- the `noise:` header line of each block and each region's `noise simplification:` line (they are
  in the pasted log). An unpinned run (`noise: adaptive`) that reads more than 0% was partly
  simplified, so its frame times are not full-detail numbers; rerun it with `&noise=full` for those;
- likewise the `render scale:` header line and each region's `render scale over flight frames:`
  line: a dynamic run whose minimum is under 1.00 drew some frames at a lower resolution; rerun
  it with `&render-scale=1` for full-resolution numbers;
- any red errors in the console (WebGPU validation or pipeline errors);
- whether WebGPU Developer Features was on;
- the visual check below.

## The gates (pass or fail)

The web target is 30 fps. Every gate is read from the logs.

| Gate | Where in the log | Pass |
|---|---|---|
| R14 flight frame rate, each region (runs 1 and 2) | each block's `flight (75 s path): … -> PASS`, and the summary's `regions (R14 frame rate): …` | every gated region PASS (run 2: Pangaea's and the Red Sea's flights are reported only) |
| R11 first-region worst frame (runs 1 and 2) | `first-region worst frame (R11 gate <= 250 ms …)` | ≤ 250 ms |
| Warm generation (runs 1 and 2) | `warm generation (10 re-entries of …, target <= 8000 ms)` | ≤ 8,000 ms |
| First-entry generation, each region (runs 1 and 2) | `first entries (cold tiles, web gate <= 8000 ms each): … -> PASS` | every region ≤ 8,000 ms |
| Memory cycles (runs 1 and 2) | `memory cycles (wasm linear memory …)` | stops growing (≤ +10% of cycle 1) |
| Journey bench (run 3) | its summary | the M3 gates as before: flight PASS per route, hop memory (repeat visits don't grow), journey memory cycles, route checks; holds and swaps are reported |
| Each summary | `result: PASS` | PASS |

**Reconstruction line (Task 13b), run 3.** During the journey run, note whether the centred "Reconstructing the world as it was ..." line appears on the web's dive and hop holds, and roughly how long the holds feel. It shows after 1.5 s of a hold in the opaque cloud. Not gated; it tells the controller whether to move the 1.5 s delay.

**The web tier must be active** (run 1, every region block). The `plants` line must start:

```text
plants (web tier: ranges tree 700, shrub 150, ground 20, boulder 250 m; caps tree 6000, shrub 6000, ground 12000, boulder 3000): …
```

and its next lines should read `tile placement (time-boxed steps on the main thread)`. If a line
says `native tier`, the build is wrong: stop and tell me.

**Also look for** (reported, not gated):

- `msaa: 4 samples` in each block. The plants' foliage coverage is dithered over 4 samples. With
  1 sample (no MSAA), the fade and the leaf-card edges would coarsen into a hard screen-door
  pattern.
- `placement (main thread) median … ms, worst … ms` on the `plants` line. The web's time box is
  1.5 ms a frame (`WEB_PLANT_BUDGET_MS`). The worst may pass it by one placer step or one tile
  install; a worst above about 5 ms means the box isn't holding.
- `pool writes … most slots written in one frame N (that frame F ms)`: the cost of a dense tile
  arriving at once.
- `gpu frame time (<region>): …` for each region, against run 2's high regions. Natively,
  dense rainforest seen from 20–100 m was GPU-bound at 2560 × 1440: 25–28 ms, from tree foliage
  overdraw (`performance.md`, Task 13). Watch the Amazon block's `treetop` and `climb` segment
  lines and its GPU line, and say whether that stretch stutters.
- If the warm or first-entry generation fails in run 2, ruling R4-4's fallback is a cache of the
  climate biome. Say so and paste the `generation:` lines.

## Native runs with the window shown (ruling R13-2)

The native R14 frame-rate gates only say something about the GPU when the window is shown, so
that the main pass draws. Task 13's native runs were taken unattended, with the bench window behind
the session's window: every region read a GPU frame time of about 1.5 ms (no main pass), so their
frame-rate verdicts are CPU and pacing only. Please run these two while you are at the machine.

**Build** at the handover commit, from the repository root (about 4 minutes; `release` is what
the benches have always used):

```sh
git rev-parse --short HEAD          # must print the handover commit
# Stamp the commit explicitly (see the web build above).
TIMEFLY_GIT_SHA=$(git rev-parse --short HEAD) cargo build --locked --release -p timefly
```

The binary lands in `<target dir>/release/timefly` (the target dir is `target/` at the repository
root, or `$CARGO_TARGET_DIR`).

**Run** each from Terminal, from the repository root, with the 4K monitor attached if you can
(Task 2's numbers are at 2560 × 1440 on it). `BEVY_ASSET_ROOT=crates/timefly` makes the game read
`crates/timefly/assets/`. In a checkout without `assets/data`, link it in first, as in "Serve it"
above.

```sh
OUT="$(mktemp -d)"; echo "$OUT"   # the reports go here, outside the repository
TIMEFLY_LOG_DIR="$(mktemp -d)" BEVY_ASSET_ROOT=crates/timefly \
  target/release/timefly --low-flight-bench --keep-going --target-fps 60 --window 2560x1440 | tee "$OUT/low-flight.txt"
TIMEFLY_LOG_DIR="$(mktemp -d)" BEVY_ASSET_ROOT=crates/timefly \
  target/release/timefly --region-bench --keep-going --target-fps 60 --window 2560x1440 | tee "$OUT/region.txt"
```

(With `CARGO_TARGET_DIR` set, use `"$CARGO_TARGET_DIR/release/timefly"`.)

**Check the build first.** The first block's header has a `build:` line,
`build: <version> (<sha>, release, …)`. That SHA must equal the
commit the controller names with the rebuilt web build (the tip after the final review). If it doesn't, rebuild with the `TIMEFLY_GIT_SHA=…` prefix.

- **Click the window once when it opens, then leave it in front, uncovered, hands off,** until it
  exits by itself: about 10 minutes for the low-flight bench and 14 for the region bench. Don't
  switch Spaces or lock the screen. A covered window stops drawing and the run doesn't count.
- Each bench exits on its own: 0 on PASS, 3 on FAIL. Don't stop it early.
- Run each twice if you have time; the second run is judged (the first warms Metal's shader
  cache).

**Paste back** `$OUT/low-flight.txt` and `$OUT/region.txt`: the per-region blocks and the
summary.

**Check first that the window drew.** Every block's `gpu frame time (<region>): median …` must be
well above 2 ms (Task 2 read 9–14 ms in flight). About 1.5 ms means the window was covered: run it
again.

**Gates** (unchanged from M3 and rivers):

| Gate | Pass |
|---|---|
| R14 per gated region: the block's `flight (75 s path): … -> PASS` | uncapped: p95 ≤ 16.67 ms; display-paced: missed frames ≤ 1% and median ≤ 17.50 ms |
| Warm generation | ≤ 3,000 ms |
| Memory cycles | ≤ +10% of cycle 1 |
| Summary | `result: PASS` |

Pangaea's and the Red Sea's flights are reported only (owner, 2026-11-25). Read the low-flight
bench's Amazon block closely: its `treetop` and `climb` segment lines and its GPU line show the
foliage cost over the canopy (ruling R13-1).

## The visual check of the web tier (design §8 A4)

The web draws a lighter tier: trees to 700 m (native 1,200), shrubs to 150 m (250), grass and
ground plants to 20 m (35), boulders to 250 m (400), and about half the native caps. During run 1,
or afterwards by flying yourself (`http://127.0.0.1:1334/?region=62,27,0` for the boreal forest,
`?region=-3.5,-62,0` for the Amazon, `?region=32,-112.5,0` for the Sonoran desert; `Shift` + `↑` to
go faster, `Option` + `↓` on Mac or `Ctrl` + `↓` on Windows/Linux to skim), please judge:

1. **Skim (2 m) and weave (5 m):** does the grass edge 20 m out read as a soft fade, or as a hard
   ring around the fly? Do the shrubs thin out smoothly by 150 m?
2. **Treetop (20 m):** does the forest still read as a forest toward the horizon? Is there a
   visible line where trees stop at 700 m, or does the terrain's painted canopy carry on past it?
   Do distant trees pop in as you fly forward?
3. **Foliage near the camera:** leaves close to the camera should dither out, not pop.
4. **Boulders** in the Sonoran desert and the Alps scree: do they fade in near 250 m, not pop?
5. Overall: is the web tier acceptable as it is? If not, which is worst: trees' reach, grass
   reach, or density?

Native and web side by side, if you want them: the native build at the same places is
`timefly --region=62,27,0` (and so on).

## Pre-M5 verification

Run the GPU checks below before merging the visually reviewed branch. Run the owner’s native
and Chrome benchmark checks on the merged commit, following the [session order](../pre-m5.md).

Handover items from the final verification pass (Task 14), all the owner's:

1. **The native hop memory gate and the journey memory cycles** (ruling R13c-5, owner,
   2026-11-30: "Keep it; judge on the shown-window bench"). The depth prepass (Task 13c) adds
   about 29 MB at the benches' 1920 × 958, and a hidden window reads +300 MiB of footprint, so only
   a shown, display-paced run can judge the gates: the hop's memory must stay at or under its
   baseline + 64 MiB, and the journey memory cycles within +10% of cycle 1. Run the journey bench
   with the window shown, as in "Native runs with the window shown" above, with the journey bench
   in place of the two benches:

   ```sh
   TIMEFLY_LOG_DIR="$(mktemp -d)" BEVY_ASSET_ROOT=crates/timefly \
     target/release/timefly --journey-bench --keep-going --target-fps 60 --window 2560x1440 | tee "$OUT/journey.txt"
   ```

   **If they fail there**, the fallback is a Bevy change that drops the prepass's depth copy, and
   then three drawing journeys per build (the owner's words: "rerun 3 drawing journeys per build
   later if needed").
2. **Watch each region's `render scale over flight frames: min …` line** in the low-flight and
   region benches (and the journey bench's whole-run line). The region and journey benches pin
   1.00 unless `--render-scale=` says otherwise (ruling F-2); in the low-flight bench a minimum
   under 1.00 means the run drew some frames at a lower resolution, so rerun it with
   `--render-scale=1` for full-resolution numbers. Also say whether a **scale change during a hop moved the hop's memory** (the scaled
   target is reallocated at every size change; Bevy frees the old textures three frames later).
3. **The web's hold line** (Task 13b) is in "The gates" above (run 3): note whether the centred
   "Reconstructing the world as it was …" line appears on the web's dive and hop holds, and how long
   the holds feel. It is not gated.
4. **The manual checks** are in `manual-checks.md`.
5. **Run the ignored GPU tests on the Mac** for the commit being merged. Use
   `cargo test --locked -p timefly --test globe_fixture --test region_gpu -- --ignored --test-threads=1`
   and record each test binary's pass and failure counts alongside the commit.
