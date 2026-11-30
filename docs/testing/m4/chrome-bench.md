# M4 Chrome WebGPU runs: the owner's steps

Milestone 4, Task 13, Step 6. The native runs are in [`performance.md`](performance.md) ("Task 13").
This page is for the owner's Chrome run. The in-app browser pane throttles
`requestAnimationFrame`, so it can't host a bench.

## The build

`web-release` (wasm32, no features: system spans off, ruling R29) of commit `fe6d9ff`
("feat: a low-flight bench through six biomes and eras"), built 2026-11-30:

- `timefly-task13.wasm`, 75,497,477 bytes, sha256
  `bab46ead6ba056af1692091b0153d3f80a0ba8b17f52233224e1a12621d2b808`.
- `grep -a -c 'low-flight bench'` and `grep -a -c 'time-boxed steps on the main thread'` each
  find 1. Both strings are new in this task, so the build is this branch's.
- It lives in the session scratch folder (below). If that folder has been cleared, rebuild it:
  `cargo build --locked --profile web-release --target wasm32-unknown-unknown -p timefly` from the
  m4 worktree, with `CARGO_TARGET_DIR=/Users/adsouza/Code/time-fly/target`. The wasm lands in
  `target/wasm32-unknown-unknown/web-release/timefly.wasm`.

## Before the run

1. Close other heavy apps and tabs. Plug the laptop in.
2. Optional: turn on "WebGPU Developer Features" (`chrome://flags/#enable-webgpu-developer-features`,
   then relaunch Chrome) for exact GPU timestamps. With it off, timestamps are rounded to 100 µs,
   which is fine for medians of several milliseconds. Note which you used.

## Serve it

`wasm-server-runner` serves the wasm and the `./assets` folder of the directory it is started
from. The scratch root's `assets/` links `data` to the main checkout's data and `shaders` and
`credits.txt` to the m4 worktree:

```sh
cd /private/tmp/claude-501/-Users-adsouza-Code-time-fly/a7405f68-e401-4181-a62c-2802b62bbe42/scratchpad/m4-root
wasm-server-runner /private/tmp/claude-501/-Users-adsouza-Code-time-fly/a7405f68-e401-4181-a62c-2802b62bbe42/scratchpad/t13bench/timefly-task13.wasm
```

It prints `http://127.0.0.1:1334`. Leave it running.

## The three runs

Run each in its own Incognito window, sized as you like, **in front and hands off** (don't switch
away: a hidden tab stalls `requestAnimationFrame`). No other tabs. `&keep-going` makes every gate
report instead of stopping at the first failure.

| # | URL | Takes about | What it does |
|---|---|---|---|
| 1 | `http://127.0.0.1:1334/?low-flight-bench&keep-going` | 15 minutes | the low path (descend 300 → 2 m, skim 2 m, weave 5 m, treetop 20 m, climb) in Boreal Finland, the Amazon, the Sonoran desert, Alps scree, a Carboniferous swamp at 310 Ma and ice-age Europe at 21 ka, then 10 memory cycles over Boreal Finland |
| 2 | `http://127.0.0.1:1334/?region-bench&keep-going` | 15 minutes | the high bench, unchanged: nine regions, the Rockies' globe pan, 10 memory cycles over the Himalayas |
| 3 | `http://127.0.0.1:1334/?journey-bench&keep-going` | 5 minutes | the dive, two hops and the climb, five journeys |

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

**Build** (the m4 worktree; about 4 minutes; `release` is what the benches have always used):

```sh
cd /Users/adsouza/Code/time-fly/.superpowers/worktrees/m4
export PATH="/opt/homebrew/opt/rustup/bin:$PATH" CARGO_TARGET_DIR=/Users/adsouza/Code/time-fly/target
cargo build --locked --release -p timefly
cp "$CARGO_TARGET_DIR/release/timefly" /tmp/timefly-m4
grep -a -c 'low-flight bench' /tmp/timefly-m4   # must print 1
```

**Run** each from Terminal, with the 4K monitor attached if you can (Task 2's numbers are at
2560 × 1440 on it):

```sh
ROOT=/private/tmp/claude-501/-Users-adsouza-Code-time-fly/a7405f68-e401-4181-a62c-2802b62bbe42/scratchpad/m4-root
TIMEFLY_LOG_DIR="$(mktemp -d)" BEVY_ASSET_ROOT=$ROOT \
  /tmp/timefly-m4 --low-flight-bench --keep-going --target-fps 60 --window 2560x1440 | tee /tmp/low-flight.txt
TIMEFLY_LOG_DIR="$(mktemp -d)" BEVY_ASSET_ROOT=$ROOT \
  /tmp/timefly-m4 --region-bench --keep-going --target-fps 60 --window 2560x1440 | tee /tmp/region.txt
```

(If the scratch root has gone, make one: a folder with `assets/` holding symlinks `data` to
`/Users/adsouza/Code/time-fly/crates/timefly/assets/data`, and `shaders` and `credits.txt` to the m4
worktree's `crates/timefly/assets/`.)

- **Click the window once when it opens, then leave it in front, uncovered, hands off,** until it
  exits by itself: about 10 minutes for the low-flight bench and 14 for the region bench. Don't
  switch Spaces or lock the screen. A covered window stops drawing and the run doesn't count.
- Each bench exits on its own: 0 on PASS, 3 on FAIL. Don't stop it early.
- Run each twice if you have time; the second run is judged (the first warms Metal's shader
  cache).

**Paste back** `/tmp/low-flight.txt` and `/tmp/region.txt`: the per-region blocks and the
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
`?region=-3.5,-62,0` for the Amazon, `?region=32,-112.5,0` for the Sonoran desert; Shift + W to
go faster, descend to skim), please judge:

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
