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
