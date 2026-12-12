# Present-day metro streets

The 1,947 published level-14 OpenFreeMap tiles cover the 109 survey approaches to 104 metros, their listed city centres and the additional street-audit cameras. The bake includes every tile touching a 2.5 km half-width square around a core, flight target or eye. There is no claim of full metropolitan-area coverage. The snapshot supplies road and pedestrian line geometry at Present. The game draws dated historical evidence at earlier stops. At the modern tile boundary a historical centreline can continue outside the surveyed area.

The tile coordinates and SHA-256 hashes pin the source extracts from November 22, 2026. The bake clips buffered vector geometry to its owning tile, keeps separated paths separate and records classes in the audit. Width, materials and bridge clearance remain estimates where unmeasured. Rendered centrelines inherit the source's finite tile resolution and generalization.

Map data © OpenStreetMap contributors, ODbL. Tiles are provided by OpenFreeMap using the OpenMapTiles schema. The derived road database is available under ODbL. [OpenStreetMap attribution](https://www.openstreetmap.org/copyright) · [OpenFreeMap](https://openfreemap.org/) · [OpenMapTiles](https://openmaptiles.org/) · [Pinned tile checksums](tiles.json) · [Class counts](audit.json)

```sh
uv run packaging/bake_metro_roads.py /tmp/timefly-metro-road-tiles
```
