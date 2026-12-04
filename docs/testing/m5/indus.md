# M5 checkpoint B: the Indus checks for the owner

Milestone 5, Task 15. These are the checks only a person at the screen can make for the Indus
slice (Phase B: land use, settlements and the boat). The tests cover the rest: the settlement
layouts and caps (`settlement/tests.rs`), the boat's route, era and pose (`maritime/tests.rs`,
`ships/tests.rs`), and the world staying consistent through superseded jobs, date changes and
hops (`world_consistency.rs`, `tests/region_loading.rs`). The bench runs are in
[`manual-checks.md`](manual-checks.md).

The slice uses the **2260 BCE stop** (game age 4,285 years), the Mature Harappan peak (ruling
R1). Run the game from the main checkout, which has the baked data:

```sh
export PATH="/opt/homebrew/opt/rustup/bin:$PATH"
cargo build --release -p timefly
TIMEFLY_LOG_DIR=/tmp/timefly-m5-indus target/release/timefly --region=27.33,68.14,4285
```

`[` steps to the next older stop and `]` to the next younger one. `F12` saves a bug shot (a PNG
and a JSON sidecar in `~/Pictures/Time Fly/`; `--from-shot <sidecar.json>` restarts at that pose).
Tick a box when it passes; if one fails, note what you saw and attach a bug shot.

## Places

| Place | `--region=` | What is there |
|---|---|---|
| Mohenjo-daro | `27.33,68.14,4285` | the town at the centre (7,200 buildings, 240 ha); the Indus about 7.6 km away carries about 3,800 m³/s |
| A village near Mohenjo-daro | `27.33598,68.07729,4285` | a 58-house village 6 km west of the town |
| Harappa | `30.63,72.86,4285` | the second city; the Ravi channel about 6.6 km away (about 170 m³/s) |
| The boat's upstream end | `27.7,68.87,4285` | Rohri and Sukkur, where the boat's reach starts |
| Mohenjo-daro, 1340 BCE | `27.33,68.14,3365` | after the boat's era (2600 to 1900 BCE) |

## The checks

- [ ] **Descend from the 2260 BCE stop.** Start on the globe at the 2260 BCE stop (`[` / `]`
  from any stop, or launch at Mohenjo-daro and climb out), find the Indus valley and dive at
  Mohenjo-daro. The region loads with the settlements already placed: no buildings pop in after
  the ground shows.
- [ ] **Recognise the settlements from altitude.** From 1 to 2 km the town reads as a dense
  block of houses beside fields, and the villages as small clusters, not as noise. From higher up
  they fade into the ground's colour without a hard edge.
- [ ] **Fly between houses.** Come down to 5 m in Mohenjo-daro and in the village. The houses are
  solid (the fly stops against walls and roofs), stand on the ground (no floating or buried
  houses), and no house sits in water or on top of another.
- [ ] **Cross a region boundary and return.** Fly out of the region (a hop loads the next one),
  then fly back. The town and the villages come back in the same layout: the same houses in the
  same places.
- [ ] **Follow the boat past a village.** Find the boat on the Indus near Mohenjo-daro (two boats
  per 100 km of river, moving downstream at a slow walk). Follow it at 20 to 50 m: it stays on the
  water and clear of the banks, bobs and rolls a little, its sail sways, and its wake trails
  behind. Follow it past a riverside village.
- [ ] **Leave and come back.** Leave the region (climb to the globe), wait a few seconds, then dive
  again at the same place. The boat is where its clock puts it: further down the river by the
  time you were away, not back at its old spot.
- [ ] **Switch to the 1340 BCE stop.** At Mohenjo-daro, step younger with `]` until the stop reads
  1340 BCE (or launch with `--region=27.33,68.14,3365`). There is no boat on the river, and the
  old boat never shows while the new world loads.
- [ ] **No boat above the reach's upstream end.** Launch at Rohri and Sukkur
  (`--region=27.7,68.87,4285`) and fly upstream (north-east along the Indus). There are boats
  below Rohri and none above it.
- [ ] **Harappa.** Launch at Harappa: the city and its villages are there, and the Ravi is drawn
  near the city. There is no boat on the Ravi: the boat's reach is the lower Indus only.

## The poses the benches use

The region bench adds two stops, and the low-flight bench two skims. The poses were found on the
real data by the ignored test `indus_bench_poses` in `crates/timefly/tests/region_loading.rs`
(`cargo test -p timefly --test region_loading indus_bench_poses -- --ignored --nocapture`).

| Bench | Stop | `--region=` | Gated |
|---|---|---|---|
| region | Indus at Mohenjo-daro, Mature Harappan | `27.33,68.14,4285` | flight gated |
| region | Harappa on the Ravi, Mature Harappan | `30.63,72.86,4285` | flight reported only |
| low-flight | Village near Mohenjo-daro | `27.30046,68.07729,4285` | flight gated |
| low-flight | Mohenjo-daro town | `27.29365,68.13889,4285` | flight gated (the town pose for the budgets) |

The low path heads north from the region's centre and is about 4 km out during the 5 m weave
(30 to 45 s, from 3.92 to 4.08 km), so each low-flight region is centred about 3.95 km south of
its target. In a town the path climbs over each roof and dips into the yards and streets
between them, no faster than 5 m/s up or down, so at the skim's 8 m/s it drops only about a metre
below the roofs into Mohenjo-daro's streets (`indus_town_low_path` prints the profile; 0 bounces).
Mohenjo-daro (240 ha) is the densest documented town in reach; Amri, the next
documented site, is about 159 km away, outside the inner field.
