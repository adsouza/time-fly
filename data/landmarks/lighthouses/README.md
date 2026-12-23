# Lights of England and Wales

Two separate databases, each under its source's licence. Neither is covered by the game's AGPL.
The game loads them as data files and joins them at run time (`timefly_core::landmarks::lighthouses`).
The [baker](../../../tools/bakers/bake_lighthouses.py) writes both.
A third small table, `moved.json`, is worked out from them and the game's own shore.

| File | Holds | Source and licence |
|---|---|---|
| `lights.json` | 578 lighthouses, harbour lights and lightships, with the number of lights at each date | Oliver Buxton-Dunn, Eduard Alvarez-Palau, Dan Bogart and Leigh Shaw-Taylor (2020), [Historical light aids to navigation 1514–1911](https://reshare.ukdataservice.ac.uk/854522/), UK Data Service, [doi:10.5255/UKDA-SN-854172](https://doi.org/10.5255/UKDA-SN-854172). [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/); this corrected copy is under the same licence |
| `standing.json` | The lighthouses and light vessels mapped today near those stations, and which stations stand off the mapped shore | © [OpenStreetMap contributors](https://www.openstreetmap.org/copyright), December 2026; the shore via [Overture Maps](https://overturemaps.org), release 2026-11-18.0. [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/) |
| `moved.json` | How far (metres east and north) the game draws a light from its true place, for the lights its own shoreline would put on the wrong side | Worked out by the [`rewrite_the_lighthouse_moves` test](../../../crates/timefly_worldgen/tests/real_bake_region/lighthouse_shores.rs) from `at_sea` and the ground the game draws, part of which is © OpenStreetMap contributors. ODbL 1.0 |

**Non-commercial use only** for `lights.json`. Anyone who sells the game must leave that file out.

## Fields of `lights.json`

| Field | Meaning |
|---|---|
| `id`, `name` | The survey's name for the light, spelling included. The game never shows it |
| `style` | `tower`, `harbour` (on a pier, dock or river bank) or `lightship`. Judged by the baker from the name, age and range |
| `anchor` | `[lat, lon]` |
| `lights` | How many lights it showed by the records of 1514 and before, 1693, 1753, 1831, 1851 and 1911 |
| `range_nmi` | How far it was seen, in nautical miles, by the lists of 1831, 1851 and 1911. No other date has one |
| `lantern_ft` | The lantern's height **above the sea** in 1831, in feet. It is not the tower's height: on a cliff most of it is the cliff ([data dictionary](https://pmc.ncbi.nlm.nih.gov/articles/PMC7369582/)) |
| `built` | The first year of building on record |

## How the game reads them

- Each stop takes the count of the nearest date. `built` dates a light more closely where it falls
  between the date before and the first one that counts it.
- Towers are generic. Their style follows the date: a stone turret, a tower with an open coal fire
  or one with a glazed lantern. `lantern_ft` only helps to place the lantern over the drawn ground.
- At most three towers are drawn at a station, 44 m apart. The survey gives one position for all.
- The survey ends in 1911. A tower stands after that if OpenStreetMap maps a lighthouse within
  200 m today (10 km for a lightship, since they moved with their shoals). The rest go in 1960.
  **That year is an assumption**, so 1929 and 1950 still show every light of 1911.
- A tower put out before 1911 that is mapped today stays standing.
- **Placed by the game's shore.** The game's shoreline is coarser than the real one. It leaves out
  the tip of a headland, or runs seaward of a cliff, so about 200 lights fell on the wrong side of
  it: North Foreland stood in the sea and Beachy Head on dry land. `at_sea` in `standing.json` lists
  the stations that really stand off the shore: on a pier, a spit under 60 m wide or an island under
  0.5 km². A light on the wrong side is moved to the nearest place on its own side, at most
  3.5 km for a headland's tower (Walney's moves farthest) and 1 km for a harbour's. Fifteen
  stay where they are, mostly in docks and rivers the game doesn't draw. The moves are in
  `moved.json`.
  - The side is read from the ground that regions draw, not from the surveyed coastline: under a
    cliff, regions keep high ground dry against the survey. Placed by the survey, 57 lights still
    stood wrong, Beachy Head among them.
  - After a change to the shore or the lights, rewrite the file. It takes about five minutes and
    needs the real bake and climate:
    `cargo test -p timefly_worldgen --test real_bake_region rewrite_the_lighthouse_moves -- --ignored --nocapture`.
    CI checks the lights round the Strait of Dover
    (`lighthouses_stand_on_their_own_side_of_the_drawn_shore`).

## Corrections to the survey

- **All positions.** The survey's grid coordinates were made from WGS84 ones without changing the
  datum. Read as true grid references they fall about 100 m north-west of the lighthouses. Undone
  the same way they fall within about 8 m.
- **Misplaced lights.** `MOVED` in the baker lists each with its reason. The Nab and the Owers
  lightships had lost a minus sign and lay off Kent. Leasowe, the Casquets, Chicken Rock
  and others were 0.3–2 km from towers that still stand.
- **Left out.** `DROPPED` lists four lit buoys, two repeats and five lights with a wrong position
  and no better one. Five more rows never have a light.
- **Joined.** Stations within 25 m of each other are one. Towers replace the lightships they
  relieved at Plymouth breakwater (1844) and the Gunfleet (1850).
