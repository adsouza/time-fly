# Historical metro flight survey

The survey includes all 102 metros in the original list, plus Moscow and St. Petersburg. Shenzhen, the San Francisco Bay Area and Keihanshin each have separate component approaches. London has an additional camera near Bank. This gives 109 approaches across 104 metros. The [shipped catalogue snapshot](catalogue.jsonl.gz) contains all 5,777 approach and playable-stop combinations at [game revision fcb63a4a](https://github.com/adsouza/time-fly/commit/fcb63a4a).

## How far back does the settlement evidence reach?

Each column counts approaches once. “Regional” means at least one eligible population centre, occupied documented site or active mapped settlement has its centre inside the fixture radius. That radius is 25 km for 106 approaches and 30–50 km for three. “Near core” applies the same test within 2 km of the modern centre. A single site can occur in more than one approach. A regional park, port or monument can also appear in a landscape with no named settlement in these three layers. [All 53 dates and layer counts](coverage.csv)

| Game stop | Regional settlement | Near modern core | Region with a standing landmark |
| --- | ---: | ---: | ---: |
| 1930 BCE | 6 | 1 | 3 |
| 420 BCE | 16 | 8 | 3 |
| 26 CE | 34 | 18 | 3 |
| 250 | 36 | 19 | 5 |
| 750 | 30 | 16 | 8 |
| 1026 | 34 | 22 | 9 |
| 1526 | 58 | 41 | 11 |
| 1776 | 86 | 73 | 14 |
| 1929 | 108 | 101 | 18 |

A low count for an ancient date can be historically appropriate. The clearest gaps are occupied places with independent evidence at that date. Conversely, a point for the wrong town can give a positive result. The modern game primarily uses GHSL built-surface cells. The cell at the modern core is built for 100 approaches in 1991 and 106 in Present. [Modern paired flights](../epochs/README.md)

## Independent location checks

For 23 selected settlements the [location comparison](location-checks.csv) gives the distance from the selected in-game centre to a separately published locality coordinate. All 23 are within 1.6 km. Examples include Golkonda and its fort (0.09 km), Thăng Long and the imperial citadel (0.26 km), and Lundenwic and Covent Garden (0.10 km). These comparisons test the district. They cannot establish the shape of a city, the density of its buildings or the dating of a surviving monument. Some catalogues can share underlying geographic sources. [Earlier historical accounts by centre](../../history.md)

## Data and attribution

The compressed JSON lines retain each city series and its population basis, occupied documented points, active mapped outlines (represented by their name, centre and OHM ID), standing landmark stages, traced walls, catalogued ports and the modern GHSL probes. The archive stores astronomical years. Year −419 is 420 BCE. The CSV leaves the GHSL column blank outside its two supported epochs.

For the base rows, append the [London fixture](london-approach.json) to the [existing approaches](../../approaches.json) and pass the resulting JSON path to the native audit example. The archive adds the active mapped centres from the baked OHM file. A mapped row has a non-null mask and satisfies `start <= year < end`. The game clips the geometry to terrain and resolves overlaps when rendering. [Settlement import, source ledger and attribution](../../../../../data/culture/sites/README.md#openhistoricalmap-settlements)

```sh
jq --slurpfile london docs/testing/metros/atlas/historical/london-approach.json \
  '. + $london' docs/testing/metros/approaches.json > /tmp/all-metros.json
cargo run --locked -p timefly_core --example metro_audit -- /tmp/all-metros.json > /tmp/metro-points.jsonl
```
