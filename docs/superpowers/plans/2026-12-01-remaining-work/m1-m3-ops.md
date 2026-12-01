# Open work from M1-M3, the art pass, CI and operations (inventory)

Checkout: main at 923a799, read-only survey, 2026-12-01. Nothing built or run.

Quick facts
- Open GitHub issues: only #20. Open PRs: none (26 merged, #1-#29 all merged or closed).
- Remote branches not merged into origin/main: none (only origin/main exists). The local branches
  `journey-banner-measured-speeds` and `trees-pop-in` are PRs #28/#29, already merged; they are
  checked out in worktrees and can be removed.
- `grep -rnE 'TODO|FIXME|XXX' crates tools`: no real hits (only mktemp "XXXXXX" templates and a
  test string). Open work lives in docs, not in code comments.
- Workflows: ci.yml (check, bench, real-data jobs), pages.yml, linux-package.yml (manual or v* tags
  only), cache-cleanup.yml. No job is disabled; no `continue-on-error`. Nothing flaky is marked.

Legend: Size S (<= 1 day), M (few days), L (a week+). Who: CODE or OWNER (owner-run check).

----------------------------------------------------------------------------------------------
## 1. Issue #20, "Crash report 9b0b346e" (web, Apple WebGPU)

1. What: a web wasm32 session on an Apple WebGPU adapter went black, then panicked.
2. Status: OPEN. The owner commented "latest builds have diagnostics ... try again & upload the
   new log"; no new log has arrived. I fetched the attached log
   (`curl -sL https://github.com/user-attachments/files/35575245/timefly-9b0b346e.log`, 6.8 KB,
   works unauthenticated). Saved at
   `/private/tmp/claude-501/-Users-adsouza-Code-time-fly/a7405f68-e401-4181-a62c-2802b62bbe42/scratchpad/crash20/log.txt`.

   What the log says
   - Build `0.1.0 (4514fed, release, wasm32; no features)`: 2026-11-29 10:01, "Fade terrain paint
     noise as quality drops". Adapter name "apple", vendor 0, backend BrowserWebGpu, window
     1125x1992 (an iPhone-shaped viewport: 375x664 CSS px at 3x; most likely iOS Safari. Not
     proven; nothing in the log names the browser).
   - Timeline: globe loads fine (2.1 s), "region pipeline warm-up started entities=13" at 2.194 s,
     FrameSelectionChanged at 2.197 s. Then nothing for 30 s. At 32.724 s:
     `ERROR bevy_render::error_handler: Caught rendering error: Vertex module is not valid`.
     At 112.287 s: `panic: RefCell already borrowed` at
     winit-0.30.13/src/platform_impl/web/event_loop/runner.rs:683:69 (the report's "Last known
     state" is the globe at 65 Ma, camera 12,742 km, load state Ready).
   - Bevy's default render-error policy is `StopRendering`
     (bevy_render-0.20.1/src/error_handler.rs:69-81), and the game installs no handler
     (no `RenderErrorHandler` in crates/timefly/src), so the first render error leaves a black
     canvas with no on-screen notice. The winit panic 80 s later is almost certainly secondary:
     a re-entrant browser event (resize or visual-viewport change on a phone, an alert, or the
     browser's own handler) arriving while winit's runner was borrowed after rendering stopped.
     That is inference; nothing in the log proves it.

   Likely cause in the code (honest confidence: medium-low)
   - The error is a WebGPU pipeline creation reporting that its vertex shader module is invalid,
     not a Rust bug. It happened about 30 s after the region warm-up pipelines were queued, which
     is also the globe's 30 s "no pipeline progress" GPU-prepare timeout, so the warm-up's
     pipelines (terrain_cdlod vertex stage, drawn by the stand-in region at startup) are the
     prime suspect.
   - I first suspected the `3.40282347e38` literal that d2b5ac6 ("an f32::MAX literal Chrome's
     WebGPU can compile", 2026-11-30) fixed in terrain_cdlod.wesl. That is NOT this build: the
     literal came in with 0d180bb (2026-11-29 19:25), which is not an ancestor of 4514fed
     (`git show 4514fed:.../terrain_cdlod.wesl | grep 3.40282347e38` finds nothing). So the
     reported build did not have that bug, and d2b5ac6 does not explain #20.
   - What 4514fed's vertex stage does that Safari/WebKit (or Apple's iOS limits) could reject:
     `textureLoad` of R32Float and Rgba16Float textures in the vertex stage
     (terrain_cdlod.wesl:177-180, :253-256, :456-459: heights, river floor, edge/weights).
     Candidates to rule in or out: vertex-stage sampled-texture or storage-binding counts against
     the device's reported limits (WebKit/iOS limits are lower than desktop Chrome's), and any
     construct WebKit's WGSL compiler is stricter about than Tint and naga. The M4 changes since
     (d47433b, 41606ca, 0ee9d19, 8356690) touched the same shader and the vertex path, so the
     failure may or may not still reproduce on main.
   - Missing evidence: which shader and which pipeline. Commit 2289863 (2026-11-29, after
     4514fed) added `diagnostics/webgpu.js`, which wraps createRenderPipeline and records
     `getCompilationInfo()` messages with pipeline and stage into the log. A current build on the
     same device will name the shader and the compiler's message.
3. What would change:
   - Owner: reload the current Pages build (or a build of main) on the same iPhone/Safari and
     upload the new log, or at minimum the `WebGPU shader compilation failed shader=...` line.
     Also report iOS and Safari versions (not in the log; the issue form does not ask).
   - Code, once the message is known: fix the offending WGSL (likely a limit or a stricter
     construct), and add it to `tools/shader-check` (a Tint run cannot catch WebKit's compiler;
     consider reading `device.limits` at startup and refusing early, see below).
   - Code, independent of the cause: install a `RenderErrorHandler` that, on `StopRendering`,
     posts the error to the diagnostics session, shows the existing crash-notice overlay (web
     HTML overlay) with the error text, and marks the session as failed rather than leaving a
     black page. Files: crates/timefly/src/lib.rs (plugin wiring), crates/timefly/src/diagnostics/
     (report.rs, notice, session/web.rs). Also make the web log record the browser name and
     version (navigator.userAgent, privacy-reviewed) and `GPUAdapter.limits` in the report header.
   - Code: a web startup check of `device.limits` against what the terrain needs (vertex texture
     counts, max texture size, f16 filtering), with a clear "this browser's WebGPU is not
     supported yet" overlay instead of a mid-session black screen.
   - Also noted in the same log: `another Time Fly instance is running dir=19e9c45e` on the web
     with a single tab; M1 plan appendix (plan:793) says there is no web session lock and a second
     tab makes the first look crashed. A stale or false positive here would produce spurious
     crash notices. Check how `session/web.rs` decides this.
4. Size: S for the crash-overlay and the report header; S-M for the WGSL fix depending on cause
   (M if it needs a restructured vertex-stage binding set).
5. Who: OWNER (retest and log) then CODE.
6. Owner decision: yes. Is iPhone/Safari a supported target (spec §3 says Chrome WebGPU only?
   confirm), and whether to ship the "unsupported browser" overlay. Also whether to close #20
   once a fresh log shows the cause.

----------------------------------------------------------------------------------------------
## 2. Known M2 open items

### 2a. Linux/Vulkan run, including 2560x1440 (R21)
1. What: the owner's hand run of the CI-built .deb and Flatpak on Vulkan hardware: M1 Task 11 step 7
   (globe visuals, bench, crash probe) and M2 section 7 (region bench at 2560x1440, hand checks).
2. Status: OPEN. `docs/testing/linux-vulkan.md` "Results" says "_Not run yet._" and both results
   tables are blank; acceptance (M1 and M2) is therefore unrecorded. R21 is at
   docs/superpowers/plans/2026-11-23-milestone-2-region-worlds.md:876. The Mac covered 2560x1440 on
   a 4K display for M2 (region-m2/performance.md, uncapped, PASS), so the number exists but the
   spec's "desktop target measured on the Linux machine" (§15) is not met. M3 and M4's benches
   also have no Linux run (`journey-bench`, `--region-bench` low flight).
3. What would change: no code. The doc's commands are stale for M3-M4 flags: add the journey
   bench, low-flight bench, `--noise` and `--render-scale` runs; update the commands to current
   flags; record results in linux-vulkan.md and in `docs/testing/region-m2/performance.md` and
   `data/README.md` (M1's performance section). CI must produce current packages:
   `gh workflow run linux-package.yml` then download (steps 0 in the doc). Flatpak runtime
   `org.freedesktop.Platform//26.08` should be checked as still available.
4. Size: S of owner time per package (about 10 min bench plus checks), plus S of doc edits.
5. Who: OWNER; a CODE pass to refresh the checklist and record results.
6. Owner decision: yes: whether Linux acceptance gates M5, or is waived/deferred (the machine is
   test-only, "owner's Linux machine"); and what to do if the bench reports FAIL there (spec §15
   says revisit strategy).

### 2b. Art pass: dark shaded snow, foam bands, featureless deserts
1. What: the three art-pass items named in the M2 appendix.
2. Status: DONE for all three, per the owner. Evidence: M2 plan appendix lines 805-833 mark them
   resolved ("Resolved by the art pass"); `docs/testing/art-pass/README.md` before/after renders;
   art-pass plan Task 4 (snow floor 0.30, hue shift 0.78, owner: "Yes, the new lighter blue
   looks much better!") and Task 6 (foam, R9 FOAM_WIDTH_M ~60 m); desert sand sea about 30 % plus
   stony plain (PR #13 merged 2026-11-24).
   Remaining art-pass leftovers (still open):
   - Owner checks in motion: "how the light bands look in motion from 8 km (a corduroy risk)" and
     "the dune and swash motion in general" (art-pass/README.md:195-198).
   - Dune crest phase depends on the region centre (terrain.wesl:16-18, :70; planet.wesl:8;
     material.rs:180), "a known limitation until M3 adds a global phase offset" (art-pass plan
     :587). M3 did not do it; no M3 doc mentions it. Visible as dune crests jumping between visits
     from different centres and seaming at hops/streaming. (The memory note "Per-region axis phase
     is not planet-fixed" is about the same physics.)
   - Chrome frame-time follow-ups from the 2026-11-24 gated run (art-pass plan :463-468,
     region-m2/performance.md:733-760): web flights off 60 Hz (medians 20-32 ms at 3200x1800 vs
     16.6-17.4 at M2) and two stalls up to 268 ms in Pangaea's low pass; R11 first-region worst
     frame 256 ms was waived. The later same-window pair (1600x779) held 60 Hz with dunes on and
     off, so the larger-window cost may simply be GPU-bound; no re-measure since the M4 render-scale
     ladder landed (it may supersede this: the dynamic render scale on one ladder, 2026-11-30).
     R11 also failed both ways in that pair (344 and 492 ms) and "needs its own look" (:869-873).
3. What would change:
   - Phase offset: terrain.wesl, planet.wesl, terrain/material.rs, plus a global along-wind field
     in timefly_core (worldgen). Approach: compute each region's dune phase offset in f64 on the CPU
     as dot(centre, W) of a planet-fixed wind field, pass it in the region uniform, and let
     the shader add it. Test: two regions with different centres agree on the phase at a shared point.
     Note `--no-dunes` (wind.w = 0) must keep skipping all of it.
   - Owner visual check of dunes/swash in motion; code only if it fails (corduroy).
   - Chrome: one gated re-run at M4's final state, comparing R11 and flight medians with the art
     pass; then decide whether R11's 250 ms budget needs revising.
4. Size: dune phase M (shader, uniform, test, bench pass); owner checks S; Chrome re-run S.
5. Who: CODE for the phase offset; OWNER for the visual checks and the Chrome run.
6. Owner decision: yes: whether dune crest phase matters now (only visible when flying a desert
   edge across hops), or is accepted; and whether R11's waiver stands.

### 2c. Globe GPU-prepare and navigation-start timeouts on unclamped Time<Real>
1. What: the globe's 30 s GPU-prepare timeout and the descent-start 2 s timeout read wall-clock time.
2. Status: DONE. PR #6 "Time GPU preparation and descent start on the load clock" (fix-stall-timeouts,
   merged 2026-11-23). Evidence: `crates/timefly/src/clock.rs` (`LoadClock`, delta clamped to 0.25 s);
   globe/mod.rs:223, :742, :1056 use `Res<LoadClock>`; region/navigate/phase.rs:74 (START_TIMEOUT_S on
   the LoadClock), :617; region/job.rs:36, :47 (20 s load timeouts). The M2 plan appendix says the
   same (plan:745-749). The remaining `Time<Real>` readers are UI, bench and HUD code (altitude,
   fps, copyable, throttle, bug_shot, key_strip, measured_speed, window_memory) which do not time
   out loads. Only caveat: new timeout code since (M4, plant tiles, the journey banner) must use
   `LoadClock`; there is no lint for it. A grep-style test (fail if `Time<Real>` and "timeout"
   share a system) would hold the line; optional.
3. What would change: nothing required. Optional guard test, S.
4. Size: none (optional S).
5. Who: CODE if guard wanted.
6. Owner decision: no.

### 2d. `ci-release-speed` fast release profile branch
1. What: the fast everyday release profile branch.
2. Status: DONE and gone. PR #5 "Faster everyday release builds, Cmd+Q crash fix, closest-zoom
   limit" merged 2026-11-23; no such branch on origin. Cargo.toml: `[profile.release]` has no LTO
   (debug line tables only), `[profile.dist]` (thin LTO, cgu 1) and `[profile.web-release]` ship.
   linux-package.yml uses `dist` on tags (PROFILE env, line 101). Stale doc: docs/dev/build-disk.md
   "Profile choices" still says `release: lto = "thin", codegen-units = 1` (line ~11-12), which
   contradicts Cargo.toml (and the memory note on LTO).
3. What would change: docs/dev/build-disk.md only: update the profile list to
   release (no LTO), dist (thin LTO), web-release, ci-test.
4. Size: S.
5. Who: CODE (docs).
6. Owner decision: no.

### 2e. Bevy cluster-buffer upstream issue the owner declined to file
1. What: Bevy 0.20 recreates every view's cluster buffers each frame and wgpu's WebGPU buffer Drop
   never calls destroy(), about 26.7 MB/s of churn on the web.
2. Status: CLOSED BY DECISION; I found no mention anywhere in the repo that the owner declined (the
   task brief is the only source), and nothing was filed. The workaround is shipped: ruling R28
   (M2 plan :883, region-m2/performance.md:457-496): every Camera3d gets `ClusterConfig::None`, GPU
   clustering off (crates/timefly/src/clusters.rs, startup log "GPU light clustering disabled
   (no clustered lights; ruling R28)", seen in the #20 log). Real growth was the trace spans
   (R29), already fixed. Cost if wrong, recorded: clustered lights would not light anything.
3. What would change: only if the owner reverses: a minimal repro against bevy 0.20 (a Camera3d
   on wasm, count createBuffer vs destroy over 5 s) and a bevy issue (plus wgpu Drop-destroy issue).
   Otherwise add one line to the M2 appendix saying the owner declined, so the item stops showing
   up as open; and a test or comment guarding "no clusterable objects" (no point lights/spot lights
   anywhere) exists? Not found. A cheap CODE guard: a test that fails if a PointLight or SpotLight
   is spawned (it would silently not light).
4. Size: S (doc line, optional guard).
5. Who: CODE (docs).
6. Owner decision: no (already decided); confirm the wording.

----------------------------------------------------------------------------------------------
## 3. Manual checks still unticked (owner at the screen)

3a. `docs/testing/mac-manual-checks.md`: 31 unticked boxes.
- M1/M2 "Run of 2026-11-23" leftovers: check 4 (attach `crash.txt` to the issue form: effectively
  done by #20, tick it); check 5 (web crash flow in a browser: probe=panic, overlay, Download log,
  Report problem, `localStorage` max 3 sessions: "not rerun, the owner ran it at the end of M2";
  #20 proves a web crash report file and the issue form work); check 7 (drag direction, scroll
  limits, 26-30 ka crossfade jitter) and check 8 (smooth scrubbing): need a real mouse, synthetic
  events gave inverted drags; the zoom limit was raised to 2.74 radii and "recheck this box".
  The doc also lists two bugs seen: overlay wraps the `crash.txt` path at the hyphen (probably
  fixed by the copyable-error-text work, PR #26 — verify), and the dialog shows `/tmp` for
  `TIMEFLY_LOG_DIR` paths (cosmetic; accept).
- M2 Task 9 checks 11-14 (enter/leave, region edge leave, snapshot change keeps the place, the
  "Descending..." caption): unticked; they predate M3's rewrite of the throttle/flight controls
  (Shift/Option/Ctrl keys), so some text is now wrong (throttle-flight-keys design, PR #26).
3b. `docs/testing/m3/manual-checks.md`: 34 unticked boxes, 1 ticked. Owner checks 1-7, 16 (the
   dive and climb at recent and deep eras, hop across a coastline, polar flight, finding the fly
   at every height, slider change mid-hop, motion comfort, bug shots and the compass) and eight
   "Questions the build raised" (8 pale UI text over the white-out, 9 same place above/below the
   cloud, 10 Pangaea from 290 km haze, 11 shadow-cascade seam 60-120 km, 12 --region launch pop
   to opaque, 13 S tap in the hop hold costs re-lift, 14 failed-hop wall, 2 plate-piece ocean
   staircase 1,250-2,500 km). Many of these are "acceptable / needs work" taste calls that blocked
   M3 sign-off. Check 15 is answered.
3c. `docs/testing/m4/manual-checks.md`: 60 unticked (M4's, belongs to another survey), incl. the
   Safari clipboard note at :221.
3d. `docs/testing/rivers/manual-checks.md`: 28 unticked (rivers; another survey).

What would change: nothing in code unless a check fails; each failure becomes an item.
Procedure: the owner runs the docs top to bottom on the current main build (several steps now
refer to superseded controls), ticks or notes outcomes. A CODE pass first: refresh the
text of checks 11-14 and M3 checks to the current keys (Shift+Up cruise, Space, etc.), delete
the superseded ones, and group by the one native and one Chrome session each, so it is
one sitting.
Size: M of owner time spread across sittings (about 2-3 h for M3 + Mac). Doc refresh S-M.
Who: OWNER; CODE for the doc refresh.
Owner decision: yes: which taste questions they now want answered, and whether M3's checks are
waived in favour of testing as they go (they have been flying M4 builds for a week).

----------------------------------------------------------------------------------------------
## 4. M3 deferred minors (`docs/testing/m3/deferred.md`)

Struck-through ones are fixed (final review wave). Still open, grouped:
- Fly/camera robustness: `chase_pose` NaN when forward parallel to up (Task 1); `f64::clamp` panics
  on NaN/inverted bounds (`chase.rs:139`, `globe_flight.rs:270`, Task 4); no const-asserts on
  altitude constants' ordering; scroll linear per frame (a big flick drops the fly to the
  floor); eye-over-steep-ground heading fallback; line of sight eye-fly not checked against a crest;
  `update_cloud` uses `density.0` unclamped (`cloud.rs:351`); `view_ranges` doesn't clamp `up`.
- Landing and hop: landing gate accepts a carry exactly on the neighbour's side edge
  (`phase.rs:1110`, add a margin); hop property test never presses Backspace; region bench
  `flying()` counts a preloading hop; no tests for neighbour+enter same frame, neighbour replacing
  a ready neighbour, swap with nothing pending (Task 8); no headless test of the age change between
  journeys, route-check aggregation, or empty `JourneyBenchConfig::journeys` (panics);
  `the_memory_split_reads_the_kernels_footprint` may flake under parallel tests.
- Code organisation: `fly_camera.rs` ~1,327 lines (move chase tests to `fly_camera/tests.rs`);
  `region/navigate/tests.rs` 2,304 lines; `bench/journey/mod.rs` ~1,890 lines (split routes);
  four `smoothstep` copies in timefly_core; flight summary lines duplicated in three benches
  (shared helper, the one deferred from Task 10); `ChosenBench` pub(crate); constants
  `GLOBE_MIN_ALTITUDE_KM`, 0.8 and 4.0 duplicated; pose/altitude block duplicated between
  `apply_globe_flight` and `apply_fly`; `DiagnosticsContext` written every frame; cloud material
  rewritten every frame while visible; `FlyState::transform` test-only.
- Doc/behaviour mismatches: `Chase.smooth` doc, hop-lift line compares AGL with sea-level, HUD
  altitude lags a frame on the swap, launch/bench `--region` pops clear to opaque (check 12),
  slider move on the Backspace frame becomes the held time (undocumented), the last lattice chunk
  is always 512 KiB (size the final chunk exactly: wasm memory never shrinks), the loosened
  `journey_bench` +1,000 m lift tolerance.
- Visual: 250 Ma plate-piece ocean staircase at 1,250-2,500 km (owner check 2); the fly may read dark at
  high latitude under the low globe sun (unconfirmed, check 4).
- Accepted (no action): chunked lattice 3-5 % slower generation.
Many of these are probably obsoleted by M4's rewrites; the first task is a triage pass by a
reader of current main (which still exist), then fix the survivors.
Size: triage S; the code fixes together M (most are one-liners with tests); the three file
splits S each (mechanical).
Who: CODE. Owner decision: no (maybe confirm splitting files is wanted now, not later).

----------------------------------------------------------------------------------------------
## 5. CI and operations

5a. GPU tests never run in CI. 24 `#[ignore = "needs a GPU adapter"]` tests (region_gpu.rs x23,
   globe_fixture.rs x1) run by hand on the Mac only (`cargo test ... -- --ignored`); the PR gate
   covers naga + Tint compile (`shader_compile.rs`, `tools/dev/tint-check.sh`, ci.yml:93-96) and
   the Pages workflow runs `test-webgpu-capture.mjs`. Gap shown by #20: WebKit's compiler and
   Apple's limits are not tested anywhere. Options: (i) status quo plus an owner checklist before
   each release ("run `--ignored` on the Mac"); (ii) add a nightly or dispatch job on a GPU
   runner (GitHub-hosted runners have none; llvmpipe/lavapipe can run some parity tests: a
   software Vulkan job), (iii) a Safari/WebKit check via Playwright WebKit with WebGPU (WebKit
   builds on Linux have no WebGPU yet; macOS runners do, as a paid/larger runner). Size M for
   (ii) software Vulkan; L for (iii). Who CODE. Owner decision: yes (cost, minutes; the repo's
   cache quota is already full: ci.yml header).
5b. Manual-only workflow: linux-package.yml runs only on dispatch or `v*` tags, so the Linux
   packages the owner tests are always built on request; there is no scheduled build and no
   release/tag exists yet (no tags). If the owner wants a downloadable Linux release before M5,
   a tag or a dispatch is needed. S. OWNER decision on a release/version policy.
5c. Real-data tests: CI runs 10 of them (`tools/dev/real-data-tests.sh` RUN list); 13 are on a
   MANUAL list because they only print or time (e.g. `real_region_timing`, `aegean_time_boxed_slices`,
   `real_continental_pass_timing`, `plant_tiles_after_a_hops_fast_drop`, `low_path_plant_pop_in`;
   ci.yml header "list the pop-in diagnostic as a manual real-data test", 5a ci commit). No
   action needed; an optional nightly job that runs the timing ones and records numbers to a
   summary would make regressions visible (S-M).
5d. Mutation testing and coverage are stale: `docs/testing/mutation-testing.md` numbers are from
   2026-11-22 (timefly_core 100 %, 705 caught; coverage 79.9 % workspace, 97.2 % core). timefly_core
   has grown a great deal since (rivers, hydrology, flight, plants). Re-run
   `cargo mutants -p timefly_core -j 6 --timeout 60` (about 8 min on an M4 then; probably
   much longer now), triage survivors with property or example tests, update `.cargo/mutants.toml`
   exclusions whose line:column patterns will have moved (the doc warns of this), refresh the
   coverage table. Also the shell crate's pure modules (`args`, `diagnostics/session`, `bench`
   decisions) were suggested as targeted runs. Size M. Who OWNER runs (disk/time) + CODE to
   triage. Owner decision: yes: is a 100 % core mutation score still a bar for M5?
5e. Disk and tooling: free disk is 6.2 GB right now (guard warns below 10 GB). docs/dev/build-disk.md
   is stale on profiles (item 2d). The `target-guard` hooks and tests exist
   (tools/dev/test-target-guard.sh). No action beyond the doc.
5f. Web specifics: the Pages workflow checks the site size against the Pages limits and builds
   `web-release`; Safari is untested (see 1). A "known browsers" note in the README would help.
5g. Release/versioning: Cargo version is 0.1.0, no tags; `linux-package.yml` has a "Version"
   step using `0.1.0~git<sha>`. Fine until a release is wanted.

----------------------------------------------------------------------------------------------
## 6. Spec §14 items 1-3 and §15

- §14 item 1 (globe + slider): Built (M1). Open: Linux acceptance (2a) and the Mac manual boxes (3a).
- §14 item 2 (region worlds): Built (M2). Open: 2a, 2b, the M2 limitations in the plan appendix:
  R9 deep-era biome colours may differ between overlapping regions near distance thresholds
  ("a global coast-distance precompute is the later fix"; check whether M3/M4's global lattice
  fixed it, I found no record: S to verify, M to fix); offshore islands within ~spacing/4 of
  deep-era coasts; a cancelled native region job runs to completion (no cancel flag, so rapid `]`
  presses stack generations; M-sized); `GEOGRAPHIC_FRAME_MAX_YEARS` is a constant not read from the
  timeline (S); the haze flashes ~0.4 s when Backspace races a change (S); entering a region on the
  web takes ~10 s at 6 ms slices (accepted; R11 waived).
- §14 item 3 (zoom-and-swap + rivers): M3 built; the spec lists these open items (rivers survey
  covers them, listed here for completeness):
  - Indus reality check 74/84 links (Shyok, Arghandab not in Natural Earth): owner's call.
  - Chrome deep eras `sample` step 17 ms (39 ms at start-up) over the 6 ms step goal: follow-up (M).
  - Lacier white-water wakes (owner: "Ship, tune later") (M).
  - One of two judged journey runs failed its Andes flight (p95 16.81 vs 16.67), not repeated: owner's call.
  - Follow-ups: coastline mask for polders/lagoons/New Orleans; channel losses (Nile 5x at Aswan); lake map
    re-baked from water surfaces; the drawn bank's kinks; the `rivers/manual-checks.md` render issues
    (Andes valley steps, Sri Lanka's short rivers, Sichuan pit, Volga delta, Baikal shore, Mega-Chad shore).
- §15 verification: Linux Vulkan record (2a), forced-panic and forced-abort flows on native and
  panic on web ("Crash flow" bullet; web part is check 5, unticked; #20 is real-world proof of the
  web path), performance table on the Linux machine (2a), "30+ fps in Chrome on an M1-class
  laptop" is only provisional on the M4 (no M1 run: owner decision, or borrow an M1).

----------------------------------------------------------------------------------------------
## 7. Suggested order

1. Issue #20 triage (S, mostly owner): ask for a fresh log from the same phone on the current
   Pages build; in parallel add the render-error overlay, browser/limits in the report (S). This
   is a real player-facing blank screen on an untested browser class, and it might also show on
   other iOS devices.
2. Cheap doc and status cleanups, one PR (S): build-disk.md profiles; record "owner declined"
   for the cluster upstream issue; tick/annotate the done items (2c, 2d, art pass snow/foam/deserts)
   in the M2 plan appendix and spec §14; delete the merged local branches (#28, #29 worktrees).
3. Refresh the manual-check docs to the current controls and group them into one native and one
   Chrome sitting (S-M, CODE), then the owner's sittings (M3 + Mac checks; 3a-3b), and the
   Chrome WebGPU re-run of the benches at final M4 state.
4. Linux/Vulkan run (2a): dispatch linux-package.yml now, update the checklist, owner runs it once.
   Do this before any further perf work so the desktop target has a number.
5. Dune crest phase offset (2b) and the deferred-minors triage and fixes (4) as one code
   milestone (M); mutation/coverage refresh (5d) after it, since it adds new core code.
6. CI gaps (5a/5b): decide on a software-Vulkan GPU job and a release policy (owner decision),
   then implement (M).
7. Verify and close the M2 limitations (R9, cancel flag, offshore islands) (S-M).
Rivers/M4 items are in their own surveys.

Owner decisions collected: Safari/iPhone support level; whether Linux acceptance gates M5; whether
M3's unticked checks are waived or run; the dune-phase fix priority; the R11 waiver; GPU-in-CI
spend; mutation-score bar; confirm the cluster-issue "declined".
