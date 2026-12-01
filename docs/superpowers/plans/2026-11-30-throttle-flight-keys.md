# Throttle Flight Keys Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace hold-to-fly keyboard flight with two persistent throttles (cruise and climb), one key scheme on the globe and in regions, natively and on the web.

**Architecture:** The throttles live in the input layer (`flight_input`): a `Throttles` resource and a pure key step turn key presses into the same `FlightAxes` the flight models already read, now carrying speed multiples instead of a boost flag. The region and globe flight models accept multiples; navigation's handovers and the models' floors and ceilings zero the throttles. The tools that scripted keys (journey bench, region tour) write `FlightIntent` directly.

**Tech Stack:** Rust 1.100 (rustup), Bevy 0.20.1, WESL; `timefly_core` (pure) and `timefly` (shell).

**Spec:** `docs/superpowers/specs/2026-11-30-throttle-flight-keys-design.md` (approved 2026-11-30).

## Global Constraints

- Functional core, imperative shell: the key step, the handover rule, the limits and the HUD formatter are pure functions tested without a window.
- **Keys** (spec "The keys"): `←`/`→` turn; `↑`/`↓` pitch the view; `Shift+↑`/`↓` step cruise; altitude modifier `+↑`/`↓` step climb; `Shift+←`/`→` strafe while held; `Space` zeroes both throttles; `Backspace` stays `LEAVE_KEY`. Altitude modifier: `AltLeft`/`AltRight` when `platform_is_mac()`, else `ControlLeft`/`ControlRight`, native and web alike. `W` `A` `S` `D` `E` `Q`, the boost and F1's fast descent are removed.
- **Throttle values** (spec "Throttles"): multiples of the height-scaled speed; `THROTTLE_STEP` = 0.25; cruise in `[-1.0, 4.0]`, climb in `[-4.0, 1.0]`; `REPEAT_DELAY_S` = 0.4, `REPEAT_EVERY_S` = 0.2, timed by `FlightIntent.dt_s`, never the OS key repeat.
- **Axes convention:** `FlightAxes.move_local.x` = strafe in `[-1, 1]` (+ right), `.y` = climb multiple in `[-4, 1]`, `.z` = −cruise multiple in `[-4, 1]` (Bevy looks down −z); `turn` in `[-1, 1]`; new `pitch` in `[-1, 1]` (+1 looks up).
- **Cruise and climb are independent:** horizontal speed = `max(|x|, |z|)` × base speed along the horizontal direction; vertical speed = `y` × base speed. Never normalised together.
- **Globe speed cap stays** `GLOBE_MAX_TURN_DEG_PER_S` = 30; the cruise throttle on the globe is clamped to the largest ¼ step under it.
- Benches and tools never see the throttles: the region and low-flight benches already set the pose; the journey bench and region tour write `FlightIntent` (Task 2).
- Gate before every commit: `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace > <scratch>/tests.txt 2>&1` (read the tail), `cargo check --locked -p timefly --target wasm32-unknown-unknown`, and `tools/dev/tint-check.sh` when a shader changes. Commits name explicit paths; never `git add -A`.
- Disk is tight (about 14 GB free): one debug profile at a time; follow `docs/dev/build-disk.md`.

## Review Focus

1. **Keys pressed during a hold or a dive** (the game owns the controls): a reasonable player expects them to do nothing and the fly to be still when control returns. Test: Task 4 `throttle_keys_do_nothing_while_uncontrolled`.
2. **Losing window focus mid-cruise** (alt-tab, a browser tab switch): Bevy releases every key; the throttles must keep their values (they are not held keys) but no repeat may continue. Test: Task 3 `a_focus_loss_keeps_the_throttles_and_stops_the_repeat`.
3. **Shift and the altitude modifier held together with `↑`**: one action, not two. The altitude modifier wins (climb). Test: Task 3 `the_altitude_modifier_wins_over_shift`.
4. **A long frame (hitch) while a throttle key is held**: the repeat must not fire a burst of steps beyond what the clamped frame time allows. `dt_s` is already clamped to `MAX_STEP_S` (0.5 s); at most 3 repeats can fit in one such frame, and the range clamp holds. Test: Task 3 `a_hitch_frame_repeats_no_more_than_its_clamped_time_allows`.
5. **Cruising into the region's edge or a trunk forever**: the fly must slide or hop, never stick or tunnel. The edge starts a hop (zeroed at full cover, Task 4); for trunks see Task 4's bounce re-arm rule. Test: Task 4 `a_cruise_into_a_trunk_bounces_again_after_sliding_clear`.

---

### Task 1: Speeds as multiples in both flight models (behaviour unchanged for the old keys)

**Files:**
- Modify: `crates/timefly/src/flight_input/keyboard.rs` (`FlightAxes`, `keys_to_input` temporarily maps the old keys to multiples)
- Modify: `crates/timefly/src/fly_camera.rs` (`FlyInput`, `fly_wish`, the intent adapter near line 750, tests)
- Modify: `crates/timefly_core/src/flight/globe.rs` (`GlobeInput`, `globe_speed_km_s`, `globe_fly_step`, tests)
- Modify: `crates/timefly/src/globe_flight.rs` (`globe_input`, `dive_horizontal_scale`, `step_globe_flight`, tests)
- Modify: `crates/timefly/src/flight_input/target.rs` (`steer`), `crates/timefly/src/flight_input/mod.rs` (`combine_movement`), `crates/timefly/src/region/navigate/mod.rs` (`wish_mps`), `crates/timefly/src/ui/bug_shot.rs` (test literal)

