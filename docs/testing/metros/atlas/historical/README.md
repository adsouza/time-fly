# Historical metro flight survey

The survey includes all 102 metros in the original list, plus Moscow and St. Petersburg. Shenzhen, the San Francisco Bay Area and Keihanshin each have separate component centres. London has an additional camera near Bank. This gives 109 surveyed centres across 104 surveyed cities. The [shipped catalogue snapshot](catalogue.jsonl.gz) contains all 5,777 surveyed-centre and playable-stop combinations at [game revision fcb63a4a](https://github.com/adsouza/time-fly/commit/fcb63a4a).

In 1929 most metros have a city in approximately the right area, but only a minority have distinctive landmark geometry. Earlier coverage varies by place. The game moves some centres convincingly across time, leaves several historically attested ports and capitals without local settlement fabric, and starts a few archaeological sites too early. The individual flights and dated records below show which interpretation fits each place.

The [correction report and matched flight replays](corrections/README.md) follow these findings through the game changes. The data and plates on this page preserve the original audit.

## What the flights reveal

- **The 1929 HUD can give the wrong local history.** The Victoria Harbour flight labels the scene “Republic of China” on the southern Kowloon approach. Hong Kong Island and southern Kowloon were then under British administration. Johannesburg likewise shows dense urban development while the HUD describes “Bantu farmers” since 300 CE. The mining boom began in 1886 and the municipality gained city status in 1928. [Full-size Victoria Harbour flight](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/historical/hong-kong-1929.jpg) · [Hong Kong Legislative Council](https://www.legco.gov.hk/research-publications/english/essentials-1617ise07-land-tenure-system-in-hong-kong.htm) · [Johannesburg Development Agency](https://www.jda.org.za/joburg-turns-125/)
- **Abuja has two towns conflated.** The imported point named Abuja is dated from 1828 and sits 0.2 km from the modern core. The old emirate capital was at today’s Suleja, about 37 km from the game point. A small settlement at the new capital’s location cannot stand for the old emirate town. Garki and other local communities warrant their own records. [African plates](sub-saharan-africa.md) · [Federal Capital Development Authority](https://fcda.gov.ng/the-history-of-abuja/) · [Niger State](https://nigerstate.gov.ng/suleja-emirate/) · [Imported OHM point](https://www.openhistoricalmap.org/node/2150919736)
- **Shenzhen has a likely duplicate or misplaced historical identity.** The game includes Nantou and Shenzhen Market at separate historical locations. A further point named 深圳 is active from 1410 near today’s Futian civic centre, 6.3 km west of the game’s Shenzhen Market. The city’s historical account places Shenzhenxu at Dongmen in Luohu. The Futian point’s intended identity needs checking before changing its date or suppressing it. [China plates](china-japan-and-korea.md) · [Shenzhen municipal history](https://drc.sz.gov.cn/ywb/szfj/whys/content/post_9319950.html) · [Imported OHM point](https://www.openhistoricalmap.org/node/2094799854)
- **Some old urban centres disappear altogether.** Sunda Kelapa in 1526 is a high-confidence case. The port is attested by a 1522 trade agreement, but the game has neither an eligible settlement nor an active port in the Jakarta search area at the playable stop. Other priorities include Tondo and Mylapore in 1526 and Lahore in 1026. At Lahore the HUD correctly names the Ghaznavids while the old-city view shows fields and a distant watercourse. [Southeast Asia plates](southeast-asia.md) · [South Asia plates](south-and-central-asia.md) · [Jakarta Cultural Office, history of North Jakarta](https://dinaskebudayaan.jakarta.go.id/content/uploads/buku_digital_2024/Buku_Tempat_Bersejarah_di_Jakarta_utara_1.pdf#page=11) · [Punjab government chronology of Lahore](https://lahore.punjab.gov.pk/node/68)
- **Three 1526 towns illustrate a sizing problem.** The game already estimates 4,618 inhabitants at Surabaya, 8,376 at Osaka and 14,954 at Munich. Its usual district threshold from 1000 CE onward is 20,000. None of those records generates city districts. At Munich the remaining point has no recorded area and the Marienplatz flight shows a small cluster amid open fields. At Surabaya and Osaka the nearest eligible town is a different one. These cases call for locally dated footprints or suitable population exceptions. [Munich](europe.md) · [Surabaya](southeast-asia.md) · [Osaka](china-japan-and-korea.md) · [Game population thresholds](../../../../../crates/timefly_core/src/settlement/params.rs)
- **Some apparent gaps come from where the camera is aimed.** Bacatá is about 24 km from central Bogotá, Rayy about 12 km from central Tehran, and Golkonda about 8 km from central Hyderabad. Their dated records survive at older locations. At Golkonda the placement is good, but the 1526 HUD identifies Vijayanagara at the Qutb Shahi capital. Conversely, Buttonville is 27 km from the Humber mouth, Gresik is 14 km from the Surabaya control, and Sakai is 13 km from central Osaka. Those three neighbours cannot establish occupation at the target. [Latin America](latin-america.md) · [Southwest Asia](north-africa-and-southwest-asia.md) · [North America](united-states-and-canada.md) · [Qutb Shahi chronology](https://whc.unesco.org/en/tentativelists/5573/)
- **City presence is easier to establish than city form.** In 1929 Paris, the Eiffel Tower and its lawn are visible beside the Seine, surrounded by a markedly regular grid. Surat and Jaipur appear as compact, nearly round concentrations seen from outside. Central Chicago and Manhattan show varied building heights where the skyline work supplies them. Beijing’s palace enclosure and Moscow’s dated Kremlin ensemble give those flights identifiable landmarks. Only 18 of the 109 survey regions have any dated standing landmark in the 1929 catalogue. In 38 interwar flights the renderer also reported hiding distant buildings at its capacity limit. Near-camera evidence and distant density therefore deserve separate judgments. [European plates](europe.md) · [South Asian plates](south-and-central-asia.md) · [Russian plates](moscow-and-st-petersburg.md)

- **Two archaeological records start too early.** At the earliest positive stop in this entire survey, 9970 BCE, the game already counts Yeşilova Höyük near İzmir as an occupied settlement. Its game entry uses the Eastern Mediterranean Neolithic period range. The excavators date the early local Neolithic sequence to about 6500 BCE, roughly 3,500 years later. At Bank, a broad Roman-period point similarly labels Londinium as occupied in 26 CE. London Museum dates its foundation to 47–50 CE. The separate population series is inactive there in 26 CE. The flight shows a small riverside cluster and correctly labels the wider landscape Iron Age Britain. [Early-date comparison flights](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/historical/additional-3.jpg) · [Ege University excavation](https://yesilova.ege.edu.tr/eng/info.html) · [London Museum chronology](https://www.londonmuseum.org.uk/collections/london-stories/timeline-roman-london-londinium/)

## How far back does the settlement evidence reach?

The two chronological charts show every playable date from the first positive regional entry to 1929 for each approach. With a fixed modern centre, an older town that moved can correctly appear in the more distant category. Column spacing represents playable stops rather than elapsed years. [Asia and North Africa](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/historical/chronology-1.png) · [Europe, sub-Saharan Africa, the Americas and Australia](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/historical/chronology-2.png)

Each column counts surveyed centres once. “Regional” means at least one eligible population centre, occupied documented site or active mapped settlement has its centre inside the fixture radius. That radius is 25 km for 106 surveyed centres and 30–50 km for three. “Near core” applies the same test within 2 km of the modern centre. A single site can occur in more than one surveyed centre. A regional park, port or monument can also appear in a landscape with no named settlement in these three layers. [All 53 dates and layer counts](coverage.csv)

| Game stop | Regional settlement | Near modern core | Region with a standing landmark |
| --- | ---: | ---: | ---: |
| 1930 BCE | 6 | 1 | 3 |
| 420 BCE | 16 | 8 | 3 |
| 26 CE | 34 | 18 | 3 |
| 250 | 36 | 19 | 5 |
| 750 | 30 | 16 | 8 |
| 1026 | 34 | 22 | 9 |
| 1526 | 58 | 41 | 11 |
| 1776 | 86 | 73 | 14 |
| 1929 | 108 | 101 | 18 |

In 1929 the named feature at which the fixed camera is aimed has a settlement anchor within 2 km at 73 surveyed centres, 2–5 km at 29, and beyond 5 km at six. Brasília has none within its search radius. The Eiffel Tower illustrates the limit of that measurement. Its nearest eligible settlement centre is Levallois, 3.9 km away, yet the tower and surrounding Parisian buildings are plainly visible.

A low count for an ancient date can be historically appropriate. The clearest gaps are occupied places with independent evidence at that date. Conversely, a point for the wrong town can give a positive result. Brasília is the sole 1929 catchment with none of the three settlement layers, consistent with the later capital foundation. The other four without an eligible population footprint are Futian, Luohu, Dongguan and Abuja. All four have dated points, including the disputed Abuja placement. The modern game primarily uses GHSL built-surface cells. The cell at the modern core is built for 100 approaches in 1991 and 106 in Present. Dongguan, Bengaluru and Tokyo have an empty or uncovered core cell at both modern stops. [Modern paired flights](../epochs/README.md)

## Flights by region

The 235 native captures comprise 109 interwar flights, 109 principal earlier flights, 15 additional historical flights and two modern London flights. Each saved PNG decoded at 720 × 450. For each one, the native log matched the selected year and camera within 25 m and recorded completed hydrology and a full terrain build. The earlier modern atlas used older game revisions. These comparisons assess geographic and historical representation across builds.

Each regional page pairs one 1929 flight on the existing approach with one earlier flight per component. The 1929 camera faces the same target as the modern atlas from 800 m above ground. The earlier camera looks north towards its target from 800 m south at 400 m above ground. Both use a 720 × 450 viewport and a −27° pitch. Changes in framing can make the same settlement look larger or smaller.

| Region | Approaches | Region | Approaches |
| --- | ---: | --- | ---: |
| [China, Japan and Korea](china-japan-and-korea.md) | 14 | [South and Central Asia](south-and-central-asia.md) | 17 |
| [Southeast Asia](southeast-asia.md) | 11 | [North Africa and Southwest Asia](north-africa-and-southwest-asia.md) | 11 |
| [Sub-Saharan Africa](sub-saharan-africa.md) | 8 | [Europe, including London](europe.md) | 12 |
| [Moscow and St. Petersburg](moscow-and-st-petersburg.md) | 2 | [United States and Canada](united-states-and-canada.md) | 16 |
| [Latin America](latin-america.md) | 16 | [Australia](australia.md) | 2 |

The principal earlier dates are 26 CE (10 surveyed centres), 750 (1), 1026 (14), 1526 (33) and 1776 (51). They sample an important urban phase, a predecessor or a landscape before the modern foundation. The game offers a small number of stops between 1026 and 1929, so some historically important phases, including fourteenth-century Temasek, fall between them. Choosing dates for local relevance gives better coverage of settlement shifts, but these groups cannot be read as a time series for a constant set of metros.

The 109 earlier targets include 70 centred on a game record, 16 chosen from independently located historical areas and 23 using the modern centre as a geographic control. All 70 game-centred shots have a record at the target by construction. Of the 16 independently located areas, 13 have no eligible settlement in the entire search radius and three have their nearest record 4–27 km away. These areas were chosen to investigate suspected gaps. Of the 23 geographic controls, 20 have no regional record and three have a record over 13 km away. The game can generate farms, vegetation or other buildings in any of these scenes. The absence of a named settlement does not establish an uninhabited landscape.

Of the 47 earlier targets aimed at a documented point, 31 have no recorded area. A point without an area can generate only a schematic one-hectare settlement of its own. Nearby recorded cities or landmarks can still make the scene look dense. This distinction matters particularly for Hochelaga, where the real village’s location is also disputed. [Documented-site scale and source notes](../../../../../data/culture/sites/README.md#pleiades-settlements)

Fifteen additional historical flights test place changes and pre-foundation controls. Memphis in 1930 BCE and Rome in 420 BCE have eligible population fabric. At the same 420 BCE stop, an ancient Ji record falls about 4 km from the Beijing control. The Shanghai site occupied in 1526 has no named settlement in its region in 420 BCE. The Alexandria camera predates Alexander’s city, while the coast farther east has older settlements. Teotihuacan and Mongchontoseong supply earlier locations for the Mexico City and Seoul regions. Londinium, Lundenwic and Lundenburh illustrate a centre moving west and then east. The two additional modern London flights complete the modern geographic coverage alongside the previously published atlas. [Ancient and late antique flights](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/historical/additional-1.jpg) · [Russian and London comparisons](https://raw.githubusercontent.com/adsouza/time-fly-data/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/metros/atlas/historical/additional-2.jpg) · [London Museum on Lundenwic](https://www.londonmuseum.org.uk/collections/london-stories/lundenwic-other-medieval-london/)

## Independent location checks

For 23 selected settlements the [location comparison](location-checks.csv) gives the distance from the selected in-game centre to a separately published locality coordinate. All 23 are within 1.6 km. Examples include Golkonda and its fort (0.09 km), Thăng Long and the imperial citadel (0.26 km), and Lundenwic and Covent Garden (0.10 km). These comparisons test the district. They cannot establish the shape of a city, the density of its buildings or the dating of a surviving monument. Some catalogues can share underlying geographic sources. [Earlier historical accounts by centre](../../history.md)

## Data and attribution

The compressed JSON lines retain each city series and its population basis, occupied documented points, active mapped outlines (represented by their name, centre and OHM ID), standing landmark stages, traced walls, catalogued ports and the modern GHSL probes. The archive stores astronomical years. Year −419 is 420 BCE. The CSV leaves the GHSL column blank outside its two supported epochs.

For the base rows, append the [London fixture](london-approach.json) to the [existing approaches](../../approaches.json) and pass the resulting JSON path to the native audit example. The archive adds the active mapped centres from the baked OHM file. A mapped row has a non-null mask and satisfies `start <= year < end`. The game clips the geometry to terrain and resolves overlaps when rendering. [Settlement import, source ledger and attribution](../../../../../data/culture/sites/README.md#openhistoricalmap-settlements)

```sh
jq --slurpfile london docs/testing/metros/atlas/historical/london-approach.json \
  '. + $london' docs/testing/metros/approaches.json > /tmp/all-metros.json
cargo run --locked -p timefly_core --example metro_audit -- /tmp/all-metros.json > /tmp/metro-points.jsonl
```
## Replay a named flight

The [flight manifest](flights.csv) gives the target, eye, heading, pitch, height and game year for every image. The nearest-settlement columns cover the three historical settlement layers within the original catchment. GHSL is recorded separately for the modern flights. The last two columns give the most recent settlement-ready building count in the streamed tiles and any logged capacity warning during that visit. The tile count of buildings is larger than the number visible in one view. The warning is logged on a capacity transition and records that the renderer hid more distant geometry.

With [offline game assets and survey packs](../../../../../README.md#run-from-source) installed and a directory for the images, this example replays all of Hyderabad’s survey flights. The game CLI takes years before 2026. The CSV uses astronomical calendar years.

```sh
mkdir -p /tmp/metro-shots
python3 - <<'PY' > /tmp/metro.batch
import csv
from pathlib import Path

manifest = Path("docs/testing/metros/atlas/historical/flights.csv")
with manifest.open() as rows:
    for visit in csv.DictReader(rows):
        if visit["centre"] == "Hyderabad":
            age = 2026 - int(visit["year"])
            eye = f"{visit['eye_lat']},{visit['eye_lon']},{age}"
            name = f"{visit['approach']}-{visit['year']}"
            print("/tmp/metro-shots", "720x450", eye, name, "shaded", visit["agl_m"],
                  f"--heading={visit['heading_deg']}", f"--pitch={visit['pitch_deg']}", "--require-water")
PY
cargo run --locked -p timefly --example region_tour -- --batch /tmp/metro.batch
```
