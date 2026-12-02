# Remaining work before M5: a sequenced plan

2026-12-01, from `main` at 923a799. The owner asked for the unfinished work to be done before M5
(captions, settlements and ships), in one sequential plan.

## How this plan was built

I ran four read-only surveys of `main`, one per area. They covered the specs, the plans' appendices,
the testing docs, the issues and the code. The full surveys are next to this file, in
`2026-12-01-remaining-work/`:

- `rivers.md`: the rivers and lakes follow-ups (23 items).
- `m4.md`: M4's open items, plus the leftovers from the four small plans since.
- `m1-m3-ops.md`: M1–M3, the art pass, CI, operations and issue #20.
- `voxel-underwater.md`: scoping of the two unbuilt features at the end of the build order's item 4.
  These are postponed until after M5 (D0).

The surveys ran nothing, so causes marked *(hypothesis)* are unproven. I spot-checked their key claims
against the code. One claim was stale and is corrected in `rivers.md`: #23 closed the 250 Ma plate gaps.

**Sizes:** S means a day or less, M a few days, L a week or more.

**Who:** *code*, or *owner* for a run or a look that only the owner can do.

## Owner decisions so far (2026-12-01)

- **D0.** Underwater and the voxel tier are postponed until after M5.
- **D1.** Remove the merged worktrees. Done: `journey-banner` and `trees-pop-in` and their merged local
  branches are removed.
- **D2.** Record that the Bevy cluster-buffer issue won't be filed (step 1).
- **D3.** iPhone and Safari are best effort. Never block them from the web app, and never gate releases
  on them.
- **D4.** The Linux/Vulkan run gates M5.
- **No iPhone log:** there is no iPhone at hand. Issue #20 gets diagnostics, not a cause hunt.
- **Owner sittings come at the end, after all the code work.** The Chrome WebGPU benches are among
  them.

## Already closed (no work)

