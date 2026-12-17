# Metro flight and settlement baseline

The [fixture](approaches.json) lists the **surveyed cities**: the 101 requested metros outside London, plus Moscow and St. Petersburg, 103 metros in all. With [London](atlas/historical/london-approach.json) that makes 104 surveyed cities and 109 surveyed centres, because Futian and Luohu, San Francisco, Oakland and San Jose, and Osaka, Kyoto and Kobe each have their own. Each centre has real buildings and streets at Present (see the Overture survey below) and a fixed flight approach that looks towards a named feature from 1.6 km away at 800 m above ground. Coordinates are latitude and longitude in degrees, headings are clockwise from north. Each target and open-space probe links to the geographic reference used to place it. These references establish location. A present-day feature can be absent at an earlier stop.

The [historical metro survey](atlas/historical/README.md) includes London, the two Russian metros and the OpenHistoricalMap import. It covers all 53 playable stops.

The [street-layout audit](streets/README.md) measures the mapped road geometry at the same 109 surveyed centres and city cores across all 53 stops. It includes paired 1929 and present-day street maps and matched flights.

The [Present-day Overture survey](../../../data/buildings/modern/README.md) covers all 109 surveyed-city windows, including London, plus [116 additional districts](../../../data/buildings/modern/districts.json), [682 model surveys](../../../data/buildings/modern/README.md#model-coverage), [130 travel surveys](../../../data/buildings/modern/travel.json), [six natural site surveys](../../../data/buildings/modern/natural.json) [11 neighbourhood surveys](../../../data/buildings/modern/neighbourhoods.json) and [31 city gap surveys](../../../data/buildings/modern/city-gaps.json). The [street measurements](streets/districts.csv) use the same district boundaries, with 116 squares of 10 km × 10 km. The building [audit](../../../data/buildings/modern/audit.json) gives the building count and the number of volumes by height source in each window.

## Cable transport

The [present-day cable transport audit](cable-coverage.csv) finds a visible
section within 25 km of a core in 47 of the 104 metros, including 24 within
5 km. Ground systems reach 23 metros and aerial systems reach 35. Eleven
have both. Multi-core metros count each database record once. Parallel
alignments and sections of one line can be separate records. This measures
proximity to mapped service, including tourist lifts. It cannot establish
which real-world systems are absent. The in-game drawing radius is smaller.

From the repository root, run `python3 tools/dev/cable-coverage.py > docs/testing/metros/cable-coverage.csv`.
Pass `--cities` for a separate report on the 1,496 recorded city sites used
by the modern footprint bake, excluding supplementary coverage anchors.
Distances are local straight-line estimates to visible segments.

## Reproduce a flight or audit

Use the [offline setup](../../../README.md#run-from-source) for captures, including all three survey fetches. The native tour reads installed packs. Run these commands from the game root.

```sh
mkdir -p /tmp/metro-shots
python3 tools/dev/metro-flights.py /tmp/metro-shots --metros chicago shenzhen --years 1929 1991 2026 > /tmp/metro.batch
cargo run --locked -p timefly --example region_tour -- --batch /tmp/metro.batch
cargo run --locked -p timefly_core --example metro_audit > /tmp/metro.jsonl
# Read the original integration baseline separately for comparison.
gzip -dc docs/testing/metros/baseline-064a55c0.jsonl.gz > /tmp/metro-baseline.jsonl
```

Omit the metro selector for all 108 routes. Compare images at matching coordinates, heading, viewport and year. Generated routes use `--require-water`. The flight waits for a complete terrain build with its own era’s hydrology. Missing terrain tiles and a pass that cannot recover produce a failed shot.

For a regional PR, use the [browser measurement recipe](browser-measurement.md) to compare download size, cold startup and in-flight frame times.

## What the integration build shows

The [compressed baseline](baseline-064a55c0.jsonl.gz) records the shipped data at `064a55c0`, after the skyline pilot and the merger of PRs #453, #455 and #456. OpenHistoricalMap settlement import #187 remained open. The [Russian extension](moscow-petersburg.md) adds 106 rows from its own integration point. The original 5,618 JSON lines include deep-time stops with empty catalogues. Each centre uses the radius in the fixture. Neighbours can appear in more than one search. Check the record location before assigning it to a particular city.

| Playable year | Centres with eligible historical population fabric | Centres with active documented sites |
| --- | ---: | ---: |
| 26 | 8 | 25 |
| 1026 | 12 | 5 |
| 1526 | 29 | 6 |
| 1776 | 57 | 6 |
| 1929 | 99 | 3 |

Historical fabric eligibility uses the game's population threshold, occupational exceptions and suppression of duplicate documented sites. Terrain and collision fitting can reduce what is drawn. City entries label an observation, interpolation, held observation or modeled lead-in. Documented hectares may be estimates, especially the one-hectare Pleiades default. Traced walls, standing landmark stages and catalogued ports have separate fields.

| Playable year | GHSL source epoch | Built core probes | Built open-space probes |
| --- | --- | ---: | ---: |
| 1991 | 1990 | 97/106 | 36/106 |
| Present (2026) | 2020 | 103/106 | 43/106 |

A positive probe lists every overlapping source grid with built surface in the exact cell. The record also distinguishes an empty cell from a point outside every grid. These counts differ from the original nearby-built-cell search. The present-day cores of Dongguan, Bengaluru and Tokyo fall on empty or uncovered cells. Midpoints test the separation of component centres and of metros within 65 km. Squares, playing fields and waterfront parks can share coarse cells with buildings. Use the matched flight to assess the visible result.

At the Brasília 1929 approach (−15.794°, −47.930°), a cold entry waited 3,372 ms for hydrology. A nearby entry and the return both waited 0 ms. All three had terrain tiles and historical hydrology. The earlier 20-second timeout did not recur in this run.

A later matched flight at Nantou reproduced the deadline. The continental pass finished in 21.16 s, after generation had already accepted a dry grid. Normal flight now requests a replacement around the player when that pass becomes available. A focused navigation test covers the same-year request and retained height. With strict capture enabled, Brasília’s 1929 cold/nearby/return series completed with hydrology on all three entries (4,728 ms, 0 ms, 0 ms).

The [surveyed-city atlas](atlas/README.md) pairs a native flight with a measured footprint and height map at all 106 component centres.
