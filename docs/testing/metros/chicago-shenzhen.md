# Chicago and Shenzhen skyline pilot

The pilot covers the Loop and the south edge of River North in Chicago. In Shenzhen it covers Futian, a narrower strip through the intervening city and Luohu. Each building takes its position, orientation and approximate ground area from its footprint. The renderer groups the buildings into 400 m districts. Empty parts of the modern survey keep the underlying settlement generator from filling the river, parks and plazas with more buildings. Beyond the survey boundaries the existing city footprint continues.

The river flight exposed dry ground between the banks. The pilot draws the mapped Main Stem and the adjacent forks with the existing waterway renderer, using widths measured across the mapped water polygon. The modern engineered course starts in 1900, when the city reversed the river. The source geometry represents today's banks. [Illinois State Geological Survey, pp. 12 and 28](https://library.isgs.illinois.edu/Pubs/pdfs/guidebooks/guidebook-37.pdf) · [Chicago River Museum period maps](https://www.bridgehousemuseum.org/museum-exhibits-2)

## Reading the heights

The table counts present-day **building proxies**. A reported height is the height supplied with an Overture building. Its original source can be a survey or an estimate. Floor counts use 3.6 m per floor. A documented tower takes its published architectural height, rounded to a metre. Where a modern footprint lacks both height and floors, the bake samples the 2018 GHSL mean net building height at its centre. A positive raster value describes the surrounding roughly 100 m cell. One footprint falls back to 12 m. [Overture buildings](https://docs.overturemaps.org/guides/buildings/) · [European Commission GHS-BUILT-H R2023A](https://human-settlement.emergency.copernicus.eu/ghs_buH2023.php)

| Area | Buildings | Reported | From floors | Documented towers | 2018 cell mean | Default |
|---|---:|---:|---:|---:|---:|---:|
| Loop and River North | 1,157 | 78.5% | 7.5% | 0.4% | 13.6% | 0 |
| Futian | 758 | 7.5% | 15.0% | 0.3% | 77.2% | 0 |
| Between the centres | 2,754 | 1.5% | 6.5% | 0 | 92.1% | 0 |
| Luohu | 2,630 | 0.5% | 4.0% | 0.1% | 95.4% | 1 building |

Footprints under 36 m² are omitted. A proxy uses the orientation of the minimum rotated rectangle, shrunk to the polygon's area. An irregular footprint or a podium with setbacks therefore has a simpler silhouette in the game. Three Chicago controls use estimated tower widths where the source outlines the podium. The integer metre height preserves Ping An's 599 m profile.

## What stands at each stop

| Stop | Chicago | Shenzhen |
|---|---|---|
| 1929 | 246 buildings, including the Chicago Temple and the Morrison Hotel tower | No dated pilot towers |
| 1991 | 428 buildings, including Sears (now Willis), Aon and Chase. The Morrison has been demolished | Guomao in Luohu rises above the existing 1990-era urban fabric |
| Present | 1,157 buildings, including the Trump tower north of the river | 6,142 buildings. Ping An marks Futian. KK100 and Shun Hing mark Luohu |

Chicago dates come from municipal construction records joined to the 2026 Overture release. The intersection must cover more than 55% of **each** polygon to transfer a date or floor count. This recovers surviving buildings and misses many demolished ones. The separately reconstructed Morrison tower stood on the Chase block from 1925 until demolition in 1965. Its location within the block and its width are approximate. [Chicago Building Footprints](https://data.cityofchicago.org/Buildings/Building-Footprints/syp8-uezg) · [Preservation Chicago](https://www.preservationchicago.org/newsletters/2023-04/) · [Chicago Temple timeline](https://www.chicagotemple.org/wp-content/uploads/2024/02/The-Chicago-Temple-Timeline.pdf) · [Chicago tower catalogue](https://www.skyscrapercenter.com/city/chicago)

An undated current footprint first appears at the survey year, 2026. Earlier scenes keep the game's historical fabric around individually dated towers. The Shenzhen reconstruction distinguishes Guomao (1985), Shun Hing (1996), KK100 (2011) and Ping An's north and south towers (2017 and 2019). The 1929 control tests the absence of these later towers. Reconstruction of contemporary villages remains in the historical settlement review. [Historical Shenzhen tower sequence](https://english.scio.gov.cn/chinavoices/2020-08/07/content_76357687.htm) · [Guomao](https://www.xinhuanet.com/english/2018-05/01/c_137147991_6.htm) · [Aerial reference for the two centres](https://www.sz.gov.cn/en_szgov/news/latest/content/post_8033960.html) · [Ping An south tower](https://www.skyscrapercenter.com/building/ping-an-finance-center-south/5207)

## Reproduce the comparison

Regenerate from Overture release 2026-11-18.0, the Chicago municipal service and the JRC R2023A raster. A cache directory retains the raw inputs for repeat runs. The municipal service can change as the city updates its records.

```sh
uv run --script packaging/bake_skylines.py data/culture/skylines.json data/culture/skylines /tmp/skyline-inputs chicago-loop,shenzhen
cargo test --locked -p timefly_core --lib settlement::skyline
```

The matched native views use the `region_tour` example at 960 × 600, on integration commit `3b665ca3` and on the pilot. Use the same terrain, hydrology and railway assets for both runs.

| Approach | Latitude, longitude | Heading | Height above ground | Years |
|---|---|---:|---:|---|
| Chicago across Lake Michigan and the lakefront park | 41.8820, −87.6080 | 268° | 900 m | 1929, 1991, Present |
| Chicago River toward the Loop | 41.8874, −87.6198 | 263° | 280 m | Present |
| Futian from the civic axis | 22.5507, 114.0546 | 195° | 800 m | Present |
| Luohu from the south | 22.5322, 114.1089 | 355° | 420 m | 1929, 1991, Present |

## Matched flight views

![Chicago before and after from the lake and the river, including 1991 and 1929](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/chicago-skyline.jpg)

![Futian and Luohu before and after, including Luohu in 1991 and 1929](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/shenzhen-skyline.jpg)

All eight paired views used the real terrain and completed hydrology. The river pass shows water between the tower blocks. In Luohu the single tall form in the 1991 approach is Guomao. The 1929 pair retains the earlier landscape.

## Detail and size

The two skyline tables add 214,550 bytes of JSON, or 59,352 bytes when individually gzip-compressed. On the settled native lake approach the block tier retained the 442 m Willis Tower. On the Futian approach it retained the 599 m Ping An tower. In the first Futian sample 12,505 eligible blocks lacked a visible slot. The tallest omitted building was 18.2 m. All 736 eligible buildings at least 45 m tall had visible slots. These are counts across the camera's loaded region, including buildings behind it.

Run `region_tour` in `time` mode for a 30-second frame distribution and one settled block-slot count. Chrome's `?region-bench&region=LAT,LON,0` runs the game's 75-second scripted flight. The [pull request](https://github.com/adsouza/time-fly/pull/461) records the before/after timings and browser startup results.
