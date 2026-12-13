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