**Interfaces:**
- Produces:
  - `pub struct FlightAxes { pub move_local: Vec3, pub turn: f32, pub pitch: f32 }` (no `boost`, no `fast_descent`); ranges per Global Constraints.
  - `pub const CRUISE_RANGE: (f32, f32) = (-1.0, 4.0)` and `pub const CLIMB_RANGE: (f32, f32) = (-4.0, 1.0)` in `flight_input/keyboard.rs`, re-exported from `flight_input`.
  - `pub fn clamp_axes(move_local: Vec3) -> Vec3` in `flight_input/keyboard.rs`: x to ±1, y to `CLIMB_RANGE`, z to `(-CRUISE_RANGE.1, -CRUISE_RANGE.0)`.
  - `FlyInput` loses `boost` and `fast_descent`; `move_local` takes the ranges above.
  - `timefly_core::flight::globe::globe_speed_km_s(altitude_km: f64, multiple: f64) -> f64` = `min(SPEED_PER_ALTITUDE × altitude_km × multiple, cap)`; `GlobeInput` loses `boost` and `fast_descent`; `forward`, `strafe`, `climb` are multiples.
  - `timefly_core::flight::globe::globe_max_cruise_multiple(altitude_km: f64) -> f64` = cap ÷ (`SPEED_PER_ALTITUDE` × altitude).
  - `dive_horizontal_scale(altitude_km: f64, multiple: f64) -> f64`.
- `pitch` is carried but unused until Task 3.

