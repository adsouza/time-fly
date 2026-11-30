# Milestone 4: Close-up ground and vegetation — Design

**Status:** approved by the owner (2026-11-27: the approaches, then "Your picks all sound good" for §8's answers).
**Parent spec:** `docs/superpowers/specs/2026-11-21-time-fly-design.md` (§5.1, §6.3, §7.2–7.3, §9, §11, §14). This design changes the parent spec's world tree (§3 below).
**Builds on:** M2 region worlds, M3 zoom-and-swap and the dragonfly, the rivers and lakes milestone (instanced scatter, `boulders.rs`, `scatter.wesl`).

## 1. Intent

Plants are the highest-impact improvement the game can get *(owner)*. The owner wants to see grass, trees of different types depending on the climate, shrubs, cacti, mushrooms and so on, wherever and whenever they belong. In rocky terrain, they want large boulders as 3D objects, not texture seen from above.

Today the ground is painted from ~293 m texels: from the fly's intended 1–20 m cruise height (parent §11.1) it is a smear. M4 makes low flight the reward: skim a river valley at grass height, weave between trunks, see what grew there in that era.

**Why it matters for the game:** the spec's anti-goal is "confidently wrong" big-picture facts (no grass in the Jurassic). Plants are the most visible carrier of era. A Carboniferous swamp of giant clubmosses and a Pleistocene steppe should look nothing alike from the fly's height.

## 2. Goals, non-goals, anti-goals

**Goals**
- G1. Below a few kilometres, the region **sharpens around the fly**: finer ground relief streams in within a few hundred metres, and plants and boulders fade in near it. No swap, no mist, no local-world borders: the fly can skim a whole 300 km region at grass height *(owner: approach B)*.
- G2. **Plants where and when they belong.** The mix follows the vegetation era (parent §6.3 table), the climate class, temperature and rain, and the ground: slope, altitude, snow and ice, nearness to water. Hillsides grade from forest to shrubs to bare rock; rivers get green banks in dry land.
- G3. **A small painterly set of plant kinds**, generated in code with a few variants each (§5.3), not botanically exact species.
- G4. **Boulders as 3D objects** in rocky terrain (scree, outcrops, boulder fields), not only in rapids.
- G5. **The camera closes in** when the fly is low, so the plants around it fill the view *(owner: "close in")*, and the dragonfly eases to its **true size** (§5.5, §8 A1). The dragonfly gets a better model and wing animation, since it now fills part of the frame.
- G6. Gentle painterly sway in grass, shrubs and tree crowns.
- G7. The fly never passes through trunks or boulders. Flown into one, it **bounces back off the surface**; a glancing touch slides along it. It keeps the player's heading (§8 A3, A6). It may brush through leaves and grass.
- G8. Runs on native (Metal, Vulkan) and Chrome WebGPU within the existing frame-time targets (parent §15). The web may show a **lighter tier** (shorter ranges, less grass), with its own visual check by the owner (§8 A4).
- G9. **Ice-age plants follow the ice-age climate.** Up to 120 ka, the climate grids drive both the plant mix and the painted colours, so ice-age Europe grows tundra and steppe, not today's forest (§5.6, §8 A2).
- G10. **Green river banks in dry land, painted too.** The region painting gains a riparian tint along rivers and lakes in dry biomes, visible from altitude, so the banks' 3D plants fade in without a colour shift (§5.2, §8 A5).

**Non-goals (later milestones)**
- The voxel close-up tier (cliffs, overhangs, arches, reefs) and underwater (parent §7.3, §7.6).
- Farmland, pasture and cleared forest (parent §6.3 "human land use"): with settlements in M5.
- Finer water: rivers and lakes keep their region-scale drawing. Plants only keep out of drawn water.
- Visible fauna (parent §18), seasons, wind gusts that bend whole forests, falling leaves.
- The avian3d physics engine: obstacle checks are a hand-rolled sweep (§5.5, §8 A3).
- 3D plants seen from altitude. The region keeps its painted look high up *(owner: "I'm not sure we can afford to pay that cost")*.

**Anti-goals**
- Out-of-era or out-of-place plants: grass before ~20 Ma, flowering plants before ~130 Ma, cacti outside the Americas (§5.2), trees on ice, plants standing in rivers.
- Popping: plants or ground detail that snap in, or a visible colour shift where 3D plants fade in over the painted ground.
- Floating or buried plants and rocks: what is planted must sit on what is drawn.
- A frame-rate cost when flying high. Plants cost only when the fly is low.

## 3. Change to the world tree (parent §5.1, §7.3, §11.2)

The parent spec's Local level (~4 km worlds with their own zoom-and-swap) is **replaced by the region's close-up detail** *(owner: approach B)*:

```
Globe
 └─ Region  ~300 km   CDLOD terrain; close-up ground, plants and boulders near the fly (M4)
     └─ Street  ~0.5 km   chosen sites only (entered by descending into one)
```

- There is no region ↔ local transition and no local ↔ local hop. Region ↔ region hops (M3) stay as they are.
- Street sites, settlements (M5), the voxel tier and underwater attach to the region's close-up detail instead of to a local world.
- The spec update is part of this milestone: §5.1, §7.3, §11.2 and §14 are rewritten to match, with the owner's decision cited.

## 4. Approaches considered

1. **Detail noise for the ground, CPU-placed plants** *(chosen by the owner)*. The terrain's finest CDLOD rings near the fly add sub-texel relief from the shared noise (WESL in the shader, its Rust twin for collision and planting, held together by golden tests). No fine height textures. Plants and boulders are placed on the CPU in tiles around the fly on the task pool, seeded from crust position, and drawn through the existing instanced scatter (`crate::scatter`), one batch per shape. *Trade-off:* placement competes with the web's 3 ms in-flight generation budget (bounded by tile size and instance caps); CPU and GPU ground must agree within rounding or plants float or sink.
2. **Streamed fine height tiles, CPU-placed plants.** Real 0.5 m height tiles generated around the fly and uploaded as textures. What is drawn is exactly what the CPU knows. *Rejected:* heavy generation and memory per tile while moving; the web's deep-era `sample` step is already over its budget, so it would hitch at speed.
3. **All-GPU placement.** A compute shader places plants each frame into instance buffers. Densest grass at no CPU cost. *Rejected for now:* a custom compute and indirect-draw pipeline in Bevy 0.20, a CPU twin needed anyway for collision, the hardest to test, and no multi-draw-indirect on WebGPU. It may come back later for grass alone (§9).

## 5. Design

### 5.1 Close-up ground (G1)

- **Finer CDLOD levels near the fly.** Today the finest LOD's patch is 4,687.5 m (`REGION_LEVELS` 10, `REGION_BASE_RANGE_PATCHES` 4.25 in `timefly_core::terrain::cdlod`); 19,921.875 m is that level's *range*, not its patch, so the finest drawn quads are about 146 m *(corrected in Task 14: the first draft gave the range as the patch size; plan ruling R3)*. M4 adds finer levels selected only near the camera, down to roughly **0.25–0.5 m** vertex spacing at the fly (parent §11.1) *(builder: the exact count, ranges and patch budget)*. The selection rule, the morph and the crack-free argument in `cdlod.rs` carry over unchanged. The added levels exist only while the camera is low: high flight selects exactly what it does today.
- **Detail relief.** Below the height texture's resolution the shader adds detail relief from the shared noise (`worldgen::noise`, WESL twin `noise.wesl`), in octaves that switch on with the LOD that can draw them. Its amplitude and character follow the ground *(builder tunes)*: gentle hummocks on grass and forest floor, ripples on sand, scree and blocky steps on rocky slopes, near-flat on snow and ice.
- **Never contradicting the data (parent §5.3).** Detail relief fades to zero within a margin of drawn water (sea, lake, river): it never makes a dry island in a channel, floods a bank, or moves a coastline. It never lifts ground through the snowline into a different surface.
- **Region-anchored, exact within the region.** The detail is a function of the region's own finest-cell lattice, evaluated in exact integer arithmetic as a cell index plus a local fraction, never of raw world coordinates: f32 cannot hold planet-scale positions at 0.3 m. Overlapping regions therefore draw different bumps at the same point; only one region is drawn at a time, and regions swap under the cloud, so this never shows. This departs from parent §5.2's crust-space lattice for detail relief only. Plants are anchored to the era frame and do agree across regions (§5.4). *(Corrected in the final review: the first draft made the relief crust-anchored and agreeing across regions; plan ruling R1.)*
- **One ground, two copies.** The CPU twin (`blended_height_m` plus detail) is what collision, the camera clearance, plant seating and boulder seating use. The test bar: the CPU and GPU ground agree to within float rounding at the finest LOD, as `boulders.rs::drawn_ground_m` already does for rocks (parent §15 noise golden tests extend to the detail octaves).
- **Close-up ground colour.** At grass height a 293 m surface texel is one flat colour. The terrain shader adds close-range variation that fades in with the finer LODs: litter and soil patches under forest, sand grain, pebble speckle on rock, painterly brush noise on all of it *(builder; art)*. Its average stays the texel's colour, so it does not shift the look from altitude.

### 5.2 What grows where and when (G2)

**Inputs, per point:** the vegetation era (`biome::vegetation_era`), the effective biome (`biome::effective_biome`), annual temperature and precipitation where the climate grids exist (≤ 120 ka; §8 Q1), slope, altitude above the snowline, ice and snow cover, distance to drawn water, and the crust position (plate ID) for the continent rules below.

**The kinds by era** *(proposed; the builder refines with references, as parent §6.3 allows)*:

| Vegetation era | Kinds |
|---|---|
| Barren (> 470 Ma) | none on land; microbial mats on wet shores; boulders |
| Early plants (470–385 Ma) | moss and liverwort mats, low stalked early plants near water; *Prototaxites* (tall fungal trunks, ~420–370 Ma) |
| First forests (385–300 Ma) | giant clubmosses (*Lepidodendron*), giant horsetails (*Calamites*), tree ferns, seed ferns, ferns; coal-swamp density on wet lowland |
| Conifer age (300–130 Ma) | conifers, cycads, ginkgos, tree ferns, ferns, horsetails; no flowers, no grass |
| Flowering plants (130–20 Ma) | broadleaf trees, palms (from ~80 Ma), conifers, ferns, shrubs, small mushrooms; no grassland |
| Modern (< 20 Ma) | broadleaf, conifer, palm, shrub, grass tufts, cacti (the Americas only), succulents and spurges (Africa and Asia), small mushrooms, ferns, moss |

- **Biome mix.** Each `(era, biome)` pair gets a mix table: which kinds, their relative shares, their density per hectare and their height range *(builder fills; owner reviews renders)*. Examples: boreal = conifer-dominated, moss floor; tundra = moss, low shrubs, no trees; hot desert = sparse shrubs, cacti or spurges by continent, boulders; tropical rainforest = dense broadleaf and palms, ferns below; alpine = grass and low shrubs below the snowline, then bare rock and boulders.
- **Ground rules.** Density falls with slope (no trees on cliffs), to zero on snow and ice and in drawn water; trees thin toward the treeline; riparian bands raise density and swap in water-loving kinds near rivers and lakes in dry biomes.
- **Continents.** Cacti are native to the Americas; Africa and Asia's look-alikes are spurges and other succulents. The continent comes from the crust position's plate (so a Pangaean desert in the Conifer age gets neither). *(Builder: the plate-to-continent table; Australia's eucalypt look is a stretch goal.)*
- **Agreement with the painted look.** Where 3D plants fade in, their aggregate colour (crowns, plus the floor between them) matches the painted surface colour of that texel, so the fade-in never changes the overall colour. The region palette (`biome::palette`) and the mix tables are tuned together.
- **Riparian tint (G10).** The region generator gains a water-distance term (distance to drawn river or lake water, in the surface byte or a spare channel) and `terrain.wesl` tints dry-biome ground toward the riparian green within it, fading with distance and with the biome's dryness. The same term drives the riparian plants, so paint and plants agree. Wet biomes get no tint. *(Builder: band width per river size; the owner reviews renders from altitude, since this changes the approved region look.)*

### 5.3 Plant kinds and their meshes (G3, G4, G6)

- **Generated in code**, like the boulders and the dragonfly: a few variants per kind (trunk lean, crown shape, branch count, size), flat or soft-shaded, low poly. Leaves and fronds are alpha-masked cards with painted soft silhouettes (parent §9). No downloaded assets are needed; CC0 assets are allowed if one kind looks wrong in code *(builder)*.
- **LOD per kind:** a full mesh near the fly, a simplified mesh further out, and a painted card (one or two crossed quads) at the far end of its range, with dithered fades between them (the `sample_mask` technique the foam collars use). Small kinds (grass, mushrooms, moss) have only near ranges.
- **Visible ranges** *(proposed; the builder sizes them against the bench)*: grass, moss and mushrooms tens of metres; shrubs, ferns and cacti ~150–300 m; trees ~1–2 km as meshes and cards; boulders as far as the terrain's finest ground draws them. Beyond its range a kind is the painted ground, which already carries its colour (§5.2).
- **Sway:** a vertex-shader bend that grows with height above the base, phased by the instance seed. Every period divides the 3,600 s `globals.time` wrap (as the foam collars' do).
- **Boulders** reuse `boulders.rs`'s jittered icospheres, at a finer subdivision near the fly. Rocky ground (`biome::rock_exposure`, slope) gets scree fields, outcrop clusters and scattered boulders by size class. The rapids' boulders stay as they are.
- **Shadows and grounding:** plants and boulders darken the ground under them (a cheap contact or canopy darkening in the terrain or scatter shader) so they sit on the ground. Real shadows from near trees in the first shadow cascade only if the bench allows *(builder)*.

### 5.4 Placement (G2, G7)

- **Tiles around the fly**, on the CPU task pool (native) or in time-boxed steps (web, inside the shared in-flight budget, `WEB_FLIGHT_GEN_BUDGET_MS` 3 ms). Tile sizes grow with each kind's range *(builder)*. Tiles fill nearest first, ahead of the fly's heading, and are cached and dropped by distance.
- **Deterministic and region-independent:** each tile's points are jittered on a lattice anchored to the era frame and seeded by the cell's hash (`global-lattice` pattern), so the same point grows the same plant in every region of that era that draws it *(the first draft said crust-anchored; plan ruling R2: on a snapshot change the same crust grows different plants, under the 1 s crossfade)*, and a plant never depends on load order or frame timing. Changing snapshot regrows the tiles for the new era under the existing 1 s crossfade.
- **Seated on the drawn ground** (§5.1's CPU twin), set slightly into it, never floating.
- **Budgets:** hard instance caps per kind and per frame of placement work, with the nearest tiles winning. A cap reached logs a warning (as the boulder cap does) rather than stalling.

### 5.5 Low flight, the camera and the dragonfly (G5, G7)

- **Height.** The fly's clearance drops from today's `CAMERA_CLEARANCE_M` 150 m to about **0.5 m** above the drawn surface (the fly's collision radius is ~0.1 m, parent §11.1). Cruise is 1–20 m.
- **Speed.** Speed still scales with height (`SPEED_PER_M_AGL` 0.8), but the floor (`MIN_SPEED_MPS` 60) drops to about **2 m/s**, so skimming grass is slow enough to look at *(builder tunes)*.
- **Obstacles: bounce, or slide when glancing (§8 A6).** Flown into a trunk or boulder faster than about 0.5 m/s, the fly bounces back along the surface's normal at about 40% of the speed it hit with. The bounce fades over about 0.3 s, then the controls take over again. A glancing touch, or a repeat contact within a short cooldown (about 0.4 s) while the player holds forward, slides along the obstacle instead. It never dodges on its own, and the player's heading survives (§8 A3). Every bounce sends a `FlyBumped` event (surface: wood or rock, the speed into it) for the sound milestone's bump sounds; M4 plays no sound. The check is a **hand-rolled swept sphere** (the fly's ~0.1 m collision radius) against the trunk capsules and boulder spheres of nearby instances, inside the existing pure `fly_step` substeps (`crate::fly_camera`), not avian3d *(owner, §8 A3; this changes parent §11.1, which named avian3d shape casts)*. Only instances within ~50 m are tested. Leaves, fronds and grass have no collider. The collider count stays bounded however dense the forest (parent §15).
- **True size low down (§8 A1).** Today the dragonfly has no world size: `fly_scale` (`timefly_core::flight::chase`) holds it at `FLY_SCREEN_FRACTION` 5% of the screen height, which would draw it 17 cm long 3 m back and 58 cm at 20 m up. Below about **30 m** above the ground it eases from that screen share to its **true size** (8 cm; parent §11.1's 5–10 cm), so plants read at their real scale beside it and its collision radius matches its body. Above that height it keeps the M3 screen share.
- **Chase camera.** Its distance scales with height above the ground (`CHASE_DISTANCE_PER_AGL` 0.5), and the floor `CHASE_MIN_DISTANCE_M` 60 m drops so that at grass height the camera is about **1 m** behind the true-size dragonfly, pulling back as it climbs *(builder tunes the curve; the owner reviews)*. The camera keeps its own clearance from the ground, trunks and boulders (the same swept test). Foliage between the camera and the fly dithers out instead of blocking the view. The near plane shrinks with the camera's distance to the fly (today `REGION_NEAR_M` 1 m, a few centimetres at grass height) *(builder: reverse-Z depth makes this cheap)*.
- **The dragonfly.** A better code-generated model: segmented abdomen, thorax, large compound eyes, legs, four veined wings. Its wing animation reads as a dragonfly (fore and hind pairs out of phase, a blur at speed). Its look stays in the M3 rim-lit style.

### 5.6 Ice-age climate for plants and paint (G9)

- **Today:** the region's biome comes from present-day Köppen wherever it exists (`worldgen::generate`'s `surface`: `coarse.koppen` then `biome_from_koppen`, else the zonal rule), even at 21 ka, with the ice drawn over it. The climate grids (Beyer, Krapp & Manica 2020: annual temperature BIO1 and precipitation BIO12, 1°, 35 grids up to 120 ka, already baked and shipped for the rivers milestone) are used only for runoff.
- **M4:** for game ages where the grids exist (after the present snapshot and up to 120 ka), the biome for **both** the painted surface and the plant mix comes from the era's climate. One function decides it, and the painting and the placement both call it.
- **Rule** *(builder designs; constraints below)*: classify the era's (temperature, precipitation) into the twelve `BiomeClass`es, keeping today's Köppen detail where the era's climate agrees with today's. One way: classify both today's and the era's grid cell by a Whittaker-style (temperature, precipitation) rule, and where the class changed, use the era's class; where it didn't, keep today's Köppen biome.
- **Constraints:** the present snapshot looks exactly as it does today (a regression test over the bench regions). At 21 ka, ice-free Europe between the ice sheets and the Alps reads tundra or steppe, and the Sahara at ~10 ka (the African Humid Period) reads greener than today, if the grids show it. The shoreline and ice still come from ICE-6G_C.
- **Fallback:** where the grids are missing (a failed web fetch already falls back silently to the zonal rule, `ClimateIndex::fail`), plants and paint use the same fallback, so they never disagree.
- Beyond 120 ka the deep zonal rule is unchanged.

## 6. Constraints

- Everything in the parent spec §3 and §15: Bevy 0.20.1, WESL, the WebGPU baseline (no mesh shaders, no 64-bit atomics, no `std::thread` in core loops), `.ktx2` textures, f32 rendering with f64 geography.
- **Precision.** The close-up detail needs sub-centimetre stability near the fly. f32 world coordinates inside a 300 km region keep about 1.5 cm at the field's edge; the detail noise must be evaluated from a lattice cell index plus a local fraction, never from raw world coordinates *(builder verifies; the apron beyond the field draws no close-up detail)*. The lattice is the region's own (§5.1, plan ruling R1).
- **Budgets.** Plants cost only when the fly is low. The high-flight frame time and memory stay where M3 and the rivers milestone left them (their benches are the gate). Low flight meets the same targets: 60 fps native at 1440p, 30+ fps (aiming at 60) in Chrome WebGPU.
- Draw calls: one instanced batch per (kind, variant, LOD) per material, as the scatter already does.

## 7. Verification

- **Placement tests (headless):** determinism (same inputs, same plants); overlapping regions grow identical plants at shared points; no plant in drawn water, on ice or snow, on slopes past its limit, or out of era (property tests over random points and eras); no cacti outside the Americas; no grass before 20 Ma.
- **Ground parity:** CPU and GPU close-up ground agree within float rounding at the finest LOD (a GPU readback test, like the region parity tests); the noise golden table covers the detail octaves.
- **Seating:** every planted base lies within a small tolerance of the drawn ground.
- **Flight:** the fly never ends a step inside a trunk or boulder collider, or below its clearance (extend the fly camera's clearance property test); the collider count stays under its cap in the densest forest.
- **Benches:** a new low-flight path for the region bench: skim at 2–20 m through boreal forest, rainforest, hot desert, alpine scree and a Carboniferous swamp, native and Chrome, with the existing frame-time and memory gates. The high-flight benches must not regress.
- **Climate biomes:** the present snapshot's surface bytes are unchanged over the bench regions; at 21 ka a central-European point reads tundra or steppe; plants and paint agree at every point, including under the fallback.
- **Owner's visual checks:** renders from the fly's height in each era and the main biomes; the fade-in from altitude (no colour shift, no pop); the dragonfly close up; the riparian ribbons from altitude; the web tier.

## 8. The owner's answers (2026-11-27, after the builder check)

The owner accepted every proposed answer ("Your picks all sound good"):

- **A1. Dragonfly size:** below about 30 m it eases to true size, the camera about 1 m behind at grass height and pulling back as it climbs (§5.5).
- **A2. Ice-age climate:** yes, the climate grids drive both plants and paint up to 120 ka, with a shared fallback (§5.6).
- **A3. Obstacles:** stop and slide, never an automatic dodge; a hand-rolled swept test instead of avian3d (§5.5). *(The stop became a bounce: A6.)*
- **A4. Web tier:** the web may show fewer or nearer plants, with its own visual check by the owner (G8).
- **A5. Riparian paint:** yes, a riparian tint in the region painting, visible from altitude (§5.2).
- **A7. A centred line during long cloud holds** (owner, 2026-11-28, decided in a side conversation and relayed to this one): when a hold inside the cloud (a dive, a snapshot change or a hop) lasts more than about 1–2 s, one line shows centred in the window, in the same style and fade as the existing "Descending..." caption, for example "Reconstructing the world as it was 21,000 years ago…", with the age formatted as the slider formats it. It never flashes on quick dives. No spinner or progress bar: the parent spec's "never a loading screen" rule still holds. The real waits are web region generation (up to ~8 s) and the continental pass (2–4 s), so the wording covers the whole reconstruction, not just the climate.
- **A6. Bounce off obstacles** (owner, 2026-11-28, during implementation): flown into a trunk or boulder, the fly bounces back instead of stopping; glancing touches still slide. A bump sound (a soft tock for wood, a click for rock) comes with the sound milestone, triggered by the `FlyBumped` event M4 sends; M4 adds no audio.

## 9. Left to the builder

- The added CDLOD levels, their ranges and the patch budget.
- Detail relief octaves, amplitudes and characters per surface.
- The mix tables per (era, biome), densities, height ranges, visible ranges and caps.
- Mesh generation per kind, LOD switch distances, sway parameters, the contact darkening.
- Tile sizes and the placement schedule within the web budget; the web tier's ranges and caps.
- The (temperature, precipitation) biome rule within §5.6's constraints; the riparian band widths.
- The plate-to-continent table.
- Whether near trees cast real shadows.
- Whether grass needs GPU placement later (approach 3, grass only), if tuft density reads too sparse at the CPU budget.
