# River and globe render defects: the owner's bug shots of 2026-11-27

Branch `river-render-defects`, cut from `rivers-and-lakes` at `009d2d0` (PR #16) and rebased onto
`main` after #16 merged. This note diagnoses the three bug shots in `~/Pictures/Time Fly/` and
the related issues from Task 12's renders (`manual-checks.md`), groups them by cause and says
which fixes are ready to ship.

**How the evidence was made.** `region_tour --from-shot <sidecar>` replays each shot offscreen at
2560 × 1440; all three replays show the same view and the same defects as the owner's PNGs. For the region
shots a scratch build (not committed) dumped the region's fields (height, water level, the river
texel's ribbon and offset, the surface bytes) at the shot, and the texels were projected through
the shot's camera onto the frame ([`defects/phoenix-texels-projected.jpg`](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/phoenix-texels-projected.jpg)), so every feature in a
frame is tied to texel values. Images are in `defects/`.

## Summary

| # | Issue | Cause | Before the rivers milestone? | Status |
|---|-------|-------|------------------------------|--------|
| A | Globe 250 Ma: dashed blue strokes, a line ending in a blob, slivers | Gaps between rigid plates show the ocean shell | Yes (globe code identical to `main`) | Diagnosed; fix proposed (skirts) |
| B | Phoenix: dotted dark lines beside the river; Andes: dark-blue slivers beside the river | Dry `RIVER_NONE` taps leak a +1,000 m ribbon into a perched river's footprint edge | No (rivers milestone) | **Fixed**, tests RED → GREEN, renders before/after |
| C | Phoenix: river breaks at a hook beside a dark pit; Sichuan: near-black pit | The course runs 3–6 km off its valley, past the corridor's reach; the bed forces a 400 m slot through the plateau, which the coarse mesh hides from afar | No (rivers milestone) | **Fixed**: deep-cut segments rerouted by least-cost path; tests, reality check, renders |
| D | Kanto: tan bands along rivers and coast | The beach rule paints all land under ~9 m, not the coast | Yes (M2 rule, unchanged) | **Fixed**: the shore flag needs the sea; tests, render |
| E | Kanto: small blocky lakes in the bands | Sea-level water in the Tone lowlands decided per hydro tap / lake-map cell | Mixed (DEM-sign rule) | Surveyed coastline applied in the modern-terrain pass and renderer; see the coastal comparisons below |
| F | Phoenix: teal blocky patches at the horizon | Mogollon Rim forest canopy colour on 1.85 km Köppen cells | Yes | Confirmed not water |
| H | Panama 3 Ma (2026-11-28 shots): rows of brown dashes on the sea beyond river mouths | River levels above the sea past the coast (offshore ocean node); the yield rule keeps only texels the centreline passes near | No (rivers milestone) | **Fixed**: past the coast the sea takes the river; tests RED → GREEN, renders |
| G | Slow rivers read maroon from altitude | `RIVER_SILTY` is a fixed brown, sRGB (0.36, 0.30, 0.20) | No (design choice) | Owner's call |
| — | Sri Lanka, Volga delta, Baikal patches, Mega-Chad shore, Andes terraces | Not investigated in this pass | — | Open |

## A. Globe at 250 Ma: the ocean shell through plate gaps

**Shot:** `timefly_20261127-162757_…_250000000y_globe` (2,500 km up, 61° pitch).

**Diagnosis.** The plate pieces are rigid cube-cell quads, one plate per quad, each rotated by its
own plate's rotation; vertices are duplicated along plate boundaries (M1 design). Where two
plates' rotations disagree, their shared boundary pulls apart. Through the slot the camera sees the
ocean shell, 2 km under sea level (`OCEAN_SHELL_DEPTH_KM`), painted ocean because the frame's
coverage mask says a plate covers that point.

Evidence ([`defects/globe-252-plate-debug.jpg`](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/globe-252-plate-debug.jpg), the verification view, top; normal view, bottom):
the blue shell shows only on the **risers** of the stair-stepped boundary between two plates (red
and dark red), one stroke per cell step, and never on the treads: the two plates have separated
across the risers. Each stroke reads as radial because the land is lifted 20× (a 500 m plain
stands 10 km up), so the slot is deep and seen obliquely.

It is not the documented "slivers 1–2 Myr from a frame" (M1 plan): 250 Ma is 2 Myr from the
252.0 Ma frame, but the strokes are just as strong **at exactly 252.0 Ma**, and gone at 244.6 Ma
([`defects/globe-250-252-244.6.jpg`](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/globe-250-252-244.6.jpg): 250, 252, 244.6 Ma, top to bottom, same pose).

**Before the milestone:** yes. `globe.wesl`, `planet.wesl`, `crates/timefly/src/globe/` and
`timefly_core::{globe, geodynamics}` are byte-identical to `main`, with the same data.

**Fix (proposed, not made):** skirts. Each piece's boundary edges (an edge used by one quad of
its plate) get a quad hanging down to the shell, coloured from the edge's own sample, so a slot
seen at an angle shows the plate's side, not the shell. Alternatives: paint covered shell texels
with the frame's land where its elevation is positive (it would ghost land behind plates that
drifted away from their frame position between frames), or close the gaps in the bake by
overlapping neighbouring plates (the footprint dilation, R12, only fills unowned cells). The
verification view also shows depth-tie speckle where two plates overlap with equal elevation; it
is invisible in the normal view (same raster, same colour).

