# Ecology ranges

Hand-kept tables of where and when wild animals and plants, farm crops and livestock appear. They are the
project's own approximations, compiled into the game with `include_str!`, so an edit
here takes effect on the next build. The code keeps the rest: how often each animal or
crop turns up, rarity, and where on a tile it stands.

| File | Read by | What it holds |
|---|---|---|
| `animals.json` | `crates/timefly_core/src/fauna/ranges.rs` | Perched birds and mammals, recent and Ice Age animals, fossil assemblages, the polar coast, camels, bamboo, Galápagos, sea turtles, dodos, ducks |
| `phylacine_ranges.bin` | `crates/timefly_core/src/fauna/phylacine.rs` | PHYLACINE 1.2.1 EPSG:6933 mammal range bitmasks (`Present_natural` and `Current`, [below](#phylacine-121-mammal-ranges)) |
| `walrus_haulouts.json` | `crates/timefly_core/src/fauna/haulouts.rs` | The beaches where Pacific walruses haul out, from a USGS database ([below](#walrus-haulouts)) |
| `paddocks.json` | `crates/timefly_core/src/fauna/paddocks.rs` | Fenced meadows where a city keeps a herd: Golden Gate Park's bison ([below](#paddocks)) |
| `crops.json` | `crates/timefly_core/src/landuse/crops.rs` | Wheat, maize, rice, sunflowers, tulips, roses, rapeseed and lavender in farm fields |
| `crops_grid.bin` | `crates/timefly_core/src/landuse/crops_grid.rs` | FAO CROPGRIDS 2020 0.5° global share grid (`[Wheat, Corn, Rice]`) for 1980 CE onward |
| `plants.json` | `crates/timefly/src/plants/ranges.rs` | Coconut palms, bananas, pineapples, watermelons, Venus flytraps, and the flowers of meadows, scrub and house walls |
| `groves.json` | `crates/timefly_core/src/vegetation/cherries.rs` | Groves of flowering cherries people planted, from Mount Yoshino to Washington's Tidal Basin |
| `fruit_trees.json` | `crates/timefly_core/src/landuse/orchards.rs` | Orchards on the farmland, and the fruit trees of town yards and of the wild |
| `livestock.json` | `crates/timefly_core/src/settlement/farms.rs` | Cattle, zebu, water buffalo, sheep, goats, pigs, chickens, horses and llamas in farm stockyards |
| `livestock_grid.bin` | `crates/timefly_core/src/settlement/livestock_grid.rs` | ESSD AGLW 1974/1991/2021 (GLW4-calibrated) 0.5° TLU-weighted share grid for 1961 CE onward |
| `troughs.json` | `crates/timefly_core/src/settlement/troughs.rs` | Where horses carried people and goods in towns before cars, and what troughs were made of |
| `farm_machines.json` | `crates/timefly_core/src/settlement/farm_work/mod.rs` | Tractors and combine harvesters on the fields, and the bales, stooks and haycocks a harvest leaves |

## Boxes

Every range is a list of boxes in present-day degrees (`timefly_core::ranges::Area`):

```json
{"lat": [21, 39], "lon": [105, 120], "until": 50, "note": "South China tigers were common until the 1950s"}
```

- `lat`: south and north edges. `lon`: west and east edges. Boxes never cross the
  antimeridian; use two boxes there (see Wrangel Island).
- Dates, all optional and inclusive:
  - `since`: present at ages up to this many years before present (`"since": 9000` means from 9 ka on).
  - `until`: present at ages of at least this many years before present (`"until": 100` means up to 100 years ago).
  - `since_ce` and `until_ce`: the same in calendar years, for dates tied to history (`"since_ce": 1550`).
  A box with `"since": 50000000, "until": 50000000` holds at the 50 Ma stop only.
- `except`: smaller boxes cut out of this one (Isabela without Fernandina).
- `note`: free text for reviewers. The game ignores it.

A spot is in a range when any of its boxes holds it.

## How each table is read

- `animals.json`, `perched` combines dated boxes with the continent of the tree's
  crust. The game tests the tree's coordinates in the snapshot, so the boxes are
  broad approximations at deep-time stops. Perched birds and tree mammals each have
  independent ranges. A matching bald eagle takes precedence over the brown raptor.
  Tree height, species and seed still determine which trees have perches.
- `animals.json`, `modern`: each row lists one animal, and optionally `continents`,
  `biomes` (the game's `BiomeClass` names), `elevation_m` and shared `regions`. Every
  row that holds a spot adds its animal, in table order, and the seed picks one of
  them. Rows for the same animal (Lion in Africa, Lion in the Maghreb) can sit side by side.
  Undated areas default to the last 21,000 years. Ostrich, emu and peacock areas need explicit start dates.
- `animals.json`, `modern`, `IcelandicHorse`: the horses that graze loose in Iceland. They are
  not truly wild: every one has an owner, but the herds roam the hill pastures by themselves from
  June until the [round-ups of late September](https://horsesoficeland.is/upkeep-in-iceland), and
  live outdoors all year. The game has no seasons, so they are always out. They came with the Norse
  settlers ([860 to 935](https://en.wikipedia.org/wiki/Icelandic_horse)), so none before 870. A
  herd stands in about one in ten of the 750 m squares that have pasture for it, near two horses to
  the square kilometre: today's [some 80,000](https://en.wikipedia.org/wiki/Icelandic_horse) over the
  country's lower ground. The numbers are the same at every date, though they were not: the Laki
  eruption of 1783 cut [33,000 to 8,500](https://publication.nordgen.org/Equines-in-the-Nordics/3-4-iceland.html).
  The height limit, 650 m, is the project's own.
- `animals.json`, `cenozoic`: rows are tried in order and the first that holds gives the
  choice of animals (repeat an animal to make it more likely). `except_biomes` excludes
  biomes. Deep-time boxes use the present-day latitude and longitude of the crust under
  the player, as the game already did.
- `animals.json`, `regions`: named box lists that `perched`, `modern` and `cenozoic` rows name in
  their `regions` list instead of repeating the boxes.
- `animals.json`, `penguin_colonies`: real breeding colonies as points, not boxes
  (`name`, `lat`, `lon`, optional `note`), each inside the `penguin` range. When the range is active,
  a large group gathers on the nearest shore that suits penguins (within
  8 km), and the region marks it with black dots that show from altitude.
- `animals.json`, `electric_eel`: where the eels under the water live, in rivers and lakes of warm
  lands (not in canals): the lowlands' slow ones, and the shields' with their rapids. The boxes follow the basins that [de Santana et al. (2019)](https://pmc.ncbi.nlm.nih.gov/articles/PMC6736962/)
  give for the three species: the Amazon's lowlands and the rivers of the Brazilian and Guiana Shields. The
  Orinoco's plains are added because Humboldt met them there, at Calabozo, in 1800. The boxes start 7.1 million years ago, when today's species parted, so the 5 Ma stop has them. The other
  swimmers' ages, waters and depths are in `crates/timefly_core/src/fauna/swimmers.rs`.
- `animals.json`, `manatee`: where manatees graze, in warm shallow water, salt and fresh. The three living
  species' ranges are those in [Wikipedia](https://en.wikipedia.org/wiki/Manatee): the south-eastern United States
  and the Caribbean to north-eastern Brazil, the Amazon's basin, and West Africa from the Senegal to the
  Cuanza and up the Niger to Mali. The dates follow [de Souza et al. (2021)](https://pmc.ncbi.nlm.nih.gov/articles/PMC7878490/): the youngest age of
  the oldest *Trichechus* fossil for South America (5.3 million years), the latest that the African line can have
  parted (3.8), and the West Indian species' parting from the Amazon's (1.34) for the Caribbean. North of it they start with the
  oldest [Ice Age finds from Texas](https://www.jsg.utexas.edu/news/?p=14716).
- `animals.json`, `firefly_squid`: the seas round Japan and Korea, within the bounds
  [SeaLifeBase](https://www.sealifebase.ca/summary/SpeciesSummary.php?id=57618) gives. They keep to the dark water
  20 m down and more, where [they spend the night](https://en.wikipedia.org/wiki/Firefly_squid): the game has no night.
- The other lists in `animals.json`, `crops.json` and `plants.json` are plain ranges. The
  code combines them: for example, crops first check `farming`, then `americas` (maize, then colonial
  wheat; the `colonial_` lists count only where and once settlers farm, by the first area of
  `data/culture/contact.json` that holds the place), then `no_farming_yet`, `paddy`, `old_world_maize` and `wheat`.
  From 1980 CE onward (covering the 1991 and Present stops), after blooming crops and orchards,
  non-native staple mixes come from the 0.5° FAO CROPGRIDS 2020 share grid (`crops_grid.bin`, CC BY 4.0)
  where physical crop area in the cell is at least 5 km², falling back to the boxes above elsewhere.
- `crops.json`, sunflowers: a share of the fields that would else grow maize or wheat, outside the paddies:
  a fifth in `sunflower_belt`, 8 in 100 in `sunflower` and, in the Americas until settlers come, 10 in 100
  in `native_sunflower`. The shares and the boxes' edges are the project's own estimates. What the dates lean on: seeds of the
  first grown ones from the [Hayes site in Tennessee, about 4,840 years old](https://pmc.ncbi.nlm.nih.gov/articles/PMC1567861/);
  oil [pressed for sale at Alekseevka near Voronezh about 1829](https://zonnebloemen.com/en/history/);
  [Argentina's great expansion from 1930](https://www.ocl-journal.org/10.1051/ocl/2017043);
  [Spain's between 1960 and the 1980s](https://country-studies.com/spain/crops.html);
  [France's from the late 1970s, most of it in the south-west](https://www.isasunflower.org/fileadmin/documents/aaProceedings/18thISAArgentina-vol1/Markets/Current_uses_and_markets_of_the_French_Sunflower_production__1_.pdf);
  and [Manitoba's first crushing plant by 1946 and the boom in the United States in the 1970s](https://sunflowernsa.com/all-about/history/).
  The other dates are rough.
- `crops.json`, tulips and roses: like the sunflowers, a share of the fields outside the paddies: six in ten in
  `tulip_heart`, a quarter in `tulip` and in `rose`. Those shares, the boxes' edges and the dates not named here are
  the project's own estimates. What they lean on: [the history of Dutch bulb growing](https://www.dbnl.org/tekst/_jaa030199401_01/_jaa030199401_01_0011.php)
  (round Haarlem from the late 1500s, the Bollenstreek from about 1850, Limmen from the end of the 1800s, the Anna Paulownapolder
  about 1915, West Friesland after the First World War, the IJsselmeer's polders by the 1950s);
  [Statistics Netherlands on the 12,000 ha of 2015](https://www.cbs.nl/en-gb/news/2016/12/substantial-increase-flower-bulb-growing-since-1980);
  [the Damascus rose's way to Kazanlak in the 17th century](https://aramcoworld.com/articles/2022/the-long-wandering-of-the-damascus-rose)
  and [from Bulgaria to Isparta in the 1870s](https://www.dailysabah.com/feature/2017/07/12/centuries-old-tradition-of-rose-cultivation-continues-in-isparta). A grown bulb field stands in bands
  16 m wide, each of one of six colours.
- `crops.json`, rapeseed: 28 in 100 of the fields in `rapeseed_belt` (in India it stands for mustard, its close
  kin) and 12 in 100 in `rapeseed`. Those shares, the boxes' edges and China's dates are the project's own estimates; the
  Yangtze's, grown in turn with rice, is left out because its fields are drawn as paddies. What the rest leans on:
  [India's *sarson* in writings from as early as 2000 BCE, and Europe's lamp oil from Belgium's fields of the 17th century
  until mineral oil replaced it in the 19th](https://core.ac.uk/download/60545714.pdf); [Rajasthan's 4.17 million hectares of rapeseed and mustard in
  2021-22](https://epubs.icar.org.in/index.php/JOB/article/view/156795); [Canada's first crop in the Second World War, 143,000 ha in 1956 and
  5 million in 2006, 99% of it on the prairies](https://www150.statcan.gc.ca/n1/pub/96-325-x/2007000/article/10778-eng.htm); [Britain's, which took off in the
  1970s](https://discoveringbritain.org/activities/east-of-england/aerial-2/britain-from-the-air-rape-fields.html); and [1.4 to 1.6 million hectares each in France and Germany
  in the 2010s](https://www.ocl-journal.org/10.1051/ocl/2013054).
- `plants.json`, flowers: the wild ones take the place of some of the grass, moss and shrubs, only in today's kind
  of vegetation; `climbing_rose` and `garden_bougainvillea` say where and when people grew them up their houses, on
  about one house in six. How many there are is the project's own estimate. What the boxes lean on: oxeye daisies are
  [native to Europe and western Asia, came to North America in the late 1700s and were common there by 1800](https://inspection.canada.ca/en/plant-health/seeds/seed-testing-and-grading/seeds-identification/leucanthemum-vulgare),
  and have [spread to Australia and New Zealand](https://en.wikipedia.org/wiki/Leucanthemum_vulgare); wild tulips come from
  [Central Asia's mountains and reach the Middle East, southern Europe and North Africa](https://pmc.ncbi.nlm.nih.gov/articles/PMC11686166/);
  roses are [shrubs of the cooler Northern Hemisphere, and the climber 'Gloire de Dijon' dates from 1853](https://www.treesandshrubsonline.org/articles/rosa/);
  bougainvillea is [native to South America from Brazil and Peru to Argentina, and was spread from Europe's nurseries and Kew in the 19th
  century](https://en.wikipedia.org/wiki/Bougainvillea), after [Commerson found it at Rio in the 1760s](https://herbaria.plants.ox.ac.uk/bol/plants400/Profiles/AB/Bougainvillea).
  Frost keeps it off houses higher than 500 m above the sea, or 2,200 m within 28° of the equator.
- `crops.json`, `lavender`: 45 in 100 of the fields there, the project's own estimate, as are the boxes' edges.
  [Fields were first planted in the early 20th century, above about 700 m round Sault, the Lure and Valensole; until then
  lavender was cut wild](https://www.beyond.fr/flora/lavender.html); [lavandin has been grown since the
  1950s, and Provence has some 20,000 ha of the two](https://www.reussir.fr/articles/horizon-voyage-au-coeur-de-lor-bleu-de-la-provence).
- `crops.json`, `poppy`, and `plants.json`, `corn_poppy`: *Papaver rhoeas* is a weed of ploughed land, [native to North
  Africa and temperate Eurasia and abundant in fields before herbicides](https://en.wikipedia.org/wiki/Papaver_rhoeas). It reddens 10 in 100 of the wheat until 1950 and 4 in 100
  since, and six low plants in ten inside its drifts in meadows. Those are the project's own estimates.
- `plants.json`, `golden_poppy`: *Eschscholzia californica* grows [from Washington to Baja California and east to the Sonoran
  desert, below 7,000 feet, in coast, valley, foothill and desert](https://plants.sc.egov.usda.gov/DocumentLibrary/plantguide/pdf/pg_esca2.pdf). Its drifts are painted on the ground as well
  as planted (`crates/timefly_core/src/vegetation/blooms.rs`), so the hills show orange from high up, as [the Antelope
  Valley's do](https://en.wikipedia.org/wiki/Eschscholzia_californica). The boxes are the project's own.
- `plants.json`, `heather`: on open ground between 220 and 850 m, painted from above like the golden poppies. Heath covers [an
  estimated 21 to 31% of Scotland, above the enclosed farmland and below the montane zone at around
  600 m](https://www.nature.scot/landscapes-and-habitats/habitat-types/mountains-heaths-and-bogs/heath). [Virtually all of the moorland was once woodland](https://www.environment.gov.scot/media/1197/land-mountains-and-uplands.pdf): the game shows heather
  only where the land's clearing has taken the trees, so the moors spread as the woods go. The boxes and heights are the
  project's own estimates.
- `plants.json`, `lotus` and `yellow_lotus`: the sacred lotus is native to [East Asia north to the Amur, northern Indochina
  and India, with outlying stands by the Caspian](https://en.wikipedia.org/wiki/Nelumbo_nucifera); [*Nelumbo* also grows in Southeast Asia and probably Australia, and
  *N. lutea* in the eastern United States](https://en.wikipedia.org/wiki/Nelumbo). They stand in still or slow water up to 1.7 m deep
  (`crates/timefly_core/src/vegetation/bed_life.rs`). Water lilies grow anywhere warm enough.
- `plants.json`, `wild_jacaranda` and `garden_jacaranda`: *Jacaranda mimosifolia* is [native to the valleys of southern Bolivia
  and north-western Argentina, and was in Sydney's botanic garden about 1850 and Brisbane's in 1864](https://en.wikipedia.org/wiki/Blue_jacaranda). Pretoria [planted its
  streets from 1906 and had 17,000 trees by 1939](https://www.theheritageportal.co.za/article/history-jacaranda-trees-pretoria). The shares are the project's own estimates: 6 in 100 broadleaved
  trees in the wild, and 40 in 100 in those towns' yards. The streets' are in
  `crates/timefly_core/src/settlement/city/street_trees.rs`.
- `plants.json`, `wild_cherry` and `garden_cherry`, and `groves.json`: the game has no seasons, so every cherry is in
  blossom. Wild ones are 9 in 100 of the broadleaved trees: *Prunus jamasakura* grows in the
  [low mountains and secondary forests from the Kanto to Kyushu, and is said to be native to Korea](https://en.wikipedia.org/wiki/Prunus_jamasakura).
  In Japan's towns three yard and cemetery trees in ten are cherries from 1890, as Somei-yoshino
  [spread over the country after 1868 and in the 20th century](https://ndl.go.jp/kaleido/e/entry/9/2.html). Those shares are the
  project's own estimates. The groves: [Mount Yoshino's, planted since the Heian period and more than 30,000 trees
  today](https://en.wikipedia.org/wiki/Mount_Yoshino); [Ueno's by Tokugawa Iemitsu, the Sumida's under Ietsuna, and Asukayama's and
  Gotenyama's under Yoshimune](https://ndl.go.jp/kaleido/e/entry/9/1.html), with years picked within those shoguns' lives;
  [Washington's, 3,020 trees in 1912, planted round the Tidal Basin and in East Potomac Park by
  1920](https://www.nps.gov/subjects/cherryblossom/history-of-the-cherry-trees.htm). The streets' cherries are in
  `crates/timefly_core/src/settlement/city/street_trees.rs`.
- `fruit_trees.json`: in `orchards`, `share` of the regional crop fields inside the box are planted with one of the
  `trees` in rows 6 m apart, and painted so from above. No two boxes in date at once may overlap. In `scattered`, the tree
  takes `share` of those it stands among, in the yards and cemeteries of towns (`in_towns`) or outside them. The game has
  no seasons, so every tree is in ripe fruit. Boxes, shares and mixes are the project's own estimates, and so are dates
  without a source here. The fruit is drawn two or three times life size, to be told apart from the wing.
  - `Citrus`: first written of in China in 314 BC and at home from north-eastern India to southern China; the citron near
    Jerusalem in the 5th to 4th century BC, lemons in Rome in the 1st century, and sour oranges and lemons
    on a large scale in Iberia, Sicily and the Levant from the 10th ([Langgut,
    2017](https://journals.ashs.org/hortsci/view/journals/hortsci/52/6/article-p814.xml)). Florida had [oranges
    from 1565](https://en.wikipedia.org/wiki/Orange_(fruit)) and sold them from about 1872; the missions brought them to
    California, where Riverside's navel oranges date from 1873.
  - `Pomegranate`: from the [Caucasus and Iran, in the Levant and Mesopotamia since the Early Bronze Age and in Greece and
    Cyprus since the Late](https://en.wikipedia.org/wiki/Pomegranate); China had it in the Han and New Spain in the late 16th century.
  - `Persimmon`: tended in [China for more than 2,000 years, in Japan from the 7th century and in Korea from the
    14th](https://en.wikipedia.org/wiki/Diospyros_kaki). Shown in late autumn, when the fruit hangs on almost bare boughs.
  - `Cacao`: the [oldest traces are from south-eastern Ecuador about 3300 BC, and in Mesoamerica from 1900
    BC](https://en.wikipedia.org/wiki/History_of_chocolate); São Tomé planted it from 1824, Ghana was the largest grower by 1911 and
    Côte d'Ivoire by 1977. It grows wild along the upper Amazon.
  - `PricklyPear`: *Opuntia* takes the place of some cacti and shrubs, in Mexico always, and in Spain, the Mediterranean, the
    Canaries, South Africa and Madagascar [since it was carried there](https://pmc.ncbi.nlm.nih.gov/articles/PMC9736447/). Eastern
    Australia's great thickets go when the cactus moth had eaten them, about 1932. `DragonFruit`: in
    [Vietnamese gardens since the 19th century and grown for sale since the
    1980s](https://ap.fftc.org.tw/node/1598), in Bình Thuận, Long An and Tiền Giang above all.
  - `Date`: every palm of the Sahara, Arabia and Baluchistan is a date palm. Its culture began [round the Gulf and in
    Mesopotamia in the fourth millennium BC, and is known in the Nile valley from the mid second, in the Fezzan from the early
    first and in the Maghreb from 400 to 100 BC](https://arxiv.org/pdf/2012.00281).
  - `Jackfruit`: from the [Western Ghats, tended for 3,000 years or more](https://en.wikipedia.org/wiki/Jackfruit). `Durian`:
    from [Borneo, Sumatra and the Malay Peninsula, and grown in Thailand for some 400 years](https://en.wikipedia.org/wiki/Durian).
  - `Peach`: [tended in China by 6000 BC, in Greece by 300 BC, Rome in the 1st century and the Americas from the
    16th](https://en.wikipedia.org/wiki/Peach). `Pear`: Medford's orchards date from 1885, and Hood River
    turned from apples to pears after the freeze of 1919. `Apple`: [Wenatchee's from 1884, and the irrigated ones from the
    1890s](https://www.historylink.org/file/21288); South Tyrol sold its apples [once the railway came in 1867, and had
    cooperatives by the century's end](https://artsandculture.google.com/exhibit/gQd2n5gU). They grow wild in the Tian Shan. The
    other districts are general knowledge, without a source here.
  - `Mango`: from India, in Southeast Asia by the 4th century BC, East Africa about the 10th century, West Africa and Brazil in
    the 16th, and Jamaica in 1782, Florida in 1862 (Morton, *Fruits of Warm Climates*, 1987). `Papaya`: from [southern Mexico and
    Central America, and carried round the tropics in the 16th century](https://en.wikipedia.org/wiki/Papaya).
- `plants.json`, `watermelon`: from [north-eastern Africa more than 4,000 years ago, in Greece by the 7th century BC and
  round the Mediterranean in Roman times, and in India by 961](https://pmc.ncbi.nlm.nih.gov/articles/PMC4512189/). They lie on
  fields as the pumpkins do, and share them where both grow.
- `livestock.json`: regions are tried in order and the first whose `areas` hold the farm
  decides. Within it, the first herd whose dates (and `areas`, if given) match is kept,
  otherwise none, so herds are listed newest first. A herd marked `"settlers": true` is kept
  only once settlers farm the place, by the same contact table. Each pen keeps one of the herd's
  animals, picked by the farm's seed: repeat an animal to make it commoner.
  From 1961 CE onward, `herd_mix` layers the 0.5° ESSD AGLW 1974/1991/2021 TLU-weighted share grid
  (`livestock_grid.bin`, CC BY 4.0, calibrated against FAO GLW4) over these boxes where total density
  is at least 0.05 LU/km², keeping polar exclusions, `settlers` gating, South Asian `Zebu` vs East
  African `Cattle`+`Zebu` splits, and Andean `Llama` shares from `livestock.json`.
- `troughs.json`: every stockyard has a trough of water and one of feed, at every date. A street's
  horse troughs follow `horses`: the first row whose boxes hold the place decides (Venice, which
  went by boat, comes before Europe), and they stand there while one of its boxes is in date, up
  to 1900, when cars came in (Tony, 2026-12-28). `"never": true` keeps a place without them, and
  `"settlers": true` waits for settlers, by the contact table. `makes` gives what a trough is made
  of: the first row whose boxes hold the place and date decides, and each trough takes one of its
  `makes` by seed (repeat one to make it commoner).
  The dates are the project's own approximations. What they lean on: public houses kept troughs for their
  customers' horses before the free ones of the [Metropolitan Drinking Fountain and Cattle Trough
  Association](https://en.wikipedia.org/wiki/Metropolitan_Drinking_Fountain_and_Cattle_Trough_Association)
  (1859 on), whose early ones were cast iron or timber lined with zinc and later ones granite;
  [watering troughs](https://en.wikipedia.org/wiki/Watering_trough) were common in towns before
  the car; and horses have been in West Africa for [perhaps 1,000 years or
  more](https://www.scientificamerican.com/blog/tetrapod-zoology/domestic-horses-of-africa/),
  north of the tsetse belt.
- `farm_machines.json` (Tony, 2026-12-28): in each list the first row whose boxes hold the place and
  date decides, and a field takes one of its kinds by its own hash (repeat one to make it
  commoner). `machines` gives the tractors (`Steel` wheels, `Open` seat, `Cab`, `Modern`) and
  combines (`Open` platform, `Cab`, `Large`), and `common` scales how many fields have one at
  work; `straw` is what lies on a cut field of small grain and `hay` on a mown meadow;
  `corn_shocks` and `paddy_combines` are plain boxes. How many fields are cut or worked is in the
  code. Only machines that drive themselves are shown, so a combine towed by a tractor (common in
  North America by 1929) is not. The dates are the project's own approximations, moved to where
  the game's stops tell them apart. What they lean on:
  - North America: about 246,000 tractors in the United States in 1920 and 920,000 in 1930.
    Massey-Harris sold a [self-propelled combine](https://en.wikipedia.org/wiki/Combine_harvester)
    from the late 1930s, and John Deere from 1946.
  - Europe: British farms took to tractors in the 1930s and most of western continental Europe
    around 1955; Mexico did after 1960, and India's Punjab from the mid-1960s ([World Bank,
    1982](https://documents1.worldbank.org/curated/en/726831468175471872/pdf/aru1.pdf)). Britain
    had about 50 combines in 1937 and many after 1946, cabs in the 1970s and 1980s, and cuts 20 ft
    wide in 1990 ([Farmers Weekly](https://www.fwi.co.uk/machinery/harvest-equipment/combines/machinery-milestones-history-of-the-combine-harvester)).
  - The Soviet Union's [machine and tractor stations](https://en.wikipedia.org/wiki/Machine_tractor_station)
    date from 1928 on, with 75,000 tractors by 1932.
  - China cut 97.6% of its wheat and 86.9% of its rice by machine in 2022
    ([Sustainability, 2025](https://www.mdpi.com/2071-1050/17/5/1777/htm)).
  - [Balers](https://en.wikipedia.org/wiki/Baler): small square bales tied by machine from about
    1940, big round ones from 1972 and big square ones from 1978. Before them sheaves stood in
    [stooks](https://en.wikipedia.org/wiki/Stook). Silage bales in plastic, haycocks, corn shocks
    and the dates of the other countries are general knowledge, without a source here.

Unknown keys, unknown animal or biome names, and malformed boxes fail the tests
(`cargo test -p timefly_core --lib fauna` and `cargo test -p timefly_core --lib farm`).

## Bird ranges and evidence

The boxes represent broad groups at game stops. The dates are approximate choices
for the simulation. A fossil establishes presence at a particular place and time.
Expansion into surrounding areas and across intervening dates is an inference.
The game does not reproduce seasonal migration or every island population.

- The songbird represents oscines. Australia comes first, followed by dispersal to
  Asia, Europe and the Americas. The dates draw on [Oliveros et al. (2019)](https://doi.org/10.1073/pnas.1813206116)
  and [Barker et al. (2015)](https://academic.oup.com/auk/article/132/2/333/5149039).
  Separate island windows reflect the [Hawaiian honeycreeper radiation](https://repository.si.edu/bitstream/handle/10088/18181/vz_Lerner-11-Current_Biology-honeycreeper_phylogeny.pdf)
  and [Galápagos finches](https://repository.si.edu/server/api/core/bitstreams/19f1ab6b-72b2-4684-b912-baaf4a97a5ae/content).
- The brown bird represents large hawks and eagles. Regional windows draw on
  [Mather's fossil survey, chapter 1](https://flex.flinders.edu.au/file/3a909d97-a072-4635-a1df-69df771bb4b0/1/Mather%202021.pdf),
  [Australian forest raptors](https://news.flinders.edu.au/blog/2021/09/29/ancient-eagle-ruled-the-roost/)
  and the [Argentine fossil record](https://www.app.pan.pl/archive/published/app66/app009332021.html).
  The South Island window approximates [Haast's eagle](https://www.nzbirdsonline.org.nz/species/haasts-eagle)
  with a rounded [extinction date](https://teara.govt.nz/sites/default/files/d-13664-enz.pdf).
- The white head and tail follow the [North American bald eagle range](https://www.nps.gov/places/000/bald-eagle.htm)
  and [late Pleistocene fossils](https://www.floridamuseum.ufl.edu/florida-vertebrate-fossils/species/haliaeetus-leucocephalus/).
  The wider northern range starts about 12,000 years ago, after the ice.
- The [African scops owl](https://www.owlpages.com/owls/species.php?s=550) uses
  acacias and other trees on the savanna and wooded steppe of sub-Saharan Africa.
  As with parrots, the game projects its modern range back 21,000 years.
- The parrot boxes approximate the ranges of [scarlet macaws](https://animaldiversity.org/accounts/Ara_macao/)
  in Central and South America, [African greys](https://animaldiversity.org/accounts/Psittacus_erithacus/)
  in West and Central Africa, and [eclectus parrots](https://animaldiversity.org/accounts/Eclectus_roratus/)
  around the Moluccas, New Guinea and Cape York. Each also requires suitable forest
  trees. Applying these ranges across the last 21,000 years is a game assumption.
  The sources describe modern distributions.
- Existing windows are preserved for ostriches, emus (with Tasmania's extinction around 1865) and peacocks in `modern`, penguins
  and their colonies in `penguin`, the Mauritius dodo in `dodo`, and Gastornis and
  terror birds in `cenozoic`. Chickens follow the dated regional farm herds in
  `livestock.json`. These windows describe the game's coverage. They do not
  date species origins.

## Armoured dinosaurs and iguanodonts

`fauna::ancient` in `timefly_core` places them at the Cretaceous stops.

- **Ankylosaurs with clubs** stand at 66 million years in North America and Asia. *Ankylosaurus*
  lived in Laramidia at the very end of the Cretaceous; its club, half rings, horns and low plates
  follow [Arbour and Mallon 2017](https://facetsjournal.com/doi/10.1139/facets-2017-0063).
  [*Tarchia*](https://en.wikipedia.org/wiki/Tarchia), the youngest known in Asia, bears tooth marks
  laid to *Tarbosaurus*. The southern lands' few late kinds had
  [another sort of tail](https://en.wikipedia.org/wiki/Parankylosauria) and are left out.
- **Nodosaurs**, without a club, stand at 100 million years in the north. The model follows
  [*Sauropelta*](https://en.wikipedia.org/wiki/Sauropelta) for its spines and long tail and
  [*Borealopelta*](https://en.wikipedia.org/wiki/Borealopelta) for its reddish brown back and pale
  belly. The smaller [*Animantarx*](https://en.wikipedia.org/wiki/Animantarx) lived in Utah 106 to
  97 million years ago.
- **Iguanodonts** stand at 100 million years on every continent.
  [*Iguanodon*](https://en.wikipedia.org/wiki/Iguanodon) itself, whose hands and stiff tail the
  model follows, lived 130 to 120 million years ago, between two stops. Its relatives lived on:
  [*Eolambia*](https://en.wikipedia.org/wiki/Eolambia) in Utah 97 million years ago,
  [*Probactrosaurus*](https://en.wikipedia.org/wiki/Probactrosaurus) in China and, more distantly,
  [*Muttaburrasaurus*](https://en.wikipedia.org/wiki/Muttaburrasaurus) in Australia, whose thumb
  spike is in doubt. One model for all of them is a simplification.

## Edmontosaurus, Torvosaurus and Spinosaurus

`fauna::ancient` places these too.

- ***Edmontosaurus*** walks in herds at 66 million years in North America, one band for a marked
  place, with young beside the grown. The fleshy crest on its neck and back, the row of spikes down
  its tail and its hoofs follow the
  [mummies described in 2025](https://news.uchicago.edu/story/uchicago-paleontologists-unveil-duck-billed-dinosaur-mummies).
  The model is 9.5 m long; the biggest grew past 12 m. A tyrannosaur there is after one as often as
  after a horned dinosaur. Asia's duckbills of that time were other kinds and are left out.
- ***Torvosaurus*** stands at 150 million years in the north, for the finds in
  [Colorado, Portugal and Germany](https://en.wikipedia.org/wiki/Torvosaurus); Asia, which the game
  doesn't tell from Europe then, is a simplification. It is some 10 m long, bigger than the allosaurs
  it lived among, with a longer and narrower snout and short strong arms. There is one for every
  three allosaur hunts. That it hunted alone is a guess from how few of them are found.
- ***Spinosaurus*** fishes at 100 million years by the rivers and lakes of Africa north of the
  equator of that time, for the finds in
  [Egypt, Morocco and Niger](https://en.wikipedia.org/wiki/Spinosaurus). It is 14 m long, its sail
  1.7 m high and its tail deep like a paddle. How it lived is argued over: here it walks on two legs
  and wades to fish like a heron, as [Sereno and others](https://pmc.ncbi.nlm.nih.gov/articles/PMC9711522)
  have it, and does not dive or swim. Its colours are made up.

## Sun bears

`SunBear` lives in the rainforests and seasonal forests of Southeast Asia, from north-eastern India
and Yunnan to Sumatra and Borneo, over the last 21,000 years. Its boxes follow the countries in
[Wikipedia's account](https://en.wikipedia.org/wiki/Sun_bear): the range before it shrank in the
last centuries, simplified. The top of 2,100 m is a round figure between the 1,200 m usual in
Thailand and Malaysia and the 3,000 m reported from India. Java, where only Pleistocene fossils are
known, is left out. The model is 1.2 m long and 70 cm tall at the shoulder, black, with a pale
muzzle and a golden crescent on its chest. It walks, stands up and claws at trunks as it does after
bees' nests; that it also climbs and sleeps in trees is not shown.

## The giants of the emptier stops

`fauna::cenozoic` chooses them from the `cenozoic` rows, the models are `giants.rs` and
`great_birds.rs` in `timefly_wildlife`. Each land has the biggest animals known from it near the
stop's date. The boxes are broad: a kind known from a few sites stands for its whole land. Where a
row stands for something less certain than that, it is said here.

**50 million years**

- [*Uintatherium*](https://en.wikipedia.org/wiki/Uintatherium): 50.5 to 37 million years ago in
  North America, and in Henan, China. 1.5 m at the shoulder; estimates of its weight run from 0.7 to
  4.5 t. Three pairs of knobs under the skin, and sabres with a flange of the jaw behind each.
- [*Coryphodon*](https://en.wikipedia.org/wiki/Coryphodon): North America, Europe, Mongolia, China
  and Ellesmere Island, so it also stands for the Arctic. It is near its last date at this stop.
- [*Numidotherium*](https://en.wikipedia.org/wiki/Numidotherium): Algeria, about 46 million years
  ago, 0.9 to 1 m tall. It stands for all of Africa and Arabia. In India, then an island, it stands
  in for the anthracobunids, which were of its size; that is a simplification.
- [*Carodnia*](https://en.wikipedia.org/wiki/Carodnia): Brazil and Patagonia, the largest mammal of
  its time in South America, as big as a tapir.
- [*Notiolofos*](https://en.wikipedia.org/wiki/Notiolofos): Seymour Island, 55 to 34 million years
  ago, some 400 kg: Antarctica's largest, here and at 35 million years.
- *Dromornis* in Australia at 50 and 35 million years is an inference. The oldest bones of its family
  are 25 million years old, but [a foot in Eocene rock near Brisbane](https://research.monash.edu/en/publications/the-foot-of-a-bird-from-the-eocene-redbank-plains-formation-of-qu/)
  may be a relative's, and those early birds were smaller.

**35 million years**

- The giant hornless rhinoceros is [*Urtinotherium*](https://en.wikipedia.org/wiki/Urtinotherium), of
  Mongolia, China and Kazakhstan, 5 to 6 t, a little smaller than the later *Paraceratherium*.
- [*Embolotherium*](https://en.wikipedia.org/wiki/Embolotherium): Mongolia and China, 2.5 m at the
  shoulder and about 3 t, with a ram of bone on its nose.
- [*Arsinoitherium*](https://en.wikipedia.org/wiki/Arsinoitherium): Egypt, Libya and Ethiopia, and
  its family in Arabia. 1.75 m at the shoulder.
- [*Palaeotherium*](https://en.wikipedia.org/wiki/Palaeotherium): Europe. The model is *P. magnum*,
  1.3 m at the shoulder; it had a long neck and three toes, and no trunk.
- [Astrapotheres](https://en.wikipedia.org/wiki/Astrapotheriidae) in South America, also at 20
  million years. The trunk is inferred from the high nostrils.

**20 to 5 million years**

- [*Gomphotherium*](https://en.wikipedia.org/wiki/Gomphotherium_land_bridge) left Africa for Eurasia
  about 20 million years ago and reached North America some 4 million years later. With it in Africa
  is *Deinotherium*, for [*Prodeinotherium*](https://en.wikipedia.org/wiki/Prodeinotherium), whose
  oldest remains are from Kenya.
- [*Dromornis*](https://en.wikipedia.org/wiki/Dromornis), Australia's thunderbird, to 3 m tall and
  over 500 kg. Its box in New Guinea, then the edge of Australia, is an inference.
- **Moa** in New Zealand from 20 million years: [St Bathans](https://en.wikipedia.org/wiki/St_Bathans_fauna)
  has the bones and thick eggshell of early ones, 19 to 16 million years old. They end 570 years ago.
- **Elephant birds** in Madagascar from 20 million years: none so old has been found, but
  [their DNA](https://www.nature.com/articles/s41467-023-36405-3) parts the giant kinds from each
  other before that. They end 1,000 years ago.
- American mastodons stand in for *Mammut borsoni* in the far north of Eurasia.

**The last million years**

- [*Palaeoloxodon*](https://en.wikipedia.org/wiki/Palaeoloxodon) (the straight-tusked elephant)
  covers Africa until 130,000 years ago, and the Middle East, India and eastern Asia, there with
  [*Stegodon*](https://en.wikipedia.org/wiki/Stegodon), which has Southeast Asia to itself.
- [*Elasmotherium*](https://en.wikipedia.org/wiki/Elasmotherium): the steppe from the Dnieper to
  Kazakhstan, until [39,000 years ago](https://www.nature.com/articles/s41559-018-0722-0). It has a
  low pad of horn on its brow. No horn was ever found, and a study of 2021 showed that the thin dome
  could not have carried the long one it is often drawn with.
- **Wild yak** on the Tibetan Plateau, the Pamirs and the Tian Shan. The boxes keep to the north of
  the Himalaya. How long it has lived there is an inference; today it keeps to the plateau's north.
- [**Muskox**](https://en.wikipedia.org/wiki/Muskox) on the Arctic tundra: in Siberia until 2,600
  years ago, in Alaska until hunters killed the last in the 19th century, and in Canada and
  Greenland to this day. The herds set free since the 1930s are not in the table.

- The woods of Siberia and Manchuria have steppe mammoths and giant deer until 130,000 years ago,
  then woolly mammoths, woolly rhinoceroses and giant deer. Woolly mammoths, woolly rhinoceroses and
  aurochs are also in northern China to 14,000 years ago, and aurochs in the south of China and in
  Iran; the giant African buffalo reaches the Horn of Africa. These fill strips between better
  known ranges, so their edges are inferences.

**Lands gone since.** Some ground between Africa, India and Asia at 50 to 5 million years lies on
crust that has since been lost, so it has no continent of today (`Unknown`). Its rows continue the
animals of the nearest land.

**Hot deserts** have the giants of 50 to 5 million years a third as often as other land. Later
deserts have none of these animals; camels and other living kinds have their own rows.

**Left empty on purpose.** No land animal is known from Madagascar or New Zealand at 50 and 35
million years. Antarctica has none after its ice came, about 34 million years ago. On land at 400
million years there were only small arthropods, and at 540 million years nothing.

## The end of the Ice Age

The slider stops at 10,000, 11,085, 11,995 and 21,000 years. North America's mammoths,
mastodons, ground sloths and sabre-toothed cats have
[last dates of about 13,800 to 11,400 years ago](https://pmc.ncbi.nlm.nih.gov/articles/PMC2791611)
and are gone from 12,800 on. South America's large mammals
[fell away from 12,900 years ago to a low at 11,600](https://pmc.ncbi.nlm.nih.gov/articles/PMC8041891),
their end here. The last mainland mammoths held on in northern Siberia and the giant deer round
the Urals [into the Holocene](https://doi.org/10.1038/nature02890). Africa's
[giant buffalo](https://en.wikipedia.org/wiki/Syncerus_antiquus) died out about 12,000 or as late
as 4,000 years ago; the game keeps it to 10,000. Bison, moose and northern bald eagles start at
12,000 years and Iceland's birds at 11,500, when its ice drew back.

## Walrus haulouts

`walrus_haulouts.json` is made by [`bake_walrus_haulouts.py`](../../tools/bakers/bake_walrus_haulouts.py)
from the USGS [Pacific Walrus Coastal Haulout Database 1852-2016](https://doi.org/10.5066/F7RX994P)
(Fischbach, Kochnev, Garlich-Miller and Jay 2016; CC0 1.0), 150 haulouts from Kamchatka and Bristol
Bay to the Beaufort Sea. Correct a row in the script, which keeps the reasons, and not in the table.

- `herd` is the largest herd reported there: `few` (no count, or under ten), `tens`, `hundreds`,
  `thousands` or `tens_of_thousands`. It sets how many groups of 5 to 12 walruses gather on the
  shore nearest the charted place (within 12 km), and how many brown dashes mark them from the air.
  They lie on the beach there, and on higher ground only where there is no beach.
  The largest get 28 groups, far fewer animals than were counted.
- Haulouts are shown from 6,000 years ago: the database notes that walrus
  hunting at Round Island goes back almost that far (Schaaf 2015). Until then the `walrus` boxes of
  `animals.json` cover these seas, and the Atlantic's box holds at every date. Showing a haulout
  through all of that time is an assumption; the records start in 1852.
- A haulout last reported before the 1990s disappears ten years after the decade of that report
  (`until_ce`). Some records say more, and their rows carry a `note`: the Pribilof Islands were
  hunted out by 1805, and great herds gather at Point Lay only since 2007. A haulout with two
  spells of use has two rows.
- Left out: places where only single walruses were seen, two artificial islands, and three beaches
  used only in the autumn of 1978.
- The game's coast lacks some islets. Three haulouts have no other shore in reach (Cape Seryy, Egg
  Island and Fairway Rock), so no walruses show there. Two gather on the next shore instead: Walrus
  Island's herd on St Paul, and Me'eskyn Spit Island's on the coast 9 km away.
- Walruses use most of these beaches for one season of the year. The game has no seasons and shows
  them always.

## Paddocks

`paddocks.json` lists fenced meadows and the herd each holds. A paddock stands from its first
`herd` row on, and the last row that has begun sets the number of animals. `outline` is the fence
and `sheds` are the buildings the animals keep off, each a list of `[lat, lon]` corners.

The settlement tile keeps trees and made-up houses off the outline, lays its grass and builds its
fence (`crates/timefly_settlement/src/paddocks.rs`), and the wildlife stands the herd inside it. The
animals' places are fixed on Earth, so they are the same on every visit. From the air each one has
its own brown dash.

The Bison Paddock in Golden Gate Park:

- The outline and the shed are from [OpenStreetMap](https://www.openstreetmap.org/way/161707029)
  (© OpenStreetMap contributors, ODbL). The same outline is used at every date.
- The park has kept bison since 1891, at first in its east end. They were
  [in today's paddock by 1899](https://theclio.com/tour/1097/16). How many there were then is not
  recorded in what we read; 8 is a guess.
- There were [30 in 1918](https://www.foundsf.org/Buffalo), the most there have been. No count for the
  years after was found, so 30 stay until the herd was replaced.
- A new herd of [12 came in 1984](https://www.atlasobscura.com/places/golden-gate-park-bison), after
  tuberculosis. Five more in 2020 [made ten](https://www.atlasobscura.com/places/golden-gate-park-bison).
- The kind of fence at each date is not documented. The game builds posts, a rail and wires, 2 m high.

## Tree mammals

These ranges use the same 21,000-year approximation as the parrots. The tree
itself must also be a suitable host. Woodland boxes alone cannot place an animal
on bare ground.

- [Common marmosets](https://primate.wisc.edu/primate-info-net/pin-factsheets/pin-factsheet-common-marmoset/)
  use the native range in northeastern Brazil, excluding introduced populations.
- [Koalas](https://www.qld.gov.au/environment/plants-animals/animals/living-with/koalas/koala-information/koala-facts)
  require eucalyptus in eastern and southeastern mainland Australia.
- [Ring-tailed lemurs](https://lemur.duke.edu/discover/meet-the-lemurs/ring-tailed-lemur/)
  use wooded areas of southern Madagascar, including dry forest in the southwest.
- [Brown-throated three-toed sloths](https://xenarthrans.org/species/sloths/brown-throated-three-toed-sloth/)
  use tropical forest trees from Honduras through the Amazon and along the
  Atlantic coast of Brazil. The 1,800 m limit approximates lowland habitat.

## Ducks

`animals.json`, `ducks`: every row that holds a spot adds its kinds, and each party on the water
picks one of them; a kind named twice is twice as common. How many parties keep on each sort of
water, how they swim and rest, and how many ducklings they lead are in
`crates/timefly_core/src/fauna/ducks.rs`: those numbers are the project's own estimates, and so is
how common a kind is beside the others. The game has no seasons, so a box covers a kind's summer
and winter homes alike. Ranges and sizes follow the pages named here; boxes for living kinds start a
million years ago, a round number.

- **Mallards** are native to the [northern half of the world](https://www.iucngisd.org/gisd/speciesname/Anas+platyrhynchos).
  In eastern North America they were few: they [spread there in the 20th century](https://www.ducks.org/conservation/waterfowl-research-science/the-surprising-genetics-of-american-black-ducks-and-mallards),
  with birds bred and let go, and were the commonest duck of the Atlantic coast by the 1960s. Until then that was
  the [American black duck](https://en.wikipedia.org/wiki/American_black_duck). The game changes them over at 1930, so
  Central Park has black ducks in 1929 and mallards today. [New Zealand](https://www.nzbirdsonline.org.nz/species/mallard)
  brought mallards in seventeen times between 1870 and 1930.
- **[Wood ducks](https://en.wikipedia.org/wiki/Wood_duck)** were rare by the early 1900s and have since recovered; the
  table does not show the gap. They, black ducks and mallards are among the
  [ducks of Central Park](https://www.westsiderag.com/2024/02/09/birding-the-waterfowl-that-winter-in-central-park-who-and-where-they-are).
- **[Mandarin ducks](https://en.wikipedia.org/wiki/Mandarin_duck)** live in East Asia, and in Britain
  since some escaped from collections.
- **Other lands' ducks**: the [Indian](https://en.wikipedia.org/wiki/Indian_spot-billed_duck) and eastern
  spot-billed ducks (drawn alike), the [Pacific black duck](https://en.wikipedia.org/wiki/Pacific_black_duck),
  the [yellow-billed duck](https://en.wikipedia.org/wiki/Yellow-billed_duck) and the
  [white-faced whistling duck](https://en.wikipedia.org/wiki/White-faced_whistling_duck) of Africa, the
  [Muscovy duck](https://en.wikipedia.org/wiki/Muscovy_duck) from Mexico to Argentina and the
  [yellow-billed pintail](https://en.wikipedia.org/wiki/Yellow-billed_pintail) of southern South America and the Andes.
- **Early ducks**: [*Mionetta*](https://en.wikipedia.org/wiki/Mionetta) of Europe and Kazakhstan from 28 million
  years ago, then the first of [*Anas*](https://en.wikipedia.org/wiki/Anas), known from Hungary, the Sea of Azov, Yunnan,
  Kansas, South Dakota and Oregon. Nobody knows their colours, so they are drawn plain.

Central Park's ponds are as deep as `data/landmarks/landmarks.json` says, with its sources there.

## Hippos

`animals.json`, `hippos`. A pod keeps in a lake or a slow river 14 m wide or more, in water about a
hippo's length deep, near a shore. Where a river is shallower, down to 1.6 m, it is one of small cows. How many there are, how they lie and how they dance are in
`crates/timefly_core/src/fauna/hippos.rs`, and are the project's own.

- **Size, pods and breath**: [Wikipedia](https://en.wikipedia.org/wiki/Hippo). They cannot swim or float: they
  [walk and bound along the bottom](https://math.wcupa.edu/sciences-mathematics/biology/fFish/documents/2009JM%20Hippo.pdf)
  (Coughlin and Fish 2009: about half a metre a second, off the bed for much of a stride). The dance is made of
  those bounds, and of turns, rolls and bows that no hippo was ever filmed at. Each dances freestyle, by itself.
- **Clear water**: a pod's pool is as clear as a spring, so that the dance can be seen, whatever the river round it. Such
  pools are real at [Mzima Springs](https://en.wikipedia.org/wiki/Mzima_Springs) in Kenya, where hippos were filmed under
  water; most of their rivers are muddy.
- **Where they are gone**: the last known in Egypt was killed in 1816, and by 1858 they were left on the Nubian Nile only
  round [Meroe](https://biblio.naturalsciences.be/associated_publications/bjz/130-1/volume-130-1-pp-59-66.pdf). They lived in
  the [southern Levant until the Iron Age](https://pmc.ncbi.nlm.nih.gov/articles/PMC2670510), in the lakes of the
  [green Sahara](https://pmc.ncbi.nlm.nih.gov/articles/PMC2515196), and in
  [Europe from Britain to Italy](https://eprints.whiterose.ac.uk/id/eprint/234512/) in the last warm spell. A few held out on the
  Upper Rhine until about 31,000 years ago; the table leaves them out. The last of the
  [Berg River](https://en.wikipedia.org/wiki/Berg_River) was shot in 1869, and the Cape's box ends there; today's
  few reserves south of the [Lowveld](https://speciesstatus.sanbi.org/assessment/last-assessment/2064/) are left out too.
- **Colombia** has had them since [some got loose in 1993](https://en.wikipedia.org/wiki/Hippo).
- **[Malagasy hippos](https://en.wikipedia.org/wiki/Malagasy_hippopotamus)** were about 2 m long and died out about a
  thousand years ago. Nobody knows their colour; they are drawn a pygmy hippo's brown.

## Monkeys

`animals.json`, `monkeys`: those that swing through the trees. A troop goes along three or more climbable trees,
hand over hand from branch to branch, and leaps from tree to tree. The boxes for living kinds start a million years ago, a round
number, and do not show where forests have since been cleared: the trees that the game draws do that.

- **How they swing** follows [gibbons and doucs filmed side by side](https://people.ohio.edu/stevensn/documents/Wright%20et%20al%202008%20Comparisons%20of%20suspensory%20behaviors%20among%20gibbons%20and%20doucs.pdf)
  (Wright and others 2008). It is a gibbon's and a spider monkey's usual way to go, and nearly half of a captive douc's.
  Colobus monkeys and langurs mostly run and leap; that they swing here is the game's own doing. The side branches they
  swing from, under the crowns, are the game's own too.
- **[Geoffroy's spider monkey](https://animaldiversity.org/accounts/Ateles_geoffroyi)**, Mexico to Panama, and the
  [black spider monkeys](https://primate.wisc.edu/primate-info-net/pin-factsheets/) of the Amazon and the Guianas, four near
  kinds in one. Both hold on with their tails.
- **The mantled guereza**, the black and white colobus (up to 3,300 m), the **red-shanked douc** (up to 1,500 m) and
  the **gray langurs**, all by [Primate Info Net's factsheets](https://primate.wisc.edu/primate-info-net/pin-factsheets/).
- **The white-handed gibbon**, up to 1,200 m, is an ape. China's last gibbons of
  [other kinds](https://pmc.ncbi.nlm.nih.gov/articles/PMC4632630), once as far north as the Yellow River, are not drawn.

## Platypuses

`animals.json`, `platypus`. The [Australian Platypus Conservancy](https://platypus.asn.au/distribution/) gives the range:
the east from about Cooktown to Tasmania and King Island, the lower Murray and the Adelaide hills until before 1900, and the
west of Kangaroo Island since some were let go there from 1928 on. The
[Australian Museum](https://australian.museum/learn/animals/mammals/platypus/) gives its size, and how it rows with its
forefeet, steers with the hind ones and shuts its eyes under water. Its dives of half a minute, the ten seconds between
two and the depths are from [Bethge's study in Tasmania](https://fpa.tas.gov.au/__data/assets/pdf_file/0005/243563/Bethge2003.pdf).
The living kind is known from [about 122,000 years ago](https://connectsci.au/az/article/45/3/AZ26018/278984/A-surprisingly-recent-record-of-the-toothed),
and the box starts there.

## Giant anteater

The [Smithsonian species account](https://nationalzoo.si.edu/animals/giant-anteater)
and [Brazilian phylogeography study](https://www.mdpi.com/1424-2818/14/7/542)
inform the lowland forest, savanna and grassland boxes from Honduras to northern
Argentina. The 1,500 m ceiling and the usual 21,000-year window are simulation
choices. The boxes approximate suitable habitat and omit local population losses.

## Gila monster

It lives in the deserts and dry scrub of south-western Utah, southern Nevada, Arizona,
south-western New Mexico, Sonora and northern Sinaloa, up to about 1,500 m
([Animal Diversity Web](https://animaldiversity.org/accounts/Heloderma_suspectum/),
[Wikipedia](https://en.wikipedia.org/wiki/Gila_Monster)). The boxes follow that outline
roughly, and the usual 21,000-year window is a simulation choice. It spends about 90% of its
life underground, so it is one of the sparse animals, met a third as often as the others. From
the air a dot marks it.

## Perentie

Australia's largest lizard, over 2 m long, lives in the arid country from the coast of Western
Australia to western Queensland ([Wikipedia](https://en.wikipedia.org/wiki/Perentie), [Australian
Faunal Directory](https://biodiversity.org.au/afd/taxa/Perentie)). The four boxes follow the
bioregions listed there. It is one of the sparse animals, so a dot marks it from the air. Its
rows of ringed spots, netted neck and spotted legs follow the [species
profile](https://www.nespthreatenedspecies.edu.au/media/gd5klgtk/azm_species-profile_perentie_v1.pdf)
of the Arid Zone Monitoring project.

## Black and white tegu

*Salvator merianae* lives in open woods, savanna and grassland from Bahia to central Argentina, up
to about 1,250 m ([Wikipedia](https://en.wikipedia.org/wiki/Argentine_black_and_white_tegu), [range
study](https://pmc.ncbi.nlm.nih.gov/articles/PMC6033913/)). The boxes are a rough outline of that.
Males reach 1.2 to 1.4 m. The nine or ten crossbands of pale spots are from the [Honolulu
Zoo](https://www.honoluluzoo.org/services/argentine-black-and-white-tegu/). The Amazon's gold tegus
and the red tegu are other species and not in the game, and neither are the ones that people have
let loose in Florida. A tegu sleeps through the winter in its burrow; the game shows it all year.

## Megalania

The giant monitor of Ice Age Australia is known from the east of the continent and the Lake Eyre
basin, in open forest and woodland ([Australian
Museum](https://australian.museum/learn/australia-over-time/extinct-animals/megalania-prisca/)). The
latest bone that may be its own is some [50,000 years
old](https://en.wikipedia.org/wiki/Megalania). Its length is disputed, from 4.5 m to more than
5.5 m; it is drawn 4.8 m long, with the low crest on its snout that its skull had. Nobody knows its
colour: it takes a plain brown, as many big monitors do. A hunter, it is met a third as often as
the plant eaters it lived among.

## Monitors by the water

The Asian water monitor (*Varanus salvator*) and the Nile monitor (*Varanus niloticus*) are in
`crates/timefly_core/src/maritime/wildlife/monitors.rs`, as they walk in and out of the water
with the crocodiles. They live on low banks and grow to [about
2 m](https://www.thestar.com.my/lifestyle/living/2026/03/31/monitor-lizards-the-giants-of-bangkok039s-urban-jungle).

- **Water monitors** range from Sri Lanka and Bengal through Southeast Asia to Sulawesi, Wetar and
  the Philippines, up to [1,800 m](https://en.wikipedia.org/wiki/Asian_water_monitor). The
  Philippine ones have been species of their own [since
  2007](https://en.wikipedia.org/wiki/Yellow-headed_water_monitor) and are drawn the same. They
  are twice as thick on the ground in a box round greater Bangkok, and thickest round the lakes of
  Lumphini Park, which has [about 400](https://en.wikipedia.org/wiki/Lumphini_Park): the game puts
  one on about every 34 m of shore, some 180.
- **Nile monitors** live by rivers and lakes south of the Sahara and along the Nile through Egypt,
  up to [1,600 m](https://animaldiversity.org/accounts/Varanus_niloticus/), but not in the Horn, the
  Kalahari or the western Cape.

The boxes are rough outlines, how many there are is a guess, and the 21,000-year window is a
simulation choice. The low banks they need keep them off the ground the sea covered.

## PHYLACINE 1.2.1 mammal ranges

`phylacine_ranges.bin` is generated by [`bake_phylacine_ranges.py`](../../tools/bakers/bake_phylacine_ranges.py)
from PHYLACINE 1.2.1 (Faurby et al. 2018, *Ecology* 99(11):2626,
[Dryad doi:10.5061/dryad.bp26v20](https://doi.org/10.5061/dryad.bp26v20); updated release v1.2.1,
Faurby et al. 2020, [Zenodo doi:10.5281/zenodo.3690867](https://doi.org/10.5281/zenodo.3690867),
[GitHub companion](https://github.com/MegaPast2Future/PHYLACINE_1.2); CC0 1.0).
It holds 56 mammal groups covering 101 PHYLACINE species (95 non-empty bitmask planes) on the
original 142×360 Behrmann cylindrical equal-area grid (`EPSG:6933`, ~96.5 km at 30° N/S),
packed into a single zstd-compressed `TFP1` blob (10,851 bytes) compiled in via `include_bytes!`.

- **Temporal rule:** `crates/timefly_core/src/fauna/phylacine.rs` applies PHYLACINE masks only
  within the atlas's last-interglacial-to-present window (0 to 130,000 years BP). Modern stops
  from 1991 CE onward (`age <= 35 yr BP`) use **`Current`** (IUCN 2016-3 native extant ranges);
  earlier stops up to 130 ka use **`Present_natural`**, intersected with each row's existing
  regional boxes, biomes, elevation limits and historical extinction cutoffs (`until` / `until_ce`).
  For stops older than 130 ka, PHYLACINE is bypassed and the existing bounding boxes apply.
  Modern mammal layers coordinate with [#981](https://github.com/adsouza/time-fly/issues/981)
  (GBIF/BioTIME) so current distributions can be reconciled against occurrence records in one place.
- **Projection:** `phylacine.rs` evaluates the closed-form forward WGS84 Behrmann projection
  (`+proj=cea +lat_ts=30 +lon_0=0 +x_0=0 +y_0=0 +datum=WGS84 +units=m +no_defs`), matching
  `pyproj` `EPSG:6933` to sub-millimetre accuracy with longitude wrapping at ±180° and zero
  reprojection blurring.
- **Taxonomy synonymy:** checked by the baker against `Synonymy_table_with_unaccepted_species.csv`
  (`Loxodonta_cyclotis` → `Loxodonta_africana`, `Uncia_uncia` → `Panthera_uncia`,
  `Bos_grunniens` → `Bos_mutus`) plus accepted taxonomic equivalents outside IUCN 2016-3
  (`Osphranter_rufus` → `Macropus_rufus`, `Syncerus_antiquus` → `Pelorovis_antiquus`,
  `Palaeoloxodon_antiquus` / `P. namadicus` → `Elephas_antiquus` / `E. namadicus`).
  Two taxa named in comments or literature are absent from PHYLACINE 1.2.1: `Bison_priscus`
  (lumped into the extant *Bison* lineage) and `Hippopotamus_laloumena` (Malagasy hippos use
  `H. lemerlei` and `H. madagascariensis`).
- **Rows intentionally kept box-only:** domesticated, introduced or caravan ranges
  (`IcelandicHorse`, `Llama`, `bactrian_camel`, `dromedary`, Colombia hippos from 1993,
  Kangaroo Island platypuses from 1928), fine historical strips absent from 96.5 km rasters
  (`platypus` lower Murray before 1900, Wrangel Island `Woolly`), paleoclimate hippo boxes
  (green Sahara and Eemian Europe), and fossil rows where PHYLACINE has zero cells inside the
  curated box (Horn of Africa `Buffalo`, New Guinea `Diprotodon`, Middle East/Africa
  `StraightTusk` ending at 130 ka). `manatee` intersects PHYLACINE with its Atlantic/Caribbean
  boxes so the coarse 96.5 km Panama cell cannot spill onto the Pacific coast.

