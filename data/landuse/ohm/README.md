# Historical land use

Dated OpenHistoricalMap polygons supply land cover within the 300 km flight region. Where multiple observations apply, the smallest mapped polygon feature takes priority. Equal areas use the most recent start, then the lowest encoded OHM identity. Inner rings remain holes. In a hole, outside all polygons, or between documented uses, the game reads its usual HYDE, KK09 and procedural cover. Surveyed land does not change population estimates or terrain height. One outline is skipped where the game reads the table (`SHEET_COVERS` in `timefly_worldgen`'s `generate/survey.rs`): Toronto's fire insurance plans of 1890, which mark the ground the sheets took in, ravines included, and not what was built.

## Worldwide coverage

Of 148,774 candidate elements, 96,178 contribute polygons during at least part of their lifetime, 181 reuse another observation throughout, and 52,415 are excluded. The compressed runtime table is 9,699,953 bytes. Native packages embed it. Web builds fetch it once with the other versioned data tables. Region generation inflates geographic frames whose bounds and dates intersect the flight and builds one index used by terrain shading, vegetation and settlement placement. [Worldwide audit](audit.json) · [OpenHistoricalMap test feature exclusions](../../README.md#openhistoricalmap-test-features)

| Cover | Included | Merged |
| --- | ---: | ---: |
| Woodland | 2,018 | 2 |
| Growing crops | 7,418 | 1 |
| Open ground and pasture | 10,928 | 83 |
| Parks, gardens and cemeteries | 17,417 | 56 |
| Built-up land | 58,397 | 39 |

The exclusion counts are 35,144 undated, 9,499 unclassified land use, 3,690 empty or reversed, 1,846 unknown start, 917 arbitrary date, 685 unresolved date, 386 no polygon, 140 missing or invalid polygon, 77 unsupported early start, 23 unsupported licence, 5 unknown closure, 3 invalid quantized polygon. The scan considers land-use and land-cover tags, woodland and open vegetation, park and recreation tags, and former land uses. Administrative boundaries and place names alone do not establish built-up ground. Reservoirs, rail infrastructure and ambiguous designations such as military or conservation land do not establish terrestrial cover either. Independently dated industrial surfaces, structures and waterways have their own surveys.

Fields use the game's crop rows, open land uses its pasture paint, and woodland uses its canopy and tree placement. Parks, gardens and cemeteries use a schematic 65% open share where tree cover is unspecified. Urban parcels use city roofscape and allow procedural buildings. Open parcels exclude generated houses. Recorded building geometry, water, terrain suitability and the existing climate and era rules still govern the scene.

## Dates and geometry

The snapshot is the worldwide **2026-12-11** OHM planet. A start is inclusive and an end is exclusive. Month and day dates retain fractional years. Approximate single dates use the tagged nominal date. For uncertain ranges the bake uses the latest possible start or earliest possible end. A documented start without a known end runs through the snapshot year. A closure or removal ends the use. A lone end supplies no start. A source or survey observation can support its stated year, month or day, or the interval from that observation to a recorded end. The original tags retain the uncertainty. Three repeated deep-past placeholders in this snapshot require independent dating evidence. [Pinned source](https://planet.openhistoricalmap.org/planet/planet-261211_0000.osm.pbf)

The bake simplifies boundaries with topology preservation at 0.000003 degrees, splits date-line crossings and quantizes vertices to millionths of a degree. Constrained triangles preserve multipolygon components and holes. A tagged outer way defers to a same-use relation only during their shared interval. Identical geometry, use and emitted dates share one observation. Independent or partially overlapping observations retain their source identities.

The source ledger stores the encoded OHM identity, cover, original interval, disposition, emitted intervals, related identities, member roles, original tags and priority rank. A runtime row carries that rank. The identity is four times the element ID plus 0 for a node, 1 for a way or 2 for a relation. The member ledger retains original attribution tags on component ways. The skip ledger retains source tags and the reason for each exclusion. [Feature ledger](https://github.com/adsouza/time-fly-data/blob/main/sources/historical/landuse/sources.jsonl.gz) · [Member credits](members.jsonl.gz) · [Skip ledger](https://github.com/adsouza/time-fly-data/blob/main/sources/historical/landuse/skipped.jsonl.gz)

## Flight verification

At 46.800977° N, 17.184540° E in Hungary, the Alsó cser woodland ends and Közép dűlő cropland begins in 1830. At 37.470130° N, 122.179633° W in Atherton, California, the Linden Towers Estate fields give way to the Lindenwood residential subdivision in 1936. Tests sample both transitions from adjoining region frames. In inland Viti Levu, Fiji (17.720° S, 178.008° E, 1750), the survey contributes no polygons. The comparison includes the same flight on the parent build. [In-game flights](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/settlements/ohm-landuse.jpg)

## Reproduction and attribution

Run from the repository root with osmium CLI and uv installed. The importer verifies SHA-256 `4198aff94224f345636dfb323594f564291e06b545d1c319b32d69744ef70793` before processing the planet.

```sh
uv run tools/bakers/bake_ohm_landuse.py planet-261211_0000.osm.pbf
```

Land-use boundaries and source metadata are courtesy of OpenHistoricalMap contributors. The database is CC0 by default. Feature-specific terms, including CC BY, CC BY-SA, ODbL and dl-de/by-2-0, and original credits travel with the derived data. Includes National Library of Scotland material reproduced with its permission. Time Fly selects dated uses, reconciles duplicates, simplifies, quantizes and triangulates boundaries. [OHM copyright and contributors](https://www.openhistoricalmap.org/copyright) · [In-game credits](../../../crates/timefly/assets/credits.txt)
