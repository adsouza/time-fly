# M5 land use: the HYDE 3.3 steps

The land-use grids the game reads (M5 plan, Tasks 7 to 9): HYDE 3.3 baked by `timefly-bake landuse`
on the owner's machine from the zips as downloaded and committed in
`crates/timefly/assets/landuse/` (ruling R21; provenance in `data/README.md`, Land use).

## HYDE 3.3 as read (Task 7, Step 1)

- **Record:** doi:10.24416/UU01-94FNH0 (2024-03-15), `hyde33_c7_base_mrt2023`; CC BY 4.0. Cite
  Klein Goldewijk et al. 2017 (HYDE 3.2, ESSD 9, 927–953) until a 3.3 paper appears.
- **Grid:** ESRI ASCII, 4320 × 2160 cells of 5′ (0.0833333°), lower-left corner −180, −90.
- **Units:** `popd_<year>.asc` inhabitants per km²; `cropland<year>.asc`, `grazing<year>.asc` and
  `uopp_<year>.asc` km² per cell; `maxln_cr.asc` (from `general_files.zip`) the cell's land area
  in km², 0 to 85.86.
- **Missing value:** −9999.
- **Sizes:** a step's `_lu.zip` is about 20 MB (13 grids, about 706 MB unpacked) and its
  `_pop.zip` about 36 MB. The bake reads the grids straight out of the zips, so nothing is
  unpacked to disk. 54 zips were downloaded, and the bake took 1 minute 31 seconds.

## Sizes against the budgets (Task 7, Step 5)

The plan's budgets: 24 MB in all and 1.0 MB per file. Each step is a 1440 × 720 grid of four
`u8` channels (4.1 MB raw) compressed with zstd. The 27 steps total **5,530,945 bytes (5.5 MB)**
(the 1800 and 1850 CE steps, added for the 1857 stop on 2026-12-13, bring 29 steps to 6,272,786; the 1200, 1300 and 1400 CE steps, added for the medieval stops on 2026-12-21, bring 32 to 7,617,866; the 1700 CE step, added for the 1655 stop on 2026-12-22, brings 33 to 7,944,173; the 1990 CE step, added for the 1991 stop on 2026-12-23, brings 34 to 8,455,427);
the largest is **521,495 bytes** (2023 CE), the smallest
41,693 (10,000 BCE). Both are within budget. The early steps
are small because most of their land is still zero.

| Step | Game age (years) | Bytes |
|---|---:|---:|
| 10000BC | 12,025 | 41,693 |
| 9000BC | 11,025 | 45,486 |
| 8000BC | 10,025 | 50,720 |
| 7000BC | 9,025 | 56,188 |
| 6000BC | 8,025 | 66,519 |
| 5000BC | 7,025 | 80,659 |
| 4000BC | 6,025 | 96,098 |
| 3000BC | 5,025 | 110,866 |
| 2000BC | 4,025 | 138,802 |
| 1000BC | 3,025 | 158,994 |
| 0AD | 2,026 | 194,563 |
| 100AD | 1,926 | 199,960 |
| 200AD | 1,826 | 203,365 |
| 300AD | 1,726 | 202,736 |
| 400AD | 1,626 | 209,469 |
| 500AD | 1,526 | 216,009 |
| 600AD | 1,426 | 222,725 |
| 700AD | 1,326 | 226,687 |
| 800AD | 1,226 | 232,296 |
| 900AD | 1,126 | 240,977 |
| 1000AD | 1,026 | 248,284 |
| 1100AD | 926 | 265,482 |
| 1200AD | 826 | 299,836 |
| 1300AD | 726 | 303,935 |
| 1400AD | 626 | 305,326 |
| 1500AD | 526 | 290,654 |
| 1600AD | 426 | 290,193 |
| 1700AD | 326 | 326,307 |
| 1800AD | 226 | 353,978 |
| 1850AD | 176 | 387,863 |
| 1900AD | 126 | 440,955 |
| 1950AD | 76 | 479,070 |
| 1990AD | 36 | 511,254 |
| 2023AD | 3 | 521,495 |

