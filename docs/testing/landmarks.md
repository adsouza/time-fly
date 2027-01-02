# Landmark checks

Checks for the M6 landmarks ([plan](../superpowers/plans/2026-12-08-landmarks.md),
[catalog](../superpowers/plans/2026-12-03-volcanoes-and-landmarks.md#23-m6-landmark-catalog)).
Each landmark task adds its row when it lands.

## Placement and orientation

The December 2026 audit covers 343 modeled entries and six geographic routes or outlines across ranks 1–143. Each row identifies the mapped structure, the correction or reason to retain its placement, and any limits of the evidence. Changes in metres and degrees are relative to commit `123a03c3`. They measure the scene origin and the bearing of its +X axis. A component inside a scene can move even when both columns are zero. [Per-site audit](landmarks/placement-audit.tsv) See [the later bridge flight checks](../../data/landmarks/README.md#original-spans-and-city-bridges) for updated road and railway bearings.

The comparison used dated OpenHistoricalMap features, Overture Maps buildings from the 2026-11-18.0 release, and the identified OpenStreetMap ways, relations or survey plans listed for each site. For an ensemble, compare the modeled part with the matching mapped part in world coordinates. Examples include the Chrysler spire, the Kremlin towers and the Burj Al Arab helipad. A point locates a site. A rectangle also establishes its axes. A mapped doorway, stair, facade, or asymmetric arrangement can resolve which way it faces. Historical reconstructions with approximate origins or uncertain bearings are identified in the table.

At Bagan, all 901 monuments in the 22 active cells matched individual Overture footprints. Their centers reproduce the source to within 0.07 m after conversion to the game’s geographic projection. For each outline, the survey combines four times each wall bearing in a circular mean weighted by wall length. A normalized magnitude of at least 0.85 identifies walls that share perpendicular axes. That yielded bearings for 791 monuments. The other 110 retain their existing orientation. The source file also contains 13 monuments outside the active cells. [Bagan footprint IDs and measured bearings](landmarks/bagan-footprints.tsv)

At Meroë, the four sides of each of the 36 northern pyramids supply its individual bearing. The southern and western groups remain schematic.

## Flight checks

For every landmark, at every stop in its life and in both directions:

- **Stage:** the stage drawn is the one the table gives for that stop's year.
- **Ground:** the mesh base meets the drawn ground (no floating or sinking); nothing grows,
  stands or runs on the footprint (plants, boulders, crops, houses, rail, rock).
- **Water:** reservoirs, canals, moats and reclaimed land match the stage.
- **Collision:** the fly bounces off from every heading and never ends inside; open-air
  spaces (ruling L2) can be flown through.
- **Range:** the far tier shows from region heights and crossfades without a double draw.
- **Caption:** name and the stage shown (ruling L3), one at a time.
- **Renders:** approach, close pass and aerial view on the Mac at each stop where the stage
  changes.

| Rank | Landmark | Stops checked | Renders | Notes |
|---:|---|---|---|---|
| 45 | Pyramids of Meroë | 26 CE through Present | East approach over the north cemetery | Look for the steep pyramid rows, east-facing offering chapels, the low remains of N6 after 1834 and selected restored crowns. The outlying south and west groups are schematic. |
| 70 | Palm Jumeirah | 1991, Present | Trunk to crescent | Check open water in 1991, separate sand fronds, breakwater openings and the occupied crescent at Present. |
| 71 | Palmanova | 1776, 1929, Present | Piazza and outer lunettes | Follow the radial streets through the gates. The outermost Napoleonic works follow the Venetian bastions and ravelins. |
| 72 | Afsluitdijk and IJsselmeer | 1929, 1991 | Along the A7 | Fly across open water before closure and along the continuous grassed dike after 1932. |
| 73 | Flevoland polders | 1929, 1991 | Pumping stations | The Noordoostpolder, eastern and southern Flevoland fall dry at different dates. Buma, Wortman and De Blocq van Kuffeler stand beside their drainage channels. |
| 84 | Delta Works | 1929, 1991, Present | Roompot, Hollandse IJssel and Maeslant | In 1991 check the six closure dams, Volkerak locks, Bath discharge, Haringvliet outlets and Eastern Scheldt bays. The Maeslant and Hartel gates follow in 1997. Fly through the navigable openings. |
| 74 | Karnak | Middle Kingdom, 26 CE, Present | Main axis and hypostyle hall | Fly between the pylons and columns. The New Kingdom hall is roofed in antiquity and open in the late ruin. |
| 75 | Borobudur | 1026, 1776, 1929, Present | East stair and upper galleries | Count the three circular terraces around the main dome. Vegetation covers the abandoned monument, cleared after 1814. |
| 76 | Banaue rice terraces | 1526, 1776, Present | Batad amphitheatre | Follow a bund against the slope, then skim a pond field. The rice rows use the crop layer and follow the planted tops, with another row starting on the next step. |
| 77 | Brasília | 1929, 1991, Present | Monumental Axis towards Congress | Check the two towers, contrasting cupolas, cathedral ribs, ministries and surrounding blocks. The streets should follow the ground. |
| 78 | Fort Bourtange | 1776, 1929, 1991, Present | Inner star and ravelins | The 1929 farming village keeps its houses after decommissioning. Inner defences return in the reconstruction and the outer works complete the 1742 plan. |
| 46 | Potala Palace | 1526, 1776, Present | South front and stepped approach | The eastern White Palace precedes the central Red Palace. The west wing follows the higher ridge. |
| 47 | Göbekli Tepe | Neolithic cultural stops, 1991, Present | Main excavation | Fly between the paired T-pillars, over the earth covering them at later stops, and under the modern shelter. |
| 48 | Parthenon | 26 CE, 1026, 1526, 1776, 1929, 1991, Present | West porch and side colonnade | The roof and naos survive the church and first mosque stages. The small mosque stands in the open ruins in 1776. |
| 49 | Monks Mound | 1026, 1526, Present | South ramp and summit | Compare the lower early platform with the surviving terraces. The summit hall falls between shipped stops. |
| 50 | Round City of Baghdad | 850, 940, 1026, 1526 | Central palace and four avenues | The green dome falls in 941. Medieval disappearance releases the footprint. |
| 51 | Hadrian’s Wall | 26, 250, 520, 1526, Present | Castle Nick and central curtain | Approach Castle Nick along the western ridge. The curtain turns with the crag and meets the two corners of the north gate. The Roman gatehouse and small buildings give way to the excavated enclosure. The route outside the mapped Castle Nick stretch interpolates between numbered milecastles. |
| 52 | Burj Khalifa | 1991, Present | Base, Y-shaped setbacks and spire | Check the three wings and the 828 m summit above the surrounding Dubai buildings. |
| 53 | Great Mosque of Mecca and the Kaaba | 640, 850, 1776, 1991, Present | Courtyard, Kaaba and prayer galleries | The early Kaaba clears its own small plot. The porticoes surround an open courtyard in later stages. |

### Fortified halls and rock churches (54–58)

| Site and flight centre | Stages to compare | Visual and collision landmarks |
| --- | --- | --- |
| Lalibela, 12.03163, 39.04114 | 1026, 1526, present | Descend into Giyorgis’s excavated court. The recessed corners between the reddish cross arms are open. Compare the shelter over Medhane Alem northeast of Giyorgis in 1929 and today. |
| Moscow, 55.75248, 37.62302 | 1526, 1776 | Look west over St Basil’s coloured onion domes to the towered red circuit and white cathedrals. In 1526 the brick circuit stands while the Red Square cathedral site is empty. |
| Temple of Heaven, 39.88225, 116.40662 | 1526, 1776, 1889, 1929 | The rectangular hall gives way to three blue circular roofs. The fire leaves its white terraces. Fly south to the Imperial Vault and unroofed altar. |
| Alhambra, 37.17735, -3.5896 | 1526, 1776 | Pass over the reflecting pool towards the Comares tower. Descend into the circular courtyard of the later palace, south of the Nasrid courts. |
| Himeji, 34.83933, 134.69402 | 1526, 1776 | Compare the earlier fort with the five white tiers on a sloping stone footing, surrounded by lower keeps. |

### Stepped monuments and the Atacama Giant (59–63)

| Site and centre | Stages to compare | Flight check |
| --- | --- | --- |
| Tikal, 17.2221, -89.6236 | 526, 826, 1526, present | Cross the Great Plaza between Temples I and II, then fly west to the taller Temple IV. Each has a steep stair and roof comb. |
| Cholula, 19.05812, -98.30172 | 526, 1026, 1776, present | Compare adobe terraces and the grassed hill. The summit acquires a small chapel, then a twin-towered church. |
| Djoser, 29.87128, 31.21649 | 4000 BCE, 2000 BCE, present | Count six steps. The surrounding wall and Heb-Sed court lie below the stepped pyramid. |
| Great Zimbabwe, -20.27298, 30.93435 | 1026, 1426, present | Look into the open centre and towards the solid conical tower on the southeast. The ruined stage lacks the earlier dwellings. |
| Atacama Giant, -19.94916, -69.63372 | 526, 1526 | Approach Cerro Unita from above. The ground carries the head rays, eyes, arms and forked legs, with no raised structure or collision. |

### Palaces, sanctuaries and the Gardon crossing (64–69)

| Site and flight centre | Stages to compare | Flight check |
| --- | --- | --- |
| Red Fort, 28.65588, 77.23874 | 1526, 1776, 1929 | Head east through the Lahori Gate towards the audience halls. Compare the garden blocks west of the riverfront pavilions with the later barracks. |
| Shwedagon, 16.79832, 96.14956 | 1526, 1768, 1776 | Circle the bell, stepped base, encircling smaller stupas and hti. The earthquake stage has a truncated crown. |
| Petra, 30.32210, 35.45150 | 474 BCE, 526 | Approach the Treasury from the east and look through the central column pair. The split upper pediment frames the tholos and urn. |
| Serpent Mound, 39.02582, -83.43066 | 1026, 1526, present | Look down the bluff at the coiled tail, sinuous body and hollow oval. Compare the bank at low altitude against the surrounding ground. |
| Ur, 30.96280, 46.10310 | 2000 BCE, 526, present | Identify the three converging stairs and their landing. The original sanctuary disappears in the ruin and stays absent after the lower stage is restored. |
| Pont du Gard, 43.94725, 4.53530 | 526, 1526, 1776 | Fly through the large central water opening and the smaller upper arcade. The later road bridge follows one flank at the height of the first deck. |

### Modern engineering and landscapes

| Rank | Landmark | Stops checked | Renders | Notes |
|---:|---|---|---|---|
| 79 | Arecibo Observatory | 1929, 1991, Present | South approach into the dish | Cross the concave surface in 1991, then repeat after the 2020 platform collapse. The fallen cabin rests in the damaged panels. |
| 80 | National Mall | 1776, 1929, Present | East from the Lincoln Memorial, then the Capitol's west front | The Capitol wings and dome, obelisk, columned Lincoln Memorial, reflecting pool and lawn have separate construction dates. |
| 81 | Kansai International Airport | 1929, 1991, Present | Southwest across Osaka Bay | Water gives way to the first reclaimed island, then the terminal and the second island. Check the channel and runways. |
| 82 | Mir mine | 1929, 1991, Present | North across the rim | Descend to the terraced floor inside the earlier and final excavations. The final cut reaches 525 m below the rim. |
| 83 | Arc de Triomphe | 1776, 1929, Present | Northwest along the Champs-Élysées | Fly through both crossing vaults. The four piers, attic and twelve radiating avenues frame the modern approach. |
| 85 | Bingham Canyon | 1776, 1929, 1991, Present | Northwest over the pit | Compare the narrow early cut with the modern copper benches and deep sump. |
| 86 | Palace of Westminster | 1026, 1526, 1776, 1929, Present | West across the Thames | Westminster Hall predates the Gothic river front. Check Victoria Tower, the central spire and the four clock faces on Elizabeth Tower. |
| 87 | Garzweiler | 1929, 1991, Present | East over the working face | Compare the eastern 1991 workings with the modern working platforms spreading around the western pit. Lützerath’s farm courtyards disappear after clearance. Look for the wheel and boom on the pit floor. |
| 95 | The World | 1991, Present | North over the breakwaters | The sand islands follow their mapped outlines. Fly through a channel where continental groups meet. |
| 88 | Glen Canyon | 1929, 1991, Present | Northeast up the Colorado | In 1929 follow the open canyon through the future crest. From 1963 the concrete arch divides the river from Lake Powell. |
| 89 | Forth Bridge | 1776, 1929, Present | East across the railway | Look for three red double cantilevers seated on granite cylinders and follow a ship passage beneath the track. |
| 90 | Millau Viaduct | 1991, Present | Southeast across the Tarn | Seven steel pylons carry paired fans of stays above the gently rising and curving roadway. The concrete piers extend to the valley floor. |
| 91 | Statue of Unity | 1991, Present | West from the dam toward Sadhu Bet | Check Patel's sandals, shawl and standing silhouette above the high pedestal. |
| 92 | FAST | 1991, Present | Northeast over the reflector rim | The 500 m concave dish has six suspension towers and a small focus cabin. |
| 93 | Akosombo | 1929, 1991, Present | Northwest up the Volta | Lake Volta meets the rockfill crest. Find the generating hall and the spillway to its east. |
| 94 | Itaipu | 1929, 1991, Present | Northwest across the Paraná | The stepped generating hall sits below the concrete main section. Follow the angled right wing toward the separate spillway. |

### Rank 96–101 flight checks

| Site | Flight check |
|---|---|
| Blue Mosque | Approach from the northwest over the fountain and courtyard. Count the six minarets and identify the central dome above four half domes. |
| Qin mausoleum | Approach obliquely across the square earth mound. Compare its terraces and colour before and after weathering. |
| Golden Temple | Follow the west causeway across the tank to the central island. Compare the stone and gilded upper stages. |
| Great Mosque of Djenné | Face the three qibla towers from the market square east of the mosque. Compare the medieval, ruined and 1907 forms. |
| Sacsayhuamán | Approach the terraces across the open Chukipampa esplanade and follow the zigzags along the north face. Compare the round summit tower with its low concentric foundations after quarrying. |
| Prambanan | Look west across the east-facing Shiva temple. Compare the ruined court, the individual rebuilt tall temples and the outer shrine foundations. |

### Rank 102–108 flight checks

| Site | Flight check |
|---|---|
| Pantheon | Approach the portico from the north, pass between its granite columns and inspect the opening in the crown of the dome from above. |
| Notre-Dame de Paris | Look east from the west front, then across the crossing. Check the shorter medieval spire, its nineteenth-century replacement, the open roof in 2019 and reconstruction in 2024. The western towers stand throughout the fire. |
| Dome of the Rock | Circle the octagonal wall and its four entrance porches. Compare the mosaic, blue-tiled and modern golden-dome stages. |
| Carnac | Follow the long axis of the Ménec rows toward the northeast, then visit the separate Kermario and Kerlescan groups. Fly low between the larger menhirs at the west ends. |
| Newgrange | Fly northwest toward the southeast-facing passage. Compare the buried entrance and the modern white quartz wall, then lower the camera to the lintel and roofbox. In Present, follow the gravel approach into the circuit outside the kerbstones. The surrounding meadow stays open across the approach foreground. Check the pasture colour and grass texture against the adjoining surveyed fields. At low altitude, planted crop meshes follow the same field axis as the painted rows and stop within the surveyed boundary. At 1929 the visitor grounds are absent. |
| Uffington White Horse | Look south across White Horse Hill from the northern slope, then aerially along the figure. Check the breaks between legs and body and the unpainted island inside the outline. |
| Aqueduct of Segovia | Fly through the two levels of arches at Plaza del Azoguejo. Follow the channel east through its bends as the single arcades diminish toward the sand trap. |

For the Sultanahmet street comparison use the Present aerial at 41.0062846, 28.9753899, heading 133°, pitch −45°, 135 m AGL. The mosque and marble court face southeast. The Hippodrome to the west stays open, with two obelisks and the Serpent Column. Compare the adjacent houses against the curving roads and the Arasta Bazaar row. At the 1776 stop the mosque precinct, Hippodrome and Ottoman complex stand before the modern footprint survey.

### P3 dams, skylines and temple courts

| Rank | Landmark | Stops and flight |
|---:|---|---|
| 109 | Tarbela | Follow the Indus upstream in 1929, then in 1991 across the stepped rock-fill face and the reservoir. The first impoundment began in 1974. |
| 110 | Grand Ethiopian Renaissance Dam | Fly east up the Blue Nile in 1991 and Present. At Present the concrete dam and powerhouses stand below the impounded arm, which opens into the wider reservoir. |
| 111 | Chrysler Building | Approach northwest from the East River. The 1929 stop shows the newly raised spire with construction staging at the shoulders. In 1991 and Present the steel crown has triangular windows and eagles. |
| 112 | Kamakura | Face north across Kōtoku-in. The bronze casting began in 1252 in a timber hall. From 1498 the seated Amida appears outdoors. The figure and vanished hall are schematic. |
| 113 | Petronas Towers | Compare 1991 and Present. Fly between the eight-pointed towers below the 170 m double-deck skybridge, then climb above their paired pinnacles. |
| 114 | Great Buddha of Nara | Approach from the south. Compare the wide hall in 1026 and 1526 with its narrower Edo-period replacement from 1709. The 1180 and 1567 fires leave a damaged figure in the open. |
| 115 | CN Tower | Fly northwest from Lake Ontario in 1929 and 1991. Follow a concrete fin up past the main pod and the separate SkyPod to the antenna. |
| 116 | Grand Coulee | Approach from the downstream northwest. In 1929 follow the Columbia past the future site. In 1991 the third powerhouse and angled forebay extend the straight main dam. |
| 117 | Ponte Vecchio | The earlier timber crossing stands in 1026. In 1526 fly through each of the three low masonry arches and between the shops above. In 1776 the Vasari Corridor follows the east shops. |
| 118 | Kariba | Fly southwest down the arch from the tailwater. The Zambezi runs through the site in 1929. Lake Kariba stands behind the arched concrete crest in 1991. |
| 119 | Neuschwanstein | Compare the earlier castle remnants in 1776 and the finished castle in 1929 and Present. Circle from the Pöllat Gorge past the limestone Palas, bower, square tower and red gatehouse. The earlier ruins are schematic. |
| 120 | Marina Bay Sands | Approach from the bay. In 1929 the site is offshore. In 1991 it is reclaimed ground. At Present three hotel slabs support a roof garden extending beyond the northern tower. |
| 121 | London Eye | Face the South Bank across the Thames. The bank is clear in 1991. At Present the wheel turns once in five minutes (six times its real speed, so that it is seen to turn) and its 32 cabins stay level. The cantilever frame stays fixed. |
| 122 | Tokyo Tower and Tokyo Skytree | Compare 1929, 1991 and Present at each location. In 1991 only the orange-and-white Tokyo Tower stands. At Present Skytree also rises in Sumida with two distinct observation decks. |
| 123 | Taipei 101 | Look north across Xinyi in 1991 and Present. At Present count the eight flared sections and follow them up to the slender spire. |

At the modern dam approaches, compare the headwater with the downstream toe at Tarbela, the Renaissance Dam, Grand Coulee and Kariba. Follow the surveyed shore past each end of the crest and look back along the tailrace. In Florence the old bridge joins its riverfront quays. In Kamakura the seated Buddha stands inside its open court. Approach Neuschwanstein from the Pöllat to see the castle ridge rising above the valley. In Singapore look across the open water of Marina Bay toward the three hotel slabs and their roof garden.

For the P3 dam valleys, approach from below the wall and cross the crest. The reservoir should meet the upstream side. The lower channel should remain visible without a high sheet of water under the downstream powerhouse. At Neuschwanstein, look northwest across the Pöllat toward the castle. Check that the castle and the lower ridge remain dry and that the water stays on the gorge floor.

#### Tasks 42, 43 and 43b • Flight checks

| Rank | Site | Stops and flight |
|---|---|---|
| 124 | Oriental Pearl Tower, Shanghai | Compare the low 1991 footings with the pink lower and upper spheres and the 468 m mast at Present. Circle from the Huangpu. |
| 125 | Château de Chambord | Cross the low keep under construction in 1526, then approach the completed central lantern, corner roofs and enclosed courtyard from the northwest at 1776. Fly southwest over the planted terrace and bridge in 1776. Compare the dry moat in 1929, the refilled moat and lawns in 1991, and the restored parterres at Present. |
| 126 | Gateway Arch, St Louis | Compare the empty riverbank in 1929 with the completed arch at 1991. Fly between the legs, then cross the crown to see the tapered triangular steel skin. The Mississippi passes east of the lawn, about 530 m wide at the arch. |
| 127 | Spring Temple Buddha, Henan | At 1991 the hillside is empty. At Present approach from the south to distinguish the raised right palm, extended left hand, lotus throne and tall pedestal. |
| 128 | Space Needle, Seattle | Compare the empty fairground site at 1929 with the observation saucer in 1991. Bank below the deck to see its three curved supports. |
| 129 | Burj Al Arab, Dubai | Follow the route offshore from Jumeirah Beach at 1991 and Present. The curved bridge, hotel island, sail, helipad and sea terrace appear at Present. |
| 130 | Silbury Hill, Wiltshire | Compare the valley before 2400 BCE with the completed turf mound at later stops. Fly up each side and over the summit. The surveyed slope runs from the 149 m ODN ditch to 187.5 m at the crown. |
| 131 | Channel Tunnel terminals | Compare 1929, the 1991 construction yards and the operating platforms at Present on **both** sides. At Folkestone follow the Newington loop to the Castle Hill portals east of the yard. At Coquelles compare the open northeast loop, loading platforms, maintenance sheds and two Beussingue portals southwest of the yard. |
| 132 | Castel dell’Ovo, Naples | Circle the walls from the Bay of Naples, with the causeway reaching the shore north of Megaride. In 1026 the islet predates the Norman castle. By 1526 its medieval defences have been rebuilt with lower towers and post-1503 artillery terraces. At 1929 and Present, cross the enclosed harbour east of the castle and follow the low houses of Borgo Marinari out to the quay. |
| 133 | Prague Castle and St. Vitus | Fly the ridge from St George’s to the Old Royal Palace and St. Vitus. Compare the unfinished western end at 1526 and 1776 with the cathedral’s twin west spires and longer nave in 1929. |
| 134 | Brandenburg Gate, Berlin | Compare the low customs gate in 1776 with the Doric gate and Quadriga at 1929. Fly through the central opening and side passages at 1991. Pariser Platz stays dry; the Spree bends more than 330 m north of the gate. The adjacent Wall stood from 1961 until the crossing reopened in 1989 and the barriers came down in 1990. |

### Guggenheim museums

| Rank | Site and flight centre | Stops and flight |
|---|---|---|
| 144 | Manhattan, 40.78301, -73.95889 | Look east across Fifth Avenue from Central Park. Compare the block in 1929, the spiral and low annex in 1991 and the taller limestone annex at Present. Fly over the glazed dome and follow the ribbon windows down to the entrance canopy. Then go in and follow the ramp from its foot: parodies of famous paintings hang on the wall in date order, each lit and with its title on a plate. |
| 145 | Saadiyat Island, 24.54018, 54.39896 | Approach from the west at Present. Check that the point joins Saadiyat to the south with water on the other three sides. Skim the seawall, enter the broad western cone and climb above the galleries to see the golden cone among nine silver ones. Return to 1991 to check that the museum and its reclaimed point disappear. |

### Musée d'Orsay

| Rank | Site and flight centre | Stops and flight |
|---|---|---|
| 655 | Paris, 48.860071, 2.326584 | From the river at 1929, 1974, 1991 and Present, look for two pavilions with great clocks and seven arches between them, behind a row of trees. Fly in at any of the seven doors, through the vestibule and out over the hall. At 1929 and 1974 trains stand below, under a glass vault. From 1991 there are stone galleries, sculptures and two towers at the east end. Leave under the gilded clock at the west end, through the hotel to the square. |

### Mines

From the globe, find the black spades: Hallstatt's from 850 to 420 BCE and again from 1776, Wieliczka's from 1655, Khewra's, Turda's and the Old Timers Mine's from 1929, and Zipaquirá's and St Elijah's at the Present. Descend on one. The spade stands over the mine, with no star or purple eye beside it. From about 2.5 km it comes down before the entrance and an arrow bounces over it, pointing down. Both fade from 105 m and are gone at 80 m, just before the doors open. From inside, no spade hangs over the way out.

The mines with no way in have a spade and no arrow: Falun's pit from 1288, Bingham Canyon, Zollverein, Kimberley, Mir, Garzweiler, and the slag heaps of Loos-en-Gohelle. It hangs over the middle of the works from every height, and is gone when the fly reaches the rim. In Kimberley, Essen and Mirny it stands beside the city's own marker.

### Armories

The castle-like armories of the older US cities stand on their real blocks, without a name or a star. Each has a front with a great arched gate, most with battlements, and a big drill hall behind. The towers follow photos of the real building.

| Place | Coordinates | What you should see |
|---|---|---|
| Seventh Regiment, New York | 40.76724, -73.96551 | From 1900 a red brick castle on Park Avenue with three square towers, hardly higher than its walls |
| 23rd Regiment, Brooklyn | 40.67843, -73.95378 | From 1900 one tall round tower at the left end of the front, and a gable over the gate |
| Kingsbridge, the Bronx | 40.86832, -73.8982 | From 1929 a very long front, two round towers with pointed roofs by the gate, and a huge vaulted hall |
| Squadron A, New York | 40.78614, -73.95467 | At 1900 to 1950 a castle with a vaulted hall. From 1974 only the front stands |
| Cranston Street, Providence | 41.81261, -71.4305 | From 1929 a yellow brick castle with a block at each end of its hall. One square tower stands over the gate in the middle of each block, with a small round turret on each corner |
| Main Street, Rochester | 43.161873, -77.588099 | From 1929 one tall square tower over the gate, and low square blocks beside it |
| Poughkeepsie | 41.701964, -73.929181 | From 1900 no battlements: round towers with pointed green copper roofs |

### Medieval monasteries

The Cistercian abbeys of [Boranbay & Guerriero's table](../../data/landmarks/monasteries/README.md) stand in the countryside from their founding, without a name or a star. The Franciscans' friaries stand in the towns.

| House and flight centre | Stops and flight |
|---|---|
| Rievaulx, 54.25750, -1.11670 | At 1200 to 1526 a grey abbey under slate, its church facing east. Fly down into the cloister and out through the gatehouse to the west. From 1600 a ruin, with the nave's piers standing in the grass. |
| Chorin, 52.89280, 13.88360 | At 1250 to 1526 a brick abbey. Gone from 1600. |
| Casamari, 41.69500, 13.42500 | Pale stone under clay tiles at every stop from 1200 to the Present. |
| Lichfield, 52.68406, -1.82715 | At 1350 to 1526 a grey friary near the edge of the town, its church along a street and a small cloister behind. Houses stand there from 1600. |
| Florence, 43.77, 11.255 | At 1250 to 1857 white friaries with red roofs among the city's blocks. |

### Prehistoric rock art

From the globe, find the blue squares at 21,000 years ago (Fariseu, Lascaux and Cosquer), 11,995 (with Qurta and Jebel Misma), 6720 BCE (with Cueva de las Manos, Sefar, Boqueirão da Pedra Furada and Gobustan) and the Present (all twenty-eight). Descend on one: the square grows, starts to fade about 3 km out and is gone as the figures appear at 900 m.

| Rank | Site and flight centre | Stops and flight |
|---|---|---|
| 1152 | Dabous, 18.03028, 7.58056 | Skim up the slope between the boulders at 5440 BCE. The giraffes' grooves are pale, and dull by 1930 BCE. |
| 1153 | Cueva de las Manos, -47.15540, -70.65590 | Fly into the shelter mouth. Hunts only at 6720 BCE, hands from 4870 BCE, bright red signs from 750 CE. |
| 1154 | Fariseu, 41.0657, -7.10598 | At 21,000 years ago, hover in front of the leaning face. The rock stands clear of the river. |
| 1155 | Qurta, 24.5985, 33.0263 | Fly along the dark band at 9970 BCE. Animals lie at every angle. |
| 1156 | Jebel Misma, 27.2754, 40.0708 | Climb the cliff at 9970 BCE to the two rows of camels, 34 to 39 m up, and land on the ledge. |
| 1157 | Sefar, 24.687, 9.651 | Fly between the pillars at 6720 BCE and under the overhang to the Great God. |
| 1158 | Laas Geel, 9.78091, 44.44364 | Enter each of the three alcoves at 3410 BCE. |
| 1159 | Fate Bell Shelter, 29.69927, -101.31243 | Follow the shelter from end to end at 3410 BCE. |
| 1160 | Vitlycke, 58.70111, 11.34111 | Pale carvings at 1620 BCE, grey by 420 BCE, red at 1991 and Present. |
| 1161 | Lascaux, 45.05361, 1.17 | At 21,000 years ago, fly in at the west end of the hill, along the Hall of the Bulls and to the end of the gallery. At 9970 BCE go in over the fallen rock, at 1950 through the open door, and at Present between its leaves. |
| 1162 | Huashan, 22.25867, 107.01229 | Come in over the river from the west. Figures only on the middle of the cliff at 420 BCE, along its whole length from 26 CE. |
| 1163 | Cerro Pintado, 5.53772, -67.54699 | Look for the pale snake on the dark western face from about 500 m, at 250 CE. Follow it from the horned head to the tail. |
| 1164 | Cueva Pintada, 27.63296, -113.06904 | Fly up the canyon wall and along the ledge. A few great figures at 3860 BCE, a crowd from 26 CE. |
| 1165 | Bangudae, 35.60379, 129.17786 | Hover under the brow. Whales only at 4870 BCE, deer and tigers beside them from 1340 BCE. |
| 1166 | Cerro Azul, 2.53062, -72.86593 | Skim the pale walls under the overhang. The middle wall only at 7440 BCE, all three from 2975 BCE. |
| 1167 | Game Pass Shelter, -29.39334, 29.64446 | Fly under the overhang to the dying eland, just left of the middle, at 850 BCE. Files of hunters join from 1200 CE. |
| 1168 | Zoo Rock, Bhimbetka, 22.93739, 77.6112 | Fly under the overhang. Deer, bison and elephants at 5440 BCE, riders and drummers over them from 26 CE. |
| 1169 | Boqueirão da Pedra Furada, -8.83595, -42.555574 | Follow the painted wall at the foot of the cliff at 9060 BCE. |
| 1170 | Twyfelfontein, -20.5975, 14.375 | Hover over the leaning slab at 3860 BCE. The lion's bent tail ends in a paw. |
| 1171 | Naquane, 46.02589, 10.35087 | Skim up the grey rock. Looms and praying people at 1340 BCE, warriors, huts and a labyrinth from 630 BCE. |
| 1172 | Gobustan, 40.11237, 49.3795 | Fly between the boulders. Hunters and a row of dancers at 6720 BCE, great oxen and boats from 5440 BCE. |
| 1173 | Tamgaly, 43.80393, 75.53424 | Face the dark steps at 1340 BCE: sun-headed gods over ten dancers. Goats and hunters join by 420 BCE. |
| 1174 | Tsagaan Salaa, 49.333967, 88.395383 | Elk and wild oxen at 5440 BCE, chariots, archers and laden yaks from 1090 BCE. |
| 1175 | Manda Guéli, 16.89, 21.76965 | Climb to the ledge 15 m up the cliff. Cattle at 2260 BCE, galloping camels over them from 640 CE. |
| 1176 | Uan Muhuggiag, 24.8424, 10.5072 | Fly into the shelter. A boat at 5440 BCE, herds from 3410 BCE, a file of women from 1090 BCE. |
| 1177 | Cosquer, 43.2024, 5.4492 | At 21,000 years ago, fly in under the arch: black horses and auks on the left wall, hands and seals on the right. At Present, fly in over the water, and see the horses' legs washed away. |
| 1178 | Sistine Chapel, 41.902934, 12.454404 | Come in by the east door, 10 m up, as it swings open. At 1526 two windows light the altar wall. From 1776 the Last Judgment covers it. Hold `↑` to look up at the vault, 75° at most: the Creation of Adam is near the middle, Adam to the south. Fly out by the door still looking up, and the view comes back down. |
| 1179 | University of Waterloo, 43.47121, -80.542468 | At 1991, circle the library's white cube, then follow the Davis Centre's glass vault north. The Ring Road and paths are the model's own. At Present, the streets around are surveyed, a honeycomb wraps the Quantum-Nano Centre, and a footbridge crosses the railway to Engineering 5. |
| 1180 | Osaka Castle, 34.686959, 135.525665 | At 1776, the Tokugawa walls and gates stand round an empty keep base. At 1929 the castle is an army ground, and at Present the rebuilt keep, white with green roofs, stands in its park. The outer moat holds water from 1776 on. |
| 1181 | Edo Castle, 35.683593, 139.75353 | At 1776, the walls, gates and palaces surround the bare base of the keep that burned in 1657. At 1929, find the Meiji palace; at Present, the Imperial Palace in the west, the open lawns of the East Gardens and the avenues of the outer garden. |
| 1182 | Leaning Tower of Pisa, 43.723268, 10.395345 | At 1526 and later, see the tower lean south past the cathedral's east end, with the baptistery to the west and one wide lawn round all three. At Present, the lean is a little less, and the old town's own streets and houses are around. |
| 1183 | Salt Cathedral of Zipaquirá, 5.0188, -74.0098 | At the present stop, fly west into the tunnel, about 3 m up; its doors open for you. Follow it 386 m down past the lit crosses to the dome, go on over the choir's rail and down to the great cross. Clefts lead to the side naves; the southern one ends in a pool that mirrors its roof. Stairs lead back up beside the dome. The view must never leave the rock. Then dive onto the hill above: you must land on it. |
| 1185 | Naqsh-e Jahan Square, 32.657846, 51.677339 | At 1600, open sand between single-storey shops. At 1655, two storeys of arches, Ali Qapu's columned terrace on the west, the bazaar's gate in the north and the Shah Mosque's gate in the south, with water and trees round the edge. At Present, lawns and a pool. |
| 1186 | Sheikh Lotfollah Mosque, 32.657426, 51.67871 | From 1655 on, a cream dome without minarets behind its portal, across the square from Ali Qapu. |
| 1187 | Wieliczka Salt Mine, 49.98305, 20.0557 | From 1655 on, fly in at the gate on the north-east side of the house, heading 239, stop over the shaft and climb down 64 m. The cribs' chamber lies south-east, and from 1776 St Anthony's Chapel north-west. From 1857 the gallery leads on south-west and down the stairs. From 1929 it comes out on the balcony over St Kinga's Chapel; the way beside its altar goes down to the timbered Michałowice Chamber and the lake. The view must never leave the rock. Then dive onto the house: you must land on its roof. |
| 1188 | Sedlec Ossuary, 49.961801, 15.288248 | From 1400 on, fly in at the porch on the west side, heading 80, and down the stairs. The cemetery round it is open ground. At 1526 and 1776 six pyramids of bones stand in the bays. From 1929 look for the chandelier, four candelabra, garlands of skulls, the coat of arms on the north-east grille and Rint's name over the niche to the right of the stairs. No ground may show inside, and no gap under the porch. |
| 1189 | Khewra Salt Mine, 32.64708, 73.00599 | From 1929 on, fly in at the portal, heading 340. Past the rooms the tunnel opens on Chandni Chowk. From 1991 the salt-brick mosque stands on its left. Go on over the salt bridge and its brine to the balcony of the Assembly Hall, 75 m high, and down to its floor. At Present look for Sheesh Mahal's pink salt and pond on the right, and the train. |
| 1190 | Turda Salt Mine, 46.584101, 23.777219 | From 1929 on, fly in heading 81. A way to the right leads to a balcony over the Iosif Mine. The gallery ends in the Rudolf Mine, whose walls lean in; go on to the Terezia Mine, a bell 90 m high over a lake. At Present there are a big wheel, courts and an amphitheatre in the first, and boats, pavilions and a bridge in the second. |
| 1191 | Hallstatt Salt Mine, 47.56364, 13.63564 | From 850 to 420 BCE, fly in heading 290 to a hall 170 m long with hearts cut in its walls. At 230 BCE no mine shows. From 1776 the Christina Gallery leads to two wooden slides and a salt lake 60 m down. At Present a chamber past the lake holds the Bronze Age staircase in a glass case. |
| 1192 | Old Timers Mine, -29.008749, 134.759098 | From 1929 on, fly in heading 260, down to the crossing drives, with opal in their walls and the shafts the miners came down by. Stairs lead to the lower level. From 1991 a dugout home opens on the right of the first crossing. |
| 1193 | Church of St Elijah, Coober Pedy, -29.012839, 134.773207 | At Present, fly in heading 290 to the gallery over the nave and down to the glass screen before the altar. Look up at the stained glass. The community hall opens beside it. The Old Timers Mine, 1.4 km west, must be open at the same time. |
| 1194 | Chausath Yogini Temple, Hirapur, 20.225, 85.87875 | From 940 CE on, fly in at the low east door, heading 270, and round the ring close to the wall: a black goddess in every niche, each on her own animal. At 1600 to 1950 the wall is broken and overgrown, and the hall in the middle is down to its piers. From 1991 it is whole again, with round arches, a paved walk, and Mahamaya opposite the door in red cloth. |
| 1195 | Chausath Yogini Temple, Ranipur-Jharial, 20.282844, 82.964275 | From 940 CE on, fly in at the east door, heading 270, to the pavilion of the dancing Shiva. Sixty-four dancers stand round it, some with the heads of animals. From 1857 they are weathered, two niches are empty and the south door is filled. Three small shrines stand to the east on the same bare rock. |
| 1196 | Chausath Yogini Temple, Bhedaghat, 23.129823, 79.801395 | At 1026, fly over the ring: 81 goddesses sit before a low wall under the open sky, most on an animal or a man. From 1200 a gallery of 84 pillared bays covers them; go in by the west door, up three steps, heading 117, and round between the pillars and the goddesses. The Gauri-Shankar temple stands in the court with a curved tower. From 1600 most goddesses have lost their heads and arms and the tower its top. From 1776 the tower is stepped, the hall has a white parapet with two domes, and a white pavilion shelters a bull. At Present a rail runs round the court. |
| 1197 | Temple of Apollo, Delphi, 38.48228, 22.501165 | At 420 BCE to 250 CE a whole temple on the slope, with the oracle's room inside. At 1026 to 1857 nothing shows. At 1929 its floor is bare; from 1950 six columns stand. |
| 1198 | Theatre of Delphi, 38.482569, 22.500479 | At 1929 and later, seats step down to a round floor above the temple. Land on the floor and look down the valley. |
| 1199 | Tholos of Delphi, 38.480152, 22.507869 | Three of twenty columns stand under a piece of roof beam from 1950. At 230 BCE it is whole, with a cone of tiles. |
| 1200 | Temple of Zeus, Olympia, 37.637928, 21.63031 | At 420 BCE to 250 CE fly in between the columns and through the open door to Zeus on his throne. At Present one column stands among fallen drums. |
| 1201 | Temple of Hera, Olympia, 37.638849, 21.629865 | At 420 BCE most columns are of oak. At 250 CE only one is. From 1929 a few stone columns stand on the floor. |
| 1202 | Philippeion, Olympia, 37.638712, 21.629334 | At 230 BCE a round building with a bronze poppy on its roof. At Present three columns stand on the ring. |
| 1203 | Theatre of Epidaurus, 37.595867, 23.079454 | Land on the round floor. Seats rise in two tiers, 55 rows, with stairs between the wedges. At 230 BCE there is only the lower tier. |
| 1204 | Tholos of Epidaurus, 37.598412, 23.074049 | At 230 BCE a round building near the theatre. Later only rings of low wall are left, open like a maze. |
| 1205 | Terrace of the Lions, Delos, 37.402296, 25.266889 | The island is land, not sea. A row of lions sits on a terrace, looking east. From 250 to 1857 CE they lie toppled. |
| 1206 | Temple of the Delians, Delos, 37.40039, 25.26697 | At 420 BCE the columns stand without a roof. At 230 BCE it is finished. From 250 CE on only its floor is left. |
| 1207 | Temple of Apollo Epicurius, Bassae, 37.429601, 21.900227 | At 1991 and Present a white tent on masts covers the temple. Fly in under its edge, between the columns. |
| 1208 | Heraion of Samos, 37.67194, 26.88556 | At 420 BCE to 250 CE a field of unfinished columns. From 1026 on one tall column stands alone. |
| 1209 | Palace of Aigai, 40.47786, 22.32237 | At 230 BCE a great house round a square court of columns. At Present floors, and columns on the south side of the court. |
| 1210 | Great Tumulus of Aigai, 40.487458, 22.319368 | A round green mound. At 1991 it is cut open under sheds. At Present it is whole again, with two ways in. |
| 1211 | Theatre of Philippi, 41.013114, 24.286697 | At 250 CE a stage front of three storeys faces the seats. At Present worn seats under the acropolis. |
| 1212 | Basilica B, Philippi, 41.01192, 24.28278 | From 1026 on, great piers stand in the open, with a small church among them at 1026 and 1200. |
| 1213 | Choirokoitia, 34.7966, 33.34432 | At 6720 and 6050 BCE round houses with flat roofs crowd behind a wall. At 1950 and 1991 only their footings show. At Present five rebuilt houses stand beside the dig. |
| 1214 | Chapel of the Prophet Elias, Mount Olympus, 40.098005, 22.364582 | A low stone chapel in a walled yard on a bare summit. The peaks to the south-west are sharp, with a deep valley to the north-west. |
| 1215 | Temple of Artemis, Ephesus, 37.94966, 27.36397 | At 230 BCE and 250 CE a huge temple on a tall flight of steps. At 1929 a pit of water. From 1991 one column stands in it. |
| 1216 | Library of Celsus, Ephesus, 37.939216, 27.340829 | At 1991 and Present a front of two storeys with four statues. Fly through its doors to the roofless room behind. |
| 1217 | Great Theatre of Ephesus, 37.94101, 27.342909 | At 250 CE three tiers of seats face a stage front of three storeys. At Present the seats are worn, and only stumps of the stage are left. |
| 1218 | Great Altar of Pergamon, 39.130907, 27.183993 | At 250 CE a frieze of fighting figures runs right round, with wide stairs on the west. At Present a stepped base under trees. |
| 1219 | Temple of Trajan, Pergamon, 39.132768, 27.183237 | At 250 CE a temple in a court with halls on three sides. At Present the back columns stand again. |
| 1220 | Theatre of Pergamon, 39.13182, 27.183235 | A very steep fan of seats, best seen from the west. Land on the terrace at its foot. |
| 1221 | Troy, 39.957316, 26.238423 | Step from 2609 to 1089 BCE: a round village, a town with a stone ramp, small houses, then great sloping walls with five gates. At Present a wide trench cuts the mound. |
| 1222 | Wooden Horse of Troy, 39.957088, 26.240498 | At 1991 and Present a wooden horse with a hut on its back, east of the mound. |
| 1223 | Nemrut Dağ, 37.98067, 38.740855 | A cone of gravel with a row of seated gods on the east and another on the west. At 250 CE they have heads. At Present the heads stand on the ground. |
| 1224 | Temple of Aphrodite, Aphrodisias, 37.709833, 28.723411 | At 250 CE a temple. At 640 to 1026 a long church with the temple's columns inside. From 1991 fourteen columns stand. |
| 1225 | Stadium of Aphrodisias, 37.712652, 28.722076 | A long stadium, round at both ends. Fly along the track. |
| 1226 | Temple of Artemis, Sardis, 38.479183, 28.031282 | At 230 BCE a hall alone on a wide floor. At 250 CE giant columns stand round one end only. From 1929 two whole columns are left. |
| 1227 | Marble Court, Sardis, 38.488741, 28.040194 | At 250 CE and from 1991 two storeys of columns round three sides of a court, with a gable in the middle. |
| 1228 | Harpy Tomb, Xanthos, 36.356802, 29.317935 | Two tombs on pillars. The taller has carved figures at its top, except at 1857 to 1950. |
| 1229 | Nereid Monument, Xanthos, 36.355302, 29.318471 | At 230 BCE and 250 CE a small temple on a tall base with two bands of figures. At Present only the base. |
| 1230 | Temple of Leto, Letoon, 36.330773, 29.288679 | At 250 CE a temple. At 640 to 1950 its floor stands in water. At Present three columns and the walls stand again. |
| 1231 | Midas Mound, Gordion, 39.653956, 31.998205 | At 630 BCE a steep bare cone. Later a wide, low hill. From 1991 a tunnel mouth shows on the south-west. |
| 1232 | Arslantepe, 38.38158, 38.360684 | At 3409 BCE a temple. At 1089 BCE a gate with two lions. At Present mud walls under a wide roof. Fly in under its edge. |
| 1233 | Cathedral of Ani, 40.506419, 43.572913 | At 1026 and 1200 a church with a pointed dome. From 1350 the dome is gone. From 1991 the north-west corner is open. |
| 1234 | Göreme Rock Churches, 38.639394, 34.845741 | Cones of pale rock with doors and windows. The tallest has six rows of them. A dark red front with two rows of arches faces the hollow. |
| 1235 | Great Mosque and Hospital of Divriği, 39.371312, 38.121883 | A long plain building with three tall carved doorways, two on the west and one on the north. From 1600 a thick tower holds the minaret. |
| 1236 | Persepolis, 29.935223, 52.890412 | At 419 BCE roofed halls on a high terrace, with a double stair and a gate with bulls. At 229 BCE burnt walls. From 640 a few tall columns. At Present a low roof covers the carved stairs. |
| 1237 | Tomb of Cyrus, Pasargadae, 30.193953, 53.167188 | A small gabled house on six steps. At 419 BCE trees and water channels stand round it. From 1350 a wall and columns. From 1991 it stands bare. |
| 1238 | Bisotun, 34.3905, 47.436 | A smooth panel high on a crag. A tall king faces a row of bound men, under a winged ring, with blocks of writing below. |
| 1239 | Palace of Darius, Susa, 32.192365, 48.248939 | At 419 and 229 BCE a ruin on a platform. At 640 to 1857 a bare mound. From 1929 low walls show three courts in a row, with a square of column feet to the north. |
| 1240 | Shush Castle, 32.190243, 48.247044 | From 1929 a brick castle with a round tower, south of the palace. |
| 1241 | Chogha Zanbil, 32.0083, 48.5211 | At 1089 BCE five square storeys with a temple on top. At 419 and 229 BCE a broken tower. At 250 to 1950 a hill. From 1991 crisp lower storeys with a stair on each side. |
| 1242 | Palace of Ardashir, Firuzabad, 28.898034, 52.53919 | At 250 to 940 three domes behind a tall open vault. Fly in through it. From 1026 the front half of the vault is gone. |
| 1243 | Takht-e Soleyman, 36.60456, 47.234767 | An oval wall with towers round a lake. At 520 a domed fire hall north of the lake. At 1350 halls with blue tiles. |
| 1244 | Band-e Kaisar, Shushtar, 32.053693, 48.846755 | At 390 to 1857 a long, bent bridge on a weir across the river. From 1929 the middle is gone. |
| 1245 | Water Mills of Shushtar, 32.044367, 48.858473 | At 1857 to 1950 roofed mills round a pool in a gorge, with water falling from holes in the rock. From 1991 some roofs are gone, but the water still falls. |
| 1246 | Hegmataneh, 34.8066, 48.5162 | At 250 CE a grid of equal houses inside a wall. At 1991 the same grid as low walls. At Present a wide roof covers part of it. |
| 1247 | Shahr-i Sokhta, 30.5947, 61.3258 | At 2609 BCE flat-roofed houses round a large building. At 2259 BCE burnt walls. From 1991 low walls in the sand. |
| 1248 | Kaldar Cave, 33.55694, 48.29306 | A wide cave mouth in a grey rock. At Present square trenches cut the floor. Fly in. |
| 1249 | Citadel of Bam, 29.11535, 58.36882 | At 520 to 1450 a walled town below a citadel on a rock. At 1526 to 1929 domes and wind towers fill it. At 1991 most roofs are gone. At Present the citadel and walls are whole again. |
| 1250 | Temple of Bel, Palmyra, 34.547314, 38.274072 | At 250 to 1026 a columned temple in a great walled court. At 1200 to 1929 houses fill the court. At 1950 and 1991 the temple stands alone. At Present one tall doorway stands on the platform. |
| 1251 | Monumental Arch, Palmyra, 34.550123, 38.270532 | At 250 to 750 a three-sided arch at the end of a roofed street of columns. At 1991 the arch and rows of bare columns. At Present two broken piers. |
| 1252 | Roman Theatre, Palmyra, 34.550631, 38.268773 | A small half-round theatre with a columned stage wall. At 1026 to 1950 sand fills it. |
| 1253 | Roman Theatre, Bosra, 32.517746, 36.481697 | At 250 to 1200 a black stone theatre. At 1350 to 1950 a fortress with houses inside. From 1991 the seats show inside the fortress. |
| 1254 | Citadel of Aleppo, 36.199336, 37.162918 | A steep oval hill. At 2259 BCE a temple among houses. From 1350 a walled fortress with an arched bridge climbing to a gate tower. From 1991 an open-air theatre on top. |
| 1255 | Great Mosque of Aleppo, 36.199309, 37.156907 | A wide court west of the citadel. From 1200 a tall square minaret stands in its north-west corner. |
| 1256 | Church of Saint Simeon, 36.334054, 36.844201 | At 520 to 940 four tiled halls in a cross, with a tall pillar in the middle. Fly in. From 1200 roofless halls and a stump. |
| 1257 | Hatra, 35.588246, 42.717884 | At 250 a huge walled court with a row of high vaults at its west end. At 390 to 1950 a ruin. From 1991 the front stands again. |
| 1258 | Great Ziggurat, Ashur, 35.460791, 43.262599 | At 1619 BCE to 629 BCE a stepped tower. After that a hill. From 1929 a tunnel shows near its foot. |
| 1259 | Erbil Citadel, 36.191, 44.0091 | A round hill covered with houses. At 629 BCE a white temple stands in the middle. From 1776 tall houses make the outer wall. From 1991 a straight road runs from gate to gate. |
| 1260 | Byblos Castle, 34.119856, 35.646459 | At 1200 a square castle with four towers round a keep. From 1600 the walls are broken and the keep stands. |
| 1261 | Temple of the Obelisks, Byblos, 34.118876, 35.647236 | At 1619 BCE a small house in a yard of standing stones. Nothing at 1089 BCE. From 1950 about thirty small obelisks. |
| 1262 | Anjar, 33.73232, 35.93352 | At 750 a walled square town, cut in four by two streets of columns. At 1350 a faint square of walls. From 1991 low walls, a few columns, and two tiers of arches in the south-east. |
| 1263 | Cedars of God, 34.243509, 36.04954 | At 2609 BCE thick forest. At 1600 to 1857 a few big trees. From 1929 a wall round the grove. From 1991 the grove is full again. |
| 1264 | Rachid Karami Fair, Tripoli, 34.439174, 35.824884 | From 1991 a low concrete dome, a tall thin arch, and seats facing a shell in a pool. Fly into the dome by its door. |
| 1265 | Beaufort Castle, 33.324358, 35.532096 | At 1200 a long castle with a keep on a cliff. From 1857 a ruin. At Present more of it lies on the ground. |
| 1266 | Masada, 31.3156, 35.3537 | A long table of rock with low walls round its edge, two terraces hung on its north end and a ramp up its west side. At 520 to 640 a small tiled church stands on top. From 1991 there are shades for visitors. |
| 1267 | Hospitaller Fortress, Acre, 32.923411, 35.069548 | At 1200 a square of halls with four towers round a court. At 1350 to 1776 broken walls. From 1857 a citadel with windows. At Present fly into the court and south into the hall of three round piers. |
| 1268 | Al-Jazzar Mosque, Acre, 32.922798, 35.070351 | At 1857 a white dome and a thin minaret in a court with palms. From 1929 the dome is green. |
| 1269 | Avdat, 30.794398, 34.773602 | At 250 a small temple and two covered walks on a terrace. At 520 and 640 two tiled churches and a fortress with towers. Then a ruin. From 1991 vines grow below. |
| 1270 | Megiddo, 32.5852, 35.1843 | A round green hill. At 2609 BCE houses and a round altar on the east. At 849 BCE a pale wall and rows of long stables. From 1950 trenches of bare earth with low walls. |
| 1271 | Bell Caves, Bet Guvrin, 31.596961, 34.900647 | Holes in a field. At 940 a windlass stands over each. From 1200 two roofs have fallen in. Fly down a hole, or in by the cut on the north-east. |
| 1272 | Bet She'arim, 32.70332, 35.12881 | Two fronts of three arches in a hillside. At 390 to 1929 earth hides their lower half. Fly in through a middle arch between rows of coffins. |
| 1273 | Caves of Mount Carmel, 32.670352, 34.966054 | A cliff with three caves. At 21 ka fires burn. At 12 ka five round huts stand before the left cave. From 1950 rails and earth steps. Fly up the chimney of the right cave. |
| 1274 | Church of the Nativity, 31.704333, 35.207361 | At 390 and 520 a tiled church with a court. From 640 a lead-roofed church with three round ends. From 1526 its door is very low. From 1929 a second church stands on the north. Fly in by the door and up the nave. |
| 1275 | Ibrahimi Mosque / Cave of the Patriarchs, 31.524789, 35.110856 | Tall plain walls with flat pillars. At 250 and 390 open to the sky. At 520 a tiled church inside. From 1200 two square minarets and battlements. From 1350 a domed mosque on the north-east side. |
| 1276 | Sebastia, 32.276833, 35.189091 | At 849 BCE a walled palace. At 250 a tall temple at the top of a wide stair, and a court with covered walks. From 1950 the stair, a platform and olive trees. |
| 1277 | Saint Hilarion Monastery, 31.447498, 34.3664 | At 390 a small church and huts. At 520 and 640 a walled monastery with a big church. At 750 a ruin. Nothing at 1026 to 1991. At Present low walls, coloured floors and a light curved roof. |
| 1278 | Quseir Amra, 31.801759, 36.587307 | At 750 a row of vaults, a small dome, palms and a wheel over a well. At 940 to 1950 an empty hall among stones. Fly in by the north door, between painted walls. |
| 1279 | Tower of Um er-Rasas, 31.51449, 35.913808 | At 640 and 750 a thin square tower beside a small tiled church. From 940 the tower stands alone among ruins. |
| 1280 | Umm al-Jimal, 32.324988, 36.367715 | At 520 black barracks round a court, with one tall tower. At 640 a chapel on the east side. From 750 broken black walls. From 1991 grey props by the gate. Fly in by the south gate. |
| 1281 | Baptism Site, Bethany Beyond the Jordan, 31.837344, 35.550131 | At 640 a black stair runs from a tiled church down to a chapel on four piers over a pool. At 750 to 1991 mud and stumps. At Present light roofs over the pool and the church's floor. |
| 1282 | Abu Jaber House, As-Salt, 32.03865, 35.72617 | From 1929 a long yellow house of three storeys on a street, with arches below and balconies in the middle. At Present trees along its front. |
| 1283 | Um Fruth Rock Bridge, Wadi Rum, 29.46873, 35.44923 | At every date from 21 ka a red arch between two rocks. Fly under it. |
| 1284 | Aqaba Coral Reef, 29.43087, 34.9737 | From 4400 BCE a pale shelf with spots of coral along its edge, on the sea by the beach. From 1991 a jetty, white buoys and one orange buoy farther out. Look for gaps between the shelf and the beach. |
| 1285 | Saint Catherine's Monastery, 28.5559, 33.976 | At 640 high walls round a church that stands askew. At 1200 a small mosque with a square minaret beside it. From 1929 a white bell tower. |
| 1286 | Battir, 31.728167, 35.138683 | At 250 a square pool below seven stone terraces with olive trees. From 1929 houses at the top. Check that the top terrace meets the hill. |
| 1287 | Shrine of the Báb, 32.8146, 34.98715 | At 1929 a plain low building. At 1950 columns round it. At 1991 an octagon, a tall drum and a golden dome. At Present clipped hedges and two rills. |
| 1288 | Dizengoff Square, Tel Aviv, 32.078, 34.77419 | At 1950 a round garden among white houses. At 1991 a raised plaza with a coloured fountain. Fly under it. At Present the fountain stands in a garden at street level. |
| 1289 | Arch of Trajan, Timgad, 35.48509, 6.46721 | At 250 a three-way arch over a street of columns. At 520 to 1857 its top is broken and sand lies round it. From 1929 the arch is mended. Fly through the middle. |
| 1290 | Severan Forum, Djémila, 36.320536, 5.735911 | At 250 a temple on a tall flight of steps and an arch across the square. At 640 to 1857 broken. From 1929 the arch stands again. |
| 1291 | Royal Mausoleum of Mauretania, Tipasa, 36.57496, 2.55279 | At 250 a round stepped hill of stone ringed with columns. From 1600 its top is knocked in and stones lie round it. The surveyed outline of the tomb must not show beside it. |
| 1292 | Roman Theatre of Sabratha, 32.80525, 12.4852 | At 250 a high stage wall with three rows of columns. At 390 to 1929 low and full of sand. From 1950 the rows stand again. |
| 1293 | Temple of Zeus, Cyrene, 32.822337, 21.862447 | At 419 BCE a white Greek temple with eight columns in front. At 250 only its hall has a roof. At 390 to 1950 drums on the ground. At Present the columns stand again. |
| 1294 | Capitol of Dougga, 36.422813, 9.217973 | At 250 a tall temple front beside a square. At 640 walls and two towers round it. At 750 to 1857 houses against it. From 1929 it stands clear. |
| 1295 | Basilica of Volubilis, 34.072896, -5.554761 | At 250 a long hall with round arches, and a temple on steps behind it. At 750 no roofs. At 1776 to 1950 fallen. From 1991 arches again, with storks' nests. |
| 1296 | Kerkuane, 36.9465, 11.0987 | At 419 BCE white flat-roofed houses with small red baths. At 229 BCE burnt walls. From 1991 knee-high walls and small red baths. |
| 1297 | Abu Mena, 30.8411, 29.6631 | At 390 one small church. At 520 a row of three: a small domed one, one with round bays, and a very large one on the east. At 640 ruins. At 750 a smaller church inside. From 1929 white stumps in the sand. |
| 1298 | Gebel Barkal, 18.536548, 31.828732 | At every date from 21 ka a flat-topped rock with a needle at its south corner. From 629 BCE a long temple at its foot. From 229 BCE steep pyramids on the west. Check that the rock meets the ground all round. |
| 1299 | Blue Lagoon, 63.880625, -22.446235 | At 1991, fly in from the west over green and blue pools and white silica flats to the pale blue lagoon beside the power plant, with a wooden changing shed on its shore. At Present, circle the turquoise bathing lagoon and its boardwalks. The dark spa and the Retreat stand west of it, the Silica Hotel north-east, and black new lava lies behind the earth barrier to the west and north. Power halls stand on the first lagoon's place, 600 m east, under three columns of steam. |
| 1300 | Maritime Theatre, Hadrian's Villa, 41.942353, 12.775783 | At 250 and 390 a round brick wall with a ring of columns, a moat and an island of small rooms. At 520 to 1950 broken and dry. From 1991 water again and a curve of columns. No brick houses must stand on the villa's other ruins. |
| 1301 | Canopus, Hadrian's Villa, 41.938491, 12.775948 | At 250 to 520 a long pool with columns round it and a white half dome at its south end. At 640 to 1950 grass in the pool. From 1991 water, and six figures on the west side. |
| 1302 | Villa Romana del Casale, 37.364761, 14.334746 | At 390 to 640 red roofs round a garden with a pool. At 750 to 1026 flat houses among broken walls. At 1200 to 1950 nothing. At 1991 pale clear roofs on thin posts. At Present brown ones. |
| 1303 | Banditaccia Necropolis, Cerveteri, 42.007123, 12.102648 | At 629 BCE three green mounds. At 419 BCE eight, and two rows of tombs along a street. From 250 bushes. From 1929 cypresses. |
| 1304 | Basilica of Aquileia, 45.769672, 13.370899 | At 390 two long halls side by side. At 520 to 750 low walls round coloured floors. At 940 a church. From 1200 a tower 73 m high to its north. |
| 1305 | San Vitale, Ravenna, 44.420535, 12.196401 | At 640 an eight-sided brick church with a higher middle. From 1026 one of its round towers is taller, with bells. Fly in from the porch. |
| 1306 | Sant'Apollinare in Classe, 44.3803, 12.233 | At 640 a long brick church. From 1026 a round tower beside it on the north. |
| 1307 | Mausoleum of Theodoric, 44.425045, 12.209138 | At 640 a white tomb of ten sides under one stone with twelve handles, an arcade round its upper floor. At 1776 and 1857 half sunk in a green bank. From 1929 clear, with two iron stairs. |
| 1308 | Su Nuraxi, Barumini, 39.705926, 8.990834 | At 1339 BCE one dark tower. At 1089 BCE five and some huts. At 849 BCE a wall with seven towers and many huts. At 419 BCE to 640 broken. At 750 to 1950 a green hill. From 1991 the ruins. |
| 1309 | Necropolis of Montessu, 39.13333, 8.66861 | At 2609 BCE a cliff bent like a theatre with closed doors on two levels, a great tomb at each end. From 1339 BCE the doors are open. Check that the cliff meets the hillside. |
| 1310 | Santa Sofia, Benevento, 41.130602, 14.781376 | At 940 a small star-shaped church with a six-sided lantern. At 1728 to 1950 round, with a curved front. From 1991 a star again behind the front. |
| 1311 | Roman Theatre of Orange, 44.135719, 4.808869 | At 250 and 390 a high wall of brown stone with columns on its inner face and a full bowl of seats against the hill. At 520 and 1450 the columns gone. At 1600 to 1857 small roofs all over the bowl. From 1929 seats again. At Present a flat glass roof over the stage. Fly in through the middle door. |
| 1312 | Maison Carrée, Nîmes, 43.838191, 4.356132 | At 250 a white temple with ten columns in its porch. At 1026 to 1776 walls with windows between the columns. From 1857 open again. Fly in through the door. |
| 1313 | Diocletian's Palace, Split, 43.508372, 16.440198 | At 390 and 520 a walled oblong with towers, two crossed streets and an eight-sided tomb. At 640 to 1526 packed with houses. From 1600 a bell tower 57 m high by the tomb. |
| 1314 | Felix Romuliana, Gamzigrad, 43.899296, 22.186142 | At 390 round towers with red roofs on every side of a wall and a temple inside. At 520 a church by it. At 640 to 1950 broken towers and bushes. From 1991 low walls and floors. |
| 1315 | Cella Septichora, Pécs, 46.077827, 18.224456 | At 390 low walls with seven round ends. At 520 to 1991 nothing. At Present strips of glass over the walls, below the cathedral. |
| 1316 | Theatre of Butrint, 39.745558, 20.020445 | At 229 BCE a small bowl of seats with a low wooden stage. At 250 to 520 a tall stage wall with niches. At 640 to 1929 mostly under grass. From 1950 seats and a sheet of water. No houses must stand on the other ruins. |
| 1317 | Baptistery of Butrint, 39.745537, 20.022855 | At 640 and 750 a small square building with a red roof. At 940 to 1929 columns in a ring. From 1950 the same on a floor of sand. |
| 1318 | The 1935 Basilica, Chersonese, 44.61356, 33.49335 | At 640 to 940 a church on the cliff's edge. At 1026 to 1929 fallen columns. From 1950 two rows of white columns. Check that it stands on land and not in the sea. |
| 1319 | St Vladimir's Cathedral, Chersonese, 44.612107, 33.493309 | At 1929 a big pale church with a golden dome. At 1950 and 1991 no dome and no roof. At Present whole again. |
| 1320 | Las Médulas, 42.460305, -6.759748 | At 250 to 520 bare orange towers and washed gravel. From 640 the same with green trees between. Check that the edges meet the hills round them. |
| 1321 | Sarmizegetusa Regia, 45.622553, 23.310377 | The whole temples fall between two stops. From 250 broken pillars, two rings of stumps and a flat round stone, forest all round and no houses. |
| 1322 | Thracian Tomb of Kazanlak, 42.625731, 25.399166 | At 229 BCE to 1950 a green mound with a stone way in. Fly in to a small round painted room. From 1991 a plain square building. |
| 1323 | Thracian Tomb of Sveshtari, 43.744964, 26.766301 | At 229 BCE to 1950 a green mound with a stone way in. Fly in past the first room: ten women of stone hold up the roof. From 1991 a small porch at the door. |
| 1324 | Madara Rider, 43.2775, 27.1189 | At 750 a grey cliff with a small horseman, a lion and a dog high on it, looking west. From 1929 a platform with steps below. Check the back and the ends of the cliff. |
| 1325 | Copán, 14.838089, -89.141732 | At 520 a small red temple and a few huts. At 640 a hill with one rose-red temple on it. At 750 a ball court, a long square of red carved stones and pyramids. At 1200 to 1857 green hills with trees. From 1929 grey courts and a white cloth roof over the stair of writing. No houses must stand on it, and no river must run through it. |
| 1326 | Quiriguá, 15.270514, -89.04037 | At 640 a small court. At 750 a long plaza with tall pink stones and white courts at its south end. At 1200 to 1857 forest. At 1929 and 1950 bare stones. From 1991 a small thatched roof over each. |
| 1327 | Structure II, Calakmul, 18.105905, -89.810073 | At 229 BCE a red platform with big faces beside the stair. At 640 and 750 a cream pyramid 55 m high over a plaza. From 1200 a green hill. At Present its front clear and trees in the plaza. Forest all round, with no houses. |
| 1328 | Structure I, Calakmul, 18.103184, -89.808476 | At 750 a steep cream pyramid with a red temple. From 1200 a green hill. At Present steps again. It stands higher than the trees. |
| 1329 | Tak'alik Ab'aj, 14.6363, -91.7334 | At 419 BCE two red clay platforms with thatched houses. At 250 to 750 a pyramid of grey stones with a row of seven carved ones. From 1200 trees. From 1991 seven small roofs. |
| 1330 | Joya de Cerén, 13.8275, -89.3562 | At 520 only: thatched houses, a round-roofed steam bath and rows of maize. Fly into the bath. At 640 to 1950 nothing. From 1991 three tin roofs. |
| 1331 | Stone Spheres of Finca 6, 8.912388, -83.477727 | At 940 to 1450 big round thatched houses on low mounds, with three dark spheres in a line. At 1526 to 1929 trees. From 1950 grass mounds and rows of spheres. |
| 1332 | Santa Catalina Arch, Antigua Guatemala, 14.559586, -90.734248 | At 1728 to 1776 a white arch over the street. From 1857 yellow with a clock. Fly under it. The street must run through it. |
| 1333 | La Merced, Antigua Guatemala, 14.561237, -90.734395 | From 1776 a yellow church with white columns and two low towers. Fly in through the door. |
| 1334 | Cathedral of Santiago, Antigua Guatemala, 14.556635, -90.732654 | At 1728 a white church with many small domes and two towers. At 1776 broken arches open to the sky. From 1857 a white front with the broken arches behind it. |
| 1335 | León Viejo, 12.39991, -86.617478 | At 1526 straw huts. At 1600 long houses with red roofs. At 1655 to 1950 nothing. From 1991 low brick walls. The volcano stands to the east. |
| 1336 | León Cathedral, 12.434982, -86.87798 | At 1776 half-built walls and piers. At 1857 a wide white church with small domes all over its roof. From 1929 stone giants on its front. Fly in through the middle door. |
| 1337 | Pyramid of the Niches, El Tajín, 20.447973, -97.377817 | At 940 to 1200 a red pyramid with black windows and blue stairs, with other bright buildings round it. At 1350 to 1929 trees. From 1950 grey stone, on grass. No houses must stand on the plazas. |
| 1338 | Temple of the Feathered Serpent, Xochicalco, 18.804439, -99.296315 | At 750 red temples with a feathered snake round the foot of one. At 940 to 1857 grey stumps under grass. From 1929 the snakes again, unpainted. |
| 1339 | Paquimé, Casas Grandes, 30.366539, -107.9475 | At 1200 low mud houses. At 1350 a mud town four floors high with T-shaped doors. At 1450 to 1526 open rooms. At 1600 to 1950 smooth mounds. From 1991 low walls, with rows of small pens. |
| 1340 | Mitla, 16.926723, -96.359519 | At 1200 to 1526 pale halls with red zigzags and red roof bands. From 1600 no roofs. Fly in through a door of the hall of six columns. |
| 1341 | Yagul, 16.958169, -96.449925 | At 750 to 1200 a ball court and mounds. At 1350 and 1450 also a red palace with six yards. From 1526 low broken walls. |
| 1342 | Aqueduct of Padre Tembleque, 19.835855, -98.66238 | From 1600 a very long row of arches over a dip in the ground, level along its top. The tallest are in the middle, with lower arches between them. Its ends must meet the ground, and none of it may float. Fly under an arch. |
| 1343 | Purrón Dam, 18.17755, -97.11744 | At 629 BCE a low bank and a pond. At 419 BCE a high stepped bank. At 1026 to 1526 a green ridge with a little pyramid. From 1600 a gap through it with coloured layers. Tall cacti round it. |
| 1344 | Hospicio Cabañas, 20.676884, -103.337491 | At 1857 a wide low building with many yards and a golden dome in the middle. From 1950, fly in at the west door, across the yard, and up under the dome: it is red with flames. |
| 345 | Apollo Theater, 40.8100011, -73.9500587 | 1929: a white terracotta front with tall windows on 125th Street, no signs. 1950: a marquee with AMATEUR NIGHT in black on white, and a tall yellow sign with APOLLO in red from top to bottom, held by a steel tower on the roof. The name reads from both ends of the street. Present: a grey front, a marquee of lights, and a yellow APOLLO board over the shop. The fly can go under the marquee, and round behind the sign. The hall stands behind, along 126th Street. |
| 1345 | Barragán House, Mexico City, 19.411128, -99.192564 | From 1950 a plain grey front on the street to the east, with one wide window. From the garden on the west, fly in through the great window. |
| 1346 | La Rojeña, Tequila, 20.884502, -103.841333 | At 1857 low mud walls round a yard. From 1929 yellow walls, a brick chimney and copper stills. Rows of blue agave on the north side. |
| 1347 | Chavín de Huántar, -9.594193, -77.177609 | At 849 BCE a round court with a square block behind it. Fly in at the block's front, along the passage, to a tall carved stone. From 629 BCE a great temple with stone heads and a black and white door, and a square court. At 390 BCE to 1929 huts in the round court. At 1950 brown mud. From 1991 grass on the walls. |
| 1348 | Chankillo Fort, -9.556872, -78.235961 | At 229 BCE cream and yellow walls in three rings on a hilltop. Fly through a gate. From 250 broken walls of bare stone. The hill must stand well over the plain to the east, with no cliff at the fort's edge. |
| 1349 | Thirteen Towers of Chankillo, -9.5602, -78.2273 | At 229 BCE thirteen cream towers in a row up a ridge. Each must stand on the ridge, with none floating or buried. From 250 bare stone. |
| 1350 | San Agustín, Mesita B, 1.884204, -76.296034 | At 250 to 940 red, yellow and white statues with fangs, three in each slab shelter. At 1026 to 1929 mounds and trees. From 1950 grey statues under light roofs. |
| 1351 | Alto de Segovia, Tierradentro, 2.573775, -76.032595 | At 750 to 940 huts and earth heaps on a grassy block. Fly down the open shaft into a room painted with red and black diamonds. At 1026 to 1929 bushes. From 1950 small tiled roofs over the shafts. |
| 1352 | El Fuerte de Samaipata, -18.179305, -63.819557 | At 390 to 1450 a long red rock with round huts below. At 1526 thatched Inca houses and a big hall. At 1600 a white house with tiled roofs. From 1655 low walls. |
| 1353 | Chinchorro Cemetery, Arica, -18.480741, -70.321561 | At 4000 BCE to 1089 BCE four shelters, fish racks and low sand graves. Then nothing. At the present a small museum with glass in its floor. |
| 1354 | Gran Pajatén, -7.649, -77.418 | At 1350 to 1526 round houses with cone roofs on green terraces, with stick figures on their walls. At 1600 to 1950 forest on it. From 1991 round walls. |
| 1355 | Pucará de Tilcara, -23.5862, -65.402637 | At 1200 to 1450 low houses with flat mud roofs on a hilltop, and tall cactuses. At 1526 also a walled temple. At 1600 to 1929 low walls. From 1950 some roofs again and a stone pyramid. The hill must slope away on every side. |
| 1356 | Giant Puyas of Huascarán, -9.87998, -77.26967 | At every stop spiky balls on trunks, a few with a flower spike as tall as a house. |
| 1357 | Pusharo Petroglyphs, Manú, -12.58469, -71.48602 | From 520 a rock wall with heart-shaped faces, spirals and suns, forest on top. |
| 1358 | Moenjodaro, 27.3255, 68.133 | At 2259 and 1929 BCE red brick houses on a platform. Fly down into the bath. From 1619 BCE a bare mound. At 250 and 390 a small white dome on top. From 1929 low brick walls and the empty bath. |
| 1359 | Dholavira, 23.88775, 70.21268 | At 2259 and 1929 BCE a walled stone city with blue tanks sunk in the ground. At 1619 BCE round huts. Then low heaps. From 1991 deep dry tanks to fly down into. The city must meet the ground round it with no step or gap. |
| 1360 | Dharmarajika Stupa, Taxila, 33.7445, 72.842 | At 229 BCE one white dome. At 250 and 390 a bigger one with four stairs, lions on pillars and many small domes. From 520 a green mound. From 1929 stone round its foot. |
| 1361 | Sirkap, Taxila, 33.75625, 72.82943 | From 250 low walls of rooms on both sides of a long straight street. From 1950 more of them, and a square shrine beside the street. |
| 1362 | Takht-i-Bahi, 34.286316, 71.94689 | At 250 a small monastery on a hilltop. At 390 to 640 white shrines with golden statues and rows of small stupas. From 750 broken walls. The hill must stand high over the plain, and the monastery must not be buried in it. |
| 1363 | Tomb of Isa Khan, Makli, 24.753205, 67.899912 | At 1655 to 1776 a golden stone tomb with two storeys of pillars and a white dome, in a walled court. From 1857 browner. |
| 1364 | Alamgiri Gate, Lahore Fort, 31.588523, 74.31259 | At 1600 and 1655 a plain red gate. From 1728 two great round towers with petals at their feet. Fly through the arch. From 1857 grey. The big mosque opposite is a plain block from the survey. |
| 1365 | Shalimar Gardens, Lahore, 31.587022, 74.382124 | At 1655 to 1776 three green terraces with channels, a pool of fountains and white pavilions. At 1857 to 1950 no water. From 1991 the fountains again. |
| 1366 | Sohail Gate, Rohtas Fort, 32.962654, 73.573625 | From 1600 a tall gate between two round bastions, with teeth along the wall. Fly through it. From 1857 some teeth are missing. |
| 1367 | Jami Masjid, Champaner, 22.485846, 73.537371 | At 1526 a mosque with two tall minarets. At 1600 to 1776 trees in its court. At 1857 trees, and one minaret shorter. From 1929 no trees. |
| 1368 | Jama Masjid, Ahmedabad, 23.023827, 72.586948 | At 1450 to 1776 two very tall minarets in front of the domes. From 1857 two stumps. |
| 1369 | Rani-ki-Vav, Patan, 23.8589, 72.10182 | At 1200 a long stair going down between carved walls. Fly down it under the pillared floors to the round well. At 1350 to 1950 grass and one ring of stones. From 1991 the stair again. |
| 1370 | Great Stupa of Sanchi, 23.479405, 77.739799 | At 229 BCE a small white dome and a lion pillar. At 250 and 390 a bigger one with four stone gates. At 520 to 1200 a small temple and halls beside it. From 1350 a green mound. From 1929 bare stone, whole again. |
| 1371 | Mahabodhi Temple, Bodh Gaya, 24.695926, 84.99138 | At 229 BCE a tree and a stone seat in a fence. At 250 and 390 a round gallery about the tree. From 520 a white tower. From 1350 a broken red one. From 1929 whole and grey. In 2026 a gold tip. Fly in at the east door to the golden Buddha. |
| 1372 | Dhamek Stupa, Sarnath, 25.380934, 83.023761 | At 229 BCE a pillar and a small dome among trees. At 520 to 1026 a white tower, a white dome and a tall round drum. From 1200 brick ruins. From 1857 a ring where the dome was. From 1929 no trees. |
| 1373 | Nalanda, 25.137087, 85.442948 | At 520 two brick halls and a small temple. At 640 to 1026 eight halls in a row and four temples. At 1200 black walls. At 1350 to 1929 green banks. From 1950 low brick walls. The rows must lie straight and not poke out of the ground. |
| 1374 | Ajanta Caves, 20.552635, 75.701019 | From 250 a few caves in a horseshoe of cliff over a river. From 520 painted caves all the way round. Fly into the tall round-windowed ones and the wide pillared ones. At 750 to 1776 bushes before the doors. From 1857 a round shelter on the hill. The rim must meet the land round it with no gap. |
| 1375 | Maya Devi Temple, Lumbini, 27.469531, 83.275821 | At 229 BCE a tall pillar, a brick shrine and a pool. At 1450 to 1857 a low hill among trees. From 1950 a small white shrine. In 2026 a big white one and square ruins. |
| 1376 | Somapura Mahavihara, Paharpur, 25.03119, 88.976969 | At 940 and 1026 a huge square of cells round a brick tower on terraces. At 1200 to 1929 a green hill with trees. From 1950 brown terraces with no tower, and low walls round them. |
| 1377 | Moidams of Charaideo, 26.93664, 94.877738 | At 1450 to 1655 three round green mounds with little pavilions. At 1728 and 1776 five. At 1857 to 1991 trees on them. In 2026 one is cut open: fly into the brick dome. |
| 1378 | Glass Hall, Santiniketan, 23.681562, 87.686163 | From 1929 a hall of coloured glass by a cream house and two wide trees. |
| 1379 | Sixty Dome Mosque, Bagerhat, 22.674501, 89.741821 | At 1526 to 1655 a red brick hall covered with small domes. At 1728 to 1857 trees on it and gaps in the roof. From 1929 mended. Fly in through any of the arches. |
| 1380 | Temples of Khajuraho, 24.853269, 79.921099 | At 1026 stone temples on platforms among trees. At 1200 and 1350 seven, the tallest at the west. At 1450 to 1857 the same in thick forest. From 1929 cleared, with a white domed one added. |
| 1381 | Virupaksha Temple, Hampi, 15.335018, 76.459162 | At 1026 to 1450 one small shrine. At 1526 a walled court with a very tall pale gate on the east. At 1600 to 1776 its top broken off. From 1857 whole. |
| 1382 | Vittala Temple, Hampi, 15.342265, 76.47547 | At 1526 pillared halls round a long temple, with red brick towers and a stone chariot. From 1600 the tower tops gone and a hole in the middle hall's roof. |
| 1383 | Great Temple of Thanjavur, 10.782824, 79.132011 | At 1026 a tall grey pyramid tower in a long walled court, with two pale gates and a black bull. From 1600 the bull has a roof and there are small shrines. |
| 1384 | Shore Temple, Mahabalipuram, 12.616477, 80.19924 | From 750 two stepped towers on a beach, with sea to the east and dry ground under them. Pale at first, then brown. From 1991 a small round shrine on its north side. |
| 1385 | Five Rathas, Mahabalipuram, 12.608877, 80.189615 | From 750 five small stone shrines in a row, with an elephant. At 1200 to 1776 low dunes round their feet. From 1857 clear again. |
| 1386 | Temples of Pattadakal, 15.949809, 75.816207 | From 750 stepped towers and curved ones side by side. From 1350 darker, with trees. |
| 1387 | Great Cave of Elephanta, 18.963104, 72.931547 | From 640 a low green hill with a wide dark mouth on its north side. Fly in between the pillars to the three-faced giant at the back. At 1600 to 1950 some pillars broken. The hill must meet the land with no gap. |
| 1388 | Keshava Temple, Somanathapura, 12.275767, 76.881498 | At 1350 to 1526 one of three towers cut short and one side of the court in ruins. From 1600 whole. |
| 1389 | Ramappa Temple, 18.259227, 79.943266 | At 1350 a stepped pale tower on a star-edged platform. At 1450 to 1929 trees all round it. From 1950 cleared, with a black bull on a roofless platform. |
| 1390 | Basilica of Bom Jesus, Goa, 15.500763, 73.911324 | At 1655 to 1950 a white church with dark stone lines on its front. From 1991 red-brown. Fly in at the west doors to the golden altar. |
| 1391 | Sé Cathedral, Goa, 15.503784, 73.912187 | At 1600 unfinished red walls. At 1655 to 1728 a white church with two towers. From 1776 only the south one. Fly in at the east doors. |
| 1392 | Great Mosque of Fatehpur Sikri, 27.094679, 77.662835 | At 1600 to now a walled red court with a small white tomb in it and a very tall gate on the south, with steps down from it. |
| 1393 | Palace of Fatehpur Sikri, 27.097078, 77.665711 | At 1600 to 1857 red pavilions in bare courts, with a tower of five shrinking storeys on columns and a dry pool. From 1929 the pool is full and there are lawns. |
| 1394 | Hawa Mahal, Jaipur, 26.923856, 75.826705 | From 1857 a tall pink screen of little bay windows, on the street side of two small courts. |
| 1395 | Jantar Mantar, Jaipur, 26.924727, 75.824509 | At 1776 a yard of stone instruments round one very tall triangle with stairs up its slope. At 1857 its top kiosk gone. From 1929 whole, with lawns. |
| 1396 | Sindhudurg Fort, 16.04232, 73.459448 | From 1728 an islet ringed by a wavy grey wall, with sea all round. Houses and palms inside. From 1857 gaps in the wall. |
| 1397 | Batasia Loop, Darjeeling, 27.016637, 88.247171 | From 1929 a narrow railway that loops round a hollow and crosses over itself on a short bridge. From 2026 a grey pillar and flower beds in the middle. No second track beside it. |
| 1398 | Arched Bridge at Kanoh, 30.991725, 77.1176 | From 1929 a curved stone bridge of four rows of arches in a ravine. The rails run on to the ground at both ends with no gap or drop. |
| 1399 | Keoladeo Bird Sanctuary, 27.165347, 77.525539 | At 1929 and 1950 shallow pools between earth banks, with a small white temple. At 1991 white birds in the trees and tall cranes. Today no cranes, and a lookout. |
| 1400 | Kaziranga, 26.61, 93.4 | At 1950 and 1991 tall grass with a timber lookout. Today a long earth mound and a concrete tower. Look for a rhino. |
| 1401 | Mathanguri Lodge, Manas, 26.7826, 90.9579 | At 1950 a lodge on a wooded hill above a river on its west. At 1991 burnt and roofless in part. Today mended. The hill has no cliffs or holes. |
| 1402 | Ruwanwelisaya, Anuradhapura, 8.350046, 80.396387 | At 250 to 940 a white dome with a stone spire on a square terrace. At 1026 bare and cracked. From 1350 a wooded mound. From 1950 white again, taller, with a gold tip. |
| 1403 | Jetavanaramaya, Anuradhapura, 8.351619, 80.403654 | At 390 to 940 a huge white dome with a spire. At 1200 lower. At 1350 to 1857 a wooded mound. From 1929 a bare brick dome. |
| 1404 | Sacred Quadrangle, Polonnaruwa, 7.947501, 81.001364 | At 1200 a walled terrace with a big round red roof. At 1350 to 1857 stumps under trees. From 1929 a round brick shrine with no roof. |
| 1405 | Gal Vihara, Polonnaruwa, 7.966104, 81.004986 | At 1200 small houses against a long rock. At 1350 to 1857 trees in front. From 1929 a seated, a standing and a lying Buddha. From 2026 a wide metal roof over them. |
| 1406 | Cave Temple of Dambulla, 7.856713, 80.648424 | From 1950 a white arcade under a great bare rock. Fly in through a gabled door: the floor is flat, the ceiling is painted, and there is a lying Buddha in the first cave. No ground pokes into the caves, and the rock joins the hill behind with no gap. |
| 1407 | Temple of the Tooth, Kandy, 7.293663, 80.641255 | At 1728 and 1776 a wooden shrine in a plain wall. At 1857 a moat, a wall with a wavy top, and an eight-sided tower. From 1991 a gold roof over the shrine. |
| 1408 | Galle Fort, 6.030321, 80.215311 | At 1728 to 1857 a long wall with three bastions and no gate. From 1929 two arches through it and a clock tower. The fort is on dry land, with sea on the west and the south. |
| 1409 | Galle Lighthouse, 6.0245, 80.219272 | At 1857 and 1929 a slim iron tower on a stone bastion. From 1950 a white one with windows, and palms. Sea to the south. |
| 1410 | Bawbawgyi Stupa, Sri Ksetra, 18.78555, 95.2881 | At 520 to 1026 a white cylinder on five round terraces. From 1200 bare brick. A small door in the drum leads to a tall hollow shaft. |
| 1411 | Adam's Peak, 6.809366, 80.499418 | A steep single peak, with ridges falling away from it and no flat table or wall of earth round the top. From 1200 a small roof over a rock. From 1991 a white shrine with a blue wall. |
| 1412 | Sinharaja Forest, 6.421, 80.4215 | From 1929 one very tall tree with buttresses among thinner ones. From 1991 a path and a sign. Look for blue birds. |
| 1413 | Preah Vihear, 14.390898, 104.6803 | A temple on the point of a cliff, with a long drop on the south, the east and the west. At 1200 and 1350 red tiled roofs and a tall tower. At 1450 to 1950 roofless under trees. From 1991 roofless and clear, with a heap where the tower stood. No wall of earth stands beside it. |
| 1414 | First Gate of Preah Vihear, 14.396548, 104.680291 | At 940 to 1350 a red open pavilion on a plinth. At 1450 to 1950 without its roof, in trees. From 1991 three gables left on leaning pillars. |
| 1415 | Sambor Prei Kuk, 12.865404, 105.041839 | At 640 to 1350 brick towers, five of them eight-sided, in a square wall. At 1450 to 1991 in forest. From 2026 on grass among trees, with shallow round pits. |
| 1416 | Koh Ker, 13.783406, 104.538272 | At 940 to 1200 a seven-stepped pyramid with a shrine on top, and a moated island east of it. At 1350 to 1991 in forest. From 2026 wooden stairs on its north side. |
| 1417 | Vat Phou, 14.8485, 105.8162 | At 1200 to 1450 a straight way up a mountainside, between two red-roofed courts, over terraces to a small temple under a cliff. From 1526 roofless. The hillside meets the ground at its edges with no gap. |
| 1418 | My Son, 15.763165, 108.124673 | At 940 to 1450 brick towers on both sides of a stream. At 1526 to 1929 in forest. At 1950 one tall tower in the east. At 1991 it is a heap, with craters. From 2026 grass in the pits and stones in rows. |
| 1419 | Khao Khlang Nok, Si Thep, 15.486837, 101.144461 | At 940 to 1200 a pale stepped square with a white bell on top. At 1350 to 1991 a wooded hill. From 2026 dark red laterite with a brick stump. |
| 1420 | Hor Nang U-sa, Phu Phrabat, 17.732762, 102.353357 | From 940 a rock like a mushroom with a small room under its cap. The door on the south lets the fly in. From 1991 a ladder and a sign. |
| 1421 | Plain of Jars, 19.430363, 103.153052 | At 229 BC to 940 jars in grass before a grey cliff. At 1026 to 1950 white stones among them. At 1991 raw craters. From 2026 grassy pits and a path. Fly into the cave: two holes in its roof let the light in, and the fly can leave by them. |
| 1422 | Memorial at Choeung Ek, 11.484409, 104.902009 | From 1991 a white tower with glass sides and gold roof tips, on a lawn. |
| 1423 | Wat Phra Si Sanphet, 14.355929, 100.558446 | At 1526 to 1728 three gilded bells in a row between red-roofed halls. At 1776 to 1950 ruins with trees. From 1991 pale bells on red brick, with stumps of columns. |
| 1424 | Wat Chaiwatthanaram, 14.343004, 100.541984 | At 1655 to 1728 a tall pale tower with four small ones and eight chapels on a square. At 1776 to 1991 broken and in trees. From 2026 red brick on a lawn. |
| 1425 | Wat Mahathat, Sukhothai, 17.016961, 99.703646 | At 1350 to 1526 a white tower with a lotus bud on top, with many small bells round it. At 1600 to 1950 in scrub. From 1991 columns without a roof and a seated Buddha in the open. |
| 1426 | Wat Phra Mahathat, Nakhon Si Thammarat, 8.411211, 99.966233 | At 1350 to 1600 a white bell alone in its court. From 1655 the same bell with a gold tip, a gallery and rows of small white chedis. |
| 1427 | Ban Chiang, 17.4069, 103.2414 | In deep time stops before 1000 BC houses on posts in a fence. At 229 BC a smith's shed. From 250 a mound with trees. From 1991 a roof over a pit. Fly down into the pit: the graves are in rows. |
| 1428 | Citadel of the Hồ Dynasty, 20.078, 105.604474 | At 1450 to 1776 grey walls round red-roofed palaces and fields. From 1857 fields only. The south gate has three arches to fly through. |
| 1429 | Hang Cả, Trang An, 20.22808, 105.93091 | From 5000 BC a river through a wooded limestone hill. Fly in at one end and out at the other. From 2026 rowing boats in the cave. |
| 1430 | Bronze Pagoda of Yên Tử, 21.160816, 106.714895 | On the highest point of a long mountain, with no wall of earth round it. At 1728 a small bronze shrine. At 1776 to 1929 almost nothing. At 1950 and 1991 a grey one. From 2026 a bronze house with a bell and a gong. |
| 1431 | Fighting Cocks Rocks, Hạ Long Bay, 20.890498, 107.02622 | Two rocks in the sea that lean to each other, narrow at the waterline. |
| 1432 | Hang Sơn Đoòng, 17.456944, 106.2875 | A mountain with a very large arch at each end. Fly in: a river, tall stalagmites, and a hole in the roof with trees under it. From 2026 a row of tents on the sand. |
| 1433 | Taman Sari, -7.810028, 110.35901 | At 1776 three blue pools between white walls, with a tower. At 1857 to 1950 broken, with trees in the pools. From 1991 whole again. |
| 1434 | Sumur Gumuling Mosque, -7.808779, 110.359209 | At 1776 a round building of two storeys. At 1857 to 1950 without a roof. From 1991 look down into it: four stairs meet at a platform in the middle. |
| 1435 | Pura Taman Ayun, -8.541825, 115.172518 | From 1655 a temple with black towers of many roofs. From 1776 more towers, up to eleven roofs. |
| 1436 | Sawahlunto Coal Silos, -0.679943, 100.775625 | At 1929 to 1991 three round silos on legs, with coal. From 2026 the same silos, empty, with bushes. |
| 1437 | Sangiran, -7.4558, 110.8342 | From 1950 a hole in the ground with bands of colour in its sides and a shelter. No gap or bare wall of earth between the hole and the fields. |
| 1438 | Stadthuys and Christ Church, Melaka, 2.194035, 102.249374 | At 1655 to 1728 a long pale house. From 1776 a church beside it, all white. From 1929 all red, with a clock tower and a fountain. |
| 1439 | Khoo Kongsi, 5.414408, 100.337446 | At 1857 a plain house in a court. From 1929 a temple with dragons on its roof, and a stage opposite. It stands on dry land. |
| 1440 | Gua Gunung Runtuh, 5.126357, 100.970033 | From 7000 BC a small cave in a wooded hill. Fly in. At 1991 a pit in its floor. From 2026 a walk with a rail. |
| 1441 | West Mouth, Niah, 3.8142, 113.7823 | From 21,000 BC a very large cave mouth in a wooded hill. Fly in. At 229 BC to 940 boats with coffins. At 1026 to 1950 tall poles. At 1991 trenches. From 2026 a plank walk. |
| 1442 | Forest Research Institute, Kepong, 3.235449, 101.63435 | At 1929 a new house among rows of small trees. At 1950 taller trees. From 1991 a forest with gaps between the crowns. |
| 1443 | Vigan Cathedral, 17.574698, 120.388832 | At 1655 to 1728 a church with a straw roof. At 1776 burnt walls. From 1857 a wide white church with thick buttresses, and a tower that stands apart. From 2026 a crack in the tower. |
| 1444 | Bandstand, Singapore Botanic Gardens, 1.3115, 103.8148 | At 1929 a flat lawn with trees. From 1950 a white bandstand with eight sides, ringed by yellow trees. |
| 1445 | Haew Narok Falls, 14.289677, 101.388157 | At every stop a river falls 50 m into a pool in a deep wooded gorge, and the water moves. From 1991 a deck with a rail on the edge. Fly down into the gorge. |
| 1446 | Pala-U Falls, 12.536847, 99.459091 | At every stop a stream comes down four steps between tall trees, and the water moves. |
| 1447 | Kaas Plateau, 17.72, 73.8247 | At every stop flat dark rock with pools, and patches of pink, white, yellow and violet flowers. |
| 1448 | Kasara Durbar, 27.550947, 84.330383 | At 1950 a pale house with a grey roof, and tents. From 1991 the same house with a red roof, in a garden. |
| 1449 | Shangchul Mahadev Temple, 31.762459, 77.381027 | From 1857 a small wooden temple with three roofs, cedars behind it and a wide meadow in front. |
| 1450 | Salt Lick, Huai Kha Khaeng, 15.604, 99.3135 | At every stop a bare patch of earth in the forest. From 1991 a watchtower at its edge. |
| 1451 | Giant Flowers, Kerinci Seblat, -2.116, 101.213 | At every stop, very low down in the forest: a red flower a metre wide on a vine, and a yellow spike taller than a person. |
| 1452 | Dragon Walk, Rinca, -8.653825, 119.717045 | From 2026 a raised plank walk in a ring, with two halls. Nothing at 1991. |
| 1453 | Carstensz Glacier, -4.082786, 137.181577 | At 1655 a mountainside white from top to foot. Less ice at 1950, less again at 1991, and at 2026 one small strip under the crest with pools below. |
| 1454 | Pygmy Forest, Mount Hamiguitan, 6.74, 126.1822 | At every stop a flat ridge with crooked trees no taller than a person, and jugs hanging near the ground. |
| 1455 | Nine-Storey Tower, Mogao Caves, 40.037295, 94.803783 | At 390 a cliff with a row of small caves. At 750 a red tower of four floors, at 940 five, at 1929 seven and from 1950 nine. Fly in at the open door: a painted Buddha fills the tower. |
| 1456 | Fengxian Shrine, Longmen Grottoes, 34.5557, 112.4704 | At 520 a cliff with a few caves and scaffolds. From 750 an open shrine up a flight of stairs, with nine giant stone figures. |
| 1457 | Cave 20, Yungang Grottoes, 40.110223, 113.122761 | At 520 a cliff with doors and windows, and a painted Buddha behind them. From 1200 a big stone Buddha sits in the open. Fly into the two caves beside him. |
| 1458 | Great Buddha Bend, Baodingshan, 29.75475, 105.79359 | At 1200 bamboo scaffolds and one long carving. From 1350 painted carvings all round a valley shaped like a horseshoe, with a lying Buddha at its end and a golden figure in a hall. |
| 1459 | White Pagoda, Tayuan Temple, 39.008057, 113.589418 | At 1350 a white pagoda shaped like a bottle, among trees. From 1450 a temple round it. |
| 1460 | East Hall, Foguang Temple, 38.869018, 113.387465 | At 940 a long low hall on a terrace. From 1200 a second hall down in the court. Fly in at the hall's door. |
| 1461 | Golden Hall, Wudang Mountains, 32.400776, 111.004339 | From 1450 a tiny golden house on top of a peak, with a round wall and four gates below it. |
| 1462 | South Gate to Heaven, Mount Tai, 36.255482, 117.098356 | From 1350 a red gate at the top of a long steep flight of stairs. |
| 1463 | Songyue Pagoda, 34.501553, 113.015862 | From 640 a tall yellow-brown pagoda with fifteen roofs close together. |
| 1464 | Gaocheng Observatory, 34.402574, 113.140691 | At 1350 a brick tower with a mast, and a long stone ruler on the ground. From 1600 two small rooms on top. |
| 1465 | Pagoda Forest, Shaolin Temple, 34.504869, 112.931322 | At 750 a few small pagodas among trees. More at each stop: 17 at 1200, 61 at 1350, and 241 from 1728. |
| 1466 | Fish Mouth, Dujiangyan, 31.008, 103.6052 | At -229 a bank of stones and long baskets splits the river. At 1350 stone with an iron turtle on it. From 1857 a rope bridge. |
| 1467 | Putuo Zongcheng Temple, Chengde, 41.012129, 117.927974 | From 1776 a white block with a red block on top, high on a wooded slope, and flat white halls down to its foot. From above, look for the golden roof inside the red block. |
| 1468 | Palace of Yinxu, 36.121604, 114.31898 | At the stops between 1250 and 1046 BCE three long thatched halls. From 1991 one hall again, in a park, with a roof over a pit of bones and a chariot. |
| 1469 | Palace Hill, Liangzhu, 30.39594, 119.98702 | At 3000 BCE a flat hill with rows of thatched houses. Later a green hill. At 2026 white floors with post stumps. |
| 1470 | Muqing Pavilion, Xanadu, 42.36048, 116.18499 | At 1350 a tall pavilion with green and golden roofs on a stone mound, and a round golden house with white tents in front. From 1450 a grassy mound. |
| 1471 | Tomb 3, Western Xia Tombs, 38.435425, 105.986801 | At 1200 a walled yard with a tower of seven green roofs. From 1350 broken earth walls and a bare cone. |
| 1472 | Tomb of the General, Ji'an, 41.157712, 126.226299 | At 520 and 640 a stepped pyramid with a small hall on top and stones leaning on its sides. From 750 without the hall. From 1991 wooden stairs to its door. |
| 1473 | Peking Man Cave, Zhoukoudian, 39.688459, 115.925525 | From 1929 a pit in a hill, with squares, ladders and a cable. At 2026 a shell of panels over it. Fly in under its lower edge. |
| 1474 | Leifeng Pagoda, 30.233886, 120.145015 | At 1026 a brick pagoda with five wooden roofs, by a lake. From 1600 bare red brick with bushes on top. At 1929 a heap. At 2026 a new pagoda on a glass hall. |
| 1475 | Deyue Pavilion, Black Dragon Pool, Lijiang, 26.887474, 100.233401 | From 1900 a pavilion with three roofs on a small island in a pond, and a white bridge with five arches. At 1950 a bare stone floor on the island. |
| 1476 | Tianluokeng Tulou Cluster, 24.5869, 117.056 | From 1820 one square house of earth. At 1950 its broken walls among three round houses. From 1974 four round houses round a square one. Fly down into a courtyard. |
| 1477 | Zili Village Towers, Kaiping, 22.3776, 112.5741 | At 1929 seven grey towers in rice fields. From 1950 ten, with little temples, turrets or curved gables on top. |
| 1478 | South Lake, Hongcun, 29.90388, 117.987444 | From 1655 white houses with stepped black-topped gables by a lake with a road over it. From 1820 also a long school with a wooden gate. |
| 1479 | Ruins of St Paul's, Macao, 22.197502, 113.54086 | At 1655 to 1820 a church with a tiled roof on a terrace. From 1857 only its front, with sky in the windows. Fly through the door. |
| 1480 | Bagua Mansion, Kulangsu, 24.450126, 118.063234 | At 1929 a raw brick house with a dome and no columns. From 1950 a white house with a red dome of eight sides. It must stand on an island, not in the sea. |
| 1481 | Kaiyuan Temple and its Twin Pagodas, Quanzhou, 24.9168, 118.580887 | From 940 to 1200 two wooden pagodas with seven roofs. From 1350 two stone pagodas with five, on either side of a temple with red roofs. |
| 1482 | Tangya Archway, Tusi Sites, 29.6909, 109.005 | At 1655 and 1728 a stone gate with two small roofs, two stone horses, and wooden houses. From 1776 the gate, the horses and low walls. |
| 1483 | Imperial Kiln, Jingdezhen, 29.298022, 117.201372 | From 1450 to 1900 four long roofs with a tall chimney at each end. At 2026 eight brick vaults, open at both ends. Fly through one. |
| 1484 | Duoyishu Rice Terraces, Honghe Hani, 23.0918, 102.796 | From 940 a hill in steps, with water on most of them, and thatched houses on top. |
| 1485 | Wengji Village, Jingmai Mountain, 22.1737, 99.999 | From 1026 houses on stilts with thatched roofs in a tea forest. From 1974 grey tiled roofs, and a small red temple by a tall cypress. |
| 1486 | Injeongjeon, Changdeokgung Palace, 37.579199, 126.991124 | At 1450, 1526 and from 1655 a palace hall with two roofs on a stone terrace, in a court with rows of small stones. At 1600 the bare terrace with burnt posts. |
| 1487 | Jongmyo Shrine, Jeongjeon, 37.574678, 126.993854 | A very long low hall on a wide stone terrace. It has 7 rooms at 1450 and 1526, 11 at 1655, 15 at 1728 and 19 from 1857. At 1600 the terrace is empty. |
| 1488 | Janganmun, Hwaseong Fortress, 37.288896, 127.014149 | From 1820 a stone gate with two roofs behind a half-round brick wall. Fly through the arch. At 1950 and 1974 the stone part alone. |
| 1489 | Sueojangdae, Namhansanseong, 37.479845, 127.176601 | At 1655 and 1728 an open hall with one roof on a hilltop. From 1776 it has two. |
| 1490 | Mireuksa Temple, Baekje, 36.012379, 127.031237 | From 640 to 1526 a tall wooden pagoda between two stone ones. At 1600 to 1900 one broken pagoda in a field. From 1929 to 1991 it has grey concrete on one side. At 2026 it is pale, with a whole one to its east. |
| 1491 | Geonwolleung, Tomb of King Taejo, 37.624719, 127.131217 | From 1450 a round mound with long pale grass on a shelf above a red gate and a small hall. The other grass is short and green. |
| 1492 | Janggyeong Panjeon, Haeinsa Temple, 35.801598, 128.09872 | From 1526 two very long halls with slatted windows. Fly in by the middle door, between the shelves. |
| 1493 | Palsangjeon, Beopjusa Temple, 36.541989, 127.832793 | From 1655 a wooden pagoda with five roofs. A tall statue stands west of it: grey at 1974, green at 1991 and gold at 2026. |
| 1494 | Byeongsan Seowon, 36.540476, 128.552667 | From 1655 a long open pavilion on posts, with a school behind it. |
| 1495 | Yangjindang, Hahoe Village, 36.539018, 128.516738 | From 1655 a big tiled house among thatched ones. |
| 1496 | Bugeun-ri Dolmen, Ganghwa, 37.773649, 126.437321 | From 850 to 420 BCE a flat rock on two stone legs, closed at both ends. From 230 BCE it is open. Fly under it. |
| 1497 | Jisan-dong Tumuli, Gaya, 35.7262, 128.256 | At 520 a line of bare round mounds along a ridge. From 750 they are green. |
| 1498 | Tomb of King Tongmyong, 38.895033, 125.92299 | From 520 to 1991 a grassy mound on low grey steps, among pines. At 2026 the steps and the wide path are white, with two rows of statues. |
| 1499 | Namdaemun, Kaesong, 37.971915, 126.556463 | From 1450 to 1929 a stone gate with one roof, in a wall. At 1950 only the stone part. From 1974 the roof is back and the wall has gone. A bell hangs under the roof. Fly through the arch. |
| 1500 | Kuryong Falls, Mount Kumgang, 38.665079, 128.135563 | At every date a thin waterfall down a tall pale cliff into a green pool. From 1974 a small open pavilion stands on a rock before it. |
| 1501 | Erdene Zuu and Karakorum, 47.2016, 102.8432 | At 1350 a hall with green roofs inside an earth wall. Fly in by the south doors to see the silver tree. At 1450 and 1526 a bare mound. At 1600 to 1728 three temples. From 1776 a white wall with stupas round them, full of temples from 1820 to 1929 and nearly empty from 1950. |
| 1502 | Deer Stones, Uushigiin Ovor, 49.65536, 99.92833 | From 850 BCE standing stones in two rows, with pale lines cut in them. Fly close to see deer, belts and earrings. The southernmost stone has a face on its east side. |
| 1503 | Threshold Pass, Burkhan Khaldun, 48.627973, 109.056518 | From 1350 a cone of poles on a grassy pass. At 2026 there are two, covered with blue cloth. |
| 1504 | Xiongnu Tomb, Gol Mod II, 48.00585, 101.214319 | From 250 a low square platform with a ramp to the south and a curve of small stone rings on its east side. |
| 1505 | Itsukushima Shrine, Miyajima, 34.296524, 132.319133 | From 1200 red halls and covered ways stand on legs in the sea, with a red gate farther out in the water. From 1600 there is a small open stage in the sea on the west side. No part of the shrine is buried in the shore, and the water reaches under every floor. |
| 1506 | Horyu-ji, 34.6143, 135.7343 | From 750 a pagoda and a two-roofed hall side by side in a square of covered ways. From 1026 the ways at the back bend round two small towers to a long hall. |
| 1507 | Tosho-gu, Nikko, 36.7578, 139.5988 | From 1655 three courts up two flights of steps, among tall cedars. The white and gold gate is at the top of the second. Three monkeys sit over the front of the plain brown stable. |
| 1508 | Golden Hall, Chuson-ji, 39.001356, 141.099873 | At 1200 a small gold hall in the open. From 1350 to 1950 it is inside a wooden house, and from 1974 inside a white one. Fly in by the front of each to see the gold hall and its gods. |
| 1509 | Nachi Falls, 33.675019, 135.887814 | At every date a tall thin fall down a cliff into a pool. From 940 there is a stone gate on a terrace in front of it, a red stage, and a rope across the top. |
| 1510 | Ishibutai Kofun, Asuka, 34.4668, 135.8262 | At 640 to 1026 a square hill of pale stones with a dry moat. At 1200 to 1950 bare stones in a field. From 1974 the stones on a square platform with the moat round it. Fly in between the stones from the south-west. |
| 1511 | Hetsu-miya, Munakata, 33.83111, 130.51435 | From 1600 two brown roofs, one behind the other, inside a fence, with a gate and a stone torii before them. |
| 1512 | Shuri Castle, 26.217, 127.7191 | At 1450 to 1655 brown roofs inside a curved pale wall on a hill. From 1728 to 1929 the hall is red with red tiles. At 1950 and 1974 white school buildings. At 1991 a wooden frame under a shed. At 2026 the red hall again, with two stone dragons before it. |
| 1513 | Sannai-Maruyama, 40.811675, 140.697215 | From 3900 to 2600 BCE round thatched houses, a longhouse and chestnut trees. From 2600 BCE a tower of six thick posts. From 2200 BCE nothing until 2026, when there are fewer houses and the tower is back. Fly in at either end of the longhouse. |
| 1514 | Hiroshima Peace Memorial, 34.39547, 132.45359 | At 1929 a pale three-floored hall with a green dome, by the river. From 1950 a roofless ruin with the bare ribs of the dome over it, in a small lawn with trees. |
| 1515 | Ogimachi, Shirakawa-go, 36.257051, 136.9063 | From 1820 about sixty houses with very steep thatched roofs, all facing the same way, among rice fields, with a river on the west side. |
| 1516 | Tomioka Silk Mill, 36.255369, 138.887619 | From 1900 two long red brick warehouses with white porches face each other across a yard, with a long hall and a tall chimney at the south end. From 1950 there are more sheds. |
| 1517 | Hashima, 32.627653, 129.738208 | Until 1857 a bare rock in the sea. At 1900 a few sheds and a pit tower. At 1929 the first tall blocks. At 1950 the whole island is built up behind a sea wall. From 1991 the blocks are grey, with no glass and trees growing on them. At 2026 there is a landing stage and a path for visitors. |
| 1518 | Ryugenji Mabu, Iwami Ginzan, 35.1063, 132.43769 | From 1728 a hole with a timber frame in a wooded bank. Fly in: the passage runs west for about 190 m, with low side passages and a shaft at the end. Lamps hang inside at 1991 and 2026. A spade beckons over the entrance. |
| 1519 | Doyu no Warito, Sado, 38.0418, 138.259 | At 1655 a wooded hill with a notch in its top. From 1728 the hill is split nearly to its foot, thirty metres across at the top. Fly through the gap. |
| 1520 | Oura Cathedral, Nagasaki, 32.734146, 129.870161 | At 1900 to 2026 a white church with one pointed tower and tall windows on a slope over the harbour. The first church, with three towers, stood from 1864 to 1879, so no stop shows it. |
| 1521 | Jameh Mosque of Isfahan, 32.669781, 51.685306 | At 940 and 1026 a big flat-roofed hall round an open yard. From 1200 a yard with four tall arched porches, a dome behind the south porch and another at the north end. From 1526 the porches have turquoise frames, and two minarets stand on the south one. |
| 1522 | Dome of Soltaniyeh, 36.433927, 48.796058 | At 1350 to 1655 a tall eight-sided tomb with a turquoise dome and eight minarets round it. From 1728 to 1974 the dome is bare brick and the minarets are stumps. From 1991 it is turquoise again. Fly in by the arch on the north side: you can go up to the dome. |
| 1523 | Shrine of Sheikh Safi, Ardabil, 38.248402, 48.291357 | At 1350 a round brick tower covered in small blue lozenges, with a low hall. From 1526 a second, thinner blue dome. From 1655 a walled court with a blue front, a wide brick dome on eight sides and gardens. |
| 1524 | Bazaar of Tabriz, 38.0802, 46.295 | A block roofed with rows of small brick domes, with four tree-planted yards in it. At 1776 it stands; at 1820 it has been built again after the earthquake of 1780. From 1900 a hall with five big domes runs through the middle. |
| 1525 | Gonbad-e Qabus, 37.258093, 55.169013 | A tall plain brick tower with ten sharp ribs and a pointed roof, on a round mound. From 1991 the mound is a park with steps and cypresses. |
| 1526 | Edifice of the Sun, Golestan Palace, 35.679442, 51.421928 | From 1900 a long cream front with yellow and pink tiles, two towers and a clock between them, behind a long pool, pink flowers and trees. |
| 1527 | Monastery of Saint Thaddeus, 39.092273, 44.544395 | At 1350 to 1776 a small dark striped church with a pointed drum, and some low rooms. From 1820 a bigger white church stands before it, inside walls with round towers. |
| 1528 | Deyr-e Gachin, 35.058267, 51.420178 | A square of high walls with a fat round tower at each corner in empty desert. Until 1026 a mud fort with huts in it. From 1200 a brick inn with arches all round a yard. From 1900 to 1991 its top is worn. |
| 1529 | Maymand, 30.230557, 55.3765 | Five rows of dark doors, one over another, in the side of a dry valley, with short stone walls before each door. |
| 1530 | Qasabeh Qanat, Gonabad, 34.33577, 58.6966 | A sunken yard with a portal at its south end. Fly in: steps go down about 25 m to a tunnel with a stream on its floor, wells of daylight overhead, a side passage and a tall room at the end. A spade beckons over the entrance. |
| 1531 | Alamut, 36.444565, 50.586356 | On a narrow ridge high over a valley. At 940 and 1026 a walled castle with three round towers. At 1200 it also has a small turquoise dome. From 1350 broken walls. At 2026 a brown roof on poles over the upper part. |
| 1532 | Uraman Takht, 35.253826, 46.263615 | From 1600 eleven rows of stone houses climb a steep slope, each roof the yard of the row behind. From 1991 some have an extra room on top, and painted window frames. |
| 1533 | Veresk Bridge, 35.90319, 52.99047 | From 1950 a pale stone arch high over a gorge, with a railway on it. |
| 1534 | Po-i-Kalyan, 39.775954, 64.414796 | At 1200 a tall brick minaret beside a low mosque. At 1350 and 1450 the mosque is broken and the minaret whole. At 1526 a big court with a blue dome at one end. From 1600 a school with two blue domes faces it across a square. |
| 1535 | Ak-Saray, 39.060463, 66.829488 | At 1450 and 1526 a very tall arch between two round towers, covered in blue tiles, with a court behind it. From 1600 only two broken halves. From 1991 a park with trees round them. |
| 1536 | Tomb of Sultan Sanjar, 37.664224, 62.163779 | At 1200 a big square tomb with a gallery round the top and a blue dome. From 1350 a bare brown dome and broken arches. From 1974 the arches are mended. Fly in by the door. |
| 1537 | Minaret of Kutlug Timur, 42.30861, 59.1419 | At 1350 a very tall thin brick minaret with a small wooden top. From 1450 it stands alone and its top is gone. |
| 1538 | Old Nisa, 37.951454, 58.210509 | At 229 BCE nothing yet. At 250 CE to 1974 brown mounds. From 1991 low dug-out walls. For the whole palace use an age between 160 BCE and 224 CE. |
| 1539 | Mausoleum of Khoja Ahmed Yasawi, 43.297711, 68.270941 | From 1450 a huge brick building with a tall raw front, wooden poles in it, blue-tiled sides and back, a big turquoise dome and a small ribbed one. At 1900 to 1950 mud walls round it. Fly in by the front door. |
| 1540 | Rabat-i Malik, 40.1226, 65.1481 | At 1200 a square inn with a front like a row of organ pipes and two round towers. At 1820 to 1950 broken. From 1974 only the gate and low lines of walls. |
| 1541 | Sarazm, 39.50826, 67.45998 | From 3300 to 2000 BCE flat-roofed mud houses round yards and a round wall. Later low humps. From 1991 five metal roofs on posts over the walls. |
| 1542 | Palace of Hulbuk, 37.777764, 69.556727 | At 1026 a walled palace with round towers, a tall gate, two courts and a pool. At 1200 to 1991 brown mounds. At 2026 new brick walls round low ruins. |
| 1543 | Minaret of Jam, 34.396479, 64.515725 | At 1200 a very tall tower with a band of turquoise at the bottom of a gorge, with houses round it. From 1350 it stands alone. |
| 1544 | Sulaiman-Too, 40.5304, 72.786614 | A small house on a sharp rocky peak over the town. From 1526 to 1820 a low old one; from 1857 to 1974 fallen walls; from 1991 a small white-fronted one, with steps and a string of rags. |
| 1545 | Shakpak-Ata, 44.43342, 51.13891 | At 1200 and later a deep arched door in a pale cliff. Fly in: four rooms in a cross, four pillars and a hole for light overhead. From 1991 there are carpets. |
| 1546 | Chorsu Bazaar, 41.326776, 69.235107 | From 1991 a wide low dome with a ring of arches and small domes round it. At 2026 the dome is covered in blue and green tiles. Fly in: rows of stalls. |
| 1547 | Old City of Sana'a, 15.3549, 44.214 | From 1600 a cluster of tall brown brick houses with white icing round every window. From 1974 there are tanks and dishes on the roofs. |
| 1548 | Shibam, 15.926738, 48.625999 | From 1600 a wall with a white gate on the south, and behind it hundreds of close mud towers with white tops. |
| 1549 | Great Mosque of Zabid, 14.19594, 43.312647 | At 1026 a low brown mosque round a court. From 1200 a stout minaret and domes too. From 1526 it is all white. |
| 1550 | Barran Temple, 15.403183, 45.343111 | From 419 BCE to 390 CE a walled court, a stair and six pillars before a hall. From 640 to 1991 sand up to the pillars' waists. At 2026 the court is clear, five pillars whole and one broken. |
| 1551 | Nasseef House, 21.484271, 39.187841 | From 1900 a tall pale house with brown wooden bays, the biggest over the door, and one tree in front. |
| 1552 | Salwa Palace, 24.733841, 46.575671 | At 1776 a group of mud palaces with white points on the walls. From 1820 to 1991 broken walls. At 2026 some have roofs again, and a low modern building stands on the north-east. |
| 1553 | Qasr al-Farid, 26.77399, 37.96121 | From 250 CE a lone rounded rock with a carved front, rough at the foot. Fly in by the door. |
| 1554 | Qaryat al-Faw, 19.7649, 45.161 | At 229 BCE and 250 CE a walled market with seven towers among flat-roofed houses. From 390 to 1991 low mounds. At 2026 dug-out walls. |
| 1555 | Qasr Ibrahim, 25.378937, 49.586751 | From 1600 a big square fort with round corner towers, and in it a white mosque with one great dome. |
| 1556 | Rock Art of Jubbah, 28.009829, 40.929714 | Pale figures on a dark rock at the foot of a hill, looking east: a tall man with a staff, long-horned cattle, ibexes. From 419 BCE camels and letters too. From 1026 they are darker. |
| 1557 | Rock Art of Hima, 18.24864, 44.451102 | Pale figures on a brown cliff looking east: cattle and people with raised arms. From 419 BCE riders, ostriches and lines of letters. From 1026 they are darker. |
| 1558 | Bahla Fort, 22.964619, 57.300769 | At 1200 a long mud wall on a rock with a high block of towers in the south-east. From 1776 two lower palaces as well. At 1929 to 1991 broken. At 2026 whole again. |
| 1559 | Beehive Tombs of Al-Ayn, 23.214576, 56.96215 | From 3000 BCE a row of 19 round stone tombs like beehives on a low ridge. From 250 CE some have fallen. |
| 1560 | Sumhuram, 17.0389, 54.4343 | At 229 BCE to 390 CE a walled town on a hill over a lagoon, with a tall gate on the north. From 520 low broken walls. |
| 1561 | Falaj Daris, 22.972806, 57.549366 | From 520 a straight stream between banks and palms, out of a small dark arch. From 1991 the banks are pale and there are little bridges. |
| 1562 | Tomb of Bibi Maryam, 22.696841, 59.373086 | At 1350 and 1450 a small square tomb with a blue dome. From 1526 the dome is broken. At 2026 poles hold one wall. |
| 1563 | Qal'at al-Bahrain, 26.233417, 50.520199 | From 1600 a huge low fort with arrow-shaped corners. From 1776 to 1974 broken. From 1991 mended. |
| 1564 | Bu Mahir Fort, 26.241258, 50.613534 | At 1857 a square fort by the sea with four round towers. From 1900 to 1974 low stumps. From 1991 one round tower and a row of rooms. |
| 1565 | Royal Mound of A'ali, 26.15941, 50.515686 | At 1720 BCE a round stone tower in two steps with a ring wall. From 1200 BCE a smooth brown hill. From 1900 a trench cuts into it from the west. |
| 1566 | Al Zubarah Fort, 25.976955, 51.045405 | From 1950 a small square fort in the desert, with three round towers and one square one. |
| 1567 | Hili Grand Tomb, 24.292237, 55.793828 | At 2000 BCE a round tomb of pale smooth blocks with two doors. From 1200 BCE a heap of stones. At 2026 whole again, but for its roof. |
| 1568 | Rock Shelter of Jebel Faya, 25.1222, 55.8474 | At 21,000 years ago an empty shelter under a long rock roof. From 6500 to 3500 BCE a fire and skins to sleep on. Then it is empty again. At 2026 a square trench with a white cloth over it. |
| 1569 | Falls of Wadi Wurayah, 25.3959, 56.2691 | From 3000 BCE a small white waterfall into a green pool between dark rocks. |
| 1570 | Aït Benhaddou, 31.047661, -7.129543 | At 1200 to 1600 a brown hill with a small walled keep on top. From 1655 a town of mud houses and towers on its south side. At 1950 and 1974 some are broken. From 1991 whole again. |
| 1571 | Bab Mansour, 33.892557, -5.56457 | From 1776 a great gate with a round arch between two square towers, with a green net of tiles and white columns. |
| 1572 | Hassan Tower, 34.023292, -6.822355 | From 1200 a square red tower over rows of short columns. From 1776 many columns are gone. From 1950 they stand again. From 1974 a small white tomb with a green roof faces the tower. |
| 1573 | Skala du Port, 31.50991, -9.773684 | From 1776 two arms of rampart by the sea, a square tower with four little turrets and a gate with a gable. From 1950 blue boats on the quay. |
| 1574 | Bab el-Okla, 35.57045, -5.36375 | From 1526 a brown wall with a gate and white houses behind. From 1857 the wall is white and the gate has a green frame. |
| 1575 | Cistern of Mazagan, 33.256626, -8.502661 | At 1526 a square castle with four towers. From 1600 its roof has a round hole. Go in: columns stand in still water. |
| 1576 | Ketchaoua Mosque, 36.785091, 3.06076 | At 1655 and 1728 a small white mosque. At 1820 a bigger one with a wide dome. From 1900 two striped towers over steps, with a cross up to 1950. |
| 1577 | Ghardaïa, 32.488656, 3.67454 | At 1200 to 1655 a mosque and a few houses on a bare round hill. From 1728 the whole hill is houses inside a wall. |
| 1578 | Great Mosque of the Beni Hammad, 35.820936, 4.789463 | At 1026 a long hall with a red roof and a square minaret. From 1200 only low walls and the minaret. |
| 1579 | Zaytuna Mosque, 36.797355, 10.17124 | At 940 a hall with a dome and an open court. From 1026 arcades all round and a second, striped dome. From 1450 a thin minaret. From 1655 a white porch on the street. From 1900 a tall square minaret. |
| 1580 | Ribat of Sousse, 35.827654, 10.638744 | From 940 a small square fort with round towers, and a tall thin one on the corner. From 1526 to 1655 the wall's teeth are gone. |
| 1581 | Sidi Bou Saïd, 36.87114, 10.3483 | At 1350 to 1728 a small white tomb on a green cape. From 1776 a white village. From 1929 its doors and window cages are blue. |
| 1582 | Intrepid Museum, 40.764927, -74.000695 | At 1991 a grey aircraft carrier beside a pier on the Hudson, with a submarine and a destroyer across the pier, jets down the port side and four helicopters on deck, one with a rotor at each end. At 2026 the destroyer is gone, a Concorde stands on the pier, a black spy plane and four other helicopters stand forward, and a white tent covers the stern. Fly into the tent from its forward end: the shuttle Enterprise is inside. |
| 1583 | Safranbolu, 41.2445, 32.69286 | At 1728 to 1820 a domed mosque and a few white houses with red roofs. From 1857 many more, their upper floors standing out over the street. |
| 1584 | Eşrefoğlu Mosque, 37.683455, 31.718608 | From 1350 a low stone mosque with a tall carved gate on its corner and one minaret. Go in by the gate: rows of wooden columns. From 1974 the roof is grey and sloping. |
| 1585 | Mehmed Paša Sokolović Bridge, 43.782399, 19.287932 | From 1600 eleven stone arches over the river, a seat in the middle and a ramp that turns at one end. At 1929 and 1950 a gap in the middle. From 1974 whole again. |
| 1586 | Mangalem, Berat, 40.70496, 19.944585 | At 1820 and 1857 rows of white houses with red roofs climb a hill. From 1900 more of them, with more windows, and a small mosque at the foot. |
| 1587 | Gjirokastër Castle, 40.073254, 20.140034 | At 1350 to 1776 a walled castle on half the ridge. From 1820 it is about 500 m long. From 1974 a clock tower, a stage and a small aeroplane. |
| 1588 | Church of St John at Kaneo, 41.111127, 20.788763 | From 1350 a small stone church with an eight-sided tower over the lake. |
| 1589 | Stećci of Radimlja, 43.092083, 17.923846 | At 1450 a few big stones in a field. From 1526 more than a hundred, some shaped like houses, some with a man raising a big hand. |
| 1590 | Kotor Cathedral, 42.424165, 18.771543 | From 1200 a pale church with two square towers under a mountain by the sea. From 1728 the towers are taller, with small domes, and an arch joins them. |
| 1591 | Sopoćani Monastery, 43.118051, 20.37397 | At 1350 to 1655 a pale church with a dome, an open porch and a tall bell tower. From 1728 to 1900 bare walls. From 1929 it is whole again. |
| 1592 | Studenica Monastery, 43.486537, 20.531653 | From 1200 a white church with a red dome inside a round wall. From 1350 a small second church. From 1776 longer lodgings. |
| 1593 | Gračanica Monastery, 42.598456, 21.193446 | From 1350 a church of striped stone and brick with five domes. From 1450 a lower porch in front. |
| 2001 | Grand Mosque of Bursa, 40.18392, 29.061882 | From 1450 a long stone mosque with four rows of five grey domes, one of them pale glass, and two minarets. At 1857 most of the domes are gone. From 1900 they are back. |
| 2002 | The Bailong Elevator, Wulingyuan, 29.351324, 110.461335 | Tall thin pillars at every stop. At 2026 three steel frames with glass cars on the cliff. |
| 2003 | The Welcoming Pine, Huangshan, 30.12459, 118.17035 | From 1350 a small pine on a rock. From 1655 a bigger one and a small hall. From 1991 a rail and a crowd. |
| 2004 | Mount Jianglang, 28.530179, 118.565107 | Three red pillars on a green hill at every stop. From 1026 a temple below. At 2026 a red figure in the air. |
| 2005 | The Stone Forest, Shilin, 24.818, 103.3237 | Grey stones at every stop. From 1526 a fire with a ring of people. From 1974 a pavilion on the tallest stone. |
| 2006 | The Python, Mount Sanqingshan, 28.90882, 118.06465 | A tall bent pillar at every stop. From 1450 a grey stone temple. At 2026 a plank walk on the cliff at its side instead. |
| 2007 | The Jade Maiden, Wuyi, 27.64388, 117.95145 | A tall rock with trees on its head, by a river. Before 1200 dark holes with boats in them. From 1200 one raft and a hall. At 2026 five rafts. |
| 2008 | Guanyin Bridge, Lushan, 29.521467, 116.001642 | From 1026 a stone arch between two banks. From 1526 a small pavilion beside it. |
| 2009 | Nuorilang Waterfall, Jiuzhaigou, 33.251835, 104.24384 | A wide low waterfall at every stop. From 1526 wooden mills and flags. At 2026 a plank walk with people. |
| 2010 | The Golden Summit, Fanjingshan, 27.90997, 108.69175 | A split rock at every stop. From 1450 a hall on each half and a bridge. From 1900 red ribbons and people. |
| 2011 | Tengboche Monastery, Sagarmatha, 27.8358, 86.7642 | From 1929 a white monastery round a court. At 1991 black walls without roofs. At 2026 a gold roof, flags, tents and yaks. |
| 2012 | The Chateau, Lake Louise, 51.41788, -116.21563 | At 1900 one log cabin by a pale green lake. From 1929 a long brick hotel. At 2026 one more wing at an angle, and red canoes. |
| 2013 | The Prince of Wales Hotel, Waterton, 49.0584, -113.9041 | From 1929 a tall brown timber hotel with a green roof. From 1950 a flag and a sheep in front of it. |
| 2014 | Hemkund Sahib, Valley of Flowers, 30.6993, 79.6153 | A lake and a small temple at every stop. At 1950 a tiny hut. From 1974 a six-pointed building. |
| 2015 | The Throne of Norbugang, Yuksom, 27.37004, 88.21709 | At 1655 people in front of four white seats. From 1776 the seats are green and nobody's there. From 1974 white again, with flags. A tall tree behind from 1776. |
| 2016 | The Donkey's Ears, Kinabalu, 6.06979, 116.56589 | Two tall rocks on a bald top until 1991. At 1857 people below them. From 1974 a white rope. At 2026 one rock is broken off. |
| 2017 | Margherita Peak, Rwenzori, 0.38561, 29.87295 | A rock peak with thick ice until 1950, less ice at 1974 and 1991, and a small patch at 2026. From 1929 four people on the ice. |
| 2018 | Hineteawa / Bowen Falls, Milford Sound, -44.6655, 167.9236 | A waterfall in two parts at every stop. From 1350 a canoe. At 1900 to 1950 three huts. From 1974 boats. |
| 2019 | The Kaluts, Lut Desert, 30.62, 57.95 | Long clay ridges in rows at every stop. From 1200 camels between them. At 2026 tents and a fire. |
| 2020 | Deadvlei, Namib Sand Sea, -24.76284, 15.295 | A white pan in red dunes. At 1026 to 1350 green trees and pools. From 1450 black bare trees. From 1991 people. |
| 2021 | The Lagoons, Lençóis Maranhenses, -2.545, -43.04 | White dunes with blue and green lakes at every stop. From 1857 huts and goats. From 1991 people in the water. |
| 2022 | Badain Jaran Temple, 39.80355, 102.42614 | A lake below a tall dune. From 1900 a walled temple with a white dagoba, and camels. From 1991 flags. |
| 2023 | The Dunes, 'Uruq Bani Ma'arid, 19.3639, 45.5983 | Two long red dunes. White oryx between them until 1950, none at 1974 and 1991, and again at 2026. |
| 2024 | The Tree of Ténéré, 17.74427, 10.08285 | One small tree and camels from 1728. At 1950 a well too. From 1974 a metal tree. |
| 2025 | The Lakes of Ounianga, 18.9251, 20.8887 | Dark water between fingers of orange sand, with reeds. Before 2700 BCE cattle, then camels and huts. |
| 2026 | Wadi Al-Hitan, the Valley of the Whales, 29.26417, 30.02092 | Yellow rocks and sand with bones. From 1929 a camp. At 2026 two round domes and a path. |
| 2027 | Cerro Colorado, El Pinacate, 31.917, -113.3008 | A wide ring that's higher on the south, with cactuses in it. At 1974 and 1991 people on its floor. At 2026 people on its edge. |
| 2028 | The Singing Dune, Altyn-Emel, 43.8577, 78.5724 | One tall dune at every stop. From 1728 riders below it. At 2026 people sliding. |
| 2029 | The Maheno, K'gari, -25.26718, 153.23851 | At 1950 two halves of a ship with holes. From 1974 rusty ribs in three pieces. |
| 2030 | Dinosaur Provincial Park, 50.7641, -111.4973 | Striped grey and brown hills at every stop. At 1929 and 1950 a barge with a tent on the river. From 1974 a path, a small cabin and a skeleton. |
| 2031 | The Cliff, Miguasha, 48.10422, -66.3482 | A grey cliff by the sea at every stop. From 1857 people on the beach. From 1991 a museum, stairs and a metal fish. |
| 2032 | The Fossil Cliffs, Joggins, 45.69456, -64.44969 | A sloping striped cliff with stone trees in it. At 1857 people with a hammer. From 1900 a pit and a wharf. At 2026 a museum and a windmill. |
| 2033 | Cape Race Lighthouse, Mistaken Point, 46.658811, -53.073778 | At 1857 and 1900 a thin iron tower. From 1929 a tall white tower with a red top and a wireless hut. |
| 2034 | Vauréal Falls, Anticosti, 49.56043, -62.69316 | A tall waterfall into a round bowl at every stop. From 1900 deer. At 2026 a lookout and people below. |
| 2035 | The Bluff, Riversleigh, -18.999672, 138.691331 | A stepped grey bluff at every stop. At 1991 sacks and tents. At 2026 steps and a sign. |
| 2036 | Mungo Woolshed, Willandra Lakes, -33.72158, 143.02474 | A long pale ridge at every stop. From 1900 a long shed with sheep. From 1991 emus and no sheep. |
| 2037 | Maotianshan, Chengjiang, 24.65917, 102.96647 | A yellow bank in a green hill. At 1991 a heap of slabs. At 2026 a hall over it and a big stone animal. |
| 2038 | Venterskroon, Vredefort Dome, -26.88775, 27.26816 | A ridge at every stop. At 1900 a hotel, tents and an ox wagon. From 1929 the hotel with trees. |
| 2039 | The Cableway, Makhonjwa Mountains, -25.872, 31.093 | Green hills at every stop. From 1950 to 1991 pylons and many buckets. At 2026 fewer buckets. |
| 1594 | Svetitskhoveli Cathedral, 41.842446, 44.72101 | At 520 to 940 a plain long church. At 1200 and 1350 a great church with a very tall pointed dome. At 1450 to 1655 no dome. From 1728 a shorter dome, and from 1820 a wall with eight towers. |
| 1595 | Jvari Monastery, 41.838402, 44.733382 | At 640 to 1200 a stone church with an eight-sided dome on a hill over two rivers, and a small one beside it. From 1350 the small one is broken. |
| 1596 | Gelati Monastery, 42.29466, 42.768046 | At 1200 one big church with a green roof and a long school. From 1350 three more small buildings. From 1776 to 1991 the school has no roof. |
| 1597 | Chazhashi, Ushguli, 42.914834, 43.008377 | From 940 stone towers with a wider top, in a high valley. From 1200 more of them and more houses. |
| 1598 | Haghpat Monastery, 41.093792, 44.711619 | At 1026 and 1200 two dark stone churches. From 1350 a tall bell tower, big halls and a wall. Go into the hall at the west: four columns and a hole in the roof. |
| 1599 | Geghard Monastery, 40.14044, 44.8185 | From 1350 a grey church against a cliff. Go in by the west door of the hall, then through the doors in the cliff: rooms cut in the rock, each with one hole of light. |
| 1600 | Etchmiadzin Cathedral, 40.161843, 44.291103 | At 520 to 1655 a square church with a round end on every side and a dome. From 1728 a red tower at the west and three little red belfries. From 1900 a low building at the back. |
| 1601 | Zvartnots Cathedral, 40.160302, 44.336647 | At 750 a round church in three steps, very tall. From 1026 to 1900 a low hill with stones. From 1929 broken walls and grey columns. |
| 1602 | Maiden Tower, 40.366148, 49.837211 | From 750 a round tower with a long flat beak. From 1200 it is twice as high, with bands of stone. From 1974 a glass lid on top. |
| 1603 | Palace of the Shaki Khans, 41.204415, 47.197594 | From 1820 a long low palace with coloured windows, two tall niches, a wide roof and two big trees. |
| 1604 | Khinalig, 41.1783, 48.128 | From 1200 flat-roofed stone houses on a ridge, one over another. From 1728 many more, down both sides. |
| 1605 | Naryn-Kala, Derbent, 42.052835, 48.274191 | At 520 a low mud wall round a hilltop. From 640 high stone walls with towers. At 1776 and 1820 red roofs inside. From 1857 low ruined rooms and a guardhouse. |
| 1606 | Tomb of Askia, Gao, 16.289378, -0.04485 | From 1526 a stepped hill of mud full of sticks, with a small mosque. From 1974 long low halls on both sides and a wall. |
| 1607 | Grand Mosque of Agadez, 16.974165, 7.988395 | From 1526 a tall thin mud tower with rows of wood through it, over low halls inside a wall. |
| 1608 | Great Mosque of Kong, 9.149187, -4.609438 | From 1776 a square mud mosque with pointed buttresses and two towers. At 1900 broken walls. From 1929 whole again. |
| 1609 | Teli, Cliff of Bandiagara, 14.163, -3.5666 | From 1200 a cliff with round granaries in a hollow. From 1526 square ones too, and a village on the rocks. From 1950 the village is on the flat, under straw hats. |
| 1610 | Royal Court of Tiébélé, 11.095224, -0.963611 | From 1600 painted mud houses, some shaped like an eight, inside a wall. From 1820 more of them. |
| 1611 | Ruins of Loropéni, 10.310196, -3.563001 | From 1200 to 1820 a high square wall with straw roofs inside. From 1857 broken walls and trees. |
| 1612 | Tiwêga Iron Furnaces, 13.087814, -1.1447 | From 1526 to 1728 three clay furnaces with glowing holes. From 1776 three cold ones in a ring of black slag. |
| 1613 | Besease Shrine, Ejisu, 6.726388, -1.444791 | From 1857 four rooms under steep straw roofs round a small yard, red below and white above. |
| 1614 | Royal Palaces of Abomey, 7.186261, 1.988558 | From 1655 long straw halls inside a high red wall. From 1820 more of them, with pictures on the pillars. At 1900 burnt walls. From 1950 tin roofs. |
| 1615 | Koutammakou, 10.06682, 1.134533 | From 1728 four small castles of mud with straw hats on their towers. From 1857 six. |
| 1616 | Chinguetti Mosque, 20.454822, -12.36354 | From 1350 a low stone mosque with a square tower and white eggs on top. From 1857 the houses beside it are open to the sand. |
| 1617 | Gorée Island, 14.6672, -17.3986 | From 1677 a small island with a walled hill and a few straw huts. From 1776 a town of coloured houses, one with a small dark door on the sea. From 1857 a round fort at the north end too. |
| 1618 | Kunta Kinteh Island, 13.31749, -16.36143 | From 1655 a green island with a small star-shaped fort. From 1728 a big house inside it. From 1820 broken walls and baobabs. From 1991 the island is much smaller, with a jetty. |
| 1619 | Fort of São Filipe, Cidade Velha, 14.9161, -23.60188 | From 1600 a big brown fort with stone hats on its corners and tiled houses inside. From 1728 broken walls. Today mended walls with low ones inside. |
| 1620 | Governor's Palace, Grand-Bassam, 5.196145, -3.736923 | From 1900 a cream house on piers with a white veranda all round and two flights of stairs. From 1991 its roof is rusty red. |
| 1621 | Água Izé Hospital, 0.218847, 6.728535 | From 1929 a cream house of two floors with a wide stair and green shutters. From 1991 stained, with ferns growing out of one end. |
| 1622 | Stone Circles of Wassu, 13.6915, -14.8731 | From 940 four rings of red-brown stone pillars and a few huts. From 1350 eleven rings. From 1526 small stones lie on top of the pillars. |
| 1623 | Iwol, Bedik Village, 12.526378, -12.382003 | From 1350 a few round straw houses round a huge baobab on a hill. From 1900 over a hundred of them. |
| 1624 | Dioron Boumak, Saloum Delta, 13.8357, -16.498 | From 520 a pale heap of shells with straw shelters. From 1026 small round mounds all over it. From 1526 baobabs among them. |
| 1625 | Osun-Osogbo Sacred Grove, 7.7557, 4.5522 | From 1728 a low mud shrine and huts among tall trees. From 1974 a hall under three roofs like huge lizards, and a wall that waves. |
| 1626 | Hidi's Palace, Sukur, 10.7344, 13.5727 | From 1600 straw houses inside rings of stone wall, with a paved way up to the gate. From 1776 more of them. |
| 1627 | Diy-Gid-Biy, 10.9015, 13.7933 | From 1450 round stone platforms set against each other, with a great stair and straw huts on top. From 1600 grass on top and fallen stones. |
| 1628 | Stelae of Aksum, 14.132, 38.7192 | From 390 two tall carved stones stand, a third lies broken, among many rough ones. From 1026 only the leaning one stands. From 1950 the second one is gone. Today it stands again, and the leaning one has steel props. |
| 1629 | Stelae of Tiya, 8.4349, 38.6122 | From 1200 a line of flat stones with swords on them, and low graves. From 1600 two in three lie down. From 1991 they stand inside a fence. |
| 1630 | Stelae of Tuto Fela, 6.30072, 38.22822 | From 1200 a low mound crowded with stones with faces. From 1526 some lie down. Today they stand inside a fence. |
| 1631 | Gamole, Konso Town, 5.3364, 37.40734 | From 1600 a straw-roofed town inside two rings of stone wall. From 1820 a third ring, some tin roofs, and terraces outside. |
| 1632 | Melka Kunture, 8.7038, 38.5985 | From 1974 two open digs and three tents. Today four round straw houses and a big straw roof over a dig. |
| 1633 | Lucy's Hill, Hadar, 11.15, 40.6 | In every year a striped bare hill. In 1974 a string grid, sieves and four green tents. From 1991 only a small stone. |
| 1634 | Kibish Cliffs, Lower Omo, 5.3128, 35.9394 | In every year a banded hill. In 1974 a string grid, sieves and five pale tents. From 1991 a heap of stones. |
| 1635 | Cinema Impero, Asmara, 15.33684, 38.94023 | From 1950 a dark red front with three columns of round lights and CINEMA IMPERO in upright letters. |
| 1636 | Jinbar Falls, Simien, 13.2455, 38.07384 | In every year thin white water falls down a cliff in four drops and lands on ledges. |
| 1637 | Fincha Habera Shelter, 7.0144, 39.7241 | In every year a dark hollow under a grey cliff, with giant lobelias before it. The fly can go in. |
| 1638 | Gedi, -3.3099, 40.0171 | From 1450 white houses, a mosque and a palace inside a wall. From 1655 broken walls with trees on them. From 1974 the same walls, tidied, and big trees. |
| 1639 | Kaya Kinondo, -4.395, 39.5453 | From 1600 straw houses in a clearing inside a thick wood. From 1900 no houses. Today a few benches at the edge. |
| 1640 | Thimlich Ohinga, -0.8911, 34.3254 | From 1450 a ring of dry stone with round houses and cattle pens inside. From 1991 only the walls and rings of stones, with tall candle-shaped trees. |
| 1641 | Kasubi Tombs, 0.32913, 32.5533 | From 1900 a huge straw dome with a door on its east side, in a court with a reed fence. Today brick houses with iron roofs join the straw ones. |
| 1642 | Kigali Genocide Memorial, -1.9312, 30.0606 | Only today: a brick house of round halls, pale grave slabs, a dark wall of names, a small flame in a round pool, and a green amphitheatre. |
| 1643 | Kolo Painted Shelter, -4.7245, 35.8339 | From about 3000 BCE a leaning rock with thin red figures on the flat wall under it. From 520 a few white rings too. |
| 1644 | Old Friday Mosque, Moroni, -11.70373, 43.25157 | From 1450 a small white house by the harbour. From 1929 two rows of white arches and a minaret with a green top. |
| 1645 | Royal City of Ambohimanga, -18.76045, 47.5623 | From 1820 a tall black house with crossed horns inside a wooden fence. From 1857 a stone wall. From 1900 two pavilions with glass windows. Today four small tomb houses too. |
| 1646 | Aapravasi Ghat, -20.1586, 57.503 | From 1857 sheds by the quay. From 1900 a stone gateway and steps. From 1950 ruins. Today the steps again, and a white roof over the old floors. |
| 1647 | Le Morne and the Slave Route Monument, -20.4523, 57.3143 | Only today: stone sculptures in a ring near the beach, with the great square mountain behind them. |
| 1648 | Mapungubwe Hill, -22.21148, 29.38813 | From 1220 a flat-topped hill with round straw houses on top and more below. From 1350 only low walls. Today a wooden stair on the side. |
| 1649 | Khami Hill Complex, -20.1462, 28.3766 | From 1450 three stone platforms one over another, with checks and stripes in the walls and straw houses on top. From 1728 broken walls. From 1950 a stone cross lying on a rock. |
| 1650 | Nswatugi Cave, -20.53562, 28.47496 | From 5000 BCE or so a round hollow in a grey hill, with two big shaded giraffes and a row of kudu on the back wall. From 1950 the same, paler. |
| 1651 | Tsodilo Hills, -18.760469, 21.74056 | From 940 a tall reddish cliff with red cattle, a rhino and a giraffe high on it. From 1974 the same, paler. |
| 1652 | Chentcherere Rock Shelter, -14.29, 34.28 | From 390 BCE or so red ladders and rings under a leaning rock. From 1450 fat white creatures over them. From 1974 both, worn. |
| 1653 | Kulumbimbi, Mbanza Kongo, -6.264646, 14.245634 | From 1600 a white church with a straw roof. From 1728 broken walls with trees. Today a tidy ruin with one big arch, on a lawn. |
| 1654 | Robben Island Prison, -33.800331, 18.371867 | From 1974 low grey stone blocks round yards, with fences and towers, on a flat island. Today a small garden in a yard as well. |
| 1655 | Union Buildings, Pretoria, -25.740647, 28.211873 | From 1929 a long curved building with two domed towers, over steep terraces. Today a bronze man with open arms in front. |
| 1656 | Sterkfontein Caves, -26.0165, 27.7343 | From 1900 a hole in a hill with ladders. From 1950 strings in squares. Today a path with rails, and a lit patch of red rock. |
| 1657 | Sibudu Cave, -29.52264, 31.08589 | Before 1000 BCE an empty hollow in a cliff over a river. Then fires and grass beds. Today a dug pit with sandbags. |
| 1658 | Nama Camp, Richtersveld, -28.44, 16.99 | From 520 round huts of reed mats and a thorn pen. Today a few of them with patches of cloth. |
| 1659 | Khomani San Camp, Kalahari, -26.42, 20.56 | From 1026 half-round grass shelters by a fire, on red sand, with a huge birds' nest in a tree. Today the same camp with newer things. |
| 1660 | Chartres Cathedral, 48.447865, 1.487927 | From 1350 a huge grey church with a low north tower. From 1526 two pointed towers that don't match. From 1857 a green roof. Inside, deep blue and red glass. |
| 1661 | Reims Cathedral, 49.253802, 4.033878 | From 1350 a long church without towers. From 1526 two equal towers without spires. From 1929 no roof. From 1950 the roof is back. |
| 1662 | Amiens Cathedral, 49.894581, 2.302113 | From 1350 a very high church with a low front. From 1600 two uneven towers and a thin spire in the middle. |
| 1663 | Bourges Cathedral, 47.082172, 2.39923 | From 1350 a long church without arms and with five front doors. From 1600 the north tower is higher and richer than the south one. |
| 1664 | Strasbourg Cathedral, 48.581856, 7.750979 | From 1350 a pink church without a front tower. From 1450 one very tall open spire. From 1900 a green dome over the middle as well. |
| 1665 | Vézelay Basilica, 47.466385, 3.748536 | From 1200 a long church with striped arches inside. From 1350 one tall front tower and a big wavy window. |
| 1666 | Fontenay Abbey, 47.640174, 4.389235 | From 1200 a plain church beside a square cloister. From 1820 a mill chimney. From 1929 a lawn with small trees. |
| 1667 | Saint-Savin Abbey Church, 46.56479, 0.866003 | From 1200 a tower with a low roof, and a ceiling full of pictures. From 1450 a very tall stone spire. |
| 1668 | Sainte-Foy Church, Conques, 44.599214, 2.398071 | From 1200 a short, high church in a steep valley. From 1526 an eight-sided tower in the middle. Today two pointed front towers and white windows. |
| 1669 | Albi Cathedral, 43.928472, 2.142562 | From 1450 a red brick church like a fort, with a low tower. From 1526 a tall tower and a white porch, and blue and gold inside. From 1900 higher walls. |
| 1670 | Fontainebleau Palace, 48.401984, 2.69837 | From 1655 a stair like a horseshoe before a long front. From 1776 a longer wing on one side. From 1820 a railing at the open end. |
| 1671 | Place Stanislas, Nancy, 48.693758, 6.183134 | From 1776 a pale square with gold gates and a king in the middle. From 1820 a figure with wings. From 1857 a man who points. Today yellow paving with a dark X. |
| 1672 | Caesar's Tower, Provins, 48.561378, 3.290116 | From 1200 a tower, square below and eight-sided above, with four turrets. From 1450 a round wall at its foot. From 1600 a tall pointed roof. |
| 1673 | Saint Joseph's Church, Le Havre, 49.490976, 0.101231 | From 1974 one very tall concrete tower. Inside, coloured glass all the way up. The sea lies to the south and west. |
| 1674 | Place de la Bourse, Bordeaux, 44.841519, -0.569861 | From 1776 two pale palaces, a small one between them, and a statue. From 1820 a tree, from 1857 a column, from 1900 a fountain. Today a wide sheet of water toward the river. |
| 1675 | Monolithic Church, Saint-Émilion, 44.893263, -0.156297 | From 1200 doors in a cliff with a church behind them. From 1526 a tall spire on top of the cliff. Today iron belts round the pillars. |
| 1676 | Hotel Negresco, Nice, 43.69471, 7.258019 | From 1929 a white hotel by the sea with a pink dome on one corner. |
| 1677 | Château du Clos de Vougeot, 47.174802, 4.955114 | From 1200 low barns round a court, among vines. From 1600 a big house with corner towers. |
| 1678 | Pommery Chalk Cellars, Reims, 49.2436, 4.051 | From 250 a stair into white chalk, and rooms like pyramids. From 1900 a red front with two turrets, and walls of green bottles. |
| 1679 | Royal Saltworks, Arc-et-Senans, 47.032875, 5.777804 | From 1820 half a circle of houses round one with pillars, and smoke holes on two long roofs. In 1929 some roofs are gone. Today they are back. |
| 1680 | Fonserannes Locks, Canal du Midi, 43.330685, 3.199895 | From 1728 eight pools going down a hill like stairs, with water falling at each gate. Today white boats. |
| 1681 | Neuf-Brisach, 48.01777, 7.528333 | From 1728 a town with eight sides, all its streets straight, a big square in the middle and pointed earth walls all round. From 1820 a church beside the square. |
| 1682 | Quéribus Castle, 42.8368, 2.621482 | From 1350 a castle in three steps on a high narrow rock. In the keep one round pillar holds up the ceiling. From 1728 the roofs are gone. Today they are back. |
| 1683 | Mulberry Harbour, Arromanches, 49.354646, -0.617204 | From 1950 six broken concrete boxes in the sea off the beach. |
| 1684 | Thiepval Memorial, 50.050554, 2.685674 | From 1950 a very big brick arch with smaller arches on every side, and rows of graves before it: stones on one side, crosses on the other. |
| 1685 | Cordouan Lighthouse, 45.586318, -1.173326 | From 1655 a round tower with a dome on a rock in the sea. From 1820 it is much taller and plain above. |
| 1686 | Slag Heaps of Loos-en-Gohelle, 50.444416, 2.780379 | In 1900 a frame with wheels and two chimneys. In 1929 a taller steel frame. In 1974 two dark hills and a concrete tower. From 1991 the hills are twice as high as the tower, with small trees. |
| 1687 | La Couvertoirade, 43.912348, 3.317049 | From 1200 a tall plain castle and a few houses. From 1450 a wall with round towers and two square gates that the fly can go through. From 1900 the castle is lower. |
| 1688 | Chauvet Cave, 44.388113, 4.416073 | At 21,975 BCE a cave in a cliff with lions, rhinos and horses in black. Later stops have big rocks before the mouth, with a gap over them. From 2026 a steel walk inside. |
| 1694 | Grand-Place, Brussels, 50.846655, 4.352429 | From 1526 a white Town Hall with a tall thin tower, not in its middle, and wooden houses round a square. From 1728 tall stone houses with gold on them. From 1900 the King's House opposite has a small tower. |
| 1695 | Belfry of Bruges, 51.207962, 3.225082 | At 1350 and 1450 a square brick tower with a pointed top over low halls. From 1526 eight more sides and a spire. From 1776 no spire. |
| 1696 | Tournai Cathedral, 50.606464, 3.388875 | From 1200 five towers in a bunch over a long low church. From 1350 the end behind them is as long again and taller. Fly in at the front. |
| 1697 | Belfry of Ghent, 51.05369, 3.725018 | From 1450 a square tower with a wooden top, a gold dragon and a short hall beside it. At 1857 and 1900 a thin iron spire. From 1929 a stone one, and the hall is longer. |
| 1698 | Beguinage, Bruges, 51.201319, 3.222843 | From 1350 a few thatched houses round a lawn. From 1655 white houses with red roofs, tall trees and a brick church. |
| 1699 | Plantin-Moretus House, Antwerp, 51.218499, 4.398006 | At 1600 a row of small houses in front of a garden. From 1655 a closed court with hedges, and presses behind the arches. From 1776 one long pale front. |
| 1700 | Victor Horta's House, Brussels, 50.824191, 4.355392 | From 1929 two narrow stone fronts in a row, with curled iron balconies. |
| 1701 | Stoclet Palace, Brussels, 50.8352, 4.4161 | From 1929 a white house with dark edges and a stepped tower with a green ball at the top. |
| 1702 | Boat Lift Number 1, Canal du Centre, 50.487518, 4.175851 | From 1900 two long iron baths on two thick posts, one up and one down, with a barge in each. Today rust and white boats. The upper canal comes in on a bridge. |
| 1703 | Grand-Hornu, 50.435222, 3.838904 | At 1857 to 1950 a square court and a great oval with chimneys. At 1974 and 1991 the oval has lost most roofs and trees grow in it. Today it is a lawn with roofs all round. |
| 1704 | Flint Mines of Spiennes, 50.419823, 3.982845 | From 3860 BCE white heaps with ropes over holes, and a cut that leads down a slope into the chalk. Black flints lie in rows in the walls. Today a wooden dome stands beside the cut. |
| 1705 | Colony of Wortel, 51.402798, 4.824328 | At 1857 small equal farms along two roads that cross. From 1900 a great closed square of red brick, a big farm, and rows of tall trees. |
| 1706 | Mill Network at Kinderdijk, 51.888265, 4.638022 | At 1776 and 1857 low sluices in a dike. At 1900 two brick steam houses with chimneys. From 1974 three blue screws. Windmills stand along the water behind. |
| 1707 | Van Nelle Factory, Rotterdam, 51.923725, 4.432837 | From 1950 a long white and glass factory in three heights, with glass bridges that slope across the road. |
| 1708 | Rietveld Schröder House, Utrecht, 52.085333, 5.147564 | From 1929 a small white and grey house of loose planes with red, blue and yellow lines, at the end of a brick row. |
| 1709 | Wouda Pumping Station, Lemmer, 52.846226, 5.679967 | From 1929 a long brick hall with tall windows, a lower boiler house and one high chimney. |
| 1710 | De Eenhoorn, Beemster, 52.533305, 4.902942 | From 1776 one great pyramid of thatch with a brick gable on the front. From 1974 a long shed behind it. |
| 1711 | Middelbuurt, Schokland, 52.637265, 5.774074 | At 1857 wooden houses and a church on a mound with water round it. At 1900 only the church and a few houses. From 1950 fields all round. |
| 1712 | Fort Pampus, 52.364813, 5.068956 | At 1900 and 1929 an oval fort in a ditch, with four guns in two turrets. At 1950 and 1974 bare, with empty turrets. Today a pavilion and solar panels. |
| 1713 | Eisinga Planetarium, Franeker, 53.187491, 5.543727 | From 1857 a brick house with a gable on a canal. Go in: the ceiling is blue, with rings and small gold balls. |
| 1714 | The Bock, Luxembourg, 49.611851, 6.137317 | From 1200 a small castle on a tongue of rock. At 1776 and 1857 walls and turrets, with rows of holes in the rock. From 1900 only ruins and the holes. |
| 1715 | Aachen Cathedral, 50.774731, 6.083843 | From 1200 an eight-sided chapel with a pointed roof and a court. At 1526 a tall choir of glass on the east. At 1776 a pleated cap. From 1900 a tower on the west. |
| 1716 | Speyer Cathedral, 49.317224, 8.4424 | From 1200 a long red church with six towers. At 1776 the western half is broken walls. At 1857 whole, with a low front. From 1900 all six towers again, and stripes. |
| 1717 | Worms Synagogue, 49.633637, 8.366324 | At 1350 two plain halls side by side. From 1776 a small round-ended school on the west. At 1950 only heaps and the feet of walls. From 1974 built again. |
| 1718 | King's Hall, Lorsch, 49.653952, 8.568905 | From 1200 a small checked gate with a low roof, and a big church behind it. At 1526 a steep roof. From 1776 only a piece of the church is left. |
| 1719 | Marksburg, Braubach, 50.2719, 7.6491 | At 1350 a keep with a thinner tower on it, inside a wall. At 1526 a chapel tower, a hall and an outer ring with round towers. From 1776 a battery toward the river. |
| 1720 | Augustusburg Palace, Brühl, 50.8286, 6.9085 | From 1776 a yellow palace with three wings and a garden with four round pools. The trees are taller from 1857. |
| 1721 | Maulbronn Monastery, 49.000946, 8.812973 | From 1200 a long church with one thin spire and a cloister on the north. At 1526 a nine-sided well house. From 1776 a half-timbered top on it. |
| 1722 | St George's, Reichenau, 47.689249, 9.082062 | From 1200 a small white church with a square tower. Go in by the west door: eight painted scenes, four on each side. |
| 1723 | Mathildenhöhe, Darmstadt, 49.8766, 8.6676 | At 1900 a small church with gold domes. From 1929 a dark brick tower with five round fingers, white halls and a lily pool. |
| 1724 | Messel Pit, 49.914228, 8.754814 | At 1900 to 1950 three rows of ovens with chimneys. At 1974 a shelter and a deck. Today long concrete walls side by side, and a plate with a small horse. |
| 1725 | Trinkhalle, Baden-Baden, 48.761768, 8.236708 | From 1857 a long hall of sixteen columns with fourteen pictures on its back wall. |
| 1726 | Hohle Fels, Swabian Jura, 48.378997, 9.753877 | From the first date a cave in a wooded rock: a tunnel, then a high hall. From 1900 a dig in the tunnel, with a small ivory figure and a flute. |
| 1727 | Bremen Town Hall, 53.075954, 8.807572 | At 1526 a brick hall with a steep roof, small corner towers and a stone giant before it. From 1776 a pale carved front with one big gable, two small ones and an arcade. |
| 1728 | Holsten Gate, Lübeck, 53.866336, 10.679404 | At 1526 two fat brick towers with pointed roofs and a stepped gable between them. At 1776 a second gate before it. At 1857 alone. From 1900 gold letters over the arch and two lions. |
| 1729 | Old Market, Stralsund, 54.315417, 13.091065 | At 1526 a brick screen with six points and round holes, and a church with two tall spires behind it. At 1776 the screen is white and only one tower has a cap. From 1900 brick again. |
| 1730 | St Michael's, Hildesheim, 52.152857, 9.943393 | From 1200 a white church with two square and four round towers. At 1950 roofless and black inside. From 1974 whole again. |
| 1731 | Chilehaus, Hamburg, 53.548301, 10.001923 | From 1929 a long dark brick building that comes to a sharp point in the east, with three upper floors that step back. |
| 1732 | Schwerin Castle, 53.624506, 11.418658 | At 1776 a red castle round a court on an island. From 1857 many round towers, a gold dome and a horseman in an arch. |
| 1733 | Hedeby, 54.491244, 9.567032 | At 1026 thatched houses, plank roads and a boat. At 1200 black posts. Today seven houses. |
| 1734 | Corvey Abbey, 51.778693, 9.410055 | At 1026 a church front with three towers. From 1200 two pointed towers. From 1776 a long white abbey beside it. |
| 1735 | Castle Hill, Quedlinburg, 51.786069, 11.136904 | From 1200 a church on a walled hill. At 1526 a tall choir on the east. From 1900 two very pointed towers. From 1950 the towers have low roofs. |
| 1736 | Rammelsberg Ore Mill, Goslar, 51.890246, 10.420218 | From 1950 a big works that climbs the hill in steps, with a sloping lift. Today no smoke. |
| 1737 | Fagus Factory, Alfeld, 51.984166, 9.81191 | From 1929 a long glass front between yellow posts, with glass at its corners and a chimney. |
| 1738 | Sanssouci, Potsdam, 52.403777, 13.038441 | At 1776 a low yellow palace with a green dome above six terraces of glass niches, and a still pool. From 1857 a tall jet of water and longer wings. |
| 1739 | Horseshoe Estate, Berlin, 52.448238, 13.448384 | From 1929 a long white and blue row of flats bent like a horseshoe round a pond. |
| 1740 | Goethe's Garden House, Weimar, 50.975999, 11.336694 | At 1600 a bare house among vines. From 1820 white, with roses on a trellis, vegetable beds and a stone ball on a cube. From 1900 lawns. |
| 1741 | Bauhaus, Dessau, 51.839326, 12.227358 | At 1929 a long wall of glass. At 1950 the same wall is white with small windows, and again at 1974. From 1991 glass again. |
| 1742 | Castle Church, Wittenberg, 51.86609, 12.637912 | At 1526 a church with a fat round tower and a green cap, joined to a castle. At 1776 a plainer one. From 1900 a tall tower with a crown of points and a white band of letters. |
| 1743 | Wartburg, Eisenach, 50.966127, 10.306343 | From 1200 a long castle on a rock, with a hall of three rows of arches. From 1350 a second tower in the south. From 1900 a square tower with a gold cross. |
| 1744 | Naumburg Cathedral, 51.15462, 11.803957 | At 1350 a church with two low towers in the east. At 1776 they have green caps. From 1900 two tall pointed towers in the west as well. |
| 1745 | Old Synagogue, Erfurt, 50.978638, 11.029286 | From 1350 a stone gable with its old windows walled up, loading doors cut through them, and sacks. Today five narrow windows and a round one are back. |
| 1746 | Volcano at Wörlitz, 51.842308, 12.430414 | From 1820 an island with a smoking volcano, a villa and a small theatre. At 1991 its top is broken and trees grow on it. Today it smokes again. |
| 1747 | New Castle, Bad Muskau, 51.547656, 14.723061 | From 1655 a plain yellow castle on three sides of a court. From 1900 many carved gables. From 1950 bare walls. Today raspberry red. |
| 1748 | Frohnau Hammer Mill, 50.581661, 12.995339 | From 1728 a mill with a water wheel, three hammers and a half-timbered house beside it. From 1929 a garden with trees. |
| 1749 | Church Hall, Herrnhut, 51.016092, 14.74505 | From 1776 a big white hall with a small bell turret and two side wings. At 1950 bare walls. |
| 1750 | Würzburg Residence, 49.792798, 9.938752 | At 1776 a wide sand-coloured palace with four courts and an iron fence across the front. From 1900 a fountain instead of the fence. At 1950 walls without roofs. From 1974 slate roofs again. |
| 1751 | Old Town Hall, Bamberg, 49.891573, 10.88684 | From 1526 a hall and a gate tower on an island in the river, white with red timbers. From 1776 painted, with a timber house over the water in front. |
| 1752 | Stone Bridge, Regensburg, 49.022631, 12.097133 | At 1200 a long bridge of many arches. At 1350 three towers. At 1655 a wooden part in it. At 1820 one tower. At 1950 planks over two gaps. From 1974 whole. |
| 1753 | Margravial Opera House, Bayreuth, 49.944339, 11.578674 | From 1776 a stone front with four tall columns and eight figures on the roof, and a long slate roof behind. |
| 1754 | Wieskirche, Steingaden, 47.680581, 10.900534 | From 1776 an oval white church with a red roof and a green-capped tower, alone in the meadows. |
| 1755 | Water Towers, Augsburg, 48.359926, 10.903383 | At 1450 a wooden tower by a gate, with a trough on posts. At 1526 two towers. At 1655 three. From 1820 taller ones with rails round their tops, and a brick bridge of double arches. |
| 1756 | Hercules, Kassel, 51.316103, 9.393207 | From 1728 a green giant on a pyramid on an eight-sided castle, and stairs of falling water down the hill. |
| 1757 | Völklingen Ironworks, 49.24899, 6.843947 | At 1900 two small furnaces with smoke. From 1929 six in a row, with eighteen tall stoves and chimneys, all smoking. From 1991 no smoke. |
| 1758 | Hohensalzburg Fortress, 47.7951, 13.0472 | At 1200 one tower and a hall inside a ring wall on a rock over the town. From 1526 a tall white block with four round towers in the middle. From 1728 green bastions on two sides. |
| 1759 | Schönbrunn Palace, Vienna, 48.184911, 16.312281 | At 1728 a pale palace with flat roofs. At 1776 ochre with red-brown roofs, and a yard with two fountains. From 1820 yellow. |
| 1760 | Clock Tower, Graz, 47.07354, 15.437731 | At 1600 and 1655 a white tower with a wooden gallery under the roof and a fortress wall behind; big clocks. From 1728 four of them. From 1820 no wall, but flowers and trees. |
| 1761 | Melk Abbey, 48.2281, 15.3303 | At 1200 a castle with two church towers on a rock over the Danube. From 1776 a very long yellow abbey with a green dome and two green-capped towers over a curved terrace. |
| 1762 | Kalte Rinne Viaduct, Semmering, 47.6571, 15.8057 | From 1857 a curved viaduct with ten arches above and five below, and a steam train on it. From 1974 wires and no train. |
| 1763 | Berne Minster, 46.9472, 7.4513 | At 1526 and until 1857 a church with a short tower under a red lid. From 1900 a tall pointed spire. |
| 1764 | Abbey of St Gall, 47.4233, 9.3765 | At 960 and 1026 a long low church with a round east end. From 1776 a pale church with two green-capped towers and a round middle, and long wings on one side. |
| 1765 | Castelgrande, Bellinzona, 46.193, 9.0225 | At 1350 a ring wall on a rock with one slim tower. From 1526 two towers, and a double wall stepping down to the west. |
| 1766 | Convent of St John, Müstair, 46.62995, 10.44896 | At 960 a church with three round ends, and a square tower with teeth beside it. From 1600 a steeper roof and a second tower on the south. |
| 1767 | Great Fountain, La Chaux-de-Fonds, 47.102907, 6.830629 | From 1900 a green fountain with two bowls and six turtles in a round basin with water, in the middle of a street. |
| 1768 | Marsens Tower, Lavaux, 46.48882, 6.75482 | At 1350 a tower with teeth among walled strips of vines, on a steep slope over the lake. From 1526 a red roof. From 1900 two turrets and a house beside it. |
| 1769 | Pile Dwellings, Unteruhldingen, 47.7255, 9.2275 | From 1929 two reed-roofed houses on posts in the lake, reached by a footbridge. From 2026 twelve. |
| 1770 | Castle Tower, Český Krumlov, 48.812328, 14.31593 | At 1350 to 1526 a plain round tower with teeth in a walled yard. From 1600 a tall pink and green tower with a pillared gallery and green caps, and red-roofed wings. |
| 1771 | Zacharias of Hradec Square, Telč, 49.184362, 15.453085 | At 1526 a row of steep dark roofs, some with wooden fronts. From 1600 arches below and gables of many shapes. From 1728 coloured fronts, a column with a gold top and a fountain. |
| 1772 | Church of St John of Nepomuk, Zelená hora, 49.580145, 15.941955 | From 1728 a church like a five-pointed star with a red-brown roof, on a hill, inside a ring of roofed walks with pointed caps. |
| 1773 | St Barbara's Church, Kutná Hora, 49.944937, 15.2636 | At 1526 half a church under one pointed roof, among thin flying arches. At 1600 and 1655 three tent roofs. From 1728 one long red roof. From 1929 three tents again and a west front. |
| 1774 | Holy Trinity Column, Olomouc, 49.593921, 17.250445 | From 1776 a tall grey stone column on three narrowing floors with many statues and a gold group on top. |
| 1775 | Flower Garden, Kroměříž, 49.297116, 17.380856 | From 1728 a hedged square with a round red-domed house in the middle, flower beds, mazes, two stepped green hills, two ponds and a very long colonnade. |
| 1776 | Holašovice Village, 48.9696, 14.2726 | At 1776 to 1857 log farms round a long green with a pond and a chapel. From 1900 white and pale fronts with curly gables. |
| 1777 | Litomyšl Castle, 49.873442, 16.312989 | From 1600 a square castle with grey and cream checks on the walls, curly gables, red roofs and a yard with arches. |
| 1778 | Villa Tugendhat, Brno, 49.207109, 16.616117 | From 1950 a white flat-roofed house over a sloping garden, one long wall of glass with a golden stone wall behind it. |
| 1779 | St Procopius's Basilica, Třebíč, 49.216899, 15.8735 | At 1350 and 1450 a long stone church with two pointed towers. From 1526 to 1728 the towers are cut down and hay lies in front. From 1776 two towers with red caps. |
| 1780 | Minaret, Lednice, 48.814206, 16.812701 | From 1820 a tall slim tower with three galleries over a square arcade, with small green onion caps, among trees. |
| 1781 | Hop Warehouse, Žatec, 50.324627, 13.545039 | At 1900 to 1991 long red-brick stores with tall chimneys, two of them smoking. From 2026 a steel tower with a green cap in the yard and a small hop garden. |
| 1782 | St Mary's, Kraków, 50.06166, 19.93945 | At 1526 and 1600 a brick church with two unequal towers, the taller one with a ring of small spires round a big one. At 1655 a green cap on the short one. From 1728 a gold crown. From 1776 a small pale porch. |
| 1783 | Royal Castle, Warsaw, 52.24789, 21.01479 | From 1655 a red castle with five wings round a yard and a clock tower with a green spire. From 1776 three pale gabled parts on the river side. At 1950 and 1974 heaps of rubble and one piece of wall. From 1991 the castle again. |
| 1784 | Old Town Hall, Toruń, 53.01052, 18.60437 | At 1450 to 1600 a dark brick square with low roofs and a tower with four turrets. At 1655 a third floor, gables, corner turrets and a tall green spire. From 1776 a low tiled roof on the tower. |
| 1785 | Town Hall, Zamość, 50.717591, 23.252548 | At 1600 a low town hall with a red roof and a short tower. At 1655 to 1728 taller, with a row of curls for a crown and a tower with a green cap. From 1776 a double curved staircase in front. |
| 1786 | Centennial Hall, Wrocław, 51.10688, 17.07731 | From 1929 a grey hall of five rings of windows, each smaller than the one below, with four round halls and four porches. |
| 1787 | Church of Peace, Świdnica, 50.8465, 16.49168 | From 1728 a wide timber-framed church like a cross with brown roofs, among trees and gravestones. |
| 1788 | Kalwaria Zebrzydowska, 49.86009, 19.67182 | At 1655 a small red-roofed church and a square monastery on a hill. From 1728 two green-capped towers and a walled yard in front. |
| 1789 | Memorial at Birkenau, 50.03473, 19.1693 | From 1974 a low row of dark stones on grey paving, with a line of plates in front. |
| 1790 | Silver Mine, Tarnowskie Góry, 50.42544, 18.84969 | At 1820 to 1974 a brick engine house with a smoking chimney and a beam over a shaft. From 1991 a pale house with a steel winding tower, three old engines and a small train on a ring. |
| 1791 | Flint Mines, Krzemionki, 50.9712, 21.4945 | At the stops between 3900 and 1600 BCE white rings of chalk round dark pits, with reed roofs, two huts and small people. Later a wood with shallow dents and a hut. |
| 1792 | Insurance Building, Gdynia, 54.519845, 18.534957 | From 1950 a pale office block with bands of windows, a dark ground floor, two round ends and a flagpole. |
| 1793 | St Michael's, Dębno, 49.466481, 20.212004 | At 1526 and 1600 a brown wooden church with a steep roof and a tower with a tent for a top. From 1655 a wide bell room on the tower and a sharp spire on that. |
| 1794 | St George's, Drohobych, 49.347767, 23.499338 | From 1728 a dark wooden church of three towers with onion domes, and a tall bell tower with a gallery beside it. |
| 1795 | Wooden Church, Hronsek, 48.648967, 19.154834 | From 1728 a wooden church like a cross with windows in two rows and a gold cockerel on one gable, and a small bell tower beside it. |
| 1796 | Wooden Church, Șurdești, 47.596992, 23.764635 | From 1728 a tiny wooden church with a very tall needle of a tower and four small spires at its foot. From 1857 a porch of two floors. |
| 1797 | Town Hall, Bardejov, 49.292656, 21.275766 | From 1526 a pale house with a steep red roof between two stepped gables, a clock, and a knight on the top. |
| 1798 | Spiš Castle, 48.999445, 20.767373 | At 1200 one fat round tower on a rock. At 1350 a slim tower, a palace and a wall round the top. At 1450 to 1776 two walled yards below, with huts. From 1820 a ruin of pale walls round a tower. |
| 1799 | New Castle, Banská Štiavnica, 48.455766, 18.896161 | At 1600 and 1655 a tall white house with two round corners and a small bell turret. From 1728 four round corners. |
| 1800 | Vlkolínec, 49.039296, 19.278497 | At 1776 to 1857 brown log houses round a wooden bell tower. From 1900 the same houses in pink, blue, yellow and white, with a well. |
| 1801 | Korniakt Tower, Lviv, 49.842128, 24.034463 | At 1600 a grey tower of three floors with a green tent. At 1655 a church with three green domes beside it. From 1728 a fourth floor and a green cap with corner spikes. |
| 1802 | Metropolitans' Residence, Chernivtsi, 48.296779, 25.924443 | From 1900 three red brick buildings round a garden, with striped roofs of many colours, a church with green domes and a clock tower. |
| 1803 | Stud Farm, Kladruby nad Labem, 50.057802, 15.485216 | At 1776 and 1820 a long yellow house and a long stable with a ring of horses between. From 1857 stables round two yards, a green clock tower, and white horses with one black one. |
| 1804 | Hollókő, 47.999091, 19.588142 | At 1820 and 1857 one street of white houses with wooden roofs. At 1900 a tiny church with a wooden bell turret at the fork of the street. From 1929 red tiles on all the houses. |
| 1805 | Pannonhalma Archabbey, 47.552703, 17.760969 | At 1350 and 1450 a church with two towers inside a wall. From 1526 a square cloister beside it. From 1857 a tall pale tower with a ring of columns and a green dome, and long yellow wings. |
| 1806 | Cellar Rows, Hercegkút, 48.329146, 21.535572 | At 1776 and 1820 one row of little stone doors in a green bank. From 1857 four rows, one above the other, with a small lookout chapel above. |
| 1807 | Eszterháza, 47.621021, 16.871709 | At 1728 a small hunting lodge. At 1776 a wide yellow palace with a raised middle. From 1820 round wings that close the yard like a horseshoe, with a fountain. |
| 1808 | Nine-arched Bridge, Hortobágy, 47.581794, 21.147654 | At 1728 to 1820 a long wooden bridge on piles. From 1857 a white bridge of nine arches whose walls spread at both ends. |
| 1809 | Fortified Church, Biertan, 46.135189, 24.521467 | At 1526 a tall church inside two walls. At 1600 to 1776 three walls and a shooting gallery round the choir. From 1820 no gallery. |
| 1810 | Clock Tower, Sighișoara, 46.219251, 24.793343 | At 1350 to 1526 a low gate tower. At 1600 and 1655 two more floors and a plain roof. From 1728 a very tall striped roof with four turrets, a balcony and a clock with small figures. |
| 1811 | Voroneț Monastery, 47.517222, 25.864197 | At 1526 a white church with a wide brown roof like a hat. From 1600 blue walls with rows of painted people. |
| 1812 | Hurezi Monastery, 45.16986, 24.007318 | From 1728 a white church with two small towers in a yard with arches on two floors all round. |
| 1813 | Endless Column, Târgu Jiu, 45.037455, 23.285409 | From 1950 a thin golden column like a string of beads on a round lawn. |
| 1814 | Gold Mine, Roșia Montană, 46.307071, 23.133732 | From 200 a dark hole in a bank, small huts and people with baskets. After the Romans left, one hole and trees. At 1776 to 1991 three wooden stamp mills under a water channel. At 2026 one mill and a white house. |
| 1815 | Triple Bridge, Ljubljana, 46.051097, 14.506216 | At 1857 to 1929 one stone bridge with an iron rail. From 1950 three bridges side by side with white balusters and lamps. |
| 1816 | Rila Monastery, 42.133462, 23.340155 | At 1350 to 1776 a tall square tower and a small church. At 1820 arches on every floor all round the yard. From 1857 a striped church with domes too. |
| 1817 | Boyana Church, 42.644645, 23.266198 | At 1026 and 1200 one tiny church. From 1350 a taller one of two floors beside it. From 1857 a third part in front. |
| 1818 | Rock Church of Ivanovo, 43.695, 25.988 | From 1350 a pale cliff with small dark windows high up and ladders. At 2026 a wooden balcony and steps. |
| 1819 | Christ Pantocrator, Nessebar, 42.658706, 27.733333 | From 1350 a church in red and white stripes with rows of arches, a round drum and a belfry. From 1900 the belfry is broken off. |
| 1820 | Simonopetra, Mount Athos, 40.190258, 24.246571 | At 1450 and 1526 a small walled house on top of a rock. From 1600 a tall building with balconies down one side. From 1900 more tall buildings and a row of arches. |
| 1821 | Holy Trinity, Meteora, 39.713302, 21.635745 | At 1526 to 1900 a small monastery on top of a very tall pillar of rock, with a net on a rope. From 1929 steps cut in the rock. |
| 1822 | Rotunda, Thessaloniki, 40.633322, 22.952864 | From 306 a huge round building. After 400 a lower ring round it. From 1600 no ring, and a thin minaret beside it. |
| 1823 | Pantanassa, Mystras, 37.073152, 22.368749 | From 1450 a church with several small domes, pointed arches on its ends and a belfry with open arches. |
| 1824 | Hosios Loukas, 38.395405, 22.746608 | At the stop after 955 one small church. From 1026 a much bigger one with a wide dome touching it, and rows of cells. |
| 1825 | Monastery of St John, Patmos, 37.309074, 26.547637 | From 1200 a grey castle wall with small domes inside. From 1728 a wall of bells on top and white houses close by. |
| 1826 | Asinou Church, 35.046273, 32.973459 | From 1200 a small church like a barn, with a steep roof and a lower porch in front. |
| 1827 | Cathedral of St Lawrence, Trogir, 43.517054, 16.251434 | At 1350 a church with three round ends and no tower. At 1450 to 1600 one floor of a tower. From 1655 a tall tower whose three floors all look different. |
| 1828 | Cathedral of St James, Šibenik, 43.735822, 15.889296 | At 1450 half-built walls with a wooden crane. From 1600 a white church with round stone roofs, a dome, and a row of heads round the back. |
| 1829 | Euphrasian Basilica, Poreč, 45.228618, 13.592885 | At 960 a church, a court with columns and an eight-sided bath in a row. From 1526 a square bell tower behind the bath. |
| 1830 | Stari Grad Plain, 43.1817, 16.63 | At 200 four fields with low walls, small vines and people with a rope. From 960 thick white walls, big olive trees and round stone huts. |
| 1831 | Palace of the Grand Master, Rhodes, 36.445798, 28.224081 | At 1350 to 1776 a castle with two round towers at the gate and a big yard. At 1857 to 1929 broken walls and heaps of stone. From 1950 it is whole again. |
| 1832 | Old Fortress, Corfu, 39.623438, 19.928825 | At 1200 a wall round the top of a rock. From 1600 great sloping walls and houses. From 1857 a church like a Greek temple and a lighthouse. |
| 1833 | Plakida Bridge, Zagori, 39.8617, 20.786333 | At 1728 and 1776 planks on posts. From 1820 three stone arches that go up and down like a caterpillar. |
| 1834 | Ħal Saflieni Hypogeum, 35.869547, 14.506933 | At the stop after 3600 BC a ring of tall stones with a gate and stairs. After 2500 BC a few stumps. From 1929 a pale house with a red spiral on it. |
| 1835 | Ġgantija, Gozo, 36.047291, 14.269067 | At the stop after 3600 BC two temples with round rooms inside one very high wall. After 2500 BC no lintels and lower walls. At 2026 planks to walk on. |
| 1836 | Guaita Tower, San Marino, 43.93523, 12.449274 | At 1200 to 1450 one tower with five corners on a rock. From 1526 two rings of walls and a sloping lid. From 1974 a small chapel and cannons. |
| 1837 | Saint Sophia, Novgorod, 58.522117, 31.276708 | From 1200 a white church with six grey helmets, one of them on a stair tower at the corner. From 1450 the biggest is gold. |
| 1838 | Church on the Nerl, Bogolyubovo, 56.19628, 40.56149 | At 1200 to 1776 a small white church on a hill of stone, with an open walk round it. From 1820 no walk, a green onion and trees. |
| 1839 | Church of the Ascension, Kolomenskoye, 55.66729, 37.67073 | From 1600 a very tall white tent with a net of ribs on it, over rows of round gables. From 1900 green roofs on the walk and the stairs. |
| 1840 | Trinity Lavra of St Sergius, 56.31015, 38.13012 | At 1450 to 1526 one white church, wooden huts and a fence of logs. From 1600 three churches, the biggest with a gold dome and four blue ones. From 1776 a very tall blue and white bell tower. |
| 1841 | Novodevichy Convent, Moscow, 55.72596, 37.55661 | At 1526 to 1655 a white church on a high floor. From 1728 a tall red and white bell tower too, and a gold dome with four dark ones. |
| 1842 | Church of Elijah the Prophet, Yaroslavl, 57.62682, 39.89447 | From 1655 a white church with five green onions, a bell tower and a chapel with tall tents, and covered walks. |
| 1843 | Söyembikä Tower, Kazan, 55.800478, 49.105179 | From 1728 a red tower of seven floors, each smaller than the one below. An eagle at the top, from 1950 a red star, and from 1991 a crescent. |
| 1844 | Trinity Church, Sviyazhsk, 55.770403, 48.659552 | At 1600 to 1728 a church of logs with a tall wooden tent, a log wall and a tower. From 1776 boards on it, a low green roof and trees. |
| 1845 | Mirozhsky Monastery, Pskov, 57.806399, 28.328991 | At 1200 to 1526 a church like a plus sign with a round dome. From 1600 white, with an onion much too big for it. |
| 1846 | Great Mosque, Bolgar, 54.985519, 49.055953 | At 1350 a square hall with a roof and a tower. From 1450 broken walls with thick corners. At 1857 to 1991 the tower is a heap of stones. At 2026 it stands again. |
| 1847 | Engelhardt Observatory, Kazan, 55.8396, 48.81492 | From 1929 a yellow house with a silver dome, a round tower with another and a small house with a third. |
| 1848 | Saint Sophia, Kyiv, 50.45295, 30.5143 | At 1200 to 1450 a pink church with thirteen grey domes. At 1526 and 1600 parts of it have fallen. From 1655 white. From 1728 green roofs, gold tops and a tall blue bell tower. |
| 1849 | Solovetsky Monastery, 65.024689, 35.71034 | At 1450 and 1526 a wooden church like a tent, huts and a log wall. From 1600 a white cathedral on a high floor inside a wall of huge round stones. From 1820 a bell tower and more white houses too. |
| 1850 | Ferapontov Monastery, 59.9566, 38.5677 | At 1526 to 1655 a white church with rows of round gables, and wooden huts. From 1728 a gate with two tents, a bell tower and a small church with a tent. |
| 1851 | Porzhensky Pogost, Kenozero, 61.910197, 38.109486 | From 1820 a church and a bell tower of logs inside a log fence with little roofed gates. From 1950 big trees all round and a gap in the fence. |
| 1852 | Besov Nos, Lake Onega, 61.6823, 36.0427 | At the stop after 3500 BC a red rock by the water with pale figures cut in it: one like a man with a square head, a fish and an otter. From 1450 a cross on the man's arm and pine trees. |
| 1853 | Shulgan-Tash Cave, 53.04442, 57.06389 | At the Ice Age stop after 16,500 BC a white cliff with a huge arch, fires and people. Later nobody. From 1974 a walk of planks and a gate. |
| 1854 | Mir Castle, 53.4511, 26.4729 | At 1526 to 1600 five red towers with white patterns and thick walls. From 1655 a palace inside. At 1820 to 1929 broken walls and towers without hats. From 1950 whole again. |
| 1855 | Nesvizh Castle, 53.2228, 26.6917 | At 1600 to 1728 a white house with four corner towers, two wings and a gate tower, inside earth walls and water. From 1776 yellow, and all joined together. |
| 1856 | Opera, Odesa, 46.4854, 30.7412 | At 1820 and 1857 a white house like a Greek temple. From 1900 a round building with a green dome and two rows of arches. |
| 1857 | Old Observatory, Tartu, 58.37881, 26.720094 | At 1820 a small white house with a round tower. From 1857 a turning top on the tower with a telescope looking out. |
| 1858 | House of the Blackheads, Riga, 56.947257, 24.106653 | At 1350 to 1600 a red house with a gable like stairs. From 1655 a high curly gable with a blue clock and white people on it. At 1950 to 1991 bare marks on the ground. At 2026 whole again. |
| 1859 | Old Bridge, Kuldīga, 56.970085, 21.977616 | From 1900 a long brick bridge with seven arches over the river, with carts on it. From 1929 two arches a little paler, and lamps. |
| 1860 | St Anne's Church, Vilnius, 54.683182, 25.292983 | From 1526 a small red church with three thin spires and curved ribs all over its front. From 1900 a red bell tower beside it. |
| 1861 | Christ's Resurrection Church, Kaunas, 54.902631, 23.916994 | At 1950 white, with a tall tower and a cross. At 1974 and 1991 grey, with no cross, rows of windows and a chimney. At 2026 white again, with people on the roof. |
| 1862 | Kernavė, 54.883255, 24.851845 | At 1350 four steep hills with log walls and houses on top, and a town below. From 1450 green hills with wooden steps. |
| 1863 | Roskilde Cathedral, 55.642629, 12.080422 | At 1350 to 1600 a long red church with two towers that aren't finished. From 1655 two green spires, thin as needles, and chapels with gables. At 1991 a low house with eight sides on the lawn too. |
| 1864 | Kronborg, 56.039011, 12.621718 | At 1450 and 1526 a square brick wall with a house in each corner. From 1600 a pale castle with green roofs and five towers. The fire of 1629 falls between two stops. |
| 1865 | Jelling, 55.757234, 9.418822 | At 1026 two green mounds, a long ship of standing stones and a church of logs. From 1200 a white church. At 2026 white slabs where the stones stood. |
| 1866 | Trelleborg, 55.3942, 11.2653 | At 1026 a round bank with broken posts and fallen roofs in it. From 1950 a green ring with sixteen houses marked in white. The whole fort falls between two stops. |
| 1867 | Eremitage Palace, Dyrehaven, 55.795214, 12.571465 | At 1728 a small house of timber. From 1776 a pale palace on a terrace, with a steep dark roof. Deer at every date. |
| 1868 | Hvalsey Church, 60.828743, -45.781736 | At 1350 a small grey church with a turf roof, and people outside it. From 1450 only its walls and two gables. |
| 1869 | Aasivissuit, 67.0639, -51.4331 | At 1350 to 1929 tents of skins, two rows of piled stones, caribou and people. From 1950 the stones and nobody else. |
| 1870 | Drottningholm Palace, 59.321668, 17.886835 | At 1600 and 1655 a white stone house with four round towers. From 1728 a long yellow palace with a black roof and a green dome at each end. From 1991 a flag on top. |
| 1871 | City Wall, Visby, 57.644691, 18.301036 | At 1350 a low grey wall with a few short towers. From 1450 it's nearly twice as high, with tall towers and a red roof on the gate. |
| 1872 | Skogskyrkogården, Stockholm, 59.275686, 18.099936 | At 1929 pine trees with graves between them. From 1950 a big dark cross, a hall of square pillars with a hole in its roof, a pond with lilies and a green hill with trees on top. |
| 1873 | Great Square, Karlskrona, 56.160826, 15.587102 | At 1728 a round church with a dome, and beside it only walls and scaffolding. From 1776 a long yellow church with two towers there. |
| 1874 | Engelsberg Ironworks, 59.967055, 16.01006 | At 1728 and 1776 a square stone furnace and a hut by a stream. From 1820 a dark timber house with a stack through its roof, and a yellow manor. From 1929 the fire is out. |
| 1875 | Gammelstad Church Town, 65.64572, 22.028235 | At 1526 a big pale church and a few log huts. From 1857 rows and rows of small red houses, and a white bell tower. |
| 1876 | Grimeton Radio Station, 57.107381, 12.392736 | From 1929 six tall steel masts in a line, each with its arms out, with wires from one to the next and a yellow house at one end. |
| 1877 | Erik-Anders, Hälsingland, 61.272457, 16.993265 | At 1857 and 1900 a tall yellow wooden house among log barns. From 1929 everything is red, with one very big barn. |
| 1878 | Birka, 59.334117, 17.544643 | At 750 a crowded town of reed roofs with ships beside it and a fort on the hill. At 1026 only green humps. From 1857 a stone cross on the hill. |
| 1879 | Eketorp, 56.295547, 16.48607 | At 640 a round stone wall full of small houses. At 1200 two walls. At 1350 to 1974 a ring of fallen stones with sheep in it. From 1991 the wall stands again, with some of the houses. |
| 1880 | Bryggen, Bergen, 60.397449, 5.323008 | At 1450 to 1655 nine rows of dark wooden houses with cranes and heaps of dried fish in front. From 1728 painted gables, red, white and yellow. At 1974 a hole with diggers in it where four of them were. From 1991 all nine again. |
| 1881 | Urnes Stave Church, 61.298115, 7.322609 | From 1200 a small dark church of upright planks with a second roof on top of the first, and a carved door on its north side. From 1728 a longer choir, two windows and a little bell tower. |
| 1882 | Røros, 62.577371, 11.387785 | At 1655 to 1776 a dark wooden church with a spire. From 1820 a big white one with eight sides, among log houses with grass on top and black heaps. |
| 1883 | Vemork, Rjukan, 59.871123, 8.491346 | From 1929 a long stone hall with eleven pipes coming down the hill behind it, and a tall pale block in front. From 1991 the block's gone and there's a low house on its floor. |
| 1884 | Rock Art of Alta, 69.946945, 23.187771 | Before 500 BCE people by smooth sloping rocks with pale pictures, a boat and two tents. From 500 BCE only rocks and birches. From 1991 red pictures and a wooden walk. |
| 1885 | Nes, Vega, 65.70688, 11.9345 | At 960 to 1857 turf houses and seven small stone boxes. From 1900 painted houses, boathouses on posts, and fourteen stone boxes with a duck in each. |
| 1886 | Church of the Holy Cross, Rauma, 61.129626, 21.512284 | At 1526 a grey stone church with brick gables and wooden rooms beside it. From 1820 a tower with a white top. |
| 1887 | Petäjävesi Old Church, 62.25007, 25.18364 | At 1776 a cross of logs with steep roofs. From 1857 a bell tower on its west end. |
| 1888 | Verla Mill, 61.062236, 26.640683 | At 1900 to 1950 a red brick mill with stepped gables by a river, with smoke and logs. From 1974 no smoke and no logs. |
| 1889 | Sammallahdenmäki, 61.1206, 21.7775 | Before 500 BCE pale heaps of stones with people carrying more. From 500 BCE grey heaps among pines, one of them square and flat. |
| 1890 | Paimio Sanatorium, 60.464736, 22.735363 | At 1950 a long white block with a wing of open balconies and beds on them. From 1974 the balconies have glass. |
| 1891 | Þingvellir, 64.25855, -21.123 | At 960 to 1776 a crowd below a black cliff, with a man on a green mound and cloth roofs on the booths. At 1820 sheep. From 1900 a small white church. From 1950 a farmhouse with five gables and a flag. |
| 1892 | Puebla Cathedral, 19.04288, -98.198371 | At 1655 a grey church with yellow domes and two stumps. At 1728 one tower, with bells. From 1776 two towers, the second without bells. From 1900 a fence with statues. |
| 1893 | Basilica of Guanajuato, 21.016514, -101.253376 | At 1728 a pale church with one tower. From 1820 yellow, with a clock on the left tower and a taller carved one on the right. |
| 1894 | Morelia Cathedral, 19.702291, -101.1923 | At 1728 pink walls with scaffolding and a crane. From 1776 two tall pink towers and domes with blue tiles, with the front to the north. |
| 1895 | Zacatecas Cathedral, 22.775583, -102.572146 | From 1776 a pink church with one tower and a front with carving all over it. From 1929 two towers and a clock. |
| 1896 | Aqueduct of Querétaro, 20.595387, -100.374136 | From 1776 a very long line of tall pink arches with water along the top. |
| 1897 | Land Gate, Campeche, 19.841363, -90.536032 | From 1776 a wall with teeth, a white gatehouse with a bell, and a pointed fort at the end. From 1900 the wall stops short on one side. |
| 1898 | Plaza Zaragoza, Tlacotalpan, 18.612275, -95.661327 | At 1820 one coral-coloured church, palms and huts. From 1857 a white and blue church too, and a bandstand in a white square. |
| 1899 | Parroquia, San Miguel de Allende, 20.913352, -100.743762 | At 1728 a plain church with one tower. At 1776 to 1857 two. From 1900 a pink front with pointed arches and a spire in the middle. |
| 1900 | Mission of Jalpan, 21.216704, -99.473923 | From 1776 an ochre and yellow church with a crowded front and a yard, faded at first. From 1991 bright, with a clock. |
| 1901 | Friary of Huejotzingo, 19.158812, -98.404725 | From 1600 a white church like a fort, a huge yard with a chapel in each corner, and a crowd. From 2026 red walls and trees. |
| 1902 | Manaca Iznaga, 21.8517, -79.898494 | From 1820 a tall thin tower in seven steps, a house with arches, a row of huts and sugar cane. From 1900 the tower, the house and palms. |
| 1903 | Morro of Santiago de Cuba, 19.968519, -75.870188 | At 1655 a fort on a headland with one terrace below it. At 1728 to 1950 three terraces down the cliff with guns. From 1974 the same with a flag and visitors. |
| 1904 | Parque José Martí, Cienfuegos, 22.145993, -80.453058 | From 1900 a long garden with palms and a church with two unequal towers. At 1929 and later also a white arch, a statue, a red bandstand and a house with a blue tower. |
| 1905 | San Juan de Dios, Camagüey, 21.375997, -77.917645 | At 1776 and 1820 a yellow hospital round a yard with a small bell wall. From 1857 a tower over the church door. Fat clay jars. |
| 1906 | Cafetal La Isabelica, 20.005708, -75.617899 | At 1820 and 1857 a stone house with a bridge, and drying floors with red and brown coffee. At 1900 to 1950 burnt walls. From 1974 the house again, and empty floors. |
| 1907 | Mogote, Viñales, 22.6194, -83.7433 | From 1820 a hill with straight sides, red fields and pointed barns. From 1974 a painting with two dinosaurs and a snail on it. |
| 1908 | Cathedral of Santo Domingo, 18.472995, -69.883972 | From 1600 a long gold-coloured church with two arches side by side in front and a stump for a tower. At 1600 tents and a flag. From 1900 a statue and trees in the square. |
| 1909 | El Morro, San Juan, 18.470864, -66.124286 | At 1600 to 1776 one round tower and a row of guns. At 1820 a fort in three big steps. From 1857 a thin lighthouse on it. From 1929 a square brick one, and kites over the grass. |
| 1910 | Customs House, Portobelo, 9.554016, -79.655822 | At 1655 to 1857 a white house on arches, heaps of silver, tents and mules. At 1900 to 1991 bare walls with trees. From 2026 a pink house and three guns. |
| 1911 | San Lorenzo, Chagres, 9.322611, -80.002575 | At 1655 a fort of posts with leaf roofs. At 1728 to 1820 stone walls, a ditch and a bridge. From 1857 the same walls grey and broken. |
| 1912 | Parliament Buildings, Bridgetown, 13.097408, -59.613786 | At 1900 and later two long cream buildings with red roofs and green shutters round a yard, a clock tower and palms. |
| 1913 | Nelson's Dockyard, 17.007877, -61.764741 | At 1820 and 1857 a boat house on fat stone legs over water, a brick store and three big winches. At 1900 to 1950 broken walls. From 1974 the store mended, the legs without a roof, and palms. |
| 1914 | Brimstone Hill, 17.347674, -62.836078 | At 1728 and 1776 a green hill with guns and huts. At 1820 a black star on top of it. At 1857 to 1950 the star broken, with bushes. From 1974 mended. |
| 1915 | Port Royal, 17.935191, -76.842504 | No houses on the spit at 1655. At 1728 roofs and chimneys standing out of the sea. At 1776 to 1900 a brick fort with guns on sand. From 1929 also a small stone house that leans over. |
| 1916 | St Peter's Church, St George's, 32.381583, -64.677511 | At 1655 to 1776 a white stone church with steps up to it and a bell in a tree. From 1820 a square tower. From 2026 the tree lies on the grass. |
| 1917 | Handelskade, Willemstad, 12.106115, -68.9354 | At 1728 and 1776 a row of white gabled houses along water. From 1820 every one another colour. From 1900 a bridge on boats, and from 1974 rainbows of lamps over it. |
| 1918 | Cathedral of Paramaribo, 5.828735, -55.153926 | At 1857 a plain wooden hall with a cross. At 1900 a wooden church with two stumps for towers. From 1929 two tall points, and from 2026 it's yellow. |
| 1919 | Beracha ve Shalom, Jodensavanne, 5.427, -54.9825 | At 1728 and 1776 a brick house with stepped gables in a fenced yard, with houses round it. At 1820 tables and coloured lamps. From 1857 low broken walls between trees. |
| 1920 | San Clemente, Coro, 11.409117, -69.678908 | At 1600 to 1728 a wooden cross and huts. From 1776 a yellow church shaped like a cross and a small barred pavilion. From 2026 it's mended. |
| 1921 | La Compañía, Quito, -0.220758, -78.513868 | At 1655 to 1728 a white hall with no front, and low walls. At 1776 to 1857 a grey carved front, a tall bell tower and a green dome. From 1900 the tower is a stump. |
| 1922 | New Cathedral, Cuenca, -2.897388, -79.005413 | At 1900 to 1974 low brick walls. From 1991 a big brick church with three blue domes and two towers with flat tops. |
| 1923 | Cathedral of Arequipa, -16.398149, -71.536653 | At 1728 to 1820 a white church, end on to the square. At 1857 one long white front with two short towers. From 1900 the towers are taller. |
| 1924 | Cathedral of Sucre, -19.048638, -65.260069 | At 1600 to 1655 a white church with the stump of a tower. From 1728 the tower is whole, with stone people on its corners. At 1776 it has clocks. At 1857 the square's empty again. |
| 1925 | Santa Bárbara, Mompox, 9.236486, -74.420545 | At 1655 and 1728 a thatched house with a cross on it. From 1776 a yellow church with an eight-sided tower and a balcony round it. |
| 1926 | Coffee Farm, Salento, 4.641177, -75.575858 | At 1857 and 1900 a hut in a clearing. From 1929 a red-roofed farm with rows of coffee and mules, and a small house whose roof slides off. |
| 1927 | Ascensor Concepción, Valparaíso, -33.041878, -71.626407 | No stop shows the lift with water. From 1900 two red cars on a steep track between coloured houses. |
| 1928 | San Francisco, Castro, -42.480126, -73.763829 | From 1929 a grey tin church with two points and a dome. From 1991 it's yellow and purple. |
| 1929 | Sewell, -34.08346, -70.383488 | From 1929 coloured blocks up a snowy slope with stairs in the middle. At 1991 some are gone. From 2026 the rest have fresh paint. |
| 1930 | Humberstone, -20.208426, -69.795436 | At 1900 and 1929 tin huts and white heaps in the desert. At 1950 a theatre and a square with trees. At 1974 to 1991 dead trees and holes in the roof. From 2026 green trees again. |
| 1931 | São Francisco, Ouro Preto, -20.386859, -43.502779 | At 1776 low white walls and stones lying about. From 1820 a white church with two round bell towers and a grey carved front. |
| 1932 | The Sé, Olinda, -8.013901, -34.849068 | At 1600 a white church with two towers, and at 1655 burnt walls. From 1728 it's white again. At 1929 to 1974 it has a grey pointed front. From 1991 it's white, with two paper giants outside. |
| 1933 | Lacerda Elevator, Salvador, -12.974227, -38.51322 | At 1900 and 1929 one red brick tower with a bridge to the cliff. From 1950 a smooth pale one with two shafts. |
| 1934 | Bom Jesus, Congonhas, -20.508094, -43.860738 | At 1776 a white church by itself. At 1820 and 1857 twelve stone prophets stand on its yard. From 1900 six little chapels go down the hill. |
| 1935 | Tiled Street, São Luís, -2.528854, -44.305178 | At 1820 a white street. At 1857 to 1950 blue, green and yellow tiles. At 1974 and 1991 holes in the roofs and gaps in the tiles. From 2026 it's mended. |
| 1936 | Casa da Glória, Diamantina, -18.241124, -43.598508 | At 1820 and 1857 one house, with a garden over the road. From 1900 two houses with a blue covered bridge between them. From 1991 there are rocks outside. |
| 1937 | Cora Coralina's House, Goiás, -15.932251, -50.140219 | At 1820 to 1950 a low white house by a bridge, with people panning. At 1974 and 1991 sweets on the sill. From 2026 a figure at the window. |
| 1938 | São Francisco Square, São Cristóvão, -11.013705, -37.205378 | At 1655 a square marked out with string, and huts. From 1728 a convent at the top and houses down both sides. |
| 1939 | São Francisco, Pampulha, -19.858328, -43.978993 | At 1950 blue wavy vaults with a bar over the door. From 1974 the door is open. |
| 1940 | Valongo Wharf, Rio de Janeiro, -22.897161, -43.187488 | No stop shows the wharf at work. From 2026 old paving in a pit with a rail round it, and a column. |
| 1941 | Teatro Amazonas, Manaus, -3.130269, -60.023398 | At 1900 to 1950 pink, with a dome in green, yellow and blue. At 1974 it's grey. From 1991 it's pink again. |
| 1942 | Sítio Burle Marx, Rio de Janeiro, -23.023192, -43.545124 | At 1728 to 1929 a white chapel and bushes. At 1950 and 1974 a house and small plants in blobs. From 1991 the beds are full, and there are stones in the pond. |
| 1943 | São Miguel das Missões, -28.548079, -54.555624 | At 1776 a white church with a porch and a tower. At 1820 and 1857 roofless red walls. At 1900 and 1929 trees grow in it and the porch is gone. From 1950 it's tidy. |
| 1944 | Trinidad, Paraguay, -27.132037, -55.702003 | At 1776 a church with a red dome. At 1820 to 1974 broken walls with trees in. From 1991 the blocks lie in heaps. The angels are inside, at the far end. |
| 1945 | Mission of Concepción, -16.135575, -62.022927 | At 1776 and 1820 a big low roof on carved posts, with a wooden bell tower and people playing. At 1857 to 1974 it's brown and propped up. From 1991 it's bright again. |
| 1946 | La Compañía, Córdoba, -31.417892, -64.186776 | At 1655 low walls with wooden ribs. From 1728 a bare stone church with two pointed towers. At 1776 to 1991 its door is barred. From 2026 people sit outside. |
| 1947 | City Gate, Colonia del Sacramento, -34.473014, -57.850496 | At 1776 a long wall with a gate, a drawbridge and guns. At 1820 to 1950 stones in the grass. From 1974 the gate's back. |
| 1948 | Anglo Works, Fray Bentos, -33.117018, -58.33242 | At 1900 brick sheds, a chimney and cows. At 1929 to 1974 a big white cold store too. At 1991 it's brown and the smoke has stopped. From 2026 there are people and one cow. |
| 1949 | Cristo Obrero, Atlántida, -34.743938, -55.766359 | At 1974 and 1991 a wavy brick church with a tower full of holes. From 2026 the trees are bigger. |
| 1950 | ESMA Museum and Site of Memory, -34.536655, -58.465278 | No stop before 2026 shows it. From 2026 a white building with red roofs and a wall of glass with faces. |
| 1951 | Santa Rita, Paraty, -23.220543, -44.713221 | At 1728 to 1857 a white church with red doors, and mules. At 1900 to 1974 weeds and an old boat. From 1991 the sea is in the street. |
| 1952 | Château Frontenac, Québec, 46.811856, -71.205425 | At 1820 and 1857 a long plain house. At 1900 a brick horseshoe with green roofs and a round tower. From 1929 a very tall tower in the middle. |
| 1953 | St John's, Lunenburg, 44.378122, -64.311134 | At 1776 and 1820 a plain white box. At 1857 it has a tower with points. From 1900 it's black and white with pointed windows. |
| 1954 | L'Anse aux Meadows, 51.596372, -55.533384 | At 1026 three turf halls with smoke, and two boats. At 1200 to 1974 low bumps in the grass. From 1991 one hall and two huts inside a fence. |
| 1955 | Whaling Station, Red Bay, 51.725638, -56.428901 | At 1600 two rows of smoking ovens under tiled roofs, barrels and a ship. At 1655 to 1974 burnt stones, tiles and graves. From 1991 a path of planks. |
| 1956 | Grand-Pré, Nova Scotia, 45.109896, -64.312247 | At 1728 a church, houses and haystacks. At 1776 to 1900 burnt walls, chimneys and willows. From 1929 a stone church with a point, and a statue with flowers round it. |
| 1957 | SGang Gwaay, Haida Gwaii, 52.098005, -131.217008 | At 1820 and 1857 seven houses, poles and canoes. At 1900 to 1974 grey beams and leaning poles. From 1991 moss, a line of shells and two people. |
| 1958 | Head-Smashed-In Buffalo Jump, 49.705285, -113.653278 | From 3500 BCE to 1820 buffalo running at the edge and tents below. At 1857 to 1974 only the stone heaps. From 1991 a museum in steps in the hill. |
| 1959 | Dawson City Riverfront, 64.063142, -139.435003 | At 1728 to 1857 racks of red fish. At 1900 tents, shops and a crowd. At 1929 and 1950 four leaning shops. From 1974 a white ship with a red wheel. |
| 1960 | Áísínai'pi, Writing-on-Stone, 49.085709, -111.616726 | From 1000 BCE stones with hats on under a cliff. At 1900 police huts and a flag. At 1929 to 1974 burnt walls. From 1991 the huts are back. |
| 1961 | Mission San José, San Antonio, 29.362336, -98.479821 | At 1776 low walls. At 1820 and 1857 a church with a painted tower. At 1900 and 1929 no roof. From 1950 the roof and dome are back. |
| 1962 | Mound City, Ohio, 39.377484, -83.005105 | At the stops from 100 to 450 CE mounds, and houses still to be covered. Until 1857 trees grow on them. At 1900 they're low, in a ploughed field. From 1929 they're green and round again. |
| 1963 | Nandauwas, Nan Madol, 6.842774, 158.332503 | At 1200 to 1600 high black walls in two rings, a tomb and canoes. At 1655 to 1974 palms and bushes, and lower walls. From 1991 fewer trees and one boat. |
| 1964 | Taputapuātea, Ra'iātea, -16.835814, -151.358625 | At 1026 a small wall of pale slabs. At 1600 to 1776 a long one, tall boards and canoes with sails. At 1820 to 1991 trees and fallen slabs. At 2026 the slabs stand and there are palms. |
| 1965 | Sacred Heart, Levuka, -17.682685, 178.834209 | At 1857 no church. At 1900 a wooden church, a stone tower with clocks and a house. At 1929 no house. From 1950 the cross on the tower is red. |
| 1966 | Eretoka, Roi Mata's Island, -17.639783, 168.15374 | At 1600 a crowd in a clearing and five canoes. From 1655 two dark stones, white bits of coral and no people. |
| 1967 | Kuk Swamp, -5.7836, 144.3317 | From 7000 BCE single plants in holes with posts. From 4900 BCE round mounds with bananas. From 2000 BCE square beds and straight ditches. From 1991 three houses too. |
| 1968 | Me'ae Iipona, Puamau, -9.7721, -138.8863 | At 1776 to 1857 five stone people, boards and houses. At 1900 to 1974 bushes and a green floor. From 1991 two of them have a roof. |
| 1969 | The Penitentiary, Port Arthur, -43.147966, 147.850175 | At 1857 a red block with four rows of windows, a clock tower and people in yellow. From 1900 red walls without a roof. From 1991 steel props inside. |
| 1970 | Eel Traps, Budj Bim, -38.066968, 141.827362 | From 4600 BCE two ponds, two channels with baskets and round houses. At 1974 and 1991 dry ground with sheep and a fence. At 2026 the water is back. |
| 1971 | Murujuga, -20.586, 116.8 | From 5000 BCE red heaps of blocks and small fires. Only at 2026 a raised path. |
| 1972 | The Beach, Bikini Atoll, 11.624718, 165.546826 | At 1900 and 1929 thatched houses, a church and canoes. At 1950 posts and a bare floor. At 1974 rows of new houses and palms. At 1991 the houses are empty. At 2026 a long house, a boat and a few people. |
| 1973 | The Big Tree, Victoria Falls, -17.91233, 25.84117 | At 1026 to 1450 a small fat tree. From 1526 a bigger one with elephants. From 1857 a wagon and tents. From 1974 a fence. |
| 1974 | The Walk to the Devil's Throat, Iguazú, -25.69579, -54.437777 | At 1974 a pale walkway on legs. At 1991 broken pieces and rowing boats. At 2026 a steel walkway with a big balcony. |
| 1975 | Hotel das Cataratas, -25.684108, -54.43865 | At 1974 a pink hotel with one wing. From 1991 with two wings and a pool. |
| 1976 | Jimmie Angel's Plane, Auyán-tepui, 5.94, -62.545 | At 1526 to 1929 rocks and red plants. At 1950 a silver plane with its nose down. From 1974 two ruts. |
| 1977 | Yosemite Valley Chapel, 37.74101, -119.59162 | From 1929 a brown chapel with a point, and planks beside it. From 1974 it stands higher and the planks are gone. |
| 1978 | The Three Sisters, Katoomba, -33.73562, 150.31469 | From 8000 BCE three pillars at the end of a cliff. From 1950 a small bridge, a look-out and people. |
| 1979 | Perito Moreno's Ice Bridge, -50.469, -73.033 | From 1929 to 1974 a wall of ice with a tunnel by the shore. At 1991 a gap and loose ice. At 2026 the tunnel again, and three balconies. |
| 1980 | Sermermiut, Ilulissat Icefjord, 69.2035, -51.123 | From 2300 BCE three tents. From 600 BCE two tents and a bear. From 1200 turf houses, dogs and kayaks. At 1857 bumps. At 2026 a path of planks. |
| 1981 | Petit Piton, 13.833972, -61.063918 | A steep green mountain in the sea at every stop. At 1900 a flag on top. At 2026 a yellow rope. |
| 1982 | Gros Piton, 13.81, -61.0656 | A wide green mountain in the sea at every stop. At 1820 two huts halfway up. At 2026 people and a flag on top. |
| 1983 | The Janelão Cave, Peruaçu, -15.1167, -44.2414 | From 9000 BCE a cave with a hole in its roof, and people by a wall with stripes. From 1000 BCE nobody. At 2026 a path with rails. |
| 1984 | Uluru, -25.34486, 131.03252 | One long red rock at every stop. At 1974 and 1991 posts of a chain on its west end and people waiting. At 2026 no chain, and people walking round. |
| 1985 | The Bungle Bungles, Purnululu, -17.4866, 128.3753 | Striped domes at every stop. From 1991 people and a red helicopter. |
| 1986 | The Lena Pillars, 61.14611, 127.58472 | A row of tall pillars by a river. From 1350 a tent and two canoes. At 2026 a white boat and a stair. |
| 1987 | The River Under the Mountain, Puerto Princesa, 10.19894, 118.92568 | Steep green hills with a dark door and a pool. From 1200 one canoe. At 2026 four boats full of people. |
| 1988 | Deer Cave, Mulu, 4.026881, 114.828149 | A huge arch with bats coming out at every stop. Before 1974 deer inside. At 1974 people with a lamp. From 1991 benches and a path. |
| 1989 | Seongsan Ilchulbong, 33.4585, 126.942 | A bowl in the sea. From 1350 joined to the land, with horses in it. From 1950 dark holes at its foot and rows of bamboo. At 2026 stairs full of people. |
| 1990 | The Grand Tsingy, Bemaraha, -19.017582, 44.77451 | A field of grey needles with a crack. At 2026 a hanging bridge. |
| 1991 | Talampaya Canyon, -29.7846, -67.9932 | Two red walls with a tall thin rock between them. From 1026 people by stones. From 1350 guanacos. At 2026 bicycles. |
| 1992 | The North Mound, Rabbitkettle, 61.9425, -127.1811 | A small stepped mound before 1200, then a big one. From 1200 a tent. From 1991 a row of boots. |
| 1993 | Lobster Cove Head Lighthouse, 49.6029, -57.95568 | At 1900 a white tower with a grey rail. At 1929 to 1950 a red rail and washing. From 1974 two red chairs. |
| 1994 | Carlsbad Caverns' Natural Entrance, 32.177108, -104.440988 | A dark hole with bats. At 1929 and 1950 a bucket on a hoist and wooden stairs. From 1974 a fan of stone seats full of people. |
| 1995 | Mammoth Cave's Historic Entrance, 37.187294, -86.103452 | A dark hollow in a wood. At 1820 square tubs. At 1857 a log inn and people with a lamp. From 1950 rails and a sign. |
| 2040 | Fort McHenry, 39.2632, -76.5799 | From 1820 a brick star with five points and a very big flag. From 1857 two-storey barracks and guns outside the walls by the water. From 1900 a few of them are much bigger. |
| 2041 | USS Constellation, 39.28557, -76.61105 | From 1974 a black and white ship with three masts by a pier, with two rows of gun ports. Today one row. |
| 2042 | National Aquarium, 39.285225, -76.608302 | From 1991 a glass pyramid on a pale hall, a grey submarine and a red ship with CHESAPEAKE on its side. Today a second, square glass hall. |
| 2043 | Domino Sugars Refinery, 39.274641, -76.595220 | From 1929 a row of big brick buildings on the south shore. From 1974 the red sign on the roof. |
| 2044 | B&O Railroad Roundhouse, 39.285406, -76.632582 | From 1900 a round brick hall with a slate roof in two steps. |
| 2045 | Phoenix Shot Tower, 39.290729, -76.605474 | From 1857 a round brick tower that narrows toward a top like a castle's. |
| 2046 | Bromo-Seltzer Tower, 39.287667, -76.620623 | In 1929 a blue bottle on a clock tower. From 1950 no bottle; the clocks spell BROMO SELTZER. |
| 2047 | World Trade Center Baltimore, 39.286031, -76.609659 | From 1991 a tower with five equal sides at the edge of the water. |
| 2048 | Seven Foot Knoll Light, 39.283582, -76.605351 | From 1991 a round red house on iron legs at the end of a pier. |
| 2049 | Baltimore City Hall, 39.290879, -76.610694 | From 1900 a pale building with grey roofs and a tall dome with gold ribs. |
| 2050 | Washington Monument, Baltimore, 39.297523, -76.615655 | From 1857 a white column with a man on top, in the middle of a crossing. |
| 2051 | Baltimore Basilica, 39.294414, -76.616112 | In 1857 a grey church with a low dome and two onion towers. From 1900 a porch of columns. |
| 2052 | Enoch Pratt Free Library, 39.294529, -76.617347 | From 1950 a long pale library with tall shop windows and a deep arch for a door, across the street from the Basilica. At the Present a brick annex behind it. |
| 2053 | Maryland Science Center, 39.281318, -76.611896 | In 1991 red brick blocks with square turrets, a round theater and a glass front toward the water. At the Present also a curved glass lobby and three pale metal halls. |
| 2054 | Frederick Douglass-Isaac Myers Maritime Park, 39.279269, -76.596081 | From 1857 a brick warehouse on a wharf. At the Present a longer brick hall beside it, rails that run down into the water with a wooden boat hauled out on them, Black caulkers at work along her sides, and a big bronze head. |
| 2055 | George Peabody Library, 39.29705, -76.61504 | From 1900 a long white marble front with a porch of paired columns, and green copper roofs, one with a skylight. The doors open: past the hall and the reading room, five tiers of pale iron balconies full of books under a glass ceiling. |
| 2056 | St. Michael the Archangel Ukrainian Catholic Church, 39.285735, -76.582615 | From 1991 five gold onion domes on pale round towers, at the south edge of Patterson Park. A bronze bell hangs in a round opening over the arch at the corner. The oak doors open: a blue dome with saints between its windows, a carved gold screen of icons, oak pews and two chandeliers. |
| 2057 | Philpot Street Marine Railway, 39.280056, -76.599753 | Some 330 m west of the maritime park. In 1857 a shipyard round a dock: a two-masted schooner hauled out on rails, Black caulkers with mallets along her sides, sheds, stacked timber, and a capstan. In 1900 the same yard is quiet: an empty cradle, and a brick engine house with a tall chimney. From 1929 the dock is filled in and the yard is gone. |
| 2058 | Patterson Park Boat Lake, 39.28796, -76.58089 | From 1900 a long lake with a stone edge among trees, at the park's west side, and a small wooded island near its north end. Ducks swim and dabble on it, and some rest on the stone edge: mostly black ducks up to 1929 and mostly mallards from 1991, with some wood ducks. |
| 2059 | Mount Vernon Place United Methodist Church, 39.298044, -76.615298 | From 1900, beside the Washington Monument: a church of green stone striped with brown and buff, with a tall stone spire on the corner, a round window in a steep gable, two smaller turrets and green copper on its gables. The three front doors open: galleries of dark wood on thin white columns, a dark timber roof, organ pipes round the rose window, rows of pews, and a pulpit in front of three great arches. From 1991 a blue glass cross hangs over the pulpit. |
| 2110 | Lumphini Park, 13.7309, 100.54139 | From 1929 a green park among the streets, with a great lake round a wooded island, canals leading off it and two ponds. The water stands inside low banks: a strip of earth, then grass. Water monitors lie on them and swim. |
| 2060 | Thonis-Heracleion, 31.31348, 30.12812 | In 630 BCE mud houses and fields on low islands in a lagoon. At 420 and 230 BCE canals between crowded islands, a walled temple with a gate of two towers and three red statues, and a bridge of ten boats. From 26 CE fallen stones and a few houses. From 850 only the sea: under it, 6 m down, temple walls, the statues in pieces, a red shrine and a black ship under blocks. |
| 2061 | Canopus, 31.3147, 30.0892 | At 420 BCE a small town round a mud-brick yard on a spit of land. From 230 BCE a big court with red granite columns round a Greek temple. From 520 CE a church and rows of cells in the court. From 750 the sea: under it a long wall with a paved landing, red shafts and a small black shrine. |
| 2070 | Naica Mine, 27.849031, -105.496085 | From 1900 a yard with a steel headframe at the foot of a bare ridge, and a spade over the door. Inside, from 1929 a cave of white blades. At Present a second one far down, crossed by crystals as thick as tree trunks. |
| 2071 | The Great Pit at Falun, 60.5994, 15.61193 | In 1200 a small pit with windlasses, larger at 1350 and 1600. From 1728 a great round pit in red and yellow rock, with fallen crags and old tunnels' mouths in its walls. |
| 2071 | Creutz shaft, Falun Mine, 60.598456, 15.617033 | From 1857 a red tower, a tall red wheel house and, down the slope to the south, a red winding house, joined by ropes. |
| 2072 | The Big Hole, Kimberley, -28.739095, 24.75849 | In 1900 a huge round hole in town with headgears and engine houses on its rim. From 1929 a green lake at the bottom. At Present a platform reaches out from the west rim. |
| 2073 | Cerro Rico, Potosí, -19.610761, -65.747507 | The mountain is a steep red cone south of the town. In 1600 a hut, hides of ore and a cross over the door. Inside, tall slots held open by timbers. From 1900 rails, and a red horned figure in a niche. |
| 2074 | Zollverein coal mine, shaft XII, 51.486975, 7.043904 | From 1950 red halls round a winding tower like a letter A, and a tall chimney until 1974. At Present orange stairs climb to the washery. |
| 2075 | Llechwedd Slate Caverns, 53.00488, -3.936219 | From 1857 a yard of slates in a hillside. Inside, a rail incline past dark chambers down to a lake. From 1974 coloured lights, and at Present nets across the last chamber. |
| 2094 | Peppy Koala Bottling Works, 40.74709, -73.957313 | In 1950 a long brick plant on the East River with a huge red PEPPY:KOALA in looping script on its roof, and a plain brown bottle beside it. In 1974 the same. In 1991 the bottle has white stripes. At the Present towers and a park. |
| 2095 | Peppy Koala Sign, 40.74756, -73.957704 | At the Present the red sign on eight dark posts in the riverside park, 21 m high, with a koala on the bottle's round label. The fly can go between the letters. |
| 2096 | Long Island Gantries, 40.74478, -73.958755 and 40.744117, -73.959628 | From 1929 two pairs of black steel gantries at the water with LONG ISLAND in red on the river side, and railroad tracks under them. In 1991 no tracks. At the Present railings and granite posts. The fly can go through them. |
| 2097 | Jackie Robinson Pool, 40.8242187, -73.9428267 | 1950: a long blue pool, round at its south end, and a darker diving pool beyond it, behind a brick bathhouse with four round towers. Present: a green roof, yellow kerbs, and a playground of coloured discs where the diving pool was. |
| 2097 | McCarren Park Pool, 40.7201835, -73.9494101 | 1950 and 1974: three pools full. 1991: all three empty, with weeds, and the bathhouse dark red. Present: water on three sides of a beach, and sand in the half-round to the south. |
| 2097 | Astoria Pool, 40.7788711, -73.9226505 | 1950: a white diving tower of three platforms at the end of the diving pool. 1991: that pool is dry. Present: paved over, the tower still there. |
| 2097 | Betsy Head Pool, 40.6629419, -73.9126730 | From 1950 a roof on eight slender arches over the bathhouse. |
| 2097 | Hamilton Fish, Thomas Jefferson, Lyons, Highbridge, Sunset Park, Crotona and Red Hook pools, 40.7197, -73.9805; 40.7933, -73.9359; 40.6373, -74.0742; 40.8424, -73.9334; 40.6472, -74.0026; 40.8399, -73.8981; 40.6727, -74.0039 | None in 1929. In 1950 and 1974 each has a full main pool. In 1991 Hamilton Fish is dry. |
| 2103 | Mausoleum at Halicarnassus, 37.037789, 27.424142 | At 230 BCE, and until 1200, a white tomb on a tall base with rows of statues, columns, a stepped roof with lions, and a chariot with four horses on top. In 1350 and 1450 a broken base under fallen blocks. From 1526 nothing. In 1857 a rock floor inside banks. From 1991 the same with drums, trees and a long roofed gallery. |
| 2104 | Colossus of Rhodes, 36.451223, 28.227925 | At 230 BCE a golden bronze man with a crown of rays on a round white pedestal at the end of a mole, one hand over his eyes. From 26 CE to 640 only his shins stand, and the rest lies green along the mole. From 750 a low ring of stones. From 1526 nothing. |
| 2105 | Hanging Gardens of Babylon, 32.54405, 44.42085 | At 420 and 230 BCE, inside the north-west corner of the city wall and next to the Southern Palace, six terraces of trees round a court with a pool, open toward the Processional Way, with water running down the middle of the back. Arches outside, and three long wooden screws on the west side. At 26 CE mounds of brick. From 250 nothing. |
| 2120 | Buhen Fortress, 21.915046, 31.285464 | From 1929 BCE a square mud-brick fort on the west bank of the Nile. From 1619 BCE a second wall with towers and a dry ditch round it, and quays on the river. From 1339 BCE a small temple with columns inside. From 1026 BCE low broken walls in the sand. At the Present only the lake. |
| 2121 | Saalburg Roman Fort, 50.271529, 8.566661 | At 250 CE a white wall with red lines, four double gates and rows of barracks. The fly can go in by the front gate. From 390 low mossy walls under trees. In 1900 half built again, with scaffolds. From 1929 grey walls with teeth, a hall and two granaries. |
| 2122 | Jiayuguan Fort, 39.80136, 98.21615 | In 1450 a plain earth wall with two gates. From 1526 high towers with three roofs. From 1600 an outer wall and a brick front to the west, where the Great Wall ends against the fort. In 1950 and 1974 the front tower is missing. |
| 2123 | Venetian Arsenal, the gate, 45.434759, 12.350183 | From 1200 two brick towers with teeth either side of the canal, and a wall. From 1526 a white stone gate beside the left tower with a winged lion over it, and a wooden bridge. From 1728 higher towers, a clock, a terrace with statues, and three marble lions to the left and right of it. Boats and the fly can pass between the towers, and the fly can go through the stone gate. |
| 2124 | Venetian Arsenal, the rope walk, 45.433372, 12.353774 | From 1350 a long low hall with timber posts. From 1600 a higher one, 317 m long, with two rows of thick brick pillars, yarn stretched on posts and big wheels. From 1991 white partitions and coloured shapes instead of ropes. The fly can go in at one end and out at the other. |
| 2125 | Venetian Arsenal, the galley sheds, 45.437526, 12.355803 | From 1526 seventeen gabled sheds in a row, open to the dock, with galleys in all states inside. From 1820 the sheds are empty. |
| 2126 | Fort Sumter, 32.75234, -79.87465 | In 1857 a five-sided brick fort on an island in the harbour, with two rows of arches round the yard, guns on top, a long house with a slate roof, and a wharf. From 1900 low brick walls with grass inside, a black block across the middle with two big guns, and a sand spit. From 1950 the guns are gone, visitors stand on the grass, and a pier runs out to the north. |
| 2127 | Selimiye Barracks, 41.008137, 29.015949 | From 1857 four long ranges with red roofs round a parade ground, a tower with a lead cap at each corner, soldiers drawn up in blocks and a red flag with a crescent. The east range has two floors, the others three. In 1857 and 1900 the soldiers wear red hats. |
| 2128 | Fort Knox, the gold depository, 37.883223, -85.965315 | From 1950 a square two-storey granite house on a lawn, a round guard box at each corner, two rings of fence with a gate, and a drive. Through the front door and the thick round-wheeled vault door the fly gets into a lit vault two storeys high, full of gold bars, with a gallery. |
| 2129 | USS Arizona Memorial, Pearl Harbor, 21.364888, -157.950004 | In 1950 two white quays and a small platform with a flag over the sunken battleship. From 1974 a white hall across her hull, high at both ends and low in the middle, with visitors inside and a flag beside it. The fly can go through the hall. |
| 2130 | USS Missouri, Pearl Harbor, 21.362125, -157.953376 | Only at the Present: a grey battleship with wooden decks, three big gun turrets and two funnels, her bow towards the Arizona. |
| 2131 | Area 51, the first hangars, 37.24473, -115.814814 | From 1974 four round-roofed hangars, two on either side of a lane, one open and empty, and KEEP OUT signs. In 1974 a long pointed plane with two fins stands in the lane under a grey-green sheet. The A-12 spy plane itself, from 1962 to 1968, falls between the stops. |
| 2132 | Area 51, Hangar 18, 37.235836, -115.813734 | At 1991 a very big hangar with its doors open and two black F-117s in front. Inside is something round under a sheet that glows a little. At the Present the planes are gone. The sheet is still there. |
| 2133 | Bovington Tank Museum, 50.69479, -2.243635 | From 1950 four brick workshops with open doors and tanks from 1916 on inside. From 1974 a Tiger too. From 1991 two steel halls beside them. At the Present a white curved hall with big tanks in it. Fly in at any open door. |
| 2150 | Dudley Observatory, 42.66739, -73.75607 | At 1857 only, on the hill north of Albany: a buff cross of a building with brown corners, a porch of four columns to the south and a round tower. The doors open: round the pier with the clock, through the library on the left, the Scheutz difference engine stands on a table in the western back room. Its crank and flywheel turn, two pillars slide past each other, and the number wheels roll on from right to left. Two instrument rooms lie east and west of the hall. |
| 2151 | Science Museum, 51.49736, -0.17624 | At Present, on Exhibition Road: a long Portland stone front with twelve giant columns and a grey mansard. The three doors in the middle open into the East Hall, with a red mill engine under a glass vault and three floors of galleries. Fly up to the second floor (level with the turquoise footbridge) and to the back: a passage on the left leads to the violet mathematics gallery. A biplane hangs in the middle, and the green difference engine works on a plinth against the far wall on the left. At 1929 and 1991 the hall is there without the gallery. |
| 344 | American Museum of Natural History, 40.7812, -73.97417 | At Present: a red-brown front on 77th Street with a round tower at each end, a pale arch with four columns on Central Park West, a glass cube with a white sphere in it to the north, and curved pink granite on Columbus Avenue. Fly in up the steps from 77th Street. The way on the right of the foyer opens into a tall shaft: up it are a Tyrannosaurus, a Brontosaurus and a Triceratops. Straight on is a hall of carved poles with a long canoe in the air; the way on its right leads to the blue whale, and the one at its far end to eight elephants and then to the rotunda, where a Barosaurus rears up. Its doors open on Central Park West. The cube has doors of its own on 81st Street. At 1991 the cube is a brick drum with a copper dome. At 1929 only the 77th Street front stands, and the Tyrannosaurus is upright. |
| 356 | Metropolitan Museum of Art, 40.77946, -73.96351 | At Present, on Fifth Avenue at 82nd Street: a long limestone front with three great arches between pairs of columns, wide steps and two fountains. Fly in by the middle doors to a hall under three shallow domes. On the right a long hall of Egyptian statues leads to a sandstone temple and its gate, with water round them, in a hall with a sloping wall of glass on the park. The door behind the temple leads to a glass court with a marble bank in it, then to knights on horseback under banners, then to a hall with a tall iron screen, and back beside the stairs. Up the stairs, on the balcony to the right, past a wall painting of the Buddha, a round gate opens into a Chinese garden. The roof garden, at the south-west corner, is open to the sky. In 1974 only the stairs, the medieval hall and the knights; in 1929 and 1950 no knights. |
| 2170 | Bunratty Castle, 52.69664, -8.81188 | At 1450 a pale new castle with a square tower at each corner, joined by one great arch at each end. From 1655 a lead roof; at 1820 it is empty, at 1900 and 1929 its hall has no roof and ivy climbs it. From 1974 it is whole, with banners out and a yellow inn beside the gate. The restored roof is slate |
| 2171 | Bunratty Folk Park, 52.69782, -8.81209 | From 1974, behind the castle: eleven farmhouses, most of them white and thatched, with dry walls, hay ricks and trees. None at 1950 |
| 2172 | Blarney Castle, 51.92904, -8.57073 | At 1450 a tall grey keep with a slimmer tower stuck to it, on a small rise with a walled yard. At 1776 a white house with pointed windows leans on it; at 1820 that is a burned shell, and from 1900 only a round stair turret is left. The battlements stand out from the wall on brackets, with a gap you can look down through |
| 2173 | Trim Castle, 53.55434, -6.78981 | At 1200 a half-built keep in scaffolding inside a wooden fence. At 1350 a white-topped keep of twenty corners inside a long wall with round towers, and a great hall by the river. At 1526 and 1600 the hall's roof is bare rafters. From 1655 one of the keep's towers and most of the river wall are gone. The Boyne passes about 100 m to the north-east |
| 2174 | The Rock of Cashel, 52.52018, -7.89069 | A crag of pale limestone. At 1200 a round tower and a small sandstone church with twin towers. At 1350 a roofed cathedral stands between them; from 1450 it has a great square tower, and a strong house at its west end. From 1776 no roof: fly in and out at the top. From 1857 half the west tower is down. At 1900 to 1974 a tall cross stands north-east of it, and at Present only its stump. The graves are north of the cathedral |
| 2180 | Crescent Town, 43.69621, -79.29330 | From 1974 three tall brown brick towers with cream balconies round a raised brick square, the middle one the tallest, with low brick blocks at their feet and a hall of shops over the road. South-east of them two more towers and a long block share a garden, and a red roofed walk crosses the avenue to Victoria Park station. At 1900 and 1929 red barns and a silo; at 1950 a big brick house beside them |
| 2181 | Toronto Carpet Factory, 43.63843, -79.42509 | From 1900 a long six-floor red mill with rows of arched windows, lower ranges round a yard, and a tall round stack. A pale metal bridge leaves the mill over Mowat Avenue |
| 2182 | Toy Factory, 43.63912, -79.41893 | From 1929 a U-shaped brick works with a water tank on a steel stand on its roof, and a stack. At Present the stack is gone, glass floors stand on the roof and a glass wing beside it |
| 2183 | Liberty Market, 43.63826, -79.41828 | From 1929 to 1991 two long brick sheds with saw-tooth roofs and one tall stack. At Present no stack, and a street runs between the sheds under red panels on a steel frame, with a sign tower at its east end. Fly down the street |
| 2184 | Central Prison Chapel, 43.63878, -79.41447 | A small brick hall with a hipped roof and round-headed windows, alone since the prison round it came down. The stub at one corner is gone by 1929 |
| 2185 | The Distillery District, 43.65030, -79.35960 | From 1900 red brick works round a brick street, with a round stack, a malt house with a green cupola, a still house with tall windows, a bridge over the street and a long grey stone mill of five floors to the south-west. In 1900 the lake lies just past the mill. At Present trees, red parasols and glass towers beside it. In 1857 only the brick tower of a windmill by the shore, without its sails |
| 503 | City Hall, Toronto, 43.65353, -79.38395 | From 1974 two pale curved towers with ribbed backs, the eastern one taller, their glass fronts facing a white saucer between them, all on a wide two-storey podium. At Present beds of green, yellow and rust on the podium's roof |
| 2187 | Nathan Phillips Square, 43.65247, -79.38385 | South of City Hall at the same height. A pool under three concrete arches, a raised walk on three sides and a curved ramp up to the podium. Fly under the arches, the walk and the ramp. A bronze at the north-west from 1974. At 1991 a small garden with a stone cube in the middle; at Present that cube stands by a pool west of the walk, with a wooden lodge and a stone turtle south of it, and the Toronto Sign stands at the pool |
| 2198 | Lombard Street, 37.80211, -122.41881 | From 1929 eight bends of red brick down a steep block between hedged beds, with stairs up both sides; from 1950 the beds are full of blue, pink, purple and white hydrangeas. At 1900 the block is straight and cobbled, at 1857 an earth track. Fly down the bends from Hyde Street |
| 2261 | Gong Rock, Serengeti, -2.71762, 34.79446 | A heap of round boulders with lions at every stop. From 1857 paintings on one side. At 1991 two rhinos. At 2026 more rhinos. |
| 2262 | Selous's Grave, Beho Beho, -7.67321, 37.95024 | A tall tree and elephants at every stop. From 1929 a flat stone with a plaque. |
| 2263 | The Great Nile Migration, Badingilo, 5.9, 32.1 | A long stream of antelopes at every stop, thinner elephants at 1991. At 2026 tents and a mast beside it. |
| 2264 | Central Island, Lake Turkana, 3.49611, 36.0365 | A dark island with three lakes in it at every stop. From 1950 yellow ground and steam. At 2026 two boats. |
| 2265 | The Geysers, Lake Bogoria, 0.2285, 36.0931 | White jets on a pale shore and pink birds at every stop. At 1900 people with loads. At 2026 the water covers part of the shore. |
| 2266 | Koumbala, Manovo-Gounda St Floris, 8.4996, 21.2577 | A round rock with elephants at every stop. At 1991 an airstrip, huts and a plane. At 2026 roofless huts and few elephants. |
| 2267 | Mare Bali, Pendjari, 11.20434, 1.50602 | A pool full of animals at every stop. At 2026 a hut on legs. |
| 2268 | The Research Station, Comoé, 8.76969, -3.78944 | Tall termite towers at every stop. At 1991 tents. At 2026 white houses and a water tower. |
| 2269 | Simenti, Niokolo-Koba, 13.02636, -13.29349 | A river bend with hippos at every stop. At 1929 and 1950 tents. From 1974 a hotel and round huts. |
| 2270 | The Pelican Island, Djoudj, 16.4178, -16.27 | A small island full of white birds in a channel at every stop. From 1974 a boat. From 1991 a raised edge. |
| 2271 | The Bonobos, Salonga, -2.78357, 20.34929 | Tall forest trees with nests and small dark apes at every stop. At 2026 tents and people looking up. |
| 2272 | The Okapis, Epulu, 1.40263, 28.57718 | Two okapis among trees at every stop. From 1950 a row of pens. At 2026 fewer okapis and bunches of leaves. |
| 2273 | The Elephant School, Garamba, 3.67974, 29.13625 | Tall grass and elephants at every stop. From 1929 a hall, huts and people beside elephants. From 1974 two gateposts and a worn hall. |
| 2274 | Casimir's Bamboo, Kahuzi-Biega, -2.3187, 28.755 | Bamboo and a large gorilla at every stop. At 1974 one person in front of him. From 1991 a small group of people. |
| 2275 | The Gorillas' Clearing, Odzala, 0.7, 14.95 | A round green clearing with gorilla families at every stop. At 2026 one family. |
| 2276 | Bouamir Rock, Dja, 3.19077, 12.81148 | A big bare grey rock in the forest at every stop, with large birds over it. At 2026 roofs on platforms. |
| 2277 | Dzanga Bai, Sangha, 2.956, 16.3655 | A long sandy clearing with a stream and many elephants at every stop. From 1991 a tall wooden platform. |
| 2278 | Mont Brazza, Lopé, -0.11537, 11.58777 | A grassy hill and a crowd of monkeys at every stop. From 1026 carved rocks. From 1991 a small station. |
| 2279 | The Camp at Kongou Falls, Ivindo, 0.29, 12.57 | A small camp in a clearing of the forest at 2026. The falls themselves are the game's own, about 460 m to the south-east. |
| 2280 | The Nut Crackers, Taï, 5.87, -7.33 | Chimpanzees round big roots at every stop. At 2026 string, a square hole and people digging. |
| 2281 | Mount Nimba, 7.62259, -8.40806 | A long steep green ridge at every stop. At 2026 a red cut and drills. |
| 2282 | Tiwai Island, 7.54995, -11.35255 | A wooded island in a river with monkeys at every stop. At 1991 a small station. At 2026 tents under roofs. |
| 2283 | The Delta, Okavango, -19.364, 22.85 | Round wooded islands in dark water and reeds at every stop. From 1776 huts and dugouts. From 1974 tents and white boats. |
| 2284 | Boswell's Tree, Mana Pools, -15.7208, 29.3745 | Spreading trees by a river and an elephant on its back legs at every stop. From 1991 people sitting and canoes. (The poles of 1982 fall between two stops.) |
| 2285 | The Fish Traps, Kosi Bay, -26.8992, 32.8724 | A pale blue-green lake mouth with a sandbank at every stop. From 1350 curling fences. At 2026 the same with boats. |
| 2286 | Otter Point, Cape Maclear, -14.0392, 34.8235 | Big round rocks on a beach and small bright fish at every stop. From 1900 a few graves. At 1950 a white flying boat at a mooring. From 1991 huts and swimmers. |
| 2287 | Chambe, Mount Mulanje, -15.90817, 35.54337 | A big striped grey rock behind dark cedars at every stop. At 1950 a hut and a saw-pit. At 2026 few trees, rows of small ones and runners. |
| 2288 | The Gorillas, Bwindi, -0.9955, 29.6225 | Steep forest with a gorilla family at every stop. At 2026 a line of people with sticks. |
| 2289 | The Canopy Walk, Nyungwe, -2.47525, 29.19532 | A deep wooded valley with black and white monkeys at every stop. Elephants up to 1950, few at 1974 and 1991. At 2026 a long hanging bridge. |
| 2290 | The Golden Bamboo Lemurs, Ranomafana, -21.2541, 47.4218 | A stony river, forest and bamboo with small gold lemurs at every stop. At 1991 a small camp. At 2026 a long house with grass on its roof. |
| 2291 | Half Moon Caye, 17.20545, -87.53409 | A long low wooded island with a sandy end at every stop. From 1857 a white lighthouse. At 1950 and later a frame on top. At 2026 the tower in pieces and a tall metal frame. |
| 2292 | The Canal, Sian Ka'an, 20.0658, -87.5595 | Reeds, mangroves and water at every stop. At 1200 to 1450 a small pale temple and canoes. From 1526 the canal is nearly shut and the temple is broken. At 1991 and 2026 people floating. |
| 2293 | Flamingo, the Everglades, 25.141, -80.9252 | Mangroves and shallow water at every stop. At 1900 houses on legs. At 1974 and 1991 a pink building on columns. At 2026 the same, brighter, with boxes on legs. |
| 2294 | The Albatrosses, Midway, 28.211, -177.377 | Hundreds of white birds at every stop. At 1929 four white houses. At 1950 a hangar, a flying boat and a strip. From 2026 the hangar has holes. |
| 2295 | The Terns, Isla Rasa, 28.8232, -112.982 | A low brown island, white in the middle with birds. At 1950 fewer, with people and baskets. At 1974 and 1991 very few, and a stone house. At 2026 crowded again. |
| 2296 | The Whales, San Ignacio, 26.8235, -113.183 | Whales in a shallow lagoon at every stop, fewest at 1900 to 1950. At 1857 a ship. At 1974 one boat with a whale beside it. At 2026 several boats and small cabins. |
| 2297 | Bárcena, San Benedicto, 19.30841, -110.8068 | Up to 1950 a low grassy island. From 1974 a big grey cone with a crater and a black tongue of lava. |
| 2298 | Darwin's Arch, the Galápagos, 1.672, -91.99072 | A stone arch in the sea up to 1991. At 2026 two pillars. |
| 2299 | Wafer Bay, Cocos Island, 5.544, -87.0575 | A green bay with three waterfalls at every stop. At 1900 a house, a garden and holes. At 1929 to 1974 a ruin. From 1991 green-roofed houses and a hanging bridge. |
| 2300 | Malpelo, 4.0033, -81.6076 | A steep bare rock with birds at every stop. At 2026 huts and a pole with a ladder. |
| 2301 | The Main Camp, Coiba, 7.5032, -81.696 | Palms, a beach and red birds at every stop. From 1929 to 1991 three long sheds. At 2026 they are ruins with trees in them. |
| 2302 | The Peak, Fernando de Noronha, -3.84483, -32.4215 | A leaning grey peak over a beach at every stop. At 1776 and 1820 a small fort. At 1857 to 1974 no trees and rows of huts. From 1991 trees and houses. |
| 2303 | Low Isles, Great Barrier Reef, -16.38406, 145.55981 | A small round island with palms at every stop. From 1900 a white lighthouse with a red cap and three houses. At 1929 tents and a long hut. At 2026 a white boat and parasols. |
| 2304 | Vlamingh Head, Ningaloo, -21.80829, 114.11037 | A red-brown hill by the sea at every stop. From 1929 a white lighthouse on it. At 1950 a wire frame beside it. From 1974 turtles on the beach. |
| 2305 | The Stromatolites, Hamelin Pool, -26.4013, 114.16 | White beach and dark round stones in shallow water at every stop. At 1900 to 1950 a cart in the water and a row of poles. At 1991 a wooden path. At 2026 the path has gaps. |
| 2306 | Amédée Lighthouse, New Caledonia, -22.47738, 166.46798 | A small island with a sandy edge at every stop. From 1900 a very tall white tower. From 1991 a jetty, a boat and parasols. |
| 2307 | Jellyfish Lake, Palau, 7.1612, 134.3762 | A dark green lake with wooded hills all round and orange dots in it at every stop. From 1991 a small dock and swimmers. |
| 2308 | Lake Tegano, East Rennell, -11.742, 160.4327 | A blue lake with wooded islets at every stop. From 1450 five houses on legs. From 1950 three pale aeroplane shapes in the water. At 2026 a white boat over one. |
| 2309 | Kanton, the Phoenix Islands, -2.80813, -171.71447 | A strip of sandy land with sea on both sides at every stop. At 1950 and 1974 a runway, an aeroplane, long red-roofed buildings and a rusty ship. At 1991 and 2026 only the footings, and four houses on legs. |
| 2310 | The Rangers, Tubbataha, 8.8518, 119.9176 | A sandbank covered with birds at every stop. At 1991 a tent and a flag. At 2026 a house on legs in the sea. |
| 2311 | The Tortoises, Aldabra, -9.40216, 46.2065 | Grass, white beach and many tortoises at every stop but 1900 to 1950, when there are few, with houses and shells in rows. From 1974 green-roofed houses. |
| 2312 | Vallée de Mai, -4.3317, 55.7401 | A valley of tall palms with a stream at every stop. At 1900 to 1950 two people at a table. From 1974 a path with people on it. |
| 2313 | Sanganeb Lighthouse, 19.72339, 37.44233 | A shallow reef at every stop. At 1929 and 1950 a red tower of girders. From 1974 a white one. From 1991 boats. |
| 2314 | The Dragon Trees, Socotra, 12.475, 54.02 | Flat-topped trees on pale stone at every stop. Up to 1991 two people by the middle one. At 2026 goats and a small fenced garden. |
| 2315 | Iouik, Banc d'Arguin, 19.8778, -16.3042 | Sand, shallow water and small birds at every stop. From 1526 dark tents and people with a net in the water. At 1900 to 1974 one sailing boat. From 1991 many white sails and small square houses. |
| 2316 | The Turtles of Poilão, Bijagós, 10.8724, -15.7255 | A wooded island with a wide beach full of turtles at every stop. At 2026 three small tents, a roof and a boat. |
| 2317 | The Shekhertek Temple, Sundarbans, 22.117715, 89.548033 | Low trees and a brown creek at every stop. From 1655 a small red temple with a dome in a clearing. From 1776 trees all round it and one on top. At 2026 a raised path and a tower. |
| 2318 | Netidhopani, Sundarbans, 21.91947, 88.74786 | Low trees and a brown river at every stop. From 1600 a tall red temple and huts. From 1776 a heap of bricks with a tree. From 1974 a tower, a pond, a fence of nets and a jetty. |
| 2319 | The Birds of Tiaozini, Yellow Sea, 32.75006, 120.95128 | Grey mud with hundreds of small birds at every stop. At 2026 a wall with a road, and a pond with crowded islands. |
| 2320 | The Mud Sleds, Boseong, 34.8092, 127.4196 | Mud, reeds and a green hill at every stop. From 1728 thatched houses and people on planks. From 1974 blue and red roofs and boats. At 2026 a wooden path with a shelter. |
| 2321 | Lake Ichkeul, 37.13834, 9.69264 | A lake with ducks below a green and grey hill at every stop. From 1350 three tents, horses and buffaloes. From 1776 buffaloes only. From 1991 a stone building with a dome. |
| 2322 | The Fadhloun Mosque, Djerba, 33.82454, 10.95945 | Olive trees on sandy soil at every stop. From 1350 a white mosque with buttresses and a short square tower in a walled yard. |
| 2323 | Atlas Cove, Heard Island, -53.02033, 73.39237 | A black beach with seals and penguins at every stop. At 1857 two low huts and barrels. At 1950 many coloured huts and two masts. From 1974 ruins. At 2026 far more penguins. |
| 2324 | Lusitania Bay, Macquarie Island, -54.72043, 158.84981 | A beach below a steep green hill, covered with king penguins at every stop but 1929 to 1991, when there are few. At 1900 four dark boilers and sheds. From 1929 the boilers are rusty. |
| 2325 | The Loneliest Tree, Campbell Island, -52.55483, 169.13414 | Brown tussock slopes above a dark inlet at every stop. At 1929 a very small tree, sheep and a hut. From 1974 one round dark spruce. |
| 2326 | Port-Jeanne-d'Arc, Kerguelen, -49.55154, 69.82053 | A bare brown shore with birds and seals at every stop. At 1929 houses, pots and three tanks. At 1950 to 1991 most are fallen. At 2026 four houses with rusty roofs stand again. |
| 2327 | The Weather Station, Gough Island, -40.34985, -9.88055 | A green cliff top with white birds at every stop. From 1974 low buildings on stilts, plank paths and a yellow crane. At 2026 red roofs and a helicopter pad. |
| 2328 | Ball's Pyramid, Lord Howe Island, -31.7547, 159.2503 | A very tall thin rock out of the sea at every stop. At 1974 and 1991 climbers and a rope. At 2026 one person by a green bush. |
| 2329 | North Beach, Henderson Island, -24.33891, -128.31987 | A pink-white beach with palms under a wooded cliff at every stop. At 1200 to 1526 four houses and canoes. At 1820 three boats and twenty people. At 2026 the beach is covered with coloured plastic. |
| 2330 | Ushakovskoye, Wrangel Island, 70.97929, -178.48087 | A shore with plates of ice at every stop. Up to 2000 BC mammoths. Then bears and walruses. At 1929 to 1991 a village with smoke stacks and a dog sledge. At 2026 fallen houses and bears between them. |
| 2331 | Puerto Pirámides, Península Valdés, -42.57398, -64.28046 | A bay between pale striped cliffs at every stop. At 1900 carts and heaps of salt. From 1929 a whale's tail stands in the bay. From 1974 orange boats and coloured houses. |
| 2332 | The Five Lakes, Shiretoko, 44.12406, 145.0775 | A lake with woods round it at every stop. At 1929 and 1950 a striped field and a farmhouse. At 1974 the house has fallen. At 1991 rows of very young trees. At 2026 a wooden path on legs. |
| 2333 | Velho Airão, Rio Negro, -1.92818, -61.37923 | A bank of dark water and flooded forest at every stop. From 1728 small huts and a white church. From 1900 big coloured houses, a pier and a steamer. From 1950 fewer people. From 1991 broken walls with trees on them. At 2026 one thatched hut in front. |
| 2334 | The Voltzberg, Suriname, 4.6775, -56.18417 | A high dark dome of bare rock over the trees at every stop, with orange birds at the foot. From 1950 tiny people on top. |
| 2335 | The Painted Rocks, Chiribiquete, 0.52014, -72.8274 | A flat-topped rock with red jaguars on its wall. Up to 1526 ladders and painters. From 1600 nobody. At 1991 an aeroplane. At 2026 neither. |
| 2336 | The Arcoíris Falls, Huanchaca, -13.7802, -60.9457 | A white fall over a cliff with a rainbow at every stop. At 1929 to 1974 a tent and a boat. From 1991 a lookout. |
| 2337 | The Jabiru's Nest, Pantanal, -17.8313, -57.55378 | Pools, caimans and a tree with a huge nest and tall white birds at every stop. From 1900 cows and a farmhouse. From 1991 no cows, a jaguar and a boat. |
| 2338 | The Lit-Up Hills, Emas, -18.1229, -52.9089 | Grass with red-brown termite hills spotted with green lights at every stop. From 1974 a field with straight rows at the side. |
| 2339 | Barra Velha, the Discovery Coast, -16.86483, -39.1428 | A beach with palms at every stop. At 1526 ships off the shore. From 1900 a village. At 1974 and 1991 only four houses. At 2026 round thatched roofs. |
| 2340 | Superagüi, the Gold Monkeys, -25.45744, -48.24711 | A bay with mangroves, parrots and a small gold monkey at every stop. From 1857 a few plastered houses. From 1900 wooden houses, nets and boats. |
| 2341 | El Abuelo, Los Alerces, -42.61047, -71.89044 | A lake shore with forest at every stop. The one tree grows from date to date. From 1929 a notch in its trunk. From 1950 a path and a boat. |
| 2342 | The Swing, Sangay, -1.418696, -78.426419 | A green hilltop with a tree at the edge at every stop. From 1857 cows. From 2026 a small house in the tree and a swing. |
| 2343 | The Crestones, Chirripó, 9.45278, -83.4963 | Grey stone needles on a yellow-green ridge at every stop. At 1929 to 1974 a tent and three people. At 1991 black burnt ground. At 2026 a long low hut. |
| 2344 | La Casona, Santa Rosa, 10.8339, -85.61246 | Dry grass and one very wide tree at every stop. From 1728 a long white house with a red roof and stone walls beside it. At 1857 rows of people with guns, smoke and a flag. From 1900 cows. At 2026 a sign and visitors. |
| 2345 | The Carved Rocks, Río Plátano, 15.63599, -84.915 | A green river with three big flat rocks at every stop. From 1026 pale pictures on them. From 1991 two dugout boats. |
| 2346 | Cana, Darién, 7.75725, -77.683 | Forest below a hill at every stop. At 1600 and 1655 a town of thatched huts with a white church. At 1728 broken walls. At 1900 a steam engine, a mill and a chimney. From 1929 a rusty engine with a tree in it. From 1991 a grass airstrip and a lodge. |
| 2347 | Tilupo, Los Katíos, 7.90139, -77.16817 | One tall thin fall down a green cliff at every stop. At 1950 two huts and rows of bananas. From 1974 three visitors. |
| 2348 | The Painted Snails, Humboldt, 20.51039, -74.67108 | A round bay with mangroves, and nine striped snails on a tree at every stop. Up to 1974 two big black woodpeckers on a dead trunk, at 1991 one. At 2026 none, and a boat. |
| 2349 | The Cabo Cruz Light, Granma, 19.84111, -77.726625 | A rocky shore with a reef at every stop. At 1526 a ship. From 1900 a tall bare stone lighthouse with two houses. From 1991 painted houses. |
| 2350 | The Boiling Lake, Dominica, 15.31833, -61.29448 | A steaming grey lake in a bare yellow basin at every stop. At 1900 no lake, only mud and a spout. From 1991 people on the edge. |
| 2351 | Nanny Town, Blue Mountains, 18.06258, -76.5246 | A steep wooded ridge over a river at every stop. At 1728 a village of huts on top. From 1776 only low walls. At 2026 three people and a row of stones. |
| 2352 | The Butterfly Firs, El Rosario, 19.596, -100.2588 | Dark firs with orange ones in the middle at every stop. At 1900 to 1974 three huts. At 1991 three people. At 2026 a path with a rope, and fewer orange trees. |
| 2363 | The Jōmon Sugi, Yakushima, 30.3608, 130.5319 | One huge lumpy cedar among tall thin ones, with deer, at every stop. At 1655 to 1820 pale stumps. At 1974 and 1991 one person. At 2026 a wooden balcony. |
| 2364 | The Kinsakubaru Forest, Amami, 28.3358, 129.4515 | Tree ferns and one oak with walls for roots at every stop, with black rabbits. At 1991 one rabbit and five mongooses. At 2026 the rabbits again, and three visitors on a path. |
| 2365 | Minamijima, Ogasawara, 27.03832, 142.17591 | A long low island with a blue pond and an arch to the sea at every stop. At 1857 to 1929 a sailing ship. At 1950 and 1974 goats. From 1991 a small boat. |
| 2366 | The Anmon Falls, Shirakami, 40.506, 140.181 | Two white falls one behind the other in a narrow valley of pale-trunked trees at every stop. At 1728 to 1991 a hut and four hunters. At 2026 a plank walkway. |
| 2367 | Wuyipeng, Wolong, 30.994128, 103.159845 | Firs and bamboo on a slope, with four pandas, at every stop. At 1991 three huts and an aerial. At 2026 the huts are ruins. |
| 2368 | Dalongtan, Shennongjia, 31.4944, 110.30192 | Golden monkeys in two bare trees by a stream at every stop. At 1991 tents and many people. At 2026 two houses. |
| 2369 | The Tree Top Walk, Lamington, -28.23273, 153.13749 | Tall forest with one enormous fig at every stop. From 1929 a clearing with houses. From 1991 rope bridges high in the trees. |
| 2370 | The Barron Falls, Kuranda, -16.83387, 145.64369 | A wide brown rock face with white water down it at every stop: broad to 1929, one thin stream from 1950. From 1900 a train on a shelf. At 2026 a cableway over the top. |
| 2371 | Dove Lake and Cradle Mountain, -41.6548, 145.95966 | A dark lake under a mountain with two horns at every stop. To 1929 striped animals on the shore, and at 1929 a wooden house. From 1950 a small boatshed. From 1991 a path and visitors. |
| 2372 | Ubirr, Kakadu, -12.4083, 132.9549 | A layered orange rock beside a flat green marsh with white geese at every stop. At 1900 to 1974 buffaloes and three shelters. From 1991 people sitting on the top. |
| 2373 | The Shaman Rock, Baikal, 53.2036, 107.3405 | Two pointed orange and white rocks joined to a shore by a narrow neck at every stop, with a dark cave in the nearer one. At 1728 three round tents. At 2026 eleven striped posts. |
| 2374 | The Ukok Plateau, Altai, 49.29972, 87.56278 | A grass plain under snowy hills at every stop. After 450 BCE a small log house and six horses with red cloths and horns. Later a low heap of stones with a row of standing ones. At 2026 the heap is a ring. |
| 2375 | Tsugeer Els, Uvs Nuur, 50.0947, 95.2738 | Yellow dunes above a green stream with a line of camels at every stop. After 800 BCE three stone heaps with rings. From 1200 five round white tents. |
| 2376 | The Torey Lakes, Dauria, 50.095, 115.505 | A low grassy island in a blue lake, with dancing cranes, at every stop to 1991, and a small house at 1991. At 2026 the lake is pale salt with gazelles on it. |
| 2377 | The Flamingos of Korgalzhyn, 50.4244, 69.2125 | Pink birds on a mud bank in a blue lake at every stop. From 1526 to 1950 round tents and horses. From 1974 a wooden tower. |
| 2378 | Bayanbulak, the Tianshan, 42.762, 84.331 | A river in wide bends with white swans on small pools at every stop. From 1776 round tents and sheep. From 1991 a wooden path. |
| 2379 | The Aksu Canyon, Tien-Shan, 42.3297, 70.3895 | A deep brown canyon with a thin white river, and red tulips on its edge, at every stop. From 1929 to 1991 three riders. At 2026 four visitors. |
| 2380 | The Usoi Dam, Pamirs, 38.2897, 72.607 | A steep valley with a river at every stop to 1900, with a village of flat roofs from 1728. From 1929 a grey heap right across it with a lake behind, deeper from 1950. |
| 2381 | Tigrovaya Balka, Vakhsh, 37.276, 68.459 | A bent lake in tall reeds, with deer. To 1929 two tigers, at 1950 one, and from 1974 none. From 1950 a small house. |
| 2382 | The Antelope Bridge, Hoh Xil, 35.26148, 93.18637 | Antelopes all walking one way at every stop, only a few at 1991. At 2026 a railway bridge with a green train, and the antelopes going under it. |
| 2383 | Golestan, the Hyrcanian Forests, 37.38, 55.806 | An orange and green wood with a stream and deer at every stop. A tiger to 1950, a leopard from 1974. |
| 2384 | Sakhalvasho, above Batumi, 41.68447, 41.73006 | A green hill with a great turning column of birds over it at every stop. From 1900 rows of tea. At 2026 a shelter on the top with people looking up. |
| 2385 | The Reindeer of Putorana, 69.0157, 94.305 | Flat-topped mountains with waterfalls over a long lake, and a line of reindeer swimming across, at every stop. From 1728 to 1974 pointed tents and boats. From 1991 a small wooden hut. |
| 2386 | Blagodatnoye, Sikhote-Alin, 44.9378, 136.547 | A beach between the sea and a lake, with seals on the rocks, at every stop. Tigers walk on it to 1900. At 1929 one tiger with four people and dogs round it. At 1950 and 1974 a hut and no tiger. From 1991 a tiger with cubs. |
| 2387 | The Margerie Glacier, Glacier Bay, 59.0451, -137.071 | A blue and white wall of ice at the end of the water at every stop, but at 1728 to 1857 ice over everything. At 1900 to 1974 a small steamer. From 1991 a tall white ship. |
| 2388 | The Biggest Beaver Dam, 58.2715, -112.2523 | A small dam and pond with beavers at every stop to 1776. At 1820 to 1974 no pond, and a camp with furs. From 1991 a very long low dam with a wide pond. At 2026 one person standing on it. |
| 2389 | Artery Lake, Pimachiowin Aki, 51.36, -95.13 | A pale cliff over still water among pines at every stop, with people in a bark canoe to 1950. At 1974 and 1991 a red canoe. At 2026 a motor boat with people in jackets. |
| 2390 | The Tall Trees Grove, Redwood, 41.2095, -124.0125 | Very tall red-brown trees in mist at every stop. From 1526 to 1950 a plank house and a dug-out canoe. At 1974 stumps on the hill beside them. From 1991 small green trees there. |
| 2391 | The Hall of Mosses, Hoh, 47.86361, -123.93377 | Big trees hung with green moss and elk under them at every stop. At 1900 and 1929 a log cabin and a man with a stove on his back. From 1950 a path with visitors. |
| 2392 | Cades Cove, Great Smoky Mountains, 35.6097, -83.7951 | A meadow under blue hills with deer. From 1857 a log cabin with a fence, corn and cows. From 1950 the cabin with deer and visitors. |
| 2393 | Chesser Island, Okefenokee, 30.71405, -82.1558 | A dark swamp with cypress trees and alligators at every stop. At 1900 a small log house. From 1929 to 1950 a wooden house in a bare sandy yard. From 1974 the same house, with a boardwalk and a tower. |
| 2353 | Canterbury Cathedral, 51.2798, 1.0828 | From 1077: a Norman church with low towers. From 1200: a long church with a queue of pilgrims. From 1500: a tall pale tower over the crossing, and two at the front. |
| 2354 | Durham Cathedral, 54.77352, -1.5765 | From 1100: half a church with a crane. From 1250: a brown church with pointed lead spires on its front towers. From 1490: the spires gone, and a taller tower in the middle. |
| 2355 | Fountains Abbey, 54.10992, -1.58148 | From 1170: a whole abbey with roofs, and sheep. From 1539: the same walls with no roofs, a tall tower, and visitors. |
| 2356 | Blenheim Palace, 51.84153, -1.36082 | From 1705: a palace half built, with nobody working. From 1722: a pale palace round a great court. From 1930: the same with fountains at the side. |
| 2398 | The Great Pagoda, Kew, 51.4713, -0.2957 | From 1762: a ten-floor pagoda with eighty dragons and green roofs. From 1784: no dragons, and plain roofs. From 1943: a hole through every floor, and people on the grass. From 1946: the holes filled in. From 2018: the dragons back. |
| 2399 | The Royal Crescent, Bath, 51.38727, -2.3683 | From 1767: part of a curve of houses. From 1774: a whole curve of thirty pale houses with columns. From 1880: the same, black with soot. From 1975: pale again. |
| 2400 | Edinburgh Castle, 55.9486, -3.2007 | From 850 BCE: round huts behind a log fence on a steep rock. From 1370: a tall tower and a small chapel. From 1588: a round wall with guns where the tower was. From 1799: a big plain barracks at the back. From 1861: the same with a gun that fires at one o'clock. |
| 2401 | The Lovell Telescope, Jodrell Bank, 53.2365, -2.3084 | From 1945: two carts with aerials in a field. From 1957: a huge white dish between two towers on a ring of rail. From 1971: the dish turned another way, with visitors. |
| 2402 | The Ring of Brodgar, 59.00165, -3.22989 | From 2600 BCE: people digging a ring ditch. From 2500 BCE: sixty tall stones in a ring with a crowd. From 1500 BCE: thirty-six stones in heather. |
| 2403 | Skellig Michael, 51.77167, -10.53977 | From 3000 BCE: a steep rock in the sea with white birds. From 750 CE: stone beehive huts on a shelf near the top, with steps and monks. From 1250: the huts with nobody there. From 1826: a lighthouse, and visitors. |
| 2404 | Village Bay, St Kilda, 57.81217, -8.56906 | From 3000 BCE: a green bay with no houses. From 1834: a curved row of thatched houses. From 1862: cottages with tin roofs between them. From 1930: the roofs gone. From 1957: some roofs back, and huts by the shore. |
| 2405 | Conwy Castle, 53.28002, -3.8256 | From 1284: eight round towers half built. From 1287: a white castle with lead roofs and flags. From 1665: a grey castle with no roofs. |
| 2406 | Pontcysyllte Aqueduct, 52.97044, -3.088 | From 1800: tall piers with a gap and ropes. From 1805: an iron trough on eighteen piers with a boat and a horse. From 1957: the same with a holiday boat. |
| 2407 | The Iron Bridge, 52.62738, -2.48547 | From 1779: an iron arch held by poles and ropes. From 1781: a red-brown iron arch with a toll house. From 1934: the bridge in grey. From 2018: red-brown again. |
| 2408 | Big Pit, Blaenavon, 51.7722, -3.1052 | From 1880: a pithead with a wooden frame and a chimney. From 1939: an iron frame and a bath house. From 1983: no smoke, with visitors. |
| 2409 | The Crowns, Botallack, 50.14303, -5.69314 | From 1862: two engine houses low on a cliff, with smoke. From 1865: the same with a crowd in good clothes. From 1895: two empty engine houses. |
| 2410 | Salts Mill, Saltaire, 53.83829, -1.78797 | From 1853: a pale mill with smoke and flags. From 1900: the mill black with soot. From 1987: the mill pale again, with no smoke. |
| 2411 | Cromford Mill, 53.1089, -1.5559 | From 1772: one tall mill with a wheel. From 1790: several mills round a yard. From 1929: low walls where one mill stood, and two floors gone from another. |
| 2412 | New Lanark, 55.66318, -3.78127 | From 1786: mills beside a river with a wheel. From 1817: a long row of mills with a school. From 1968: the same with no smoke. |
| 2413 | Hill Top, Near Sawrey, 54.35175, -2.97056 | From 1700: a small grey farmhouse. From 1906: the house with a new wing, a garden and ducks. From 1946: the same with a queue. |
| 2414 | Modena Cathedral, 44.64629, 10.92554 | From 1184: a white church with a low tower. From 1325: the same with a crowd round a bucket. From 1622: a tall white leaning tower with a spire. |
| 2415 | The Two Towers, Bologna, 44.49428, 11.34677 | From 1185: two leaning towers among many others. From 1398: a tall leaning tower beside a short one. From 2023: the short one behind a fence of containers. |
| 2416 | The Lanterna, Genoa, 44.40456, 8.90465 | From 1128: a low tower with a fire on top, on a rock. From 1543: a tall two-part lighthouse. |
| 2417 | The Este Castle, Ferrara, 44.83768, 11.61965 | From 1385: a brick castle with four towers in a moat. From 1580: white balconies and small roofs on the towers, and boats. From 1874: the same with no boats. |
| 2418 | The Castle of St George, Mantua, 45.16072, 10.79995 | From 1406: a square brick castle in a moat. From 1474: a palace beside it. From 1700: a skin of a hippopotamus on show. From 1783: the same without it. |
| 2419 | La Rotonda, Vicenza, 45.53151, 11.56032 | From 1569: a house with four porches and no dome. From 1605: a pale house with a low dome and four porches. |
| 2420 | Stupinigi, 44.99527, 7.60453 | From 1733: a wide hunting palace with a stag on its dome. From 1827: an elephant in the yard. From 1919: the palace with visitors. |
| 2421 | The Scrovegni Chapel, Padua, 45.41187, 11.87949 | From 1303: a small brick chapel in scaffolding. From 1305: the chapel beside a palace. From 1827: the chapel alone among trees. |
| 2422 | The Botanical Garden, Padua, 45.39856, 11.88085 | From 1545: a round garden in squares. From 1552: a round wall about it. From 2014: glass houses beside it. |
| 2423 | Santa Maria delle Grazie, Milan, 45.46594, 9.17122 | From 1469: a brick church with a long low roof. From 1498: a big many-sided dome at its end. From 1943: the dining room's walls down and one held up by sandbags. From 1999: the whole church again. |
| 2424 | Crespi d'Adda, 45.5958, 9.53533 | From 1878: a cotton mill with a chimney. From 1908: rows of small houses beside it. From 2003: the mill with no smoke. |
| 2425 | Talponia, Ivrea, 45.45905, 7.86742 | From 1971: a half circle of glass fronts under grass. |
| 2426 | San Gimignano, 43.46789, 11.04292 | From 1311: a hill town full of tall towers. From 1348: the same with empty streets. From 1990: fourteen towers left. |
| 2427 | Pienza, 43.07637, 11.6788 | From 1405: a small village on a ridge. From 1462: a pale church and palace round a square. From 2023: the same with visitors. |
| 2428 | St Francis at Assisi, 43.07484, 12.60583 | From 1230: a lower church on a slope. From 1253: a two-floor church on tall arches. From 1997: a hole in its roof and dust. From 1999: the roof whole. |
| 2429 | The Ducal Palace, Urbino, 43.7242, 12.63626 | From 1465: a brick palace with no turrets. From 1482: two thin round turrets with balconies between. |
| 2430 | The Medici Villa at Poggio a Caiano, 43.81744, 11.05624 | From 1487: a villa being built with a giraffe beside it. From 1520: a white villa on an arcade. From 1807: the same with curved stairs. |
| 2431 | The Chapel of Vitaleta, Val d'Orcia, 43.07085, 11.63438 | From 1533: a plain chapel between two groups of cypresses. From 1884: a chapel with a white stone front. |
| 2432 | The Teatro della Concordia, Umbria, 42.84083, 12.35194 | From 1808: a tiny theatre with people going in. From 1951: the same, shut. From 1993: open again. |
| 2433 | The Sacred Mountain of Varallo, 45.81834, 8.25673 | From 1493: a few chapels on a hill. From 1640: many chapels with a path between them. |
| 2434 | Grinzane Cavour, 44.65317, 7.99487 | From 1832: a square brick castle among vines. From 2014: a stage for the truffle sale. |
| 2435 | The Villa d'Este, Tivoli, 41.96246, 12.79633 | From 1572: a villa over rows of fountains. From 1751: the fountains dry and the garden wild. From 2003: the fountains going. |
| 2436 | Vernazza, 44.13464, 9.68222 | From 1318: a harbour village with a church and a round tower. From 1997: painted houses and boats. From 2011: mud to the first floor. From 2014: clean streets and bathers. |
| 2437 | The Mill of the Croda, Prosecco Hills, 45.93792, 12.19172 | From 1630: a small mill on a rock under a waterfall. From 1953: the mill with a hole in its roof. From 1991: mended, with visitors. |
| 2438 | The Royal Palace of Caserta, 41.07316, 14.32711 | From 1764: a huge palace half built. From 1847: a pink and grey palace with long ponds. From 1945: army lorries and tents in front. From 1997: the palace with visitors. |
| 2439 | Noto Cathedral, 36.89163, 15.0709 | From 1776: a golden church with two towers on wide steps. From 1996: the dome and one side fallen in. From 2007: whole again. |
| 2440 | Amalfi Cathedral, 40.63443, 14.60315 | From 1276: a striped church with a tiled tower. From 1861: its front fallen down. From 1891: a new striped front with gold in it. |
| 2441 | The Temple of Hera, Paestum, 40.41991, 15.0054 | From 450 BCE: a painted temple with a roof. From 1100: columns in a marsh. From 1943: columns with army tents. From 1968: columns in grass. |
| 2442 | St John of the Hermits, Palermo, 38.10948, 13.35472 | From 1148: a small church with red domes and a cloister. From 1700: the domes grey and broken. From 1882: red domes and a garden. |
| 2443 | The Sassi of Matera, 40.6642, 16.6118 | From 900 CE: caves in a slope. From 1948: the slope full of cave houses and people. From 1960: empty and broken. From 2019: mended, with lights. |
| 2444 | Castel del Monte, 41.08475, 16.27112 | From 1240: an eight-sided castle half built. From 1249: a pale castle with eight towers, and a man with a falcon. From 1800: weeds and sheep. From 1996: clean again. |
| 2445 | The Trulli of Alberobello, 40.78739, 17.23532 | From 1620: a few round huts with stone cones. From 1750: some huts pulled down. From 1925: streets of white huts with grey cones. |
| 2446 | El Escorial, 40.58902, -4.14768 | From 1575: a huge grey building half built with cranes. From 1584: a square grey palace with a dome and corner towers. From 1991: the same with visitors. |
| 2447 | Burgos Cathedral, 42.34074, -3.70441 | From 1300: a pale church with short towers. From 1458: two lace spires on its front. From 1991: the same with visitors. |
| 2448 | The House of Shells, Salamanca, 40.96296, -5.66582 | From 1517: a golden house covered in stone shells with a tall tower. From 1700: the tower cut lower. From 1993: the same with visitors. |
| 2449 | The Hanging Houses of Cuenca, 40.07784, -2.12834 | From 1500: houses with wooden balconies over a cliff. From 1700: a stone bridge beside them. From 1991: the balconies mended. |
| 2450 | The University of Alcalá, 40.48268, -3.36297 | From 1617: a carved pale front with students. From 1850: the building empty. From 1991: students again. |
| 2451 | The Royal Palace of Aranjuez, 40.03636, -3.60851 | From 1750: a red and white palace. From 1808: two long wings more, and a crowd. From 1857: a steam train at its door. From 1991: the palace with visitors. |
| 2452 | Santiago de Compostela Cathedral, 42.88057, -8.54464 | From 1211: a plain church with a carved door. From 1776: a golden front with two tall towers. From 1991: the same with pilgrims. |
| 2453 | Puente la Reina, 42.67112, -1.8188 | From 1200: a six-arched bridge with towers on it. From 1840: a bird washing a statue on the bridge. From 1991: the bridge with no towers. |
| 2454 | Santa María del Naranco, 43.37905, -5.86599 | From 850 CE: a small tall stone hall on a hill. From 1700: the same with a bell. From 1991: the hall with visitors. |
| 2455 | The Tower of Hercules, 43.38594, -8.40652 | From 120 CE: a square lighthouse with a ramp round it and a fire. From 1600: a bare broken tower. From 1791: a grey tower with straight sides and a lamp. |
| 2456 | San Millán de Suso, 42.32929, -2.87272 | From 550 CE: a hole in a cliff with a hermit. From 1000: a small church against the cliff. From 1991: the same with visitors. |
| 2457 | Sant Climent de Taüll, 42.51745, 0.84867 | From 1123: a church with a tall thin tower. From 1922: people carrying its paintings off. From 2014: lights that show the paintings. |
| 2458 | La Giralda, Seville, 37.38619, -5.99252 | From 1200: a tall brick minaret with gold balls. From 1568: bells and a turning figure on top. |
| 2459 | The Tower of San Martín, Teruel, 40.344, -1.1099 | From 1316: a brick tower with green and white tiles. From 1550: its foot mended with stone. From 1991: the same with visitors. |
| 2460 | The Tower of Bujaco, Cáceres, 39.47513, -6.37097 | From 1173: a square tower in a wall with soldiers. From 1776: a balcony, a clock and an arch beside it. From 1991: the same with a stork. |
| 2461 | La Llotja de la Seda, Valencia, 39.47441, -0.37843 | From 1498: a hall with battlements. From 1548: a second hall beside it. From 1996: the same with visitors. |
| 2462 | Medina Azahara, 37.8862, -4.8672 | From 957 CE: a white palace on terraces. From 1010: the palace burning. From 1900: grass and sheep. From 1991: arches put back up. |
| 2463 | Poblet Monastery, 41.38088, 1.08331 | From 1400: a walled abbey. From 1835: burnt and with no roofs. From 1950: roofs again and monks. |
| 2464 | The Monastery of Guadalupe, 39.4526, -5.32736 | From 1300: a small chapel and a cow. From 1493: a fortress church with towers. From 1991: the same with visitors. |
| 2465 | The Chapel of El Salvador, Úbeda, 38.008, -3.3666 | From 1550: a chapel with no roof. From 1559: a golden chapel with a dome. |
| 2466 | The Dolmen of Menga, 37.02459, -4.54629 | From 3700 BCE: huge stones being dragged. From 3600 BCE: a stone passage under a round hill. From 1991: the hill with a door and visitors. |
| 2467 | The Naveta d'Es Tudons, 40.00309, 3.89165 | From 1100 BCE: a stone tomb like a boat upside down. From 1900: part of it fallen. From 1960: mended. |
| 2468 | The Imperial Palm, Elche, 38.26397, -0.69159 | From 1857: a garden with a young palm. From 1894: one palm with seven more growing from it. From 2000: the same held by props. |
| 2469 | The Bullring of Almadén, 38.77507, -4.82965 | From 1765: a six-sided ring of houses with a bullfight. From 1929: washing and families in it. From 2003: clean and painted. |
| 2470 | The Cave of Altamira, 43.37684, -4.11975 | From 13000 BCE: a cave mouth with a fire and painted bulls inside. From 1879: a man and a small girl at it. From 2001: a fence, and a second cave built beside it. |
| 2471 | The Railway Cutting, Atapuerca, 42.3512, -3.5199 | From 1901: a deep railway cutting with a train. From 1991: scaffolding and roofs over the digging. |
| 2472 | The Dancers of El Cogul, 41.46683, 0.69764 | From 5000 BCE: a rock wall with people painting figures. From 100 CE: a man cutting words in it. From 1991: a railing and visitors. |
| 2473 | Risco Caído, 28.04331, -15.6623 | From 1350: caves in a brown cliff with light on a wall. From 1900: goats in front of them. From 2019: the cave with visitors. |
| 2475 | La Concepción, La Laguna, 28.48995, -16.31995 | From 1511: a low church by a lake. From 1700: a dark tall tower, and no lake. From 1991: the same with palms. |
| 2476 | Dalt Vila, Ibiza, 38.90667, 1.43667 | From 1300: a church on a hill with white houses. From 1585: great slanting walls round the hill. From 1991: the same with visitors. |
| 2477 | The Torre des Verger, Mallorca, 39.6837, 2.50003 | From 1597: a round watch tower over terraces, with a fire. From 1876: a man drawing it. From 1991: the tower with visitors. |
| 2478 | The Monastery of Batalha, 39.65917, -8.82611 | From 1400: low walls in scaffolding. From 1517: a pale church with points all along it, and chapels with no roof. From 1810: the same with soldiers. From 1991: the same with visitors. |
| 2479 | The Convent of Christ, Tomar, 39.60361, -8.41901 | From 1190: a round church with tents and riders. From 1515: a square church joined to it, and courts. From 1991: the same with visitors. |
| 2480 | The Monastery of Alcobaça, 39.54817, -8.97942 | From 1252: a long plain church. From 1776: two bell towers, and smoke from a kitchen chimney. From 1991: no smoke, with visitors. |
| 2481 | The Palace of Mafra, 38.93691, -9.32589 | From 1728: a wide palace half built. From 1776: towers full of bells and a dome. From 1910: a king leaving. From 1991: the same with visitors. |
| 2482 | Bom Jesus do Monte, Braga, 41.5549, -8.3776 | From 1750: crossing stairs up a hill to a small chapel. From 1882: a church at the top and two railway cars. From 1991: the same with visitors. |
| 2483 | The Roman Temple, Évora, 38.5726, -7.9073 | From 100 CE: a temple with a roof and pools. From 1526: a walled box between the columns with meat for sale. From 1872: fourteen columns in the open. |
| 2484 | Guimarães Castle, 41.44793, -8.29043 | From 960 CE: a log fence round a wooden tower. From 1300: a stone castle with a square keep. From 1836: gaps in its walls. From 1940: whole again with a flag. |
| 2485 | The Amoreira Aqueduct, Elvas, 38.878, -7.17239 | From 1580: a tall aqueduct half built. From 1622: four rows of arches one on another. From 1991: storks on top of it. |
| 2486 | A Rabelo on the Douro, 41.1887, -7.546 | From 1861: a boat with a square sail and barrels among rocks. From 1929: a boat pulled by oxen. From 1991: four boats in a race. |
| 2487 | The Cathedral of Angra, 38.65528, -27.22096 | From 1650: a white church with two striped spires. From 1983: its roof and one tower fallen after the earthquake. From 1991: whole again. |
| 2488 | The Vineyards of Pico, 38.51425, -28.5341 | From 1776: black stone walls round hundreds of small vines, and a red windmill. From 1857: the vines dead. From 2004: the vines back. |
| 2489 | The Giant's Causeway, 55.24083, -6.51167 | From 1739: thousands of six-sided stones running into the sea, and a woman painting. From 1877: a man in a fine coat. From 1986: visitors. |
| 2490 | Durdle Door, 50.62119, -2.27692 | From 1833: a stone arch in the sea with a woman looking for fossils. From 2001: bathers on the beach. |
| 2491 | Højerup Old Church, Stevns Klint, 55.2791, 12.44577 | From 1300: a small church back from a white cliff. From 1600: coffins sticking out of the cliff. From 1928: half the church gone. From 2014: a railing at the edge. |
| 2492 | Møns Klint, 54.96417, 12.55222 | From 1991: a white cliff with a tall chalk needle. From 2007: the needle fallen in pieces. |
| 2493 | The Dog's Head, Calanche de Piana, 42.25281, 8.6572 | From 1776: red rock needles, one like a dog's head, with goats. From 1983: a road and visitors. |
| 2494 | Monte San Giorgio, Meride, 45.895, 8.948 | From 1908: a striped hill with an oil works. From 1929: people digging up a long-necked lizard. From 2012: a museum. |
| 2495 | Knudeklint, Fur, 56.83778, 8.96194 | From 1929: a cliff with black stripes and men digging. From 2026: the same with steps and visitors. |
| 2496 | Skageflå, Geirangerfjord, 62.11049, 7.12108 | From 1855: a farm on a ledge over a deep fjord. From 2005: the same with visitors. |
| 2497 | Skuleberget, the High Coast, 63.07374, 18.35079 | From 8000 BCE: a small island in an icy sea. From 1650: a cliff with a cave and robbers. From 2000: climbers on iron rungs. |
| 2498 | The Flow Country, Forsinard, 58.357, -3.91 | From 1985: dark pools in a bog with rows of planted trees. From 2017: the trees gone and a wooden lookout. |
| 2499 | The Sphinx, Jungfraujoch, 46.54766, 7.98541 | From 1908: a snowy pass with men digging a tunnel. From 1937: a steel and glass house with a dome on a rock. |
| 2500 | The Three Peaks of Lavaredo, 46.6187, 12.3028 | From 1916: three huge rock towers with trenches and soldiers. From 1933: a climber on the middle one. From 1991: visitors. |
| 2501 | The Great Falls of Gavarnie, 42.69332, -0.00445 | From 1843: a ring of cliffs in steps with a tall waterfall, and a man on a mule. From 1997: the same with visitors. |
| 2502 | Martin's Hole, Elm, 46.89963, 9.22242 | From 1450: a wall of rock with a hole through it, and a shepherd. From 2008: a beam of sun through the hole. |
| 2503 | Manpupuner, 62.25778, 59.29806 | From 1450: seven tall stones on a flat hill with people and a drum. From 1995: the same with a helicopter or visitors. |
| 2504 | The Cerkvenik Bridge, Škocjan Caves, 45.666, 13.994 | From 1890: a deep gorge in a cave with a path on a ledge. From 1963: brown water half way up it. From 1986: a thin bridge high over the river. |
| 2505 | The Baradla Cave, Aggtelek, 48.4716, 20.4953 | From 5000 BCE: a cave with a fire and stone pillars. From 1825: a man with a torch and a notebook. From 1995: rows of seats for a concert. |
| 2506 | Vjetrenica Cave, 42.8458, 17.9839 | From 77 CE: a low cave mouth blowing a man's cloak. From 2024: a gate and visitors. |
| 2507 | The Cave of King Tiberius, 44.25658, 11.66455 | From 400 BCE: a cave in a white cliff with people and pots. From 1944: soldiers in it. From 2023: visitors. |
| 2508 | A Shepherd's Hut, Madriu Valley, 42.49746, 1.57251 | From 1776: a round stone hut with turf on it and sheep in a pen. From 2004: the hut with horses and walkers. |
| 2509 | A Reindeer Fence, Laponia, 67.1345, 18.236 | From 1600: tents and reindeer in snow. From 1996: a long fence with reindeer and snow scooters. |
| 2510 | Rothwald, the Wood Nobody Cut, 47.77, 15.1 | From 1689: old beeches and two lots of monks by a stone. From 1875: tree stumps and people with axes. From 2017: two walkers. |
| 2511 | The Bison of Białowieża, 52.72, 23.85 | From 1888: bison in a clearing with hunters. From 1921: no bison. From 1929: a few behind a fence. From 1979: many, with no fence. |
| 2512 | Parnidis Dune, Nida, 55.29493, 20.99064 | From 1776: a big sand dune over half-buried houses. From 1900: a man catching crows. From 2000: a tall sundial on top. |
| 2513 | Baikushev's Pine, Pirin, 41.76704, 23.42287 | From 1026: a thin young pine. From 1983: a very thick old pine with a railing. |
| 2514 | A Levada, Madeira, 32.7639, -17.1327 | From 1600: a water channel across a cliff with men on ropes. From 1999: the same with walkers. |
| 2515 | The Whistlers of La Gomera, 28.1097, -17.2483 | From 1450: two hills with a valley of trees between, and a person whistling on each. From 1999: a school lesson on one of them. |
| 2516 | Walking on the Wadden Sea, 53.43, 5.77 | From 1634: a house on a mound in a flood. From 2009: people walking across mud by a line of posts. |
| 2517 | The Old Lighthouse, Sulina, 45.15529, 29.663 | From 1870: a white lighthouse by the water. From 1991: the same with the sea gone away, among reeds. |
| 2518 | The Pelicans of Srebarna, 44.1144, 27.0781 | From 1948: a lake with pelicans on reed islands and a man counting. From 1983: the same with a platform for the birds. |
| 2519 | The Lynx of Doñana, 37.07, -6.47 | From 1600: a long white house by a marsh. From 1994: a lynx under an old tree with nests. |
| 2520 | The Bison of Mount Fisht, 43.97, 39.9 | From 1908: a white mountain with a bison calf. From 1927: one last bison. From 1999: a herd again. |
| 2521 | The Herons' Wood, Tana Delta, -2.49572, 40.32914 | From 3000 BCE: a brown river, a pool with a small wood full of white birds, and hippos. From 1700: round huts, green fields and cows beside the river. From 2012: a hut on legs beside the pool. |
| 2522 | Noomotio Hill, Amboseli, -2.67236, 37.2383 | From 3000 BCE: elephants in a green swamp under a round hill. From 1850: a line of cows by the swamp. From 1974: a thatched roof and people on top of the hill. |
| 2523 | Sheldrick Falls, Shimba Hills, -4.28523, 39.43129 | From 3000 BCE: a waterfall in a forest, and elephants. From 1968: a small red and white plane over it. From 1990: people in the pool at the bottom. |
| 2524 | Ngangao Forest, Taita Hills, -3.3626, 38.34294 | From 3000 BCE: a hill covered in forest, with clouds round it. From 1850: fields and round huts halfway up. From 1995: a small wood left on top, houses, and people planting trees. |
| 2525 | Fischer's Tower, Hell's Gate, -0.85953, 36.36251 | From 3000 BCE: a tall brown rock with zebras near it. From 1700: people walking away from it. From 1883: two white tents beside it. From 1984: bicycles on a track, and a climber on the rock. |
| 2526 | Mama Mutere, Kakamega Forest, 0.24097, 34.86605 | From 1714: a small tree in a gap in the forest. From 1900: a very big tree with people standing round it. From 2014: the big tree lying down, with small green trees round it. |
| 2527 | Panga ya Saidi, -3.68476, 39.74867 | From 23974 BCE: a lump of pale rock with a cave in it that's open to the sky, and a fire. From 1700: pots and three flags in the cave. From 2013: a square hole with string round it. |
| 2528 | The Marakwet Furrows, Tot, 1.19, 35.63 | From 3000 BCE: a dry slope with thorn trees. From 1500: a stone ditch of water along the slope, and green fields under it. From 1970: the same with some tin roofs. |
| 2529 | The Crossing, Mara River, -1.52548, 35.0325 | From 3000 BCE: hundreds of wildebeest crossing a brown river. From 1978: two balloons over them. |
| 2530 | Elsa's Grave, Meru, 0.0455, 38.34678 | From 3000 BCE: palms by a river, and an elephant. From 1959: two tents, a lioness and two cubs. From 1961: a low heap of stones with a headstone. |
| 2531 | Mawanga, Mfangano Island, -0.4597, 34.0079 | From 3000 BCE: a big rock that leans over. From 1000 BCE: red and white circles painted under it, and a fire. From 2008: a green sign in front. |
| 2532 | Lake Paradise, Marsabit, 2.26253, 37.93441 | From 3000 BCE: a round lake in a forested crater, with elephants. From 1924: four thatched houses on the rim. From 1970: an elephant with tusks down to the ground, and two guards. |
| 2533 | Mount Kulal, 2.72917, 36.92333 | From 3000 BCE: a mountain split by a gorge, with woods and clouds on top. From 1850: round huts at its foot. |
| 2534 | Treetops, -0.36004, 36.90063 | From 1932: a small house in a big fig tree by a pool. From 1952: a bigger one on posts, and two people on the balcony. From 1954: a burnt tree. From 1957: a long wooden hotel on legs. |
| 2535 | Olorgesailie, -1.578, 36.447 | From 23974 BCE: dark stone axes all over pale ground, and some big bones. From 1943: tents and people digging. From 1947: a walkway and two roofs. |
| 2536 | The Dancing Stones, Kalokol, 3.42278, 35.80278 | From 2400 BCE: nineteen leaning dark pillars in a ring of stones, people and cows. From 1700: heaps of pebbles at their feet. |
| 2537 | Kakapel, 0.66956, 34.35837 | From 3000 BCE: a rounded grey hill with three hollows under it. From 2000 BCE: red and white circles in the middle one. From 500 CE: red and white cows over them. From 2004: white grids over those, and a small museum. |
| 2538 | The Oracle, Siwa, 29.20528, 25.54333 | From 570 BCE: a small stone temple on a flat rock with palms round it. From 331 BCE: a crowd at the door, horses, and two ravens. From 1300: mud houses all over the rock, and a minaret. From 1972: low walls where the houses were. |
| 2539 | Shali, Siwa, 29.2016, 25.5192 | From 1203: a heap of tall mud houses. From 1926: most of them melted to stumps. From 2020: the same with shops in front. |
| 2540 | Qasr Qarun, 29.40583, 30.41833 | From 250 BCE: a plain stone temple among mud houses, with a crocodile carried on a couch. From 1900: the temple alone in the sand, with people waiting at the door. |
| 2541 | Serabit el-Khadim, 29.0367, 33.45945 | From 1950 BCE: two cave doors and a few standing stones. From 1450 BCE: a long row of roofed rooms with red bands. From 1905: low walls with rows of standing stones, and tents. |
| 2542 | The Bent Pyramid, Dahshur, 29.79046, 31.20936 | From 2610 BCE: a pyramid half built, with a ramp. From 2600 BCE: a pale pyramid that bends halfway up, in a wall. From 2019: the same, browner, with a wooden stair and visitors. |
| 2543 | Pelusium, 31.04251, 32.54614 | From 525 BCE: a mud fort, an army and a lot of cats. From 200 CE: a round white theatre with a red wall. From 1700: the theatre in ruins on salty ground. |
| 2544 | The Temple of Hathor, Dendera, 26.14195, 32.67022 | From 34 CE: a temple with blue and gold faces on its columns. From 1799: the same buried to its chins in sand, with houses on the roof. From 1900: the sand gone, and visitors. |
| 2545 | El-Gindi Fortress, 29.851, 33.13 | From 1187: a walled fort with towers on a flat-topped hill. From 1400: the same with gaps in it. |
| 2546 | Pharaoh's Island, 29.46293, 34.86008 | From 1200 BCE: a red island with a pool, three huts and a boat. From 1171: a castle on the hill, and a wall round the harbour. From 1320: both of them broken. From 1986: both mended. |
| 2547 | Nuweiba Castle, 29.0462, 34.6636 | From 1893: a square fort with corner towers, and a row of camels. From 2000: the same, empty. |
| 2548 | Raithu Monastery, 28.2778, 33.6386 | From 550 CE: a long walled yard with rows of small rooms and a church. From 1995: the bottoms of the walls. |
| 2549 | Wadi Feiran, 28.7049, 33.6352 | From 500 CE: palms between red hills, and a mud town round a church. From 1000: low walls where the town was. From 1979: a white church and a lemon orchard by the palms. |
| 2550 | Sikait, 24.63085, 34.79704 | From 400 CE: a temple front cut into dark rock, and houses on terraces. From 1817: the houses without their roofs, a tent and a camel. |
| 2551 | Dahab, 28.4928, 34.516 | From 100 CE: a stepped tower with a fire on it, inside a fort. From 1993: low walls and palms. |
| 2552 | Beni Hasan, 27.9317, 30.8757 | From 1900 BCE: a row of doors with columns halfway up a cliff, painted inside. From 1891: the same, plain, with two tents. |
| 2553 | Al-Qasr, Dakhla Oasis, 25.6975, 28.8832 | From 1200: a low mud town round a tall thin tower. From 1518: taller houses, with rooms over the streets. From 2006: the same with some houses fallen. |
| 2554 | Ras Mohammed, 27.729, 34.247 | From 3000 BCE: a green creek with small trees standing in it. From 1971: a crack in the sand with water at the bottom. |
| 2555 | Widan el-Faras, 29.6522, 30.6268 | From 2500 BCE: two black hills, and a stone road with a block on a sledge. From 2100 BCE: the road with stones missing. |
| 2556 | Zaranik, Lake Bardawil, 31.1265, 33.479 | From 1200 BCE: pink birds in a lagoon and small brown ones on the sand. From 1118: striped tents and a table with fish. From 1985: a wooden shed and heaps of salt. |
| 2557 | Cave of Swimmers, 23.5947, 25.2335 | From 7000 BCE: a hollow under a cliff with small red swimmers on its wall, a lake and giraffes. From 3000 BCE: the same with no lake. From 1933: two tents in front. |
| 2558 | Regenfeld, Great Sand Sea, 25.1861, 28.09 | From 1874: wet dunes with puddles, tents and camels. From 1924: a heap of stones on a dune, and three people with a bottle. From 2000: only the dunes. |
| 2559 | An-Nakhl Fortress, 29.91192, 33.74604 | From 1516: a square fort with towers, three pools, and a line of camels. From 1917: low broken walls and dry pools. |
| 2560 | Monastery of Saint Anthony, 28.9245, 32.3505 | From 1300: a long wall with no door, a tower, domes and a palm garden under a mountain. From 1500: a man going up the wall in a basket. From 2002: a gate with two towers. |
| 2561 | Monastery of Saint Bishoi, 30.31903, 30.36006 | From 900 CE: a walled yard with a tower you enter by a bridge, and a domed church. From 1980: two tall gate towers and a crowd. |
| 2562 | Temple of Seti I, Abydos, 26.1848, 31.919 | From 1280 BCE: a white temple with a gate, and a stone room standing in water behind it. From 1956: the temple without its gate, browner. |
| 2563 | Temple of Horus, Edfu, 24.9778, 32.8735 | From 57 BCE: a very tall gate with four flags, and people carrying a golden boat. From 1700: sand up to the roof, with mud houses on it. From 1860: the sand gone. |
| 2564 | Temple of Kom Ombo, 24.45215, 32.9284 | From 100 BCE: a temple with two doors by the river, and crocodiles. From 1800: a few columns and low walls. From 1893: the front half put back. |
| 2565 | Tomb of Petosiris, Tuna el-Gebel, 27.738, 30.7044 | From 300 BCE: a small temple front and a stone path with white birds. From 1919: other tombs round it, and a tent. |
| 2566 | Roda Nilometer, 30.00693, 31.225 | From 861 CE: a square pit with a marked column in water. From 1900: a pointed roof over it. |
| 2567 | Waterwheels of Fayoum, 29.3085, 30.84 | From 250 BCE: four wooden wheels in a canal with palms. From 1900: the same, black with tar. |
| 2568 | Amasyali House, Rosetta, 31.40364, 30.41968 | From 1808: three tall striped brick houses with wooden windows. From 1985: two of them. |
| 2569 | Dababiya Quarry, 25.5, 32.531 | From 3000 BCE: a low grey face with a dark stripe and three pink ones, and a man with a pot. From 2004: the same with a small yellow label and two tents. |
| 2570 | Helwan Observatory, 29.859, 31.343 | From 1904: a pale building round a courtyard with a silver dome and a square tower. From 1963: houses with lit windows all round it. |
| 2571 | El Bagawat, Kharga, 25.4834, 30.5552 | From 400 CE: a hill of small domed houses with streets between them. From 1900: the same, browner, with some roofs gone. |
| 2572 | Dirre Sheikh Hussein, 7.74666, 40.70735 | From 1250: one white tomb and two big trees. From 1790: five white tombs in a white wall. From 2007: a crowd with forked sticks, and tents. |
| 2573 | Sof Omar Caves, 6.90653, 40.84536 | From 1200: a river going into a tall cave, and a fire. From 1900: camels and a market on top. From 1972: a rubber boat and a tent. |
| 2574 | Abuna Yemata Guh, Tigray, 13.91528, 39.34306 | From 3000 BCE: tall red pillars of rock. From 550 CE: a door high up on the side of one. From 1450: people on the ledge. |
| 2575 | Temple of Yeha, 14.286, 39.019 | From 700 BCE: a tall stone box with a porch. From 550 CE: a thatched roof on it. From 1949: no roof, and a church next door. |
| 2576 | Ura Kidane Mehret, Lake Tana, 11.6882, 37.338 | From 1550: a big round thatched church by a lake, and narrow boats. From 1990: the same with a tin roof. |
| 2577 | The Iya, Benin City, 6.3286, 5.6189 | From 1460: crowds digging a red ditch. From 1600: a gate through the bank, and long red houses. From 1961: trees on the bank, and a road through it. |
| 2578 | Kwiambana, 11.0867, 6.5608 | From 1500: a hill with two tops, and round huts inside a wall. From 1810: the wall broken and the huts gone. |
| 2579 | Niger Delta Mangroves, 4.62, 7.27 | From 3000 BCE: small trees standing on their roots along a creek. From 1910: houses on posts, and palms with no trunks. From 2009: dark oil on the water. |
| 2580 | Oke Idanre, 7.1035, 5.0945 | From 1700: a long stair up to thatched houses between bald hills. From 1896: a school. From 1923: most of the houses gone. |
| 2581 | The Long Juju, Arochukwu, 5.395, 7.9028 | From 1750: a stream coming red out of a cave in a wood, and a line of people. From 1902: the cave half fallen in, and a small pale statue. |
| 2582 | Ogbunike Caves, 6.18586, 6.90608 | From 3000 BCE: a wide low cave with bats coming out. From 1995: a long stair down to it, and shoes in a row. |
| 2583 | The Alok Stones, Ikom, 6.317, 8.648 | From 200 CE: thirteen small stones with faces in a ring. From 1960: the same painted orange, blue and white, with people round them. |
| 2584 | Oldonyo Murwak, -3.363, 37.048 | From 1850: a hill on a plain with cows. From 1990: a ring of low houses and a crowd in red. |
| 2585 | Kano City Walls, 11.98215, 8.5132 | From 1400: a very high mud wall with points on top. From 1810: a gate through it. From 2010: lumps of it with a road through, and donkeys. |
| 2586 | Surame, 13.0892, 4.88985 | From 1530: a stone wall with a ditch of thorns and huts behind it. From 1715: low lines of stones and thorn trees. |
| 2587 | uMgungundlovu, -28.42845, 31.26723 | From 1835: a big ring of round houses with cattle in the middle. From 1838: black rings on the ground. From 1985: red rings on the ground and a few houses. |
| 2588 | Phoenix Settlement, Inanda, -29.70337, 30.97169 | From 1904: two iron houses, tents and bundles of paper. From 1985: burnt walls with small houses all round. From 2000: the two houses again. |
| 2589 | Lake Chad, 13.05, 14.05 | From 1870: an island in wide water, with white cows swimming. From 1985: a pool, grass, and a boat on dry land. |
| 2590 | Gombe Stream, -4.66958, 29.62333 | From 3000 BCE: chimpanzees at a termite hill by a lake. From 1960: two tents. From 1967: huts, and boxes of bananas. |
| 2591 | Gorillas, Cross River, 6.28333, 9.23333 | From 3000 BCE: gorillas in beds of leaves on a wooded hill. From 2009: a line of them walking past a box on a tree. |
| 2592 | Gashaka Gumti, 7.31, 11.58 | From 3000 BCE: chimpanzees at a hollow tree by a stream. From 2000: three huts, and people watching. |
| 2593 | Jozani Forest, -6.2714, 39.4186 | From 3000 BCE: red monkeys with white hair in a clearing, and a leopard. From 1985: a dark heap of charcoal, and a yellow sign. |
| 2594 | Amani, -5.1006, 38.6335 | From 1892: grey rocks with small purple flowers, and a tent. From 1902: a long white house with a balcony, and rows of plants. |
| 2595 | The Caravanserai, Bagamoyo, -6.44456, 38.90635 | From 1860: people sitting with tusks, and a line tied together. From 1895: a square yard with red roofs and ten long thatched ones beside it. From 1990: only the yard, and a green sign. |
| 2596 | Tendaguru, -9.7, 39.2 | From 1906: a few big bones and a tent. From 1909: four pink pits, and a line of people carrying parcels on their heads. From 1931: grassy hollows and trees. |
| 2597 | Moulay Idriss Zerhoun, 34.0545, -5.5226 | From 791 CE: a small domed tomb on a slope. From 1721: a big white building with green roofs and a square tower, and white houses. |
| 2598 | The Great Mosque of Taza, 34.21263, -4.01868 | From 1142: a mosque with green roofs and a tower behind. From 1292: a much longer one with two small domes. |
| 2599 | The Mosque of Tinmal, 30.98482, -8.22839 | From 1148: a brown fort with a fat tower over the door. From 1700: white arches and no roof. From 2023: stumps and heaps, and a scaffold. |
| 2600 | Lixus, 35.1978, -6.111 | From 700 BCE: seven houses, and two ships with horses' heads. From 60 CE: thirty square tanks and three red sheds. From 550 CE: tanks with grass in. |
| 2601 | El Gour, 33.85085, -5.30948 | From 300 BCE: a round stepped mound with people round it. From 1000: the same, lower, with grass on top. |
| 2602 | The Cave of Pigeons, Taforalt, 34.81383, -2.40375 | From 13000 BCE: a dark cave with fires and snail shells. From 1951: the floor in squares, a tent and boxes. |
| 2603 | God's Bridge, Akchour, 35.22838, -5.17559 | From 3000 BCE: a rock arch high over a narrow river, with monkeys on it. From 2004: people on the path underneath. |
| 2604 | Dragon Trees, Jbel Imzi, 29.765, -9.275 | From 1000 BCE: trees like umbrellas on red cliffs, and a rock with red goats. From 1996: a person on a rope, and a yellow tent. |
| 2605 | Khnifiss Lagoon, 28.045, -12.222 | From 1478: a small square tower between dunes and water, and a ship. From 1524: a stump in the sand. From 2006: crowds of flamingos, and an island with nests. |
| 2606 | Monk Seals, Cabo Blanco, 21.033, -17.0645 | From 1300: a beach covered in seals. From 1700: seals only by three caves. From 1997: a few seals, and two people and a tent on top. |
| 2607 | The Stone Minaret, Figuig, 32.11515, -1.23477 | From 1147: a low square stone tower among mud houses. From 1283: a tall one with eight sides. |
| 2608 | The Clock Tower, Casablanca, 33.5903, -7.61905 | From 1937: a white building with green roofs, a clock tower and a fountain. |
| 2609 | Tighmert Oasis, 28.94126, -9.95879 | From 1850: a mud castle with four towers, palms, and a line of camels. From 2003: no line, one camel and a blue sign. |
| 2610 | Our Lady of Victories, Tetouan, 35.56998, -5.37478 | From 1927: a yellow church with a bell tower by a round garden. |
| 2611 | Aghem n'Draa, 29.53477, 0.18347 | From 1000: a round stone fort with a ditch, and camels with brown sacks. From 1900: half of it fallen, with sand inside. |
| 2612 | Augustine's Olive Tree, Souk Ahras, 36.287, 7.953 | From 370 CE: a small olive tree on a hill with a person reading. From 1843: a bigger one inside a low wall, with houses all round. |
| 2613 | The Old Town of Boussemghoun, 32.86275, 0.0203 | From 1781: a heap of mud houses with a white tower, a gate and a big jar. From 1982: some of the houses without roofs. |
| 2614 | The Medracen, 35.7071, 6.4346 | From 300 BCE: a big round stepped tomb with columns, and a line of people. From 1850: the same, browner, with fallen stones. |
| 2615 | The Balconies of Ghoufi, 35.0526, 6.1673 | From 1400: three rows of houses on shelves in a gorge, with palms. From 1975: half of them fallen, and people on the other edge. |
| 2616 | Garet el Djenoun, 25.08086, 5.41624 | From 1500: a big red rock in sand with a few trees on top, and people by a fire. From 1935: people on a white rope up the front. |
| 2617 | The Great Mosque of Nedroma, 35.00819, -1.74706 | From 1145: a white mosque with nine red roofs and a yard. From 1348: the same with a square brown tower. |
| 2618 | Lake Tonga, 36.8399, 8.508 | From 3000 BCE: a blue lake with lily pads and ducks. From 1930: half of it mud, with a wide ditch. From 1983: lilies again, and a hut on legs. |
| 2619 | Tikjda, the Djurdjura, 36.4495, 4.124 | From 8000 BCE: cedars under a row of snowy peaks, and apes on the grass. From 1950: three houses with red roofs. |
| 2620 | The Arch of Caracalla, Tebessa, 35.404889, 8.122806 | From 214 CE: a square arch with four small shrines on top. From 535 CE: a wall on both sides and a door. From 1850: the wall, and the arch open. |
| 2621 | Taghit, 30.91856, -2.03239 | From 1300: a heap of red houses between palms and a big orange dune. From 1903: tents all round, and a small fort. From 1904: people walking up the dune. |
| 2622 | The Sunk Gardens of the Souf, 33.345, 6.899 | From 1450: one big hole in the sand with small palms and a line of people with baskets. From 1850: five holes full of palms, and white houses with domes. From 1990: one hole full of water, with dead trunks. |
| 2623 | The Stags of El Feija, 36.498, 8.325 | From 5000 BCE: red deer in a clearing in a wood. From 1990: a round fence, and a white house. |
| 2624 | The Oryx of Bou Hedma, 34.466, 9.655 | From 3000 BCE: white oryx under flat thorn trees. From 1906: no oryx, and some goats. From 1985: a few oryx, some ostriches and boxes. |
| 2625 | Chott el Djerid, 33.9507, 8.42 | From 450 BCE: a shallow lake with a sailing boat and pink birds. From 1878: white salt with camels and people with instruments. From 1985: a bank across it, stalls, a pink pool and a left boat. |
| 2626 | The Oasis of Gabes, 33.879, 10.0742 | From 77 CE: green beds with blue channels under palms. From 1985: brown beds, fewer palms and a pump house. |
| 2627 | Kbor Klib, 36.012524, 9.218704 | From 100 BCE: three pale stone blocks with round shields and stairs between. From 1850: the same, low and broken. |
| 2628 | The Water Temple of Zaghouan, 36.38709, 10.13113 | From 130 CE: a white half circle of columns under a green hill, with two round pools. From 700 CE: the same in ruins, and bits of a channel. |
| 2629 | The Yellow Hill of Chemtou, 36.49291, 8.58 | From 120 BCE: a small yellow tower on a yellow hill. From 150 CE: half the hill cut into big steps, with blocks and people. From 350 CE: a small church where the tower was. |
| 2630 | Tisavar, Ksar Ghilane, 33.00864, 9.61621 | From 188 CE: a small square fort in orange sand. From 1700: only its top edge showing, with goats. From 1900: the walls dug out, and two white tents. |
| 2631 | The Walls of Sfax, 34.73474, 10.7623 | From 849 CE: a long wall with teeth, towers and a gate, and boats. From 2000: palms and bright stalls in front of it. |
| 2632 | Jebel Tebaga, 33.40416, 10.17579 | From 8000 BCE: a red and cream ridge with stone cups and gazelles. From 1934: people by a rock, a tent and a table. |
| 2633 | The Red Line of El Kef, 36.15367, 8.64856 | From 8000 BCE: a grey bank with a dark band and a red line, and sheep. From 1991: a gold nail in the line, and people touching it. |
| 2634 | Jugurtha's Table, 35.74389, 8.3802 | From 108 BCE: a flat hill with cliffs and one stair, and red tents below. From 1750: three houses and a tower on top. From 1950: ruins, sheep and a white dome. |
| 2635 | Ksar Ouled Soltane, 32.78842, 10.51525 | From 1500: one yard of round-topped cupboards four high. From 1850: two yards. From 1997: a camera and some actors. |
| 2636 | The Snail Heap of El Mekta, 34.52881, 8.73103 | From 7500 BCE: a grey heap covered in white shells, and people round a fire. From 1930: a trench through it. |
| 2637 | The Three Temples of Sbeitla, 35.24047, 9.11947 | From 150 CE: three temples in a row behind a wall with a gate. From 647 CE: three stumps and fallen stones. From 1915: the temples again, with no roofs. |
| 2638 | The Works at Mantasoa, -19.0125, 47.83204 | From 1841: three long sheds round a stone furnace with a smoking chimney. From 1857: the sheds broken, and no smoke. |
| 2639 | The Church at Ambodifotatra, -17.00589, 49.84914 | From 1857: a pale church with a brown roof by the sea, and an iron altar on a cart. From 2023: a red roof and a path. |
| 2640 | Nosy Lonjo, -12.30269, 49.31922 | From 3000 BCE: a steep pale hill in the sea with fat trees and bats. From 1850: boats at the shore, and people up its side. From 2018: people in the water off a beach. |
| 2641 | Nosy Iranja, -13.6, 47.8203 | From 2000 BCE: two green islands joined by a strip of sand, with turtles. From 1909: a black and white lighthouse, three houses and boats. |
| 2642 | The Black Indri of Anjanaharibe, -14.735, 49.49 | From 8000 BCE: a wood with black lemurs in one tree and white ones in another. From 1909: two people by a small tree with red flowers. From 1994: five people round it. |
| 2643 | A Mahafaly Tomb, -24.72, 44.7 | From 1890: a square of stones with carved posts and horns on top, and people. From 1980: the posts painted, with an aeroplane on one. |
| 2644 | The Queen's Palace, Antananarivo, -18.92367, 47.5321 | From 1840: a tall wooden house with balconies on a hill. From 1873: the house in stone, with four towers. From 1996: the walls only, with the sky through them. From 2026: a blue roof on again. |
| 2645 | The Ditches of Bigo, 0.1532, 31.2612 | From 1400: red ditches and banks in rings, with huts. From 1800: the same worn and green, with cattle. From 1957: a trench in a mound, and tents. |
| 2646 | The Two Heaps of Ntusi, 0.0505, 31.2165 | From 1100: two brown heaps, three round pools and many cattle. From 1600: green heaps, and the pools nearly dry. |
| 2647 | The Salt Gardens of Kibiro, 1.6765, 31.2561 | From 1300: pale and brown squares under a red cliff, two smoking sheds and huts. From 1989: a square hole with people round it. From 2025: some tin roofs. |
| 2648 | The Nyero Rocks, 1.471528, 33.846222 | From 1000 BCE: a huge stone on a wall with red circles, and someone on a ladder. From 1900: more circles, and people with pots. From 1997: a board, and visitors. |
| 2649 | Kitum Cave, Mount Elgon, 1.031, 34.756 | From 20000 BCE: a shallow hollow in a cliff, with elephants. From 1000 BCE: a wide cave with huts and cattle. From 1987: elephants in the cave, and people watching. |
| 2650 | Garama Cave, Mgahinga, -1.3573, 29.63152 | From 1700: a low cave under a volcano, leaf huts and bamboo. From 1960: fields up to the cave. From 1991: bamboo again, with gold monkeys. |
| 2651 | Palabek Stone Fort, 3.4754, 32.6126 | From 1700: four rings of dry stone wall full of round huts. From 2023: the same rings, lower, with round floors in the grass. |
| 2652 | Naletale, -19.88144, 29.53047 | From 1650: a stone wall with zigzags and chequers on a hill, with huts inside. From 2018: the wall with gaps, and no huts. |
| 2653 | The Pits and Steps of Ziwa, -18.1353, 32.63678 | From 1600: a hill in stone steps with crops, and a round platform with a pit in it. From 1946: the steps grown over, and rings where the huts were. |
| 2654 | The Chilojo Cliffs, -21.4504, 32.078 | From 10000 BCE: a tall red cliff in pleats over a sandy river, with elephants. From 2025: more elephants, and people watching. |
| 2655 | The Bat Rock of Mavhuradonha, -16.442, 31.1734 | From 5000 BCE: a big rock with a cave and bats streaming out. From 2017: horses and riders watching. |
| 2656 | Mount Binga, Chimanimani, -19.77622, 33.06256 | From 1000 BCE: a pale mountain of leaning rocks with red paintings, and eland. From 1949: two people on top. From 2016: three people by a pool and a large brown frog. |
| 2657 | The Hydrobase, Saint-Louis, 16.0037, -16.5078 | From 1930: a red and silver seaplane leaving a river, two hangars and a crowd. From 2005: a white stone, and painted boats on the shore. |
| 2658 | The Church at Carabane, 12.55871, -16.699 | From 1897: a church with a stepped bell gable by a beach, with palms. From 1990: the walls with bare rafters. From 2019: the red roof on again. |
| 2659 | Sarpan, the Madeleine Islands, 14.6544, -17.472 | From 1444: a brown island with dark cliffs, white birds and a ship. From 1749: a man in a blue rock pool. From 2020: low baobabs and visitors. |
| 2660 | Podor Fort, 16.65677, -14.9566 | From 1854: a square yellow fort with round corner towers, and huts. From 1890: a steamer, painted boats and trading houses. From 2006: the fort repainted, with the flag of Senegal. |
| 2661 | The Rain House, Enampore, 12.5159, -16.44735 | From 1775: a round thatched house with a hole in the middle and water in it. From 1972: people on the roof with straw. From 2022: a grey roof with holes, and two tin roofs near by. |
| 2662 | The Mounds of Cekeen, 14.69833, -15.95622 | From 1000: a hut with people bringing sand. From 1050: a tall sand mound with people round it. From 2005: a grassy mound with goats. |
| 2663 | Lake Retba, the Pink Lake, 14.8331, -17.2387 | From 1975: a pink lake with canoes, people digging salt, and white heaps. From 2022: a green lake, canoes pulled up, a yellow pump and a pipe. From 2026: pink again. |
| 2664 | Old Rufisque, 14.7135, -17.2735 | From 1900: merchants' houses with balconies, heaps of peanuts, and trucks pushed along a pier. From 2005: three houses without roofs, goats, and canoes on the beach. |
| 2665 | Mole National Park, 9.2597, -1.856 | From 1800: elephants in a pool under a red slope, and donkeys along the top. From 1971: a lodge with a deck on the top. |
| 2666 | The Tenzug Hills, Tongo, 10.6695, -0.8155 | From 1700: a hill of boulders with a cave, and ring-shaped mud houses. From 1911: broken rings and a line of soldiers. From 1925: the houses whole again. |
| 2667 | Navrongo Cathedral, 10.88425, -1.07788 | From 1907: a small thatched chapel. From 1920: a long mud church with a bell tower and a tin roof. From 1973: women painting patterns on its walls. |
| 2668 | Larabanga Mosque, 9.22032, -1.85995 | From 1421: a small white mosque with cones and sticks, by a baobab. From 2002: a tower fallen in a heap. From 2003: the towers standing again. |
| 2669 | The Kakum Walkway, 5.35362, -1.38344 | From 8000 BCE: seven very tall trees over a forest, with monkeys. From 1997: rope bridges from tree to tree. |
| 2670 | The Bend of the Baoulé, 14.0484, -9.0763 | From 2000 BCE: a river bend round a rock shelter with people painting, elephants and antelope. From 1999: cattle, huts and small mounds of stones. |
| 2671 | Es-Souk, the town of Tadmekka, 18.7685, 1.1855 | From 1050: stone houses round yards by a dry river, a market and camels. From 2005: low walls, tents and people digging. |
| 2672 | Hamdullahi, 14.33095, -4.09558 | From 1821: a mud mosque beside a walled palace, among houses. From 1864: only the palace wall. From 2004: a mosque with towers, and two white tombs. |
| 2673 | Médine Fort, 14.37687, -11.36826 | From 1857: a small fort full of people, ladders on its walls, and a gunboat. From 1881: a station with a train. From 1992: the flag of Mali. |
| 2674 | The Great Mosque of Niono, 14.2519, -5.9815 | From 1948: a small mud mosque. From 1973: a large one with three towers in front and a taller one behind. |
| 2675 | The Komoguel Mosque, Mopti, 14.49389, -4.19667 | From 1935: a mud mosque with three towers in front. From 1980: grey cement on the top of its walls. From 2006: the cement gone, with ladders and heaps of mud. |
| 2676 | The Tata of Sikasso, 11.315, -5.6664 | From 1888: a thick red ring wall round a hill with a king's house, and people on the wall. From 1898: two gaps in the wall and a flag on the hill. From 2010: bits of wall, tin roofs, and the house on the hill again. |
| 2677 | Bafing Makana, 12.8333, -10.4167 | From 1960: a river with chimpanzees, hippos, big antelope and painted dogs. From 1990: huts and a field instead of the dogs. |
| 2678 | Lac Magui, 14.6468, -11.025 | From 1950: a brown lake up to the trees, with canoes. From 2003: the lake drawn back, with green gardens and cattle. |
| 2679 | The Elephants of Gourma, Lake Banzena, 15.6642, -2.586 | From 1990: elephants and cattle round a green lake. From 2009: elephants on cracked mud with dug holes. From 2010: the water again, with egrets and no cattle. |
| 2680 | Lake Débo, 15.3086, -4.0325 | From 1500: long boats with mat roofs on a wide lake. From 2004: cattle swimming across. |
| 2681 | Bamako Cathedral, 12.64368, -7.99935 | From 1927: half-high stone walls inside scaffolding. From 1936: a stone church with a dome, a red roof and a tower. |
| 2682 | Mandiakuy Church, 13.0167, -4.46309 | From 1936: a fallen mud church with chairs beside it. From 1958: a white stone church with two tall towers and a cross. |
| 2683 | The Kamablon, Kangaba, 11.9386, -8.4062 | From 1235: people sitting in rings round a king by a tree. From 1653: a small round painted hut with a thick straw hat. From 2012: its bare rafters, and people carrying a new roof. |
| 2684 | Kankou Moussa's Mosque, Gao, 16.2889, -0.0345 | From 1000: a long house with a row of pillars, and camels. From 1325: a mud mosque with a square tower. From 2005: rows of stumps, tents and people digging. |
| 2685 | Azougui, 20.5683, -13.1059 | From 1050: huts and a great many dogs by a cliff. From 1068: a square stone fort among palms. From 2000: low walls, a small stone tomb and palms. |
| 2686 | Kumbi Saleh, 15.76556, -7.96861 | From 1068: a crowded stone town round a mosque with a square tower. From 1980: low dug-out walls on a stony mound. |
| 2687 | Tegdaoust, 17.42447, -10.40993 | From 990 CE: a mud town with palm gardens under a bare brown mountain. From 1055: burnt houses, and many camels in the street. From 1970: low walls in the sand. |
| 2688 | The Birni of Zinder, 13.7934, 9.0004 | From 1856: a very thick town wall with a gate, and a palace among round boulders. From 2006: the palace with white patterns, and bits of the wall. |
| 2689 | The Zarmakoye's Palace, Dosso, 13.04761, 3.19668 | From 1904: a brown palace with a gate, a well and huts round it. From 2006: the palace in yellow with red patterns, and seven white graves. |
| 2690 | Yaama Mosque, 14.35958, 5.49922 | From 1962: a plain square mud mosque in a yard. From 1982: the same mosque with a dome and four striped corner towers. |
| 2691 | The Salt Pans of Kalala, Bilma, 18.69345, 12.8925 | From 1906: coloured salt pits, rows of salt loaves and a great many camels. From 2023: the same pits with fewer loaves and camels. |
| 2692 | Djado, 21.01592, 12.30841 | From 1500: a mud town going up a rock, with palms and a pool. From 2000: the town in ruins, with huts among the palms. |
| 2693 | Bura, 13.9005, 1.0408 | From 900 CE: rows of clay jars with little figures on top. From 1983: a tin roof over a pit of jars, and holes round it. |
| 2694 | Lougou, the Sarraounia's Village, 13.85741, 4.24265 | From 1899: a queen with spearmen in a village, and soldiers in lines. From 2006: a seated queen and people round a stone. |
| 2695 | The Giraffes of Kouré, 13.318, 2.585 | From 1996: a few giraffes, and cut wood. From 2016: many giraffes near green bean rows. |
| 2696 | Termit, 16.056, 11.257 | From 1960: white antelope in front of a black cliff. From 2012: a few antelope, tents and camels. |
| 2697 | Gadabedji, 15.05, 7.3 | From 1955: giraffes, oryx and ostriches by a pond. From 1990: cattle and tree stumps. From 2018: giraffes walking out of a wooden pen. |
| 2698 | The Doum Palms of Tamazalak, 17.7428, 8.0408 | From 1900: branching palms along a dry sandy river bed, and camels. From 2006: fewer palms, stumps, green gardens, and little ring walls round young trees. |
| 2699 | Ounsolo Pond, 14.0585, 0.5723 | From 1950: lions and antelope at a green pond with flat trees round it. From 2006: a smaller pond with canoes, huts and smoking racks. |
| 2700 | Lake Chad at N'Guigmi, 14.245, 13.1156 | From 1960: a mud town by a wide lake with reed boats. From 1984: dry pale ground with boats lying on it and camels. From 2006: green bushes all over the dry lake. |
| 2701 | The Islands of Ayorou, 14.7315, 0.911 | From 1950: canoes and swimming cattle by an island of painted mud houses. From 2006: the painted houses, with hippos and egrets. |
| 2702 | The Banks of the Mékrou, 12.3964, 2.8089 | From 23974 BCE: people chipping stones below a striped river bank, and elephants. From 1600: dye pits, blue cloth on poles and huts. From 2006: ladders against the striped bank, and tents. |
| 2703 | Tagalagal, 17.84, 8.77 | From 7300 BCE: round pots, a fire and people grinding under a huge boulder. From 1980: a dig with strings under the boulder, tents and camels. |
| 2704 | The Dinosaur of Tiguidi, 16.3901, 7.5007 | From 1950: a few big bones in the sand under a red cliff, with people looking. From 1997: a whole long skeleton in a pit, with tents and white lumps. |
| 2705 | The Tombs of Madarounfa, 13.3042, 7.1512 | From 1890: a light over a low stone tomb, and people round it at a lake. From 2006: nine low stone tombs, some in the water. |
| 2706 | The Burial Grounds of Bourzanga, 13.668, -1.5421 | From 1300: clay jars in the ground by a village. From 1700: people round a shaft among standing stones on a hill. From 1996: the hill covered with standing stones. |
| 2707 | The Pictures of Pobé-Mengao, 13.887, -1.745 | From 1100: dark rocks with pale animals and figures, and people on ladders. From 2012: the same rocks, goats, and people at the ringing stones. |
| 2708 | The Marked Cliffs of Dramandougou, 10.84689, -4.55931 | From 1000: layered cliffs with zigzags and ladders, and people carving. From 2026: people looking at the cliffs across a field. |
| 2709 | Hippopotamus Pond, 11.568, -4.1641 | From 1900: a lake full of hippos and lilies, with elephants. From 1987: huts on the shore, and boats among the hippos. |
| 2710 | The House of the People, Ouagadougou, 12.37219, -1.52361 | From 1965: a round grey hall with forty pyramid vents on its roof, and two concrete elephants. From 2023: the same hall, darker, without the flags. |
| 2711 | Ouahabou Old Mosque, 11.68628, -3.09928 | From 1900: a mud mosque with a tall tower and a yard, and many people. From 2026: the mosque with ladders against it, and tin roofs round it. |
| 2712 | Barani Mosque, 13.16814, -3.89178 | From 1900: a mud mosque with three towers, and a line of people bringing mud. From 2026: the mosque finished, with people outside. |
| 2713 | Porto-Novo Great Mosque, 6.47174, 2.62811 | From 1925: a yellow and blue mosque like a church, with two towers. From 2009: the same mosque faded, and a white one with a green dome beside it. |
| 2714 | The Door of No Return, Ouidah, 6.32425, 2.08958 | From 1995: a tall red-brown arch on a beach, with lines of figures along its top. |
| 2715 | Koumi, 11.1324, -4.4296 | From 1900: mud houses with upper rooms, and leaf masks in the middle. From 2026: a few tin roofs among them. |
| 2716 | Taneka-Beri, 9.8529, 1.5073 | From 1900: round thatched houses with a pot on every roof, round a baobab. From 2022: a few tin roofs among them. |
| 2717 | The Underground Village of Agongointo, 7.1896, 2.0833 | From 1650: rooms cut in red earth under a row of huts. From 1998: a yellow digger, tents and ladders at the same rooms. |
| 2718 | The Aguégués, 6.4849, 2.5481 | From 1800: houses on stilts in brown water, and canoes. From 2020: the houses over green ground, with garden beds and round fish ponds. |
| 2719 | The Nki Clearing, 2.1942, 14.6042 | From 1950: elephants, gorillas and parrots in a forest clearing. From 2018: a wooden watching tower at its edge. |
| 2720 | Bouba Njida, 8.6203, 14.6155 | From 1932: striped elands, elephants and lions by a sandy river. From 2013: fewer elands, no elephants, and a few huts. |
| 2721 | The Turtle Beach at Ebodjé, 2.5665, 9.8236 | From 1900: big dark turtles crawling up a beach below the forest. From 2012: a fenced patch of eggs, huts and canoes. |
| 2722 | The Palace of Bafut, 6.08874, 10.11366 | From 1910: a tall straw-roofed shrine between bamboo houses, with a wood behind. From 1950: long red brick houses with tile roofs round the same shrine. |
| 2723 | The Great House of Bandjoun, 5.34972, 10.4096 | From 1600: a huge pointed straw roof on carved posts, between smaller houses. From 2005: black posts on a burnt floor. From 2008: the house again, with a museum outside the fence. |
| 2724 | The Lizard Tower of Goulfey, 12.3858, 14.9036 | From 1300: a square grey tower with a long stair, in a mud town. From 1500: a mosque beside it. From 2018: ladders and people with clay at the tower. |
| 2725 | The Palace of Rey Bouba, 8.6712, 14.1768 | From 1808: a high earth wall round huts and gardens, with one gatehouse and horsemen. From 2018: a few tin roofs inside. |
| 2726 | The Circles of Bidzar, 9.8522, 14.1136 | From 500 BCE: flat coloured marble with rings cut in it, and people carving. From 1971: a white quarry beside it. |
| 2727 | The Standing Stones of Djohong, 6.836, 14.692 | From 500 CE: two standing stones in a ring of people. From 2018: one of them lying down. |
| 2728 | The Stone Circles of Saa, 6.5117, 10.6783 | From 500 BCE: stones in rings, a square and a line, and people hauling one. From 2018: the same stones with cows round them. |
| 2729 | The Njock Tunnels, 3.5734, 10.9145 | From 1924: people digging a tunnel into a rock along a railway line. From 1927: a train at the tunnel. |
| 2730 | Waza National Park, 11.35, 14.62 | From 1968: giraffes, elephants, antelopes and lions round a small pond. From 2018: a bigger pond in green grass. |
| 2731 | The Lobé Falls, 2.88285, 9.8973 | From 1900: a river falling into the sea in four streams, with canoes. From 2018: straw shelters on the beach. |
| 2732 | Shum Laka, 5.8586, 10.0778 | From 20000 BCE: a wide rock shelter with a fire in it, in a forest. From 5500 BCE: graves at the back. From 2018: string squares, grass and cows. |
| 2733 | Darak, Lake Chad, 12.87768, 14.29698 | From 1985: a few huts on a low island, with canoes. From 2018: a crowded village with smoking ovens and more canoes. |
| 2734 | Suakin, 19.111, 37.3372 | From 1750: an island full of white coral houses, with ships and camels. From 1922: most of the houses in heaps. From 2018: two mended mosques and a few houses among the heaps. |
| 2735 | The Deffufa of Kerma, 19.6007, 30.4097 | From 1700 BCE: a huge mud-brick block with steps, in a walled town of huts. From 2018: the worn block with the lines of walls round it. |
| 2736 | Old Dongola, 18.2231, 30.7439 | From 850 CE: a two-storey hall on a hill and a white church. From 1317: the hall as a mosque, and granite columns. From 1969: the hall broken at the top, domed tombs and the columns. |
| 2737 | The Ruins of Ouara, 14.1833, 20.7 | From 1640: a round brick wall with a palace, a tower and huts inside, and a mosque outside. From 1850: the same walls broken. |
| 2738 | The Iron Ovens of Begon, 8.083, 16.262 | From 950 CE: fifty-three clay furnaces along a stream, some alight. From 2003: rings of clay and heaps of slag. |
| 2739 | The Iron Mines of Télé-Nugar, 10.0, 18.5833 | From 1500: a wide mine opening held up by rock pillars, with people digging. From 1911: the same opening, with bats. |
| 2740 | Toumaï's Desert, 16.2417, 17.4833 | From 2001: a dark skull and bones on sand, with four people and camels. From 2018: tents and more people. |
| 2741 | Korup, 4.974, 8.869 | From 1950: a rainforest river with monkeys and elephants. From 1989: a hanging footbridge over it. |
| 2742 | Bimbia, 3.9638, 9.2575 | From 2018: broken brick walls in a wood by the sea, steps, a small jetty and an island. |
| 2743 | Zakouma, 10.9, 19.8 | From 1963: a great herd of elephants by a pond. From 2010: a small herd with no calves. From 2018: a bigger herd with many calves. |
| 2744 | The Islands of Lake Chad, 13.47, 14.745 | From 1900: sandy islands with huts, papyrus, and big-horned cattle swimming. From 2018: green fields between two islands. |
| 2745 | Wadi Howar, 17.33, 27.3 | From 4000 BCE: a river with hippos, cattle and huts. From 2001: a dry sandy bed with gazelles and camels. |
| 2746 | The Temple of Soleb, 20.43636, 30.33404 | From 1350 BCE: a long sandstone temple with two gateways, courts of pillars and an avenue of stone rams. From 2018: some standing pillars and a broken gateway. |
| 2747 | Dokki Gel, 19.60738, 30.42413 | From 1550 BCE: a palace of hundreds of posts, half roofed, among round huts. From 1490 BCE: a square fort with temples. From 2018: low wall lines, a round floor with post holes and seven dark statues. |
| 2748 | Sai, 20.73657, 30.33195 | From 1400 BCE: a walled town on a grid by the river with a stone temple. From 1590: a small fort with round towers over its corner. From 2018: one fat tower among low walls. |
| 2749 | Banganarti, 18.16669, 30.78491 | From 1150: a red-brick church inside a wall with huts. From 2018: a modern roof over the church's remains. |
| 2750 | Al Khandaq, 18.60668, 30.56585 | From 1850: rows of two-storey mud houses, a red fort, boats and camels. From 2018: mostly broken houses and an empty river. |
| 2751 | Gala Abou Ahmed, 17.72, 29.75 | From 700 BCE: a great stone-walled rectangle in the desert with cattle coming in. From 1984: the walls broken, with camels. |
| 2752 | The Lake in Jebel Marra, 12.948, 24.259 | From 1000 BCE: a green crater lake with a white shore. From 2018: people and animals by the shore. |
| 2753 | Jebel al-Dair, 12.47, 30.68 | From 1900: two granite hills with a dry stream, kudu and baboons. From 2018: the same with people. |
| 2754 | Jakdul Wells, 17.64827, 32.86362 | From 1800: black hills, a dark pool, a pale dry stream and gazelles. From 2018: camels and two people. |
| 2755 | Dinder, 12.5213, 35.035 | From 1935: a bent pond full of birds with elephants and giraffes. From 2018: the pond without them. |
| 2756 | Al Radom, 9.8298, 24.8705 | From 1950: a river with hippos, buffalo, elephants and termite hills. From 2018: huts and cattle, and fewer animals. |
| 2757 | Muxima, -9.52066, 13.95961 | From 1650: a white church by a wide river with a fort on the hill and huts. From 2018: a great crowd and houses. |
| 2758 | Tchitundu-Hulu, -15.94064, 12.87931 | From 600 BCE: a great bald granite hill with engraved circles at its foot and a painted hollow near the top. From 2018: the same with cattle and visitors. |
| 2759 | Cuito Cuanavale Memorial, -15.15955, 19.1628 | From 2017: a round paved court with a flame, curved buildings, a tall double pillar, a wall of names and three old fighter planes. |
| 2760 | The First Big Fossils, Moulendé, -1.62806, 13.46472 | From 2008: a dug hillside of black slabs with golden fossils, people and crates. From 2018: the same with a sign and visitors. |
| 2761 | Dimba Cave, -5.29039, 14.87052 | From 100 BCE: a wide cave mouth with a fire and pots. From 1973: square pits in the cave floor, huts outside. |
| 2762 | Matupi Cave, 1.19333, 30.00846 | From 20000 BCE: a narrow cave in a cliff with grassland and antelopes outside. From 1974: a dig with tents, forest outside. From 2018: the cave in the forest. |
| 2763 | The Bat Cave at Lastoursville, -0.81399, 12.75194 | From 1929: a wide cave with people hiding round a fire and a stream of bats. From 2018: the bats and a few visitors. |
| 2764 | The Bangombé Reactor, -1.55278, 13.28472 | From 1972: a pit with a black lens of rock, two drills and trays of cores. From 2018: the pit with a fence round it. |
| 2765 | The Batéké Sand Cliffs, -2.11995, 14.033 | From 1900: pale and red sand cliffs round a wooded hollow in grassland, with duikers. From 2018: the same with visitors. |
| 2766 | The Upemba Lakes, -8.2425, 26.58 | From 1000: huts by a lake with floating papyrus, canoes and hippos. From 2018: brick houses among the huts. |
| 2767 | Lomami, -1.545, 25.1595 | From 1950: a brown river in forest with bonobos, lesulas and elephants. From 2018: tents and canoes. |
| 2768 | Moukalaba-Doudou, -2.592, 10.604 | From 1950: a river full of hippos, elephants and gorillas on grass below a wooded hill. From 2018: fewer hippos and elephants, and visitors. |
| 2769 | The Birougou Hills, -1.95, 12.3 | From 1950: a waterfall between wooded hills with monkeys and apes. From 2018: the same with visitors. |
| 2770 | Loango Beach, -2.25, 9.575 | From 1950: a beach with hippos in the surf, elephants, red buffalo, turtles and a whale. From 2018: the same with visitors. |
| 2771 | Mercury Island, -25.7195, 14.8328 | From 1830: a humped white island full of penguins and gannets. From 1905: people digging, heaps and three sailing ships. From 2018: huts and a wooden landing stage. |
| 2772 | The White Lady of the Brandberg, -21.11063, 14.66266 | From 100 BCE: a painted rock shelter among boulders, with people round a fire. From 2018: a railing and visitors. |
| 2773 | The Fish River Canyon Lookout, -27.58914, 17.61442 | From 2018: a low stone shelter with a wall and benches, and quiver trees. |
| 2774 | The Welwitschia Plains, -22.66935, 15.02814 | From 1000: small welwitschias on gravel with springbok and oryx. From 2018: big ones, and a ring of stones round the biggest. |
| 2775 | The Succulent Karoo, -27.28592, 15.75373 | From 1700: stony hills with small round plants, quiver trees and oryx. From 2018: the same covered in flowers. |
| 2776 | The Okaukuejo Waterhole, Etosha, -19.181, 15.91567 | From 1850: a pool with elephants, zebras, giraffes and antelopes. From 2018: a wall with benches, thatched huts and a round tower. |
| 2777 | Deception Valley, -21.428, 23.798 | From 1900: a pale dry pan with oryx, springbok and lions, and grass houses. From 2018: tents instead. |
| 2778 | The Linyanti Swamp, -18.29548, 23.90867 | From 1900: a swamp with islands and papyrus, elephants, hippos and zebras. From 2018: more elephants. |
| 2779 | Nyae Nyae, -19.66, 20.52 | From 1950: a ring of grass houses round fires, a baobab and giraffes. From 2018: some square houses, and cattle. |
| 2780 | Toutswemogala Hill, -22.2324, 27.199 | From 1000: a flat-topped hill with a round cattle yard, huts and a wall. From 2018: a pale disc, round floors and a broken wall. |
| 2781 | The Gcwihaba Caves, -20.02427, 21.3543 | From 1932: a cave full of dripstone with roots from the roof and people. From 2018: a sign and visitors. |
| 2782 | The Old Camp at Kalambo Falls, -8.6005, 31.2365 | From 8000 BCE: grass shelters and a fire by a bend of a river in a wood. From 2019: a square dig with two old logs, one notched on the other, and tents. From 2024: a sign and cattle. |
| 2783 | Lealui, the King's Mound, -15.2233, 23.019 | From 1890: a big thatched palace inside a reed fence with points, on a mound in a grass plain with a canal. From 2018: the same mound in a lake, with a black and white striped royal barge and canoes. |
| 2784 | The Chirundu Fossil Forest, -16.04, 28.67 | From 2018: stone tree trunks broken into rounds on red gravel. |
| 2785 | Ing'ombe Ilede, the Sleeping Cow, -16.1603, 28.8028 | From 1450: a baobab lying on its side, with huts, cattle and mats of copper, beads and gold. From 2018: the same tree with a sign, visitors and huts further off. |
| 2786 | The Mwela Rock Paintings, -10.1905, 31.2165 | From 1 CE: a leaning rock wall with red paintings in a wood, and people round a fire. From 2018: a sign and visitors. |
| 2787 | The Source of the Zambezi, -11.36958, 24.30932 | From 1850: a small pool with a stream running off through tall forest, and monkeys. From 2018: a path and a stone with a plaque. |
| 2788 | The Bangweulu Swamp, -11.9546, 30.2354 | From 1900: reed islands in a swamp with shoebills, black lechwe, huts and canoes. From 2018: a few tents. |
| 2789 | The Kafue Flats, -15.83, 27.243 | From 1900: hundreds of lechwe by a wide lake with flamingos, cranes and hippos. From 2018: fewer lechwe, and cattle. |
| 2790 | The Bat Forest, Kasanka, -12.588, 30.242 | From 1950: a small dark wood with a long ribbon of bats over it. From 2018: a wooden platform on posts. |
| 2791 | The Lower Zambezi, -15.677, 29.47 | From 1900: a river with sand islands, crocodiles, hippos and elephants under tall trees. From 2018: a canoe and tents on decks. |
| 2792 | The Mutinondo Rocks, -12.465, 31.292 | From 1900: three great bare granite domes in woodland with antelopes. From 2018: huts and walkers. |
| 2793 | The Dag Hammarskjöld Memorial, -12.9746, 28.52233 | From 2018: a stone cairn in a ring of shrubs, a small museum, three flags and a belt of pines. |
| 2794 | The Luangwa Fossil Beds, -12.4542, 32.0466 | From 2009: grey gullies with three two-tusked skeletons, diggers and tents. From 2018: a sign and visitors. |
| 2795 | The Sitwe Fossil Beds, -10.8277, 33.1876 | From 2009: red gullies with a long thin skeleton and a stout one, diggers and tents. From 2018: a sign and visitors. |
| 2796 | Kubu Island, -20.8945, 25.824 | From 1600: a rocky island with bare baobabs on a white pan, a curved stone wall and small cairns. From 2018: the wall lower, and tents. |
| 2797 | Moremi Gorge, -22.6075, 27.4395 | From 1800: a red gorge with a thin waterfall, a green pool and vultures on the rim. From 2018: a path of slabs and visitors. |
| 2798 | Manyikeni, -22.2333, 34.8083 | From 1300: a low stone ring with huts in it and many huts round it, a gong and cattle. From 2018: the ring alone in a clearing. |
| 2799 | Chibuene, -22.0345, 35.3265 | From 800 CE: a palm beach with three dhows, huts, mats of bowls and a small furnace. From 2018: canoes, one dhow and houses. |
| 2800 | The Star Fort, Ibo, -12.33861, 40.58194 | From 1795: a white five-pointed fort with guns, a chapel and low houses, by a beach. From 2019: the same, greyer, with Mozambique's green. |
| 2801 | Chinhamapere, -18.96593, 32.84752 | From 200 CE: a rock wall under two boulders, painted with archers, in a hillside wood. From 2018: visitors. |
| 2802 | The Nyika Plateau, -10.59, 33.795 | From 1900: rolling grass with zebra, roan, flowers, a stream and a small wood. From 2018: four wooden cabins. |
| 2803 | The Fig Trees at Nkhotakota, -12.93149, 34.29802 | From 2018: two great fig trees with rings of white stones, among houses. |
| 2804 | The Malape Pillars, -15.09616, 35.36218 | From 1800: a crowd of striped sandstone pillars with caps. From 2018: visitors, a sign and houses. |
| 2805 | Lake Chilwa, -15.33, 35.665 | From 2000: grass houses on rafts, canoes, reeds and birds on a grey-green lake. From 2018: the same stranded on cracked mud, with cattle. From 2024: the lake back again. |
| 2806 | Lac Salé, -11.3753, 43.373 | From 1800: a round lake in a crater with a tan shore, palms and huts. From 2018: the lake greener, with a railed lookout. |
| 2807 | The Karthala Crater, -11.766, 43.3647 | From 2000: a grey crater with stepped walls and a green lake, and tents on the rim. From 2006: the floor glowing orange. From 2018: the floor grey, with puffs of steam. |
| 2808 | Lake Dzialandzé, -12.2255, 44.4321 | From 1700: a small dark lake in a wooded crater. From 2018: clove trees on one side. |
| 2809 | Lake Dziani Boundouni, -12.3788, 43.8483 | From 1700: a heart-shaped green lake with grebes, in a wooded rim. From 2018: a hide and clearings. |
| 2810 | The Livingstone's Bat Roost, Mohéli, -12.30667, 43.69417 | From 1700: a bare tree hung with large black bats in a wood on a slope, more overhead. From 2018: a banana patch below. |
| 2811 | The Ylang-Ylang Gardens, Anjouan, -12.2, 44.513 | From 1920: rows of low bent trees with yellow flowers and a thatched shed with two copper stills. From 2018: a tin roof and steel stills. |
| 2812 | Nyumbadju, -11.8028, 43.3069 | From 1895: a white house with a verandah and red roof, a factory with a chimney, orchids in pots and four old tombs. From 2018: broken walls in the wood, and the tombs. |
| 2813 | The Palace of Mbaé Trambwé, -11.62222, 43.36559 | From 1850: a stone palace with a tower by a square with stone benches and a white gate, tombs and thatched houses. From 2018: the palace in ruins, tin-roofed houses. |
| 2814 | The Turtle Beach, Itsamia, -12.3707, 43.8693 | From 2018: a pale beach with green turtles and their tracks, hatchlings, palms and a village. |
| 2815 | The Islets of Mohéli, -12.3854, 43.7383 | From 2018: a wooded islet with a tongue of sand in blue sea, a whale and her calf, and boats. |
| 2816 | The Coelacanth Coast, -11.844, 43.2868 | From 1960: a black beach with outrigger canoes and people round a big blue fish. From 2018: a board with the fish's picture, and stone houses. |
| 2817 | The Simamboini Mangrove, -11.927, 43.4428 | From 2018: a creek through mangroves on stilts, with canoes and birds. |
| 2818 | The Salt Crater, Pedra de Lume, 16.7732, -22.9014 | From 1830: a wide tan crater with a few pink, white and blue pans. From 1925: a ropeway with buckets over the edge and more pans. From 2018: posts without wire, and thatched sheds. |
| 2819 | Ngwenya, -26.2023, 31.0337 | From 23000 BCE: a red cliff with a low cave in a green hill, people with lumps of red. From 1970: a stepped red pit with yellow diggers, a shed and trucks. From 2018: the pit holding a green lake. |
| 2820 | The Cova Crater, 17.10776, -25.06271 | From 1850: a round crater with a patchwork floor, stone houses and cattle. From 2018: many more trees round the rim. |
| 2821 | Chã das Caldeiras, 14.96719, -24.36687 | From 2010: houses and round huts among vines on black ash. From 2015: a black lava tongue over half the village. From 2018: people and barrels back beside it. |
| 2822 | The Square, Nova Sintra, 14.87, -24.696 | From 1900: a square with a red-roofed bandstand, flower hedges, low painted houses and a church. From 2018: lamps. |
| 2823 | The Plató, Praia, 14.91769, -23.50914 | From 1900: a square with palms, a cream church with two towers and a yellow town hall with a clock. From 2018: the bandstand replaced by a statue. |
| 2824 | The Square, São Filipe, 14.8951, -24.5002 | From 1900: painted houses with balconies and a pale blue church above a brown cliff and black beach. From 2018: a bandstand in the square, people on the beach. |
| 2825 | The Museum of Resistance, Tarrafal, 15.26414, -23.74387 | From 2018: a walled rectangle with an arched gate, six long low buildings and trees. |
| 2826 | The Loango Memorial, -4.65305, 11.84527 | From 2018: a pale stone on steps between two rows of mango trees. |
| 2827 | Conkouati Beach, -4.0069, 11.2245 | From 2018: a pale beach with elephants and turtles, and tall forest behind. |
| 2828 | Raso, 16.6092, -24.5961 | From 2018: a bare brown island above black cliffs, small brown larks and seabirds. |
| 2829 | The Court of the Makoko, Mbé, -3.306, 15.895 | From 1880: a fenced yard with a thatched hall, a red canopy, drums and a French flag. From 2018: a tin-roofed hall. |
| 2830 | Qohaito, 14.86647, 39.42995 | From 500 CE: a stone building with twelve pillars on a stepped platform, houses and camels. From 2018: four pillars standing among blocks. |
| 2831 | The Tombs of Ghirza, 30.94776, 14.55497 | From 330 CE: six small stone tombs with columns round them on a sandy slope, and camels. From 2018: one tomb standing, the rest broken, with stones lying about. |
| 2832 | The Square of the Cisterns, Ptolemais, 32.7069, 20.9518 | From 350 CE: a raised square with columns all round, small well heads and an arch beside it. From 2018: rows of humps with holes in them, and three columns. |
| 2833 | The Haua Fteah, 32.9001, 22.0514 | From 20000 BCE: a very wide cave under a cliff, with people round a fire. From 1900: goats in the cave and a low ring of stones. From 2010: a square trench with rails and people beside it. |
| 2834 | Qasr al-Haj, 32.04466, 12.16482 | From 1250: a round mud building with four rows of small doors round a yard, and camels outside. From 2018: the same with a worn top. |
| 2835 | The Old Mosque, Awjila, 29.12764, 21.29089 | From 1180: a low mud mosque with twenty-one pointed domes among palms, and camels. From 2018: the same, paler. |
| 2836 | Lady Mary's Square, Tripoli, 32.8984, 13.1759 | From 1900: a small square with a cream church and a bell tower. From 2018: tables in the square. |
| 2837 | Venn's Town, -4.65488, 55.44438 | From 1880: long low thatched houses either side of a path on a wooded ridge, and children. From 2018: low broken walls, and a thatched viewing place at the end. |
| 2838 | The Dauban Mausoleum, Silhouette, -4.49306, 55.25137 | From 1930: a small white temple among palms by a beach, with people and tortoises. From 2018: more tortoises. |
| 2839 | The Ruins at Farenya, 10.2878, -13.9816 | From 2018: broken stone walls and a cannon above a river, with thatched houses beyond. |
| 2840 | The Pond at Baro, 10.613, -9.7025 | From 1930: a pond full of people with nets, big trees and round huts behind. From 2018: the same with some tin roofs. |
| 2841 | Niani, 11.37651, -8.38721 | From 1340: a walled palace with a gold umbrella among round huts, under a hill with a wall on it. From 2018: a hill, a well, a small tree in a ring of stones and low walls. |
| 2842 | The Crowning Hut, Fougoumba, 10.86831, -12.11345 | From 1800: a big thatched hut with people in a ring and a man in white. From 2018: the same hut, with a white mosque beside it. |
| 2843 | A Bassari Village, 12.37611, -12.92167 | From 1930: two rows of round stone huts on a hilltop, with masked dancers and a fire. From 2018: the same without the fire. |
| 2844 | The Lady of Mali, Mount Loura, 12.113, -12.2597 | From 1937: a tall rock like a woman standing in front of a long cliff, with trees below. From 2018: the same, with two visitors. |
| 2845 | The Vine Bridge, Bossou, 7.637, -8.5085 | From 1900: a bridge of woven vines between tall trees over a brown river, and chimpanzees. From 2018: the same with more people. |
| 2846 | A Pool at Badiar, 12.6, -13.3 | From 1800: a round pool in dry grassland with hippos, elephants, antelopes and birds. From 2018: the same with fewer animals. |
| 2847 | The Taking of the Stone, Glidji, 6.2551, 1.5993 | From 1750: a half ring of people in white before a fenced wood with a gate. From 2018: the same. |
| 2848 | The Granaries in the Cliff, Nok, 10.6815, 0.1199 | From 1800: a dark cave high in a red cliff with a row of round clay granaries and people. From 2018: the same with a ladder and no people on the ledge. |
| 2849 | The Iron Furnaces of Bassar, 9.2833, 0.8 | From 1700: a ring of tall clay furnaces with fire at the top, huts and a dark heap. From 2018: furnaces without fire, some broken, among grass and trees. |
| 2850 | The Sharpening Stone, Fazao, 8.75, 0.85 | From 1800: a bare grey rock among trees on a hillside, and elephants. From 2018: fewer elephants. |
| 2851 | The Burial Mounds of Randa, 11.842, 42.668 | From 3000 BCE: round black stone mounds with standing stones, and people round one. From 2018: a hole in the middle of one mound. |
| 2852 | The Abourma Rock Drawings, 11.90505, 42.48165 | From 4000 BCE: black rocks with pale drawings of elephants, a giraffe and cows. From 2018: the same, with visitors. |
| 2853 | Djibouti Station, 11.6045, 43.15205 | From 1917: a cream station with red roofs, and a steam train behind it. From 2018: the same without the train. |
| 2854 | Lake Assal, 11.6297, 42.3932 | From 1880: white salt beside a pale green lake, with a line of camels and heaps of salt. From 2018: the same with visitors. |
| 2855 | The Mangroves of Moucha Island, 11.7255, 43.2083 | From 1850: a creek lined with mangroves on a sandy island. From 2018: small cabins and white boats. |
| 2856 | Ras Siyyan, 12.4764, 43.3201 | From 1850: a red cone of a hill on a sandy spit with sea on both sides. From 2018: the same with some mangroves. |
| 2857 | The Day Forest, 11.7722, 42.6535 | From 1750: dark pointed juniper trees all over a green hillside, and cows. From 2018: fewer trees, many of them bare grey trunks, and the low walls of a house. |
| 2858 | Assamo, 11.03, 42.866 | From 1900: small antelopes with large ears on a brown stony hill. From 2018: the same with fewer antelopes. |
| 2859 | Djalelo, 11.387, 42.7814 | From 1900: long-necked antelopes standing on their back legs at thorn trees in a dry valley. From 2018: the same with goats. |
| 2860 | The Chimneys of Lake Abbe, 11.1446, 41.8842 | From 6500 BCE: the tips of stone towers sticking out of a lake, with canoes. From 2018: a row of tall stone towers on white ground, with cows and a small pool. |
| 2861 | River Number Two, 8.3317, -13.2023 | From 1780: a white beach and a winding river mouth under two wooded hills. From 2018: the same with cabins and people on the sand. |
| 2862 | Old Fourah Bay College, 8.49242, -13.20952 | From 1848: a red stone building of four floors with a grey roof. From 2018: the same building with no roof and empty windows, behind a fence. |
| 2863 | Bunce Island, 8.5699, -13.04035 | From 2018: low broken walls with two round towers and a row of guns on a wooded island. |
| 2864 | The Gateway to the Old King's Yard, 8.48867, -13.23806 | From 1819: a stone archway with writing over it in a red wall, and people in front. From 2018: the same archway painted white. |
| 2865 | Thaba Bosiu, -29.3515, 27.669 | From 1840: a flat-topped mountain with many round huts on it and a cliff all round. From 2018: the same with no huts and some low stone walls. |
| 2866 | The Black River Gorges, -20.423, 57.4306 | From 1600: a deep green valley with four waterfalls, and dodos on the edge. From 2018: the same with a viewing place and people. |
| 2867 | The Rusizi Delta, -3.3655, 29.2675 | From 1850: a brown river splitting in two before a blue lake, with forked palms and elephants. From 2018: the same without elephants, with canoes. |
| 2868 | The Southernmost Spring of the Nile, Gasumo, -3.91404, 29.83882 | From 1937: a small stream starting on a grassy hill, with huts and cows. From 2018: a stone wall at the spring and a small stepped pyramid on the hill. |
| 2869 | The Drums of Gishora, -3.36288, 29.92197 | From 1850: round fenced yards with dome-shaped grass houses, and a half ring of drums in front. From 2018: the same with two tin-roofed houses. |
| 2870 | The Queen Mothers' Wood, Mpotsa, -3.5827, 29.6168 | From 1850: a dark wood on a round hill, with grass huts below. From 2018: the same wood with small fields right up to it. |
| 2871 | The Livingstone and Stanley Rock, Lake Tanganyika, -3.4819, 29.35245 | From 1871: a grey rock with writing on it, two tents and many people. From 2018: the rock with a ring of white stones. |
| 2872 | Deim Zubeir, 7.7155, 26.1921 | From 2018: a long overgrown trench with a big tree beside it. |
| 2873 | The Nyakazu Fault, -3.8972, 30.1268 | From 1915: a deep cleft with tall pale cliffs and a thin waterfall, and tents on top. From 2018: the same with cows on top. |
| 2874 | The Karera Falls, -3.8302, 30.0784 | From 1900: two waterfalls side by side over a cliff, and a third one below them. From 2018: the same with visitors. |
| 2875 | The Kibira Forest, -2.92, 29.5 | From 1850: a steep hill covered in tall trees, with elephants at the bottom. From 2018: the same hill with rows of tea at the bottom. |
| 2876 | The Ruvubu, -3.13, 30.35 | From 1900: a brown river with hippos, and buffalo and elephants on the grass. From 2018: the same without the elephants. |
| 2877 | The Lake of Birds, Rwihinda, -2.5456, 30.0621 | From 1900: small grassy islands in a dark lake, with many birds. From 2018: the same with two canoes. |
| 2878 | Bushbushle, -1.263, 41.4337 | From 1900: a red dry plain with baobabs, many antelopes and a muddy pool. From 2018: the same with few antelopes. |
| 2879 | The Hobyo Dunes, 4.43537, 47.49358 | From 1900: a great white and orange dune over grassland, with ostriches. From 2018: the same with camels. |
| 2880 | The Old Lighthouse, Mogadishu, 2.0323, 45.3453 | From 1905: a tall white lighthouse in four steps on a rocky shore. From 2023: a broken tower with its stairs showing and rubble below. |
| 2881 | The Standing Stones of Bouar, 5.9676, 15.6115 | From 3000 BCE: grey standing stones on a low red mound, and people pulling another on a rope. From 2018: the same stones with some fallen, and cows. |
| 2882 | The Lengo Engravings, 5.6945, 22.8195 | From 2018: a long flat red-brown rock with pale antelopes, knives and circles cut in it. |
| 2883 | The Iron Makers of Pendere-Sengue, Bangui, 4.43306, 18.55481 | From 200 CE: three small clay furnaces by a stream, with dark heaps and round huts. From 2006: low heaps with three neat square holes and tin-roofed houses behind. |
| 2884 | The Tata of Ndele, 8.4041, 20.65126 | From 2018: broken brown walls of a big walled house, with trees growing inside. |
| 2885 | The Zinga Railway, 3.71464, 18.58655 | From 1930: a little train beside sheds on a river bank, and a white steamer. From 2018: rusty engines under a rusty shed, and a rusty wreck in the river. |
| 2886 | Notre-Dame Cathedral, Bangui, 4.36995, 18.578 | From 1937: a red brick church with two square towers and a round window. From 2015: the same with a bigger crowd. |
| 2887 | Providence Island, Monrovia, 6.3196, -10.80075 | From 1822: a huge tree on a small island, with white tents and boxes. From 2018: the same tree with round brick huts and curved stone steps. |
| 2888 | The Mbaere and the Bodingue, 3.762, 17.385 | From 1900: two brown rivers joining in tall forest, with gorillas and antelopes in a clearing. From 2018: the same with fewer elephants. |
| 2889 | An Aka Camp, Lobaye, 3.75, 18.4 | From 1900: a ring of small leaf houses round a clearing in tall trees. From 2003: the same with two square houses. |
| 2890 | The Gola Forest, 7.35, -10.65 | From 1900: a brown stream in tall forest, with small hippos on the bank. From 2016: the same with two visitors. |
| 2891 | The Sudd, 7.905, 30.915 | From 1900: wide blue channels between reeds, a camp full of cows, and elephants. From 2018: the same without the elephants. |
| 2892 | The Mbi Falls, 4.922, 17.6315 | From 1900: a wide waterfall in four parts, and a smaller one below. From 2018: the same with visitors. |
| 2893 | The Blue Lake, Nimba, 7.5403, -8.498 | From 1975: a huge stepped red hole with yellow machines at the bottom. From 2018: the same hole with a blue lake in it and trees on the steps. |
| 2894 | Zee Ain, 19.93062, 41.4428 | From 1600: a white hill covered in tall grey stone houses, with a stream and bananas below. From 2018: the same hill with most of the roofs gone. |
| 2895 | Rijal Almaa, 18.21246, 42.27342 | From 1850: dark tall stone houses with white lines and coloured windows, and a market in front. From 2018: the same houses with a few visitors. |
| 2896 | The Beehives of Kherfi, 20.8053, 40.7558 | From 1530: long low stone rows full of square holes, below a stone tower. From 2018: the same rows with some of them broken. |
| 2897 | Al-Azlam Fort, 27.0398, 36.0195 | From 1510: a square stone fort with four round towers, a line of camels and tents. From 2018: broken walls and one tower. |
| 2898 | Al-Muazzam Fort and Pool, 27.7405, 37.509 | From 1622: a big square pool of water with a small fort behind and a line of camels. From 2018: the same pool full of sand and the fort broken. |
| 2899 | Al-Buwayr Station, Hejaz Railway, 24.94714, 38.98893 | From 1908: a dark stone station with a steam train at it. From 2018: a rusty engine and bare carriages on the sand, and no rails. |
| 2900 | The Pool of Al-Jumaymah, Darb Zubaydah, 29.60556, 43.60374 | From 790 CE: a square stone pool with steps down one whole side, tents and camels. From 2018: the same pool half full, with camels. |
| 2901 | Bir Haddaj, Tayma, 27.63491, 38.55344 | From 550 BCE: a wide round well with wooden wheels all round it and camels pulling ropes. From 2018: the same well with paving round it and no camels. |
| 2902 | The Samallaqi Dam, 21.1293, 40.5123 | From 680 CE: a long stepped stone wall across a valley with a lake behind it. From 2018: the same wall with fields behind it. |
| 2903 | Dammam Well Number Seven, 26.32092, 50.12729 | From 1938: a tall steel tower with a shed and two round tanks. From 2018: a small steel pipe with red wheels in a ring of palms. |
| 2904 | The Khaybar Kites, 25.3376, 39.3403 | From 5000 BCE: long low walls on dark ground that lead gazelles into a star shape. From 2018: the same walls with gaps in. |
| 2905 | The Farasan Islands, 16.791, 41.9387 | From 1900: a pale shore with mangroves, flamingos, gazelles and a sailing boat. From 2018: the same with fewer gazelles. |
| 2906 | Wadi al-Disah, 27.6605, 36.49 | From 1900: a green valley with a stream and palms between tall red cliffs, and black tents. From 2018: the same without the tents. |
| 2907 | The Coral Coast of Haql, 29.1968, 34.9065 | From 1900: a bare shore beside bright shallow water full of coral, and a sailing boat. From 2018: the same with a white boat and visitors. |
| 2908 | Al-Ukhaidir Fortress, 32.44052, 43.60237 | From 775 CE: a huge square wall with round towers, and a palace against the front wall. From 2018: the same wall, crumbled along the top. |
| 2909 | The Gate of Wasit, 32.1905, 46.30829 | From 1234: a tall brick gate with two round towers, and a low school behind it. From 2018: the gate by itself. |
| 2910 | The Qishla, Baghdad, 33.34046, 44.38684 | From 1868: long two-storey barracks round a yard with a clock tower, and rows of soldiers. From 2018: the same with lawns, readers and book stalls. |
| 2911 | The Ziggurat of Nippur, 32.12696, 45.229 | From 2100 BCE: a three-storey stepped tower with stairs, inside a big walled yard. From 2018: a round hill with a little brick house on top. |
| 2912 | The Ziggurat of Aqar Quf, 33.35376, 44.20225 | From 1380 BCE: a five-storey stepped tower with stairs and a blue house on top. From 2018: a tall worn lump of brick on a neat square base. |
| 2913 | Bestansur, 35.3769, 45.6463 | From 7500 BCE: small flat-roofed mud houses close together, with ladders through the roofs. From 2017: a low mound with two dug holes and a white roof. |
| 2914 | The Shrine of Al-Kifl, 32.22696, 44.36732 | From 1330: a shrine with a cone in rings, a brick minaret and two roofed market streets. From 2018: the same with two blue minarets and a new mosque. |
| 2915 | The Hunchback of Mosul, 36.34297, 43.12682 | From 1900: a tall striped brick minaret that leans, and a mosque with a pointed roof. From 2025: the same minaret, and a mosque with a green dome and palms. |
| 2916 | Lalish, 36.77161, 43.30436 | From 1199: pale ribbed cones over a long temple in a green valley. From 2018: the same with more cones and more people. |
| 2917 | Wadi al-Salam, 32.008, 44.3145 | From 1900: a plain full of small graves and little domed rooms. From 2018: the same with blue and green domes and white headstones. |
| 2918 | The Mosul Gate, Amedi, 37.0913, 43.4845 | From 1200: a big stone gate in a cliff, with carved people by it and steps and mules going up. From 2018: the same gate with painted houses above. |
| 2919 | Kirkuk Citadel, 35.4702, 44.396 | From 1900: a round hill covered in flat-roofed houses. From 2018: the same hill nearly bare, with an eight-sided tomb and a mosque. |
| 2920 | The Oval Plaza, Jerash, 32.27748, 35.89072 | From 170 CE: an egg-shaped plaza with a ring of columns and a roofed walk, a long street, a big temple and a theatre. From 2018: the same with gaps in the ring and half the temple. |
| 2921 | Gadara, 32.6555, 35.6795 | From 530 CE: a tiled terrace with an eight-sided church, black and white columns, shops underneath and a black theatre. From 2018: the columns and low walls, and small black and white houses. |
| 2922 | Pella, 32.44929, 35.61537 | From 560 CE: a long church with a red roof and wide steps, and flat-roofed houses by a stream. From 2018: a few columns on a stone floor, low walls, fallen stones and sheep. |
| 2923 | Abila, 32.6809, 35.8694 | From 720 CE: a long church with a red roof and a porch. From 2018: two rows of black and white columns, some broken, in a field. |
| 2924 | Qasr al-Mushatta, 31.7379, 36.01025 | From 744 CE: a big square wall half built, with carved triangles at the front and brick rooms at the back. From 2018: low walls, and the brick rooms with most of their roofs gone. |
| 2925 | Al Qastal, 31.74746, 35.93776 | From 705 CE: a square palace with round towers and a small mosque with a round minaret. From 2018: low broken walls, and the mosque without its roof. |
| 2926 | Qasr Bshir, 31.3373, 35.9811 | From 305 CE: a square fort with four big towers, rooms round the yard, and horses outside. From 2018: the four towers, and broken walls and rooms. |
| 2927 | Shobak Castle, 30.53149, 35.56097 | From 1116: a castle with towers, halls and a church on a round hill. From 2018: the same hill with broken walls and towers with a band of writing. |
| 2928 | The Monastery at Lot's Cave, 31.0468, 35.5028 | From 691 CE: a church with a red roof on a shelf cut in a steep slope, with steps up to it. From 2018: the floor and low walls under a white shelter, and the cave behind. |
| 2929 | Dana, 30.6745, 35.6095 | From 1900: a stone village at the edge of a deep banded valley, with fields and woods behind. From 2018: the same with some houses fallen down. |
| 2930 | Mujib, 31.4663, 35.573 | From 1900: a narrow red gorge with a river running out into the sea, palms and wild goats. From 2018: the same with people wading up it. |
| 2931 | Azraq, 31.83377, 36.82129 | From 1960: a wide blue pool full of birds, with reeds, palms and buffaloes. From 1991: bare brown mud with three boats on it. From 2018: a smaller pool with reeds, a path on posts and a hut. |
| 2932 | The Black Desert, 32.42439, 37.32981 | From 100 CE: a black stony plain with written stones, a round grave, black tents, camels and goats. From 2018: the same with three visitors and a white tent. |
| 2933 | The Sea Wall of Batroun, 34.25507, 35.65551 | From 600 BCE: a long stone wall along the edge of the sea, with rock pools and low houses behind it, and two ships. From 2018: the same wall with gaps, a small church and houses with red roofs. |
| 2934 | Sidon Sea Castle, 33.56718, 35.37097 | From 1228: a castle with two square towers on a rock in the sea, and a narrow way out to it. From 2018: one tower with a tiny domed mosque on top, broken walls, and people on the way out. |
| 2935 | Anfeh, 34.361, 35.7268 | From 1283: a castle with twelve towers on a long cape cut off by two moats. From 2018: salt pans and tin windmills on the cape, with a few old walls. |
| 2936 | The Dog River Stones, 33.9555, 35.5975 | From 670 BCE: a pale cliff by a river with a few carved stones, and an army marching past. From 2018: more carved stones, and a humped stone bridge. |
| 2937 | The Norias of Hama, 35.13804, 36.74703 | From 1361: a huge wooden water wheel by a river with a line of arches behind it, and a smaller wheel opposite. From 2018: the same with more people. |
| 2938 | The Temple of Eshmun, 33.58567, 35.3979 | From 350 BCE: a high block of big stones with a columned temple on top, pools and an empty throne below. From 2018: the block without its temple, some pools dry, and orange trees. |
| 2939 | The Black Temple of Menjez, 34.6027, 36.25162 | From 262 CE: a black temple with a red roof in a walled yard. From 2018: the same in ruins among oak trees. |
| 2940 | The Temple on Mount Hermon, 33.4164, 35.8573 | From 300 CE: a small roofless building in an oval wall on a snowy mountain top. From 2018: low broken walls and a heap of stones. |
| 2941 | Tripoli Citadel, 34.4338, 35.8445 | From 1308: a long castle with towers on a hill, with low houses round it. From 2018: the same with more buildings inside and taller houses round it. |
| 2942 | The Palace of Ugarit, 35.6016, 35.7822 | From 1250 BCE: a palace of flat-roofed buildings round a court with a pool. From 2018: the same rooms as low walls in the grass. |
| 2943 | Ebla, 35.798, 36.797 | From 2350 BCE: a big court with two porches, a tower with stairs and a small room full of shelves. From 2018: low mud walls, the stairs and sheep. |
| 2944 | Dura-Europos, 34.7473, 40.7272 | From 100 BCE: a big gate with two square towers in a long town wall in the desert, and camels. From 2018: the gate with one tower lower, a broken wall and the low walls of rooms. |
| 2945 | Raqqa's Baghdad Gate, 35.9429, 39.0269 | From 1100: a brick gate with a row of little arches on top at the corner of a town wall with round towers. From 2018: the gate by itself with bits of mud wall. |
| 2946 | The Gate at Tel Dan, 33.24787, 35.65474 | From 1750 BCE: a white plastered gate with three arches inside a green bank, with steps up to it. From 2018: the gate in brown mud brick under a curved white roof. |
| 2947 | Qasr al-Hayr al-Sharqi, 35.07397, 39.07187 | From 728 CE: two square castles with round towers, side by side, a small tower between them and palm trees. From 2018: the big one in low ruins, the small one still standing, and goats. |
| 2948 | Apamea, 35.42, 36.4017 | From 180 CE: a wide paved street with columns and red roofs down both sides and one tall column in the middle. From 2018: lines of columns with no roofs in grass. |
| 2949 | Maaloula, 33.84457, 36.54609 | From 325 CE: flat-roofed houses in rows under a tall cliff with a narrow gap in it, and a small convent. From 2018: blue, yellow and white houses and a convent with three floors and a blue dome. |
| 2950 | Arwad, 34.8563, 35.8587 | From 1300: an island covered in houses with a castle in the middle, a thick wall by the sea and sailing ships. From 2018: taller houses, pieces of the wall and coloured boats in two harbours. |
| 2951 | Tartus Cathedral, 34.89174, 35.87862 | From 1290: a plain pale church with two square towers at the back and low houses round it. From 2018: the church in a yard with stone coffins and palm trees. |
| 2952 | Bar'am Synagogue, 33.04326, 35.41449 | From 220 CE: a stone synagogue with three doors, a half-round window and a porch of six columns. From 2018: its front wall standing with broken columns behind. |
| 2953 | Capernaum, 32.88078, 35.57537 | From 450 CE: a white synagogue above black houses, and an eight-sided church with a red roof near a lake. From 2018: the synagogue without its roof, low black walls and a modern eight-sided church on legs. |
| 2954 | Tabgha, 32.87389, 35.54869 | From 480 CE: a church with red roofs and a yard with a pool, and a floor picture of two fish and a basket in front. From 2018: the same with a long building behind it. |
| 2955 | Khirbat al-Minya, 32.8647, 35.5364 | From 715 CE: a square palace with round corner towers and a domed gate on its east side, and palm trees. From 2018: the same walls in low pieces, with a dark row of stones at the bottom. |
| 2956 | The White Tower of Ramla, 31.9276, 34.866 | From 1268: a tall square tower with arched windows on the edge of a big walled yard with a row of small domes. From 2018: the tower by itself, with a few arches and low walls. |
| 2957 | Mount Zion, 31.77172, 35.22895 | From 1850: low flat-roofed houses and a stone hall with a small minaret. From 2018: a round church with a pointed grey roof, four small turrets and a tall bell tower next to the hall. |
| 2958 | Belvoir Castle, 32.59556, 35.52146 | From 1180: a dark square castle with towers and a deep ditch, and a pale smaller castle inside it. From 2018: the same walls much lower, with a wooden bridge over the ditch. |
| 2959 | Caesarea, 32.5019, 34.8893 | From 10 BCE: a round harbour with two long stone arms and a lighthouse, a white temple on a platform, a racecourse and red-roofed houses. From 2018: a short old quay, a ring of sunk stones in the sea, a town wall and rows of seats. |
| 2960 | Bet She'an, 32.5028, 35.5023 | From 500 CE: a half-round theatre, a straight street with columns and red roofs on both sides and a steep hill at the end. From 2018: the theatre without its top, standing and fallen columns, and low walls. |
| 2961 | Nahalal, 32.6902, 35.1967 | From 1926: a round village with a ring road, small houses and tents in a circle and striped fields round it. From 2018: the same circle with big trees, long white sheds and striped fields. |
| 2962 | The Hula, 33.0763, 35.6064 | From 1900: a shallow lake with thick green reeds, houses made of mats and small boats. From 2018: the lake with a wooden path and a tower, and a big crowd of grey cranes. |
| 2963 | Mount Arbel, 32.8243, 35.4984 | From 1620: a high pale cliff with small doors in it and a dark wall with battlements halfway up. From 2018: the cliff with the doors and two broken pieces of wall. |
| 2964 | The Carpentry, Makhtesh Ramon, 30.6157, 34.8393 | From 100 CE: a dark hill covered in short stone prisms in a sandy desert, with a line of camels and some ibex. From 2018: the same hill with a wooden path up it. |
| 2965 | Har Karkom, 30.287, 34.7415 | From 2500 BCE: black rocks with pictures of goats and people on them round a ring of standing stones, with a crowd. From 2018: the same with a few stones fallen and three people. |
| 2966 | Timna, 29.7683, 34.9567 | From 1250 BCE: a red cliff split into huge columns, with a small temple, ovens and round holes in front. From 2018: the cliff with people, the holes and low temple walls. |
| 2967 | Lifta, 31.7958, 35.196 | From 1931: pale stone houses with arched windows on a terraced hillside above a stone pool with a crowd. From 2018: the same hillside with half the houses roofless and three people by the pool. |
| 2968 | Ein Kerem, 31.7664, 35.1609 | From 1900: a church with a red roof, a dome and a pointed bell tower on a terrace above flat-roofed houses, and a small mosque over a spring. From 2018: the same with more houses, all with red roofs. |
| 2969 | Thula, 15.5735, 43.8995 | From 1550: tall stone houses round a stepped pool under a high brown cliff with a stair up it to a castle, and a wall with round towers in front. From 2018: the same with the castle in low pieces and the wall worn down. |
| 2970 | Al-Hajjarah, 15.0675, 43.7176 | From 1150: a ring of dark tower houses with white window frames on top of a dark rock, with terraced fields below. From 2018: the same with taller houses. |
| 2971 | Jabal Bura, 14.872, 43.42 | From 1900: a steep valley full of trees with bare rounded hills sticking out, a stream and baboons beside it. From 2018: the same with more people by the stream. |
| 2972 | Hawf, 16.6322, 53.027 | From 1900: green hills with trees and low white clouds above a sandy beach and blue sea, with camels, cows and small boats. |
| 2973 | Ma'in, 16.1279, 44.8144 | From 300 BCE: a square walled city of flat mud houses in a sandy plain with two big gates and a line of camels. From 2018: the same square with broken walls, low room walls, standing stone posts and goats. |
| 2974 | The Amiriya, Rada, 14.4117, 44.8364 | From 1504: a white building with six domes, two rows of arches and outside stairs, in a ring of brown tower houses with a crowd. From 2018: the same with taller houses round it. |
| 2975 | Zafar, 14.212, 44.404 | From 300 CE: a stepped palace with bronze animals on top of a terraced hill, and a dam with a lake beside it. From 2018: the same hill with low walls on top, a few stone houses and a broken dam without water. |
| 2976 | Shibam and Kawkaban, 15.5036, 43.9013 | From 1900: a town on top of a high red cliff with a stair up to its gate, and a second town below. From 2018: the same with the gate and some houses broken. |
| 2977 | Jabal Iraf, 13.1234, 44.2597 | From 1900: a pale cliff with junipers, spiky plants with orange flowers, baboons and a leopard on top. From 2018: the same without the leopard. |
| 2978 | Haid al-Jazil, 15.1657, 48.4215 | From 1900: a mud-brick village crowded on top of a tall rock with a path winding up, in a valley with palm trees. From 2018: the same with a few houses broken. |
| 2979 | Al-Qarrah, 13.7226, 45.2985 | From 1700: a town of tall white houses with a wall round it on a white rock on top of a brown mountain, with a path winding up. From 2018: the same with some of the houses broken. |
| 2980 | The Mihdar Mosque, Tarim, 16.0545, 48.9984 | From 1915: a very tall, slim, pale mud minaret beside a mosque with arches, in a ring of brown mud houses with palm trees. From 2018: the same with a few more houses. |
| 2981 | The Sultan's Palace, Mukalla, 14.5315, 49.1274 | From 1925: a white palace with arches, balconies, two red roofs and a blue dome by the sea, with palm trees, sailing boats and white houses. From 2018: the same with boats without sails. |
| 2982 | The Palace of Seiyun, 15.9456, 48.7863 | From 1930: a big brown block of a palace with rows of arched windows and a round tower on each corner, inside a wall on a low hill. From 2018: the same, white all over. |
| 2983 | Bayt Baws, 15.2716, 44.2028 | From 1900: a stone village on a rock with cliffs on three sides and a gate at the back, with trees below. From 2018: the same with most of the houses broken and goats by the gate. |
| 2984 | Shabwa, 15.3694, 47.0249 | From 200 CE: a three-sided walled town with mud tower houses on stone feet and a temple with steps, and camels outside. From 2018: low stone platforms, broken walls and the temple steps. |
| 2985 | Timna of Qataban, 15.0201, 45.8057 | From 300 BCE: an oval walled town on a low mound with a big stone gate, a square with a carved stone and a temple. From 2018: the same mound with low walls, stones and goats. |
| 2986 | The Salt Pans of Aden, 12.848, 45.01 | From 1930: square salt pans in many colours, white heaps of salt, three windmills and flamingos in the shallow sea. From 2018: the same with one whole windmill and more flamingos. |
| 2987 | The Tanks of Aden, 12.7746, 45.0291 | From 1300: a row of round stone tanks full of water going down a steep brown valley, with a big one at the bottom. From 2018: the same tanks, empty. |
| 2988 | Habban, 14.3545, 47.0802 | From 1930: many tall mud houses round a rocky hill with a castle on it, a small white mosque and palm trees by green fields. From 2018: the same with taller houses. |
| 2989 | Al-Hawtah, 14.3836, 47.3989 | From 1930: a three-sided mud house with a white roof in a market with coloured stalls, a crowd and camels. From 2018: the same with fewer camels. |
| 2990 | Shuran, 14.0262, 48.3802 | From 1900: a brown volcano with a round green lake inside and a ring of trees round the water. From 2018: the same with people on the shore and swimming. |
| 2991 | Qana, 14.0066, 48.3265 | From 150 CE: a big dark flat-topped rock by the sea with a small castle on top, a port with houses below it and sailing ships. From 2018: the same rock with low walls and three boats. |
| 2992 | Queen Arwa's Mosque, Jiblah, 13.9221, 44.1459 | From 1111: a white mosque with a yard, a red minaret and a white one, a big white palace and rows of stone houses going up a green hill. From 2018: the same with taller houses and no palace. |
| 2993 | The Fort of Bayt al-Faqih, 14.5168, 43.3284 | From 1700: a white fort with four round towers and a brick gate on a sandy hill, with a market of sacks, camels and straw huts. From 2018: the same with worn walls and fewer people. |
| 2994 | The Sea Houses of Hudaydah, 14.7911, 42.942 | From 1900: a row of tall white houses with carved wooden window boxes by the sea, and sailing boats. From 2018: the same row with two houses broken and boats without sails. |
| 2995 | The Bridge of Shaharah, 16.1845, 43.7078 | From 1650: a small stone arch high up between two cliffs, with stone tower houses on both sides. From 2018: the same with a few houses broken. |
| 2996 | Sharma Beach, 14.825, 50.0361 | From 1900: a white beach with turtles in round nests, their tracks, tiny turtles by the water and brown cliffs behind. |
| 2997 | Wadi Hadramawt, 16.1659, 49.1001 | From 1900: a stony valley with green pools and palm trees under high brown cliffs, with ibex and camels. From 2018: the same without the camels. |
| 2998 | The Ashrafiya, Taizz, 13.5692, 44.0113 | From 1400: a white mosque with a big dome and two tall minarets in a town, and a castle on a high rock behind it. From 2018: the same with taller houses and the castle a little worn. |
| 2999 | Mokha, 13.3199, 43.2475 | From 1720: a white mosque with domes and a minaret of many rings, a market full of sacks and camels, and white houses. From 2018: the same mosque with most of the houses broken and some goats. |
| 3000 | Saada, 16.94, 43.7645 | From 1900: a round town of mud houses inside a fat mud wall with towers, and a white mosque with green and white domes. From 2018: the same with a few broken pieces of wall and houses. |
| 3001 | The House of the Rock, 15.441, 44.1252 | From 1790: a tall red-brown house with white window frames built on top of and around a tall rock, in a garden. From 2018: the same with more people. |
| 3002 | Baraqish, 16.0186, 44.8045 | From 500 BCE: an oval town on a low mound with a high stone wall full of square towers, and camels outside. From 2018: the same wall broken in places, with low walls inside and goats. |
| 3003 | The Terraces of Yemen, 15.7025, 43.552 | From 1700: a mountain cut into dozens of narrow green and yellow steps with stone walls, and a village of tower houses on top. From 2018: the same with a few houses broken and fewer people. |
| 3004 | Rustaq Fort, 23.3917, 57.4263 | From 1780: a tall brown fort with four round towers on a mound, inside a second wall with towers and a gate, and palm gardens all round. From 2018: the same without the goats. |
| 3005 | Al-Hazm Castle, 23.5508, 57.4728 | From 1715: a square sand-coloured castle with a fat round tower on two corners, a carved door, flags, cannons and a little stream to it. From 2018: the same with fewer people. |
| 3006 | The Hallaniyat Islands, 17.5125, 56.02 | From 1900: a bare brown island with a grey cliff on one side and white birds sitting all over the low end. |
| 3007 | Bar al Hakman, 20.813, 58.7265 | From 1900: wide brown mudflats with winding blue creeks, hundreds of wading birds, flamingos, low mangroves and pale dunes. |
| 3008 | Jabal Samhan, 17.1125, 54.7115 | From 1900: a huge banded cliff with a flat dry top and green slopes below, ibex near the edge and a leopard by a stone. |
| 3009 | The Daymaniyat Islands, 23.8593, 58.102 | From 1900: a low rocky island with a white beach, turtles in round nests, terns, and three little boats with sunshades. |
| 3010 | Ras al Jinz, 22.4215, 59.8345 | From 2200 BCE: a beach with two rows of small mud houses behind it, black reed boats, two of them with mat sails, and a few turtles. From 2018: the same beach with many turtle nests and only the bottoms of the houses. |
| 3011 | The Castle of Salut, 22.7484, 57.2295 | From 600 BCE: a small castle with square towers on a round hill, houses and palms below, and an old round stone tower in the field. From 2018: the same hill with low broken walls, and the round tower's base. |
| 3012 | Babak's Castle, 38.8365, 46.981 | From 830 CE: a castle with round towers on top of a sheer grey rock in a green forest, and steps going up. From 2018: the same with broken walls. |
| 3013 | The Ali Sadr Cave, 35.305, 48.301 | From 500 BCE: a hill with its top cut open, a blue lake winding between pale rock walls, pointed stones and a few people with a lamp. From 2018: the same with strings of little coloured boats and coloured lights. |
| 3014 | The Windmills of Nashtifan, 34.4316, 60.1748 | From 1850: two rows of tall mud walls on a low hill with upright wooden sails between them, and houses with two domes each. From 2018: the same with some walls broken and some sails missing. |
| 3015 | The Shrine of Bayazid, Bastam, 36.4842, 55.0003 | From 1313: a brick yard with arches and blue-edged gates, a banded minaret, two blue pointed roofs and a ribbed tower with a pointed top. From 2018: the same with fewer people. |
| 3016 | Ribat-i Sharaf, 36.26643, 60.65533 | From 1154: a long brick inn with round towers and two yards one behind the other, each with four tall arches, and a line of camels outside. From 2018: the same with lower walls and some roofs gone. |
| 3017 | The Qaisariye Bazaar, Lar, 27.6838, 54.3385 | From 1615: a long covered bazaar in the shape of a cross with rows of little domes and a big dome in the middle, among flat houses with wind towers. From 2018: the same without the camels. |
| 3018 | The Blue Mosque, Tabriz, 38.0735, 46.3008 | From 1465: a deep blue mosque with a light blue dome, a tall arched front and two minarets. From 1780: the brown front standing alone with broken walls behind it. From 2018: the same front with plain brick domes behind it and some blue edges. |
| 3019 | The Shrine of Imam Reza, Mashhad, 36.288, 59.6157 | From 1690: a gold dome with gold minarets beside a blue dome with blue minarets, and two arcaded yards. From 2018: the same with five yards, more minarets and a wide paved square. |
| 3020 | The Risbaf Mill, Isfahan, 32.6387, 51.6682 | From 1932: a big brick mill with a red-brown ridged roof, a two-storey front with round ends and a clock, and two smoking chimneys. From 2018: the same, darker and without smoke. |
| 3021 | The Temple at Kangavar, 34.50133, 47.9593 | From 600 CE: a huge square stone platform with short fat columns all round, a double stair on one side and a temple in the middle. From 2018: the same platform worn down to earth with one good corner of wall and columns. |
| 3022 | Chahar Qapi, Qasr-e Shirin, 34.52226, 45.57904 | From 610 CE: a square stone hall with four big arches under a dome, with low rooms round it. From 2018: the same without its dome, the walls broken and only the bottoms of the rooms. |
| 3023 | Konar Sandal, Jiroft, 28.4494, 57.7784 | From 2500 BCE: a stepped mud-brick citadel with a long stair, houses and palm trees round it and a row of green pots. From 2018: a rounded earth mound with some dug-out rooms. |
| 3024 | The Top of Mount Damavand, 35.95437, 52.11034 | From 1900: a snow-striped cone with a small crater on top, yellow patches and white smoke, and climbers in a line. |
| 3025 | Lake Hamoun, 31.03, 61.25 | From 1900: a low island with reed houses in a blue-green lake with reeds, reed boats, cows and birds. From 2001: the same island on dry pale ground, with the boats left lying. |
| 3026 | The Harra Forest, Qeshm, 26.83, 55.72 | From 1900: low green mangroves on mud with a wide winding creek, little boats with sunshades and wading birds. |
| 3027 | Ganjali Khan Square, Kerman, 30.29059, 57.07813 | From 1631: a long square with arcades all round and a pool in the middle, a bazaar with a row of small domes, a bath with flat domes and an inn with a tall blue-edged arch. From 2018: the same with taller trees and no camels. |
| 3028 | Agha Bozorg Mosque, Kashan, 33.97844, 51.4452 | From 1850: a mosque with a big brick dome, two blue minarets on a tall arch and a sunken garden yard with arches round it. From 2018: the same with taller trees in the yard. |
| 3029 | The Tomb of Omar Khayyam, Nishapur, 36.16592, 58.82224 | From 1963: a tall white marble shape of crossing curved ribs with blue panels, standing in a round pool in a garden. From 2018: the same with taller trees. |
| 3030 | Tepe Sialk, Kashan, 33.9689, 51.4047 | From 2900 BCE: a stepped mud-brick platform with a long stair and a small white house on top, on a low mound with houses. From 2018: the same worn soft and round, with a few dug-out rooms. |
| 3031 | Naqsh-e Rostam, 29.98869, 52.8745 | From 410 BCE: a cliff with four big cross-shaped tombs cut in it and a square stone tower in front. From 300 CE: the same with carved panels of horsemen below each tomb. From 2018: the same with visitors. |
| 3032 | The Karaftu Caves, 36.333, 46.8775 | From 300 BCE: a pale cliff with rows of windows and a big arched cave mouth, wooden stairs up the front, sheep below. From 2018: the same with grey metal stairs. |
| 3033 | Istakhr, 29.9808, 52.9085 | From 985 CE: a walled oval town on a low mound with round towers, a mosque with rows of columns with bulls' heads, and camels. From 2018: a bare mound with one standing column, fallen stones and goats. |
| 3034 | Kuh-e Khwaja, 30.9378, 61.245 | From 300 CE: a flat-topped black hill above blue water with a brown courtyard palace on its slope, a domed fire temple and two white tombs on top. From 2018: the same palace broken, on dry ground. |
| 3035 | The Mountains of Khabr, 28.795, 56.4 | From 1900: a banded limestone mountain with snow on top, dark junipers, wild goats and a leopard. |
| 3036 | The Valley of Stars, Qeshm, 26.8703, 56.1236 | From 1900: a winding sandy canyon between ribbed yellow walls with mushroom-shaped pillars. |
| 3037 | The Lake on Top of Sabalan, 38.2675, 47.8367 | From 1900: a brown and white volcano top with a small blue lake in the crater and big rocks round it. |
| 3038 | The Jashak Salt Dome, 28.2646, 51.7 | From 1900: a white, grey and pink striped hill of salt with white gullies, salt spikes and a hanging salt fall. |
| 3039 | The Great Wall of Gorgan, 37.2605, 55.0103 | From 500 CE: a long red brick wall with towers and a ditch of water in front, and a square fort behind it with six long barracks and rows of soldiers. From 2018: a low strip of earth across fields with two dug-out pieces of red brick wall, and sheep. |
| 3040 | Izadkhast Castle, 31.51126, 52.12746 | From 1650: a town of mud houses packed on a long steep rock above a green river valley, a wooden bridge to its gate and a square inn across the river. From 2018: the same with broken houses and fewer people. |
| 3041 | Narin Castle, Meybod, 32.226, 54.0145 | From 500 CE: a mud castle of three rings of walls one inside the other with round towers and a tall block in the middle, and small domed houses round it. From 2018: the same with worn and broken walls. |
| 3042 | The Tarikhaneh Mosque, Damghan, 36.16444, 54.35417 | From 1028: a square brick courtyard with short fat round pillars, rows of small domes on one side and a tall banded minaret with a balcony. From 2018: the same with the minaret's top missing. |
| 3043 | Masuleh, 37.155, 48.9895 | From 1850: rows of yellow houses up a steep green hill, each row's flat roof a street for the row above, with red flower boxes and stairs between. From 2018: the same with a few more people. |
| 3044 | Abyaneh, 33.585, 51.5905 | From 1350: red mud houses up a red hill with wooden balconies, a small domed mosque, a blue pointed roof and a fort on top, and trees below. From 2018: the same with a lower fort. |
| 3045 | The Borujerdi House, Kashan, 33.97445, 51.4406 | From 1857: a house round a courtyard with a long pool, a big arched hall with a dome and six little domed openings, and three wind towers. From 2018: the same with more people. |
| 3046 | The Marble Palace, Ramsar, 36.90353, 50.6542 | From 1937: a small white palace with columns, a red roof and two lions, a round fountain, cypresses, palms and orange trees in front of a wooded hill. From 2018: the same with taller trees. |
| 3047 | Taq-e Bostan, 34.3876, 47.132 | From 620 CE: a tall cliff with two arched caves with carved kings, steps along the top, a pond in front, horses and deer. From 2018: the same with little boats on the pond. |
| 3048 | The Girl's Bridge, Pol-e Dokhtar, 33.15996, 47.71594 | From 270 CE: a high stone bridge with eight arches over a green river, and camels crossing. From 2018: one tall arch on the bank and a row of stumps. |
| 3049 | Kul-e Farah, 31.872, 49.928 | From 800 BCE: a valley with rocky sides, big stones covered in rows of small carved people, a line of people and sheep walking in and a fire. From 2018: the same stones with a few visitors. |
| 3050 | Siraf, 27.665, 52.3467 | From 900 CE: a seaside town of tall pale houses with wooden roof edges, a mosque with a courtyard and a square tower, and many sailing boats. From 1100: low broken walls along the shore and a few boats. From 2018: the same walls with a small castle with round towers, new low houses and rows of graves cut in the hill. |
| 3051 | The Arg of Karim Khan, Shiraz, 29.6177, 52.5447 | From 1767: a square brick castle with four round patterned towers, rooms round a yard with a long pool and orange trees. From 2018: the same with more people and no horses. |
| 3052 | The Tomb of Ferdowsi, Tous, 36.4862, 59.5176 | From 1934: a white stone cube with columns and carved bulls on wide steps, a statue, and a long pool with fountains and cypresses. From 2018: the same with taller trees. |
| 3053 | The Mosque of Zuzan, 34.35544, 59.8769 | From 1219: two huge brick arches with blue bands facing each other across a yard with arcades, among domed mud houses. From 2018: the two broken arches standing alone with sheep. |
| 3054 | Vank Cathedral, Isfahan, 32.63508, 51.65579 | From 1664: a brick church with a pointed mosque-like dome and a cross, a bell tower in the yard and a clock tower at the gate. From 2018: the same with more people and higher houses round it. |
| 3055 | The Azadi Tower, Tehran, 35.69944, 51.33778 | From 1971: a big white tower that spreads at the foot, with a tall pointed arch under it, blue ribs, pools and a patterned garden. From 2018: the same with bigger trees. |
| 3056 | The University of Tehran, 35.7017, 51.3953 | From 1942: long pale buildings with columns, small trees and two gateposts. From 1966: the same with a concrete gate of curving slabs. From 2018: the same with tall plane trees. |
| 3057 | Vali-e Asr Street, Tehran, 35.78, 51.4135 | From 1930: a wide dusty road with small trees and water channels on both sides, and horses with carts. From 2018: the same road under tall plane trees, with red bendy buses and lots of people walking. |
| 3058 | Laft, Qeshm, 26.89378, 55.76195 | From 1750: pale houses with square wind towers by the sea, a castle with four round towers and a hollow in the hill full of round wells. From 2018: the same with the castle broken. |
| 3059 | The Port of Kong, 26.5919, 54.941 | From 1700: a beach with two wooden ships being built, houses with wind towers, a white mosque with a thin minaret and many sailing boats. From 2018: the same with fewer boats. |
| 3060 | The Touran Desert, 35.523, 56.729 | From 1900: a white salt pan with sand dunes on one side and brown hills behind, wild asses, gazelles and three cheetahs. |
| 3061 | Chega Sofla, 30.324, 50.143 | From 4000 BCE: a small mud village on a low mound with a walled platform full of standing stones, brick tombs and goats. From 2018: a dug-out platform with stones under a flat roof in fields, and low broken walls. |
| 3062 | The Cypress of Abarkuh, 31.12215, 53.2796 | From 1300: a huge dark green cypress with a very fat trunk, sheep and camels round it, and domed mud houses. From 2018: the same tree with a fence and a round garden. |
| 3063 | The Shrine of Sheikh Ahmad-e Jam, 35.247315, 60.62947 | From 1236: a brick room with a low dome, and an open grave with rocks and a tree in front. From 1443: the same with a huge pointed arch beside it, a turquoise dome, small domed mosques and a walled yard. From 2018: the same with more trees round it. |
| 3064 | Fin Garden, Kashan, 33.94612, 51.37233 | From 1590: a walled garden in dry land with round corner towers, blue water channels with little fountains, a two-storey pavilion in the middle and small cypresses. From 2018: the same with tall cypresses. |
| 3065 | Karain Cave, 37.07778, 30.57083 | From 20000 BCE: a pale cliff with a dark cave mouth and hanging stone spikes on a hill with trees, people round a fire inside, and deer below. From 2018: the same with a stair path, a gate and a small house. |
| 3066 | Alahan Monastery, 36.79139, 33.35307 | From 490 CE: two stone churches with red roofs on a mountain ledge joined by a long porch of columns, with caves in the slope behind. From 2018: one church standing without its roof, the other in low walls, short stumps between and goats. |
| 3067 | The Red Tower, Alanya, 36.53639, 31.99825 | From 1228: an eight-sided tower, stone below and red brick above, by the sea, with walls running up the hill and along the shore to a shipyard with five arches, and sailing boats. From 2018: the same with more people. |
| 3068 | Termessos, 36.98246, 30.46489 | From 150 CE: a half-round stone theatre on a mountain with a stage wall, and small temples round it. From 2018: the same broken, among trees, with fallen blocks and stone coffins on the slope. |
| 3069 | Harran, 36.86462, 39.03217 | From 850 CE: a great square mosque with arches, a ridged roof and a tall square tower, among low houses, and camels. From 2018: low broken walls with one standing arch and the square tower, and groups of clay houses shaped like beehives. |
| 3070 | Ishak Pasha Palace, 39.5204, 44.1291 | From 1784: a long sandy stone palace on a rock with a carved gate, two yards, a domed mosque and a striped minaret, and horses. From 2018: the same with a glass roof over some rooms, and sheep. |
| 3071 | Simena, Kekova, 36.19114, 29.86201 | From 100 CE: a hill by the sea with a small walled temple on top and red-roofed houses down to the water. From 2018: a castle with toothed walls and a flag on the hill, houses below, a stone tomb standing in the sea and sunken walls under the water. |
| 3072 | Mevlana's Tomb, Konya, 37.87078, 32.50456 | From 1600: a yard with a fluted green tower with a pointed top, grey domes, a minaret, a fountain and a row of little rooms with chimneys, and people in white skirts turning. From 2018: the same with rose beds. |
| 3073 | Mardin, 37.3122, 40.7353 | From 1176: honey-coloured houses in steps up a steep hill under a castle on a cliff, a mosque with a ribbed dome and two square towers. From 2018: the same with more houses, one tall round carved minaret, and a school with two ribbed domes. |
| 3074 | Sultan Han, Aksaray, 38.2479, 33.5466 | From 1229: a stone inn with a tall white carved gate, a yard with a small mosque on four legs, a long roofed hall with a pointed lantern, and a line of camels. From 2018: the same with lawns, trees and carpets laid out by the gate. |
| 3075 | Sumela Monastery, 40.6901, 39.65836 | From 1860: a long white building with red roofs and rows of windows on a ledge halfway up a cliff, a painted church in a cave, a bridge of arches for water, and fir trees above and below. From 2019: the same with a gap in the arches. |
| 3076 | The Church of St Nicholas, Myra, 36.24438, 29.98546 | From 1050: a low stone and brick church with stripes, arched windows and domes, in a yard with orange trees. From 2018: the same with a red roof, a big flat white shelter beside it and a green statue with a sack. |
| 3077 | St Paul's Church, Tarsus, 36.91411, 34.89778 | From 1862: a plain sandy church with a red roof, a porch of posts and a small open belfry on one corner, in a walled garden. From 2018: the same with bigger trees. |
| 3078 | The Cave Church of St Peter, Antioch, 36.20938, 36.17824 | From 1100: a cave in a cliff with a stone front with two arches, a terrace, and a big stone head on the slope. From 2018: the same with a front with three doors and star windows, and steps up. |
| 3079 | The Rock Tombs of Myra, 36.25905, 29.98522 | From 150 CE: a round theatre with a stage wall with posts, and a cliff full of carved tombs painted red, blue and yellow. From 2018: the same with bare tombs, a broken stage, and greenhouses. |
| 3080 | Sagalassos, 37.6771, 30.51793 | From 180 CE: a wide square under a mountain with a long fountain with coloured posts, statues and water falling down the middle, and tall posts with statues on. From 2018: the same with low broken walls round the square and blocks lying about. |
| 3081 | Perge, 36.9603, 30.8541 | From 200 CE: a gate with two round towers with pointed red roofs, a long street of posts with water down the middle, a market square with a round temple, a long running track and a flat hill. From 2018: the same with no roofs, most posts broken and the walls in bits. |
| 3082 | The Temple of Zeus, Aizanoi, 39.20121, 29.60957 | From 95 CE: a white temple with posts all round and a roof, on steps in a big walled yard. From 2018: the same with posts left on two sides, no roof, a carved stone face on the grass, and sheep. |
| 3083 | Zeugma, 37.0574, 37.8716 | From 200 CE: red-roofed houses in steps up a bank, some with picture floors, a temple on top, and a bridge of boats across a river with horses on. From 2018: a wide blue lake over the lower steps, broken walls, and a white zigzag roof on posts over the picture floors. |
| 3084 | The Tombstones of Ahlat, 38.74209, 42.45803 | From 1481: a field of hundreds of tall thin red gravestones and a round red tomb with a pointed roof and a ring of little posts. From 2018: the same with some stones leaning and some lying down. |
| 3085 | The Haji Bektash Complex, 38.94285, 34.56243 | From 1550: three walled yards in a row with gates, a fountain wall, a pond with a stone lion, rows of grey domes and a tomb with a pointed roof, and people dancing in a ring. From 2018: the same with a mosque and minaret beside the middle yard. |
| 3086 | The Cakiraga Mansion, Birgi, 38.25598, 28.06524 | From 1761: a big house shaped like a C, stone at the bottom and white and wood above with many windows and red roofs, in a walled garden. From 2018: the same with no horses. |
| 3087 | The Alaeddin Mosque, Nigde, 37.9666, 34.6788 | From 1223: a square sandy mosque with three domes in a row, a carved door and a minaret, on a low hill with a castle tower and walls. From 2018: the same with the walls in bits, trees, and a small clock tower. |
| 3088 | Mamure Castle, 36.0809, 32.8948 | From 1310: a long castle with many square towers and a ditch of water, the sea on two sides, a fat round tower on rocks, and a mosque with one dome in the yard. From 2018: the same with the buildings in the yards in bits. |
| 3089 | Becin Castle, 37.2743, 27.7892 | From 1375: a round steep rock with a castle on top, houses inside, stairs up, and below it a stone school with a yard and one red dome. From 2018: the same with the castle's walls broken and the baths and inns in ruins. |
| 3090 | Odunpazari, 39.76303, 30.52581 | From 1525: a mosque with one grey dome and a thin minaret in a walled garden with rows of small domed rooms, and plain wooden houses round it. From 2018: the same with the houses painted in many colours. |
| 3091 | The Twin Minaret Madrasa, Erzurum, 39.90563, 41.27836 | From 1271: a stone school with a tall carved gate between two red ribbed minarets with pointed tops, and a round tomb at the back. From 2018: the same with the tops of the minarets gone. |
| 3092 | Hecatomnus's Tomb, Milas, 37.31497, 27.78277 | From 377 BCE: a big walled terrace with a stepped stone base half built, blocks lying about and a wooden crane. From 2018: the same with one tall pillar with a stork's nest on top and a white roof on posts. |
| 3093 | Laodicea, 37.8355, 29.1085 | From 330 CE: a long street with pillars and red roofs, a temple in a yard, a church with round bits along its sides, and a theatre on a hill. From 2018: the same in ruins, some pillars standing, with a big white roof over the church. |
| 3094 | Anazarbus, 37.2505, 35.8979 | From 230 CE: a big arch with three ways through, a very wide road with pillars and red roofs, and a tall cliff with a castle along the top. From 2018: the same in ruins, with the arch mended and the castle broken. |
| 3095 | Kultepe, 38.8512, 35.6361 | From 1850 BCE: a wide flat hill with a mud palace with many rooms, a town of flat mud houses below, fields, and a line of donkeys. From 2018: the same with only low walls, and a white roof over the digging. |
| 3096 | Yesemek, 36.90394, 36.74735 | From 850 BCE: a grassy slope with rows of half-carved dark stone lions, tents at the bottom and logs at the top. From 2018: the same with trees round it. |
| 3097 | The Rock Tombs of Kaunos, 36.8331, 28.6332 | From 340 BCE: six temple fronts carved high in a cliff over a green river with reeds, small square holes below them, and canoes. From 2018: the same with white boats with blue roofs. |
| 3098 | Lake Tuz, 38.94, 33.42 | From 1800: a white salt lake with pink water in places, flamingos, small heaps of salt, camels and tents. From 2018: the same with big salt heaps and a works with sheds on the shore. |
| 3099 | Korykos Sea Castle, 36.45678, 34.14845 | From 1251: a sandy castle on a small island, with walls all round, square and round towers, a red flag on the tallest, and two red-roofed halls in the yard. From 2018: the same with the halls in ruins and low walls on one side. |
| 3100 | Akdamar Church, 38.34166, 43.03583 | From 921 CE: a red stone church with a pointed cone on top, on an island with a hill, pink almond trees, low buildings round it and a palace with a gold dome. From 2018: the same with a small bell tower on its side, and ruins where the buildings were. |
| 3101 | Canakkale Martyrs' Memorial, 40.04966, 26.21828 | From 1960: four huge square pillars with one flat slab on top, on a headland over the sea, with a row of flags and a field of white stones. |
| 3102 | Eflatun Pinar, 37.8255, 31.6746 | From 1230 BCE: a square pool with stone walls, and at one end a stone front with rows of carved people under a winged sun. From 2018: the same with lower walls and trees round it. |
| 3103 | The Titus Tunnel, 36.124, 35.9225 | From 79 CE: a deep narrow channel cut through a green hill with water in it, a bridge over it, a dark tunnel, carts, and a row of arches cut in the rock. From 2018: the same with the channel dry. |
| 3104 | The Green Mosque, Iznik, 40.42932, 29.728 | From 1391: a white mosque with one grey dome and a minaret with green and blue bands, and a road past houses to a big gate in a brick wall with towers. From 2018: the same with the walls lower and broken. |
| 3105 | Mor Yakup Church, Nusaybin, 37.0667, 41.21485 | From 360 CE: a sandy stone church with two long red roofs, a row of posts in front, and flat houses. From 2018: the same church with a small dome, down in a square hole, and a mosque with white domes and a minaret next door. |
| 3106 | Ahi Evran's Lodge, Kirsehir, 39.14807, 34.15949 | From 1482: a small sandy building shaped like a T with two grey domes and a pointed roof, a tall gate, and rows of shops with coloured awnings. From 2018: the same with trees, a minaret and no shops. |
| 3107 | Eshab-i Kehf, 38.24896, 36.85482 | From 1500: a hillside with a square stone inn with a yard, steps, and above it a mosque with grey domes next to a cave. From 2018: the same with a long hall with four small domes. |
| 3108 | Fakirullah's Tomb, Tillo, 37.94913, 42.00979 | From 1742: a small domed tomb with a little eight-sided tower next to it, a yellow beam of light into the tower, graves, and a wall. From 2018: the same with a minaret and trees. |
| 3109 | Mudurnu, 40.464, 31.21134 | From 1382: a valley with wooden houses up both sides, a river, two rows of wooden shops and a mosque with a big grey dome. From 2018: the same with another mosque and a small clock tower on the hill. |
| 3110 | Stratonikeia, 37.315, 28.065 | From 200 CE: a white gate with two arches and a round fountain between, a street with pillars and red roofs, a huge square yard with a roof round it, and a theatre. From 2018: the same in ruins, with a few houses and trees. |
| 3111 | The Royal Tombs of Amasya, 40.6531, 35.8295 | From 185 BCE: a tall rocky hill with a castle and a flag on top, five big square holes with stone blocks in them halfway up, some with white pillars, and flat houses by a green river. From 2018: the same with no pillars, and white houses with red roofs hanging over the river, and a mosque. |
| 3112 | The Midas Monument, 39.20012, 30.71346 | From 650 BCE: a tall flat stone front like a house, with a zigzag pattern and a gable, a dark doorway at the bottom with a small figure, and two fires. From 2018: the same without the fires and figure, with red-roofed houses. |
| 3113 | Van Fortress, 38.5023, 43.3391 | From 750 BCE: a very long high rock with walls and towers along the top, a tall brown palace, square doorways in the cliff, and flat houses below. From 2018: the same with the walls broken, a lone minaret on top, and only low walls in the grass below. |
| 3114 | Bodrum Castle, 37.03177, 27.4291 | From 1513: a stone castle on a small headland in the sea, with a wall all round, several square towers and a red flag, and boats. From 2018: the same with a small white minaret, a yard full of jars, white houses and more boats. |
| 3115 | Uzunkopru, 41.2753, 26.6769 | From 1443: a very long low stone bridge with a row of pointed arches over a river and fields, with a line of animals. From 2018: the same with many red-roofed houses at one end. |
| 3116 | Malabadi Bridge, 38.1535, 41.2038 | From 1147: a stone bridge with one huge pointed arch over a river, small windows either side of it, and tents. From 2018: the same without tents. |
| 3117 | Aspendos, 36.93895, 31.17219 | From 170 CE: a huge half-round theatre with a tall stage wall with two rows of white pillars, and an aqueduct with a tower behind it. From 2018: the same with most of the pillars gone. |
| 3118 | Kibyra, 37.15823, 29.4961 | From 200 CE: a long stadium with rows of seats and figures on the sand, and a small theatre with a red roof. From 2018: the same with one side broken, and the small theatre open so that a round floor with a face shows. |
| 3119 | Yildiz Palace, 41.05209, 29.013 | From 1898: a long white wooden house with a red-brown roof, a pond with an island and a small bridge, trees, and guards in blue. From 2018: the same with no guards. |
| 3120 | Bayezid's Hospital, Edirne, 41.68563, 26.54436 | From 1488: a mosque with one big grey dome and two minarets, and yards all round with rows of small grey domes. From 2018: the same. |
| 3121 | Nuruosmaniye Mosque, 41.01034, 28.97039 | From 1755: a tall pale mosque with one big dome, two thin minarets and a yard with a round end, and low red roofs beside it. From 2018: the same with taller houses round it. |
| 3122 | The Kizilirmak Delta, 41.6767, 36.0645 | From 1500: a lake with trees standing in it, birds, black buffalo in the water, low dunes and the sea behind, and round huts. From 2018: the same with small houses and a wooden watching tower. |
| 3123 | The Yivli Minaret, Antalya, 36.88661, 30.70448 | From 1373: a tall red brick minaret with grooves all the way up and blue bands, and a sandy mosque with six red domes. From 2018: the same with only a few blue bands. |
| 3124 | Haci Bayram and the Temple of Augustus, 39.94421, 32.85828 | From 14 CE: a big white temple with columns all round and a red roof on two steps, and an altar with a fire. From 2018: two long ruined walls, and next to them a red brick mosque with a red roof, a brick minaret and a small tomb with a grey dome. |
| 3125 | The Ivriz Relief, 37.40928, 34.17299 | From 730 BCE: a cliff with a big carved figure holding grapes and a smaller one with hands up, and bright water coming out below it. From 2018: the same with the water in a straight stone channel with a wooden bridge. |
| 3126 | Assos, 39.49034, 26.33685 | From 340 BCE: a hill with a small temple with a red roof on top, a long wall with towers round it, a theatre on the slope, and stone houses by a small harbour. From 2018: the same with only a few columns on top and the wall broken. |
| 3127 | Ayvalik, 39.3189, 26.6932 | From 1890: a row of brick works with tall chimneys along the sea, barrels, coloured houses behind, a church with a clock tower, and olive trees on the hill. From 2018: the same with some chimneys shorter and a white minaret beside the church. |
| 3128 | Harput, 38.7037, 39.2566 | From 1157: a big sandy castle on a rock with a red flag, flat houses, and a low mosque with a red brick minaret that leans. From 2018: the same with the castle walls broken and red roofs on the houses. |
| 3129 | Niksar Castle, 40.5925, 36.949 | From 1158: a round hill with a wall and towers on top, and inside it a square stone building with a stepped dome with a hole in it. From 2018: the same with the wall broken, no dome, and red-roofed houses round the hill. |
| 3130 | Pisirici Kastel, Gaziantep, 37.05945, 37.38907 | From 1283: a deep square hole in a street with steps down, two blue pools at the bottom, and arches in the walls. From 2018: the same with railings and taller houses round it. |
| 3131 | Basilica Therma, 39.49472, 35.37611 | From 180 CE: a white front with two rows of arches and a red roof behind, and a big blue-green pool in front. From 2018: the same without the roof, and some of the top arches gone. |
| 3132 | Justinian's Bridge, 40.7376, 30.373 | From 562 CE: a very long white stone bridge over a wide river, with a tall gate at one end and a small round building at the other. From 2018: the same bridge, greyer, over grass with a narrow stream. |
| 3133 | Priene, 37.65925, 27.2969 | From 323 BCE: a town of square red-roofed blocks on a slope under a high cliff, with a white temple with columns, a market and a theatre. From 2018: the same with low walls, five columns standing and pine trees. |
| 3134 | Ballica Cave, 40.22735, 36.3016 | From 1500: a huge open cave in a green hill, full of long pale and brown stone spikes hanging down and standing up. From 2018: the same with a path with rails, lights and people. |
| 3135 | The Columbaria of Koramaz, 38.8027, 35.684 | From 100 CE: a round room cut in a pale cliff, open at the front, its wall full of small square holes with red pots in them. From 2018: the same without the pots, with pigeons on the floor and round a stone chimney on top. |
| 3136 | Zerzevan Castle, 37.6086, 40.4991 | From 530 CE: a long hill with a wall and square towers all round it, flat stone houses, a red-roofed church and a tall tower at one end, and a small open pit with steps outside the other end. From 2018: the same with the wall broken and the tower half fallen. |
| 3137 | Karatepe-Aslantas, 37.2945, 36.25306 | From 700 BCE: a gate in a brown mud wall on a hill, with grey stone lions and a passage lined with carved slabs, and pine trees. From 2018: the same with low walls and a flat grey roof on posts over the gate. |
| 3138 | Beypazari, 40.17097, 31.91781 | From 1890: pale three-storey houses with red roofs on a slope, some with a small room on top of the roof, and a street with carrots for sale. From 2018: the same, whiter. |
| 3139 | The Izmir Clock Tower, 38.41888, 27.12869 | From 1901: a tall white clock tower on eight-sided steps with four small domed fountains, and pigeons on a round square. From 2018: the same with palm trees round it. |
| 3140 | Mor Gabriel Monastery, 37.32179, 41.53848 | From 512 CE: a sandy stone monastery inside a wall on a red hill, with a round brick dome. From 2018: the same with a bell tower. |
| 3141 | Kemaliye, 39.2636, 38.4967 | From 1890: rows of brown houses with flat roofs stepping down a green slope to a river, with water running down the steps between them and logs in the river. From 2018: the same with red roofs and grey tin walls. |
| 3142 | The Second Parliament, Ankara, 39.94138, 32.85162 | From 1924: a long two-storey stone building with pointed windows, a red roof and a porch with three arches, and two red flags. From 2018: the same with bigger trees. |
| 3143 | The METU Campus, Ankara, 39.8973, 32.7816 | From 1963: a low grey concrete building with rows of small roof windows round a pool, on bare yellow ground with tiny trees. From 2018: the same in a pine forest. |
| 3144 | Guvercinada Castle, 37.8634, 27.2477 | From 1826: a small island with a low wall all round, towers and a square castle in the middle, and boats. From 2018: the same joined to the land by a road with palm trees. |
| 3145 | The Tombs of Umm an-Nar, 24.43969, 54.51425 | From 2400 BCE: five round pale stone tombs with flat tops on sandy ground, one with animals carved on, and a few small boats. From 2018: the same as low stone rings with inner walls, inside a fence. |
| 3146 | The Tombs of Shimal, 25.8276, 56.031 | From 1900 BCE: a round white tomb and four long grey stone ones at the foot of a brown mountain, with palms in front. From 2018: the same as low broken walls, with goats. |
| 3147 | The Sun Temple of Ed-Dur, 25.52222, 55.62611 | From 50 CE: a small white square temple in orange dunes, with stone eagles by the door, a fire in a ring, and a square fort with four round corners beside it. From 2018: low walls of the temple and the fort. |
| 3148 | Wadi Al Helo, 24.99147, 56.21865 | From 2500 BCE: a row of small clay ovens with flames, black lumps in front and a ring of green stones behind, in a brown valley. From 2018: a round tower on a knoll, black lumps and a ring of green stones. |
| 3149 | Sir Bu Nair Island, 25.2279, 54.2379 | From 1900: a pale beach by blue-green sea with turtles on it, and red, purple and yellow hills behind. |
| 3150 | The Abu Dhabi Sabkha, 24.1625, 54.3012 | From 1970: flat brown ground cracked into white-edged slabs, with a square hole with striped sides, a small tent and a red flag. |
| 3151 | Al Fahidi, Khor Dubai, 25.2641, 55.3 | From 1905: sand-coloured houses round yards, most with a square slotted tower on top, and donkeys in the lanes. From 2018: the same with trees in the yards and white umbrellas. |
| 3152 | Jazirat al-Hamra, 25.7088, 55.7925 | From 1930: low sandy houses and palm huts, a white mosque with a pointed minaret, a square fort and a big house with three wind towers. From 2018: the same with most houses as broken walls. |
| 3153 | Sharjah Fort, 25.35862, 55.38659 | From 1823: a square sandy fort with two round towers and two square ones, and six cannons. From 1970: one round tower standing in rubble. From 2018: the fort whole again. |
| 3154 | Dibba Al-Hisn Fort, 25.61898, 56.27337 | From 1630: a fort on a low mound with three round corners and a round tower, clay ovens and a rack of dates in front. From 2018: a square tower on the mound with low broken walls. |
| 3155 | Al Bidya Mosque, 25.43911, 56.35379 | From 1500: a small square mosque with four stepped domes and a low yard wall, and two round towers on the hill behind. From 2018: the same, paler. |
| 3156 | The Friday Mosque of Julfar, 25.795, 55.943 | From 1780: a long low mosque with a row of arches and a small raised platform by the gate, with palm huts, boats and camels. From 2018: the same, whiter, with palm trees in front. |
| 3157 | The Khatm al-Melaha Rock Carvings, 24.9892, 56.3474 | From 2500 BCE: dark boulders on a sandy plain with pale pictures on them (an ibex, a hand, a rider, a boat), and wild donkeys. From 2018: the same inside a wire fence. |
| 3158 | Mleiha, 25.1171, 55.8716 | From 100 BCE: a square sandy fort with towers on orange sand, and six small white towers with stepped tops beside it. From 2018: low walls of the fort, two white towers and four white stumps. |
| 3159 | The Tombs of Jabal Al Yamh, 24.7175, 56.1317 | From 2700 BCE: a row of round stone tombs like beehives along the top of a brown ridge, with small flat-roofed houses below. From 2018: the same with some of them as low rings of stones. |
| 3160 | The Hamad Town Burial Mounds, 26.1495, 50.5128 | From 1800 BCE: lots of small round mounds with pale rings of wall, one of them open. From 2018: the same as plain low mounds. |
| 3161 | The Barbar Temple, 26.22624, 50.48403 | From 2000 BCE: a white oval platform with a wall round it, a square temple on top with poles, and a square pool in the edge. From 2018: the same as low white walls. |
| 3162 | Saar, 26.184, 50.49 | From 1900 BCE: rows of small sandy houses with yards along straight streets, a temple in the middle, and a block of dark graves in front. From 2018: the same as low walls. |
| 3163 | The Hawar Islands, 25.648, 50.777 | From 1900: a sandy island in pale green sea, with a white patch covered in black birds and a long line of them flying off. |
| 3164 | Bab Al Bahrain, 26.234, 50.5755 | From 1949: a long white building with a tall round arch in the middle and a flag on top, on sand, with boats in front. From 1991: the same in cream with pointed windows, on a paved square with a fountain. |
| 3165 | Awali, 26.0877, 50.5482 | From 1937: bungalows with gardens in rings round a long white club, a blue pool, a tennis court and a small church, with a water tower behind. From 2018: the same with bigger trees. |
| 3166 | Anthedon, 31.5494, 34.4558 | From 150 CE: a thick brown wall and a tower by the sea, a white temple with a red roof, white houses, and ships by a stone pier. From 2018: the same as low walls in the grass. |
| 3167 | Herod's Winter Palace at Jericho, 31.8534, 35.4353 | From 10 BCE: a palace with red roofs on one side of a small river, and a long walled garden with pots in a half circle on the other, joined by a bridge. From 2018: the same as low brown walls by a dry river. |
| 3168 | Saint John the Baptist's Monastery, 31.83818, 35.53893 | From 1900: a square sandy monastery like a fort, with a ribbed round dome and a low bell tower. From 2018: the same with a smooth dome and a taller bell tower. |
| 1689 | Trinity Church, 40.70799, -74.01219 | From 1857 a brown Gothic church with one tall spire at the west end of Wall Street; at 1776 none, for the first burnt. At 1900 a vestry at its back too, from 1929 a black chapel on the north side. At Present its stone is clean |
| 1690 | St. Paul's Chapel, 40.71132, -74.00921 | At 1776 a grey stone chapel with a columned porch on Broadway. From 1800 a brown wooden spire over its other end |
| 1691 | St. Patrick's Old Cathedral, 40.72358, -73.99519 | From 1857 a plain stone church behind a brick wall's yard; from 1900 its front is flat and plain with a gable |
| 1692 | Riverside Church, 40.81197, -73.96288 | From 1950 a pale tower 120 m tall with a long nave beside it, over the river. From 1991 the parish house on the south |
| 1693 | St. John the Divine, 40.80379, -73.96165 | At 1929 a choir and a domed crossing, with the nave rising. From 1950 the whole nave and front without towers. At Present the south-west tower is a stump taller than the front, and the crossing's dome is new copper |
