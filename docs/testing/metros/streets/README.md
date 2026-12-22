# Street layouts across 104 metros

This audit predates the [dated OpenStreetMap supplement](../../../../data/osm/history/). Its historical lengths measure the OpenHistoricalMap baseline. The newer survey counts dated OSM ways in larger flight windows, so the two measures have different units and extents.

All 109 surveyed-city target windows and all 109 city-core windows now contain at least 1 km of mapped surface roads and paths at Present. Coverage at the same targets falls to 43 surveyed centres in 1929, 19 in 1776 and three in 26 CE. The game uses contemporary streets only at Present. Earlier flights use the roads and paths that can be placed and dated from historical sources. The original 102 metros, Moscow and St. Petersburg are included, with separate centres for component cities. [Results by surveyed centre](by-approach.csv) · [All 11,554 window-and-date measurements](catalogue.csv.gz)

The [additional skyline districts](districts.csv) match the centres and widths of the building survey. Each square covers 10 km × 10 km. The CSV records the side length in metres. All 116 squares have full tile coverage at Present. Their surface street lengths include service roads but not parking aisles, pedestrian streets and bridges. They exclude tunnels, footpaths, tracks, steps and cycle paths. Measurements clip lines to each square and count coincident segments once. Songdo in Incheon contains 742.8 km of surface streets by this measure.

## How much street layout is documented?

Each window is a 2 km × 2 km square. The figures count how many of the 109 windows meet each condition. Length includes public roads, service roads and paths represented on the surface. It clips lines to the window, dissolves coincident geometry, and excludes tunnels. A divided road or parallel sidewalk can contribute two distinct centrelines. The complete catalogue covers all 53 playable stops, including those with zero road evidence.

| Playable year | Targets with any mapped length | Targets with ≥1 km | Cores with any mapped length | Cores with ≥1 km |
| --- | ---: | ---: | ---: | ---: |
| 26 CE | 5 | 3 | 7 | 4 |
| 1026 | 10 | 7 | 11 | 9 |
| 1526 | 18 | 11 | 18 | 15 |
| 1776 | 23 | 19 | 28 | 24 |
| 1929 | 46 | 43 | 52 | 49 |
| 1991 | 53 | 47 | 58 | 56 |
| Present (2026) | 109 | 109 | 109 | 109 |

The original audit counted potential roads in a historical source, including 48 targets with a kilometre in 1991. The new count measures the baked roads with their recorded date bounds. At İzmir Clock Tower, a road that once contributed to the 1991 estimate has a recorded end between 1950 and 1970. The shipped length is 1.434 km in 1929 and 0.093 km in 1991. A zero elsewhere can mean the source lacks usable dates or geometry. For example, the 1929 target near the Moscow Kremlin has 13.2 km of dated lines, while the Peter and Paul Fortress target in St. Petersburg has none. Modern geometry covers both targets. [Historical data, rules and exclusions](../../../../data/roads/historical/README.md) · [Modern tile coverage and provenance](../../../../data/roads/modern/README.md)

### Find a street map

Each pair shows the actual surface centrelines in the shipped packs at the original approach target in 1929 and at Present. Both maps use the same scale and face north. A blank historical map indicates an evidence gap. The game can still supply procedural scenery there. Each present-day district covers the survey target, camera and core with at least a 2.5 km margin in each cardinal direction. Coverage of streets farther out varies by tile.

[Abuja – Bangkok](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/streets/maps/01.png) · [Barcelona – Buenos Aires](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/streets/maps/02.png) · [Cairo – Dhaka](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/streets/maps/03.png) · [Dongguan – Ho Chi Minh](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/streets/maps/04.png) · [Hong Kong – Johannesburg](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/streets/maps/05.png) · [Kano – Lima](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/streets/maps/06.png) · [London – Melbourne](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/streets/maps/07.png) · [Miami – NYC](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/streets/maps/08.png) · [Oakland – Rome](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/streets/maps/09.png) · [Salvador – Singapore](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/streets/maps/10.png) · [St. Petersburg – Washington DC](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/streets/maps/11.png)

## Do individual streets line up?

The four original 600 m street samples use public and pedestrian streets. The percentage is the share of reference length within 12 m of a game street running within 15° of its heading. We sample segments at intervals of at most 3 m and weight each sample by length. Footpaths and tunnels are excluded from the alignment check. The original grid projection and the local tangent-plane calculation for the shipped roads differ by up to one metre of total reference length in a district.