## The KK09 clearing floor (ruling R38)

HYDE leaves pre-industrial Europe mostly wooded: Cambridgeshire at 1300 CE was about 0.3 cleared
(HYDE's 1100 and 1500 CE steps, both around a quarter cropland and 8% grazing), and the cell by
Pompeii at 79 CE was 0.4% cropland. `timefly-bake landuse-kk09` floors the steps from 1000 BCE to
1600 CE with KK09's `land_use_high` (provenance and method in `data/README.md`, Clearing floor),
so the sizes in the table above are those of the HYDE-only bake; the manifest has the current ones.
KK09 on the land-use grid's 0.25° cells, as read on the owner's machine (fraction under land use):

| Place | 1000 BCE | 1 CE | 1000 CE | 1100 CE | 1500 CE | 1600 CE |
|---|---:|---:|---:|---:|---:|---:|
| Cambridge | 0.29 | 0.67 | 0.68 | 0.70 | 0.75 | 0.76 |
| Pompeii | 0.67 | 0.93 | 0.80 | 0.83 | 0.93 | 0.93 |
| Paris | 0.51 | 0.78 | 0.77 | 0.78 | 0.81 | 0.82 |
| England and Wales (mean) | 0.23 | 0.54 | 0.55 | 0.58 | 0.63 | 0.64 |
| Italy (mean) | 0.52 | 0.77 | 0.65 | 0.68 | 0.76 | 0.77 |

KK09 has no values in South Asia (east of 65° E it starts at 54.5° N), and reads 0.01 on the Nile
and about 0.09 in Mesopotamia, below HYDE there, so the floor leaves the Indus slice, Egypt and
Mesopotamia as HYDE has them.

## What HYDE says of the slice

Round Mohenjo-daro HYDE has about 3 people per km² in 2000 BCE, spread evenly, and its cropland
there is zero until about 2000 BCE, when a few cells to the north show some. Read as is, the Indus
plain at 2260 BCE would hold hamlets, not villages and towns, so settlements floor HYDE's density
where people farm (ruling R22). By 1 CE HYDE farms a fifth of the land round the city, and by
2023 nearly all of it.

## On the ground (Task 9, Step 3)

The land-use field now shows: the terrain paint lays out fields, and the trees keep off them.

- **The texture.** Both fields' land-use bytes go to the terrain material as one `Rgba8Unorm`
  texture, inner then apron side by side (`material::landuse_image`, binding 112, fragment only,
  unfiltered and read bilinearly in the shader). At standard resolution it is 6,305,800 bytes.
  The terrain pipeline now needs 19 sampled textures per stage, and the web build warns when the
  adapter allows fewer (`diagnostics/session/web.rs`).
- **Parcels.** The ground is cut into blocks of about 700 m, each turned its own way, whose edges
  wander by up to about 100 m over 1.9 km, so they read as lanes rather than ruled lines; a 3 m
  track runs along them. Each block cuts strips nominally 95 × 56 m. Most strips share a draw
  with a 4 × 4 group of neighbours. One in sixteen draws independently to break up the edges.
  A strip's hash against the cropland and pasture shares makes it crop (tilled soil, a
  young crop or a ripe one, with rows 4 m apart), pasture, or left wild, so the shares set how
  much of the ground is farmed. Fields go only on open, gentle ground: not under the forest that
  is left, on beaches, mats or sand seas, nor on slopes steeper than about 1 in 6. Nor at the
  sea's edge: on the sea's shore (the unwarped shore flag), a field needs the lowest ground within
  70 m to stand 0.75 to 1.5 m above the sea, clear of the swash's 0.5 m rise
  (`parcels::sea_margin`, `fields_keep_off_the_strip_the_swash_floods`; bug shot of the Strait of
  Gibraltar at 500 years ago, 2026-12-04). Lake shores and low plains inland keep their fields.
  There the parcels give back the canopy and trees they took (`vegetation::place::field_sea_margin`,
  `trees_come_back_where_the_sea_keeps_the_fields_off`), so a removed field leaves no bare outline.
  Far off, a strip's colour fades to the shares' mean, so the farmland keeps its tone without
  sparkling.
