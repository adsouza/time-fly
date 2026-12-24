# Milestone 5: the settlement coverage table

M5 Task 16. For every culture region and era band where people lived, the kit family its
settlements are built with: a family made for that place and time, a fallback to the nearest
family by climate and era with a citation, or a recorded gap. The table is data in
`crates/timefly_core/src/settlement/coverage.rs` (`COVERAGE`); its tests fail if an inhabited
combination has no entry, if an entry names a combination nobody lived in, or if this page's
table below differs from the data. For the owner's review (Q8) at the end-of-M5 playtest.

## What counts as a combination

- **Regions:** the 48 culture regions of `data/culture/regions.json`, base and override
  regions alike. Task 16 added four inhabited places the sheet's columns lacked: **Northern
  Eurasia** (Russia's forest and tundra east of the Urals, with the Amur and Chukotka), the
  **Southern Cone** (Argentina, Uruguay, Paraguay and Chilean Patagonia), **Central Africa** (the
  Congo basin and Angola) and **Lower Central America** (Costa Rica, Panama and Colombia's
  Caribbean north). They hold no chronology entries, so they caption nothing; their settlements
  need them for their kits, and each has its own modern-town (and colonial) style rule.
- **Era bands:** before farming (to the region's first farming entry, or to 4000 BCE if that
  is sooner); early farming (from the region's first farming entry to 4000 BCE, only where
  farming began before then); 4000–1000 BCE; 1000 BCE–500 CE; 500–1500 CE; 1500 CE to the
  present. Foraging after 4000 BCE falls in the fixed bands, whose entry is then the camps
  family.
- **Inhabited:** the arrival table (`data/culture/human_arrival.json`) has people somewhere in
  the region before the band ends. The region's first farming entry is the oldest one captioned
  over its ground, as the settlement placement reads it (`settlement::first_farming`), so a
  region with none (the Andes, Southeast Asia, Japan, Australia) has no early-farming band: its
  sites stay camps until HYDE's land use shows cropland there.

## How the table is read

- **Camps are camps, but for herders and the Arctic.** A camp is built from the camps family
  whatever the band, unless the band's entry is the steppe yurt or the northern and Arctic
  family (`coverage::CAMP_FAMILIES`): the steppe's herders and the Arctic's hunters live in
  camps of yurts, tents and winter houses. Otherwise the band's entry is what hamlets, villages
  and towns build. That is why a forager band (Australia before 1788, the Jōmon) names the camps
  family: nothing else stands there.
- **Modern towns.** In the band from 1500 CE, a market town or town where the style rules give
  modern blocks (`REGION_ERA_STYLES`: Europe from 1850, North America and Australia from 1880,
  most of the rest from 1950) builds from the modern family, and from 1970 (`Style::Metro`)
  from the present-day family's towers, flats and suburbs; villages keep the band's family,
  except that from 1950, where it is timber and thatch (`coverage::MODERN_VILLAGE_ROWS`: Europe,
  North America, Australia, southern Chile, northern Eurasia), they build the modern family's
  houses, and from 1970 the present-day family's suburban houses. A city district of 200
  people a built hectare or more (GHS-POP at 1991 and Present: Karachi, Mumbai, Dhaka, Delhi)
  builds from the dense family (`metro-dense`, `fabric::District::dense`): small blocks packed
  with flat-roofed walk-ups painted pale, not the metro's terraces of brick under dark roofs.
- **Europe's town houses** (`settlement::europe`): from 1501 to 1970 the market towns and towns of
  Europe, and of its settlers in eastern North America and Australia, build their own country's
  town houses in place of the timber, stone and modern families: `georgian-brick` (Britain and
  Ireland from 1667, the settlers' towns), `canal-brick` (the Low Countries and the Hanse's
  ports) and `european-town` (timber-framed houses until each country's own begin, then France's
  under mansards, central Europe's under steep tile, the south's under low tile). Villages keep
  the row's family.
- **South Asia from 1000 BCE** (`settlement::south_asia`): from 1000 BCE (after the Harappan
  towns, through the Mauryas, Guptas and Cholas) to 1858 the Indus rows
  (`india`, `indus-valley`) build with the South Asian mud, thatch and country tile family. The
  village stays mostly kutcha, its walls of mud, but each house's roof follows the rains by a
  share (`south_asia::Zone`): in the arid north-west (Sindh, the Punjab, Rajasthan, Kutch) most
  are flat roofs of mud; on the Ganga plain, in central India, the Deccan and the Tamil country
  most are thatch over mud, a few under country tile and a few flat; in Bengal and the east
  nearly all thatch; on the wet coast west of the Ghats steep tile or thatch. A few houses in a
  village, and about a third of a town's, are pucca brick under lime plaster. Bengal's bamboo
  walls and the west coast's laterite are drawn as mud.
- **South Asia from 1858** (`settlement::south_asia`): the Indus rows (`india`,
  `indus-valley`) build with the South Asian brick, tile and iron family from 1858, when Crown
  rule, the railways, the canals and the Public Works Department spread the clamp kiln's burnt
  brick, Mangalore tile and corrugated iron. Each house of a village takes its way of building
  by a share: under the Raj most stay kutcha (mud under a flat roof in the arid north-west;
  elsewhere mud under a thatched gable, the `south-asian-brick-wet` family, so a village keeps
  the roofs it had before 1858), about a fifth are brick
  under a tiled gable, a few limewashed brick, and about one in eight is under corrugated iron;
  from 1960 most are pucca. A town's courtyard houses are limewashed or mud.
- **Local traditions and contact dates.** The areas in `data/culture/contact.json` give the
  first and last years for local house types and layouts. The eastern woodlands and Plains
  use their regional kits from 1000 CE. The 1526 stop distinguishes Spanish foundations from
  nearby Nahua and Maya towns. Smaller areas take precedence within a broader region. The
  1857 stop splits the wide areas by founding date: Australia's colonies (1788–1836) ahead of
  their frontier (to 1870), New Zealand's settlements (1840–1883), the Amazon's river towns
  ahead of its interior (to the rubber boom, 1880), and the far West's gold-rush districts
  (1850–1898).
- **One family per combination.** A band of five centuries in a region the size of a continent
  hides variety, and the notes say where. The known compromises: South Asia's wet south and
  east built in timber and thatch, not the Indus family's mud brick; the Amazon's forest villages
  stayed thatch after the colonial towns; Siberia's reindeer herders kept their tents after the
  Russian log villages came; Japan's Yayoi built raised granaries the camps family doesn't have.
- **Which row a site reads** (`coverage::family_at`): the smallest region holding the site
  (read at the centre of its 0.01° cell, about 1 km) with a row for the site's band. Places in
  no region (the Sahara south of 24° N in Libya and Western Sahara, southern Afghanistan, remote islands)
  build camps.

## The kit families

Task 17 builds them in this order, after the Indus family of Task 12:

| Family | Id |
|---|---|
| Harappan baked and mud brick | `indus` |
| Pre-farming camps | `camps` |
| Mesopotamian and Levantine mud brick | `near-east-mud-brick` |
| Mediterranean stone | `mediterranean-stone` |
| Temperate European timber and thatch | `european-timber` |
| Egyptian riverside mud brick | `egyptian-mud-brick` |
| Chinese rammed earth and timber | `chinese-earth-timber` |
| Sub-Saharan thatch round houses | `african-round-house` |
| Mesoamerican and Andean adobe and stone | `american-adobe-stone` |
| North American longhouse, pueblo and earth lodge | `north-american` |
| Eastern Woodlands bark longhouses and wigwams | `eastern-woodlands` |
| Plains earth lodges and tipis | `plains` |
| Steppe yurts | `steppe-yurt` |
| South and Southeast Asian timber on stilts | `asian-stilts` |
| Pacific islands | `pacific-islands` |
| Northern and Arctic forms | `northern-arctic` |
| Modern towns | `modern` |
| Chibchan stone, cane and thatch | `chibchan` |
| Present-day towns | `metro` |
| Present-day dense cities | `metro-dense` |

## The table

| Region | Era | Built with | How | What was built |
|---|---|---|---|---|
| Nile–Sahara | before farming | Pre-farming camps | family | Foragers and fishers of the Nile and the green Sahara (Early Khartoum). |
| Nile–Sahara | early farming | Sub-Saharan thatch round houses | fallback (Edwards 2004) | Neolithic Sudan's herders (Kadero, Esh Shaheinab) lived in round huts of posts, reed and mats. |
| Nile–Sahara | 4000–1000 BCE | Egyptian riverside mud brick | fallback (Edwards 2004) | Kerma's town of mud-brick houses and round huts round the Western Deffufa; A- and C-Group villages in Lower Nubia. |
| Nile–Sahara | 1000 BCE–500 CE | Egyptian riverside mud brick | fallback (Edwards 2004) | Napata and Meroë: mud-brick and red-brick towns with Egyptian-style temples. |
| Nile–Sahara | 500–1500 CE | Egyptian riverside mud brick | fallback (Edwards 2004) | Christian Nubia (Makuria, Old Dongola): vaulted mud-brick houses. |
| Nile–Sahara | 1500 CE–present | Egyptian riverside mud brick | fallback (Oliver 1997) | The Funj towns (Sennar) and Nile villages of flat-roofed mud brick; the tukul round huts south of Khartoum are left to the round-house family's villages in Africa. |
| West Africa | before farming | Pre-farming camps | family | Foragers of the savanna and the green Sahara (Gobero's Kiffians and Tenerians). |
| West Africa | early farming | Sub-Saharan thatch round houses | family | Saharan and Sahelian cattle herders' camps of round huts. |
| West Africa | 4000–1000 BCE | Sub-Saharan thatch round houses | family | Dhar Tichitt's stone-walled compounds of round houses; Kintampo villages in Ghana. |
| West Africa | 1000 BCE–500 CE | Sub-Saharan thatch round houses | family | Nok villages; Jenne-jeno's first round houses of puddled mud (McIntosh 1995). |
| West Africa | 500–1500 CE | Sub-Saharan thatch round houses | family | Compounds of round and rectangular houses of mud under thatch; Igbo-Ukwu and Ife. |
| West Africa | 1500 CE–present | Sub-Saharan thatch round houses | family | Compounds of round houses under conical thatch across the savanna; rectangular courtyard houses in the forest towns. |
| Southern Africa | before farming | Pre-farming camps | family | San foragers' brush shelters (Blombos Cave, the Drakensberg). |
| Southern Africa | 4000–1000 BCE | Pre-farming camps | family | San foragers; no farming yet. |
| Southern Africa | 1000 BCE–500 CE | Sub-Saharan thatch round houses | family | Khoe herders from about 2,000 years ago, then the first Bantu farmers' villages of round houses (about 200 CE). |
| Southern Africa | 500–1500 CE | Sub-Saharan thatch round houses | family | The Central Cattle Pattern of Schroda, Toutswe and Mapungubwe; Great Zimbabwe's stone enclosures round round houses (Huffman 2001). |
| Southern Africa | 1500 CE–present | Sub-Saharan thatch round houses | family | Homesteads of round houses round a cattle byre; Cape Dutch and colonial towns from 1652, modern towns from 1935. |
| Egypt | before farming | Pre-farming camps | family | Foragers of the Nile valley and the desert oases (Qadan, Isnan). |
| Egypt | early farming | Egyptian riverside mud brick | family | The first farming villages (Fayum, Merimde, Badari): huts of mud and reed, oval houses of mud. |
| Egypt | 4000–1000 BCE | Egyptian riverside mud brick | family | Naqada and the kingdoms: mud-brick houses and towns (Kemp 2006), Deir el-Medina and Amarna. |
| Egypt | 1000 BCE–500 CE | Egyptian riverside mud brick | family | Late Period, Ptolemaic and Roman Egypt: mud-brick tower houses (Karanis). |
| Egypt | 500–1500 CE | Egyptian riverside mud brick | family | Coptic and Islamic Egypt: mud-brick villages, Fustat and Cairo's courtyard houses. |
| Egypt | 1500 CE–present | Egyptian riverside mud brick | family | Mud-brick villages of the valley and the delta; modern towns from 1955. |
| Levant | before farming | Pre-farming camps | family | Natufian foragers' round pit houses (Ain Mallaha). |
| Levant | early farming | Mesopotamian and Levantine mud brick | family | Pre-Pottery Neolithic Jericho and its round, then rectangular, mud-brick houses. |
| Levant | 4000–1000 BCE | Mesopotamian and Levantine mud brick | family | Chalcolithic and Canaanite towns of mud brick on stone footings. |
| Levant | 1000 BCE–500 CE | Mesopotamian and Levantine mud brick | family | Israelite four-room houses and Phoenician towns: stone footings, mud-brick walls, flat roofs. |
| Levant | 500–1500 CE | Mesopotamian and Levantine mud brick | family | Byzantine and Islamic towns; courtyard houses round the mosque from 636. |
| Levant | 1500 CE–present | Mesopotamian and Levantine mud brick | family | Ottoman villages and towns of stone and mud brick under flat roofs; modern towns from 1955. |
| Maghreb | before farming | Pre-farming camps | family | Iberomaurusian and Capsian foragers. |
| Maghreb | 4000–1000 BCE | Pre-farming camps | family | Neolithic herders of the Capsian tradition; few of their houses are known. |
| Maghreb | 1000 BCE–500 CE | Mediterranean stone | family | Carthage, the Numidian kingdoms and Roman Africa: towns of stone. |
| Maghreb | 500–1500 CE | Mesopotamian and Levantine mud brick | fallback (Bianca 2000) | The Islamic towns (Kairouan, Fez) and the Berber ksour, built in rammed earth and mud brick round courtyards. |
| Maghreb | 1500 CE–present | Mesopotamian and Levantine mud brick | fallback (Bianca 2000) | Medinas and ksour of rammed earth and mud brick; modern towns from 1955. |
| Sahel | before farming | Pre-farming camps | family | Foragers and fishers of the green Sahara's lakes. |
| Sahel | early farming | Sub-Saharan thatch round houses | family | Cattle herders' camps of round huts. |
| Sahel | 4000–1000 BCE | Sub-Saharan thatch round houses | family | Herders and the first millet farmers' villages of round huts. |
| Sahel | 1000 BCE–500 CE | Sub-Saharan thatch round houses | family | Jenne-jeno's round houses of puddled mud (McIntosh 1995); the Kanem and Nubian borderlands. |
| Sahel | 500–1500 CE | Mesopotamian and Levantine mud brick | fallback (McIntosh 1995) | Ghana, Kanem and Mali: flat-roofed houses and mosques of mud brick (banco), as built round the Mediterranean's Islamic towns; round huts in the villages. |
| Sahel | 1500 CE–present | Mesopotamian and Levantine mud brick | fallback (Oliver 1997) | Songhai, Bornu and the Hausa towns of flat-roofed mud brick; round huts of mud and thatch in the villages. |
| South Asia | before farming | Pre-farming camps | family | Mesolithic foragers' shelters (Bhimbetka). |
| South Asia | early farming | Harappan baked and mud brick | fallback (Possehl 2002) | Mehrgarh's compartmented mud-brick houses, the Indus family's village material. |
| South Asia | 4000–1000 BCE | Harappan baked and mud brick | family | The Harappan towns and villages; Chalcolithic villages of the Deccan and the Ganga. |
| South Asia | 1000 BCE–500 CE | Harappan baked and mud brick | fallback (Allchin 1995) | The early historic towns of the Ganga plain, Mauryan and Gupta, rebuilt in baked brick and mud brick; their villages of mud, the roof by the rains: flat in the arid north-west, thatch or country tile elsewhere. |
| South Asia | 500–1500 CE | Harappan baked and mud brick | fallback (Oliver 1997) | Villages of mud brick and mud plaster under flat or thatched roofs across the north; timber and thatch in the wet south and east; drawn so, the roof by the rains: flat in the arid north-west, thatch or country tile elsewhere. |
| South Asia | 1500 CE–present | Harappan baked and mud brick | fallback (Oliver 1997) | Mughal and later villages of mud and brick round courtyards; from 1858 pucca houses of burnt brick under tile or lime and sheds under corrugated iron among them; modern towns from 1960. |
| China | before farming | Pre-farming camps | family | Foragers with the world's oldest pottery (Xianrendong). |
| China | early farming | Chinese rammed earth and timber | family | Peiligang, Cishan and Yangshao villages of round and square half-sunken houses of earth and timber (Liu & Chen 2012). |
| China | 4000–1000 BCE | Chinese rammed earth and timber | family | Longshan's rammed-earth walls; Erlitou's palaces. |
| China | 1000 BCE–500 CE | Chinese rammed earth and timber | family | Zhou, Qin and Han: rammed-earth walls, timber halls on platforms, walled wards. |
| China | 500–1500 CE | Chinese rammed earth and timber | family | Sui, Tang and Song: Chang'an's wards, courtyard houses of timber and tile. |
| China | 1500 CE–present | Chinese rammed earth and timber | family | Ming and Qing courtyard houses of brick, earth and timber; modern towns from 1960. |
| Mesopotamia | before farming | Pre-farming camps | family | Zarzian foragers of the Zagros foothills. |
| Mesopotamia | early farming | Mesopotamian and Levantine mud brick | family | Jarmo, Hassuna, Samarra and Halaf villages of mud brick and pisé. |
| Mesopotamia | 4000–1000 BCE | Mesopotamian and Levantine mud brick | family | Uruk and the Sumerian, Akkadian and Babylonian towns of mud brick. |
| Mesopotamia | 1000 BCE–500 CE | Mesopotamian and Levantine mud brick | family | Assyrian, Neo-Babylonian, Parthian and Sasanian towns of mud brick. |
| Mesopotamia | 500–1500 CE | Mesopotamian and Levantine mud brick | family | Islamic Iraq: Baghdad, Samarra, courtyard houses of mud and baked brick. |
| Mesopotamia | 1500 CE–present | Mesopotamian and Levantine mud brick | family | Ottoman villages and towns of mud brick; modern towns from 1955. |
| Anatolia | before farming | Pre-farming camps | family | Epipalaeolithic foragers (Öküzini). |
| Anatolia | early farming | Mesopotamian and Levantine mud brick | fallback (Hodder 2006) | Çatalhöyük and the Anatolian Neolithic built in mud brick, as the Levant did. |
| Anatolia | 4000–1000 BCE | Mesopotamian and Levantine mud brick | fallback (Oliver 1997) | Hittite and earlier towns of mud brick on stone footings (Hattusa, Troy). |
| Anatolia | 1000 BCE–500 CE | Mediterranean stone | family | Phrygians, Lydians, Ionian Greeks and Romans: stone towns in the west (Priene, Miletus). |
| Anatolia | 500–1500 CE | Mediterranean stone | family | Byzantine towns of stone and brick; Seljuk towns after Manzikert. |
| Anatolia | 1500 CE–present | Ottoman timber-framed upper storeys (ahşap) under tile | family | Ottoman timber-framed upper storeys (ahşap) over stone ground floors under tile roofs; modern towns from 1940. |
| Persia | before farming | Pre-farming camps | family | Zagros foragers (Shanidar, Ganj Dareh before farming). |
| Persia | early farming | Mesopotamian and Levantine mud brick | fallback (Oliver 1997) | Ganj Dareh, Ali Kosh and the Caucasus's Shulaveri villages of mud brick and pisé. |
| Persia | 4000–1000 BCE | Mesopotamian and Levantine mud brick | fallback (Oliver 1997) | Susa, Godin Tepe and the Elamite towns of mud brick. |
| Persia | 1000 BCE–500 CE | Mesopotamian and Levantine mud brick | fallback (Oliver 1997) | Median, Achaemenid, Parthian and Sasanian towns of mud brick. |
| Persia | 500–1500 CE | Mesopotamian and Levantine mud brick | fallback (Bianca 2000) | Islamic Iran's courtyard houses of mud brick round the mosque. |
| Persia | 1500 CE–present | Mesopotamian and Levantine mud brick | fallback (Oliver 1997) | Safavid and Qajar towns and villages of mud brick under domes and flat roofs; modern towns from 1940. |
| North America | before farming | Pre-farming camps | family | Paleoindian and Archaic foragers. |
| North America | early farming | Pre-farming camps | family | Archaic foragers; farming only in the far south-west. |
| North America | 4000–1000 BCE | North American longhouse, pueblo and earth lodge | family | Late Archaic: Watson Brake, Poverty Point and the first pit-house villages. |
| North America | 1000 BCE–500 CE | North American longhouse, pueblo and earth lodge | family | Woodland villages of pit houses and wigwams; Adena and Hopewell. |
| North America | 500–1500 CE | North American longhouse, pueblo and earth lodge | family | Mississippian towns, Iroquoian longhouses, Plains earth lodges and pueblos (Nabokov & Easton 1989). |
| North America | 1500 CE–present | Temperate European timber and thatch | fallback (Oliver 1997) | Colonial farms and towns of timber frame and log from 1607; Native longhouses and earth lodges until the removals; modern towns from 1850. |
| Mesoamerica | before farming | Pre-farming camps | family | Archaic foragers (Guilá Naquitz). |
| Mesoamerica | early farming | Mesoamerican and Andean adobe and stone | family | The first villages of wattle and daub on stone footings. |
| Mesoamerica | 4000–1000 BCE | Mesoamerican and Andean adobe and stone | family | Early Formative villages; the Olmecs (Evans 2013). |
| Mesoamerica | 1000 BCE–500 CE | Mesoamerican and Andean adobe and stone | family | Olmec, Maya and Zapotec centres of stone and adobe round plazas. |
| Mesoamerica | 500–1500 CE | Mesoamerican and Andean adobe and stone | family | Classic and Postclassic Maya, Toltec and Mixtec towns. |
| Mesoamerica | 1500 CE–present | Mesoamerican and Andean adobe and stone | family | Aztec, then Spanish colonial towns of adobe and stone round a square; modern towns from 1945. |
| Andes | before farming | Pre-farming camps | family | Foragers of the puna and the coast. |
| Andes | 4000–1000 BCE | Mesoamerican and Andean adobe and stone | family | Caral's platform mounds and sunken plazas; stone and adobe houses (Moseley 2001). |
| Andes | 1000 BCE–500 CE | Mesoamerican and Andean adobe and stone | family | Chavín, Paracas, Nazca and Moche: adobe and stone. |
| Andes | 500–1500 CE | Mesoamerican and Andean adobe and stone | family | Wari, Tiwanaku, Chimú and the Inca: stone and adobe. |
| Andes | 1500 CE–present | Mesoamerican and Andean adobe and stone | family | Inca, then Spanish colonial towns of adobe and stone round a square; modern towns from 1945. |
| Frangistan | before farming | Pre-farming camps | family | Upper Palaeolithic and Mesolithic foragers: hide tents, mammoth-bone huts, pit houses. |
| Frangistan | early farming | Temperate European timber and thatch | family | Linear Pottery longhouses of timber and wattle (Bickle & Whittle 2013). |
| Frangistan | 4000–1000 BCE | Temperate European timber and thatch | family | Neolithic and Bronze Age timber longhouses and roundhouses; Trypillia's towns. |
| Frangistan | 1000 BCE–500 CE | Temperate European timber and thatch | family | Iron Age roundhouses, Hallstatt and La Tène farmsteads; Roman towns in the south and west. |
| Frangistan | 500–1500 CE | Temperate European timber and thatch | family | Medieval villages and towns of timber frame and thatch. |
| Frangistan | 1500 CE–present | Temperate European timber and thatch | family | Early modern villages of timber, brick and thatch; modern towns from 1850. |
| Steppes | before farming | Pre-farming camps | family | Palaeolithic and Mesolithic foragers. |
| Steppes | early farming | Pre-farming camps | family | Foragers; farming only on the Chinese and Caspian margins. |
| Steppes | 4000–1000 BCE | Pre-farming camps | family | Botai and Sintashta: pit houses; Yamnaya herders' wagons (Anthony 2007). |
| Steppes | 1000 BCE–500 CE | Steppe yurts | family | Scythian, Saka and Xiongnu herders' felt tents and wagons (Anthony 2007). |
| Steppes | 500–1500 CE | Steppe yurts | family | Turkic and Mongol yurts. |
| Steppes | 1500 CE–present | Steppe yurts | family | Kazakh and Mongol yurts; Russian log villages in the north from the 1700s. |
| Southeast Asia | before farming | Pre-farming camps | family | Hoabinhian foragers. |
| Southeast Asia | 4000–1000 BCE | South and Southeast Asian timber on stilts | family | Neolithic houses on piles (Khok Phanom Di, Ban Chiang; Higham 2002). |
| Southeast Asia | 1000 BCE–500 CE | South and Southeast Asian timber on stilts | family | Dong Son and Funan: timber houses on stilts. |
| Southeast Asia | 500–1500 CE | South and Southeast Asian timber on stilts | family | Khmer, Srivijaya and Pagan: timber houses on stilts round brick and stone temples. |
| Southeast Asia | 1500 CE–present | South and Southeast Asian timber on stilts | family | Villages of timber and bamboo on stilts, on the ground in Vietnam's lowlands and Java (`southeast_asia::family_for`); shophouse towns from 1850; modern towns from 1960, present-day from 1970. |
| Japan | before farming | Pre-farming camps | family | Palaeolithic and early Jōmon foragers. |
| Japan | 4000–1000 BCE | Pre-farming camps | family | Jōmon pit-house villages (Sannai-Maruyama; Habu 2004). |
| Japan | 1000 BCE–500 CE | Pre-farming camps | family | Jōmon and Yayoi pit houses with raised granaries, in moated villages (Yoshinogari). |
| Japan | 500–1500 CE | Chinese rammed earth and timber | fallback (Steinhardt 1990) | Nara and Heian laid out on Chang'an's plan, in timber on stone bases. |
| Japan | 1500 CE–present | Japanese machiya and minka | family | Machiya wall to wall in the castle towns, under boards and then tile; minka farmhouses under thatch, more under tile each century (`japan::mix`); modern towns from 1955. |
| Australia | before farming | Pre-farming camps | family | Aboriginal foragers' shelters (Memmott 2007). |
| Australia | 4000–1000 BCE | Pre-farming camps | family | Aboriginal shelters of bark, brush and grass. |
| Australia | 1000 BCE–500 CE | Pre-farming camps | family | Aboriginal shelters; domed huts in the south-east. |
| Australia | 500–1500 CE | Pre-farming camps | family | Aboriginal shelters; Budj Bim's stone-based huts. |
| Australia | 1500 CE–present | Temperate European timber and thatch | fallback (Oliver 1997) | Aboriginal shelters until 1788, then colonial weatherboard, brick and stone; modern towns from 1880. |
| Oceania | before farming | Pre-farming camps | family | Foragers of New Guinea and the Bismarcks. |
| Oceania | early farming | Pacific islands | family | Kuk Swamp's highland gardeners in houses of poles and thatch. |
| Oceania | 4000–1000 BCE | Pacific islands | family | New Guinea's villages; Lapita's houses on stilts from about 1350 BCE (Kirch 2000). |
| Oceania | 1000 BCE–500 CE | Pacific islands | family | Lapita and its successors across Remote Oceania. |
| Oceania | 500–1500 CE | Pacific islands | family | Polynesian, Micronesian and Melanesian houses of timber and thatch; Māori whare in New Zealand. |
| Oceania | 1500 CE–present | Pacific islands | family | Island villages of timber and thatch; colonial towns from the 1800s. |
| Arabia | before farming | Pre-farming camps | family | Foragers of the green Arabian interior. |
| Arabia | early farming | Mesopotamian and Levantine mud brick | fallback (Magee 2014) | Neolithic herders' stone huts and the first oasis villages. |
| Arabia | 4000–1000 BCE | Mesopotamian and Levantine mud brick | fallback (Magee 2014) | Umm an-Nar towers and Dilmun's towns of stone and mud brick. |
| Arabia | 1000 BCE–500 CE | Mesopotamian and Levantine mud brick | fallback (Magee 2014) | Saba's and the Nabataeans' towns of stone and mud brick; Yemen's tower houses. |
| Arabia | 500–1500 CE | Mesopotamian and Levantine mud brick | fallback (Bianca 2000) | Medinas of mud brick and stone round the mosque from 632. |
| Arabia | 1500 CE–present | Mesopotamian and Levantine mud brick | fallback (Bianca 2000) | Oasis towns of mud brick; modern towns from 1965. |
| East Africa | before farming | Pre-farming camps | family | Foragers of the Rift and the Horn. |
| East Africa | 4000–1000 BCE | Pre-farming camps | family | Foragers, then Pastoral Neolithic herders' camps (Phillipson 2005). |
| East Africa | 1000 BCE–500 CE | Sub-Saharan thatch round houses | family | Bantu villages of round houses round the lakes; Aksum's stone and timber in the north. |
| East Africa | 500–1500 CE | Sub-Saharan thatch round houses | family | Round houses under conical thatch; Ethiopia's round tukuls and stone churches. |
| East Africa | 1500 CE–present | Sub-Saharan thatch round houses | family | Homesteads of round houses; modern towns from 1965. |
| Central Asia | before farming | Pre-farming camps | family | Palaeolithic and Mesolithic foragers. |
| Central Asia | early farming | Mesopotamian and Levantine mud brick | fallback (Harris 2010) | Jeitun's mud-brick houses at the foot of the Kopet Dag. |
| Central Asia | 4000–1000 BCE | Mesopotamian and Levantine mud brick | fallback (Harris 2010) | Namazga and the Oxus civilization (Gonur Tepe): mud-brick towns. |
| Central Asia | 1000 BCE–500 CE | Mesopotamian and Levantine mud brick | fallback (Oliver 1997) | Sogdian and Bactrian towns of mud brick and pakhsa. |
| Central Asia | 500–1500 CE | Mesopotamian and Levantine mud brick | fallback (Bianca 2000) | Samarkand and Bukhara: courtyard houses of mud brick round the mosque from 712. |
| Central Asia | 1500 CE–present | Mesopotamian and Levantine mud brick | fallback (Oliver 1997) | Towns and villages of mud brick; yurts in the hills; modern towns from 1935. |
| Arctic | before farming | Northern and Arctic forms | family | Palaeo-Inuit and earlier Arctic foragers' tents and snow houses (McGhee 1996). |
| Arctic | 4000–1000 BCE | Northern and Arctic forms | family | Pre-Dorset and Saqqaq: skin tents and snow houses. |
| Arctic | 1000 BCE–500 CE | Northern and Arctic forms | family | Dorset: semi-subterranean houses and tents. |
| Arctic | 500–1500 CE | Northern and Arctic forms | family | Thule sod and whalebone houses; the Norse farms in Greenland. |
| Arctic | 1500 CE–present | Northern and Arctic forms | family | Inuit sod houses, snow houses and tents; small modern settlements. |
| Amazonia and the Caribbean | before farming | Pre-farming camps | family | Foragers of the forest and the coasts (Pedra Pintada). |
| Amazonia and the Caribbean | 4000–1000 BCE | Pre-farming camps | family | Shell-mound foragers and early pottery makers (Taperinha); Archaic Caribbean. |
| Amazonia and the Caribbean | 1000 BCE–500 CE | Lowland South American communal houses | family | Forest villages of pole and thatch. The islands use the Caribbean house family. |
| Amazonia and the Caribbean | 500–1500 CE | Lowland South American communal houses | family | Marajoara and upper Xingu settlements of pole and palm thatch. |
| Amazonia and the Caribbean | 1500 CE–present | Mediterranean stone | fallback (Oliver 1997) | Portuguese and Spanish colonial towns of whitewashed stone and brick (Salvador, Havana); forest villages of thatch inland. |
| Aegean | before farming | Pre-farming camps | family | Foragers (Franchthi Cave). |
| Aegean | early farming | Mediterranean stone | family | Sesklo and Dimini: houses on stone footings (Broodbank 2013). |
| Aegean | 4000–1000 BCE | Mediterranean stone | family | Cycladic, Minoan and Mycenaean towns of stone. |
| Aegean | 1000 BCE–500 CE | Mediterranean stone | family | Greek villages and towns of stone and mud brick on stone footings. |
| Aegean | 500–1500 CE | Mediterranean stone | family | Byzantine and Venetian towns of stone. |
| Aegean | 1500 CE–present | Mediterranean stone | family | Whitewashed stone villages; modern towns from 1850. |
| Pacific Northwest | before farming | Pre-farming camps | family | Foragers of the coast and the plateau. |
| Pacific Northwest | 4000–1000 BCE | North American longhouse, pueblo and earth lodge | family | Cedar plank houses from about 3000 BCE (Ames & Maschner 1999). |
| Pacific Northwest | 1000 BCE–500 CE | North American longhouse, pueblo and earth lodge | family | Plank-house villages along the beaches; plateau pit houses. |
| Pacific Northwest | 500–1500 CE | North American longhouse, pueblo and earth lodge | family | Haida and Makah plank houses in rows along the beach. |
| Pacific Northwest | 1500 CE–present | North American longhouse, pueblo and earth lodge | family | Plank-house villages until the 1800s; colonial towns from 1785, modern from 1880. |
| American Southwest | before farming | Pre-farming camps | family | Paleoindian and Archaic foragers. |
| American Southwest | early farming | Pre-farming camps | family | Archaic foragers; maize comes about 2100 BCE. |
| American Southwest | 4000–1000 BCE | North American longhouse, pueblo and earth lodge | family | The first maize farmers' pit houses. |
| American Southwest | 1000 BCE–500 CE | North American longhouse, pueblo and earth lodge | family | Basketmaker pit houses; Hohokam villages. |
| American Southwest | 500–1500 CE | North American longhouse, pueblo and earth lodge | family | Ancestral Puebloan room blocks and Hohokam platform mounds (Nabokov & Easton 1989). |
| American Southwest | 1500 CE–present | North American longhouse, pueblo and earth lodge | family | Pueblos of adobe and stone and Spanish missions; colonial towns from 1785, modern from 1880. |
| Ohio Valley | before farming | Pre-farming camps | family | Paleoindian and Archaic foragers. |
| Ohio Valley | 4000–1000 BCE | North American longhouse, pueblo and earth lodge | family | Late Archaic base camps and the first gardens. |
| Ohio Valley | 1000 BCE–500 CE | North American longhouse, pueblo and earth lodge | family | Adena and Hopewell hamlets round earthworks. |
| Ohio Valley | 500–1500 CE | North American longhouse, pueblo and earth lodge | family | Fort Ancient and Mississippian villages of wattle and daub round a plaza. |
| Ohio Valley | 1500 CE–present | Temperate European timber and thatch | fallback (Oliver 1997) | Colonial farms and towns of timber frame and log; modern towns from 1850. |
| Mississippi Valley | before farming | Pre-farming camps | family | Paleoindian and Archaic foragers. |
| Mississippi Valley | 4000–1000 BCE | North American longhouse, pueblo and earth lodge | family | Watson Brake and Poverty Point's concentric ridges. |
| Mississippi Valley | 1000 BCE–500 CE | North American longhouse, pueblo and earth lodge | family | Woodland villages; Hopewell. |
| Mississippi Valley | 500–1500 CE | North American longhouse, pueblo and earth lodge | family | Mississippian towns of wattle and daub round mounds and plazas (Cahokia). |
| Mississippi Valley | 1500 CE–present | Temperate European timber and thatch | fallback (Oliver 1997) | Colonial farms and towns of timber frame and log; modern towns from 1850. |
| Madagascar | 500–1500 CE | Malagasy highland earth and timber | family | Rectangular houses of earth, timber and plant fibre under steep thatch; on short piles on the east coast. |
| Madagascar | 1500 CE–present | Malagasy highland earth and timber | family | Merina and Betsileo houses of earth and timber under thatch, two-storey brick with verandas from 1869; palm houses on piles on the east coast; cob, reed and planks in the west and south. |
| Taiwan | before farming | Pre-farming camps | family | Palaeolithic foragers (Changbin). |
| Taiwan | 4000–1000 BCE | South and Southeast Asian timber on stilts | fallback (Bellwood 1997) | Dabenkeng's Austronesian villages of timber houses, some on piles. |
| Taiwan | 1000 BCE–500 CE | South and Southeast Asian timber on stilts | fallback (Bellwood 1997) | Austronesian villages of timber and thatch; slate houses in the south. |
| Taiwan | 500–1500 CE | South and Southeast Asian timber on stilts | fallback (Bellwood 1997) | Austronesian villages of timber and thatch. |
| Taiwan | 1500 CE–present | Chinese rammed earth and timber | fallback (Oliver 1997) | Han settlers' courtyard houses of brick and timber from the 1600s. |
| Southern Chile | before farming | Pre-farming camps | family | Monte Verde's hide-covered huts. |
| Southern Chile | 4000–1000 BCE | Pre-farming camps | family | Foragers of the forest and the fjords. |
| Southern Chile | 1000 BCE–500 CE | Pre-farming camps | family | Foragers; the first pottery makers late in the band (Pitrén). |
| Southern Chile | 500–1500 CE | Temperate European timber and thatch | fallback (Dillehay 2007) | The Mapuche ruka: a timber-framed house under thatch to the ground, as temperate Europe built. |
| Southern Chile | 1500 CE–present | Temperate European timber and thatch | fallback (Dillehay 2007) | Mapuche ruka; Spanish forts and towns of timber. |
| Sumer | before farming | Pre-farming camps | family | Foragers of the marshes and the Gulf shore. |
| Sumer | early farming | Mesopotamian and Levantine mud brick | family | Ubaid villages of mud brick and reed (Eridu). |
| Sumer | 4000–1000 BCE | Mesopotamian and Levantine mud brick | family | Uruk, Ur and the Sumerian cities of mud brick. |
| Sumer | 1000 BCE–500 CE | Mesopotamian and Levantine mud brick | family | Neo-Babylonian, Achaemenid and Sasanian towns of mud brick. |
| Sumer | 500–1500 CE | Mesopotamian and Levantine mud brick | family | Islamic towns (Basra, Kufa) of mud and baked brick; reed houses in the marshes. |
| Sumer | 1500 CE–present | Mesopotamian and Levantine mud brick | family | Villages of mud brick and the marshes' reed mudhif; modern towns from 1955. |
| Upper Mesopotamia | before farming | Pre-farming camps | family | Foragers (Göbekli Tepe's builders before farming). |
| Upper Mesopotamia | early farming | Mesopotamian and Levantine mud brick | family | Pre-Pottery Neolithic villages; Halaf's round tholoi. |
| Upper Mesopotamia | 4000–1000 BCE | Mesopotamian and Levantine mud brick | family | Tell Brak, Tell Leilan and the Mitanni towns. |
| Upper Mesopotamia | 1000 BCE–500 CE | Mesopotamian and Levantine mud brick | family | Assyrian, Hellenistic and Roman frontier towns. |
| Upper Mesopotamia | 500–1500 CE | Mesopotamian and Levantine mud brick | family | Islamic towns and villages of mud brick. |
| Upper Mesopotamia | 1500 CE–present | Mesopotamian and Levantine mud brick | family | Beehive-domed mud-brick villages; modern towns from 1955. |
| Italy | before farming | Pre-farming camps | family | Palaeolithic and Mesolithic foragers. |
| Italy | early farming | Mediterranean stone | family | Impressed Ware villages; ditched villages of the Tavoliere. |
| Italy | 4000–1000 BCE | Mediterranean stone | family | Copper and Bronze Age villages; the nuraghi of Sardinia. |
| Italy | 1000 BCE–500 CE | Mediterranean stone | family | Etruscan, Greek and Roman towns of stone and brick. |
| Italy | 500–1500 CE | Mediterranean stone | family | Medieval hill towns of stone. |
| Italy | 1500 CE–present | Mediterranean stone | family | Stone towns and villages; modern towns from 1850. |
| Central Mexico | before farming | Pre-farming camps | family | Archaic foragers of the Basin of Mexico. |
| Central Mexico | early farming | Mesoamerican and Andean adobe and stone | family | The first villages of wattle and daub. |
| Central Mexico | 4000–1000 BCE | Mesoamerican and Andean adobe and stone | family | Early Formative villages (Tlatilco). |
| Central Mexico | 1000 BCE–500 CE | Mesoamerican and Andean adobe and stone | family | Cuicuilco and Teotihuacan's apartment compounds of stone and adobe. |
| Central Mexico | 500–1500 CE | Mesoamerican and Andean adobe and stone | family | Teotihuacan, Tula and the Aztec towns. |
| Central Mexico | 1500 CE–present | Mesoamerican and Andean adobe and stone | family | Tenochtitlan, then Spanish colonial towns round a square; modern towns from 1945. |
| Korea | before farming | Pre-farming camps | family | Palaeolithic foragers. |
| Korea | 4000–1000 BCE | Pre-farming camps | family | Chulmun pit-house villages (Nelson 1993). |
| Korea | 1000 BCE–500 CE | Chinese rammed earth and timber | fallback (Nelson 1993) | Mumun pit houses, then the Three Kingdoms' walled towns of timber and tile from the first century BCE. |
| Korea | 500–1500 CE | Chinese rammed earth and timber | fallback (Nelson 1993) | Silla's Gyeongju laid out in wards; timber halls on stone bases. |
| Korea | 1500 CE–present | Chinese rammed earth and timber | fallback (Oliver 1997) | Joseon hanok of timber, earth and tile; modern towns from 1960. |
| Indus Valley | before farming | Pre-farming camps | family | Mesolithic foragers. |
| Indus Valley | early farming | Harappan baked and mud brick | fallback (Possehl 2002) | Mehrgarh's compartmented mud-brick houses, the Indus family's village material. |
| Indus Valley | 4000–1000 BCE | Harappan baked and mud brick | family | Kot Diji, then the Harappan towns and villages (Kenoyer 1998). |
| Indus Valley | 1000 BCE–500 CE | Harappan baked and mud brick | fallback (Allchin 1995) | Early historic towns of the valley in baked and mud brick (Taxila's Sirkap); villages of mud under flat roofs, a few under thatch and a few of brick and lime. |
| Indus Valley | 500–1500 CE | Harappan baked and mud brick | fallback (Oliver 1997) | Villages of mud brick and mud plaster under flat roofs, a few under thatch and a few pucca houses of brick and lime among them. |
| Indus Valley | 1500 CE–present | Harappan baked and mud brick | fallback (Oliver 1997) | Villages of mud brick round courtyards; from 1858 pucca houses of burnt brick under tile or lime and sheds under corrugated iron among them; modern towns from 1960. |
| Western Sahel | before farming | Pre-farming camps | family | Foragers and fishers of the green Sahara's lakes. |
| Western Sahel | early farming | Sub-Saharan thatch round houses | family | Cattle herders' camps of round huts. |
| Western Sahel | 4000–1000 BCE | Sub-Saharan thatch round houses | family | Dhar Tichitt's stone-walled compounds of round houses. |
| Western Sahel | 1000 BCE–500 CE | Sub-Saharan thatch round houses | family | Jenne-jeno's round houses of puddled mud (McIntosh 1995). |
| Western Sahel | 500–1500 CE | Mesopotamian and Levantine mud brick | fallback (McIntosh 1995) | Ghana and Mali: flat-roofed houses and mosques of mud brick (banco); round huts in the villages. |
| Western Sahel | 1500 CE–present | Mesopotamian and Levantine mud brick | fallback (Oliver 1997) | Djenné and Timbuktu's flat-roofed mud brick; round huts of mud and thatch in the villages. |
| Swahili Coast | before farming | Pre-farming camps | family | Foragers of the coast. |
| Swahili Coast | 4000–1000 BCE | Pre-farming camps | family | Foragers and the first herders. |
| Swahili Coast | 1000 BCE–500 CE | Sub-Saharan thatch round houses | family | Early Iron Age villages (Kwale ware) of round houses. |
| Swahili Coast | 500–1500 CE | Mediterranean stone | fallback (Horton 2000) | The Swahili stone towns: coral-rag houses under flat roofs, whitewashed, beside timber and thatch. |
| Swahili Coast | 1500 CE–present | Mediterranean stone | fallback (Horton 2000) | Stone towns (Lamu, Zanzibar) and villages of thatch; modern towns from 1965. |
| Great Lakes | before farming | Pre-farming camps | family | Foragers round Lake Victoria. |
| Great Lakes | 4000–1000 BCE | Pre-farming camps | family | Foragers and the first herders. |
| Great Lakes | 1000 BCE–500 CE | Sub-Saharan thatch round houses | family | Urewe ironworkers' villages of round houses; the Haya furnaces of Kagera (Katuruka). |
| Great Lakes | 500–1500 CE | Sub-Saharan thatch round houses | family | Banana gardens and homesteads of round houses; the Bigo and Ntusi earthworks. |
| Great Lakes | 1500 CE–present | Sub-Saharan thatch round houses | family | Buganda, Bunyoro and Rwanda: beehive and round houses under thatch; modern towns from 1965. |
| Ethiopian Highlands | before farming | Pre-farming camps | family | Foragers of the highlands. |
| Ethiopian Highlands | 4000–1000 BCE | Pre-farming camps | family | Foragers and the first herders. |
| Ethiopian Highlands | 1000 BCE–500 CE | Mediterranean stone | fallback (Phillipson 2012) | D'mt and Aksum: houses and palaces of dressed stone laced with timber (Yeha, Dungur). |
| Ethiopian Highlands | 500–1500 CE | Mediterranean stone | fallback (Phillipson 2012) | Late Aksum and Zagwe: stone and timber churches and houses (Lalibela). |
| Ethiopian Highlands | 1500 CE–present | Sub-Saharan thatch round houses | family | Villages of round tukuls of stone or wattle under conical thatch; Gondar's castles; modern towns from 1965. |
| Northern Eurasia | before farming | Pre-farming camps | family | Palaeolithic foragers (Mal'ta, Yana). |
| Northern Eurasia | 4000–1000 BCE | Pre-farming camps | family | Neolithic foragers' pit houses of the taiga and the Amur. |
| Northern Eurasia | 1000 BCE–500 CE | Northern and Arctic forms | family | Taiga hunters, fishers and the first reindeer herders: conical tents and log huts. |
| Northern Eurasia | 500–1500 CE | Northern and Arctic forms | family | Evenki and Khanty conical tents; Yakut log balagans. |
| Northern Eurasia | 1500 CE–present | Temperate European timber and thatch | fallback (Oliver 1997) | Russian log izbas and ostrog towns from Yermak's conquest (1582); tents of the reindeer herders in the north; modern towns from 1935. |
| Southern Cone | before farming | Pre-farming camps | family | Patagonian foragers (Fell's Cave). |
| Southern Cone | 4000–1000 BCE | Pre-farming camps | family | Guanaco hunters of the Pampas and Patagonia. |
| Southern Cone | 1000 BCE–500 CE | Pre-farming camps | family | Foragers; the first Guaraní farmers late in the band. |
| Southern Cone | 500–1500 CE | North American longhouse, pueblo and earth lodge | fallback (Oliver 1997) | The Guaraní's communal longhouses of poles and thatch, the longhouse form. |
| Southern Cone | 1500 CE–present | Mediterranean stone | fallback (Oliver 1997) | Spanish colonial towns of whitewashed adobe and brick round a square (Asunción, Buenos Aires) from 1537; modern towns from 1935. |
| Central Africa | before farming | Pre-farming camps | family | Forest and savanna foragers. |
| Central Africa | 4000–1000 BCE | Pre-farming camps | family | Forest foragers' domed leaf huts. |
| Central Africa | 1000 BCE–500 CE | Sub-Saharan thatch round houses | family | Bantu villages (Vansina 1990): rectangular gabled houses in the forest, round ones on the savanna. |
| Central Africa | 500–1500 CE | Sub-Saharan thatch round houses | family | Villages of the forest and the savanna; the Upemba depression's towns. |
| Central Africa | 1500 CE–present | Sub-Saharan thatch round houses | family | Kongo, Luba and Lunda villages of thatch; modern towns from 1965. |
| Lower Central America | before farming | Pre-farming camps | family | Paleoindian and Archaic foragers. |
| Lower Central America | 4000–1000 BCE | Sub-Saharan thatch round houses | fallback (Cooke 2005) | Villages of round pole-and-thatch houses. |
| Lower Central America | 1000 BCE–500 CE | Sub-Saharan thatch round houses | fallback (Cooke 2005) | Chibchan villages of round houses on low mounds. |
| Lower Central America | 500–1500 CE | Chibchan stone, cane and thatch | family | Gran Coclé, Diquís and Tairona: round houses of cane and daub under conical thatch, on stone-faced platforms and terraces (Cooke 2005). |
| Lower Central America | 1500 CE–present | Mediterranean stone | fallback (Oliver 1997) | Spanish colonial towns of stone and adobe (Panamá Viejo, Cartagena) from 1519; modern towns from 1945. |
| Central Panama | before farming | Pre-farming camps | family | Paleoindian and Archaic foragers (Cueva de los Vampiros, Aguadulce). |
| Central Panama | 4000–1000 BCE | Sub-Saharan thatch round houses | fallback (Cooke 2005) | Villages of round pole-and-thatch houses (Monagrillo). |
| Central Panama | 1000 BCE–500 CE | Sub-Saharan thatch round houses | fallback (Cooke 2005) | Villages of round houses round the Gulf of Parita. |
| Central Panama | 500–1500 CE | Chibchan stone, cane and thatch | family | Gran Coclé: villages of round houses round a plaza (El Caño, Cerro Juan Díaz; Cooke 2005). |
| Central Panama | 1500 CE–present | Mediterranean stone | fallback (Oliver 1997) | Spanish colonial towns of stone and adobe (Natá) from 1519; modern towns from 1945. |
| Southern Costa Rica | before farming | Pre-farming camps | family | Paleoindian and Archaic foragers. |
| Southern Costa Rica | 4000–1000 BCE | Sub-Saharan thatch round houses | fallback (Cooke 2005) | Villages of round pole-and-thatch houses. |
| Southern Costa Rica | 1000 BCE–500 CE | Sub-Saharan thatch round houses | fallback (Cooke 2005) | Aguas Buenas villages of round houses. |
| Southern Costa Rica | 500–1500 CE | Chibchan stone, cane and thatch | family | Diquís: round houses on cobble-faced mounds round plazas with stone spheres (Finca 6, Batambal; Cooke 2005). |
| Southern Costa Rica | 1500 CE–present | Mediterranean stone | fallback (Oliver 1997) | Spanish colonial towns of stone and adobe from 1519; modern towns from 1945. |
| Sierra Nevada de Santa Marta | before farming | Pre-farming camps | family | Archaic foragers of the Caribbean coast. |
| Sierra Nevada de Santa Marta | 4000–1000 BCE | Sub-Saharan thatch round houses | fallback (Cooke 2005) | Shell-midden villages of round pole-and-thatch houses (Puerto Hormiga, Monsú). |
| Sierra Nevada de Santa Marta | 1000 BCE–500 CE | Sub-Saharan thatch round houses | fallback (Cooke 2005) | Nahuange villages of round houses on the coast and the lower slopes. |
| Sierra Nevada de Santa Marta | 500–1500 CE | Chibchan stone, cane and thatch | family | Tairona: round houses on stone-walled terraces joined by stone paths and stairs (Ciudad Perdida, Pueblito; Cooke 2005). |
| Sierra Nevada de Santa Marta | 1500 CE–present | Chibchan stone, cane and thatch | family | Tairona towns until the conquest of 1600, then colonial grids; the Kogi and Arhuaco villages of round thatched houses in the Sierra; modern towns from 1945. |
| New Zealand | 500–1500 CE | Pacific islands | family | Māori whare and pā from the islands' settlement (about 1280 CE). |
| New Zealand | 1500 CE–present | Temperate European timber and thatch | fallback (Oliver 1997) | Māori kāinga and pā until the settlements and the wars (1840–1883), then colonial weatherboard towns; modern towns from 1880. |
| Lesser Antilles | before farming | Pre-farming camps | family | Foragers on the islands. |
| Lesser Antilles | 4000–1000 BCE | Pre-farming camps | family | Archaic fishing camps. |
| Lesser Antilles | 1000 BCE–500 CE | Caribbean palm and thatch houses | family | Saladoid horticultural villages. |
| Lesser Antilles | 500–1500 CE | Caribbean palm and thatch houses | family | Island villages of palm and thatch. |
| Lesser Antilles | 1500 CE–present | Mediterranean stone | fallback (Oliver 1997) | Colonial towns after settlement; Kalinago villages retain palm and thatch until local contact. |

284 combinations: 213 with their own family, 71 with a fallback, 0 gaps.

### References

- Allchin, F. R. (1995). The Archaeology of Early Historic South Asia. Cambridge University Press.
- Ames, K. M. & Maschner, H. D. G. (1999). Peoples of the Northwest Coast: Their Archaeology and Prehistory. Thames & Hudson.
- Anthony, D. W. (2007). The Horse, the Wheel, and Language. Princeton University Press.
- Bellwood, P. (1997). Prehistory of the Indo-Malaysian Archipelago (rev. ed.). University of Hawai'i Press.
- Bianca, S. (2000). Urban Form in the Arab World: Past and Present. Thames & Hudson.
- Bickle, P. & Whittle, A. (eds.) (2013). The First Farmers of Central Europe. Oxbow Books.
- Broodbank, C. (2013). The Making of the Middle Sea. Thames & Hudson.
- Cooke, R. (2005). Prehistory of Native Americans on the Central American land bridge. Journal of Archaeological Research 13, 129–187.
- Dillehay, T. D. (2007). Monuments, Empires, and Resistance: The Araucanian Polity and Ritual Narratives. Cambridge University Press.
- Edwards, D. N. (2004). The Nubian Past: An Archaeology of the Sudan. Routledge.
- Evans, S. T. (2013). Ancient Mexico and Central America: Archaeology and Culture History (3rd ed.). Thames & Hudson.
- Habu, J. (2004). Ancient Jomon of Japan. Cambridge University Press.
- Harris, D. R. (2010). Origins of Agriculture in Western Central Asia. University of Pennsylvania Museum.
- Higham, C. (2002). Early Cultures of Mainland Southeast Asia. River Books.
- Hodder, I. (2006). The Leopard's Tale: Revealing the Mysteries of Çatalhöyük. Thames & Hudson.
- Horton, M. & Middleton, J. (2000). The Swahili: The Social Landscape of a Mercantile Society. Blackwell.
- Huffman, T. N. (2001). The Central Cattle Pattern and interpreting the past. Southern African Humanities 13, 19–35.
- Kemp, B. J. (2006). Ancient Egypt: Anatomy of a Civilization (2nd ed.). Routledge.
- Kenoyer, J. M. (1998). Ancient Cities of the Indus Valley Civilization. Oxford University Press.
- Kirch, P. V. (2000). On the Road of the Winds: An Archaeological History of the Pacific Islands. University of California Press.
- Liu, L. & Chen, X. (2012). The Archaeology of China. Cambridge University Press.
- Magee, P. (2014). The Archaeology of Prehistoric Arabia. Cambridge University Press.
- McGhee, R. (1996). Ancient People of the Arctic. UBC Press.
- McIntosh, S. K. (ed.) (1995). Excavations at Jenné-Jeno, Hambarketolo, and Kaniana (Inland Niger Delta, Mali). University of California Press.
- Memmott, P. (2007). Gunyah, Goondie and Wurley: The Aboriginal Architecture of Australia. University of Queensland Press.
- Moseley, M. E. (2001). The Incas and Their Ancestors (rev. ed.). Thames & Hudson.
- Nabokov, P. & Easton, R. (1989). Native American Architecture. Oxford University Press.
- Nelson, S. M. (1993). The Archaeology of Korea. Cambridge University Press.
- Oliver, P. (ed.) (1997). Encyclopedia of Vernacular Architecture of the World. Cambridge University Press.
- Phillipson, D. W. (2005). African Archaeology (3rd ed.). Cambridge University Press.
- Phillipson, D. W. (2012). Foundations of an African Civilisation: Aksum and the Northern Horn, 1000 BC–AD 1300. James Currey.
- Possehl, G. L. (2002). The Indus Civilization: A Contemporary Perspective. AltaMira Press.
- Rouse, I. (1992). The Tainos: Rise and Decline of the People Who Greeted Columbus. Yale University Press.
- Steinhardt, N. S. (1990). Chinese Imperial City Planning. University of Hawai'i Press.
- Vansina, J. (1990). Paths in the Rainforests. University of Wisconsin Press.
