# Volcanoes Milestone: Full Plan

> **Status:** task-by-task plan, written 2026-12-07 from the
> [scope and rulings](2026-12-03-volcanoes-and-landmarks.md) (Part 1). Owner request of
> 2026-12-07: "Can we flesh out the volcanoes in the M6 plan now?" The scope doc keeps the
> catalog tables and the rulings. This file says how the work runs, in what order, and how
> each step is checked. Where the two disagree, the owner rulings in the scope doc win and
> this file is corrected.

**Goal:** finish the volcano milestone the 51 sites started, then add the five composable
terrain features and the 48 new site groups (99 in all) so that famous volcanoes look right
from the air and change at the right stops.

**Order:** unchanged. M5 Tasks 1–21, then Volcanoes, M5 Task 22, underwater, the voxel tier,
Airports, M6, M7. Volcanoes can overlap M5's last tasks where files don't collide.

## Entry and baseline

On main as of 2026-12-07:

- **51 sites** in [`data/volcanoes/volcanoes.json`](../../../data/volcanoes/volcanoes.json),
  compiled into the binary and read by
  [`region/volcano.rs`](../../../crates/timefly_core/src/region/volcano.rs) (#179, #180).
- One profile per dated state, from nine forms (`cone`, `cinder`, `breach_north`, `caldera`,
  `plain`, `shield`, `dome`, `plateau`, `rift`), stamped in each vent's tangent plane and
  blended into the DEM over the outer 32% of its radius.
- Five sea-mask exceptions through the `coast` enum (`island`, `pair`, `isthmus`).
- Small summit craters (radius ≤ 450 m, no lake) drawn analytically in the shader and the
  CPU collision model, at most **three per region** (`MAX_CRATERS`; a fourth panics in
  `Crater::for_region`).
- Eruption captions at the first stop after each event, inside the site's footprint
  (`Subject::Eruption`).
- Checks: `cargo test -p timefly_core --lib volcano`, the ignored real-bake probes
  `volcano_flight_floors_on_real_tiles` and `volcano_catalog_on_real_tiles`, and
  `cargo test -p timefly --lib volcano_drop`. See [docs/testing/volcanoes.md](../../testing/volcanoes.md).

Still owed from the original scope (§1.2 and the testing doc's "Remaining milestone work"):
volcanic surface materials, vegetation thinning on young ground, dated activity, plumes,
lava-lake glow, the four visual flight checks on Metal and WebGPU, and the performance check.

The region grid's inner field is 300 km at 1,025 samples, so a texel is about **293 m**.
Anything narrower than about two texels (crater rows, small cones, Devils Tower, Shiprock's
dikes, Eldfell's crater) can't be drawn from the grid. It needs analytic features evaluated
at the finest level (0.29 m quads), in both the shader and the CPU ground model.

## Already answered (don't re-ask)

From the scope doc and project rulings:

- No new stops. Changes show at the existing stops: Present, 1991, 1929, 1776, 1526, 1026 and
  the cultural stops below 12 ka. Any change to the stop list needs the owner's explicit OK.
- The fly can enter craters and calderas down to the floor or lake, with no lid. There is
  no way inside a mountain until the voxel tier.
- Plumes and glow are drawn at region scale only, not on the globe.
- All 99 site groups and all three priority tiers are in scope (2026-12-07).
- Every height, date and outline that ships is cited in the data file, marked surveyed or
  schematic, with corrections logged.
- Post-1926 changes appear at 1991 or Present only.
- Overnight rules follow M5's O17: push as adsouza from the Mac, merge when CI is green, no
  PR reviews, owner playtests at the end, and an unruled question takes the most reversible
  option and is logged in `docs/testing/volcanoes/rulings-for-review.md`.

## Owner decisions (2026-12-07)

Four choices change what the player sees, so they are the owner's. Each has a recommended
default. Until the owner answers, the builder works to the default, which can be reversed.

| ID | Question | Default | Ruling |
|---|---|---|---|
| V1 | Eruption captions, given the 2026-12-04 ruling that events never caption | Caption an eruption only when it visibly changed the land at that stop | *(pending)* |
| V2 | How often volcanoes show plumes and glow | Persistent activity in the decade around each stop | *(pending)* |
| V3 | Outlines with no openly licensed map | Schematic shapes from published sizes, marked schematic and listed for the playtest | *(pending)* |
| V4 | Moving eruptions | Steady plumes and glowing lava lakes only, nothing animated beyond drift | *(pending)* |

**V1 detail.** The 2026-12-04 caption ruling dropped events and inventions from captions.
Eruption captions came later (#179) and still show. The default keeps the captions tied to
something the player can see: Krakatau 1883 keeps its line because the island is gone at
1929, and Fuji's 1707 ash fall loses its line because the cone didn't change. The other
options are keeping every eruption caption, or dropping them all.

**V2 detail.** A plume or glow shows at a stop when the activity record covers the decade
centred on that stop (five years either side; at Present, the last ten years). That gives
Stromboli, Etna, Kīlauea, Sakurajima, Yasur, Erta Ale, Nyiragongo, Erebus and a few others
at most recent stops. Stricter: only when an eruption was in progress on the stop date (few
plumes). Looser: anything that erupted in the last 50 years (many plumes).

**V3 detail.** Most outlines come from open data (USGS, the Icelandic Institute of Natural
History, GSI Japan, RGI glaciers, Copernicus EMS). Where none exists, the default builds a
shape from published dimensions and descriptions and flags it. The alternatives are
tracing published paper figures (closer, but the figures are copyrighted) or leaving the
feature out until open data exists.

**V4 detail.** Stops are fixed moments, so the default draws a steady plume that drifts with
the region's wind and lava lakes that glow and slowly churn. The option is small looping
bursts at the handful of volcanoes that erupt every few minutes (Stromboli, Yasur,
Sakurajima, Fuego), which adds a particle system and a timing test.

## Builder's calls

Recorded here so the work doesn't stop on them. Each is reversible.

- **B1. Sequence.** Finish the original milestone first (Phase A), then build each new
  terrain feature with the P1 sites that need it (Phase B), then P2 (Phase C) and P3
  (Phase D). Bandai moves forward from P2 to be the first sector collapse, since no P1 site
  has one.
- **B2. One catalog.** Keep one JSON file. Schema v2 adds a string `id` per site, makes `gvp`
  optional, adds a `features` list, and keys events by site. The 51 entries migrate
  mechanically, and a golden test holds their heights unchanged.
- **B3. Outlines** live in `data/volcanoes/outlines/<site>.geojson`, in WGS84, simplified to
  20 m, each feature with `source`, `licence`, `kind` (surveyed or schematic) and its dates.
- **B4. Analytic features** replace the three crater slots: a per-region list, binned by
  terrain patch, evaluated identically in WGSL and Rust. Cap 256 per region.
- **B5. Pre-event relief.** Today's 60″ DEM already holds the blurred part of any landform
  bigger than about 2 km, and none of anything smaller. A feature therefore adds only what
  the DEM is missing in its modern state, and removes only what the DEM holds in its earlier
  state (D3).
- **B6. Surface age** drives colour and plants. Fresh lava (under 50 years) is black and bare.
  Young lava (50–500 years) is dark, with lichen and sparse plants. Older ground follows
  normal ecology. Recovery runs twice as fast in the wet tropics as in cold or dry climates.
- **B7. Dated ice** for the volcanoes whose shrinking ice is part of their story and well
  recorded: Kilimanjaro, Mount Kenya, Nevado del Ruiz. RGI 7.0 gives Present; published
  outlines give the past stops. Other peaks keep the climate snow rules.
- **B8. Kelimutu's** lake colours come from a dated table. Ijen's blue flame is night-only and
  falls under V4.
- **B9. Settlements, fields and farm animals** skip ground younger than 30 years, and
  surfaces whose feature says `buried` (Plymouth after 1997, Armero after 1985).
- **B10. Reservoirs** inside volcano footprints (Lake Arenal from 1979) are M6's GRanD work.
  The volcano milestone neither draws them nor blocks them.
- **B11. Underwater.** Coast features author the seabed inside their footprint (Krakatau,
  Santorini, Hunga, Deception, Rabaul), so the underwater milestone inherits a consistent
  bed instead of reworking it.
- **B12. Reconstruction depth.** No new reconstructions older than 26 ka (the ICE-6G window),
  except where a site's own dated change falls inside a recent stop's range.

## Design

### D1. Catalog schema v2

```jsonc
{
  "id": "laki",                     // unique, lowercase, stable; captions key on it
  "name": "Laki",
  "gvp": 373010,                    // optional; shared numbers allowed (Eldfell, Surtsey)
  "lat": 64.064, "lon": -18.226,
  "radius_m": 30000, "base_m": 600,
  "states": [ /* as today; may be empty if the site is features only */ ],
  "features": [
    { "kind": "vent_chain", "from_years_ago": 243, "outline": "laki#fissures", ... }
  ],
  "events": [{ "id": "laki-1783", "years_ago": 243, "text": "...", "changes_land": true }],
  "activity": [{ "kind": "plume", "from": 1990, "to": 2026, "source": "..." }],
  "surface": [{ "class": "lava", "outline": "laki#flows", "years_ago": 243 }],
  "sources": ["https://..."]
}
```

- `features` apply in list order, after the site's state profile, each in the site's
  tangent plane. A feature has `from_years_ago` and optional `until_years_ago`.
- Feature kinds: `caldera` (offset, oriented basin with its own rim, floor and water level),
  `cone`, `dome`, `crater`, `vent_chain`, `flow` (outline plus thickness), `deposit` (ash,
  avalanche or lahar, outline plus thickness), `collapse` (oriented scar), `shore` (a dated
  coastline outline), `column` (steep-sided plug, for Devils Tower), `dike` (line plus width
  and height, for Shiprock) and `ice` (dated outline).
- `changes_land` on an event drives V1's default.
- `activity` intervals drive V2: `plume`, `lava_lake`, `fumarole`.
- Validation (core test): unique `id`s, unique event ids, ascending dates, every outline
  reference resolves, every outline has a licence, `shore` only on sites with `coast`, and
  every source an `https://` URL.

### D2. Analytic features in the shader and on the CPU

Today's `Crater` (two `vec4`s, three per region in `TerrainParams`) becomes a storage buffer
of `Feature` records (kind, centre, axes, heights, dates resolved to the region's age), with
a per-patch index so a vertex reads only the features near it. The Rust mirror evaluates the
same functions for collision, plant placement and water. Rules:

- The same height function in both, checked by a mirror test over random points per kind,
  within 1 mm. The current `Crater::height` mirror is the model.
- No vent is ever dropped. Over the cap, the region build fails in tests, not at runtime;
  dense chains fold their smallest vents into the grid stamp.
- Features older than the region's age resolve on the CPU, so the shader sees only the
  current shape.

### D3. Pre-event relief without double counting

For a feature with modern relief `f(x)`, let `L(f)` be `f` low-passed at the DEM's own
spacing (60″, a Gaussian of about 1.85 km). Then:

- Modern state: `ground = DEM + (f − L(f))`. The DEM already holds `L(f)`.
- Before the feature formed: `ground = DEM − L(f)`.

So Eldfell (about 1 km wide) adds almost all its relief today and removes almost nothing
before 1973. Rangitoto (5.5 km) removes its blurred bulk before about 1450 and sharpens its
cone today. `L(f)` is computed once per feature at load time on a small local raster.
A sector collapse uses the same rule with negative relief (the scar), so the earlier state
refills what the DEM lost.

### D4. Lakes and the sea

- A caldera's lake fills only ground below its level that connects to the feature's lake
  seed (a flood fill on the region grid, then feature-level within the finest patches).
  Emergent cones stay dry.
- A `shore` feature replaces the sea mask inside its outline at its dates, and nowhere else.
  It records the earlier and later shore, so restoring a stop restores both land and
  seabed. Channels (Deception's Neptune's Bellows) are part of the outline. The coastline
  test (M2 design §5.3) lists every authorized outline and fails on any other change.

### D5. Surface classes and activity

- The region grid gains a surface byte per texel: class (lava, ash, avalanche, lahar,
  carbonatite, sulfur, ice, none) and an age bucket. The existing `bare` flag becomes a
  derived value.
- Terrain shading reads the class for colour and roughness and generated textures (O16).
- Plants read the age through B6's recovery curve.
- Plumes: a column of camera-facing noise puffs from the vent, bent by the region wind
  (`region/wind.rs`), coloured steam-white or ash-grey per record, fading with distance,
  drawn only inside the region. Their budget: one draw call per plume and at most eight
  plumes per region.
- Lava lakes: emissive crater floor material with slow noise flow, plus one point light at
  dusk and night.

## Global constraints

- Deterministic: the same site, age and point give the same height in every region, bit for
  bit (spec §15).
- One dated surface feeds rendering, water, plants, settlements and flight collision.
- Outside a site's radius nothing changes. Inside, nothing changes outside its features'
  footprints plus the blend band.
- The sea mask changes only inside authorized `shore` outlines.
- No runtime network access. Everything is compiled in or baked.
- Region prep time at the densest volcanic region (Auvergne, Kamchatka's Klyuchevskaya group,
  central Java) grows by at most 5% over the 2026-12-07 baseline. Frame time stays inside the
  region and low-flight bench gates.
- Captions follow the 2026-12-04 rules plus V1.

## Phases and checkpoints

| Phase | Tasks | Checkpoint |
|---|---|---|
| A. Finish the original milestone | 0–5 | The four flights and Fuji, Etna and Kīlauea pass visual checks on Metal and WebGPU, with plumes and materials |
| B. Five features with the P1 sites | 6–12 | All 11 P1 sites and Bandai pass their stop pairs; the 51 originals unchanged |
| C. P2 sites | 13–16 | All 18 P2 groups pass their stop pairs |
| D. P3 sites | 17–20 | All 19 P3 groups pass; 99 groups in the catalog |
| E. Verification and close-out | 21 | Benches, captures and the owner's playtest list |

## Tasks

Each task follows the repo's habit: failing tests first, implementation, passing tests,
one commit per task, a PR per task or tight group. Data tasks cite every number. Renders
for checkpoints are made on the Mac Mini (GPU), not in the cloud.

### Phase 0: Groundwork

### Task 0: Write the rulings into the spec and the scope doc

- Spec §7.7: 99 site groups, the five features, surface age, the activity rule (V2), the
  caption rule (V1).
- Scope doc: link this plan; mark V1–V4 when the owner rules.
- Create `docs/testing/volcanoes/rulings-for-review.md` for overnight rulings.

### Phase A: Finish the original milestone

### Task 1: Catalog schema v2

**Files:** `data/volcanoes/volcanoes.json`, `crates/timefly_core/src/region/volcano.rs`,
`crates/timefly_core/src/culture/captions.rs` (eruption subject keyed by site id).

- [ ] Write the failing tests: `catalog_v2_validates` (D1's rules),
  `shared_gvp_numbers_keep_both_sites_captions` (Eldfell and Surtsey stand-in entries in a
  test catalog), `the_51_sites_are_unchanged`: a golden hash of heights, sea flags and lakes
  on a 41 × 41 probe grid round each site at every state boundary and every stop younger
  than 26 ka, recorded before the change.
- [ ] Migrate the 51 entries (`id` from the name, `gvp` kept, events given ids and
  `changes_land`).
- [ ] Captions key on `(site id, event id)`. Apply V1's default.
- [ ] Commit `feat(volcano): catalog v2 with site ids and features`.

### Task 2: Analytic feature buffer

**Files:** `region/volcano.rs`, `region/grid.rs`, `terrain/drawn_ground.rs`,
`crates/timefly/assets/shaders/terrain_cdlod.wesl`, `crates/timefly/src/terrain/material.rs`.

- [ ] Tests: `feature_mirror_matches_shader_math` per kind (1 mm); `no_vent_is_dropped` on a
  synthetic 200-vent chain across four regions; `three_crater_regions_still_match` (Fuji,
  St. Helens, Parícutin unchanged within 1 mm); `features_over_cap_fail_the_build_test`.
- [ ] Replace `MAX_CRATERS` and the uniform with the storage buffer and patch index (D2).
- [ ] Check WebGPU limits (storage buffers in the vertex stage) on the Mac.
- [ ] Commit `feat(terrain): analytic volcanic features in a per-region buffer`.

### Task 3: Surface classes, age and plants

**Files:** `region/grid.rs`, `worldgen/generate/mod.rs`, `terrain/material.rs`,
`terrain_cdlod.wesl`, vegetation and settlement placement.

- [ ] Tests: `fresh_lava_has_no_plants` (Parícutin's cone at Present),
  `recovery_is_faster_in_the_wet_tropics`, `settlements_skip_fresh_lava` (B9),
  `ice_follows_its_dated_outline` (B7, with Kilimanjaro's Present outline from RGI 7.0
  and one past outline).
- [ ] Add the surface byte (D5), shading per class with generated textures, B6's recovery
  curve, and B9's placement rule.
- [ ] Cone flanks keep their radial gullies; shields get smoother, lobed relief.
- [ ] Commit `feat(volcano): volcanic ground, surface age and dated ice`.

### Task 4: Dated activity, plumes and lava lakes

**Files:** `data/volcanoes/volcanoes.json` (`activity`), a new `crates/timefly/src/volcano.rs`
(plume and glow systems), `terrain_cdlod.wesl` (emissive floor).

- [ ] Tests: `activity_follows_the_decade_rule` (V2) on Stromboli, Kīlauea (Halemaʻumaʻu's
  lake drained in 1924, so none at 1929 *(to cite)*), Nyiragongo,
  Ambrym (lakes until 2018); `plumes_only_inside_the_region`; `at_most_eight_plumes`.
- [ ] Fill `activity` for the 51 sites from GVP eruption records and cited lava-lake
  histories.
- [ ] Draw plumes and glow (D5). V4 decides whether bursts are added.
- [ ] Commit `feat(volcano): plumes and lava lakes at the stops where they were active`.

### Task 5: Checkpoint A

- [ ] Fly the four routes of [volcanoes.md](../../testing/volcanoes.md) on Metal and WebGPU
  and capture Fuji, Etna and Kīlauea at Present and 1929, by day and night.
- [ ] Time region prep at Etna, Fuji and central Java against the 5% gate.
- [ ] Update the testing doc; close the "Remaining milestone work" list.

### Phase B: Five features with the P1 sites

### Task 6: Pre-event relief (D3)

- [ ] Tests: `small_feature_leaves_no_pit_before_it_formed` (a 1 km cone),
  `large_feature_does_not_double_today` (a 5.5 km cone on a DEM that already holds its
  blurred bulk), `low_pass_matches_a_reference_gaussian`.
- [ ] Implement `L(f)` per feature at load time and apply it to `cone`, `dome`, `flow`,
  `deposit` and `collapse`.
- [ ] Commit `feat(volcano): earlier states remove only what the DEM holds`.

### Task 7: Nested calderas and connected lakes

**Sites:** Batur, Rinjani, Ngorongoro, Paektu, Aso, Lake Atitlán.

- [ ] Tests: `batur_has_two_rims_a_lake_and_a_dry_cone`, `lake_water_stays_connected`,
  `rinjani_before_1257_is_a_peak` and `paektu_before_946`.
- [ ] Build `caldera` features (D1, D4).
- [ ] Data, each cited:
  - Rinjani: Samalas's 1257 eruption formed the Segara Anak caldera *(to cite; Lavigne et
    al. 2013)*. 1026 shows the pre-collapse Samalas peak, 1526 the caldera and lake.
    Barujari's cone grows from 1944.
  - Paektu: the 946 eruption *(to cite; how much of the caldera it made is contested)*.
  - Batur: the outer and inner rims, the lake on the south-east, and dated flows from 1926
    on.
  - Ngorongoro, Aso, Atitlán: no change in the stop range; shape and lake only. Aso's
    Nakadake gets activity.
- [ ] Commit per site group.

### Task 8: Vent chains

**Site:** Laki (Chaîne des Puys and Tolbachik reuse it later).

- [ ] Tests: `laki_absent_in_1776_present_in_1929`, `chain_across_a_tile_boundary_agrees`,
  `crater_rows_keep_their_gaps`.
- [ ] Build `vent_chain`: each vent sized from the outline, the large ones as grid stamps,
  the small ones as analytic craters (D2).
- [ ] Laki fissures and the Skaftáreldahraun flows from the Icelandic Institute of Natural
  History's open geological data *(builder confirms the licence)*.

### Task 9: Dated lava flows and deposits

**Sites:** Piton de la Fournaise, Novarupta and Katmai.

- [ ] Tests: `younger_flows_layer_over_older`, `flow_edges_collide`,
  `novarupta_and_katmai_change_at_separate_places`.
- [ ] Build `flow` and `deposit` (outline, thickness, surface class and age).
- [ ] Piton de la Fournaise: dated flows to the coast, and the 2007 Dolomieu collapse
  (about 340 m deep) between 1991 and Present *(to cite)*.
- [ ] Novarupta: the 1912 vent dome and the Valley of Ten Thousand Smokes ignimbrite.
  Katmai: the summit collapse 10 km east and its lake, filling over the following decades
  *(lake level at 1929 to cite)*.

### Task 10: Sector collapses

**Sites:** Bandai (moved up from P2), and St. Helens regenerated through the new feature.

- [ ] Tests: `st_helens_matches_the_old_breach` (within 1 m),
  `bandai_loses_its_north_flank_and_gains_lakes` (1776 against 1929),
  `a_collapse_facing_east_differs_from_west`.
- [ ] Generalize `breach_north` to `collapse` (bearing, width, runout, floor, avalanche
  deposit, blocked drainage). Keep `breach_north` as an alias until Task 21.
- [ ] Bandai: the 1888 collapse and the lakes it dammed (Hibara, Onogawa, Akimoto)
  *(to cite)*.

### Task 11: Volcanic coastlines

**Sites:** Deception Island, and the five existing coastal sites through `shore`.

- [ ] Tests: `deception_is_open_to_the_sea_through_its_entrance`, `only_authorized_shores_change`,
  `restoring_a_stop_restores_land_and_seabed`, the five existing coast tests unchanged.
- [ ] Build `shore` (D4) and the seabed inside it (B11).
- [ ] Deception: the flooded caldera and Neptune's Bellows; 1967–70 eruption changes in
  Telefon Bay between 1929 and 1991 *(to cite)*.

### Task 12: Yasur and checkpoint B

- [ ] Yasur: low cone, summit vents, activity at every recent stop.
- [ ] Probe both Batur rims, the lake and the dry cone. Fly through Deception's entrance.
  Run the 51-site golden test, the real-bake probes and the benches.
- [ ] Mac renders of Rinjani at 1026 and 1526, Laki at 1776 and 1929, Bandai at 1776 and 1929.

### Phase C: P2 sites

### Task 13: Islands born and joined

**Sites:** Eldfell, Capelinhos, Nishinoshima, Rabaul.

- Eldfell: Heimaey before 1973; the cone, lava field and narrowed harbour mouth at 1991.
- Capelinhos: 1957–58 growth joining Faial; erosion between 1991 and Present.
- Nishinoshima: the old islet at 1929, the 1973–74 growth at 1991, the post-2013 island at
  Present (GSI Japan outlines, attribution and "edited" note under its licence).
- Rabaul: the flooded harbour, Vulcan's island from 1878 joined to land in 1937, the 1994
  deposits *(to cite)*.

### Task 14: Domes and collapses

**Sites:** Unzen, Bezymianny, Santa María and Santiaguito, Anak Ranakah.

- Unzen: the 1792 Mayuyama collapse (1776 intact, 1929 scarred), the 1990–95 Heisei-shinzan
  dome (partial at 1991, whole at Present).
- Bezymianny: the 1956 breach and the regrowing dome.
- Santa María: the 1902 flank crater; Santiaguito's domes from 1922.
- Anak Ranakah: the dome from 1987.

### Task 15: Flow fields and lava lakes

**Sites:** Tolbachik, Arenal, Fuego and Acatenango, Masaya, Ambrym.

- Tolbachik: the 1975–76 and 2012–13 fissures and flows, kept separate.
- Arenal: the forested cone at 1929, flows from 1968 at 1991, cooled flows at Present.
- Fuego and Acatenango: two summits with separate activity.
- Masaya and Ambrym: multiple craters and dated lava lakes.

### Task 16: Ice, lahars and steep relief; checkpoint C

**Sites:** Nevado del Ruiz, Mount Kenya, Mount Baker, Longonot.

- Ruiz: summit ice and the 1985 lahar paths to Armero (B9 buries the town after 1985).
- Mount Kenya: the eroded spires and dated ice (B7).
- Mount Baker: summit ice and Sherman Crater offset from the summit.
- Longonot: forested crater and steep rim.
- Checkpoint: the expansion stop pairs for P2 (scope §1.8), benches, Mac renders.

### Phase D: P3 sites

### Task 17: Plugs, necks and old volcanoes

**Sites:** Devils Tower, Shiprock, Arthur's Seat, Puy de Dôme and the Chaîne des Puys.

- `column` for Devils Tower (near-vertical sides, columnar texture), `dike` for Shiprock's
  radiating walls, crags for Arthur's Seat, a `vent_chain` of cones and craters for the
  Puys. No dated change in the stop range.

### Task 18: Lakes and calderas

**Sites:** Sete Cidades, Kelimutu, Ijen, Quilotoa, Suswa, Ngauruhoe and Tongariro.

- Quilotoa: the caldera from the eruption of about 1280 CE *(to cite)*, so 1026 shows the
  earlier cone and 1526 the lake.
- Kelimutu: three lakes with dated colours (B8).
- Ijen: the acid lake's colour and the enclosing rim.
- Sete Cidades: twin lakes. Suswa: nested depressions and the ridge between.
- Ngauruhoe's cone and the 2012 Te Maari craters on Tongariro.

### Task 19: Islands and Pacific cones

**Sites:** Rangitoto, Whakaari / White Island, Maug Islands, Cleveland, Sarychev Peak, Pico,
Fogo.

- Rangitoto: Auckland Harbour without the island at 1026 and with it at 1526 (eruption
  about 1400–1500 CE *(to cite)*), a test of D3 at 5.5 km.
- Fogo: the collapse amphitheatre, Pico do Fogo, and the 2014–15 flows that buried
  Portela and Bangaeira (B9).
- Pico: the summit cone and the 1718 and 1720 flows *(to cite)*.
- Whakaari, Maug, Cleveland and Sarychev: shape, coast and activity.

### Task 20: Remaining groups; checkpoint D

**Sites:** Nyamuragira, Redoubt.

- Nyamuragira's shield and dated flows, kept apart from Nyiragongo. Redoubt's ice and
  breached crater.
- Checkpoint: 99 groups in the catalog, validation green, Mac renders of each new P3 site.

### Phase E: Verification and close-out

### Task 21: Verification, documents and the owner's playtest

- [ ] Run every stop pair below with terrain probes and flight captures.
- [ ] Region overlaps agree bit for bit at ten sites, including a vent chain across a tile
  boundary.
- [ ] Benches: region, low-flight and journey gates; the 5% region-prep gate at Auvergne,
  Kamchatka and central Java.
- [ ] Drop the `breach_north` alias. Update `data/volcanoes/README.md`,
  `docs/testing/volcanoes.md` and the spec.
- [ ] Write the playtest list: the schematic outlines (V3), the overnight rulings, and a
  launch line per site.

## Stop pairs to check

| Stops | Expected change |
|---|---|
| 26 CE → 1026 | Paektu after the 946 eruption |
| 1026 → 1526 | Samalas collapses to Rinjani's Segara Anak; Quilotoa's caldera and lake; Rangitoto appears |
| 1776 → 1929 | Laki's crater rows and flows; Bandai's missing north flank and new lakes; Novarupta and Katmai change at separate places; Unzen's 1792 scar; Santa María's 1902 crater |
| 1929 → 1991 | Eldfell; Capelinhos joined to Faial; Bezymianny's breach and dome; Nishinoshima's first growth; Arenal's flows; Tolbachik's first field; Vulcan joined at Rabaul; Anak Ranakah's dome; Ruiz's lahar paths |
| 1991 → Present | Nishinoshima's large island; Tolbachik's second field beside the first; Piton de la Fournaise's 2007 collapse; Unzen's finished dome; Fogo's 2014–15 flows; Ambrym's lakes gone; Kīlauea's 2018 collapse |

All dates in this table are research targets to verify before they ship.

## Review focus

- Does D3 remove exactly what the DEM holds? Check the largest and smallest features.
- Do the shader and the CPU agree for every feature kind, including at patch edges?
- Does any sea mask change outside an authorized outline?
- Are surveyed and schematic outlines labelled, with licences?
- Do captions follow V1 and the 2026-12-04 rules?