| District at Present | Reference length | Original grid | Revised grid alone | With mapped streets |
| --- | ---: | ---: | ---: | ---: |
| Midtown Manhattan | 6.27 km | 23.8% | 94.6% | 100.0% |
| San Francisco, north of Market | 6.54 km | 88.3% | 88.3% | 100.0% |
| San Francisco, South of Market | 7.72 km | 80.0% | 80.0% | 100.0% |
| Barcelona, Eixample | 8.40 km | 67.7% | 67.7% | 100.0% |

In Midtown the old numbered grid placed several cross streets roughly a street width away from their mapped positions. Adjusting 42nd through 50th Streets raised the grid-alone score. In 1929 and 1991 the available historical reference is 3.85 km in Midtown and only 0.79 km in Eixample. The new roads match 100.0% of that length to the reported precision, up from 38.9% and 100.0% respectively. Both sides of the comparison draw on the same map projects. The scores establish agreement with the source in these windows. They leave network completeness, extra streets, junction connectivity, turn restrictions, widths and bridge heights unmeasured. [Original grid measurements](grid-before.csv) · [Revised grid measurements](grid-after.csv) · [Shipped centreline measurements at both tolerances](street-alignment.csv)

## What changed in flight?

The matched flight comparisons below use the integrated street and waterway build `1605ff08`. The six present-day cameras revisit the same landmarks at 300 m above ground. At Paris the spokes continue outward from the Arc de Triomphe. At New Delhi the rings around Connaught Place are visible, and at Shibuya the surface streets can be followed into the junction alongside the railway. In Moscow the oblique arterial crossing at Pushkin Square stands out from the blocks. At St. Petersburg the intersecting streets can be traced around Nevsky and Sadovaya. Eixample retains its recognizable chamfered blocks. [Paris, New Delhi and Tokyo](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/streets/present-1.jpg) · [Moscow, St. Petersburg and Barcelona](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/streets/present-2.jpg)

The 1929 comparisons start from the game with the dated buildings introduced in #491. The diagonal approaching the future Obelisco site in Buenos Aires is particularly clear after the road import. Atlanta gains a continuous road alongside mapped building fronts. In Midtown the street changes are more subtle against the already dense buildings. Terrain, vegetation and buildings can obscure an eligible centreline in a flight. [Atlanta, Buenos Aires and New York](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/streets/historical-1929.jpg)

Dated examples cover the Clare Court footway, the change of alignment on St Giles High Street, the earlier Trafalgar Square steps and the Bayonne Bridge crossing. The bridge deck appears in the 1935 flight across the water where the 1929 flight shows open water. A Pacific control at 0°, 145° W in 1526 checks a location outside mapped roads. Width, material and deck clearance can be class estimates. [Dated flight pairs](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/streets/changes-of-date.jpg) · [Exact camera inputs](replay.batch)

The original 800 m approach cameras also provide a wider view of Shanghai, Beijing, Hong Kong, Shenzhen (Futian and Luohu), Guangzhou, Dongguan and Delhi. Each pair uses the fixture’s original eye and heading. These supplementary captures used street build `9e3b3492`. [1929 and present-day flight pairs](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/streets/extra-flights.jpg)

## Reproduce the checks

The audit reads local [modern](../../../../data/modern/) and [OpenHistoricalMap](../../../../data/historical/) road packs and the archived reference lines. Fetch both collections before running it from the game root. For the flights, follow the [offline setup](../../../../README.md#run-from-source), including the dated OSM fetch. The capture uses 840 × 560, heading 0°, pitch −50° and requires the selected date’s hydrology.

```sh
d=docs/testing/metros/streets
uv run "$d/audit.py" /tmp/metro-street-catalogue.csv.gz
uv run "$d/audit.py" --reference-lines "$d/street-references.json.gz" /tmp/metro-street-alignment.csv
mkdir -p /tmp/metro-streets
cargo run --locked -p timefly --example region_tour -- --batch "$d/replay.batch"
```

Modern reference lines and map panels use © OpenStreetMap contributors, ODbL, with OpenFreeMap tiles for the shipped modern geometry. The archived historical reference and worldwide historical bake use the December 11, 2026 OpenHistoricalMap planet. Individual historical sources and their attribution are recorded in the historical source ledger. [OpenStreetMap copyright](https://www.openstreetmap.org/copyright) · [OpenFreeMap](https://openfreemap.org/) · [OpenHistoricalMap attribution](https://www.openhistoricalmap.org/copyright) · [Pinned historical import](../../../../data/roads/historical/README.md)
