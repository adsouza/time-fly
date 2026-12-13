# Milestone 5: manual checks for the owner

[Vessel reference images in Time Fly Data](https://github.com/adsouza/time-fly-data/tree/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/m5/vessels)

These are the runs and checks only the owner's machine and eyes can make. Everything else is
covered by `cargo test --workspace`, the real-data tests and the CI. Checkpoint B's playtest
(O17) is this page's bench runs plus the [Indus checks](indus.md).

The cloud has no GPU (software Vulkan only), so no M5 frame time has been measured yet (rulings
R9 and R13 in [`rulings-for-review.md`](rulings-for-review.md)). These runs are the first.

## The benches, natively

Run the three benches on the M4 in a **shown window**: in front, on the 4K monitor at 1×, hands
off, with nothing covering it. A covered window is display-paced with GPU frame times near 1 ms,
which is the sign that no main pass drew; such a run says nothing about the GPU cost (M4
`performance.md`, Task 13). Run each bench twice and judge the second run; the first warms the
caches right after the build.

```sh
export PATH="/opt/homebrew/opt/rustup/bin:$PATH"
cargo build --release -p timefly
git rev-parse --short HEAD   # the bench header's build: line must name this commit
for bench in region-bench low-flight-bench journey-bench; do
  for run in 1 2; do
    TIMEFLY_LOG_DIR="$(mktemp -d)" \
    TIMEFLY_LOG=warn,timefly=info,timefly::hop_memory=trace \
      target/release/timefly --$bench --keep-going --target-fps 60 --window 2560x1440 \
      > /tmp/timefly-m5-$bench-$run.txt 2>&1
  done
done
```

`--keep-going` makes every gate report instead of stopping at the first failure. Each bench ends
on a banner with its result (`... bench finished: PASS` or `FAIL`), and prints a summary block.

| Bench | Takes about | What is new in M5 |
|---|---|---|
| `--region-bench` | M4's 15 minutes plus two stops | two stops at the end: Indus at Mohenjo-daro, Mature Harappan (flight gated) and Harappa on the Ravi, Mature Harappan (flight reported only), both at 2260 BCE. 12 stops, the globe pan counted |
| `--low-flight-bench` | M4's 15 minutes plus three skims | two skims at 2260 BCE, a village near Mohenjo-daro and Mohenjo-daro town, and one of today over the Ganges town near Patna, the densest town pose worldwide and the town pose for the budgets (Task 18; all flight gated) |
| `--journey-bench` | M4's 6 minutes plus the Indus route | the Indus route north from Mohenjo-daro at 2260 BCE, with its time steps (R13) |

To repeat one region, add `--region=LAT,LON,AGE_YEARS` (one flight, no pan or memory cycles):
`--low-flight-bench --region=25.68683,85.09301,0` is the town pose alone, and
`--low-flight-bench --region=27.29365,68.13889,4285` Mohenjo-daro town.

### What to record

Write the second run's figures under a "Task 15" heading in this folder's `performance.md`
(create it), against the M4 baseline in `docs/testing/m4/performance.md` and these budgets:

| Figure | Where it is in the summary | Budget |
|---|---|---|
| Frame time | the `regions (R14 frame rate)` line and each region's block (p95, uncapped) | 16.67 ms p95 where gated |
| The town pose | the Ganges town near Patna block of the low-flight bench (Mohenjo-daro town's too) | 16.67 ms p95 at 2560 × 1440, render scale ≥ 0.85 |
| Render scale | each block's `render scale over flight frames` line | ≥ 0.85 at the town pose |
| Draw calls | not in the summary: an Xcode Metal frame capture at the town pose, against the `town_draws` figures in [`town-draws.md`](town-draws.md) | at most 40 added by settlements and vessels |
| Colliders | each block's `obstacles` count | at most 512 (`MAX_OBSTACLES`) |
| Hop memory | the journey bench's `hop memory peak` line | at most +64 MiB over the flight before |
| Memory cycles | the `memory cycles` line | at most +10% |
| Time steps | the journey bench's Indus step holds | the gate as printed; if they fail, R13's 500-year fallback is pre-approved |

## The benches in Chrome

Build and serve the web package as in [`docs/testing/m4/chrome-bench.md`](../m4/chrome-bench.md)
(the build stamp, `wasm-server-runner` in `crates/timefly`, the `assets/data` link). Run each URL
in its own Incognito window, in front and hands off:

| # | URL |
|---|---|
| 1 | `http://127.0.0.1:1334/?low-flight-bench&keep-going` |
| 2 | `http://127.0.0.1:1334/?region-bench&keep-going` |
| 3 | `http://127.0.0.1:1334/?journey-bench&keep-going` |

Copy each summary block from the console. Record the same figures as natively, plus the web
bytes (each block's bytes fetched) against the budgets: at most 24 added draw calls at the town
pose, and at most 2 × 1.0 MB of land-use grids fetched per stop.
