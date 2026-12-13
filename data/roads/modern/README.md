# Present-day metro streets

The 2,699 published level-14 OpenFreeMap tiles cover the 109 survey approaches to 104 metros, their listed city centres, the additional street-audit cameras and [116 skyline districts](../../buildings/modern/districts.json). The bake includes every tile touching a square extending 2.5 km from a core, flight target or eye, or 1.5 km from a district centre. Overlapping windows share tiles. The districts add 752 tiles to the original 1,947. Coverage ends at the outer tile edges.

The snapshot supplies road and pedestrian line geometry at Present. The game draws dated historical evidence at earlier stops. At the modern tile boundary a historical centreline can continue outside the surveyed area.

The tile coordinates and SHA-256 hashes pin the source extracts from November 22, 2026. The bake clips buffered vector geometry to its owning tile, keeps separated paths separate and records classes in the audit. Width, materials and bridge clearance remain estimates where unmeasured. Rendered centrelines inherit the source's finite tile resolution and generalization.

Map data © OpenStreetMap contributors, ODbL. Tiles are provided by OpenFreeMap using the OpenMapTiles schema. The derived road database is available under ODbL. [OpenStreetMap attribution](https://www.openstreetmap.org/copyright) · [OpenFreeMap](https://openfreemap.org/) · [OpenMapTiles](https://openmaptiles.org/) · [Pinned tile checksums](tiles.json) · [Class counts](audit.json)

```sh
uv run packaging/bake_metro_roads.py /tmp/timefly-metro-road-tiles
```

## Modern road frames

The 1,155 TRD1 packs contain 36,931 independently compressed frames. The 4,332,126 clipped lines split into 4,647,348 short records for streaming. Each Zstandard payload begins with `MR1`, a one-byte record count (1–128), then two tables in little-endian byte planes. The first table holds each road's u64 source ID, f64 width in metres and five bytes for surface, crossing, conjectural status, path flag and vertex count (2–32). The second holds pairs of i32 longitude and latitude deltas in ten-millionths of a degree. The first point in a frame is absolute. Deltas continue across records and reset at frame boundaries. All records cover 2026 up to the start of 2027. Dated historical packs retain their JSON payloads.

The [district audit](../../../docs/testing/metros/streets/districts.csv) measures surface street length from the shipped packs. Fetch the [pinned modern packs](../../modern/) before reproducing it from the repository root.

```sh
uv run docs/testing/metros/streets/audit.py --districts docs/testing/metros/streets/districts.csv
```

## Street layouts beyond coverage

`fringe.json` summarises surface streets from the same packs. Each row gives the zoom 14 tile coordinates, dominant bearing clockwise from north modulo 90°, percentage of length within 10° of either axis, and percentage on the weaker axis. Only survey boundary tiles with at least 5 km of eligible streets contribute. Footpaths, bridges and tunnels carry no weight.

In 2026, generated suburban houses face mapped streets. Beyond mapped coverage, the nearest qualifying edge tile within 15 km suggests a grid when at least 60% of street length follows the axes and at least 15% follows the weaker axis. Elsewhere the game uses winding roads and short branches. Those roads and lots are visual estimates. They are excluded from the source street index.

Regenerate after changing the present-day street packs with `uv run packaging/bake_suburban_streets.py`.
