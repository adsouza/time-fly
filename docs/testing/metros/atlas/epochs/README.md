# The same surveyed cities in 1991 and Present

The plates pair the flights at all 108 surveyed centres in the two modern epochs. Each pair keeps its camera position, heading, altitude (800 m above ground) and viewport (960 × 600). The 1991 game uses the 1990 GHSL built-surface grid. Present uses the 2020 grid. Footprints can change between the two dates even when the building templates stay the same. The [present-day survey atlas](../README.md) places the modern view beside independent building geometry.

| Region | Components |
|---|---:|
| [China, Japan and Korea](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/epochs/china-japan-and-korea.jpg) | 14 |
| [South and Central Asia](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/epochs/south-and-central-asia.jpg) | 17 |
| [Southeast Asia](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/epochs/southeast-asia.jpg) | 11 |
| [North Africa and Southwest Asia](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/epochs/north-africa-and-southwest-asia.jpg) | 11 |
| [Sub-Saharan Africa](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/epochs/sub-saharan-africa.jpg) | 8 |
| [Europe](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/epochs/europe.jpg) | 11 |
| [Moscow and St. Petersburg](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/epochs/moscow-and-st.-petersburg.jpg) | 2 |
| [United States and Canada](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/epochs/united-states-and-canada.jpg) | 16 |
| [Latin America](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/epochs/latin-america.jpg) | 16 |
| [Australia](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/epochs/australia.jpg) | 2 |

## What changed at the probes

The [baseline](../../README.md) records separate built-mask hits at a centre point, a viewing target, a camera and a named open space. A hit means at least one overlapping source grid contains built surface in that cell. A park, riverbank or square may share a coarse cell with buildings.

| Probe | Empty both years | Empty → built | Built → empty | Built both years |
|---|---:|---:|---:|---:|
| Core | 3 | 6 | 0 | 99 |
| Named feature | 22 | 9 | 0 | 77 |
| Camera | 39 | 7 | 1 | 61 |
| Open space | 60 | 10 | 3 | 35 |

The six core gains are Hong Kong, Futian, Santiago, Houston, Abuja and Tashkent. Dongguan, Bengaluru and Tokyo have no positive core hit in either epoch. Separate target and camera probes can still find built cells there. The Shanghai camera’s cell loses its earlier hit. The imagery uses distinct source dates and grid boundaries, which limit parcel-scale interpretation.

## Flight evidence

The 106 original routes use integration revision `064a55c0`. The Russian routes use the Hare Island build from the [fortress and channel change](https://github.com/adsouza/time-fly/pull/479). The [Moscow and St. Petersburg flight comparison](../../moscow-petersburg.md) documents the earlier river, fortress and spire corrections. All source captures reached the correct camera and date with a completed terrain build and its hydrology. The plates preserve the source aspect ratio.

To reproduce the two dates, use the [native flight recipe](../../README.md#reproduce-a-flight-or-audit) with `--years 1991 2026` and the corresponding revision. The [approach fixture](../../approaches.json) includes each target, eye and heading.
