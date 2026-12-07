# Airport data and limits

The baked table is offline and covers three snapshots. Each row is
`[year, site ID, movements per operating day, strips]`. US land fields in 1929 also have a fifth column with estimated Ford Trimotor and Ryan M-1 shares. A strip gives latitude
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

* **1929.** [early.json](early.json) has point locations and feature references
  from the 1926 survey of [OpenHistoricalMap](https://www.openhistoricalmap.org/). The coordinates
  identify the field, not runway ends. Widths, directions, elevation and two
  movements per day are approximations. [history.json](history.json) adds
  hand-positioned landing areas including Croydon, Le Bourget, Kai Tak,
  Tempelhof, Haren, Mascot, Candler, Essendon, Balbuena and Dinner Key.
  Anfa and Cap Juby use the OurAirports locations MA-0012 and EH-0024 as
  approximate fields on the [Latécoère mail line](https://sirismm.si.edu/EADpdfs/NASM.XXXX.0938.pdf#page=4).
  [Croydon](https://www.historiccroydonairport.org.uk/history/building-britains-first-airport-terminal/)
  had its new terminal by this stop. [Kai Tak](https://www.cad.gov.hk/english/kaitak.html)
  had early activity before scheduled services. Non-US rates and continued
  operation at sites carried over from 1926 are estimates.
* **1991.** [UK CAA Table 6](https://www.caa.co.uk/Documents/Download/3087/6f7a65cc-848e-48bd-b5d6-b4daa56a3f9d/5917#page=21)
  gives annual air transport movements on PDF pages 21–22. [uk1991.json](uk1991.json)
  records 55 fixed-wing sites. Five lack usable runway geometry in this bake.
  The [Hong Kong Annual Digest, table 12.1](https://www.censtatd.gov.hk/en/data/stat_report/product/B1010003/att/B10100031992AN92E0100.pdf#page=171)
  reports 54,863 arrivals and 54,855 departures at Kai Tak.
  [US Statistical Abstract, table 1060](https://www2.census.gov/library/publications/1993/compendia/statab/113ed/1993-06.pdf#page=44)
  gives departures in thousands by scheduled carriers at the ten leading US
  airports by passengers. Double these for estimated movements. Divide all
  annual totals by 365. A null daily rate in history.json requires an annual total.
  The original UK 1980 table is retained for reference.

  [Changi](https://www.changiairport.com/en/corporate/our-media-hub/publications/changi-journeys/2021/building-changi-from-ground-up-commemorating-changis-40th-anniversary.html)
  took over from Paya Lebar in 1981. Keep [Munich-Riem](https://www.munich-airport.com/history-of-munich-airport-453566)
  until the 1992 move and [Stapleton](https://www.flydenver.com/app/uploads/2024/06/greathall_AfterActionReport-2.pdf#page=18)
  until 1995. KDEN's 1989 inception predates operations. Use approximate
  strips centred on OurAirports DE-0901 and US-12484 for these closed fields.
  Heathrow has [Terminal 4](https://www.heathrow.com/company/about-heathrow/our-history/terminals-and-airfield)
  in 1991. Terminal 5 and its satellites only appear at Present.

  An integer in history.json selects that many longest modern strips as
  proxies. Remaining sites match an opening or activation by 1991 to a
  currently scheduled airport by code and position within 4 km.
  [openings.json](openings.json) records year and source ID. This misses
  closed and relocated sites and cannot confirm continuous service or the
  historical runway layout. Use one strip and 90 or 10 daily movements by
  size for these estimates. Other hand-entered rates are illustrative.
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

## US airports in 1929

[us1929.json](us1929.json) selects individual fields. For sites still in use,
the bake reads positions from [us-mail1926.json](us-mail1926.json) and
early.json. The earlier service patterns and aircraft shares stay archived.
Coordinates are latitude, longitude and elevation in metres. Candler uses
its strip in history.json. Dinner Key is separate from Miami’s land field.

The [1930 Aircraft Year Book](https://www.aviation-history.com/acyb/1930/ACYB1930.pdf#page=223)
reports 85,000 landings at Oakland, 45,340 at Chicago Municipal and 28,000 at
Newark during 1929 (printed pages 206, 211 and 216). Double these counts
to include departures, then divide by 365. They include local flying and
instruction. For other fields, the weekly estimates draw on the
[December 31 timetables](https://www.aviation-history.com/acyb/1930/ACYB1930.pdf#page=525)
(pages 509–514), [Stout passenger service](https://www.thehenryford.org/collections/explore/artifact/351635)
and [Transcontinental Air Transport](https://www.aahs-online.org/resources/e-library/TAT/TAT_Plane_Talk_1929_v1_n2.pdf#page=2).
Count a takeoff or landing at a terminus and both at an intermediate stop.
For example, two daily round trips through Toledo give 56 weekly movements.
These are representative schedules with partial coverage and occasional
proxies for frequency and field position. They exclude train segments,
cancellations and seasonal adjustments. The game simulates each field locally.

CAM 1 lists Newark and CAM 17 still lists Hadley. Chicago Municipal replaces
Maywood. The transcontinental service reaches Oakland while the Pacific
coast service still calls at Crissy. The two flying sections of TAT use the
[Ford Trimotor](https://airandspace.si.edu/air-and-space-quarterly/issue-17/ford_trimotor_centennial).
Use a mix of Ryan M-1s and generic biplanes on the Pacific coast. Model shares
are illustrative. Early landing areas use approximate grass strips, including
where some runway paving already existed. The aircraft models, terminal
footprints and operating rates remain simplified.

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
