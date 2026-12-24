# Dated industrial sites and ports

[Fetch the OpenHistoricalMap packs](../../historical/) for offline use and tests.

Time Fly uses the worldwide 2026-12-11 OpenHistoricalMap planet for mines, quarries, mills, factories, industrial yards, shipyards, ports, docks and piers. Coverage follows dated features recorded by contributors. [Planet snapshot](https://planet.openhistoricalmap.org/planet/planet-261211_0000.osm.pbf) · [Worldwide audit](audit.json) · [OpenHistoricalMap test feature exclusions](../../README.md#openhistoricalmap-test-features)

| Disposition | OHM elements |
| --- | ---: |
| Added geometry covering at least part of the documented lifetime | 7,741 |
| Reused a surveyed building throughout the documented lifetime | 11,126 |
| Reused a related industrial feature throughout | 15 |
| Skipped | 7,423 |
| Worldwide candidates | 26,305 |

Of the skipped records, 5,434 were undated, 1,045 had empty or reversed intervals, 521 had unresolved dates, 326 had unknown starts, 85 had arbitrary dates, 10 had missing or invalid geometry and 2 had unsupported licences. The import links 2,267 records to sites. The audit also counts retained elements by use. One element can have multiple stages or use a surveyed building for just part of its lifetime. [Feature ledger](https://github.com/adsouza/time-fly-data/blob/main/sources/historical/industry/sources.jsonl.gz) · [Skip ledger](skipped.jsonl.gz)

## Time and identity

Intervals include the start and exclude the end. The bake preserves fractional years for month and day precision. For a range of possible starts it uses the latest start, and for a range of possible ends it uses the earliest end. Approximate years use their nominal year and keep the original uncertainty tags. A dated observation with no usable establishment date supports its observation period, or the interval from observation to a documented end. A start without an end runs to the end of the pinned 2026 snapshot year. An end alone supplies no earlier occupation.

A dated closure splits an operating stage from the surviving disused structure. A recorded demolition ends its geometry. Disuse without a separate transition date uses a muted model and supplies no operating berth during that record. The original tags remain available to distinguish a documented transition from an unknown one. A record ending removes that record's contribution. Another separately dated use or building can survive on the same land.

Explicit relation membership and containment in the smallest overlapping dated yard connect structures to a site. Buildings, shafts and waterfronts keep independent geometry and dates. Label nodes with a matching name or Wikidata identity inside a mapped outline share that outline for overlapping years. Building matches use the shipped survey's final footprints, including its outline and part links. A time-limited style override lets the building keep its measured footprint, holes, height and roof. Curated landmark models take precedence.

## Flight behavior

Mills, shaft headframes and factories use measured dimensions when available. Windmills have sails and watermills have a wheel. Regional building materials and pitched roofs supply fallbacks, with brick for later factories. A point without a mapped outline gets a schematic footprint. Quarry and industrial parcels follow the terrain. Buildings and parcels reserve the same geometry for procedural building and vegetation placement, including holes.

From 1800 CE, active industrial parcels can use the settlement kit's brick factory hall, with a glazed sawtooth roof and chimney. A city district uses one hall per eligible street block with room for a loading yard. Towns without block layouts use their individual building plots. The full plot must fit inside the industrial perimeter and clear courtyard holes. Surveyed buildings, roads, water and curated landmarks retain their placement priority. The same kit represents an active factory known only from a point, using its recorded dimensions when available. [Factory flights](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/settlements/factory-kit.jpg)

Piers retain mapped polygons or use the width of the mapped centreline. A centreline without a width uses four metres. Port and pier edges are sampled against the selected region's drawn water. A berth needs both land and navigable water within 80 metres of an edge sample. The existing harbour system selects vessels from dated routes, checks depth, hull clearance and ice, and keeps berths clear of other vessels. Mapped berths stay within 120 metres of the matched shore. A water basin leaves its surface to the hydrology. A pier whose outline lies wholly in the drawn water runs on at its own width to the drawn shore where that is within 150 metres. A pier with no matching shoreline supplies neither a deck nor a berth. This matters where the regional coastline is coarser than a historic wharf. Where the index has no hits the game uses its existing settlement and harbour behavior.

## Reproduction and attribution

Install the osmium CLI (the published bake used 1.19.1) and uv. The baker verifies SHA-256 `4198aff94224f345636dfb323594f564291e06b545d1c319b32d69744ef70793` and reads local `ohm-buildings/*.ohb` packs under `crates/timefly/assets/`. Fetch the pinned survey before baking or use the [building packs](../../landmarks/ohm/) you just rebuilt. Publish both layers together using the [historical survey guide](../../historical/README.md#publishing-new-geometry).

```sh
uv run tools/bakers/bake_ohm_industry.py planet-261211_0000.osm.pbf
uv run --with osmium==4.4.0 --with shapely==2.2.0 --with numpy==2.5.5 --with zstandard==0.25.0 \
  python -m unittest discover -s packaging -p test_bake_ohm_industry.py
cargo test -p timefly_core --lib mapped_port_requires
cargo test -p timefly --lib industrial_features_close
```

The 46 geographic bundles contain 1,452 independently compressed frames. The index holds geographic and temporal bounds. Each source ledger row stores the feature key, site key, stages, matching intervals and target keys, and original OHM tags. Keys encode four times the OHM ID plus 0 for a node, 1 for a way or 2 for a relation. The member ledger records relation roles and tagged ways contributing geometry. [Source ledger](https://github.com/adsouza/time-fly-data/blob/main/sources/historical/industry/sources.jsonl.gz) · [Member ledger](members.jsonl.gz)

Map data courtesy of OpenHistoricalMap contributors. The default dedication is CC0. The ledger retains individual licences, including Public Domain, CC BY, CC BY-SA and ODbL, and the original attribution for each adapted feature. Source and member credits ship with the data on Linux and the web. [OHM copyright](https://www.openhistoricalmap.org/copyright) · [CC BY](https://creativecommons.org/licenses/by/4.0/) · [CC BY-SA](https://creativecommons.org/licenses/by-sa/4.0/) · [ODbL](https://opendatacommons.org/licenses/odbl/1-0/)

## In-game checks

The paired flights use the same position, heading, pitch and altitude on either side of each end date. Greengates Quarry in England occupies its mapped basalt workings in 1916 and the underlying land cover returns in 1918. At Holt's Wharf on the Kowloon waterfront, the 1970 pier outline passes the dated shore check. Its industrial deck and berth eligibility end in 1971. Neighbouring dated buildings and routes keep their independent lifetimes. [Greengates Quarry](https://www.openhistoricalmap.org/way/201258989) · [Holt's Wharf](https://www.openhistoricalmap.org/way/198660400)

The two controls show Honuapo Wharf in 1945, where the game's terrain is dry at the mapped pier, and Viti Levu in 1750, where the industrial index returns no nearby features. The flights wait for the selected year's hydrology. [In-game captures](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/settlements/ohm-industry.jpg)
