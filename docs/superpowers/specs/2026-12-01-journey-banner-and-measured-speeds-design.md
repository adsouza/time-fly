# Journey bench banner and measured HUD speeds: design

Owner requests and decisions, 2026-12-01, after a Firefox journey bench run of `22b2f7f`.

## Intent

1. **The journey bench shows nothing on screen.** Its summary says `result: PASS` in the log, but
   the page never says so, unlike the region and low-flight benches, which end on a banner
   (`Region bench finished: PASS`). The owner watching a run should see where it is and how it
   ended without opening the console.
2. **The HUD's speed lines read "Cruise stopped" and "Climb stopped" while the fly moves.** They
   show what the throttle keys command (`ThrottleSpeeds`, the throttle × the speed at that
   height), so anything else that moves the fly reads "stopped": the benches (they drive
   `FlightIntent` directly), the scroll wheel, dives, hops, emerging, double-click flights.
   Owner's decision: **show the measured speed** ("Measured speed", chosen over "commanded by any
   source" and "throttle plus measured").
3. **The bench doc says the journey bench takes 5 minutes.** The run took 7 min 5 s (432 s with
   loading; journeys of 77 to 92 s). Correct it.

## Goals and non-goals

- The journey bench gets the region bench's banner: same panel, place and style.
- The HUD's two lines say how fast the fly actually moves, in every mode, in the existing words
  and units (`Cruise 120 m/s`, `Climb 1.6 km/s`, `… stopped`), with the chevron pointing the way
  it actually moves.
- Not a redesign of the HUD, the throttles or the benches. The throttle keys and their steps are
  unchanged.

## The banner (owner approved the proposal)

- Shared with the region bench: one panel (top centre, about 55% black, bold 20 px headline,
  optional 14 px second line, `Pickable::IGNORE`, `GlobalZIndex(10)`), so the two cannot drift.
- Headline while running: `<route> · journey <k> of <n>` (for example `Andes · journey 1 of 5`);
  before the first journey `Waiting for the globe`.
- Second line, the phase: `Globe flight` (the approach), `Dive`, `Flying out` (the leg before
  the first hop), `Hop 1`, `Hop 2` (each hop's leg: from the hop's start until the next one or
  the climb), `Climbing out`, `Back on the globe` (resting).
- At the end: `Journey bench finished: PASS` or `… FAIL`, no second line; it says the summary's
  result (`passed`).
- Exists only with the journey bench plugin; logs each change as the region banner does.
- *Builder's call (Claude):* the exact phase boundaries, as long as each label is true while
  shown.

## Measured speeds (owner chose "measured")

- **Cruise** = the fly's speed along its heading, horizontally: positive forward, negative
  backward (down chevron). **Climb** = its vertical speed: positive up, negative down. Strafing
  alone moves neither line (as today; strafing has no HUD line).
- Measured from the fly's position in its own world each frame (the region's local metres; on
  the globe its point on the sphere and altitude), over `Time<Real>`, never the commanded
  numbers.
- **Smoothed** so the number is readable (*Claude's call:* an exponential average, time constant
  about 0.3 s), and the text keeps the existing 0.5 s refresh.
- **Stopped** below a small threshold (*Claude's call:* 0.1 m/s), so a hovering fly reads
  `stopped` and the hover bob (drawn only, not moved) never shows.
- **Jumps are not speeds:** a frame across a world change (globe to region and back), a hop's
  swap to the neighbour, or a render-origin recentre must not spike the readout (*Claude's
  call:* skip any frame whose step is a coordinate change, and any step over a plausible bound;
  the readout keeps its last smoothed value for that frame).
- Every mode reads true: throttles, scroll, benches, dives, hops, emerging, climbs,
  double-click flights, a descent resting on the floor (`Climb stopped`).
- The throttle state still drives the throttles; only the HUD readout changes source.
  `ThrottleSpeeds` stays only if something other than the HUD needs it, otherwise it goes.

## Constraints

- Bevy 0.20.1; the same fonts (every character covered).
- The anti-goal of the throttle spec stays: the HUD never shows a speed that is not happening.
- Tests: the banner's text at every stage and at the end (both results); an app test that the
  finished banner shows the summary's result; measured speeds for a forward, backward, climbing
  and descending fly, a hovering fly (stopped), a scroll climb, a bench-driven move, and a swap
  or world change (no spike).
- Docs: `docs/testing/m4/chrome-bench.md` (the journey run takes about 7 minutes; the banner),
  the throttle checks in `docs/testing/m4/manual-checks.md` (the HUD now reads the fly's real
  speed: a dive shows its descent; `Space` reads stopped once the fly has stopped), README and
  ARCHITECTURE lines on the readout, and a dated change note in
  `docs/superpowers/specs/2026-11-30-throttle-flight-keys-design.md`.

## Accelerated descent into each region (owner, 2026-12-01)

"The benches should use accelerated descents when they enter each region (from the globe) at the
top." Only the journey bench enters regions from the top: it emerges about 230 km up and holds a
1x descent in place to `CRUISE_AGL_M` (20 km) before flying out, about 21 s per journey at the
10 km/s cap (the region and low-flight benches place the fly at their path's start, with no
descent). It now holds the throttle's fastest descent, `CLIMB_RANGE`'s floor (-4x), a player's
own fastest way down, tapering to -1x over the last 7.5 km (the multiple is the distance to
`CRUISE_AGL_M` over a quarter second of the speed cap, between 1 and 4) so that a 250 ms frame,
Bevy's cap, cannot end under the cap's height of 12.5 km and slow the fly-out. The descent takes
about 5.6 s (at 60 and 30 fps) and the run about a minute and a half less. Everything after the descent (the fly-out, hops, climb, gates) is unchanged; the descent's
frames still count as flight frames, so a hitch from the faster LOD refinement shows in the
gates rather than hiding.

## Approaches considered (HUD)

- **Measured speed (chosen):** true in every mode by construction; needs smoothing and jump
  guards.
- **Commanded, any source:** count bench and scroll input as commands; dives, hops and blocked
  moves would still read wrong.
- **Throttle plus measured:** both numbers; longer lines in a HUD the owner keeps concise.
