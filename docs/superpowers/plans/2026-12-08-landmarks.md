# M6 Landmarks: Full Plan

> **Status:** task-by-task plan, written 2026-12-08 from the
> [scope and rulings](2026-12-03-volcanoes-and-landmarks.md) (Part 2, catalog §2.3) and spec
> §12.3. Owner request of 2026-12-08: "Let's get started on the 127 landmarks." The scope doc
> keeps the catalog, the ranks and the rulings. This file says how the work runs, in what
> order, and how each step is checked. Where the two disagree, the owner rulings in the scope
> doc win and this file is corrected.

**Goal:** stand all 134 ranked landmarks in the region's close-up detail at the stops where
they stood, in the stage they were in, on ground graded or cut for them, with their water
(reservoirs, canals, moats, reclaimed land), collision, captions and a far tier visible from
region heights.

**Order:** landmarks start now, in rank order, after the shared tooling. The first chosen street
site (scope doc, "From airports to M6") is a separate track and is not blocked by this plan.
A landmark that a later chosen site contains keeps its ID and dated stages, and the site's
layout places it (scope doc Part 2). Canals for the period (§2.5) follow the 134 as Phase F,
reusing the canal tooling built for ranks 4, 10 and 25. Trains (owner, 2026-12-07) come after
this plan.

## Entry and baseline

On main as of 2026-12-08 (`1365304`):

