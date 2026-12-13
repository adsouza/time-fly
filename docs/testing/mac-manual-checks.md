# Manual checks on the Mac

For the final pre-M5 build, start with the [three owner sessions](pre-m5.md).

Checks that need a person at the screen: native dialogs, clicks, Finder. Everything else is in
`cargo test -p timefly` (unit tests and `tests/crash_flow.rs`).

Run cargo with rustup's toolchain (see `docs/dev/build-disk.md`):

```sh
export PATH="/opt/homebrew/opt/rustup/bin:$PATH"
```

Sessions go to `~/Library/Logs/Time Fly/`. To keep these checks out of your real logs, run them
with `TIMEFLY_LOG_DIR=/tmp/timefly-checks` set on every command (then **Show log** points there).

## Run of 2026-11-23

Checks 1-4 and 6-10 were run on the Mac by Claude with computer-use, plus the owner at the screen
for two **Not now** answers. Ticked boxes passed. Check 5 (web) was not rerun: the owner ran it
at the end of M2. Still open, and why:

- **4, attaching `crash.txt`:** uploads the file to GitHub, so left to the owner.
- **7, drag direction and crossfade jitter, and 8, smooth scrubbing:** synthetic mouse events
  carry unreliable deltas (drags came out inverted), so drag direction and feel need a real mouse
  or trackpad.
- **7, zoom limits:** zooming out stops at a small, clear globe. Zooming in stopped at 1.15 Earth
  radii, where the globe overfills the 45° view (only terrain is visible). M3 later replaced that orbit limit with continuous flight.

Found along the way:

- The overlay wraps the `crash.txt` path at the hyphen in `timefly-`, splitting the path.
- The dialog only shows `~` for paths under home; with `TIMEFLY_LOG_DIR=/tmp/...` it shows `/tmp`.

## Crash notice (Task 2)

Already verified automatically (2026-11-22, from session files and logs, no clicks): each probe
records the right outcome, and the next launch prints the notice to stderr and picks the right
route (system dialog for a crash before the first frame, in-game overlay otherwise). What is left
is how the notices look and what the buttons do.

### 1. Crash before the first frame: system dialog

- [x] `cargo run -p timefly -- --diagnostics-probe=panic` exits with a panic and prints
      "A crash report is saved at …/crash.txt".
- [x] `cargo run -p timefly` shows a system dialog **before** the game window, with the notice
      text, the `crash.txt` path (home shown as `~`) and the buttons **Show log** and **Not now**.
- [x] **Show log** reveals `crash.txt` in Finder, then the game window opens.
- [x] Quit the game with **Cmd+Q** and run `cargo run -p timefly` again: no dialog, no overlay.
      (Cmd+Q ends the app without `App::run()` returning; `EndOnTeardown` records it clean.)
- [x] Repeat the probe and answer **Not now**: the game opens, and the next launch after that
      shows nothing.

### 2. Crash after the first frame: in-game overlay

- [x] `cargo run -p timefly -- --diagnostics-probe=panic-after-frame` opens a window, renders,
      then exits with a panic.
- [x] `cargo run -p timefly` opens the game window with no system dialog, and after the first
      frame shows a dark overlay with the notice text, the `crash.txt` path and the buttons
      **Show log**, **Report problem** and **Dismiss**. The text is readable and the buttons
      respond to the mouse.
- [x] **Show log** reveals `crash.txt` in Finder. The overlay stays.
- [x] **Dismiss** removes the overlay.
- [x] Quit and relaunch: no notice.

### 3. Abort: notice points at the session log

- [x] `cargo run -p timefly -- --diagnostics-probe=abort` ends with "Abort trap".
- [x] `cargo run -p timefly` shows the system dialog with a path ending in `session.log`
      (there is no crash report for an abort). **Show log** reveals `session.log`.

### 4. Report problem (after the first push to GitHub)

The issue form (`.github/ISSUE_TEMPLATE/crash_report.yml`) only exists on GitHub once this
branch is pushed, so do this after Task 11's first push.

- [x] Create the `crash` label once (GitHub applies it only if it exists):
      `gh label create crash --description "Time Fly didn't close normally"`.
- [x] Repeat check 2 and click **Report problem**: the browser opens the "Crash report" form with
      the title `Crash report <session id>`, the session ID and the OS and graphics card filled in.
- [ ] Drag `crash.txt` (from **Show log**) into the Log box: GitHub attaches it.

### 5. Web (the controller runs these in a browser)

Build and serve from `crates/timefly` (wasm-server-runner serves `./assets` from the current
directory; from the repo root every asset 404s):
`cd crates/timefly && cargo run --profile web-release -p timefly --target wasm32-unknown-unknown`,
then open the printed URL (`http://127.0.0.1:1334`).

- [ ] Open the `wasm-server-runner` URL with `?diagnostics-probe=panic`; the console shows the
      panic.
