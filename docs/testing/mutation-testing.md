# Property and mutation testing

Line coverage shows which code ran under test. Mutation testing shows whether a test would
notice if that code were wrong. Property tests are the main way to close the gaps it finds.

## Property tests

- **Rust:** `crates/timefly_core/tests/properties.rs` ([proptest](https://docs.rs/proptest)). It
  covers deep time, geo frames, the cube map, the binary readers, rotations, footprints, globe
  blending and the timeline. It runs with `cargo test`.
- **Python:** `tools/bake/tests/test_properties.py` ([Hypothesis](https://hypothesis.readthedocs.io)).
  It covers geo frames, the cube map, ages, `.tfgrid`/`.tfplates` writing, interval helpers,
  footprint dilation, lat-lon grids, bilinear sampling and log redaction. It runs with
  `uv run pytest`.

The cube and geo properties are the same on both sides, because the Rust runtime and the Python
bake must agree on those conventions.

Module properties live next to the code, in a `proptest!` block of its tests. Among them:

- **Synthetic worlds:** the hydrology pass's universal checks run over one to four random
  islands of any shape, climate and ice cap (`hydrology::pass`), and region generation's
  determinism, chunking, block assembly, stepping and overlap agreement over random centres,
  deep eras, seeds and terrain (`worldgen::generate::tests`). The fixed fixtures keep their
  hazard-specific assertions.
- **Camera and climate rules:** the chase distance, pose, drag range and terrain lift
  (`flight::chase`), and the snowline and era biome (`region::biome`).
- **Shell policy:** the region job's tile, climate and finish steps over random frames
  (`region::job`), the launch arguments (`args`) and the speed meter (`ui::measured_speed`).
- **Feature crates and bakers:** pure geometry, textures, worker queue, railway tiles/motion,
  settlement codecs/finishes, landmark LOD/seating, and wildlife survey rules each have `proptest!`
  blocks in their crate; Python baker codecs and playground geometry are tested with Hypothesis in
  `tools/bakers/test_baker_properties.py`.

Low-case (`<= 64`) Rust suites scale via `TIMEFLY_PROPTEST_SCALE` (`timefly_core::testkit::proptest_cases`),
default suites via `PROPTEST_CASES`, and Python suites via `HYPOTHESIS_PROFILE=deep`. The nightly
`proptest` workflow (`.github/workflows/proptest.yml`) runs those deeper sweeps.
`tools/dev/check-architecture.py` fails on any orphaned `proptest-regressions` file so moved
modules never drop saved failure seeds silently.

When a property fails, proptest prints a minimal failing input. Keep it as a named example test
next to the code, as `format_years_bp` does for 42,498,528.9 years. Its first property run found
that age labelled "43 million years ago", because it was rounded twice.

## Mutation testing (Rust core)

```bash
cargo mutants -p timefly_core -j 6 --timeout 60
```

This takes about 8 minutes on an M4 and writes `mutants.out/`. Use `-o <dir>` to put it outside
the repo. Each mutant is built in a copy of the tree, but the core has no Bevy dependency, so
each copy is small.

| Run (2026-11-22) | Caught | Missed | Unviable | Timeout | Score |
|---|---|---|---|---|---|
| Before property tests | 639 | 75 | 63 | 1 | 89.5% |
| After, 9 equivalent mutants excluded | 705 | 0 | 63 | 1 | 100% |

Score is caught (timeouts included) divided by caught plus missed.

- **The timeout:** a `%`→`+` change in the SHA-256 padding loop never ends, so the test run hangs.
  It counts as detected.
- **Equivalent mutants:** these are listed with their reasons in `.cargo/mutants.toml`. Each
  pattern pins one file, column, change and function. After editing one of those lines, re-check
  it with `cargo mutants -p timefly_core --list --no-config`.
- **A new survivor:** add a property or example test that kills it. Exclude it only when no input
  can tell the mutant apart from the original, and write down why.

### The `mutants` workflow

The core has outgrown one machine: 11,160 mutants on 2026-12-02, about 40,700 on 2026-12-22. The
`mutants` workflow (`.github/workflows/mutants.yml`) splits them into 512 round-robin shards of
about 80 and runs 10 at a time. Start it from the Actions tab with **Run workflow**. The
`summary` job puts the counts, the score and every missed mutant on the run page, and each
shard's `mutants.out` is an artifact.

- **An overnight sample (the default):** shards 0 to 40, about 3,200 mutants spread evenly over
  the core. The next run takes `from` 40 `to` 80, and so on.
- **The whole core:** two dispatches, `from` 0 `to` 256 and then `from` 256 `to` 512, because
  GitHub allows 256 jobs per run. It takes several days.
- **One shard again** (its runner was lost, say): `from` N `to` N + 1.

A shard that runs out of time stops itself and reports what it got through.

Earlier runs were too slow to finish. Run 49703028589 (2026-12-16) had 256 shards of 137
mutants, and only 2 of the first 20 finished inside the 345-minute job limit. Run 50879817163
(2026-12-22) had 512 shards, but the core had grown by a quarter since they were sized, and it
was cancelled after 42. Two changes on 2026-12-22 cut the work by about 40%:

- The run uses the `mutants` profile instead of `ci-test`. Both build the core at
  `opt-level = 1`, but `mutants` also optimizes the dependencies, so the core's tests take about
  50 s instead of 106 s. A mutant's rebuild takes about 47 s in both (4 cores).
- `.cargo/mutants.toml` leaves out the signs of outline coordinates and the arithmetic of the
  memory estimates, 7% of the mutants.

A focused run that filters the tests to one module is faster with the core unoptimized: set
`CARGO_PROFILE_MUTANTS_OPT_LEVEL=0`, and a rebuild takes about 22 s.

### What run 50879817163 found

The run tried about 2,050 mutants before it was cancelled, and 698 of them survived.

- **One bug.** The crocodile ranges listed the mugger's inland India before the estuarine
  crocodile's coasts, so Sri Lanka, the Coromandel coast, the Sundarbans and the Andaman Sea had
  crocodiles in fresh water only.
- **Test gaps.** 445 of the survivors were in 73 functions worth a test, and 63 new
  tests now cover those. Replaying the 445 against each module's tests caught 338.
- **The rest** of those, and the survivors that got no test, are mostly changes that can't show
  (`<` for `<=` where no input is equal, slack in a search radius), table values, memory
  estimates, and looks a test would only repeat.

The shell crate (`timefly`, 1,405 mutants) isn't run routinely. Each mutant relinks Bevy, so a full
run takes hours. Its pure modules (`args`, `diagnostics/session`, `bench` decisions) are the best
candidates for a targeted run with `--file`.

## Focused run on the new properties (December 2)

Ahead of the full run (above), this run covered the functions whose example sweeps became
properties, with each module's own tests only (a lower bound on what the whole suite
catches), in the `mutants` profile:

```bash
cargo mutants -p timefly_core --profile mutants -j 3 \
  -f crates/timefly_core/src/flight/chase.rs \
  -F 'in (chase_distance_m|chase_pose_at|globe_look_offset_range|lift_above_ground|fly_scale|region_fly_scale|globe_chase_pose)\b' \
  -- --lib flight::
cargo mutants -p timefly_core --profile mutants -j 3 \
  -f crates/timefly_core/src/region/biome.rs \
  -F 'in (snowline_with_raise_m|snowline_raise_m|era_biome)\b' \
  -- --lib region::biome
```

| Run (2026-12-02, 4-core cloud machine) | Caught | Missed | Excluded as equivalent | Score |
|---|---|---|---|---|
| Chase, first properties | 99 | 30 | 0 | 76.7% |
| Chase, strengthened properties | 111 | 0 | 18 | 100% |
| Snowline and era biome | 30 | 0 | 0 | 100% |

Each run took 3 to 6 minutes. Twelve of the first chase run's 30 survivors were real gaps: the
drag's ends were checked for order, not for meeting their limits; the lift was not checked to
keep its range over level ground or with the target off the origin; and the final rise was never
reached. Two new properties and two stronger ones now cover those. The 18 equivalent mutants are
listed in `.cargo/mutants.toml`. Fifteen of them show that the globe drag's camera-distance cap
never binds with today's constants, because the steepest-look limit always binds first.

## Settlements focused run (December 3)

M5 Task 10's settlement placement and layouts (`crates/timefly_core/src/settlement/`), with the
module's own tests only, iterated until nothing survived:

```bash
cargo mutants -p timefly_core --profile mutants -j 4 --timeout 120 --iterate -o <dir> \
  -f 'crates/timefly_core/src/settlement/*.rs' \
  -e crates/timefly_core/src/settlement/tests.rs -- --lib settlement::
```

| Run (2026-12-03, 4-core cloud machine) | Caught | Missed | Unviable | Excluded as equivalent | Score |
|---|---|---|---|---|---|
| First run, the task's own tests | 363 | 311 | 22 | 0 | 53.9% |
| After exact rules, geometry and a layout pin | 667 | 0 | 22 | 7 | 100% |

Caught counts include 3 timeouts (a `bucket` change that floods the reservation grid). Most of
the first run's survivors were real gaps: tests checked ranges where the rules are exact. The
new tests pin the street extents and counts, the field ring's radius, the score's slope and
cropland factors, the building-count draw, the documented sites' seeds and edge cases, and the
layouts themselves (`layouts_are_pinned`, in micrometres so a sine's last bit cannot move it).
The 7 equivalent mutants are listed in `.cargo/mutants.toml`.

## Pre-M5 focused mutations (December 1)

The owner deferred the full campaign. The Rust inventory at this point contained 19,671 candidate changes on lines changed since November 22. The following seven deliberate changes each made the named check fail. The unmodified checks passed. This sample has no project-wide mutation score.

| Deliberate change | Check that detected it |
|---|---|
| Include one extra neighbour in each interior boulder cluster | Cluster membership counts span exactly 3 through 7 |
| Round throttle half-steps to even | Display examples at the half-step boundaries |
| Let render scale drop before noise detail reaches minimum | Variable-load two-rung ordering |
| Reverse the shader’s analytic relief slope | Metal relief gradient against central differences |
| Attribute all low-flight frames to the first segment | All five segments have frames and sum to the flight total |
| Use the tree cap for every vegetation class | Shrub and ground caps bind on native and web tiers |
| Suppress the dry bank’s riparian response | Two generated regions show the riverbank transition within one inner texel |

## Coverage

| Scope (2026-11-22) | Lines |
|---|---|
| Rust workspace, all tests | 79.9% |
| `timefly_core`, its own tests | 97.2% |
| Bake tool (branch coverage) | 92% |

Measure with:

```bash
cargo llvm-cov --workspace --summary-only
```

```bash
cd tools/bake && uv run --with pytest-cov pytest --cov=timefly_bake --cov-branch
```

Branch coverage for Rust needs a nightly toolchain. The workspace figure is held down by code
that only runs with a GPU or a native dialog:
- `globe/capture.rs` is 0%: its test needs a GPU and is ignored in CI.
- `globe/mod.rs` is 31%.
- `diagnostics/notice.rs` is 12%.
- `bench.rs` is 58%.