## B. Water strips beside perched rivers (fixed)

**Shots:** Phoenix (`…_33.833N_111.864W_38724m_…`) dotted dark lines along the valley edges;
the Andes east of Titicaca (`manual-checks.md` §17) thin dark-blue slivers a valley-width from the
river.

**Diagnosis.** Two ingredients:

1. *Perched levels.* The river's level comes from the 10 km lattice graph and here stands up to
   96 m above the fine DEM's valley floor. Every texel inside the river's valley half-width (its
   footprint, about 3 km wide on the Verde at 34.1° N) is a river texel holding that level, so its
   water stands over its ground. Inside the footprint the ribbon (negative away from the
   centreline) correctly hides it. Example, row 400: level 800 m over ground 714–750 m.
2. *The sentinel leak (the code bug).* Every non-river texel stores `RIVER_NONE` = ribbon
   +1,000 m (meaning "over standing water"), dry texels included. Readers rebuild a sub-texel
   river as `hw − |o|` with `hw = ribbon + |offset|` interpolated. Between a footprint texel
   (hw 11 m, offset −1,000 m) and a dry neighbour (hw 1,000, offset 0) the rebuilt ribbon turns
   positive about a quarter of the way across, and while the interpolated level is still above
   the ground, water is drawn: a strip along the footprint's edge, parallel to the river. The
   crossing guard's fallback (interpolating raw ribbons) had the same leak.

