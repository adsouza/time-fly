# Airport data and limits

The baked table is offline and covers three snapshots (1929, 1991 and the
present), plus 1950 rows for the few fields whose 1950 layout differs from the
next stop's; [Years between the stops](#years-between-the-stops) says how other
years are drawn from them. Each row is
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
* **1950.** Only fields whose layout at the 1950 stop would otherwise be wrong
  have rows. [Heathrow](https://en.wikipedia.org/wiki/History_of_Heathrow_Airport)
  had its star of six runways round a central area that opened only in 1955.
  The strips use the lengths in [Hansard, 11 May 1951](https://api.parliament.uk/historic-hansard/written-answers/1951/may/11/aerodrome-runways-length)
  and the 1961 ones for matching (10L 9,300 ft, 10R 9,600 ft, 05R 7,700 ft,
  15R 7,600 ft, 05L 6,300 ft, 15L 5,800 ft, unused by 1961 so inactive here),
  headings 100°, 052° and 156° magnetic (about 90°, 42.5° and 146.5° true).
  The 10 pair lies on today's 09L and 09R centre lines, ending at today's
  eastern thresholds; each pair sits 695 m either side of the central area
  (51.4713, −0.4540), centred on it, as a regular star would: an
  approximation of the plan, not a survey. Widths are 61 m. The airport's
  taxiways and terminals in the central area are drawn only from the 1991
  layout on. [Northolt](https://en.wikipedia.org/wiki/RAF_Northolt) carried
  London's European airlines from 1946 until Heathrow's central area opened
  in 1954 (50,000 movements in 1952, 137 a day). [Willow Run](https://en.wikipedia.org/wiki/Willow_Run_Airport)
  was Detroit's airport from 1946 until 1958–66 (209 weekday departures in
  April 1957; 250 movements a day in 1950 is an estimate), and Detroit
  Metropolitan and O'Hare are shown only from their airline years, 1958 and
  1955 (`opened` in years.json). [Midway](https://en.wikipedia.org/wiki/Midway_International_Airport),
  the world's busiest airport, had 3.2 million passengers in 1949; 440 a day
  assumes about 20 passengers a movement. Midway (4), Willow Run (2), Le
  Bourget (2), Los Angeles (2) and Atlanta (1) use that many longest modern
  strips as proxies; Le Bourget's 90, Los Angeles' 150, Atlanta's 120 and
  Heathrow's 100 a day are estimates.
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
  Haneda's row in fields.json holds today's 16R/34L, opened in 1988, not the
  parallel runway of 1997, whose land was still sea.
* **Present.** In addition to Eurostat, use [Heathrow’s 2025 count](https://www.heathrow.com/company/local-community/noise/data/operational-data)
  and [2025 top ten movement totals](https://github.com/fchstats/world-busiest-airports-dataset/blob/main/data/aircraft_movements_2025.csv).
  The latter include more than scheduled traffic. Remaining rates are
  estimates by size and service class. Prioritize replacing those rates
  with observed movements, not passenger counts.

## Aircraft types

The game draws 54 real types, or one named representative of a family (the
A320 for the A319/A320/A321 ceo, the MD-82 for the DC-9/MD-80 line, the
An-24 for China's licence-built Y-7). Each type carries its published length,
span and fuselage diameter, wing and engine layout, final approach speed,
the shortest runway it uses in regular service, the surfaces it can use and
its years in airline service. A type is never drawn outside those years or
on a strip that is too short or the wrong surface.

[fleets.json](fleets.json) holds the fleet tables, for 1929, 1950, 1965,
1975, 1991 and the present. A year between two table years mixes the two
years' tables, each weighted by how near it is, and leaves out the types not
in service that year; the DC-3 stands in for the Soviet Li-2 and Chinese
licence builds. A field uses its own table
where one exists (Heathrow 1991 and Present, Kai Tak, Chek Lap Kok, Croydon,
Le Bourget, Dinner Key and the Aéropostale fields), else its region's table
for its size class, else the default for that class. Regions follow the ICAO
prefix of the site ID (for example U for the former Soviet Union, and in 1991
also Poland, Czechoslovakia, Hungary, Romania, Bulgaria, Cuba and Vietnam);
historical and local IDs fall back to coarse latitude and longitude boxes.
Size classes come from the longest active strip, its surface and the daily
count. US land fields in 1929 keep their Ford Trimotor and Ryan M-1 shares,
with the rest drawn as Boeing 40Bs. Weights are shares of movements among
modelled types. Each table lists the types the game does not draw, with
their share, under `unsupported`; their share is left out of the draw.
Except where `basis` names a source, the weights are estimated regional
mixes built from the fleets in service at each stop, not counts at the
airport. Concorde at Heathrow in 1991 runs at about six movements a day.

When a drawn type suits none of a field's active strips, its movements are
dropped and counted, never swapped for another type. On day 0 that is about
1% of the world's movements, mostly jets drawn at regional fields with
short runways.

## Schedule

Each field schedules all of its active strips together, one 18-hour service
day at a time, keyed by world seed, site, stop, day and sequence. A day picks
one flow direction for the whole field. Every turnaround gets a type, then the
least used active strip that suits it. Arrivals hold their runway from 1 km
before the threshold until they have turned off; departures hold it from the
taxi onto the runway until 1 km past the far end. Strips whose paths cross
(within 600 m of their ends) hold only the intersection, and never two
aircraft at once. Parallels closer than 760 m never hold two arrivals or two
departures at once. Wider parallels are independent. Each strip's stand sits
beside it, clear of every other strip. Movements that cannot fit in the day
are dropped and counted as a capacity shortfall; on day 0 no field has one.
Taxiing between strips and terminals is not modelled.

Buildings, aprons and taxiways are procedural. Historical runway proxies can include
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

## Years between the stops

Regions only open at the slider's stops today, but the airports are keyed to
the year so a new stop needs little airport work. At 1929, 1991 and the present
the game draws exactly the rows of that stop, as before. At 1950 a site draws
its 1950 rows where it has them, else the rows of the stops either side. A few
fields have rows for 1929 or 1950 and the present but none for 1991 (St Paul,
Le Bourget): they stay closed from 1960 to 2008, or until 2008 after a 1950 row,
so a new stop in those years would have to give them rows.

* **Sites.** Rows with the same ID are one site. A 1929 field within about
  5 km of a later row is the same site; the later airport is its successor
  (Chicago Municipal becomes Midway, Denver Municipal becomes Stapleton, the
  three Barcelona fields become El Prat).
* **Which row.** A site with rows at two stops shows the earlier row until the
  midpoint (1940 between 1929 and 1950, 1971 between 1950 and 1991, 1960
  between 1929 and 1991, 2009 between 1991 and the present) and
  the later one from then on, so a layout comes from the nearest stop.
* **Opening.** A site first seen in 1991 opens in the year
  [openings.json](openings.json) gives (from 1930, since the 1929 table does
  not list it), else at the midpoint. A site first seen at the present opens in
  the year `opened_after_1991` in [years.json](years.json) gives, else in 2009.
  Those 219 years come from Wikidata openings (P1619) or inceptions (P571)
  after 1991, matched by IATA code and position within 4 km; sites in the 1991
  table ignore later dates, which are mostly new terminals. Rebuild them with
  `python3 tools/bake/airport_years.py RAW`, with airports.csv and the query's
  rows as wikidata_after1991.csv in RAW (see the script). The `opened` table
  in years.json adds a few hand-checked years for sites the 1991 history list
  added. 1929 fields are shown from 1919, the first year of airline services.
  A site first seen in 1950 opens in its `opened` or openings.json year (from
  1930), else in 1940.
* **Closing.** Kai Tak (1998), Stapleton (1995), Riem (1992), Tegel (2020),
  Coventry (2008) and Croydon (1959) close in their years (`closed` in
  years.json). A 1929 field with no successor and no closing year is shown
  until 1959; one with a later closing year (Tempelhof) only until 1990,
  because the 1991 table does not list it. A 1950 row with no 1991 row ends in
  its closing year (Northolt 1954, Willow Run 1966), else in 1970.
* **Traffic.** Between two stops of a site, movements move geometrically from
  one stop's rate to the other's as world airline departures grow (World Bank
  IS.AIR.DPRT for 1970 to 2019; earlier years and the trend to the present are
  estimates). Beyond its stops a site's rate follows world departures, with the
  2020 to 2024 slump applied. A 1929 field keeps its 1929 rate.
* **Looks.** Fields before 1950 keep the small 1929 buildings and stands.
  Heathrow's Terminal 4 appears from 1986 and Terminal 5 from 2008.

## Airships

[airships.json](airships.json) lists the airships the game flies, and
`timefly_core::aviation::airships` reads it. An airship shows in every calendar year in which
it flew (`from` to `until`), over its home ground, always aloft: it flies the closed round
through its `round` points at `speed_ms`, `above_m` over the highest ground below that round.
There are no landings, masts or sheds, and no lettering on the hulls. A region exists only at a
slider stop, so the table holds only ships that flew in 1900, 1929, 1950, 1974, 1991 or 2026.

Sources for who flew where and when:

* **1900.** Santos-Dumont flew his No. 4 almost daily at Saint-Cloud that August and September
  ([My Airships](https://www.gutenberg.org/files/42344/42344-h/42344-h.htm)). The book gives
  39 m, but its 420 m³ and the later lengthening to 33 m fit 29 m, which the game uses.
  [LZ 1](https://en.wikipedia.org/wiki/Zeppelin_LZ_1) flew over Lake Constance in July and October.
* **1929.** [Graf Zeppelin](https://en.wikipedia.org/wiki/LZ_127_Graf_Zeppelin) from
  Friedrichshafen, [USS Los Angeles](https://en.wikipedia.org/wiki/USS_Los_Angeles_(ZR-3)) over
  New York, the Army's [TC ships](https://en.wikipedia.org/wiki/TC-class_blimp) at Scott Field,
  and Goodyear's Pilgrim, Puritan and Volunteer at Akron, Miami and Los Angeles.
* **1950.** The Navy's [K](https://en.wikipedia.org/wiki/K-class_blimp) and
  [M](https://en.wikipedia.org/wiki/M-class_blimp) ships from Lakehurst, Weeksville and Key West
  ([squadrons](https://www.naval-airships.org/post-war-cold-war)), and Goodyear's
  [Enterprise at Watson Island](https://www.pbase.com/image/118502333), Miami.
* **1974 and 1991.** Goodyear's Mayflower, Columbia,
  [America](https://clui.org/projects/lighter-air-exploring-landscape-helium/blimp-hangars-usa/former-goodyear-blimp-base-spring),
  Europa, Enterprise and Spirit of Akron, and the
  [WDL ships](https://de.wikipedia.org/wiki/WDL_Luftschiffgesellschaft) over the Ruhr.
* **2026.** Goodyear's three Wingfoots, the
  [Zeppelin NTs](https://zeppelinflug.de/en/zeppelin-flights/overview) at Friedrichshafen and
  [over the Ruhr](https://www.aerotelegraph.com/ein-neues-luftschiff-fuer-das-ruhrgebiet),
  [Pathfinder 1](https://en.wikipedia.org/wiki/Pathfinder_1_(airship)) over San Francisco Bay
  and the [AS700](https://en.youth.cn/RightNow/202601/t20260112_16458278.htm) at Jingmen.

Goodyear's names, years and bases come from its
[list of names and service years](https://eyeoncleveland.com/wp-content/uploads/2025/08/blimp-names-and-service-years.pdf)
and [airships.net](https://www.airships.net/goodyear-blimp/), which also gives most sizes.

Estimates: every round, height and speed; the trims' colours; the sizes of the TC, WDL 1 and
the diameters of the L and WDL 1B; the AS700's fins. One ship stands for each Navy squadron.

Not shown: the Airship Industries Skyships and other advertising blimps of 1991, and Douglas
Leigh's of the late 1940s, whose places at those stops are not confirmed; and every airship that
flew only between stops (the Hindenburg, the ships of the First World War).

## Balloons

[balloons.json](balloons.json) lists the places where balloons fly, and
`timefly_core::aviation::balloons` reads it. A place shows its balloons in every calendar year in
which they flew (`from` to `until`; 9999 is still flying). Gas balloons (`Coal`, `Race`) appear at
the 1857, 1900 and 1929 stops. Hot-air sport ballooning began with the modern propane burner of
the 1960s, so those (`Sport`, `Ride`) appear at the 1974, 1991 and present stops only.

Each balloon drifts round a box: out on the low wind (`drift_deg`), up, back on the high wind and
down again, as pilots do over Albuquerque. All stay aloft; there are no launches or landings.
`count` is how many are up at once, and it is at most 80 where hundreds flew.

### Gas balloons

`from` and `until` are the years the sources give, not the whole time a place was in use.

* **1857.** Ascents at [Cremorne Gardens](https://www.gutenberg.org/files/43526/43526-h/43526-h.htm),
  London, from 1845 to 1874; John Steiner from
  [Erie](https://sova.si.edu/record/NASM.XXXX.0617) on 18 June 1857; Samuel King from
  [New Haven](https://newenglandaviationhistory.com/tag/new-england-balloon-history/) in August 1857
  and from [Providence](https://en.wikipedia.org/wiki/Samuel_Archer_King) in 1856-57;
  [Eugène Godard](https://en.wikipedia.org/wiki/Eug%C3%A8ne_Godard) at Cincinnati and St. Louis on
  his American tour of 1855-58.
* **1900.** The races at the
  [Vincennes annexe](https://stadium.museedusport.fr/stadium/fr/content/les-epreuves-daerostation-des-jeux-olympiques-de-1900)
  of the Paris Exposition (156 flights by 48 balloons on 15 days); the Aéro-Club de France's park at
  [Saint-Cloud](https://www.hydroretro.net/etudegh/Georges_Besancon_Perpetuel_sinon_Immortel.pdf)
  (48 ascents in 1899, 160 in 1901); the
  [Berlin society's flights](https://en.wikipedia.org/wiki/Berlin_scientific_balloon_flights) from
  1888; [Strasbourg](https://www.luftfahrt-bibliothek.de/deutsche-luftfahrer-zeitschrift-1900.htm)
  in autumn 1899, taken to have gone on in 1900; Viktor Silberer's
  [establishment in Vienna](https://austria-forum.org/af/AustriaWiki/Viktor_Silberer) from 1885 and the
  [club ground in the Prater](https://www.geschichtewiki.wien.gv.at/%C3%96sterreichischer_Aero-Club)
  from 1901; the [Crystal Palace](http://www.e7-nowandthen.org/2024/03/aeronauts-in-forest-gate.html).
* **1929.** Nine balloons in the
  [Gordon Bennett race](https://www-2025.fai.org/node/24354) from Manion Park, St. Louis, and twelve in
  the [national race](https://time.com/archive/6662829/aeronautics-floaters/) from Pitt Stadium,
  Pittsburgh; the Army's school at
  [Scott Field](https://www.scott.af.mil/News/Features/Display/Article/1179063/scott-history-1917-1930/)
  and the Navy's at [Lakehurst](https://www.usni.org/magazines/proceedings/1929/april/airship-personnel);
  seven in the club race at [Bitterfeld](https://ballon-bitterfeld.de/bivfl/doku.php/chronik/1929), and
  the German final from Nünchritz; an international race from
  [Berlin-Tempelhof](https://de.wikipedia.org/wiki/Wilhelm_Prehm);
  [Düsseldorf](https://www.ballon-duesseldorf.de/geschichte/) from its Volksgarten ground, and a
  contest at Gelsenkirchen.

Estimates: how many are up at once where no number is given above (at Vincennes, 14), the exact
grounds in every town but Pittsburgh, winds, heights, envelope sizes (1,200 m³ up to 1900 and the
races' 80,000 cubic feet in 1929) and colours. Races are shown all year.

Not shown: captive balloons (Lowe's at Hoboken in 1857, the armies'), ascents before 1845 or between
stops, and many towns' single ascents. In Copenhagen both of Victor Granberg's tries of 1857 failed.

### Hot-air balloons

Sources for who flew where and when:

* **Albuquerque.** 13 balloons in 1972 and 138 at the State Fairgrounds in 1973
  ([Albuquerque Historical Society](https://albuqhistsoc.org/SecondSite/pkfiles/pk206%20ballooning.htm)),
  the [third fiesta in February 1974](https://www.abqjournal.com/lifestyle/a-step-back-in-time-albuquerque-international-balloon-fiestas-from-the-past-51-years/295001),
  over 500 a year now, and [the box](https://en.wikipedia.org/wiki/Albuquerque_International_Balloon_Fiesta).
* **Indianola, Iowa.** The US championships from 1970, and the
  [National Balloon Classic](https://en.wikipedia.org/wiki/National_Balloon_Classic) since.
* **Bristol.** [Cameron Balloons](https://en.wikipedia.org/wiki/Cameron_Balloons) from 1971 and the
  [fiesta](https://www.bristolballoonfiesta.co.uk/about/history) from 1979.
* **Château-d'Oex** from [1979](https://www.festivaldeballons.ch/en/aboutus), **Saga** from
  [1980](https://www.sibf.jp/en/history/) (110 balloons in 1991, 124 in 2025),
  **Saint-Jean-sur-Richelieu** from [1984](https://www.montgolfieres.com/en/history-of-the-festival)
  and **León**, with [200](https://mexiconewsdaily.com/lifestyle/surprisingly-long-history-hot-air-ballooning-mexico/).
* **Sightseeing flights.** The Masai Mara from
  [1976](https://m.csmonitor.com/1985/0308/qhota.html), Napa from
  [1978](https://donapa.com/napa-valley-balloons/), Alice Springs from
  [1986](https://northernterritory.com/alice-springs-and-surrounds/tour/outback-ballooning), Luxor from
  [1988](https://en.wikipedia.org/wiki/Hot_air_ballooning_in_Luxor)
  ([53 on one morning in 2024](https://english.ahram.org.eg/News/517556.aspx)), the Serengeti from
  [1989](https://balloonsafaris.com/our-story), Sossusvlei from
  [1991](https://www.info-namibia.com/activities-and-places-of-interest/sossusvlei/hot-air-ballooning-sossusvlei),
  Cappadocia from [1991](https://en.tellerrandstories.de/kappadokien-ballon/)
  ([over 150 at once now](https://www.dailysabah.com/turkiye/turkiyes-cappadocia-leads-global-hot-air-balloon-tourism-last-year/news)),
  Melbourne and the Yarra Valley from
  [1992](https://www.globalballooning.com.au/the-milestones-that-shaped-global-ballooning-australia/),
  Bagan from [1999](https://www.ttrweekly.com/site/2019/12/balloons-over-bagan-celebrate-20/),
  [Vang Vieng](https://www.alexinwanderland.com/hot-air-ballooning-vang-vieng) by 2012,
  [Pamukkale](https://www.tourismjournal.com.tr/haberleri/hot-air-balloon) and
  [Teotihuacán](https://mexiconewsdaily.com/lifestyle/surprisingly-long-history-hot-air-ballooning-mexico/).

Estimates: the counts where no number is given above, the exact ground, winds (but Albuquerque's),
heights and sizes, the colours, and the first years at Teotihuacán, León and Pamukkale. The burner's
roar is the fumarole's recording, pitched up.

Not shown: fairs that lasted a few years, most of the world's smaller operators, and balloons in
special shapes.

## Military aircraft

[warplanes.json](warplanes.json) lists the military flights, and
`timefly_core::aviation::warplanes` reads it. Each row is one unit's aircraft near its home base.
They show in every calendar year from `from` to `until`, always aloft: `count` of them in
formation, going clockwise round an oval of two straight legs (`legs_km`: their length and how far
apart they lie) about the point `over`, the first leg on compass course `course`, at `speed_ms`,
`above_m` over the highest ground below. `paint` is the skin's, the trim's and the nose's. They
carry no weapons, and there are no landings, markings or lettering. A region exists only at a slider
stop, so the table holds only flights of 1950, 1974, 1991 or 2026.

`from` and `until` bound what the sources below show, not a unit's whole history with the type.

* **1950.** Skyraiders of [VA-195](https://www.seaforces.org/usnair/VA/Attack-Squadron-195.htm)
  at Alameda, on San Francisco Bay. The
  [H-19](https://en.wikipedia.org/wiki/Sikorsky_H-19_Chickasaw) was new, so it flies from
  Sikorsky's plant, which was [then in Bridgeport](https://sikorskyarchives.com/?p=3473).
* **1974, display teams.** The [Blue Angels](https://www.skyhawk.org/article-unit/blues) at
  Pensacola flew the Skyhawk from 1974 to 1986, and the
  [Thunderbirds](https://en.wikipedia.org/wiki/USAF_Thunderbirds) at Nellis the Talon from 1974,
  then the F-16 from 1983.
* **1974, US Navy.** The Navy's
  [allowance list of July 1974](https://www.history.navy.mil/content/dam/nhhc/research/histories/naval-aviation/Naval%20Aeronautical%20Organization/1968-1977/jul1974.pdf)
  has VF-124's Tomcats and VF-121's Phantoms at Miramar, VS-82's Trackers at Alameda and
  VAW-121's Tracers at Norfolk. [VF-124](https://en.wikipedia.org/wiki/VF-124) stayed until 1994.
  [VA-128's Intruders](https://en.wikipedia.org/wiki/List_of_Grumman_A-6_Intruder_operators) were
  at Whidbey Island at both stops, and [VQ-2's Skywarriors](https://en.wikipedia.org/wiki/VQ-2) at
  Rota until September 1991.
* **1974, helicopters.** Four [HH-52As](https://www.helis.com/database/sqd/Coast-Guard-Brooklyn)
  served at Coast Guard Air Station Brooklyn, on Floyd Bennett Field, from 1971 to 1974. Hueys
  trained the Army's pilots at Fort Rucker
  ([1974](https://dvidshub.net/news/472785/first-woman-graduates-army-flight-school-4-jun-1974),
  [the Army's last in 2011](https://www.army.mil/article/56807/post-honors-uh-1-huey-as-aircraft-retires),
  and the Air Force's [TH-1H](https://www.helis.com/database/sqd/23-FTS) since).
  [HMA-169](https://en.wikipedia.org/wiki/HMLA-169) had Cobras at Camp Pendleton from 1971.
* **1974 and 1991, elsewhere.** French Crusaders of
  [Flottille 12F](https://en.wikipedia.org/wiki/Flottille_12F)
  [at Landivisiau](https://seaforces.org/marint/French-Navy/AVIATION/F-8E-FN-Crusader.htm),
  Finnish [MiG-21s at Rissala](https://migflug.com/air-bases/kuopio-rissala/) and German Phantoms
  of [JG 71](https://en.wikipedia.org/wiki/Taktisches_Luftwaffengeschwader_71_%22Richthofen%22) at
  Wittmund.
* **1991.** Dutch F-16s at [Volkel](https://en.wikipedia.org/wiki/Volkel_Air_Base), Colombia's
  [Kfirs at Palanquero](https://aerocorner.com/blog/colombian-air-force/), and the
  [Frecce Tricolori](https://en.wikipedia.org/wiki/Frecce_Tricolori) at Rivolto, whose MB-339s
  [fly until 2028](https://aviationnews.eu/?p=125525).
* **2026.** Talons at [Randolph](https://www.airandspaceforces.com/weapons/t-38), the last
  [Greek Phantoms](https://aerocorner.com/blog/f-4-phantom-still-flying-2026/) at Andravida, the
  Brazilian Navy's
  [Skyhawks](https://en.wikipedia.org/wiki/1st_Interceptor_and_Strike_Fighter_Squadron_(Brazil))
  at São Pedro da Aldeia, and Japan's
  [last Cobra squadron](https://trafficnews.jp/post/642418) at Obihiro.

Estimates: every oval, height and speed, how many fly together (except the display teams'), and the
paints, which are a guess at each unit's scheme. One flight stands for a whole unit. One airframe
stands for each type's later marks: a Huey is always the UH-1A, a Cobra the twin-engined AH-1J.

Not shown: aircraft of the Intrepid's deck that no source puts at a base in one of these years
(the Tiger, the Demon, the Skyray, the Scimitar, the A-12 and others), and Concorde, which the
airports' schedule already flies.
