# OpenHistoricalMap surface waterways

Time Fly reads the December 11, 2026 worldwide OHM planet. The 3,624,855-byte water table ships with the native game and is fetched once at web startup. The 739 geographic frames decompress independently when a region and its calendar year intersect them. [Planet snapshot](https://planet.openhistoricalmap.org/planet/planet-261211_0000.osm.pbf) · [Import script](../../../tools/bakers/bake_ohm_waterways.py) · [OpenHistoricalMap test feature exclusions](../../README.md#openhistoricalmap-test-features)

## Worldwide audit

| Disposition | Source records |
| --- | ---: |
| Mapped features or dated stages | 29,992 |
| Merged | 81 |
| Skipped | 999,772 |
| Candidates | 1,029,845 |

The table contains 2,271 canals, 787 dams, 94 weirs, 872 reservoirs, 2,971 river centerlines, 20,095 streams and 2,902 bank or channel outlines. 54 records fall entirely within protected surveys, 14 relations are represented by their dated member ways, and 13 records duplicate geometry with the same class, width and dates. The largest exclusion is 989,051 undated records. Other exclusions include missing starts, uncertain closure, tunnels, unresolved seasonal flow, unusable geometry and unsupported licences. [Counts by reason and paired diversions](audit.json)

## Time and geometry

New York's High Bridge (way 198423847) is mapped as a canal but carried water mains inside the bridge. The game leaves it out, and so will the next bake.

Each feature uses a half-open interval in Gregorian calendar years. Opening day is included and closing day is excluded. Month and day precision are retained. An EDTF endpoint range uses its inner bound. Single approximate dates use the tagged estimate and keep its qualifiers in the ledger. An unclosed active feature extends through the pinned snapshot year. A closure alone supplies no opening date. A dated survey, source date or single EDTF observation can establish a bounded observation period. An arbitrary start without better evidence, or an abandoned course without a closure, stays out. Source dates and literals such as year zero reflect the mapper's evidence and can be uncertain.

Full member geometry supplies channels, reservoir outlines and holes. Waterway relations use their member ways and yield to independently dated members. Lines simplify to 0.00004 degrees and coordinates round to 0.00001 degrees. Features crossing the date line are split at the meridian. Lines crossing both sides of a region survive projection even with no vertex inside. Water follows the mapped width when supplied. Otherwise the display widths are 35 m for rivers, 4 m for streams, 12 m for canals, 10 m for dams and 5 m for weirs.

Canal and river ribbons share the terrain water field read by water rendering, crossings and ship fitting. The works index reserves the channel and banks for vegetation and buildings. Actual ship traffic requires an independently defined vessel route. Dams, weirs and explicit boat prohibitions split a route into the reaches its hull can travel. Dam points and crests reserve and mark ground. Only a mapped water polygon can impound a basin. Reservoirs use their tagged elevation or the terrain at their mapped shoreline. Shoreline precision depends on the region grid. Dated extents are regenerated at each snapshot, so a former reservoir stops contributing when its interval ends. For example, Tiffany Pond ends with the 2017 Tack Factory Dam removal. [Massachusetts Division of Ecological Restoration](https://www.mass.gov/info-details/tack-factory-dam-removal-third-herring-brook-restoration)

The baker clips imported canals and river geometry at curated canal corridors and surveyed river corrections. Existing wet channels and lakes retain priority when grading intersecting ribbons. The generated reservoir maps protect their independently dated fills and water levels. A bank finer than a terrain texel yields to the existing river ribbon at that cell. Eight pairs of consecutive OHM reaches share a name and both endpoints. During each recorded interval, only its course is added. The other course can clear an aligned baseline ribbon inside its displaced corridor. Common junctions, crossing tributaries and standing water are preserved. The pinned archive has no geometry within 0.1 degrees of the four curated Ravi, Indus, Hakra and Chautang courses during their historical intervals. Where no dated feature applies the base hydrology supplies the world.

## In-game comparisons

| Location | Years | Mapped change |
| --- | --- | --- |
| Hagneck Canal, Switzerland | 1877 and 1879 | The 50 m channel opens on August 16, 1878 in OHM way 26659117. |
| Puddingstone Reservoir, California | 1927 and 1929 | Way 201477660 supplies the impoundment outline from January 1928. |
| Durme, Belgium | 1930 and 1932 | The bend in way 198817132 is replaced by way 198817133 in 1931. |

Each pair uses the same camera and flight settings on either side of the change. [Six in-game views](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/rivers/ohm-waterways.jpg)

The `region_tour` shaded flights use 960x600, heading 0, pitch -50, render scale 1 and `--require-water`. The latitude/longitude, years before 2026 and height above ground follow.

| Location | Camera | Ages | Height |
| --- | --- | --- | ---: |
| Hagneck | 47.0425, 7.21675 | 149, 147 | 480 m |
| Puddingstone | 34.0713, -117.805 | 99, 97 | 1,950 m |
| Durme | 51.0931, 4.110 | 96, 94 | 1,450 m |

## Reproduce and trace

Install uv and the osmium CLI. The baker verifies the planet SHA-256 before extracting features. The published bake used osmium 1.19.1.

```sh
curl --fail --location --remote-name https://planet.openhistoricalmap.org/planet/planet-261211_0000.osm.pbf
uv run tools/bakers/bake_ohm_waterways.py planet-261211_0000.osm.pbf
uv run --with osmium==4.4.0 --with shapely==2.2.0 --with numpy==2.5.5 --with zstandard==0.25.0 \
  python -m unittest discover -s packaging -p test_bake_ohm_waterways.py
cargo test -p timefly_core --lib waterways
```

The archive begins with a little-endian u32 JSON index length followed by the index and concatenated Zstandard frames. Each index entry gives west, south, east, north, earliest start, latest end, byte offset and byte length. Each row carries its OHM element ID, class, interval, width, geometry type, paths in integer longitude/latitude units optional elevation and the explicit boat prohibition flag. IDs begin with n, w or r for node, way or relation.

The source ledger records the ID, disposition, duplicate target if any, contributing member way IDs and original tags. Early exclusions carry their ID and reason in a separate ledger. Retained additional member tags are distributed alongside the source ledger. Original source, licence, contributor, credit and attribution tags remain available by ID. [Source ledger](https://github.com/adsouza/time-fly-data/blob/main/sources/historical/waterways/sources.jsonl.gz) · [Member tags](members.jsonl.gz) · [Early exclusions](https://github.com/adsouza/time-fly-data/blob/main/sources/historical/waterways/excluded.jsonl.gz)

Map data courtesy of OpenHistoricalMap contributors, CC0 by default. Individual CC BY, CC BY-SA and ODbL terms apply to the corresponding adapted data. This import simplifies geometry, reconciles duplicate geometry and selects dated stages. National Library of Scotland material is reproduced with its permission. The protected canal and river corridors use the game's separate OpenStreetMap-derived surveys, © OpenStreetMap contributors, ODbL. [OHM copyright](https://www.openhistoricalmap.org/copyright) · [OpenStreetMap copyright](https://www.openstreetmap.org/copyright) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) · [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) · [ODbL](https://opendatacommons.org/licenses/odbl/1-0/)