**Fix (commit on this branch).** In a cell that holds a river tap, a dry tap that is no river
(`level − h ≤ DRY_BELOW_M`) stands outside the water: ribbon −1,000 m, offset 0, no flow
(`timefly_core::terrain::river_taps`, mirrored in `terrain_cdlod.wesl`'s `tap_river`). Wet
non-river taps (lake, sea) keep +1,000 m, so river mouths and lake shores are unchanged; cells
with no river tap are untouched.

**Tests.** `a_perched_river_draws_no_water_at_its_footprints_edge` (a footprint 5.2 texels wide
holding its level 80 m over the ground; it failed with water drawn 1,397 m from the river, ribbon
11 m, thickness 0.04 m) and `the_crossing_guard_keeps_dry_taps_dry` (failed with ribbon 323 m
over a dry tap). Both assert their fixture creates the hazard. All 396 `timefly_core` tests pass;
`shader_compile` validates the shader.

**Renders.** [`defects/phoenix-before-after.jpg`](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/phoenix-before-after.jpg) (the bug shot's pose, before and after: the
dotted lines are gone, the river is unchanged) and [`defects/andes-before-after.jpg`](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/andes-before-after.jpg) (§17's pose,
4 km, 45° down; before is the committed [`render-andes-rapids-down.jpg`](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/render-andes-rapids-down.jpg): both slivers are gone; the
river is less white because that render predates Task 11c's later rounds; the straight terraces
remain, a separate cause, not investigated).

**Not run:** the `timefly` crate's unit tests and clippy. Disk was at the target guard's floor
(5.0–5.2 GB free; a `timefly` test binary costs about 900 MB) and the guard was already deleting
build dirs.

## C. The hook and the pit: a course off its valley (fixed)

**Shot:** Phoenix (the Verde north of Bartlett Lake). Probably also the Sichuan pit (§14), not
checked.

**Diagnosis.**

- The "hook" is a corner of the course's polyline: a lattice node, where one straight link meets
  the next (row 330 in [`defects/phoenix-texels-projected.jpg`](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/phoenix-texels-projected.jpg)).
- Downstream of it the course crosses a plateau at 1,000–1,550 m while the fine DEM's own Verde
  valley, its floor at 790–890 m, runs 3–6 km east of it (rows 332–372, read from the
  uncarved texels beside the carve). The relaxation that moves a course onto its valley floor
  reaches only about ±3 km: node relaxation ±2.7 km, sub-point offsets ±3.3 km (`C` = 0.4 of
  the 11 km lattice spacing, interior minima only). The valley lies just past it.
- A river's bed is `min(B, τ)`: the coarse pass bed `B` (here 941–942 m, flat for 14 km) or
  lower where the fine floor allows, never higher. So the carve cut a slot 600–900 m wide and up
  to 400 m deep through the plateau to reach `B`.
- From 70 km the terrain mesh (LOD 3, 1.17 km quads) bridges the slot. The water is drawn the
  whole way: a render with the distant terrain dropped shows the river continuous through the
  slot ([`defects/phoenix-mesh-experiment.jpg`](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/phoenix-mesh-experiment.jpg), third panel; a 10× finer water mesh alone changes
  nothing). The water's depth pull, about 43 m there, cannot reach it under the bridge, and the
  per-pixel shading paints the slot's west wall black: the "pit".

**Before the milestone:** no; the carve and the river courses are the rivers milestone's.

**Fix (commit on this branch, the owner's choice of 2026-11-28).** A segment whose corridor
course stands more than `REROUTE_CUT_M` = 150 m over its pass bed at some interior sub-point is
refined along the least-cost path instead: the joining search of Task 11e (one lattice spacing
either side of the chord), with each step's climb measured from the pass bed lerped along the
segment rather than from the straight line between its ends' floors (with the ends' line, a
path between two plateau nodes has no reason to leave the chord). The path is smoothed four
times instead of once, since on gentle ground the cheapest 8-neighbour path is a staircase. It
replaces the corridor only where its own deepest cut is smaller. Segments with an end on one of
today's burnt courses keep their anchors; joining segments are unchanged. `relaxed_centreline`
(the reality check's) applies the same rule, so every region and the check agree.

**Tests.** `a_river_follows_its_valley_where_the_corridor_misses_it`: a valley that meets the
lattice at every node and swings 6 km off between them, cut into a plateau 400 m over the bed;
every refined sub-point stays within 50 m of the floor (RED: 75 m and more with the reroute off),
the result is identical at a budget of one unit a step, a second region 67 km away refines the
rerouted segment bit for bit the same, and the reality check's centreline crosses no plateau.
`links_that_do_not_join_a_course_are_unchanged` is re-pinned: both its fixtures hold corridors
that cut far deeper than 150 m (2 km in the tree), and the test now asserts each holds a rerouted
segment. `placed_boulders_and_collars_lie_in_the_drawn_water` judges its 200 m river against
`MAX_BOULDERS`, which that river already hit before the change (16,040 of 47,866 kept, the
check passing by 0.5%); the rerouted course is longer (53,088 generated, 16,115 kept). All 397
`timefly_core` tests pass and clippy is clean.

**The reality check.** Same 270 summary lines and verdicts as `9814212`: everything passes
except the Indus box, which failed identically before. Two of the Amazon box's missed links in
the Peruvian Andes moved slightly (worst 62.5 → 61.0 km, 27.7 → 28.4 km); the box passes.

**Renders.** [`defects/phoenix-reroute-shot.jpg`](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/phoenix-reroute-shot.jpg) (the bug shot's pose; left before, right after):
the river runs on past the hook instead of vanishing into a black gash; a few short breaks
remain where the real valley's own shadowed wall hides the water from 70 km.
[`defects/phoenix-reroute-6km.jpg`](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/phoenix-reroute-6km.jpg) (6 km, 45° down; top before, bottom after): the course leaves
the straight link and curves down the real valley; the slot, its two black trenches and the
smeared walls across the plateau are gone. The hook's corner stays: the upstream segment's
corridor does not cut deep enough to be rerouted.

**Sichuan (§14).** [`defects/sichuan-reroute.jpg`](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/sichuan-reroute.jpg) (the §14 pose, 6 km, 45° down; top the
committed render, bottom after): the near-black pit beside the Min and the orphan dash on the
slope are gone. The course near the mountain front now swings west round a ridge before turning
east, with a shadowed slope beside the bend; whether that bend follows the real Min needs the
owner's eye (the texels there were not dumped).

**Not measured:** region generation time in release (`time_a_river_dense_region`). A rerouted
segment costs one path search like a joining segment (at most 4,096 lattice points); the debug
replays generated the Phoenix region in 372 ms of preparation.

## D. Kanto's tan bands: the beach rule is elevational

**Shot:** `…_35.461N_141.125E_19959m_…` (Kanto from the Pacific).

**Diagnosis.** The generator sets the shore flag where the carved height is within ±15 m of sea
level (`SHORE_BAND_M`, `worldgen::generate::surface`), and `terrain.wesl` paints sand where the
flag is set and the height is under about 1–9 m. Nothing in the rule asks how far the coast is,
although its own comment says sand "along shores, just above the sea". Kanto's plains are low:
13% of the inner field's land is under 9 m, in broad bands along the lower Tone and the Kujukuri
coast ([`defects/kanto-low-land-map.jpg`](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/kanto-low-land-map.jpg): pale = under 9 m, tan = 9–15 m), which is exactly where
the frame is tan ([`defects/kanto-bands-crop.jpg`](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/kanto-bands-crop.jpg)). River carving adds little: 534 of 5,469 river
texels are under 15 m.

**Before the milestone:** yes (the rule and `terrain.wesl` are unchanged since `main`).

**Fix (commit on this branch, 2026-11-28).** The shore flag now also needs the sea: the texel's
own water-rule test, a coarse (1.85 km) corner below sea level joined to the ocean (or, with
no pass, any such corner). That test is a function of the direction, so every region agrees, and
it already leaves out sub-zero lowlands the ocean does not reach. The beach is therefore about one
coarse cell wide on a low coast and absent inland; Barren-era mats follow the same flag.
[`defects/kanto-beach-before-after.jpg`](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/kanto-beach-before-after.jpg) (the bug shot's pose): the bands along the Tone are gone,
a narrow strip follows the Pacific and the bay, and a little sand rings the sea-level water
inland where the sea test allows it.

**Tests.** `the_shore_flag_belongs_to_the_sea` (a 3 m plain beside a sea: RED with a shore
15.5 km inland; now none 15 km or more inland, the coast flagged). `without_a_pass_the_terrain_is_m3s`
keeps its pre-rivers goldens by hashing the shore bit as M3 set it, and asserts the bit itself is
M3's band where a coastline corner is below sea level and clear elsewhere (with texels of the
second kind present). All 398 `timefly_core` tests pass; clippy is clean.

### Why the sea-level curve starts at +8.96 m

The first two rows of the archived Spratt & Lisiecki long-PC1 reconstruction give +8.96 m
at 0 calendar ka BP and +7.72 m at 1 ka BP. The reported 95% interval for the first value is
−1.21 to +20.38 m. It is an estimate from a stack of proxy records calibrated over the Holocene
and the Last Glacial Maximum. The authors did not constrain its individual 1950 estimate to
zero. [NOAA source data and column definitions](https://www.ncei.noaa.gov/pub/data/paleo/contributions_by_author/spratt2016/spratt2016-noaa.txt)

The bake copies that column and converts years before 1950 to years before the game's 2026
epoch. The live manifest has `[0.000076, 8.96]` and `[0.001076, 7.72]`. The timeline holds
the first value up to its first knot. The recent terrain samples ETOPO plus the ICE-6G change,
which is zero at present. For the present-day coastline mask, match land polygons to the
modern ETOPO datum (0 m). Subtracting the proxy's first value from every knot would also move
the calibrated glacial lowstand.

## E. Kanto's blocky lakes

Inland water in the bands stands at level 0 (no lake has another level): the lower Tone and the
lake there (449 texels, its bed down to −51 m). Beside it lie 1,341 dry texels at or below 0 m
(median −4 m, down to −48 m): ETOPO's sub-zero lowlands and lake floor that the sea and lake
candidates do not reach. Whether a cell floods is decided per hydro tap or lake-map cell, so the
wet/dry edge follows cell lines: the blocky outlines. This is the DEM-sign estuary problem and the
"lake map re-baked from water surfaces" follow-up already listed in the spec.

## F. Phoenix's teal patches

Projecting the frame's teal pixels onto the field: no water under any of them, and 87% sit on
biome class TemperateBroadleaf at 2,100–2,300 m (elsewhere Steppe, Mediterranean, ColdDesert).
The Mogollon Rim's forest, drawn as canopy colour on the 1.85 km Köppen cells.

## G. Maroon slow rivers

`river_tint` mixes `RIVER_CLEAR` (sRGB 0.10, 0.32, 0.33) toward `RIVER_SILTY` (0.36, 0.30, 0.20)
as the speed falls below `SILT_SPEED_MPS`; from altitude a narrow silty river reads as a dark
red-brown line. A lighter, greyer silt, or a blend toward the sky's reflection with distance,
would read as water. An art decision.

## H. Panama at 3 Ma: river dashes on the sea (fixed)

**Shots (2026-11-28, build `f9348bd`, unchanged on `59e98ae`):** `…_9.035N_79.252W_23371m_…`,
`…_9.043N_79.195W_17210m_…`, `…_8.898N_79.129W_5713m_…`. Rivers cross the isthmus and carry on
past the coast as evenly spaced short brown dashes on the open sea.

**Diagnosis** (`panama_sea_dashes_dump` in `timefly_core/tests/real_bake_region.rs`: the 3 Ma pass
and the shots' region and seed over the real bake):

1. *Levels above the sea past the coast.* A segment's bed is lerped from its node's bed to 0 m
   at its ocean node. At 3 Ma the lattice is n = 180 (about 55 km), so the ocean node can lie
   tens of km offshore. River 5942 (in the shots, node bed 4.9 m) holds levels 0.5–0.7 m over
   sea floor down to −39 m; river 5941 (node bed 186 m) holds 107 m → 0.5 m over sea floor
   from −10 m to −954 m. 126 inner texels held river water over sea floor below −2 m.
2. *Why dashes, not a line.* `choose_water` lets a river beat higher-than-ground standing water
   only where its ribbon is positive (the texel's centre inside the river). On land nothing
   competes, so every footprint texel is a river texel and the shader rebuilds the 68 m river
   from their offsets. Over the sea the off-centre footprint texels go to the sea, so only
   texels the centreline passes within 34 m of survive: runs of three rows every twelve (rows
   436–438, 448–450, 460–462 as the course drifts about 24 m a row across columns 688 → 686 at
   293 m texels). Each run draws as a dash.

**Fix.** A river is no water candidate where the sea is one and the texel's ground before the
river's carve (`h1`) lies below 0 m: past the drawn coast its water is the sea's. Using `h1`
rather than the carved height keeps rivers whose channels are cut below 0 m into land at their
mouths. No shader change; the region heights are unchanged (the carve never raised sea floor).

**Not fixed: perched levels near mouths.** The same lerp keeps levels well above the coast on
land (river 5941 reaches the coast at about 107 m), where the bank rule raises the ground beside
the channel. Lerping the bed to 0 m at the coarse coast (the first sub-point whose floor is
below 0) instead of the ocean node would address that; it changes the beds and the region-
agreement rules, so it is left as a follow-up.

**Tests.** `a_river_draws_no_water_over_the_open_sea`: a pass on an n = 180 lattice over a wet
coastal plain folded into a V, so one large river runs into a sea floor falling 2% offshore. It
asserts the hazard (sub-points above the sea over floor below −20 m), that no river texel lies
deeper than any channel, and that river texels still meet the sea. RED: 59 river texels at
level 6.7 m over sea floor −51 m. `the_highest_water_wins_with_the_stated_ties` adds the rule's
cases: over sea floor the sea wins even inside the ribbon; a channel cut below 0 m into land
keeps its river; so does sea floor with no sea candidate. All `timefly_core` tests pass; clippy
is clean. After the fix the dump finds 0 river texels over sea floor.

**Renders** (`region_tour --from-shot`, before = `59e98ae`, after = this fix; top before,
bottom after): [`defects/panama-dashes-23km.jpg`](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/panama-dashes-23km.jpg), [`defects/panama-dashes-17km.jpg`](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/panama-dashes-17km.jpg): the dashes
are gone and the rivers still run to the coastline. [`defects/panama-dashes-6km.jpg`](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/panama-dashes-6km.jpg): the river
meets the coast as before; the small brown smear past the mouth is gone.

## Not investigated in this pass

Sri Lanka's short, broken rivers and the missing Mahaweli (a hydrology question: discharge
threshold or the lattice route), the Volga's single channel (the model draws one course per
river; a delta needs distributaries), Baikal's west-shore tan patches, Mega-Chad's speckled shore,
and the Andes valley's straight east–west terraces.

## Wave A investigation, 2026-12-01

These are 1280 × 720 offscreen Metal captures from `region_tour high`, looking
45° down, with full noise and 1.0 render scale pinned. Each pair has the
`59d602e` baseline above and the wave A candidate below. Camera coordinates and
heights are given so the same views can be repeated. Water animation and plant
wind are live in the captures.

| Region and pose | What the pair shows |
|---|---|
| [Andes](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/wave-a-andes.jpg), −15.6°, −68.7°, 4,000 m | The outer shoulder is softer after the lift fades across the valley. Straight inner edges remain. |
| [Indus tributary](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/wave-a-indus.jpg), 32.5735°, 75.8714°, 150 m | The narrow river is continuous at the rapids. The change to the trailing foam is subtle at this height. This view does not establish a fix for kinks at other bends. |
| [Sichuan](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/wave-a-sichuan.jpg), 31°, 103.6°, 6,000 m | The lighter silt is the sitting 1 candidate. Compare the slower reaches on the plain. |
| [Phoenix](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/wave-a-phoenix.jpg), 33.833°, −111.864°, 38,724 m | The Verde still turns sharply. Tracking the previous corridor minimum does not round the turn in this view. |
| [Panama](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/wave-a-panama.jpg), 9.035°, −79.252°, 5,700 m, 3 Ma | The coastal reach now descends before the offshore lattice node. The shore continues to the sea without a line of offshore river dashes. |

**Andes height probe.** Repeating the same view with `--no-rivers` removes the
terraces. A second run dumped the inner field at 293 m spacing with and without
the hydrology pass. In the candidate at row 487, column 511, the field stores a
water level of 1,843 m over ground at 1,690 m. Just east, column 512 stands at
1,832 m against 1,688 m in the bare field. At row 499, column 495 the bank stands
at 2,112 m against 1,899 m without the pass. Grading the outer half of the bank
removes the sudden cutoff in bank lift there. Correcting the underlying perched
water would change levels along the mountain reach and is an owner decision.

**Panama height probe.** In the original 3 Ma region and seed, the refined courses
of rivers 5941 and 5942 no longer stand above water over negative coarse floor.
The remaining positive sample in the diagnostic is the zero-width head of river
5972 at its first sub-point. The dump found zero drawn river texels over sea
floor. The synthetic coastal fixture still draws river texels adjacent to the sea.

**Parallel courses.** The reality check now reports adjacent starts of major
channels that remain neighbours and point within about 45° of each other for
three steps, with distinct nodes on both paths. At the 10,000 km² drainage-area
threshold it found two pairs in the Indus box (34.45°, 70.48° and 33.54°,
80.48°) and 36 in the Amazon. Consecutive starts can be part of the same reach.
These are locations to inspect against the reference. The geometry alone
cannot distinguish a real pair of valleys from a routing error.

**Reality check.** The Indus scored 82.7% within 10 km with 74/84 links matched.
Its every-link bar still fails. The Amazon scored 91.7% within 25 km and passed.
The Indus coverage work follows in wave B1.

### Andes after lowering the mountain reach

The 30 km incision window was the limiting factor. At the refined river point
nearest row 487, column 511, the sampled valley floor was 1,688 m. The pass bed
30 km downstream was still 1,848 m and kept the water above the floor. A 60 km
window preserves the same downstream constraint and overlapping-region agreement.
At the original texel, the resulting water level fell from 1,843 m to 1,685 m.
At row 499, column 495 the former 2,112 m bank is now 1,888 m, within 11 m of
the 1,899 m uncarved terrain. The straight, shadowed terraces across the near
valley are gone in the repeated 4,000 m view.

[Andes before and after lowering the water](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/andes-valley-level.jpg)

## Lake surfaces, 2026-12-01

Metal captures at 1280 × 720, fixed render scale 1 and full detail noise:

| Lake and pose | Observation |
|---|---|
| [Baikal](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/surface-baikal.jpg), 53.5° N, 108° E, 150 km | One continuous lake surface. Tan patches remain along the west shore. |
| [Mega-Chad](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/surface-mega-chad.jpg), 13° N, 17° E, 8 ka, 150 km | A speckled band extends along the southeastern shore. This past lake comes from the water-balance model. The marsh appearance remains a sitting 1 decision. |
| [Dead Sea](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/surface-dead-sea.jpg), 31.5° N, 35.5° E, 400 m | Continuous water at the camera. The hydro check reads −415 m, the HydroLAKES v1.0 value. |
| [Titicaca](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/surface-titicaca.jpg), 15.8° S, 69.4° W, 2 km | Continuous water at the camera. The hydro check reads 3,815 m. |

## Modern coastal comparisons, 2026-12-01

Each pair uses the same camera on Metal, 1280 × 720, full detail and render
scale 1. The upper frame predates the coastline mask. The lower frame uses the
surveyed land spans. Both use the same HydroLAKES surface levels.

| Pose | Feature to inspect |
|---|---|
| [Kujukuri, Kanto](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/coast-kanto.jpg), 35.70° N, 140.65° E, 18 km | The blocky patches of sea-level water just inland of the Pacific beach disappear. |
| [New Orleans](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/coast-louisiana.jpg), 29.87° N, 90.09° W, 9.5 km | The foreground is dry land around the Mississippi. Lake Pontchartrain retains a continuous near shore. |
| [Rhine delta](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/coast-rhine.jpg), 51.84° N, 4.78° E, 9 km | The river ribbon can be followed through the drained polders south of Rotterdam. |

## Rounded river bends

The region now trims the inside of sharp polyline turns and eases an incoming
reach into the next reach's direction. The surveyed join stays in place. Each
adjusted sample must stay within 2 m of the original valley floor in elevation.
The change applies before river incision and water packing.

| Site | Measured change at the bend | Metal captures, before above and after below |
| --- | --- | --- |
| Verde, 33.9885° N, 111.7171° W | 105° to 79°. The channel still follows the steep-sided valley. | [Verde, 3,500 m AGL](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/rounded-verde.jpg) |
| Indus tributary, 32.6053° N, 75.9016° E | 66° to 48° at the sharpest sampled corner within 6 km of the original 150 m tour. | [Indus tributary, 1,000 m AGL](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/rounded-indus-bend.jpg) |

Angles are the changes of direction between consecutive segments of the 500 m
refined centreline. The camera settings and terrain match within each pair.
The live chase camera, water and foliage can vary between frames. The slow-water
tint remains a preference for sitting 1.

## Forest river at 66 Ma, native review on 2026-12-02

The shot at 8.905° N, 103.436° E, heading 359°, showed a pale strip widening across
the canopy toward the horizon. Hiding the water mesh removed the strip. Fifty metres
north of the fly, the interpolated water level was 211.69 m and the terrain was
149.10 m. The carve had kept the lower terrain under the modeled river. Looking
downstream also let the along-river span of a pixel widen the drawn channel.

The land channel now follows its modeled bed through local dips. At the same sample
the ground is 211.64 m, with the same water level. The shader measures pixel coverage
across the bank. Tree trunks leave half their tree height plus 2 m of clearance on low
banks. Shrubs and ground cover can grow to the edge.

The upper pair replays the owner's saved camera on Metal. The higher ground places
that camera in the canopy. The lower pair raises both cameras by 65 m to show the river
between the trees. Each pair uses the same heading, pitch and 50% render scale.

[Compare both views before and after the fix](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/forest-river-banks.jpg)

## Stepped ancient shoreline at 66 Ma

The December 2 bug shot at 34.080° N, 110.494° E shows the ancient sea from
19,227 m up. At the saved heading of 301°, strips of dry ground cut across
the foreground inlet at right angles. The hydrology pass had no lake there.

Two sampling rules produced the steps. The PaleoDEM ocean surface can report
exactly zero metres, which the continental pass treated as dry. Separately,
four land samples surrounding a narrow marine trough could force its bed up
to +1 m even when the centre was 200 m below sea level. The reconstruction
now gives those marine shelves a submerged bed and uses the centre elevation
when limiting coastal detail. Where an inlet extends beyond the marine cells,
the generator checks the intervening bed towards nearby ocean nodes.

I replayed the sidecar on Metal at 1536 × 812. On a 1 km sampling grid across
the foreground (region-local x from −220 to −120 km and z from 20 to 110 km),
2,276 of 9,191 points showed exposed terrain below sea level before the fix.
The same grid had zero afterward. A separate synthetic basin behind a coastal
ridge stayed inland.

[Compare the shoreline at the saved camera](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/ancient-shoreline.jpg)

## A river's head drawn over the shrubs in its path, 2026-12-03

The bug shot at 19.484° N, 109.181° E, 1 Ma, heading 80°, looks east from the chase camera
1.6 m behind a fly skimming the grass. A river whose head lies a few tens of metres ahead runs
toward the camera as a hairline (its true width tapers to nothing at the source, so the
fragment stage's one-pixel minimum draws it). The line is drawn on the faces of grass blades
and shrubs that stand between it and the camera.

The water's vertex stage pulls the surface's depth toward the camera by 1 m plus 0.06% of the
distance, so the water wins depth ties against the terrain at its shore. Any plant less than
about a metre in front of the water, measured along the ray, lost to it too. From 1.6 m away
that is every blade near the river. A second shot a few hundred metres downstream (13:46 UTC,
heading 63°) shows the river as a channel some 0.2–0.3 m wide: the grass leaning over it from
both banks, 0.5–3 m from the camera, is cut off along the water's straight edges, and so are
the bases of the reeds at its head.

Near the eye the constant metre is now 2% of the view distance (`WATER_NEAR_PULL`), reaching
1 m at 50 m; beyond that the pull is unchanged. The finest terrain patches follow the fields
to centimetres, so the water still wins its ties at the shore. The rapids' rocks take the
same pull above the waterline (`scatter.wesl`), so they stay in front of the water. Tested by
`the_depth_pull_shrinks_near_the_eye` (`water.rs`); not replayed, since the real bake isn't
available in the cloud.
