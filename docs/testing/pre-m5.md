# Pre-M5 owner checks

Use the feature branch build for the visual review. After the requested visual changes are fixed,
merge to main and use that commit for sessions 2 and 3. Record the Git SHA with each result
and compare it with the bench report’s `build:` line. For a failure, keep
the complete bench block or the bug-shot PNG and JSON so the same pose can be replayed.

## 1. Flight and visual review

Allow 2–3 hours on the Mac. Use the [flight controls](../../README.md#keyboard-and-mouse-controls).
Record keep/change for each look and cite the pose or paired renders.

- [ ] On the globe, scrub both ways through 26–30 ka while turning, then descend at present
  and at 250 Ma. Check the filled plate edges, cloud cover, framing, heading and visibility
  of the fly. Fly over a pole. Check the slider and native crash controls still awaiting
  confirmation in the [Mac checklist](mac-manual-checks.md).
- [ ] Start off Portugal at `--region=39.5,-11,0` and hop east over the coast. Try a
  mid-hop snapshot change and a return. Record comfort, coast continuity, haze, shadow
  seams, white-out text and the compass. Reopen one globe and one region bug shot.
  The [M3 flight checks](m3/manual-checks.md) give the poses and expected results.
- [ ] At the [M4 test sites](m4/manual-checks.md), review cactus ribs, Prototaxites and
  clubmoss, Sonoran rocks, cluster spacing and moss, barrel fade, dragonfly wings and
  trunk bounces. Check the type (including the slashed zero), measured speeds, key strip,
  time hint, copyable errors and reconstruction caption.
- [ ] Judge Amazon canopy softness at 0.70–0.90 scale, including the dither at 0.75–0.80.
  Record the Sonoran settled scale at 2 m and 20 m alongside the dune appearance. Record the visual impression now.
  Decide the sparse-site prepass cost after the native timings in session 2.
- [ ] Compare the step 5–10 renders with flight at the [river and lake poses](rivers/manual-checks.md).
  Check the Sichuan bend, Indus banks, rapids and wakes, slow-river tint, delta arms,
  Baikal shore and Mega-Chad marsh. Fly a coast and a dune field to see swash and crests
  in motion, then check dune continuity across a hop.

## 2. Native benchmarks and Linux/Vulkan

Allow half a day. Keep the machine idle, the game window visible throughout each benchmark. On the Mac, use 2560 × 1440, run each bench twice at 60 fps
and judge the second run.
The [shown-window recipe](m4/chrome-bench.md#native-runs-with-the-window-shown-ruling-r13-2)
covers the release build, asset root and log capture.

- [ ] Run `--low-flight-bench --keep-going --target-fps 60 --window 2560x1440`.
  Record the Boreal Finland result, Amazon scale and GPU median, and memory cycles.
- [ ] Run `--region-bench` with the same flags. Check each gated region, warm generation
  and the memory summary. Record the reported render resolution.
- [ ] Run `--journey-bench` with the same flags. Record the Andes p95, hop memory against
  its pre-hop baseline (up to +64 MiB), and cycle growth against cycle 1 (up to +10%).
- [ ] On the Linux test machine, install the .deb or Flatpak from the same build.
  Follow the package launch instructions, globe scrub bench and crash probe in the
  [Linux/Vulkan guide](linux-vulkan.md). Record the package, hardware adapter and backend.
- [ ] Use that package's Vulkan launch command with each of the three bench commands above.
  Replace 2560x1440 with a window size that fits the laptop’s native display. Save the full
  summaries, actual render resolution and any failures for each run.
  Linux/Vulkan acceptance gates M5.

## 3. Chrome WebGPU

Allow about an hour in desktop Chrome. Use the final Pages build for the loading screen and
the [Chrome bench recipe](m4/chrome-bench.md) for the three runs and DevTools log-copy commands.
Keep the tab in front. Capture each report before closing its Incognito window.

- [ ] On a fresh load, the preview image and status are visible through globe loading and
  GPU preparation. The globe accepts input when the loading screen leaves.
- [ ] Run `?low-flight-bench&keep-going`. Record the web plant tier and main-thread
  placement figures. Check tree pop-in at 700 m, the grass edge at 20 m and boulders at 250 m.
- [ ] Run `?region-bench&keep-going`. Record the first region's worst frame (R11) and the
  longest hydrology sample step against the 6 ms goal.
- [ ] Run `?journey-bench&keep-going`. Record the reconstruction line during a long hold,
  the memory cycles and the summary.
- [ ] Check the throttle keys with the canvas focused, touch hints with touch emulation,
  clipboard on HTTPS or localhost, and the browser crash/download/reload flow in the
  [Mac checklist](mac-manual-checks.md). Open `?diagnostics-probe=render-error` and verify
  the visible notice and downloaded log contain the error.
