# Airport data and limits

The baked table is offline and covers three snapshots. Each row is
`[year, site ID, movements per operating day, strips]`. A strip gives latitude
and longitude at both ends, width and elevation in metres, then a surface code
(0 paved, 1 unpaved, 2 water). One takeoff or one landing counts as one
movement. The game shows a representative 18-hour operating day. It does not
replay real flights. The site totals and country/territory counts in
[coverage.json](coverage.json) describe game coverage, not the size of the real
network. IDs are physical-site keys, including some modern identifiers for
historical sites. They are not period signage.

## Rebuild

Run `python3 tools/bake/airports.py RAW` from the project root. Use the
[OurAirports](https://ourairports.com/data/) public-domain airports.csv and
runways.csv in RAW. The report records their SHA-256 digests. The bake accepts
open medium and large airports and scheduled small airports with credible
paired runway coordinates. Sites missing endpoints or elevation can drop out.
Some non-scheduled facilities are included. The result is compiled into core
for both web and desktop. No live service is required.

The small evidence tables are checked in. To refresh them, run
`python3 tools/bake/airport_evidence.py RAW` before the command above using
the same airports.csv and these inputs.

* P571.json and P1619.json come from [Wikidata](https://query.wikidata.org/)
  (CC0). For each property P use the following SPARQL, substituting P571
  (inception) or P1619 (opening) for PROP.
  `SELECT ?item ?iata ?start ?loc ?end WHERE { ?item wdt:P238 ?iata; wdt:PROP ?start; wdt:P625 ?loc . OPTIONAL { ?item wdt:P3999 ?end } }`
* us0.json and us2000.json are the [FAA activation records via BTS](https://services.arcgis.com/xOi1kZaI0eWDREZv/ArcGIS/rest/services/NTAD_Aviation_Facilities/FeatureServer/0/query)
  with non-empty ICAO_ID and ACTIVATION_DATE, ordered by OBJECTID, offsets
  0 and 2000. Request ARPT_ID, ICAO_ID, ACTIVATION_DATE, LAT_DECIMAL
  and LONG_DECIMAL as JSON without geometry. Check for additional pages on refresh.
* stat.json is [Eurostat avia_tf_apal, 2025](https://ec.europa.eu/eurostat/api/dissemination/statistics/1.0/data/avia_tf_apal?lang=en&time=2025).
  Sum neither licence categories nor months. Use annual all-airline commercial
  movements (CACM) directly. The bake divides by 365.

## What is known

* **1926.** [early.json](early.json) has point locations and feature references
  from [OpenHistoricalMap](https://www.openhistoricalmap.org/). The coordinates
  identify the field, not runway ends. Widths, directions, elevation and two
  movements per day are approximations. [history.json](history.json) adds
  hand-positioned landing areas including Croydon, Le Bourget, Kai Tak,
  Tempelhof, Haren, Mascot, Candler, Essendon, Balbuena and Dinner Key.
  Anfa and Cap Juby use the OurAirports locations MA-0012 and EH-0024 as
  approximate fields on the [Latécoère mail line](https://sirismm.si.edu/EADpdfs/NASM.XXXX.0938.pdf#page=4).
  [Croydon](https://www.historiccroydonairport.org.uk/history/building-britains-first-airport-terminal/)
  predates its 1928 terminal. [Kai Tak](https://www.cad.gov.hk/english/kaitak.html)
  had early activity before scheduled services. US mail rates use the schedules below. No 1926 count is measured.
* **1980.** [UK CAA Table 4.2](https://www.caa.co.uk/Documents/Download/3087/b5915a2f-2783-45e8-8068-8d11bf408c5f/5853#page=15)
  supplies air transport movements in thousands on pages 15–16 of the PDF.
  [uk1980.json](uk1980.json) converts these to movements. Hong Kong’s
  [Monthly Digest Table 7.1](https://www.censtatd.gov.hk/en/data/stat_report/product/B1010002/att/B10100021985MM01E0100.pdf#page=42)
  gives 54,569 movements at Kai Tak. Divide annual counts by 366.
  The closed Coventry, Tegel and Kai Tak strips use OurAirports geometry.
  An integer in history.json selects that many longest modern strips as
  approximations. Remaining sites match an opening or activation by 1980
  to a currently scheduled airport by code and position within 4 km.
  [openings.json](openings.json) records year and source ID. This method
  misses closed and moved fields and cannot confirm uninterrupted operation,
  commercial service, runway layout or fleet at the stop. It estimates one
  strip and 90 or 10 daily movements by size. Other hand-entered rates are
  illustrative. Do not treat the coverage count as confirmed commercial service.
* **Present.** In addition to Eurostat, use [Heathrow’s 2025 count](https://www.heathrow.com/company/local-community/noise/data/operational-data)
  and [2025 top ten movement totals](https://github.com/fchstats/world-busiest-airports-dataset/blob/main/data/aircraft_movements_2025.csv).
  The latter include more than scheduled traffic. Remaining rates are
  estimates by size and service class. Prioritize replacing those rates
  with observed movements, not passenger counts.

Model selection uses era, runway length, surface and activity. It is an
approximation, not an airport-by-airport fleet reconstruction. Buildings,
aprons and taxiways are procedural. Historical runway proxies can include
later extensions. See the [airport plan](../../docs/superpowers/plans/2026-12-06-airports.md)
for the remaining research and visual checks.

## US mail in 1926

[us-mail1926.json](us-mail1926.json) records approximate field centres as
latitude, longitude and metres above sea level. Cleveland, Oklahoma City,
Fort Worth and Candler reuse the other tables. Dinner Key remains separate
from Miami's land-based mail service. The 53 mail fields bring the US total
to 54. Emergency landing strips and most non-mail flying are outside this sample.

Each service gives weekly flights outbound, weekly flights back and an ordered
list of stops. Each leg contributes one takeoff and one landing. The bake sums
all services at each field and divides by seven. The asymmetric transcontinental
stops follow the [1926 Boston postal tables](https://upload.wikimedia.org/wikipedia/commons/6/6a/Assessed_values_of_real_estate_in_Boston_%28IA_assessedvaluesof1926bost%29.pdf#page=103).
The overnight service and contract routes 1–10 and 12 draw on the
[1927 Aircraft Year Book](https://www.aahs-online.org/resources/e-library/AYB/1927_Aircraft_Year_Book.pdf),
printed pages 23–46 and 317–320. We use the listed Elko connection for CAM 5.
The later Salt Lake City connection, brief Philadelphia service and changes
of operator or airfield within a city generally aren't represented.

This combines representative weeks of operation, including routes that
opened partway through the year. Assume daily return service where no
exceptions are given and six days for Boston and the Pacific coast. Ignore
holidays, weather, cancelled flights and rail substitutions. Split the western
terminal's two movements across the May 26 move from [Crissy to Diablo](https://www.nps.gov/goga/learn/historyculture/upload/Last-Word-in-Airfields-Crissy-Field-vr2.pdf#page=56).
[Pacific Air Transport](https://www.ruaea.org/newsletter/A7T262FDE85A8C7/June_2006_NewsletterS.pdf#page=4)
also used Crissy, Pearson across the river from Portland, and a separate
Los Angeles field from Western Air Express.

The optional fifth baked column gives the shares of Stout 2-AT and Ryan M-1
movements. Use the [Stout](https://en.wikipedia.org/wiki/Stout_2-AT_Pullman)
for Ford service and approximate the [Ryan](https://www.museumofflight.org/Exhibits-and-Events/Aircraft/ryan-m-1)
and Stout shares on mixed routes from the yearbook equipment lists.
The remaining share uses a generic mail biplane, including for DH-4 and
Carrier Pigeon services. Aircraft dimensions and silhouettes are approximate.
Routes only inform the bake. The game still generates each turnaround locally.

Additional evidence for the approximate positions includes
[Maywood](https://www.govinfo.gov/content/pkg/GOVPUB-I29-PURL-gpo189178/pdf/GOVPUB-I29-PURL-gpo189178.pdf#page=272),
[Des Moines](https://dsmmagazine.com/2025/06/25/100-years-ago-des-moines-received-its-first-airmail/),
[Offutt and North Platte](https://history.nebraska.gov/wp-content/uploads/2024/02/2018Trail-above-the-Plains-Flying-the-Airmail-through-Nebraska-from-1920-to-1930.pdf#page=15),
[Rock Springs](https://www.sweetwaternow.com/remembering-rock-springs-first-airport/),
[Reno](https://airfieldsfreeman.com/NV/Airfields_NV_NW.htm),
[Diablo](https://www.airfields-freeman.com/CA/Airfields_CA_Oakland_N.htm),
[Peoria](https://peoriastation.blogspot.com/2017/10/peoria-newspaper-bungles-transportation.html),
[Springfield](https://airfields-freeman.com/IL/Airfields_IL_SW.htm),
[Richards](https://www.airfieldsfreeman.com/MO/Airfields_MO_NW.htm),
[Pasco](https://www.airfields-freeman.com/WA/Airfields_WA_C.htm),
[La Crosse](https://archives.lacrosselibrary.org/blog/early-la-crosse-aviation/),
[Jacksonville](https://www.sunshineskies.com/imeson1.html),
[Miami](https://hangar5foundation.org/1920-1930/5/) and
[Pueblo](https://pwam.org/pueblo-army-air-base-history/).
The point estimates vary in precision. Some use the general vicinity of the
field, especially Bakersfield, Fresno, Wichita and St Joseph. The grass strip
direction, dimensions and elevation are proxies.
