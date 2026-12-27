# Worldwide Offshore Oil & Gas Platforms

This directory holds Time Fly's dated global table of offshore oil and gas platforms (`rigs.json`),
its curated rest-of-world supplement (`curated_offshore.json`), and its shoreline offset table
(`moved.json`).

The game reads these files in `timefly_core::landmarks::oil_rigs` as uncaptioned generic entries
(`GENERIC_RANK = 0`, group `oil_rigs`). Bespoke named historical oil landmarks in
`data/landmarks/landmarks.json` (`drake-well`, `spindletop`, `summerland-oil-field`, `bibi-heybat`,
`neft-dashlari`, `ship-shoal-32`, `ekofisk`, `troll-a`, `hibernia`, `thunder-horse`) take priority
via `covered_by`.

## Files

| File | Description | Source & Licence |
| --- | --- | --- |
| `rigs.json` | 3,239 deduplicated, dated offshore platforms (512 KB) | Combined output of `tools/bakers/bake_oil_rigs.py` |
| `curated_offshore.json` | 142 major platforms outside BOEM/OSPAR coverage (Persian Gulf, Caspian, Lake Maracaibo, Brazil, West Africa, SE Asia, Australia, East Asia, Sakhalin, Atlantic Canada, US Pacific & Alaska) | Public operator disclosures and historical literature; CC0 1.0 |
| `moved.json` | Optional `[east_m, north_m]` offsets for nearshore rigs placed on the wrong side of the drawn shoreline | Derived from the game's coastline checks; CC0 1.0 |

## Upstream Registry Sources

- **BOEM Data Center Platform Structures** (`PlatStrucRawData.zip`, 7,083 raw rows): US Public
  Domain. Gulf of Mexico install/removal dates, water depths, and structure types.
- **EMODnet Human Activities / OSPAR Inventory of Offshore Installations** (1,116 raw surface
  rows): CC0 1.0. North-East Atlantic / Frangistan platform categories, water depths, and dates.
  Note: EMODnet WFS 1.1.0 returns `the_geom` as `POINT (lat lon)` (latitude first).
- **Norwegian Offshore Directorate (SODIR) Factpages** (`facility_fixed`, 157 raw offshore surface
  rows): Norwegian Licence for Open Government Data (NLOD, compatible with CC BY 4.0). Preferred
  over EMODnet duplicates within 250 m for startup/removal dates and concrete GBS vs steel jacket
  classification.

## Thinning & Deduplication

- Platforms within 250 m across sources merge by priority (`curated` > `sodir` > `boem` > `emodnet`).
- In dense shallow shelves, small caissons/well protectors (size 1) use a 4.5 km thinning radius and
  medium platforms (size 2) use a 1.2 km radius, while major complexes (size 3), concrete GBS units,
  and deepwater floating rigs use 350 m. This keeps peak density at 46 platforms per 0.25° box.

## Reproduction

```sh
python3 tools/bakers/bake_oil_rigs.py --raw-dir /tmp/oil_raw --fetch
python3 -m unittest tools/bakers/test_bake_oil_rigs.py
```
