# Rivers and lakes: open-item inventory (main at 923a799)

Read-only survey, 2026-12-01. Nothing was built or run. Every cause marked *(hypothesis)* comes from
reading code and notes, not from a replay. Paths are relative to `/Users/adsouza/Code/time-fly`.

Sources read: design spec §7.5 and §14 (`docs/superpowers/specs/2026-11-21-time-fly-design.md:179-184`,
`:307-313`), `docs/superpowers/specs/2026-11-25-rivers-and-lakes-design.md`, the plan and its appendix
(`docs/superpowers/plans/2026-11-25-rivers-and-lakes.md:1073-1477`), everything in `docs/testing/rivers/`
(`render-defects.md`, `manual-checks.md`, `reality-check.md`, `performance.md`, `canyon-dashes.md`), and
`git log d671f4f..origin/main`.

## 0. What post-merge history already closed

The spec's follow-up line (`time-fly-design.md:313`) predates these. The `river-render-defects` branch merged
as PR #17 and #27 ("river bouncing") landed. None of them touches the owner's follow-up list below.

| Defect | Commit | Note |
|---|---|---|
| Phoenix dotted lines / Andes dark-blue slivers (water strips at a perched river's footprint edge) | 5239943 (#17) | `render-defects.md` §B. Manual check 17's "slivers" half is done. |
| Phoenix hook and black pit; Sichuan pit | 78407ce (#17), 04d892d | §C. The hook's own corner stays (upstream corridor not deep enough to reroute). Sichuan: pit and orphan dash gone, but the new bend "needs the owner's eye". |
| Kanto tan bands | ca8dc0a (#17) | §D: shore flag needs the sea. |
| Panama 3 Ma dashes on the sea | 6b514bf | §H. "Perched levels near mouths" explicitly left open (item 14). |
| Grand Canyon dashes | 0d180bb (#21) | `canyon-dashes.md`: coarse vertices lowered onto river floors. |
| Plain rivers ruler-straight, sources full width | f40710a (#22) | Head taper and wobble. |
| Rivers bouncing with the camera | 8356690 (#27) | Water drawn on the terrain's patches. Render change, not hydrology. |
| Green banks, flow visible from the air | 41056f9, a962b1f, 5a7f3f1 | Look work. |

Not touched since the rivers merge: `crates/timefly_core/src/hydrology/lakes.rs`, `lakemap.rs`,
`tools/bake/timefly_bake/lakemap.py`, `data/hydrology/*`, the white-water shaders, `crates/timefly/src/hydro/job.rs`
step sizing. Nothing on main addresses the Andes terraces, Sri Lanka, the Volga delta, Baikal, Mega-Chad, the Indus
bar or the web `sample` step.

## 1. The owner's list, item by item

### 1. Coastline mask (polders, lagoons, New Orleans)
1. **What:** the sea test uses DEM sign (below 0 m and joined to the ocean means ocean). ETOPO stores polder floors, lagoon
   floors and estuary beds below 0, so they flood as sea or pin a river course at 0 m.
2. **Status:** open, nothing implemented. Symptoms: `reality-check.md:428-434` (19 pinned course nodes: Lek, Waal ... "polders"),
   `:549` (a data lake at -0.1 m beside New Orleans), `:633`, `:1037`; `render-defects.md` §E (Kanto: 1,341 dry texels at or below 0 m, blocky lakes).
   The Mississippi's New Orleans via now passes (7.6 km, `hydro-check-summary.txt:61`), thanks to burn rules A/B, not a mask.
3. **What would change:**
   - Bake: a coast mask raster from a real coastline (Natural Earth `ne_10m_land` or `ne_10m_coastline`, same family as the existing
     sources in `data/sources.json`), a new module beside `tools/bake/timefly_bake/lakemap.py`, shipped like
     `data/hydrology/lake_map.bin` (`include_bytes!` at `crates/timefly_core/src/hydrology/lakemap.rs:13`).
   - Core: the pass's ocean flags (`hydrology/pass.rs`, ocean dilation `OCEAN_STRAIT_M`, `straits.rs`) treat "below sea but the mask says
     land" as land (polder) and "mask says sea" as ocean (lagoon). Today's-terrain eras only (`data_lakes` / `todays_terrain`, as the lake map does).
   - Region: `worldgen/generate/water.rs::ocean_near` (`:215`), `worldgen/generate/mod.rs:1211` (`carved.sea = below_sea && ocean_near`) and
     ca8dc0a's shore flag must read the same mask so pass and region agree. No WESL change (water is a texture).
   - Reality check re-run; region golden hashes in `generate/tests.rs` re-pinned.
4. **Size:** M (L if past eras need palaeo-coasts; recommend today's-terrain eras only).
5. **Dependencies:** a data download (Natural Earth land polygons, public domain, a few MB, under the 100 MB pre-approval). One mask re-bake. Do with item 3 for Kanto's Tone lowland.
6. **Owner decision:** yes: the coastline source, and whether past eras use the mask (recommend not).

### 2. Channel losses (Nile 5.1x at Aswan)
1. **What:** the pass has no wetland evaporation and no channel loss, so the game Nile gains water (14,089 vs 2,757 m3/s published, which is a post-dam figure).
2. **Status:** open. `reality-check.md:681`, `:1030-1037`, `performance.md:351`, `hydro-check-summary.txt:76` (the only discharge FLAG; the other 17 gauges sit at 0.48x to 1.71x).
3. **What would change:** `crates/timefly_core/src/hydrology/pass.rs` stage `Walk` (about `:575-602`, where `capacity` supplies lake net evaporation) and
   `hydrology/lakes.rs::walk_step` (`:723`), which accumulates discharge downstream. Add a per-river-node loss: discharge reduced by
   river-surface area (hydraulic width x reach length) x `table.lake_evaporation_at(T)` minus precipitation, plus a wetland sink for flat,
   wet reaches (the Sudd). Parameters in `data/hydrology/climate_table.json` and `params.rs`. Constraints: discharge stays consistent with the
   ruling "discharge only grows downstream between lakes" (plan `:1145`), and rivers that dry out end (the graph build in `graph.rs` already drops `q < RIVER_MIN_DISCHARGE_M3S`).
   The Python reference (`tools/bake/timefly_bake/hydro_ref.py`) mirrors the pass, so it needs the same rule.
4. **Size:** M. The physics is small; the cost is re-judging every gauge and outlet and the golden fixtures.
5. **Dependencies:** none external. Best after items 1 and 3 (they change which nodes are river vs sea or lake), so the reality check is re-judged once. Feeds item 7 (a dry-zone river's discharge against the 20 m3/s threshold).
6. **Owner decision:** yes, light: accept the post-dam tolerance, and say whether the Sudd gets a named table entry or a generic flat-reach rule.

### 3. Lake map re-baked from water surfaces
1. **What:** `lake_map.bin` (74 KB, 1,059 lakes at 3') takes each lake's level as the median ETOPO cell inside the polygon. ETOPO holds the bed of
   deep lakes, so Baikal reads -328 m (real 455.5), Superior 24 (183), Michigan 96, Huron 125, Ontario -4; 144 more, mostly small mountain lakes, read below their shore ring.
   Workaround today: the hand-made cited table `data/hydrology/lake_levels.json` (Caspian, Baikal, Great Lakes, with the `endorheic` flag).
2. **Status:** open, ruled to wait. `reality-check.md:188` ("Re-baking it from water surfaces is the follow-up"), `:233-240` (audit 149 to 144), `:269-285`
   (Erie 18 m below its table level), plan `:937` and `:1448`. Spec: `time-fly-design.md:313`.
3. **What would change:**
   - Bake: `tools/bake/timefly_bake/lakemap.py` (levels from the ETOPO median, `LAKE_CLASSES`) gets a water-surface level source. Candidate:
     HydroLAKES (an `Elevation` field per lake, CC BY 4.0, large; polygons are hundreds of MB zipped). Natural Earth lakes carry no elevation. Rasterise to the same `TFLM` format
     (`lakemap.rs` decodes it) so the core format is unchanged.
   - Core: with real surfaces, retire the "table lake judged at table level" special cases (`hydrology/lakes.rs`, `pass.rs::table_surfaces`), keep the table only as cited overrides,
     and rebuild the audit line and lake bars in `crates/timefly/src/hydro_check.rs` and the Python mirror.
   - Renders: re-check Baikal (item 11), Mega-Chad (item 12), the Dead Sea and Titicaca.
4. **Size:** M (fetch, bake, re-run the reality check, goldens); L if the table is retired and the audit rebuilt.
5. **Dependencies:** a download that likely exceeds 100 MB (needs the owner). Re-bakes `lake_map.bin`. Pair with item 1.
6. **Owner decision:** yes: the source dataset and licence (a credits line), the download, and whether the cited table stays as an override layer.

### 4. Lacier white-water wakes
1. **What:** thin the solid core of each foam wake into streaks so neighbouring wakes stop merging into straight-sided sheets (owner, 2026-11-27: "Ship, tune later").
2. **Status:** open by design. Plan `:1455`, `manual-checks.md:150-160`, `time-fly-design.md:310`. The shipped look is round 5 (03d96b9).
3. **What would change:** `crates/timefly/assets/shaders/scatter.wesl` (`collar_shape` `:241`, `collar_foam` `:292`, `foam_fragment` `:330`, `collar_coverage`) and the Rust mirror in
   `crates/timefly/src/boulders.rs` plus the GPU parity test in `crates/timefly/tests/region_gpu.rs`. Approach: replace the smooth `churn` core
   (`scatter.wesl:253-258`) with a streaked mask: multiply it by a flow-stretched noise threshold (the existing `fine` flow-map layer already gives 4:1 streaks) whose cutoff grows
   downstream, so the wake breaks into lace toward its tail; keep the arms and pillow. Re-check the 10-28% white target (`manual-checks.md:154`) and the budget "water plus scatter within +1.0 ms GPU" (plan `:1022`).
4. **Size:** S to M (the shader is small; the look is iterative; re-bench).
5. **Dependencies:** none. Needs `shader_compile` (Tint) and `region_gpu -- --ignored`. Re-take [`render-rapid-closeup.jpg`](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/render-rapid-closeup.jpg).
6. **Owner decision:** yes: look approval by eye (the plan caps tuning at a few rounds).

### 5. Kinks in the drawn bank on narrow rivers
1. **What:** where a narrow channel bends or kinks, the 293 m texels reconstruct the bank only approximately (the shader rebuilds a sub-texel river as `hw - |offset|` from four taps), so the drawn edge shows corners.
2. **Status:** open. The only written description is `crates/timefly_core/src/terrain/drawn.rs:3-7` and the follow-up line. No dedicated render or bug shot on file. Tests work around it for rocks (`narrow_kinked_rapids_keep_their_clusters`, `worldgen/generate/tests.rs:2218`).
3. **What would change:** `crates/timefly_core/src/terrain/mod.rs` (`blended_water`, `river_taps`, the crossing guard `CROSSING_REACH_TEXELS` = 1.5, plan `:1165`) with the WESL mirror in `terrain_cdlod.wesl` and `water.wesl`;
   and the centreline source `worldgen/generate/rivers.rs` (`smoothed_points` `:505`, `wobble_offsets`, `offset_point`). Two possible fixes: (a) smooth the centreline at node corners before texelising (the Phoenix hook's corner survives, `render-defects.md` §C);
   (b) a wider-range or second offset channel at bends (changes the texture format and the CPU/GPU parity tests). First step: a before/after render of a narrow river (e.g. the Indus tributaries at 150 m). The fixture `kinked_rapids` (`generate/tests.rs:3107`) exists.
4. **Size:** M (diagnosis first; (a) is S, (b) is M to L).
5. **Dependencies:** none external; region goldens re-pinned if the centreline changes. Overlaps item 6 and the Phoenix hook.
6. **Owner decision:** yes: a bug shot of the worst kink, since the item has no repro on file.

### 6. Andes valley steps (straight east-west terraces)
1. **What:** straight east-west edges with hard shadows across the valley at `--region=-15.6,-68.7,0`, 4 km, 45 degrees down (`manual-checks.md:371-379`).
2. **Status:** open. `render-defects.md` (summary table and §B: "the straight terraces remain, a separate cause, not investigated"). Same at `12ef525`, so it predates the white water. Not re-rendered after 0d180bb or #27.
3. **What would change:** diagnose first (replay the pose with `crates/timefly/examples/region_tour.rs`, dump height rows). *(Hypotheses)*: (a) the bank rule `h' = max(h', hit.level + freeboard)` (`rivers.rs:103-104`) raising ground along lattice rows where the 10 km level steps (perched levels up to 96 m over the floor, `render-defects.md` §B);
   (b) the valley blend `smoothstep(V/2, V, d)`; (c) a source artefact in the coarse rows (`worldgen/coarse/*`). Row-aligned straight edges point at a lattice or row cause, not at meanders. Fix in `worldgen/generate/rivers.rs` (carve) or `terrain/` (blend).
4. **Size:** S to diagnose, S to M to fix.
5. **Dependencies:** perched river levels (item 14 is a related rule). No re-bake. Shares item 17.
6. **Owner decision:** no, unless the fix changes river levels near banks.

### 7. Sri Lanka's short rivers and missing Mahaweli
1. **What:** the wet south-west holds short thin dark lines, some breaking into dashes; no large river crosses the island NE (the Mahaweli).
2. **Status:** open, not investigated (`render-defects.md` "Not investigated in this pass"; `manual-checks.md:230-257`).
3. **What would change:** the Mahaweli is in Natural Earth at **scalerank 8** (checked in `data/raw/naturalearth/ne_10m_rivers_lake_centerlines.geojson`; the Beas is 8 too), but the burn takes rank 7 and under
   (`tools/bake/timefly_bake/rivers_today.py:55`, `TODAY_RIVER_MAX_SCALERANK = 7`; `data/hydrology/rivers_today.json` is 964 KB against a 1 MB ruling). Options:
   - (a) hand-add the Mahaweli through `data/hydrology/rivers_extra.json`, the cited-channel mechanism used for the Yangtze estuary, the Mekong arms and the Orinoco (`reality-check.md:738-750`). S.
   - (b) raise the cutoff to 8: +405 features, +51k points (about +0.5 MB JSON, over the 1 MB ruling and the web size budget). It would also pick up the Beas for item 10. M (re-bake, goldens, reality check).
   - (c) the dry zone's rivers fall under `RIVER_MIN_DISCHARGE_M3S` = 20 (`params.rs:75`) from a 1 degree climate cell; no code fix without finer climate. Dashes from altitude are the sub-texel river reader (item 5).
4. **Size:** S for (a); M for (b).
5. **Dependencies:** `timefly-bake rivers-today` re-bake; goldens of regions with burnt courses. Helps item 10.
6. **Owner decision:** yes: (a) or (b); the 1 MB ruling decides (b).

### 8. Sichuan pit
1. **What:** a near-black pit beside the Min at the mountain front.
2. **Status:** done in code, owner sign-off outstanding. Rerouted by 78407ce; [`defects/sichuan-reroute.jpg`](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/defects/sichuan-reroute.jpg) shows the pit and orphan dash gone. `render-defects.md` §C: whether the new bend follows the real Min "needs the owner's eye".
   Manual check 14 is still unticked (`manual-checks.md:259-279`); the abrupt maroon-to-blue-grey tint switch there falls under item 18.
3. **What would change:** nothing unless the owner rejects the bend (then `REROUTE_CUT_M`, `params.rs:132`, and `rivers.rs`). A taller pose and a join flight are the remaining checks.
4. **Size:** S (verify).
5. **Dependencies:** none.
6. **Owner decision:** yes: visual sign-off.

### 9. Volga's single-channel delta
1. **What:** one dark channel, not a fan of distributaries (the model draws one course per river).
2. **Status:** open. `manual-checks.md:211-229` (the "Acceptable / needs work" line is blank), `render-defects.md` "Not investigated".
3. **What would change:** the mechanism exists: `data/hydrology/rivers_extra.json` holds cited delta arms (Yangtze estuary, Hau, Tien, Rio Grande), merged by `rivers_today.py` and burnt by the pass. Add three to five cited Volga arms (Buzan, Akhtuba, Bakhtemir, ...).
   Open question: a node drains to one receiver, so a burnt arm may carry only local runoff and fall under 20 m3/s and not draw. Check how the Tien and Hau arms got discharge before copying (`reality-check.md:738-750`).
   A flow split at a flagged delta head would be core work (`pass.rs` Walk, `lakes.rs`) and needs a distributary concept the pass lacks (plan `:1390`).
4. **Size:** S if the arms draw as they are; M if discharge must split.
5. **Dependencies:** `rivers_today` re-bake; goldens. Related to item 12 (Caspian shore).
6. **Owner decision:** yes: how many arms, and whether to split discharge.

### 10. Indus reality-check box (74 of 84)
1. **What:** `CheckSpec::standard` needs at least 80% within 10 km and every reference link (`crates/timefly/src/hydro_check.rs:228-233`, `every_link: true`). The box reads 82.8% with 74 of 84 links, worst 81.3 km. The check exits 3.
2. **Status:** open, the owner's call (`time-fly-design.md:308`). The misses are tabled at `reality-check.md:1149-1167`: Shyok (332 km, not in NE), Arghandab (317 km, not in NE), Beas (162 km, rank 8), Sindh MP (151 km), Thar edge to the Rann (140 km), five short ones, and the 2 km Jhelum reach at Muzaffarabad.
3. **What would change:** the bar is a constant. Options: (a) relax it (`every_link: false`, keep 80%), a one-line change plus documentation; (b) close links: rank-8 cutoff (item 7b), hand-add Shyok and Arghandab with citations in `rivers_extra.json`;
   (c) drop the unmatched-by-construction links from the reference (`tools/bake/timefly_bake/hydro_ref.py`, `crates/timefly/tests/fixtures/hydro_reference/indus.json`). The reference (1' DEM) and the game use different sources by design, so (a) plus part of (b) is the honest route.
4. **Size:** S for (a) or (c); M for (b).
5. **Dependencies:** item 7b if links must match. No download for (a).
6. **Owner decision:** yes, required: relax the bar or add rivers.

### 11. Baikal's shore patches
1. **What:** blocky tan texel-sized patches along the west shore ([`render-baikal-down.jpg`](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/render-baikal-down.jpg), `manual-checks.md:197-199`).
2. **Status:** open, not investigated. The render came after Task 11f's table fix, so it is not the old bed-level fragment.
3. **What would change:** *(hypothesis)* the shore is the Data-lake footprint (5.5 km map cells) against the table level. The water rule in `worldgen/generate/water.rs` (`lake_edge` `:172`, `dam_m` `:202`, `h1 = max(h1, L + BANK_FREEBOARD_M)` at an edge) leaves dry texels where the polygon edge cuts steep ground.
   A fix is item 3's re-bake or a footprint rule of "region texels at or below L connected to the lake" instead of mapped cells. Also `hydrology/lakes.rs` (`LakeTap`).
4. **Size:** S to diagnose; M if the footprint rule changes.
5. **Dependencies:** item 3; item 12 shares the shore code.
6. **Owner decision:** no (diagnostic first).

### 12. Mega-Chad's speckled shore
1. **What:** a ragged grainy fringe on the SE shore at 8 ka ([`render-sahara-8ka-down.jpg`](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/render-sahara-8ka-down.jpg), `manual-checks.md:140-152`).
2. **Status:** open; the check asks "marsh or noise", still blank. Not investigated.
3. **What would change:** the palaeolake has no map (water balance only in past eras); its shore is the 10 km lattice taps interpolated onto 293 m texels (`worldgen/generate/mod.rs:1177-1215`, `hydro.lake_tap`, `lake_edge`).
   *(Hypothesis)* per-tap wet or dry on a flat basin edge makes the speckle. Options: fade water depth to the shore over a band (a render choice), or take the lake footprint from a smooth contour of L over the 5' overview. Code: `worldgen/generate/water.rs` and the `terrain/` blend.
4. **Size:** S to M.
5. **Dependencies:** item 11 shares the shore code. No re-bake.
6. **Owner decision:** yes: "marsh" is an art call.

### 13. Web deep-era `sample` step over its 6 ms goal (up to 17 ms; 38.7 ms at start-up)
1. **What:** the continental pass's `sample` stage steps overrun `WEB_HYDRO_BUDGET_MS` = 6 ms in Chrome.
2. **Status:** open. Measured only in the owner's Chrome run of `385bdfc` (`performance.md:387`, `time-fly-design.md:309`). Native steps are 1.1-1.3 ms after fix round 1.
3. **What would change:** `crates/timefly/src/hydro/job.rs`: `Stepper` (`:322-342`), `SLICED_FIRST_UNITS` = 1024 (`:61`, used at `:390`), `SLICED_MIN_UNITS` = 64, `SLICED_MAX_UNITS` = 2^13; and the unit accounting in
   `crates/timefly_core/src/hydrology/pass.rs:475-495` (`Stage::Sample` charges one unit per node). *(Hypothesis)* A deep-era node is `deep.reference_sample` (`worldgen/coarse/deep.rs:327`, a full `rendered_surface` plate lookup plus endpoint samples),
   far dearer than the 107 ns recent-era unit the sizing is tuned on, and the first step is 1024 units with no measured rate; at 0 ka start-up the first step also pays cold overview decode. Fix:
   (1) start the first step at the minimum and ramp by doubling; (2) charge Sample units by `SourceMode` (Reference weighted from a measured per-node cost); (3) end a Sample step on a time check, not only on units.
   Test: a fake `NodeSource` 100x dearer, assert the longest step stays within half the budget (the `Stepper` tests at `job.rs:1178-1201`, `region_loading.rs:2530` records `longest_step_stage`). The Chrome number is the owner's run.
4. **Size:** S (code), plus one owner Chrome run.
5. **Dependencies:** none. Time-box only; results stay bit-identical (the time-boxed-equals-`run_parallel` test pins it).
6. **Owner decision:** no for the code; yes to run the web bench to confirm (`performance.md:373`).

### 14. Perched levels near river mouths (listed "not fixed" in `render-defects.md` §H)
1. **What:** a river's bed lerps to 0 m at its ocean node, not at the coarse coast, so on land near the mouth the level stands above the ground beside the channel (river 5941 reaches the coast at about 107 m).
2. **Status:** open follow-up, deliberately left.
3. **What would change:** `worldgen/generate/rivers.rs` (bed lerp, relaxation) and the pass's bed assignment in `pass.rs` and `graph.rs`: lerp to 0 m at the first sub-point whose floor is below 0. Changes beds and region-agreement rules, so goldens re-pinned and the reality check re-run.
4. **Size:** M.
5. **Dependencies:** item 1 (the mask defines "the coast"); related to item 6.
6. **Owner decision:** no.

## 2. Other open items found

15. **Globe plate gaps at 250 Ma** (blue dashed strokes through rigid-plate gaps): globe code, not rivers (`render-defects.md` §A). *Correction by the plan's author: closed by the plate-seam skirts, PR #23 (9fdbb40, 2026-11-30); only an owner look at 250 Ma remains (`render-defects.md` §A predates #23).*
16. **Kanto blocky lakes** (`render-defects.md` §E): sub-zero lowland floods per tap. Same cause as items 1 and 3; no separate work.
17. **Parallel rivers in breached valleys** (Task 3's BFS routing in pass-through basins, deferred "unless they show on the Indus or Amazon flights", plan `:1320`). Unconfirmed; the Andes slivers it was suspected for were the footprint leak, now fixed. S to confirm with a probe. No owner decision.
18. **Maroon slow rivers / abrupt tint switch** (`render-defects.md` §G): `RIVER_SILTY` is a fixed brown (0.36, 0.30, 0.20); from altitude a slow river reads as a dark red line (Hells Canyon, Sichuan, Sri Lanka renders). `river_tint` in `crates/timefly/assets/shaders/water.wesl` and `water.rs`. S. Owner decision: yes (art).
19. **Table lake levels in glacial eras:** at 21 ka the pass warns that the Great Lakes entries "fit no depression" under the Laurentide ice (`performance.md` Chrome notes, "A follow-up"; plan `:1252`, "table lake levels stay at the present level in recent eras"). `hydrology/pass.rs` (`placed_levels`, `unplaced_levels`, `table_surfaces`) should skip table entries where the basin is iced or the era differs. S. No owner decision.
20. **Sea-level curve** reads +8.96 m at 76 years and +7.72 m at 1 ka (`render-defects.md` §D side note), implausible at the present. Data in `tools/bake/timefly_bake/sealevel.py` and the surface timeline in `timefly_core`. S to investigate; affects every near-present shoreline (item 1). No owner decision.
21. **Relaxation continuity** (a "nearest interior minimum to the previous offset" rule, plan `:1276`): possible short zigzags on rippled plains, `worldgen/generate/rivers.rs` only. S. No owner decision.
22. **Phoenix hook corner** (the upstream segment's corridor does not cut deep enough to reroute): a subset of item 5.
23. **Owner-run items (not code):** the 28 unticked boxes of `docs/testing/rivers/manual-checks.md`; a Chrome WebGPU re-run after any of the above; the one journey run whose Andes p95 read 16.81 ms against 16.67 (`time-fly-design.md:311`, owner's call); Victoria and Iguazu falls (ruled non-goal, `manual-checks.md:333-345`).

## 3. Suggested order

**Wave A: independent and cheap (parallel, no re-bake)**
- Item 13 (web `sample` step): `hydro/job.rs` and the `pass.rs` Sample stage. S.
- Items 19, 21, 17 (probe), 20 (investigate): small pass or region fixes. S each.
- Items 6 and 5 diagnosis together with replays (both are the carve and blend in `worldgen/generate/rivers.rs` and `terrain/mod.rs`; 14 and 22 join them).
- Item 4 (lacier wakes): shader-only; run it beside the data work.

**Wave B: data bakes and hydrology (one re-pin of goldens and one reality-check re-run per branch)**
1. Items 7, 9, 10 together: `rivers_extra.json`, the rank cutoff and the bar. All touch `rivers_today.py`, `rivers_today.json` and `hydro_check.rs`. Get the owner's rulings first.
2. Items 1, 14, 16 with 20 first: the ocean and coast definition (`pass.rs` ocean flags, `water.rs`, `generate/mod.rs`).
3. Items 3, 11, 12, 19: lake map, `lakes.rs`, shore code in `water.rs`; needs the download ruling.
4. Item 2 (channel losses) last, after 1 and 3, so the gauges and outlets are re-judged once.

**Wave C: owner-eye items:** 8 (Sichuan sign-off), 18 (tint), the marsh call in 12, the manual checks and a final Chrome bench.

**Code that is shared (batch these)**
- `worldgen/generate/rivers.rs` and `terrain/mod.rs`: 5, 6, 14, 22.
- `rivers_today.py`, `rivers_today.json`, `hydro_check.rs`: 7, 9, 10.
- Ocean rules (`pass.rs`, `water.rs::ocean_near`, `generate/mod.rs:1211`): 1, 16, 20.
- Lake map, `lakes.rs`, `water.rs` shore: 3, 11, 12, 19.
- `hydro/job.rs`: 13 alone.
- Shaders `scatter.wesl` and `boulders.rs` mirror: 4; `water.wesl`: 18.

**Owner decisions needed up front:** (a) Indus bar relax vs add rivers (10); (b) rank-8 rivers vs hand-added Mahaweli and Beas (7); (c) the HydroLAKES or other download over 100 MB (3); (d) coast mask source and past-era scope (1); (e) whether Volga arms split discharge (9); (f) a bug shot of the narrow-river bank kinks (5).

**Caveats.** No builds, tests or renders were run; hypotheses are labelled; statuses come from the docs and `git log`. The Natural Earth findings (Mahaweli and Beas are rank 8; the Shyok is absent) were read from `data/raw/naturalearth/ne_10m_rivers_lake_centerlines.geojson`; the Arghandab's absence comes from `reality-check.md:1086`. Mahaweli and Beas are therefore not in `rivers_today.json`.
