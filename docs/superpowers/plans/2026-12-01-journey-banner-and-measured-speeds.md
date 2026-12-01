# Journey Bench Banner and Measured HUD Speeds Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The journey bench shows the region bench's banner (progress, then `Journey bench finished: PASS|FAIL`), and the HUD's Cruise/Climb lines show the fly's measured speed in every mode.

**Architecture:** The region bench's banner panel moves to a shared `bench/banner.rs` that both benches spawn and write; the journey bench maps its `Stage` to banner lines with a pure function. A new pure speed meter (`ui/measured_speed.rs`) turns the fly's per-frame positions into smoothed forward and vertical speeds with jump guards; the HUD reads it instead of `ThrottleSpeeds`.

**Tech Stack:** Rust 1.100, Bevy 0.20.1.

**Spec:** `docs/superpowers/specs/2026-12-01-journey-banner-and-measured-speeds-design.md` (owner decisions 2026-12-01).

## Global Constraints

- Banner: top centre, `BANNER_COLOR` (`srgba(0,0,0,0.55)`), bold 20 px headline (`FontRole::UiBold`), optional 14 px second line at 0.8 alpha, `Pickable::IGNORE` on every node, `GlobalZIndex(10)`; exists only with its bench plugin; logs each change.
- Journey headline `<route> · journey <k> of <n>` (k from 1); before the first journey `Waiting for the globe`; at the end `Journey bench finished: PASS` / `Journey bench finished: FAIL` with no second line, from the bench's `passed`.
- Journey phase line: `Globe flight`, `Dive`, `Flying out`, `Hop 1`, `Hop 2`, `Climbing out`, `Back on the globe`.
- HUD words and units unchanged: `throttle_line` / `speed_text` (`Cruise 120 m/s`, `Climb 1.6 km/s`, `Cruise stopped`); the text refreshes every 0.5 s (`REFRESH`) as today.
- Measured: Cruise = horizontal speed along the heading (signed), Climb = vertical speed (signed); over `Time<Real>`; smoothed with time constant `SPEED_SMOOTHING_S = 0.3`; `STOPPED_BELOW_MPS = 0.1` reads stopped; frames across a world change, a hop swap or any coordinate re-base, or with a step implying more than `MAX_PLAUSIBLE_MPS` (pick above the fastest real flight: the globe's top speed, check `globe_speed_km_s` at the top altitude, with margin), are skipped (the smoothed value holds).
- The chevron follows the measured sign (hidden when stopped).
- The throttles themselves, their keys and limits are unchanged.
- Gate before each commit: `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace` (to a file, read the tail), `cargo check --locked -p timefly --target wasm32-unknown-unknown`. Explicit paths in `git add`.

## Review Focus

1. **A hop swap mid-flight** (the fly's region coordinates jump about 100 km): the readout must not spike to km/s for a frame. Test: Task 2 `a_hop_swap_does_not_spike_the_readout`.
2. **Globe ↔ region transitions** (dive into a region, climb out): the position changes frame and units; no spike, and the readout follows the new world's motion. Test: Task 2 `a_world_change_does_not_spike_the_readout`.
3. **A fly resting on the floor with the descent throttle still set**: `Climb stopped` (the anti-goal: never show a speed that is not happening). Test: Task 2 `a_descent_held_on_the_floor_reads_stopped`.
4. **An early-stopped journey run** (a gate fails without `keep-going`): the banner still ends on `Journey bench finished: FAIL`. Test: Task 1 `an_early_stop_ends_on_fail`.
5. **A hidden tab's long frame** (`Time<Real>` jumps seconds): the speed over that frame is the true average, never a division by a tiny or zero dt; a zero-dt frame changes nothing. Test: Task 2 `zero_and_long_frames_are_safe`.

---

### Task 1: The journey bench banner

**Files:**
- Create: `crates/timefly/src/bench/banner.rs` (the shared panel: `BenchBanner`, `BenchBannerText`, `BenchBannerDetail`, `BANNER_COLOR`, `spawn_bench_banner(commands, name)`, `write_banner(lines, ...)` used by both)
- Modify: `crates/timefly/src/bench/region/banner.rs` (use the shared panel; its text logic and tests stay), `crates/timefly/src/bench/mod.rs`, `crates/timefly/src/bench/journey/mod.rs` (a `journey_banner_lines` fn, spawn and update systems in `JourneyBenchPlugin`), `docs/testing/m4/chrome-bench.md` (run 3 "about 7 minutes"; say both benches end on a banner)

**Interfaces:**
- Produces: `pub fn journey_banner_lines(stage, routes, journeys, passed) -> (String, Option<String>)` (pure; the exact parameter types follow `Stage` and the config), the shared banner items above.

- [ ] **Step 1: Write the failing tests:** `the_banner_names_each_stage` (a table over `WaitingForGlobe`, `Settling`, `Approach`, `Dive`, `Region` with 0/1/2 hops, `Climb`, `Resting` → the Global Constraints' strings, route names from the default config: journey 1 `Andes · journey 1 of 5` / `Globe flight`); `the_finished_banner_says_the_result` (both `passed` values); `an_early_stop_ends_on_fail`; `the_journey_banner_shows_in_the_app` (journey bench plugin app, run to `Done` or set the stage → the headline text equals `Journey bench finished: PASS`); the region banner's existing tests keep passing unchanged.
- [ ] **Step 2: Run them to check they fail.**
- [ ] **Step 3: Implement.** Move the panel; keep the region bench's look byte-for-byte (its tests check fonts and layout). Hop labels: `Region { hops: 0 }` → `Flying out`, `hops: 1` → `Hop 1`, `hops: 2` → `Hop 2` (the leg after each hop), unless the stage data gives a truer boundary.
- [ ] **Step 4: Run** `cargo test --locked --workspace`.
- [ ] **Step 5: Gate and commit** `feat: the journey bench shows its banner and result`.

### Task 2: Measured HUD speeds

**Files:**
- Create: `crates/timefly/src/ui/measured_speed.rs`
- Modify: `crates/timefly/src/ui/throttle.rs` (read the meter; chevron from its sign), `crates/timefly/src/ui/mod.rs`, `crates/timefly/src/fly_camera.rs` and `crates/timefly/src/globe_flight.rs` (stop writing `ThrottleSpeeds` if nothing else reads it; remove it then), `crates/timefly/src/flight_input/*` (same), docs: `README.md` (the readout line), `ARCHITECTURE.md`, `docs/testing/m4/manual-checks.md` section 12 (a dive shows its descent; `Space` reads stopped once the fly has stopped; a scroll climb and a bench show their speeds), `docs/superpowers/specs/2026-11-30-throttle-flight-keys-design.md` (a dated note: the HUD reads measured speeds, owner 2026-12-01)

**Interfaces:**
- Produces:
  - `pub const SPEED_SMOOTHING_S: f64 = 0.3`, `pub const STOPPED_BELOW_MPS: f64 = 0.1`, `pub const MAX_PLAUSIBLE_MPS: f64`.
  - `#[derive(Copy, Clone, Debug, PartialEq)] pub struct FlySample { /* world tag, position in that world's metres, horizontal heading, up */ }` taken each frame from the region fly (`FlyState`) or the globe fly (`GlobeFlightState`), whichever navigation shows; a coordinate re-base (hop swap, recentre if it touches the sampled position) changes its tag or is flagged.
  - `pub fn step_speeds(prev: Option<FlySample>, now: FlySample, dt_s: f64, smoothed: Speeds) -> Speeds` (pure: the guards and smoothing above), `#[derive(Resource, Default, Copy, Clone, Debug, PartialEq)] pub struct MeasuredSpeeds { pub cruise_mps: f64, pub climb_mps: f64 }` (signed).

- [ ] **Step 1: Write the failing tests:** pure: `forward_backward_up_and_down_read_signed` (each converges to the true speed within 1% after 2 s of steady motion at 60 fps and at 30 fps), `strafing_moves_neither_line`, `a_hovering_fly_reads_stopped`, `a_hop_swap_does_not_spike_the_readout`, `a_world_change_does_not_spike_the_readout`, `zero_and_long_frames_are_safe`; app: `a_descent_held_on_the_floor_reads_stopped`, `a_scroll_climb_shows_its_speed`, `a_bench_driven_move_shows_its_speed` (write `FlightIntent` directly, as the benches do → `Cruise` not stopped), `the_chevron_follows_the_measured_direction`. Update the HUD tests that set `ThrottleSpeeds` to drive the meter instead.
- [ ] **Step 2: Run them to check they fail.**
- [ ] **Step 3: Implement.** Find, in the code, what moves the fly in each navigation phase (`Diving`, `Emerging`, `Hopping`, `Climbing`, `Flying`, globe) and sample the pose that is shown; name each re-base and guard it.
- [ ] **Step 4: Run** `cargo test --locked --workspace`.
- [ ] **Step 5: Gate and commit** `feat: the HUD reads the fly's measured speed`.

### Task 3: The journey bench's accelerated descent (owner, 2026-12-01)

**Files:**
- Modify: `crates/timefly/src/bench/journey/mod.rs` (`region_axes`: the in-place descent above `CRUISE_AGL_M` uses `CLIMB_RANGE.0`, -4x, instead of -1; module docs that say "about 21 s of descent" / "1x"), its tests, `crates/timefly/tests/journey_bench.rs` if a test times the descent, `docs/testing/m4/chrome-bench.md` (run 3's time: re-estimate from the measured 7 min 5 s minus the saved descent per journey; say "about 6 minutes" if the arithmetic agrees), the spec's "Accelerated descent" section is already written.

**Interfaces:**
- Consumes: `CLIMB_RANGE` (`crate::flight_input`), unchanged `CRUISE_AGL_M`.

- [ ] **Step 1: Write the failing tests:** `the_descent_into_the_region_is_the_fastest_throttle` (`region_axes(&NavPhase::Flying, yaw, CRUISE_AGL_M + 1.0, false, want).move_local.y == CLIMB_RANGE.0`, and the turn toward `want` still happens meanwhile); a timing test through the real step (`fly_step` or the bench's app harness): from 230 km above the ground the fly reaches `CRUISE_AGL_M` in no more than 7 s of simulated 60 fps frames (it took about 21 s at 1x), and never goes below the floor or overshoots under `CRUISE_AGL_M` by more than one frame's step before flying out. Check first whether the 10 km/s cap applies after the throttle multiple; if it does, the descent can't be faster and you report that instead of forcing it.
- [ ] **Step 2: Run them to check they fail.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test --locked --workspace` (with `CARGO_INCREMENTAL=0`; disk is tight).
- [ ] **Step 5: Gate and commit** `feat: the journey bench descends into each region at the fastest throttle` (with the plan and spec edits for this task).

## Appendix: execution record (2026-12-01)

Run subagent-driven, 377f100..178733f. Task 2 took one fix round (the readout now starts fresh in a new world). Final review: ready with fixes; fix wave 1d6f44b (the descent tapers from -4x near `CRUISE_AGL_M`, so a 250 ms frame cannot end under the speed cap's height; 5.6 s from 230 km) and 178733f (the region bench's globe pan records a placement on its first frame); its re-review: 2/2 addressed.

### Rulings

- Re-bases are flagged by a `FlyPlacements` counter that navigation's placements, the trunk/boulder lift-clear, the bug-shot restore and the benches' own placements record (scope widened to `region/navigate`, `ui/bug_shot.rs` and `bench/` placement sites), since a speed bound cannot catch a ~100 km hop at the globe's top speed — cost if wrong: a few extra touched files.
- A frame whose raw speed is under `STOPPED_BELOW_MPS` snaps its line to stopped at once (smoothing alone takes ~5 s from the globe's top speed) — cost if wrong: a one-frame pause mid-flight could read stopped until the next 0.5 s refresh.
- "Accelerated descents" means the climb throttle's floor, -4x (the player's fastest descent; the old fast descent was removed with the throttles), applied to the journey bench only (the region and low-flight benches place the fly at their path's start) — cost if wrong: the owner meant another speed; a constant change.
- The region bench's unrecorded first pan frame was re-graded from Minor to Important (on a frame over ~75 ms the HUD would read e.g. "Climb 50,000 km/s" for a tick, breaking the anti-goal) — cost if wrong: one extra line and test.

### Deferred minors

- Task 1: the `banner_headline` helper in `tests/journey_bench.rs` sits between `failing_at_journey_2`'s doc comment and its fn; banner lines are built and compared every frame (bench only); `Settling` reads "Waiting for the globe" though the globe is interactive.
- Task 2: `MAX_PLAUSIBLE_MPS` is below a >2-line scroll frame at the globe's top (the readout holds; no spike); no tests for the lift-clear, bug-shot restore and `poise` recording calls; the meter's module doc omits `poise`; `FlyPlacements` would sit more naturally in `fly_camera`; `hud_app` duplicates `test_hud::add_hud`; the bound's doc says "a margin of four" (3.95); a re-seed also follows a gap with no sample (harmless).
- Task 3: a stray `println!` and an uncommented `+0.5` in the descent tests; flat terrain only in the timing tests.
- Final: no per-world plausibility bound (a future writer that forgets to record a region jump under ~1,600 km per frame would spike); the banner reads "Flying out" during the straight-down descent; `ui/mod.rs:3` doc comment wraps awkwardly; one over-long line in the spec's descent paragraph.
