# Historical jurisdictions and place names

[Fetch the OpenHistoricalMap packs](../../historical/) for offline use and tests. Include `--with-inputs` to restore the three polygon shards for rebuilding the survey.

This survey preserves the political geography and place names recorded by OpenHistoricalMap contributors. Each observation has an OHM element ID and dated interval. Multiple jurisdictions can cover the same location on the same date, including explicitly disputed claims. A gap yields no observation. The game uses this survey for globe borders, settlement labels and regional flight captions. [Worldwide audit](audit.json) · [Pinned planet](https://planet.openhistoricalmap.org/planet/planet-261211_0000.osm.pbf) · [OpenHistoricalMap test feature exclusions](../../README.md#openhistoricalmap-test-features)

Of 439,631 candidate elements, 69,729 jurisdictions and 122,050 place observations were included. All 191,779 retain their own identities, with zero merged records. The importer skipped 247,852 candidates, including 157,288 with no date evidence, 35,684 with arbitrary dates and 30,940 open or linear ways. The 420,194 polygon references share 89,934 distinct stored components. The survey and ledgers occupy 102,233,330 bytes (97.5 MiB).

## Coverage and dates

The worldwide scan selects place-tagged nodes, ways and relations, administrative, political, disputed and claim boundary ways and relations, and administrative-level relations. Named place nodes supply their mapped position. Areas retain their shells, holes, islands and an interior label point on their largest component. Jurisdictions require a reconstructible polygon. Explicit cultural boundaries supply no political jurisdiction. Open boundary segments alone cannot establish jurisdiction and nested relation shells are excluded. The audit counts eligible features and lists exclusion reasons. The skipped ledger identifies individual excluded candidates.

Intervals use astronomical Gregorian years with inclusive starts and exclusive ends. Calendar precision and approximation markers remain in the source tags. Month-only observations use the start of the month for filtering. Approximate single dates use their nominal value. Uncertain EDTF ranges use the latest possible start and earliest possible end. A known start with no end runs to the end of the snapshot year. An end alone cannot establish when a name or jurisdiction began. A dated source or survey can support a single observation at its stated precision or supply the start of an interval with a documented end.

Names retain their original script and language tags. For a selected date, read the active feature's language-specific name and fall back to its local name. Alternate and former names remain source evidence. An undated alias alone supplies no period of use. Distinct features keep their identities even when they share a Wikidata ID or identical geometry.

## Files

| File | Contents |
| --- | --- |
| `features.jsonl.gz` | One observation per line with OHM ID, kind, span, raw tags and longitude/latitude label point. Area observations also have a list of component indexes. |
| `areas.jsonl.gz` | Component index in line order, starting at zero. Fields are block number, byte offset within the inflated block, polygon byte length, west, south, east and north. |
| `blocks.jsonl.gz` | For each Zstandard block, the shard number, file offset and compressed length. |
| `areas-*.bin` | Independent blocks of polygons in longitude/latitude with their interior rings. A D frame has a little-endian u32 ring count and u32 vertex count per ring, followed by signed i32 coordinate deltas in units of 10⁻⁷ degrees. Each ring starts with an absolute point and closes implicitly. The payload groups the four byte planes from low to high for longitude, then latitude. A W frame carries little-endian WKB for polygons with off-grid date-line intersections. |
| `credits.jsonl.gz` | Original source and attribution tags for geometry members, keyed by the OHM IDs referenced in feature credits. |
| `skipped.jsonl.gz` | OHM element ID and reason for each exclusion. |

The importer assembles relation rings with osmium, splits date-line crossings and simplifies each polygon with topology preservation at 0.0005 degrees. Equal normalized component bytes share storage. An interior point is a label anchor, and polygon containment determines jurisdiction.

## In flight

Globe borders start hidden. Press `B` over the globe to toggle them for the current flight session. The globe draws sovereign borders in gold and disputed outlines in amber. Below 2,500 km it also shows subdivisions through OHM administrative level 4 and allows up to six city labels. Above that altitude it shows up to three. Globe lines follow the source rings simplified at 0.08°. Components narrower than 0.025° in both dimensions are omitted from the overview. [Globe with borders off and on](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/settlements/ohm-border-toggle.jpg)

Regional captions use the survey geometry, including holes and small islands. The game loads the 10° tile under the fly and uses polygon containment to select the jurisdiction. Near a settlement it looks up the dated place name. When a city and its administrative area share an identity and the source records a rename, both displays use the name attested on the selected date. Documented competing claims remain visible. In gaps, the existing settlement and regional caption behavior takes over.

Names default to English. Use `--map-language=ru` on desktop or `?map-language=ru` on the web to request another language. The lookup tries the requested language tag, its parent language and finally the local name.

After an offline fetch, `crates/timefly/assets/ohm-political/` holds the globe overview and 446 caption tiles. `cells.json` indexes tile numbers and their date ranges. The game can skip a tile request for uncovered locations or dates. [In-game examples](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/settlements/ohm-political.jpg)

## Palestine captions

Time Fly uses its own [caption wording](../../../crates/timefly_core/src/culture/palestine.rs) here. “Occupied Palestine” is the game's editorial name for modern Israel within the former Mandate outline. OHM and the UN use their own terminology. The source records, globe borders and nearby settlement names remain intact.

| Present-day flight location | Regional jurisdiction line |
| --- | --- |
| Gaza City | Gaza Strip · Palestine · Israeli occupation |
| Ramallah | West Bank · Palestine · Israeli occupation |
| Jerusalem's Old City | East Jerusalem · Palestine · Israeli occupation |
| West Jerusalem | Jerusalem District · Occupied Palestine |
| Jaffa | Tel Aviv District · Occupied Palestine |

The high globe view drops the local division. Modern editorial labels support English, Arabic and Hebrew, with English as the fallback. At lower altitudes the ordinary district names still use the selected map language. Explicitly disputed records remain visible.

### Dates and sources

- The cultural arrivals use [southern Levant archaeological periods](https://pure.plymouth.ac.uk/ws/portalfiles/portal/38916413/Palmisano_etal_2018_accepted.pdf#page=30). [Jericho](https://whc.unesco.org/en/list/1687) keeps its local settlement caption. The [Iron Age](https://resources.metmuseum.org/resources/metpublications/pdf/Assyria_to_Iberia_Art_and_Culture_in_the_Iron_Age.pdf) captions distinguish the Philistine coast, Samaria and Jerusalem. The three ancient city captions use a roughly 11 km radius. These are local examples within the southern Levant. The broader chronology and its dates still supply the subsequent arrival list.
- Where empires overlap or records lapse, the game uses [regional periods](https://info.wafa.ps/userfiles/server/pdf/tp2017.pdf#page=4), including the [early Islamic dynasties](https://epub.ub.uni-muenchen.de/125415/1/Kaplony_2002_Haram_Preprint.pdf#page=20), the [Crusader and Ayyubid periods](https://www.palestinianhistorytapestry.org/history-references-for-embroidery-panels/) and [Ottoman rule](https://www.palquest.org/en/node/31097). During the first Crusader kingdom only points in [OHM relation 2839736](https://www.openhistoricalmap.org/relation/2839736) receive its name. Broad period captions do not establish town-by-town control.
- The [British campaign](https://www.palquest.org/en/overallchronology?nid=29896) spans 1917–18. The [UN committee report](https://www.un.org/unispal/document/auto-insert-179435/) distinguishes military administration, civil administration from 1 July 1920 and the formal Mandate from 29 September 1923. The game follows the [OHM handover on 14 May 1948](https://www.openhistoricalmap.org/relation/2848316) at day precision. The [British notice](https://www.un.org/unispal/en/document/auto-insert-212055) places legal termination at midnight that night.
- Within Gaza, the West Bank and East Jerusalem, the game separates “Palestine” from the dated administration or occupation. The [UN survey](https://www.un.org/unispal/en/document/auto-insert-206942) describes Egyptian and Jordanian administration. The Gaza line retains the [All-Palestine Government](https://www.openhistoricalmap.org/relation/2855300) and the [1956 occupation](https://www.openhistoricalmap.org/relation/2855299), using [7 March 1957](https://digitallibrary.un.org/nanna/record/842713/files/A_3568-EN.pdf) for withdrawal. The game uses regional transitions on [6 June 1967 in Gaza](https://www.openhistoricalmap.org/relation/2855298), [7 June in East Jerusalem](https://www.un.org/unispal/en/document/auto-insert-195301) and [10 June in the West Bank](https://www.openhistoricalmap.org/relation/2734972). The occupation label continues across the 1994 and 2005 OHM boundary changes in all three areas, following the territorial scope of the [2024 ICJ advisory opinion](https://www.un.org/unispal/document/summary-of-the-icj-order-icj-19jul24/).

### Footprints

[palestine.json](palestine.json) contains four sets of rings with implicit closing edges in the tile coordinate format. The [Mandate outline](https://www.openhistoricalmap.org/relation/2848316) limits the scope of local history without asserting ancient borders. The [Gaza Strip](https://www.openhistoricalmap.org/relation/2734967) and [West Bank](https://www.openhistoricalmap.org/relation/2734973) footprints apply across changes of administration. East Jerusalem is an approximation. The baker takes the part of the [1967 district](https://www.openhistoricalmap.org/relation/2744261) outside the [earlier district](https://www.openhistoricalmap.org/relation/2744262) that lay within [prewar Jordan](https://www.openhistoricalmap.org/relation/2744318), keeping the connected component containing the Old City. This avoids including disconnected slivers along the simplified district edges.

After fetching the survey with `--with-inputs`, rebuild the footprints with `PYTHONPATH=tools/bake uv run packaging/bake_palestine_captions.py`. The game embeds this small file so cultural arrivals work even before a political tile loads. The downloaded survey packs need no changes.

## Verification cases

| Location | Dates checked | Expected observations |
| --- | --- | --- |
| Leipzig and Cologne | 2 and 3 October 1990 | The two cities are on opposite sides of the East–West German border on 2 October. The unified German relation covers both on 3 October. [East Germany](https://www.openhistoricalmap.org/relation/2692241) · [West Germany](https://www.openhistoricalmap.org/relation/2743610) · [Germany](https://www.openhistoricalmap.org/relation/2692699) |
| Saint Petersburg | August and October 1991 | The source switches from Ленинград (Leningrad) to Санкт-Петербург (Saint Petersburg) in September, recorded to the month. [Earlier name](https://www.openhistoricalmap.org/node/2094245997) · [Later name](https://www.openhistoricalmap.org/node/2094245996) |
| 33.92° N, 103.26° W | 1–2 March 1836 and 27–28 December 1845 | Both Texas records cover this point during their shared interval. Both expire on the tagged end date. The joint claim retains its dispute flag and source note. [Republic of Texas](https://www.openhistoricalmap.org/relation/2692792) · [Joint Mexico–Texas claim](https://www.openhistoricalmap.org/relation/2693046) |
| South Pacific, 45° S, 140° W | 1750 | The worldwide jurisdiction lookup returns an empty result. |

## Reproduction

To regenerate the tiles from the published polygons, [fetch the inputs](../../historical/README.md#offline-play-and-tests) and run `uv run packaging/bake_political_map.py`. Follow the [publication steps](../../historical/README.md#publishing-new-geometry) after changing the geometry.

For a full rebuild from the planet, run from the repository root with the osmium CLI and uv installed. The baker checks the planet SHA-256 before extraction. The tests open the resulting files and query the German reunification, the Leningrad rename, the overlapping Mexico–Texas claim and an uncovered ocean location.

```sh
uv run packaging/bake_ohm_political.py planet-261211_0000.osm.pbf
uv run packaging/bake_political_map.py
uv run tools/fonts/subset_map_names.py
uv run --with osmium==4.4.0 --with shapely==2.2.0 --with numpy==2.5.5 --with zstandard==0.25.0 python packaging/test_bake_ohm_political.py
```

Boundary geometry, historical names and original metadata are courtesy of OpenHistoricalMap contributors. Feature tags and associated credits retain the source-specific licences and attributions. Time Fly filters dates, assembles and simplifies polygons and chooses interior label points. [OpenHistoricalMap attribution and copyright](https://www.openhistoricalmap.org/copyright)

## Siberia, North America and Nunaat

[The regional selector](../../../crates/timefly_core/src/culture/regional.rs) reads two small caption tables. Each outline uses longitude then latitude. Chukotka continues east beyond 180°. At overlaps the first outline wins. Periods run in chronological order, with the last applicable caption taking precedence. Years such as 1500 select a historical period for the game. They do not date the arrival, founding or disappearance of a people. A short local caption takes the place of the broader civilization and its queued history. Events, technologies, named places and monuments retain their own selectors.

These are approximate locations for storytelling. A single label cannot represent everyone living in a river basin. The changes affect caption text only. The settlement simulation, original OHM evidence, disputed claims and globe borders keep their own data.

### Siberia and the Far East

[The Siberian table](siberia.json) groups locations around river basins, coasts and islands. Sources include James Forsyth’s [A History of the Peoples of Siberia](https://assets.cambridge.org/97805214/77710/excerpt/9780521477710_excerpt.pdf), the [Red Book of the Peoples of the Russian Empire](https://arhiiv.eki.ee/books/redbook/reference.html), including the [Shor account](https://arhiiv.eki.ee/books/redbook/shors.shtml), and the [Russian Far East reference guide](https://urbansustainability.seas.umich.edu/app/uploads/sites/2/2026/12/usrg-2004_Newell_rfe-reference-guide-book.pdf#page=182). The table follows the region through the imperial period. The main chronology resumes in 1917.

Earlier stops draw on the [Ust-Ishim finds](https://archaeology.nsc.ru/en/publications/jr-aeae-en/11-39-4/annot-16/), [medieval southern Siberia](https://www.cambridge.org/core/journals/antiquity/article/abs/sayanoaltaic-centre-of-early-medieval-cultures/8735084F1641BBB98717115667DF85EF), the [Kurykan discussion](https://archaeology.nsc.ru/wp-content/uploads/2024/01/yanvar-fevral-2024.pdf#page=3), [Bering Strait archaeology](https://www.cambridge.org/core/elements/archaeology-of-arctic-foodways/D53677C2BB8BA2A59A6B7A3DD331A1C7) and [Sakhalin chronology](https://www.cambridge.org/core/services/aop-cambridge-core/content/view/98296B9F9EF035FE8E59363825F9E5E4/S0033822200039655a.pdf/chronology_of_prehistoric_cultural_complexes_of_sakhalin_island_russian_far_east.pdf).

The political line uses a separate timeline. A numeric frontier year is an approximate regional milestone, usually the establishment of a post. Effective control varied and often came much later. Compare the [map of the stages of expansion](https://content.ucpress.edu/chapters/12780.ch02.pdf#page=6) and the [Library of Congress account of the advance](https://www.loc.gov/collections/meeting-of-frontiers/articles-and-essays/exploration/russian-discovery-of-siberia/). The game clips these corrections to the survey’s modern Russia footprint (r2890065) to keep neighbouring countries and seas outside the correction. They replace the blanket 1640–1667 observation (r2961395) only inside those areas. Local divisions remain visible.

| Area | Game convention |
| --- | --- |
| Tobol and Irtysh core | [Khanate of Sibir](https://kipcaktarihi.com/en/bilgi/khanate-of-sibir) from 1495, Russian conquest from 1582, Tsardom from 1598 |
| Tom, middle Yenisei, Lena, Baikal and Kamchatka | Regional benchmarks include 1604, 1628, 1632, 1661 and [1697](https://tile.loc.gov/storage-services/master/gdc/gdcebookspublic/20/21/38/88/92/2021388892/2021388892.pdf#page=96). The imperial name begins in 1721 only where a foothold already exists. |
| Chukotka | [Negotiations in 1778](https://cyberleninka.ru/article/n/russko-chukotskie-peregovory-1778-goda-i-prinyatie-chukchey-v-poddanstvo-rossii.pdf) mark a claim. The label leaves actual control open. |
| Transbaikalia, north bank of the Amur and Primorye | Use [Nerchinsk, Aigun and Peking](https://nsarchive2.gwu.edu/NSAEBB/NSAEBB49/sino.sov.1.pdf#page=6) in 1689, 1858 and 1860 respectively. Preserve Qing labels before the relevant transition. |
| Sakhalin | Use the [1875 exchange](https://history.state.gov/historicaldocuments/frus1945Malta/d263) and defer to Japanese records south of 50° N from the [Treaty of Portsmouth](https://history.state.gov/historicaldocuments/frus1905/d915). |

### North America

[The North American table](north-america.json) supplements the existing chronology through the 1776 flight stop. It covers selected sites and their surroundings. The principal geographical reference is the [Smithsonian map of Indigenous communities around 1600](https://www.govinfo.gov/content/pkg/GOVPUB-SI-PURL-gpo188972/pdf/GOVPUB-SI-PURL-gpo188972.pdf#page=31). Local context comes from [Parks Canada on the St. Lawrence](https://parks.canada.ca/lhn-nhs/qc/cartierbrebeuf/culture/autochtone-indigenous/natcul7), [Midland’s archaeological survey](https://www.midland.ca/en/business-development/resources/Development-Project-Resources/16728-Highway-12/2024.09.30_16728-Hwy-12_Stage-1-2-Archaeology-Report.pdf#page=10), and the National Park Service accounts of [Ohlone](https://home.nps.gov/articles/ohlones-and-coast-miwoks.htm) and [O’odham](https://home.nps.gov/articles/oodham.htm) communities.

Additional references cover [Tlingit use of Sitka](https://irma.nps.gov/DataStore/FileSource/Get/2186808?filename=Thornton1998_TlingitUse.pdf#page=41), [El Guarco Valley](https://observatorio.mj.go.cr/sites/default/files/docs/26-informe7_0.pdf#page=26), the [relocation of Panamá](https://whc.unesco.org/en/tentativelists/5970), the [Lucayans of the Bahamas](https://www.smithsonianmag.com/history/how-archaeologists-are-unearthing-the-secrets-of-the-bahamas-first-inhabitants-180983548/), [Bridgetown’s sugar trade](https://whc.unesco.org/en/decisions/4313/) and [Dominica](https://www.dominica.gov.dm/images/docs/govt_pubs/dominica_cpa_2009_main_report_final.pdf#page=50).

At Toronto, the [city’s Humber River history](https://www.toronto.ca/legdocs/mmis/2024/pb/bgrd/backgroundfile-251191.pdf#page=4) and [Toronto Purchase inquiry](https://publications.gc.ca/Collection/RC31-17-2003E.pdf#page=24) guide the cultural sequence from ancestral Wendat through Haudenosaunee to Mississaugas. The 1775 colonial jurisdiction remains Province of Quebec under the [Quebec Act](https://avalon.law.yale.edu/18th_century/quebec_act_1774.asp). [Ontario’s history](https://www.ontario.ca/page/about-ontario) distinguishes Upper Canada in 1791 from Ontario in 1867.

The collective Thirteen Colonies caption follows the local culture from [Georgia’s charter year](https://www.georgiaencyclopedia.org/articles/history-archaeology/georgia-history-overview/) until 4 July 1776. The [Virginia charter](https://www.loc.gov/collections/thomas-jefferson-papers/articles-and-essays/virginia-records-timeline-1553-to-1743/1600-to-1609/) label distinguishes a northern claim from settlement. The survey still flags the United States as disputed until the [Treaty of Paris](https://www.archives.gov/milestone-documents/treaty-of-paris-0). Other targeted corrections distinguish [New Hampshire after 1741](https://gc.nh.gov/BillHistory/SofS_Archives/2007/house/HB157H.pdf#page=17), the [Lower Counties on the Delaware](https://archives.delaware.gov/delaware-agency-histories/colonialprestatehood-records/) and [Spanish Louisiana](https://64parishes.org/entry/the-treaty-of-fontainebleau-adaptation).

Nunaat is the game’s preferred short form. English jurisdiction labels, Arctic cultural captions on the island, the landmass name and route display names use it. Source titles, data keys and local-language survey names keep their original spellings.

## China, Tibet, Taiwan, Kashmir and Ukraine

[The caption selector](../../../crates/timefly_core/src/culture/territories.rs) separates the place, the regional identity and the dated occupation label. The terminology for Tibet and the different parts of Kashmir is Time Fly's editorial choice. The sources below supply geographic and historical context. The game preserves the OHM evidence, explicit disputed claims, settlement names and globe borders. The cultural arrival has its own chronology, so a change of control need not change the local cultural name.

| Flight location | Modern English jurisdiction at regional scale | At high altitude |
| --- | --- | --- |
| Lhasa | Tibet · Chinese occupation | Tibet · Chinese occupation |
| Taipei | Taiwan | Taiwan |
| Srinagar | Jammu and Kashmir · Indian occupation | Kashmir · Indian occupation |
| Leh | Ladakh · Kashmir · Indian occupation | Kashmir · Indian occupation |
| Gilgit | Gilgit-Baltistan · Kashmir · Pakistani occupation | Kashmir · Pakistani occupation |
| Aksai Chin | Aksai Chin · Kashmir · Chinese occupation | Kashmir · Chinese occupation |
| Simferopol | Crimea · Ukraine · Russian occupation | Ukraine · Russian occupation |
| Donetsk | Ukraine · Russian occupation | Ukraine · Russian occupation |
| Kyiv and Kherson | Ukraine | Ukraine |

The additions include selected Chinese, Hindi, Urdu, Ukrainian and Russian translations. Missing translations use English.

### China, Tibet and Taiwan

- The mainland uses “China” as the short English country name. The cultural caption distinguishes the [People’s Republic from 1 October 1949](https://history.state.gov/milestones/1945-1952/chinese-rev) from the Republic of China on Taiwan.
- Taiwan and Penghu use [Japanese rule](https://1997-2001.state.gov/background_notes/taiwan_0010_bgn.html) from 8 May 1895 until 25 October 1945, then “Taiwan”. [Kinmen and Matsu](https://brill.com/display/book/9789004538153/front-1.pdf#page=8) join the Taiwan caption in 1949 and skip that colonial interval.
- The Tibet selector uses the present Tibet Autonomous Region as a geographic approximation. It covers only part of the wider Tibetan cultural region. The arrivals include the [Tibetan Empire](https://www.cambridge.org/core/books/abs/companion-to-the-global-early-middle-ages/tibet/A4AB7169D96353761C202C7992C52103) and [Ganden Phodrang](https://www.metmuseum.org/fr/toah/ht/09/ssh.html). The game uses the [agreement of 23 May 1951](https://www.cambridge.org/core/journals/china-quarterly/article/abs/origins-of-the-17point-agreement-of-23-may-1951-between-the-chinese-central-government-and-the-tibetan-local-government/832775365661C828470A93B57AE60604) as the occupation caption boundary. The [military advance](https://history.state.gov/historicaldocuments/frus1950v06/d376) began earlier.

### Kashmir

The [Kashmir Valley](https://www.iranicaonline.org/articles/kashmir-ii-persian-language-in-kashmir/) and the [Kingdom of Ladakh](https://ldma.ladakh.gov.in/dprofile.html) have separate early timelines. For modern captions, the game applies period dates to [mapped sectors](https://www.un.org/geospatial/sites/default/files/files/documents/2020/Apr/jammu_kashmir_3953_r4_dec11.pdf). Control within each sector changed at different times.

- During the [1947–49 conflict](https://peacekeeping.un.org/sites/default/files/past/unipombackgr.html) the game switches [Azad Jammu and Kashmir](https://pndajk.gov.pk/uploadfiles/downloads/AJK%20at%20a%20Glance%202010.pdf#page=5) on 24 October 1947, Jammu and Kashmir and Ladakh on 27 October, and Gilgit and Baltistan on 1 November.
- For [Aksai Chin](https://blogs.loc.gov/law/2020/07/past-bilateral-border-agreements-between-china-and-india-and-the-june-15th-clash/) and the [Shaksgam Valley](https://idsa.in/system/files/comments/sf-china-occupied-kashmir-srchinoy.pdf#page=16) the game uses 21 November 1962 and 2 March 1963 respectively. The [Siachen Glacier](https://www.pib.gov.in/PressReleaseIframePage.aspx?PRID=2017834&lang=2&reg=48) has a separate transition on 13 April 1984.

### Ukraine

The country line uses “Ukraine” from [24 August 1991](https://digitallibrary.un.org/record/127875/files/A_46_484-EN.pdf#page=2), including places where the survey lacks a modern country. Earlier Crimean captions include the [Crimean Khanate](https://www.encyclopediaofukraine.com/display.asp?linkpath=pages%5CC%5Cr%5CCrimeanKhanate.htm) and [Soviet Ukraine](https://www.encyclopediaofukraine.com/display.asp?linkpath=pages%5CU%5CK%5CUkrainianSovietSocialistRepublic.htm).

The occupation line starts on [27 February 2014 in Crimea and Sevastopol and 11 May 2014 in parts of Donbas](https://hudoc.echr.coe.int/?i=001-244292). The Donbas outline approximates the area under Russian control before the full-scale invasion and excludes the rest of the two oblasts.

[The additional periods](ukraine-periods.json) give selected areas a start date and, where applicable, an exclusive end date. The outlines are hand-drawn regional approximations based on [UN occupation maps for 2022–23](https://ukraine.ohchr.org/sites/default/files/2024-04/2024-03-20%20OHCHR%20Report%20on%20Occupation%20and%20Aftermath_EN.pdf#page=13), [late 2024](https://ukraine.un.org/sites/default/files/2025-02/2024-12-31%20OHCHR%2041st%20periodic%20report%20on%20Ukraine.pdf#page=5) and [late 2025](https://ukraine.ohchr.org/sites/default/files/2025-12/2025-12-09%20OHCHR%2043rd%20periodic%20report%20on%20Ukraine%20ENG.pdf#page=5). The January 2026 stop uses that last snapshot. Coverage is incomplete, especially for short occupations and near changing front lines. A country line alone can mean the game lacks a dated outline at that location.

Local benchmarks include [Mariupol](https://documents.un.org/doc/undoc/gen/g24/037/31/pdf/g2403731.pdf#page=4), [Izium](https://www.hrw.org/report/2023/11/09/tanks-playground/attacks-schools-and-military-use-schools-ukraine) and Kherson from [2 March](https://www.ohchr.org/sites/default/files/2023-08/A_HRC_52_CRP.4_En%20%28003%29.pdf#page=19) until [11 November 2022](https://digitallibrary.un.org/record/4086986/files/A_HRC_WGAD_2025_35-EN.pdf#page=3). Kherson city and the left bank have separate intervals.

### Rebuilding the regional outlines

Download Natural Earth 5.1.2's public domain [administrative divisions](https://raw.githubusercontent.com/nvkelso/natural-earth-vector/v5.1.2/geojson/ne_10m_admin_1_states_provinces.geojson) and [disputed areas](https://raw.githubusercontent.com/nvkelso/natural-earth-vector/v5.1.2/geojson/ne_10m_admin_0_disputed_areas.geojson) into one directory and run `uv run packaging/bake_regional_captions.py /path/to/geojson`. The script verifies both SHA-256 hashes, simplifies polygons and writes [the embedded outlines](regional-outlines.json). It adds small neighbourhoods for the missing Matsu islands and expands mainland Ukraine by 0.009° to bridge narrow river channels. Local outlines take precedence over broader overlapping ones.