- **No landmark code or data.** `data/landmarks/` does not exist.
- **Airports** (#205, #248): `timefly_core::aviation` reads `data/aviation/fields.json`,
  places dated strips in the region frame, grades them into the region grid after the post
  pass (`aviation::grade`, called from `region/generate.rs`), and exposes `Strip::reserve`,
  which railways and settlement tiles check. Plants keep off strips only because the grade
  zeroes the grid's tree-cover byte. Grading carries per-airport special cases (EGLL's 800 m
  clearance, Kai Tak's harbour embankment). Buildings are cuboids in `airports.rs`.
- **Settlements** (M5): pure placement in `timefly_core::settlement`, a reservation
  (`SettlementField::reserved`, `cleared`, `urban`, `in_crown_reach`) that plants, boulders and
  crops read, clearings in the terrain paint (patch buffer section after
  `MAX_TERRAIN_PATCHES`, `terrain/clearings.rs`), generated kit meshes and textures
  (`settlement/meshes.rs`, `textures.rs`, no image files, O16), two draw tiers (full to 600 m,
  instanced blocks to 12 km) and box colliders.
- **Geometry helpers** (`geometry.rs`): `Builder` with cuboid, prism, revolve, smooth and graded
  meshes (models review series, #221–#231).
- **Terrain:** the inner field is 300 km at 1,025 samples, a texel of about **293 m**. Close-up
  ground is the grid plus procedural detail relief (`terrain::drawn_ground`, CPU twin of the
  vertex stage, 0.29 m quads). Sub-texel shapes exist only as volcano craters: at most three per
  region in a `TerrainParams` uniform (`region::volcano::Crater`, `crater_height` in
  `terrain_cdlod.wesl`). Volcano plan Task 2 (an analytic feature buffer) is not built.
- **Water:** today's reservoirs come from Natural Earth (`reservoir_map.bin`, dam years) and
  are kept out of eras before their dam. GRanD is not imported.
- **Railways** stream ODbL tiles from a separate asset (`crates/timefly/assets/railways`).
- **Voxel rock** (rock on top only) is being built in its own thread; its features must keep
  off landmark footprints once both exist.
- **Stops:** `StopCatalog::shipped()` holds the standard snapshots (0, 97, 500, 1,000, 2,000,
  5,000 years ago and older), 1991 and 1776, and the cultural grid from 1 ka to 12 ka. So a
  landmark is checked at Present, 1991, 1929, 1776, 1526, 1026, 26 CE and every cultural stop
  inside its life.

## Already answered (don't re-ask)

From the scope doc, spec and project rulings:

- All 134 entries and all three tiers are in scope, built in the 2026-12-07 rank order
  (Codex PR #213, with the owner's moves of 2026-12-08 and four additions on 2026-12-09), with scene groups built together (Aswan with Abu Simbel).
- Recent stops are 1526, 1776, 1857, 1929, 1991 and Present (1857 added 2026-12-13). No new stops without the owner's
  explicit OK. Stages between stops keep their dates. A structure shows under construction
  only where the record supports that stage. Calendar years for construction and destruction.
- Sculpted figures use CC0 or CC BY scans, simplified offline and credited, where one
  exists; otherwise a figure generated in code stands in. No-derivatives scans are never used.
- Every GRanD reservoir over about 100 km² appears from its filling date. Listed dams are
  modelled; the others get simple walls. Lake Volta and Kariba hold water by 1991; Three Gorges
  first impounds at Present.
- The Battery Park City landfill is part of the WTC entry (rank 23).
- Venice is a chosen-site candidate (PR 240); its canals come with the site, not this plan.
- Canals: navigation table, irrigation from HYDE irrigated land, city canals by chosen sites
  (§2.5). Grand Canal stages 486 BCE, 605–610 CE, 1293.
- OpenStreetMap geometry ships as a separate ODbL asset, credited, as the railways and
  estuaries already do (data/README.md). This covers the Great Wall path and other traced
  outlines.
- Building materials use textures generated in code, no image files (O16).
- Overnight rules: build and test in the cloud, push from the Mac Mini checkout as adsouza,
  auto-merge on green, no PR reviews, owner playtests at the end. Visual changes are rendered
  on the Mac before merging. An unruled question takes the most reversible option and is
  logged in `docs/testing/landmarks/rulings-for-review.md`.

## Owner decisions (2026-12-08)

Three choices change what the player sees, so they were put to the owner in one batch. The
owner answered all three on 2026-12-08.

| ID | Question | Recommended | Ruling |
|---|---|---|---|
| L1 | Close-up detail | Tiered by rank: ranks 1–44 detailed close up (columns, windows, carved figures, worn stone); ranks 45–134 true-size, recognisable shapes, plainer close up | Recommended option (2026-12-08); widened by the owner the same day: ranks 45–83 (through the Arc de Triomphe) and 96–103 (through Notre-Dame) are detailed too (ranks as renumbered 2026-12-09) |
| L2 | Can the fly go inside? | Open-air spaces only: arenas, courtyards, arches, under bridges, through lattices. Roofed buildings are solid | **Add a few great interiors** (2026-12-08): open-air spaces as recommended, plus the insides of a few domed buildings such as the Pantheon, Hagia Sophia and St. Peter's, entered through doors, built after all 134 stand (Phase G) |
| L3 | Caption wording | Name and the stage shown, for example "Great Pyramid of Khufu · built around 2560 BCE", "Parthenon · in ruins since 1687" | Recommended option (2026-12-08) |

**L1 detail.** Every landmark is true size, cited, in the right stage, with collision and a far
tier. The tiers differ only in close-up parts: a detailed landmark (ranks 1–44, 45–83 and
96–103) gets its secondary parts (colonnades, statues, windows, cable fans, carved relief) and
surface wear; the rest (84–95 and 104–134) get the massing and the parts that read from 200 m.
The owner widened the detailed set on 2026-12-08: P1 is built first, then P2 through the Arc de
Triomphe (83), then P3 through Notre-Dame (103), each in rank order. Any landmark can be upgraded later without rework,
because the parts come from the same kit.

**L2 detail.** Until Phase G, every roofed building is solid and its doors are drawn shut.
The generators for the interior buildings keep their shell walls as separate parts with a
real thickness from the start, so Phase G adds the inside without rebuilding the outside.
The interior list is the builder's (B14).

**L3 detail.** The 2026-12-04 rule keeps events and inventions out of culture captions. A
landmark caption describes the structure the player sees: its name, and the date of the stage
shown (built, ruined, moved, restored). One caption at a time, faded in on approach in the M5
style.

## Builder's calls

Recorded here so the work doesn't stop on them. Each is reversible.

- **B1. One table, many files.** `data/landmarks/landmarks.json` holds one entry per landmark
  (134 ranks, more entries where a rank covers a group: Giza's three pyramids, Sydney's two).
  Outlines and paths live in `data/landmarks/outlines/<id>.geojson` (WGS84, simplified to 1 m
  for buildings and 20 m for long lines) with `source`, `licence` and `kind`
  (surveyed or schematic) per feature. OSM-derived geometry goes in the separate ODbL asset
  (`crates/timefly/assets/landmarks/`), as the railways do.
- **B2. Schematic where unmapped.** As volcano ruling V3: where no openly licensed outline
  exists, shapes come from published dimensions, marked schematic, and listed for the playtest.
- **B3. Core decides, shell draws.** `timefly_core::landmarks` resolves the stage, the
  footprint, the ground features, the reservation and the caption for a region and age, all
  pure. `crates/timefly/src/landmarks/` builds meshes, streams them, draws tiers and feeds
  colliders. The architecture checker gets both modules (presentation layer for the shell).
- **B4. Models are parametric generators.** Each stage names a generator and its parameters
  (`"model": "pyramid", "params": {...}`). Generators compose shared parts (D5). Scans plug in
  as a generator that loads a baked mesh.
- **B5. Scans become vertex colour.** A scan's texture is baked into vertex colours at each
  LOD offline, so no image files ship and the painterly look holds. Meshes ship as a compact
  binary in the landmark asset with a manifest of source, licence and credit (spec §17).
- **B6. Ground in two layers.** Shapes two texels wide or more (reservoirs, polders, big pits,
  Palm Jumeirah's outline) edit the region grid after the post pass, like `aviation::grade`.
  Narrower shapes (pads, mounds, moats, cuts, terraces, causeways, geoglyph lines) are
  analytic ground features evaluated identically in WGSL and Rust (D4).
- **B7. One ground-feature buffer for everyone.** The landmark ground features become the
  analytic feature buffer the volcano plan's Task 2 describes. Volcano craters migrate onto it
  in the same PR that lands it, so there is one mechanism, not two.
- **B8. One reservation index.** A core `works` index holds every built footprint in a region
  (landmarks, airport strips, later canals). Plants, boulders, crops, settlements, railways,
  wildlife and voxel rock ask it once. Airports migrate onto it, and their per-airport grading
  special cases become data.
- **B9. Filling dates.** For reservoirs not on the landmark list, the fill year is the GRanD
  completion year unless a dated filling record says otherwise. Dams completed within ten
  years before a stop (1919–1929, 1981–1991, 2016–2026) are checked individually, since only
  there can the difference show.
- **B10. City landmarks keep their context.** A footprint includes its documented setting
  (St. Peter's Square, the National Mall, the Arc de Triomphe's radial avenues, Palmanova's
  streets, WTC's 1929 grid). Beyond it the generated town stands as today. Full city fabric
  stays with chosen sites (M5 ruling R31).
- **B11. Slow motion only.** The London Eye turns at its real speed on the deterministic clock,
  as ships move. Bascules, locks and lifts stay at rest. Nothing else moves. (Amended 2026-12-28:
  the owner had the observation wheels sped up to one turn in five minutes.)
- **B12. PRs by scene group.** One PR per scene group or tooling task, about 30 in all, so the
  Mac renders once per group, not once per landmark.
- **B14. The interiors (L2).** Pantheon, Hagia Sophia and St. Peter's, as the owner's card
  named, plus the Dome of the Rock and the Blue Mosque if the first three hold the bench
  gates. Each is entered through its main door at true size; the fly is 0.5 m, so doors are
  wide open. Interiors draw only when the fly is within 150 m of the door or inside, and use
  the same kit materials with a dimmer interior light. Seen through the door from outside,
  a dark inner face stands in until the interior loads.
- **B13. Dates are verified per landmark.** Each landmark task starts by checking its "Dates
  and details to verify" against sources and logs any change in
  `data/landmarks/CORRECTIONS.md` (Entry | Was | Now | Source).

## Design

### D1. Landmark table

```json
{
  "id": "giza-khufu",
  "rank": 1,
  "group": "giza",
  "name": "Great Pyramid of Khufu",
  "category": "ancient",
  "anchor": [29.97917, 31.13417],
  "yaw_deg": -0.06,
  "footprint": { "outline": "giza-khufu" },
  "ground": { "kind": "pad", "height_m": 59.0, "shoulder_m": 30.0 },
  "stages": [
    { "from": -2560, "state": "built", "model": "pyramid",
      "params": { "base_m": 230.3, "height_m": 146.6, "casing": "smooth" },
      "caption": "built around 2560 BCE", "sources": ["..."] },
    { "from": 1303, "state": "altered", "model": "pyramid",
      "params": { "base_m": 230.3, "height_m": 138.5, "casing": "stripped" },
      "caption": "built around 2560 BCE", "sources": ["..."] }
  ],
  "tier": 1,
  "kind": "surveyed"
}
```

Rules, enforced by `landmark_table_validates`:

- Years use the chronology's convention (negative BCE, no year zero). A stage runs from its
  `from` to the next stage's `from`; a final `destroyed` stage draws nothing but may keep its
  ground (Bamiyan's niches are a `destroyed` stage with a `niche` model).
- Every stage cites at least one source. Every number in `params` is either cited or derived
  in a comment from cited numbers.
- IDs are unique and stable; ranks 1–134 are each covered exactly once (the catalog grew from
  127 to 131 on 2026-12-09 and to 134 on 2026-12-10; `MAX_RANK` and the L1 lines in `table.rs` follow it).
- A stage's footprint lies inside the entry's footprint.
- No stage starts before 12 ka (positions stay in modern coordinates).

### D2. Stage resolution

`landmarks::stage_at(entry, age)` returns the stage at a game age, comparing calendar years
from `PRESENT_YEAR_CE`. `landmarks::for_region(spec)` returns the entries whose footprint
reaches the region, with stage, footprint and ground resolved, in the region frame, sorted by
ID (deterministic). Sections of a line landmark (the Great Wall's dynasties, Hadrian's Wall's
forts) carry their own stages and resolve independently.

### D3. Footprints and the works index

`timefly_core::works::Works` is built once per region from landmarks, airport strips and
(later) canals: oriented rectangles, polygons and buffered lines, bucketed on a 500 m grid.
Queries: `reserved(x, z)` (no plants, boulders, crops, buildings, rail or rock),
`cleared(x, z)` (open ground paint, as settlement clearings), and `margin(x, z)` for crown
clearance. Earthworks that carry plants (Daisen Kofun's forest, Silbury's grass) mark their
footprint `planted`, which reserves against buildings only. The terrain paint reads works
clearings through the existing clearing section of the patch buffer.

### D4. Ground features

A `GroundFeature` record (kind, centre, axes, yaw, heights, profile parameters) is evaluated
by one function in Rust and one in WGSL, read from a storage section with a per-patch index.
Kinds, each with a closed-form height and an influence radius:

| Kind | Used by | Shape |
|---|---|---|
| `pad` | most buildings, Giza, dams' crests | flat polygon or rectangle at a height, feathered shoulder |
| `mound` | Silbury, Monks Mound, Qin tomb, kofun, pyramids of earth | stepped or smooth profile over a polygon, optional keyhole |
| `ditch` | Stonehenge, Daisen's moats, Angkor's moat | trapezoid cut along a ring or line, optional water level |
| `cut` | carvings, Lalibela, Petra, Abu Simbel's façade | vertical recess into rising ground behind a mesh face |
| `pit` | Bingham, Mir, Garzweiler | stepped benches down to a floor, with a haul ramp |
| `terraces` | Banaue, Machu Picchu, Sigiriya's gardens | contour-following steps over the existing slope |
| `embankment` | causeways, Afsluitdijk, levees | raised trapezoid along a line |
| `line` | Nazca, Uffington, Atacama Giant | paint only: lighter ground along a polyline, no height |

Rules, as volcano D2: GPU readback of the production height against the Rust twin within
1 mm per kind at seeded points, rims, patch seams, LOD transitions and far corners on Metal
and WebGPU; peak records and patch references bounded over every supported age and region;
features older than the region's age resolve on the CPU. The buffer rides in the patch buffer
after the clearing section if the vertex stage's storage-buffer budget is full, as the
clearings do.

Grid-scale edits (B6) run in a `works::grade` pass that replaces `aviation::grade`, after the
post pass, in the order: reclamation (sea to land), reservoirs (land to lake), pits and
large pads. Water edits keep rivers and their reality checks unchanged (scope doc 2.1).

### D5. Parts and generators

Generated meshes reuse `geometry::Builder` and the settlement texture generator, with new
material slots: dressed limestone, sandstone, granite, brick, rammed earth, marble, gilding,
steel, concrete, glass curtain, copper patina, earthwork grass. Parts:

- **Masonry:** stepped or smooth pyramids, walls with towers and crenellations, ramparts,
  bastions (star forts), stairs, platforms, ahu.
- **Classical and religious:** columns and colonnades, pediments, arches and arcades, domes
  (revolved profiles, ribbed and onion), minarets, spires, pagoda tiers, stupas, shikharas,
  prangs, gopura.
- **Engineering:** suspension bridges (towers, catenary cables, hangers, deck), steel trusses
  and cantilevers, arch bridges, aqueduct tiers, dam walls (gravity and arch), locks.
- **Modern:** tower massing grammar (setbacks, crowns, spires, curtain walls), lattice
  towers, observation decks, shells (Sydney), dishes (Arecibo, FAST).
- **Figures:** scan meshes (B5) or code-generated stand-ins built from revolved and lofted
  primitives at the published dimensions.

Each generator outputs three LODs: full (close-up parts, ≤ 600 m), mid (massing plus major
parts, to 3 km) and far (silhouette, to the region edge for tier-1 sizes). Each also outputs
its colliders (D6) and its ground features. Budgets are set in Task 6 and checked per
generator in `landmark_meshes_stay_in_budget`.

### D6. Collision

Colliders come from the generator as boxes, capsules and convex prisms, nearest first into
the shared `MAX_OBSTACLES` list. Per L2, open-air shapes are walls, not hulls, and Phase G's interior buildings become
hollow shells with door gaps: the Colosseum
is a ring of wall boxes with its arena open, the Eiffel Tower four legs and its platforms,
bridges their towers, deck and cables, arches their piers and spans. The fly bounce check
runs every generator from eight headings and asserts it never ends inside.

### D7. Captions

`Subject::Landmark(id, stage)`, worded per L3, shown when the fly is within a landmark's
caption reach and no culture caption is fading, one at a time, nearest first. Distance is
measured to the footprint rectangle (0 inside), not its centre, and the reach beyond it scales
with the footprint's width plus shoulder (×4) or, for a stage that gives its top (`top_m`),
three times its height, within 400–5,000 m. So a long bridge captions near its deck rather
than across the city round its middle, and a tower captions from the water a kilometre off.

### D8. Water

- **Reservoirs:** GRanD polygons over about 100 km² baked into a reservoir table (outline,
  normal pool level, fill year, dam ID), applied as grid lakes from the fill year. The
  Natural Earth reservoir map stays for the eras before each dam (its current job).
- **Canals:** a canal is still water at a fixed level per pound, drawn with the river water
  shader, in a trapezoid cut with towpaths (ditch features plus works reservation). Ranks 5,
  10 and 22 build it; Phase F extends it to the full navigation table and irrigation.
- **Reclamation:** a dated outline turns sea to land at a height (Palm Jumeirah, The World,
  Flevoland, Kansai, Battery Park City, Hong Kong's harbour). Thin fronds use fine features
  over the grid edit; the airport milestone's Kai Tak and Chek Lap Kok cases move onto it.
- **Moats and tidal flats:** ditch features with a water level (Angkor, Daisen), and Mont-
  Saint-Michel's dated causeway over the flats.

### D9. Far tier and budgets

Landmarks register with the far tier by size: anything over 100 m in its longest dimension
draws its far LOD to the region edge; line landmarks draw a ribbon at region heights (the
Great Wall, Hadrian's Wall, canals). Budgets share the settlement draw budget headroom
measured in Task 6. The region, low-flight and journey benches hold their gates with
landmarks on.

## Global constraints

- Deterministic: the same landmark, age and point give the same height, mesh and caption in
  every region, bit for bit. Overlapping regions agree on every landmark's position.
- One ground feeds rendering, water, plants, settlements and collision.
- Nothing changes outside a landmark's footprint plus its feather band.
- No runtime network access. Everything is compiled in or baked.
- Region prep time grows by at most 5% at the densest landmark regions (Giza, Manhattan,
  Rome, Beijing). Frame time stays inside the region and low-flight bench gates.
- Captions follow the 2026-12-04 rules plus L3.

## Progress

Updated 2026-12-12. All 134 ranks in the Phase A–D plan are built. Tasks 38–43b cover the 39 P3 ranks from the Blue Mosque (96) through the Brandenburg Gate (134).
The Built column of the owner's ranked catalog doc ticks each rank as it reaches main.

| Task | Ranks | Merged |
|---|---|---|
| 0 | — | #250, catalog orders #267, #269–#271, #317, #320, additions #366, #367 (134 ranks); Lincoln Memorial added to rank 80, #365 |
| 1–7 | — | #252 table and works index, #256 one grading pass, #278 analytic pads, #301 captions |
| 8 | — | Not built: every figure is a code-generated stand-in so far (no scan pipeline yet) |
| 9 | 1–2 | Giza #258, #261, #264, #275; checkpoint A passed |
| 10–11 | 3–4 | Great Wall #279, #281, #285; Grand Canal #283 |
| 12 | 5, 7 | Stonehenge #290, Nazca #294 |
| 13 | 6, 20, 23, 27 | #299 |
| 14 | 8, 9 | #300 |
| 15 | 10 | #303 |
| 16 | 11, 12 | #302 |
| 17, 17b | 13, 36 | Bamiyan #304; Rushmore #307, #315, #321 |
| 18 | 14, 15 | #305, #308 |
| 19, 19b | 16, 17, 19 | Eiffel and Mont-Saint-Michel #314, #319; Central Park #312, #316, #344, #349, #381 |
| 20–21 | 18 | Aswan #332, #337; reservoirs #352 |
| 22 | 21, 22, 25 | #359 |
| 22b | 24 | Hoover Dam with gorge carving at dams (Black Canyon, Lake Mead, Lake Mohave) #422; the other dams' gorges follow |
| 23 | 26, 28, 31 | #370, #372, #376, #380 |
| 24 | 29, 30, 32 | #384, #386, #387 |
| 25 | 33, 34, 35 | Bagan #392, Forbidden City #389, Sigiriya #388, pad seats #390 |
| 26 | 37–40 | Daisen #393, Agra #394, Versailles #395, Chichén Itzá #397 |
| 27 | 41–44 | Christ #400, Hagia Sophia #401, Leshan #404, #406, St Paul's #403 |
| 28 | 45–49 | Meroë, Potala Palace, Göbekli Tepe, Parthenon, Monks Mound #449 |
| 29 | 50–53 | Round City of Baghdad, Hadrian’s Wall, Burj Khalifa, Mecca #450 |
| 30 | 54–58 | Lalibela, Kremlin and St. Basil’s, Temple of Heaven, Alhambra, Himeji #451 |
| 31 | 59–63 | Tikal, Cholula, Djoser, Great Zimbabwe, Atacama Giant #451 |
| 32 | 64–69 | Red Fort, Shwedagon, Petra, Serpent Mound, Ur, Pont du Gard #451 |
| 33 | 70–73, 84 | Palm Jumeirah, Palmanova, Afsluitdijk, Flevoland, Delta Works #452 |
| 34 | 74–78 | Karnak, Borobudur, Banaue terraces, Brasília, Fort Bourtange #452 |
| 35 | 79–83 | Arecibo, National Mall, Kansai, Mir, Arc de Triomphe #453 |
| 36 | 85–87, 95 | Bingham Canyon, Westminster, Garzweiler, The World #453 |
| 37 | 88–94 | Glen Canyon, Forth Bridge, Millau, Statue of Unity, FAST, Akosombo, Itaipu #453 |
| 38 | 96–101 | Blue Mosque, Qin mausoleum, Golden Temple, Great Mosque of Djenné, Sacsayhuamán, Prambanan #502 |
| 39 | 102–108 | Pantheon, Notre-Dame, Dome of the Rock, Carnac, Newgrange, Uffington White Horse, Segovia aqueduct #502 |
| 40 | 109–115 | Tarbela, Grand Ethiopian Renaissance Dam, Chrysler Building, Kamakura, Petronas Towers, Nara, CN Tower #504 |
| 41 | 116–123 | Grand Coulee, Ponte Vecchio, Kariba, Neuschwanstein, Marina Bay Sands, London Eye, Tokyo Tower and Skytree, Taipei 101 #504 |
| 42 | 124–130 | Oriental Pearl, Chambord, Gateway Arch, Spring Temple Buddha, Space Needle, Burj Al Arab, Silbury Hill #503 |
| 43 | 131 | Channel Tunnel terminals and surface rail approaches at Folkestone and Coquelles #503 |
| 43b | 132–134 | Castel dell’Ovo, Prague Castle with St. Vitus Cathedral, Brandenburg Gate #503 |

**Checkpoint B (2026-12-10):** 38 shots, forward and back through 1526, 1776, 1929, 1991 and
the present. Every landmark showed its stage, and nothing jumped between passes. Findings and
fixes:

- Rapa Nui stood under forest at 1991 and the present, hiding Ahu Tongariki. HYDE has no
  values on small islands; a recorded-clearings table opens it (#409).
- Paris 1929, Sydney 1991 and Manhattan 1929 read 2–6 fps. These cities run at 70–90 fps once
  loaded; the low readings were main-thread stalls while each loaded, because the settlement
  reservation field was rebuilt for every plant tile. It is now built once per set of
  settlement tiles (#410): the worst frame fell from 372 to 45 ms at Paris and from 300 to 58 ms
  at Giza.
- Bamiyan (1991 against today) and Rushmore (1929 against 1991) were checked again from closer
  cameras: their stages change as dated.
- Open: from about a kilometre, the Bamiyan Buddhas read as flat panels rather than carved
  figures.

## Phases and checkpoints

| Phase | Tasks | Checkpoint |
|---|---|---|
| 0. Groundwork | 0 | Plan, rulings and testing docs merged |
| A. Shared tooling with Giza | 1–9 | Giza (ranks 1–2) passes every stop in both directions on the Mac |
| B. P1 (ranks 3–44) | 10–27 | The scope doc's "Recent stops to verify" table passes |
| C. P2 (ranks 45–95) | 28–37 | All P2 scene groups pass their stop pairs |
| D. P3 (ranks 96–134) | 38–43b | All 134 ranks in the table and drawn |
| E. Verification | 44 | Benches, captures and the owner's playtest list |
| F. Canals for the period | 45–47 | §2.5 acceptance |
| G. Great interiors (L2) | 48–50 | Fly in through each door, round the interior and out, at every stop in the building's life |

## Tasks

Each task: failing tests first, implementation, passing tests, one commit per task, a PR per
task or scene group. Every landmark task also: verifies its dates (B13), cites its data,
checks its stages at every stop in its life, renders an approach, a close pass and an
aerial view on the Mac at each stop where its stage changes, and adds its row to
`docs/testing/landmarks.md`.

### Phase 0: Groundwork

### Task 0: Plan, rulings and testing docs

- This file; link it from the scope doc's Part 2 and spec §12.3.
- `docs/testing/landmarks.md` (checks per landmark) and
  `docs/testing/landmarks/rulings-for-review.md` (overnight rulings).
- Commit `docs(m6): task-by-task landmark plan`.

### Phase A: Shared tooling with Giza

Giza is the end-to-end proof: three pyramids with a casing stage, the Sphinx's sand stages
(a scan if an open one exists), a graded plateau, captions, collision and the far tier.

### Task 1: Landmark table and stage resolution (D1, D2)

**Files:** `data/landmarks/landmarks.json`, `data/landmarks/README.md`,
`data/landmarks/CORRECTIONS.md`, `crates/timefly_core/src/landmarks/{mod,table,stage}.rs`.

- [ ] Tests: `landmark_table_validates`, `stage_follows_the_stops` (Khufu: smooth casing at
  1026 and 26 CE, stripped at 1526 and later; absent at 5 ka), `region_query_is_sorted_and_framed`
  (the same entry from two overlapping regions lands on the same world point).
- [ ] Giza's entries (Khufu, Khafre, Menkaure, the Sphinx), cited.
- [ ] Architecture checker: the new core module.
- [ ] Commit `feat(landmarks): cited table and dated stages`.

### Task 2: Works index; airports move onto it (D3, B8)

**Files:** `crates/timefly_core/src/works.rs`, `aviation/mod.rs`, `settlement/field.rs`,
`vegetation/place.rs`, `crates/timefly/src/{railways.rs,settlement/tiles.rs,plants/crops.rs}`.

- [ ] Tests: `airport_reservation_is_unchanged` (golden reservation bits around EGLL, KAI and
  VHHH before and after), `plants_skip_works`, `settlements_skip_works`, `planted_earthworks_keep_plants`.
- [ ] Move `Strip::reserve` and airport clearances into `Works`; callers ask `Works`.
- [ ] Hand works clearings to the terrain paint through the clearing section.
- [ ] Commit `refactor(works): one reservation index for airports and landmarks`.

### Task 3: Analytic ground features (D4, B7)

**Files:** `crates/timefly_core/src/terrain/features.rs`, `terrain/drawn_ground.rs`,
`region/volcano.rs`, `crates/timefly/assets/shaders/terrain_cdlod.wesl`, `terrain/material.rs`.

- [ ] Tests: per kind, `<kind>_matches_the_shader` (golden WGSL/Rust table as for noise),
  `features_bound_their_patch_refs` over a sweep of regions and ages, `craters_are_unchanged`
  (golden heights round Shiprock, Eldfell and a summit crater before and after).
- [ ] Build `pad`, `mound`, `ditch` first (Giza and the next tasks need them); the other kinds
  land with their first landmark.
- [ ] Migrate `Crater` onto the buffer; drop the three-crater cap.
- [ ] Check WebGPU limits on the Mac; readback within 1 mm.
- [ ] Commit `feat(terrain): analytic ground features for landmarks and volcanoes`.

### Task 4: Grid edits (D4, D8)

**Files:** `crates/timefly_core/src/works.rs` (`grade`), `region/generate.rs`.

- [ ] Tests: `airport_grade_is_unchanged` (golden grid around EGLL, KAI and VHHH),
  `large_pads_grade_once`, `grade_keeps_rivers`.
- [ ] Replace `aviation::grade` with `works::grade`; Kai Tak's embankment and EGLL's
  clearance become data.
- [ ] Commit `refactor(works): grade airports and landmarks in one pass`.

### Task 5: Parts kit and materials (D5)

**Files:** `crates/timefly/src/landmarks/{parts,materials}.rs`, `settlement/textures.rs`.

- [ ] Tests: `parts_are_closed_and_outward`, `parts_are_finite`, `materials_have_mips`.
- [ ] Masonry parts and the stone materials Giza needs; the other part families land with
  their first landmark.
- [ ] Contact-sheet exporter (test-only, as the models review's) for cloud checks.
- [ ] Commit `feat(landmarks): masonry parts and stone materials`.

### Task 6: Landmark plugin: streaming, tiers, colliders (D6, D9)

**Files:** `crates/timefly/src/landmarks/{mod,pools,colliders}.rs`, `plants/obstacles.rs`,
`lib.rs`, `tools/dev/check-architecture.py`.

- [ ] Tests: `landmarks_spawn_and_clear_with_the_region`, `era_change_swaps_stages`,
  `tiers_crossfade_without_double_draw`, `fly_never_ends_inside_a_landmark`.
- [ ] Measure the settlement budgets at Giza and Manhattan; set the landmark budget.
- [ ] Commit `feat(landmarks): stream, draw and collide`.

### Task 7: Captions (D7)

- [ ] Tests: `landmark_caption_wording` (L3), `one_caption_at_a_time`,
  `caption_radius_scales_with_size`.
- [ ] Commit `feat(captions): landmark captions`.

### Task 8: Scans pipeline (B5)

**Files:** `tools/landmarks/scan_lod.py`, `crates/timefly/assets/landmarks/manifest.json`.

- [ ] Search for CC0/CC BY scans of the Sphinx, the moai, the Rushmore faces, the Leshan,
  Bamiyan, Kamakura and Nara Buddhas, Christ the Redeemer and the Statue of Liberty; record
  each candidate's licence (reject NC and ND) in the manifest.
- [ ] Offline decimation to the three LODs, texture baked to vertex colour, scale fixed to
  the published height.
- [ ] Code-generated stand-in where no scan qualifies.
- [ ] Commit `feat(landmarks): scan pipeline and manifest`.

### Task 9: Giza and checkpoint A (ranks 1–2)

- [ ] Khufu, Khafre (its surviving cap of casing), Menkaure, the satellite pyramids and
  causeways as schematic, the Sphinx with its sand stages (verify 1817, 1925–1936 and the
  1776 and 1929 states), on a graded plateau.
- [ ] Mac renders at 5 ka, 26 CE, 1026, 1526, 1776, 1929 and Present, both directions.
- [ ] Region prep at Giza within 5% of the baseline.

### Phase B: P1, ranks 3–44

Each task lists the tooling it adds. Scene groups are built together.

| Task | Ranks | Landmarks | Adds |
|---|---|---|---|
| 10 | 3 | Great Wall | line landmarks streamed in ODbL tiles (railway pattern), dynasty sections, ribbon far tier |
| 11 | 4 | Grand Canal | canals: still water per pound, locks, banks, dated stages |
| 12 | 5, 7 | Stonehenge, Nazca lines | `line` paint feature, standing stones with fallen and re-erected stages |
| 13 | 6, 20, 23, 27 | Brooklyn Bridge, Statue of Liberty, WTC with Battery Park City, Empire State | suspension bridge parts, tower grammar, reclamation (D8), city context (B10) |
| 14 | 8, 9 | Golden Gate, Tower Bridge | truss and bascule parts |
| 15 | 10 | Panama Canal and Gatun Lake | locks in flights, a dam-made lake |
| 16 | 11, 12 | Abu Simbel, Easter Island moai | rock-cut temples whose model carries its own hill on a pad (the `cut` ground kind waits for Task 17's faces), a moved stage (State::Moved: nothing drawn or captioned at the old site from 1964; the new hill from 1968); ahu with wings, standing, toppled, tsunami-scattered and re-erected stages (generated) |
| 17 | 13 | Bamiyan Buddhas | carvings whose model carries its own cliff (`cliff_niches` on a pad), figures faced, faceless and destroyed |
| 17b | 36 | Mount Rushmore | `summit_heads` on fixed ground: rounded granite knobs and spires (smooth union over a broad hill), the main knob cut into a leaning escarpment with grid rows following its edges, heads in relief shaded by their own hollows so they read backlit, a talus fan; construction stages head by head |
| 18 | 14, 15 | Sydney Harbour Bridge, Opera House | `arch_bridge` (two-hinged truss arch on fixed ground, granite pylons pierced for the outer lanes, approach spans on piers; stages: approaches and pylon bases, half-arches on tie-backs with creeper cranes, arch closed before the deck, opened, tram tracks paved); `shell_house` (podium from the mapped outline, shells as pairs of spherical triangles of radius 75.2 m through each pedestal and ridge, glass or louvre mouths; stages: Fort Macquarie, the tram depot, podium, shells rising, glazing) |
| 19 | 16, 19 | Eiffel Tower, Mont-Saint-Michel | lattice tower, tidal flats and dated causeway |
| 19b | 17 | Central Park | built with the New York city fabric (skyline work, entry `central-park`, group `new-york`); park ground in the New York scene (Task 13): lawns and meadows kept open, woods, the Reservoir, the Lake and Harlem Meer as dated water, the street grid's edge at 59th and 110th Street; caption "Central Park · laid out 1858"; nothing at stops before 1858 |
| 20 | 18 | Aswan dams and Lake Nasser | GRanD reservoirs (D8), dam walls; Abu Simbel's old site drowns |
| 21 | — | Every GRanD reservoir over about 100 km² | worldwide reservoir table, generated walls, B9 checks |
| 22 | 21, 22, 24, 25 | Taj Mahal, Angkor Wat, Hoover Dam and Lake Mead, Suez Canal | Mughal parts, moats, arch dam, sea-level canal |
| 23 | 26, 28, 31 | Machu Picchu, Colosseum, St. Peter's | `terraces`, open arena (L2), domes and colonnades dated separately |
| 24 | 29, 30, 32 | Sagrada Família, Teotihuacán, Three Gorges | construction stages, Present-only reservoir |
| 25 | 33, 34, 35 | Bagan, Forbidden City, Sigiriya | instanced temple fields, palace courtyards, rock summit |
| 26 | 37, 38, 39, 40 | Daisen Kofun, Agra Fort, Versailles, Chichén Itzá | keyhole mound with moats, red sandstone fort walls with marble palaces (Task 22's Mughal parts), formal gardens and canals, stepped pyramid |
| 27 | 41, 42, 43, 44 | Christ the Redeemer, Hagia Sophia, Leshan Giant Buddha, St Paul's Cathedral; **checkpoint B** | statue on a summit, domes (interior in Phase G), a cliff carving in a `cut` face, Wren's dome in the London scene (Task 14) with Old St Paul's at earlier stops |

Checkpoint B flies the scope doc's "Recent stops to verify" table forward and backward.

### Phase C: P2, ranks 45–95

| Task | Ranks | Adds |
|---|---|---|
| 28 | 45, 46, 47, 48, 49 | Meroë, Potala Palace (ridge-fitted complex), Göbekli Tepe, Parthenon (1687), Monks Mound |
| 29 | 50, 51, 52, 53 | Round City of Baghdad, Hadrian's Wall (line), Burj Khalifa, Mecca |
| 30 | 54, 55, 56, 57, 58 | Lalibela (`cut`), Kremlin and St. Basil's, Temple of Heaven, Alhambra, Himeji |
| 31 | 59, 60, 61, 62, 63 | Tikal, Cholula, Djoser, Great Zimbabwe, Atacama Giant |
| 32 | 64, 65, 66, 67, 68, 69 | Red Fort (Task 22's Mughal parts), Shwedagon, Petra, Serpent Mound, Ur, Pont du Gard (aqueduct tiers) |
| 33 | 70, 71, 72, 73, 84 | Palm Jumeirah (thin reclaimed fronds), Palmanova (star fort), Afsluitdijk, Flevoland, Delta Works (polders as dated reclamation) |
| 34 | 74, 75, 76, 77, 78 | Karnak, Borobudur, Banaue terraces (with the farmland layer), Brasília, Fort Bourtange |
| 35 | 79, 80, 81, 82, 83 | Arecibo (collapse stage), National Mall, Kansai (airport island), Mir, Arc de Triomphe |
| 36 | 85, 86, 87, 95 | Bingham, Westminster, Garzweiler (`pit`), The World |
| 37 | 88–94 | Glen Canyon, Forth Bridge, Millau, Statue of Unity, FAST, Akosombo, Itaipu |

### Phase D: P3, ranks 96–134

| Task | Ranks | Notes |
|---|---|---|
| 38 | 96–101 | Blue Mosque, Qin mound, Golden Temple, Djenné, Sacsayhuamán, Prambanan |
| 39 | 102–108 | Pantheon, Notre-Dame (2019 fire, 2024 reopening), Dome of the Rock, Carnac, Newgrange, Uffington, Segovia |
| 40 | 109–115 | Tarbela, GERD, Chrysler (1929 stage), Kamakura, Petronas, Nara, CN Tower |
| 41 | 116–123 | Grand Coulee, Ponte Vecchio, Kariba, Neuschwanstein, Marina Bay Sands, London Eye (B11), Tokyo towers, Taipei 101 |
| 42 | 124–130 | Oriental Pearl, Chambord, Gateway Arch, Spring Temple Buddha, Space Needle, Burj Al Arab, Silbury |
| 43 | 131 | Channel Tunnel terminals and rail approaches |
| 43b | 132, 133, 134 | Castel dell'Ovo (sea castle on its islet), Prague Castle with St. Vitus Cathedral (finished 1929), the Brandenburg Gate (1791, the Wall beside it 1961–1989), added by the owner 2026-12-10; **checkpoint D** |

### Phase E: Verification

### Task 44: Verification, documents and the owner's playtest list

- Benches at Giza, Manhattan, Rome and Beijing; region prep within 5%.
- Captures on Metal and WebGPU for the checkpoint flights.
- `docs/testing/landmarks.md` complete; schematic shapes and rulings listed for the playtest.

### Phase F: Canals for the period (§2.5)

- **Task 45:** the navigation canal table (`data/landmarks/canals.json`) and its stages.
- **Task 46:** irrigation canals from HYDE irrigated land, if the layers cover the cultural stops.
- **Task 47:** boats on canals from the maritime table; §2.5 acceptance.

### Phase G: Great interiors (L2)

- **Task 48:** interior tooling: hollow shells with door gaps, interior streaming within
  150 m of a door, interior light, colliders inside (the fly never ends inside a wall or
  pillar), a stand-in inner face seen from outside.
- **Task 49:** the Pantheon (oculus open to the sky), Hagia Sophia (dated as church, mosque,
  museum and mosque again for the minarets and fittings visible at each stop) and St.
  Peter's (nave and dome; the old basilica at stops before its demolition, solid).
- **Task 50:** the Dome of the Rock and the Blue Mosque if B14's bench check allows; else
  logged for the playtest.

## Review focus

When a task lands, check: the stage at every stop in the landmark's life, ground without
floating or sinking (mesh base against the CPU drawn ground), nothing growing or built on a
footprint, collision from every heading, the far tier at region height, and the caption.
