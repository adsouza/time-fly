# Dated OpenStreetMap buildings and streets

Time Fly supplements the historical surveys with [OpenStreetMap](https://www.openstreetmap.org/copyright) features from the [December 7, 2026 planet](https://planet.openstreetmap.org/pbf/planet-261207.osm.pbf). The [building audit](buildings/audit.json) and [road audit](roads/audit.json) give the selection counts and source pin. The map data and derived pack databases are © OpenStreetMap contributors, available under [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/).

Of the 3,471,832 included building records, 3,257,236 fall outside the two selective regions. Of the 327,556 roads and paths, 327,413 fall outside them. The extract excludes 232 building records and one road with placeholder years. A further 81 outer ways are covered by their parent multipolygons.

## Maputo at the end of 2018

The opening-year view of the Maputo–Katembe Bridge uses a separate [street and building survey](https://github.com/adsouza/time-fly-data/tree/11d11146a7eb7f1d3bfc710dcb8c14bd2643b24d/sources/maputo-2018) from [Geofabrik’s Mozambique archive](https://download.geofabrik.de/africa/mozambique.html). The January 1 extract has a last local edit on December 31, 2018. Its 2,098 roads and paths and 38,702 footprints supplement the worldwide counts above for 2018 only. The survey establishes presence in that observation year. Construction dates, widths and heights are often unknown. The custom deck replaces both elevated carriageways. Two buildings covered by the worldwide selection are excluded.

The six additional packs follow the worldwide packs. After the worldwide bake, run the linked survey script to append them to the two indexes. The country and metro statistics below describe the worldwide selection.

## Old Paris

Two surveys give Paris its buildings by year, and its streets from 1700 to Haussmann. [Their baker](../../../tools/bakers/bake_old_paris.py) appends 17 building packs and three road packs after Maputo's. The statistics below leave them out.

| Survey | Used for | Source and licence |
| --- | --- | --- |
| Emprise bâtie Paris, [Apur](https://www.apur.org/open_data/EMPRISE_BATIE_OD.pdf) | 112,315 of today's buildings from the year each was built to 2026 | [City of Paris server](https://capgeo2.paris.fr/mobile/rest/services/BASEMAPS/FDC_CAPGEO_Fond_Ville/MapServer/259), December 30, 2026; [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/) |
| Atlas de Vasserot (1810–1836), vectorised by [ALPAGE](https://alpage.huma-num.fr/) | [4,368 street lines](https://purl.stanford.edu/db591kz1574) and [20,949 houses](https://purl.stanford.edu/kk239hv5615), with the [blocks](https://purl.stanford.edu/bz020fp6123) for the streets' widths | Stanford Libraries, December 30, 2026; [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/) |

**Years.** Apur dates 81,135 of its 128,175 buildings to the year and nearly all others to a period, such as 1851–1914. One known by its period takes the year of a dated building of that period on its own plot, or else of the nearest. That year is a guess. Buildings pulled down since are missing, so in 1900 and 1950 the game fills those plots with made-up houses.

**The atlas's town** stands from 1700 to 1865, and its streets to 1870, when today's take over. The houses cover only the middle of the city. There, today's buildings of before 1837 give way to the atlas's outlines, and those of 1837–1857 replace the atlas's from their own year. Little says how old the atlas's houses were, so in 1728 and 1776 the game shows some that weren't built yet.

**Streets by year.** [Wikidata](https://www.wikidata.org/) (CC0) has the opening year of about 2,000 of today's streets, and [Overture Maps](https://overturemaps.org/) their lines. An atlas street of 1701–1836 waits for its year, and so do the houses that stand on no older one. Streets opened in 1837–1857 join the atlas's from their year. Eleven of them are left out by hand, because Wikidata gives the year of the decree or of a first piece (`LATER` in the baker). Those opened since 1870 are listed in [paris.json](../../roads/modern/paris.json), which keeps them out of the earlier stops. A street without a year stands throughout.

**Heights.** Apur measured today's roofs. An atlas house that still stands takes that height. The rest follow the law of August 25, 1784: walls of 11.7 m on streets under 7.8 m wide, 14.6 m under 9.75 m and 17.5 m on wider ones, less up to a fifth, plus the roof. Their roofs are the game's: a mansard or a low hip round each outline, straight up against the neighbours.

**Bridges.** Seven short pieces of street behind the bridges are drawn as part of them, because the game's Seine is wider in places than the atlas's.

Dated OpenStreetMap outlines come first where they cover half of a building.

To bake it again, fetch the worldwide packs first:

```sh
python3 packaging/fetch_osm_history.py crates/timefly/assets
export PYTHONPATH=tools/bakers:tools/bake
uv run --script tools/bakers/bake_old_paris.py fetch "$work/paris"
uv run --script tools/bakers/bake_old_paris.py bake "$work/paris"
uv run --script tools/bakers/bake_street_openings.py
```

## Scope

The worldwide pass selects buildings, parts, building points, multipolygons, dated building assemblies and supported highway ways with an explicit `start_date` or `start_date:edtf`. An OSM route's inauguration does not establish the age of the streets on its itinerary. Survey dates, edit timestamps and imagery dates do not establish a start either.

Two dense regions have a narrower selection. A feature's first exported vertex determines its region. The selection retains the following centres, early sites and features with an explicit historic or Wikidata tag.

| Region | Centre radii | Additional starts through |
| --- | --- | --- |
| European Netherlands | Amsterdam 3.5 km, Rotterdam 2 km, Utrecht and Nijmegen 1.5 km each | 1776 |
| Los Angeles County | Downtown flight target 4 km | 1900 |

The [selection polygons](selection.json.gz) use the Dutch national land boundary from [Kadaster, Bestuurlijke Gebieden](https://api.pdok.nl/kadaster/brk-bestuurlijke-gebieden/ogc/v1/collections/landgebied/items?f=json) retrieved December 12, 2026 under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), and GEOID 06037 from the [US Census Bureau 2024 county boundaries](https://www2.census.gov/geo/tiger/GENZ2024/shp/cb_2024_us_county_500k.zip) at 1:500,000. Both are rounded to 0.0000001 degree. The boundaries are used only during selection.

## Dates and overlap

Intervals include the start and exclude the end. The parser retains a month or day as a fraction of the year and takes the inner bounds of supported ranges. A removed feature needs an end date. The baker rejects placeholder values such as `0000`, `0`, `1` and short positive offsets such as `+50`. Explicit four-digit years like `0001` are retained. We retain starts between the 1991 and 2026 stops for intermediate dates. The supplement ends at the start of 2026, when the modern surveys take over. The dates describe mapped features. A surviving footprint or street may have changed shape, material or height, and the present-day database misses many demolished structures.

During the bake, a dated multipolygon supersedes its outer way for the years they overlap. In flight, the game projects dated OpenHistoricalMap geometry and industry first, then checks the new OSM geometry against that occupied ground. It skips building polygons with an occupied triangle centre and road segments covered at three points. These tests are approximate. A displaced duplicate can survive and a nearby structure can mask part of a real building. Named models retain priority.

## Measuring coverage

[Countries and territories](countries.csv) and [metro flight windows](metros.csv) count only features outside the two selective regions. They count dated building stages and highway ways before runtime overlap checks. A stage contributes to a year when active on January 1. The all column includes every stage or way, including those between playable dates. A way can be one short section of a much longer road.

The country table uses the project's 1:50 million Natural Earth boundaries. Border and coast assignments are approximate. Unassigned points are counted separately. A metro includes the union of 5 × 5 km squares around every approach's eye, target and core. These counts use the first vertex, so long roads crossing a window from outside can be missed. They measure OSM evidence for the game, not the fraction of a historical city mapped.

The columns prefixed with `ohm_buildings` count the existing OpenHistoricalMap building and landmark records using the same windows, dates and anchor test. The comparison below counts each metro once even when both sources cover it. Counts of individual features in the two sources can overlap.

| Year | Metros with OHM records | Metros with OSM records | Metros with either | Metros gaining their first record |
| --- | ---: | ---: | ---: | ---: |
| 1776 | 33 | 46 | 48 | 15 |
| 1929 | 56 | 82 | 84 | 28 |
| 1991 | 62 | 89 | 91 | 29 |

In 1991 the five leading countries account for 79% of geographically assigned OSM building records. Japan, the US outside Los Angeles County, Russia, Czechia and Germany have 1,061,104 between them. Another 21,954 records have no reliable country assignment at this map scale. Among the metro windows, Paris has 3,062 OSM building records, Singapore 2,452 and Dhaka 495. In the same year only 35 of 103 metro windows have a dated OSM road or path.

## Reading the database

Each index lists spatial and temporal envelopes for full packs. A TRD1 directory identifies up to 32 frames, each with its own bounds and a Zstandard payload of dated rows. The [building packs](https://github.com/adsouza/time-fly-data/tree/11d11146a7eb7f1d3bfc710dcb8c14bd2643b24d/osm-buildings/) have the same row format as historical roofs. The [road packs](https://github.com/adsouza/time-fly-data/tree/29821eafd43d0b3a3a833645690b5b0df075c59a/osm-roads/) follow the historical road row format. Subtract 2⁴⁸ from the row ID to obtain the ledger key. The quotient on division by four is the OSM ID and remainders 0, 1 and 2 identify nodes, ways and relations. The [compressed date ledgers](https://github.com/adsouza/time-fly-data/tree/29821eafd43d0b3a3a833645690b5b0df075c59a/sources/) store the key followed by the original start, start EDTF, end and end EDTF tags.

Full native packages include both pack directories. Slim packages include roads and download buildings as needed. The browser streams both layers from the [data repository](https://github.com/adsouza/time-fly-data) at the commit in [revision.txt](revision.txt). Native builds prefer installed assets and check cached and downloaded OSM data against the [pack sizes and SHA-256 hashes](packs.json). [Modern](../../modern/) and [OpenHistoricalMap](../../historical/) packs have their own revisions and checksums.

For offline use, run `python3 packaging/fetch_osm_history.py crates/timefly/assets`. The script uses curl to download the pinned archive and extracts only the verified packs. Save local bakes first. Add `--check` to verify installed files without downloading them.

To publish a new bake, put both pack directories at the data repository root and the dates, indexes and audits under `sources/{buildings,roads}`. After the data PR merges, update the revision, links and indexes here, then run `python3 packaging/fetch_osm_history.py --write-pins PATH_TO_BAKED_ASSETS`. [Verify a clean fetch](../../README.md#publishing-surveys) before merging the game changes.

## Reproduction

Use a Linux host with libosmium headers, zlib, osmium-tool, curl, uv and scratch space. Run from the repository root. The stream reads about 102 GB over the network, including overlapping ranges at object-type transitions. Each range requires the pinned S3 ETag. The reader selects relations, ways and then nodes so each pass knows which members to retain.

```sh
root="$PWD"
work="$(mktemp -d)"
(
  cd "$work"
  g++ -O3 -std=c++17 "$root/packaging/extract_dated_osm.cpp" -lz -pthread -o extract_dated_osm
  OSMIUM_POOL_THREADS=4 python3 "$root/tools/bakers/stream_dated_osm.py"
  osmium cat nodes.osm.pbf ways.osm.pbf relations.osm.pbf -o dated.osm.pbf
)
uv run --project tools/bake --locked --with orjson python tools/bakers/select_dated_osm.py "$work/dated.osm.pbf" "$work/selected"
for layer in buildings roads; do
  uv run --project tools/bake --locked --with orjson python tools/bakers/bake_osm_history.py "$layer" "$work/selected" "$work/baked" "$work"
done
curl -fsSL https://raw.githubusercontent.com/nvkelso/natural-earth-vector/v5.1.2/geojson/ne_50m_admin_0_countries.geojson -o "$work/countries.json"
uv run --project tools/bake --locked python tools/bakers/osm_coverage.py "$work/countries.json" "$work"
```

The scratch directory contains the two CSVs and a baked tree with the packs, date ledgers, audits and indexes. The [focused tests](../../../tools/bakers/test_bake_osm_history.py) exercise both streams and boundary selection.