- [ ] Reload without the query: an HTML overlay with **Download log**, **Report problem** and
      **Dismiss** appears before the canvas renders.
- [ ] **Download log** saves `timefly-<session id>.log` containing the crash report and the
      recent events.
- [ ] After any button, the next reload shows nothing.
- [ ] `localStorage` holds at most three sessions (`timefly.sessions`).

## Globe, time slider, camera and credits (Task 10)

Already verified automatically (2026-11-22): the slider mapping, thumb sync, idle fade, Esc
toggle, orbit step and zoom limits are unit tests; the scrub bench drove the full range both
ways on Metal and screenshots of the UI are in [the UI archive](https://github.com/adsouza/time-fly-data/tree/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/globe-m1/ui). What is left is how
it feels with a real mouse and keyboard. Run `cargo run --release -p timefly`.

### 6. Loading overlay

- [x] On launch the window shows "Loading Earth's history..." on a dark background, and it stays
      until the globe appears (no half-drawn globe or blank frame between them).
- [x] With the data missing (rename `crates/timefly/assets/data/globe/manifest.json` for one
      run, then rename it back) the overlay shows "Time Fly could not show the globe." and the
      reason, instead of loading forever.

### 7. Globe flight

- [ ] Drag to turn the dragonfly and tilt the view. Through the 26–30 ka crossfade, both
      terrain layers move together. Starting a drag on the slider scrubs time.
- [ ] Scroll down to descend into the cloud and scroll up to climb. Check polar flight
      and the framing at maximum height with the M3 flight checks.

### 8. Time slider and keys

- [x] The slider runs along the bottom with 16 px gutters; the left end reads "540 Ma", the right
      end "Present", and the label above shows the age (e.g. "21 thousand years ago").
- [ ] Drag the thumb from right to left and back: the globe changes smoothly through the ice
      age, the bridge crossfade (26-30 ka) and deep time, in both directions, with no frozen
      frames.
- [x] Clicking on the track jumps the thumb there.
- [x] `[` steps to the next older snapshot and `]` to the next younger one; the thumb and the
      label follow.

### 9. Idle fade

- [x] Leave the mouse and keyboard alone: after about 3 s the slider and label fade to about
      30% opacity.
- [x] Hovering the slider, pressing a key, scrolling or clicking brings them back to full
      opacity at once.

### 10. Credits

- [x] `Esc` opens the credits over the globe; they list the PaleoDEMs and plate model
      (Scotese & Wright 2018, CC BY 4.0), ICE-6G_C (Argus et al. 2014, Peltier et al. 2015) and
      the sea-level stack (Spratt & Lisiecki 2016, NOAA NCEI).
- [x] The scroll wheel scrolls the credits (and does not zoom the globe while they are open).
- [x] `Esc` again closes them.

## Regions: entering, flying, snapshots and leaving (M2 Task 9)

Run the game normally (`cargo run -p timefly`, or the release build). Wait for the globe.

### 11–12. Entering, flying, crossing an edge and leaving

- [ ] Descend through the cloud into a region. At full cruise, skim a ridge and cross water.
      Full descent stops at the ground or on a boulder. The camera stays above the surface.
- [ ] Cross an edge at cruise. The neighbour comes into view as the cloud clears and the fly
      eases back to its previous height. Try full descent on the return and check it responds.
- [ ] Use `Backspace` to climb back to the globe. The location and heading match.
      The native and Chrome sessions cover the region bench and its memory cycles.

### 13. A snapshot change keeps the place

- [ ] Enter the Alps at 10 ka with `--region=46.5,10,10000`. Fly to a recognisable valley or peak.
- [ ] Press `[`: the view fades out, holds while the region regenerates, and fades back in at
      21 ka over the same place (the same ridges and valleys), at about the same height above
      the ground, facing the same way.
- [ ] The same at 63° N, 15° E (central Sweden): from 10 ka to 21 ka the ground rises about
      1.9 km onto the ice sheet, and the camera rises with it rather than ending up inside the
      ice.
- [ ] Drag the slider while in the region: the label shows the snapshot it will land on, the
      region does not change during the drag, and on release it changes once, to that
      snapshot. Releasing on the snapshot already shown changes nothing.
- [ ] Changing to an era where the crust under the camera does not exist (for example from a
      present-day region over a young ocean floor to 250 Ma) fades back to the globe at the new
      age instead of showing a blank or stale region.

### 14. The "Descending..." caption

- [ ] Entering a region that generates quickly shows no caption at all.
- [ ] When generation takes more than a second (the first region of a session, a deep-time era,
      or the web build), "Descending..." appears in the middle of the screen after about a
      second and disappears when the view fades in.
- [ ] Press `Backspace` while "Descending..." shows: the descent is cancelled, the caption
      goes, and the globe stays usable.
