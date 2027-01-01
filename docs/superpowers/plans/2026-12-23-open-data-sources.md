# Open data collections intake and integration

**Plan · 23 December 2026** · [Design and milestone order](../specs/2026-11-21-time-fly-design.md) · [Architecture](../../../ARCHITECTURE.md) · [Data catalogue](../../../data/README.md)

Time Fly draws its world from reproducible, cited open datasets pinned by checksum or DOI. Beyond the sources already in production (OSM/Overture, OpenHistoricalMap, Natural Earth, Pleiades v4.1, Copernicus/ESA, NOAA NCEI, HYDE 3.3, KK09, Cliopatria, Freesound) and the 16 Kaggle-sourced dataset issues already queued on GitHub, six broad open-data ecosystems carry high-signal geospatial, historical, paleontological, marine, audio and cultural datasets with cleaner provenance and licences.

## Outcome and coordination

Every task below integrates or systematically surveys one open-data collection family, producing pure, reproducible bakes and tables wired into Time Fly's existing contexts:

- **Coordinate with work already tracked or merged.** Do not duplicate the 16 Kaggle dataset issues already filed by `adsouza` ([#974](https://github.com/adsouza/time-fly/issues/974)–[#989](https://github.com/adsouza/time-fly/issues/989)), nor [#962](https://github.com/adsouza/time-fly/issues/962) (Amsterdam *Below the Surface*), [#963](https://github.com/adsouza/time-fly/issues/963) (OxREP ancient shipwrecks) or [#965](https://github.com/adsouza/time-fly/issues/965) (medieval monasteries). Build directly on recently merged work: [#972](https://github.com/adsouza/time-fly/pull/972) (underwater seabed), [#990](https://github.com/adsouza/time-fly/pull/990) (Pacific walrus haulouts from USGS ScienceBase, [#966](https://github.com/adsouza/time-fly/issues/966)), [#973](https://github.com/adsouza/time-fly/pull/973) (historical lighthouses of England and Wales) and [#993](https://github.com/adsouza/time-fly/pull/993) (underwater dragonfly-nymph mode).
- **Licence and provenance gate.** Every ingested source must be **CC0**, **Public Domain**, **CC BY** or **ODbL** (with ODbL stored in a separate database as documented in [data/README.md](../../../data/README.md)). Datasets with non-commercial terms (**CC BY-NC**, or **CC BY-NC-SA** as the lighthouses in [#973](https://github.com/adsouza/time-fly/pull/973) carry) are accepted too, because Time Fly is not a commercial project (owner, 23 December 2026): keep each in its own separate database under its own licence, marked non-commercial and credited. Share-alike data (**CC BY-SA**) is accepted on the same footing (owner, 31 December 2026): keep each dataset, and anything adapted from it, in its own separate database under its own licence, credited. Never ingest **ND** material. Recorded sounds and instrument samples keep their stricter rule in [data/sounds/README.md](../../../data/sounds/README.md): never NC, ND or SA. Pin every downloaded archive or API export by SHA-256 or DOI in [data/sources.json](../../../data/sources.json) (or record per-file provenance and licence in [data/sounds/manifest.json](../../../data/sounds/manifest.json) / [data/landmarks/paintings.json](../../../data/landmarks/paintings.json)), update [crates/timefly/assets/credits.txt](../../../crates/timefly/assets/credits.txt) and [data/README.md](../../../data/README.md), and leave the slider's `StopCatalog` unchanged unless the owner explicitly approves a change.

## 0. File GitHub issues as `adsouza`

Before beginning any implementation PR in Tracks 1–6, **`adsouza`** (never `polytonyc` or another contributor account) files one `enhancement` issue per task (`T1`–`T23`) on `adsouza/time-fly`:

1. Confirm `gh auth status` reports `adsouza` as the active account before creating anything.
2. Check open issues for duplicates: `gh issue list -R adsouza/time-fly --state open --limit 60` (especially against `#962`, `#963`, `#965` and `#974`–`#989`).
3. File one issue per task (`T1`–`T23`) using Time Fly's standard issue shape (`Dataset`, `How the game could use it`, `Check first`, `Licence`, `Citation`):

   ```sh
   gh issue create -R adsouza/time-fly \
     --label enhancement \
     --title "<Proposed issue title from the table below>" \
     --body "<Summary, Dataset URL, How the game could use it, Check first checklist, Licence, Citation>"
   ```

4. Record each created `#NNN` link in the **Issue** column of the table below via a small docs commit before opening implementation PRs.

### Task and issue tracking table

| Task | Issue | Proposed issue title | Source collection / dataset | Target files / subsystem | Licence | Coordinates with |
|---|---|---|---|---|---|---|
| T1 | - [x] [#1009](https://github.com/adsouza/time-fly/issues/1009) | Upgrade late-Quaternary and modern mammal ranges from PHYLACINE 1.2 | [PHYLACINE 1.2 (Dryad)](https://datadryad.org/dataset/doi:10.5061/dryad.bp26v20) | [data/ecology/animals.json](../../../data/ecology/animals.json), [crates/timefly_core/src/fauna/ranges.rs](../../../crates/timefly_core/src/fauna/ranges.rs) | CC0 | [#981](https://github.com/adsouza/time-fly/issues/981) (GBIF/BioTIME) |
| T2 | - [ ] TBD | Survey Dryad CC0 archive for paleoecology, ecology and archaeology tables | [Dryad](https://datadryad.org/) | [data/ecology/](../../../data/ecology/), [data/culture/sites/](../../../data/culture/sites/) | CC0 | T1, [#980](https://github.com/adsouza/time-fly/issues/980), [#981](https://github.com/adsouza/time-fly/issues/981) |
| T3 | - [ ] TBD | Mine PANGAEA for paleovegetation, tephra, glaciers, sea ice and hydrothermal vents | [PANGAEA](https://www.pangaea.de/) | [data/ecology/](../../../data/ecology/), [data/volcanoes/](../../../data/volcanoes/), [crates/timefly_core/src/maritime/sea_ice/](../../../crates/timefly_core/src/maritime/sea_ice/), underwater mode | Predominantly CC BY (verify per record) | [#993](https://github.com/adsouza/time-fly/pull/993), existing KK09 |
| T4 | - [ ] TBD | Sweep Scientific Data and ESSD for global spatial-temporal grids | [Nature *Scientific Data*](https://www.nature.com/sdata/), [ESSD](https://www.earth-system-science-data.net/) | [data/ecology/livestock.json](../../../data/ecology/livestock.json), [data/hydrology/](../../../data/hydrology/), [data/sources.json](../../../data/sources.json) | CC BY / CC0 (verify per paper) | T16, existing Reba/Beyer/Beck/HYDE |
| T5 | - [ ] TBD | Mine Zenodo and Harvard Dataverse for DOI-pinned historical GIS datasets | [Zenodo](https://zenodo.org/), [Harvard Dataverse](https://dataverse.harvard.edu/) | [data/railways/](../../../data/railways/), [data/landmarks/](../../../data/landmarks/), [data/culture/ports.json](../../../data/culture/ports.json), [data/culture/maritime.json](../../../data/culture/maritime.json) | Verify per record (CC0 / CC BY / NC) | [#975](https://github.com/adsouza/time-fly/issues/975), [#983](https://github.com/adsouza/time-fly/issues/983), [#984](https://github.com/adsouza/time-fly/issues/984) |
| T6 | - [ ] TBD | Import Roman Empire roads (~150 CE) from Itiner-e | [Itiner-e](https://itiner-e.org/) | [data/roads/historical/](../../../data/roads/historical/) | Verify exact CC terms on release (CC BY or NC; confirm no ND) | Existing OHM roads |
| T7 | - [ ] TBD | Refine human arrival and early Holocene occupation using XRONOS / c14bazAAR | [XRONOS](https://xronos.ch/), [c14bazAAR](https://docs.ropensci.org/c14bazAAR/) | [data/culture/human_arrival_outlines.json](../../../data/culture/human_arrival_outlines.json), [data/culture/sites/](../../../data/culture/sites/) | CC BY 4.0 (verify constituent DBs) | [#975](https://github.com/adsouza/time-fly/issues/975) |
| T8 | - [ ] TBD | Ingest non-Mediterranean historical places from World Historical Gazetteer | [World Historical Gazetteer](https://whgazetteer.org/public_data/) | [data/culture/sites/](../../../data/culture/sites/), historical place-name lookups | Verify per constituent dataset | Existing Pleiades v4.1 |
| T9 | - [ ] TBD | Integrate Harvard CHGIS for Chinese capitals, county seats, coasts and river shifts | [Harvard CHGIS](https://chgis.fas.harvard.edu/) | [data/culture/sites/](../../../data/culture/sites/), [data/hydrology/rivers_past.json](../../../data/hydrology/rivers_past.json), [data/culture/political/china-provinces.json](../../../data/culture/political/china-provinces.json) | Verify CHGIS terms (NC accepted; confirm no ND) | Existing China provinces & Grand Canal |
| T10 | - [x] [#1018](https://github.com/adsouza/time-fly/issues/1018) | Expand existing Cliopatria empire coverage beyond the 26 curated caption groups | [Cliopatria (Seshat)](https://github.com/Seshat-Global-History-Databank/cliopatria) | [tools/bakers/bake_empires.py](../../../tools/bakers/bake_empires.py), [data/culture/political/empires.json](../../../data/culture/political/empires.json), [crates/timefly_core/src/culture/empires.rs](../../../crates/timefly_core/src/culture/empires.rs) | CC BY 4.0 (polity shapes; keep CC BY-SA Seshat attributes separate) | Existing OHM political borders |
| T11 | - [ ] TBD | Mine open-archaeo and major open archaeological repositories | [open-archaeo](https://open-archaeo.info/tags/datasets/), [tDAR](https://core.tdar.org/), [Open Context](https://opencontext.org/), [UK ADS](https://archaeologydataservice.ac.uk/), [ARIADNE](https://portal.ariadne-infrastructure.eu/) | [data/culture/sites/](../../../data/culture/sites/), [data/landmarks/stadiums.json](../../../data/landmarks/stadiums.json), [data/ecology/animals.json](../../../data/ecology/animals.json) | Verify per dataset (NC accepted, e.g. AWMC; exclude ND) | [#962](https://github.com/adsouza/time-fly/issues/962), [#963](https://github.com/adsouza/time-fly/issues/963), [#965](https://github.com/adsouza/time-fly/issues/965) |
| T12 | - [ ] TBD | Generalize bedrock strata and karst geology worldwide using Macrostrat | [Macrostrat](https://macrostrat.org/) | [data/terrain/strata.json](../../../data/terrain/strata.json), [crates/timefly_core/src/voxel/karst.rs](../../../crates/timefly_core/src/voxel/karst.rs) | CC BY 4.0 | Existing 10-canyon strata table |
| T13 | - [ ] TBD | Refine Ice Age megafauna and Holocene biome transitions using Neotoma | [Neotoma Paleoecology Database](https://www.neotomadb.org/) | [data/ecology/animals.json](../../../data/ecology/animals.json), paleovegetation / biome lookups | CC BY 4.0 | T1, [#980](https://github.com/adsouza/time-fly/issues/980) (PBDB) |
| T14 | - [ ] TBD | Import glacier outlines, ice shelves and historical sea ice from NSIDC (RGI / GLIMS) | [NSIDC](https://nsidc.org/) (RGI / GLIMS) | Regional glacier masks, [crates/timefly_core/src/maritime/sea_ice/](../../../crates/timefly_core/src/maritime/sea_ice/) | Verify per product (RGI / GLIMS open terms) | Existing ICE-6G_C ice sheets |
| T15 | - [ ] TBD | Mine USGS ScienceBase for colonies, karst, geothermal basins and historic mines | [USGS ScienceBase](https://www.sciencebase.gov/) | [data/ecology/animals.json](../../../data/ecology/animals.json), [tools/bakers/bake_geyser_basins.py](../../../tools/bakers/bake_geyser_basins.py), [data/landmarks/](../../../data/landmarks/) | US Public Domain (verify per record) | [#966](https://github.com/adsouza/time-fly/issues/966) / [#990](https://github.com/adsouza/time-fly/pull/990) |
| T16 | - [ ] TBD | Upgrade farm crop and livestock distributions using FAO GLW4 and EarthStat | [FAO GLW4](https://www.fao.org/livestock-systems/global-distributions/en/), [EarthStat](http://www.earthstat.org/) | [data/ecology/crops.json](../../../data/ecology/crops.json), [data/ecology/livestock.json](../../../data/ecology/livestock.json), [crates/timefly_core/src/settlement/farms.rs](../../../crates/timefly_core/src/settlement/farms.rs) | CC BY 4.0 (GLW4); verify EarthStat terms | T4 (ESSD 1961–2021 livestock) |
| T17 | - [ ] TBD | Ground marine wildlife and migration corridors in OBIS and Movebank | [OBIS](https://obis.org/), [Movebank](https://www.movebank.org/) | [crates/timefly_core/src/maritime/wildlife.rs](../../../crates/timefly_core/src/maritime/wildlife.rs), underwater mode | Mixed per dataset — CC0 / CC BY / CC BY-NC | [#981](https://github.com/adsouza/time-fly/issues/981), [#982](https://github.com/adsouza/time-fly/issues/982), [#993](https://github.com/adsouza/time-fly/pull/993) |
| T18 | - [ ] TBD | Add marine habitats, reefs, kelp, seamounts, wrecks and AIS lanes from EMODnet and UNEP-WCMC | [EMODnet](https://emodnet.ec.europa.eu/), [UNEP-WCMC Ocean Data Viewer](https://data.unep-wcmc.org/) | [data/culture/maritime.json](../../../data/culture/maritime.json), seabed & underwater habitats | CC BY 4.0 (EMODnet); verify per UNEP-WCMC layer | [#963](https://github.com/adsouza/time-fly/issues/963), [#972](https://github.com/adsouza/time-fly/pull/972), [#982](https://github.com/adsouza/time-fly/issues/982), [#993](https://github.com/adsouza/time-fly/pull/993) |
| T19 | - [ ] TBD | Audit Source Cooperative, AWS Open Data and GEE catalog for primary hydrology and built rasters | [Source Cooperative](https://source.coop/), [AWS Open Data](https://registry.opendata.aws/), [GEE Data Catalog](https://developers.google.com/earth-engine/datasets) | [data/hydrology/](../../../data/hydrology/), [data/landuse/](../../../data/landuse/), [data/buildings/](../../../data/buildings/) | Verify per upstream dataset | Existing AWS Meta/WRI & Copernicus |
| T20 | - [ ] TBD | Fill missing car-free town speech languages (Persian, Burmese, Hausa, Luo) from Google FLEURS and OpenSLR | [Google FLEURS (Hugging Face)](https://huggingface.co/datasets/google/fleurs), [OpenSLR](https://openslr.org/) | [data/sounds/manifest.json](../../../data/sounds/manifest.json), [data/sounds/README.md](../../../data/sounds/README.md), `audio::streets` | CC BY 4.0 (FLEURS); verify per OpenSLR corpus | [#987](https://github.com/adsouza/time-fly/issues/987) (Common Voice CC0) |
| T21 | - [ ] TBD | Source CC0/CC BY samples for missing orchestra instruments (sitar, koto, oud, erhu, gamelan) | [FreePats](https://freepats.zenvoid.org/), [Musical Artifacts](https://musical-artifacts.com/) | [tools/music/build_instruments.py](../../../tools/music/build_instruments.py), [crates/timefly_score/data/instruments.json](../../../crates/timefly_score/data/instruments.json), [data/sounds/manifest.json](../../../data/sounds/manifest.json) | CC0 / CC BY only (never NC/ND/SA) | Existing VSCO 2 CE / VCSL orchestra |
| T22 | - [ ] TBD | Curate CC0 artwork from The Met, Smithsonian and Rijksmuseum for enterable interiors | [The Met Open Access](https://github.com/metmuseum/openaccess), [Smithsonian Open Access](https://www.si.edu/openaccess), [Rijksmuseum Open Data](https://data.rijksmuseum.nl/) | [data/landmarks/paintings.json](../../../data/landmarks/paintings.json), [crates/timefly_landmarks/src/world/city/amsterdam.rs](../../../crates/timefly_landmarks/src/world/city/amsterdam.rs) | CC0 / Public Domain | Existing Sistine Chapel paintings |
| T23 | - [ ] TBD | Document repeatable intake checklist for Google Dataset Search and national open portals | [Google Dataset Search](https://datasetsearch.research.google.com/), [data.europa.eu](https://data.europa.eu/), [data.gov](https://data.gov/), [data.gov.uk](https://www.data.gov.uk/), [open.canada.ca](https://open.canada.ca/) | [data/README.md](../../../data/README.md), [data/sources.json](../../../data/sources.json) | Public Domain / OGL / CC BY | Existing Dutch PDOK & UK EA LiDAR |

## 1. Open science repositories and data journals

### T1. PHYLACINE 1.2 mammal ranges (Dryad)

- **Source:** [PHYLACINE 1.2: The Phylogenetic Atlas of Mammal Macroecology](https://datadryad.org/dataset/doi:10.5061/dryad.bp26v20) (Dryad, DOI `10.5061/dryad.bp26v20`; [GitHub companion](https://github.com/MegaPast2Future/PHYLACINE_1.2)).
- **Data:** `Current` and counterfactual `Present_natural` 96.5 km Behrmann-projection range rasters plus trait metadata (`body mass`, diet, habit, island endemicity) for all 5,831 mammal species that lived across the last ~130,000 years—including woolly mammoths, ground sloths, sabre-toothed cats and pre-extirpation ranges of lions, tigers and bison.
- **Integration:** Replace or cross-check the coarse hand-kept boxes in [data/ecology/animals.json](../../../data/ecology/animals.json) and [crates/timefly_core/src/fauna/ranges.rs](../../../crates/timefly_core/src/fauna/ranges.rs). Use `Present_natural` for pre-industrial/late-Quaternary stops (with regional extinction cutoffs retained from [data/ecology/README.md](../../../data/ecology/README.md)) and blend toward `Current` for 1991 and Present. Coordinate with [#981](https://github.com/adsouza/time-fly/issues/981) (GBIF/BioTIME) so modern mammals are reconciled once.
- **Check first:** Pin the Dryad archive DOI and checksum in [data/sources.json](../../../data/sources.json); verify Behrmann-to-WGS84 reprojection onto Time Fly's range lookup format; check taxonomy synonymy against Time Fly's species enums and credit Faurby et al. in [crates/timefly/assets/credits.txt](../../../crates/timefly/assets/credits.txt).
- **Licence:** CC0 (Dryad requires CC0 waivers on all published datasets).

### T2. Dryad CC0 archive sweep

- **Source:** [Dryad](https://datadryad.org/).
- **Integration:** Run targeted keyword searches across paleoecology, megafauna extinction dates, ancient settlements, marine mammals, island biodiversity and crop domestication. Promote concrete candidates into their own scoped issues and PRs feeding [data/ecology/](../../../data/ecology/) or [data/culture/sites/](../../../data/culture/sites/).
- **Check first:** Confirm each selected dataset contains no third-party files carved out from Dryad's CC0 waiver and carries usable coordinates and dates before pinning.
- **Licence:** CC0.

### T3. PANGAEA earth-science archive

- **Source:** [PANGAEA](https://www.pangaea.de/) (already used for KK09 European land-cover clearance, DOI `10.1594/PANGAEA.893758`).
- **Integration:** Survey PANGAEA for global paleovegetation/pollen syntheses, paleoglaciation extents, volcanic tephra layers (enriching [data/volcanoes/](../../../data/volcanoes/)), historical sea-ice reconstructions ([crates/timefly_core/src/maritime/sea_ice/](../../../crates/timefly_core/src/maritime/sea_ice/)) and deep-sea hydrothermal vent sites (a natural deep-sea landmark/phenomenon for underwater mode, [#993](https://github.com/adsouza/time-fly/pull/993)).
- **Check first:** Filter to CC BY / CC0 / CC BY-NC entries (skip any embargoed records); pin DOI and file SHA-256 in [data/sources.json](../../../data/sources.json).
- **Licence:** Predominantly CC BY; verify per dataset.

### T4. Nature *Scientific Data* and ESSD journal sweeps

- **Source:** [Nature *Scientific Data*](https://www.nature.com/sdata/) and [Earth System Science Data (ESSD)](https://www.earth-system-science-data.net/)—the same open-access journals behind Time Fly's existing Reba et al., Beyer et al., Beck et al. and HYDE 3.3 inputs.
- **Integration:** Prioritize ESSD's annual global gridded livestock series (1961–2021, complementing T16 for the 1991 and Present stops) alongside recent global river-width, reservoir, wetland, glacier and land-use reconstructions.
- **Check first:** Confirm each paper's underlying data repository DOI and licence (normally CC BY 4.0); avoid datasets that only update modern years without improving existing ETOPO/GHSL/HYDE resolution.
- **Licence:** CC BY / CC0 (verify per dataset repository).

### T5. Zenodo and Harvard Dataverse historical GIS sweep

- **Source:** [Zenodo](https://zenodo.org/) and [Harvard Dataverse](https://dataverse.harvard.edu/).
- **Integration:** Search for permanent-DOI historical GIS supplements covering historic railways ([data/railways/](../../../data/railways/)), pre-modern canals, ports ([data/culture/ports.json](../../../data/culture/ports.json)), overland trade routes (Silk Road, trans-Saharan, Inca road network), maritime routes ([data/culture/maritime.json](../../../data/culture/maritime.json)) and regional archaeological gazetteers.
- **Check first:** Verify coordinate accuracy, dating precision and redistribution licence on every candidate; coordinate with [#975](https://github.com/adsouza/time-fly/issues/975), [#983](https://github.com/adsouza/time-fly/issues/983) and [#984](https://github.com/adsouza/time-fly/issues/984).
- **Licence:** Verify per record; accept CC0 / CC BY, or ODbL / NC (each in a separate DB), only.

## 2. Archaeology, ancient worlds and historical geography

### T6. Itiner-e Roman Empire roads

- **Source:** [Itiner-e](https://itiner-e.org/) (high-resolution open dataset of Roman Empire roads ~150 CE, de Soto et al. 2025, *Scientific Data* / Zenodo).
- **Integration:** Bake Roman major and secondary road segments into a dated layer under [data/roads/historical/](../../../data/roads/historical/) so Roman-era stops draw accurate imperial highways alongside existing OpenHistoricalMap roads, avoiding overlap with OHM segments via spatial matching.
- **Check first:** Verify the exact CC licence of the static v2024/latest release (NC is accepted in a separate database; confirm no ND restriction); handle certainty classes (`certain` vs `conjectured` segments) and bridge/river crossings against [data/hydrology/](../../../data/hydrology/); confirm start/end dates do not project Roman roads into pre-Roman or modern stops indiscriminately.
- **Licence:** Verify exact Creative Commons terms on Itiner-e's release page and paper before pinning.

### T7. XRONOS / c14bazAAR radiocarbon chronologies

- **Source:** [XRONOS](https://xronos.ch/) (350,000+ radiocarbon dates across 75,000 sites worldwide, CC BY 4.0) and [c14bazAAR](https://docs.ropensci.org/c14bazAAR/) (standardized aggregator of open radiocarbon compilations).
- **Integration:** Audit and sharpen [data/culture/human_arrival_outlines.json](../../../data/culture/human_arrival_outlines.json) and early Holocene occupation timing/density outside well-known Mediterranean and Indus centres. Cross-check regional farming arrival dates and Neolithic site clusters.
- **Check first:** Check constituent database licences inside `c14bazAAR` before deriving tables (prefer XRONOS's unified CC BY 4.0 export); calibrate BP dates properly to Time Fly's `YearsBp` (years before 2026 CE) and filter out marine-reservoir or low-confidence determinations.
- **Licence:** CC BY 4.0 (XRONOS); verify individual constituent DBs if pulling via `c14bazAAR`.

### T8. World Historical Gazetteer (WHG)

- **Source:** [World Historical Gazetteer](https://whgazetteer.org/public_data/) (47M places / 67M toponyms across scripts and eras, including East Asia, the Islamic world, Africa, the Americas and digitized historical gazetteers such as the 1856 *Gazetteer of the World*).
- **Integration:** Select dated, open-licensed public collections covering regions underrepresented in Pleiades v4.1 ([data/culture/sites/README.md](../../../data/culture/sites/README.md)), importing verified settlements and historical place names into [data/culture/sites/](../../../data/culture/sites/) and regional caption lookups.
- **Check first:** Audit each WHG public dataset's individual licence and geometry quality; deduplicate strictly against Pleiades v4.1, OHM settlements and curated city histories in [data/culture/cities/](../../../data/culture/cities/).
- **Licence:** Verify per WHG constituent dataset.

### T9. Harvard CHGIS (China Historical GIS)

- **Source:** [Harvard CHGIS](https://chgis.fas.harvard.edu/) (Chinese administrative units, capitals, county seats, coastlines and major waterway changes from 222 BCE to 1911 CE).
- **Integration:** Supplement [data/culture/sites/](../../../data/culture/sites/), [data/culture/political/china-provinces.json](../../../data/culture/political/china-provinces.json) and [data/hydrology/rivers_past.json](../../../data/hydrology/rivers_past.json) with dated county-seat settlements, historical coastline positions and Yellow River / Grand Canal course shifts.
- **Check first:** Confirm CHGIS v6 licence terms allow redistribution of derived baked outputs under Time Fly's credits (NC is accepted in a separate database; reject any ND restriction); reconcile place points with OHM settlements and Reba et al. cities so towns are never double-placed.
- **Licence:** Verify current CHGIS terms of use before shipping.

### T10. Expand existing Cliopatria (Seshat) empire coverage

- **Source:** [Cliopatria](https://github.com/Seshat-Global-History-Databank/cliopatria) (1,600+ global political entities from 3400 BCE to 2024 CE; Zenodo DOI `10.5281/zenodo.13363121`).
- **Context:** Time Fly **already integrates Cliopatria** (cited as CC BY 4.0) via [tools/bakers/bake_empires.py](../../../tools/bakers/bake_empires.py), [data/culture/political/empires.json](../../../data/culture/political/empires.json) and [crates/timefly_core/src/culture/empires.rs](../../../crates/timefly_core/src/culture/empires.rs), currently covering 26 curated `GROUPS` (Akkadian through Qing, Aztec and Inca).
- **Integration:** Expand `GROUPS` and the baked `empires.json` grid to cover additional major polities across Sub-Saharan Africa, Southeast Asia, South Asia, East Asia, Europe and the pre-Columbian Americas, filling pre-1500 border and caption gaps where OpenHistoricalMap ([data/culture/political/README.md](../../../data/culture/political/README.md)) is sparse. Measure the compressed size growth of `empires.json` before expanding beyond major states.
- **Check first:** Confirm that Cliopatria's geospatial polity polygons remain CC BY 4.0 and keep any separate Seshat databank variable tables published under CC BY-SA out of `empires.json` (if they are ever used, they go in their own database); resolve border disagreements against existing OHM precedence tests in `empires.rs` and update the pinned Cliopatria release SHA-256.
- **Licence:** CC BY 4.0 (Cliopatria geospatial polygons only; any CC BY-SA Seshat database attributes stay in a separate database).

### T11. open-archaeo and major archaeological repositories

- **Source:** [open-archaeo](https://open-archaeo.info/tags/datasets/) (curated index including Roman amphitheatres, ancient ungulate distributions in Southwest Asia and ancient construction materials) plus [tDAR](https://core.tdar.org/), [Open Context](https://opencontext.org/), [UK Archaeology Data Service (ADS)](https://archaeologydataservice.ac.uk/) and [ARIADNE Portal](https://portal.ariadne-infrastructure.eu/).
- **Integration:** Triage high-value datasets into [data/culture/sites/](../../../data/culture/sites/), [data/landmarks/stadiums.json](../../../data/landmarks/stadiums.json) (e.g. unmodelled Roman amphitheatres) and historical fauna baselines in [data/ecology/animals.json](../../../data/ecology/animals.json). Coordinate with [#962](https://github.com/adsouza/time-fly/issues/962), [#963](https://github.com/adsouza/time-fly/issues/963) and [#965](https://github.com/adsouza/time-fly/issues/965).
- **Check first:** Carefully screen upstream licences—`open-archaeo` indexes some datasets derived from Ancient World Mapping Center shapefiles marked **CC BY-NC**, which are accepted but must stay in a separate database marked non-commercial.
- **Licence:** Verify per individual dataset; NC and SA accepted in separate databases, exclude ND sources.

## 3. Deep-time geology, paleoecology and cryosphere

### T12. Macrostrat global bedrock lithology and strata

- **Source:** [Macrostrat](https://macrostrat.org/) ([tiles](https://tiles.macrostrat.org/) and API v2, CC BY 4.0).
- **Integration:** Generalize [data/terrain/strata.json](../../../data/terrain/strata.json)—currently hand-written for 10 canyons—by baking a compact global lithology, rock-colour and dominant stratigraphic age grid for cliff/canyon rendering worldwide. Use carbonate/limestone lithology polygons to ground karst tower and overhang placement in [crates/timefly_core/src/voxel/karst.rs](../../../crates/timefly_core/src/voxel/karst.rs).
- **Check first:** Macrostrat requires attributing both Macrostrat and each feature's upstream `source_id` citation; pin the extracted API/tile snapshot and checksums in [data/sources.json](../../../data/sources.json); check whether any underlying regional map source carries non-CC-BY restrictions before baking it in.
- **Licence:** CC BY 4.0 (with original `source_id` provider attribution).

### T13. Neotoma Paleoecology Database

- **Source:** [Neotoma Paleoecology Database](https://www.neotomadb.org/) (CC BY 4.0).
- **Integration:** Pull Pleistocene and Holocene fossil pollen and dated vertebrate occurrences to refine Ice Age megafauna extinction/retreat timing in [data/ecology/animals.json](../../../data/ecology/animals.json) and Holocene vegetation shifts alongside Beyer et al. (2020) climate grids. Pairs directly with T1 (PHYLACINE) and [#980](https://github.com/adsouza/time-fly/issues/980) (Paleobiology Database for Mesozoic/Palaeozoic deep time).
- **Check first:** Record Neotoma's required three-level attribution (Neotoma, Constituent Database and primary publications) in [crates/timefly/assets/credits.txt](../../../crates/timefly/assets/credits.txt); respect any sensitive-site coordinate masking.
- **Licence:** CC BY 4.0.

### T14. NSIDC glaciers, ice shelves and sea ice (RGI / GLIMS)

- **Source:** [NSIDC (National Snow & Ice Data Center)](https://nsidc.org/), specifically the **Randolph Glacier Inventory (RGI)**, **GLIMS** glacier outlines and historical sea-ice extent datasets.
- **Integration:** Supplement ICE-6G_C's coarse 1° ice mask at modern and historical stops with crisp alpine and polar glacier outlines, ice shelves and seasonal/historical sea-ice edges in [crates/timefly_core/src/maritime/sea_ice/](../../../crates/timefly_core/src/maritime/sea_ice/).
- **Check first:** Check each NSIDC product's exact citation and redistribution policy; measure baked polygon/mask size against web startup budgets; avoid conflicting with ICE-6G_C coastlines at pre-modern stops (e.g. LGM).
- **Licence:** Verify per NSIDC product (most RGI/GLIMS products are open with citation / CC BY).

### T15. USGS ScienceBase open federal surveys

- **Source:** [USGS ScienceBase](https://www.sciencebase.gov/) (same public-domain catalog that supplied the Pacific Walrus Coastal Haulout Database in [#966](https://github.com/adsouza/time-fly/issues/966) / [#990](https://github.com/adsouza/time-fly/pull/990)).
- **Integration:** Search for structured, geolocated US/global science tables: pinniped haulouts and seabird colonies ([data/ecology/animals.json](../../../data/ecology/animals.json)), cave/karst inventories ([crates/timefly_core/src/voxel/karst.rs](../../../crates/timefly_core/src/voxel/karst.rs)), geothermal basins ([tools/bakers/bake_geyser_basins.py](../../../tools/bakers/bake_geyser_basins.py)) and historical mines ([data/landmarks/](../../../data/landmarks/)).
- **Check first:** Confirm each item is a US federal public-domain release without embedded third-party copyrighted layers; cite authors and DOIs as in [#990](https://github.com/adsouza/time-fly/pull/990).
- **Licence:** US Public Domain (verify per item metadata).

## 4. Cloud-native geospatial, agriculture and marine portals

### T16. FAO GLW4 livestock and EarthStat crops

- **Source:** [FAO Gridded Livestock of the World v4 (GLW4)](https://www.fao.org/livestock-systems/global-distributions/en/) (CC BY 4.0, aligned with 2020 FAOSTAT) and [EarthStat](http://www.earthstat.org/) (175 global gridded crop harvested-area maps).
- **Integration:** Upgrade the broad regional boxes in [data/ecology/crops.json](../../../data/ecology/crops.json) and [data/ecology/livestock.json](../../../data/ecology/livestock.json) (read by [crates/timefly_core/src/settlement/farms.rs](../../../crates/timefly_core/src/settlement/farms.rs)) to coarse gridded shares for modern/recent stops, preserving historical crop and herd spreads (e.g. Columbian Exchange, settler herds) via [data/culture/contact.json](../../../data/culture/contact.json). Coordinate with T4's ESSD 1961–2021 livestock series for 1991.
- **Check first:** Verify EarthStat's current download licence before shipping derived rasters; keep baked crop/livestock grids small enough to compile cleanly or fetch lazily on web.
- **Licence:** CC BY 4.0 (FAO GLW4); verify EarthStat licence terms prior to baking.

### T17. OBIS marine species and Movebank migration tracks

- **Source:** [Ocean Biodiversity Information System (OBIS)](https://obis.org/) (100M+ marine observations) and [Movebank](https://www.movebank.org/) (animal tracking/migration studies).
- **Integration:** Refine whale, dolphin, shark, turtle and pelagic encounter probabilities and depth bands in [crates/timefly_core/src/maritime/wildlife.rs](../../../crates/timefly_core/src/maritime/wildlife.rs) and underwater mode ([#993](https://github.com/adsouza/time-fly/pull/993)). Coordinate with [#981](https://github.com/adsouza/time-fly/issues/981) (GBIF/BioTIME) and [#982](https://github.com/adsouza/time-fly/issues/982) (coral reefs).
- **Check first:** **Per-dataset licence split:** the AWS Open Data snapshot of OBIS lists `CC BY-NC 4.0` at collection level because individual publishers use mixed licences—read each record's licence via the API, keep `CC BY-NC` records in a separate database marked non-commercial, skip records with no stated licence, and treat Movebank studies the same way.
- **Licence:** Mixed per publisher/study — CC0, CC BY 4.0 or CC BY-NC 4.0 (NC in a separate database).

### T18. EMODnet and UNEP-WCMC Ocean Data Viewer

- **Source:** [EMODnet](https://emodnet.ec.europa.eu/) (CC BY 4.0; European seabed habitats, shipwrecks and AIS vessel density) and [UNEP-WCMC Ocean Data Viewer](https://data.unep-wcmc.org/) (global coral reefs, seagrasses, kelp forests and seamounts).
- **Integration:** Build benthic habitat masks complementing the new underwater seabed ([#972](https://github.com/adsouza/time-fly/pull/972)) and underwater nymph mode ([#993](https://github.com/adsouza/time-fly/pull/993)): kelp forests, seagrass meadows, reef flats and seamounts. Use EMODnet's CC BY 4.0 wreck layer to support [#963](https://github.com/adsouza/time-fly/issues/963) (OxREP wrecks) and EMODnet AIS density to calibrate modern European shipping traffic in [data/culture/maritime.json](../../../data/culture/maritime.json).
- **Check first:** Check each UNEP-WCMC layer individually—several forbid commercial redistribution (acceptable here) or redistribution of raw vectors (not acceptable); verify exact terms before baking, and coordinate with [#982](https://github.com/adsouza/time-fly/issues/982) on coral reefs.
- **Licence:** CC BY 4.0 (EMODnet); verify per layer on UNEP-WCMC.

### T19. Source Cooperative, AWS Open Data and Google Earth Engine catalog audit

- **Source:** [Source Cooperative](https://source.coop/) (cloud-native GeoParquet / PMTiles), [Registry of Open Data on AWS](https://registry.opendata.aws/) and [Google Earth Engine Data Catalog](https://developers.google.com/earth-engine/datasets) (used purely as an index to upstream primary downloads, never runtime GEE dependencies).
- **Integration:** Audit high-value open global rasters and partitions: **JRC Global Surface Water** (seasonal/ephemeral lakes and river dynamics for [data/hydrology/](../../../data/hydrology/)), **GRWL** global river widths, **global wetlands**, **Fields of the World** (parcel shapes for [data/landuse/](../../../data/landuse/)) and **VIDA** combined building footprints (where Overture/Google/Microsoft leave gaps in [data/buildings/](../../../data/buildings/)).
- **Check first:** Confirm each upstream source's licence (e.g. JRC Copernicus/CC BY, ODbL kept separate), file size, and SHA-256-pinnable direct HTTP download path.
- **Licence:** Verify per upstream dataset.

## 5. Open audio, languages, instruments and public-domain art

### T20. Google FLEURS and OpenSLR for missing town speech languages

- **Source:** [Google FLEURS](https://huggingface.co/datasets/google/fleurs) (Hugging Face Datasets, CC BY 4.0, 102 languages) and [OpenSLR](https://openslr.org/) (regional speech corpora).
- **Gap filled:** [data/sounds/README.md](../../../data/sounds/README.md) documents that no free, car-free town recording exists for **Persian, Burmese, Hausa, or any Nilo-Saharan or Khoisan language**. FLEURS covers **Persian, Burmese, Hausa and Luo (Nilo-Saharan)**—four of the five missing groups.
- **Integration:** Mix overlapping, distance-filtered CC BY 4.0 multi-speaker segments over a car-free outdoor crowd/footstep bed to produce natural town ambience loops for `audio::streets`, register every clip and author credit in [data/sounds/manifest.json](../../../data/sounds/manifest.json) and [crates/timefly/assets/credits.txt](../../../crates/timefly/assets/credits.txt), and verify OpenSLR for Khoisan or supplementary corpora. Coordinate with [#987](https://github.com/adsouza/time-fly/issues/987) (Mozilla Common Voice CC0).
- **Check first:** Run every candidate segment through the YAMNet vehicle/horn check and window-by-window speech continuity check required by [data/sounds/README.md](../../../data/sounds/README.md); encode mono 44.1 kHz Ogg Vorbis q2.
- **Licence:** CC BY 4.0 (Google FLEURS); verify per corpus on OpenSLR.

### T21. FreePats and Musical Artifacts for missing orchestra instruments

- **Source:** [FreePats](https://freepats.zenvoid.org/) and [Musical Artifacts](https://musical-artifacts.com/).
- **Gap filled:** [data/sounds/README.md](../../../data/sounds/README.md) notes that Versilian Studios' VSCO 2 CE and VCSL libraries lack **sitar, koto, oud, erhu and gamelan**, forcing the game's regional music to borrow nearest-relative instruments.
- **Integration:** Hunt for clean single-note samples or soundfonts under CC0 / CC BY, extract/trim/tune via [tools/music/build_instruments.py](../../../tools/music/build_instruments.py), update [crates/timefly_score/data/instruments.json](../../../crates/timefly_score/data/instruments.json) and log every file in [data/sounds/manifest.json](../../../data/sounds/manifest.json).
- **Check first:** Strictly reject GPL/SA/NC soundfonts (many Musical Artifacts uploads are GPL or CC BY-SA, which fail `audio::manifest::tests` under Time Fly's audio licence rules). Verify pitch/loop points before updating scores.
- **Licence:** CC0 or CC BY only (never NC, ND or SA).

### T22. Museum open-access CC0 artwork for enterable interiors

- **Source:** [The Met Open Access](https://github.com/metmuseum/openaccess) (490k+ CC0 records), [Smithsonian Open Access](https://www.si.edu/openaccess) (CC0 2D/3D assets) and [Rijksmuseum Open Data](https://data.rijksmuseum.nl/) (CC0).
- **Integration:** Expand [data/landmarks/paintings.json](../../../data/landmarks/paintings.json) (currently Sistine Chapel frescoes) to furnish enterable museum, church and palace interiors—starting with the existing Rijksmuseum landmark in [crates/timefly_landmarks/src/world/city/amsterdam.rs](../../../crates/timefly_landmarks/src/world/city/amsterdam.rs). Record title, artist, source URL, `CC0-1.0` / `public-domain` licence and resize/trim edits per existing schema.
- **Check first:** Confirm each selected image is explicitly flagged CC0 / Public Domain (not copyrighted works still under museum licence); cap texture resolution and asset bytes so web downloads stay lean.
- **Licence:** CC0 / Public Domain.

## 6. Cross-portal discovery and national geospatial portals

### T23. Repeatable intake checklist for Google Dataset Search and national portals

- **Source:** [Google Dataset Search](https://datasetsearch.research.google.com/) (with licence filtering) and national open-data portals: [data.europa.eu](https://data.europa.eu/), [data.gov](https://data.gov/), [data.gov.uk](https://www.data.gov.uk/) and [open.canada.ca](https://open.canada.ca/), plus national cadastral/LiDAR/heritage APIs extending the existing Dutch PDOK and UK Environment Agency 1 m LiDAR workflows in [data/README.md](../../../data/README.md).
- **Integration:** Add a concise source-intake section to [data/README.md](../../../data/README.md) documenting how new candidate datasets are vetted (licence check, checksum/DOI pin in [data/sources.json](../../../data/sources.json), separate DB for ODbL, duplicate check against existing issues, native + web budget check) and list priority regional gaps (non-European high-res DEMs, historic bridges, listed monuments and regional lighthouses outside England/Wales [#973](https://github.com/adsouza/time-fly/pull/973)).
- **Check first:** Verify whether Open Government Licence (UK/Canada) attribution snippets belong in [crates/timefly/assets/credits.txt](../../../crates/timefly/assets/credits.txt) alongside existing Environment Agency credits.
- **Licence:** Public Domain / OGL v3.0 / CC BY (verify per dataset).

## Delivery order

1. **Wave 0 (prerequisite):** `adsouza` files GitHub issues `T1`–`T23` on `adsouza/time-fly` (Section 0) and updates the tracking table links.
2. **Wave 1 (highest immediate impact, clean CC0 / CC BY):** `T1` (PHYLACINE 1.2), `T6` (Itiner-e), `T12` (Macrostrat), `T16` (FAO GLW4 / EarthStat), `T20` (Google FLEURS missing street languages).
3. **Wave 2 (historical, paleo and cryosphere depth):** `T7` (XRONOS), `T8` (WHG), `T9` (CHGIS), `T10` (Cliopatria expansion), `T13` (Neotoma), `T14` (NSIDC RGI/GLIMS).
4. **Wave 3 (underwater mode synergy, orchestra and interiors):** `T17` (OBIS / Movebank), `T18` (EMODnet / UNEP-WCMC), `T21` (FreePats / Musical Artifacts), `T22` (Met / Smithsonian / Rijksmuseum CC0 art).
5. **Wave 4 (structured portal sweeps):** `T2` (Dryad), `T3` (PANGAEA), `T4` (Scientific Data / ESSD), `T5` (Zenodo / Dataverse), `T11` (open-archaeo / repositories), `T15` (USGS ScienceBase), `T19` (Source Coop / AWS / GEE catalog), `T23` (Google Dataset Search / national portals checklist).

## Acceptance checks

Each task ships as its own focused PR linked to its `adsouza` issue and satisfies:

- **Licence and credits:** Zero ND data ingested; no NC, ND or SA audio; every CC BY / CC BY-NC / CC BY-SA / OGL / ODbL source credited in [crates/timefly/assets/credits.txt](../../../crates/timefly/assets/credits.txt) and [data/README.md](../../../data/README.md); ODbL, share-alike and non-commercial data kept in separate databases, each under its own licence.
- **Reproducibility:** Raw downloads or exports pinned by SHA-256 or DOI in [data/sources.json](../../../data/sources.json) (or per-asset entries in [data/sounds/manifest.json](../../../data/sounds/manifest.json) / [data/landmarks/paintings.json](../../../data/landmarks/paintings.json)), with deterministic baker output.
- **Tests and budgets:** Relevant unit/property tests in `timefly_core`, `tools/bake` / `tools/bakers` and `audio::manifest::tests` pass; record downloaded byte delta and matched native/WebGPU frame times whenever runtime assets change.
- **Timeline stability:** No changes to `StopCatalog` without explicit owner approval.
