# Present-day surveyed cities

The 106 views cover every component of the 101 metros outside London. Each pair shows the game at the post-pilot integration commit `064a55c0` alongside a north-up building survey centred on the named feature. The camera is 800 m above the ground, about 1.6 km from the target. The original native frames are 960 × 600. The [flight fixture](../approaches.json) gives each camera, heading, target and reference. All 106 captures reached the requested location and date with regional terrain and hydrology.

| Region | Surveyed centres |
|---|---:|
| [China, Japan and Korea](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/china-japan-and-korea.jpg) | 14 |
| [South and Central Asia](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/south-and-central-asia.jpg) | 17 |
| [Southeast Asia](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/southeast-asia.jpg) | 11 |
| [North Africa and Southwest Asia](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/north-africa-and-southwest-asia.jpg) | 11 |
| [Sub-Saharan Africa](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/sub-saharan-africa.jpg) | 8 |
| [Europe](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/europe.jpg) | 11 |
| [United States and Canada](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/united-states-and-canada.jpg) | 16 |
| [Latin America](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/latin-america.jpg) | 16 |
| [Australia](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/australia.jpg) | 2 |

The [two-epoch plates](epochs/README.md) match the same cameras in 1991 and Present and tabulate where the built-mask probes change.

## Reading the reference map

The red cross marks the geographic target. The black bar spans 100 m. Each rectangle preserves the area and orientation of a mapped building of at least 36 m². The map spans 740 m. From light to dark, the five height bands are below 8 m, 8–17 m, 18–44 m, 45–119 m and 120 m or taller.

Across these windows, 5,447 buildings have a reported height and 3,404 use floors. Another 30,130 use the JRC 2018 block-height raster and four use the bake's default. Heights inferred from the raster can substantially understate a solitary tower. The [per-centre table](height-sources.csv) gives these counts for every feature. Footprints come from Overture Buildings, release 2026-11-18.0, including OpenStreetMap contributors and other attributed providers. The feature positions and source links are in the fixture. [OpenStreetMap contributors, ODbL](https://www.openstreetmap.org/copyright) · [Overture Buildings and attribution](https://docs.overturemaps.org/guides/buildings/) · [JRC GHS-BUILT-H](https://human-settlement.emergency.copernicus.eu/ghs_buH2023.php)

Victoria Harbour has three mapped buildings in its target window. Table Mountain has none. Their urban approaches need the waterfront and adjacent built districts as separate comparisons. The tables at the Tokyo Skytree and Namsan Seoul Tower need individual tower profiles to represent their distinctive heights. Existing detailed districts in Manhattan, San Francisco, Barcelona, Chicago and Shenzhen provide controls.

## Reproduction

Generate the named Present flights with the commands in the [baseline guide](../README.md). Point the atlas bake at those high-detail shaded frames and a cache for Overture and JRC inputs.

```sh
uv run --script packaging/metro_approach_atlas.py /path/to/frames /path/to/survey-cache docs/testing/metros/atlas/index.csv docs/testing/metros/atlas
```

The [Moscow and St. Petersburg extension](../moscow-petersburg.md) pairs both additional flights with maps and height sources using the same scale. To reproduce its sheet, pass `docs/testing/metros/atlas/russia/index.csv` and `docs/testing/metros/atlas/russia` as the last two arguments.
