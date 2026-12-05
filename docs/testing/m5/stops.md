# Cultural stops: worlds and hydrology (M5 Task 5)

## River distances at the slice stops (Step 3), 2026-12-05

At 2260 BCE the nearest generated channel runs **0.8 km from Mohenjo-daro** and
**0.5 km from Harappa**. All four occupied cities of at least 50 ha have a channel
within 10 km. At Rakhigarhi the nearest channel carries only 42 m³/s, and the nearest
one carrying at least 50 m³/s is 32.7 km away.

Across both stops, **10 of 20 occupied site observations** are more than 10 km from
a channel. The largest gap is Sutkagan Dor (491.5 km). These are distances to modelled
river reaches. They say nothing about access to the sea, wells or seasonal streams.
Under O17 the gaps are recorded and accepted for M5.

The measurements use the [shipped site table](../../../data/culture/sites/indus.csv)
at its full coordinate precision, before any placement adjustment. The game checks each
occupation phase inclusively. Mohenjo-daro's listed occupation begins in 2500 BCE, so
its earlier comparison is excluded from the counts.

### 2260 BCE · 14 occupied sites

| Site | Nearest channel (km) | Flow (m³/s) | Nearest ≥50 m³/s (km) | Flow (m³/s) |
|---|---:|---:|---:|---:|
| Mohenjo-daro | 0.8 | 3,870 | 0.8 | 3,870 |
| Harappa | 0.5 | 207 | 0.5 | 207 |
| Rakhigarhi | 5.1 | 42 | 32.7 | 65 |
| Ganweriwala | 0.9 | 211 | 0.9 | 211 |
| Dholavira | 111.0 | 67 | 111.0 | 67 |
| Amri | 30.3 | 3,867 | 30.3 | 3,867 |
| Lothal | 7.6 | 21 | 15.3 | 62 |
| Farmana | 55.4 | 32 | 58.4 | 228 |
| Rehman Dheri | 6.1 | 1,496 | 6.1 | 1,496 |
| Gola Dhoro | 87.9 | 24 | 157.3 | 67 |
| Shikarpur (Gujarat) | 75.4 | 24 | 136.6 | 67 |
| Vejalka | 33.8 | 85 | 33.8 | 85 |
| Baror | 2.9 | 189 | 2.9 | 189 |
| Sutkagan Dor | 491.5 | 27 | 495.2 | 193 |

### 2610 BCE · 6 occupied sites

| Site | Nearest channel (km) | Flow (m³/s) | Nearest ≥50 m³/s (km) | Flow (m³/s) |
|---|---:|---:|---:|---:|
| Harappa | 0.5 | 209 | 0.5 | 209 |
| Rakhigarhi | 5.1 | 39 | 32.7 | 57 |
| Dholavira | 111.0 | 67 | 111.0 | 67 |
| Amri | 30.3 | 3,904 | 30.3 | 3,904 |
| Rehman Dheri | 6.1 | 1,501 | 6.1 | 1,501 |
| Kot Diji | 31.6 | 208 | 31.6 | 208 |

For comparison, the nearest channel to Mohenjo-daro at 2610 BCE is 7.6 km away
and carries 3,895 m³/s. It also meets the 50 m³/s threshold.

### Method and reproduction

Run the native `--hydro-check` against the real bake and read the `site` lines.
These results were measured on the hydrology in `7e83754` with a focused harness
using `real_bake_region::past_pass` with present-day anchoring and the same
`slice_sites` and `site_line` functions as the diagnostic. Both stops use the real
overview and bracketing Beyer climate grids. The distance is to the nearest point
on a node-to-downstream-node segment of the continental river graph. Its lattice
spacing averages 10.2 km, so tenths of a kilometre describe the model geometry
only. These measurements supersede the two-city run of December 3.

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
