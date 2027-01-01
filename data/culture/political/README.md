# Historical jurisdictions and place names

[Fetch the OpenHistoricalMap packs](../../historical/) for offline use and tests. Include `--with-inputs` to restore the three polygon shards for rebuilding the survey.

This survey preserves the political geography and place names recorded by OpenHistoricalMap contributors. Each observation has an OHM element ID and dated interval. Multiple jurisdictions can cover the same location on the same date, including explicitly disputed claims. A gap yields no observation. The game uses this survey for globe borders, settlement labels and regional flight captions. [Worldwide audit](audit.json) · [Pinned planet](https://planet.openhistoricalmap.org/planet/planet-261211_0000.osm.pbf) · [OpenHistoricalMap test feature exclusions](../../README.md#openhistoricalmap-test-features)

Of 439,631 candidate elements, 69,729 jurisdictions and 122,050 place observations were included. All 191,779 retain their own identities, with zero merged records. The importer skipped 247,852 candidates, including 157,288 with no date evidence, 35,684 with arbitrary dates and 30,940 open or linear ways. The 420,194 polygon references share 89,934 distinct stored components. The survey and ledgers occupy 102,233,330 bytes (97.5 MiB).

## Coverage and dates

The worldwide scan selects place-tagged nodes, ways and relations, administrative, political, disputed and claim boundary ways and relations, and administrative-level relations. Named place nodes supply their mapped position. Areas retain their shells, holes, islands and an interior label point on their largest component. Jurisdictions require a reconstructible polygon. Explicit cultural boundaries supply no political jurisdiction. Open boundary segments alone cannot establish jurisdiction and nested relation shells are excluded. The audit counts eligible features and lists exclusion reasons. The skipped ledger identifies individual excluded candidates.

Intervals use astronomical Gregorian years with inclusive starts and exclusive ends. Calendar precision and approximation markers remain in the source tags. Month-only observations use the start of the month for filtering. Approximate single dates use their nominal value. Uncertain EDTF ranges use the latest possible start and earliest possible end. A known start with no end runs to the end of the snapshot year. An end alone cannot establish when a name or jurisdiction began. A dated source or survey can support a single observation at its stated precision or supply the start of an interval with a documented end.

Names retain their original script and language tags. For a selected date, read the active feature's language-specific name and fall back to its local name. Alternate and former names remain source evidence. An undated alias alone supplies no period of use. Distinct features keep their identities even when they share a Wikidata ID or identical geometry.

## Files

`python3 packaging/fetch_tables.py --with-records` fetches the features, areas, credits and skipped records from Time Fly Data, and `fetch_historical.py --with-inputs` the polygon shards.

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

Globe borders start hidden. Press `B` over the globe to toggle them for the current flight session. The globe draws sovereign borders in gold and disputed outlines in amber. Below 2,500 km it also shows subdivisions through OHM administrative level 4 and allows up to six city labels. Above that altitude it shows up to three. The biggest cities in view come first, by their size in the year on show ([recorded cities](../../README.md#recorded-cities-reba-reitsma-and-seto-2016) before 1950, [Natural Earth](../../README.md#city-sizes-from-1950-natural-earth) from then on), and a big city the survey has no record of takes its name from those tables. The survey's own population tags do not count: one city in fifteen has one, and it is today's at every date. Globe lines follow the source rings simplified at 0.08°. Components narrower than 0.025° in both dimensions are omitted from the overview. [Globe with borders off and on](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/settlements/ohm-border-toggle.jpg)

Regional captions use the survey geometry, including holes and small islands. The game loads the 10° tile under the fly and uses polygon containment to select the jurisdiction. Near a settlement it looks up the dated place name. When a city and its administrative area share an identity and the source records a rename, both displays use the name attested on the selected date. Where a place record runs on past a rename that the survey records as a separate node, the game ends the old name when the new one starts: Kou reads as Honolulu from 1809, when Kamehameha I moved his court there and the survey's Honolulu node begins. Documented competing claims remain visible. In gaps, the existing settlement and regional caption behavior takes over.

Names default to English. Use `--map-language=ru` on desktop or `?map-language=ru` on the web to request another language. The lookup tries the requested language tag, its parent language and finally the local name.

On the English map no name shows in another script. About 3,000 survey names record no English name, only a local one such as 成都市, Казань or دبي: cities and towns on the globe, and the districts, villages, squares and old provinces that regional captions name close up. A few tag a local name as English (両国三-chome). [english-names.json](english-names.json) gives each of those names its English form, which the English map uses in their place: the usual English name where there is one (Chengdu, Kazan, Dubai, Kyoto, Corfu), otherwise a standard romanization (Hanyu Pinyin with county, district, prefecture and commune suffixes in English; Hepburn without macrons, with chōme as "3-chome"; Revised Romanization for Korean; BGN/PCGN for Russian and the national systems for Ukrainian, Serbian and Kazakh names; Vietnamese names in the Vietnamese alphabet). Tests fail if any globe city label or any place or jurisdiction name in the caption tiles has a letter outside the Latin script on the English map, and list the names to add after a survey update. Other map languages keep the survey's own names.

Where the survey names no local division today, the line takes [today's district](../districts/).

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
- Before the Mandate ended, each era reads as an occupation or as the people's own (see "Palestine's and Malta's long runs"); the regional period names fill only the eras of the people's own states and the survey's gaps there.
- The [British campaign](https://www.palquest.org/en/overallchronology?nid=29896) spans 1917–18. The [UN committee report](https://www.un.org/unispal/document/auto-insert-179435/) distinguishes military administration, civil administration from 1 July 1920 and the formal Mandate from 29 September 1923. The game follows the [OHM handover on 14 May 1948](https://www.openhistoricalmap.org/relation/2848316) at day precision. The [British notice](https://www.un.org/unispal/en/document/auto-insert-212055) places legal termination at midnight that night.
- Within Gaza, the West Bank and East Jerusalem, the game separates “Palestine” from the dated administration or occupation. The [UN survey](https://www.un.org/unispal/en/document/auto-insert-206942) describes Egyptian and Jordanian administration; since the Asia pass Gaza under Egypt reads as an occupation (see "Asia's ended conquests"). The Gaza line retains the [All-Palestine Government](https://www.openhistoricalmap.org/relation/2855300) and the [1956 occupation](https://www.openhistoricalmap.org/relation/2855299), using [7 March 1957](https://digitallibrary.un.org/nanna/record/842713/files/A_3568-EN.pdf) for withdrawal. The game uses regional transitions on [6 June 1967 in Gaza](https://www.openhistoricalmap.org/relation/2855298), [7 June in East Jerusalem](https://www.un.org/unispal/en/document/auto-insert-195301) and [10 June in the West Bank](https://www.openhistoricalmap.org/relation/2734972). The occupation label continues across the 1994 and 2005 OHM boundary changes in all three areas, following the territorial scope of the [2024 ICJ advisory opinion](https://www.un.org/unispal/document/summary-of-the-icj-order-icj-19jul24/).

### Footprints

[palestine.json](palestine.json) contains four sets of rings with implicit closing edges in the tile coordinate format. The [Mandate outline](https://www.openhistoricalmap.org/relation/2848316) limits the scope of local history without asserting ancient borders. The [Gaza Strip](https://www.openhistoricalmap.org/relation/2734967) and [West Bank](https://www.openhistoricalmap.org/relation/2734973) footprints apply across changes of administration. East Jerusalem is an approximation. The baker takes the part of the [1967 district](https://www.openhistoricalmap.org/relation/2744261) outside the [earlier district](https://www.openhistoricalmap.org/relation/2744262) that lay within [prewar Jordan](https://www.openhistoricalmap.org/relation/2744318), keeping the connected component containing the Old City. This avoids including disconnected slivers along the simplified district edges.

After fetching the survey with `--with-inputs`, rebuild the footprints with `PYTHONPATH=tools/bake uv run tools/bakers/bake_palestine_captions.py`. The game embeds this small file so cultural arrivals work even before a political tile loads. The downloaded survey packs need no changes.

## Verification cases

| Location | Dates checked | Expected observations |
| --- | --- | --- |
| Leipzig and Cologne | 2 and 3 October 1990 | The two cities are on opposite sides of the East–West German border on 2 October. The unified German relation covers both on 3 October. [East Germany](https://www.openhistoricalmap.org/relation/2692241) · [West Germany](https://www.openhistoricalmap.org/relation/2743610) · [Germany](https://www.openhistoricalmap.org/relation/2692699) |
| Saint Petersburg | August and October 1991 | The source switches from Ленинград (Leningrad) to Санкт-Петербург (Saint Petersburg) in September, recorded to the month. [Earlier name](https://www.openhistoricalmap.org/node/2094245997) · [Later name](https://www.openhistoricalmap.org/node/2094245996) |
| 33.92° N, 103.26° W | 1–2 March 1836 and 27–28 December 1845 | Both Texas records cover this point during their shared interval. Both expire on the tagged end date. The joint claim retains its dispute flag and source note. [Republic of Texas](https://www.openhistoricalmap.org/relation/2692792) · [Joint Mexico–Texas claim](https://www.openhistoricalmap.org/relation/2693046) |
| South Pacific, 45° S, 140° W | 1750 | The worldwide jurisdiction lookup returns an empty result. |

## Reproduction

To regenerate the tiles from the published polygons, [fetch the inputs](../../historical/README.md#offline-play-and-tests) and run `uv run tools/bakers/bake_political_map.py`. Follow the [publication steps](../../historical/README.md#publishing-new-geometry) after changing the geometry.

For a full rebuild from the planet, run from the repository root with the osmium CLI and uv installed. The baker checks the planet SHA-256 before extraction. The tests open the resulting files and query the German reunification, the Leningrad rename, the overlapping Mexico–Texas claim and an uncovered ocean location.

```sh
uv run tools/bakers/bake_ohm_political.py planet-261211_0000.osm.pbf
uv run tools/bakers/bake_political_map.py
uv run tools/fonts/subset_map_names.py
uv run --with osmium==4.4.0 --with shapely==2.2.0 --with numpy==2.5.5 --with zstandard==0.25.0 python tools/bakers/test_bake_ohm_political.py
```

Boundary geometry, historical names and original metadata are courtesy of OpenHistoricalMap contributors. Feature tags and associated credits retain the source-specific licences and attributions. Time Fly filters dates, assembles and simplifies polygons and chooses interior label points. [OpenHistoricalMap attribution and copyright](https://www.openhistoricalmap.org/copyright)

## Siberia, the Volga, the Caucasus, North America and Nunaat

[The regional selector](../../../crates/timefly_core/src/culture/regional.rs) reads three small caption tables. Each outline uses longitude then latitude. Chukotka continues east beyond 180°. At overlaps the first outline wins. Periods run in chronological order, with the last applicable caption taking precedence. Years such as 1500 select a historical period for the game. They do not date the arrival, founding or disappearance of a people. A short local caption takes the place of the broader civilization and its queued history. Events, technologies, named places and monuments retain their own selectors.

These are approximate locations for storytelling. A single label cannot represent everyone living in a river basin. The changes affect caption text only. The settlement simulation, original OHM evidence, disputed claims and globe borders keep their own data.

### Lands taken by Russia

Russia conquered the Volga khanates in 1552–56, Sibir from 1582, the rest of Siberia and the Far East in the 1600s to 1800s, and the North Caucasus by 1864. Where the tables below place a people, the game names them in their own words and calls the rule that followed an occupation. The peoples' line runs on to the present, as Inuit · Nunaat and Sámi · Sápmi do, so the Soviet Union no longer stands in for it at 1929. The political line keeps the survey's dated division (governorate, ASSR, oblast or republic) and puts the occupation in the country's slot. From high up it names the peoples' lands instead. Moscow's own lands keep the survey's country.

| Period | Political line |
| --- | --- |
| From the takeover to 29 December 1922 (Tsardom, Empire, Civil War) | Russian occupation |
| From the [Union treaty of 30 December 1922](https://en.wikipedia.org/wiki/Treaty_on_the_Creation_of_the_Union_of_Soviet_Socialist_Republics) to 25 December 1991 | Soviet occupation, as in the Baltic states |
| From 26 December 1991, when the survey's Russia record starts | Russian occupation |

| Sample | Peoples' line | Political line, close | Political line, high |
| --- | --- | --- | --- |
| Yakutsk, 1857 | Sakha · Lena and Vilyuy | Yakutsk Oblast · Russian occupation | Sakha lands · Russian occupation |
| Yakutsk, 1929 | Sakha · Lena and Vilyuy | Yakut ASSR · Soviet occupation | Sakha lands · Soviet occupation |
| Yakutsk, 2026 | Sakha · Lena and Vilyuy | Republic of Sakha · Russian occupation | Sakha lands · Russian occupation |
| Kazan, 1776 | Kazan Tatars · Middle Volga | Kazan Governorate · Russian occupation | Tatar lands · Russian occupation |
| Grozny, 2026 | Nokhchi (Chechens) and Ghalghai (Ingush) · North Caucasus | Chechen Republic · Russian occupation | Nokhchi and Ghalghai lands · Russian occupation |
| Kunashir, 2026 | Ainu heritage · Kuril Islands | Kuril Islands · Russian occupation | Kuril Islands · Russian occupation |

Names follow what each people calls itself. Where English writers long used an outside name, the caption adds it in brackets once: Luoravetlan (Chukchi), Nymylan and Chavchu (Koryak), Odul (Yukaghir) and Nani (Ulchi), from the [Red Book of the Peoples of the Russian Empire](https://arhiiv.eki.ee/books/redbook/reference.html) pages on the [Chukchi](https://arhiiv.eki.ee/books/redbook/chukchis.shtml), [Koryaks](https://arhiiv.eki.ee/books/redbook/koryaks.shtml), [Yukaghirs](https://arhiiv.eki.ee/books/redbook/yukaghirs.shtml) and [Ulchis](https://arhiiv.eki.ee/books/redbook/ulchis.shtml). Buryaad and Tyva replace the Russian-derived Buryat and Tuvan. Sakha, Evenki ([formerly called Tungus](https://arhiiv.eki.ee/books/redbook/evenks.shtml)), Even, Nenets, Khanty, Mansi, Ket, Selkup, Nivkh, Nanai, Udege and Itelmen were already the peoples' own names. Khakas stays: the people [adopted it from 1930](https://arhiiv.eki.ee/books/redbook/khakass.shtml). Further west, Bashqort, Erzya and Moksha, Nokhchi, Ghalghai, Adyghe and Iron and Digor are the peoples' own names for those the Russian sources call Bashkirs, Mordvins, Chechens, Ingush, Circassians and Ossetians. The [Minority Rights Group directory](https://minorityrights.org/country/russia/) covers the [Sakha](https://www.refworld.org/reference/countryrep/mrgi/2018/en/64904), [Tatars](https://www.refworld.org/docid/49749cb62d.html), [Chuvash](https://minorityrights.org/communities/chuvash/), [Mari](https://minorityrights.org/communities/mari/), [Bashkirs](https://www.refworld.org/reference/countryrep/mrgi/2018/64867) and [Kalmyks](https://www.refworld.org/reference/countryrep/mrgi/2018/en/64935).

Survey towns inside these lands that carry only a Russian name read in Latin letters on the English map, after the BGN/PCGN romanization (Красноярск → Krasnoyarsk). Other map languages keep the survey's name. Russian-founded towns keep their own names.

### Siberia and the Far East

[The Siberian table](siberia.json) groups locations around river basins, coasts and islands. Sources include James Forsyth’s [A History of the Peoples of Siberia](https://assets.cambridge.org/97805214/77710/excerpt/9780521477710_excerpt.pdf), the [Red Book of the Peoples of the Russian Empire](https://arhiiv.eki.ee/books/redbook/reference.html), including the [Shor account](https://arhiiv.eki.ee/books/redbook/shors.shtml), and the [Russian Far East reference guide](https://urbansustainability.seas.umich.edu/app/uploads/sites/2/2026/12/usrg-2004_Newell_rfe-reference-guide-book.pdf#page=182). The table follows the region to the present. A district's `land` names the peoples' lands for the high political line. The Nenets tundra west of the Urals, around the Pechora, joins the table with [Pustozersk, founded in 1499](https://en.wikipedia.org/wiki/Pustozersk). The Arin, assimilated by the 1700s, give way to Khakas communities on the middle Yenisei from 1800.

Earlier stops draw on the [Ust-Ishim finds](https://archaeology.nsc.ru/en/publications/jr-aeae-en/11-39-4/annot-16/), [medieval southern Siberia](https://www.cambridge.org/core/journals/antiquity/article/abs/sayanoaltaic-centre-of-early-medieval-cultures/8735084F1641BBB98717115667DF85EF), the [Kurykan discussion](https://archaeology.nsc.ru/wp-content/uploads/2024/01/yanvar-fevral-2024.pdf#page=3), [Bering Strait archaeology](https://www.cambridge.org/core/elements/archaeology-of-arctic-foodways/D53677C2BB8BA2A59A6B7A3DD331A1C7) and [Sakhalin chronology](https://www.cambridge.org/core/services/aop-cambridge-core/content/view/98296B9F9EF035FE8E59363825F9E5E4/S0033822200039655a.pdf/chronology_of_prehistoric_cultural_complexes_of_sakhalin_island_russian_far_east.pdf).

The political line uses a separate timeline. A numeric frontier year is an approximate regional milestone, usually the establishment of a post. Effective control varied and often came much later. Compare the [map of the stages of expansion](https://content.ucpress.edu/chapters/12780.ch02.pdf#page=6) and the [Library of Congress account of the advance](https://www.loc.gov/collections/meeting-of-frontiers/articles-and-essays/exploration/russian-discovery-of-siberia/). The game clips these corrections to the survey’s modern Russia footprint (r2890065) to keep neighbouring countries and seas outside the correction. They replace the blanket 1640–1667 observation (r2961395) only inside those areas. Local divisions remain visible.

| Area | Game convention |
| --- | --- |
| Tobol and Irtysh core | [Khanate of Sibir](https://kipcaktarihi.com/en/bilgi/khanate-of-sibir) from 1495, Russian conquest from 1582, occupation from 1598 |
| Tom, middle Yenisei, Lena, Baikal and Kamchatka | Regional benchmarks include 1604, 1628, 1632, 1661 and [1697](https://tile.loc.gov/storage-services/master/gdc/gdcebookspublic/20/21/38/88/92/2021388892/2021388892.pdf#page=96). The occupation begins only where a foothold already exists. |
| Chukotka | [Negotiations in 1778](https://cyberleninka.ru/article/n/russko-chukotskie-peregovory-1778-goda-i-prinyatie-chukchey-v-poddanstvo-rossii.pdf) mark a Russian claim. The label leaves actual control open until Soviet rule from 1922. |
| Tuva | Uryankhay Krai, a Russian protectorate, from 1914. The Tuvan People's Republic keeps its survey record from 14 August 1921 until [annexation on 11 October 1944](https://en.wikipedia.org/wiki/Tuvan_People%27s_Republic). |
| Transbaikalia, north bank of the Amur and Primorye | Use [Nerchinsk, Aigun and Peking](https://nsarchive2.gwu.edu/NSAEBB/NSAEBB49/sino.sov.1.pdf#page=6) in 1689, 1858 and 1860 respectively. Preserve Qing labels before the relevant transition. |
| Sakhalin and the Kurils | Use the [1875 exchange](https://history.state.gov/historicaldocuments/frus1945Malta/d263) and defer to Japanese records south of 50° N from the [Treaty of Portsmouth](https://history.state.gov/historicaldocuments/frus1905/d915). Japan's 1920–25 hold on northern Sakhalin keeps the survey's line. Southern Sakhalin reads as occupied from 25 August 1945 and the Kurils from 18 August (north of 46.5° N) and [5 September 1945](https://en.wikipedia.org/wiki/Kuril_Islands_dispute). |

### The Volga, the Urals and the North Caucasus

[The Volga, Ural and Caucasus table](volga-ural.json) works like the Siberian one and follows it at overlaps. Before each takeover the survey's khanates stay in the political line.

| Area | Peoples' line | Occupation from |
| --- | --- | --- |
| Middle Volga | Volga Bulgars from 900, Kazan Tatars from 1438 | [Fall of Kazan](https://en.wikipedia.org/wiki/Siege_of_Kazan), 1552 |
| Volga right and left banks, Kama and Vyatka, Sura and Moksha | Chuvash, Mari, Udmurt, Erzya and Moksha (Mordvins) | 1551–52, with the Kazan conquest |
| Lower Volga | Astrakhan Tatars and Nogais | [Astrakhan](https://en.wikipedia.org/wiki/Russian_conquest_of_the_Astrakhan_Khanate), 1556 |
| Southern Urals | Bashqort (Bashkirs) | 1557, when the Bashkir tribes accepted the tsar |
| Volga steppe (Samara, Saratov) | Nogais, then Nogais, Kalmyks and Volga Tatars from 1765 | Samara's fort, 1586 |
| Caspian steppe | Nogais, then Kalmyks from 1630 | End of the Kalmyk Khanate, 1771 |
| Vychegda, Pechora and upper Kama | Komi, Komi-Permyak | From the table's first year, 1495 (Great Perm fell in 1472) |
| Dagestan | Avars, Dargins, Kumyks, Lezgins and Laks | [Treaty of Gulistan](https://en.wikipedia.org/wiki/Treaty_of_Gulistan), 1813 |
| Ossetia | Iron and Digor (Ossetians) | 1774 |
| Chechnya and Ingushetia | Nokhchi (Chechens) and Ghalghai (Ingush) | End of the [Caucasian War](https://en.wikipedia.org/wiki/Caucasian_War) in the east, 1859 |
| Northwest Caucasus and Kabarda | Adyghe (Circassians), Adyghe (Kabardians) and Balkars | [1864](https://en.wikipedia.org/wiki/Circassian_genocide), where the survey's Circassia record ends |

### North America

[The North American table](north-america.json) supplements the existing chronology through the 1776 flight stop. It covers selected sites and their surroundings. The principal geographical reference is the [Smithsonian map of Indigenous communities around 1600](https://www.govinfo.gov/content/pkg/GOVPUB-SI-PURL-gpo188972/pdf/GOVPUB-SI-PURL-gpo188972.pdf#page=31). Local context comes from [Parks Canada on the St. Lawrence](https://parks.canada.ca/lhn-nhs/qc/cartierbrebeuf/culture/autochtone-indigenous/natcul7), [Midland’s archaeological survey](https://www.midland.ca/en/business-development/resources/Development-Project-Resources/16728-Highway-12/2024.09.30_16728-Hwy-12_Stage-1-2-Archaeology-Report.pdf#page=10), and the National Park Service accounts of [Ohlone](https://home.nps.gov/articles/ohlones-and-coast-miwoks.htm) and [O’odham](https://home.nps.gov/articles/oodham.htm) communities.

Additional references cover [Tlingit use of Sitka](https://irma.nps.gov/DataStore/FileSource/Get/2186808?filename=Thornton1998_TlingitUse.pdf#page=41), [El Guarco Valley](https://observatorio.mj.go.cr/sites/default/files/docs/26-informe7_0.pdf#page=26), the [relocation of Panamá](https://whc.unesco.org/en/tentativelists/5970), the [Lucayans of the Bahamas](https://www.smithsonianmag.com/history/how-archaeologists-are-unearthing-the-secrets-of-the-bahamas-first-inhabitants-180983548/), [Bridgetown’s sugar trade](https://whc.unesco.org/en/decisions/4313/) and [Dominica](https://www.dominica.gov.dm/images/docs/govt_pubs/dominica_cpa_2009_main_report_final.pdf#page=50).

The Southeast after the Mississippian towns (1600 on), for the 1600 and 1655 stops: [Natchez](https://en.wikipedia.org/wiki/Natchez_people), [Choctaw](https://en.wikipedia.org/wiki/Choctaw), [Chickasaw](https://en.wikipedia.org/wiki/Chickasaw), [Muscogee](https://en.wikipedia.org/wiki/Muscogee), [Cherokee](https://en.wikipedia.org/wiki/Cherokee), [Quapaw](https://en.wikipedia.org/wiki/Quapaw) and [Shawnee](https://en.wikipedia.org/wiki/Shawnee); in Florida [Apalachee](https://en.wikipedia.org/wiki/Apalachee), [Tequesta](https://en.wikipedia.org/wiki/Tequesta) and the Timucua from St. Augustine’s founding (1565); on the Potomac the [Piscataway](https://en.wikipedia.org/wiki/Piscataway_people). The boxes stand for each people’s towns, not their borders.

At Toronto, the [city’s Humber River history](https://www.toronto.ca/legdocs/mmis/2024/pb/bgrd/backgroundfile-251191.pdf#page=4) and [Toronto Purchase inquiry](https://publications.gc.ca/Collection/RC31-17-2003E.pdf#page=24) guide the cultural sequence from ancestral Wendat through Haudenosaunee to Mississaugas. The 1775 colonial jurisdiction remains Province of Quebec under the [Quebec Act](https://avalon.law.yale.edu/18th_century/quebec_act_1774.asp). [Ontario’s history](https://www.ontario.ca/page/about-ontario) distinguishes Upper Canada in 1791 from Ontario in 1867.

The collective Thirteen Colonies caption follows the local culture from [Georgia’s charter year](https://www.georgiaencyclopedia.org/articles/history-archaeology/georgia-history-overview/) until 4 July 1776. The [Virginia charter](https://www.loc.gov/collections/thomas-jefferson-papers/articles-and-essays/virginia-records-timeline-1553-to-1743/1600-to-1609/) label distinguishes a northern claim from settlement. The survey still flags the United States as disputed until the [Treaty of Paris](https://www.archives.gov/milestone-documents/treaty-of-paris-0). Other targeted corrections distinguish [New Hampshire after 1741](https://gc.nh.gov/BillHistory/SofS_Archives/2007/house/HB157H.pdf#page=17), the [Lower Counties on the Delaware](https://archives.delaware.gov/delaware-agency-histories/colonialprestatehood-records/) and [Spanish Louisiana](https://64parishes.org/entry/the-treaty-of-fontainebleau-adaptation).

Nunaat is the game’s preferred short form. English jurisdiction labels, Arctic cultural captions on the island, the landmass name and route display names use it. Source titles, data keys and local-language survey names keep their original spellings.

## Modern states and provinces

India, China, Russia and the United States use three display levels. The country is level 1, the state, province, federal subject or equivalent is level 2, and a metro area, county or district is level 3. The flight shows the most specific name first. At high altitude only the country remains in the political line. Dated regional rules for Kashmir, Tibet, Taiwan and occupied parts of Ukraine still take priority.

| Sample at the 2026 stop | Place line | Regional jurisdiction line | High altitude |
| --- | --- | --- | --- |
| Mumbai | Mumbai | Maharashtra · India | India |
| Indore city centre | Indore | Madhya Pradesh · India | India |
| Indore district outside the city label | — | Indore · Madhya Pradesh · India | India |
| Palakkad district | — | Palakkad District · Kerala · India | India |
| Guangzhou | Guangzhou | Guangdong · China | China |
| Pukou district | — | 浦口区 · Jiangsu · China | China |
| Central Moscow | Manezhnaya Square | Tverskoy District · Moscow · Russia | Russia |
| Saint Petersburg | Saint Petersburg | Russia | Russia |

The survey retains its own administrative levels. The game reads the active country record (OHM level 2) for India from 26 January 1950 and the People’s Republic of China from 1 October 1949. It keeps the state or province (OHM level 4, or level 3 where applicable) alongside a more local record (OHM level 5 or higher). Among overlapping local records the most recent start wins, so the older South Malabar name does not displace Palakkad. Disputed records remain visible. A name on the place line appears only once. Gaps in the survey can leave a level empty.

The survey’s modern Russia record starts on 26 December 1991. The game shows the federal subject (usually OHM level 4) and skips the larger federal district grouping. In the [lands taken by Russia](#lands-taken-by-russia) the occupation takes the country's slot. Where an autonomous okrug sits inside an oblast in the survey, the okrug takes the regional slot. For example, Salekhard shows Yamalo-Nenets Autonomous Okrug instead of Tyumen Oblast. The most specific local division wins, so Tverskoy District takes precedence over Moscow’s Central Administrative Okrug. The English map supplies translations for Moscow districts that have only Russian names in the survey.

The United States uses the same three levels at every stop from 1783, when the survey's country record is named United States. The state, territory or district (OHM level 4) comes second and the county, parish, borough or consolidated city-county (OHM level 6) third. Cities (level 8) stay on the place line. The survey also groups the country with its overseas territories as a level 1 “United States Empire”, which the caption skips. A state keeps its slot beside a city of the same name, and a city-county named like the city on the place line is shown once. The survey records Washington, D.C. twice, so the federal district appears once. Hawaiʻi keeps its own territory and state wording, with the survey's county added in front.

| Sample | Place line | Regional jurisdiction line | High altitude |
| --- | --- | --- | --- |
| Columbus, Ohio, 1857 | — | Franklin County · Ohio · United States | United States |
| Denver, 1857 | — | Arapahoe County · Kansas Territory · United States | United States |
| St. Louis, 1929 | St. Louis | Missouri · United States | United States |
| Manhattan, 1991 | New York | New York County · New York · United States | United States |
| Kailua, Oʻahu, 1929 | — | Honolulu County · Territory of Hawaiʻi · United States | United States |
| San Juan, 2026 | San Juan | Puerto Rico · United States | United States |

The [mainland province supplement](china-provinces.json) covers 30 provincial divisions using Natural Earth 5.1.2. The regional baker generates both outline files together. From the 1991 stop the game uses these approximate outlines for English names and to fill missing provinces in other map languages. Chongqing uses Sichuan until the [municipality’s inauguration on 18 June 1997](https://cq.gov.cn/zjcq/sqgk/cqsq/202412/t20241231_14378256.html). Hong Kong and Macao have their own geographic selectors.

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

- The mainland uses “China” as the short English country name. The survey's [People’s Republic record from 1 October 1949](https://history.state.gov/milestones/1945-1952/chinese-rev) supplies it. No arrival caption names the government in mainland China, Taiwan, Hanoi or Ukraine at the stops from 1950, so the place line opens there as it does elsewhere.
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

First [fetch the OHM caption tiles](../../historical/README.md#offline-play-and-tests) and install the `zstd` CLI. Download Natural Earth 5.1.2's public domain [administrative divisions](https://raw.githubusercontent.com/nvkelso/natural-earth-vector/v5.1.2/geojson/ne_10m_admin_1_states_provinces.geojson) and [disputed areas](https://raw.githubusercontent.com/nvkelso/natural-earth-vector/v5.1.2/geojson/ne_10m_admin_0_disputed_areas.geojson) into one directory and run `PYTHONPATH=tools/bake uv run tools/bakers/bake_regional_captions.py /path/to/geojson`. The script verifies the SHA-256 hashes of both files and the OHM tile, simplifies polygons and writes [the embedded outlines](regional-outlines.json). It adds small neighbourhoods for the missing Matsu islands and expands mainland Ukraine by 0.009° to bridge narrow river channels. Local outlines take precedence over broader overlapping ones.

## Living communities and historical occupations

The [cultural selector](../../../crates/timefly_core/src/culture/homelands.rs) keeps a people visible across changes of government. It leaves the original chronology and its end dates intact. In a regional flight, the player sees a cultural arrival, sometimes followed by another community’s caption. The [political selector](../../../crates/timefly_core/src/culture/occupations.rs) dates the administration or occupation independently. The underlying survey still supplies place names, explicit disputed records and globe outlines. These additions use English, with local spellings for many names.

### Community coverage

[Local examples](homelands.json) use hand-drawn neighbourhoods in longitude, latitude order. Each `from` year marks when a caption becomes eligible in the game. It does not date the origin of a people. The game allows overlap and reads matching entries in file order. Regional examples use simplified land outlines from [the baker](../../../tools/bakers/bake_regional_captions.py). They are approximate geographic references. They cannot establish exclusive land rights, settlement density or precise historical frontiers.

| Area | In flight |
| --- | --- |
| Pacific Northwest | From 1785 the [Haida Nation](https://www.haidanation.ca/wp-content/uploads/2024/04/GG-Haida-Title-Lands-Agreement-April-6-2024.pdf#page=1) continues on Haida Gwaii and the [Makah](https://makah.com/wp-content/uploads/2018/05/District-Courts-Findings-of-Fact-and-Conclusions-of-Law-and-Memorandum-Order.pdf#page=64) around Cape Flattery and Neah Bay. |
| Haudenosaunee | Selected [ancestral homelands](https://www.oneidaindiannation.com/wp-content/uploads/2023/02/Historical-Timeline-2023.pdf#page=2) carry local names in New York. The table distinguishes [Akwesasne](https://www.akwesasne.ca/about-us/our-community/) on both sides of the modern border, [Six Nations of the Grand River from 1784](https://www.ontario.ca/page/six-nations-grand-river) and the Tuscarora community near Niagara. The general New York fallback stays south of Lake Ontario. |
| Canada | From 1785, after the chronology ends, about fifty nations name the cities and regions, from the Musqueam, Squamish and Tsleil-Waututh at Vancouver to the Mi’kmaq at Kjipuktuk (Halifax); the Red River line starts in 1815 and Batoche in 1872. The Yellowknives Dene, the Kwanlin Dün and Ta’an Kwäch’än and Denendeh start in 1300, as the Arctic outline now stops at the tree line. The list is under [Canada](#canada). |
| United States | From 1785, after the chronology ends, about ninety nations and reservations name the cities and regions, from the Lenape at Lenapehoking (Manhattan) to the Tongva at Tovaangar (Los Angeles), the Dena’ina at Anchorage and the CHamoru on Guåhan; reservations start when they were set apart and the Indian Territory nations at their removal. The Diné line at Window Rock starts in 1500. The list is under [United States](#united-states). |
| Arctic | From 1950 the game continues **Inuit · Nunaat**. In Canada the [four regions of Inuit Nunangat](https://itk.ca/wp-content/uploads/2026/06/Inuit-Nunangat_Poverty_Reduction-Strategy-FINAL.pdf#page=7) distinguish Iqaluit, Kuujjuaq, Nain and Inuvik. These are regional names in the cultural line. Political dates remain separate. Northern Alaska has an [Iñupiat](https://www.nps.gov/locations/alaska/native-heritage-inup.htm) example. |
| Sápmi | A continuous [Sámi caption](https://www.saamicouncil.net/en/euu) crosses parts of Norway, Sweden, [Finland](https://matkailu.samediggi.fi/en/sanasto/sami-homeland/) and Russia. It starts at the 1000 CE regional benchmark. |
| Ainu lands | [Ainu history](https://ainu-upopoy.jp/cn/wp-content/uploads/sites/4/2020/08/Map.pdf#page=1) extends across Ezo, [renamed Hokkaidō in 1869](https://www.pref.hokkaido.lg.jp/sm/mnj/d/faq/faq02.html), the Kurils and southern Sakhalin. The political line distinguishes the interior from the [Matsumae settlements](https://www.kantei.go.jp/jp/singi/ainusuishin/pdf/final_report.pdf#page=13) before direct shogunal intervention. The northern Kurils use “Ainu heritage” from 1884, and southern Sakhalin and the remaining Kurils from 1945, reflecting [forced relocations](https://grammar.aynu.org/grammar/ainu-people-homeland-history). |
| Australia | After the 1788 cutoff, [Aboriginal and Torres Strait Islander peoples](https://aiatsis.gov.au/explore/map-indigenous-australia) continue across Australia. Examples include Gadigal at Sydney Cove, [Wurundjeri Woi-wurrung and Bunurong](https://whatson.melbourne.vic.gov.au/static/pdf/bike-southbank-docklands.pdf#page=2) around Melbourne, [Kaurareg](https://www.tsra.gov.au/wp-content/tsra-archive/data/assets/pdf_file/0017/1772/torres20strait20land_sea_mgt20strategy20final20edit20060106.pdf#page=24) on the inner Torres Strait islands and [Meriam](https://www.tsra.gov.au/news/queensland-museum-signs-historic-custodianship-of-weswes-corals/) on Mer. From 1788 about fifty nations name their Country around the cities and in each state; the list is under [Australia](#australia). |
| Aotearoa | From the [1280 settlement benchmark](https://teara.govt.nz/en/history/page-1) the Māori caption uses Aotearoa. Local captions can follow it before and after 1840. [Ngāti Whātua Ōrākei](https://ngatiwhatuaorakei.com/media/zaall3nw/te-pou-o-ka-hu-po-kere-the-iwi-management-plan-for-nga-ti-wha-tua-o-rakei-2018.pdf#page=4) and [Ngāi Tūāhuriri](https://ngaitahu.iwi.nz/ngai-tahu/papatipu-runanga/ngai-tuahuriri/) are examples among [overlapping communities](https://teara.govt.nz/en/take-whenua-maori-land-tenure/page-1). Every city and main district has an iwi caption; the list and its sources are under [Aotearoa and Rēkohu](#aotearoa-and-rēkohu). |
| Araucanía | The Mapuche caption continues through Spanish and Chilean claims, the [1862–83 occupation](https://www.memoriachilena.gob.cl/602/w3-article-96470.html) and into the [present](https://www.unesco.org/es/articles/ministerio-de-educacion-de-chile-distribuyo-27-mil-ejemplares-de-libro-en-mapuzungun-impulsado-por). The political correction uses today’s Araucanía outline. The wider cultural fallback uses the southern Chile region. |
| Hawaiʻi | **Kānaka Maoli · Hawaiʻi** continues after 1795. The political sequence distinguishes [Kauaʻi until 1810](https://www2.hawaii.edu/~anu/pdf/Hawaii_Sovereignty_and_Survival_%28Sai%29.pdf#page=6), the Kingdom, [overthrow, provisional government, republic and annexation](https://www.archives.gov/milestone-documents/joint-resolution-for-annexing-the-hawaiian-islands), territory and statehood. The main islands display a single US country label. The narrative font includes the Hawaiian ʻokina. |

### Aotearoa and Rēkohu

- The game names [iwi and hapū](https://teara.govt.nz/en/nga-ropu-maori-organisations/page-1) before the colonial period. Local arrivals start around Rotorua ([Te Arawa](https://teara.govt.nz/en/te-arawa)) in 1500, the Bay of Islands ([Ngāpuhi](https://teara.govt.nz/mi/northland-region/page-5)) and the Waikato River (Waikato-Tainui) in 1650, and [Tāmaki Makaurau](https://teara.govt.nz/mi/nga-iwi-o-tamaki/page-3) and [Canterbury](https://ngaitahu.iwi.nz/opportunities-and-resources/publications/te-karaka/a-relationship-of-many-chapters/) in 1750. These rounded thresholds limit how far the game projects a local name into earlier periods.
- Northland stands in for the northern signatories of [He Whakaputanga on 28 October 1835](https://nzhistory.govt.nz/media/interactive/he-whakaputanga-declaration-independence-1835). It switches to Te Tiriti on 6 February 1840. The [Waitangi Tribunal’s northern inquiry](https://www.waitangitribunal.govt.nz/en/news/report-on-stage-1-of-the-te-paparahi-o-te-raki-inquiry-released) informs the distinction between Māori authority and the Crown’s claim. From [21 May 1840](https://nzhistory.govt.nz/letters-patent-issued-making-new-zealand-a-colony-separate-from-new-south-wales) the main islands show the British claim and from 3 May 1841 the separate colony. A central Waikato sample shows the [Kīngitanga](https://teara.govt.nz/en/kingitanga-the-maori-king-movement) from 1858 and the [invasion from 12 July 1863](https://nzhistory.govt.nz/british-forces-invade-the-waikato) through 1864. The movement continues beyond this wartime caption. The survey resumes at Dominion status in 1907.
- [Rēkohu](https://teara.govt.nz/mi/chatham-islands/print) has its own sequence. Moriori continue from the 1500 benchmark. From 17 November 1835 the game adds Ngāti Mutunga and Ngāti Tama, with occupation in the political line. The political survey resumes in 1842 when the islands were declared part of the colony. The baker widens the islands' outline by 0.02° so that Waitangi township, on the generalized shore of Petre Bay, is inside it.
- Iwi of the other cities and districts. Each `from` year is a rounded benchmark, not a founding date. 1750 marks iwi established by the 1776 stop. 1800 follows Ngāi Tahu's late 18th-century settlement of the Otago coast and Ngāi Te Rangi's move to Tauranga. 1830 follows the migrations of the mid-1820s to Te Whanganui-a-Tara and Te Tau Ihu.

| Caption | From | Source |
| --- | --- | --- |
| Ngāti Toa Rangatira · Porirua | 1830 | [Ngāti Toarangatira](https://teara.govt.nz/en/ngati-toarangatira/print), [Wellington region](https://teara.govt.nz/en/wellington-region/page-5) |
| Te Āti Awa · Te Whanganui-a-Tara | 1830 | [Wellington region](https://teara.govt.nz/en/wellington-region/page-5) |
| Ngāti Toa, Te Āti Awa and allied iwi · Whakatū | 1830 | [Te Tau Ihu tribes](https://teara.govt.nz/en/te-tau-ihu-tribes) |
| Ngāi Tahu · Ōtākou, Ngāi Tahu · Murihiku | 1800 | [Ngāi Tahu](https://teara.govt.nz/en/ngai-tahu/print) |
| Ngāi Te Rangi, Ngāti Ranginui and Ngāti Pūkenga · Tauranga Moana | 1800 | [The Tauranga tribes](https://teara.govt.nz/en/tauranga-moana/page-2) |
| Ngāti Kahungunu · Heretaunga | 1750 | [Hawke’s Bay region](https://teara.govt.nz/en/hawkes-bay-region/page-4), [Ngāti Kahungunu](https://teara.govt.nz/en/ngati-kahungunu) |
| Ngāti Tūwharetoa · Taupō | 1750 | [Ngāti Tūwharetoa](https://teara.govt.nz/en/ngati-tuwharetoa) |
| Ngāi Tūhoe · Te Urewera | 1750 | [Ngāi Tūhoe](https://teara.govt.nz/en/ngai-tuhoe) |
| Te Āti Awa · Ngāmotu | 1750 | [Te Āti Awa of Taranaki](https://teara.govt.nz/en/te-ati-awa-of-taranaki/page-1) |
| Ngāti Porou · Te Tairāwhiti; Rongowhakaata, Te Aitanga-a-Māhaki and Ngāi Tāmanuhiri · Tūranganui-a-Kiwa | 1750 | [East Coast region](https://teara.govt.nz/en/east-coast-region/page-4) |
| Marutūahu · Hauraki | 1750 | [Hauraki tribes](https://teara.govt.nz/en/hauraki-tribes/print) |

- **Occupation.** The [settler-state rule](../../../crates/timefly_core/src/culture/settler.rs) names Crown rule as Siberia's lines name Russian rule. Close up, from the separate colony of 3 May 1841 the line reads **Aotearoa · Māori authority · British occupation**, and from the Dominion of 26 September 1907 **New Zealand occupation** replaces the survey's country name. Before 1841 the British claim, the Kīngitanga and the invasion of the Waikato keep their own lines. Rēkohu reads **British occupation** from 1842. From high up, from 21 May 1840 (1842 on Rēkohu), the line names the iwi's rohe, or Aotearoa or Rēkohu where no local caption applies, with **Te Tiriti o Waitangi**, the Māori text the rangatira signed. The [Waitangi Tribunal](https://www.waitangitribunal.govt.nz/en/news/report-on-stage-1-of-the-te-paparahi-o-te-raki-inquiry-released) found that the northern signatories did not cede sovereignty.

### Australia

- **Nations.** From the 1788 cutoff each nation's area carries **<nation> · <place>**, in the spellings the nations' own land councils, native title bodies and the capital cities' acknowledgements of Country use. Where the HUD font lacks a letter the name is written without it (Yolngu, Anangu). Boxes are rough places to name a people, not boundaries: they cannot show native title, overlapping Country or shared areas. Where no box applies, **Aboriginal and Torres Strait Islander peoples · Australia** still shows.

| Caption | From high up |
| --- | --- |
| Gadigal · Sydney Cove | Gadigal Country |
| Wurundjeri Woi-wurrung · Birrarung | Wurundjeri Country |
| Bunurong · Port Phillip | Bunurong Country |
| Kaurareg · Inner Torres Strait Islands | Kaurareg Country |
| Meriam · Mer · Torres Strait | Meriam Country |
| Dharug · Cumberland Plain | Dharug Country |
| Ngunnawal · Canberra | Ngunnawal Country |
| Awabakal · Mulubinba | Awabakal Country |
| Dharawal · Illawarra | Dharawal Country |
| Wiradjuri · Central New South Wales | Wiradjuri Country |
| Bundjalung · Northern Rivers | Bundjalung Country |
| Gamilaraay · North-west plains | Gamilaraay Country |
| Barkandji · Darling River | Barkandji Country |
| Yuin · South Coast | Yuin Country |
| Wadawurrung · Geelong and Ballarat | Wadawurrung Country |
| Gunditjmara · Budj Bim | Gunditjmara Country |
| Yorta Yorta · Dhungala (Murray River) | Yorta Yorta Country |
| Dja Dja Wurrung · Bendigo | Dja Dja Wurrung Country |
| Gunaikurnai · Gippsland | Gunaikurnai Country |
| muwinina · nipaluna (Hobart) | muwinina Country |
| palawa · lutruwita | palawa Country |
| Turrbal and Jagera · Meanjin (Brisbane) | Turrbal and Jagera Country |
| Yugambeh · Gold Coast | Yugambeh Country |
| Kabi Kabi · Sunshine Coast | Kabi Kabi Country |
| Yidinji · Gimuy (Cairns) | Yidinji Country |
| Wulgurukaba and Bindal · Townsville | Wulgurukaba and Bindal Country |
| Kuku Yalanji · Daintree | Kuku Yalanji Country |
| Guugu Yimithirr · Cooktown | Guugu Yimithirr Country |
| Wik peoples · Western Cape York | Wik Country |
| Kalkadoon · Mount Isa | Kalkadoon Country |
| Darumbal · Rockhampton | Darumbal Country |
| Larrakia · Gulumoerrgin (Darwin) | Larrakia Country |
| Tiwi · Tiwi Islands | Tiwi Country |
| Bininj · Kakadu | Bininj Country |
| Jawoyn · Katherine | Jawoyn Country |
| Yolngu · North-east Arnhem Land | Yolngu Country |
| Warlpiri · Tanami | Warlpiri Country |
| Arrernte · Mparntwe (Alice Springs) | Arrernte Country |
| Anangu · Uluru | Anangu Country |
| Anangu Pitjantjatjara Yankunytjatjara · APY Lands | Anangu Country |
| Kaurna · Tarntanya (Adelaide) | Kaurna Country |
| Ngarrindjeri · Lower Murray and the Coorong | Ngarrindjeri Country |
| Adnyamathanha · Flinders Ranges | Adnyamathanha Country |
| Narungga · Yorke Peninsula | Narungga Country |
| Barngarla · Eyre Peninsula | Barngarla Country |
| Whadjuk Noongar · Boorloo (Perth) | Whadjuk Noongar Country |
| Noongar · South-west | Noongar Country |
| Yamatji · Geraldton | Yamatji Country |
| Ngarluma · Roebourne | Ngarluma Country |
| Martu · Western Desert | Martu Country |
| Yawuru · Rubibi (Broome) | Yawuru Country |
| Bunuba · Fitzroy Crossing | Bunuba Country |
| Miriwoong · Kununurra | Miriwoong Country |

- **Occupation.** The [settler-state rule](../../../crates/timefly_core/src/culture/settler.rs) names British and Australian rule as Siberia's lines name Russian rule. Close up the survey's colony or state stays, without "Colony of", and the occupier takes the country's slot: **New South Wales · British occupation**, and from Federation on 1 January 1901 **Australian occupation**. Before the colonists held an area the line reads **British claim** or **Australian claim** instead. Each area's start is its first lasting settlement or station: Warrane (Sydney Cove) 26 January 1788 for Sydney, the Hawkesbury, the Hunter and the Illawarra; Risdon Cove 1803 for lutruwita; Bathurst 1815; Moreton Bay 1824; the Limestone Plains and the Monaro 1824; the Swan River 1829; Portland and Melbourne 1835; the squatting act of 1836 for the rest of New South Wales; Holdfast Bay 28 December 1836; the Pilbara's first leases 1863; Townsville 1864; Palmerston (Darwin) 1869; the Alice Springs telegraph station 1872; Cooktown and the Palmer 1873 for Cape York and the Torres Strait; Derby 1883 for the Kimberley; Coolgardie 1892 for the Goldfields; Arnhem Land's stations 1935; and Ernabella 1937 for the Western Desert. These are rounded, box-wide dates; the frontier moved station by station. Papua, which the survey shows under Queensland in the 1880s, keeps its own line. From high up the line names the nation's Country, or **First Nations Country** where no area applies, with **never ceded**, from the [Uluru Statement from the Heart](https://ulurustatement.org/the-statement/view-the-statement/): sovereignty "has never been ceded or extinguished".

### Canada

- **Nations.** Each area carries **<nation> · <place>**, in the nation's own spelling with the outside name in brackets once, as Siberia's do (Nêhiyawak (Cree), Niitsitapi (Blackfoot), Kanien’kehá:ka (Mohawk)). The fonts lack the Salish and Dene letters ə, θ, ʷ, ḵ, x̱, ʔ, ɬ, ı̨ and ǫ, so those nations appear under the English spellings they also use (Musqueam, Tlicho). Boxes are places to name a people, not boundaries: they cannot show treaty areas, overlapping territories or shared lands. The spellings follow the nations' own governments and the cities' land acknowledgements.

| Caption | From | From high up |
| --- | --- | --- |
| Musqueam, Squamish and Tsleil-Waututh · Vancouver | 1785 | Musqueam, Squamish and Tsleil-Waututh lands |
| Lekwungen (Songhees and Esquimalt) · Victoria | 1785 | Lekwungen lands |
| Snuneymuxw · Nanaimo | 1785 | Snuneymuxw lands |
| Secwépemc (Shuswap) · Kamloops | 1785 | Secwépemc lands |
| Lheidli T’enneh · Prince George | 1785 | Lheidli T’enneh lands |
| Stó:lō · Fraser Valley | 1785 | Stó:lō lands |
| Syilx (Okanagan) · Okanagan Valley | 1785 | Syilx lands |
| Nuu-chah-nulth · West coast of Vancouver Island | 1785 | Nuu-chah-nulth lands |
| Kwakwaka’wakw · ’Yalis (Alert Bay) | 1785 | Kwakwaka’wakw lands |
| Ktunaxa · Kootenays | 1785 | Ktunaxa lands |
| Ts’msyen (Tsimshian) · Prince Rupert | 1785 | Ts’msyen lands |
| Nisga’a · Nass Valley | 1785 | Nisga’a lands |
| Wet’suwet’en · Smithers | 1785 | Wet’suwet’en lands |
| Tsilhqot’in · Chilcotin Plateau | 1785 | Tsilhqot’in lands |
| Nlaka’pamux · Fraser Canyon | 1785 | Nlaka’pamux lands |
| Dane-zaa · Peace River | 1785 | Dane-zaa lands |
| Niitsitapi (Blackfoot), Tsuut’ina and Stoney Nakoda · Mohkínstsis (Calgary) | 1785 | Niitsitapi, Tsuut’ina and Stoney Nakoda lands |
| Niitsitapi (Blackfoot) · Southern Alberta | 1785 | Niitsitapi lands |
| Nêhiyawak (Cree) · amiskwacîwâskahikan (Edmonton) | 1785 | Nêhiyaw lands |
| Nêhiyawak (Cree), Dene and Métis · Fort McMurray | 1785 | Nêhiyaw, Dene and Métis lands |
| Nêhiyawak (Cree) · Saskatoon | 1785 | Nêhiyaw lands |
| Nêhiyawak (Cree), Saulteaux and Nakota · Oskana (Regina) | 1785 | Nêhiyaw, Saulteaux and Nakota lands |
| Métis · Batoche | 1872 | Métis lands |
| Anishinaabe, Nêhiyawak (Cree) and Métis · Red River (Winnipeg) | 1815 | Anishinaabe, Nêhiyaw and Métis lands |
| Sayisi Dene and Nêhiyawak (Cree) · Churchill | 1785 | Sayisi Dene and Nêhiyaw lands |
| Anishinaabe · Lake of the Woods (Kenora) | 1785 | Anishinaabe lands |
| Anishinaabe · Fort William (Thunder Bay) | 1785 | Anishinaabe lands |
| Anishinaabe · Sudbury | 1785 | Anishinaabe lands |
| Mushkegowuk (Moose Cree) · Moose Factory | 1785 | Mushkegowuk lands |
| Mississaugas of the Credit · Tkaronto (Toronto) | 1785 | Mississauga lands |
| Anishinaabe and Haudenosaunee · Katarokwi (Kingston) | 1785 | Anishinaabe and Haudenosaunee lands |
| Algonquin Anishinaabe · Ottawa | 1785 | Algonquin Anishinaabe lands |
| Kanien’kehá:ka (Mohawk) · Tiohtià:ke (Montreal) | 1785 | Kanien’kehá:ka lands |
| Wendat · Wendake (Quebec City) | 1785 | Wendat lands |
| Atikamekw · Nitaskinan | 1785 | Nitaskinan |
| Innu · Nitassinan | 1785 | Nitassinan |
| Innu · Nitassinan | 1785 | Nitassinan |
| Eeyou (James Bay Cree) · Eeyou Istchee | 1785 | Eeyou Istchee |
| W8banaki (Abenaki) · Ndakinna | 1785 | Ndakinna |
| Mi’kmaq · Kjipuktuk (Halifax) | 1785 | Mi’kma’ki |
| Mi’kmaq · Unama’ki (Cape Breton) | 1785 | Mi’kma’ki |
| Mi’kmaq · Epekwitk (Prince Edward Island) | 1785 | Mi’kma’ki |
| Mi’kmaq · Mi’kma’ki (Nova Scotia) | 1785 | Mi’kma’ki |
| Wolastoqiyik (Maliseet) · Wolastoq (Saint John River) | 1785 | Wolastokuk |
| Mi’kmaq · Ktaqmkuk (Newfoundland) | 1785 | Ktaqmkuk |
| Yellowknives Dene and Tlicho · Yellowknife | 1300 | Dene lands |
| Kwanlin Dün and Ta’an Kwäch’än · Whitehorse | 1300 | Kwanlin Dün and Ta’an Kwäch’än lands |
| Tr’ondëk Hwëch’in · Dawson | 1785 | Tr’ondëk Hwëch’in lands |
| Gwich’in · Inuvik | 1785 | Gwich’in lands |
| Dene · Denendeh | 1300 | Denendeh |

- **Occupation.** The [settler-state rule](../../../crates/timefly_core/src/culture/settler/canada.rs) names French, English, British and Canadian rule as Siberia's lines name Russian rule. Close up the survey's colony, province or territory stays and the occupier takes the country's slot: **New France · French occupation** until 1763, **English** before the Acts of Union in 1707 (Newfoundland), then **British**, and **Canadian occupation** wherever the survey shows the Dominion (from 1867, Rupert's Land from 1870, British Columbia from 1871, Newfoundland from 1949). Before a treaty or agreement reached an area, or where none was signed before its first lasting settlement or post, the line reads **claim**: Rupert's Land and the North-West stay a claim until Treaties 1–11 (1871–1921), Nunavut until the Nunavut Agreement (1993), Nunavik and Eeyou Istchee until the James Bay and Northern Québec Agreement (1975), the Inuvialuit lands until 1984 and Nunatsiavut until 2005. Unceded areas date from settlement: Port-Royal 1605 in Mi'kma'ki, Cupids 1610 in Ktaqmkuk, Québec 1608, Ville-Marie 1642, the Ottawa valley 1800, the British Columbia gold-rush colony 1858 (the Douglas Treaties 1850 around Victoria), the Klondike 1898. Southern Ontario dates from the Crawford purchases of 1783 and the Robinson Treaties' lakeshores from 1850. These are box-wide, rounded dates; the [CIRNAC historic treaty map](https://open.canada.ca/data/dataset/f281b150-0645-48e4-9c30-01f55f93f78e) gives the treaty areas they approximate. From high up the line names the nation's lands, or **First Nations lands** or **Inuit Nunangat** where no area applies, and adds **unceded** where no treaty ceded the land: British Columbia, Haida Gwaii, the Ottawa valley, Québec's St Lawrence, Nitassinan and Mi'kma'ki, where the Peace and Friendship Treaties ceded none. The joint British–US occupation of the Oregon Country keeps its own line.

### United States

- **Nations.** Each area carries **<nation> · <place>**, in the nation's own spelling with the outside name in brackets once (Dakhóta Oyáte, Apsáalooke (Crow), Diné (Navajo), Lingít (Tlingit)). As for Canada, nations whose names need letters the fonts lack (ə, ʷ, ʉ, ŋ, ȟ) appear under the English names they also use: Duwamish, Comanche, Sicangu Lakota. Reservations are named from the year they were set apart (Pine Ridge, Rosebud, Standing Rock and Cheyenne River from the 1889 division of the Great Sioux Reservation, Wind River and Crow from 1868); the Muscogee, Cherokee, Chickasaw, Choctaw and Seminole nations of Indian Territory from their removal. Boxes are places to name a people, not boundaries. Spellings follow the nations' own governments and the cities' land acknowledgements; Window Rock is Diné, not Pueblo, from 1500 ([Navajo Nation](https://www.navajo-nsn.gov/History)), and the Arctic outline no longer reaches Cook Inlet or the Tanana, so Anchorage is Dena’ina and Fairbanks Lower Tanana Dene.

| Caption | From | From high up |
| --- | --- | --- |
| Lenape, Shawnee and Haudenosaunee · Three Rivers (Pittsburgh) | 1785 | Lenape, Shawnee and Haudenosaunee lands |
| Cusabo peoples (Kiawah and Etiwan) · Charleston | 1785 | Cusabo lands |
| Washoe and Numu (Northern Paiute) · Reno | 1785 | Washoe and Numu lands |
| Lenape · Lenapehoking (Manhattan) | 1785 | Lenapehoking |
| Lenape · Lenapehoking (Philadelphia) | 1785 | Lenapehoking |
| Massachusett · Shawmut (Boston) | 1785 | Massachusett lands |
| Wampanoag · Patuxet (Plymouth) and Cape Cod | 1785 | Wampanoag lands |
| Narragansett · Providence | 1785 | Narragansett lands |
| Mohegan and Mashantucket Pequot · Southeastern Connecticut | 1785 | Mohegan and Pequot lands |
| Piscataway · Washington, DC | 1785 | Piscataway lands |
| Powhatan · Tsenacommacah (Richmond and the Tidewater) | 1785 | Tsenacommacah |
| Lumbee · Robeson County | 1785 | Lumbee lands |
| Cherokee (Tsalagi) · Qualla Boundary | 1785 | Cherokee lands |
| Muscogee (Creek) · Atlanta | 1785 | Muscogee lands |
| Seminole and Miccosukee · Everglades (Miami) | 1785 | Seminole and Miccosukee lands |
| Chickasaw · Memphis | 1785 | Chickasaw lands |
| Choctaw · Jackson | 1785 | Choctaw lands |
| Choctaw, Chitimacha and Houma · Bulbancha (New Orleans) | 1785 | Choctaw, Chitimacha and Houma lands |
| Bodéwadmi (Potawatomi), Odawa and Ojibwe · Chicago | 1785 | Council of Three Fires lands |
| Anishinaabe · Waawiyaataanong (Detroit) | 1785 | Anishinaabe lands |
| Shawnee, Wyandot and Lenape · Columbus | 1785 | Shawnee, Wyandot and Lenape lands |
| Myaamia (Miami) · Kiihkayonki (Fort Wayne) | 1785 | Myaamionki |
| Osage (Wazhazhe) · St. Louis | 1785 | Osage lands |
| Dakhóta Oyáte · Bdote (Minneapolis and Saint Paul) | 1785 | Mni Sota Makoce |
| Ojibwe · Onigamiising (Duluth) | 1785 | Ojibwe lands |
| Ho-Chunk · Teejop (Madison) | 1785 | Ho-Chunk lands |
| Bodéwadmi (Potawatomi), Menominee and Ho-Chunk · Milwaukee | 1785 | Potawatomi, Menominee and Ho-Chunk lands |
| Meskwaki and Ioway · Des Moines | 1785 | Meskwaki and Ioway lands |
| Oglala Lakota Nation · Pine Ridge Reservation | 1889 | Oglala Lakota lands |
| Sicangu Lakota (Rosebud Sioux) · Rosebud Reservation | 1889 | Sicangu Lakota lands |
| Hunkpapa and Sihasapa Lakota · Standing Rock Reservation | 1889 | Lakota lands |
| Mnicoujou, Itazipco, Oohenumpa and Sihasapa Lakota · Cheyenne River Reservation | 1889 | Lakota lands |
| Lakota Oyáte · He Sápa (Black Hills) | 1785 | He Sápa |
| Lakota Oyáte · Plains west of the Missouri | 1785 | Lakota lands |
| Niitsitapi (Blackfeet) · Blackfeet Reservation | 1888 | Niitsitapi lands |
| Apsáalooke (Crow) · Crow Reservation | 1868 | Apsáalooke lands |
| Apsáalooke (Crow) · Billings | 1785 | Apsáalooke lands |
| Tsitsistas and Suhtai (Northern Cheyenne) · Northern Cheyenne Reservation | 1884 | Cheyenne lands |
| Eastern Shoshone and Northern Arapaho · Wind River Reservation | 1868 | Shoshone and Arapaho lands |
| Hinono’ei (Arapaho) and Tsitsistas (Cheyenne) · Denver | 1785 | Arapaho and Cheyenne lands |
| Pawnee · Loup and Platte rivers | 1785 | Pawnee lands |
| Kaw (Kanza), Osage and Missouria · Kansas City | 1785 | Kaw, Osage and Missouria lands |
| Wichita · Wichita | 1785 | Wichita lands |
| Muscogee (Creek) Nation · Tulsa | 1836 | Muscogee lands |
| Cherokee Nation · Tahlequah | 1839 | Cherokee lands |
| Chickasaw Nation · Ada | 1837 | Chickasaw lands |
| Choctaw Nation · Durant | 1831 | Choctaw lands |
| Seminole Nation · Wewoka | 1856 | Seminole lands |
| Osage Nation · Pawhuska | 1872 | Osage lands |
| Wichita and Comanche · Oklahoma City | 1785 | Wichita and Comanche lands |
| Comanche · Comanchería (Llano Estacado) | 1785 | Comanchería |
| Coahuiltecan peoples · Yanaguana (San Antonio) | 1785 | Coahuiltecan lands |
| Caddo and Wichita · Dallas | 1785 | Caddo and Wichita lands |
| Atakapa-Ishak and Karankawa · Houston | 1785 | Atakapa-Ishak and Karankawa lands |
| Tonkawa · Austin | 1785 | Tonkawa lands |
| Hopi · Hopitutskwa (Hopi Mesas) | 1785 | Hopitutskwa |
| A:shiwi (Zuni) · Zuni Pueblo | 1785 | A:shiwi lands |
| Diné (Navajo) · Diné Bikéyah | 1785 | Diné Bikéyah |
| Tewa Pueblos · Ogha Po’oge (Santa Fe) | 1785 | Tewa lands |
| Tiwa Pueblos (Sandia and Isleta) · Albuquerque | 1785 | Tiwa lands |
| Tohono O’odham · Tucson | 1785 | Tohono O’odham lands |
| Akimel O’odham and Piipaash · Phoenix | 1785 | Akimel O’odham and Piipaash lands |
| Ndé (Western Apache) · San Carlos and Fort Apache | 1785 | Ndé lands |
| Núuchi-u (Ute) · Southern Ute and Ute Mountain | 1785 | Núuchi-u lands |
| Nuwuvi (Southern Paiute) · Las Vegas | 1785 | Nuwuvi lands |
| Shoshone, Goshute and Ute · Salt Lake Valley | 1785 | Shoshone, Goshute and Ute lands |
| Washoe · Da ow aga (Lake Tahoe) | 1785 | Washoe lands |
| Newe (Western Shoshone) · Newe Sogobia | 1785 | Newe Sogobia |
| Tongva · Tovaangar (Los Angeles) | 1785 | Tovaangar |
| Ohlone (Ramaytush) · Yelamu (San Francisco) | 1785 | Ohlone lands |
| Ohlone · East Bay and San José | 1785 | Ohlone lands |
| Kumeyaay · San Diego | 1785 | Kumeyaay lands |
| Nisenan and Miwok · Sacramento | 1785 | Nisenan and Miwok lands |
| Chumash · Santa Barbara | 1785 | Chumash lands |
| Yurok, Karuk and Hupa · Klamath River | 1785 | Yurok, Karuk and Hupa lands |
| Cahuilla · Sec-he (Palm Springs) | 1785 | Cahuilla lands |
| Duwamish and Suquamish · Seattle | 1785 | Duwamish and Suquamish lands |
| Puyallup · Tacoma | 1785 | Puyallup lands |
| Multnomah, Clackamas and Chinook · Portland | 1785 | Chinookan lands |
| Nimíipuu (Nez Perce) · Wallowa and Clearwater | 1785 | Nimíipuu lands |
| Cayuse, Umatilla and Walla Walla · Pendleton | 1785 | Cayuse, Umatilla and Walla Walla lands |
| Yakama · Yakima Valley | 1785 | Yakama lands |
| Spokane · Spokane Falls | 1785 | Spokane lands |
| Shoshone-Bannock · Fort Hall | 1868 | Shoshone-Bannock lands |
| Dena’ina · Cook Inlet (Anchorage) | 1785 | Dena’ina Ełnena |
| Lower Tanana Dene · Troth Yeddha’ (Fairbanks) | 1785 | Dene lands |
| Lingít (Tlingit) · Juneau | 1785 | Lingít Aaní |
| Lingít (Tlingit) · Sheet’ká (Sitka) | 1785 | Lingít Aaní |
| Yup’ik · Yukon–Kuskokwim Delta | 1785 | Yup’ik lands |
| Unangan (Aleut) · Aleutian Islands | 1785 | Unangan lands |
| CHamoru · Guåhan | 1785 | Guåhan |
| CHamoru and Refaluwasch · Northern Mariana Islands | 1785 | CHamoru and Refaluwasch lands |
| Sāmoa · Tutuila and Manuʻa | 1785 | Sāmoa |

- **Occupation.** The [settler-state rule](../../../crates/timefly_core/src/culture/settler/us.rs) names Dutch, Swedish, English, British, French, Spanish and US rule as Siberia's lines name Russian rule. Close up the survey's colony, state or territory stays and the occupier takes the country's slot: **New Netherland · Dutch occupation**, **New Sweden · Swedish occupation**, **English occupation** in the colonies before the Acts of Union in 1707, then **British**, **French** in Louisiana and the Illinois Country, **Spanish** in Spanish Louisiana (1762–1803), and for the United States **US occupation** only where it took the land by war or armed removal; elsewhere the country keeps its own name, **United States** (Tony, 16 December 2026). See *Taken by force* below. A ratified land cession dates when the United States reached each area: before it the line reads **claim** (Rapid City is *Dakota Territory · US claim* until the Black Hills agreement). The dates are the earliest cession in each quarter-degree cell of [Royce's 1899 cession maps](https://catalog.data.gov/dataset/tribal-lands-ceded-to-the-united-states-feature-layer) as the US Forest Service digitised them (CC0), in [us-cessions.json](us-cessions.json). The colonies' own lands are held from the survey's first line naming them; the original states, taken under colonial rule before Royce's records, read **United States** from 1783. Where no ratified treaty took the land the line dates from the colonists' arrival instead: California from the Monterey landing (7 July 1846; the Senate never ratified the eighteen treaties of 1851–52), Texas from annexation (29 December 1845), southern Florida from Spain's handover (1821), New Orleans from its founding (1718), Alaska from the Alaska Native Claims Settlement Act (18 December 1971), after which it reads **United States**. The French and Spanish towns of the lower Mississippi read **occupation** from New Orleans' founding; the rest of Louisiana reads **French** or **Spanish claim** until a cession reached it. Santa Fe (1846), Tucson (1856) and the Black Hills keep the earlier of their cession and the colonists' arrival. **Hawaiʻi** reads **US occupation** from annexation on 12 August 1898; Congress's [1993 Apology Resolution](https://www.congress.gov/bill/103rd-congress/senate-joint-resolution/19/text) calls the 1893 overthrow illegal, and the Provisional Government and Republic keep their own lines. Guam, American Samoa and the US Virgin Islands read **US non-self-governing territory** from the [UN list](https://www.un.org/dppa/decolonization/en/nsgt) of 1946; Puerto Rico reads **Spanish**, then **US occupation** until the commonwealth of 1952 (see *Overseas lands* below). From high up the line names the nation's lands, or **Native nations’ lands** where no area applies, and adds **never ceded** where no ratified treaty took the land (California, Texas, southern Florida) and **taken 1877** for the Black Hills, which the Supreme Court found were taken without consent (*United States v. Sioux Nation of Indians*, 1980). The joint British–US occupation of the Oregon Country keeps its own line.
- **Taken by force.** Each of Royce's cessions is tagged by how the United States took it, in [us-cessions.json](us-cessions.json) (YYYYMMDD + 100000000 × 1 for war, × 2 for armed removal). **War**: a treaty or act dictated after a war, or land seized in one: Fort Stanwix 1784 (the Six Nations after the Revolutionary War), Holston 1791 (Cherokee–American wars), Greenville 1795 (Northwest Indian War), Fort Jackson 1814 (Creek War), Moultrie Creek 1823 (First Seminole War), Prairie du Chien 1829 (Winnebago War), Fort Armstrong 1832 (Black Hawk War), Table Rock 1853 and the Chasta treaty of 1854 (Rogue River War), the acts of February and March 1863 expelling the Ho-Chunk and the Dakota from Minnesota (US–Dakota War), Tooele Valley 1863 (Goshute War), the Snake treaty of 1865, Little Arkansas 1865 (after Sand Creek), the Reconstruction treaties of 1866 with the Seminole, Choctaw, Chickasaw, Creek and Cherokee, Medicine Lodge 1867, Fort Laramie 1868 (Red Cloud's War), Bosque Redondo 1868 (the Long Walk), every Apache cession (Apache Wars), every Lakota and Dakota cession from the Black Hills agreement of 1876 on (Great Sioux War), and the Ute cessions of 1880–82 (White River War). **Armed removal**: Dancing Rabbit Creek 1830 (Choctaw), Cusseta 1832 (Creek), Pontotoc 1832 (Chickasaw), Payne's Landing 1832 and the Apalachicola treaties of 1832–33 (Seminole), New Echota 1835 (Cherokee, the Trail of Tears), the Indiana Potawatomi band treaties of 1834–36 (the Trail of Death, 1838) and the Ho-Chunk treaty of 1837 (army removal, 1840). California, Texas, southern Florida, Hawaiʻi, Guam, the Northern Marianas, the Black Hills and Kearny's Santa Fe count as taken by force whatever their cessions say. Almost every treaty was signed under pressure, so this is a judgement: the tags follow the war or removal each treaty ended or enforced. Everything else, Alaska, American Samoa and the US Virgin Islands read **United States** once the cession or purchase reached them.
- **Approximate dates.** The survey's "(approximate date)" note on a record stays in the source tags and no longer reaches the caption (*Kou*, not *Kou (approximate date)*).

### African regions

[Regional caption rules](../../../crates/timefly_core/src/culture/africa.rs) use present-day land outlines as geographic limits. Within them, smaller samples select local histories. A name such as “Eastern Cape” can orient the player in a cultural caption long before the province existed.

- **Southern Africa** uses a general farming and pastoral caption in 700–1300 where the chronology assigns the same two archaeological sites across nine countries. [Toutswe and Schroda](https://repository.up.ac.za/server/api/core/bitstreams/175ad088-6eed-4ea2-8193-8ea2ec1967f3/content#page=13) appear in eastern Botswana and at the Shashe–Limpopo confluence respectively. The latter has later [K2 and Mapungubwe](https://repository.up.ac.za/bitstream/handle/2263/57126/Koleini_Towards_2016.pdf#page=6) periods. Near [Great Zimbabwe](https://www.metmuseum.org/essays/great-zimbabwe-11th-15th-century) the game distinguishes ancestral Shona communities, the kingdom, and later Shona communities. The political line also covers colonial Rhodesia and [independent Zimbabwe](https://history.state.gov/countries/zimbabwe).
- **Zululand** uses a sample north of the lower Thukela around Ulundi and Isandlwana. Earlier Nguni-speaking communities give way to the amaZulu caption at [Shaka’s accession in 1816](https://sahistory.org.za/sites/default/files/archive-files/john_laband_historical_dictionary_of_the_zulu_wabook4me.org_.pdf#page=24). The political line follows the kingdom, the [British invasion](https://www.nam.ac.uk/explore/zulu-war) from 11 January 1879, [partition on 2 September](https://sahistory.org.za/dated-event/britain-and-zulu-nation-sign-peace-treaty), contested rule from 1883 and [British annexation in 1887](https://sahistory.org.za/sites/default/files/archive-files/john_laband_historical_dictionary_of_the_zulu_wabook4me.org_.pdf#page=54). The cultural caption survives these changes.
- **Natal** distinguishes [KwaDukuza](https://sahistory.org.za/place/kwadukuza) and [Port Natal](https://sahistory.org.za/article/durban-overview) before the Republic of Natalia and [British colonial rule](https://sahistory.org.za/dated-event/britain-proclaims-natal-british-colonial-territory). Zululand joins Natal at the 1897 benchmark. The [Union and Republic](https://www.presidency.gov.za/history) follow. Local examples around Ulundi and Mthatha identify the apartheid homelands of [KwaZulu from February 1977](https://sahistory.org.za/sites/default/files/archive_files/Homelands%20Kwazulu%20General%201976%20-%201978.pdf#page=176) and [Transkei from October 1976](https://sahistory.org.za/dated-event/paramount-chief-botha-sigcau-appointed-first-president-transkei) within South Africa until April 1994. The game does not reconstruct all the disconnected parcels.
- **Neighbouring communities** include [Sotho-Tswana on the Highveld](https://sahistory.org.za/article/prehistory-pre-colonial-farmers-gauteng), Khoekhoe near the [Cape Peninsula](https://sahistory.org.za/dated-event/britain-returns-cape-netherlands-and-flag-batavian-republic-hoisted-castle), abaThembu around [Mthatha](https://sahistory.org.za/place/thembuland), other Xhosa-speaking communities, emaSwati, Ndebele and [Basotho](https://www.gov.ls/about-lesotho/). Johannesburg retains its more specific goldfields caption in 1886–1949.
- **Elsewhere in Africa** the game carries cultural captions beyond the chronology’s closing dates for Asante, Baganda, Swahili, Bakongo and Yoruba communities. Political examples distinguish [Asante and the colonial Gold Coast](https://judicial.gov.gh/jsweb/index.php/before-independence), [Buganda](https://buganda.or.ug/kabaka/) and the Uganda Protectorate, and selected administrations at [Mombasa](https://whc.unesco.org/uploads/nominations/1295rev.pdf#page=21). Around [Kinshasa](https://orbi.uliege.be/bitstream/2268/265567/1/THESE_REGINE_NAMBUWA_2021.pdf#page=144) the local caption names Teke and Humbu communities.

### Political periods

The game uses “occupation” as editorial wording for the indicated territories. Sources covering effective control, military presence, administrative boundaries and state claims describe different aspects of these histories. The dates below are regional benchmarks. A single switch across an outline can miss local advances, withdrawals or enclaves.

- **Golan Heights** uses [the OHM Golan outline](https://www.openhistoricalmap.org/relation/2734971) and **Syria · Israeli occupation** from [10 June 1967](https://www.un.org/unispal/document/auto-insert-180751/). The baker intersects [the earlier Israeli outline](https://www.openhistoricalmap.org/relation/2742218) with [prewar Syria](https://www.openhistoricalmap.org/relation/2921293), subtracts [the later Israeli outline](https://www.openhistoricalmap.org/relation/2864017) and keeps the largest returned component. Around Quneitra the caption changes to the UN separation area on [25 June 1974](https://digitallibrary.un.org/record/489164/files/S_11563-EN.pdf#page=8). It adds [Israeli military presence from 8 December 2024](https://digitallibrary.un.org/record/4079442/files/S_2025_154-EN.pdf#page=2) without asserting control at every point in the zone.
- **Cyprus** uses [two stages in 1974](https://unficyp.unmissions.org/en/node/73113), 22 July around Kyrenia and 16 August elsewhere in the north. The [UN buffer zone](https://psdata.un.org/dataset/UNFICYP-INCIDENTS) has a separate caption. Natural Earth’s outline is narrowed through central Nicosia. The existing [Northern Cyprus dispute record](https://www.openhistoricalmap.org/relation/2801348) follows the occupation line where applicable.
- **Georgia** separates [earlier de facto administrations](https://www.echr.coe.int/documents/d/echr/hudoc_38263_08_Annexes_eng#page=411) in South Ossetia and Abkhazia from the Russian occupation caption. The latter starts at the [12 August 2008 ceasefire](https://hudoc.echr.coe.int/?i=001-207757). The geographic convention omits temporary incursions elsewhere.
- **Western Sahara** keeps Sahrawi identity on both sides of the berm. [Spanish claims](https://legal.un.org/avl/studymaterials/rcil-africa/2016/book1_3.pdf#page=122) precede **Spanish occupation**. The game approximates the [1976 partition](https://treaties.un.org/doc/publication/unts/volume%201035/volume-1035-i-15406-english.pdf#page=2) with a line from the coast near 15.8° W at 24° N through 13° W at 23° N. From [Mauritania’s 1979 withdrawal](https://digitallibrary.un.org/record/131984/files/A_34_427_S_13503-EN.pdf#page=4) it uses [Moroccan occupation](https://mandates.un.org/mandate/A/RES/34/37) in the west and contested control in the east. The eastern line changes to Polisario administration at the 1991 benchmark. These later areas approximate [the division along the berm](https://unmas.un.org/en/where-we-work/territory-of-western-sahara).
- **Estonia, Latvia and Lithuania** retain separate names under successive Soviet, Nazi German and renewed Soviet occupations. The game approximates wartime changes using [Tallinn](https://vm.ee/en/news/75-years-end-second-world-war), [Riga](https://encyclopedia.ushmm.org/content/en/article/riga) and [Vilnius](https://encyclopedia.ushmm.org/content/en/article/vilna). Each state’s own restoration date ends the occupation caption, including [Lithuania in March 1990](https://www.lrs.lt/sip/portal.show?p_a=1710&p_k=2&p_kade_id=10&p_r=35660) and [Latvia in August 1991](https://www.mfa.gov.lv/en/11-national-hollidays-and-remembrance-days).
- **Korea** keeps its name under [Japanese occupation](https://history.state.gov/historicaldocuments/frus1944v05/d1201), then uses the 38th parallel to distinguish [postwar administrations](https://history.state.gov/historicaldocuments/frus1945v06/d776) until the two governments form in 1948. The ordinary survey then resumes.
- **Timor-Leste** distinguishes the [1975 declaration, Indonesian occupation and October 1999 transfer to the UN](https://peacemaker.un.org/sites/default/files/document/files/2022/07/tltimeline.pdf#page=1). The administration label ends at [restored independence in May 2002](https://peacekeeping.un.org/sites/default/files/past/unmit/background.shtml).
- **Ryūkyū Islands** retain a Ryūkyūan cultural caption across the [kingdom, Satsuma, Japanese incorporation and US administration](https://visitokinawajapan.com/discover/overview-okinawa-history/). The baker separates [Amami’s December 1953 handover](https://www.pref.kagoshima.jp/aq01/chiiki/oshima/chiiki/zeniki/gaikyou/documents/127876_20260423151335-1.pdf#page=5) from [Okinawa’s in May 1972](https://history.state.gov/historicaldocuments/frus1969-76v19p2/d118).

### Colonies and occupation dates

Tony, 16 December 2026: every colony, worldwide, reads **<power> occupation** until independence, and every occupation line names the year it began.

- **Dates.** An occupation line names the year the current occupier's run began and, in brackets, every other occupier or earlier claim of the unbroken hold, oldest first, each once with the year its run began (Tony, 17 December 2026): **Australian occupation since 1901 (British since 1788)**, **South African occupation since 1910 (Dutch since 1652, British since 1795)**. Earlier claim runs keep the word *claim* (omitted when the same power began occupying in the same calendar year): **Canadian occupation since 1975 (French claim since 1603, British claim since 1763, Canadian claim since 1870)**, and a power's own earlier claim never pulls back the start year of its occupation. A return to an earlier occupier dates from its first run, and the bracket names those between: Siberia reads **Soviet occupation since 1922 (Russian since 1632)** and then **Russian occupation since 1632 (Soviet since 1922)**; Menorca at 1857 reads **Spanish occupation since 1782 (British since 1708, French since 1756)**. The bracket has no cap (Tony, 17 December 2026), so a long run names them all, as ancient Egypt's **Roman occupation since 27 BCE (Achaemenid since 337 BCE, Macedonian since 331 BCE, Ptolemaic since 307 BCE, Seleucid since 170 BCE)**. The [dating rule](../../../crates/timefly_core/src/culture/since.rs) reads the years from the caption's own history at the point, probing back two years at a time and then to the day, so a date is the year the caption itself began to say *occupation* (or *claim* for a prior claim); a gap shorter than two years counts as part of the run. Only English captions carry dates. On screen the bracket does not show as one: the line ends at the current occupier, and each earlier occupier or claim follows on a line of its own, oldest first, smaller and dimmer, so the block grows upward from the caption's bottom anchor (Tony, 17 December 2026); the globe readout lists them the same way.
- **Colonies.** The [colony table](../../../crates/timefly_core/src/culture/colonies.rs) lists each present-day country, or a box inside it, with who held it, from when and until independence. The country is the survey's latest country record at the point; southern Africa uses the regional outlines and Colombia, Ecuador, Peru, Honduras and Nicaragua, which the survey records only by department, use boxes. The occupier takes the state's slot: the powers' own names above a colony (*French Colonial Empire*, *Spain*, *Portugal*, *United States*) and *<power> … rule* or *<power> … administration* give way to it, and the colony's own name stays (**French West Africa · French occupation since 1880**). A table entry starts the occupation at a point only when the caption there names a colonial administration, when a colonial survey record has covered the point since the entry began, or when the survey names nothing there; a state the survey still names, such as the Asante or Zulu kingdoms, the Marathas or Đại Nam, is not yet occupied. So the dates follow the survey's first colonial line at each place (Dakar from 1880, though Saint-Louis was French from 1659). Egypt (British from 1882), Iraq, Jordan and the Gulf protectorates read occupied throughout their table dates, as the survey names them by their rulers' states.
- **Ends.** Independence ends the line: the transfers of power and declarations most countries date it by, from the US State Department's [country histories](https://history.state.gov/countries). Latin America ends at each country's liberation (Argentina at the May Revolution, 1810; Peru at the declaration in Lima, 1821; Brazil 1822); Indonesia when the Netherlands recognised it (27 December 1949); South Africa at the first democratic election (27 April 1994), Zimbabwe in 1980 (**Rhodesian occupation since 1965 (British since 1890)** after UDI) and Namibia in 1990. Japan's Taiwan (1895), Korea (1910), Karafuto (1905), the Kwantung Leased Territory (1905) and Manchukuo (1931) end in 1945; Japanese wartime occupations of Burma, Malaya, Singapore, the Dutch East Indies, the Philippines, Hong Kong and Timor sit between the colonial runs. US rule in the Philippines (1898–1946), Cuba (1898–1902), Haiti (1915–34) and the Dominican Republic (1916–24) reads **US occupation**.
- **Scope.** The princely state of Jammu and Kashmir keeps its regional lines. Today's dependencies (French overseas territories, Gibraltar, the Falklands) and the post-war occupations of Germany and Japan are not in the table. Start dates are conventional and box-wide: the first lasting colony or conquest (Algeria 5 July 1830, Bengal at Plassey 1757, Lower Burma 1852, Cochinchina 1862, Tonkin 1883).

### Wales and Ireland

Tony, 17 December 2026: England's conquests in the British Isles read occupation by the same rules as Siberia and the United States, land taken by war and still held reads occupation, a union agreed by treaty or by vote does not. The rules sit in the [colony table](../../../crates/timefly_core/src/culture/colonies.rs); [isles.rs](../../../crates/timefly_core/src/culture/isles.rs) draws the parts the survey's present-day countries do not tell apart. England's and Britain's own names (*Kingdom of England*, *Kingdom of Great Britain*, *United Kingdom of Great Britain and Ireland*, *United Kingdom*) give way to the occupier; where nothing else is left the line names the land (**Wales**, **Ireland**, **Northern Ireland** from 3 May 1921).

| Where | Occupied | Ends | Line at the stops |
| --- | --- | --- | --- |
| Wales | 22 June 1283, Dafydd ap Gruffudd's capture ending Edward I's conquest | not ended | **Caernarvonshire · English occupation since 1283** (1526); **Wales · British occupation since 1707 (English since 1283)** (Present) |
| The Pale (Dublin to Dalkey, Naas, Kilcullen, Trim, Kells, Ardee and Dundalk) | 17 October 1171, Henry II's landing | 6 December 1922, the Irish Free State | **County Dublin · English occupation since 1171** (1526) |
| The rest of Ireland | 30 March 1603, the Treaty of Mellifont ending the Nine Years' War | 6 December 1922 | **County Galway · Kingdom of Ireland · British occupation since 1707 (English since 1603)** (1776) |
| Northern Ireland | 30 March 1603 | 22 May 1998, the referendum on the Good Friday Agreement, which made its status rest on a vote (Northern Ireland Act 1998, s. 1) | **Northern Ireland · British occupation since 1707 (English since 1603)** (1991); **Northern Ireland · United Kingdom** (Present) |

English becomes British on 1 May 1707, when the Acts of Union with Scotland took effect. Scotland joined by that treaty and voted to stay in 2014, so it reads no occupation. The Isle of Man keeps its own line.

Where the survey names no state the line is filled: Ireland's provinces (**Ulster**, **Connacht**, **Munster**, **Leinster**) from 600 until 1603, the **Kingdom of England** from Æthelstan's kingdom of 927 and the **Kingdom of Scotland** from the battle of Carham (1018) until the union. The survey's **Kingdom of Norway** over Norse Dublin is dropped: Norway never held it. The culture line's England outline leaves out Wales.

Sources: R. R. Davies, *The Age of Conquest: Wales 1063–1415* (Oxford, 2000); J. Lydon, *The Lordship of Ireland in the Middle Ages* (2nd ed., Dublin, 2003); S. G. Ellis, *Ireland in the Age of the Tudors, 1447–1603* (London, 1998); [Union with Scotland Act 1706](https://www.legislation.gov.uk/aep/Ann/6/11); [Irish Free State Constitution Act 1922](https://www.legislation.gov.uk/ukpga/Geo5/13/1); [Northern Ireland Act 1998, section 1](https://www.legislation.gov.uk/ukpga/1998/47/section/1).

### Europe's conquests

Tony, 17 December 2026 (the [Europe survey](https://claude.ai/artifact/8eVaqGYhBPLTEuV1Pt2c4c)): a European land reads occupation when it was taken by force, no treaty of union or vote of its people has settled it since, and its people are still a nation of their own, with their own language or national movement. The rows sit in the [colony table](../../../crates/timefly_core/src/culture/colonies.rs); [parts.rs](../../../crates/timefly_core/src/culture/parts.rs) draws the lands from Natural Earth 1:10m admin-1 units (v5.1.2). Where Spain's or France's own name was the whole line, the line names the land.

| Where | Occupied | Line at the stops |
| --- | --- | --- |
| Catalonia | 11 September 1714, the fall of Barcelona (Nueva Planta decree 1716) | **Catalonia · Spanish occupation since 1714** (1776 on) |
| Valencia (Castellón, Valencia, Alicante) | 29 June 1707, the Nueva Planta decree after Almansa | **Valencia · Spanish occupation since 1707** |
| Majorca, Ibiza, Formentera | 2 July 1715, Majorca's surrender | **Balearic Islands · Spanish occupation since 1715** |
| Menorca | British 29 September 1708, French 29 June 1756, British 10 February 1763, Spanish 5 February 1782, British 16 November 1798, Spanish 25 March 1802 (Peace of Amiens) | **Menorca · Spanish occupation since 1802 (British since 1708)** (1857) |
| Upper Navarre | 25 July 1512, the fall of Pamplona to Castile | **Navarre · Spanish occupation since 1512** (1526 on) |
| Biscay, Gipuzkoa, Álava | 21 July 1876, the law abolishing the fueros after the Third Carlist War | **Basque Country · Spanish occupation since 1876** (1929 on) |
| Northern Catalonia (Pyrénées-Orientales) | 7 November 1659, the Treaty of the Pyrenees | **Northern Catalonia · French occupation since 1659** |
| Corsica | 8 May 1769, Ponte Novu | **Corsica · French occupation since 1769** |

None has ended. Granada, Lille and Alsace, and the German lands taken in 1945 (Germany accepted those borders by treaty in 1970 and 1990), are left out; reasons in the survey.

**Ended conquests in the east.** These read occupation at the stops they cover, until independence or the treaty that ended them. The lands come from Natural Earth admin-1 units in [parts.rs](../../../crates/timefly_core/src/culture/parts.rs).

| Where | Occupier and years | Line at a stop |
| --- | --- | --- |
| Russian Poland (Masovia, Łódź, Świętokrzyskie, Lublin, Podlachia, Marijampolė) | Russian from the Congress of Vienna (9 June 1815) to the German capture of Warsaw (5 August 1915) | **Kingdom of Poland · Russian occupation since 1815** (1857) |
| Greater Poland and Kuyavia | Prussian 23 January 1793 to the Duchy of Warsaw (1807), then 9 June 1815 to the Greater Poland Uprising's armistice (16 February 1919) | **Greater Poland · Prussian occupation since 1815** (1857) |
| Pomerelia (east of 17.5° E); Gdańsk | Prussian from the first partition (5 August 1772) to Versailles (10 January 1920); Gdańsk from 4 April 1793 and again from 2 January 1814 | **Pomerelia · Prussian occupation since 1814** (Gdańsk, 1857) |
| Western Galicia (Lesser Poland, Subcarpathia); Kraków | Austrian 5 August 1772 to 31 October 1918; Kraków 1795–1809 and 16 November 1846–1918 | **Kingdom of Galicia and Lodomeria · Austrian occupation since 1772** (1776) |
| Eastern Galicia (Lviv, Ivano-Frankivsk, Ternopil) | Austrian 1772–1918; Polish from the end of the Polish–Ukrainian War (17 July 1919); Soviet from the invasion of 17 September 1939; German 30 June 1941; Soviet from 27 July 1944 to Ukraine's independence (24 August 1991) | **Eastern Galicia · Polish occupation since 1919 (Austrian since 1772)** (1929); **Eastern Galicia · Soviet occupation since 1944 (Austrian since 1772)** (1950, 1991) |
| Volhynia (Volyn, Rivne) | Russian from the third partition (24 October 1795) to 1915; Polish from the Peace of Riga (18 March 1921); Soviet 1939–41 and from 2 February 1944 to 24 August 1991 | **Volhynia · Polish occupation since 1921** (1929) |
| Western Belarus (Hrodna, Brest) | Russian 1795–1915; Polish from 18 March 1921; Soviet 1939–41 and from 16 July 1944 to Belarus's independence (25 August 1991) | **Western Belarus · Soviet occupation since 1944 (Polish since 1921)** (1950) |
| Lithuania (without Klaipėda) | Russian from the third partition to the German capture of Vilnius (19 September 1915) | **Vilna Governorate · Russian occupation since 1795** (1857) |
| Estonia | Russian from Reval's surrender (29 September 1710) to independence (24 February 1918) | **Reval Governorate · Russian occupation since 1710** (1776) |
| Livonia (Vidzeme, Riga), Latgale, Courland | Russian from Riga's surrender (4 July 1710), the first partition (1772) and Courland's annexation (28 March 1795), to Latvia's independence (18 November 1918) | **Courland Governorate · Russian occupation since 1795** (1857) |
| Finland; Old Finland (South Karelia, eastern Kymenlaakso) | Russian from the Treaty of Fredrikshamn (17 September 1809), Old Finland from the Treaty of Åbo (18 August 1743), to independence (6 December 1917) | **Grand Duchy of Finland · Russian occupation since 1809** (1857) |
| Crimea | Russian from the annexation of the Khanate (19 April 1783), Soviet from the founding of the Union (29 December 1922) to 24 August 1991 | **Crimea · Soviet occupation since 1922 (Russian since 1783)** (1929) |
| Bessarabia (Moldova west of the Dniester) | Russian 28 May 1812 to the union with Romania (9 April 1918); Soviet 28 June 1940–16 July 1941 and 24 August 1944 to Moldova's independence (27 August 1991) | **Bessarabia · Soviet occupation since 1944** (1950) |
| Lombardy; Venetia with Friuli | Austrian from the Congress of Vienna to Villafranca (12 July 1859) and to the handover of Venetia (19 October 1866) | **Kingdom of Lombardy-Venetia · Austrian occupation since 1815** (1857) |

Where the survey's line is blank in these lands, it names the state of the day: Taurida Governorate (1802–1917), the Kingdom of Poland (1815–1915), Vilna, Vitebsk and Volhynian Governorates, the Reval and Riga Governorates (to 1783), the Duchy of Courland (to 1795), the Kingdom of Galicia and Lodomeria (1772–1918), the Polish–Lithuanian Commonwealth (1569–1795), Poland (from 1918), the Byelorussian SSR and Belarus (from 25 August 1991). The names of the occupier's own state (*Russian Empire*, *Soviet Union*, *Russian Soviet Federative Socialist Republic*, *Kingdom of Prussia*, *German Confederation*, *Austrian Empire*, *Austria-Hungary*, *Poland*) give way to the occupation; where nothing else is left the line names the land.

**Ended conquests in the south.** The same, for Spain's, Aragon's and Venice's Mediterranean conquests, Gibraltar and South Tyrol. Gibraltar and South Tyrol end at the vote or settlement that closed them, like Northern Ireland.

| Where | Occupier and years | Line at a stop |
| --- | --- | --- |
| The mainland Kingdom of Naples (Campania, Apulia, Basilicata, Calabria, Molise, Abruzzo) | Spanish from Gonzalo de Córdoba's entry into Naples after Cerignola (16 May 1503) to the Austrian capture of Naples (7 July 1707) | **Kingdom of Naples · Spanish occupation since 1503** (1526) |
| Sardinia | Aragonese from the landing of the Infante Alfonso (13 June 1323; Arborea held out to 1420), Spanish from Ferdinand II's accession in Aragon (20 January 1479), Austrian 1708–17, Spanish again 1717 to the handover to Savoy (8 August 1720) | **Sardinia · Spanish occupation since 1479 (Aragonese since 1323)** (1526) |
| Crete | Venetian from 1211 to the surrender of Candia (27 September 1669) | **Crete · Venetian occupation since 1211** (1526) |
| Cyprus | Venetian from Caterina Cornaro's abdication (26 February 1489) to the fall of Famagusta (5 August 1571); the tribute Venice paid the sultan from 1517 does not make the Ottomans its rulers, so the survey's *Ottoman Empire* drops in those years | **Venetian occupation since 1489** (1526) |
| Gibraltar | British from its capture (4 August 1704) to the sovereignty referendum (10 September 1967) | **Gibraltar · British occupation since 1704** (1776–1950) |
| South Tyrol (the province of Bolzano) | Italian from the Treaty of Saint-Germain (10 September 1919) to the second autonomy statute (20 January 1972) | **South Tyrol · Italian occupation since 1919** (1929, 1950) |

The bracket names the earlier occupiers of an unbroken run (see *Dates*), so Cyprus under Britain names Venice (from 1489) and the Ottomans in its bracket, and Crete under the Ottomans **(Venetian since 1211)**. *Republic of Venice* and *Italy* give way to the occupation like the other occupiers' names. Genoese Corsica is left out until a start date for Genoa's rule is sourced. The survey's blank 1526 line names the **County of Tyrol** (Habsburg from 26 January 1363 to the Peace of Pressburg, 26 December 1805) in South Tyrol and the **Prince-Bishopric of Trent** (1027 to 25 February 1803) in Trentino.

**Ottoman vassals.** Where the survey reads the Ottoman Empire over a principality with its own princes, the line names the principality and **Ottoman overlordship**: Wallachia from 1417, Moldavia from 1456 (southern Bukovina until 1775, Bessarabia until 1812), Serbia from Miloš Obrenović's recognition (6 November 1817), the United Principalities from 24 January 1859, all until the Treaty of Berlin (13 July 1878). Serbia's outline is the 1833 frontier, drawn by hand.

**Empires at home.** A colonial empire's name drops where the survey names its own state beside it: Spain at 1526 and 1857, Portugal at 1526, Italy at 1929 and Belgium at 1929 and 1950 read the state alone. *Italian colonial empire* also gives way to **Italian occupation** in Libya, Eritrea and Somalia.

**Colonies inside today's countries.** British Somaliland ends at the old border running from 48° E, 8° N to the coast at 49° E, so Garowe reads Italian. Added rows: the Dodecanese (Italian from 4 May 1912, German from 11 September 1943, British from 9 May 1945 to 31 March 1947), Hatay (French with Syria from 24 July 1920 until it joined Turkey, 23 July 1939), Kwangchowan (French from 22 April 1898, Japanese from 21 February 1943 to 2 September 1945) and Nosy Be (French from 5 March 1841). The survey's *Viceroyalty of New Spain* over Puerto Rico after 1821 reads **Captaincy General of Puerto Rico**.

**Overseas lands, the Ryūkyūs and Hokkaidō** (Tony, 17 December 2026). Lands still ruled from overseas read occupation for their colonial years only, until the settlement their own people's elected bodies or votes accepted, as Northern Ireland does after 1998:

| Where | Occupier and years | Line at a stop |
| --- | --- | --- |
| French Guiana | French from 1664 (Portuguese 12 January 1809 to 8 November 1817) to the departments law of 19 March 1946 | **Colony of French Guiana · French occupation since 1664** (1776–1929) |
| Guadeloupe; Martinique | French from 28 June and 15 September 1635 to 19 March 1946 (the British wartime occupations fall between stops) | **Martinique · French occupation since 1635** (1776–1929) |
| Réunion | French from the first settlement (1665) to 19 March 1946 | **La Réunion · French occupation since 1665** (1857, 1929; Isle Bourbon at 1776) |
| Mayotte | French from the purchase of 25 April 1841 to the vote of 8 February 1976 to stay French | **Mayotte · French occupation since 1841** (1857–1950) |
| New Caledonia | French from annexation (24 September 1853) to the vote of 8 November 1998 approving the Nouméa Accord | **New Caledonia · French occupation since 1853** (1857–1991) |
| French Polynesia | French from the Tahiti protectorate (9 September 1842) to the vote of 28 September 1958 | **French Polynesia · French occupation since 1842** (1857–1950) |
| Puerto Rico | Spanish from Ponce de León's settlement (12 August 1508), US from the handover of 18 October 1898 to the commonwealth (25 July 1952) | **Puerto Rico · US occupation since 1898 (Spanish since 1508)** (1929, 1950) |
| Okinawa and the southern Ryūkyūs | Japanese from the annexation of 4 April 1879; US from 7 September 1945 to the reversion of 15 May 1972; Japanese again to the Present | **Ryūkyū Islands · US occupation since 1945 (Japanese since 1879)** (1950); **Okinawa · Japanese occupation since 1879** (1929, 1991, Present) |
| Hokkaidō | Japanese from annexation and renaming on 20 September 1869, to the Present | **Hokkaidō · Japanese occupation since 1869** (1929–Present) |

Wallis and Futuna asked for France's protection (1887) and stays as the survey reads it. The Amami Islands keep their lines (Satsuma from 1609, Japan, US administration to 1953). The outlines are hand-drawn boxes except French Guiana's, a Natural Earth admin-1 unit.

Sources: J. H. Elliott, *Imperial Spain 1469–1716* (London, 1963); H. Kamen, *The War of Succession in Spain 1700–15* (London, 1969); [Treaty of the Pyrenees](https://en.wikipedia.org/wiki/Treaty_of_the_Pyrenees); D. Carrington, *Granite Island: A Portrait of Corsica* (London, 1971); [Ley de 21 de julio de 1876](https://es.wikipedia.org/wiki/Ley_de_21_de_julio_de_1876); K. Hitchins, *The Romanians, 1774–1866* (Oxford, 1996); [Principality of Serbia](https://en.wikipedia.org/wiki/Principality_of_Serbia); [Italian Islands of the Aegean](https://en.wikipedia.org/wiki/Italian_Islands_of_the_Aegean); [Hatay State](https://en.wikipedia.org/wiki/Hatay_State); N. Davies, *God's Playground: A History of Poland* (rev. ed., Oxford, 2005); P. R. Magocsi, *A History of Ukraine* (2nd ed., Toronto, 2010); A. Plakans, *A Concise History of the Baltic States* (Cambridge, 2011); [Polish–Ukrainian War](https://en.wikipedia.org/wiki/Polish%E2%80%93Ukrainian_War); [Peace of Riga](https://en.wikipedia.org/wiki/Peace_of_Riga); [Soviet invasion of Poland](https://en.wikipedia.org/wiki/Soviet_invasion_of_Poland); [Russian annexation of Crimea (1783)](https://en.wikipedia.org/wiki/Annexation_of_the_Crimean_Khanate_by_the_Russian_Empire); [Treaty of Bucharest (1812)](https://en.wikipedia.org/wiki/Treaty_of_Bucharest_(1812)); [Kingdom of Lombardy–Venetia](https://en.wikipedia.org/wiki/Kingdom_of_Lombardy%E2%80%93Venetia); [Kouang-Tchéou-Wan](https://en.wikipedia.org/wiki/Guangzhouwan); [Nosy Be](https://en.wikipedia.org/wiki/Nosy_Be); [Spanish Naples](https://en.wikipedia.org/wiki/Kingdom_of_Naples#Spanish_rule); [Aragonese conquest of Sardinia](https://en.wikipedia.org/wiki/Kingdom_of_Sardinia#Aragonese_and_Spanish_rule); [Kingdom of Candia](https://en.wikipedia.org/wiki/Kingdom_of_Candia); [Venetian Cyprus](https://en.wikipedia.org/wiki/Venetian_Cyprus); [Capture of Gibraltar](https://en.wikipedia.org/wiki/Capture_of_Gibraltar); [1967 Gibraltar sovereignty referendum](https://en.wikipedia.org/wiki/1967_Gibraltar_sovereignty_referendum); [Treaty of Saint-Germain-en-Laye (1919)](https://en.wikipedia.org/wiki/Treaty_of_Saint-Germain-en-Laye_(1919)); [South Tyrol autonomy](https://en.wikipedia.org/wiki/Autonomous_Province_of_South_Tyrol); [Loi de départementalisation du 19 mars 1946](https://fr.wikipedia.org/wiki/Loi_de_d%C3%A9partementalisation_de_1946); [1976 Mayotte referendum](https://en.wikipedia.org/wiki/1976_Mayotte_status_referendum); [1998 New Caledonian Nouméa Accord referendum](https://en.wikipedia.org/wiki/1998_New_Caledonian_Noum%C3%A9a_Accord_referendum); [1958 French Polynesian constitutional referendum](https://en.wikipedia.org/wiki/1958_French_Polynesian_constitutional_referendum); [Puerto Rico Federal Relations Act / Constitution of 1952](https://en.wikipedia.org/wiki/Constitution_of_Puerto_Rico); [Ryukyu Disposition](https://en.wikipedia.org/wiki/Ryukyu_Disposition); [Hokkaidō](https://en.wikipedia.org/wiki/Hokkaido#Meiji_Restoration).

### Asia's survey fixes

The Asia occupation survey (17 December 2026) found colonial start dates that covered whole countries and survey lines that were blank, late or too wide. These fixes come before any new occupation lines.

**Later starts inside a colony.** A box inside the country takes its own start: in India the Naga Hills district (1866; Nagaland itself from Kohima, 1878), the Khasi Hills after the 1829–33 war (1833), Assam and Tripura from the Treaty of Yandabo (24 February 1826), the Lushai Hills (1890) and the Andaman settlement at Port Blair (10 March 1858; Japanese 23 March 1942 to 7 October 1945); in the Dutch East Indies Aceh from the fall of its capital (24 January 1874), Deli and the east Sumatran sultanates from the Deli contract (22 August 1862), south Bali from the 1906 puputan (20 September 1906) and western New Guinea from the first posts (1898) until the UN took it over (1 October 1962); in Ceylon the Kingdom of Kandy from the Kandyan Convention (2 March 1815), Jaffna from the Portuguese conquest (1619) and the rest from Dharmapala's bequest of Kotte (27 May 1597; the 1518 Colombo fort was given up in 1524); in Yemen Aden from its capture (19 January 1839), the western protectorate from 1872 and the Hadhramaut from the Qu'aiti treaty (1888), so Sana'a, Ta'izz and Marib never read British. Weihaiwei reads **British occupation since 1898** until its return (1 October 1930).

**Indochina.** *Indochinese Union* marks a colonial administration, and Vietnam, Laos and Cambodia read occupied throughout their table dates, as the survey names them by their own states: **Indochinese Union · French occupation since 1893** in Vientiane at 1929, **Cambodia · French occupation since 1863** at 1950.

**Names the survey gives too late or too widely.** *North Vietnam* reads **State of Vietnam** from the Élysée Accords (14 June 1949) to Geneva (21 July 1954); *Princely State of Hyderabad* reads **Dominion of India** from the annexation (18 September 1948) and **India** from 26 January 1950; *Kingdom of the Netherlands* in western New Guinea reads **Netherlands New Guinea** from 27 December 1949 to 1 October 1962; *Dutch East Indies* in Aceh reads **Sultanate of Aceh** before 1874. *Great Ming* drops south of the Himalaya (Nepal, Sikkim, Bhutan, Assam and its hills).

**Blank lines.** Where the survey names nothing, the line names the state of the day: the Kingdom of Mrauk-U (to 2 January 1785), the Konbaung Kingdom (29 February 1752 to 29 November 1885), the Ahom Kingdom (to Yandabo), the kingdoms of Luang Phrabang, Vientiane (1707) and Champasak (1713) until Siam took Vientiane in 1779, the Kingdom of Nepal (from the fall of Kathmandu, 25 September 1768), Mongolia (from the 1992 constitution), the kingdoms of Kandy (1469–1815), Kotte (1412–1597) and Jaffna (to 1619), the Sultanate of Aceh (1496 to 10 January 1903), the Imamate of Yemen (1635 to the Ottoman return to Sana'a, 1872) and the Kingdom of Yemen (1918–62). The outlines are Natural Earth admin-1 units and countries; North Yemen is drawn by hand.

Sources: K. M. de Silva, *A History of Sri Lanka* (rev. ed., Colombo, 2005); M. C. Ricklefs, *A History of Modern Indonesia since c. 1200* (4th ed., Stanford, 2008); T. Myint-U, *The River of Lost Footsteps* (New York, 2006); M. Stuart-Fox, *A History of Laos* (Cambridge, 1997); [Treaty of Yandabo](https://en.wikipedia.org/wiki/Treaty_of_Yandabo); [Naga Hills district](https://en.wikipedia.org/wiki/Naga_Hills_District); [Penal colony of Port Blair](https://en.wikipedia.org/wiki/Cellular_Jail); [Aceh War](https://en.wikipedia.org/wiki/Aceh_War); [Dutch intervention in Bali (1906)](https://en.wikipedia.org/wiki/Dutch_intervention_in_Bali_(1906)); [Netherlands New Guinea](https://en.wikipedia.org/wiki/Netherlands_New_Guinea); [Aden Protectorate](https://en.wikipedia.org/wiki/Aden_Protectorate); [Weihaiwei](https://en.wikipedia.org/wiki/Weihaiwei_under_British_rule); [State of Vietnam](https://en.wikipedia.org/wiki/State_of_Vietnam); [Annexation of Hyderabad](https://en.wikipedia.org/wiki/Annexation_of_Hyderabad).

**The 1600 and 1655 stops (22 December 2026).** The Dutch East Indies start box by box: Batavia (30 May 1619), south Sulawesi (1667), Priangan (1677), Padang (1663), the Javanese courts (1755), south Borneo (1787) and Sumatra (1821). The *Madras Presidency* drops from the Tamil and Kannada country until Britain took it (1792 and 1800), the *Mysore Kingdom* from the Tungabhadra before 1761, *Qing* from Taiwan before 1683, the *Portuguese* from Ternate and Banda from 1575, and *Vijayanagara* and the *Carnatic Sultanate* from Cochin. The line names instead Dutch Formosa (1624 to 1 February 1662, on the south-west coast), the sultanates of Ahmadnagar (to 1636) and Bijapur (to 1686), the Nayaks of Thanjavur (to 1673) and Madurai (to 1736), the Kingdom of Cochin, the Sultanate of Ternate (1575–1607) and the Imamate of Oman (from 1650). *Dai Viet (Mạc dynasty)* reads **Dai Viet (Trịnh lords)** in Hanoi from 1593 and *Poland-Lithuania* reads **Cossack Hetmanate** in Kyiv from the Treaty of Zboriv (18 August 1649) to Andrusovo (30 January 1667). Kandahar changed hands: Persian from 1622, Mughal from 1638, Persian from 1649 to 1709, Hotak to 1738. A record that carries its years in its name (*Cochinchina (1558-1653)*) loses them.

**The 1728 stop (22 December 2026).** Persia read nothing. The line names the *Safavid Empire* from 1501 to Nader Shah’s coronation (8 March 1736), and inside it who held the ground after Isfahan fell: the [Hotak dynasty](https://en.wikipedia.org/wiki/Hotak_dynasty) in central Persia (23 October 1722 to November 1729) and in Kandahar (1709 to 1738), the [Sadozai Sultanate of Herat](https://en.wikipedia.org/wiki/Sadozai_Sultanate_of_Herat) (1716 to 1732), and by the [Treaty of Constantinople](https://en.wikipedia.org/wiki/Treaty_of_Constantinople_(1724)) a Russian occupation of Gilan (to 1732) and of Baku and Derbent (to 1735) and an Ottoman one of Hamadan (1724 to 1730) and Kartli (1723 to 1735). *Ottoman Empire* reads **Kingdom of Serbia · Habsburg occupation** round Belgrade between the treaties of [Passarowitz and Belgrade](https://en.wikipedia.org/wiki/Kingdom_of_Serbia_(1718%E2%80%931739)) (21 July 1718 to 18 September 1739), and [Oltenia](https://en.wikipedia.org/wiki/Banat_of_Craiova) is under Habsburg occupation, not Ottoman overlordship, in the same years. The *Maratha Confederacy* drops from Odisha before 1751, Gujarat before 1753 and Hindustan before 1757; the *Sikh Confederacy* before 1748; *Awadh* from Agra; the *Mughal Empire* from Goa, Mysore, Herat and Kandahar; and the *Carnatic Sultanate* from Travancore. Blank lines name Venad and Travancore, Mysore, the [Keladi Nayaks](https://en.wikipedia.org/wiki/Nayakas_of_Keladi), the Zaporozhian Sich (to 1775), the Cossack Hetmanate under Russian overlordship (1667 to 1764) and the Russian Empire in Ingria, Kharkiv and the Urals (1721 to 1917). [Colonia del Sacramento](https://en.wikipedia.org/wiki/Colonia_del_Sacramento) is Portuguese from 1681 to 1777, but for 1705 to 1714, and Cape Breton is the French [Île-Royale](https://en.wikipedia.org/wiki/Louisbourg) from 1713 to 1758. The boxes are drawn by hand and stand for the towns in them, not for frontiers.

Sources: Ricklefs (2008), above; [Dutch Formosa](https://en.wikipedia.org/wiki/Dutch_Formosa); [Ahmadnagar Sultanate](https://en.wikipedia.org/wiki/Ahmadnagar_Sultanate); [Sultanate of Bijapur](https://en.wikipedia.org/wiki/Sultanate_of_Bijapur); [Thanjavur Nayak kingdom](https://en.wikipedia.org/wiki/Thanjavur_Nayak_kingdom); [Madurai Nayak dynasty](https://en.wikipedia.org/wiki/Madurai_Nayak_dynasty); [Kingdom of Cochin](https://en.wikipedia.org/wiki/Kingdom_of_Cochin); [Sultanate of Ternate](https://en.wikipedia.org/wiki/Sultanate_of_Ternate); [Yaruba dynasty](https://en.wikipedia.org/wiki/Yaruba_dynasty); [Mạc dynasty](https://en.wikipedia.org/wiki/M%E1%BA%A1c_dynasty); [Treaty of Zboriv](https://en.wikipedia.org/wiki/Treaty_of_Zboriv); [Truce of Andrusovo](https://en.wikipedia.org/wiki/Truce_of_Andrusovo); [Mughal–Safavid war of 1649–1653](https://en.wikipedia.org/wiki/Mughal%E2%80%93Safavid_war_(1649%E2%80%931653)); [Third Anglo-Mysore War](https://en.wikipedia.org/wiki/Third_Anglo-Mysore_War).

**Persia after Nader Shah (22 December 2026).** The survey keeps the *Afsharid Empire* whole at the 1776 stop, from Tbilisi and Muscat to the Indus and Samarkand, but it broke up when Nader Shah was killed on 20 June 1747. From then on the line reads the *Durrani Empire* from Sistan and Herat to the Indus and the Amu Darya, beside its vassals in Kalat and Sindh ([Durrani Empire](https://en.wikipedia.org/wiki/Durrani_Empire)); the *Khanates of the Caucasus* north of the Aras, where the survey names no khan ([Khanates of the Caucasus](https://en.wikipedia.org/wiki/Khanates_of_the_Caucasus)); *Afsharid Khorasan* round Mashhad, which Nader’s grandson Shahrokh kept; and from 1751 to November 1794 the *Zand dynasty* in the rest of Persia ([Iranica](https://iranicaonline.org/articles/zand-dynasty)). The Afsharid name drops beside the Omani Empire, the khanates of Khiva and Bukhara, the Erivan and Nakhichevan khanates and Kartli-Kakheti, and on the Turkmen steppe with Merv. The borders are boxes drawn by eye.

### Asia's ended conquests

The second Asia pass (17 December 2026) marks conquests that ended but cover a stop, by the same three tests as Europe (taken by force, not settled by treaty or vote, a distinct people).

**The Caucasus.** Russian from the annexation of Kartli-Kakheti (12 September 1801), Imereti (1810), Abkhazia (1864, after the principality's protectorate from 17 February 1810) and Adjara (Berlin, 25 August 1878); Erivan and Nakhchivan from Turkmenchay (22 February 1828); Baku and the eastern khanates from 3 October 1806. Each runs to the republics' independence in May 1918. Soviet from the Red Army's conquests (Baku 28 April 1920, Nakhchivan 28 July 1920, Yerevan 2 December 1920, Tbilisi 25 February 1921, Abkhazia 4 March, Kutaisi 10 March, Batumi 19 March 1921) to each declaration of independence (Georgia 9 April, Armenia 21 September, Azerbaijan 18 October 1991). Where the 1918–21 independence lasted more than two years (Georgia, Yerevan) the Soviet line does not carry the Russian date in brackets. The line names the Caucasus Viceroyalty (1844–83), then the survey's Transcaucasian SFSR, then each SSR from 5 December 1936, and the Republic of Georgia (14 November 1990) and of Armenia (23 August 1990) by their renamed titles.

**The Kazakh steppe and Turkestan.** Russian from the abolition of the khans (Middle Zhuz 22 July 1822, Junior 1824, Senior and Semirechye 1848), the Syr Darya forts taken from Kokand (Chimkent 22 September 1864), Tashkent (29 June 1865), Khujand (24 May 1866), Samarkand (14 May 1868), Krasnovodsk (1869), the Chüy valley (Pishpek, 1862), Issyk-Kul (1855), Kokand (annexed 19 February 1876), Geok Tepe (24 January 1881), Merv (31 January 1884) and the Pamirs (11 March 1895); Soviet from the Union treaty (29 December 1922) to independence (Kyrgyzstan and Uzbekistan 31 August, Tajikistan 9 September, Turkmenistan 27 October, Kazakhstan 16 December 1991). Khiva (2 February 1920) and Bukhara (2 September 1920) kept their rulers under Russian protection and read **Soviet occupation since 1920**. The line names the Kazakh and Kyrgyz lands, then the Kirghiz (1920) and Kazak (1925) ASSRs, the Uzbek and Turkmen SSRs (27 October 1924), the Kara-Kirghiz AO and Kirghiz ASSR, the Tajik ASSR and SSR (16 October 1929), the Kazakh and Kirghiz SSRs (5 December 1936) and the Republic of Kyrgyzstan (15 December 1990). The survey's *Qing* drops on the steppe Russia held, and reads **Khanate of Kokand** in the Chüy valley from Pishpek's founding (1825); Kokand's Tashkent and Syr Darya towns, blank in the survey, read **Khanate of Kokand** to 1865.

**Elsewhere.** Vientiane reads **Siamese occupation since 1828** from its sack to the Franco-Siamese treaty (3 October 1893), named *Vientiane*; *Rattanakosin Kingdom Mandala* gives way to it there, while Luang Phrabang and Champasak kept their kings. Portuguese Hormuz (1515 to 3 May 1622), Muscat (1507 to 26 January 1650), Sohar (1507–1643) and Bahrain (1521–1602). The survey's *Ottoman Empire* in Bahrain drops before 1602 and reads **Persia** to 1783 and **Sheikhdom of Bahrain** after the Al Khalifa took it (28 July 1783). Kuwait reads **Iraqi occupation since 1990** (2 August 1990 to 26 February 1991). Israel's south Lebanon security zone (Naqoura, Bint Jbeil, Marjayoun and Jezzine) reads **Lebanon · Israeli occupation since 1985** (10 June 1985 to 24 May 2000), and the survey's *Israel* over the rest of Lebanon (6 June 1982 to 24 May 2000) reads **Lebanon**. Gaza from the Egyptian invasion of May 1948 to June 1967 reads **Egyptian occupation** (apart from Israel's months of 1956–57), named **All-Palestine Government** while that government sat (22 September 1948 to 3 November 1956); the run now carries through the mandate, so Gaza's Israeli line names the Ottoman start in brackets.

Sources: F. Kazemzadeh, *The Struggle for Transcaucasia, 1917–1921* (New York, 1951); R. G. Suny, *The Making of the Georgian Nation* (2nd ed., Bloomington, 1994); M. B. Olcott, *The Kazakhs* (2nd ed., Stanford, 1995); S. Becker, *Russia's Protectorates in Central Asia* (Cambridge, Mass., 1968); M. Stuart-Fox, *A History of Laos* (Cambridge, 1997); [Portuguese presence in the Persian Gulf](https://en.wikipedia.org/wiki/Portuguese_presence_in_the_Persian_Gulf); [Iraqi invasion of Kuwait](https://en.wikipedia.org/wiki/Iraqi_invasion_of_Kuwait); [South Lebanon security belt](https://en.wikipedia.org/wiki/South_Lebanon_security_belt_administration); [All-Palestine Government](https://en.wikipedia.org/wiki/All-Palestine_Government); [Occupation of the Gaza Strip by Egypt](https://en.wikipedia.org/wiki/Occupation_of_the_Gaza_Strip_by_Egypt).

### Asia's held lands

The third Asia pass (17 December 2026) marks lands taken by force and still held against a living national movement, by the same tests. Each reads by its own name in place of the holding state's (*China*, *Indonesia*, *Siam* or *Thailand*, *Đại Nam* or *Vietnam*, *Burma* or *Myanmar*, *Dominion of India* or *India*), inside Natural Earth admin-1 outlines.

- **East Turkestan** (Xinjiang): **Chinese occupation since 1912** from the Qing abdication (12 February 1912); the Qing conquest reads before it, so the bracket names the Qing return after Yaqub Beg (1877) or the Russian Ili (1885).
- **Southern Mongolia** (Inner Mongolia): Chinese from 1912; Japanese in the Manchukuo banners (1 March 1932) and Mengjiang (Hohhot, 14 October 1937) to 20 August 1945; Hulunbuir Chinese only from the end of its autonomy (28 January 1920), Japanese from 5 December 1932.
- **Amdo** (Qinghai) from the fall of Xining (5 September 1949) and **Kham** (Sichuan west of 102.3° E) from the PLA's entry to Kangding (24 March 1950); the Tibet Autonomous Region keeps its own line.
- **West Papua** (Papua and West Papua provinces): Dutch from 1898, under the UN from 1 October 1962, **Indonesian occupation since 1963** from the handover of 1 May 1963.
- **Patani** (Pattani, Yala, Narathiwat): **Siamese occupation since 1902**, Thai from 24 June 1939.
- **Panduranga** (Ninh Thuận, Bình Thuận): Vietnamese from Minh Mạng's annexation (1832), French 1883–1954, Vietnamese again from Geneva. A return to an earlier occupier dates from its first run, as Russia's does, so it reads **Vietnamese occupation since 1832 (French since 1883)**.
- **Arakan** (Rakhine): Burmese from the fall of Mrauk-U (2 January 1785), British 1826–1948 (Japanese 1942–45), Burmese from independence; it reads **Burmese occupation since 1785** by the same rule.
- **Karen State** (Kayin): British from Yandabo (1826), **Burmese occupation since 1948**.
- **Manipur**: British from the Anglo-Manipur War (27 April 1891), **Indian occupation since 1949** from the merger signed under guard (21 September 1949). Manipur's two years under its own constitution break the run, so no British bracket follows.
- **Naga Hills** (Nagaland): British from Kohima's founding as district headquarters (1878), **Indian occupation since 1947** from the transfer of power (15 August 1947), the day after the Naga National Council declared independence.

Sources: J. A. Millward, *Eurasian Crossroads: A History of Xinjiang* (New York, 2007); C. P. Atwood, *Young Mongols and Vigilantes in Inner Mongolia's Interregnum Decades* (Leiden, 2002); T. Shakya, *The Dragon in the Land of Snows* (London, 1999); J. Saltford, *The United Nations and the Indonesian Takeover of West Papua, 1962–1969* (London, 2003); W. K. Che Man, *Muslim Separatism* (Singapore, 1990); P.-B. Lafont, *Le Champa* (Paris, 2007); M. W. Charney, *A History of Modern Burma* (Cambridge, 2009); M. Smith, *Burma: Insurgency and the Politics of Ethnicity* (London, 1991); [Manipur Merger Agreement](https://en.wikipedia.org/wiki/Manipur_Merger_Agreement); [Naga National Council](https://en.wikipedia.org/wiki/Naga_National_Council).

### Kurdistan, Western Armenia and Balochistan

The last Asia pass (17 December 2026) marks the lands of the Kurds, the Armenians, the Baloch and the Ahwazi Arabs, by their own names in place of the holding state's.

- **Northern Kurdistan** (Diyarbakır, Batman, Siirt, Şırnak, Hakkâri, Van, Bitlis, Muş, Bingöl, Tunceli, Mardin, Ağrı): **Ottoman occupation since 1847** from the fall of Bohtan, the last emirate (Soran fell in 1836), **Turkish** from the republic (29 October 1923). Van, also in the Armenian provinces, reads with Kurdistan, whose people live there now.
- **Western Armenia** (Erzurum, Erzincan, Bayburt): Ottoman from Chaldiran (23 August 1514), Russian 1916–18, Turkish from 1923. **Kars and Ardahan**: Ottoman from 1534, Russian from the fall of Kars (18 November 1877) to April 1918, Turkish from the capture of Kars from the Republic of Armenia (30 October 1920). **Iğdır**: Russian from Turkmenchay (1828), Turkish from November 1920. A removed people's land reads occupation unless its own state ceded it by treaty: Soviet Armenia signed the 1921 Treaty of Kars under Bolshevik rule, and independent Armenia has ratified no border treaty since.
- **Eastern Kurdistan** (Kordestan, Kermanshah, West Azerbaijan south of 37.3° N): **Persian occupation since 1867** from the end of the Ardalan emirate, Iranian from the renaming (21 March 1935).
- **Iraqi Kurdistan** (Duhok, Erbil, Sulaymaniyah): Ottoman from the end of the Baban emirate (1850), British from the occupation of Mosul (15 November 1918), Iraqi from independence (3 October 1932), until the constitution vote of 15 October 2005 settled the Kurdistan Region.
- **Balochistan**: British from the Jacobabad treaty (8 December 1876), **Pakistani occupation since 1948** from the Khan of Kalat's accession (27 March 1948); Gwadar Omani until Pakistan bought it (8 September 1958).
- **Western Baluchestan** (Sistan and Baluchestan): **Persian occupation since 1928** from Reza Shah's defeat of Dost Mohammad Khan, Iranian from 1935. **Khuzestan**: **Persian occupation since 1925** from the arrest of Sheikh Khazal of Mohammerah (20 April 1925), Iranian from 1935.

Sources: D. McDowall, *A Modern History of the Kurds* (3rd ed., London, 2004); R. G. Hovannisian, *The Republic of Armenia* (4 vols., Berkeley, 1971–96); S. S. Harrison, *In Afghanistan's Shadow: Baluch Nationalism and Soviet Temptations* (New York, 1981); [Treaty of Kars](https://en.wikipedia.org/wiki/Treaty_of_Kars); [Sheikh Khazal](https://en.wikipedia.org/wiki/Khaz%27al_al-Ka%27bi); [Khanate of Kalat](https://en.wikipedia.org/wiki/Khanate_of_Kalat).

### Africa and the Americas: survey fixes

The Africa and Americas occupation survey (17 December 2026) found colonial start dates that covered whole countries, names the survey stretches too far or leaves blank, and claims it draws where the claimant never ruled. These fixes come before any new occupation lines (`culture/atlantic.rs` and boxes in `culture/colonies.rs`).

**Later starts inside a colony.** A box inside the country takes its own dates: Spanish Oran (17 May 1509 to 20 January 1708 and 1 July 1732 to 29 February 1792) and Tripoli (25 July 1510 until Charles V gave it to the Knights of St John, 24 March 1530); the Algerian Sahara from In Salah (5 January 1900) and the Hoggar (Battle of Tit, 7 May 1902); the Tangier International Zone reads Spanish only while Spain held it (14 June 1940 to 11 October 1945); Villa Cisneros (Dakhla), outside the Western Sahara outline, reads **Western Sahara · Spanish occupation** from 26 December 1884; Darfur British only from Ali Dinar's fall (6 November 1916); Nigeria from Lagos (6 August 1861), the Oil Rivers Protectorate (5 June 1885), Yorubaland (1893) and the protectorates of 1 January 1900; Ghana's Northern Territories from 1 January 1901; Río Muni from the Treaty of Paris (27 June 1900); Ziguinchor Portuguese from 1645 to the 1886 convention's handover (22 April 1888); Lourenço Marques from 1787 and the Gaza kingdom's land from Gungunhana's capture (28 December 1895); Grande Comore, Anjouan and Mohéli from the protectorate of 6 January 1886; Walvis Bay British from 12 March 1878 and South African from 1910 until its handover to Namibia (1 March 1994); Baja California from the Loreto mission (19 October 1697) and northern Mexico from Nueva Vizcaya (Durango, 8 July 1563); inland Colombia from Bogotá's founding (6 August 1538). Spain claimed but never held Patagonia, the Chaco, Acre, the Galápagos, Rapa Nui (from González de Haedo's visit, 20 November 1770) or the Mosquito Coast: no occupation there, and the line adds **Spanish claim** until independence.

**Lands the country lookup missed.** Outlines from Natural Earth admin-1 units and countries name Djibouti (the *British Somaliland* outline covers it), the British Southern Cameroons (German from 14 July 1884, British from 18 February 1916 to 1 October 1961), Ethiopia's Somali region (Italian from 5 May 1936, British military administration from 17 March 1941 to 23 September 1948), Mozambique, the Mosquito Coast, Colombia, Ecuador, Peru, Nicaragua and Honduras. The Sudan, Namibia and Eswatini read occupied throughout their table dates, as the survey names them by their own states. *Gold Coast* and *South Africa* mark a colonial administration, so South Africa reads **South African occupation** until the first free election (27 April 1994), while the Zulu Kingdom and Thembuland keep their own names until a colonial line covers them; the survey's *South Africa* above the line gives way to it.

**Names the survey gives too widely or with years.** *Ethiopia (1942-1952)* and its siblings read by the government of the day (Ethiopian Empire to 12 September 1974, the Derg's Provisional Military Government to 10 September 1987, the People's Democratic Republic to 28 May 1991, the Transitional Government to 21 August 1995); *Namibia* over Walvis Bay reads **Walvis Bay** to 1994; *Turco-Egyptian* and *Anglo-Egyptian Sudan* over Darfur read **Sultanate of Darfur** while it stood (1603 to Manawashi, 24 October 1874; 1898–1916); *Northern Territories* reads **Northern Territories of the Gold Coast**; *Danish Colonial Empire (1733-1917)* reads **Danish West Indies**.

**Claims dropped.** *Belgian colonial empire* over the Tangier zone (Belgium was one of its eight powers); *Tanganyika Territory* over Zanzibar; the consular districts *Bight of Benin* and *Bight of Biafra*; the Regency of Algiers over Spanish Oran and the Ottomans over Spanish Tripoli; *Argentina* and the *Argentine Confederation* over the Falklands after Britain took them (3 January 1833; they read **Falkland Islands**) and Tierra del Fuego over South Georgia; *Viceroyalty of New Spain* after Mexico's independence (27 September 1821); *State of Venezuela* over Trinidad; *British Guiana* over the Lesser Antilles; *Spanish Empire* over the Kalinago islands and the Mosquito Coast, over Trinidad before San José de Oruña (1592) and over the Bahamas before the Eleutheran Adventurers (1648); *Mexico* over Chan Santa Cruz until its capital fell (4 May 1901).

**Blank lines.** Where the survey names nothing, the line names the state of the day: Obock (11 March 1862), French Somaliland (20 May 1896) and the French Territory of the Afars and the Issas (5 July 1967 to 27 June 1977); Spain at Ceuta (from the Treaty of Lisbon, 13 February 1668) and Melilla (17 September 1497); the Funj Sultanate (1504 to 14 June 1821); the Sultanate of Darfur; the Kingdom of Lagos (to 6 August 1861); German South West Africa (7 August 1884 to 9 July 1915) and South West Africa (to 21 March 1990); the Bechuanaland Protectorate (31 March 1885 to 30 September 1966); Swaziland (1903–68); the Comoros (9 May 1946 to 6 July 1975); the Captaincy of Mozambique (to 1752), Portuguese East Africa (Lourenço Marques from 1787, the south from 1895), the Gaza Empire (1828–1895), the People's Republic of Mozambique (25 June 1975 to 30 November 1990) and Mozambique; the Miskito Kingdom until the Treaty of Managua (28 January 1860) in Nicaragua and the Wyke–Cruz Treaty (28 November 1860) in Honduras, then the Mosquito Reserve until its "reincorporation" (20 November 1894); Rapa Nui until Chile's annexation (9 September 1888). Under the survey's provinces the line adds the country: the Republic of New Granada (21 November 1831), the Granadine Confederation (22 May 1858), the United States of Colombia (8 May 1863) and Colombia (7 August 1886); Ecuador (13 May 1830); Peru (28 July 1821; not in Tacna while Chile held it, 26 May 1880 to 28 August 1929); Nicaragua (30 April 1838) and Honduras (5 November 1838), outside the Mosquito Coast until it joined them.

Sources: J. M. Abun-Nasr, *A History of the Maghrib in the Islamic Period* (Cambridge, 1987); P. M. Holt and M. W. Daly, *A History of the Sudan* (6th ed., Harlow, 2011); M. Crowder, *West Africa under Colonial Rule* (London, 1968); M. Newitt, *A History of Mozambique* (London, 1995); H. Marcus, *A History of Ethiopia* (Berkeley, 1994); C. Naylor, *Penny Ante Imperialism: The Mosquito Shore and the Bay of Honduras* (Leiden, 2015); D. Bushnell, *The Making of Modern Colombia* (Berkeley, 1993); [Tangier International Zone](https://en.wikipedia.org/wiki/Tangier_International_Zone); [Spanish Oran](https://en.wikipedia.org/wiki/Spanish_Oran); [Spanish Tripoli](https://en.wikipedia.org/wiki/Spanish_Tripoli); [Dakhla](https://en.wikipedia.org/wiki/Dakhla,_Western_Sahara); [Walvis Bay](https://en.wikipedia.org/wiki/Walvis_Bay); [Southern Cameroons](https://en.wikipedia.org/wiki/Southern_Cameroons); [British Military Administration (Somalia)](https://en.wikipedia.org/wiki/British_Military_Administration_(Somalia)); [Caste War of Yucatán](https://en.wikipedia.org/wiki/Caste_War_of_Yucat%C3%A1n); [Mosquito Coast](https://en.wikipedia.org/wiki/Mosquito_Coast); [Treaty of Lima (1929)](https://en.wikipedia.org/wiki/Treaty_of_Lima_(1929)).

### Africa's held and ended occupations

The Africa pass (17 December 2026) marks lands taken by force and still held against a living national movement, and occupations that ended at a stop, by the same tests as Asia. Lands that joined by a vote are not occupation (the British Southern Cameroons read Cameroon from the 1961 plebiscite). A held land reads by its own name in place of the holding state's, inside Natural Earth admin-1 outlines (`culture/atlantic.rs`, rows in `culture/colonies.rs`).

**Still held.**

- **Cabinda** (Angola's Cabinda province): Portuguese from the Treaty of Simulambuco (1 February 1885), **Angolan occupation since 1975** from independence (11 November 1975); FLEC has fought since 1963.
- **Ogaden** (Ethiopia's Somali region): Ethiopian from Menelik's raids and the Jijiga garrison (1891), Italian from 5 May 1936, British military administration from 17 March 1941, Ethiopian again from 23 September 1948, so it reads **Ethiopian occupation since 1891 (Italian since 1936, British since 1941)**.
- **Azawad** (Kidal, Timbuktu and Gao regions): French from the column that took Timbuktu (10 January 1894), **Malian occupation since 1960** from independence (22 September 1960).
- **Oromia** (Ethiopia's Oromia region, without Addis Ababa, Harar and Dire Dawa): Ethiopian by area from Menelik's conquest: the Shewan lands from his first southern campaign (1881), Wellega and Illubabor from Gobana's campaigns (1886), Arsi (1887, after Azule), Hararghe from Chelenqo (6 January 1887), Bale (1893), Borana and Guji (1897), and Jimma, a tributary from 1882, from its annexation (1932); Italian from 5 May 1936 to 5 May 1941. Nekemte reads **Ethiopian occupation since 1886 (Italian since 1936)**.
- **Biafra** (Abia, Anambra, Ebonyi, Enugu and Imo): British as the rest of southern Nigeria, **Nigerian occupation since 1970** from Biafra's surrender (15 January 1970). The war years break the run, so no British bracket follows.
- **Casamance** (Ziguinchor, Sédhiou and Kolda): Portuguese from 1645, French from 22 April 1888, **Senegalese occupation since 1960** from independence (20 August 1960); the MFDC has fought since 1982.
- **Ceuta**: Portuguese from its conquest (21 August 1415), **Spanish occupation since 1668** from the Treaty of Lisbon (13 February 1668). **Melilla**: **Spanish occupation since 1497** (17 September 1497). Morocco has claimed both since 1956, and neither has had a vote, unlike Gibraltar in 1967.
- **The Chagos** (British Indian Ocean Territory): French from the first plantations (1783), **British occupation since 1814** from the Treaty of Paris (30 May 1814). Britain removed the Chagossians in 1968–73; the 2025 treaty with Mauritius is not yet ratified.

**Ended.** **Eritrea** reads **Ethiopian occupation since 1962** from the end of the UN federation (14 November 1962) to the fall of Asmara (24 May 1991); the federation breaks the run, so no British bracket follows. **South Sudan** reads **Sudanese occupation since 1956 (British since 1899)** from independence (1 January 1956) to its own (9 July 2011). **The Sudan** reads **Egyptian occupation since 1821** from the Funj surrender at Sennar (14 June 1821) to the fall of Khartoum (26 January 1885), and in Darfur from Manawashi (24 October 1874) to Slatin's surrender (23 December 1883). The Mahdist state (1885–98) breaks the run, so the British line from 1899 carries no Egyptian bracket.

Sources: H. Marcus, *A History of Ethiopia* (Berkeley, 1994); M. Hassen, *The Oromo of Ethiopia: A History 1570–1860* (Cambridge, 1990); [Menelik II's conquests](https://en.wikipedia.org/wiki/Menelik%27s_Invasions); P. M. Holt and M. W. Daly, *A History of the Sudan* (6th ed., Harlow, 2011); R. Iyob, *The Eritrean Struggle for Independence* (Cambridge, 1995); J. de St. Jorre, *The Nigerian Civil War* (London, 1972); M. Crowder, *West Africa under Colonial Rule* (London, 1968); [Treaty of Simulambuco](https://en.wikipedia.org/wiki/Treaty_of_Simulambuco); [Casamance conflict](https://en.wikipedia.org/wiki/Casamance_conflict); [Ceuta](https://en.wikipedia.org/wiki/Ceuta); [Chagos Archipelago sovereignty dispute](https://en.wikipedia.org/wiki/Chagos_Archipelago_sovereignty_dispute).

### The Americas' held and ended occupations

The Americas pass (17 December 2026) uses the same tests as Africa, inside Natural Earth admin-1 outlines, an OpenHistoricalMap outline for the Canal Zone and boxes for the islands (`culture/atlantic.rs`, rows in `culture/colonies.rs`). Spain's and Portugal's colonies already read occupation to independence; this pass adds the lands their successor states took by war, and the island territories.

**Still held.**

- **Wallmapu** (Chile's Araucanía and Los Ríos regions, without Valdivia, a Spanish fort from 1645): **Chilean occupation since 1862** from the first forts of the occupation of the Araucanía (the Araucanía's dated line), held from the refounding of Villarrica (1 January 1883).
- **Puelmapu** (Argentina's Neuquén and Río Negro): **Argentine occupation since 1879** from Roca's campaign reaching the Río Negro (25 May 1879).
- **Rapa Nui**: **Chilean occupation since 1888** from the annexation (9 September 1888).
- **Mosquitia**: **Nicaraguan occupation since 1894** from the reincorporation of the Mosquito Reserve (20 November 1894), and in Honduras **Honduran occupation since 1860** from the Wyke–Cruz Treaty (28 November 1860).
- **Guantánamo Bay**: **US occupation since 1898 (Spanish since 1511)**, from the Treaty of Paris (10 December 1898); the naval base under the 1903 lease, which Cuba has rejected since 1959.
- **The US Virgin Islands**: Danish from the settlement of St Thomas (25 May 1672), **US occupation since 1917 (Danish since 1672)** from the purchase (31 March 1917). They no longer read as US settler land, like Puerto Rico.

**Ended.**

- **The Panama Canal Zone** (without Colón): **US occupation since 1904** from the takeover of the canal works (4 May 1904) to the Torrijos–Carter Treaties (1 October 1979).
- **Arica and Tacna**: **Chilean occupation since 1880** from the battles of Tacna (26 May 1880) and Arica (7 June 1880) to the Treaty of Lima (28 August 1929), which returned Tacna to Peru and ceded Arica to Chile. Arica reads **Peru** between independence and the war, where the survey had no line.
- **Greenland**: **Danish occupation since 1721** from Hans Egede's mission (3 July 1721) to the constitution of 5 June 1953, which made it a county of Denmark; it reads by its own name, Nunaat.
- **The Dutch Caribbean**: Curaçao, Aruba and Bonaire from 1634, Sint Eustatius and Saba from 1636 and Sint Maarten from the Treaty of Concordia (23 March 1648), with Britain's wartime occupations (1800–03 and 1807–16 in the Leeward islands, 1810–16 in the Windward), to the Charter for the Kingdom of the Netherlands (15 December 1954): Willemstad 1950 reads **Dutch occupation since 1634 (British since 1800)**.
- **Britain's island territories**: Bermuda (1612) until its independence vote (16 August 1995); the Cayman Islands (1734), the British Virgin Islands (1672), the Turks and Caicos (1681), Montserrat (1632), Anguilla (1650), the Falklands (1833) and Saint Helena (1659) until the British Overseas Territories Act gave their people full British citizenship (21 May 2002). Argentina's ten weeks on the Falklands in 1982 fall between stops and are too short to break the run.

Sources: J. Bengoa, *Historia del pueblo mapuche* (Santiago, 1985); [Occupation of the Araucanía](https://en.wikipedia.org/wiki/Occupation_of_the_Araucan%C3%ADa); [Conquest of the Desert](https://en.wikipedia.org/wiki/Conquest_of_the_Desert); [Easter Island annexation](https://en.wikipedia.org/wiki/Easter_Island#Chilean_annexation); [Mosquito Coast](https://en.wikipedia.org/wiki/Mosquito_Coast); [Guantanamo Bay Naval Base](https://en.wikipedia.org/wiki/Guantanamo_Bay_Naval_Base); [Treaty of the Danish West Indies](https://en.wikipedia.org/wiki/Treaty_of_the_Danish_West_Indies); [Panama Canal Zone](https://en.wikipedia.org/wiki/Panama_Canal_Zone) (outline: [OpenHistoricalMap relation 2873302](https://www.openhistoricalmap.org/relation/2873302), ODbL); [Treaty of Lima (1929)](https://en.wikipedia.org/wiki/Treaty_of_Lima_(1929)); [History of Greenland](https://en.wikipedia.org/wiki/History_of_Greenland); [Charter for the Kingdom of the Netherlands](https://en.wikipedia.org/wiki/Charter_for_the_Kingdom_of_the_Netherlands); [British Overseas Territories Act 2002](https://www.legislation.gov.uk/ukpga/2002/8).

### Palestine's and Malta's long runs

Tony's rulings in the Africa and Americas survey doc (D8, 17 December 2026): Palestine's foreign rulers read as occupation in every era, except the Arab caliphates, and a run starts when the people's own last state fell. The bracket has no cap. A table in [eras.rs](../../../crates/timefly_core/src/culture/eras.rs) dates each era across the whole Mandate outline; the survey's own names for the place stay (**Province of Judaea · Roman occupation since 63 BCE**), and its names for the empire or the period give way to the occupation. The colony table and the empire borders stay silent there.

- **Palestine, first run.** Babylonian from the fall of Jerusalem (586 BCE), Achaemenid (539 BCE), Macedonian (332 BCE), Ptolemaic (301 BCE) and Seleucid (200 BCE), until the Hasmonean kingdom (140 BCE), which reads by its own name.
- **Second run.** Roman from Pompey's capture of Jerusalem (63 BCE), Parthian (40–37 BCE), Byzantine from the division of the empire (395), Sasanian (614–629), to the Arab conquest (Yarmouk, 636). The caliphates (636–1099), with the Seljuk sultans who ruled in the Abbasid caliph's name, are not occupation and end the run.
- **Third run.** Crusader from the fall of Jerusalem (15 July 1099), Ayyubid (Hattin and Jerusalem, October 1187), Mamluk (Ain Jalut, September 1260), Ottoman (December 1516) and British (November 1917), to the Mandate's end. Muhammad Ali's Egypt held Palestine in 1831–40 as an Ottoman province, so it does not break the Ottoman run. Gaza at the Present reads **Israeli occupation since 1967 (Crusader since 1099, Ayyubid since 1187, Mamluk since 1260, Ottoman since 1516, British since 1917, Egyptian since 1948)**; Israel's months in Gaza in 1956–57 are shorter than the dating step and do not show. Jordan's administration (1948–67) breaks the West Bank's run, so it reads **Israeli occupation since 1967** with no bracket.
- **Malta.** The Phoenicians settled among the islanders from about 700 BCE and merged with them; the run starts when Carthage ruled the islands (about 550 BCE): Carthaginian, Roman (218 BCE), Byzantine (535), Aghlabid (870), Fatimid (909), Norman (1091), Hohenstaufen (1194), Angevin (1266), Aragonese (1283), Hospitaller (1530), French (1798) and British (5 September 1800), to independence (21 September 1964). Al-Himyari wrote that the islands lay almost empty after 870 and were resettled from Sicily around 1048; the run is kept unbroken (Tony's ruling). Malta at 1929 reads **Crown Colony of Malta · British occupation since 1800** with eleven earlier occupiers, each on a line of its own on screen.

Sources: B. Isaac, *The Limits of Empire: The Roman Army in the East* (rev. ed., Oxford, 1992); M. Gil, *A History of Palestine, 634–1099* (Cambridge, 1992); J. Prawer, *The Crusaders' Kingdom* (London, 1972); A. Cohen, *Palestine in the 18th Century* (Jerusalem, 1973); [History of Palestine](https://en.wikipedia.org/wiki/History_of_Palestine); A. Bonanno, *Malta: Phoenician, Punic and Roman* (Malta, 2005); B. Blouet, *The Story of Malta* (Malta, 2007); [History of Malta](https://en.wikipedia.org/wiki/History_of_Malta).

### Empires' conquests

Tony, 16 December 2026 ("every conquest, every era"): every land an empire conquered reads **<empire> occupation since <year>** from the conquest until the empire's rule there ended, in every era. The empire's homeland never reads occupation, as Moscow and European Russia do not in the Siberian lines.

- **Borders.** [Cliopatria v0.2.2](https://github.com/Seshat-Global-History-Databank/cliopatria/releases/tag/v0.2.2) (Seshat Global History Databank, [CC BY 4.0](http://creativecommons.org/licenses/by/4.0/); described in [Scientific Data, 2025](https://doi.org/10.1038/s41597-025-04516-9), Zenodo [doi:10.5281/zenodo.13363121](https://doi.org/10.5281/zenodo.13363121)) gives each polity's borders for ranges of years. [bake_empires.py](../../../tools/bakers/bake_empires.py) marks a 0.1° grid with the years each cell's centre lay inside a polity and writes [empires.json](empires.json) (108 polities: 50 conquering empires and 58 regional/pre-1500 states). Changed from the source: polities are grouped under one caption word (Roman Republic, Empire, Western and Eastern Roman Empire read **Roman**; the Mongol Empire, Yuan, Golden Horde, Chagatai Khanate, Ilkhanate and Northern Yuan read **Mongol**; Göktürk, Eastern and Western Göktürks read **Göktürk**; Han and Xin read **Han**; Northern and Southern Song read **Song Dynasty**; Empire of Kanem and Bornu Empire read **Kanem–Bornu Empire**; Kingdom of the Franks and Carolingian Empire read **Frankish Empire**; Mayan City-States and Later Mayan City-States read **Mayan City-States**; Toungoo Dynasty reads **Taungoo**), and Cliopatria's "Ptolemaic Kingdom" rows for 331–324 BCE, which draw Alexander's conquests, count as **Macedonian**.
- **Conquering empires (50, `occupies: true`).** Akkadian, Assyrian, Carthaginian, Achaemenid, Macedonian, Seleucid, Ptolemaic, Mauryan, Parthian, Roman, Sasanian, Rashidun, Umayyad, Abbasid, Fatimid, Seljuk, Mongol, Delhi Sultanate, Mamluk, Timurid, Ottoman, Safavid, Mughal, Qing, Aztec, Inca, Egyptian (New Kingdom), Hittite, Babylonian (Neo-Babylonian), Byzantine, Hunnic, Avar, Almoravid, Almohad, Mali, Songhai, Ayyubid, Ghaznavid, Ghurid, Khwarazmian, Kushan, Kara-Khitan, Göktürk, Chola, Han, Tang, Ming, Tibetan, Khmer and Taungoo.
- **Regional / pre-1500 states (58, `occupies: false`).** States excluded from "occupation" fill only otherwise blank survey lines via their `state` name (most recently begun, tie-broken by smallest grid area, filtered through `overreach.rs`): **Africa** (Kush, Aksum, Ethiopian Empire, Ghana, Kanem–Bornu, Kongo, Marinid, Adal, Numidia, Oyo), **Southeast Asia** (Funan, Chenla, Srivijaya, Pagan, Majapahit, Sukhothai, Ayutthaya, Lan Xang, Đại Việt, Champa), **South Asia** (Gupta, Satavahana, Shunga, Harsha, Pala, Rashtrakuta, Gurjara-Pratihara, Vijayanagara, Maratha), **East & Inner Asia** (Qin, Sui, Song, Liao, Jin, Xiongnu, Uyghur Khaganate, Goguryeo, Goryeo, Joseon), **Europe** (Frankish, Visigothic, Ostrogothic, Emirate/Caliphate of Córdoba, First/Second Bulgarian, Kievan Rus', Khazaria, Grand Duchy of Lithuania, Novgorod Republic), **Middle East & Central Asia** (Samanid, Buyid, Hephthalite) and **pre-Columbian Americas** (Chimu, Purépecha, Mayan City-States, Zapotec, Haudenosaunee).
- **Homelands.** The ruling people's own lands, drawn coarsely in [empires.rs](../../../crates/timefly_core/src/culture/empires.rs): Akkad, Assyria, Carthage's hinterland, Persis (Achaemenid, Sasanian), Macedonia, Magadha, Parthia, Italy (Rome until 476), Greece, Thrace and Anatolia (Rome from 395, Byzantine), Arabia (the Rashidun, Umayyad and Abbasid caliphates), Ifriqiya (Fatimid), Syria, Iraq below the Kurdish hills, Egypt (New Kingdom, Mamluk and all four caliphates), the Maghreb north of the Sahara (all four caliphates), Mongolia (Mongol, Göktürk), China proper (Yuan from 1271, Qing, Han, Tang, Ming), Transoxiana (Timurid), Anatolia (Ottoman), Central Anatolia (Hittite), Babylonia (Neo-Babylonian), the Iranian plateau (Safavid), Kabul (Mughal), Manchuria with the Amur and Ussuri lands (Qing), Western Sahara/Sous (Almoravid), Morocco/Atlas (Almohad), Manden (Mali), Gao (Songhai), Ghazni (Ghaznavid), Ghor (Ghurid), Khwarazm (Khwarazmian), Bactria (Kushan), mainland Tamil Nadu excluding Sri Lanka (Chola), Tibet core (Tibetan), Cambodia core (Khmer), Burma core (Taungoo), the Valley of Mexico (Aztec) and the Cusco valley (Inca). The Seleucids and Ptolemies (Macedonian dynasties), Seljuks, Delhi Sultanate, Huns, Avars, Ayyubids and Kara-Khitans came from outside every land they held, so all of it reads occupation. China proper is the eighteen provinces inside the Great Wall with Hainan; the Republic and the People's Republic both count the Yuan and the Qing as Chinese dynasties, so only the lands beyond it (Tibet, Xinjiang, Mongol lands, Manchuria under the Yuan, Taiwan) read their occupation (owner's ruling, 16 December 2026). The survey has no Yuan line, so China proper reads **Great Yuan** from 1271 where it would otherwise be blank; the Mongol conquest of the north before 1271 reads occupation. For multi-khanate **Mongol**, `state` is left unset so post-1271 Chagatai/Northern Yuan polygons do not masquerade as the unified Mongol Empire.
- **Dates.** The year comes from the borders, at Cliopatria's sampling (a few years to a few decades), and BCE years read **BCE**: **Gallia Lugdunensis · Roman occupation since 50 BCE**, **Province of Egypt · Roman occupation since 27 BCE (Achaemenid since 337 BCE)**, **Viceroyalty of Peru · Spanish occupation since 1534 (Inca since 1475)**. A town whose cell centre lies at sea takes a neighbouring cell's years.
- **Precedence.** Colonies, settler states and the dated occupation rows speak first; the empire line appears only where none of them names a holder. The line replaces the survey's name for the empire ("Roman Empire"), and for another baked empire where the survey's border and Cliopatria's disagree. Blank-gap `occupies: false` states appear only when no survey label, colony, occupation or `HOME_NAMES` entry applies (guarded by `packed::all_in()` in `has_regional_history`). English only, like the colonies.
- **Whose state.** A conquest is not occupation where the conqueror's state became the people's own (Tony, 17 December 2026): the Arab caliphates, whose language and faith the people of Syria, Iraq, Egypt and the Maghreb took as their own, read there by the survey's names (**Umayyad Caliphate**), and they end a run. Ottoman, Ayyubid and Mamluk rule there stays occupation, as do the caliphates in Iran, Central Asia and al-Andalus. Colonies ruled from Europe whose people fought to leave did not become their own, so Spanish and Portuguese America read occupation until independence.
- **Left out of occupation.** Medieval European unions (the Holy Roman Empire, the Angevin lands, Hungary), India's regional sultanates and Indian empires (Vijayanagara, the Marathas), and vassal states outside an empire's border (Muscovy under the Golden Horde).

### The stops of 1820, 1900 and 1974

Every recorded city's line at the three stops was read when they were added (December 2026). [gaps.rs](../../../crates/timefly_core/src/culture/gaps.rs) mends what the survey names wrongly or leaves blank there; each row holds for its own dates, so the neighbouring stops keep theirs.

- **Left out where they did not rule.** Spain over Haiti (independent from 1 January 1804); the United Provinces over Upper Peru (lost at Huaqui, 20 June 1811, to Bolivia's independence, 6 August 1825); Venezuela over Trinidad (British from 18 February 1797); the sultan over the principality of Bulgaria and over Bosnia (Treaty of Berlin, 13 July 1878); the Qing over Kiautschou (6 March 1898), Kouang-Tchéou-Wan (22 April 1898) and Macau (1 December 1887); Egypt over Sennar before it surrendered (12 June 1821); French Upper Volta before it was made (1 March 1919).
- **Named for who did.** Gran Colombia inland (17 December 1819) and Spanish occupation on its coast until Cartagena fell (10 October 1821); Spain in Tarapacá to San Martín's landing in Lima (28 July 1821); Palembang (to July 1821); the Free City of Kraków (18 October 1815 to 16 November 1846); the Sikh Empire in the Punjab from Multan (2 June 1818) to annexation (29 March 1849); Kokand in Tashkent (1809 to 29 June 1865); Rabih's Bornu (1893 to 22 April 1900); Nigeria's military government (16 January 1966 to 1 October 1979).
- **Filled in.** The Russian Empire in European Russia and Ukraine (22 October 1721, Old Style, and the third partition of Poland, to the republic of 14 September 1917) and in Belarus; the Ukrainian SSR (30 December 1922 to 24 August 1991); the Durrani Empire (1772 to 1823); Croatia, Bessarabia, Ottoman Libya, Zanzibar under Oman, the Saudi and Rashidi emirates, and Portugal's republic.
- **Named above their towns.** The South African Republic (Sand River, 17 January 1852, to Pretoria's fall, 5 June 1900, without the British years 1877–81), the Orange Free State (23 February 1854 to 28 May 1900), and Austria-Hungary over its crown lands (8 June 1867 to 3 November 1918).
- **Bookkeeping.** Records of how the survey was drawn ("MO NCA 2", border disputes, the Toledo Strip) are never captions, and names lose the years and versions some carry.

Sources: [Congress of Berlin](https://en.wikipedia.org/wiki/Treaty_of_Berlin_(1878)); [Gran Colombia](https://en.wikipedia.org/wiki/Gran_Colombia); [Battle of Huaqui](https://en.wikipedia.org/wiki/Battle_of_Huaqui); [Sikh Empire](https://en.wikipedia.org/wiki/Sikh_Empire); [Siege of Multan (1818)](https://en.wikipedia.org/wiki/Siege_of_Multan_(1818)); [Kiautschou Bay Leased Territory](https://en.wikipedia.org/wiki/Kiautschou_Bay_Leased_Territory); [Guangzhouwan](https://en.wikipedia.org/wiki/Guangzhouwan); [Free City of Cracow](https://en.wikipedia.org/wiki/Free_City_of_Cracow); [Khanate of Kokand](https://en.wikipedia.org/wiki/Khanate_of_Kokand); [Rabih az-Zubayr](https://en.wikipedia.org/wiki/Rabih_az-Zubayr); [South African Republic](https://en.wikipedia.org/wiki/South_African_Republic); [Orange Free State](https://en.wikipedia.org/wiki/Orange_Free_State); [Austro-Hungarian Compromise](https://en.wikipedia.org/wiki/Austro-Hungarian_Compromise_of_1867).
