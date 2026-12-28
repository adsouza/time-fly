# Documented settlement sites

The tables here place real settlements where the record puts them (M5 plan D7, ruling O15).
`timefly-bake sites --csv indus.csv --out indus.json` checks a table and compiles it; the core
loads these curated sites alongside the Pleiades catalogue (`settlement::shipped_sites`). The columns are described in
`tools/bake/timefly_bake/sites.py`.

## Beirut and Plovdiv

[Beirut’s site table](beirut.json) follows the coastal tell through the Bronze and Iron Ages. The excavators estimate three hectares for the fortified city. The Roman districts expand westward, then give way to a smaller occupied area in 551. Chandler’s “Beruit” spelling supplies the 1900 observation in the modern Beirut series. The old harbour and the modern basins have separate landing points. [Excavations at the tell](https://icom.museum/wp-content/uploads/2018/07/9_ICOM-ICMAH_01.pdf#page=17) · [Harbour stratigraphy](https://doi.org/10.1016/j.jas.2008.03.018) · [Port authority chronology](https://portdebeyrouth.com/en/History)

[Plovdiv’s site table](plovdiv.json) distinguishes the Neolithic settlement mound in Lauta from later occupation at Nebet Tepe. The Roman city reaches an estimated 78 hectares on the plain. The medieval population series continues across the contraction toward the Three Hills. The dated core prefers ground inside the old town, with room for suburbs. Footprint estimates, the dated names and census observations are listed in the [city histories](../cities/histories.json). [Regional archaeological museum](https://ramplovdiv.com/крепостта-на-небет-тепе/) · [Medieval fortifications](https://doi.org/10.53250/cba12.147-182) · [Bulgarian population register](https://www.nsi.bg/nrnm/reports/population/list/3660)

## Chittagong and the Tashkent oasis

[`asian_trade_centres.json`](asian_trade_centres.json) gives calendar-year intervals with an inclusive start and an exclusive end. Each site uses the regional architecture for the flight year. The positions identify a quarter or archaeological site. The game generates the individual buildings and streets.

| Place | Evidence and representation |
|---|---|
| Chittagong | The Sultanate-era settlement grew along the Chaktai waterway leading to the Karnaphuli. The point represents the old trading quarter from about 1340. Three hectares is a market-quarter estimate. The existing maritime entry starts in 1300. The downstream industrial jetties date to the late 19th century. [Historic growth centres, fig. 11.1](https://ebrary.net/213008/education/chittagong_s_historic_growth_centres_urban_landscape) · [Chaktai and the river, fig. 1](https://ijcua.com/ijcua/article/download/430/624) · [Port authority chronology](https://objectstorage.ap-dcc-gazipur-1.oraclecloud15.com/n/axvjbnqprylg/b/V2Ministry/o/office-cpa/2024/12/c331908ec12441c3bf403a483985035e.pdf#page=3) |
| Chittagong town | The city's population series takes over with the experimental municipal enumeration in 1869 (15,518), followed by the 1872 census (20,604) and the 1901 town count (22,140). Hunter describes the municipality as several settlements with fields between them. Its administrative area would overstate the extent of the earlier port. [Hunter, vol. VI, pp. 150–151](https://upload.wikimedia.org/wikipedia/commons/e/e6/A_Statistical_Account_of_Bengal_Vol_6_GoogleBooksID_stkMAAAAIAAJ.pdf#page=165) · [District Gazetteer, p. 174](https://www.networkmyanmar.org/ESW/Files/Eastern-Bengal-District-Gazetteers-Chittagong.pdf#page=189) |
| Ming Urik | The point is the excavated site in southern Tashkent. One hectare represents early occupation from the first century CE. Buryakov describes 35 densely built hectares in the seventh and first half of the eighth century, followed by abandonment. Excavated houses attest a smaller return from the second half of the tenth century into the early thirteenth. That phase also uses a one-hectare estimate. [Archaeological synthesis, pp. 24–25](https://archive.nyu.edu/bitstream/2451/42439/1/isawdca_000035.pdf#page=25) · [Early occupation](https://app.uzbekistan.travel/en/o/ancient-settlement-of-ming-urik/) · [Museum site coordinates](https://mapcarta.com/W109077220) |
| Binkat | Excavations place the medieval core on Gulbozor hill near Chorsu, about 5 km from Ming Urik. The approximately 15-hectare core is documented in the ninth through twelfth centuries. The outer suburbs had a much larger extent. Binkat and the smaller resettlement at Ming Urik coexist in 1026. [Uzbek heritage directorate](https://www.dkm.gov.uz/ru/binkat-shosh-poytaxti) · [Excavation chronology, p. 25](https://archive.nyu.edu/bitstream/2451/42439/1/isawdca_000035.pdf#page=26) |
| Later Tashkent | The Friday mosque was established at Chorsu in 1451. A three-hectare estimate represents the mosque and market quarter until the existing century of modeled growth before the 1800 population observation. Historical population districts stay at Chorsu. The modern satellite grid retains its original frame. [History of the Chorsu ensemble](https://uzbekistan.travel/en/o/kukeldash-madrasah/) |

The shipped Pleiades catalogue places Pentapolis (59990) near Chittagong in antiquity. Its dates do not overlap the medieval port. The nearest imported Pleiades settlement to Ming Urik is Alexandria Eschate, about 120 km away. [Pentapolis](https://pleiades.stoa.org/places/59990) · [Alexandria Eschate](https://pleiades.stoa.org/places/59672)

## Pearl River and Hakata Bay

| Place | Occupation and uncertainty |
| --- | --- |
| Guangzhou | In 214 BCE the Qin founded Panyu in present-day Yuexiu. The model places a three-hectare administrative quarter near the excavated palace, with the Guangzhou name from 226 CE. The ancient shoreline lay close to the old city. Its three hectares are a rendering estimate. From 600 the historical population series takes over at the same point. The modern GHSL grids retain their original centres. [Municipal chronology](https://www.gzfao.gov.cn/attachment/0/0/47/82.pdf#page=6) · [Archaeology of the old waterfront](https://swj.gz.gov.cn/swyw/rdxw/content/post_10516496.html) · [Palace site](https://www.wikidata.org/wiki/Q15907872) |
| Dongguan | The county seat moved to Guancheng in 757. The Ming rebuilt the west gate in stone in 1384. Three hectares east of that gate represent an inhabited quarter until the satellite-based era. No measured early population was found. In 1929 the earlier model inferred 14,244 residents solely from the 2000 figure. The small site gives the old town its own position and scale. [West gate chronology](https://www.dg.gov.cn/zjdz/whdz/gjww/content/post_3432100.html) · [Gate location](https://commons.wikimedia.org/wiki/File:Ying%27en_Gate_(Dongguan)_1435.jpg) |
| Shenzhen, Nantou | The fortified settlement dates from 1394 and became Xin’an county seat in 1573. The seven-hectare footprint approximates the surviving precinct. Earlier administrative occupation described in the district history has uncertain boundaries. The stop at 1526 shows a separate settlement well west of Futian. [Nanshan district heritage description](https://www.szns.gov.cn/english/travel/culturehistory/content/post_9531329.html) · [County seat chronology](https://www.sz.gov.cn/szstory/202301/content/mpost_10395164.html) |
| Shenzhen, Luohu | The Dongmen market served several villages. The city dates it to the middle Ming period. The model adopts about 1550 as a representative start and one hectare as the market nucleus through 1949. The railway-era town in 1929 can therefore remain small. The twentieth-century Luohu and Futian towers retain their own dates. [Shenzhen municipal history of Dongmen](https://www.sz.gov.cn/en_szgov/news/infocus/SZCitywalk/Explore/Districts/LuohuDistrict/content/post_11892515.html) |
| Fukuoka | Kōrokan, the excavated guesthouse and trading compound west of the later merchant town, operated from the late seventh to the mid-eleventh century. The model uses 675–1050 and one hectare. From 1051 the merchant town at Hakata uses the dated population series, with the first estimate in 1151. The 1526 label is Hakata. The castle town developed across the river after 1600. The combined population series has no published split between the two towns. [Fukuoka City Museum](https://museum.city.fukuoka.jp/archives/leaflet/444/index.html) · [Hakata excavations](https://bunkazai.city.fukuoka.lg.jp/cultural_properties/detail/754/from_sp%3A1) · [City history](https://www.gofukuoka.jp/articles/detail/1778366e-01e5-4819-9c2c-cbcd879ae36b) |

## Lagos Island, the Najd and the Red Sea

The Iga quarter in the northwest of Lagos Island is anchored at the recorded palace location. [Palace coordinates](https://www.streetmap.com.ng/iga-idungaran-oba-of-lagos-palace) The model shows a one-hectare nucleus from 1700, an approximate date informed by the seventeenth-century Awori settlement evidence. Written evidence is firmer in the nineteenth century. The existing maritime route can call earlier than the modeled island quarter. [Historical geography of Lagos](https://www.cambridge.org/core/journals/urban-history/article/troubled-waters-rewriting-environmental-histories-of-lagos-18821921/7003CAF458C158FFDEB83D2EAFBE8418) · [Isale-Eko](https://etheses.whiterose.ac.uk/id/eprint/10940/1/373313.pdf#page=187)

At-Turaif appears up Wadi Hanifa from Riyadh during the first Saudi state's capital phase. Three hectares represent part of its occupied core. The much larger modern heritage boundary also includes ruined ground. The 1818 siege ends this phase. At Riyadh itself, the 1929 town is anchored by Masmak and interpolated between the 1919 and 1930 estimates. [At-Turaif maps](https://whc.unesco.org/en/list/1329/maps/) · [Archaeological chronology](https://whc.unesco.org/document/103462#page=109) · [Riyadh population estimates, table 4.5](https://stax.strath.ac.uk/downloads/c534fp55j#page=102)

On the Red Sea, a three-hectare model of the Al-Balad trading quarter accompanies the seventh-century maritime entry. The later Jeddah series begins its modeled growth at the historic centre in 1700. The surviving heritage property covers 17.92 hectares and includes much later tower houses. [Historic Jeddah](https://whc.unesco.org/en/list/1361/) · [Site map](https://whc.unesco.org/en/list/1361/maps/)

For Abuja, the oral history of Garki and the neighbouring Gbagyi settlements predates the capital project. The published account and modern resettlement survey establish occupation before the planned city. The position and extent of the settlement at the 1929 stop remain uncertain. The comparison therefore keeps the sparse landscape at the capital approach. [National Library of Nigeria](https://nigeriareposit.nln.gov.ng/items/28197212-442a-4485-adb3-724d55393109) · [Garki resettlement survey](https://documents.worldbank.org/curated/en/929431468063249516/pdf/SFG1989-RP-P103499-Box394881B-PUBLIC-Disclosed-3-28-2016.pdf#page=24)

## `indus.csv`: the Harappan sites

One row per site with published coordinates and a published area. Phases are years BCE; where
a source gives a founding or abandonment date the row uses it, and where it doesn't, the phase
takes Possehl's (2002) period bounds, written `EH` (Early Harappan, 3200–2600), `MH` (Mature,
2600–1900) or `LH` (Late, 1900–1300), as D7 says. Areas are the sources' excavated or
surveyed extents (a site's mound, not its modern town). Pirak is listed under its own culture,
as its occupation (1800–800 BCE) follows the Harappan.

Not yet in the table, for want of a published area or coordinates in the sources read:
Kalibangan, Banawali, Bhirrana, Kunal, Mitathal, Rojdi, Nausharo, Kot Bala, Daimabad (two
areas given), Chanhudaro, Allahdino, Babar Kot and Lakhan-jo-daro (their articles give areas but no coordinates), and
the Kachchh dataset of Mhaske and Conesa (2026, CC BY 4.0, Zenodo 10.5281/zenodo.18796737) and
Green and Petrie (2018), which the build machine couldn't reach.

## Sources and licences

Coordinates, areas and dates are facts. The Wikipedia articles' text is CC BY-SA 4.0; no prose
from them is copied here, only the facts listed (read on 2026-12-03 from each article's
coordinates and infobox, or its text where the infobox has no area or dates).

| Key | Source |
|---|---|
| `wp-mohenjo-daro` | [Mohenjo-daro](https://en.wikipedia.org/wiki/Mohenjo-Daro) |
| `wp-harappa` | [Harappa](https://en.wikipedia.org/wiki/Harappa) |
| `wp-rakhigarhi` | [Rakhigarhi](https://en.wikipedia.org/wiki/Rakhigarhi) |
| `wp-ganweriwala` | [Ganweriwala](https://en.wikipedia.org/wiki/Ganeriwala) |
| `wp-dholavira` | [Dholavira](https://en.wikipedia.org/wiki/Dholavira) |
| `wp-amri` | [Amri](https://en.wikipedia.org/wiki/Amri,_Sindh) |
| `wp-lothal` | [Lothal](https://en.wikipedia.org/wiki/Lothal) |
| `wp-farmana` | [Farmana](https://en.wikipedia.org/wiki/Farmana) |
| `wp-rehman-dheri` | [Rehman Dheri](https://en.wikipedia.org/wiki/Rehman_Dheri) |
| `wp-kot-diji` | [Kot Diji](https://en.wikipedia.org/wiki/Kot_Diji) |
| `wp-gola-dhoro` | [Gola Dhoro](https://en.wikipedia.org/wiki/Gola_Dhoro) |
| `wp-shikarpur-gujarat` | [Shikarpur (Gujarat)](https://en.wikipedia.org/wiki/Shikarpur,_Gujarat) |
| `wp-surkotada` | [Surkotada](https://en.wikipedia.org/wiki/Surkotada) |
| `wp-kuntasi` | [Kuntasi](https://en.wikipedia.org/wiki/Kuntasi) |
| `wp-vejalka` | [Vejalka](https://en.wikipedia.org/wiki/Vejalka) |
| `wp-baror` | [Baror](https://en.wikipedia.org/wiki/Baror) |
| `wp-sutkagan-dor` | [Sutkagan Dor](https://en.wikipedia.org/wiki/Sutkagan_Dor) |
| `wp-shortugai` | [Shortugai](https://en.wikipedia.org/wiki/Shortugai) |
| `wp-pirak` | [Pirak](https://en.wikipedia.org/wiki/Pirak) |
| `possehl2002` | Possehl, G. L. (2002). *The Indus Civilization: A Contemporary Perspective*. AltaMira. The default phase bounds (D7). |

## `americas.json`: Cahokia, the Lenape and Haudenosaunee villages, Cusco

Written by hand in the compiled form (the bake's `start-end` phases are years BCE and can't
spell CE dates, which the JSON writes as negative years BCE: `-1049` is 1050 CE). Cahokia is represented from 1000 CE, before the rapid expansion around 1050 ([Illinois State Archaeological Survey](https://www.isas.illinois.edu/cms/One.aspx?pageId=260711)). Its footprint represents the
central precinct round its Grand Plaza (the town's houses spread far wider at its height,
1050–1200 CE; left by about 1350), and the Lenape (Munsee) villages and landings of Manhattan and
western Long Island the Dutch records and the place-name studies name, from about 1300 CE (the
Late Woodland villages) to their sale and abandonment in the 1630s and 1640s. Their areas are
calls: a hamlet of a few longhouses (Kraft 2001). The Haudenosaunee villages stand at the 1526 and 1776 stops: Temperance House (Onondaga, the first half of the 16th century, on the Pompey–Cazenovia town line) and Garoga (Mohawk, about 1520–1545, 1.8 ha, nine or more longhouses, about 700 people), and the towns the Revolution burned: Onondaga on Onondaga Creek (from 1720, some 50 houses, razed by Van Schaick in April 1779), Kanonwalohale (Oneida, from about 1700, destroyed by Brant's party in July 1780) and Kanadaseaga (Seneca, from about 1754, some 60 houses, burned by Sullivan in September 1779). Archaeological sites' exact points are kept back by their stewards, so Temperance House and Garoga stand at their towns' points, within a few kilometres; their 16th-century areas other than Garoga's are calls. Cusco is the Inca capital's planned core round its paired plazas, from Pachacuti's rebuilding (about 1438) to the Spanish taking of the city (1533); the city's wider districts and the valley's villages are left to the generated sites (owner's request, 2026-12-09).

| Key | Source |
|---|---|
| `pauketat2004` | Pauketat, T. R. (2004). *Ancient Cahokia and the Mississippians*. Cambridge University Press. |
| `wp-cahokia` | [Cahokia](https://en.wikipedia.org/wiki/Cahokia) |
| `grumet1981` | Grumet, R. S. (1981). *Native American Place Names in New York City*. Museum of the City of New York. |
| `bolton1922` | Bolton, R. P. (1922). *Indian Paths in the Great Metropolis*. Museum of the American Indian, Heye Foundation. |
| `sanderson2009` | Sanderson, E. W. (2009). *Mannahatta: A Natural History of New York City*. Abrams. |
| `worldhistory-cuzco` | [Cuzco](https://www.worldhistory.org/Cuzco/) (World History Encyclopedia: the Inca city's core of some 40 ha, about 40,000 people in the city proper at the conquest) |
| `tuck1971` | Tuck, J. A. (1971). *Onondaga Iroquois Prehistory: A Study in Settlement Archaeology*. Syracuse University Press. |
| `tdar-temperance-house` | [Temperance House Fort](https://core.tdar.org/collection/14606/temperance-house-fort) (tDAR: first half of the 16th century, on the Onondaga–Madison county line) |
| `wp-garoga` | [Garoga Site](https://en.wikipedia.org/wiki/Garoga_Site) |
| `funk-kuhn2003` | Funk, R. E. and Kuhn, R. D. (2003). *Three Sixteenth-Century Mohawk Iroquois Village Sites*. New York State Museum Bulletin 503. |
| `wp-onondaga-village` | [Onondaga (village)](https://en.wikipedia.org/wiki/Onondaga_(village)) |
| `nps-van-schaick` | [The Van Schaick Expedition, April 1779](https://www.nps.gov/articles/000/the-van-schaick-expedition-april-1779.htm) (National Park Service) |
| `wp-oneida-castle` | [Oneida Castle, New York](https://en.wikipedia.org/wiki/Oneida_Castle,_New_York) |
| `wp-kanadaseaga` | [Kanadaseaga](https://en.wikipedia.org/wiki/Kanadaseaga) |
| `dAltroy2015` | D'Altroy, T. N. (2015). *The Incas* (2nd ed.). Wiley-Blackwell. |

## Pleiades settlements

The gazetteer table derives from Pleiades v4.1, commit
`b6a6790f71c45e4a4ef60fce296c506f28f458bf`. Pleiades creators and contributors
provide the data under CC BY 3.0. Each row links to the location record, which credits
its individual contributors. The bake selects geometry, translates dated attestations
and reconciles place identities for use in Time Fly.
[Pleiades release](https://github.com/isawnyu/pleiades.datasets/releases/tag/v4.1) ·
[Credits](https://pleiades.stoa.org/credits) · [Licence](https://creativecommons.org/licenses/by/3.0/)

From the Time Fly root, the following reproduces both committed files. The bake checks
every input against the release's Git blob ID.

```sh
git clone --depth 1 --branch v4.1 --filter=blob:none --sparse \
  https://github.com/isawnyu/pleiades.datasets.git /tmp/pleiades-v4.1
git -C /tmp/pleiades-v4.1 sparse-checkout set data/json data/gis
uv run --project tools/bake --frozen timefly-bake sites --pleiades /tmp/pleiades-v4.1 \
  --out data/culture/sites/pleiades.json --audit data/culture/sites/pleiades-audit.json
```

| Release audit | Place records |
|---|---:|
| Examined | 41,480 |
| Outside settlement classification | 27,805 |
| Candidates | 13,675 |
| Imported identities | 11,314 |
| Merged into a curated site or another Pleiades identity | 45 |
| Skipped candidates | 2,316 |

There are 11,424 placement rows because some sites have different locations in
different periods. The audit lists the IDs of every merged or skipped candidate by
reason. Of the skips, 793 have rough or absent geometry, 540 have only a modern proxy,
425 have unmatched features, 342 lack matched date evidence, and 169 lack a direct
location. One Sembel point conflicts with the described location near Asmara. Ad Ansam has an uncertain location and its proxy falls inside Roman Colchester. The
remaining 45 have multiple exclusion reasons.
[Machine-readable audit](pleiades-audit.json)

**What qualifies.** The importer reads settlement, fortified settlement, modern
settlement, vicus, polis, tell and urban types on places and individual locations.
The reviewed list also accepts places such as settlement mounds and villages
identified in the description under another type. Source descriptions can provide
calendar ranges or named periods where structured location attestations are missing.
The transcriptions identify the individual location they describe. Prose
classification and dating require review when the release changes.
Must Farm uses the Late Bronze Age range in the excavation report cited by Pleiades.
[Knight et al. (2019)](https://doi.org/10.15184/aqy.2019.38) · [Reviewed places](pleiades-reviewed.json) · [Transcribed attestations](pleiades-description-periods.csv)

**Where a site stands.** The chosen point comes from a precise location of the
settlement. A closed outline supplies an interior point, and an open line supplies a
point on that line. For concurrent alternatives the bake prefers the more certain
association, then the smaller accuracy radius. The row retains the source geometry
type, association certainty, reported horizontal accuracy in metres and an ambiguity
flag. A kilometre-scale accuracy radius, an explicitly approximate location or
disagreement with other coordinates can set the flag. Modern proxies, coarse map
squares and centroids derived solely from connected places do not establish usable
settlement coordinates. [Pleiades representative points](https://pleiades.stoa.org/help/representative-points)

**When it appears.** Each location contributes its individual attested periods. A generic
location can inherit a settlement-only classification. On mixed records its dates need
corroboration by a geographic name from the same period or reviewed description evidence.
A historic geographic name can supply a period for a settlement-only record when its
usable locations agree within 1 km. Modern names of archaeological sites do not extend
ancient occupation. The first and last years of a period are inclusive. Bounds describe
the resolution of the evidence, and gaps stay empty. The HUD uses a name attested in
the displayed year when available, falling back to the catalogue label. Unnamed records
use the place ID.

**Size and precedence.** A site without a reported extent gets a one-hectare village
layout for rendering. Its source area stays absent. At Mashkan-Shapir the description
reports 56 ha, so it receives a town layout. Pleiades sites use the existing regional
culture and architecture rules for the displayed era. Five Indus matches defer to the
curated locations, phases, extents and layouts. Jericho follows the curated phases of the tell, Wadi Qelt and the later town.
The gazetteer entries for Byzantium, Beroia, Jerusalem and Marakanda defer to their dated city records. Eight additional duplicate identities
share placements through the periods in which their evidence overlaps. Recorded city
fabric and skyline plans retain their footprints. Procedural villages use the existing
clearance around documented sites. The OpenHistoricalMap settlement import below also reconciles gazetteer identities by period.

## Fustat and Cairo

The early population estimates in the Cairo series include the aliases Fostat and Fustat. The first Islamic capital grew around the Mosque of Amr after 641. The model places the figures through 969 at Fustat. Later estimates cover an agglomeration centred on Fatimid Cairo, founded farther north in 969. They provide no split between the two centres. A three-hectare estimated residential quarter retains Fustat during their coexistence. The 1168 fire ends that modeled phase. Excavations document later redevelopment as well. [Egyptian Ministry of Tourism and Antiquities](https://egymonuments.gov.eg/en/archaeological-sites/al-fustat-old-cairo) · [Historic Cairo](https://whc.unesco.org/en/list/89/) · [Sheehan on abandonment and redevelopment](https://doi.org/10.5743/cairo/9789774162992.003.0006)

[Six matched native flights before and after the Pearl River and Hakata Bay corrections](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/east-asian-ports.jpg). All cameras face north from 340 m above terrain at 960 × 600. Camera coordinates in plate order are 23.123/113.2648, 23.0385/113.746, 22.5397/113.91646, 22.5412/114.11556, 33.5794/130.38536 and 33.5865/130.4105.

## OpenHistoricalMap settlements

The worldwide input is the [11 December 2026 OHM planet](https://planet.openhistoricalmap.org/planet/planet-261211_0000.osm.pbf). The baker verifies its SHA-256 before extraction and assembles closed ways and multipolygon relations with their member geometry. To reproduce the three outputs, install the `osmium` command and run the following from the repository root.

```sh
curl -fLO https://planet.openhistoricalmap.org/planet/planet-261211_0000.osm.pbf
uv run --script tools/bakers/bake_ohm_settlements.py planet-261211_0000.osm.pbf
```

**Selection and dates.** Candidates include settlement-class place points and areas, explicitly tagged archaeological and abandoned settlements, place boundaries, and named residential polygons. A residential polygon needs a matching settlement. A municipal boundary can identify a settlement by its centre or a uniquely matching place inside it. Its jurisdiction supplies no built extent. Unknown population, area and name are allowed. [OpenHistoricalMap test feature exclusions](../../README.md#openhistoricalmap-test-features)

The game tests the inclusive start and exclusive end at the resolution supplied by the mapper, including months and days. OHM uses astronomical Gregorian years (year zero is 1 BCE). An open end continues to the snapshot year for an extant place. An end date alone gives no founding date. An independently dated survey or population observation can establish a start where it is missing or marked arbitrary. Otherwise the audit records the missing or arbitrary date. The numerical date from OHM is the rendering estimate when the mapper also gives an EDTF qualifier. Standalone EDTF ranges use the later possible start or earlier possible end. Unresolved expressions are audited. The ledger preserves the date strings, qualifiers and location warnings. [OHM date conventions](https://wiki.openstreetmap.org/wiki/OpenHistoricalMap/Tags/Key/end_date)

**Reconciliation.** Settlement identities use centre members, chronology relations, local matches on Wikidata IDs, and matching names within 350 metres or inside a named footprint. The source ID survives changes of name, position and extent. Distinct active polygons for one settlement form a union. A shared Pleiades reference or a local name match within 1.5 km links existing records. Curated sites and measured Pleiades sites retain their active periods. A dated mapped extent takes precedence over an unsurveyed Pleiades point during its own interval. The earlier and later evidence still applies on either side.

**Rendering.** For a point, the documented-site system uses the regional kit and its one-hectare fallback. For a polygon, the baker samples the inhabited area into an east/south grid and retains holes and disconnected parts. The game clips streets and buildings against water, survey overlap and skyline claims. The drawn edge reflects the grid resolution stored with each footprint. GHSL supplies the higher-priority urban survey at its modern epochs. Procedural sites yield to the occupied ground.

**Audit and attribution.** [ohm-audit.json](ohm-audit.json) totals the input and its dispositions. [ohm-sources.jsonl.gz](https://github.com/adsouza/time-fly-data/blob/main/sources/historical/settlements/sources.jsonl.gz) contains one gzipped JSON line per candidate, with `[feature, disposition, settlement, matched_catalogues, original_tags]`. Decode a feature number with `divmod(feature, 4)`. The quotient is the OHM element ID, and remainders 0, 1 and 2 mean node, way and relation. For example, feature 8383712808 is [the OHM Oretum node](https://www.openhistoricalmap.org/node/2095928202). A zero settlement field marks a skipped candidate. The rendering table uses the same settlement keys. The included count covers new identities. The merged count covers additional source features or identities matched to the existing catalogues. Placements count the surviving dated point and footprint rows.

Map data courtesy of OpenHistoricalMap contributors. The default dedication is CC0. Individual source and licence tags, including CC BY, CC BY-SA and ODbL exceptions, remain in the ledger. Those terms apply to the corresponding adapted data. The baker selects, reconciles and rasterizes these features. National Library of Scotland material is reproduced with its permission. [OHM copyright and acknowledgements](https://www.openhistoricalmap.org/copyright) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) · [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) · [ODbL](https://opendatacommons.org/licenses/odbl/1-0/)

[Six in-game captures](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/settlements/ohm-flights.jpg) show Kazimierz in 1338 and 1350, All Pines in 1940 and 1970, and Oretum in 200 and 680. The Kazimierz and All Pines pairs use the same camera position. The Oretum pair follows the occupied centre from Pleiades to OHM.

[Historical centres](historical_centres.json) supplies dated locations and areas for excavated sites, fortified towns and surviving quarters between population observations. Each row links the evidence and identifies approximate extents. Sites can move between phases, as at Euesperides and Berenice. The separate western settlements at Thebes and the satellite towns of Gaza retain their own records.

### Reading the historical settlement markers

In western Kalaallit Nunaat, the Sermermiut point covers the Thule and historical Inuit village from about 1200 to 1850. Earlier Saqqaq and Dorset occupation is also attested there. The local shoreline survey places the village on the north bank of Ilulissat Icefjord. Its mapped winter-house ruins establish that the ground at the village centre was ice-free during occupation, even though the regional ice model averages the valley with nearby ice. Arajutsisut represents a recurring winter settlement. Its communal houses date broadly to the 17th and 18th centuries, so a dot in 1776 records use during that period. Sisimiut's historic harbour point starts with the move from Ukkivik in 1764 and hands off to the modern catalogue point in 1950. Saqqarliit first appears in 1859. [Geological Survey of Denmark and Greenland](https://www.geus.dk/udforsk-geologien/viden-om/ilulissat-isfjord/menneskenes-land-ved-isfjorden/) · [Arajutsisut field survey](https://en.nka.gl/fileadmin/user_upload/Cruise_Ship_Resources/2019/201909_1.pdf#page=33) · [History of the Sisimiut district](https://tidsskrift.dk/meddrgroenland_man_soc/article/download/147038/190214/322900#page=15) · [Greenland site register and Saqqarliit dates](https://whc.unesco.org/document/160524#page=28) · [Sermermiut excavation map](https://whc.unesco.org/uploads/nominations/1149.pdf#page=76) · [Harbour shores](../../README.md#harbour-shores)

The same distinction matters elsewhere. At Thimlich Ohinga in Kenya the displayed years follow the dated charcoal from the settlement. At La Isabela on Hispaniola the excavators describe a town occupied for about five years. The catalogue gives a source for each interval and identifies schematic footprints. [Thimlich Ohinga archaeological evaluation](https://whc.unesco.org/archive/2015/whc15-39com-inf8B1-en.pdf#page=52) · [Florida Museum excavations at La Isabela](https://www.floridamuseum.ufl.edu/histarch/research/dominican-republic/la-isabela/)

### Metro audit corrections

The Roman-period label for Londinium starts with the city's foundation in 47 CE and ends with the existing Roman occupation phase in 410. Yeşilova Höyük uses the local Neolithic sequence, approximately 6500–5700 BCE. Later Chalcolithic levels require their own attestations. The wider regional period labels remain available in the source rows. [London Museum](https://www.londonmuseum.org.uk/collections/london-stories/timeline-roman-london-londinium/) · [Ege University excavation](https://yesilova.ege.edu.tr/eng/info.html)

The old emirate seat is represented at Suleja from 1829. In February 1979 the town transferred its name to the new capital. The OHM point linked to the modern capital begins at that transfer. The source ledger retains the original 1828 tag. The schematic old-town nucleus uses the published town coordinate. [Niger State](https://nigerstate.gov.ng/suleja-emirate/) · [Federal Capital Development Authority](https://fcda.gov.ng/the-history-of-abuja/) · [Suleja location](https://en.wikipedia.org/wiki/Special:PermanentLink/1385363624)

The Futian library dates the first written use of the name Shenzhen to 1410. The municipal history locates Shenzhenxu at Dongmen. Neither locates this settlement at the modern civic centre. The pinned OHM node there is recorded as an unverified historical location. The independently documented settlements at Dongmen and Nantou retain their own positions and dates. [Futian library](https://www.szftlib.org.cn/zyts/ftwx/ftys/content/post_1234455.html) · [Shenzhen municipal history](https://drc.sz.gov.cn/ywb/szfj/whys/content/post_9319950.html)

The independent Neolithic record for nearby Ulucak Höyük covers about 6850–5670 BCE. The excavators distinguish a later Early Chalcolithic occupation after a gap. The Pleiades location attests only the Neolithic phase. [Çevik and Erdoğu, radiocarbon series](https://www.maajournal.com/index.php/maa/article/view/153) · [Ulucak excavation report](https://www.hurefemuzecilik.com/images/projelerimiz/kemalpasa-sempozyum-kitabi.pdf#page=43)

## Frontier towns of the American West

`frontier_towns.json` holds 58 mining camps, cattle railheads and river and stage towns of the American West, each with the
years its main street was of timber. They are drawn as such streets, false fronts, boardwalks, saloon and all
(`timefly_core::settlement::frontier_town`), while the recorded cities (Denver, San Francisco) keep their brick. The points
are Wikidata's. The years run from the town's founding or its last rebuilding in timber to 1915, or to the fire after which
it was rebuilt in brick or left empty. The areas are estimates.
