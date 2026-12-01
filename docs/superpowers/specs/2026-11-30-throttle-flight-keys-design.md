# Throttle flight keys: design

Owner decisions, 2026-11-30. Replaces the hold-to-fly keyboard controls on every desktop platform,
natively and in the browser, on the globe and in regions.

## Intent

A fly is always moving. Holding keys to keep moving fights that, and today's scheme mixes
modifiers for turning and moving: `Shift+←/→` strafes while plain `←/→` turns, and `Shift` with a
direction boosts or fast-descends. The new scheme sets the fly going and leaves the hands free to
steer: **two throttles** keep their speed with no key held, plain arrows only steer, and modifiers
only ever change speed.

**Goals**

- Constant motion by default once the player sets a speed; turning while cruising needs no
  modifier.
- One control scheme everywhere: globe and region, native and web, Mac and Windows/Linux (each
  with its own altitude modifier).
- A player who loses track can always stop: one key zeroes both throttles.

**Non-goals**

- Touch, the mouse drag (turn and tilt) and the scroll wheel are unchanged, apart from the
  double-click below. Touch keeps its hold-to-move gestures; it has no throttles.
- Inertia or eased acceleration between throttle steps (option for later, as an easing on the
  throttle value, see Approaches).
- Rebindable keys.

**Anti-goals** (a failure even if it works)

- The fly cruising off on its own: when a region appears, after a hop or after any hold, it must
  be still.
- The HUD showing a speed that is not happening (a descent at the floor, a climb at a ceiling).
- A key chord the browser or the OS takes first (closing the tab, switching Spaces).

## The keys