- **Settlement fields.** Within settlement streaming range, a farming hamlet, village or town
  can add a contiguous district on a dry side of its surviving buildings. Where the village
  score leaves people unplaced, the lattice can draw outlying hamlets, capped by the estimated
  cropland area and the remaining population. The placement uses
  relief, height relative to the settlement, nearby fresh water and the local bank or contour
  axis as proxies for suitability. It has no historical soil survey. The yard and lane connect
  the outermost house to the fields. Crops, wild plants and the terrain read the same district.
  This detail adds local cultivation to the coarse land-use estimates, so their area totals
  are approximate. Farm sizes, strip widths, building types and road widths are illustrative
  choices by settlement style and age. The modern regional town rule and a 1900 CE lower bound
  gate the silo. Older granaries and barns use simplified timber forms.
- **The layout is written twice.** In `terrain.wesl` (`fields_at`) and in
  `timefly_core::landuse::parcels`, with the same constants and seeds
  (`the_shader_lays_out_the_same_parcels` checks the shader's text). Trees and shrubs stand in
  no farmed strip; the wild strips keep `(1 − clearing) / (1 − farmed)` of their density, so over
  many strips the plants still keep `1 − clearing` (`trees_stay_off_farmed_parcels`,
  `cleared_land_has_fewer_trees`). The painted forest follows them: none on a farmed strip, and
  on a wild one enough to match. Where a wild strip meets a farmed one, the wood stops at a
  ragged line about 12 m (0 to 24 m) inside it, wandering every 30 m or so, with grass out to
  the field; between two wild strips it runs on unbroken. (A wood that thinned to bare soil
  over its last 12 m showed a dark rim like a ditch.) Trees and shrubs keep out of that grass
  (`parcels::in_wood_margin`, `trees_stay_out_of_the_woods_grass_margin`), and the rest of the
  wild ground carries the margin's share of the wood (`parcels::wood_margin_share`), so the
  totals still follow the clearing. The margin needs a wood to stop: it fades in over a canopy
  cover of 0.1 to 0.4, so open country gets no pale halo round its fields (bug shots of Harappa
  and Finland, 2026-12-04).
- **Unknown land use** (no HYDE value, a step not loaded, before 10,000 BCE) changes nothing,
  in the paint as in the plants.

### Goldens

No region golden changes: the goldens pin the generated fields, and this change is all in the
paint and the plants' thinning.

### Renders

Rendered on the owner's Mac (Apple GPU, debug build, `examples/region_tour.rs`, 1600 × 900) on
2026-12-03, before on main and after on this branch. The images are on that Mac in
`.superpowers/renders/landuse/` (`before/`, `after/`, `after2/`, `after3/`), not in the
repository:

| Scene | Where and when | Camera |
|---|---|---|
| `europe` | 48.30° N 1.70° E (Beauce, south-west of Paris), today | 600 m, high and shaded |
| `europe-low` | the same | 120 m, shaded |
| `europe-eye` | the same | 25 m, shaded |
| `amazon` | 10.0° S 62.5° W (Rondônia), today | 1,500 m |
| `indus` | Mohenjo-daro, 2260 BCE | 600 m |
| `indus-27ce` | Mohenjo-daro, 27 CE | 600 m |
| `iceage` | 48.30° N 1.70° E, 21,000 years ago | 1,500 m |

The farmed scenes changed a lot: Beauce and Rondônia are patchworks of fields. The ice age and
the Indus at 2260 BCE barely changed, since HYDE has no cropland there yet (R22). The first
after set had three faults, fixed in the later sets: conifers stood in the middle of the fields
(the trees were thinned evenly, not by strip), a straight seam ran where two blocks met, and
then each wood stood on a hard-edged dark rectangle (the paint still thinned the forest evenly
while the trees had moved into the wild strips).

### Benches

Not run here: the cloud has software Vulkan only, and the Mac renders were debug builds. The
paint adds one texture read and the parcel hash per terrain pixel. The region and low-flight
benches, native and web, run at the playtest; if a gate fails there, fade the parcels out
nearer the camera first.
