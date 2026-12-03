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
`u8` channels (4.1 MB raw) compressed with zstd. The 27 steps total **5,530,945 bytes (5.5 MB)**;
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
| 1500AD | 526 | 290,654 |
| 1600AD | 426 | 290,193 |
| 1900AD | 126 | 440,955 |
| 1950AD | 76 | 479,070 |
| 2023AD | 3 | 521,495 |

## What HYDE says of the slice

Round Mohenjo-daro HYDE has about 3 people per km² in 2000 BCE, spread evenly, and its cropland
there is zero until about 2000 BCE, when a few cells to the north show some. Read as is, the Indus
plain at 2260 BCE would hold hamlets, not villages and towns, so settlements floor HYDE's density
where people farm (ruling R22). By 1 CE HYDE farms a fifth of the land round the city, and by
2023 nearly all of it.
