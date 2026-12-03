# Cultural stops: worlds and hydrology (M5 Task 5)

## River distances at the slice stops (Step 3), 2026-12-03

The riskiest check, measured before Phase A's stop catalog exists. The hidden `--hydro-check`
now also runs the continental pass at 2260 BCE (4,285 game years) and 2610 BCE (4,635), and
prints how far each documented site lies from the nearest channel. The distance is measured to
the reach between a river node and the next node down on the 10 km recent lattice, so it is good
to about half a node spacing (`SLICE_SITES`, `nearest_channel` in
`crates/timefly/src/hydro_check.rs`). The run used the cloud's fresh bake, at the commit after
`77585ef` that adds the measurement.

| Site (centre) | Stop | Nearest channel | Its discharge |
|---|---|---|---|
| Mohenjo-daro (27.33, 68.14) | 2260 BCE | 7.6 km | 3,837 m³/s |
| Mohenjo-daro | 2610 BCE | 7.6 km | 3,869 m³/s |
| Harappa (30.63, 72.86) | 2260 BCE | 6.6 km | 171 m³/s |
| Harappa | 2610 BCE | 6.6 km | 176 m³/s |

Both cities lie within the 10 km *(call)*, at both stops; the nearest channel is also the
nearest one carrying 50 m³/s or more. The Indus at Mohenjo-daro carries more at these stops
than the 0 ka pass gives at Kotri (2,338 m³/s): the mid-Holocene grids are wetter over the
basin. The upper basin's precipitation is still the 1° grid's, which runs the upstream gauges
low today (`docs/testing/rivers/reality-check.md`, ruling R4).

The other documented sites (O15) are measured once Task 10's site table exists.

## Worlds and hydrology at the cultural stops (Steps 1 and 2), 2026-12-03

`regions_at_the_cultural_stops_take_their_pass_and_agree` (`crates/timefly/tests/region_loading.rs`,
on the CI real-data list) runs the real bake at three cultural stops. At each, the globe's pass
for the stop finishes with the Beyer rainfall grids, a region dived into there generates with the
pass and the era's climate grids (no tile fallback), and two regions 100 km apart agree bit for
bit where they overlap: heights, water levels and river codes, with the surface bytes compared as
the generator's own overlap tests compare them (R9, R27 of M3/M4). Cloud run, default test
profile:

| Stop | Pass (wall) | River nodes | Lakes | Region | Overlap probes on a river |
|---|---|---|---|---|---|
| Mohenjo-daro, 2260 BCE (4,285) | 7,960 ms | 111,066 | 1,942 | 3,457 ms | 48 of 246 |
| Uruk, 3410 BCE (5,435) | 7,310 ms | 110,116 | 1,975 | 4,643 ms | 46 of 246 |
| Ecuador coast, 850 CE (1,176) | 7,261 ms | 110,277 | 2,046 | 2,879 ms | 10 of 246 |

The present-only rules stay present-only (`present_only_rules_stay_present_only` in
`hydrology/pass.rs`): at 960 CE the lake map decides no lake and the Farakka offtake does not
divert, while the natural Bhagirathi offtake does. Data lakes and the lake level table apply at
every recent era, as they did at the 100, 500 and 1,000 year snapshots (R12). One region is
pinned at the 2260 BCE stop (`a_region_at_the_2260_bce_stop_is_pinned` in
`worldgen/generate/tests.rs`). No generator change was needed.

## Holds when stepping the time (Steps 4 and 5), 2026-12-03

The journey bench has a fifth route, the Indus (`--journey-bench`): it dives at Mohenjo-daro at
2260 BCE, hops twice north, then presses the younger key six times, through 1930, 1620, 1340,
1090, 850 and 630 BCE, holding at each until the stop's region shows. Each step's hold is gated
as a hop's (3 s natively, 8 s on the web reported). It hasn't been run on the M4 or in a
browser yet: the cloud has no GPU, and the Mac builds nothing. Those numbers come with the
end-of-M5 playtest run.

What the cloud can measure: `cultural_stop_holds_on_the_real_bake` (manual list) steps the same
six stops headless, with the pass on and wall time, and times each hold as the bench does.
Every step is a new era, so every step waits for its own pass:

| Profile | Hold per step | Of which: the stop's pass | The region |
|---|---|---|---|
| test (opt-level 1) | 9.8–10.2 s | 7.0–7.2 s | 3.3–3.5 s |
| release | 8.1–8.3 s | 5.5–5.6 s | 3.1–3.2 s |

The cloud's four vCPUs are much slower than the M4: the same pass takes 1.0–1.4 s there natively
in release (`docs/testing/rivers/performance.md`), about a fifth of the cloud's 5.6 s. Scaled the
same way, a step's hold is about 1.8 s natively, under the 3 s gate. On the web the pass took
2.1–3.8 s and a warm region about 3.0 s, so a step should hold about 5–7 s against the 8 s
target. So the D4 fallback (500-year hydrology ages under 7 ka) is not switched on: the
estimate passes both limits, and the bench's Indus route gates it natively when it runs (R13).
If a step fails there, the fallback is pre-approved (O17).
