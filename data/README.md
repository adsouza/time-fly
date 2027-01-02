# Data

## Survey storage

[Time Fly Data](https://github.com/adsouza/time-fly-data) stores the survey geometry, the
baked [railway tiles](#railway-tracks) and the large baked [world tables](tables/), which `python3 packaging/fetch_tables.py` puts under `data/`.
This repository keeps the spatial and date indexes, audits, attribution and download pins.
Each collection has its own `revision.txt` with a full data commit ID and a `packs.json`
with file sizes and SHA-256 checksums. The sizes below cover each complete collection.

| Collection and rebuild guide | Pack directories in Time Fly Data | Installed size | Game pins |
|---|---|---:|---|
| [Modern](modern/) | `modern-buildings/`, `modern-roads/`, `modern-streets/`, `modern-piers/`, `modern-golf/`, `modern-power/` | 1,227 MB | [Revision](modern/revision.txt) · [Checksums](modern/packs.json) |
| [Dated OpenStreetMap](osm/history/) | `osm-buildings/`, `osm-roads/` | 259 MB | [Revision](osm/history/revision.txt) · [Checksums](osm/history/packs.json) |
| [Railways](#railway-tracks) | `railways/`, `railways-web/` | 133 MB | [Revision](railways/revision.txt) · [Checksums](railways/packs.json) |
| [World tables](tables/) | `tables/`, `sources/` | 178 MB | [Revision](tables/revision.txt) · [Checksums](tables/packs.json) |
| [OpenHistoricalMap](historical/) | `ohm-buildings/`, `historical-roads/`, `ohm-industry/`, `ohm-political/`, `today-districts/` | 309 MB | [Revision](historical/revision.txt) · [Checksums](historical/packs.json) |

The browser streams packs from the pinned revisions. Desktop play prefers installed
files, then verified cache entries, then downloads. For [offline play](../README.md#run-from-source),
the fetch scripts install the same directories under `crates/timefly/assets/`. Git ignores
those copies. Save unpublished bakes before fetching and refresh installed packs when
a revision changes. You can run the scripts without a separate data checkout.

The [reference screenshots](../docs/testing/README.md#reference-screenshots) live in
Time Fly Data too. They are for review and never load during play.

### Survey tests

From the game root, install the world tables and the packs used by the modern and
OpenHistoricalMap tests.
The survey bundle and political bake tests also read three [polygon shards](historical/political-inputs.json)
from `data/culture/political/`. The `--with-inputs` flag restores them for testing and rebuilding.

```sh
python3 packaging/fetch_tables.py --with-records
python3 packaging/fetch_modern.py crates/timefly/assets
python3 packaging/fetch_historical.py crates/timefly/assets --with-inputs
python3 packaging/check_survey_bundles.py crates/timefly/assets --remote-osm
(cd tools/bake && uv run --locked pytest -q ../../packaging/test_survey_bundles.py)
```

For an existing installation, append `--check` to each fetch command to verify local
files without replacing them. For the dated OSM integration test or full Linux packaging,
also run `python3 packaging/fetch_osm_history.py crates/timefly/assets` and run the
bundle check without `--remote-osm`.

### Publishing surveys

1. Follow the collection guide above to rebuild the affected layers, update indexes and regenerate checksums.
2. Merge the packs and their source records in Time Fly Data first. Keep older pinned commits reachable.
3. In the game PR, update the collection's revision, checksums, indexes, credits and links together.
   Verify a clean fetch from the published commit before merging.

## Dataset catalogue

| Dataset | Source | License | Notes |
|---|---|---|---|
| Paleo-DEM / topography | PALEOMAP PaleoDEMs, Scotese & Wright (2018); see [PaleoDEMs](#paleodems) | CC BY 4.0 | Task 6 (`timefly_bake.paleodem`); ages in `data/paleodem_ages.csv` |
| Plate reconstruction (rotations, polygons) | PALEOMAP plate model, Scotese & Wright (2018); see [Plate model](#plate-model) | CC BY 4.0 | Task 5 (`timefly_bake.plates`) |
| Ice sheets, recent topography and coastlines (0–26 ka) | ICE-6G_C (VM5a) 1° files, W.R. Peltier; see [ICE-6G_C](#ice-6g_c-vm5a) | No licence stated; cite two papers (file attribute) | Task 7 (`timefly_bake.ice6g`) |
| Global sea level (0–798 ka) | Spratt & Lisiecki (2016) via NOAA NCEI; see [Sea level](#sea-level) | NOAA NCEI public data; cite publication and dataset DOI | Task 7 (`timefly_bake.sealevel`) |
| Terrain and bathymetry (region worlds) | ETOPO 2022 60″ surface, NOAA NCEI; see [Region tiles](#region-tiles-etopo-2022-and-köppen-geiger) | NOAA NCEI public data; cite doi:10.25921/fd45-gt74 | M2 Task 1 (`timefly_bake.etopo`, `tiles`) |
| Climate classes (region worlds) | Köppen-Geiger 1991–2020, Beck et al. (2023); see [Region tiles](#region-tiles-etopo-2022-and-köppen-geiger) | CC BY 4.0 | M2 Task 1 (`timefly_bake.koppen`) |
| Past climate, 0–120 ka (rivers) | Beyer, Krapp & Manica (2020), figshare 12293345; see [Past climate](#past-climate-beyer-et-al-2020) | CC BY 4.0 | Rivers and lakes Task 1 (`timefly_bake.beyer`) |
| Present-day coastline | Natural Earth 1:10m land 5.1.1 | Public domain | `timefly_bake.coastmask` |
| Harbour and strait shores | [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) via [Overture Maps](https://overturemaps.org) base theme, release 2026-11-18.0; see [Harbour shores](#harbour-shores) | ODbL 1.0, separate database (`hydrology/harbours.bin`) | [Harbour bake](../tools/bakers/bake_harbours.py) |
| New York subway stations | Metropolitan Transportation Authority entrance and station lists via [data.ny.gov](https://data.ny.gov/d/i9wp-a4ja); [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) via [Overture Maps](https://overturemaps.org), release 2026-12-16.0; USGS 3DEP; see [New York subway stations](#new-york-subway-stations) | ODbL 1.0, separate database (`railways/nyc_subway.json`) | [Subway bake](../tools/bakers/bake_subway.py) |
| Beijing subway stations | [Wikidata](https://www.wikidata.org) (CC0); [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) via [Overture Maps](https://overturemaps.org), release 2026-12-16.0; Copernicus GLO-30; Noto Sans SC (OFL 1.1); see [Beijing subway stations](#beijing-subway-stations) | ODbL 1.0, separate database (`railways/beijing_subway.json`) | [City subway bake](../tools/bakers/bake_city_subways.py) |
| Paris Métro stations | [Wikidata](https://www.wikidata.org) (CC0); [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) via [Overture Maps](https://overturemaps.org), release 2026-12-16.0; Copernicus GLO-30; see [Paris Métro stations](#paris-métro-stations) | ODbL 1.0, separate database (`railways/paris_subway.json`) | [City subway bake](../tools/bakers/bake_city_subways.py) |
| Shanghai Metro stations | [Wikidata](https://www.wikidata.org) (CC0); [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) via [Overture Maps](https://overturemaps.org), release 2026-12-16.0; Copernicus GLO-30; Noto Sans SC (OFL 1.1); see [Shanghai Metro stations](#shanghai-metro-stations) | ODbL 1.0, separate database (`railways/shanghai_subway.json`) | [City subway bake](../tools/bakers/bake_city_subways.py) |
| Seoul subway stations | [Wikidata](https://www.wikidata.org) (CC0); [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) via [Overture Maps](https://overturemaps.org), release 2026-12-16.0; Copernicus GLO-30; Noto Sans KR (OFL 1.1); see [Seoul subway stations](#seoul-subway-stations) | ODbL 1.0, separate database (`railways/seoul_subway.json`) | [City subway bake](../tools/bakers/bake_city_subways.py) |
| New York elevated lines | Metropolitan Transportation Authority entrance and station lists via [data.ny.gov](https://data.ny.gov/d/i9wp-a4ja); [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) via [Overture Maps](https://overturemaps.org), release 2026-12-16.0; see [New York elevated lines](#new-york-elevated-lines) | ODbL 1.0, separate database (`railways/nyc_elevated.json`) | [Elevated bake](../tools/bakers/bake_elevated.py) |
| [Dated bridges](roads/modern/README.md#bridges-with-a-known-opening-year) | [Wikidata](https://www.wikidata.org) (CC0); [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) via [OpenFreeMap](https://openfreemap.org/) and [OpenMapTiles](https://openmaptiles.org/) | ODbL 1.0, separate database (`roads/bridges.json`) | [Bridge bake](../tools/bakers/bake_dated_bridges.py) |
| [Golf courses](golf/) | [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) via [Overture Maps](https://overturemaps.org) base theme, release 2026-11-18.0; opening years also from [Wikidata](https://www.wikidata.org) (CC0) and by hand | ODbL 1.0, separate database (`modern-golf/` packs) | [Golf bake](../tools/bakers/bake_golf_courses.py) |
| [Power lines](power/) | [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) via [Overture Maps](https://overturemaps.org) base theme, release 2026-12-16.0 | ODbL 1.0, separate database (`modern-power/` packs) | [Power line bake](../tools/bakers/bake_power_lines.py) |
| [Power plants](landmarks/power_plants/) | [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) via [Overture Maps](https://overturemaps.org) base theme, release 2026-12-16.0; [Global Power Plant Database v1.3.0](https://datasets.wri.org/datasets/global-power-plant-database), World Resources Institute (2021), CC BY 4.0; [Wikidata](https://www.wikidata.org) (CC0) | ODbL 1.0, separate database (`landmarks/power_plants/plants.json`) | [Power plant bake](../tools/bakers/bake_power_plants.py) |
| [Castles of the World](landmarks/castles/) | [Castles of the World v2.5.0](https://github.com/Flightmussy/castlemap-dataset/tree/b066dcd88fb1b4aa922c71a200864f39cc71e9a8) (`Flightmussy/castlemap-dataset`, DOI [`10.5281/zenodo.21322359`](https://doi.org/10.5281/zenodo.21322359)); curated from [Wikidata](https://www.wikidata.org) (CC0) | CC0 1.0 (`landmarks/castles/castles.json`); factual data only, photos and Wikipedia texts excluded | [Castles bake](../tools/bakers/bake_castles.py) |
| [Animal paddocks](ecology/README.md#paddocks) | [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) via the Overpass API, 2026-12-28; dates and counts by hand | ODbL 1.0, separate database (`ecology/paddocks.json`) | Kept by hand |
| Small-island shores | [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) via [Overture Maps](https://overturemaps.org) base theme, release 2026-11-18.0; see [Island shores](#island-shores) | ODbL 1.0, separate database (`hydrology/islands.bin`) | [Island bake](../tools/bakers/bake_islands.py) |
| City shores | [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) via [Overture Maps](https://overturemaps.org) base theme, release 2026-11-18.0; see [City shores](#city-shores) | ODbL 1.0, separate database (`hydrology/city_shores.bin`) | [City shore bake](../tools/bakers/bake_city_shores.py) |
| Mangrove forests (region vegetation, Holocene) | [ESA WorldCover](https://esa-worldcover.org) 2021 (v200) 10 m mangrove class (Zanaga et al. 2022, doi:10.5281/zenodo.7254221) via [Overture Maps](https://overturemaps.org) base theme `type=land_cover`, release 2026-11-18.0; see [Mangrove forests](#mangrove-forests) | CC BY 4.0 (`vegetation/mangroves.bin`) | [Mangrove bake](../tools/bakers/bake_mangroves.py), fetched by the web build |
| Shore ground (sand, shingle or rock, Holocene) | [OpenStreetMap](https://www.openstreetmap.org/copyright) contributors, via [Overture Maps](https://overturemaps.org) base theme `type=land`, release 2026-11-18.0; see [Shore ground](#shore-ground) | ODbL 1.0 ([`terrain/shore_ground.bin`](https://github.com/adsouza/time-fly-data/blob/main/tables/terrain/shore_ground.bin)) | [Shore ground bake](../tools/bakers/bake_shore_ground.py), fetched by the web build |
| Glaciers (region terrain, the last 2.6 million years) | Randolph Glacier Inventory 7.0 (RGI Consortium 2023, NSIDC-0770, doi:10.5067/f6jmovy5navz), as rasterised with surface heights in IceBoost v2.0 (Maffezzoli et al. 2026, [doi:10.5281/zenodo.20463551](https://doi.org/10.5281/zenodo.20463551)); see [Glaciers](#glaciers) | CC BY 4.0, both (`terrain/glaciers.bin`) | [Glacier bake](../tools/bakers/bake_glaciers.py), fetched by the web build |
| Summer sea ice by year (since the last ice age) | NOAA@NSIDC Gridded Monthly Sea Ice Extent and Concentration, 1850 Onward, V2 (Walsh et al. 2019, G10010, [doi:10.7265/jj4s-tq79](https://doi.org/10.7265/jj4s-tq79)) and Sea Ice Index V4 (Fetterer et al. 2025, G02135, [doi:10.7265/a98x-0f50](https://doi.org/10.7265/a98x-0f50)); see [Sea ice](#sea-ice) | Free to use with the citation (`terrain/sea_ice.bin`) | [Sea ice bake](../tools/bakers/bake_sea_ice.py), fetched by the web build |
| Lost Antarctic ice shelves (region terrain, since the last ice age) | Coastal change data for the Antarctic Peninsula region, 1843 to 2008 (Cook, Fox and Thomson 2021, UK Polar Data Centre, [doi:10.5285/07727663-9b94-4069-a486-67e4d82177d3](https://doi.org/10.5285/07727663-9b94-4069-a486-67e4d82177d3)); see [Ice shelves](#ice-shelves) | Open Government Licence v3.0 (`terrain/ice_shelves.bin`) | [Ice shelf bake](../tools/bakers/bake_ice_shelves.py), fetched by the web build |
| Global bedrock geology (region strata and karst lithology) | [Macrostrat](https://macrostrat.org/) carto `z=3` tiles (Peters, Husson & Czaplewski 2018, [doi:10.1029/2017GC007185](https://doi.org/10.1029/2017GC007185)) and 7 upstream geological map providers (`source_id` 2, 7, 11, 147, 154, 190, 1087); see [Macrostrat global bedrock geology](#macrostrat-global-bedrock-geology) | CC BY 4.0 (Macrostrat; upstream CGMW-BRGM Africa `source_id=190` notes non-commercial use on WMS), separate table (`terrain/bedrock.bin`) | [Bedrock bake](../tools/bakers/bake_bedrock.py), compiled in |
| Forests and their kind of trees (region vegetation, 1991 and Present; kinds through the Holocene) | ESA Climate Change Initiative Land Cover plant functional type maps v2.0.81, 1992 and 2020 (300 m; Harper et al. 2023, doi:10.5285/26a0f46c95ee4c29b5c650b129aab788) from the [CEDA Archive](https://catalogue.ceda.ac.uk/uuid/313854aedcb04a5eb56f711401a87396); see [Forests](#forests) | Free for educational and scientific use with the credit "© ESA Climate Change Initiative - Land Cover led by UCLouvain (2017)" (`vegetation/forests.bin`) | [Forest bake](../tools/bakers/bake_forests.py), fetched by the web build |
| Stars and constellations (polar nights) | Yale Bright Star Catalogue, 5th revised edition (Hoffleit & Warren 1991), from [YaleBrightStarCatalog](https://github.com/brettonw/YaleBrightStarCatalog); constellation lines from [d3-celestial](https://github.com/ofrohn/d3-celestial); see [Stars](#stars) | MIT and BSD 3-Clause (notices in `credits.txt`; [`sky/stars.json`](sky/stars.json)) | [Star bake](../tools/bakers/bake_stars.py), compiled in |
| Tree heights (region vegetation, Holocene) | Meta and World Resources Institute global 1 m canopy height map (Tolan et al. 2024, doi:10.1016/j.rse.2023.113888; imagery mostly 2018–2020), 10° aggregate tiles' `p95` layer from [AWS open data](https://registry.opendata.aws/dataforgood-fb-forests/); see [Tree heights](#tree-heights) | CC BY 4.0, © Meta and World Resources Institute (`vegetation/tree_heights.bin`) | [Tree height bake](../tools/bakers/bake_tree_heights.py), fetched by the web build |
| Lake island shores | [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) via [Overture Maps](https://overturemaps.org) base theme, release 2026-11-18.0, cut at the lake's level with [Copernicus DEM GLO-30](https://spacedata.copernicus.eu/collections/copernicus-digital-elevation-model) (produced using Copernicus WorldDEM-30 © DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018 provided under COPERNICUS by the European Union and ESA); Toronto's dates cited per piece; see [Lake shores](#lake-shores) | ODbL 1.0, separate database (`hydrology/lake_shores.bin`, `hydrology/lake_shores.json`) | [Lake shore bake](../tools/bakers/bake_lake_shores.py) |
| Lake outlines (every lake on the lake map) | [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) via [Overture Maps](https://overturemaps.org) base theme, release 2026-11-18.0; Natural Earth 1:10m lakes 5.0.0 (public domain) where OpenStreetMap lacks a lake; see [Lake outlines](#lake-outlines) | ODbL 1.0, separate database (`hydrology/lake_outlines.bin`) | [Lake outline bake](../tools/bakers/bake_lake_outlines.py) |
| Made land (old harbour shores, Zuiderzee polders, Amsterdam's IJ and lakes, New Orleans' lakefront and canals, the land lost in Abu Qir Bay) | Street lines, boundaries and water of [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) via [Overture Maps](https://overturemaps.org) transportation, divisions and base themes, release 2026-11-18.0, dated from the sources each piece names; see [Made land](#made-land) | ODbL 1.0, separate database (`hydrology/made_land.json`) | [Made land trace](../tools/bakers/trace_made_land.py), [polders](../tools/bakers/trace_polders.py), [islands](../tools/bakers/trace_islands.py), [canals](../tools/bakers/trace_canals.py), [districts](../tools/bakers/trace_districts.py), [Amsterdam](../tools/bakers/trace_amsterdam.py), [New Orleans](../tools/bakers/trace_new_orleans.py), [Abu Qir Bay](../tools/bakers/draw_abu_qir_bay.py) |
| Gorges cut at dams (Black Canyon at the Hoover Dam; the reservoir table's canyon dams) | Water of [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) via [Overture Maps](https://overturemaps.org) base theme, release 2026-11-18.0; Copernicus GLO-30 and GLO-90 DEMs; Bureau of Reclamation river levels; Global Dam Watch v1.0; see [Gorges at dams](#gorges-at-dams) | ODbL 1.0, separate database (`hydrology/gorges.json`); GLO-30/GLO-90 © DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018, provided under COPERNICUS by the EU and ESA; Global Dam Watch CC BY 4.0 | Hand-run survey (Black Canyon), [dam gorges](../tools/bakers/bake_dam_gorges.py) |
| Simple dam walls (the reservoir table's canyon dams) | Global Dam Watch v1.0 (dam names, barrier points, lengths); Copernicus GLO-90 DEM (the wall's line, the gorge's floor); GRanD v1.3 fill years; see [Gorges at dams](#gorges-at-dams) | CC BY 4.0; GLO-90 © DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018, provided under COPERNICUS by the EU and ESA (`landmarks/dam_walls.json`) | [Dam gorges](../tools/bakers/bake_dam_gorges.py) |
| Lighthouses, harbour lights and lightships of England and Wales | Buxton-Dunn, Alvarez-Palau, Bogart & Shaw-Taylor (2020), [Historical light aids to navigation 1514–1911](https://doi.org/10.5255/UKDA-SN-854172), UK Data Service; those standing today from [OpenStreetMap contributors](https://www.openstreetmap.org/copyright), and which stand off the shore via [Overture Maps](https://overturemaps.org) base theme, release 2026-11-18.0; see [Lights of England and Wales](landmarks/lighthouses/) | CC BY-NC-SA 4.0, separate database (`landmarks/lighthouses/lights.json`), **non-commercial**; ODbL 1.0, separate database (`landmarks/lighthouses/standing.json`, `landmarks/lighthouses/moved.json`) | [Lighthouse bake](../tools/bakers/bake_lighthouses.py) |
| Building heights (chosen skylines) | [OpenStreetMap contributors](https://www.openstreetmap.org/copyright), Microsoft ML Buildings and USGS lidar heights via [Overture Maps](https://overturemaps.org) buildings theme, release 2026-11-18.0; plans in [`culture/skylines.json`](culture/skylines.json); sections of Manhattan's and San Francisco's buildings from [USGS 3DEP lidar](https://registry.opendata.aws/usgs-lidar/); Manhattan's 1929 and 1991 heights scaled by [NYC Open Data](https://opendata.cityofnewyork.us)'s Building Footprints; see [Skylines](#skylines) | ODbL 1.0, separate database (`culture/skylines/`) | [Skyline bake](../tools/bakers/bake_skylines.py), [eras](../tools/bakers/bake_skyline_eras.py) |
| [Present-day metro buildings](#present-day-metro-buildings) | [Overture Maps buildings](https://docs.overturemaps.org/attribution/#buildings) 2026-11-18.0 and, for surveys from 2027 on, 2026-12-16.0, [MLIT Project PLATEAU](https://www.mlit.go.jp/plateau/) LOD1, [3DBAG v20250903](https://data.3dbag.nl/), [IGN BD TOPO v3.4](https://geoservices.ign.fr/bdtopo), [CNBH-10m v1](https://zenodo.org/records/7923866), Google's [Open Buildings 2.5D Temporal](https://sites.research.google/gr/open-buildings/temporal) (2023) and [GHS-BUILT-H R2023A](https://doi.org/10.2905/85005901-3A49-48DD-9D19-6261354F56FE) | ODbL 1.0, separate database (PLATEAU, 3DBAG, CNBH-10m and Google's heights CC BY 4.0; IGN BD TOPO Etalab Licence Ouverte 2.0) | [Metro bake](../tools/bakers/bake_metro_buildings.py) |
| Present-day lakes (rivers, recent eras) | Natural Earth 1:10m lakes 5.0.0 and HydroLAKES v1.0; see [Present-day lake map](#present-day-lake-map-natural-earth) | Public domain and CC BY 4.0 | Rivers and lakes Task 8b (`timefly_bake.lakemap`) |
| Present-day estuary rendering | [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) via OpenFreeMap and OpenMapTiles, reviewed against ESA WorldCover 2021, HydroRIVERS v1 discharge | ODbL 1.0, separate asset | [Estuary bake](../tools/bakers/hybrid/estuaries.py) |
| Modern hybrid routing | [HydroRIVERS v1](https://www.hydrosheds.org/products/hydrorivers), Lehner & Grill (2013), plus curated courses | HydroSHEDS attribution terms | [Hybrid bake](../tools/bakers/hybrid/README.md) |
| Curated river baseline | Natural Earth 1:10m rivers + lake centerlines 5.1.2; see [Today's river courses](#todays-river-courses-natural-earth) | Public domain | Rivers and lakes Task 11b (`timefly_bake.rivers_today`) |
| Ridged steps into today's courses (rivers, recent eras) | Derived from the region tiles (ETOPO 2022 60″) and the river courses above; see [Ridged steps](#ridged-steps-into-todays-courses) | NOAA NCEI public data; cite doi:10.25921/fd45-gt74 | Rivers and lakes Task 11g (`timefly --bake-ridged-steps`) |
| Cultural chronology | `data/culture/civilizations.csv`, the owner's hand-made sheet; corrections and flagged dates in [`culture/CORRECTIONS.md`](culture/CORRECTIONS.md) | The owner's own compilation; no separate licence (owner, 2026-12-02) | Milestone 5 import |
| Culture regions (captions, attribution) | Natural Earth 1:50m admin-0 countries and admin-1 provinces 5.1.2, selected per `culture/region_outlines.json`; see [Culture regions](#culture-regions-natural-earth) | Public domain | Milestone 5 Task 3 (`timefly_bake.regions`) |
| Land use and population (HYDE 3.3) | HYDE 3.3, Klein Goldewijk et al., Utrecht University, doi:10.24416/UU01-94FNH0; see [Land use](#land-use-hyde-33) | CC BY 4.0; cite Klein Goldewijk et al. 2017 (ESSD 9, 927–953) | Milestone 5 Task 7 (`timefly_bake.landuse`), baked on the owner's machine and committed |
| Forest clearance floor (KK09) | KK09 anthropogenic land cover change scenarios for Europe, Kaplan & Krumhardt 2018, doi:10.1594/PANGAEA.893758; see [Clearing floor](#clearing-floor-kk09) | CC BY 3.0; cite Kaplan, Krumhardt & Zimmermann 2009 (QSR 28, 3016–3034) | `timefly-bake landuse-kk09` (`timefly_bake.landuse`), read on the owner's machine and applied to the committed steps |
| Human arrival (land use before HYDE, presence) | Hand-drawn landmass outlines in `culture/human_arrival_outlines.json`, each with a cited earliest-occupation age; see [Human arrival](#human-arrival) | Facts with citations; the outlines are the project's own | Milestone 5 Task 7 (`timefly_bake.landuse`) |
| Forager camps and traditional house audit (D-PLACE) | [D-PLACE](https://github.com/D-PLACE) `dplace-dataset-binford` v3.3 (Binford 2001) and `dplace-dataset-ea` v3.3 (Murdock et al. 1999; Gray 1999); Kirby et al. (2016), [doi:10.1371/journal.pone.0158391](https://doi.org/10.1371/journal.pone.0158391); Köppen-Geiger 1901–1930, Beck et al. (2023); see [Forager camps and traditional house audit (D-PLACE)](#forager-camps-and-traditional-house-audit-d-place) | CC BY-NC 4.0, separate files (`culture/forager_camps.json`, [`docs/testing/m5/dplace-house-audit.md`](../docs/testing/m5/dplace-house-audit.md)), **non-commercial** | [D-PLACE bake](../tools/bakers/bake_dplace.py) |
| Great Wall course (landmarks) | [OpenStreetMap contributors](https://www.openstreetmap.org/copyright); see [Great Wall course](#great-wall-course) | ODbL 1.0, separate asset | [Great Wall bake](../tools/bakers/bake_great_wall.py) |
| Canal courses (landmarks) | [OpenStreetMap contributors](https://www.openstreetmap.org/copyright); dates and widths in [`landmarks/canal_sources`](landmarks/canal_sources); see [Canal courses](#canal-courses) | ODbL 1.0, separate asset | [Canal bake](../tools/bakers/bake_canals.py), [Panama bake](../tools/bakers/bake_panama.py), [Amsterdam bake](../tools/bakers/bake_amsterdam.py), [Venice rii bake](../tools/bakers/bake_venice_rii.py), [Rideau bake](../tools/bakers/bake_rideau.py), [boat towns bake](../tools/bakers/bake_boat_towns.py) |
| New York's ferries | [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) (routes, stops, piers) and USDA NAIP aerial photographs (landings, public domain); see [Harbor ferries](#harbor-ferries) | ODbL 1.0, separate database ([`culture/ferries.json`](culture/ferries.json)) | [Ferry bake](../tools/bakers/bake_ferries.py) |
| New York's double-ended ferries | Lines read off maps of 1855 and the 1890s (public domain) and lists of ferries; slips fitted to the game's own shore; see [Double-ended ferries](#double-ended-ferries) | The project's own ([`culture/double_enders.json`](culture/double_enders.json)) | [Double-ender bake](../tools/bakers/bake_double_enders.py) |
| Ferries of the world's other harbors | [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) (today's terminals, by way of Overture Maps), operators' pages and articles cited in the table; landings fitted to the game's own shore; see [World ferries](#world-ferries) | ODbL 1.0, separate databases ([`ports/ferry_harbours.json`](ports/ferry_harbours.json), [`culture/world_ferries.json`](culture/world_ferries.json)) | [World ferry bake](../tools/bakers/bake_world_ferries.py) |
| The Steamboat Natchez's harbor cruise at New Orleans | [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) (the river's banks, by way of Overture Maps) and the operator's description of the cruise; see [River cruises](#river-cruises) | ODbL 1.0, separate database ([`culture/river_cruises.json`](culture/river_cruises.json)) | By hand |
| Nazca lines (landmarks) | [OpenStreetMap contributors](https://www.openstreetmap.org/copyright); see [Nazca lines](#nazca-lines) | ODbL 1.0, separate database ([`landmarks/nazca.json`](landmarks/nazca.json)) | [Nazca bake](../tools/bakers/bake_nazca.py) |
| Surveyed city hills (region terrain) | Knobs fitted to [Copernicus DEM GLO-30](https://spacedata.copernicus.eu/collections/copernicus-digital-elevation-model) (produced using Copernicus WorldDEM-30 © DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018 provided under COPERNICUS by the European Union and ESA), over the region tiles (ETOPO 2022 60″); summit heights cited per hill in [`landmarks/hills.json`](landmarks/hills.json) | Copernicus DEM licence (free use with the attribution above); the knobs are the project's own fit | [Hill fit](../tools/bakers/fit_hills.py), compiled in |
| San Francisco's hills (region terrain) | [USGS 3D Elevation Program](https://www.usgs.gov/3d-elevation-program) 1/3 arc-second, tile n38w123, bare-earth heights in metres NAVD 88, read 2026-12-30 and sampled at 24 m; see [Surveyed city ground](#surveyed-city-ground) | Public domain | [City ground bake](../tools/bakers/bake_city_ground.py), compiled in ([`terrain/city_ground.bin`](terrain/city_ground.bin)) |
| Castle Nick and the Whin Sill crags (region terrain) | [Environment Agency 1 m LiDAR composite DTM](https://www.arcgis.com/home/item.html?id=f9c4694d7d5140638536c4afe4119e6d), bare-earth elevations in metres ODN. Surveyed 8 January 2018 (composite index P_10668), cropped to 2 × 1.05 km and sampled at 2 m. The fit raises the milecastle saddle and its flanking crags in [the hills table](landmarks/hills.json). | © Environment Agency copyright and/or database right 2025. All rights reserved. [Open Government Licence v3.0](https://www.nationalarchives.gov.uk/doc/open-government-licence/version/3/) | Shared analytic ground and terrain mesh |
| Fine relief boxes (canyon, Olympus, La Paz, Kotor, Višegrad, Gjirokastër, Xochimilco, Takachiho, Edmonton and great waterfall terrain) | [Copernicus DEM GLO-30](https://spacedata.copernicus.eu/collections/copernicus-digital-elevation-model) (produced using Copernicus WorldDEM-30 © DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018 provided under COPERNICUS by the European Union and ESA; all rights reserved), its 6″ cell means less the region tiles' ETOPO 2022 60″ ground, per box in [`terrain/fine_relief.bin`](https://github.com/adsouza/time-fly-data/blob/main/tables/terrain/fine_relief.bin) (14 canyons, read 2026-12-11, Mount Olympus, read 2026-12-22, La Paz's bowl, read 2026-12-24, and 11 hilly towns with outdoor escalators, Xochimilco and Takachiho, read 2026-12-28, the country round 66 great waterfalls, read 2026-12-29 and 2026-12-31, and Edmonton's river valley, read 2026-12-30; the tiles the bake lists) | Copernicus DEM licence (free use with the attribution above) | [Fine relief bake](../tools/bakers/bake_fine_relief.py), fetched by the web build |
| 37 great waterfalls (Niagara, Victoria, Iguazu, Angel, Kaieteur, Yosemite, Gullfoss and the 30 of [falls.json](../tools/bakers/falls/falls.json)) | Ground: USGS 3D Elevation Program 1/3 arc-second (Niagara, Yosemite, Yellowstone, Shoshone, Multnomah), [Copernicus DEM GLO-30](https://spacedata.copernicus.eu/collections/copernicus-digital-elevation-model) (the broad rivers above Niagara, Victoria and Iguazu, and every falls not named here; produced using Copernicus WorldDEM-30 © DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018 provided under COPERNICUS by the European Union and ESA; all rights reserved), [ArcticDEM v4.1](https://www.pgc.umn.edu/data/arcticdem/) 2 m (Gullfoss, Dettifoss, Goðafoss, Skógafoss, Seljalandsfoss, Vøringsfossen and Virginia Falls; Polar Geospatial Center). Rivers, islands and the edges: [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) via Overture Maps 2026-12-16.0; see [Great waterfalls](#great-waterfalls) | USGS: public domain; Copernicus DEM licence; ArcticDEM CC BY 4.0; ODbL 1.0, separate database ([`terrain/falls.bin`](terrain/falls.bin)) | [Waterfall bake](../tools/bakers/falls/export.py), compiled in |
| 39 more waterfalls (Churchill Falls, Ruacana, Shivanasamudra, the Great Falls of the Missouri and of the Potomac, Shawinigan, Dynkur and the rest of [listed.json](../tools/bakers/falls/listed.json)), which the game makes for itself | Brinks and river lines: [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) by way of [Overture Maps](https://overturemaps.org); levels: [Copernicus DEM GLO-30](https://spacedata.copernicus.eu/collections/copernicus-digital-elevation-model) (produced using Copernicus WorldDEM-30 © DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018 provided under COPERNICUS by the European Union and ESA); heights and flows: Wikipedia, Wikidata and two travel guides, named per falls in that list; see [Listed falls](#listed-falls) | ODbL 1.0, separate database ([`terrain/listed_falls.json`](terrain/listed_falls.json)) | [Listed falls bake](../tools/bakers/falls/listed.py), compiled in |
| Rock layers on canyon walls (canyon terrain) | Hand-written in [`terrain/strata.json`](terrain/strata.json): the Grand Canyon's units from the USGS Bright Angel Trail section, Canyonlands' from the NPS Island in the Sky section, the other eight canyons' dominant layered rock at a typical bed thickness; colours chosen to match photographs | Project data | none (hand-written) |
| Recorded cities and their populations (city fabric) | Chandler (1987) and Modelski (2003) as digitised by Reba, Reitsma & Seto 2016; see [Recorded cities](#recorded-cities-reba-reitsma-and-seto-2016) | Openly shared with citation (SEDAC, doi:10.7927/H4ZG6QBX); cite Reba, Reitsma & Seto 2016 (Sci Data 3:160034) | `timefly-bake cities` (`timefly_bake.cities`), compiled in |
| City sizes from 1950 (which cities the globe names first) | Natural Earth 1:10m populated places 5.1.2, whose series from 1950 are the United Nations' World Urbanization Prospects; see [City sizes from 1950](#city-sizes-from-1950-natural-earth) | Public domain | [World city bake](../tools/bakers/bake_world_cities.py) |
| City walls (traced) | [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) via [Overture Maps](https://overturemaps.org) base theme, release 2026-11-18.0; dates in [`culture/cities/walls.json`](culture/cities/walls.json); see [City walls](#city-walls) | ODbL 1.0, separate database (`culture/cities/walls.tfl`) | [City wall bake](../tools/bakers/bake_city_walls.py) |
| Historical city outlines and blocks (1929) | [Atlas of Urban Expansion](https://atlasofurbanexpansion.org/historical-data), 2016. See [sources and limitations](#atlas-of-urban-expansion-1929) | Redistribution terms for derived data unconfirmed | [Atlas bake](../tools/bakers/bake_atlas_cities.py) |
| Nanjing's extent about 1950 | US Army Map Service plan of 1955 and map of 1945 (revised from a British War Office map of 1927), scans courtesy of the [University of Texas Libraries](https://maps.lib.utexas.edu/maps/); see [Nanjing in 1950](#nanjing-in-1950) | Public domain (1955 plan); see the section for the 1945 map | Traced by hand |
| Modern city outlines (city fabric, 1974, 1991 and Present) | European Commission, Joint Research Centre: [GHS-BUILT-S R2023A](https://human-settlement.emergency.copernicus.eu/ghs_buS2023.php) (Pesaresi & Politis 2023), epochs 1975, 1990 and 2020, WGS84 at 3 arcseconds; see [Modern city outlines](#modern-city-outlines) | Free reuse with acknowledgement of the source ([Commission reuse notice](https://ec.europa.eu/info/legal-notice_en), CC BY 4.0) | [GHSL bake](../tools/bakers/bake_ghsl_cities.py) |
| Modern city people (city fabric density, 1974, 1991 and Present) | European Commission, Joint Research Centre: [GHS-POP R2023A](https://human-settlement.emergency.copernicus.eu/ghs_pop2023.php) (Schiavina et al. 2023), epochs 1975, 1990 and 2025, WGS84 at 3 arcseconds; see [Modern city outlines](#modern-city-outlines) | Free reuse with acknowledgement of the source ([Commission reuse notice](https://ec.europa.eu/info/legal-notice_en), CC BY 4.0) | [People bake](../tools/bakers/bake_ghsl_people.py) |
| Modern metro anchors (city fabric, 1991 and Present) | European Commission, Joint Research Centre: [GHS-UCDB R2024A](https://human-settlement.emergency.copernicus.eu/ghs_ucdb_2024.php) (Mari Rivero et al. 2024), urban centres of 500,000 people or more in 2025; see [Modern city outlines](#modern-city-outlines) | Free reuse with acknowledgement of the source ([Commission reuse notice](https://ec.europa.eu/info/legal-notice_en), CC BY 4.0) | [Anchor script](../tools/bakers/bake_modern_anchors.py) |
| Manhattan's shopping streets (1974 stop on) | [NYC Open Data](https://opendata.cityofnewyork.us), City of New York: [storefront registry 2025](https://data.cityofnewyork.us/d/92iy-9c3n), [PLUTO](https://data.cityofnewyork.us/d/64uk-42ks) and [street centrelines](https://data.cityofnewyork.us/d/inkn-q76z), read 2026-12-27; see [the file's notes](buildings/modern/README.md#manhattan) | Public data of the City of New York ([terms of use](https://www.nyc.gov/main/terms-of-use)) | [Manhattan shop bake](../tools/bakers/bake_manhattan_shops.py) |
| Manhattan's LinkNYC kiosks (Present) | [NYC Open Data](https://opendata.cityofnewyork.us), City of New York: [LinkNYC kiosk locations](https://data.cityofnewyork.us/d/s4kf-3yrf), read 2026-12-29; see [the file's notes](kiosks/README.md) | Public data of the City of New York ([terms of use](https://www.nyc.gov/main/terms-of-use)) | [Kiosk bake](../tools/bakers/bake_link_kiosks.py) |
| New York's playground sprinklers (Present) | [NYC Open Data](https://opendata.cityofnewyork.us), City of New York: [spray showers](https://data.cityofnewyork.us/d/ckaz-6gaa) of the Department of Parks and Recreation, read 2026-12-28; see [the file's notes](buildings/modern/README.md#new-yorks-sprinklers) | Public data of the City of New York ([terms of use](https://www.nyc.gov/main/terms-of-use)) | [Spray shower bake](../tools/bakers/bake_spray_showers.py) |
| Other cities' shopping streets (1974 stop on) | [Overture Maps](https://overturemaps.org) places theme, release 2026-11-18.0, on the streets of [OpenStreetMap contributors](https://www.openstreetmap.org/copyright); see [the file's notes](buildings/modern/README.md#shopping-streets) | Places: [CDLA Permissive 2.0](https://cdla.dev/permissive-2-0/), Foursquare's Apache 2.0, AllThePlaces' CC0; the table: ODbL 1.0 | [Shopping street bake](../tools/bakers/bake_shop_streets.py) |
| Recorded clearings (islands HYDE leaves unknown) | Hand-kept boxes, years and shares in [`landuse/recorded_clearings.json`](landuse/recorded_clearings.json), each with its sources; see [Recorded clearings](#recorded-clearings) | The project's own approximations from the cited facts | Compiled in; no bake |
| Walrus haulouts | USGS [Pacific Walrus Coastal Haulout Database 1852-2016](https://doi.org/10.5066/F7RX994P) (Fischbach, Kochnev, Garlich-Miller and Jay 2016); see [Walrus haulouts](ecology/README.md#walrus-haulouts) | CC0 1.0 (`ecology/walrus_haulouts.json`) | [Haulout table](../tools/bakers/bake_walrus_haulouts.py), compiled in |
| Late-Quaternary and modern mammal ranges | [PHYLACINE 1.2](https://doi.org/10.5061/dryad.bp26v20) (Faurby et al. 2018, *Ecology* 99:2626) / v1.2.1 ([doi:10.5281/zenodo.3690867](https://doi.org/10.5281/zenodo.3690867)); see [PHYLACINE 1.2.1 mammal ranges](#phylacine-121-mammal-ranges) | CC0 1.0 (`ecology/phylacine_ranges.bin`) | [Range bake](../tools/bakers/bake_phylacine_ranges.py), compiled in |
| Animal, crop and livestock ranges | Hand-kept boxes and dates in [`ecology/`](ecology/README.md) | The project's own approximations | Compiled in; no bake |

## Pinned downloads (`data/sources.json`)

`data/sources.json` lists every raw file the bake reads, with its URL, path under `data/raw/`,
SHA-256, size in bytes and licence: the PaleoDEM archive, the two plate-model archives, the 27
ICE-6G_C slices, the sea-level file, ETOPO 2022, the Köppen-Geiger archive, the Natural Earth lakes, rivers, land polygons and 1:50m country and province borders, and the three recorded-city tables (41 files). The URLs and checksums are
the ones in the tables below (`tools/bake/tests/test_fetch.py` checks that they agree). The
PaleoDEM report PDF is reference reading for the age table, not a bake input, so it is not
listed and CI never downloads it.

`cd tools/bake && uv run timefly-fetch --sources ../../data/sources.json --raw ../../data/raw`
skips files that already match, downloads the rest to a temporary name, checks size and
SHA-256, then renames; any mismatch deletes the download and fails naming the file. Certificate
verification is never disabled. The ICE-6G_C host sends only its leaf certificate, without the
Sectigo Public Server Authentication CA OV R36 intermediate, which OpenSSL (Python, Linux CI)
cannot complete on its own (macOS curl can). For exactly that failure ("unable to get local
issuer certificate") the fetcher requires the configured host and matching Sectigo issuer URL.
It refuses redirects, downloads that one intermediate (at most 16 KB, must be a CA,
not self-signed, and the leaf's issuer), and retries with the system roots plus it.
Partial chains are disallowed, so the chain must still end at a system root (here
Sectigo Public Server Authentication Root R46). Hostname checks and the
SHA-256 pins are unchanged (owner decision, 2026-11-22). CI
(`.github/workflows/linux-package.yml`, `pages.yml` and `ci.yml`'s `real-data` job) runs it
with `data/raw/` cached under the hash of `sources.json`; the three share the baked globe, tiles
and climate caches too. The tiles key hashes only the tile bake's own modules, `uv.lock` and the
ETOPO and Köppen pins (`tools/bake/timefly_bake/cache_key.py`), so a change to another baker
does not rebake them. The `real-data` job then runs the `#[ignore]`d tests that read the real
bake, as listed in `tools/dev/real-data-tests.sh` (a test whose ignore reason names the real
bake, the climate grids or `assets/` must be on its CI list or its hand-run list).

**Globe data in Linux packages (Task 11, checked 2026-11-22).** The `.deb` and Flatpak
ship the baked globe (`crates/timefly/assets/data/globe`, without `bake.log`) and omit its
raw inputs. Citations appear in `/usr/share/doc/time-fly/copyright` and the in-game credits.

- PaleoDEMs and plate model: CC BY 4.0 allows redistribution of adapted material with
  attribution, a licence link and a note of changes; `credits.txt` carries all three.
- ICE-6G_C: no licence stated; the project owner approved distributing the baked derivatives
  with citation and credit on 2026-11-22 (see [ICE-6G_C](#ice-6g_c-vm5a)).
- Spratt & Lisiecki sea level: NOAA NCEI public data, redistributable with the requested
  citation of the publication and dataset DOI.

No recorded licence forbids shipping the baked derivatives.

## Plate model

The rotation and static-polygon files that accompany the Scotese & Wright (2018) PaleoDEMs, taken
from the GPlates plate-model registry entry `scotese_and_wright2018`, which declares version
`10.5281/zenodo.5460860`: the same Zenodo record as the PaleoDEMs.

| File | URL | SHA-256 |
|---|---|---|
| `data/raw/plates/Rotations.zip` | https://repo.gplates.org/webdav/pmm/scotese_and_wright2018/Rotations.zip | `73a92b7734b6e7471a15a116703886b9d030f6da7f00172e593abbdf300f2031` |
| `data/raw/plates/StaticPolygons.zip` | https://repo.gplates.org/webdav/pmm/scotese_and_wright2018/StaticPolygons.zip | `27dbc00cbd0bff840198706d306571eecfff62781fe4dfd49d396d73463f77d2` |

The same pins are in `data/sources.json`. The archives hold one file each:

- `Rotations/Scotese_Wright_PlateModel.rot` (79,521 bytes, PLATES4 format). Header: "PALEOMAP Plate
  Model m15g60_v2d3, for use with Plate Polygons ContOCeanPolyv10u_v2d3, by CR Scotese 02/01/2016".
  317 rotation sequences over 257 moving plate IDs, with ages from −250 Ma (future) to 1100 Ma.
- `StaticPolygons/Scotese_Wright_ContinentalPolygons.gpml` (2,596,672 bytes). 240 features, 245
  polygons, 150 plate IDs. Continental polygons only: ocean floor has no plate and shows the ocean
  shell.

Nothing needs unpacking: `timefly-bake` reads the archives where they are and copies only the
members it needs (by base name, size-checked) into a temporary directory. To look inside by hand,
unzip into a scratch directory outside `data/raw/` and only parse the contents. Nothing under
`data/raw/` is committed.

- **Citation:** Scotese, C.R. & Wright, N. (2018). *PALEOMAP Paleodigital Elevation Models
  (PaleoDEMS) for the Phanerozoic.* Zenodo. https://doi.org/10.5281/zenodo.5460860
- **Licence and redistribution:** CC BY 4.0 (the Zenodo record). Derived bake outputs may ship with
  the game provided the credits carry the citation above; the raw archives are not redistributed.
- **Reconstruction anchor:** plate 0, the PALEOMAP paleomagnetic frame in which the PaleoDEMs are
  published. Plate 001 ("Hot Spot to PMAG") is identity relative to 0 throughout. Checked on the
  real files (smoke check, Task 5): polygons reconstructed with anchor 0 contain 100%, 93%, 91% and
  95% of PaleoDEM land at 0, 65, 250 and 540 Ma, against 56%, 53%, 65% and 63% for the same
  polygons spun 30° about the pole.
- **What the bake exports:** total rotations (`RotationModel.get_rotation` without `from_time`)
  relative to plate 0 at the 1 Myr samples from 0 to 540 Ma, the PaleoDEM reconstruction ages
  (including 385.2 and 390.5 Ma), every sequence start and end in that range, and the midpoint of
  any span where a plate is missing between two valid samples. Missing circuits are exported as
  invalid, never as identity. Ages outside 0–540 Ma are dropped.
- **Quirks in this release:** plate 198 (Precordillera terrane) has a constant non-identity
  rotation at 0 Ma, so present-day orientation uses the table's age-0 rotation rather than
  identity. Plate 617 has polygons but no rotation sequence, so it is always invalid. Plates 601,
  602, 604, 606, 610 and 614 have no circuit between 305.0 and 305.01 Ma. No cube texel centre at
  sizes 8 or 64 lies in two polygons (or in one plate's polygons over disjoint intervals), so in
  practice each footprint cell holds at most one entry; overlaps in the era frame come from plate
  motion.
- **Footprint dilation:** after polygon assignment, every unowned cell within K cells (8-connected,
  across cube faces) of an owned cell joins the nearest plate by breadth-first distance (ties to
  the lowest plate ID) with that cell's interval list (`--footprint-dilate-cells`, default 2 at
  cube size 128, scaled with the cube size, 0 at the cube-8 test fixture). This closes
  quantisation cracks between plates; dilated cells over water still render as ocean.
- **Coverage mask (PaleoDEM channel G):** 1 where some plate with a valid rotation at the frame's
  source reconstruction age has a footprint cell, valid at that age, under the texel (the
  renderer's "covered" rule, dilated footprints included), else 0. The ocean shell shows the
  frame's own land where G is 0, which fills gaps that open between drifting polygons exactly at
  frame ages; between frames that land morphs rather than drifts.

## PaleoDEMs

The 1° netCDF PaleoDEMs linked from the
[EarthByte PaleoDEM resource](https://www.earthbyte.org/paleodem-resource-scotese-and-wright-2018/)
(Zenodo record [10.5281/zenodo.5460860](https://doi.org/10.5281/zenodo.5460860)), and the report
whose Table 1 gives each map's reconstruction age.

| File | URL | SHA-256 |
|---|---|---|
| `data/raw/paleodem/Scotese_Wright_2018_Maps_1-88_1degX1deg_PaleoDEMS_nc.zip` (9,302,291 bytes) | https://www.earthbyte.org/webdav/ftp/Data_Collections/Scotese_Wright_2018_PaleoDEM/Scotese_Wright_2018_Maps_1-88_1degX1deg_PaleoDEMS_nc.zip | `7014767a168c28d3762f55117ebafcd0f6b6b90029a495e2d14fd23f94abc16d` |
| `data/raw/report/Scotese_Wright2018_PALEOMAP_PaleoDEMs.pdf` (6,840,972 bytes) | https://www.earthbyte.org/webdav/ftp/Data_Collections/Scotese_Wright_2018_PaleoDEM/Scotese_Wright2018_PALEOMAP_PaleoDEMs.pdf | `8a5fca14f9860d148427a56cec241b4fc5b4108ff91bb867e8b68bde1392edac` |

- **Citation:** Scotese, C.R. & Wright, N. (2018). *PALEOMAP Paleodigital Elevation Models
  (PaleoDEMS) for the Phanerozoic.* PALEOMAP Project. https://doi.org/10.5281/zenodo.5460860
- **Licence:** CC BY 4.0 (`License.txt` in the archive, and the Zenodo record). Baked frames may
  ship with the game with the citation in the credits; the raw archive is not redistributed.
- **Unpacking:** not needed; `timefly-bake` copies the `.nc` members (archive folder
  `Scotese_Wright_2018_Maps_1-88_1degX1deg_PaleoDEMS_nc_v2/`) into a temporary directory by base
  name and only parses them.

**Archive contents.** 109 `.nc` files (not 88: the map numbering has half steps such as 43.5 and
84.1 and skips 2–2.5 and 4), one per 5 Myr from 0 to 540 Ma. Also GPlates raster caches
(`*.gplates.cache`), `All_Maps.gpml` and `PaleoAtlasTimeIntervalsv22b copy.csv` (the report's
Appendix I with the same columns as Table 1); the bake ignores all three.

**netCDF schema** (identical in all 109 files, checked by script):

- NETCDF4, CF-1.5/COARDS, written by GMT 5.4.1 `grdsample -I1d` from finer grids.
- Variables `lon(lon)` float64, 361 values −180…180, and `lat(lat)` float64, 181 values −90…90
  ascending; both grid-registered at whole degrees with ~2e-11° float noise. `z(lat, lon)` float32,
  `_FillValue` NaN, no units attribute (the report gives metres). No NaNs in any file.
- The 180° column duplicates the −180° column exactly in every file; `load_paleodem` drops it, so
  grids load as 181 × 360 with longitudes −180…179.
- Pole rows are not single-valued: 97 of the 218 vary by more than 100 m (up to 13,880 m, Map60 south
  pole); Map01's south pole row is 0 m. Isolated spikes exist (Map88 has one 9,000 m cell at
  58° S, 163° E). These are source artefacts; the bake samples them as published.

**Age mapping.** `data/paleodem_ages.csv` has one reviewed row per file: `filename`, `map_number`,
`label` (Table 1 stratigraphic age text, verbatim), `timeline_age_myr`, `source_rotation_age_myr`
and `notes`. `timefly_bake.paleodem.list_paleodem_files` requires every `.nc` file in the directory
to have exactly one row, strictly ascending timeline ages, a present-day source first and the
540 Ma frame last.

- **Source rotation age** = Table 1 "Plate Tectonic Model Age", which the report's footnote 3
  defines as the age in the PALEOMAP Global Plate Model v2d3 to use for plate reconstructions:
  exactly 0, 5, 10, … 540 Ma.
- **Timeline age** = Table 1 stratigraphic age (Ogg et al. 2012), e.g. 66 Ma for the KT-boundary
  map reconstructed at 65 Ma. Two exceptions: the present-day map sits at 0.030 Myr, the PaleoDEM
  bridge frame of the globe timeline (plan Task 7), and the Cambrian/Precambrian map (541 Ma
  stratigraphic) sits at 540 Ma, the slider's oldest stop. 86 of 109 frames have a timeline age
  different from their reconstruction age.
- **What filename ages encode:** the plate model age for 107 files (e.g. `KT_Boundary_65Ma` for a
  66 Ma map, `540Ma` for a 541 Ma map), but the stratigraphic age for Map67.5 (`385.2Ma`, plate
  age 385) and Map68 (`390.5Ma`, plate age 390). The bake therefore never parses them. Each file's
  `history` attribute names the finer source grid it was resampled from; those names carry the
  stratigraphic ages (`…KT_Boundary_66Ma.nc`, `…541Ma.nc`), with older estimates for Map03 (4.0),
  Map13 (52.2), Map14 (55.8) and Map15 (60.6) where Table 1 now gives 4.47, 51.9, 56 and 61.
- **Table 1 vs the files:** Table 1 lists 116 maps from 0 to 540 Ma. The 7 without a file are
  rows 2, 2.1–2.4 (Pleistocene, plate age 0, drawn on the modern base map) and 2.5 and 4
  (Pliocene/latest Miocene, plate age 5). So no source lies between 30 ka and 4.47 Ma other than
  the present-day map. The PDF numbers the 315, 320 and 325 Ma maps 60, 61 and 61.5; the filenames
  and Appendix I CSV number them 59.5, 60 and 61. All ages agree.
- The Task 5 rotation export also samples 385.2 and 390.5 Ma; with this mapping the required
  source rotation ages are the 5 Myr series, all already on the 1 Myr grid.

## ICE-6G_C (VM5a)

The author's 1° netCDF slices of the ICE-6G_C (VM5a) glacial isostatic adjustment model, one per
integer ka from 0 to 26 ka BP (the owner chose these over the PMIP4 10′ series: 15.7 MB against
~1 GB, and a 128-texel cube face is ~0.7° per texel anyway).

| Files | URL pattern | SHA-256 |
|---|---|---|
| `data/raw/ice6g/I6_C.VM5a_1deg.<k>.nc.gz`, k = 0…26 (27 files, 15,651,848 bytes) | `https://www.atmosp.physics.utoronto.ca/~peltier/datasets/Ice6G_C_VM5a/I6_C.VM5a_1deg.<k>.nc.gz` | one per file in `data/sources.json` (the source publishes none); e.g. k = 0 `ca6262d23cdae07e3ed286e8b3c6cabcc4327db63caec70fa4096811bb0f6f88`, k = 26 `f219b296032f0850772c3a26b90b0072a140ac307e4e0a0ebe5937ecaf401b95` |

- **Citation** (the files' `Acknowledgement` attribute asks for both): Argus, D.F., Peltier, W.R.,
  Drummond, R. & Moore, A.W. (2014). The Antarctica component of postglacial rebound model
  ICE-6G_C (VM5a) based on GPS positioning, exposure age dating of ice thicknesses, and relative
  sea level histories. *Geophys. J. Int.* 198, 537–563. https://doi.org/10.1093/gji/ggu140 —
  Peltier, W.R., Argus, D.F. & Drummond, R. (2015). Space geodesy constrains ice age terminal
  deglaciation: the global ICE-6G_C (VM5a) model. *J. Geophys. Res. Solid Earth* 120, 450–487.
  https://doi.org/10.1002/2014JB011176
- **Licence/terms:** none stated in the files or found for the download directory; the only stated
  condition is the citation request above. Baked frames ship with both citations in the credits;
  the raw files are not redistributed. The project owner approved distributing the baked
  derivatives on these terms (citation and credit only) on 2026-11-22. (The author's index page could not be fetched to check for
  further terms: its TLS certificate chain does not verify.)
- **Unpacking:** not needed; `timefly_bake.ice6g.load_ice6g` inflates each `.nc.gz` in memory and
  only parses it.

**netCDF schema** (identical in all 27 files, checked by script, Task 7): NETCDF3 classic, global
attributes `Model` "ICE=ICE-6G_C, Viscosity=VM5a", `Date` "November 14,2014", `Author`,
`Acknowledgement`, `PAPER1`, `PAPER2`. Dimensions `lat` 180 × `lon` 360; cell centres `lat`
−89.5…89.5 ascending, `lon` 0.5…359.5 (`modulo` 360), float32, identical in every file. Variables
`(lat, lon)` float32, `_FillValue` 1e20, no fill values present:

| Variable | Units | Meaning | Used |
|---|---|---|---|
| `Topo` | m | "Topography at time=k Ka (point-value altitude)": signed, bathymetry negative, relative to that slice's sea level; grounded ice surface included (Antarctica ~2,760 m at 89.5° S) | R channel |
| `sftlf` | % | land area fraction, 0–100 (fractional on coasts) | G channel, ÷100 |
| `sftgif` | % | ice area fraction, 0–100, grounded and floating (Ross Ice Shelf at 0 ka: `Topo` −642 m, `sftlf` 0, `sftgif` 100) | B channel, ÷100 |
| `orog`, `stgit`, `Topo_Diff` | m | surface altitude over land, ice thickness, `Topo` minus present | not used |

Every variable carries `time` = `'k.00 KBP'`; the loader checks it against the file number. No BP
reference year is stated, so the bake assumes 1950 CE and adds 76 years (slice k sits at
`(1000·k + 76) / 1e6` Myr). The 0 ka file is smaller (235 KB vs ~590 KB gzipped) only because its
`Topo_Diff` is all zeros; it holds the same variables. Sanity checks on the real files: at 21 ka
Bering Strait (65.5° N, 168.5° W) is land at +55 m (−38 m today), Hudson Bay lies under the ice sheet (surface ~2.7 km, `sftgif` 100%),
and the North Sea floor is exposed. Masks and `Topo` agree closely but not exactly
(at 0 ka, 557 cells have `sftlf` ≥ 50% with `Topo` < 0 and 596 the reverse), which is why the
renderer takes land/water from `sftlf`, not from the sign of `Topo`.

## Sea level

| File | URL | SHA-256 |
|---|---|---|
| `data/raw/sealevel/spratt2016-noaa.txt` (51,519 bytes) | https://www.ncei.noaa.gov/pub/data/paleo/contributions_by_author/spratt2016/spratt2016-noaa.txt | `02f56f02f709b70ac70fe5e403326272e19b42bf34ee9b1bba3b8322e1375dc1` |

- **Citation:** Spratt, R.M. & Lisiecki, L.E. (2016). A Late Pleistocene sea level stack.
  *Climate of the Past* 12, 1079–1092. https://doi.org/10.5194/cp-12-1079-2016. Dataset: NOAA
  NCEI, https://doi.org/10.25921/rd66-5820 (landing page
  https://www.ncei.noaa.gov/access/paleo-search/study/19982).
- **Licence/terms:** NOAA NCEI paleoclimate data; the file asks users to cite the publication,
  landing page, dataset DOI and access date. Not redistributed raw; the baked curve ships with the
  citation.
- **Format:** NOAA template v4, `#` comment lines, one tab-separated header row, CRLF. 799 rows,
  `age_calkaBP` 0…798 in 1 ka steps (calendar ka BP; BP = 1950 assumed, +76 years on import).
  The bake uses `SeaLev_longPC1` (metres above modern sea level, 0–798 ka; never missing) and
  ignores the short (0–430 ka) stack and the error columns.
- **Values:** −130.0 to +19.0 m. The stack is not zeroed at present: it reads +8.96 m at 0 ka and
  0 m at 5 ka. The renderer applies the curve only from the PaleoDEM bridge frame (0.030 Myr,
  where it is about −102 m) toward older ages, so the young positive values are never used.

## Baked globe assets

`cd tools/bake && uv run timefly-bake --raw ../../data/raw --out ../../crates/timefly/assets/data/globe`
reads the archives above in place and writes the generated assets to the git-ignored globe directory.

New bakes include the SHA-256 of each payload in its filename. The manifest selects the
active assets and is replaced after all of them have been written. Superseded payloads
remain available to readers using an earlier manifest. Packaging copies only referenced
assets. To reclaim space, remove the old output directory when it is no longer in use.

| Output | Count | Size (bytes) |
|---|---|---|
| `frames/f0000–f0026.<sha256>.tfgrid` ICE-6G_C, `(6,128,128,4)` f16, zstd 19 | 27 images, 28 frames (age 0 reuses 0 ka) | 6,294,972 |
| `frames/f0027–f0135.<sha256>.tfgrid` PaleoDEM, `(6,128,128,2)` f16 | 109 images and frames, 0.030–540 Myr | 9,978,180 |
| `rotations.<sha256>.tfrot` | 149 plates × 551 times, 99.32% valid (plate 617 never) | 744,577 |
| `plates.<sha256>.tfplates` | 35,795 of 98,304 cells covered, 35,797 entries | 45,880 |
| `manifest.json` | 137 frames, 799 sea-level knots, 4 attribution lines | 38,264 |
| **Total** (plus `bake.log`, 460 KB, not shipped) | | **17,101,873** |

Measured on 2026-11-22 (Apple M4, 8.2 s wall). **Compressed transfer estimate:** the payloads are
already zstd level 19, so HTTP compression gains almost nothing: `tar | gzip -9` is 17,096,111
bytes and `brotli -q 11` 16,988,218 bytes, i.e. ~17.0 MB, inside the ~20 MB target. If it is ever
exceeded, `--paleodem-step-myr N` bakes only PaleoDEMs whose reconstruction age is a multiple of
N (plus the present-day bridge and 540 Ma frames); the rotation table keeps every source age
regardless.

**Loss of reconstructed ice outside ICE-6G_C coverage:** older than 26.076 ka (game years) the globe
has no ice overlay. The Quaternary bridge uses modern terrain (the present-day PaleoDEM) shifted by
the sea-level curve, so glacial coastlines are approximated but Pleistocene ice sheets before
26 ka and all pre-Quaternary ice are absent; PaleoDEMs carry their own published sea level.

## Region tiles: ETOPO 2022 and Köppen-Geiger

Inputs (both pinned in `data/sources.json`):

| File | Size (bytes) | SHA-256 |
|---|---|---|
| `data/raw/etopo/ETOPO_2022_v1_60s_N90W180_surface.tif` | 465,969,062 | `9d27d4b8ea8e76977e2988bca667d7c8fa68b927355feffcddd6b4875a7fd08e` |
| `data/raw/koppen/koppen_geiger_tif.zip` | 130,618,411 | `bb84453d4541f1a0bc5a804ead83f483c19ce70f16a5197f6d3a7b6a63e65562` |

- **ETOPO 2022** 60 arc-second surface model (NOAA NCEI, doi:10.25921/fd45-gt74), the GeoTIFF from
  NOAA's plain file server,
  `https://www.ngdc.noaa.gov/mgg/global/relief/ETOPO2022/data/60s/60s_surface_elev_gtif/ETOPO_2022_v1_60s_N90W180_surface.tif`.
  float32 m (EGM2008 height), 10800 × 21600, north to south from its corner at (90 N, 180 W),
  pixel-is-area. The cells are **cell centres** (lat −89.99167…89.99167, lon
  −179.99167…179.99167), so the bake flips them south to north and averages the four cells
  around each node onto the 60″ node lattice (the poles average their two nearest cells,
  longitude wraps).
  Until 2026-12-17 CI pinned the netCDF of the same grid from NOAA's THREDDS server
  (`https://www.ngdc.noaa.gov/thredds/fileServer/global/ETOPO2022/60s/60s_surface_elev_netcdf/ETOPO_2022_v1_60s_N90W180_surface.nc`,
  478,290,125 bytes, SHA-256 `74bbc5c23e85188d93f0beba8116babf69e1a8f160e8dc9f053bf8df01b197b6`,
  variable `z`, south to north, `node_offset = 1`), which was down for hours that day. Baked from
  the GeoTIFF, all 2,592 tiles and the overview are byte-identical to the netCDF bake; only the
  manifest's `sources.etopo` digest (and so its generation and the native pin) changed. The
  hand-run tools below (`lakemap`, `rivers-today`, `timefly-hydro-ref`, `trace_past_rivers.py`)
  still read the netCDF.
- **Köppen-Geiger** maps, Beck et al. (2023), Figshare article 21789074 (file
  `https://ndownloader.figshare.com/files/61012822`, md5 `7fc2f5a15d4f5fe0ce59c9a9b502aa09`
  per the figshare page). The zip holds a GeoTIFF per period, scenario and resolution plus
  `legend.txt`. Used: **`1991_2020/koppen_geiger_0p00833333.tif`** (uint8, 21600 × 43200, 30″
  cells, north up, origin 90 N / 180 W, LZW so decoding needs `imagecodecs`). Codes 1–30 are the
  Beck classes (`legend.txt`) and 0 is sea / no data. The bake takes the mode of the 2 × 2 cells
  centred on each node (zeros only win when no land class is present; ties go to the smaller
  code).

`cd tools/bake && uv run timefly-bake tiles --raw ../../data/raw --out ../../crates/timefly/assets/data/tiles`
writes 2,592 tiles `r{row:02}c{col:02}.tfgrid` (36 rows × 72 columns, row 0 northernmost, column
0 from lon −180) and the overview in an immutable directory. The version 2 manifest's
`generation` field names this directory. The baker replaces `manifest.json` after all payloads
are ready. Earlier generations remain readable, and version 1 manifests still use the flat layout.
Each tile is a 5° × 5° `latlon` grid of 301 × 301 samples
(both edges included, so neighbours share edge samples and column 71 meets column 0 across the
antimeridian), 2 channels, float16: elevation in metres, then the Köppen code. The manifest lists
every tile with its byte size and SHA-256 and the two source checksums. Sizes:
[`docs/testing/region-m2/performance.md`](../docs/testing/region-m2/performance.md).

New terrain tiles and the overview use `TFGRID02`. The 24-byte header layout,
dimensions, resolution and decoded values are unchanged. For each channel
the baker reads raw little-endian float16 bits as unsigned words and stores
`current - west - north + northwest` modulo 65,536. Missing neighbours at
the top and left edges of each file are zero. It zigzag-encodes the signed
16-bit residuals and splits successive groups of up to 131,072 texels into
four byte planes (low and high bytes of elevation, then low and high bytes
of the Köppen code). Only byte grouping restarts at a block boundary. A
single Zstandard frame at level 10 holds the concatenated planes.

The file hashes select a fresh generation automatically. Existing
`TFGRID01` assets still load and other grid writers keep that format.
Older readers need updating before they can load the new terrain files.

## Past climate: Beyer et al. 2020

Beyer, R.M., Krapp, M. & Manica, A. (2020). An empirical evaluation of bioclimatic and
vegetation reconstructions for the last 120,000 years. *Scientific Data* 7, 236,
doi:10.1038/s41597-020-0552-1. Data: figshare doi:10.6084/m9.figshare.12293345 (article
12293345), CC BY 4.0. Changes: BIO1 and BIO12 regridded to 1°.

The data is one 1,333,236,636-byte file, `LateQuaternary_Environment.nc` (figshare file 22659026,
`https://ndownloader.figshare.com/files/22659026`, md5 `d23abb7ce8671433ea36a2cae814ebab` per the
figshare files API), HDF5 inside. It is **not** downloaded whole and is not in the `files` list
of `data/sources.json`, so `timefly-fetch` never touches it. It has its own top-level
`range_read` list, and `timefly-bake climate` reads from it with HTTP range requests through
h5py (`timefly_bake.beyer.RangeFile`), holding 64 blocks in memory and writing nothing to
disk. The ndownloader redirects every ranged GET to a signed URL that lives about ten seconds, so
each request starts from the public URL and follows one redirect, which must go to https. The
reader refuses to fetch more than `MAX_FETCH_BYTES` (100 MB). The API's size and md5 must match
the pins before any block is read, and SHA-256 pins on the two extracted arrays
(`range_read[].variables`) catch a changed file.

What the file holds (read from this run's log and header): 72 time steps (`time`, int32, "years
since present", -120000 to 0 in steps of 2000 up to 22 ka and 1000 below, i.e. ages 0 to 21 ka
by 1, then 22 to 120 ka by 2), `latitude` 300 rows from -59.75 to 89.75 (south first, 0.5°) and
`longitude` 720 columns from -179.75 to 179.75. Land only: sea and Antarctica are NaN or absent.
Each bioclimatic variable is `(72, 300, 720)` float32, chunks `(24, 100, 240)`, gzip, about 19 MB
stored. The variables carry only a `long_name` (no `units` attribute); the values are °C for
`BIO1` and mm/yr for `BIO12` (Amazon about 27 °C and 1,850 mm, Sahara about 23 °C and 20-45 mm),
and the coordinate variables' `units` attributes are mislabeled (latitude says `degrees_east`),
so the bake places values by the numbers, not the labels.

Baked ages (ka): 0 to 21 in steps of 1, then 22, 24, 26, then 30, 40, ..., 120 (35 grids).

`cd tools/bake && uv run timefly-bake climate --sources ../../data/sources.json --out ../../crates/timefly/assets/data/climate`
(`--record-pins` prints the two array digests instead of checking them) writes, flat in that
folder: `manifest.json` (version 1, replaced last) and one `bio_<age>ka.<sha256>.tfgrid` per age.
Each is a `latlon` F16 grid of shape (180, 360, 2): row 0 is centred on 89.5° N, column 0 on
179.5° W, channel 0 is BIO1 (°C) and channel 1 is BIO12 (mm/yr), NaN where Beyer has no land
value. The 1° value is the mean of the 2 × 2 half-degree cells that have one. The manifest lists
every file's age, byte size and SHA-256, the figshare file id, the SHA-256 of each extracted
0.5° array (`source.variables_sha256`) and the attribution. The first run fetched 39,621,532
bytes in 66 requests (about 40 s); the 35 grids total 2,486,321 bytes. The tiny test fixture
`crates/timefly/tests/assets/data/climate/` is written by
`tools/bake/scripts/write_climate_fixture.py` through the same code on a synthetic file.

## Present-day coastline

| File | Size (bytes) | SHA-256 |
|---|---|---|
| `data/raw/naturalearth/ne_10m_land.zip` | 3,269,070 | `e547d749445eaa0964aba76738090ec88f5e63c4585122170f98c67a7ea922dc` |

Natural Earth 1:10m land v5.1.1 supplies the coastline on modern terrain, URL
`https://naciscdn.org/naturalearth/10m/physical/ne_10m_land.zip` (public domain). From
`tools/bake`, run `uv run python -m timefly_bake.coastmask ../../data/raw/naturalearth/ne_10m_land.zip ../../data/hydrology/coast_mask.bin`.
The bake intersects each polygon with parallels spaced one arcminute apart. It
keeps polygon holes and merges overlapping features. The 685,016-byte table
stores land spans with endpoints at 20-arcsecond longitude precision. The
lookup interpolates the shore between adjacent parallels. At runtime, relative sea-level changes can flood low land or expose
shelves. River discharge and a direct ocean receiver distinguish estuary
channels from tidal water on the continental lattice.

## Dated OpenStreetMap buildings and streets

The [historical OSM supplement](osm/history/) adds time-bounded footprints and highways to the earlier flights. Its country and metro counts exclude the two selectively sampled areas, Los Angeles County and the European Netherlands.

## Present-day metro buildings

The [metro bake](../tools/bakers/bake_metro_buildings.py) fits oriented rectangles to building
and building-part footprints near the [surveyed cities](../docs/testing/metros/approaches.json)
and in [additional skyline districts](buildings/modern/districts.json),
[model surveys](buildings/modern/README.md#model-coverage),
[travel surveys](buildings/modern/travel.json), [six natural site surveys](buildings/modern/natural.json)
[neighbourhood surveys](buildings/modern/neighbourhoods.json)
and [city gap surveys](buildings/modern/city-gaps.json). It uses
the [Overture Maps Foundation buildings theme](https://docs.overturemaps.org/attribution/#buildings)
from release 2026-11-18.0. The [credits](../crates/timefly/assets/credits.txt) list the
contributors and source licences. If the reported height and floor count are unavailable
or implausible, the bake tries four ODbL-compatible national and regional height datasets
where they reach: Japan's [MLIT Project PLATEAU](https://www.mlit.go.jp/plateau/) LOD1
(CC BY 4.0), the Netherlands' [3DBAG v20250903](https://data.3dbag.nl/) by 3D
Geoinformation group (TU Delft) and 3DGI (CC BY 4.0), France's
[IGN BD TOPO v3.4](https://geoservices.ign.fr/bdtopo) 2025-03-15 (Etalab Licence Ouverte
2.0) and mainland China's [CNBH-10m v1](https://zenodo.org/records/7923866) (Wu et al.
2023, ESSD, CC BY 4.0). Next it uses the footprint's height in the
[Open Buildings 2.5D Temporal map](https://sites.research.google/gr/open-buildings/temporal) for 2023
([Sirko et al. 2023](https://arxiv.org/abs/2310.11622), Google Research), which covers Africa,
southern Asia and Latin America. Elsewhere, and for larger buildings those maps miss, it uses the
2018 mean net building height in the surrounding
[GHS-BUILT-H R2023A](https://doi.org/10.2905/85005901-3A49-48DD-9D19-6261354F56FE)
cell (Pesaresi and Politis, European Commission Joint Research Centre), then a default.

Large building footprints also use [present-day streets](roads/modern/) from OpenFreeMap
(© OpenStreetMap contributors) to keep fitted wings clear of surface roads.

The [index and audit](buildings/modern/) and [streamed bundles](modern/)
form a separate database available under [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/).

## Skylines

The [skyline heights](culture/skylines/) are distributed under [ODbL
1.0](https://opendatacommons.org/licenses/odbl/1-0/), separately from the game. For each plan of
[`culture/skylines.json`](culture/skylines.json) (Manhattan, and downtown San Francisco's two
grids) they hold, on the plan's grid of 100 m cells turned along its streets, the share of each
cell under buildings and the footprint-weighted median, 90th-percentile and highest building
height. The footprints and heights are today's from the [Overture
Maps](https://overturemaps.org) buildings theme (release 2026-11-18.0): [OpenStreetMap
contributors](https://www.openstreetmap.org/copyright)' buildings, with heights from Microsoft
ML Buildings (ODbL) and USGS 3DEP lidar (public domain) where OSM has none, inside the plan's
division (New York County's largest piece, so Liberty and Ellis Islands stay out) and its clip
(San Francisco's grid north of Market Street and the South of Market grid each keep to their own
side). The game draws its own generic blocks and towers on the plan's street grid from these
numbers. At the Present stop it draws the mapped buildings themselves, from `footprints`: each
outline cut into rectangles. Run from the repository root:

```sh
uv run --script tools/bakers/bake_skylines.py data/culture/skylines.json data/culture/skylines
```

It reads only the Parquet row groups whose bounding boxes meet the plan's (about 2 minutes over
HTTPS). Manhattan held 46,288 buildings; the 75,650-byte output had SHA-256
`745807145fb236fa84bd6300a06841394235f942daf166e8b20f8e4650edbe4f`. San Francisco north of
Market held 4,081 buildings (3,772 bytes, SHA-256
`2c0cbc277409c7dd707ab4f55057671c33ac96caf1f6df4409856c45a82b09e0`) and South of Market 2,264
(2,896 bytes, SHA-256 `245913525393531569cbc548f8f006b6284e0c9cd8491db90a7e41b5fc78ff02`); a
list of plan ids after the cache directory bakes only those.

The maps give a building one height, so a tower's lower wings stood as tall as the tower, as
separate blocks that looked nothing like it. Where a plan names a `lidar` survey,
[`skyline_sections.py`](../tools/bakers/skyline_sections.py) reads the survey's highest returns on
a 1 m grid and cuts each building where its roof steps. The surveys are the US Geological Survey's
[3DEP lidar](https://registry.opendata.aws/usgs-lidar/) (public domain): New York City's of August
2013 to April 2014 and San Francisco's of 2023. The tallest section keeps the recorded height and
the others take the survey's. A building keeps its old pieces where

- the new ones don't fit the surveyed roof clearly better,
- the survey's tallest roof is over 25% off the recorded height, as with a building newer than the
  survey,
- a new piece would cross the plan's edge (`clip_m`), or
- it is mapped with parts, which the [present-day survey](#present-day-metro-buildings) draws.

That measured 7,161 of Manhattan's buildings and 641 of San Francisco's two grids'. In 1,907 and
117 of them the sections differ by 10 m or more. In every plan with `footprints`, the high bit of
a rectangle's bearing joins it to the building of the rectangle before it, and the game gives a
building's pieces one wall and one roof. `measured` counts the buildings the survey changed.

The bake does all this for a new plan. To add it to shipped footprints, with the source buildings
in the cache directory (about 3 minutes for Manhattan, most of it reading 245 million points):

```sh
uv run --script tools/bakers/bake_skylines.py data/culture/skylines.json data/culture/skylines CACHE_DIR manhattan --sections-only
```

Manhattan's earlier eras (`eras` in the plan: `manhattan-1900.json`, standing 1900–1909,
`manhattan-1929.json`, 1910–1939,
`manhattan-1950.json`, 1940–1959, and `manhattan-1991.json`, 1960–1999) keep today's cells and scale their heights down to the
buildings standing today that were built by the era's year, from [NYC Open
Data](https://opendata.cityofnewyork.us)'s Building Footprints (dataset `5zhs-2jue`: construction
year and roof height; NYC Open Data terms of use), held to the era's tallest (`cap_m`: the
Park Row Building's 119 m in 1900, the Woolworth Building's 241 m in 1929, the Empire State Building's 381 m in 1950, the World Trade
Center's 417 m in 1991). The dataset is read
as a CSV of `lat,lon,year,height_ft,area_sqft` (building centroids, 45,169 rows):

```sh
uv run --script tools/bakers/bake_skyline_eras.py data/culture/skylines.json data/culture/skylines manhattan.csv
```

The 1929 bake (34,647 buildings) had SHA-256
`1d17fea48847f12a2e3459fcc2f24cab59bf423b4432b5c5aea3b6f35ae2f5da` and the 1991 bake (41,374)
`5846fa00cb8c502f6a0911b67538566bea2b3f225b9cd9d6267ea98a99f88aeb`, each 75,723 bytes. The 1950 bake (37,729 buildings; 2026-12-17, the
dataset fetched from the `resource/5zhs-2jue.geojson` endpoint with
`$where=starts_with(base_bbl,'1')`, centroids by shapely) had SHA-256
`552127d3ae4741154784b50277b3354dd937e59f2e5a68e581e68c3472b7594a`; rebaking the 1929 and 1991
eras from that download changes 14 and 15 of their 56,608 cells by one or two height steps (the survey's
edits since), so they were kept.

The 1900 bake (9,809 buildings; 2026-12-23, the same endpoint, centroids by the shoelace formula)
had SHA-256 `ddaa4e9e037ac0443caa2355afefd080be0cf0fccfccdd1421732dea6fad0b2b`. It takes the
buildings of 1899 and earlier (`built_by`): the survey files thousands of undated buildings under
1900, and the stop is that year's 1 January. `hold_to_survey` keeps each height to the survey's own
as well as to its share of today's. Blocks with no building that old within 200 m stay open to the
city's own houses.

### Dated towers

Forty-one cities whose skylines rose before the Present stop have their documented towers alone,
each with its own years (`dated` in the `surveys` of [`culture/skylines.json`](culture/skylines.json)):
from 2026-12-17 London (20), Paris (49), Tokyo (13), Shanghai west of the river (8), Hong Kong (16),
Moscow (6), São Paulo (5), Sydney (9) and Toronto (12); from 2026-12-30 Montreal (29) and
Edmonton (15); Mexico City (12), Istanbul (20), Lima (12), Beijing (18), Hanoi (13) and Xi'an (14);
and from 2027-01-01 twenty-four more major global cities (491 towers): Los Angeles (26), Boston (24),
Philadelphia (21), Houston (26), Dallas (22), Miami (21), Seattle (24), Vancouver (21), Dubai (20),
Seoul (15), Singapore (25), Bangkok (13), Kuala Lumpur (23), Jakarta (24), Manila (24), Mumbai (19),
Frankfurt (20), Berlin (15), Madrid (17), Milan (15), Melbourne (20), Buenos Aires (17),
Rio de Janeiro (20) and Johannesburg (19). Chicago's Loop survey already dates its
own. Each tower comes from its city's list of tallest buildings on Wikipedia (linked as `list`):
completion year and height, for buildings about 100 m and taller by 1991 plus iconic pre-1958
towers (Shanghai's Bund and Nanjing Road, São Paulo's Martinelli and Altino Arantes,
Toronto's Royal York and Commerce Court North, Hong Kong's 1935 HSBC building, Moscow's
Stalin high-rises, Boston's Custom House Tower and Berkeley Building, Seattle's Smith Tower and
Seattle Tower, Vancouver's Marine Building and Hotel Vancouver, Los Angeles's Eastern Columbia
Building, Houston's Gulf Building, Dallas's Magnolia Building, Buenos Aires's Barolo Palace,
Rio's Edifício A Noite and Johannesburg's Ansteys Building). Its box is today's footprint (`overture`: the Overture building id, release
2026-11-18.0) fitted like the other surveys, held to at most 50 m across where the footprint takes
in a podium (Keio Plaza, Hotel Ukraina, the Ministry of Foreign Affairs). Demolished towers
(Drapers' Gardens 1967–2007, Southwark Towers 1976–2009, Tokyo's World Trade Center Building
1970–2021, HSBC 1935–1981, Sydney's State Office Block 1965–1997, Philadelphia's One Meridian Plaza
1972–1999, Vancouver's Empire Landmark Hotel 1973–2018, Frankfurt's AfE-Turm 1972–2014,
Los Angeles's Richfield Tower 1929–1969, Johannesburg's Escom House 1937–1983) and towers that
Overture folds into a podium or lacks have boxes placed by hand. Most towers end at the Present
stop (`until_year: 2026`), where the surveyed metro buildings draw today's skyline; where
Overture `2026-11-18.0` lacks at least 80% of a standing tower's documented height (common across
Mumbai, Jakarta, Kuala Lumpur, Bangkok, Rio and Johannesburg), `until_year: 0` keeps the documented
tower visible in 2026. With no complete observation
behind them these surveys never claim their bounds: the city's own fabric stands everywhere
but on the towers. A tower from before glass curtain walls (1958) is masonry, and its `facing`
records what it was clad in where that is clear from its photographs: `"stone"` for pale
limestone, granite or terracotta (Sassoon House, the 1935 HSBC building, Moscow's six
high-rises, the Martinelli, Altino Arantes and CBI Esplanada, the Sterling Tower, the Royal York
and Commerce Court North, Custom House Tower, Smith Tower, Barolo Palace, Edifício A Noite,
Ansteys Building and others) and `"brick"` for Shanghai's Park Hotel and Broadway Mansions,
Seattle Tower, Vancouver's Marine Building and Madrid's Edificio España. The
bake writes it as a ninth column (1 brick, 2 stone); a tower without one (Toronto's Traders
Bank, Canadian Pacific and Royal Bank buildings, every surveyed city's own early towers, the
Manhattan eras' lots) is pale stone or brick by a hash of its position, stone for 60% of them
(`STONE_SHARE` in `skyline.rs`). The bake needs no download:

```sh
uv run --project tools/bake --with rasterio --with shapely --with pyarrow --with fsspec --with aiohttp \
  python tools/bakers/bake_skylines.py data/culture/skylines.json data/culture/skylines /tmp/sky-cache \
  london-towers,paris-towers,tokyo-towers,shanghai-towers,hong-kong-towers,moscow-towers,sao-paulo-towers,sydney-towers,toronto-towers,montreal-towers,edmonton-towers,mexico-city-towers,istanbul-towers,lima-towers,beijing-towers,hanoi-towers,xian-towers,los-angeles-towers,boston-towers,philadelphia-towers,houston-towers,dallas-towers,miami-towers,seattle-towers,vancouver-towers,dubai-towers,seoul-towers,singapore-towers,bangkok-towers,kuala-lumpur-towers,jakarta-towers,manila-towers,mumbai-towers,frankfurt-towers,berlin-towers,madrid-towers,milan-towers,melbourne-towers,buenos-aires-towers,rio-de-janeiro-towers,johannesburg-towers
```

## Harbour shores

The [harbour database](https://github.com/adsouza/time-fly-data/blob/main/tables/hydrology/harbours.bin) is distributed under
[ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/), separately from the game. It holds
the shore of [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) inside the
boxes of [`hydrology/harbours.json`](hydrology/harbours.json), read from the
[Overture Maps](https://overturemaps.org) base theme (release 2026-11-18.0, `type=land` and
`type=water`, which carry OSM's coastline land and water areas). The coast mask's rows lie
1.85 km apart, so harbours and straits narrower than that read as land: Port Jackson under
the Sydney Harbour Bridge, the East River, the Golden Horn and the Bosporus, the tidal Thames,
the Venetian Lagoon, the Golden Gate, the Forth at Queensferry, the bay of Mont-Saint-Michel,
Marina Bay, the Huangpu and Elliott Bay. New York's box reaches west and south past Staten Island
(2026-12-27), whose west shore the coast mask drew up to a kilometre inland of the Arthur Kill. Five more boxes hold cities whose harbours the coast mask
fills in and whose shores moved by date ([Made land](#made-land)): Boston Harbor and the Charles
River basin, Victoria Harbour and Chek Lap Kok, the head of Tokyo Bay, Mumbai's island city and
harbour, and Dubai's coast with the Palms. The IJsselmeer's box holds the Zuiderzee closed off in
1932, which Natural Earth's land fills in: the IJsselmeer, the Markermeer and the border lakes
round Flevoland; from 4.5° E it also holds the IJ, the North Sea Canal to IJmuiden and Amsterdam
(2026-12-11), whose shores moved by date too. The New Orleans box holds Lake Pontchartrain's
south shore, Lakes Maurepas, Salvador and Cataouatche, Lac des Allemands and the city's canals
(2026-12-11): Natural Earth's lakes on the lake map's three-arc-minute cells drew Maurepas and
Salvador as square lumps twice their size, and lost them before the present day. The Hudson's
box holds the river from Yonkers up the Tappan Zee, past Peekskill and through the Highlands to West
Point (2026-12-27): 400 m to 1.5 km wide between the wide bays, it broke off at Hastings and below
Anthony's Nose. The elevation grid reads 80 to 120 m along its gorge, so the box's
`channel_ground_m` lets the water flood that ground, and `routes_by_mask` keeps the river routing's
nodes, 10 km apart, on the coast mask. The Rotterdam
box follows the tidal water beneath the Hollandse IJssel, Maeslant and Hartel barriers. The
lower-resolution regional river misses the gates by several hundred metres. Zeeland's shores
trace the Delta Works through the Veerse Meer, Grevelingenmeer and Oosterschelde. The
Rotterdam box's man-made channels at Hoek van Holland and on Rozenburg follow the dated
[TOP10NL water outlines](https://api.pdok.nl/brt/top10nl/ogc/v1/collections/waterdeel_vlak)
in the made-land table.

The metro skyline survey adds 19 harbour boxes around coastal districts where the coarse
shoreline placed buildings in the water. These include West Bay in Doha, central Auckland,
Biscayne Bay in Miami, Manama and the Qiantang in Hangzhou. Hangzhou uses a seed in the
river because its mouth lies outside the box. The Manama
box excludes the broad bay polygon that covers mapped land in Bahrain Bay. The coastline
and channel outlines still supply the surrounding water. As elsewhere,
the shore approximates earlier dates wherever the made-land table lacks a dated outline.

The Gulf of Tunis box keeps Byrsa and the Antonine Baths on the Carthage
peninsula. The present shoreline approximates the ancient coast here. It
does not reconstruct the outlines of the Punic ports.

The pier survey adds eight boxes for Yokohama, Cape Town, Rio de Janeiro,
Los Angeles and Long Beach, Durban, Vancouver, Honolulu and Barcelona. A coarse shoreline can otherwise put a harbour
on dry ground, hiding even large mapped decks. These boxes also apply to
earlier years, subject to the dated made-land corrections.

The Accra and Kochi boxes follow the mapped shores at Jamestown and Ernakulam
where the coarse coast mask placed waterfront buildings in the sea. The Yangon
box uses a seed in the tidal river to reach the downtown docks. All three
approximate earlier shores outside dated edits.

Lisbon's box reaches down the Tagus to Belém, whose tower the coarse mask left several hundred
metres out in the river, and a box at Zanzibar puts the House of Wonders back on Stone Town's sea
front.

Two boxes hold a tidal river between its banks (2026-12-29). A region draws a river on a course of its
own, which cuts off bends whose necks are narrower than 2 km, and both cities stand in such bends:
the Chao Phraya ran up to 6 km from its place at Bangkok, and the Brisbane River up to 3 km. Bangkok's box
follows the river from Pathum Thani to the Gulf of Thailand, and leaves out water narrower than 75 m,
the city's canals, which the terrain paints ([Canal courses](#canal-courses)). Brisbane's follows its
river from the Bremer to Moreton Bay, and floods ground that the elevation grid has up to 160 m high. The
Chao Phraya's banks moved with its cuts ([Made land](#made-land)).

Baltimore's box takes in the Inner Harbor, Fells Point, Canton, the Middle Branch and the Patapsco
past Fort McHenry, all of which the coarse mask left as land.
[An outline](hydrology/baltimore-inner-harbor.json) adds the water between the Inner Harbor's piers
up to its west and north quays, keeping Pier 1, the marina docks, World Trade Center Baltimore and
Pier 3 joined to the land. Today's
shore stands in for every earlier year, so the piers and wharves filled in since the 1700s are
already land in 1776.

The Abu Dhabi box restores Saadiyat Island's western shore and the channel off Mina Zayed.
The Guggenheim headland joins the island to the south. For earlier stops the made-land
outline runs across the base of that point. Its date and the old shore are approximate.
[Terra et Aqua 116, conclusions](https://www.iadc-dredging.com/wp-content/uploads/2017/02/article-saadiyat-island-tourist-development-project-dredging-and-reclamation-works-in-an-ecologically-116-1.pdf#page=9)
reports reclamation and breakwater construction in progress in September 2009.

At Sermermiut the one-arcminute mask placed the historical village in Ilulissat Icefjord. A local box follows the surveyed coast around the valley mouth. The game uses this modern shore as an approximation for 1776. The archaeological survey maps the winter houses on the north bank. [Ilulissat Icefjord nomination, map of the Sermermiut valley](https://whc.unesco.org/uploads/nominations/1149.pdf#page=76)

At Nuuk the one-arcminute mask and ETOPO tile placed the downtown peninsula in the fjord, submerging the OpenHistoricalMap town point and most of its mapped buildings. A local box follows the mapped coast around the peninsula, Nuussuaq, the airport and Malenebugten.

Water is OSM's sea outside the coastline's land and every river, canal, dock or other water
area joined to it inside the box; lakes, reservoirs and ponds that touch no sea stay land, as
in Natural Earth's land, unless one of the box's `seeds` lies in the lake (the IJsselmeer's). Water and land narrower than 60 m are left out, and the
rest keeps its surveyed width: a region draws these shores on ground 37 m apart, finer than its
texels (293 m). Until 2026-12-27 the bake widened channels narrower than 350 m by up to 100 m so
that the texels drew them unbroken, which put 16 km² of New York's waterfront and 1.8 km² of San
Francisco's under water. A box's `min_water_m` leaves out more of its narrow water: in Venice's box, water
narrower than 200 m, so the Grand Canal (30 to 90 m) is drawn at its true width as a canal
([Canal courses](#canal-courses)) instead of a string of round pools over the islands. A box's `painted_canals` (a reach id prefix)
leaves out its water within 40 m of those canal reaches' banks where it is narrower than 150 m:
the terrain paints Amsterdam's canals and the Amstel at their true width
([Canal courses](#canal-courses)), and the grid drew the Amstel as a chain of pools three times
too wide. A box's `exclude` points name water areas left out of its shore, and
`exclude_clear_m` clears the box's water that far round them: the New Orleans box leaves out the
Mississippi (drawn as a river) and the Bonnet Carré Spillway, and clears the canals within 1.5 km
of the river, so the river is not ended where it meets them. A box's `river_mouth_m` lets a
river cross that much of its water before it ends there (150 m in New Orleans, for its locks),
and a box with `draws_lakes` draws its standing water from its shore alone: the region leaves
out the hydrology's lakes, lake spread and reservoirs inside it. A box's `land_top_m` caps its
land that the elevation grid reads as sea floor, which rises like a beach to 13 m elsewhere:
Venice's islands stand 1.5 m over their lagoon. A box's `river_bank` bounds the part
whose water is a tidal river's: no beach is drawn along it (Bangkok, Brisbane). The boxes of Hamburg, Savannah, Cat Lai (Ho Chi Minh
City) and Antwerp hold the rivers and docks up to their container ports, with a seed in each. Each box stores the signed distance to that shore (positive on land, in 8 m steps,
clamped to ±1,016 m) on a grid 2 arcseconds apart, zstd-compressed; the game blends it over the
coast mask across the box's outer 1.5 km. Run from the repository root:

```sh
uv run --script tools/bakers/bake_harbours.py data/hydrology/harbours.json data/hydrology/harbours.bin
```

The bake reads only the Parquet row groups whose bounding boxes meet each box (about 7 minutes
over HTTPS, plus about 7 more for the five reclamation boxes and 10 for the IJsselmeer's). The
1,082,005-byte output had SHA-256
`7707474e2efb80d2d25fcad804a7d224c23c92c5740f601b396d464ccad686bb` (2026-12-10, with Boston's box
reaching south to 42.25 over Dorchester Bay and the Neponset, and Marina Bay's east to 103.99 and
north to 1.34 along the East Coast, so their shores no longer fall within the box's blend over
the coast mask's 1.85 km rows; the other fifteen are unchanged).
With Abu Dhabi included, the 25 boxes occupy 1,967,048 bytes (2026-12-12, SHA-256
`05a967d051ad2c3bc80d8b550597a1a1038de0c505f5a82c4c335037dbd503b8`).
The shore is today's: piers and dredged channels stand at every stop, as Natural Earth's
coastline does. Reclaimed land listed under [Made land](#made-land) is water before its year.

## Island shores

The [island database](https://github.com/adsouza/time-fly-data/blob/main/tables/hydrology/islands.bin) is distributed under
[ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/), separately from the game. It holds
the shore of [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) inside the
boxes of [`hydrology/islands.json`](hydrology/islands.json), read from the
[Overture Maps](https://overturemaps.org) base theme (release 2026-11-18.0, `type=land`: the
coastline's land and OSM's island and islet areas; and `type=water`). Natural Earth's 1:10m
land merges an archipelago of islets into a few lumps, and the coast mask's rows 1.85 km apart
break up islands a few hundred metres wide: the Ten Thousand Islands' 1,200 mangrove islands
were six smooth blobs, the Florida Keys from Long Key to Marathon were mostly gone, and on a
region's 293 m grid the Turku archipelago and Åland drew 71 pieces of land where OSM has 1,731.
The boxes hold the Ten Thousand Islands, the Florida Keys with Florida Bay, the Dry Tortugas,
Pine Island Sound, the Mississippi delta's marshes (south of New Orleans), the Maine coast, the
Exumas, the Abacos, the Belize cays, Bocas del Toro, Guna Yala, Los Roques, the San Juan and
Gulf Islands, the Broughton Archipelago, Chiloé, the Outer Hebrides, the Wadden islands from
Texel to Fanø, the Stockholm, Turku–Åland and Kvarken archipelagos, Helgeland, Lofoten and
Vesterålen, the Croatian islands, the Cyclades, the Bijagós, Lamu, the Maldives, the
Sundarbans, the Indus delta from Korangi Creek to Sir Creek, Phang Nga Bay, Hạ Long Bay, Zhoushan, the Seto Inland Sea, the El Nido and
Calamian islands, Kepulauan Seribu, Raja Ampat, Palau, the Torres Strait, the Whitsundays and
the Yasawa and Mamanuca islands.

Water is everything outside that land (a lake on an island stays land, as in Natural Earth),
and OSM's river, canal and bay areas where the coast mask holds water too: OSM's coastline
crosses a river at its mouth, so the Ems below Emden and the Mississippi's passes lie inside its
land, and they stay water as the coast mask draws them. In the Indus delta (a box's
`wetland_land`) OSM's wetland areas are land too: its coastline follows the landward edge of the
tidal mangroves and maps the mangrove islands outside it as wetland, which as water flooded the
delta tens of kilometres inland. Water narrower than 60 m (a box's `min_water_m`: 250 m in the
Indus delta, whose thinner creeks broke into strings of pools on a region's grid) and land
narrower than 100 m (a box's `min_land_m`) are left out; nothing is widened, so the water
between the islets of a maze stays open. Each box stores the signed distance to that shore
(positive on land, in 8 m steps, clamped to ±1,016 m) on a grid 4 arcseconds apart (a box's
`cell_arcsec`), zstd-compressed, in the harbour shores' layout under the magic `TFI1`; a box
larger than 1.5° a side is stored as overlapping tiles (`<id>-1`, `<id>-2`, …) reaching 0.05°
into each other. The game takes it in place of the coast mask inside the box, blended across
the box's outer 1.5 km (where boxes overlap, the one a point lies deepest inside; a harbour box
over an island box blends into the island shore). Unlike a harbour box, an island box floods no
higher ground and ends no rivers, except a box with a `river_mouth_m`: the Indus delta's, where
OSM draws the river's last 30 km as tidal channel and a river drawn into it ends where its
course runs that far (m) into the box's water, as in a harbour box. Run from the repository root:

```sh
uv run --script tools/bakers/bake_islands.py data/hydrology/islands.json data/hydrology/islands.bin [CACHE_DIR]
```

The bake reads only the Parquet row groups whose bounding boxes meet each box (about a minute a
box over HTTPS, kept in CACHE_DIR if given), then rasterises about 45 minutes more.
The 7,142,893-byte output (98 tiles) had SHA-256
`70988c50862ebfc0d2f9c34599fea927d13ab4d8f93dba2a4ffc5ce4557311be` (2026-12-15). The `kilwa` box
(2026-12-21, Overture release 2026-11-18.0) was baked alone and appended last, as a full bake
would place it: 7,155,368 bytes (99 tiles), SHA-256
`fb96cc4fb750d1811bc2f7ded23dd152409c9bf7bd05c8dde985d9f751627ab8`. The shore is today's at every stop, as Natural Earth's coastline is.

## City shores

The [city shore database](https://github.com/adsouza/time-fly-data/blob/main/tables/hydrology/city_shores.bin)
is distributed under [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/), separately from
the game. It holds the shore of [OpenStreetMap contributors](https://www.openstreetmap.org/copyright)
inside the boxes of [`hydrology/city_shores.json`](hydrology/city_shores.json), read from the
[Overture Maps](https://overturemaps.org) base theme (release 2026-11-18.0, `type=land` and
`type=water`). The coast mask lies up to a kilometre off a city's quays, so 2,700 km² of the 640
coastal cities' built-up cells (GHSL, 2020) stood in its water outside the harbour boxes. The
boxes hold every 0.1° square with at least 0.3 km² of such cells, or with 2 km² of built-up cells
in the mask's water or within a kilometre of it, and reach on along an inlet that a box's edge
would cut across.

Nine more boxes hold container ports that lay outside them all or at the edge of one, such as Busan's
new port, Tanger Med and Khalifa Port ([container docks](ports/README.md)).

The boxes whose names start with `marina-` hold the seaside marinas that no other box holds well
([rules](../tools/bakers/pick_marina_shores.py)), each with the open sea its water joins: those
outside all boxes, those within 1.2 km of a box's edge, where its shore blends into the one below,
and those in an [island box](#island-shores), whose shore the ground follows closely only where
a city or harbour box lies too. In them an
entrance up to 250 m long and narrower than 60 m is widened to 140 m, as the grid would lose it. Run
`uv run --script tools/bakers/pick_marina_shores.py /tmp/marina-cache` to add boxes for new ones.

Water is everything outside OSM's coastline, and its river, canal, dock, bay and lake areas that join
the sea within 2.5 km of the coast mask's water: a dock is water and a pond behind the quay
is not. A river that the mask fills in further up stays land, for the game's rivers to draw.
Water and land narrower than 60 m are left out. Each box stores the signed distance to that shore
(positive on land, in 8 m steps, clamped to ±1,016 m) on a grid 3 arcseconds apart,
zstd-compressed, in the harbour shores' layout under the magic `TFC1`. The game takes it in place
of the coast mask inside the box, blended across the box's outer 1.5 km, with the island and
harbour boxes over it, and a region's rivers end in its water. It is not read
by the continental pass. Run from the repository root:

```sh
uv run --script tools/bakers/bake_city_shores.py data/hydrology/city_shores.json data/hydrology/city_shores.bin [CACHE_DIR]
```

## Mangrove forests

The [mangrove map](https://github.com/adsouza/time-fly-data/blob/main/tables/vegetation/mangroves.bin) is the mangrove class of ESA WorldCover 2021 (v200, 10 m,
CC BY 4.0: © ESA WorldCover project, contains modified Copernicus Sentinel data processed by the
ESA WorldCover consortium), as [Overture Maps](https://overturemaps.org) traces it into polygons
in its base theme's land cover (release 2026-11-18.0, `type=land_cover`, subtype `mangrove`).
OpenStreetMap could not serve: the Indus delta's mangroves are mapped there as plain wetland,
and mangroves elsewhere as wood, wetland or nothing. The bake
(`uv run --script tools/bakers/bake_mangroves.py data/vegetation/mangroves.bin CACHE_DIR`) reads
only the row groups between 40°S and 33°N whose `subtype` column holds a mangrove (670 of
them, 5.6 GB of geometry, 100,806 polygons), rasterises them on 1° tiles at 3.75″ and keeps
each 15″ cell's share under mangroves in 15 steps: 1,420 tiles, 1,529,103 cells with some
mangrove, about 210,000 km² (Global Mangrove Watch puts the world's mangroves at about
148,000 km²; WorldCover's class runs a little wide at forest edges). Output 1,129,411 bytes,
sha256 d75499162fb61c3ba77677da91f321412e75b6cba970f1eeac733dbe9deccb6f, baked 2026-12-15.

The region generator gives each Holocene texel within 3 m below and 12 m above the sea the
map's share at its present-day position (faded out over its top 6 m), in the ecology field's
byte 1 beside the continent (`timefly_core::vegetation::mangroves`). The terrain paints a
closed dark canopy on tidal mud there, plant placement stands mangrove trees on stilt roots
(450 per hectare, 3.5–12 m) with nothing below them, and the land use leaves those shares
unfarmed. The map is today's: mangroves cleared for shrimp ponds and rice in recent decades
are not drawn back for earlier stops.

## Shore ground

The [shore ground table](https://github.com/adsouza/time-fly-data/blob/main/tables/terrain/shore_ground.bin) says what today's sea shores are made of. It comes
from OpenStreetMap (© OpenStreetMap contributors, ODbL 1.0) as [Overture Maps](https://overturemaps.org)
carries it in its base theme's land (release 2026-11-18.0, `type=land`): bare rock, rocks and scree;
shingle; and sand and beaches, a beach counting as shingle where its mappers gave it a surface of
pebbles, gravel or cobbles. The bake
(`uv run --script tools/bakers/bake_shore_ground.py data/terrain/shore_ground.bin CACHE_DIR ETOPO_TIF`)
fetches only the row groups that hold one of those classes, rasterises 2,332,636 polygons on 1° tiles
at 1.875″, and keeps for each 15″ cell within 2 arcminutes of the sea the shares of rock and of
shingle in what is mapped round it, and how far that is known: 4,601 tiles, 4,352,234 known cells.
Output 2,802,519 bytes, sha256
3937f406782655efb128805eba0ae8f9d9c08b8ba2c5ad812f63a7274d0ed621, baked 2026-12-23.

The region generator gives each of the sea's Holocene texels between 15 m below and 40 m above it
those shares, in the ecology field's byte 1 beside the continent (`timefly_core::region::shore`).
Where nobody has mapped the shore, and in every other age once plants grow, a rule stands in: the
higher the land close behind, the more rock, and on cold coasts stones between the rocks, broken into
headlands and coves by noise. Manhattan's bank of the Hudson, which the map lacks, is named by hand
(boulders and schist ledges; its shares are the builder's estimate).

## Glaciers

The [glacier table](https://github.com/adsouza/time-fly-data/blob/main/tables/terrain/glaciers.bin) says where the world's glaciers and ice caps lie, all but the two ice
sheets. The outlines are the Randolph Glacier Inventory's, version 7.0 (RGI Consortium 2023,
*Randolph Glacier Inventory: A Dataset of Global Glacier Outlines*, National Snow and Ice Data
Center, doi:10.5067/f6jmovy5navz, CC BY 4.0), which hold each glacier as it stood about the year 2000. NSIDC
keeps the files behind a login, so the bake reads the outlines from IceBoost v2.0's 100 m rasters
(Maffezzoli, Rignot, Barbante, Morlighem, Petersen and Vascon 2026,
doi:10.5281/zenodo.20463551, CC BY 4.0), which were cut to them and carry each glacier's surface
height (TanDEM-X): `IceBoostv20_complexes_RGI_7.zip`, 1,416,406,331 bytes, sha256
78a2f381816877e56aa65504e3930534632c0a7caa9c26f9be30d708c2517b9d, downloaded 2027-01-01.

The bake (`uv run --script tools/bakers/bake_glaciers.py data/terrain/glaciers.bin RASTERS ZIP`)
keeps two bytes for each 15″ cell within 480 m of a glacier: its distance from the edge in 80 m
steps, in or out, and the ice's height over the median of the ice round it in 60 m steps.
Ground south of 60° S is left out: the ice sheet covers it. The result is 1,818 tiles with
9,321,479 cells of ice, 4,882,802 bytes, sha256
ecdbfd8e82228eaf38410ebe1105bc10b933a7c69943ad168038c3e28432566c, baked 2027-01-01.

The region generator reads it at each texel's present-day position
(`timefly_core::region::glaciers`). Below about the median height the ice is bare; above it, it is
under snow that outlasts the summer. Each year cuts the distance at its own level, so glaciers
grow and shrink. In the last two centuries the levels follow the Alps, whose ice covered
4,474 km² in 1850, 2,909 km² in the 1970s and 2,272 km² in 2000 (Zemp et al. 2007) and 1,806 km²
in 2015 (Paul et al. 2020, doi:10.5194/essd-12-1805-2020). Before that they are judgements after
Solomina et al. (2015, 2016): the Little Ice Age's maximum from 1600 to 1860, glaciers about as
small as in 2000 in the Middle Ages and the first millennium, and smaller ones in the north of the
middle Holocene. One level serves a hemisphere, so a glacier that retreated tens of kilometres, as
Glacier Bay's did after 1750, keeps too little of its old ice. In the ice ages today's glaciers
only swell to 480 m past their edges, under the ICE-6G ice sheets and the lowered snowline.

## Sea ice

`terrain/sea_ice.bin` has each hemisphere's sea ice in summer through the last two centuries. The
game has no seasons and draws its land in summer, even where the polar night is dark, so the ice is
the mean of July to September in the north and of January to March in the south, each over a decade or
two: about 1857, 1900, 1930, 1960, 1991 and 2013 in the north, and about 1985, 1998, 2010 and 2021 in
the south. The game interpolates between them.

- North: Walsh, J. E., W. L. Chapman, F. Fetterer and J. S. Stewart (2019), *Gridded Monthly Sea Ice
  Extent and Concentration, 1850 Onward, Version 2*, G10010, National Snow and Ice Data Center,
  doi:10.7265/jj4s-tq79: whalers' and ships' records, ice charts and, since 1979, satellites on a
  quarter-degree grid. `G10010_SIBT1850_V2.zip`, 73,423,892 bytes, sha256
  8b5c779a440b6f69bff1f2e6148d253a7df4c36d49a36d1b0cece4a20840a092.
- South: Fetterer, F., K. Knowles, W. N. Meier, M. Savoie, A. K. Windnagel and T. Stafford (2025),
  *Sea Ice Index, Version 4*, G02135, National Snow and Ice Data Center, doi:10.7265/a98x-0f50: the
  143 monthly concentration rasters of January to March, 1979 to 2026 (January 1988 was never
  measured), pinned together by the digest in the bake.

Both were downloaded 2027-01-01 from noaadata.apps.nsidc.org. The bake
(`uv run --script tools/bakers/bake_sea_ice.py data/terrain/sea_ice.bin ZIP SOUTH_DIR`) averages them
onto cells half a degree tall and a degree wide, drops cover under 8%, and gives land the cover of
the nearest sea, for fjords narrower than the grids. Ice at 15% or more covers 11.1 million km² in
the northern summer about 1857, 9.9 about 1991 and 8.1 about 2013. The result is 48,025 bytes, sha256
0d09f6fd45fee37310b5e0801c6246531b696e88b280143819f1cffbc58e6ee6.

`timefly_core::maritime::sea_ice` scatters its floes by this cover. Before the records the year
decides which of the maps the Arctic is given, a judgement after Kinnard et al. (2011,
doi:10.1038/nature10581) and Stein et al. (2017, doi:10.1002/jqs.2929): the 1850s' ice from 1300 on,
less in the Middle Ages, and the least in the early Holocene's warm summers. The Antarctic keeps the
first satellites' ice in every year before them; ships' logs of 1897 to 1917 put the summer edge
about where it is now (Edinburgh and Day 2016, doi:10.5194/tc-10-2721-2016). In the ice ages the
older estimate by latitude and cold adds to the map.

## Ice shelves

`terrain/ice_shelves.bin` has the ice shelves of the Antarctic Peninsula that have broken up since
they were first surveyed, with the year each cell's ice went. Today's shelves are land in ETOPO 2022
already. The fronts are from Cook, A. J., A. J. Fox and J. W. Thomson (2021), *Coastal change data for
the Antarctic Peninsula region, 1843 to 2008*, UK Polar Data Centre, Natural Environment Research
Council, doi:10.5285/07727663-9b94-4069-a486-67e4d82177d3, Open Government Licence v3.0:
`Coastal_change_line.gpkg`, 30,605,312 bytes, sha256
47d0ca2c1cdcf9cfea147cb465f455464edb2f0e5f18eeef184158da0b50ac68, downloaded 2027-01-01. They were
drawn from maps, air photographs and satellite images; Cook and Vaughan (2010,
doi:10.5194/tc-4-77-2010) give the history.

The bake (`uv run --script tools/bakers/bake_ice_shelves.py data/terrain/ice_shelves.bin GPKG`) closes
each survey's front off against the coast and the fronts of 2008, and takes a front to have moved
evenly from one survey to the next. The lost ice it finds, against Cook and Vaughan's: Prince Gustav
Channel 1,665 km² (theirs 1,621), Larsen A 3,932 (3,624), Larsen B 7,910 (9,166, with what went
between 2002 and 2009) and Wordie 1,736 (1,281 to 1,778). Parts of Wilkins, Bach and George VI are in
it too. Ice that has gone since 2008 is given that year. The smallest two, Jones and Müller, and the
changes of Larsen C are left out. The result is 42 tiles of 30″ cells, 29,512 bytes, sha256
045323a47d740b9fee3c80a7a6af6f6fe389f7f7058dd764742f6d6349432219.

The region generator (`timefly_core::region::ice_shelves`) lays a flat white shelf 32 m over the sea
where the ice still stood. Every year before the surveys has the first survey's fronts, but for two
shelves: Prince Gustav's and Larsen A were also gone from about 6,000 to 2,000 years ago (Pudsey and
Evans 2001, Brachfeld et al. 2003, dates as in Smith et al. 2021, doi:10.1130/G48503.1), while Larsen B
stood all through (Domack et al. 2005).

## Forests

The [forest map](https://github.com/adsouza/time-fly-data/blob/main/tables/vegetation/forests.bin) is ESA CCI Land Cover's plant functional type maps
(v2.0.81, 300 m, yearly from 1992; © ESA Climate Change Initiative - Land Cover led by
UCLouvain (2017); Harper et al. 2023, doi:10.5285/26a0f46c95ee4c29b5c650b129aab788), the
1992 and 2020 years, downloaded from the CEDA Archive
(`dap.ceda.ac.uk/neodc/esacci/land_cover/data/pft/v2.0.81/`, 1.8 GB of NetCDF a year). Each
300 m pixel gives the percentage of its ground under broadleaved evergreen, broadleaved
deciduous, needleleaved evergreen and needleleaved deciduous trees. The licence allows free
use for educational and scientific purposes with the credit above; the game, open source
and free, is both (the owner, 2026-12-15). GLC_FCS30D (CC BY 4.0, 30 m, from 1985) was the
other candidate, but Zenodo refuses the cloud's downloads.

The bake (`uv run --script tools/bakers/bake_forests.py data/vegetation/forests.bin
PFT_1992.nc PFT_2020.nc`) averages 6 × 6 pixels into 60″ cells (1.85 km at the equator) and
keeps per cell one byte: the tree cover's square root in 15 levels (high nibble; level `l` is
a cover of `(l/15)²`, so sparse woods keep their steps), and the needleleaved and deciduous
shares of its trees in 4 steps each. Tiles of 1° hold both years' 60 × 60 cells, zstd level
19; land with no tree in either year has no tile. Output 21,815,525 bytes in 15,383 tiles,
sha256 e5451d59d8ad6a0f98a2d80538bba6db803ad7d754bbffbdc50f11d8cc8d2ffe, baked 2026-12-15. The cells are integer sums divided once, so any machine bakes the same bytes.

The region generator reads the map at each Holocene texel's present-day position into the
forest field (`timefly_core::vegetation::forests`):

- **1991 and Present** read their own map (1992 and 2020, the nearest within 15 years). HYDE's
  fields move out of the mapped forest onto the open ground of their own 0.25° cell, keeping
  the cell's total, and in a forest biome the rest of the open ground is cleared, so trees and
  the painted canopy stand where the satellites saw them (Rondônia's fishbone clearings, the
  Beauce's open wheat, the Black Forest's edge). Where a dry biome holds a mapped forest (a
  savanna's woodland, the forest-tundra), plant placement grows it at a forest's density.
- **Every Holocene stop** takes the 1992 map's kind of trees where it has a forest: placement
  shares the trees out between conifers and broadleaf by the map's needleleaved share, and the
  terrain turns the canopy toward the conifers' or the broadleaf green as that share passes or
  falls short of the biome's own. Older stops keep the climate and HYDE for how much forest
  stands; a kind of forest follows its climate and soil more than its clearing.

### Iceland's woods

Iceland's coast has the mild wet climate that grows giant conifers elsewhere, and the forest map
calls 64% of its woods needleleaved, native birch such as Þórsmörk's among them. So the island
keeps its own history instead (`timefly_core::vegetation::iceland`), at every stop of the last
115,000 years. Its rivers get no strip of trees either, and no conifer grows wild there since the
last pines died out about 1.1 million years ago.

| Year | Woods (km²) | Source |
| --- | --- | --- |
| to 7550 BCE | 0 | the birch family's first DNA in lake Torfdalsvatn, 9,500 years ago ([Harning et al. 2023](https://pmc.ncbi.nlm.nih.gov/articles/PMC10642962/)) |
| 5050 BCE to 870 CE | 25,000 | [20,000 to 30,000 km² at the settlement](https://timarit.is/page/6780251) (Náttúrufræðingurinn 2016); [25 to 40% of the land](https://www.skogur.is/en/forestry/forestry-in-a-treeless-land/history-of-forests-in-iceland) (Icelandic Forest Service) |
| 1077, 1300, 1700 | 9,000, 4,000, 2,000 | our estimates: Reykholtsdalur was mostly cleared by 1077 and Mývatn's birch went slowly until about 1300, by their pollen; by then the Church was buying up what woods were left |
| 1900 to 1950 | 1,200 | the least: under 1% of the land (Forest Service); 1,250 km² of birch in the 1977 survey ([PMC4242221](https://pmc.ncbi.nlm.nih.gov/articles/PMC4242221/)) |
| 1990 | 1,450 | the 2016 survey's birch less the 130 km² it had gained since 1987 to 1991, and early plantations |
| 2016 | 1,900 | 1,506 km² of birch and 400 km² planted (Forest Service) |
| Present | 2,000 | 2016 and ten years' planting at 10 to 15 km² a year |

- **Where.** The last 1,200 km² and today's woods stand where the forest map's latest view has
  trees, its cover scaled to the year's area. The rest is ours: patches a few kilometres across, by
  noise, over the ground below about 350 m, which is about the climate's limit for birch woods
  (28,000 km², PMC4242221). As the area falls the patches shrink toward their hearts.
- **Conifers.** Only plantations, none before the 1950s, when planting took off; 14% of today's
  woods (spruce, pine and larch are about 60% of what is planted, birch most of the rest). Where
  they stand is noise, not a map.
- **Heights.** Four fifths of the birch is under 2 m and under 2% passes 8 m (PMC4242221): a stand
  is 1.8 m at its lowest and 11 m at its best, by the map's cover. Before the settlers' sheep the
  best places stood taller (our estimate). Planted conifers reach 12 m today.

## Stars

[`sky/stars.json`](sky/stars.json) holds the 2,893 stars that a polar night shows: those of the Yale
Bright Star Catalogue down to magnitude 5.5, and every fainter one that a constellation's line
ends on. Each row is the J2000 right ascension and declination (degrees), the drift east and north
(arcseconds a year), the V magnitude and the B-V colour, brightest first. `figures` holds the 88
constellations' lines from d3-celestial, each a chain of rows; every end lies within 0.05° of its
star. The bake pins both sources by commit:

```sh
cd tools/bake && uv run --locked python ../bakers/bake_stars.py --raw-dir ../../data/raw/stars
```

The game moves the stars to each date itself (`timefly_core::heavens::stars`): the axis' 25,772-year
swing for every star, and each star's own drift. The drift is taken as a straight line, so the
constellations' lines are left out beyond 300,000 years, and from a million years on the sky is made
up. How bright and where the auroras are is a painter's choice round the measured shape of the
auroral oval, not a forecast.

## Tree heights

The [tree height map](https://github.com/adsouza/time-fly-data/blob/main/tables/vegetation/tree_heights.bin) is Meta and the World Resources Institute's
global canopy height map (Tolan et al. 2024, Remote Sensing of Environment 300, 113888,
doi:10.1016/j.rse.2023.113888; CC BY 4.0, © Meta and World Resources Institute), a 1 m map of
tree heights estimated from Maxar imagery (mostly 2018–2020) by a model trained on airborne and
GEDI lidar. Its 10° aggregate tiles on AWS open data
(`s3://dataforgood-fb-data/forests/v1/alsgedi_global_v6_float_epsg4326_v3_10deg/`, 365 tiles of
40,000 × 40,000 pixels, about 28 m) give each pixel statistics of the 1 m heights inside it;
the bake reads the `p95` layer, each pixel's 95th percentile height, which sees the crowns rather
than the gaps between them (the `avg` layer puts the central Amazon's stands near 21 m, the
`p95` layer near 24–27 m).

The bake (`uv run --script tools/bakers/bake_tree_heights.py --reduce CELLS_DIR`, then `--pack
CELLS_DIR data/vegetation/tree_heights.bin`) reads 8 of each 60″ cell's 67 rows of pixels across
its middle, over HTTP ranges (the 189 GB of tiles never land on disk), and finds per cell the
90th percentile height of the sampled pixels 3 m or taller, the height of the stand's taller
trees (none where fewer than 20 sampled pixels hold trees). The table keeps one byte per 120″
cell (3.7 km; heights change slowly, and 60″ cells would take four times the bytes): the mean of
its 60″ cells with trees in whole metres, 0 where none has. Tiles of 1° hold 30 × 30 cells, zstd
level 19; tiles with no tree are left out. Output 4,973,697 bytes in 16,519 tiles, sha256
c6c76244c168be1a18d036f3ea08dfe37cd85b69b870f4d2bdd3501bb48817e6, baked 2026-12-15.

The region generator reads the map at every Holocene texel into the forest field's flags byte
(its trees' height in whole metres above the flags, up to 63 m;
`timefly_core::vegetation::forests::texel_height_m`). A stand's height follows its climate and
soil more than its clearing, so every Holocene stop reads the one map, as the forests' kinds do.
Where a texel carries a height, plant placement draws a Modern tree's height from 0.6 to 1.05
times the map's stand height at the tree's own place (so overlapping regions grow the same
tree), whatever its kind's own range.

## Lake shores

The [lake shore database](hydrology/lake_shores.bin) and its table
[`hydrology/lake_shores.json`](hydrology/lake_shores.json) are distributed under
[ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/), separately from the game. The lake
map draws Natural Earth's lakes on 3 arc-minute cells (about 5.5 km), and ETOPO smooths a low
island under its lake, so the islands in a lake cannot show: the St Lawrence's Thousand Islands
and Toronto's islands were open water in Lake Ontario. Each box holds the shore of
[OpenStreetMap contributors](https://www.openstreetmap.org/copyright) round its lake, read from
the [Overture Maps](https://overturemaps.org) base theme (release 2026-11-18.0): the water areas
(lakes, rivers, canals, reservoirs and plain water, less OSM's island and islet areas) that join
one of the box's seeds, where the
[Copernicus DEM GLO-30](https://spacedata.copernicus.eu/collections/copernicus-digital-elevation-model)
surface stands at most 3 m above the box's level (so the Rideau Canal above Kingston Mills, 13 m
higher, is no part of Lake Ontario). A box may allow more: the lake
map holds Lake Ohrid 4 m too low. Every other cell is land. Water narrower than 60 m and land
narrower than 100 m are left out, as in [Island shores](#island-shores). The boxes are the
Thousand Islands from Amherst Island to Chippewa Bay, and Toronto's waterfront from Humber Bay to
Ashbridge's Bay, both at Lake Ontario's 74 m, and the whole of Lake Ohrid at 689 m, so that the
church at Kaneo stands on its cliff and not in the water.

Each box stores the signed distance to that shore (positive on land, in 8 m steps, clamped to
±1,016 m) on a grid 4 arcseconds apart, zstd-compressed, in the harbour shores' layout under the
magic `TFS1`. The game draws the lake's shore from it inside the box, as a reservoir's shore box
draws its reservoir's, blended across the box's outer 1.5 km. A box's `pieces` date its shore in
the [made land](#made-land) schema: Toronto's peninsula until the Eastern Gap (1858), the Port
Lands (1929), Front Street's harbour fill (1925), the island airport over Hanlan's Lagoon (1939)
and the Leslie Street Spit (1980), each with its source. They stay out of `made_land.json`,
which dates the coast mask's sea, because the coast mask counts the lake as land. Run from the
repository root, with the GLO-30 tiles under the boxes (`Copernicus_DSM_COG_10_N44_00_W077_00_DEM.tif`,
`..._N44_00_W076_00_...`, `..._N43_00_W080_00_...`, `..._N40_00_E020_00_...`, `..._N41_00_E020_00_...` from `copernicus-dem-30m.s3.amazonaws.com`) in
`DEM_DIR`:

```sh
uv run --script tools/bakers/bake_lake_shores.py data/hydrology/lake_shores.json data/hydrology/lake_shores.bin DEM_DIR
```

The 75,146-byte output had SHA-256
`1af53ac278ff6d5bfc8e53b7f361aeda5471a23ab7a05460afcf79b78bfa26c3` (2026-12-24; Lake Ohrid's box joined the two
of 2026-12-11).

## Lake outlines

The [lake outline database](hydrology/lake_outlines.bin) is distributed under [ODbL
1.0](https://opendatacommons.org/licenses/odbl/1-0/), separately from the game. The hydrology holds
each lake of the [lake map](#present-day-lake-map-natural-earth) as nodes 10 km apart, which say
whether the lake is there and how high it stands but not where its shore runs. Each of the map's
1,093 lakes has a box holding the shore of [OpenStreetMap
contributors](https://www.openstreetmap.org/copyright), read from the [Overture
Maps](https://overturemaps.org) base theme (release 2026-11-18.0): the lake, reservoir and plain
water areas that lie at least half on Natural Earth's outline of the lake, or that cover at least a
tenth of it. For 105 lakes (unmapped ones in northern Canada, and salt lakes whose water comes and
goes) OpenStreetMap's areas cover under 30% of Natural Earth's outline or have under half its area,
and the box holds Natural Earth's outline. Lakes at one level share their water where their boxes
overlap.

Each box reaches 22 km past its lake and stores the signed distance to the shore (positive on
land, in 8 m steps, clamped to ±1,016 m) on a grid 15 arcseconds apart, zstd-compressed, in the
harbour shores' layout under the magic `TFO1`. The game applies an outline to a lake standing
within 5 m of the map's level, moved by the era's shift, so an ice age's larger lake keeps its own
shape. The [lake shore](#lake-shores) boxes are finer and win inside their bounds. The file is kept
in Time Fly Data ([world tables](tables/README.md)). Run from the repository root, after
`timefly-fetch`; the fetch reads about 9 GB in two minutes and the bake takes two more:

```sh
uv run --script tools/bakers/bake_lake_outlines.py data/raw/naturalearth/ne_10m_lakes.zip data/hydrology/lake_outlines.bin [CACHE_DIR]
```

The 3,860,907-byte output had SHA-256
`467b3f15c6f62d661bc872ff037828bc0999aac6aead5a04b034af52700ab0d7` (2026-12-24).

## Made land

The [made land database](hydrology/made_land.json) is distributed under
[ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/), separately from the game. Each piece
is ground filled out of a harbour, with the year the fill reached its outer edge (`made_ce`)
and the source of that date; before that year the game draws it as water. Its landward side
follows the street that marked the old shore, a centreline of
[OpenStreetMap contributors](https://www.openstreetmap.org/copyright)' street segments read
from the [Overture Maps](https://overturemaps.org) transportation theme (release 2026-11-18.0);
its seaward side is today's land from [Harbour shores](#harbour-shores) widened by 80 m. Lower
Manhattan's East River shore stood on Pearl and Cherry streets until the waterfront moved out
to Water Street (1730), Front Street (1780) and South Street (1800); its Hudson shore on
Greenwich Street until it was filled out to West Street (about 1830), with the Battery (filled
from 1855, joined to Castle Garden about 1869) and Battery Park City (1976) still river. New
Amsterdam's strand stays dry before all of them: the fort and the houses on the Castello Plan
(1660) stood seaward of today's street lines. The shore north of Batavia's castle, which had a
wall and a gate on the sea, is drawn by hand (approximate) and is water before 1750. So is the
dock at the foot of Philpot Street in Baltimore, from the insurance map of 1880; the atlas of 1906
still shows it open, and 1925 for its filling is a guess. Run from the repository root:

```sh
uv run --script tools/bakers/trace_made_land.py data/hydrology/harbours.bin data/hydrology/made_land.json
```

The Zuiderzee polders are pieces too, drained out of the sea: the Wieringermeer (dry 1930), the
Noordoostpolder (1942), East Flevoland (1957) and South Flevoland (1968). Each outline is its
municipalities' or province's land (Overture Maps divisions, OpenStreetMap boundaries) less the
lakes and channels round it (Overture Maps base water), drawn 80 m out over the water and kept
off the old land beside it; Flevoland's two polders are split along the Knardijk, and Urk, an
island until 1939, is cut out of the Noordoostpolder where
[Copernicus GLO-90](https://spacedata.copernicus.eu/collections/copernicus-digital-elevation-model)
(© DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018 provided under COPERNICUS by
the European Union and ESA) stands over 1 m about its village. Schokland, an island until the
polder fell dry round it, is a hole in the Noordoostpolder (`holes`), drawn by hand along its
ridge in that DSM and OpenStreetMap's woods and wetland on it (approximate). The Zuiderzee's
dikes are pieces too, the
Afsluitdijk (1932) and the Houtribdijk (1975), each a corridor 250 m either side of the road
along it, and the Marker Wadden islands (2018), the hull of their land in the IJsselmeer's
harbour box. Each script rewrites only its own pieces:

```sh
uv run --script tools/bakers/trace_polders.py data/hydrology/harbours.bin data/hydrology/made_land.json
```

Islands built out at sea are pieces too: off Dubai, the Palm Jumeirah (2006), the Palm Jebel Ali
and The World (2008), Bluewaters Island with Dubai Harbour's breakwater (2018), and the Deira
Islands (2015) off Deira. Each outline
is the convex hull of the land of its harbour box ([Harbour shores](#harbour-shores)) inside a
box of its own and seaward of the old beach, drawn 80 m out; the water the hull holds between
fronds and islets is sea at every stop anyway:

```sh
uv run --script tools/bakers/trace_islands.py data/hydrology/harbours.bin data/hydrology/made_land.json
```

A river that moved is two pieces. At Bangkok the Chao Phraya's cuts of 1542 (past the Grand Palace),
1636 (below Nonthaburi) and 1722 (Ko Kret's) are dug pieces, and the two bends that the first two left dry are
made land, the river 220 m wide until its year: `"river": true` marks an outline that is both banks
of a river, so that the ground beside it counts its distance from them. The bends' courses are those of the
canals they became, from OpenStreetMap. The script also writes those canals and the city's moats
([`thonburi.json`](landmarks/canal_sources/thonburi.json)), and OpenHistoricalMap's thinner lines of
the same water are left out of the game (`landmarks::waterways`):

```sh
uv run --script tools/bakers/trace_bangkok.py data/hydrology/made_land.json
```

Water dug out of the land is a piece the other way round (`"dug": true`): ground before its year,
water after. Dubai Creek's Business Bay reach (finished 2007, to Shaikh Zayed Road) and the Dubai
Water Canal on to the sea (opened 2016) are OpenStreetMap's water named Dubai Canal (Overture Maps
base theme), cut at Shaikh Zayed Road and drawn 20 m out over their banks:

```sh
uv run --script tools/bakers/trace_canals.py data/hydrology/made_land.json
```

Land that the sea took is a dug piece as well: ground until it sank, water after. The delta plain
under Abu Qir Bay, east of Alexandria, is three of them (2026-12-25): the outer plain, lost by 500;
the ground of Canopus, lost after the flood of 741 to 742; and that of Thonis-Heracleion, lost by
786, after its last coins. The lagoon round Thonis and the Nile's Canopic mouth are left out of the
pieces, so they are water throughout, and today's water joins them as each piece goes. The shapes
are drawn by hand, in kilometres about Thonis, after the maps of Brocard et al. 2024 ("Fate of two
cities built on sinking ground", with the shore of 500 BCE after Chen et al. 1992), and the two
cities lie where Stanley et al. 2004 have them. The year of the outer plain is a guess, and so are
the plain's shores between the points those maps fix. The elevation grid has only the sea floor
there, and land drawn over sea floor climbs to 13 m like a beach with dunes; `land_top_m` holds
such a piece to the height its ground stood (2.2 m here). The river pass draws a second, small
channel from the lagoon to the sea between the two cities, about where one of the branch's older
beds lies.

```sh
uv run --script tools/bakers/draw_abu_qir_bay.py data/hydrology/made_land.json
```

Amsterdam's shore is dated too (2026-12-11). Until the North Sea Canal (1865 to 1876) the IJ
reached from the city's waterfront to Velsen, 2 to 5 km wide, the Wijkermeer north of it; its old
shore is drawn by hand along the dikes OpenStreetMap still names (the Spaarndammerdijk, the
Slaperdijk, the Zeedijk, the Westzanerdijk, the Buiksloterdijk, the Nieuwendammerdijk, the
Zeeburgerdijk; approximate, to about 100 m) as one piece made in 1877: the IJ polders, the
station islands, the docks, the north bank and Zeeburg all fall between the 1857 and 1929 stops,
but for the Westerdok (1834) and Buiksloterham (1851), which are drawn with them.
The western islands (1615) are drawn by hand and the eastern islands (1658) are their
neighbourhood; IJburg (2005) is its neighbourhood. The lakes drained round the city are pieces
too: the Beemster (1612) and the Wijde Wormer (1626) as the villages laid out on them, the Purmer
(1622) and the Haarlemmermeer (1852) as the inside of their ring canals. The North Sea Canal's
cut through the dunes at IJmuiden (1876) and the Merwede Canal (1892, widened into the
Amsterdam-Rhine Canal) are dug pieces, the harbour grid's water inside their outlines:

```sh
uv run --script tools/bakers/trace_amsterdam.py data/hydrology/harbours.bin data/hydrology/made_land.json
```

New Orleans' lakefront, filled out into Lake Pontchartrain from 1926 to 1934 (seawall 1930), is a
piece made in 1930, its old shore along Allen Toussaint Boulevard (once Robert E. Lee Boulevard)
and Leon C. Simon Drive; Shushan Airport (1933) is drawn by hand. The canals dug east and south of
the city are dug pieces, the harbour grid's water along each canal's OSM line: the Industrial
Canal (1923), the Intracoastal Waterway's cut to the Rigolets (1944), the Mississippi River-Gulf
Outlet (1965), the Harvey Canal (1839) and the Algiers Canal (1956). The city's drainage outfall
canals are narrower than the harbour grid draws and are left out:

```sh
uv run --script tools/bakers/trace_new_orleans.py data/hydrology/harbours.bin data/hydrology/made_land.json
```

City districts on filled land are pieces too: Boston's South End in three, cut from its
neighbourhood along Tremont and Washington streets (the Neck stays land 120 m either side of
Washington Street): between the Neck and Tremont Street (1851), beyond Tremont Street (1870) and
east of the Neck out to the South Bay (1862); Back Bay (1882), South Bay (1900, drawn
by hand), the South Boston Flats now the Seaport (1915), and Logan Airport (1970), dated after
Nancy S. Seasholes, *Gaining Ground: A History of Landmaking in Boston* (2003); and in Hong Kong,
Kai Tak's runway (1958), the West Kowloon Reclamation (1995) and the Chek Lap Kok airport platform
(1998), the first two drawn by hand, and its older harbour fronts, each everything seaward of a
road that was the shore (Queen's Road to 1900, Hennessy Road to 1930, Connaught, Harcourt and
Gloucester Roads to 1965, Lung Wo Road to 1997; Shanghai Street to 1905, Chatham Road South to 1975
and Kwun Tong Road to 1965 in Kowloon; Causeway Road for Victoria Park, 1955), cut to a box drawn by
hand; in New York, Manhattan's Hudson shore beyond Washington Street (1835) and Eleventh Avenue
(1870) and its East River shore beyond Avenue C, cut at 14th Street (1840 south of it, Stuyvesant
Cove 1870 north of it), and beyond First Avenue (1870), Ellis Island beyond its first 3.3 acres
(1900), Governors Island's south half (1910), LaGuardia (1939, the hull of its runways), the
Collect Pond (1811, an inland pond drawn by hand) and Jersey City's Harsimus Cove (1880) and
Communipaw Cove, now Liberty State Park (1900), both drawn by hand, East River Park beyond the FDR
Drive (1939), and in Brooklyn the Navy Yard over Wallabout Bay beyond Flushing Avenue (1900) and
Red Hook's Atlantic Basin beyond Imlay Street (1850) and Erie Basin beyond Beard Street (1870),
all three approximate;
Venice's Marittima (1880), Sant'Elena round its old monastery (1900), Tronchetto (1961), Sacca
Fisola (1965) and Sacca Sessola (1870), drawn by hand; Singapore's Telok Ayer Reclamation beyond Telok Ayer Street (1890),
Marina Bay beyond Shenton Way and Raffles Quay (1985), Marina South, East and Centre (1985, drawn
by hand), Nicoll Highway beyond Beach Road (1965) and Marine Parade beyond East Coast and
Mountbatten Roads (1975); beyond Telok Ayer Street, Shenton Way and Beach Road today's shore is
past the box, so a point names the side of the road that was sea; San Francisco's Yerba Buena
Cove beyond Montgomery Street, cut at Front and Fremont streets (1854 inside them, 1865 beyond), Mission Bay (1900, drawn by hand), the Marina beyond Chestnut
Street (1915) and Treasure Island (1937, drawn by hand); Seattle's Harbor Island (1909) and the
SoDo tideflats (1915), both drawn by hand, and its waterfront beyond Western Avenue (1934); the
polders of the bay of Mont-Saint-Michel west (1880) and east (1900) of the Couesnon, drawn by hand;
Sydney's Circular Quay (1845), the head of Darling Harbour (1880) and the Captain Cook Graving
Dock joining Garden Island to Potts Point (1945), drawn by hand; Istanbul's Yenikapı event area
(2015), drawn by hand; Mumbai's flats between the seven islands of Bombay (1845: the islands drawn by hand after
the 18th-century maps, pinned to the forts and hills on them, and all the box's land but them
filled), Marine Drive (1940) and Nariman Point with Cuffe Parade (1975), both drawn by hand; and
Tokyo Bay's fill, grouped by the gaps between
stops: Edo's first (1620: the Hibiya inlet, Ginza's shore, Shiodome), Tsukuda-jima (1644), Tsukiji
(1658) and Fukagawa (1700) after the great fire of 1657, the Meiji and Taisho fill (1920:
Tsukishima, Shibaura, the Keihin works), the Showa fill from Kawasaki to Sodegaura (1970), and
Haneda's offshore runways with the Central Breakwater's outer landfill (2000), each the
neighbourhoods filled in its years (every level of the divisions theme, grown out over the water
only), with Ichikawa to Narashino, Chiba's port, Sodegaura and the Central Breakwater drawn by hand
seaward of their old shore. Each Boston and Hong Kong district is its
neighbourhood from the Overture divisions theme (OpenStreetMap boundaries) drawn 80 m out over the
water and kept off the neighbourhoods beside it; the airport is the hull of its runways and
taxiways (the Overture infrastructure theme), 150 m out:

```sh
uv run --script tools/bakers/trace_districts.py data/hydrology/harbours.bin data/hydrology/made_land.json
```


## Present-day lake map: Natural Earth

| File | Size (bytes) | SHA-256 |
|---|---|---|
| `data/raw/naturalearth/ne_10m_lakes.zip` | 2,349,685 | `0803a06f9c3cb4671d89b68c48b142aad9366ba40f665245e12a913fbc61722a` |

Natural Earth 1:10m physical vectors, lakes, version 5.0.0, URL
`https://naciscdn.org/naturalearth/10m/physical/ne_10m_lakes.zip` (public domain; no permission
needed, credit appreciated). The zip holds a polygon shapefile in lon/lat degrees with 1,355
features: 1,056 `Lake`, 69 `Alkaline Lake` and 230 `Reservoir` (`featurecla`). The Caspian is not
among them (Natural Earth maps it as sea; the lake level table holds it).

The rivers' continental pass checks lakes against it where the terrain is today's (recent eras;
rivers and lakes Task 8b, owner ruling 2026-11-25): an open lake the map does not hold is cut
through, and one standing above its mapped surface drops to it.

`cd tools/bake && uv run timefly-bake lakemap --zip <ne_10m_lakes.zip> --etopo ../../data/raw/etopo/ETOPO_2022_v1_60s_N90W180_surface.nc --out ../../data/hydrology/lake_map.bin`
(`timefly_bake.lakemap`) reads the shapefile straight from the zip with its own small reader,
keeps the lakes (`Lake`, `Alkaline Lake`, and the 34 reservoirs that are natural lakes a dam
regulates or raised, `NATURAL_LAKES`: Mjøsa, Lac Saint-Jean, Lake Il'men and others; other
reservoirs are dropped, since dams are not in the terrain and the game spans the past),
rasterises them at cell centres onto a 3′ equirectangular grid (7,200 × 3,600, row 0 north,
islands are holes). The shipped map holds 1,093 lakes in 55,542 cells and occupies 77,158 bytes.
The shores and binary format are the same as the previous bake. The surface level occupies four
bytes per lake.

`cd tools/bake && uv run timefly-bake reservoirs --zip <ne_10m_lakes.zip> --out ../../data/hydrology/reservoir_map.bin`
(`timefly_bake.reservoirmap`, water-fit Task 8) bakes the reservoirs from the same zip into the
same grid and format, with each reservoir's dam year (Natural Earth's `year`, CE; 0 where it
gives none) in place of a level. It leaves out the 34 reservoirs that are natural lakes a dam
regulates or raised (Mjøsa, Lac Saint-Jean, Lake Il'men, Lake Zaysan and others; the list is
`NATURAL_LAKES`), which the lake map holds as lakes, and grows each reservoir by one cell, since
a drowned canyon is narrower than the 10 km lattice. The terrain is today's, so it holds each
reservoir's flat surface and the gorge its dam closes; in a past era before the dam year, the
pass breaches a closed basin that lies on the reservoir instead of filling it (Lake Powell drew
2,000 years ago). The shipped map holds 196 reservoirs (36 undated, taken to postdate every past
era) in 21,833 cells and occupies 33,004 bytes.

`reservoir_lakes.json` lists reservoirs drawn as lakes from their fill year (M6 Task 20: Lake
Nasser; Task 21: every other Global Dam Watch reservoir of 100 km² or more that is not a
natural lake a dam regulates, 366 of them). `python3 -I tools/bakers/reservoir_table.py --zip
<GDW_v1_0_shp.zip> --dem <tiles> --fetch` writes the Task 21 rows after Nasser's: it fetches the ~1,200 Copernicus
GLO-90 tiles the outlines touch (about 5 GB, from `copernicus-dem-90m.s3.amazonaws.com`), takes
each level from the elevation most cells inside the outline share (the DEM flattens water) or,
where none holds 40%, the lower quartile along the shore, and keeps its exclusion and fill-year
tables in the script (plan B9). `cd tools/bake && uv run timefly-bake reservoir-lakes --zip <GDW_v1_0_shp.zip> --out
../../data/hydrology/reservoir_lakes.bin` rasterises their Global Dam Watch v1.0 outlines (CC BY
4.0; figshare file 47913754, about 70 MB, read in place) onto the lake map's grid and format,
with each one's table level. Beside landmarks, the boxes under a reservoir's `shores` take the
shore from Copernicus GLO-30 instead: `uv run timefly-bake reservoir-shores --dem-dir <tiles>
--out ../../data/hydrology/reservoir_shores.bin` reads the GLO-30 tiles the boxes touch (from
`copernicus-dem-30m.s3.amazonaws.com`), takes the cells at exactly the table level as water (the
DEM flattens it), and stores a signed distance to the shore at one arc-second in the harbour
shores' layout (magic `TFR1`). A box may keep every few arc-seconds instead (`cell_arcsec`). A
reservoir marked `perched` stands over the country round it, held up by dikes: past the bank round its
shore (450 m, then 450 m of slope) there is none of its water, however near the water pass's nodes lie. The
West Forebay above Churchill Falls is one (2026-12-31): its nodes, 10 km apart, had spread it over the
gorge. Its box, 71 by 40 km at 6 arc-seconds, holds the whole reservoir. All the boxes occupy 79,444 bytes. The 367 outlines occupy 40,180 bytes.

The offline lookup `data/hydrology/hydrolakes_surfaces.csv` contains only the Natural Earth
feature ID, HydroLAKES parent ID and elevation for 873 matched features (16,842 bytes).
`lake_levels.json` overrides a lake and bays sharing its parent. For example, Whitefish Bay
and Lake Superior both stand at 183.4 m. The 220 unmatched footprints keep their previous
ETOPO 60″ median estimates. The HydroLAKES v1.0 Dead Sea elevation (−415 m) refers to the
source dataset's epoch. Titicaca reads 3,815 m and Baikal uses the cited override of 455.5 m.

To regenerate the lookup, obtain the HydroLAKES v1.0 polygon shapefile zip (820,295,132 bytes,
SHA-256 `9ef63498569dd7ccd0b8d8852da026e009a75f42d293f00e483f3b9fcfe8e1f9`) in temporary
storage. From `tools/bake`, run `uv run --with shapely==2.2.0 python -m timefly_bake.lake_surfaces
<ne_10m_lakes.zip> <HydroLAKES_polys_v10_shp.zip> ../../data/hydrology/hydrolakes_surfaces.csv`
as one command. The extractor streams the SHP and DBF from the archive. Delete the archive
after extraction. The normal lake bake uses the lookup and the game embeds only the baked map.

The largest overlapping source polygon supplies the elevation when it covers more than half
the Natural Earth footprint, or at least 10% with a matching name. If the lake is split across
several source polygons, their combined coverage must exceed half at elevations within 2 m of
the largest contributor. The v1.0 elevation field mainly uses the most frequent EarthEnv-DEM90
elevation within each lake. Source and licence: Messager et al. (2016), CC BY 4.0.
[HydroLAKES data and technical documentation](https://www.hydrosheds.org/products/hydrolakes).

At the present-day snapshot the pass takes every lake from this map (Task 8b round 2): each
mapped lake at its baked surface over its own lattice nodes, the lake level table's lakes at
the table's levels; in past recent eras the map only caps open lakes.

`data/hydrology/straits.json` lists seaways narrower than the pass's 10 km lattice (the
Bosporus, sill about 35 m): with today's terrain the pass lowers their nodes to the sill, moved
with the era's shift, so the Black Sea is sea at the present day and closed when the sea stood
below the sill. Hand-made, like `lake_levels.json`; Task 11's Python reads it too.

## OpenHistoricalMap test features

OpenHistoricalMap publishes map-rendering tests alongside historical records in its
worldwide data. Test objects can have ordinary place tags, coordinates, populations
and dates. For example, a cluster near 70.005° N, 42.295° W qualified for the
1776 settlement layer and put a red dot on the Greenland ice sheet. Flying down
revealed test roads and buildings at the same site. Some objects carry
`testbed=yes`. Other objects, including the fictional town Townvilleopolis, have no such
tag. [Why OpenHistoricalMap has a fictional city in Greenland](https://wiki.openstreetmap.org/wiki/OpenHistoricalMap/FAQ#Why_is_there_a_fake_city_in_Greenland%3F)

Use the shared filter before assembling geometry, inheriting dates from relations
or matching features to the historical catalogue. It excludes objects tagged
`testbed=yes` and reviewed node, way and relation IDs, including tests outside
Greenland such as Canada's Test City (changeset 185162) and copied Romanian
buildings. [Shared filter](../tools/bakers/ohm_testbeds.py) · [Reviewed IDs](ohm-test-features.ids)

When refreshing a snapshot, trace suspicious features to their source tags,
changeset and relation members. Record confirmed test objects by typed ID
(for example, `n2096350253` for Townvilleopolis). Review members individually because
a test route can reference a genuine road. A place name containing “Test” or
proximity to a test site is only a clue. After rebuilding affected layers,
check the removed IDs against the reviewed list and inspect a nearby genuine
feature. The settlement regression checks both the empty Greenland test site
and the coastal settlements Godthåb, Neu-Herrnhut and Qeqertarsuaq in 1776.
[Regression tests](../tools/bakers/test_ohm_testbeds.py)

## Historical jurisdictions and place names

The globe and regional flight captions use the worldwide political survey for dated borders, overlapping claims and historical place names in their recorded languages. [Bake, coverage and verification](culture/political/README.md)

Where that survey names no local division, today's captions take the [district from Overture Maps](culture/districts/README.md) (OpenStreetMap contributors, ODbL 1.0; geoBoundaries and Esri Community Maps, CC BY 4.0).

## Dated industrial sites and ports

The worldwide OHM industry survey adds dated mines, quarries, mills, factories and waterfronts to settlement tiles. The import guide includes the coverage audit, geometry and date rules, and source credits. [Industrial sites and ports](industry/ohm/README.md)

## Wind turbines, windmills and wind pumps

Turbines and surviving windmills stand where OpenStreetMap, GOWIRES, the US Wind Turbine Database and Wikidata place them. Two hand-kept tables add the mills that villages once had and the pumps that stood out in the country, by century and kind. [Wind turbines, windmills and wind pumps](industry/wind_README.md)

## Solar farms

Today's solar farms lie where OpenStreetMap and TransitionZero's Solar Asset Mapper map them, with their rows the way that the mapped ones run. A hand-kept table adds the first plants in the Mojave, which stood in 1991, and the towers that fields of mirrors shine at. The two world tables have licences of their own, one of them non-commercial (CC BY-NC 4.0). [Solar farms](industry/solar_README.md)

## Historical empires (Cliopatria)

Cliopatria v0.2.2 (Seshat Global History Databank, Bennett et al. 2025, *Scientific Data*, [doi:10.1038/s41597-025-04516-9](https://doi.org/10.1038/s41597-025-04516-9); Zenodo [doi:10.5281/zenodo.13363121](https://doi.org/10.5281/zenodo.13363121), CC BY 4.0) supplies historical polity borders baked by `tools/bakers/bake_empires.py` into `data/culture/political/empires.json` (108 polities: 50 conquering empires and 58 pre-1500/regional states). See [Political boundaries and empires](culture/political/README.md).

| File | URL | SHA-256 |
|---|---|---|
| `data/raw/political/cliopatria.geojson.zip` (47,151,553 bytes) | https://raw.githubusercontent.com/Seshat-Global-History-Databank/cliopatria/v0.2.2/cliopatria.geojson.zip | `20d8e38baf8ea958d149883bc9b8e10f72c703bfdc79cb655b4fe16534c2f003` |

## Power plants

Nearly 8,000 coal, oil, gas, nuclear, geothermal, biomass and hydro plants stand on the ground OpenStreetMap maps for them, with their cooling towers, from the year that OpenStreetMap, WRI's Global Power Plant Database or Wikidata gives. The table is under the ODbL 1.0. [Power plants](landmarks/power_plants/README.md)

| File | URL | SHA-256 |
|---|---|---|
| `data/raw/power/global_power_plant_database_v_1_3.zip` | https://wri-dataportal-prod.s3.amazonaws.com/manual/global_power_plant_database_v_1_3.zip | `59f3e57312a85eec3c281608e5f3c8f993d8fdad5dde179430dca42f2ac6ce99` |

## Castles of the World

9,461 castles, fortresses, palaces and ruins outside the curated landmarks and OpenHistoricalMap
buildings, baked from factual Wikidata-derived records under CC0 1.0 (no Commons photos or
Wikipedia texts). [Castles of the World](landmarks/castles/README.md)

| File | URL | SHA-256 |
|---|---|---|
| `data/raw/castles/castles.csv` | https://raw.githubusercontent.com/Flightmussy/castlemap-dataset/b066dcd88fb1b4aa922c71a200864f39cc71e9a8/castles.csv | `0cdcef08ceabf360bcc9b09b59a4e3e23f6de42e9ba56da24bd7c805d584abb9` |

## Modern waterfront piers

The 2026 view streams 10,987 decks and 797 buildings across 177 survey areas.
The [modern survey guide](modern/) covers offline installation and publication of the pier packs.
Run `uv run --script tools/bakers/bake_metro_piers.py /tmp/pier-cache` to rebuild the
[compressed geometry](modern/) from
[Overture Maps](https://docs.overturemaps.org/attribution/) release 2026-11-18.0,
© OpenStreetMap contributors and Overture Maps Foundation,
[ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/). The cache holds local
inputs keyed by release and survey bounds. The [audit](industry/modern/audit.json)
lists the areas in [frame order](industry/modern/index.json). Each line in the
[compressed source ledger](https://github.com/adsouza/time-fly-data/blob/main/sources/modern/piers/sources.jsonl.gz) links one area's
Overture pier IDs to versioned OpenStreetMap records and lists the contributing
land, water and building IDs.

The bake checks the 109 surveyed-city windows, the 2,500 m squares around
each flight's target, core and eye. It extends 200 m beyond the building survey
in each of the 116 skyline districts, giving a 5,200 m half-width. The wider
Yokohama district includes the original port window. Five additional port
areas use a 1,700 m half-width. Each mapped pier belongs
to one area even where windows overlap. The five original waterfronts keep
priority. Of the 230 areas, 53 supplied no unique line or polygon.

The 19,950 OpenStreetMap pier features comprise 6,873 area features and 13,077
centrelines. The bake keeps whole polygons, estimates a four-metre width for
lines and merges adjoining surfaces, preserving holes. It records 57 points
without inferring outlines. A deck uses the deepest wet sample among its
vertices and triangle centres. It sits 2.25 m above that local water level,
including on lakes and rivers. A deck with no resolved water stays hidden.
Both width and freeboard are rendering assumptions. Decks exclude moorings
and other buildings without changing the terrain.

The harbour bake leaves out land narrower than 60 m, and a terrain cell away from
its shores can span an entire headland. To keep landings attached, the renderer adds low
surfaces 2 m above the water. It skips triangles beyond the reach of
waves and subdivides the join with dry terrain to edges of at most 5 m.
These surfaces follow Overture land minus mapped water within 220 m of
where a pier meets the coast. Dar es Salaam uses 550 m to include the
market streets and approaches on both sides of the ferry channel.
In Tokyo, three bridge centrelines from the same pinned street survey
select the banks on both sides of two river crossings. The bake follows
mapped dry land within 800 m of these intersections to include the bends.
The spans themselves add neither land nor pier decks.
Across from Praça XV in Rio, two points on mapped streets select the complete
dry polygons of Ilha das Cobras and Ilha Fiscal, including the narrow causeway.
These islands have no pier entrance to trigger the usual shore treatment.
The points select existing land after mapped water is removed. A point in water
or on a polygon clipped by the survey boundary fails the bake.
Free-standing pontoons create no new connections.
The bake splits long quays into pieces up to 400 m across for streaming.
The surfaces exclude moorings and leave the terrain grid unchanged.
Mapped streets follow their height. Each wet sample of a mapped building
(centre and corners) needs support from a rendered land triangle.
Generated lots retain the ordinary water checks.

Only building polygons of at least 36 m² fully covered by surveyed pier areas
are drawn on the decks. Estimated widths never establish building support.
The bake uses reported heights, then floors at 3.6 m each, then a four-metre
fallback where both are missing. The deck and its supported buildings share a
water level, even when the renderer loads them in separate batches.
These present-day records do not establish construction dates or port activity.
Earlier years retain their dated OHM features.

### Marinas

[Marina outlines](industry/modern/marinas.json) say which of those docks have yachts, sailboats
and small motor boats along them. They are the OpenStreetMap `leisure=marina` areas that reach a pier
survey area, from the land use of the same Overture release (© OpenStreetMap contributors and
Overture Maps Foundation, ODbL 1.0), widened by 8 m, and the harbours there without one (a cluster of
docks, as described below), but for the walking and fishing piers of Gantry Plaza in New York: 620 in all. Each row is one outline: longitude and
latitude in turn, in 1e-5 degrees. Run
`uv run --script tools/bakers/bake_marinas.py /tmp/marina-cache` to rebuild the table. A dock with
four or more finger piers counts as a marina without an outline too. No survey counts the boats:
their sizes, kinds and the one berth in eight left empty are rendering assumptions
([rules](../crates/timefly_core/src/settlement/marinas.rs)).

The world's other marinas come with their own docks. Behind the 177 survey areas, the pier packs
hold 159,864 mapped piers from the same release, in cells of a tenth of a degree. They belong to the
mapped `leisure=marina` areas, or make up a harbour without one, as in Marseille and Nantucket: a
cluster of narrow piers at most 50 m apart, 400 m long in all, of which half and at least four are
docks 30 m long or more. A row of form 19 is a marina's outline, which the game reads and doesn't
draw. Lines get the same four-metre width, and these docks have no buildings or landings.
OpenStreetMap leaves out most of the gangways between docks and quays, so walkways 3 m wide join
each dock to a mapped quay within 60 m, or else to its nearest neighbour within 150 m. A row of form
20 holds the outermost corners of one joined group, and the game runs a gangway of up to 400 m from
them to the shore it draws. The walkways and gangways are rendering assumptions.

A row of form 21 is a breakwater, a mole or a quay by a harbour's docks, also of a survey area's:
OpenStreetMap's land narrower than 60 m within 400 m of them, which the shore databases leave out;
the release's `breakwater` features; and the land within 60 m of any of these that the drawn shore
cuts off, so each stands on the shore. They are drawn in stone, 4 m high, which is a rendering
assumption.

The [coast mask](#present-day-coastline) is up to a kilometre from the real shore, so marinas by the
sea are drawn only in a box with a finer shore: a harbour's, an island's or a city's, or one of the
3,313 [boxes chosen for them](#city-shores). The 237 harbours without one are left out. Those on
lakes and up rivers are drawn only where the game draws water. The marinas without a mapped pier
stay empty.

Few marinas have a known date: 185 in OpenStreetMap (`start_date`) and Wikidata (CC0). So a
country's marinas all come at one stop, by when at least half of its dated ones stood, or on
judgement where fewer than three are dated: 1974 in the United States, Canada, France, Germany,
Finland, Sweden, Denmark and Uruguay; 1991 in Spain, the Netherlands, Great Britain, Croatia,
Turkey, Norway, Belgium, Italy, Ireland, Australia and New Zealand; and the Present elsewhere. The
cities' own frames show the Present alone, so 362 of their harbours come again in frames for the
years before it.

Once the survey areas are baked, run `uv run --script tools/bakers/bake_marina_docks.py
/tmp/marina-cache` to add the docks again, also after new boxes with a finer shore. Country borders
are Natural Earth's (public domain).

## Dated OpenHistoricalMap waterways

The worldwide import adds dated channels, surveyed bank and reservoir outlines, dams and weirs to the regional hydrology. The import guide describes time bounds, precedence, coverage and reproduction. [Audit and source ledgers](hydrology/ohm/README.md)

## Great waterfalls

`terrain/falls.bin` (2.6 MB) holds the ground, the rivers' levels and flow, and the sheets of falling
water at 37 falls, on grids of 4 to 14 m (40 m for the broad rivers above Niagara, Victoria and
Iguazu). `timefly_core::falls` reads it. Each falls carries its own source line.

Niagara, Victoria, Iguazu, Angel, Kaieteur, Yosemite and Gullfoss each have a script of their own. The
other 30 are the rows of `tools/bakers/falls/falls.json`, built by `more.py`: where each leap is, its
published drop and mean flow, the river's width and the survey to read. To add one, add a row, then
bake its box of fine relief and, where the game's river passes it by, its reach (`followed.py`).

    pip install numpy scipy scikit-image rasterio pyproj shapely pyarrow zstandard matplotlib
    export FALLS_WORK=/tmp/falls
    python3 tools/bakers/falls/download.py     # the ground and the map, about 3 GB
    python3 tools/bakers/falls/export.py       # 80 seconds; writes $FALLS_WORK/work/falls.bin

What is measured and what is fitted:

- The cliffs of the 30 m and 10 m surveys are blurred, so each edge is stood up again along the
  mapped one. The drops are set to published heights; `falls/tests.rs` cites them.
- The rivers' levels follow the surveys. Depths and speeds are estimates.
- The dry channels of today's hydropower at Niagara, and its canals, are left out.
- Niagara's edge stood further down the gorge at older stops: about 1 km a thousand years ago, by the
  Whirlpool 5,000 years ago and at the Niagara Glen 12,000 years ago. The ages are from
  [Tinkler et al. 1994](https://doi.org/10.1006/qres.1994.1050); the places are read off the map, to a
  few hundred metres. The others are drawn as they are now, back to the age each one's
  `to_age_years` gives: the end of the ice where ice covered them, and else the last ice age's height.
  Hukou has in truth worn its way upstream over that time.
- Falls that a dam or a power station leaves nearly dry for part of the year (Jog, Shoshone,
  Vøringsfossen) are drawn flowing at every stop.
- Tequendama is left out: the 30 m survey does not show its cliff where the falls are mapped.

The country round each falls is a box of `fine_relief.bin`.

### Listed falls

`terrain/listed_falls.json` (52 KB) lists falls that have no surveyed ground of their own. For each it
holds only where its brinks are, their levels and drops, the river's width and flow, its mapped line for
about 2 km, and 16 heights round it. `timefly_core::falls::made` makes the rest as a region loads, from the
region's own ground and river: it stands the slope up as a cliff at each brink, leads the river to
the lip and on from a level pool, and hangs the sheets. In a region the river generator holds the river at the
lip's level above a brink and at the foot's below it (`generate/rivers/ledges.rs`), and brings it down
evenly to the lip from the last place the water pass knows. A row marked `canyon` also gives the surveyed
heights round its falls, 40 m apart (`ground`, 16 KB): a river cuts the region's 293 m texels into a broad
valley, which hid Bowdoin Canyon.

To add one, add a row to `tools/bakers/falls/listed.json` and run

    FALLS_WORK=/tmp/falls PYTHONPATH=tools/bake python3 tools/bakers/falls/listed.py

then bake its box of fine relief (`bake_fine_relief.py`, which reads the list; boxes may not overlap, or
one ends in a step inside the other, so falls close together share one of `BOXES`). The script also writes
each river's line into `hydrology/surveyed_reaches.json`. Run it after `followed.py`, which
rewrites every reach whose name starts with `falls-`. A new box of fine relief moves the river
tables too: run the examples `hybrid_terrain DIR --relief-patch` (timefly_core) and `same_water`
(timefly_worldgen).

Add only a falls whose river the game draws above and below it: `listed_falls_stand_in_their_rivers`
(timefly_worldgen, on the real map) checks it. Where the game's river stops short, mend the river first. Eight
falls needed that (2027-01-01), for three reasons:

- The climate leaves the river under 20 m³/s, too little to draw: the Doubs, the Finlay and the Lockhart.
  `least` in [`hydrology/course_seats.json`](hydrology/course_seats.json) gives the course its real flow, as far
  back as the falls stand.
- Two rivers share one of the lattice's nodes, 10 km apart, before they meet: the Þjórsá and the Tungnaá, the
  Mohawk and the Hudson; or a lake's outflow joins its river too far down, as Black Lake's did past Elizabeth
  Falls. `seats` in the same file gives a stretch of a course its own nodes, each at a stated point of its line.
  Where two lines end up on one valley floor of the 1 arc-minute relief before they meet, as the Þjórsá's and
  the Tungnaá's did for 2 km, a reach for each brings them to one point, and the seat there states the level
  they meet at (`level_m`).
- The mapped course ends short of the sea, so its valley reads as a closed basin and is led out another way:
  the Columbia's stopped 80 km up its estuary, which took the Willamette round its falls. A reach of
  `surveyed_reaches.json` marked `"extends"` carries a course on from where it stops.

Each moves courses onto other nodes. Before the change run the example `hybrid_terrain RAW --raw`, and after it
`hybrid_terrain DIR --patch-from RAW`, then `same_water`.

- Drops are the published ones where the 30 m survey has room for them. Where it has less, the survey's is
  drawn, as at Ruacana (112 m of 120), Twin Falls (44 of 60), Kongou (30 of 56), Kiubo (27 of 60) and
  Elizabeth Falls (12 of 34). Nine have no published height that we found, so theirs is the survey's.
- `river` in a row names the river to follow where a side stream's line runs further, `head` draws its line
  through a lake above the falls, and `lip_m` gives the lip's level where the survey has smoothed the fall away
  (Saint Anthony and Ngonye).
- The falls of the Missouri, Shawinigan, Sarpsfossen and others with a dam at their lip are drawn as they
  were without it, at every stop.
- Most widths, and many flows, are estimates; `guess` in each row says which.
- Shivanasamudra is the western branch (Gaganachukki) alone, and Kongou one of its many channels.
- The game draws no river at Casca d'Anta at the Present, so its stream begins and ends with the falls'
  own ground.
- Churchill Falls (75 m) carries the whole river until 1970. Since 1971 the power station takes it, and the
  row's `later` leaves 6 m³/s in a sheet 8 m wide (owner, 2026-12-31). Until then the river itself comes that
  way (`rivers_past.json`); at the Present the falls have only their own stream. The station's reservoir, the West
  Forebay, stands 4 km off and stays on its own bank (`perched`, in `reservoir_lakes.json`).

## Surveyed city ground

`terrain/city_ground.bin` (150 KB) holds the ground of a city whose hills are too small for the
region's 293 m field: San Francisco's, 14.4 by 13.8 km on a 24 m grid. `timefly_core::city_ground`
reads it, and `generate::city_ground` in `timefly_worldgen` lays it over a region as a patch of the
kind the great waterfalls use. To add a city, add a row to `CITIES` in the baker.

    uv run --script tools/bakers/bake_city_ground.py data/terrain/city_ground.bin /tmp/dem

- The survey fades in from 15 to 80 m behind the drawn shore and one to five nodes from a lake or a
  river, so that no water moves.
- It is laid back to 26,000 years ago, as fine relief is. In a region older than 3,000 years it
  shifts with the ground round it.
- The terrain's made-up detail relief keeps off it: bumps of up to 0.7 m hid Lombard Street's bricks.
- Today's ground stands at every stop, so the cuts and fills of the last 180 years (Rincon Hill's
  Second Street cut, Telegraph Hill's quarries, the filled coves) are there too early.
- `real_bake_region/city_hills.rs` holds the tops of the city's 43 named hills to their surveyed
  heights, within 6 m or 6%.

## Today's river courses: Natural Earth

| File | Size (bytes) | SHA-256 |
|---|---|---|
| `data/raw/naturalearth/ne_10m_rivers_lake_centerlines.geojson` | 7,307,743 | `bb854a900ecbd3b408df46d5e16e3e0f974ba55993f9d8b5c26e855273c0905a` |

Natural Earth 1:10m physical vectors, rivers + lake centerlines, version 5.1.2, URL
`https://raw.githubusercontent.com/nvkelso/natural-earth-vector/v5.1.2/geojson/ne_10m_rivers_lake_centerlines.geojson`
(public domain; no permission needed, credit appreciated). 1,455 MultiLineString features: 1,202
`River` and 253 `Lake Centerline` (`featurecla`), `scalerank` 0–10.

`cd tools/bake && uv run timefly-bake rivers-today --geojson <ne_10m_rivers_lake_centerlines.geojson> --etopo ../../data/raw/etopo/ETOPO_2022_v1_60s_N90W180_surface.nc --out ../../data/hydrology/rivers_today.json`
(`timefly_bake.rivers_today`) keeps river parts through scalerank 8, together with lake
centrelines outside mapped lakes and the cited additions in `rivers_extra.json`. Cited flow
directions, connections and local ETOPO end heights determine upstream order. Ranks 0–7 use
1 km great-circle Ramer–Douglas–Peucker simplification. Rank 8 keeps all vertices at the
table's coordinate precision of 0.001°. The result has 1,921 courses and 105,936 points in
1,831,293 bytes. The Shyok and Arghandab lines come from WDBII/GSHHG 2.3.6. Their provenance
is in `rivers_extra.json` and their licence texts are in `data/hydrology/attribution/gshhg/`.

Eras older than 250 years burn this baseline followed by the [modern hybrid](../tools/bakers/hybrid/README.md)'s
small HydroRIVERS courses (its unnamed scalerank-8 courses that are not the baseline's own), each
cut where two points in a row lie within 12 km of a baseline course or a past course
(`rivers_past.json`), and at the shores of the lake map's lakes (HydroRIVERS runs a lake's
feeders on through it, and the burn sank a trench through the lake bed: Lake Urmia shrank to
812 km² at 1 ka). They take the surveyed reaches, as today's courses do. The cut is shipped as `small_courses.bin` (13,258 stretches, written by
`hybrid_terrain DIR --historical`), and `historical_course_floors.bin` and
`historical_ridged_steps.bin` are baked against it. Before
2026-12-21 the past eras burned the baseline alone, and the 10 km lattice drew every smaller
river as straight links across the plains.

The Lol junction at Nyamlel adds three short, downstream-oriented HydroRIVERS v1.0
courses. Their source reach IDs and simplification tolerance are in
`rivers_extra.json`. Time Fly ships the simplified lines and includes the HydroSHEDS
copyright notice in the game credits. [HydroRIVERS data and licence](https://www.hydrosheds.org/products/hydrorivers).

The Ravi and the Ghaggar-Hakra, which Natural Earth's 1:10m rivers lack, are two more
HydroRIVERS v1.0 courses (owner ruling 2026-12-03, for the Harappan towns of Milestone 5). Each
was traced from a seed reach upstream by the largest inflow and downstream along NEXT_DOWN to
the confluence with a larger river, by a stdlib-only script run on the owner's copy of
`HydroRIVERS_v10_as_shp.zip` (Asia, 90,510,995 bytes, SHA-256
`29780b0a75f90024f22e7e2029e5e3045f7325cda0528db65c5cc4c864b98525`, not in the repository). The
reach IDs are in `rivers_extra.json`. The Ghaggar-Hakra is seasonal today; its course ends
where HydroRIVERS joins it to a larger network near Suratgarh.

The Little Colorado is a third (2026-12-04, one of the owner's leftover water cases): without it
the pass filled a false terminal lake about 200 m deep in its valley near 36.2 N, 111.6 W at 2
ka, since ETOPO 60″ cannot see the gorge it leaves by. It was traced the same way from a seed
reach near Cameron (35.92 N, 111.45 W) to the Colorado, on the owner's copy of
`HydroRIVERS_v10_na_shp.zip` (North America, 66,335,898 bytes, SHA-256
`47c2e30041b1a6e07ba3c1d82f07c70f2bfdd376a263153699902cf96ea006ea`, not in the repository).

The Niagara above the falls is a fourth addition (2026-12-29). Natural Earth's line starts at the
Whirlpool Rapids, below them, so the river left Lake Erie 10 km west of its channel. The line is
OpenStreetMap's, by the Chippawa Channel and the Horseshoe Falls; `rivers_extra.json` cites it.

The Brisbane River is a fifth (2026-12-29): neither Natural Earth nor the hybrid had it, and the pass
routed one of its own up to 3 km off. The line is OpenStreetMap's, from the meeting of its branches
above Lake Wivenhoe to Moreton Bay. Above the Bremer the region still cuts its narrowest loops.

Where the terrain is today's (recent eras; rivers and lakes Task 11b, owner ruling 2026-11-26),
the continental pass burns each course into its routing: the running minimum of the era's node
elevations along it, less 10 m (`TODAY_RIVER_BURN_M`), never below sea level on land. The river
graph's bed there is the running minimum itself. Without it the lattice's routes across flat
plains leave the real courses: the lower Indus ran about 90 km east of Sehwan.

## Past river courses: hand-traced

`data/hydrology/rivers_past.json` holds courses that ran only for a span of the past, for the
Harappan towns of Milestone 5 (owner, 2026-12-04, R33 in `docs/testing/m5/rulings-for-review.md`):
the Ravi's old bed beside Harappa and the Indus beside Mohenjo-daro (detours of today's courses),
and the Hakra through Cholistan and the Chautang (Drishadvati) past Rakhigarhi, both dry today.
Each entry gives its span in calendar years BCE, its cited waypoints and their sources. Its points
are the least-cost path through the waypoints over ETOPO 2022 60″ cells, a step costing its length
× (1 + 2 × the cell's height above the lowest cell within 8 cells). That path runs along the grid
in straight runs and 45° bends, so it is resampled every 100 m, smoothed (a Gaussian of 900 m, its
ends held) and given meanders (550 m across, a fixed sum of sines of 3.6, 6.1 and 11.3 km
wavelength with phases from the river's name, faded out within 2.5 km of each waypoint), then
simplified to 0.0007° and rounded to 0.001°:
`uv run --project tools/bake python tools/bakers/trace_past_rivers.py data/hydrology/rivers_past.json data/raw/etopo/ETOPO_2022_v1_60s_N90W180_surface.nc`.
Sumer's Euphrates (owner, 2026-12-15, R48) runs from today's course above Sippar past Kish,
Nippur, Shuruppak, Uruk and Ur, 3500–1720 BCE. A pass whose age falls in a course's span burns it
as it burns today's courses: a detour in place of the stretch of today's course between its ends,
a whole course after today's. The table breaks a river into pieces at its junctions, and a
detour's ends may lie on two of them (the Euphrates' first and third): the piece it leaves ends
along it, the piece it rejoins starts at its last point, and the pieces between run dry, as do
today's courses it names in `"dries"` (channels cut later, such as the Shatt al Hillah). The Yellow River's
course to the Yellow Sea (owner, 2026-12-15, R49) ran 1495–1855 CE (a CE year is a negative
`"bce"`): from today's river at the 1855 breach at Lankao past Xuzhou, Suqian and Huai'an to the
shore by Binhai. It is a detour to its own `"mouth"`: it rejoins nothing, and today's course below
where it leaves (the lower river to the Bohai) runs dry. Its bed is a levee ridge, so the
least-cost trace would leave it; it is `"straight"`, its waypoints joined in straight lines, one
about every 5 km along the abandoned bed as mapped today ([OpenStreetMap
contributors](https://www.openstreetmap.org/copyright) via [Overture Maps](https://overturemaps.org)
base water, release 2026-11-18.0, ODbL 1.0; a sample of the line, not the map's geometry). Its
span reaches the 1776 stop, whose eras burn the modern hybrid table (`rivers_hybrid.json`), whose
courses lie on other points and mostly carry no name. So a detour's end may lie within 6 km of
today's course rather than on a point of it: each table fits it its own way, the course running to
its point nearest the end (of the detour's name, or else of an unnamed course). The regions draw
a river along the era's courses, past ones included (`hydrology::course_lines::course_lines_at`).
The Brahmaputra's old course (owner, 2026-12-15, R50) ran until 1800 CE east of the Madhupur
Tract (drawn from 1200 CE; its oldest record is 16th-century, owner 2026-12-22), from today's river north of Bahadurabad past Jamalpur, Mymensingh and Toke to the Meghna
at Bhairab Bazar, a detour to its own mouth that leaves the Jamuna dry; the curated table has no
Meghna, so a whole course of it (today's, as mapped) carries the water from Bhairab Bazar to its
estuary at the stops before 1776. The Tista ran south from Jalpaiguri down the Karatoya to the
Atrai about 1770–1787 (the 1776 stop), its lower course to Chilmari dry. Their waypoints sample
the beds as mapped today (OpenStreetMap via Overture, as above), one about every 2 km, joined
straight.
The Nile's Pelusiac branch (owner, 2026-12-15, R51) ran about 3000 BCE–25 CE from today's Damietta
branch past Bubastis and Avaris to the sea at Pelusium, and its Canopic branch about 3000 BCE–900
CE from today's Rosetta branch past Naukratis and Schedia to the sea by Canopus. Each is a whole
course with a `"share"` (0.5): a distributary of its era, whose first point is a point of today's
branch. Where it leaves that branch the water pass forks (`hydrology::today_rivers::era_offtakes`,
added to the surveyed forks in `hydrology::delta`), so today's branches keep the other half; no
source gives the split. Their waypoints are the sites, joined over the low ground.
The Tigris's third-millennium branch along today's Shatt al-Gharraf (owner, 2026-12-15, R52), 3000–2000
BCE, is such a distributary too: from today's Tigris at Kut past Girsu, Lagash and Nina to the
Euphrates through the Hammar marshes, taking half the water at Kut. Its waypoints sample the
Gharraf as mapped today (OpenStreetMap via Overture, as above), one about every 5 km. Where an
offtake lies by a piece's start, the piece above it gives the river's way in: the fork holds the
node above the head to it, so the burnt branch beside it cannot draw the river past the fork.
The Yellow River's northern course (owner, 2026-12-15, R53), 602 BCE–11 CE, is a second `Huang`
detour to its own mouth: from today's river below Guangwu (Xingyang) past Hua, Daming, Guantao,
Gaotang and Dezhou to the Bohai east of Huanghua. No map of its bed is published as coordinates,
so its waypoints are the towns its sources name (Ge Jianxiong after Tan Qixiang; Wikipedia;
Zhang Xinbin 2021), placed from Overture Maps divisions (OpenStreetMap, ODbL), joined straight.
The Indus's Nasarpur course (owner, 2026-12-15, R54), to 1758 CE, is a third `Indus` detour
(drawn from 1200 CE; its oldest record is of about 1519, owner 2026-12-22):
from today's river below Hala past the north side of Nasarpur to the delta's apex by Tando
Muhammad Khan, and back west to today's river at Jherruck (Syvitski et al. 2014 after Holmes
1968; Wilhelmy 1968). Its waypoints are those places, joined over the low ground.
The Mississippi's older delta courses (owner, 2026-12-15, R55) are three `Mississippi` detours,
each to its own mouth, from today's river at the Red's mouth (Old River) or below it, after
Hijma et al. 2017: the Teche course, 3675–1476 BCE, down the western valley past Port Barre and
Breaux Bridge and along Bayou Teche past Franklin to Atchafalaya Bay (Fisk 1952; its waypoints below
Breaux Bridge sample Bayou Teche as mapped today, OpenStreetMap via Overture, about every 5 km);
the St. Bernard course, 1475 BCE–325 CE, from today's river below New Orleans along Bayou La
Loutre past Violet into Lake Borgne (Louisiana Geological Survey, Heinrich 2005); and the
Lafourche course, 326–1000 CE, down Bayou Lafourche past Thibodaux and Golden Meadow to the
Gulf (its waypoints are today's Bayou Lafourche, joined straight).
The Churchill (owner, 2026-12-31) came over Churchill Falls until 1970, from Lobstick Lake through Jacopie
Lake and down Bowdoin Canyon, where today's table has only the branch south of them. It is a detour from its
own `"head"`: it leaves nothing, and today's course above where it rejoins (the mouth of the Unknown River)
runs dry meanwhile. Its line is the river as mapped today (OpenStreetMap via Overture, release
2026-12-16.0), and starts at 5000 BCE, once the last ice had left. Down the canyon it is a reach of
`surveyed_reaches.json` marked `"canyon"`: the walls stand in `fine_relief.bin` already, so the river cuts no
wide valley of its own there.
The ridged steps (`ridged_steps.bin`) are baked from today's courses only.

## Culture regions: Natural Earth

| File | Size (bytes) | SHA-256 |
|---|---|---|
| `data/raw/naturalearth/ne_50m_admin_0_countries.geojson` | 3,083,490 | `3e458fc036ad0a66411f2c1e6cac49c5d7bfb81cb1123bc513b22511a2b7fdeb` |
| `data/raw/naturalearth/ne_50m_admin_1_states_provinces.geojson` | 2,325,694 | `69a0e06e640b2d505858ae1cb63034e4677f3000b35a98e16312932b98c426b9` |

Natural Earth 1:50m cultural vectors, version 5.1.2, URLs
`https://raw.githubusercontent.com/nvkelso/natural-earth-vector/v5.1.2/geojson/ne_50m_admin_0_countries.geojson`
and
`https://raw.githubusercontent.com/nvkelso/natural-earth-vector/v5.1.2/geojson/ne_50m_admin_1_states_provinces.geojson`
(public domain; no permission needed, credit appreciated).

`data/culture/region_outlines.json` is hand-written: for each of the chronology's 26 columns and 8
smaller caption regions (D3) it lists the countries (`ADM0_A3`) or provinces that make it up, an
optional latitude and longitude clip box, and why. These are modern borders standing in for
cultural areas until the owner reviews them.

`cd tools/bake && uv run timefly-bake regions --raw ../../data/raw` (`timefly_bake.regions`)
takes each part's outer rings, clips them to the box, drops islands under 5,000 km² unless one is
its country's or province's biggest, then simplifies (Ramer–Douglas–Peucker, 0.15°, or the
region's `simplify_deg`), splits edges longer than 4° and rounds to 0.01°. It refuses a ring whose
bounding cap reaches 90° and a table over 180,000 bytes. The committed
`data/culture/regions.json` has 51 regions, 383 polygons and 11,151 vertices in 171,641 bytes; a
fresh bake reproduces it byte for byte (`tools/bake/tests/test_regions.py`).

## City sizes from 1950 (Natural Earth)

Natural Earth 1:10m populated places v5.1.2, URL
`https://raw.githubusercontent.com/nvkelso/natural-earth-vector/v5.1.2/geojson/ne_10m_populated_places.geojson`,
19,359,003 bytes, SHA-256 `9b8e3de09048ef00dfc70357dbb9fa324493f214b5e0ae4daf1aa79a8d10116b`, public
domain. The globe names the biggest cities in view first. Before 1950 it takes their sizes from the
[recorded cities](#recorded-cities-reba-reitsma-and-seto-2016) at each city's own figure for the
year, and from then on from `culture/cities/world_cities.json`, made from this file by
[`bake_world_cities.py`](../tools/bakers/bake_world_cities.py).

- The 589 metropolises with a United Nations series keep it. The rest take their municipality's
  figure of about 2005, at most 750,000 (the UN's floor for a series: a bigger figure is a satellite
  of a listed metropolis, or a whole prefecture), and grow as their country's metropolises did.
  These smaller sizes are estimates, good enough to rank names by and nothing else.
- [`world_names.json`](culture/cities/world_names.json) holds names checked by hand: spellings,
  names given up since 1950 (Rangoon, Stanleyville) and the years planned cities began (Brasília).
  It also corrects the people of villages that took a big namesake's: Nakhodka on the Taz (2,676,
  not the Pacific port's 159,551) and the station of Boyarka on the Kheta (10, a guess).
- A city takes the OpenHistoricalMap survey's name for the year wherever the survey has a record of
  it. The survey has none of Delhi, Bangkok, Jakarta, Lahore, Wuhan and several thousand smaller
  places at Present, which show under this table's names. So does a city whose survey name was given
  up by the year on show (Calcutta, 2001). A name with a letter the UI's typeface lacks is written
  without its marks.
- A recorded figure that follows a gap of over 300 years is grown into over the 150 years before it
  for this ranking, so Handan's 615,000 of 1975 do not stand for the town of 1857.

## Recorded cities: Reba, Reitsma and Seto (2016)

| File | Size (bytes) | SHA-256 |
|---|---|---|
| `data/raw/cities/chandlerV2.csv` | 1,416,656 | `5b8df64e46988b216988eef18b46ebc2cba57ecc1adc8a5c2e1e6d5b78068031` |
| `data/raw/cities/modelskiAncientV2.csv` | 16,764 | `71beafaacbdeb8d8fc156951521e9a14e20d6704b0d77be5528511c52fad3e1d` |
| `data/raw/cities/modelskiModernV2.csv` | 15,054 | `927ee6a9122be6aded1a2f71ff5bb6f36312aae6a778574af47f4e8c65265726` |

Reba, M., Reitsma, F. and Seto, K. C. (2016), *Spatializing 6,000 years of global urbanization
from 3700 BC to AD 2000*, Scientific Data 3:160034, doi:10.1038/sdata.2016.34, digitise the
city population tables of Chandler (1987, *Four Thousand Years of Urban Growth*) and Modelski
(2003, *World Cities: −3000 to 2000*) with a point for each city. The V2 files come from figshare,
URLs `https://ndownloader.figshare.com/files/5407640` (Chandler),
`https://ndownloader.figshare.com/files/5356132` (Modelski ancient) and
`https://ndownloader.figshare.com/files/5407637` (Modelski modern); the same data is archived at
NASA SEDAC (doi:10.7927/H4ZG6QBX), openly shared with citation.

`cd tools/bake && uv run timefly-bake cities --raw ../../data/raw/cities --out
../../data/culture/cities/cities.json` (`timefly_bake.cities`) reads the three Latin-1 tables,
joins rows of different tables that name the same city within 15 km (or lie within 1 km), keeps
Chandler's figure where two tables give the same year, and writes one city per line with its
populations as `[year, people]` pairs (astronomical years: 1 BCE is 0; 0 people where the city
stood empty). Before joining, it moves the rows `data/culture/cities/points.json` lists: hand-written
moves of points that lie far from their city (a lost minus sign, as Richmond's and Hamilton's;
a namesake, as Dayton, Kentucky for Dayton, Ohio; Córdoba 21 km out in the Sierra Morena; Kaifeng and Huế outside their own walls), each
matched by name, country and point and refused if it matches nothing; Chandler's Sverdlovs'k joins
its own Yekaterinburg row. The 1900 “Beruit” observation joins the Beirut population series before the two modern footprints are baked. They were found by checking every city of 20,000 or more against
Natural Earth 5.1.2's populated places and countries. On 25 December 2026 every city drawn with a
wall was checked again, against Overture Maps' city points and its landmarks of the old towns. Seventeen
more rows moved: Wuxi, Guiyang (with its double, Guizhou), Changchun, Hohhot, Wanxian, Aksu, Tula,
Karachi, Baku, Sarajevo, Jodhpur, Algiers and Grenoble stood 3 to 13 km from their old towns; Changteh
(Changde), Jingzhou (under Jingmen's name) and Songadh stood in another place altogether. Algiers' 1929
map keeps its ground: its grid is counted from the new point.
The bake replaces London's pre-Roman outlier with the occupations and population estimates in
[early_london.json](culture/cities/early_london.json). Each phase has its own centre and an
exclusive end year. The 1,825 records contain 10,738 population figures. The game draws districts
for recorded cities of at least 5,000 people before 1000 CE and 20,000 from 1000 CE onward.
Documented occupations can also draw at smaller sizes, including declining Roman London, the Qutb Shahi
capital at Golconda and the founding settlement of Byzantion.

[`histories.json`](culture/cities/histories.json) gives the evidence for each dated correction.
Thirty-nine of them serve the 1600 and 1655 stops: towns founded after 1600 start at their founding
(Boston, New Amsterdam, Calcutta, Nagoya), lost ones end (Vijayanagar, Hormuz), and sacked or
flooded ones fall and recover (Magdeburg, Kaifeng, Chengdu).
Nineteen more serve the 1728 stop: towns founded after it start at their founding (Baltimore,
Pittsburgh, Odessa, Urumqi), and the new towns of the day hold their people of the day (Saint
Petersburg, New Orleans, Jaipur, whose building began the year before).
With `grow_from_start` the usual town-size floor is reached at the sourced start of the phase,
and the model grows to its first population observation over that interval. Other records
retain the usual 100-year lead-in. An optional `historical_at` centres pre-1950 districts on
the old town. An occupation with `interpolate_gaps` joins observations across longer intervals
within that phase. A dated `secondary_centre` lets Fès el-Jedid share Fez’s existing population from 1276.
An occupation can specify `people_per_ha` for a surveyed extent, as at low-density Tututepec. The two modern GHSL epochs use their own satellite frames.

Byzantion occupies the First Hill from 657 BCE. The imperial capital dates to 330 CE.
The city and port use Constantinople until the international postal name changes to Istanbul in 1930.

[Ancient town estimates](culture/cities/ancient_towns.json) add 14 Roman British towns and
15 towns in Roman North Africa. Their estimates use Hanson's site areas and the Hanson–Ortman
population model, with 200 CE as a representative Imperial date. For North Africa, the comparison
uses sites with a single estimate of inhabited area and a modeled population of 5,000–19,999.

The same file adds Bibracte, Maidanetske and Pompeii in Europe, Kerma in Sudan, Liangzhu,
Shimao and Taosi in China, Sisupalgarh in India and Koh Ker in Cambodia. It also adds four
Maya settlements (Copán, Pacbitun, Pusilhá and Sayil) and four Andean settlements (Galindo,
Huacas de Moche, Huari and Pampa Grande). Each record links its population to a dated phase.
The sources and notes give the underlying estimates and the dates chosen to represent them.
Two revisions place Djenné's 800 CE population at Djenné-Djeno in Mali and extend Monte
Albán's population series back to its founding.

## Atlas of Urban Expansion, 1929

[The Atlas of Urban Expansion](https://atlasofurbanexpansion.org/historical-data)
(2016, Shlomo Angel and team, NYU, UN-Habitat and Lincoln Institute of Land Policy)
provides historical urban extents and block statistics. The [1929 layer](culture/cities/atlas_1929.json)
uses maps from 1929 for Accra, Algiers, Beijing, London, Mexico City, São Paulo, Tel Aviv
and Tokyo, 1928 for Paris and 1927 for Cairo. The city key `Sao Paolo` follows our
population table. All ten grids use the corresponding historical city centres.

The Atlas table dates the districts by when they were built up. We take the mean block
area and percentage of built-up land on a grid for the first two periods. These measurements
guide the generated street layout. They cannot identify individual roads or date houses.
Accra lacks a first-period measurement, so its older districts retain the regional layout.
Mapped local settlements, water and skyline plans keep priority. Other dates use the
existing historical or satellite-based footprints.

**Rebuild.** Put the MP4s from [Historical data](https://atlasofurbanexpansion.org/historical-data)
and the Areas and Densities GIS ZIPs from [Data](https://atlasofurbanexpansion.org/data)
in the same directory. [The manifest](../tools/bakers/atlas_maps.json) records their file names,
SHA-256 hashes, zero-based frames and map transforms. The base URL is
`https://atlasofurbanexpansion.org/file-manager/userfiles/data_page/` followed by
`Animations/<animation>.mp4` or `Phase%20I%20GIS/<survey>`. Use the original
[Blocks and Roads Table 2](https://atlasofurbanexpansion.org/file-manager/userfiles/data_page/Blocks_and_Roads_Tables/Blocks_and_Roads_Table_2.csv)
without re-saving it.

```sh
uv run --script tools/bakers/bake_atlas_cities.py Blocks_and_Roads_Table_2.csv /path/to/atlas
```

**Position and uncertainty.** The historical masks are estimates extracted from the
coloured extent in the Atlas team's animations. The Atlas interpolates between maps.
The selected frames display the years of the two source maps. The last frame is a
geographic control only. We fitted the final outline to the Atlas team's own
`urban_edge_t3.shp` in its UTM coordinates using an affine transform and OpenCV
correlation alignment. The bake checks the pinned fit again, requiring a correlation
of at least 0.90 after smoothing. This measures alignment of the recent outlines,
not the positional accuracy of an old map. We excluded Tehran for poor alignment,
Jeddah and Nairobi for lack of matching control files, and other cities without a
second map in 1925–1929. No Esri service, basemap or third-party hosting of the Atlas
is a build input or validation reference.

Within 25 km east and west and 25 km north and south of each centre, 50 m samples
vote on occupancy in 100 m cells. Larger cities use the smallest whole multiple of
100 m that keeps the grid within 10,000 occupied cells. Each run records the row,
inclusive start column, exclusive end column and development period (2 for the old
core, 1 for expansion). A district uses the period of the majority of its occupied
cells, with ties going to the core. The game includes only these coarse runs and
summary statistics. The publisher describes the [Atlas as open source](https://www.lincolninst.edu/data/atlas-of-urban-expansion/).
We have not confirmed explicit redistribution terms for derived game data.

## Modern city outlines

[`culture/cities/ghsl_E1975.bin`](https://github.com/adsouza/time-fly-data/blob/main/tables/culture/cities/ghsl_E1975.bin),
[`culture/cities/ghsl_E1990.bin`](https://github.com/adsouza/time-fly-data/blob/main/tables/culture/cities/ghsl_E1990.bin) and
[`culture/cities/ghsl_E2020.bin`](https://github.com/adsouza/time-fly-data/blob/main/tables/culture/cities/ghsl_E2020.bin) hold the built-up outlines of the
recorded cities still recorded from 1800 on, and of the modern metro anchors in
[`culture/cities/modern_anchors.json`](culture/cities/modern_anchors.json), from the European Commission Joint Research
Centre's Global Human Settlement Layer: GHS-BUILT-S R2023A (Pesaresi, M., Politis, P. (2023):
GHS-BUILT-S R2023A, GHS built-up surface grid, derived from Sentinel-2 composite and Landsat,
multitemporal (1975-2030). European Commission, Joint Research Centre,
doi:10.2905/9F06F36F-4B11-47EC-ABB0-4F8B7B1D72EA), reused under the Commission's reuse notice (CC BY 4.0) with this acknowledgement. The bake reads the 3-arcsecond
WGS84 grid of each epoch within 25 km of each city, bins each pixel's built share into 100 m
cells of the city's frame, gives each cell to the nearest city, keeps cells at least 15 %
built (10 % in the 1990 epoch, whose layer rates the same leafy suburb lower: at 15 % Detroit's
and St. Louis's 1990 suburbs went missing, and Atlanta's 1990 outline was a third of its 2020 one; 8 % in the 1975 epoch, lower again, and there
only on ground the 1990 outline builds too, so no town shrinks as the years pass, while a recorded town that layer misses keeps its 1990 outline) in pieces of 25 ha or more that come within 8 km of the point (or reach 300 ha), and
where an epoch takes open ground for built, keeps only the places known to have stood there
([`culture/cities/early_extents.json`](culture/cities/early_extents.json): the 1975 layer builds 5,265 ha of the bare plateau round El Alto,
where the 1976 census found 95,450 people, and leaves La Paz 9,773 ha against a recorded 5,800; 17 neighbourhoods' founding dates cut it to 5,688), and
gathers them into the game's footprint cells (100 m, or a whole multiple for the biggest
cities) with a coreness from their mean share (1975's in steps of 16, which takes 3.5 MB off the
file). Run from the repository root (it reads the blocks it needs of each epoch's 2.3 GB file in the
Centre's [public Amazon bucket](https://registry.opendata.aws/ghs-built-s/), or a copy of the
file in the folder named by a fourth argument):

```sh
uv run --script tools/bakers/bake_ghsl_cities.py data/culture/cities/cities.json 1975 data/culture/cities/ghsl_E1975.bin
uv run --script tools/bakers/bake_ghsl_cities.py data/culture/cities/cities.json 1990 data/culture/cities/ghsl_E1990.bin
uv run --script tools/bakers/bake_ghsl_cities.py data/culture/cities/cities.json 2020 data/culture/cities/ghsl_E2020.bin
```

[`culture/cities/ghsl_people.json`](culture/cities/ghsl_people.json) holds how many people live in
each footprint's built cells, from the same Layer's population grid: GHS-POP R2023A (Schiavina, M.,
Freire, S., Carioli, A., MacManus, K. (2023): GHS-POP R2023A, GHS population grid multitemporal
(1975-2030). European Commission, Joint Research Centre, doi:10.2905/2FF68A52-5B5B-4A22-8F40-C41DA8332CFE),
reused under the Commission's reuse notice (CC BY 4.0) with this acknowledgement. The 1975 and
1990 footprints take their own year's grid and the 2020 footprints, drawn at the Present stop, the 2025 grid;
each 3-arcsecond pixel counts where its centre falls on a built cell. A footprint denser than
its style's density takes this one (Karachi: 213 people a hectare in 1990, 462 in 2025, against
a metro's 100), and only cities up to 105 a hectare (New York, London, Houston) lay garden
suburbs at the Present stop. The bake reads the footprint files, so run it after them (each
epoch's grid is one 9 GB file in the [same bucket](https://registry.opendata.aws/ghs-pop/)):

```sh
uv run --script tools/bakers/bake_ghsl_people.py data/culture/cities data/culture/cities/ghsl_people.json
```

To add a few cities without reading every block again, name them in `GHSL_ONLY` (comma-separated): both
bakes then keep every row of the file that is there and add or redo only those, so fetch the pinned files first.

[Regional city centres](culture/cities/regional_centres.json) also participate in the nearest-city allocation. These identify contemporary towns independently of their ancient settlements and population series, and Kitchener, a city under the anchors' cutoff that surrounds a landmark (the University of Waterloo), and the cities beyond the Arctic circle under it: Norilsk, its northern district Talnakh, and Tromsø. (Murmansk is a [recorded city](culture/cities/historical_towns.json), from its founding in 1916.) The population grid undercounts Norilsk, at 28,008 people in 2025 and Talnakh at 26,900. Their occupied cells come from each satellite epoch. At Siem Reap the 1990 survey splits the town into small built clusters. The bake keeps those clusters within the documented two-kilometre urban core and applies the usual built-share cutoff to every pixel.

The anchors cover the big cities the population tables miss or that outgrew their historic
city's 25 km: every urban centre of 500,000 people or more in 2025 in the Joint Research Centre's
Urban Centre Database (Mari Rivero, I., Melchiorri, M., Florio, P., Schiavina, M., Goch, K.,
Politis, P., Uhl, J. H., Pesaresi, M., Maffenini, L., Sulis, P., Crippa, M., Guizzardi, D.,
Pisoni, E., Belis, C., Jacome Felix Oom, D., Branco, A., Mwaniki, D., Kochulem, E., Githira, D.,
Carioli, A., Ehrlich, D., Tommasi, P., Kemper, T., Dijkstra, L. (2024): GHS-UCDB R2024A - GHS
Urban Centre Database 2025. European Commission, Joint Research Centre,
doi:10.2905/1a338be6-7eaf-480c-9664-3a8ade88cbcd; reused under the Commission's reuse notice, CC
BY 4.0, with this acknowledgement) is sampled every 2 km and each sample brought within 20 km of
a recorded city or an anchor: San Jose and Silicon Valley, Las Vegas, Dubai, and the far
suburbs of Tokyo, Los Angeles and Shanghai. An anchor takes only ground outside every recorded
city's 25 km box, so the recorded cities keep exactly the outlines they had without anchors; an
anchor named like a recorded city is "<name> metro". They are made from the database's general
characteristics theme (`GHS_UCDB_THEME_GENERAL_CHARACTERISTICS_GLOBE_R2024A.gpkg`, V1-2) before
the bake:

```sh
uv run --script tools/bakers/bake_modern_anchors.py GHS_UCDB_THEME_GENERAL_CHARACTERISTICS_GLOBE_R2024A.gpkg data/culture/cities/cities.json data/culture/cities/modern_anchors.json
```

The game lays the 1975 outline from 1960 (where the population tables' footprints stop) to
1983, the 1990 outline to 2005 and the 2020 outline after (`settlement::ghsl`).

### Northeastern US rowhouses

The high-stoop model follows the NYC Landmarks Preservation Commission's
[Rowhouse Manual](https://www.nyc.gov/site/lpc/applications/rowhouse-manual.page)
and [Park Slope designation report](https://s-media.nyc.gov/agencies/lpc/lp/2443.pdf#page=204).
The game estimates the share of rowhouse streets by neighbourhood and era in
[`brownstone_share`](../crates/timefly_core/src/settlement/architecture.rs).
Densities, dates and radii are artistic approximations. In western Queens,
[Hunters Point](https://www.nyc.gov/html/records/pdf/govpub/2460enginecompany258desigreport.pdf#page=2)
gets a larger share than the surrounding mixed brick and stone districts.
Other references include [Jersey City](https://www.destinationjerseycity.com/plan-your-stay/itineraries/historical-walking-tour/),
[Boston's South End](https://content.boston.gov/neighborhood/south-end),
[Albany's Center Square](https://albanyny.gov/833/Center-Square-Hudson-Park-Historic-Distr)
and [Spruce Street in Philadelphia](https://sah-archipedia.org/buildings/PA-02-PH90).

Generated blocks use narrow adjoining lots. On mapped streets the game can
also infer this style for individual low-rise houses from their proportions
and orientation. The source surveys do not identify sandstone at each address.

Baltimore's rows are red brick with a few steps of white marble at the pavement, two or three
storeys high and narrower than New York's. The steps follow Baltimore Heritage's
[Anatomy of a Rowhouse](https://baltimoreheritage.org/resources/anatomy-of-a-rowhouse/), which dates
them from the 1850s to the 1930s; the oldest neighbourhoods get them from 1840, the first era the
table knows. Baltimore magazine's history of the city's rowhomes gives the order in which the
neighbourhoods were built. Densities and radii are again approximations. On these streets the
sidewalk runs on to the houses' walls, as it does there, unless the houses stand back behind yards.

### Toronto's houses and slab apartments

Old Toronto's streets are of [bay-and-gable](https://en.wikipedia.org/wiki/Bay-and-gable) houses: brick,
narrow and deep, with a bay of two storeys under a steep gable beside the door, built singly or in
pairs from the 1870s. The same `brownstone_share` holds the thirteen neighbourhoods that have them.
Their radii, dates and shares are estimates, as is the height of most of the houses, which the survey
lacks.

The long apartment blocks of the 1960s and 1970s, among some
[thousand towers](https://towerrenewal.com/torontos-towers-make-city-a-unique/) of that boom, are told from other tall buildings by their
proportions and by where they stand
([`slab_flats`](../crates/timefly_core/src/settlement/city/slab_flats.rs)), since the survey names no
wall material. They are drawn in brick or concrete with rows of balconies. Downtown, and in the
newer centres of North York, Scarborough, Mississauga and Humber Bay, tall buildings stay glass. A
condominium of the same shape elsewhere is drawn as a slab too.

## Nanjing in 1950

[traced_extents.json](culture/cities/traced_extents.json) holds the ground Nanjing covered about
1950, traced by hand as `[latitude, longitude]` rings from the US Army Map Service's plan
["Nan-ching (Nanking) China and Vicinity"](https://maps.lib.utexas.edu/maps/ams/china/txu-oclc-10552568-ni50-16-back.jpg)
(1:50,000, 1955, on the back of sheet NI 50-16), whose shading marks the built-up area. The plan
was fitted to the course of the surviving city wall, to within about 80 m. Only the river port of
Xiaguan, which the plan leaves unshaded, comes from the
[1:25,000 map of 1945](https://maps.lib.utexas.edu/maps/ams/china_city_plans/txu-oclc-6566120.jpg).
The plan is a work of the US government, in the public domain. The 1945 map is a US Army revision
of one the British War Office compiled in 1927; the library describes most of its scans as public
domain. The scans are courtesy of the University of Texas Libraries, The University of Texas at
Austin. The game spreads the city's recorded population over these rings (about 1,600 hectares)
from 1946 to 1960.

## Toronto from 1900 to 1950

The same file holds two outlines of Toronto, traced by hand from Canada's 1:63,360 topographic map,
Toronto sheet (30 M/11), which draws every house. The first serves the 1900 stop: the closely built
blocks of the [1909 edition](https://maps.library.utoronto.ca/dvhmp/Scans/NTS_historical/G_3400s_63-126_1904-_sheet34_1909_copy2_R%28300ppi%29.JPG),
surveyed in 1907, about 3,000 hectares. The second serves 1929: the streets lined with houses on the
[1931 printing](https://maps.library.utoronto.ca/dvhmp/Scans/NTS_historical/G_3400s_63-126_1904-_sheet34_1931_R_lines_UTM.JPG),
surveyed in 1923, about 9,700 hectares. It serves 1950 too, without the suburbs built after the war.
Each was fitted to the sheet's own lines of latitude and longitude. The sheet ends at 79.5° west, so
Weston and New Toronto are left out. The maps are in the
[public domain](https://ocul.on.ca/topomaps/faq); the scans are courtesy of the University of
Toronto's Map and Data Library. Before 1900 the city grows from King and Yonge streets
([`histories.json`](culture/cities/histories.json)): the tables' own point stands in Davisville,
5.5 km north of the harbour.

## City walls

The [city wall database](culture/cities/walls.tfl) is distributed under
[ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/), separately from the game. It holds the
courses of 30 city walls that still stand largely whole (Xi'an, Nanjing, Rome's Aurelian
Wall, the Theodosian Walls, Fez, York, Valletta, Carcassonne and others), traced by
[OpenStreetMap contributors](https://www.openstreetmap.org/copyright) and read from the
[Overture Maps](https://overturemaps.org) base theme (release 2026-11-18.0, `type=infrastructure`,
`class=city_wall`) inside the boxes of [`culture/cities/walls.json`](culture/cities/walls.json).
That table is hand-written: each wall's box, the year it was built (its standing circuit, not
the first wall on the site), its build (masonry, earth or the 12 m Chinese rampart) and a
source. The bake rasterises each box's wall ways and areas on a 3 m grid, thins them to centre
lines, drops spurs under 45 m (again as cutting one leaves another), pulls links under 20 m
between two junctions (the knots where bastions meet) to a point, cuts out an entry's `exclude`
boxes, drops pieces under 50 m, and simplifies to 3 m, writing TFL1
line sections of the city era. In the game a traced wall opens where a region's river crosses it,
as the walls made by rule do. An entry's `joins` names the city's own wall where it walls in a further
quarter beside it (Beijing's outer city), so that the city fills both. Run from the repository root:

```sh
uv run --script tools/bakers/bake_city_walls.py data/culture/cities/walls.json data/culture/cities/walls.tfl
```

Seven walls that were pulled down left a ring road on their line, and are traced from those
roads instead (the entry's `roads`, segments of the Overture transportation theme by name,
widened to its `width_m` so a dual carriageway's two ways merge before thinning): Vienna's
(the Ringstraße and Franz-Josefs-Kai, standing until 1858), Cologne's (the Ringe, until 1881),
Milan's Spanish walls (the Bastioni, until 1890), Moscow's Earth Town rampart (the Garden Ring,
until 1820) and White City wall (the Boulevard Ring, until 1775), and Beijing's inner and outer
city walls (the Second Ring Road and the Qianmen, Chongwenmen and Xuanwumen streets, until 1965
and 1957). The core matches each section to its wall by box and year built, so the White City's
sections inside the Earth Town's box keep their own dates.

London's early landward wall uses seven schematic sections between its six gate sites, with
the Thames on its open side. It appears around 200 CE, outlasts the Roman occupation and
encloses the later Saxon town. From the western realignment for Blackfriars in 1275, the
generated medieval wall takes over. [Historic England](https://historicengland.org.uk/listing/the-list/list-entry/1018884), [London Museum](https://www.londonmuseum.org.uk/collections/london-stories/7-main-gates-london-wall/).

The surviving circuit at Diyarbakır contributes seven traced sections from the late fourth-century extension onward. [UNESCO](https://whc.unesco.org/en/list/1488/)

Nanjing's Southern Tang wall (Jinling, 932 to 1366) is drawn by hand round its five recorded gates: its
west and south sides on the Ming wall's line, which was raised on them, its east and north sides just
inside the moat that still runs there, and its north-west corner by eye. [Yangtse Evening Post](https://www.yzwb.net/news/jiangsu/nanjing/202511/t20251117_290059.html)

Seoul's wall comes from [OpenHistoricalMap](https://www.openhistoricalmap.org) (CC0), which maps the
whole 18.8 km circuit. The 4.5 km on the low ground that were pulled down between 1908 and 1938 are an entry
of their own (`seoul-lost`): rebuilt in stone in 1422, gone from 1913.

The 88,760-byte output (1,257 sections) has SHA-256
`89bb7edbd6d1048542c6d0a7b336b9785b559ad171ce7559ca2927037823d81a`.

## Human arrival

`data/culture/human_arrival_outlines.json` is hand-written (M5 D6): 13 landmasses (Africa;
Eurasia with Sunda and Wallacea; Japan; Sahul; the Americas; Greenland; Iceland; Madagascar with
the Comoros; Remote Oceania; East Polynesia; Hawaii; Rapa Nui; New Zealand), each a few coarse
rings in latitude and longitude with an earliest-occupation age in game years, the evidence and a
source. A place in no landmass (open ocean, Antarctica, small remote islands) is unknown. The
ages and outlines are stand-ins for the owner to review at the M5 playtest.

`cd tools/bake && uv run timefly-bake arrival` (`timefly_bake.landuse`) splits edges longer than
2° along latitude and longitude (unwrapping across the antimeridian), rounds to 0.01° and writes
`data/culture/human_arrival.json`, which the core compiles in. It refuses a ring with fewer than
three vertices or a bounding cap of 90° or more, a landmass without an age or a source, a repeated
id, and any two landmasses overlapping on a 0.5° grid of points; a fresh bake reproduces the
committed file byte for byte (`tools/bake/tests/test_landuse.py`).

## Documented land use

Dated OpenHistoricalMap polygons supply local forest, fields, open ground, managed grounds and urban cover within the flight region. HYDE and KK09 supply the underlying regional shares. The import guide gives the source pin, overlap rules and worldwide audit. [Land-use polygons](landuse/ohm/README.md)

## Land use: HYDE 3.3

HYDE 3.3 (History Database of the Global Environment; Klein Goldewijk et al., Utrecht University;
CC BY 4.0) gives population, cropland, grazing land and built-up area on a 5′ grid for time steps
from 10,000 BCE to 2023 CE. The record used is doi:10.24416/UU01-94FNH0 (published 2024-03-15),
whose `hyde33_c7_base_mrt2023/zip/` folder holds a `<year>_lu.zip` and a `<year>_pop.zip` per
step, and `general_files.zip` the per-cell land area (`maxln_cr.asc`, km²). There is no 3.3 paper
yet, so the citation is HYDE 3.2's: Klein Goldewijk, K., Beusen, A., Doelman, J. & Stehfest, E.
(2017), Anthropogenic land use estimates for the Holocene – HYDE 3.2, *Earth System Science Data*
9, 927–953, doi:10.5194/essd-9-927-2017.

**Not in `sources.json`, and baked once (ruling R21).** The archive's host answers automated
clients with a bot check, so neither CI nor the build machine can download it. The owner fetched
the zips in a browser, `timefly-bake landuse --hyde DIR --out crates/timefly/assets/landuse
--skip-missing` ran on the owner's machine reading the grids straight out of the zips, and the
output (a few MB) is committed in `crates/timefly/assets/landuse/`; the HYDE files themselves are
never in the repository. `packaging/stage_landuse.py` copies the committed steps into Pages and
the Linux packages and fails a build without all of them.

**Steps.** 34: 10,000 BCE to 0 by 1,000 years, 100 to 1800 CE by 100, then 1850, 1900, 1950, 1990
and 2023 CE. The core interpolates between the two steps round a stop: 1776 between 1700 and 1800, 1929
between 1900 and 1950, and 1991 between 1990 and 2023, so almost wholly from 1990.

**Grids.** Each step is one `.tfgrid`: lat-lon, 0.25° (1440 × 720), four `u8` channels: population
density as `round(log10(1 + inhabitants/km²) × 40)`, then the cropland, grazing (pasture and
rangeland) and built-up shares of the cell's land as `round(share × 254)`; 255 means unknown
(HYDE's missing value, or no land). Each 0.25° cell sums the 3 × 3 HYDE cells in it, density
weighted by land area. HYDE's files read: `popd_<year>.asc`, `cropland<year>.asc`,
`grazing<year>.asc`, `uopp_<year>.asc` and `maxln_cr.asc`.

### Recorded clearings

HYDE's baked steps are 15′ cells, and islands smaller than a cell or two (Rapa Nui, Tahiti) have
no value at any step, so they stayed natural: the climate's forest covered Rapa Nui at 1991 and
the present, though it has been grassland since the seventeenth century. Each entry of
[`landuse/recorded_clearings.json`](landuse/recorded_clearings.json) gives a box, the years its
clearing ran between (linear from none to all) and the pasture and cropland shares it reaches;
inside the box the land use is raised to at least those shares
(`crates/timefly_core/src/landuse/recorded.rs`). Population stays as HYDE has it.

### Clearing floor (KK09)

HYDE undercounts open land before industry: it spreads its people over land at about
mid-20th-century land use per head, so at 1300 CE it leaves Cambridgeshire about 70% wooded and
at 79 CE the plain round Pompeii mostly wild. Pollen-based land cover (REVEALS) has both largely
open, and finds HYDE's pre-industrial open land about a quarter short across northern and
central Europe while the KK models track it (Kaplan et al. 2017, *Land* 6, 91,
doi:10.3390/land6040091). So every step from 1000 BCE to 1850 CE has its clearing (cropland +
grazing + built-up) raised to KK09's land-use fraction where KK09 is higher.

KK09 (Kaplan, J.O. & Krumhardt, K.M., 2018, PANGAEA, doi:10.1594/PANGAEA.893758, CC BY 3.0) is
the European run of the population-to-clearing model of Kaplan, Krumhardt & Zimmermann (2009),
*Quaternary Science Reviews* 28, 3016–3034, doi:10.1016/j.quascirev.2009.09.028: one 1.1 GB
NetCDF file, `land_use_low`, `land_use_high` and `land_use_tech` (lower and upper population
bounds, and the technology scenario), 5′ cells from 25° W to 88° E and 14° N to 77° N, every
decade from 2950 BP (1000 BCE) to 1850 CE, in "years before AD 1950". The scenario used is in
the manifest's `clearing_floor`. Each 0.25° cell takes the mean of its known 5′ cells; the new
clearing goes to cropland and grazing in HYDE's proportion over the 1.25° square round the cell
(evenly where HYDE farms nothing there; HYDE's own split can be odd cell by cell, 39 parts
grazing to 1 of crops by Pompeii), and HYDE's density and built-up shares stay. Places outside KK09's grid or
without a value there, and steps outside its years, stay as HYDE has them.

`tools/bake/scripts/extract_kk09.py` read the years needed straight from
`https://hs.pangaea.de/model/ALCC/KK09.nc` with HTTP range requests on the owner's machine (the
cloud's network policy refuses the host; nothing but a 12.7 MB `.npz` is written), then
`timefly-bake landuse-kk09 --kk09 kk09_years.npz --scenario <name>` rewrote the floored steps
and the manifest. Like HYDE, neither file is in the repository; applying the floor twice changes
nothing.

### Bridge steps (1700, 1800 and 1850 CE)

The 1800 and 1850 CE steps were added for the 1857 stop (owner, 2026-12-13), baked in the cloud from
HYDE 3.3's `1800AD` and `1850AD` zips and `general_files.zip`. KK09 stops at 1850 and HYDE's 1900 is
not floored, so the two steps sit between a floored step and an unfloored one. Unfloored, the mean
cropland over Europe (35° to 60° N, 10° W to 40° E) would fall from 80 (bytes of 254) at 1600 to 53
at 1800; floored, it rises to 106 at 1850, a quarter above HYDE's 85 at 1900. After flooring, the
same command holds each cell's cropland and grazing between that cell's 1600 and 1900 values
(`bridge_steps`, the manifest's `bridge` note), which brings Europe to 90 at 1800 and 95 at 1850.
Density and built-up stay as HYDE has them, and outside Europe the hold changes little: Ohio's
cropland reads 7, 115 and 162 at 1800, 1850 and 1900.

### Medieval steps (1200, 1300 and 1400 CE)

The 1200, 1300 and 1400 CE steps were added for the medieval stops (owner, 2026-12-21), baked on the
owner's Mac from HYDE 3.3's `1200AD`, `1300AD` and `1400AD` zips and `general_files.zip`, then
floored with KK09 like their neighbours. Before them the 1200, 1350 and 1450 stops read blends of
1100 and 1500, so the Black Death's 1350 and the recovery after read the same farmland as the
High Middle Ages.

### The 1700 CE step

The 1700 CE step was added for the 1655 stop (owner, 2026-12-22), baked on the owner's Mac from HYDE
3.3's `1700AD` zips and `general_files.zip`. Before it 1655 read a blend of 1600 and 1800, and 1776
leaned on the same pair. It is floored with KK09 and then held between 1600 and 1900 like the 1800
and 1850 steps.

### The 1990 CE step

The 1990 CE step was added for the 1991 stop (owner, 2026-12-23), baked from HYDE 3.3's `1990AD` zips
and `general_files.zip`. Before it 1991 read a blend of 1950 and 2023, a straight line across
seven decades. KK09 ends in 1850, so the step stays as HYDE has it.

## Ridged steps into today's courses

| File | Size (bytes) | Steps |
|---|---|---|
| `data/hydrology/ridged_steps.bin` | 198,436 | 24,801 |
| `data/hydrology/course_floors.bin` | 117,098 | 37,525 floors |

The steps a tributary may not take into a burnt course (rivers and lakes Task 11g, owner ruling
2026-11-26): every lattice step from a node off the shipped courses into a course node, at the
recent lattice (n = 900), whose terrain climbs more than `JOIN_RIDGE_M` = 100 m above the higher
of the two nodes' unburnt elevations. The terrain along a step is the region tiles' 60″ lattice
(ETOPO 2022 60″, see [Region tiles](#region-tiles-etopo-2022-and-köppen-geiger)) sampled every
250 m between the node centres; a node's unburnt elevation is the 5′ overview at its centre (what
the pass samples at the present day). The course nodes are those of `rivers_hybrid.json` at the
lattice. Without it the burnt trench pulls neighbouring nodes into it across ridges the 10 km
nodes do not see: Hells Canyon's Salmon drained west into the Snake over a 726 m crest, and the
regions carved a gash 1,167 m deep through it.

`timefly --bake-ridged-steps` (native, hidden; run from the source tree with the bake's assets,
e.g. `BEVY_ASSET_ROOT=<a folder holding assets/data> target/release/timefly --bake-ridged-steps`)
writes it (`crates/timefly/src/ridged_bake.rs`): it reads the 627 tiles the steps cross, takes
about 2 s, and gives the same bytes on every run. The file is stamped with the course table's
FNV-1a hash, the lattice size and the threshold; `the_shipped_ridged_steps_match_the_course_table`
fails when the table changes, so a course change forces a re-bake. Format and rule:
`timefly_core::hydrology::ridged`. The pass forbids a step only where that era burnt its course
node, in routing and in the lakes' basin rewrites.

The same bake writes the **course floors** (2026-12-04, owner choice "seat mapped rivers on the
valley floor"): for each course node, the lowest 60″ ground along its stretch of course, the
polyline sampled every 250 m with points 500 m to either side, kept where it lies at least 2 m
under the node's unburnt elevation (a node on land never below 0 m). The pass reads a course
node at the lower of its overview elevation and its floor, so a valley narrower than the 10 km
lattice no longer holds the reach above it up like a dam: the Ohio below Portsmouth stood at
196 m over 165 m ground (30% of the region's river points above both banks at 2 ka; now 0%).
Stamped with the course table's hash and the lattice size like the steps
(`the_shipped_floors_match_the_course_table`); format and rule:
`timefly_core::hydrology::course_floor`.

ETOPO 2022 60″ averages a valley narrower than its cells with the bluffs beside it: the Ohio's
floor reads about 200 m near Maysville, against a real pool near 150 m. A river seated on the
lowest ground therefore sits 30 to 40 m below the drawn valley, and the regions carve its channel
and walls into it.

## Performance and memory (Task 10)

Full results, method and the Chrome WebGPU steps: [`docs/testing/globe-m1/performance.md`](../docs/testing/globe-m1/performance.md).
In-game credits (`Esc`) list every citation above (`crates/timefly/assets/credits.txt`).

Native Metal, Apple M4, macOS 27.2.1, release build `c249528`, 2560x1440, this bake (137
frames, 136 images, cube size 128, 17,177,338 bytes):

- **Scrub frame times** (20 s each way, warm): median 16.6 ms, p95 18.3 ms (older) / 19.1 ms
  (younger), worst 27.2 ms, no frame over 33.3 ms, bridge included. Presentation is paced at the
  display's 60 Hz, so p95 is pacing jitter (these runs predate the R14 rule below and were judged
  by p95 alone). Informational; the 60 fps target is checked on Linux (Task 11).
- **Cold load to first interactive frame:** 3.95 s and 4.30 s for the first launch right after
  a build, 0.53 s for another first launch, 0.39-0.40 s on relaunch.
- **GPU texels:** 61.1 MiB of decoded frame textures (as estimated, ~61 MiB), plus the bridge:
  28.1 MiB persistent targets and 281.2 MiB of MSAA/depth/main textures for its two cameras at
  2560x1440 (both resident from warm-up on).
- **Process footprint** (Apple silicon, includes GPU): ~1.0-1.07 GiB at 2560x1440, 658 MiB at
  1280x720; about 130 B per window pixel, of which the bridge is ~88 B/px.
- **System spans:** no measurable p95 change; ~3-4% more user CPU. Kept as a default feature.
- **Data size:** 17.2 MB on disk, already zstd-19 (~17.0 MB with HTTP compression), inside the
  ~20 MB target; preloading every frame is affordable on desktop. Browser transfer and memory
  numbers are pending the Chrome run.
- **Web app size** (`web-release` profile, no debuginfo, stripped): 65.8 MB raw, 7.7 MB
  brotli -q 11 (was 100.6 MB / 14.6 MB with the `release` profile).
- **Bench rule:** frames here are display-paced, so the bench judges missed frames (> 1.5x the
  interval, at most 1%) and median (at most 5% over the interval), ruling R14: the re-run passes
  with 0.08-0.17% missed frames. The bench block names the bake as
  `manifest v2, sha256 013f81f437f19736`.

Linux (Vulkan, `.deb` and Flatpak from CI): pending the owner's run of
[`docs/testing/linux-vulkan.md`](../docs/testing/linux-vulkan.md); results are recorded here
when they arrive.

Reference files:

- `data/culture/civilizations.csv`: source chronology of global human civilizations, copied unchanged.

## Aerial tramways and gondolas

The [aerialways database](aerialways/README.md) supplies dated passenger ropeways, stations
and pylons. It is embedded in desktop and web builds and needs no additional download.

## Outdoor escalators

The [escalators database](escalators/README.md) supplies the world's outdoor, hillside
escalators and which way each runs. It is embedded in desktop and web builds.

## Streetcars and trams

The [streetcar database](streetcars/README.md) supplies modern and dated surface tram
tracks, travel direction and regional rolling stock. Desktop and web builds embed it.

## Buses

The [bus street database](buses/README.md) supplies the streets London's double-deckers drive
on, their stops and their traffic lights, and those of Karachi's minibuses and New York's
cabs and ambulances. Desktop and web builds embed it.

## Harbor ferries

[`culture/ferries.json`](culture/ferries.json) holds New York's small passenger ferries at Present:
NYC Ferry's five routes to its 25 stops, as they have run since December 2025, and NY Waterway's nine
routes across the Hudson. `python3 tools/bakers/bake_ferries.py CACHE` fetches the route
relations from Overpass and writes the file.

- **Courses** follow OpenStreetMap's ferry ways, simplified to 3 m, and stop 110 m short of each
  landing. The game steers a boat the rest of the way (`timefly_core::maritime::ferries`).
- **Landings** (the barge, its roof, gangways, piles, and where boats put their bows) were read by
  eye off NAIP photographs of 2023 and 2024, over OpenStreetMap's piers. They are the table at the
  top of the script. Where a photograph and the map differ by a few metres, the map's place is
  used, since the game draws that pier.
- **Times.** Boats an hour are rounded from the operators' timetables to between 2 and 4 all day. `start_s` and
  `layover_s` keep every boat clear of every other. After a change to a route, a berth or the way
  ferries sail, run `cargo test -p timefly_core --lib rewrite_the_ferry_times -- --ignored`.
- **Left out:** seasonal boats, NY Waterway's boats from Belford and the ones OpenStreetMap doesn't
  map, and earlier years' small ferries.

### Double-ended ferries

[`culture/double_enders.json`](culture/double_enders.json) holds the Staten Island Ferry through its
years and the steam ferries of older dates: 2 lines in 1820, 17 in 1857, 29 in 1900, 8 in 1950, and
the Staten Island Ferry alone since. `python3 tools/bakers/bake_double_enders.py WATER` writes it.

- **Lines** are the table `DATES` at the top of the script, and the feet of the streets they landed at
  the table `FEET`. They are read off Colton's map of 1855 and a map of the 1890s that shows every
  ferry, and checked against lists of the lines' years (`SOURCES`).
- **Slips** are fitted to the shore the game draws at each date, near the foot of each street: the made
  land and the piers of the time are not all mapped, so they stand up to 220 m from where they were.
  `TIMEFLY_WATER=WATER cargo test -p timefly_worldgen --test real_bake_region write_new_yorks_water -- --ignored`
  writes that shore to the folder WATER. After a change to the harbor's shores, run it, the bake and
  then `rewrite_the_ferry_times`.
- **Boats** are one for each date and company in `culture/maritime.json`. Lines that ran for a short
  time, the night boats, the railroads' own colors and the smaller boats of the Staten Island Ferry are left out.
- **Boats an hour** are guesses from the size of each line, 2 to 8.

### World ferries

[`ports/ferry_harbours.json`](ports/ferry_harbours.json) is a hand table of the ferries of 41 more
harbors and straits, from Baltimore and San Francisco Bay to Helsinki and Tallinn, Buenos Aires,
Toronto, Istanbul, Bangkok and Brisbane: the feet that lines land at, how often boats sail, and the stops
of the game that each line runs at. `python3 tools/bakers/bake_world_ferries.py WATER` fits it to the
drawn shore and writes [`culture/world_ferries.json`](culture/world_ferries.json); with names of
harbors it does only those.

- **Landings** lie as near as there is room to where the table puts them, at most 420 m off, or 1 km
  at San Francisco, whose waterfront is full of piers. Small boats lie at a floating stage with a
  gangway, double-enders in slips, and ships of over 90 m at a bridge.
- **Courses** go the shortest way that keeps off the shore, and come back by the same way: boats
  keep to the right of it. The bake sails each as the game does, and goes farther off wherever a boat
  would touch the ground.
- **Water.** `TIMEFLY_WATER=WATER cargo test -p timefly_worldgen --test real_bake_region
  write_the_ferry_harbours_water -- --ignored` writes the shore that the game draws. After a change to
  the table or to a harbor's shores, run it (`TIMEFLY_HARBOURS` names the harbors to do), the bake
  and then `rewrite_the_ferry_times`. `the_worlds_ferries_sail_on_drawn_water` checks five harbors, or all with
  `TIMEFLY_HARBOURS=all`.
- **Boats** are types of `culture/maritime.json`, a few of them shared by many operators in one
  livery. Car ferries sail with closed or empty decks.
- **How often** boats sail is rounded from today's timetables, and a guess for earlier dates.
- **Left out:** lines longer than a region holds (Buenos Aires to Montevideo), harbors whose water
  the game doesn't draw where it is (Barreiro across from Lisbon), New Orleans, islands it doesn't draw (Georges Island in Boston, Cheung Chau) and passengers.

### River cruises

[`culture/river_cruises.json`](culture/river_cruises.json) holds boats that go out and back to one quay,
in the form of the ferry tables. Its one line is the Steamboat Natchez (1975 to Present) at New Orleans.
She lies along the Toulouse Street wharf with her bow down the river, goes down to the refinery at
Chalmette, turns, passes the wharf on her way up nearly to the Crescent City Connection, turns again and
comes in from mid-river: 23 km, every hour and a half. The course is laid by hand along the middle of the mapped
river in [`hydrology/surveyed_reaches.json`](hydrology/surveyed_reaches.json) and keeps to the right.
After a change to it or to the river, run `the_natchez_sails_on_drawn_water`.

## Railway tracks

The separate [railway database](../crates/timefly/assets/railways) is distributed under
[ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/). The region view loads
only nearby tiles. The original RailGlobe and OHM snapshots were fetched December 5, 2026 (New York).

- Present day uses [RailGlobe](https://cartobaldrica.github.io/RailGlobe/) from
  [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) via Protomaps.
  Include ordinary rail, narrow gauge and disused tracks. Geometry is generalized
  for zoom 10. Individual sidings, parallel tracks, tunnels and precise alignments
  are not reliably represented. No construction dates are inferred, except
  [from bridges](#railway-lines-from-bridges).
- The present-day [urban survey](railways/survey.zlib) is also ODbL 1.0, from
  [OpenStreetMap contributors](https://www.openstreetmap.org/copyright).
  Detailed ways replace the generalized tracks in [eight city windows](railways/boxes.json).
  Chicago, New York, Berlin, Hamburg, New Delhi, Tokyo and Vancouver use
  [BBBike](https://download.bbbike.org/osm/bbbike/) extracts from 2026-12-12.
  Kuala Lumpur uses the [Geofabrik Malaysia, Singapore and Brunei extract](https://download.geofabrik.de/asia/malaysia-singapore-brunei/malaysia-singapore-brunei-261209.osm.pbf).
  These detailed sources exclude mapped tunnels, underground tracks, yards,
  sidings and spurs. Elsewhere [464 Geofabrik extracts](railways/regions.json)
  supply surface and elevated subway and light rail, elevated monorails and
  trams, and bridge geometry for conventional urban rail. The regional
  shapefiles have bridge and tunnel flags but lack some of the original tags.
  These sources do not supply a historical opening date for each span.
- The [tunnel mouths](railways/mouths.bin) of today's detailed tracks are ODbL 1.0, from
  [OpenStreetMap contributors](https://www.openstreetmap.org/copyright) via the transportation
  theme of [Overture Maps](https://overturemaps.org), release 2026-12-16.0. Those of the past
  come from the tunnels in the OpenHistoricalMap snapshot.
- Earlier years use [OpenHistoricalMap contributors](https://www.openhistoricalmap.org/copyright),
  snapshot 2026-12-06T03:13:05Z. Include surface rail, light rail, narrow gauge,
  preserved and disused ways with exact year, month or day dates, under the default
  CC0 terms or explicitly marked CC0, public domain or ODbL. Use the start year
  inclusively and end year exclusively. Missing ends stay open until the modern
  layer takes over. Skip uncertain dates, other licences and underground, removed
  or construction states. Historical completeness varies across regions and years.
  [OpenHistoricalMap test feature exclusions](#openhistoricalmap-test-features)

[Time Fly Data](https://github.com/adsouza/time-fly-data/tree/main/railways) keeps the finished tiles.
From the repository root, fetch and check the pinned ones with

```sh
python3 packaging/fetch_railways.py crates/timefly/assets/railways
```

Only a change to the sources or the rules needs the bake itself, with uv and curl installed.

```sh
uv run --script tools/bakers/bake_railways.py
```

The game embeds the 2,592-byte occupancy index and the derived
[traffic classes](railways/traffic.bin) under the same ODbL terms. It streams
individual `.rail` files from the asset directory. Traffic records follow
occupied tile IDs in ascending order. Each has the 32-byte SHA-256 of the
uncompressed tile, a little-endian u32 frame size and one Zstandard frame.
Its payload has one byte per edge in tile order. Values 0 through 5 mean
ineligible, ordinary heavy rail, high speed, freight, electric and Shinkansen.
Values 6 through 9 mean metro, light rail (including elevated trams),
straddling monorail and suspended monorail. Only the present-day survey
supplies these four classes. Bits 4 and 5 are set on top of the class of a
dated edge that ran above its street: 16 where it stood on iron columns, 32
where it stood on masonry arches. The ways they mark are listed by support,
city and line in [`elevated.json`](railways/elevated.json): the early elevated
railways of Manhattan, Brooklyn and Chicago on columns, and the Berlin
Stadtbahn on arches. Each is tagged as a bridge or above the ground
(`layer=1`) in the pinned snapshot. A dated edge holds two years and no
height, so the bits leave every tile unchanged.

Bits 6 and 7 are set where a track runs into a tunnel: 64 at the edge's first end
and 128 at its last. The tiles hold the detailed tracks and those of the past only
where they run in the open, so without the mark they would just stop there. The
game leads a marked track on the ground down a walled ramp (an estimate: 6.4 m deep, 5.5%
where there is room) and through a portal, and trains run on inside. A mark needs
a track that ends within 12 m of a tunnel's end and points into it. A tunnel of the
past must stand for most of the track's years. The mouths are a zlib stream of
9,576 little-endian `<iiB` records with longitude and latitude in 0.00001 degrees and the
way in, in 1/256 turns anticlockwise from east.
[Their bake](../tools/bakers/bake_rail_mouths.py) reads about 8 GB of Overture's release.

The main lines come from map tiles of zoom 12 (about 10 km wide at the equator). Each tile's
tracks run about 120 m into the next tile and stop, up to 10 m beside that tile's own copies of
them. [The bake](../tools/bakers/rail_seams.py) cuts them at the edge of their tile and brings the
two sides together there, in order, so that parallel tracks never swap places. That closes
244,043 seams.

[It](../tools/bakers/rail_joins.py) also joins other broken tracks, since a train follows only
tracks that share an end, and the source lacks short pieces. A track that ends in the open gets
a joint to one up to 90 m ahead that lines up with it, at a height within 1 m. Corners between
two tracks on the ground become curves. The added track is a guess, not a survey. Disused
sidings, which come from the full survey, get a joint to the simplified line they left in the
same way, but keep their corners. Other tracks without trains stay as they were, and so do
those by landmark models that fit their own rails to
these (`exact_sites`). Where the source has a longer gap, or a line
really ends, trains stop, stand for a while and go back.

The main lines' tracks are chords of up to a kilometre and more. By a wide river whose banks are mapped
(`hydrology/gorges.json`), the game leads a chord that cuts across a bend round it on its own bank
(`timefly_core::hydrology::bankside`), or the riverfront railway of New Orleans crosses the Mississippi and back.


The rails on columns run 6 m above the ground, an estimate from the 14 feet
(4.3 m) of clear height above the pavement in New York's
[1867 charter](https://nycsubway.org/wiki/Chapter_06:_Elevated_Railroads) and
the depth of the deck. Those on arches run 8 m up, as in today's survey of the
Stadtbahn. Where a marked line meets track on the ground, the game lays an
earth bank falling 1 in 40, and it fills the short gaps between the
Stadtbahn's bridges by Savignyplatz the same way.

The snapshot dates the Third Avenue line north of Fifth Street only to 1955,
the year it closed, so no stop draws that part. Brooklyn lines tagged
`disused` or `subway` are not marked. Chicago's Humboldt Park Branch and the
Logan Square Branch south of its junction have no closing date in the
snapshot, so they stand until the present-day survey takes over.

Unknown tile digests still draw track but disable traffic for that tile.
The bake checks this file by default. Pass `--write-traffic` to regenerate
it when changing the classification rules or source snapshot.

Only lines marked `rail` qualify for conventional trains. Exclude sidings,
yards, spurs, crossovers, disused lines and other restricted uses when
identified by tags. RailGlobe and regional shapefiles lack service tags,
so some tracks are ambiguous.
Names and explicit high-speed tags identify express routes, except ordinary track
named after a high-speed project that is to use it. The train models,
speeds and departure times are game scenery. They approximate eras, with
visual references including [early steam](https://blog.railwaymuseum.org.uk/picture-of-the-week-a-dinosaur/),
[diesel passenger trains](https://www.americanhistory.si.edu/pt/node/30178),
[Shinkansen](https://global.jr-central.co.jp/en/company/ir/factsheets/_pdf/factsheets2025.pdf#page=7)
and [TGV](https://www.archives.sncf.com/operation-tgv-100/).

The packages and CI fetch the raw tiles from Time Fly Data, so no build asks Overpass.
`uv run --script packaging/stage_railways.py SOURCE TARGET` checks that bake,
writes each tile as one Zstandard frame under the same filename in a new
directory, and checks every round trip. Full Linux packages ship those frames.
The browser loads the ones in Time Fly Data's `railways-web/`, at the commit in
[`revision.txt`](railways/revision.txt), so that the web game's site needn't hold them.
A new bake needs new ones there: run the script with `railways-web` in a checkout of that
repository as `TARGET`, after removing the old directory. CI fetches them with
`python3 packaging/fetch_railways.py crates/timefly/assets/railways --web TARGET` and compares
each with its raw tile. Slim installs download the raw tiles from Time Fly Data, by the same pins as the
builds, so a package keeps its railways after a new bake is live.
The loader also accepts raw local bakes, whose first directory offset is zero.
The bake needs access to GitHub raw content and the OpenHistoricalMap
Overpass service, which refuses a query while it is answering the same one.
The script pins the RailGlobe commit and Overpass date,
sorts edges within each cell to normalize response ordering, and verifies the
aggregate SHA-256 and compiled index before installing any tiles. Use
`--out DIRECTORY` for a separate verification build. A deliberate snapshot
update must review the new digest, index, counts and attribution together.

The RailGlobe input SHA-256 was `47b8e72964d320a85e8965a959ec6abee4aeb0312aa4139be2ea40149f1f1e34`.
The bake yielded 604 occupied 5-degree tiles, 5,185,971 modern edges and
4,832,079 historical edges, most of them from 186,138 dated ways. Tile IDs count east from
180 W, then north from 90 S. Each decoded tile starts with 2,501 little-endian u32
byte offsets into its body for 50 by 50 midpoint cells in the same order.
Each edge stores two longitude/latitude pairs as signed 16-bit offsets from the
cell's southwest corner in 0.00001 degrees, then two unsigned 16-bit words.
Dated edges store start and end years (9999 for an unknown end). Modern edges
have a zero start. The second word is zero on unsurveyed track. Survey
records use bits 15–12 for the style (1 ground, 2 steel, 3 brick, 4 concrete,
5 earth, 6 monorail), 11–6 for the first rise and 5–0 for the last rise in
half metres.

The checked-in survey contains 587,323 edges. It is a zlib stream of little-endian
`<iiiiHB` records with absolute longitude, latitude pairs in 0.00001 degrees,
the style/height word and the traffic class. Detailed city ways use the same
heavy-rail classifier as the historical network. Subway and light rail can
run on connecting surface tracks. Tram and monorail service is limited to
the elevated sections and approaches retained in the survey.

The regional railway layer lacks suspension tags. The bake identifies
[suspended systems](https://en.wikipedia.org/wiki/List_of_monorail_systems)
in Wuppertal, Dortmund, Düsseldorf, Chiba, Shonan and Wuhan by testing
monorail edge midpoints against their mapped footprints. Other monorails
default to straddling. The renderer keeps suspended beams at least 8 m
above local ground, including on approaches, and places supports to the
sides of the cabin.

The survey bake uses bridge material where known and estimates steel for
Chicago and New York subway bridges and brick for Berliner Stadtbahn
viaducts. Other bridges default to concrete. Deck height uses numeric `min_height`
plus 1 m where available, otherwise 8 m. Embankments default to 4 m. The bake
propagates a 5% approach along connected track and leaves flat ground between
distant ramps. A positive OSM `layer` also indicates an elevated monorail.
The layer number does not specify a physical height. Supports are procedural
and can intersect streets, tracks or surveyed buildings.

Outside the eight windows, [urban rail grades](railways/grades.zlib) follow
the existing RailGlobe geometry. The survey looks for railway bridges in
squares extending 25 km from each recorded city, modern anchor, surveyed-city
centre and skyline district. It projects a bridge onto a track only where they
overlap, stay within 20 m and run within about 19 degrees of parallel.
Parallel lines can share a deck. Missing map tags or simplified alignments can
leave gaps. A railway bridge can also be a short crossing over a road or river.

The grade file is a zlib stream of 944,160 little-endian `<IiiH` records.
Each gives the zero-based source edge in `bake_railways.tracks` order after clipping,
the next endpoint in 0.00001 degrees, and the style/height word. The original
edge supplies the first point and train service class. Each group must end at
the original endpoint. Edges with no record retain normal terrain grading.

To refresh the survey separately, install osmium-tool. Place the pinned
RailGlobe `railroads.parquet` file in `SOURCE`. Save the seven BBBike extracts
from `https://download.bbbike.org/osm/bbbike/CITY/` as `SOURCE/CITY.osm.pbf`
and the Malaysia extract as `SOURCE/KualaLumpur.osm.pbf` (see
[hashes](railways/cities.sha256)). From each zip in the
[regional manifest](railways/regions.json), extract the three
`gis_osm_railways_free_1` files as `SOURCE/extracts/REGION.{dbf,shp,shx}`.
For regions distributed as PBF, save `SOURCE/extracts/REGION.osm.pbf`.
Preserve nested region names such as `us/illinois`. Older extracts can
expire. Normal builds use the checked-in survey and need none of these files.

```sh
uv run --script tools/bakers/test_urban_rail.py
uv run --script tools/bakers/bake_urban_rail.py SOURCE
```

Review the updated survey and source hashes before rebuilding the tiles with
`--write-traffic`. Update the raw digest in `packaging/check_railways.py` and
the tracked occupancy index if the set of tiles changes. Pin the new tiles with
`python3 packaging/fetch_railways.py crates/timefly/assets/railways --write-pins`,
[publish them](https://github.com/adsouza/time-fly-data/tree/main/railways#publishing-a-new-bake)
and put their commit in [`revision.txt`](railways/revision.txt).

### Railway lines from bridges

OpenHistoricalMap has no dated track over a third to half of the railway bridges that stood at a
time. A bridge of a known year is proof of a line there. So [the bake](../tools/bakers/rail_bridges.py)
lays today's line over it from its opening year on, wherever the bridge stood without a track
and today's map has one there. That helps 979 of the 2,802 bridges in
[`railways/bridges.csv`](railways/bridges.csv), Quebec's Cap-Rouge trestle (1908) among them. In 1929, 308 of
2,079 still have no track (777 before), and in 1991, 503 of 2,518 (1,175 before).

- **Which bridges.** Every railway bridge and viaduct, metro bridge and road-rail bridge of
  [Wikidata](https://www.wikidata.org) (CC0) with a place and an opening year from 1825 on,
  fetched December 30, 2026. Where there is no opening day, the day it was made counts.
- **How far.** 10 km to either side of the bridge, along the straightest track at each junction,
  or to where a dated track within 60 m takes over. The length is a guess: the real line went on,
  but no source here says to where in which year.
- **Which years.** From the bridge's opening to the present, without the years that have a dated
  track. A bridge that replaced an older one says nothing about the years before it.
- **Not covered.** Bridges whose line is gone from today's map, and those without a known year.

To add a bridge, give it a place and an opening year on Wikidata, fetch the table again with
`uv run --script tools/bakers/rail_bridges.py`, and bake the tiles.

## New York subway stations

[`nyc_subway.json`](railways/nyc_subway.json) holds the underground stations of the
New York City Subway, 275 with Grand Central and Times Square as one each, and 1,138 stairs down to them from the sidewalk. It is a separate database
under [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/), embedded in every build.

- Where each entrance is, whether people may go in by it, and the stations' names, lines and
  routes come from the Metropolitan Transportation Authority's
  [Subway Entrances and Exits: 2024](https://data.ny.gov/d/i9wp-a4ja) and
  [Subway Stations](https://data.ny.gov/d/39hk-dx4f) lists on New York State's open data site,
  fetched December 28, 2026.
- The platforms, their levels, the tracks and the years the stations opened are
  [OpenStreetMap contributors](https://www.openstreetmap.org/copyright)', via
  [Overture Maps](https://overturemaps.org) release 2026-12-16.0, as are the streets and mapped
  stairs that say which way an entrance faces. The buildings it keeps clear of are Overture's.
- The ground is [USGS 3DEP](https://www.usgs.gov/3d-elevation-program)'s 1/3 arc-second
  elevation, in the public domain.

**What is real and what is not.** The place of each entrance, the length and bends of the
platforms, how many there are, the tracks between them and which station lies over which are
mapped. Nobody publishes the rest, so [the bake](../tools/bakers/bake_subway.py) works it out: each
stair's direction (along its street, or as OSM draws it), the depths (as shallow as the levels
and the other stations allow), the ticket halls, the passages and the stairs between floors. The
median stair stands 1 m from the city's point for it. Narrow platforms are widened to 3.7 m so that a
stair fits. Stations one level down with platforms at both sides have no ticket hall: their
stairs lead straight to the platform, as the first subway's do.

**What is left out.** Stations above the ground or in an open cut; elevators, escalators and
entrances inside buildings (where a station has no other, stairs stand on the sidewalk by the
door); 30 stairs with no way in past the neighbouring stations; closed stations; and the
passages between stations, but for those of the two below. Today's entrances stand in every year from the station's opening.
West 4th Street and 145th Street are one station each here, with two halls one over the other.
The lower platform of 50th Street on the Eighth Avenue line has no stair of its own, and is reached
across the tracks.

**Three stations by hand.** Grand Central's three lines and Times Square's four are each one
station, joined by concourses that [`subway_joined.py`](../tools/bakers/subway_joined.py) lays under
the streets where the real ones lie; their widths and ends are drawn by eye. The first City Hall
station (1904, closed in 1945) is not in the table:
[`city_hall.rs`](../crates/timefly_core/src/transport/subway/city_hall.rs) builds it from the plan of
1904 and the photographs of the
[Historic American Engineering Record](https://nycsubway.org/wiki/The_Interborough_Subway_(Historic_American_Engineering_Record)),
both in the public domain. The west one of its two
stairs is taken away in 1945; the other stands to this day.

A row has its lengths in metres, `x` east and `y` north of `at`, and its depths under the datum,
the lowest ground over it. `Station` in
The trains are not from a timetable. [`trains.rs`](../crates/timefly_core/src/transport/subway/trains.rs)
sends one along each track every 100 seconds, far oftener than the real ones, and picks its cars by
line and year from the best known of each time. Which routes use a hall's inner tracks is written
there by hand from today's service. The cars' sizes and doors follow the real ones; their fittings,
their riders and the names painted on them in the 1970s are our own.

[`subway.rs`](../crates/timefly_core/src/transport/subway.rs) describes the fields. To make the
table again, run `uv run --script tools/bakers/bake_subway.py fetch CACHE`, then `bake CACHE`.

## Beijing subway stations

[`beijing_subway.json`](railways/beijing_subway.json) holds 436 underground stations on 25 lines of
the Beijing Subway, with 1,715 stairs down to them. It is a separate database under
[ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/), embedded in every build.

- The lines, their colours, the order of their stations, the stations' names in Chinese and
  English and the days they opened are [Wikidata](https://www.wikidata.org)'s, in the public domain
  (CC0), fetched December 28, 2026. Two lines often share a station; Wikidata has one opening day
  for it, so the later line's is taken from its nearest station of its own.
- The tracks and how deep they lie, the streets and the buildings are
  [OpenStreetMap contributors](https://www.openstreetmap.org/copyright)', via
  [Overture Maps](https://overturemaps.org) release 2026-12-16.0.
- The ground is the Copernicus DEM GLO-30's (see the credits above).
- The letters of the signs, 24 squares each way, are drawn from
  [Noto Sans SC](https://github.com/notofonts/noto-cjk) Bold, under the SIL Open Font License 1.1.

**What is real and what is not.** Where the stations are, which way their tracks run and how far
apart those lie are mapped, and a platform lies between two tracks with room for one, else one at
either side. Platforms are as long as each line's trains need. Few entrances are mapped, so
[the bake](../tools/bakers/bake_city_subways.py) looks for four by each station, at the corners of
the crossing over it, with the planner that lays out New York's stations. Where another line's
station is in the way of the stairs, a station is moved up to 160 m along its line. The stairs'
shelters, the walls and the cars are our own, after the real ones' colours.

**What is left out.** The stations in the open, 71 of them, which trains go past; the Yanfang line,
Line S1 and the trams, which have none under the ground; passages between lines; and escalators and
elevators. Line 1 is drawn as it is today from the year each part of it opened.

**The doors along the platforms' edges** came after 1991 in all of these cities, so they stand in the
present alone. [`gates.rs`](../crates/timefly_core/src/transport/subway/gates.rs) says which lines
have them; they slide with the train's, and those of the stations in the open are not drawn. In
Beijing [lines 1 and 2 have waist-high ones](https://china.huanqiu.com/article/9CaKrnJWzna), and
the lines built since [line 5](https://www.fx361.com/page/2014/0621/19682406.shtml) tall ones; in
Shanghai the [middle of line 2](https://www.jingan.gov.cn/rmtzx/003008/003008005/20220105/fe8b2246-f598-48be-941f-526239ba5194.html)
has low ones and the rest tall. All of Seoul's
[lines 1 to 8](https://view.asiae.co.kr/en/article/2025011111450471703) have had them since 2009.
In Paris [lines 1, 4 and 14](https://en.wikipedia.org/wiki/Platform_edge_door) do, and
[twelve stations of line 13](https://en.wikipedia.org/wiki/Paris_M%C3%A9tro_Line_13). That those of
lines 1, 4 and 13 are low and line 14's tall is from general knowledge, and so are the newest lines
of Beijing, Shanghai and Seoul. How the doors look is our own.

To make the table again, run `uv run --script tools/bakers/bake_city_subways.py beijing fetch
CACHE`, then `beijing bake CACHE`. The lines are in
[`city_subways.py`](../tools/bakers/city_subways.py).

## Paris Métro stations

[`paris_subway.json`](railways/paris_subway.json) holds 373 underground stations on the 16 lines of
the Paris Métro (a station that two lines share is one for each), with 1,485 stairs down to them.
It is a separate database under
[ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/), embedded in every build. Its sources
are [Beijing's](#beijing-subway-stations): Wikidata for the lines, the stations, their names and
opening days and which entrances are protected monuments, fetched December 30, 2026;
OpenStreetMap through Overture for the tracks, the streets and the buildings; and the Copernicus
DEM for the ground.

**What is real and what is not.** Where the stations are, how their tracks run and the year each
opened on its line are from the sources; six years that they have wrong, and the names that
stations had before, are set right in [`city_subways.py`](../tools/bakers/city_subways.py). The real
entrances could not be fetched, so the bake looks for four by each station, as in Beijing. Every
station of the first company that opened by 1913 has Hector Guimard's iron entrances until 1960;
after that only those with a protected one do, at two of its stairs. The glass kiosks stand at
Porte Dauphine, and since they were set up there at Abbesses (1974) and Châtelet (2000). A platform
lies either side of the tracks under a tiled vault, 4 m wide, at all but a few stations. How deep a
station lies is told from the map's levels alone. The cars are picked by line and year from the
best known kinds of each time.

**What is left out.** The stations in the open, which trains go past; the RER, whose platforms are
drawn nowhere; the stations closed since 1939; passages between lines; and escalators and
elevators. Until 1976 the southern half of line 13 was line 14; it is numbered 13 throughout.

## Shanghai Metro stations

[`shanghai_subway.json`](railways/shanghai_subway.json) holds 380 underground stations on lines 1, 2
and 4 to 18 of the Shanghai Metro, with 1,502 stairs down to them, all as they are today: the
game has no year between the first line's opening in 1993 and the present. It is a separate database
under [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/), embedded in every build. Its
sources and its bake are [Beijing's](#beijing-subway-stations), fetched December 30, 2026.

**What is real and what is not.** As in Beijing. A platform is as long as six wide cars, or as the
trains of lines 1, 2, 6 and 14, which are longer or shorter. The shelters with their glass walls and
red badge, the halls in their line's colour and the cars are our own, after the real ones.

**What is left out.** 154 stations in the open, among them nearly all of line 3's, whose trains are
not drawn; one of the four at Longyang Road, which stairs had no room for; the Pujiang line, the
maglev and the airport link; and what Beijing's leave out.

## Seoul subway stations

[`seoul_subway.json`](railways/seoul_subway.json) holds 463 underground stations on 18 lines in and
around Seoul and Incheon, with 1,847 stairs down to them. It is a separate database under
[ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/), embedded in every build. Its sources
and its bake are [Beijing's](#beijing-subway-stations), fetched December 30, 2026, with
[Noto Sans KR](https://github.com/notofonts/noto-cjk) Bold for the signs' letters.

**What is real and what is not.** As in Beijing. The source has no order for the stations of six
lines, which [`city_subways.py`](../tools/bakers/city_subways.py) gives, with the years of a few
stations and two old names. The first line runs from 1974, as the first section under Jongno did.
The walls of granite round the stairs, the yellow poles since the 2000s, the roofs over every other
stair, the halls and the cars are our own, after the real ones; how the cars were painted by year is
from general knowledge.

**What is left out.** 87 stations in the open; one line's station at Gimpo Airport, which stairs had no
room for; five whose tracks are not mapped there, on line 7 and the airport line; the railways that
line 1's trains run on to; and what Beijing's leave out.

## New York elevated lines

[`nyc_elevated.json`](railways/nyc_elevated.json) holds the 152 stations of the New York City
Subway's elevated lines with 439 stairs up to them, every track in the open that their trains
use (378 km), and the trips of the trains. It is a separate database under
[ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/), embedded in every build. Its sources are
those of the [underground stations](#new-york-subway-stations): the MTA's lists of
entrances and stations, and OpenStreetMap's platforms, tracks, streets and buildings through
Overture.

**What is real and what is not.** The platforms, the tracks with their switches, the levels they
run at and the year each line ran through are mapped or known. The map only has levels: the first
two are drawn 8 m over the street, the next 14.5 m and the highest, over the Gowanus Canal, 22 m.
[`decks.rs`](../crates/timefly_core/src/transport/elevated/decks.rs) then has a line stride over dips
and ramp down to the ground and the tunnels. Each street stair stands on the sidewalk nearest to
the city's point for it where there is room. The station houses, the stairs from them to the
platforms, the canopies and the colours follow the usual pattern of these lines, not each
station's own. Trains go every four minutes from end to end;
[`trips.rs`](../crates/timefly_core/src/transport/elevated/trips.rs) times them so that no two
meet on a track. Where a line has a middle track that a route uses today, expresses run on it both
ways.

**What is left out.** The lines before 1920 and those torn down since (the first elevated railways
are the dated survey's), stations on the ground or in an open cut, which the trains run through,
elevators, and transfer passages. Every station stands from the year its line ran through in its
present form, under its present name.

`Station`, `Track` and `Trip` in [`elevated.rs`](../crates/timefly_core/src/transport/elevated.rs)
describe the fields. To make the table again, run `bake_subway.py fetch CACHE` as above, then
`uv run --script tools/bakers/bake_elevated.py CACHE`.

## Street cable cars and funiculars

The embedded [cable railway database](railways/cable.bin) is derived from
[OpenStreetMap contributors](https://www.openstreetmap.org/copyright) under
[ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/). The December 13,
2026 snapshot contains 647 funicular alignments worldwide and three San
Francisco street routes. It is independent of the streamed railway tiles.

The bake joins ways by OSM node ID. It follows a terminal-to-terminal path
per connected component and favours the other side of passing loops on the
return. Separately mapped parallel tracks can count twice. A line needs two
ends and at least 40 m outside tunnels. Explicitly restricted, industrial,
non-passenger and abandoned lines are excluded. The survey includes tourist
and airport systems. Missing tags can leave private lifts in the data.
The San Francisco routes use ordered ways in both directions including
switches without cable tags. They share part of Powell Street.

Of the 650 records, 114 have opening years. The others appear only in the
present. Where a connected line has multiple tagged openings, the bake
uses the latest. The simulation uses current alignments in earlier years
and does not reproduce relocations, temporary closures or timetables.
For example, Lisbon's [three historic inclines](https://www.carris.pt/descubra/frota/ascensores/)
appear in normal service even during temporary suspensions. Vehicle designs,
bridge heights, speeds and terminal movements are illustrative.

Sources for opening years supplementing OSM include the
[SFMTA chronology](https://www.sfmta.com/media/9347/download?inline=)
for California Street (1878), Powell–Mason (1888) and Powell–Hyde (1957),
[Hong Kong's Peak Tram](https://www.thepeak.com.hk/en/heritage/history-of-the-peak-tram)
(1888), [Zürich's Polybahn](https://www.polybahn.ch/naechster-halt-werkstatt/)
(1889), [Montmartre](https://www.ratp.fr/en/discover/heritage/history-montmartre-funicular)
(1900), [Angels Flight](https://www.angelsflight.org/angels-flight-story-la-icon/)
(1901), [Tibidabo](https://tibidabo.cat/en/node/1193) (1901),
[Wellington](https://www.wellingtoncablecar.co.nz/about-cable-car) (1902),
[Vallvidrera](https://www.fgc.cat/wp-content/uploads/2024/07/20240729_NP_revisio_anual_funicular_vallvidrera.pdf#page=2)
(1906), [Montjuïc](https://noticies.tmb.cat/historia/25-anys-dun-altre-equipament-olimpic-nou-funicular-de-montjuic)
(1928) and [Monserrate](https://monserrate.co/en/about-monserrate/history/) (1929).

To rebuild, save these Overpass JSON exports as `funicular.json` and
`sf.json` in `SOURCE`. The original responses from maps.mail.ru shared
an OSM base timestamp of 2026-12-13T11:24:21Z.

```text
[out:json][timeout:180];way[railway=funicular];out geom;
[out:json][timeout:180];way[railway](37.78,-122.43,37.81,-122.39);out geom;
```

Run `python3 tools/bakers/bake_cable_rail.py SOURCE` from the repository root.
Review changes to way IDs and rerun the [metro coverage audit](../docs/testing/metros/cable-coverage.csv).
Each little-endian `<IHBHH` header stores a representative OSM way ID,
opening year (zero if unknown), type (0 funicular, 1 California, 2 Mason,
3 Hyde) and two point counts. Each path contains `<iiB` points giving
latitude and longitude in 1e-7 degrees and the preceding segment type
(0 surface, 1 bridge, 255 tunnel). An empty return path reuses the outbound
track in reverse.

## Great Wall course

The [Great Wall database](../crates/timefly/assets/landmarks/great_wall.tfl) is distributed
under [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/), separately from the game. It
holds the wall's course from [OpenStreetMap contributors](https://www.openstreetmap.org/copyright),
from the Geofabrik China extract of 2026-12-07T21:21:35Z (replication sequence 4993): ways named
for the wall (长城, 長城, 边墙, 邊牆, 界壕, "Great Wall") or in a collection, site or historic
route so named, and mapped as a wall (`barrier=city_wall`, `wall` or `ditch`, or
`historic=citywalls` or `ruins`), inside 30–50°N, 72–128°E. Roads, bus routes, districts and
buildings that share the name are left out, as are closed rings (city and fort walls, towers)
and ways under 50 m; courses are simplified to 8 m. The era comes from the dynasty named just
before the word for the wall (汉长城, 北齐長城) or by the way's site (the Han and Jin sites),
else Ming; the build is a trench for the Jin works and ditches, else the mapped `material`
(stone, soil), else Ming masonry east of 111.5°E and rammed earth west of it. The decay rules
and dated restorations are in `timefly_core::landmarks::lines` and the landmark rulings log.
The 2026-12-08 bake: 8,174 sections, 6,642 km (Ming masonry 2,336, Ming earth 1,860, Jin trench
1,861, Qin 296, Han 276, Warring States 11, Northern Qi 1). Where a fort on the wall is a landmark
with walls of its own (Jiayuguan), the course is cut at its footprint: 8,170 sections since
2026-12-28.

Rebuild on a machine with osmium-tool, from the repository root (the extract is 1.7 GB; only
the filtered file is kept):

```sh
curl -O https://download.geofabrik.de/asia/china-latest.osm.pbf
osmium tags-filter china-latest.osm.pbf 'wr/name,name:zh=*长城' 'wr/name,name:zh=*長城' \
  'wr/name,name:zh=*边墙' 'wr/name,name:zh=*邊牆' 'wr/name,name:zh=*界壕' \
  'wr/name:en=*Great Wall' -o wall.osm.pbf
osmium cat wall.osm.pbf -o wall.opl
python3 tools/bakers/bake_great_wall.py wall.opl
```

## Canal courses

The [canal database](landmarks/canals.tfc2) is distributed under
[ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/), separately from the game, and also
compiled into it. It holds the Grand Canal's reaches from
[OpenStreetMap contributors](https://www.openstreetmap.org/copyright), queried live on
2026-12-08T19:01:45Z through the maps.mail.ru Overpass mirror (overpass-api.de refused the
owner's machine): the `main_stream` ways of route relation 1112801 (京杭大运河), joined into one
course and cut into eight reaches at the river crossings and the Nanwang summit; the Tonghui
River from relation 19773466; and the Zhedong (East Zhejiang) canal from relations 8144666 and
8144665. The Sui Tongji canal (Bian canal) is gone today and not mapped, so its course is the
project's own trace of 15 waypoints from Banzhu (Kaifeng) by Shangqiu and Sizhou to Xuyi, after
the published route maps. The Sui Yongji canal's southern reach follows the Wei River and is
left out. Courses are simplified to 10 m and stored as millionths of a degree.

Each reach's dated stages (dug, rebuilt, dry, gone), widths and depths are in
[`landmarks/canal_sources`](landmarks/canal_sources), each stage with its sources; figures not yet
cited are marked "builder's estimate (to cite)". The 2026-12-08 bake: 11 reaches, 2,360 km.

A `painted` reach that waters farmland gives how far it does so on each side as `fields_m`: its
banks grow green in dry land, and HYDE's fields there are moved to it, as they are to a river.

Each survey updates its own file in `data/landmarks/canal_sources`. After rebuilding any surveys, run
`PYTHONPATH=tools/bake python3 -m timefly_bake.canal_sources` from the repository root. The assembler
checks reach IDs and publishes the metadata and TFC1 geometry together in a single TFC2 file.
Use `--check` to verify the committed bundle.

Rebuild the Grand Canal with the Overpass answers for the relations and their ways
saved as JSON (the survey script is `grand_canal_survey.py` in the project files):

```sh
python3 -I tools/bakers/bake_canals.py osm.json relations.json
```

It also holds the Panama Canal's nine reaches (landmark plan Task 15), from OpenStreetMap
contributors, queried live on 2026-12-09 through the same mirror: the canal's `waterway=canal`
centrelines, one lane through each 1914 flight, chained from the Atlantic to the Pacific and cut
at the Gatun, Pedro Miguel and Miraflores locks and at Gamboa (ways 179053881, 1470097954,
179053884, 472165626, 837625228, 837625225, 1413388543, 837625226, 179053888, 603141917,
179053887, 472165620, 179053883, 179053885, 472165609 and 179053882), and the 2016 access
channels through the Agua Clara and Cocolí locks (ways 516778212 and 516775939). Each reach is
cut where it meets a lock's footprint in [`landmarks/landmarks.json`](landmarks/landmarks.json),
from the lower gate to the forebay's end, grown by half the reach's width, so the locks (drawn as
landmarks) stand between the reaches. Courses are resampled every 10 m, then simplified to 5 m.
Each reach carries its surveyed pound level (`level_m`: the sea, Gatun Lake's 26 m, Miraflores
Lake's 16.5 m) in `canals.json`. The 2026-12-09 bake: 9 reaches, 88 km.

`bake_panama.py` replaces the `panama-` reaches in its own source, using the Overpass answer `panama_survey.py` (project files) writes:

```sh
python3 -I tools/bakers/bake_panama.py osm.json
```

It also holds Venice's Grand Canal (`venice-canal-grande`): OpenStreetMap contributors' centreline
of the Canal Grande (`waterway=canal`), read from the [Overture Maps](https://overturemaps.org)
base theme (release 2026-11-18.0, `type=water` lines of class `canal` so named in the historic
city), chained from the Bacino di San Marco to Santa Chiara, resampled every 10 m and simplified
to 5 m: 36 points, 4.3 km (2026-12-09). It is a still canal at sea level (`level_m` 0), 60 m
wide (the median of OpenStreetMap's water across it) and `painted`, as the rii are, and also `dug`:
real water fills a bed cut into the terrain at its true width, and the paint stands for it only
from afar. The harbour bake leaves Venice's narrow canals out of the shore. `bake_venice.py` replaces
`venice-canal-grande` and keeps the rest:

```sh
uv run --script tools/bakers/bake_venice.py
```

It also holds the Suez Canal's five reaches (landmark plan Task 22): OpenStreetMap contributors'
centrelines (`waterway=canal`) named قناة السويس (the Suez Canal) and قناة السويس الجديدة (the
New Suez Canal), read from the Overture Maps base theme (release 2026-11-18.0), each picked by
its name and its two ends: Port Said to the junction south of Ismailia, the junction through
the Bitter Lakes to Suez, the Port Said and Ballah bypasses (1980) and the parallel channel of
2015, resampled every 20 m and simplified to 10 m: 106 points, 222 km (2026-12-10). All are
still canals at sea level. The Great Bitter Lake, which the canal filled from the sea in 1869,
is dated in [`hydrology/canal_lakes.json`](hydrology/canal_lakes.json): earlier eras draw its
basin dry. `bake_suez.py` replaces the `suez-` reaches and keeps the rest:

```sh
uv run --script tools/bakers/bake_suez.py
```

It also holds Amsterdam's canals (`amsterdam-`, 2026-12-11): OpenStreetMap contributors' canal
centrelines (`waterway=canal`) inside the canal ring and the Amstel's (`waterway=river`) on south
to Amstelhoek, read from the Overture Maps base theme (release 2026-11-18.0) and merged per name,
and the canals filled in since traced along the streets laid on them (the Nieuwezijds
Voorburgwal, the Rokin, the Jordaan's Rozengracht and the rest). They are 10 to 90 m wide, finer
than the region's texels, so every reach is `painted`: the terrain paints its water at its true
width and the works index keeps houses off it. Widths are the area of OpenStreetMap's water
within 45 m of each centreline over its length. Each reach is dated by the expansion that dug it
(the canal museum's history) and, if filled, the year it was filled (Theo Bakker, *De
drooglegging van Amsterdam*). `bake_amsterdam.py` replaces the `amsterdam-` reaches in both files
and keeps the rest; re-bake the harbour grid after it ([Harbour shores](#harbour-shores)):

```sh
uv run --script tools/bakers/bake_amsterdam.py
```

It also holds Venice's rii (`venice-rii-`, 2026-12-11): OpenStreetMap contributors' canal
centrelines (`waterway=canal`) in the historic city, the Giudecca and Sant'Elena, read from the
Overture Maps base theme (release 2026-11-18.0) and merged per name, each trimmed to where the
water across it is narrower than the harbour grid's 200 m (the lagoon's channels and the
Giudecca canal stay the grid's), and the rii terà, the rii filled in since, traced along the
streets laid on them: 208 reaches, 845 points, 48.7 km. Every reach is `painted`, and
`dug` and `walled` at the lagoon's level: real water between stone quays. Widths are the
median of OpenStreetMap's water across each centreline, sampled every 10 m. A rio is dated from
1500 (Jacopo de' Barbari's view), one on later made land
([`hydrology/made_land.json`](hydrology/made_land.json)) from that land's year, the Rio Novo from
1933 and the Rio de la Crea filled 1834 to 1998; a rio terà is gone from the year it was filled
(Conoscere Venezia's list of the rii terà; 35 rii, those filled before 1526 left out). The lagoon
city's districts no longer lay generic canal strips between their blocks.
`bake_venice_rii.py` replaces the `venice-rii-` reaches in both files and keeps the rest:

```sh
TRACE_CACHE=<dir> uv run --script tools/bakers/bake_venice_rii.py data/hydrology/made_land.json
```

The Arsenal's docks (`venice-arsenal-`, 2026-12-28) are written by hand in
[`canal_sources/venice.json`](landmarks/canal_sources/venice.json) as wide `painted` and `dug` reaches: the Darsena
Grande from 1325, fitted to OpenStreetMap contributors' water of that name (Overture Maps release 2026-11-18.0; the
strips cover 93 percent of it), the way out through the Porta Nuova from 1810 (the year is an estimate), and the
Darsena Vecchia with its rio from 1200 until the rii's own survey draws them in 1500.

The Rideau Canal (opened 1832) runs from Ottawa to Kingston through the Rideau River, the Rideau
Lakes and the Cataraqui River, joined by short cuts. Its courses are OpenStreetMap's centrelines
named "Rideau Canal" (`waterway=canal`), "Rideau River" and "Cataraqui River" (`waterway=river`),
read from the Overture Maps base theme (release 2026-11-18.0) inside 44.20–45.45° N,
75.60–76.60° W and split where the water across them is 450 m or wider (the lakes, which come
from the lake data). They are 10 to 300 m wide, so every reach is `painted`; each run's width is
the median, every 20 m, of OpenStreetMap's water across it, and cut runs wider than 120 m (lock
basins, bays) are left out. The cuts stand from 1832 (Parks Canada); the rivers stand at every
stop, captioned as the canal's from 1832. `bake_rideau.py` replaces the `rideau-` reaches in both
files and keeps the rest:

```sh
TRACE_CACHE=<dir> uv run --script tools/bakers/bake_rideau.py
```

The waters that the boats of `culture/maritime.json`'s boating places keep to (2026-12-28) are
Bruges' reien, the canals of Wuzhen, Nanxun, Damnoen Saduak and Xochimilco, and the channels of the
Kerala Backwaters round Alappuzha and of the Paraná delta at Tigre: 595 reaches, 322 km. Their courses are OpenStreetMap contributors' (`waterway=canal`, `river`, and
Xochimilco's wider ditches) inside each town's box, read through the Overpass API, less tunnels.
Widths are the median of OpenStreetMap's water across each course every 10 m, or the town's own
where none is mapped (a builder's estimate, named in the reach's sources), 120 m at most. Every
reach is `painted` and `dug`; those between a town's streets are `walled`. A town's canals are one
level pound a little under the lowest ground the game draws along them, not their true level.
Kerala's lie at the sea's level, which they are open to. The years are those of each town's canals
where a source gives them and calls elsewhere; Xochimilco's begin in 1906, when the last of the open
lake is gone (`hydrology/historical_lakes.json`). `bake_boat_towns.py` replaces each town's reaches:

```sh
uv run --script tools/bakers/bake_boat_towns.py fetch <cache dir>
uv run --script tools/bakers/bake_boat_towns.py bake <cache dir>
```

The two rivers beside Ireland's castles (2026-12-29), the Ratty at Bunratty and the Boyne at Trim, are
too small for the game's own rivers. `landmarks/canal_sources/ireland.json` paints them on
OpenStreetMap contributors' lines, read through Overture Maps (release 2026-12-16). Their widths at
the castles are twice the area of the mapped water over its outline; they taper to 6 or 7 m upstream
by estimate.

## Nazca lines

The [Nazca database](landmarks/nazca.json) is distributed under
[ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/), separately from the game, and also
compiled into it. It holds the geoglyphs of the Pampa de Nazca from
[OpenStreetMap contributors](https://www.openstreetmap.org/copyright), queried live on
2026-12-08T23:25:08Z through the maps.mail.ru Overpass mirror: the ways and relations in the box
14.40–15.10° S, 74.80–75.70° W tagged `historic=archaeological_site` whose names match
nazca, nasca, palpa, líneas, colibrí, mono, araña, cóndor, ballena, perro, árbol, manos,
astronauta, pelícano, garza, loro, lagarto, alcatraz, trapez, espiral, flor or pájaro (28
elements; the survey answer is "Nazca data" in the project's artifacts). The bake keeps 14
figures (`man_made=geoglyph` outlines, simplified to 0.3 m, drawn as 1.2 m lines, the Spiral's
tight coil 0.45 m) and 5 cleared
fields (thin outlines and the mapped trapezoids, cut into triangles), and leaves out site
bounds and placeholder squares. The long straight lines and most trapezoids are not mapped and
are not drawn (owner, 2026-12-08: mapped geoglyphs only). Coordinates are degrees to a
millionth.

Rebuild from the repository root:

```sh
python3 -I tools/bakers/bake_nazca.py nazca_overpass.json data/landmarks/nazca.json --mapped-only
```

## Floating ice in ancient climates

Flight uses the [PhanDA reconstruction by Judd et al. (2024)](https://github.com/EJJudd/PhanDA/blob/064798b7d81de99cbe8c899898e3b6aefeef9a42/5_Outputs/PhanDA_GMSTandCO2_percentiles.csv)
under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
`crates/timefly/src/boulders/ice/phanda.rs` keeps the CSV's AverageAge in Ma
and GMST_50 in °C rounded to two decimals, in file order. The game interpolates
between stage midpoints. The recent sea-level model takes precedence through 798 ka.

The older model uses broad windows for the [Cenozoic Antarctic ice sheet](https://www.nature.com/articles/s41467-022-33310-z),
[intensification of northern glaciation](https://www.nature.com/articles/s43247-021-00232-5),
[Late Paleozoic Ice Age](https://www.nature.com/articles/s41561-024-01610-2)
and [Hirnantian glaciation](https://doi.org/10.1016/j.gr.2020.09.008).
The windows allow episodic ice across these intervals. They cannot resolve
individual advances. Polar sea ice depends on reconstructed latitude and global
temperature. Bergs require land within roughly 360 km of the sampled patch,
weighted by elevation, latitude and distance. Warming toward the present
raises the chance of bergs, with additional retreat near the end of the
Permian icehouse and the Hirnantian event. These probabilities and the
temperature-to-latitude conversion are artistic estimates. PhanDA supplies
global temperature, with no local sea ice, calving or drift data in this input.

## Gorges at dams

[`hydrology/gorges.json`](hydrology/gorges.json) (read by
`crates/timefly_core/src/works/gorges.rs`) holds the canyons cut into the drawn ground at dams,
where the 1′ terrain smooths a canyon a few hundred metres wide away: per gorge a line, upstream
first, of `[lat, lon, floor_m, floor_half_m]` points, and its waters, each a run of the line's
points dated `from` (inclusive) `until` (exclusive) calendar years, a lake's `level_m` or a
river's `depth_m` over the floor. The database is distributed under the
[ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/) as a separate database from the
OpenStreetMap water it was traced from.

The Gardon reach uses the [OpenStreetMap river centreline](https://www.openstreetmap.org/way/594310136)
and [IGN RGE ALTI](https://geoservices.ign.fr/rgealti) cross sections sampled at 5 m intervals
under Licence Ouverte 2.0. The river stands at 19 m NGF near the Pont du Gard. Two dry profiles
follow the gravel banks and limestone shoulders. Their widths and centres vary at each station.

`black-canyon` (2026-12-11): the line is the centre of the water of OpenStreetMap's Lake Mead,
Lake Mohave and Colorado River (Overture 2026-11-18.0, theme base, type water), a least-cost
path through a 30 m raster of the water weighted to its middle, from Boulder Basin past the
Hoover Dam down Lake Mohave to Davis Dam, simplified to 25 m and cut into pieces of at most
300 m. Floors: the river's surface at the dam's site before it (196 m, 640 ft, Bureau of
Reclamation), falling 0.51 m per km downstream, less 4 m of river, rising over the last 1.2 km
upstream to 330 m to meet Boulder Basin, which the terrain draws at Lake Mead's level. Lake
Mohave's level is Copernicus GLO-30's water surface (194.5 m). The line was traced by a
hand-run script (`canyon.py`, `gen_gorge.py` in the 2026-12-11 Hoover thread's scratch).

`takachiho-gorge` (2026-12-28) is the Gokase at Takachiho in Japan, where people row below the cliffs. The line is
[OpenStreetMap's river](https://www.openstreetmap.org/way/59879594) moved to the middle of [its mapped
banks](https://www.openstreetmap.org/relation/18574811), which give the widths, at least 13 m where the boats go and
7 m elsewhere. Floors follow the lowest Copernicus GLO-30 heights along it, smoothed by hand to fall downstream. The
still water that boats are let out on is one level, 221 m. Its valley has a box in `terrain/fine_relief.bin`.

`new-orleans-mississippi` (2026-12-30) is the river from Carrollton to Meraux, cut bank to bank every
250 m through [OpenStreetMap's river](https://www.openstreetmap.org/copyright) (Overture 2026-12-16.0). Its middle is
also a reach of `surveyed_reaches.json`: Natural Earth's line cuts off the bend at Algiers Point. The
river falls from 0.95 m to 0.6 m, just under the ground that the game draws for the delta (1 m).
The real one stands higher, behind levees that the game doesn't draw. A river winds as it likes again
only 3 km past a surveyed reach (`surveyed_reaches::winding`), so that it meets the reach's ends.

`gdw-N` (2026-12-11, [`tools/bakers/bake_dam_gorges.py`](../tools/bakers/bake_dam_gorges.py)): a gorge
at each dam of the reservoir table where the 1′ terrain draws the ground at the dam at least
30 m above the river below it (209 dams, from Copernicus GLO-90, 3″). The line below the wall
follows the DSM's drainage (a priority flood) for up to 6 km, and ramps dry onto the drawn
ground over its last 3 km where the drawn valley is still higher; above the wall it follows the
reservoir's flat surface while the arm is narrower than 1.3 km, up to 15 km. Floors: the
drainage's 10th percentile over 1.5 km, made to fall downstream (pool-adjacent violators), less
3 m of river; upstream the floor rises at the reach's fall and ramps onto the drawn ground,
under the lake's level. Floor width: the land within 8 m of the river's level round the first
3 km, clamped to 60 to 240 m. Waters: the river along the whole line before the reservoir's fill
year; from it the lake at the reservoir table's level over the arm and the river below. Left
out: the Hoover and Three Gorges dams (named landmarks), Dry Falls (its line crosses Grand
Coulee's), and seven dams whose floor disagrees with the published height. Each of these dams
gets a simple wall ([`landmarks/dam_walls.json`](landmarks/dam_walls.json), read by
`crates/timefly_core/src/landmarks/dam_walls.rs`) standing on the gorge's floor at the dam, along
the line fitted across the valley by the reservoir table's round-4 wall fit (PR 352's history,
commit 45d89b6), at least as long as the gorge is wide at the crest; concrete when at least
60 m high and shorter than 8 times its height, an embankment otherwise.

The Atacama Giant terrain fill in `landmarks/atacama.json` follows OpenStreetMap relation 4298320. The Great Enclosure wall in `crates/timefly/assets/landmarks/zimbabwe-outline.json` follows way 335665013. These geometry databases are © OpenStreetMap contributors, licensed under the [ODbL](https://www.openstreetmap.org/copyright). The local mesh coordinates are metres north and east of each landmark’s anchor.

The Delhi fort wall runs in `crates/timefly/assets/landmarks/red-fort-walls.json` combine OpenStreetMap ways 320351009, 320353005, 490516122, 973086029 and 973086030 with three short schematic connections. The Serpent Mound outline and its two interior openings in `data/landmarks/sites/serpent-outline.json` come from [OpenStreetMap relation 18046217](https://www.openstreetmap.org/relation/18046217). Both geometry databases are © OpenStreetMap contributors under the [ODbL](https://www.openstreetmap.org/copyright).

### Kansai Airport island shores

The two phases in landmarks/sites/kansai.json use the coastline from OpenStreetMap way
[131098515](https://www.openstreetmap.org/way/131098515), © OpenStreetMap contributors,
[ODbL 1.0](https://www.openstreetmap.org/copyright). The two metre-coordinate rings split
at the connecting seawall. The corresponding geographic rings in the made-land table include
a 90 m margin to clear the modern shore before reclamation.

### Westminster and The World

Westminster's dated palace wings use building parts in [OpenStreetMap relation
1567699](https://www.openstreetmap.org/relation/1567699). The World's sand islands and
breakwater use the polygonized coastlines of [relation
2693943](https://www.openstreetmap.org/relation/2693943), simplified to 9 m.
Both datasets are © OpenStreetMap contributors, [ODbL 1.0](https://www.openstreetmap.org/copyright).

### Glen Canyon, Akosombo and Itaipu

Their crest roads, plant outlines and river traces derive from OpenStreetMap. The
corresponding stages and gorge entries list the source ways, © OpenStreetMap contributors,
[ODbL 1.0](https://www.openstreetmap.org/copyright). The river courses are sampled at 125 m
and meet raised reservoir water at the crest when the dam closes.

The 1991 Garzweiler scene uses 33 farm wings at Lützerath traced from Geobasis NRW's
1990 orthophotography. The site's stage identifies the WMS layer and bounding box.
[Data licence Germany – Zero – Version 2.0](https://www.govdata.de/dl-de/zero-2-0).

### Tarbela, GERD, Grand Coulee, Kariba, Ponte Vecchio and Neuschwanstein

The named dams use surveyed crest alignments in [Tarbela](https://www.openstreetmap.org/way/846973689), [Ethiopia](https://www.openstreetmap.org/way/1418834652), [Washington](https://www.openstreetmap.org/way/5897686) and [Kariba](https://www.openstreetmap.org/way/1332814560). The Ethiopian reservoir is Global Dam Watch barrier 40398. Its mapped shore from [OSM relation 2315581](https://www.openstreetmap.org/relation/2315581) supplements the GDW reservoir polygons. The lake map rasterizes its rings at three arc-minutes, with a surveyed Blue Nile channel at the wall. The full-supply outline represents the present-day stop. First filling began in 2020. [USGS Earthshots](https://eros.usgs.gov/earthshots/grand-ethiopian-renaissance-dam-ethiopia), [International Panel of Experts, p. 8](https://www.scidev.net/wp-content/uploads/site_assets/docs/international_panel_of_experts_for_ethiopian_renaissance_dam-_final_report.pdf)

The Arno beneath Ponte Vecchio follows [way 503623657](https://www.openstreetmap.org/way/503623657). The castle and Marina Bay Sands plans in `crates/timefly/assets/landmarks/modern-sites.json` carry their OSM-derived footprint geometry in metres. The castle rows identify their ways. The hotel slabs use ways 116801004, 172307472 and 172307471, followed by SkyPark way 116800998. All OSM derivatives in these site, gorge and reservoir records are © OpenStreetMap contributors under [ODbL 1.0](https://www.openstreetmap.org/copyright).

At Neuschwanstein the Pöllat follows [OSM way 35209405](https://www.openstreetmap.org/way/35209405). Its channel floor, the bare-earth heights of the Jugend ridge, and the 965.6 m local seat come from the Bavarian Surveying Administration's DGM1, tile 631_5268, sampled in ETRS89/UTM32N. The terrain records are adapted from © Bayerische Vermessungsverwaltung under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). [DGM1 dataset](https://geodaten.bayern.de/opengeodata/OpenDataDetail.html?pn=dgm1)

The four dam landings use clipped OpenStreetMap water polygons for the reservoir shores (relations [1204940](https://www.openstreetmap.org/relation/1204940), [2315581](https://www.openstreetmap.org/relation/2315581), [898984](https://www.openstreetmap.org/relation/898984) and [318675](https://www.openstreetmap.org/relation/318675), ODbL 1.0). The shore baker samples their rings every 2 arcseconds. The downstream terrain cross-sections follow Copernicus GLO-30 surface samples near the foot of each mapped crest. The Jugend terrain grid around Neuschwanstein samples a 3.6 km square at 50 m intervals (73×73 signed little-endian metre elevations, west to east, south to north). It uses Bavarian DGM1 bare earth around the castle and [Copernicus DEM GLO-30](https://dataspace.copernicus.eu/explore-data/data-collections/copernicus-contributing-missions/collections-description/COP-DEM) in the surrounding foothills. Copernicus DEM © DLR e.V. and Airbus Defence and Space GmbH, provided under COPERNICUS by the European Union and ESA.

The dam valley grids sample GLO-30 terrain every 80 to 110 m. Tarbela covers a 15.84 km square to include both flanks of the lower Indus valley and the dry ground west of the dam. The game enables each grid from its reservoir's listed fill year and uses its mapped OSM shore for the upper pool. The mapped shore bands within 1.1 km of each crest cap the water separately on either side of the embankment between regional grid samples. The lower level uses the tenth percentile of the local GLO-30 water elevations outside the upstream polygon. At Kariba the lower Zambezi follows OSM way 769041379 for 6.75 km downstream. Its surface falls from 388 m to 380 m along the mapped channel, sampled from GLO-30 over WorldCover water pixels. The four valleys and the Jugend grid complement the signed 16-bit elevation at permanent-water samples from the 2021 ESA WorldCover 10 m v200 map. This distinguishes the downstream rivers and natural lakes from the higher reservoirs. Rebuild the grids with `tools/bakers/bake_dam_valleys.py`. © ESA WorldCover project 2021 / Contains modified Copernicus Sentinel data (2021) processed by ESA WorldCover consortium, CC BY 4.0. [Zanaga et al., ESA WorldCover 10 m 2021 v200](https://doi.org/10.5281/zenodo.7254221)

Singapore’s harbour grid includes the mapped basin of [Marina Reservoir](https://www.openstreetmap.org/relation/9542146), © OpenStreetMap contributors, ODbL 1.0. The reclamation table supplies the earlier coastline. The tidal barrier closed in 2008, and the freshwater reservoir was commissioned in 2010. [Singapore PUB](https://www.pub.gov.sg/Public/Places-of-Interest/Marina-Barrage)

The Lujiazui survey covers a 1.5 km radius around the Oriental Pearl. It uses
1,314 oriented footprint rectangles from the 12 December 2026 OpenStreetMap
snapshot. Of these, 83 have mapped heights and 404 have mapped floor counts,
converted at 3.4 m per floor. Where both are missing the survey uses a 6 or
9 m low-rise estimate. Buildings with unknown dates first appear at the survey
year. The traced footprints of the waterfront landmarks are stored separately
in `crates/timefly/assets/landmarks/pudong-waterfront.json`. Both datasets
are © OpenStreetMap contributors and distributed under ODbL 1.0. [Source map](https://www.openstreetmap.org/#map=16/31.24189/121.49526) · [Attribution and license](https://www.openstreetmap.org/copyright).

## PHYLACINE 1.2.1 mammal ranges

PHYLACINE (*The Phylogenetic Atlas of Mammal Macroecology*) provides `Current` (IUCN 2016-3 native extant) and counterfactual `Present_natural` 142×360 Behrmann cylindrical equal-area (`EPSG:6933`, ~96.5 km at 30° N/S) range rasters for all 5,831 mammal species that lived since the last interglacial (~130 ka).

| File | URL | SHA-256 |
|---|---|---|
| `data/raw/phylacine/PHYLACINE_1.2.1.zip` (106,362,537 bytes) | https://github.com/MegaPast2Future/PHYLACINE_1.2/releases/download/v1.2.1/PHYLACINE_1.2.1.zip | `6f37526e6b5871d1a24fac5aa868835735359af902e1f555d1d7dfd1c8075e01` |

- **Citations:** Faurby, S., Davis, M., Pedersen, R. Ø., Schowanek, S. D., Antonelli, A., & Svenning, J.C. (2018). *PHYLACINE 1.2: The Phylogenetic Atlas of Mammal Macroecology.* Ecology 99(11):2626, https://doi.org/10.1002/ecy.2443 (Dryad archival v1.2.0: https://doi.org/10.5061/dryad.bp26v20). Updated release v1.2.1: Faurby et al. (2020), https://doi.org/10.5281/zenodo.3690867 (GitHub companion: https://github.com/MegaPast2Future/PHYLACINE_1.2). Underlying distributions: IUCN (2016) Red List Version 2016-3 and Faurby & Svenning (2015a).
- **Why v1.2.1 via GitHub Releases:** Dryad's archival v1.2.0 download endpoints returned HTTP 401/403 on automated requests; v1.2.1 is the official updated release fixing range errors (including `Ceratotherium_simum`, `Diceros_bicornis`, and North American mammals) and matches Zenodo record `10.5281/zenodo.3690867` byte-for-byte (MD5 `3add4a5ec5954754e7bc1bad0b044f1c`).
- **Licence:** CC0 1.0.
- **Baked output:** `data/ecology/phylacine_ranges.bin` (10,851 bytes, zstd-compressed `TFP1` bitmask atlas of 56 mammal groups / 101 species, compiled in via `include_bytes!`; see [`ecology/README.md`](ecology/README.md#phylacine-121-mammal-ranges)). Built with [`tools/bakers/bake_phylacine_ranges.py`](../tools/bakers/bake_phylacine_ranges.py).

## Macrostrat global bedrock geology

[Macrostrat](https://macrostrat.org/) provides harmonized geological map polygons (lithology, carbonate presence, and stratigraphic age) via vector tiles at `https://tiles.macrostrat.org/carto/{z}/{x}/{y}.mvt`. Time Fly snapshots all 64 zoom-3 (`z=3`) tiles plus the `defs/sources` metadata endpoint (pinned in [`sources.json`](sources.json) under `tile_snapshots`, rather than `files`, so `timefly-fetch` and the `baked-globe` cache are unaffected).

- **Macrostrat citation:** Peters, S.E., Husson, J.M., & Czaplewski, J. (2018). *Macrostrat: A platform for geological data integration and deep-time Earth crust research.* Geochemistry, Geophysics, Geosystems 19(4):1393–1409, https://doi.org/10.1029/2017GC007185. Licence: CC BY 4.0 (requires citing both Macrostrat and each upstream `source_id` provider).
- **Upstream providers (`source_id`s present in `z=3`):**
  - `2`: Harrison, J.C. et al. (2011). *Geological map of the Arctic*, Geological Survey of Canada Map 2159A (1:5M), https://doi.org/10.4095/287868 (Open Government Licence – Canada; redistributed by Macrostrat under CC BY 4.0).
  - `7`: Garrity, C.P., & Soller, D.R. (2009). *Database of the Geologic Map of North America (GMNA)*, U.S. Geological Survey Data Series 424, https://pubs.usgs.gov/ds/424/ (U.S. Public Domain; redistributed by Macrostrat under CC BY 4.0).
  - `11`: Raymond, O.L., Liu, S., Gallagher, R., Zhang, W., & Highet, L.M. (2012). *Surface Geology of Australia 1:2.5 million scale dataset 2012 edition*, Geoscience Australia, https://pid.geoscience.gov.au/dataset/ga/73140 (CC BY 4.0).
  - `147`: Asch, K. (2003/2005). *The 1:5 Million International Geological Map of Europe and Adjacent Areas (IGME 5000)*, Geologisches Jahrbuch SA 3, BGR Hannover, https://services.bgr.de/geologie/igme5000 (BGR IGME 5000 attribution terms; redistributed by Macrostrat under CC BY 4.0).
  - `154`: Chorlton, L.B. (2007). *Generalized geology of the world: bedrock domains and major faults in GIS format*, Geological Survey of Canada Open File 5529, https://doi.org/10.4095/223767 (Open Government Licence – Canada; global `scale=tiny` fallback).
  - `190`: Thiéblemont, D. (ed.) (2016). *Geological Map of Africa at 1:10M scale (3rd edition)*, CGMW and BRGM, https://ccgm.org/ (distributed by Macrostrat under CC BY 4.0; upstream CGMW-BRGM WMS notes non-commercial use. Kept in the separate baked table `data/terrain/bedrock.bin`).
  - `1087`: Gómez, J., Schobbenhaus, C., & Montes, N.E. (compilers) (2019). *Geological Map of South America 2019, scale 1:5,000,000*, CGMW / SGC / CPRM-SGB, https://doi.org/10.32685/10.143.2019.929 (CC BY 4.0).
- **Baked output:** `data/terrain/bedrock.bin` (90,279 bytes, SHA-256 `c1d610a2bd0281ddea630c67cf9b0bbaa4a1bf38a0d950af2d4a7996f0551540`), a zstd-compressed `TFB1` 0.25° global equirectangular grid (1440 × 720, 1 byte/cell: bits `0..=3` lithology, bit `4` carbonate flag, bits `5..=7` dominant stratigraphic age band; 526 ice-sheet polygons cleared). Built with [`tools/bakers/bake_bedrock.py`](../tools/bakers/bake_bedrock.py) (`--update-sources` / `--verify-pins`), read by `timefly_core::region::bedrock`, and used as a fallback behind `data/terrain/strata.json` (10 curated canyons) and alongside the 18 curated districts in `timefly_core::voxel::karst::AREAS`.

## Forager camps and traditional house audit (D-PLACE)

[D-PLACE](https://github.com/D-PLACE) provides standardized CLDF tables for Binford's hunter-gatherer dataset (`dplace-dataset-binford` v3.3, commit `62827a777dd87af4ee13b67447384ccf3ae73eef`) and the Ethnographic Atlas (`dplace-dataset-ea` v3.3, commit `ec0d0b8b40c6ef1e85e5f0d4de24a34cd2375599`). Both are pinned in [`sources.json`](sources.json) under `dataset_snapshots` (rather than `files`, so `timefly-fetch` and the `baked-globe` cache key are unaffected).

| File | URL | Bytes | SHA-256 |
|---|---|---:|---|
| `data/raw/dplace/binford/societies.csv` | https://raw.githubusercontent.com/D-PLACE/dplace-dataset-binford/v3.3/cldf/societies.csv | 55,288 | `60872533ec5fd3586bfc46c64033fe32faac1ff82b38aad4fee5cf764d62e35c` |
| `data/raw/dplace/binford/variables.csv` | https://raw.githubusercontent.com/D-PLACE/dplace-dataset-binford/v3.3/cldf/variables.csv | 15,037 | `fa57393f6c2bac5afb202a839275d0d6721463262f40ae6391da8d60e0e06460` |
| `data/raw/dplace/binford/codes.csv` | https://raw.githubusercontent.com/D-PLACE/dplace-dataset-binford/v3.3/cldf/codes.csv | 8,283 | `7d547a1de6577815668a30482c8fe6219aa85b9ca637c37b40235a14962f6f7d` |
| `data/raw/dplace/binford/data.csv` | https://raw.githubusercontent.com/D-PLACE/dplace-dataset-binford/v3.3/cldf/data.csv | 1,224,790 | `856511f78c8cd9c968fac65a5046ec5c6acac4d77a00942277aa87a08b9f6c56` |
| `data/raw/dplace/ea/societies.csv` | https://raw.githubusercontent.com/D-PLACE/dplace-dataset-ea/v3.3/cldf/societies.csv | 172,083 | `74912ee53ec45319534f04b9b61948d6ee31b3171c74fed9115464cf09c952af` |
| `data/raw/dplace/ea/variables.csv` | https://raw.githubusercontent.com/D-PLACE/dplace-dataset-ea/v3.3/cldf/variables.csv | 30,030 | `556fc8df96e4127d7608a02e18f19c641539b5e30fc91fa9c4ba9d824178c018` |
| `data/raw/dplace/ea/codes.csv` | https://raw.githubusercontent.com/D-PLACE/dplace-dataset-ea/v3.3/cldf/codes.csv | 82,138 | `48e26b99a563fd6086685805162f0c972b097ddb463ca6d2e5af564de74bee6f` |
| `data/raw/dplace/ea/data.csv` | https://raw.githubusercontent.com/D-PLACE/dplace-dataset-ea/v3.3/cldf/data.csv | 13,889,550 | `13485652f24cb6a0e835feaeccad49f6272b3e353fb1d909810041b5404ccd44` |

- **Citations:**
  - Kirby, K.R., Gray, R.D., Greenhill, S.J., Jordan, F.M., Gomes-Ng, S., Bibiko, H.-J., Blasi, D.E., Botero, C.A., Bowern, C., Ember, C.R., Leehr, D., Low, B.S., McCarter, J., Divale, W., & Gavin, M.C. (2016). *D-PLACE: A global database of cultural, linguistic and environmental diversity.* PLOS ONE 11(7): e0158391, https://doi.org/10.1371/journal.pone.0158391.
  - Binford, L.R. (2001). *Constructing Frames of Reference: An Analytical Method for Archaeological Theory Building Using Hunter-Gatherer and Environmental Data Sets.* University of California Press. (`dplace-dataset-binford` v3.3).
  - Murdock, G.P., Textor, R., Barry, H. III, White, D.R., Gray, J.P., & Divale, W.T. (1999). *Ethnographic Atlas.* World Cultures 10:24–136; Gray, J.P. (1999). *A corrected Ethnographic Atlas.* World Cultures 10:24–85. (`dplace-dataset-ea` v3.3).
  - Beck, H.E., McVicar, T.R., Vergopolan, N., Berg, A., Lutsko, N.J., Dufour, A., Zeng, Z., Jiang, X., van Dijk, A.I.J.M., & Miralles, D.G. (2023). *High-resolution (1 km) Köppen-Geiger maps for 1901–2099 based on constrained CMIP6 projections.* Scientific Data 10, 724 (`1901_1930/koppen_geiger_0p1.tif` from the pinned archive).
- **Licence and separation:** Both D-PLACE datasets are **CC BY-NC 4.0** (https://creativecommons.org/licenses/by-nc/4.0/, non-commercial use only). Derived data stays strictly in its own separate files — [`culture/forager_camps.json`](culture/forager_camps.json) (4,844 bytes, SHA-256 `1d2089139fa31939a25f1204a614736e8a08cc31e3d4735d1acfab4a41f4a266`, listed in [`fetched_tables.txt`](fetched_tables.txt)) and the audit report [`docs/testing/m5/dplace-house-audit.md`](../docs/testing/m5/dplace-house-audit.md) — loaded by `timefly_core::settlement::foragers`. Core table rules in `coverage.rs`, `families.rs`, `contact.json`, and `kits.json` remain hand-written architectural rules cited to standard literature.
- **Caveats:**
  - Binford's dataset records mostly 19th- and 20th-century societies, many displaced onto marginal land; values are a guide for earlier foragers rather than a direct prehistoric record.
  - Geographic coverage is heavily weighted toward North America and Australia, with sparse coverage in Europe, China, and the Near East; biome medians generalize globally better than nearest-neighbour lookup.
  - Filtered to mobile bands (`B009 == Mobile`, `n = 236`) so sedentary plank-village and acorn-village complexes do not inflate pre-farming camp densities; `ColdDesert` pools Köppen `BWh` + `BWk`, and `IceCap`/`Alpine` inherit `Tundra`.
  - D-PLACE `binford/variables.csv` mislabels `B022` and `B024` descriptions as "mean household size"; their numeric values actually equal `GRP1/HH` (median 2.56) and `GRP2/HH` (median 7.35), i.e. households per small and aggregated camp.
  - Built with [`tools/bakers/bake_dplace.py`](../tools/bakers/bake_dplace.py) (tested by [`tools/bakers/test_bake_dplace.py`](../tools/bakers/test_bake_dplace.py)).

## Modern farm crops and livestock (FAO CROPGRIDS & ESSD AGLW)

Both modern farmland share grids are pinned under `dataset_snapshots` in [`sources.json`](sources.json) (not `files`, so `timefly-fetch` and the `baked-globe` cache key stay unaffected) and listed in [`fetched_tables.txt`](fetched_tables.txt) (not `globe_tables.txt`, so web builds fetch them lazily after the globe appears). Built with [`tools/bakers/bake_farmland.py`](../tools/bakers/bake_farmland.py) and tested by [`tools/bakers/test_bake_farmland.py`](../tools/bakers/test_bake_farmland.py).

- **Why CROPGRIDS instead of EarthStat:** `http://www.earthstat.org/harvested-area-yield-175-crops/` lists CC BY 4.0 for Monfreda et al. (2008, circa 2000), but all individual S3 download URLs (`s3.us-east-2.amazonaws.com/earthstatdata/...`) returned HTTP 404. FAO's official **CROPGRIDS 2020** release (`CG-CA` physical crop area GeoTIFFs on Google Cloud Storage) is its circa-2020 successor, licensed **CC BY 4.0**, with HTTP 200 direct downloads.
- **Why ESSD AGLW 1961–2021 for GLW4:** Harvard Dataverse GLW4 endpoints returned HTTP 403 to automated requests. Zenodo record `10.5281/zenodo.17128483` (`LivestockMap.zip`, 7,377,312,937 bytes, MD5 `a6042583181b6715f201618498cb61c1`) hosts **AGLW 1961–2021** (CC BY 4.0), which is recalibrated directly against **FAO GLW4 (2020)** subnational distributions and supports HTTP `206` Range extraction of only the 21 GeoTIFFs for `1974`, `1991`, and `2021`.
- **Crops citation:** Tang, F. H. M., Nguyen, T. H., Conchedda, G., Casse, L., Tubiello, F. N., & Maggi, F. (2024). *CROPGRIDS: a global geo-referenced dataset of 173 crops.* Scientific Data 11, 413, https://doi.org/10.1038/s41597-024-03247-7; FAO (2025), *Embedding CROPGRIDS into FAO geodata platforms*, https://doi.org/10.4060/cd6325en. Licence: CC BY 4.0.
- **Livestock citation:** Du, C., Li, Y., Lin, J., Liu, X., & Zhu, Y. (2025). *Annual global gridded livestock mapping from 1961 to 2021.* Earth System Science Data 17, 5543–5556, https://doi.org/10.5194/essd-17-5543-2025; Zenodo archive https://doi.org/10.5281/zenodo.17128483. Licence: CC BY 4.0.
- **Baked outputs:**
  - `data/ecology/crops_grid.bin` (**45,397 bytes**, SHA-256 `0dc1f6fb45e6ff51dabdbf93711526246a56737e540104ee61c788f267e43efe`): zstd-compressed `TFCR` 0.5° global equirectangular grid (720 × 360, 24,161 active cells ≥ 5 km²), channel-planar `[Wheat, Corn, Rice]` percentages summing to 100 (`Wheat` sums `WHEAT`, `BARLEY`, `OATS`, `RYE`, `TRITICALE`, `MILLET`, `SORGHUM`). Read by `timefly_core::landuse::crops_grid` from `1980 CE` onward behind blooming crops and orchards so `terrain.wesl` parity is preserved.
  - `data/ecology/livestock_grid.bin` (**435,906 bytes**, SHA-256 `1385bb7b7339fa5377a15785f9cc01de552b4180a775d3ea6f1ed00904d2b6cf`): zstd-compressed `TFLV` 0.5° global equirectangular grid (720 × 360, 3 epochs: `1974` = 40,560 active cells, `1991` = 40,746, `2021` = 52,639 ≥ 0.05 LU/km²), epoch-major channel-planar `[Cattle, Buffalo, Horse, Sheep, Goat, Pig, Chicken]` percentages weighted by FAO TLU / outdoor-pen factors (`Cattle=1.0`, `Buffalo=1.0`, `Horse=0.8`, `Pig=0.25`, `Sheep=0.15`, `Goat=0.15`, `Chicken=0.005`). Read by `timefly_core::settlement::livestock_grid` from `1961 CE` onward through `farms::herd_mix`, preserving polar exclusions, `contact.json` / `frontier::settled` gating, South Asian `Zebu` vs East African `Cattle`+`Zebu` splits, and Andean `Llama` shares.