- [ ] **Step 1: Write the failing tests**
  - `fly_camera`: `cruise_and_climb_are_independent`: `move_local = (0, 1, -4)` on flat ground 100 m up moves horizontally at `4 × fly_speed(100)` and climbs at `1 × fly_speed(100)` (before the ceiling's ease, far below it), within 1e-3 relative.
  - `fly_camera`: `strafe_with_cruise_is_no_faster_than_the_larger`: `(1, 0, -4)` → horizontal speed `4 × fly_speed`; `(1, 0, -0.5)` → `1 × fly_speed`; the direction is the normalised sum.
  - `fly_camera`: `a_minus_four_climb_is_the_old_fast_descent`: `(0, -4, 0)` descends at `4 × fly_speed(agl)` (F1's speed), and `(0, -4, -4)` descends no slower (ruling F1-R1 kept).
  - `globe` (core): `globe_speed_takes_a_multiple_under_the_cap`: `globe_speed_km_s(2000.0, 1.0) == 1600.0`; `globe_speed_km_s(2000.0, 4.0)` equals the cap `30°.to_radians() × (6371 + 2000)` (≈ 4383.3); `globe_max_cruise_multiple(2000.0)` ≈ 2.7394 and `globe_max_cruise_multiple(GLOBE_MAX_ALTITUDE_KM)` ≈ 1.2066 (1e-3).
  - `globe` (core): `globe_climb_is_its_multiple_of_the_plain_speed`: `climb = -4` descends at `4 × globe_speed_km_s(alt, 1.0)` whatever `forward` is.
  - Keep every existing flight-model property test, rewritten from `boost: true` to `z = -4` and from `fast_descent` to `y = -4`; their assertions keep their meaning.
- [ ] **Step 2: Run them to check they fail** — `cargo test --locked -p timefly -p timefly_core cruise_and_climb strafe_with globe_speed_takes globe_climb a_minus_four` → compile errors / FAIL (`boost` still exists, normalisation joint).
- [ ] **Step 3: Implement.** `keys_to_input` keeps today's keys for now and expresses them as multiples (`Shift`+forward → `z = -4`; `Shift`+descend → `y = -4`) so the game plays as before. `steer` sets `z = -(distance / (base_speed × dt)).min(CRUISE_RANGE.1)` with `base_speed` the 1× speed (`fly_speed`, `globe_speed_km_s(alt, 1.0)`). `combine_movement` clamps with `clamp_axes`. `wish_mps` uses the horizontal rule.
- [ ] **Step 4: Run the tests and the whole suite** — the new tests pass; `cargo test --locked --workspace` passes (the journey bench and key tests unchanged in meaning).
- [ ] **Step 5: Gate and commit** `refactor: flight speeds as multiples, cruise and climb independent`.

### Task 2: The journey bench and the region tour write `FlightIntent`

The spec's premise ("benches drive `FlightIntent` directly") holds for the region and low-flight benches (they set the pose) but not the journey bench, which presses `W`, `Q`, the arrows and `Backspace` through `ButtonInput` (ruling in the spec's spirit: it must never see the throttles). The region tour presses keys too.

**Files:**
- Modify: `crates/timefly/src/flight_input/mod.rs` (make `FlightIntent` and its fields `pub`; add `pub enum FlightInputSystems { Gather }` on `gather_intent`)
- Modify: `crates/timefly/src/bench/journey/mod.rs`, `crates/timefly/src/bench/journey/tests.rs`
- Modify: `crates/timefly/examples/region_tour.rs`

**Interfaces:**
- Consumes: `FlightAxes`, `CRUISE_RANGE` (Task 1).
- Produces:
  - `pub struct FlightIntent` (fields `pub`), `#[derive(SystemSet)] pub enum FlightInputSystems { Gather }`.
  - `pub fn globe_axes(flight: &GlobeFlight, target: DVec3) -> FlightAxes` and `pub fn region_axes(phase: &NavPhase, yaw: f32, agl_m: f32, cruising: bool, want: f32) -> FlightAxes` replace `globe_keys` / `region_keys` with the same decisions: a held key becomes a 1× axis (`W` → `z = -1`, `Q` → `y = -1`, `←` → `turn = -1`, `→` → `turn = +1`, matching `keys_to_input`'s sign).
  - The bench's driver runs `.after(FlightInputSystems::Gather).before(NavigationSystems)` and overwrites `intent.movement` (and sets `intent.leave = true` on the leave frame, once, as the tap did); the focus re-press logic goes.
  - `region_tour`'s scripted segments write `intent.movement` the same way (`cruise`: `z = -1`; the `boost` segment: `z = -4`, its file name `<prefix>-boost.png` kept for comparison with earlier tours; `Q` descents: `y = -1`).

- [ ] **Step 1: Write the failing tests** — in `bench/journey/tests.rs`, port each `globe_keys` / `region_keys` test to `globe_axes` / `region_axes` with the same cases and the axis equivalents (e.g. `arrived_descends_only` asserts `FlightAxes { move_local: Vec3::new(0.0, -1.0, 0.0), .. }`). Add `the_journey_drives_no_keys`: run the bench's driver one frame in a minimal app with `ButtonInput<KeyCode>` present and assert nothing is pressed while `FlightIntent.movement` is set.
- [ ] **Step 2: Run them to check they fail** — `cargo test --locked -p timefly journey` → compile errors.
- [ ] **Step 3: Implement** as in the Interfaces block.
- [ ] **Step 4: Run** `cargo test --locked --workspace` (includes `tests/journey_bench.rs` headless). The journey bench's journeys complete with the same hop counts as before.
- [ ] **Step 5: Gate**, build the region tour (`cargo build --locked -p timefly --example region_tour`), and commit `refactor: the journey bench and region tour drive FlightIntent, not keys`.

### Task 3: The throttles and the new key table

**Files:**
- Modify: `crates/timefly/src/flight_input/keyboard.rs` (replace `keys_to_input` and `descend_modifiers*`)
- Modify: `crates/timefly/src/flight_input/mod.rs` (`gather_intent`: the `Throttles` resource, pitch into `look_delta`, scroll and destination gating)
- Modify: tests that press removed keys: `fly_camera.rs` (key tests move to `flight_input/tests.rs`), `globe_flight.rs`, `region/navigate/tests.rs` (`ShiftLeft` + descend fast-descent arrivals → climb throttle −4), `region/navigate/tests/hop.rs` (`W`, `Shift`), `ui/bug_shot.rs` (`W`), and check `ui/slider.rs:893` / `ui/credits.rs:167` (they press `A`: keep them if they test typing, re-point them at an arrow if they test that flight keys are blocked)
- Test: `crates/timefly/src/flight_input/tests.rs`

**Interfaces:**
- Consumes: `FlightAxes`, `CRUISE_RANGE`, `CLIMB_RANGE`, `clamp_axes` (Task 1); `FlightInputSystems` (Task 2).
- Produces:
  - `pub const THROTTLE_STEP: f32 = 0.25`, `pub const REPEAT_DELAY_S: f64 = 0.4`, `pub const REPEAT_EVERY_S: f64 = 0.2`, `pub const KEY_PITCH_DEG_PER_S: f32 = 45.0` (controller's call: ↑ looks up at 45°/s, applied as a synthetic vertical drag of `-pitch × 45°.to_radians() × dt / LOOK_RADIANS_PER_PX` px, so both worlds' existing tilt rules and limits apply).
  - `pub fn altitude_modifiers(mac: bool) -> &'static [KeyCode]` (`[AltLeft, AltRight]` / `[ControlLeft, ControlRight]`); `altitude_modifiers_here()` uses `platform_is_mac()`. `descend_modifiers` and `WEB`'s use for keys go.
  - `#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)] pub struct Throttles` with private fields (cruise, climb, and per-action hold state for the four step actions: last frame's "combo active" and time to next repeat); `pub fn cruise(&self) -> f32`, `pub fn climb(&self) -> f32`, `pub fn set(&mut self, cruise: f32, climb: f32)` (clamps to the ranges; for tests and tools), `pub fn stop(&mut self)`.
  - `pub struct KeyActivity { pub any_held: bool, pub climb_combo_held: bool }`.
  - `pub fn throttle_step(throttles: Throttles, keys: &ButtonInput<KeyCode>, dt_s: f64, mac: bool) -> (Throttles, FlightAxes, KeyActivity)` — pure.
- **Rules** (pin these in the step):
  - Altitude modifier held + `↑`/`↓` → climb step ±; else `Shift` + `↑`/`↓` → cruise step ±; else plain `↑`/`↓` → `pitch` ±1 while held. A combo steps once on the frame it becomes active (whichever key went down last), then after `REPEAT_DELAY_S` held, once per `REPEAT_EVERY_S`; deactivating resets its timer. Values clamp to the ranges and stay on the ¼ grid.
  - `Shift` + `←`/`→` → `move_local.x` ∓/±1 while held and `turn = 0`; otherwise `←`/`→` → `turn` −1/+1 (`→` is `+1`), with or without the altitude modifier.
  - `Space` just pressed → both throttles 0 and all repeat timers reset.
  - Output axes: `move_local = (strafe, climb, -cruise)`.
  - `any_held`: any bound key (arrows, `Shift`, the altitude modifier, `Space`) is held this frame; `climb_combo_held`: the climb combo is active.
- **`gather_intent`**: replaces `keys_to_input` with `throttle_step` on `ResMut<Throttles>`; scroll is suppressed only while `climb_combo_held` (not while the climb throttle runs); a destination is interrupted by `any_held` (not by a running throttle).

- [ ] **Step 1: Write the failing tests** (pure, in `flight_input/tests.rs`; a helper plays frames: `fn play(frames: &[(&[KeyCode] /* held */, f64 /* dt */)], mac: bool) -> Vec<(Throttles, FlightAxes)>` building a fresh `ButtonInput` per frame from the previous frame's held set so `just_pressed` is right), for **both** `mac = true` and `mac = false` unless a test is about one table:
  - `shift_up_steps_cruise_by_a_quarter`: one frame `Shift+↑` → `cruise() == 0.25`, `move_local.z == -0.25`; released, the value stays across 10 empty frames.
  - `holding_repeats_by_time_held`: `Shift+↑` held at dt = 1/16 s: after 6 frames (0.375 s) `cruise == 0.25`; 7 frames (0.4375) `0.5`; 10 frames (0.625) `0.75`; 13 frames (0.8125) `1.0`. A non-dyadic run: dt = 0.03 s for 21 frames (0.63 s) → `0.75`.
  - `cruise_clamps_at_four_and_minus_one`; `climb_clamps_at_one_and_minus_four`.
  - `the_altitude_modifier_steps_climb`: Mac table `Alt+↑` → `climb == 0.25`, `Ctrl+↑` → `pitch == 1`, climb unchanged; Windows/Linux table the reverse.
  - `the_altitude_modifier_wins_over_shift` (Review Focus 3): `Shift+Ctrl+↑` (Windows/Linux) → climb 0.25, cruise 0.
  - `space_stops_both`: cruise 2, climb −1, then `Space` → both 0, and a held `Shift+↑` from before does not repeat until re-activated.
  - `shift_arrows_strafe_while_held_and_plain_arrows_turn`: `Shift+→` → `move_local.x == 1`, `turn == 0`; release → `x == 0`; `→` → `turn == 1`; strafe with cruise 4 → `move_local == (1, 0, -4)`.
  - `plain_up_pitches_only`: `↑` held → `pitch == 1`, throttles unchanged.
  - `removed_keys_do_nothing`: each of `W A S D E Q`, pressed and held 1 s, produces default axes with zero throttles.
  - `a_focus_loss_keeps_the_throttles_and_stops_the_repeat` (Review Focus 2): `Throttles::set(1.5, 0.0)`, then `Shift+↑` pressed (→ 1.75); next frame every key released (`ButtonInput::release_all`, as a focus loss does) → cruise stays 1.75 and takes no further step across 20 frames.
  - `a_hitch_frame_repeats_no_more_than_its_clamped_time_allows` (Review Focus 4): one frame `Shift+↑` (dt 1/60), then one held frame of dt = 0.5 (`MAX_STEP_S`, the most `gather_intent` ever passes) → `cruise() == 0.5` exactly: the press, then the one repeat due at 0.4 s (the 0.6 s one is not due). Then one more held frame of dt = 0.5 (held 1.0 s) → `1.25`: the repeats due at 0.6, 0.8 and 1.0 s, no burst beyond them.
  - App tests: `scroll_still_climbs_on_the_globe_while_the_climb_throttle_runs` (globe app from `globe_app()`, `Throttles::set(0, 1)`, a scroll line changes the altitude by the wheel's share beyond the throttle's); `a_running_cruise_does_not_cancel_a_destination` (double-tap a globe spot with cruise set; the destination holds; then `→` pressed cancels it).
- [ ] **Step 2: Run them to check they fail** — `cargo test --locked -p timefly flight_input` → compile errors (no `Throttles`).
- [ ] **Step 3: Implement** per the Rules. Migrate the listed tests to the new keys or to `Throttles::set`; delete the `keys_to_input` tests in `fly_camera.rs` that the new binding tests supersede (list them in the commit message).
- [ ] **Step 4: Run** `cargo test --locked --workspace`.
- [ ] **Step 5: Gate and commit** `feat: throttle flight keys (cruise, climb, Space stops)`.

### Task 4: Stopping on their own, and the limits

**Files:**
- Create: `crates/timefly/src/flight_input/throttle_rules.rs` (pure rules)
- Modify: `crates/timefly/src/flight_input/mod.rs` (apply them in `gather_intent`), `crates/timefly/src/fly_camera.rs` and `crates/timefly/src/globe_flight.rs` (write `ThrottleLimits` after their steps), `crates/timefly/src/fly_camera.rs` (bounce re-arm under a throttle)
- Test: `crates/timefly/src/flight_input/tests.rs`, `crates/timefly/src/fly_camera.rs`

**Interfaces:**
- Consumes: `Throttles` (Task 3), `globe_max_cruise_multiple` (Task 1), `NavPhase`, `FlightView` (private to `flight_input`, stays so).
- Produces:
  - `pub(super) fn controls_handed_over(before: (FlightView, NavPhase), after: (FlightView, NavPhase)) -> bool` (`pub(super)`: `FlightView` is private to `flight_input`, and a wider signature trips `private_interfaces` under `-D warnings`): true when the view differs; or `after` is `Diving` and `before` is not; or `after` is `Hopping { lift >= 1.0, .. }` and `before` is not (a hop's full cover; `Hopping` beginning is **not** a handover); or `after` is `ChangingSnapshot` and `before` is not. A globe time change is none of these.
  - `#[derive(Resource, Clone, Copy, Debug, PartialEq)] pub(crate) struct ThrottleLimits { pub at_floor: bool, pub at_ceiling: bool, pub max_cruise: f32 }` (default: false, false, `CRUISE_RANGE.1`), written each frame by the active world's step: region `at_floor` when the step ended within 1 mm of `surface + FLY_CLEARANCE_M` while the climb axis was negative, `at_ceiling` false, `max_cruise` 4; globe `at_floor` at `GLOBE_MIN_ALTITUDE_KM`, `at_ceiling` at `GLOBE_MAX_ALTITUDE_KM`, `max_cruise = floor(globe_max_cruise_multiple(alt) × 4) / 4` (2.5 at 2,000 km, 1.0 at the top).
  - `pub(super) fn apply_limits(throttles: &mut Throttles, limits: ThrottleLimits)`: negative climb → 0 at the floor; positive climb → 0 at the ceiling; cruise clamped to `[-max_cruise.min(1.0), max_cruise]` (backward never reaches the cap; the lowered value persists: the clamp writes the throttle).
  - In `gather_intent`: before `throttle_step`, `stop()` when `controls_handed_over`, when a destination starts this frame, and every frame the view is `Uncontrolled` (keys ignored then); after it, `apply_limits` with last frame's limits.
  - Bounce re-arm (spec "Limits", the builder's call): `FlyState::pushing` clears once the fly is no longer in contact with the obstacle it bounced off (slid clear), not only when the keys stop pushing; under hold-to-fly the old rule is a special case.

- [ ] **Step 1: Write the failing tests**
  - `controls_handed_over` table test, one row per spec event: globe → dive; dive → region (view change); `Flying` → `Hopping { lift: 0.3 }` (false); `Hopping { lift: 0.9 }` → `Hopping { lift: 1.0 }` (true); `Flying` → `ChangingSnapshot` (true); region → globe climb-out (view change); `Globe` → `Globe` with a different era (false).
  - `throttle_keys_do_nothing_while_uncontrolled` (Review Focus 1): app test, `Navigation` in a hold phase (the flight-input tests' existing way of setting the phase), `Shift+↑` pressed for 1 s → `Throttles` both 0; back to `Flying` → still 0.
  - `a_dive_stops_the_throttles`: globe app, cruise 2 and climb −1, phase becomes `Diving` → both 0 next frame.
  - `a_destination_stops_the_throttles`: double-tap with cruise 2 → 0.
  - `apply_limits` cases: floor zeroes −1 climb, keeps +1; ceiling zeroes +1, keeps −1; `max_cruise = 2.5` clamps 4 → 2.5 and leaves −1; a later `max_cruise = 4` leaves 2.5 (persists).
  - `the_globe_cruise_clamps_to_the_cap_step`: globe app at 2,000 km with cruise set to 4 → after one frame `cruise() == 2.5`; climbed to `GLOBE_MAX_ALTITUDE_KM` → `1.0`.
  - `the_descent_throttle_zeroes_at_the_floor`: region app (the fly tests' flat-ground setup), climb −1 from 3 m AGL → reaches the floor and `climb() == 0` within 2 s.
  - `a_cruise_into_a_trunk_bounces_again_after_sliding_clear` (Review Focus 5): pure `fly_step` sequence with `z = -1` held throughout: bounce on a capsule, slide off its side, turn back into it → a second bounce is reported.
- [ ] **Step 2: Run them to check they fail.**
- [ ] **Step 3: Implement** per the Interfaces block.
- [ ] **Step 4: Run** `cargo test --locked --workspace`.
- [ ] **Step 5: Gate and commit** `feat: throttles stop at handovers, floors, ceilings and the globe's cap`.

### Task 5: Double-click sets a destination

**Files:**
- Modify: `crates/timefly/src/flight_input/touch.rs` (share the tap rules), `crates/timefly/src/flight_input/mod.rs`
- Test: `crates/timefly/src/flight_input/tests.rs`

**Interfaces:**
- Consumes: `TAP_RADIUS_PX` (10), `TAP_MAX_S` (0.25), `DOUBLE_TAP_RADIUS_PX` (30), `DOUBLE_TAP_MAX_S` (0.35) from `touch.rs`; `TargetWorld::pick`; the Task 4 destination-start `stop()`.
- Produces: `pub(super) struct Clicks` (last click position and time, current press start and travel) with `fn read(&mut self, left: &ButtonInput<MouseButton>, cursor: Option<Vec2>, now_s: f64, over_ui: bool) -> Option<Vec2>` returning a double-click position. A click = press and release within `TAP_MAX_S`, cursor travel under `TAP_RADIUS_PX`, not started over the UI (`PointerOverUi` / credits modal); the second within `DOUBLE_TAP_MAX_S` and `DOUBLE_TAP_RADIUS_PX` of the first. `gather_intent` treats its result exactly as `touch.double_tap` (same `can_target` and interruption rules; the clicks themselves do not count as interrupting, though today's `mouse_pressed` does: exclude a press that becomes part of a double-click).

- [ ] **Step 1: Write the failing tests** (pure on `Clicks`, plus one app test): `a_double_click_picks_a_spot`; `slow_clicks_do_not` (0.4 s apart); `far_clicks_do_not` (40 px apart); `a_dragged_click_does_not` (12 px travel); `a_long_press_does_not` (0.3 s held); `clicks_over_the_ui_do_not`; app: `a_double_click_flies_to_a_globe_spot_and_stops` mirroring `flight_input_double_tap_boosts_to_a_globe_spot_and_stops`.
- [ ] **Step 2: Run them to check they fail.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test --locked --workspace`.
- [ ] **Step 5: Gate and commit** `feat: double-click flies to a spot, as a double-tap does`.

### Task 6: The throttle HUD lines

**Files:**
- Create: `crates/timefly/src/ui/throttle.rs`
- Modify: `crates/timefly/src/ui/position.rs` (spawn order: the two lines between the readout and the rose), `crates/timefly/src/ui/mod.rs`, `crates/timefly/src/ui/fonts.rs` (coverage list), possibly `tools/fonts/fetch_and_subset.py` and the subset fonts

**Interfaces:**
- Consumes: `Throttles::cruise()` / `climb()` (Task 3), `FlyAltitude` (shown when the position readout shows).
- Produces: `pub fn multiple_text(value: f32) -> String` (`0.25` → `¼`, `0.5` → `½`, `0.75` → `¾`, `1.0` → `1`, `1.25` → `1¼`, `2.5` → `2½`, `4.0` → `4`; input on the ¼ grid, absolute value) and `pub fn throttle_line(name: &str, value: f32) -> String`: `"Cruise ▲ 1½×"`, `"Cruise ▼ ½×"` (backward), `"Cruise stopped"`; `"Climb ▲ 1×"`, `"Climb ▼ ¾×"`, `"Climb stopped"`. Refreshed with the altitude (every 500 ms) and immediately when a throttle changes.
- **Glyphs:** the UI subset (`AtkinsonHyperlegibleNext-Regular.subset.ttf`, 290 glyphs) has `¼ ½ ¾ ×` but **not** `▲` (U+25B2) or `▼` (U+25BC). First check the upstream font's cmap (`tools/fonts/fetch_and_subset.py --download-dir`, a download under 100 MB): if it has them, add both to `UNICODES`, re-subset, update `VERSIONS.txt`, and extend the glyph-coverage test; if not, draw the triangles as small UI nodes beside the text (the `DegreeText` precedent, memory `bevy-default-font-is-ascii`) and keep the text `"Cruise 1½×"`. Record which in the commit.

- [ ] **Step 1: Write the failing tests** — `multiple_text` for every ¼ step in `[-4, 4]` (absolute), parsed back to the value (property-test style: strip the glyphs, rebuild the number, compare exactly); `throttle_line` for each sign and zero for both names; the glyph-coverage test includes every character `throttle_line` can produce; an app test `the_throttle_lines_sit_above_the_compass` (the column's children order: altitude, place readout, cruise line, climb line, rose).
- [ ] **Step 2: Run them to check they fail.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test --locked --workspace`; render one `region_tour` shot and look at the HUD corner (memory `verify-the-visible-artefact-not-a-detector`).
- [ ] **Step 5: Gate and commit** `feat: cruise and climb readouts above the compass rose`.

### Task 6b: The readout in m/s and km/s (owner, 2026-11-30)

Replaces Task 6's `1½×` multiples with absolute speeds (spec "HUD", Units/Which speed/Format).

**Files:**
- Modify: `crates/timefly/src/ui/throttle.rs` (formatter, update system, tests), `crates/timefly/src/flight_input/throttle_rules.rs` or beside `ThrottleLimits` (a new resource), `crates/timefly/src/fly_camera.rs` and `crates/timefly/src/globe_flight.rs` (write it each frame, as they write `ThrottleLimits`), `crates/timefly/src/ui/fonts.rs` (coverage over the new strings)

**Interfaces:**
- Consumes: `Throttles` (Task 3), `ThrottleLimits` writers (Task 4), Task 6's rows and chevrons.
- Produces:
  - `#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)] pub struct ThrottleSpeeds { pub cruise_mps: f64, pub climb_mps: f64 }` (non-negative magnitudes, commanded): region `cruise = |cruise| × fly_speed(agl)`, `climb = |climb| × fly_speed(agl)`; globe `cruise = globe_speed_km_s(alt, |cruise|) × 1000`, `climb = |climb| × globe_speed_km_s(alt, 1.0) × 1000`. Written by the active world's step after it runs, with the throttle values it stepped with.
  - `pub fn speed_text(mps: f64) -> String`: `< 10` → one decimal + ` m/s`; `< 1000` (after rounding to whole) → whole + ` m/s`; else km/s: `< 10` → one decimal + ` km/s`, else whole with `,` thousands separators + ` km/s`. The unit is chosen on the rounded value (`999.7` → `1.0 km/s`; `9.96` → `10 m/s`; `9_996.0` → `10 km/s`).
  - `throttle_line(name, value, mps)`: `"Cruise 120 m/s"`, `"Climb 1,600 km/s"`, `"<Name> stopped"` when the throttle value is 0. The chevron rule is unchanged.

- [ ] **Step 1: Write the failing tests:** `speed_text` exact cases (`0.5 → "0.5 m/s"`, `2.0 → "2.0 m/s"`, `9.96 → "10 m/s"`, `120.4 → "120 m/s"`, `999.4 → "999 m/s"`, `999.7 → "1.0 km/s"`, `4_383.3 → "4.4 km/s"`, `9_996.0 → "10 km/s"`, `1_600_000.0 → "1,600 km/s"`); a property test parsing the text back (strip separators and unit, scale km/s × 1000) within half a unit of the last shown digit for every input in `[0.05, 5e7]` (memory: parse back, bound by the precision; no double rounding); `throttle_speeds_follow_the_height` (region app: cruise 1 at 100 m AGL → `cruise_mps == fly_speed(100)`; at 200 m → twice); `the_globe_speed_is_after_its_cap` (globe at 2,000 km with cruise 2.5 → `globe_speed_km_s(2000, 2.5) × 1000`); `the_line_reads_stopped_at_zero_throttle` (speed non-zero base, throttle 0 → `"Cruise stopped"`); update the existing line and column-order tests to the new strings; the font coverage test over `speed_text` for a sweep of values.
- [ ] **Step 2: Run them to check they fail.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test --locked --workspace`; render one region tour HUD shot with non-zero throttles (Task 6's hook) and one globe HUD shot if the tour has a globe step, and look at both.
- [ ] **Step 5: Gate and commit** `feat: the throttle readout in m/s and km/s`.

### Task 7: Docs and rulings

**Files:**
- Modify: `README.md` (Keyboard and mouse controls; the touch section's double-tap line gains "or double-click"), `crates/timefly/src/fly_camera.rs` and `crates/timefly/src/globe_flight.rs` module docs (controls paragraphs), `crates/timefly/src/flight_input/keyboard.rs` module doc, `docs/testing/m4/manual-checks.md` (a throttle check list: each key on Mac and on Windows/Linux, natively and in Chrome, where `Space`, `Shift+arrows` and `Option`/`Ctrl+arrows` must not scroll or select the page; Space; auto-stop after a dive and a hop; the floor; the globe cap; double-click), `ARCHITECTURE.md` (Input section: throttles in `flight_input`), `docs/superpowers/plans/2026-11-27-milestone-4-close-up-vegetation.md` appendix (F1's fast descent and ruling F-1's web `Q` superseded by this plan).

- [ ] **Step 1:** Write the README controls as the spec's key table in the README's style (one line per key group; `Backspace` and `[`/`]`, `Esc`, `F12` unchanged).
- [ ] **Step 2:** Update the module docs and the manual checks; grep for `Shift`, `boost`, `fast descent`, `Q`, `WASD`, `` `W` `` in `README.md`, `ARCHITECTURE.md`, `crates/timefly/src` docs and fix every stale mention (`rg -n "boost|fast descent|\bQ\b|WASD" README.md ARCHITECTURE.md crates/timefly/src`).
- [ ] **Step 3: Gate and commit** `docs: throttle flight keys`.

### Task 8: The scroll wheel climbs in regions too (owner, 2026-11-30)

**Files:** `crates/timefly/src/flight_input/mod.rs` (scroll gating), `crates/timefly/src/fly_camera.rs` (apply `scroll_lines` as climb in the region step), tests in `flight_input/tests` and `fly_camera.rs`; README controls line ("Over the globe, scroll…" → everywhere), the key strip spec already updated.

**Interfaces:** reuse `step_scroll` and `SCROLL_CLIMB_S_PER_LINE` (0.125, `globe_flight.rs`; move it to `flight_input` if both worlds need it). In the region, a scroll line is `SCROLL_CLIMB_S_PER_LINE` seconds of a 1× climb at `fly_speed(agl)` (scrolling up descends), added to the climb axis for the frame (the throttle's value unchanged), floored and subject to the ceiling and climb-out like the throttle. The gating stays: not over UI, not after a focus loss, not while the climb combo is held, not when Uncontrolled.

- [ ] **Step 1: Failing tests:** `scrolling_down_climbs_in_a_region` (region app, flat ground 100 m up, throttles 0, one scroll line down → the fly rises by `0.125 × fly_speed(100)` within 5 %, after the coast settles); `scrolling_up_descends_in_a_region_and_stops_at_the_floor`; `scrolling_adds_to_the_climb_throttle_without_changing_it` (climb 1 + scroll down → faster climb that frame, `Throttles::climb()` still 1); `scrolling_over_the_slider_does_not_climb` (pointer over UI).
- [ ] **Step 2: Run them to check they fail.** **Step 3: Implement.** **Step 4:** `cargo test --locked --workspace`. **Step 5:** gate, commit `feat: the scroll wheel climbs in regions too`.

## Appendix: execution record (2026-11-30)

Run subagent-driven on `m4-close-up-vegetation`, f12e252..78cf924. Final whole-branch review: ready with fixes; its fix wave (32f9599) addressed all seven findings; Task 8 (scroll in regions) was added afterwards with its own review.

### Rulings

- held time for a throttle combo is the sum of dt over every frame the combo is active, the activating frame included; a repeat fires each time held time crosses 0.4 + k·0.2 — the plan's own tests (holding_repeats, hitch) only agree under this reading — if wrong, the first repeat comes one frame early (≤ 1/60 s).
- the handover edge is computed in flight_input from (FlightView, NavPhase) before/after, not emitted by navigation — it is still one hook with the phase as its only input; the spec's "navigation reports" names the source of truth, not the module — cost if wrong: a move of one pure function.
- T4's uncontrolled-phase app test may insert/modify the Navigation resource directly if flight_input tests have no existing phase setter, or test gather's rule through a pure helper — the behaviour, not the harness, is the requirement — cost: none.
- globe cap at GLOBE_MAX_ALTITUDE_KM is 1.0× (floor(1.2066×4)/4), not the spec's "1¼×" — the spec's 1¼× is the cap's raw multiple and its own rule says "largest whole step the cap allows" — cost if wrong: the top step reads 1× instead of 1¼×.
- round 2's scoped re-review was done by the controller reading the 8-line markdown diff against the built facts (all match), not a subagent — a docs-only paragraph fully visible in the diff — cost if wrong: a wording slip in a manual check.

### Deferred minors

- Task 2: minor (deferred): journey driver now in Update with no order vs RegionSystems/FlyState writers — up to a frame of input skew in a measured bench; add .before(RegionSystems) (final review: triage, likely fix).
- Task 2: minor (deferred): driver leaves gathered device movement when want is None (old code forced keys released) — a real key/touch leaks into a windowed bench's Diving/Emerging; set FlightAxes::default() (final review: triage, likely fix).
- Task 2: minor (deferred): region_tour apply_drive adds to gathered movement instead of writing it; tour still presses LEAVE_KEY; module doc may still say scripted keys.
- Task 3: minor (deferred): Space marks inactive holds Spent → a Shift+↑ released on the Space frame and re-pressed next frame gives no step; fix: inactive → Released, two-frame test.
- Task 3: minor (deferred): duplicate test helpers hold/hold_with in flight_input/tests.rs; fly_camera `held` helper hard-codes mac=true without a comment.
- Task 4: minor (deferred): proptest re-bounce invariant mirrors heads_into (fly_camera.rs:1937) — independent term suggested.
- Task 4: minor (deferred): region at_floor keys on combined move_local.y, so an upward touch pan at the floor keeps a −1 climb on the HUD for the pan's frames.
- Task 4: minor (deferred): limits written only by the world that stepped — first frame after a swap uses the other world's limits (one key step at most).
- Task 5: minor (deferred): clicks.rs:72-73 leaves `last` set when the cursor is outside the window at release; tests/clicks.rs:416 wrong comment ("release was too late"); mod clicks; placement cosmetic; app test covers globe only (no region/ground, PointerOverUi, credits at system level); a jittered click turns the view ~0.5° (pre-existing, no dead zone).
- Task 5: minor (deferred): test helper alias Vec3Flight misnamed; normal-path jitter test is a guard only.
- Task 6: minor (deferred): Throttles::is_changed fires on any ResMut access (CPU only); off-grid value would show "0×" with a chevron (defend in multiple_text); redundant Without<ThrottleRow>; DegreeText precedent absent (plan's pointer was wrong).
- Task 6: minor (deferred): TIMEFLY_TOUR_THROTTLES accepts NaN/inf (debug hook); env read after app build.
- Task 6b: minor (deferred): add the half cases (0.05→"0.1 m/s", 9.95→"10 m/s", 999.5→"1.0 km/s", 9,950→"10 km/s") to speeds_read_as_the_brief_says; ThrottleSpeeds not written while region controls are withheld (throttles are stopped then, so the line reads "stopped"); a non-zero throttle under 0.05 m/s would read "0.0 m/s" (floor "<0.1 m/s"); #[expect] above doc comment, long doc line.
- Task 7: minor (deferred): chrome-bench "handover commit" wording at lines 9/12/16/181/185 vs the build checks; README says HUD "above the compass" (it is between lat/long and the rose — acceptable shorthand); bench/region/path.rs comments still say "boosted cruise" (4x, real); line wrap in chrome-bench.
- Final: minor (deferred): at_floor tolerance is 1 mm per step — the slowest descent (¼ × 2 m/s = 0.5 m/s) moves < 1 mm per frame only above 500 fps (uncapped), where a slow descent near the ground could zero early; scale the tolerance with dt if it ever shows.
- Final: minor (deferred): spec's globe-top sentence says "about 1¼×, a little under it" (reword "just under 1¼×", wrap); fix-2 test could pass via an early return; fix-3 test checks only the end state.
- Task 8: minor (deferred): HUD throttle line can read opposite to motion during a scroll burst (scroll not in readout; additive per spec); scrolling_down_climbs tolerance 5% may be tight (use 10% or integrate); at_floor uses pre-clamp m.y (same sign).
- Task 8: minor (deferred): the scroll-heavy property's contact guard counts non-scroll steps too (count contacts on/after scroll steps).
