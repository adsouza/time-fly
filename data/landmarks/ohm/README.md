# OpenHistoricalMap buildings and landmarks

[Fetch the OpenHistoricalMap packs](../../historical/) for offline use and tests. The local packs under `crates/timefly/assets/` are ignored by Git. [Publish rebuilt geometry](../../historical/README.md#publishing-new-geometry) in Time Fly Data before updating the game pins.

Time Fly streams dated buildings, building parts and architectural landmarks from the worldwide OpenHistoricalMap planet of December 11, 2026. The extract includes building and lifecycle tags, places of worship, mapped monuments, castles, forts, gates, towers, statues and related structures. The baker reads the entire planet, including member ways and nodes needed to assemble multipolygons and courtyards. The exact tag selection is in the baker. [Source planet](https://planet.openhistoricalmap.org/planet/planet-261211_0000.osm.pbf) · [Baker](../../../tools/bakers/bake_ohm_buildings.py) · [OpenHistoricalMap test feature exclusions](../../README.md#openhistoricalmap-test-features)

## Worldwide import

| Disposition | Source records |
| --- | ---: |
| Candidates | 2,738,629 |
| Included as independent structures or stages | 2,659,070 |
| Merged into a related structure | 997 |
| Skipped | 78,562 |

The most frequent skips are empty or reversed intervals, missing dates, and date expressions without usable bounds. Each reason has its own count in the audit and every skipped key is recorded in the skip ledger. The 346 downloadable packs contain 11,049 separately compressed geographic frames. The result includes 16,496 point stages and 6,543 footprints with courtyard holes. [Machine-readable counts](audit.json) · [Skipped features and reasons](skipped.jsonl.gz)

## Reproduction

The published bake used osmium 1.19.1 with libosmium 2.23.1. Install osmium and uv, then run the following from the repository root. The baker checks the SHA-256 of the downloaded planet before extracting features. It writes geographic packs into the game's assets and the audit, index and provenance into this directory.

```sh
curl --fail --location --remote-name https://planet.openhistoricalmap.org/planet/planet-261211_0000.osm.pbf
uv run tools/bakers/bake_ohm_buildings.py planet-261211_0000.osm.pbf
uv run --python 3.12 --with 'osmium==4.4.0' --with 'shapely==2.2.0' \
  --with 'numpy==2.5.5' --with 'zstandard==0.25.0' \
  python -m unittest discover -s packaging -p test_bake_ohm_buildings.py
```

## Dates

Occupancy starts at the recorded start and ends at the first instant of the recorded end. Month and day precision survive as fractions of the astronomical Gregorian year. Supported EDTF ranges use the later possible start and earlier possible end. A lone qualified date uses the nominal value and retains the qualifier in provenance. A documented start with an open end runs through the snapshot year.

A start date of a bare `0` marks an unknown year in New York's and Ithaca's building surveys, so it is read as none. The packs were baked before that rule. The game leaves those buildings out before 1960 and puts right a few records that hold a later building's height, or one measured while the building was going up. [Corrections](../../../crates/timefly_settlement/src/survey/corrections.rs)

An end date alone gives no start. For an unknown start or a date explicitly marked arbitrary, a dated survey can establish presence. A lone observation covers its recorded year, month or day. A documented subsequent closure can extend that interval. Unresolvable, empty and reversed intervals are counted in the audit. Separate records on either side of a gap retain that gap.

A documented construction start before occupation adds an open-frame stage. Ruin dates split an existing interval, and separately mapped construction or ruined structures appear in their own intervals. Removal tags require an end to draw the former building. Overlapping versions of a relation's outer way give precedence to the assembled relation during the overlap.

## Geometry and rendering

Polygons retain all their rings and separate wings. Roof triangulation and ground reservations share the same triangles, leaving courtyards open. A building relation can supply dates to its members. An undated part in an assembly with a single dated outline can inherit the outline's evidence. Grounded parts cut only their occupied area and dates out of the enclosing building. Elevated parts keep their mapped minimum height. A named or Wikidata-linked point fully covered by a matching footprint in space and time merges into that footprint.

The flight loads packs intersecting nearby settlement tiles. The renderer draws occupied structures in 400 m batches within 3.2 km of the camera. Documented height and minimum height take precedence. Level counts use 3 m per level. Measured width and length inform point-only models. Where dimensions are missing, the renderer estimates massing and uses wall and roof materials from the region's settlement kit for the period. It preserves courtyards and uses flat caps for complex roofs. Simple quadrilaterals support gabled, hipped and pyramidal roofs. Curated landmark models take precedence at their mapped locations. At a point-only site the model is a representative form.

## Provenance and attribution

Each row stores the feature key and a source-catalogue index. Divide the key by four to obtain the OHM ID. Remainders 0, 1 and 2 indicate node, way and relation. The source catalogue records original date, source, licence and attribution tags. The merge ledger links related keys, and the linked-source ledger preserves original tags on both sides of a merge. The audit counts source features once, including those with multiple stages. [Audit and skip reasons](audit.json) · [Sources](https://github.com/adsouza/time-fly-data/blob/main/sources/historical/buildings/sources.jsonl.gz) · [Merges](merges.jsonl.gz) · [Linked sources](linked-sources.jsonl.gz)

Map data courtesy of OpenHistoricalMap contributors. The default dedication is CC0. Feature-specific licences include CC BY, CC BY-SA, ODbL and Datenlizenz Deutschland. Those terms apply to the corresponding adapted data. National Library of Scotland material is reproduced with its permission. The game credits acknowledge the source and the distributed assets include the ledgers. [OHM copyright](https://www.openhistoricalmap.org/copyright) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) · [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) · [ODbL](https://opendatacommons.org/licenses/odbl/1-0/) · [dl-de/by-2-0](https://www.govdata.de/dl-de/by-2-0)

## Flight checks

The low-altitude captures show the Palacio Episcopal's open courtyard and a point-only church in Mérida, Seattle's Baptist Church on either side of the 1889 fire, and Marawi at the start of the Islamic Center's mapped occupation. Each pair uses the same camera position and heading. [In-game captures](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/settlements/ohm-buildings.jpg) · [Mérida courtyard](https://www.openhistoricalmap.org/relation/2936754) · [Seattle church](https://www.openhistoricalmap.org/node/2082813405) · [Marawi courtyard](https://www.openhistoricalmap.org/relation/2696400)
