# Trees popping in beside a fast, low fly (2026-12-01)

Seen by the owner in the browser, Boreal Finland section of the low-flight bench
(`?low-flight-bench&keep-going`, build `22b2f7f`): trees appearing close to the fly as it passed.

## Cause

On the web, plants are placed on the main thread inside a time box (`WEB_PLANT_BUDGET_MS`,
1.5 ms a frame). A tree tile (256 m, about 2,000 boreal trees) installs in one frame once its
placer finishes, so a late tile shows up all at once. The low path flies at the boosted cruise for
its height, 3.2 × AGL m/s (960 m/s at 300 m, 160 m/s at 50 m), so in the descent and the closing
climb the fly reaches tiles before they are placed.

The ranking made it worse. Tiles were ranked by their **centre's** distance from the camera, so
the tree tile the fly was inside (centre up to 181 m away) waited behind every 16 m ground-plant
tile and 64 m shrub tile around it, and nothing looked at where the fly was going. Natively,
worker-thread placement keeps up and nothing pops.

Ruled out: the thinning and cap fades, the sets' refresh slack and LOD crossfades (the existing
tests already hold that a placed tile never pops), and tree seating on coarser terrain LODs (at
most 2.43 m of relief).

## Fix

`plants::tiles`: a tile's priority is its **nearest point's** distance from the camera's **path
over the next second** (`PLACEMENT_LEAD_S`, the smoothed horizontal velocity from real time),
still favouring the heading. The tile the fly is in and the ones it is about to enter come first.

## Evidence

A wall-time box is too noisy to compare designs on a shared machine (the same configuration gave
0 and 2,980 pop-ins in two runs; even a thread-CPU clock moves between performance and
efficiency cores). So comparisons used a fixed amount of work a frame (cells decided; an install
a quarter cell a plant).

- Unit test `plants::tiles::tests::a_fast_low_fly_meets_no_missing_or_late_trees` (deterministic,
  800 cells a frame, the descent over synthetic boreal forest), within 150 m ahead:

  | Ranking | Holes (should show, missing) | Pops (appeared late) |
  |---|---|---|
  | `main`: centre distance | 5,326 (nearest 66 m) | 900 (nearest 61 m) |
  | Nearest point, no lead | 1,724 | 515 |
  | Nearest point to the 1 s path (the fix) | 0 | 0 |

- Real Boreal Finland bake (ignored `tests/plant_pop_in.rs` with the same work box), trees
  popping in ahead within 300 m:

  | Work a frame | Segment | `main` | Fix |
  |---|---|---|---|
  | 800 cells | descent | 2,964 (317 within 100 m) | 1 |
  | 800 cells | climb | 1,114 | 60 |
  | 1,600 cells | descent | 626 | 0 |

- Renders: `region_tour … lowpath 300 --web-plants=4 --low-shots=1,7` over Boreal Finland
  (62° N 27° E), a quarter of the web's time box. `main` (top rows) landed 20 tree tiles within
  200 m of the fly between 1 and 7 s, most with the fly inside them; the fix (bottom rows) none.

  ![Shots 53 and 57: main's ranking leaves bare ground under the fly until a whole tile appears](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/m4/renders/tree-pop-in-shots-53-57.jpg)

  ![Shots 72 and 76: main's forest ends a short way ahead and the band fills in](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/m4/renders/tree-pop-in-shots-72-76.jpg)

## Not covered

- The owner's Chrome speed is unknown: the fix halves the placement throughput the descent needs,
  but a web placement many times slower than native (wasm plus a busy machine) can still fall
  behind. The bench's `plants` block prints per-tile placement times; a Chrome run gives the
  factor.
- The native low-flight bench was not rerun: the change adds one square-to-segment distance per
  needed tile per frame (a few hundred tiles, microseconds) and changes no draw work.
- Tried and dropped: placing far tiles "thinning-first" (only the seeds whose reach clears the
  tile's distance, deepened as the fly nears). It helped at 6× slower and hurt at 12× because of
  the reinstalls; worth revisiting with the work-box tests if web placement proves too slow.

## Forests seen from altitude, 2026-12-02

Individual trees draw out to 1.2 km on native and 700 m on web. Both distances
include camera height, so a high approach used to show a sharp transition from
trees to flat ground. Distant forest now draws groups of ten-triangle crowns out
to 4 km on native and 2.4 km on web. Each crown samples an actual tree cell and
uses its height, position and riverbank clearance. Crowns fade in over the outer
part of the individual-tree range and fade into the terrain over the outer quarter
of their own range. Dense forest keeps a filtered pattern of stands on the ground
even with simplified terrain shading. This layer starts in the first forest era.

The comparison uses the same north-facing camera over the Amazon at 3° S, 60° W.
The top pair shows the fly at 850 m above ground and the bottom pair at 1,800 m.
Both use 1280 × 720, a pinned 75% render scale and simplified noise. To repeat
the moving check, run the `region_tour` example with `-3,-60,0 forest skimtime
850 --render-scale=0.75 --noise=simple` after the output directory and resolution.

[Compare the original and updated forest at both heights](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/m4/renders/distant-forest-comparison.jpg)