| Keys | Action |
|---|---|
| `←` / `→` | Turn the fly and camera (as today's plain arrows). |
| `↑` / `↓` | Pitch the view (as the mouse drag's vertical tilt: the view, not the flight path). |
| `Shift+↑` / `Shift+↓` | Step the **cruise throttle** (forward/backward) up or down. Below zero it cruises backward. |
| altitude modifier `+↑` / `+↓` | Step the **climb throttle** (climb/descent) up or down. |
| `Shift+←` / `Shift+→` | Strafe while held (momentary, not a throttle). |
| `Space` | Stop both throttles at once (the failsafe). |
| `Backspace` | Leave the region / call off a dive (unchanged, `LEAVE_KEY`). |

- **Altitude modifier:** `Option`/`Alt` on a Mac (native and browser: `Ctrl+arrows` is Mission
  Control and Spaces), `Ctrl` on Windows and Linux (native and browser: with only the arrows,
  `Ctrl` reaches no browser shortcut the page cannot take; ruling F-1's problem was `Ctrl+W`).
  Platform detection stays `platform_is_mac()` (`navigator.platform` on the web).
- **Removed:** `W` `A` `S` `D`, `E`, `Q`, `Space` as climb, the boost (`Shift` with forward), F1's
  fast descent (`Shift` with a descend key) and ruling F-1's web `Q`. No boost key: the top
  throttle steps take its place.
- In the browser the page takes `Space`, `Shift+arrows`, `Option/Ctrl+arrows` and the arrows from
  the browser (no scrolling or text selection), as it does keys today.

## Throttles

Each throttle is a **multiple of the fly's current height-scaled speed** (`fly_speed(agl)` in a
region, the globe's altitude-scaled speed on the globe), so a step feels the same at every height,
as speed does today.

| Throttle | Range | Step |
|---|---|---|
| Cruise | −1× … +4× | ¼× |
| Climb | −4× … +1× | ¼× |

- +1× cruise is today's held `↑`; +4× is today's boost. −4× climb is F1's fast descent; +1× is
  today's held climb (the ceiling's easing still applies).
- **Stepping:** a press moves one step. Held for 0.4 s, it repeats a step every 0.2 s, timed on
  the frame clock (`FlightIntent.dt_s`), never the OS key repeat (which differs by platform and
  user setting). The value clamps at the range ends.
- **Strafe** is momentary: `Shift+←/→` adds a sideways 1× while held, as `Shift+←/→` does today.
  Strafing with the cruise throttle running moves diagonally, no faster than the larger of the two
  (today's "diagonals are no faster than a single key" rule, extended to the 4× range).
- **Cruise and climb are independent** (controller's call, builder check Q3): the horizontal
  speed (cruise with strafe) and the vertical speed (climb) are each their own multiple, never
  normalised together, so "Cruise 4×, Climb 1×" happens as the HUD shows. Today the region
  normalises all three axes together in `fly_wish`; that changes, with its property tests. The
  globe and F1-R1 already keep vertical separate.

*Builder's calls marked as such: these step sizes, ranges and repeat timings are the controller's
proposal; tune them by feel and record the values in the plan.*

## Stopping on their own

Both throttles go to **zero whenever the game takes the controls or the world changes**:

- a dive begins (on the globe, descending to `DIVE_ALTITUDE_KM` starts one, so a descent throttle
  carries the fly into a dive and stops there);
- a cloud hold (a dive generating, a snapshot change waiting, a hop holding for its neighbour);
- a hop reaching full cloud cover (controller's call, builder check Q1). Not when `Hopping`
  begins: that is at the preload distance, 50 km or more before the edge, and zeroing there would
  stop the fly short of the edge so no cruising hop ever completed. Every hop passes through full
  cover at the edge before its swap, held or not;
- a snapshot change in a region (`ChangingSnapshot`, a cloud hold). On the globe a time change
  takes no controls (the globe just redraws), so the throttles keep running (controller's call,
  builder check Q4);
- a double-tap destination starting (the destination flight takes the controls; controller's
  call, builder check Q5);
- a swap either way, region → globe (including climbing to `CLIMB_OUT_M` or `Backspace`) and
  globe → region (the region appears with the fly still).

The rule is one hook: navigation reports a "controls handed over" edge each frame (a change of
`flight_view`, a hop's full cover, a region snapshot change, a destination starting), and the
throttle state zeroes on it. A fixture-style
test drives each listed event and checks both throttles read zero after it.

**Scroll wheel in regions too** (owner, 2026-11-30, for consistency): the wheel climbs and
descends in a region exactly as on the globe — scrolling up descends, down climbs, each line
`SCROLL_CLIMB_S_PER_LINE` (0.125 s) of a 1× climb at the current height, with the same coasting
(`step_scroll`). It adds to the climb throttle for that frame and never changes the throttle's
setting; the floor and the climb-out height apply as to the throttle. Scrolling over the UI (the
time slider) still goes to the UI.

**Scroll wheel and double-tap** (controller's call, builder check Q5): today `gather_intent`
turns the wheel off while a vertical key is held, and cancels a destination on any non-zero key
input. Both now key off **key presses**, not throttle values: a running climb throttle leaves the
wheel working (its motion adds to the throttle's for that frame and leaves the throttle as set),
and a throttle or steering key press cancels a destination, while a throttle merely running does
not (it was zeroed when the destination started).

**Double-click = double-tap** (owner, 2026-11-30): a left-button double-click on the globe or the
ground sets a destination exactly as a touch double-tap does (`Destination`, the same flight to it
at the existing destination speed, the same cancel rules). It uses the touch rules' own limits,
not the OS double-click setting (as the throttles ignore the OS key repeat): each click a press
and release within `TAP_MAX_S` (0.25 s) moving under `TAP_RADIUS_PX` (10 px), so a drag never
counts; the second within `DOUBLE_TAP_MAX_S` (0.35 s) and `DOUBLE_TAP_RADIUS_PX` (30 px) of the
first. Clicks on the UI (the HUD buttons, the time slider, the credits) never count
(`PointerOverUi`, `BlocksCamera`). A click that does not move turns nothing, as today, so the
drag and the double-click share the left button without clashing. A test drives click sequences: a double-click sets the destination; slow, far,
dragged or UI clicks do not.

## Limits

- **Floor:** when the fly sits at its floor and the climb throttle is negative, the climb throttle
  zeroes (region: the step itself was asked to descend and went no lower, which covers the drawn
  surface plus `FLY_CLEARANCE_M`, water, and resting on a boulder or a trunk's top; the globe's
  floor is the dive, covered above). The HUD never shows a descent that is not happening.
- **Ceiling:** in a region, climbing reaches `CLIMB_OUT_M` and swaps to the globe, which zeroes the
  throttles. On the globe, at its maximum altitude (`GLOBE_MAX_ALTITUDE_KM`) a positive climb
  throttle zeroes.
- **The globe's speed cap** (owner, 2026-11-30: clamp). The globe caps travel at
  `GLOBE_MAX_TURN_DEG_PER_S` (30° of arc per second, `globe_speed_km_s`), which allows at most
  about 2¾× cruise at `DIVE_ALTITUDE_KM`, 1¾× at 4,000 km and 1¼× at `GLOBE_MAX_ALTITUDE_KM`
  (the cap's raw multiple there is about 1¼×, a little under it, so the clamped top step is 1×,
  per the "largest whole step" rule). On the globe the cruise throttle is clamped, every frame, to the largest whole step (¼×) the cap
  allows at the current altitude, both ways (backward too): stepping up stops there, and climbing
  while cruising fast lowers the setting, which stays lowered on the way back down. The HUD
  therefore always shows the speed that is happening, and every step pressed changes it. The cap
  itself is unchanged.
- **Obstacles and edges:** cruising into a trunk or boulder slides along it (the existing bounce
  and slide). With the throttle held "pushing" forever, ruling R11-2's "a further bounce waits until
  the keys stop pushing into it" would never re-arm: the builder must decide what counts as
  pushing under a throttle (proposal: the push re-arms once the fly has slid clear of the
  obstacle). Cruising out of the region's edge starts a hop, which zeroes the throttles.

## HUD

> **Changed (owner, 2026-12-01): the HUD reads measured speeds.** The two lines now show the
> fly's measured speed (forward along its heading and vertical, signed, smoothed over about
> 0.3 s, "stopped" below 0.1 m/s), whatever moves it (throttles, scroll, benches, dives, hops),
> instead of the commanded speeds below; the chevron follows the measured direction and the
> lines refresh on the 0.5 s tick only. `ThrottleSpeeds` is gone. See
> `docs/superpowers/specs/2026-12-01-journey-banner-and-measured-speeds-design.md`, "Measured
> speeds". The format and words below are unchanged.

Two lines in the HUD's top-left column, directly above the compass rose (between the
latitude/longitude readout and the rose), refreshed with the altitude:

```
1,240 m
22.87° N  71.42° E
Cruise ▲ 120 m/s      ("Cruise ▼ 30 m/s" backward, "Cruise stopped" at zero)
Climb ▼ 45 m/s        ("Climb ▲ 1,600 km/s" on the globe, "Climb stopped")
   [compass rose]
```

- **Units** (owner, 2026-11-30, replacing the first draft's `1½×` multiples): the speed the
  throttle asks for at the fly's current height, in m/s, switching to km/s at 1,000 m/s. A
  throttle step stays a ¼ multiple of the height-scaled speed; only the readout is absolute, so it
  changes as the fly climbs or descends with no key pressed (a speedometer, refreshed twice a
  second and whenever a throttle changes).
- **Which speed:** commanded, not measured. Cruise = |cruise| × the base speed at the current
  height (region `fly_speed(agl)`; globe `globe_speed_km_s(altitude, |cruise|)`, after its cap);
  climb = |climb| × the base speed (globe: × `globe_speed_km_s(altitude, 1.0)`). It reads zero
  exactly when the throttle is zero ("stopped"), and the limits zero the throttle when its speed
  is not happening. Strafe is not shown.
- **Format:** under 10 m/s one decimal (`0.5 m/s`, `2.0 m/s`); 10 to 999 m/s whole (`120 m/s`);
  from 1,000 m/s in km/s, one decimal under 10 km/s (`4.4 km/s`), whole with thousands separators
  from 10 km/s (`1,600 km/s`). The unit is chosen on the rounded value, so 999.7 m/s reads
  `1.0 km/s`, never `1,000 m/s`.
- The direction is the arrow beside the text (the font has no ▲/▼: a drawn chevron, up for
  forward and climb, down for backward and descent, hidden when stopped).

Shown on the globe and in regions, whenever the position readout shows. The UI font must cover
every character the readout can produce (the glyph-coverage test).

## Architecture (approach A, chosen)

- **`flight_input`** gains a `Throttles` state (cruise, climb, and each key's hold timer) and a
  pure step: `(Throttles, this frame's key presses/releases and held keys, dt, platform table) →
  (Throttles, FlightAxes)`. `FlightAxes.move_local.z` carries the cruise multiple, `.y` the climb
  multiple, `.x` the strafe; `boost` and `fast_descent` go away. `keys_to_input` is replaced by it.
- **The flight models** (`fly_camera::fly_step`, `globe_flight::globe_input`) accept multiples
  beyond 1 in place of `boost`; the clamp to the unit cube becomes the throttle ranges. Their other
  rules (clearance, substeps, obstacles, ceiling easing) are unchanged.
- **Navigation** emits the handover edge; `flight_input` zeroes the throttles on it, and applies
  the floor/ceiling limits from the flight models' reported state (at floor, at ceiling).
- **Benches** keep writing `FlightIntent` directly and never see the throttles.
- **Tests:**
  - the pure binding test: key-event sequences on the Mac and on the Windows/Linux table,
    checking the throttle values and `FlightAxes` after each (steps, repeat by time held, clamps,
    `Space`, strafe on top of cruise, the right modifier per table, a removed key doing nothing);
  - the auto-stop test above, one case per event;
  - the floor/ceiling zeroing;
  - the HUD formatter (each sign, zero, the fractions);
  - existing flight-model property tests updated for the new ranges (the fast-descent tests become
    −4× climb tests).
- **Docs:** README's controls section, `fly_camera` and `globe_flight` module docs, the manual
  checks.

## Approaches considered

- **A. Throttles in the input layer (chosen).** One state, one key table, both worlds read it; the
  flight models barely change; the binding test is pure; auto-stop is one hook. Easing can be
  added later on the throttle value.
- **B. Throttles inside each flight model** as persistent velocity. Real inertia, but duplicates
  the logic in two models, changes both pure steps and their property tests, scatters auto-stop,
  and makes the binding test step a flight model. Rejected.

## Left to the builder

- The exact step sizes, ranges and repeat timings (proposal above), recorded in the plan.
- How "pushing" re-arms a bounce under a throttle (proposal above).
- Where the handover edge is computed (a `NavPhase` transition check is the likely place).
- The milestone: this lands on the M4 branch. The owner decided afterwards to run the Chrome
  bench on the branch tip after this plan's final review, not on `7c18236`.