- The globe and descent timeouts use `LoadClock` (#6).
- The fast release profile is merged (#5); only `docs/dev/build-disk.md` is stale.
- The art pass's snow, foam bands and deserts (#13).
- The 250 Ma plate gaps (#23).
- The Andes slivers, the Phoenix hook, the Sichuan pit, Kanto's bands, and the Panama and Grand Canyon
  dashes (#17, #21 and others).
- River bouncing (#27) and trees popping in (#29).
- There are no open PRs, no unmerged branches and no real `TODO`s in the code. The open work lives in
  the docs, plus issue #20.

## The order at a glance

| # | Step | Size | Who |
|---|---|---|---|
| | **Code** | | |
| 1 | Housekeeping and doc refresh | S | code |
| 2 | Web start-up: preview-image loading screen, error notice and diagnostics (#20) | M | code |
| 3 | Bench and HUD fixes | S | code |
| 4 | M4 code close-out: minors and the Sonoran re-measure | M | code |
| 5 | Rivers, wave A: render and pass fixes, no re-bake | M | code |
| 6 | Rivers, wave B1: smaller rivers, the Indus bar and deltas | M–L | code |
| 7 | Rivers, wave B2: coastline mask | M | code |
| 8 | Rivers, wave B3: lake surfaces | M–L | code |
| 9 | Rivers, wave B4: channel losses | M | code |
| 10 | M1–M3 leftovers: dune phase, deferred minors, file splits | M–L | code |
| 11 | CI and test infrastructure | M | code |
| | **Owner sittings and merge** | | |
| 12 | Sitting 1: looks and taste calls | 2–3 h | owner |
| | Apply the owner’s visual changes and merge remaining-work-plan to main | depends on review | code |
| 13 | Sitting 2: native benches and Linux/Vulkan | half a day | owner |
| 14 | Sitting 3: Chrome WebGPU benches | about 1 h | owner |
| | **Finish** | | |
| 15 | Fixes from the sittings, then re-runs of whatever failed | S to L, depends on results | code + owner |
| 16 | Close-out, then M5 | M | code + owner |
| after M5 | Underwater, then the voxel tier | L each | code + owner |

## Why this order

**All code first.** Steps 1–11 need nothing from the owner except the decisions listed below. Most of
those can be answered now. The owner reviews the branch visually first. Apply the requested changes, then merge to main.
Run the remaining two sittings on the merged commit and handle their findings in step 15.

**The river steps follow the surveys' grouping by shared code.** Each wave re-pins the region goldens
and re-runs the reality check once.
- The coastline mask (7) comes before the lake surfaces (8), because both redefine sea and lake.
- The channel losses (9) come last, so the gauges are judged against the final geography.

**What back-loading the sittings costs.**
- Problems that only the owner's runs or eyes can find surface late. Step 15's size is unknown until
  then.
- The look pass may ask for changes to work done in steps 4–10.
- The most likely findings:
  - the hop-memory gate (A4);
  - web tree pop-in and placement speed;
  - the web `sample` step;
  - R11, the first region's worst frame;
  - look changes to plants, rocks and rivers.

**How the code steps limit that risk.**
- Each code step runs every check it can without the owner: the headless and real-data tests, the GPU
  tests on the Mac, and `region_tour` renders.
- Rendering decisions (bank kinks, shore rules, tint) get before-and-after renders committed to the
  testing docs, so sitting 1 can judge them quickly.
- None of this replaces the owner's shown-window or Chrome runs. Hidden windows run uncapped and read
  the wrong memory footprints.

## Decisions still needed, and when

My recommendation comes first in each.

### Decided before the code steps (owner, 2026-12-01)

- **R-a. Indus bar:** add rivers and keep the bar. Hand-add cited Shyok and Arghandab courses to
  `data/hydrology/rivers_extra.json` (R-b brings in the Beas and Mahaweli). Anything still missing
  becomes a named, documented exception.
- **R-b. Smaller rivers:** take Natural Earth rank 8 at full detail, and raise the size ruling for
  `rivers_today.json` from 1 MB to about 1.9 MB (approved after measuring the full-detail bake).
- **R-c. Deltas:** real distributary splits. The hydrology pass shares a flagged delta head's flow
  between its arms. Use it for the Volga, Nile, Ganges, Mississippi and Lena. For the Ganges, use the regulated Farakka diversion only in the present-day snapshot. Earlier snapshots follow natural branches (owner decision).
- **R-d. Coastline:** Natural Earth 10 m land, only in eras drawn on today's terrain.
- **R-e. Lake levels:** HydroLAKES (CC BY 4.0, one credits line), with the hand table kept as cited
  overrides. The owner approved keeping ETOPO estimates for the 218 unmatched footprints.
  Flag the unnamed Norwegian lake at 61.88° N, 8.63° E in the fine-shore audit. The polygon
  archive was approved for temporary extraction only and discarded after the bake.
- **R-f. River losses:** a generic rule. Every river loses evaporation over its surface area, and
  flat, wet reaches act as swamp sinks. No wetland table. Target: the Nile within about 2x, like the
  other gauges. The owner approved decreases where measured reach losses exceed incoming
  gains and a dry end where flow drops below the channel threshold. The selected channel
  evaporation adjustment is up to 25% for aridity. The 2× target remains in force.
- **Dune crest phase:** fix it.
- **File splits:** split all four files: `fly_camera.rs`, `tests/region_gpu.rs`,
  `bench/journey/mod.rs` and `plants/tiles.rs`.
- **GPU tests in CI:** keep them manual. Add a pre-merge checklist line saying to run the ignored GPU
  tests on the Mac.
- **Deferred full-campaign mutation bar:** 100 % on the code added or changed since 2026-11-22: hydrology, flight,
  vegetation, render scale and the rest of the new modules. Elsewhere, refresh the numbers with no bar.

### After the sittings (step 15)

**A1. Is the Amazon acceptable at a 0.70–0.90 render scale?** That includes the dither's dot pattern
at 0.75–0.80. *Recommend: accept,* unless the softness bothers you. If it does, a sharpen pass (S–M) or
fewer, larger crown cards (M).

**A2. The Sonoran dunes.** Step 4 re-measures them offscreen on the final ladder.
- *Recommend: accept* if the scale settles at 0.85 or above.
- Otherwise, cut the dune cost under the simplified noise (M).

**A3. The prepass's fixed 0.4–1.0 ms at sparse sites.** *Recommend: accept.* A dense-regions-only
toggle is M, doubles the pipeline warm-up, and risks hitches on region entry.

**A4. If the hop-memory gate (+64 MiB) fails on the shown-window bench.** *Recommend, in order:*
1. Free the stretch camera's full-size buffers sooner (S–M).
2. Then judge the gate over 3 drawing journeys.
3. As a last resort, the Bevy depth-copy change (M–L).

**The look pass's "change" list:** B1–B11 in `m4.md`, plus the river and dune looks.

**The Andes journey's p95 of 16.81 ms in a single run.** *Recommend: accept it as noise if sitting 2
doesn't repeat it.*

**Issue #20.** Keep the Apple WebGPU crash report open pending a fresh device log on the current build (owner decision).

## The steps

### 1. Housekeeping and doc refresh (S, code)

One PR:

- **Build docs:** fix the profile list in `docs/dev/build-disk.md`. `release` has no LTO; the others
  are `dist`, `web-release` and `ci-test`.
- **Status records:**
  - Mark the closed items closed in spec §14 and the M2 appendix.
  - Record D0 in spec §14: underwater and the voxel tier come after M5.
  - Record D2.
  - Record D3 in the spec: Chrome WebGPU is the supported browser, and Safari is best effort, never
    blocked.
- **Manual checks:** update them to the current flight keys and drop the superseded ones:
  - `mac-manual-checks.md` (31 open);
  - M3 (34 open);
  - M4 (60 open);
  - rivers (28 open).
- **Sitting checklists:** regroup those checks into the three end sittings: looks, native and Linux runs,
  and Chrome runs.

**Done when:** each sitting has one checklist with current instructions.

### 2. Web start-up: preview-image loading screen, error notice and diagnostics (M, code)

**The loading screen** (owner, 2026-12-01). Show the social preview image from the first paint until
the globe is ready to play.

How loading works today:
- The HTML start-up screen in `packaging/web/index.html` shows the status line and a progress bar.
- It is removed at `handoff()`, which Bevy's `PreStartup` triggers through
  `crates/timefly/src/web_startup.js`.
- After that, a Bevy overlay (`ui/status.rs`) shows "Loading Earth's history…" with "N of M globe files loaded",
  then "Preparing graphics…", until `GlobeRenderStatus::Interactive`.
- So the HTML screen leaves well before the game can be played.

The change:
- **The image.** Ship `.github/social-preview.jpg` with the site as it is; `pages.yml` copies it into
  `_site/`. Put its `<img>` (inside `#startup`, `object-fit: contain`) early in the HTML, ahead of the
  scripts, so it starts loading first.
- **The status line.** Keep the status line and progress bar below the image, on the same dark
  background.
- **Through the Bevy phase.** The HTML screen stays over the canvas. A new JS hook (beside
  `advanceStartup`) shows the Bevy status lines in its status text, including the file count as
  progress.
- **When it leaves.** The screen is removed at `Interactive`.
- **On failure.** If the globe fails, the screen is removed so Bevy's copyable failure message shows.
  A failure before the handoff keeps today's "could not start" line.
- **Native and the dev runner.** Native is unchanged, keeping the Bevy overlay. The dev runner's own
  page is unchanged too.
- **Tests.**
  - Pure tests for the status-to-text mapping.
  - The Pages workflow's headless WebGPU capture checks that the image is present at the first paint
    and gone once the globe is interactive.
- **Social previews.** Also add `og:image` and `twitter:image` meta tags, so links to the Pages site
  show the same preview.

**What issue #20 shows.**
- The log came from build `4514fed`, on an Apple adapter in a phone-shaped viewport.
- About 30 s in, it logged `Vertex module is not valid`. Eighty seconds later, winit panicked.
- Bevy's default render-error policy stops rendering, and the game installs no handler. Any render
  error therefore leaves a silent black page.
- With no iPhone to reproduce it, the shader fault itself can't be found. This step makes the next
  occurrence explain itself.

**The fix.**
- A `RenderErrorHandler` that records the error in the session's report and shows the crash notice,
  with the error text.
- The browser's name and version, and the adapter's limits, in the report header.
- No browser is refused (D3). If an adapter falls short of what the terrain needs, the game still
  runs and logs the shortfall.
- Check whether `session/web.rs`'s "another instance is running" is a false positive. It appears in the
  same log, with only one tab open.
- Files: `crates/timefly/src/lib.rs` and `diagnostics/`.

**Done when:** a forced render error on the web shows the notice and lands in the log. A headless
Chrome capture test covers it, if the Pages workflow's WebGPU capture can force one.

### 3. Bench and HUD fixes (S, code)

**The web `sample` step** (rivers item 13): it takes up to 17 ms, and 39 ms at start-up, against a 6 ms
goal.
- Start at the minimum and ramp up.
- Charge deep-era sample units by their real cost.
- End a step on a time check.
- Results must stay bit-identical.
- A headless test drives a source 100× dearer per unit. Sitting 3 judges it in Chrome.
- Files: `hydro/job.rs` and the pass's Sample stage.

**Bench input safety** (the throttle plan's "likely fix"):
- Order the journey driver before `RegionSystems`.
- Clear device movement when the driver wants none, so a real key can't leak into a windowed bench.
- Space releases inactive holds rather than marking them spent.

**Small HUD fixes:**
- The "(pinned)" scale readout no longer shows on the globe.
- Globe bug shots no longer record a 1.0 render scale.

### 4. M4 code close-out (M, code)

**The Sonoran re-measure.** Use `region_tour` offscreen on the final ladder, at 2 m and 20 m, and record
the settled scale for A2. The same applies to the Amazon at 40 m and 100 m, if the ladder has changed
since Task 14.

**The minors worth fixing** (`m4.md` D1):
- the render-scale ladder's edge cases (slow displays, and the primary monitor's interval);
- the prepass robustness notes;
- the per-step `Vec` in `sweep_fly`;
- the bounce clock running twice on bench frames;
- `tile_ms` growing during play;
- the push-out past `EDGE_M`;
- the key strip's fade jump;
- the Esc swallowed by a hidden message.

The performance decisions (A1–A4) and the look fixes wait for the sittings.

### 5. Rivers wave A: render and pass fixes, no re-bake (M, code)

**Diagnose together.** These share the carve and blend code in `worldgen/generate/rivers.rs` and
`terrain/mod.rs`:
- the Andes valley steps (item 6);
- the narrow-river bank kinks (item 5);
- perched levels near river mouths (item 14);
- the Phoenix hook's corner (item 22).

There is no bug shot of a kink, so this step finds the worst ones itself with `region_tour` renders of
narrow rivers, such as the Indus tributaries at 150 m. It commits before-and-after renders.

**Small pass fixes:**
- table lake levels in glacial eras (item 19);
- relaxation zigzags (item 21);
- a probe for parallel rivers in breached valleys (item 17).

**Investigate** the sea-level curve's +9 m at the present (item 20). The answer feeds step 7.

**Shader work:**
- lacier white-water wakes (item 4, in `scatter.wesl` and its Rust mirror);
- a lighter slow-river tint (item 18), as a before-and-after for sitting 1. It is kept only if the
  owner prefers it.

The matched-camera Verde and Indus bend captures are in [the render review](../../testing/rivers/render-defects.md#rounded-river-bends). The slow-water tint awaits sitting 1.

### 6. Rivers wave B1: smaller rivers, the Indus bar and deltas (M–L, code)

Per R-a to R-c:

- **Rank 8.** Re-bake `rivers-today` with Natural Earth rank 8 (about 405 more rivers, among them
  the Beas and Mahaweli). Raise the size ruling to about 1.9 MB. Record the change in the rivers spec.
- **Hand-adds.** Add cited Shyok and Arghandab courses to `rivers_extra.json`.
- **The Indus bar.** Keep it, and list any remaining misses as named exceptions in `hydro_check.rs`.
- **Distributary splits.** A flagged delta head shares its flow between its arms in the pass's Walk
  stage (`pass.rs`, `lakes.rs`, `graph.rs`), mirrored in `hydro_ref.py`. Add cited arms for the
  Volga, Nile, Ganges, Mississippi and Lena. Each arm draws at its share of the flow, and discharge
  on each arm includes its tributary gains and measured losses.
- Re-pin the goldens and re-run the reality check once. The modern check now follows the arms of all seven forks in the five requested deltas to distinct mouths. A real 6 ka pass checks the natural offtakes at Giria and the Gorai and the single channel at Farakka.

### 7. Rivers wave B2: coastline mask (M, code)

Per R-d:
- **Bake:** a land mask from Natural Earth 10 m land, shipped like `lake_map.bin`.
- **Pass:** below-sea land is treated as polder and masked sea as lagoon (the ocean flags in
  `pass.rs`).
- **Region:** `water.rs::ocean_near` and the shore flag read the same mask, so the pass and the region
  agree.
- **Fixes:** New Orleans, the Lek and the Waal, and Kanto's blocky lakes (items 1 and 16). Also item
  14's perched mouths, if step 5 left them.
- The mask applies only in eras that use today's terrain.

### 8. Rivers wave B3: lake surfaces (M–L, code)

Per R-e:
- Fetch HydroLAKES. Try the pour-points file first, and ask before any download over 100 MB. Add its
  CC BY 4.0 credit.
- Re-bake `lake_map.bin` from water-surface heights, with the cited table as an override layer.
- Re-judge Baikal's shore (item 11), Mega-Chad's shore rule (item 12), the Dead Sea and Titicaca.
- Commit renders of each for sitting 1.
- Rebuild the lake audit in `hydro_check.rs` and its Python mirror.

### 9. Rivers wave B4: channel losses (M, code)

Per R-f:
- Add evaporation per river node and a sink for flat, wet reaches to the pass's Walk stage. Mirror it
  in `hydro_ref.py`.
- Check the contributing areas and boundaries at Wau, Nyamlel and Tonj against independent
  hydrography before calibrating land runoff. Wau and Tonj agree within 8% in area. At Nyamlel
  the corrected tributary junction recovers 95% of the reference area and 91% boundary overlap.
  The comparison and station coordinates are in [the reality check](../../testing/rivers/reality-check.md#checking-the-western-white-nile-catchment-boundaries).
- Recalibrated warm tropical land runoff after checking the three boundaries. Aswan is
  3,262 m³/s (1.18× the gauge) after accounting for connected floodplains. The Bahr el Ghazal now delivers 33 m³/s at Lake No, against about 29 observed. All 18 gauges pass their tolerances and all 22 outlets pass.
- Update spec §7.5 and §14 item 3.

### 10. M1–M3 leftovers (M–L, code)

**The dune crest phase.** Compute a planet-fixed offset in f64 on the CPU and pass it in the uniform.
Test it where two regions share a point.

**The M3 deferred minors.** Triage them against the current code first, since M4 rewrote many. Then fix
the survivors:
- the NaN guards in `chase_pose` and the clamps;
- the landing gate's margin;
- the cloud-density clamp;
- the last lattice chunk's size;
- the missing headless tests.

**The M2 limitations.** Check each one and close it:
- R9's deep-era biomes across region overlaps;
- native region jobs, which have no cancel flag;
- offshore islands;
- `GEOGRAPHIC_FRAME_MAX_YEARS`;
- the haze flash.

**The file splits:**
- `fly_camera.rs` into `fly_camera/{step,chase}.rs`;
- `bench/journey/mod.rs`;
- `tests/region_gpu.rs`;
- `plants/tiles.rs`.

### 11. CI and test infrastructure (M, code)

- A pre-merge checklist line saying to run the ignored GPU tests on the Mac. There is no CI GPU
  job (owner, 2026-12-01).
- A naga validation test over every shader, so a reserved word can't hide behind `#[ignore]`.
- A guard test that timeouts read `LoadClock`.
- The test-strength minors in `m4.md` D3, each new test proven with a mutant.
- Prepare the branch build for sitting 1. Dispatch Linux packaging on the merged commit for sitting 2.

### 12. Sitting 1: looks and taste calls (owner, 2–3 hours)

One native session using the step 1 checklist, plus the renders that steps 5–10 committed.

**The M4 look pass:**
- cactus ribs, Prototaxites and clubmoss leaves;
- Sonoran rocks, cluster boulders and moss;
- the barrels' fade and the dragonfly's wings;
- the slashed zero, render-scale softness and trunk bounces.

**The river looks:**
- Sichuan's new bend;
- Mega-Chad: marsh or noise?;
- the slow-river tint;
- the Volga delta and Baikal;
- the bank kinks;
- the lacier wakes.

**Also:**
- the dunes and swash in motion;
- dune crests across a hop;
- 250 Ma from the globe;
- the M3 taste questions that still apply.

**After the visual review**, apply the owner’s requested changes on `remaining-work-plan`, verify the affected looks and run the pre-merge GPU checks. Merge the branch to `main`, then dispatch `linux-package.yml` on the merged commit. Use that SHA for the native, Linux and Chrome benchmarks.

### 13. Sitting 2: native benches and Linux/Vulkan (owner, about half a day)

On the final build, with the machine idle (no cargo running).

**Native, window shown.** Follow the `chrome-bench.md` recipe at 2560×1440 with `--target-fps 60`. Run
each bench twice; the second run is the one judged.
- **The low-flight bench.** This also reruns the Boreal Finland failure on an idle machine.
- **The region bench.**
- **The journey bench.** This one decides the hop-memory gate (A4).

**Linux/Vulkan** gates M5 (D4). Follow the refreshed checklist on the .deb or the Flatpak:
- the globe;
- the region bench at a size that fits the Linux laptop’s native display, recording the actual render resolution;
- the journey and low-flight benches;
- the crash probe.

### 14. Sitting 3: Chrome WebGPU benches (owner, about 1 hour)

**The low-flight bench.** It has never been run. Read the `plants (web tier …)` and
`placement (main thread)` lines for web tree pop-in.

**The region bench.** It reports R11 and the `sample` step after step 3.

**The journey bench**, including the `Reconstructing…` hold line.

**The web tier's visual check:**
- a 700 m tree reach;
- a 20 m grass edge;
- boulders at 250 m.

**A forced render error**, to see that the notice shows.

### 15. Fixes from the sittings (S to L, code, then owner re-runs)

- **Performance**, per A1–A4. If everything is accepted, this is docs only.
- **Web fixes**, from sitting 3. The likely ones are placement throughput (thinning first, with the
  work-box tests), the `sample` step, and the web caps and ranges in `plants/tier.rs`.
- **Then the owner re-runs only what failed or changed.** That means a failed bench, or a look that
  was changed.

### 16. Close-out, then M5 (M)

- The owner deferred the full mutation campaign on December 1. Record focused mutation results and refresh coverage.
- Rewrite spec §14 items 1–4 as built.
- Record underwater and the voxel tier as coming after M5.
- Keep #20 open pending the fresh device log.
- Pre-M5 builds are test packages identified by commit. Tag the first public release only after the owner's explicit approval.
- Then start M5's design.

## After M5 (D0)

### Underwater (L; about an M4-sized milestone)

**Design first.** The eight questions are in `voxel-underwater.md` A5:
- Does the dragonfly itself swim?
- What is the depth cap?
- Is the water opaque or clear from above?
- Do lakes and rivers count?
- Is there seabed life?
- What happens on a snapshot change while submerged?
- What does the surface crossing look like?

**Tasks U1–U8:**
- swim flight (L);
- the underwater camera (M);
- the surface from below (L);
- look and fog (M);
- absorption and caustics (M);
- seabed detail (M);
- the swim pose (S);
- benches and checks (M).

**Prerequisites:**
- the coastline mask (step 7), so nobody swims over drained polders;
- the `fly_camera.rs` split (step 10).

### Voxel tier (L; M4-sized, or more with carving)

**Design first.** The seven questions are in `voxel-underwater.md` B5. The biggest is whether the rock
is additive only (overhangs, arches, stacks, reefs) or carved too (caves).
- Carving breaks every system keyed on height above ground, and adds about two L tasks.
- *Recommend: additive, meshed on the CPU first.*

**Tasks V0–V7.** Take the GPU route only if the CPU route misses the web budget. That route is the
owner's `voxel_surface_nets.wesl`, with the nine fixes it needs.

**Ordering:** after underwater, because reefs and seafloor need its shading.

## Not in this plan

- The M5–M7 work itself.
- Ambient fauna, which is for a later version.
- The voxel tier's street-footprint exclusion, which stays a stub until M6.
- An M1-class laptop run for the "30+ fps in Chrome" target. The target stays provisional on the M4.
  Say if you can borrow one.
- iPhone testing (no device at hand; best effort per D3).
