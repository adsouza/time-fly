# Milestone 4: manual checks for the owner

For the final pre-M5 build, start with the [three owner sessions](../pre-m5.md).

These are the checks only a person at the screen can make: the renders the tasks saved, the
places to fly to, and the look-pass items the reviews left open. Everything else is covered by
`cargo test --workspace`, `region_gpu -- --ignored`, the real-data tests and the benches
(`performance.md` in this folder; `chrome-bench.md` for the Chrome run and the shown-window native
runs). Design: `docs/superpowers/specs/2026-11-27-milestone-4-close-up-vegetation-design.md` §7.

Run the game from a checkout that has the baked data (`crates/timefly/assets/data`, the main
checkout), with rustup's toolchain:

```sh
export PATH="/opt/homebrew/opt/rustup/bin:$PATH"
cargo build --release -p timefly
TIMEFLY_LOG_DIR=/tmp/timefly-m4-checks target/release/timefly --region=LAT,LON,AGE_YEARS
```

`--region=LAT,LON,AGE_YEARS` starts in a region (age in years before present). Fly with the
throttle keys: `Shift` + `↑` / `↓` steps the cruise, `Option` (Mac) or `Ctrl` (Windows and Linux)
+ `↑` / `↓` steps the climb, `Space` stops both, `←` / `→` turn (`Shift` strafes); the checklist
below has the full set. Press `F12` for a bug shot (a PNG and a JSON sidecar in
`~/Pictures/Time Fly/`). Use `--from-shot <sidecar.json>` to restart at that pose.
The [tree comparisons](https://github.com/adsouza/time-fly-data/tree/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/m4/renders) live in Time Fly Data. The filenames below refer to
the full set of [archived M4 renders](https://github.com/adsouza/time-fly/tree/9321263beb9ca77dafd0c1b428daf1d3bd772b22/docs/testing/m4/renders). Most are 1280 × 720.
The task reports include the tour commands. Tick a box when it passes. If a check fails,
note what you saw and attach a bug shot.

## Places to fly to

| Place | `--region=` | What it is |
|---|---|---|
| Boreal Finland | `62,27,0` | spruce and birch forest, mosses |
| Amazon | `-3.5,-62,0` | rainforest canopy, the heaviest foliage |
| Sonoran desert | `32,-112.5,0` | cacti, small desert trees, boulders on dunes |
| Alps | `46.5,8,0` | scree and moss domes above the treeline; `46.45,8.1,0` is a meadow at 2,570 m |
| Carboniferous | `-13,-48,310000000` | giant clubmosses, Calamites, tree ferns |
| Ice-age Europe | `50,15,21000` | tundra and steppe (compare `50,15,0`) |
| The Nile at Luxor | `25.7,32.6,0` | a riparian ribbon on both banks |

## 1. The ground at the fly's height (Tasks 2, 5; `t5-*`)

- [ ] **Skim the ground at 0.5 to 3 m** in the Alps, the Sahara (`23,10,0`) and boreal Finland.
  `t5-alps-2m-after`, `t5-sahara-2m-after` and `t5-boreal-2m-after` (and `t5-fix1-*` for the
  final versions) show what it should be: scree-like relief on rock, hummocks and grain on sand,
  a gentle floor under the forest, about 21% darker from canopy shade. There should be no
  sparkling bands or dashes on slopes (`t5-fix1-alps-2m` against `t5-fix1-alps-2m-no-relief-gradient`).
- [ ] **No colour shift from altitude.** Descend from 2 km to the ground in each place; the colour
  must not step or pop (`t5-*-2km-after` against `t5-*-2km-before` are identical to the eye).
- [ ] **Lake shores.** `t5-fix1-shore-evian-from-water-2m` and `-from-land-2m`, `t5-saimaa-2m-after`:
  the relief fades before the water, never makes a dry island or moves the shore.

## 2. Plants and boulders (Tasks 8, 9, 10; `t8-*`, `t9-*`, `t10-*`)

- [ ] **The kind sheet** `t8-plant-sheet.png`: every plant kind reads as what it is.
- [ ] **Boreal** (`t9-boreal-2m`, `-20m`, `-300m`, `t9-fix1-boreal-300m`): conifer spires, birch,
  moss; at 300 m the forest thins smoothly into the painted canopy, with no disc, tile edge or
  colour step. From 2 km nothing is placed and nothing shifts (`t9-fix1-boreal-2km`).
- [ ] **Amazon** (`t9-amazon-2m`, `-20m`, `-60m`, `t9-fix1-amazon-300m`): leaf cards inside the
  crowns, the canopy from 60 m. **Near trees look about 15% brighter than the painted canopy
  beyond them** (the far-blend note): judge whether the step shows at 300 m.
- [ ] **Sonoran** (`t9-fix1-sonoran-2m`, `-20m`, `t10-sonoran-*`): small barrels, saguaros, organ
  pipes, small desert trees, no open-desert palms. Look at, in particular:
  - **cactus ribs**: do they read up close, or does the surface look smooth with faint grooves?
    (Deferred for this look pass: grooves are only 15% of the radius.)
  - **orange rocks**: the Sonoran boulders are strong orange-red on yellow dune sand
    (`t10-sonoran-20m`); is that too saturated?
  - **overlapping cluster boulders**: do clusters read as piles? Field boulders interpenetrate
    with no spacing rule (`t10-alps-cluster-20m`, `t10-sonoran-20m`).
  - the barrels' stippled fade edge near 60 m (`t9-sonoran-20m`): visible but small?
- [ ] **Alps** (`t9-alps-2m`, `-20m`, `t9-alps-valley-20m`, `t10-alps-2m`, `-20m`): moss domes,
  short grass, grey-brown rocks seated in the slope. **Moss reads as flat green slabs** on the
  meadow (`t12-meadow-1m-chase`): does it? Alpine boulder density looks low at the sites tried.
- [ ] **Carboniferous** (`t9-carboniferous-2m` to `-2km`): clubmosses, Calamites, tree ferns.
  **The clubmoss leaves look maple-like**; **Prototaxites look pale** (the cap colour). Judge both.
- [ ] **Seating:** nothing floats or sinks, at 2 m and at 20 m, anywhere above.
- [ ] **Boulders in the Sonoran and Alps scree** fade in near 250 m (web) or 400 m (native), not pop
  (`t10-sonoran-150m`, `t10-sonoran-300m`).

## 3. Riparian ribbons from altitude (Task 3; `t3-*`)

- [ ] **The Nile, the Indus and the Ganges from about 20 km, looking 45° down**
  (`t3-riparian-*-after`, and `t3-riparian-nile-fix1`): a green ribbon along both banks, narrower
  where the river is, with no stripes or notches at oxbows.
- [ ] **No coastal fringe on dry coasts** (`t3-riparian-redsea-150km-fix1`, `-20km-fix1`): the Red
  Sea coast must show no green band; the ribbon belongs to rivers and lakes only.

## 4. Ice-age Europe (Task 4; `t4-*`)

- [ ] **`--region=50,15,21000` against `--region=50,15,0`** (`t4-climate-europe-21ka` against
  `-present`): at 21 ka, central Europe is tundra and steppe, not forest, and the plants agree with
  the paint. Doggerland (about `54.5,3,21000`) reads tundra, steppe or cold desert. Today's Europe
  looks exactly as before.
- [ ] **Hops to other eras** keep plants and paint in step; the region regrows under the fade.

## 5. Flying into trunks (Task 11; `t11-*`)

- [ ] **Fly into a trunk at speed** in the Boreal or Amazon forest (`t11-approach`, `-bump`,
  `-bounced`): the fly bounces back, and one push gives one bounce.
- [ ] **A glancing touch slides** along the trunk (`t11-glance`, `-slide`). `t11-flight.mp4` is
  a 6 s capture of the whole thing.
- [ ] **Cruise head-on into a trunk:** the fly bounces away and cruise drops to zero. A fresh cruise keypress starts it again. A glancing hit lets the fly slide past.
- [ ] **Strafe past a trunk:** the chase camera pulls in fast and eases out slowly; it never ends
  inside bark.
- [ ] **Tap-to-fly toward ground behind a trunk** bounces once and then **stalls against the bark
  until other input**: the destination is not cancelled. Note whether that annoys.
- [ ] **A skimmer's return from a hop ends about 1 m high**, not on the ground (the arrival band).
- [ ] **A full descent throttle** (`Option`/`Ctrl` + `↓` to -4x) drops fast, with or without the
  cruise set. A hop's return takes about 4.6 s from the top.

## 6. The dragonfly close up (Task 12; `t12-*`)

- [ ] **Macro views** (`t12-macro-behind`, `t12-macro-side`, at 4K): segmented abdomen, large
  eyes, legs, four veined wings, the fore and hind pairs out of phase.
- [ ] **At honest size** (`t12-meadow-1m-chase`, `-3m-chase`, `t12-chase-4k-crop`): a small pale X
  with a teal stalk. In motion, look at:
  - **the wing alpha pulse at about 12 Hz** (five phases, alphas 0.25 to 0.40): does it shimmer or
    flicker unpleasantly?
  - **the wings nearly vanish** against tan ground at honest size: is a higher blur floor wanted?
- [ ] **Climbing away** it eases back to the screen share by about 30 m; no size pop (`t12-300m`).

## 7. The depth prepass and the Amazon (Tasks 13, 13c; `t13-*`, `t13c-*`)

- [ ] **The Amazon canopy at 20 m and 60 m** (`t13c-amazon-20m-before` against `-after`, and
  `60m`): the prepass changes nothing visible. Task 13's `t13-amazon-60m-before` against
  `t13-amazon-60m-after-rejected` (the cheapest foliage tuning, rejected for visible loss) shows
  what a regression would look like. The 20 m pair puts the camera inside a crown and says little.
- [ ] **Boreal at 2 m** (`t13c-boreal-2m-before`, `-after`): the same.
- [ ] **Leaves near the camera dither out**, not pop, as you fly through a crown.

## 8. Render scale and noise simplification (Task 13d; `t13d-*`)

- [ ] **Fly low over the Amazon** (the frame rate drops below 60 on slower GPUs; on the M4 it
  settles at about 0.70 to 0.90, and at 0.80 to 0.85 at 40 m and 100 m in Task 14's re-measure). The HUD shows `Simplified noise` and `Render scale NN%`. Judge the
  softness against `t13d-amazon-20m-full-crop` and `-s075-crop`, and `t13d-amazon-60m-full-crop`
  against `-s080-crop` (1:1 pixels).
- [ ] **The plants' dithered fade coarsens into a visible dot pattern at 0.75 to 0.80 scale**
  (`t13d-amazon-60m-s080-crop`): is it acceptable, or is a sharpen pass wanted? None was added.
- [ ] **The HUD, captions and slider stay sharp** at any scale (`t13d-amazon-20m-s075-frame`),
  and the window readout still reads `2560 x 1440` while scaled.
- [ ] **Tap-to-fly picks the right point** at a reduced scale.
- [ ] **Pinned runs**: `--render-scale=0.75` and `--noise=simple` show `(pinned)` in the HUD in a
  region (the render scale line hides on the globe, where nothing is scaled).
- [ ] **The scale climbs back** when you fly to a lighter place (boreal at 2 m): `Render scale`
  disappears at 1.0.
- [ ] **Sonoran dunes** stay over budget at full noise (`performance.md`, "Sonoran dunes"); say if
  the simplified noise looks acceptable there.

## 9. The type (Task 13e; `t13e-*`)

- [ ] **HUD, compass and slider** (`t13e-globe-present`): Atkinson Hyperlegible Next for the text,
  the Mono face for the fps, window size, polygon and noise rows, Source Serif ("Time Fly Serif")
  for the era title and captions.
- [ ] **Atkinson Next's slashed zero reads as a ghost at 13 to 14 px** in the position line
  (`30.00° N  10.00° E`), the compass (`N 0°`) and the slider's `540 Ma`. It is one glyph, not a
  double draw. Say whether the Mono face (or an unslashed-zero feature) should take those lines.
- [ ] **Credits** (`t13e-credits`): the serif heading over the sans text, and the font licences.
- [ ] **Degrees, the minus sign and accented place names** draw as glyphs, not boxes.

## 10. The "Reconstructing ..." line (Task 13b)

- [ ] **A long cloud hold shows one centred line**, "Reconstructing the world as it was 21
  thousand years ago…", after about 1.5 s: use a `[` or `]` snapshot step into a region you have not
  visited. A quick dive never shows it. The web's check is in `chrome-bench.md` (run 3); keep it.
- [ ] **A smaller line under it says what the region is at** ("Measuring the continents… 42%",
  "Shaping the ground… 40%"), moving on through the wait, on a phone's first descent above all.
- [ ] **The fly flies round the hold's picture**: circles round the hourglass; at the faucet,
  a circle round the stream and a dive into the lake. The full lake turns its spilling side to
  the front, its overflow falls out of the bottom of the view, and a nymph comes out, goes over
  the edge, becomes a dragonfly as it falls and flies eights round the two streams.
- [ ] **At the present** it reads "Reconstructing the world as it is today…". With the embedded fonts (Task 13e) the
  line ends in the real ellipsis character again, which the old font could not draw.
- [ ] **A hop held for its neighbour** (fly off a region's edge into unvisited land) reads
  "Charting the land ahead…", with no date: the date doesn't change in a hop.
- [ ] **Resuming in a region** (quit while flying in one, relaunch): the globe swings round to
  the saved place and descends to it with "Descending to your previous location…"; the region
  appears under full cloud with you where you were, never popping in over the globe.

## 11. The web tier (design §8 A4)

The web check is in `chrome-bench.md` ("The visual check of the web tier"): the grass edge at
20 m, the trees to 700 m, foliage near the camera, boulders at 250 m. Run it with the Chrome bench.

## 12. Throttle flight keys

Native on the Mac, native on Windows or Linux if you have one, and in Chrome on each. In Chrome,
`Space`, `Shift` + arrows and `Option` / `Ctrl` + arrows must not scroll or select the page.

The HUD's `Cruise` and `Climb` lines show the fly's **measured** speed (owner, 2026-12-01), not
the throttle setting: they follow a change within about a second, and read "stopped" as soon as
the fly stops.

- [ ] **Cruise:** `Shift` + `↑` steps the cruise up a quarter per press (the HUD reads
  the speed in m/s or km/s, with an up chevron); `Shift` + `↓` steps it down,
  through "Cruise stopped" to backward (down chevron). The fly keeps flying with no key held.
- [ ] **Climb:** `Option` + `↑` / `↓` on a Mac, `Ctrl` + `↑` / `↓` on Windows and Linux (natively
  and in Chrome), steps the climb the same way, from -4x (descend) to 1x (climb).
- [ ] **Holding a step key** repeats after about 0.4 s, then every 0.2 s.
- [ ] **Steering:** `←` / `→` turn, `↑` / `↓` alone tilt the view, `Shift` + `←` / `→` strafe
  while held. The cruise and climb carry on meanwhile.
- [ ] **`Space`** stops both throttles; the lines read "Cruise stopped" and "Climb stopped" once
  the fly has stopped.
- [ ] **A dive stops the throttles, and the HUD shows the dive:** descending into a region from
  the globe, the climb line reads the descent (down chevron) while the fly sinks through the
  cloud and eases out of it, then "stopped" once the fly is still. A hop's lift and return read
  as climb and descent; its swap to the neighbour never flashes a huge speed.
- [ ] **The floor:** a full descent over the ground ends at the floor and the climb reads
  stopped, even with the descent key still held.
- [ ] **Scroll and benches:** scrolling down shows the climb's speed with the throttles stopped;
  in the journey bench (`chrome-bench.md`) the lines show the scripted flight's speeds.
- [ ] **The globe cap:** on the globe, push the cruise to 4x; it stops at the largest quarter
  under the speed cap (2.5x at the dive height, 1x at the top) and stays lowered when you
  descend again.
- [ ] **Double-click** a spot in a region: the fly flies there like a double-tap and the
  throttles stop. A key press or a drag takes over.
- [ ] **A time change** (`[` / `]`, the slider) does not stop the throttles.

## 13. Copying the error messages

Natively on the Mac and in Chrome. Both messages are read-only selectable text with a Copy
button; paste into a text editor to check what was copied.

- [ ] **The globe failure message:** make it fail (move `assets/data/globe/manifest.json` away
  and start the game). Drag over the text to select, `Cmd+C` (`Ctrl+C` elsewhere), and paste: it
  is the selection. Click Copy: the label reads "Copied" for about 2 s, and the paste is the
  whole message. The flight keys do nothing while the text has focus; `Esc` or a click elsewhere
  gives them back.
- [ ] **The crash notice:** after a crash (run `cargo run -p timefly -- --diagnostics-probe=panic-after-frame`,
  then start the game again), the in-game notice has the same
  text selection and a Copy button first in its row, before Show log, Report problem and
  Dismiss. Copy leaves the notice open and does not stop it showing again next launch; Dismiss
  closes it and the flight keys work at once, even if the text was clicked first.
- [ ] **In Chrome** the same, on `https://` or `localhost` (the clipboard needs a secure page).
  The web crash overlay is HTML: select its text with the mouse and copy as usual.
Optional Safari observation (best effort): Copy may stay "Copy" (`writeText` outside the user gesture is refused); say
  whether it does.

## 14. The key strip and the time-key hint

- [ ] **The strip at 1,280 px**, natively on the Mac and in Chrome: one row of translucent key
  hints centred just above the time slider, legible over snow and cloud, not covering the
  slider; `Leave` (`Bksp`, or `Del` on a Mac) shows only inside a region. Narrow the window: it
  wraps to two rows and returns to one. A drag that starts over the strip turns the view.
- [ ] **On a touch device** (or Chrome with touch emulation): the strip lists the gestures
  (`Turn & look` ... `Fly to`); a key press switches it back to the keys, and a tap does not
  flicker it.
- [ ] **The time-key hint:** drag the time slider with no `[` / `]` pressed yet: `[ Older  ] Newer`
  fades in above the screen's centre (never over "Reconstructing the world"), stays while you
  drag and about 2 s after, then fades out. Press `[` or `]`, drag again: no hint for the rest
  of the session. It never shows in the touch variant.
- [ ] **A bug shot with the strip showing:** press `F12`. The strip is gone from the saved
  picture (it hides while the shot is pending) and returns with the capture; the "saved to ..."
  toast sits above the strip, clear of every chip (one row and, in a narrow window, two), for
  about 6 s.

## What a bug shot should say

Press `F12` at the pose and write the place, the era and which box above it is. The sidecar holds
the pose.
