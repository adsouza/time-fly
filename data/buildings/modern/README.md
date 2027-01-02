# Present-day metro buildings

The [surveyed cities](../../../docs/testing/metros/approaches.json) and [London](../../../docs/testing/metros/atlas/historical/london-approach.json) give 109 surveyed-city windows across 104 metros. Each window is the union of three squares, extending 2.5 km in each direction from the flight's eye, target and core. Each of the [116 additional districts](districts.json) covers a 10 km × 10 km square with a 5,000 m half-width. Coordinates are latitude then longitude. Suburbs beyond these windows continue to use the existing settlement layers.

The [audit](audit.json) records the source version, exclusions, pack numbers, parent building count and height sources for each window. A building whose centroid belongs to two windows counts once, under the earlier window. The 109 surveyed-city windows take precedence. Within the districts, Shibuya owns the overlap with Shinjuku. The game uses the spatial index to find nearby roofs across all windows. Of 51,791,880 buildings in 1,182 windows, 8,273,804 belong to the additional districts, 29,496,256 to model surveys, 4,130,840 to travel surveys and 11,047 to natural site surveys. The rest belong to the surveyed cities, the neighbourhood, city gap and historic city surveys, and the single places below.

## Model coverage

The [625 model surveys](models.json) cover the 927 landmark and stadium anchors that lacked one or both modern layers within 1 km. The [57 edge surveys](model-edges.json) extend coverage around 109 more anchors near a survey boundary. The [three later model surveys](model-additions.json) cover the medieval stops' Djinguereber (Timbuktu), Kilwa's Great Mosque and Mayapán; they come last in every bake, after the historic cities, so the packs before them keep their numbers. The [ten rock art surveys](rock-art.json) follow those three in a file of their own, because adding to an earlier file would regroup its street packs. The survey round the Dabous giraffes is marked `bare`: its 13 mapped huts are all under 36 m², so it has no building pack. The [six rock art surveys after them](rock-art-2.json), the [nine after those](rock-art-3.json), [Cosquer's](rock-art-4.json), the [University of Waterloo's](waterloo.json), [Pisa's](pisa.json), the [survey round the mine at Zipaquirá](mines.json), the [one round the ossuary at Sedlec](sedlec.json), the [four round more mines](mines-2.json) (Khewra, Turda, Hallstatt and Coober Pedy), the [three round the yogini temples](yogini.json) at Hirapur, Ranipur-Jharial and Bhedaghat, and the World Heritage groups' surveys (`heritage-NN.json`, read in order; [the first](heritage-01.json) has ten round Greek and Cypriot sanctuaries, [the second](heritage-02.json) twelve round ancient sites in Turkey, [the third](heritage-03.json) twelve round ancient sites in Iran, [the fourth](heritage-04.json) twelve round sites in Syria, Iraq and Lebanon, [the fifth](heritage-05.json) eleven round sites in the Holy Land, [the sixth](heritage-06.json) eleven round sites in Jordan, Sinai, Battir, Haifa and Tel Aviv, [the seventh](heritage-07.json) ten round sites in North Africa and Sudan; [heritage-07b.json](heritage-07b.json), named for its place in that order only, has the one round the Blue Lagoon and Grindavík in Iceland, [the eighth](heritage-08.json) eight round Roman, Etruscan and older sites in Italy, [the ninth](heritage-09.json) twelve round Roman, Thracian and older sites from Spain to the Crimea, [the tenth](heritage-10.json) nine round Maya and colonial sites from Mexico to Costa Rica, [the eleventh](heritage-11.json) ten round sites in Mexico, [the twelfth](heritage-12.json) ten round sites in the Andes, [the thirteenth](heritage-13.json) ten round sites on the Indus and in Gujarat, [the fourteenth](heritage-14.json) ten round Buddhist and later sites in India, Nepal and Bangladesh, [the fifteenth](heritage-15.json) nine round Hindu temples of India and Goa's churches, [the sixteenth](heritage-16.json) eight round Rajput and Mughal places, hill railways and wild parks of India, [the seventeenth](heritage-17.json) eight places in Sri Lanka and Burma, [the eighteenth](heritage-18.json) nine places in Cambodia, Laos, Vietnam and Thailand, [the nineteenth](heritage-19.json) nine places in Thailand and Vietnam, [the twentieth](heritage-20.json) nine places in Indonesia, Malaysia and the Philippines, [the twenty-first](heritage-21.json) ten places in the forests of South and Southeast Asia, [the twenty-second](heritage-22.json) twelve cave temples and holy mountains of China, [the twenty-third](heritage-23.json) eight palaces and tombs of China, [the twenty-fourth](heritage-24.json) nine old towns and villages of southern China, [the twenty-fifth](heritage-25.json) eight palaces, forts, temples and tombs in Korea, [the twenty-sixth](heritage-26.json) seven sites in northern Korea and Mongolia, [the twenty-seventh](heritage-27.json) nine sites in Japan, [the twenty-eighth](heritage-28.json) seven sites in modern and rural Japan, [the twenty-ninth](heritage-29.json) twelve sites of Islamic Iran, [the thirtieth](heritage-30.json) thirteen sites of the Silk Road's oases, [the thirty-first](heritage-31.json) eleven sites of old Arabia, [the thirty-second](heritage-32.json) twelve sites of the Gulf and Oman, [the thirty-third](heritage-33.json) twelve sites of the Maghreb's towns, [the thirty-fourth](heritage-34.json) twelve sites of Ottoman towns and the Balkans, [the thirty-fifth](heritage-35.json) twelve sites of the Caucasus, [the thirty-sixth](heritage-36.json) eleven sites of West Africa's earth builders, [the thirty-seventh](heritage-37.json) eleven sites of West Africa's coast and rivers, [the thirty-eighth](heritage-38.json) ten sites of Ethiopia and the Horn, [the thirty-ninth](heritage-39.json) seven sites of East Africa and the Indian Ocean, [the fortieth](heritage-40.json) ten sites of Southern Africa, [the forty-first](heritage-41.json) ten cathedrals and abbeys of France, [the forty-second](heritage-42.json) nine towns and palaces of France, [the forty-third](heritage-43.json) eight forts and memorials of France, [six mines of 2026](heritage-43b-mines.json) at Naica, Falun, Kimberley, Potosí, Zollverein and Llechwedd, [Betsy Head Pool](heritage-44-pools.json) in Brooklyn, [six military bases](heritage-45-bases.json), [four Irish castles](heritage-46-ireland.json), [West Edmonton Mall](heritage-47-edmonton.json), [LaSalle and Kahnawake](heritage-48-montreal.json), [eight round Belgian sites](heritage-49-belgium.json), [five in the Netherlands](heritage-50-netherlands.json), [eleven in the Rhineland](heritage-51-rhineland.json), [nine in northern Germany](heritage-52-north-germany.json), [twelve in eastern Germany](heritage-53-elbe.json), [nine in Mexico](heritage-67-mexico.json), [ten in the Spanish Caribbean](heritage-68-antilles.json), [eight on British and Dutch coasts](heritage-69-islands.json), [eight in the Andes and Chile](heritage-70-andes.json), [ten in Brazil](heritage-71-brazil.json), [eight of the Jesuit missions and the River Plate](heritage-72-plata.json), [eleven in Canada and the United States](heritage-73-north.json), [ten in the Pacific and Australia](heritage-74-pacific.json), [nine by waterfalls, canyons and ice](heritage-75-falls.json), [twelve by rocks, cliffs and caves](heritage-76-caves.json), [nine in China's mountains](heritage-77-china.json), [eight on mountains and by glaciers](heritage-78-mountains.json), [eleven in deserts and sand](heritage-79-deserts.json), [ten at fossil beds and very old rocks](heritage-80-fossils.json), [ten in African grassland and lakes](heritage-81-savannas.json), [twelve in the forests of the Congo and Guinea](heritage-82-congo.json), [eight in southern and eastern African wilds](heritage-83-bushveld.json), [twelve on reefs and islands from Midway to Brazil](heritage-84-corals.json), [twelve on reefs and islands from the Red Sea to the Pacific](heritage-85-atolls.json), [eight on coasts and wetlands from Mauritania to Korea](heritage-86-tides.json), [ten on cold and lonely shores from Heard Island to Wrangel](heritage-87-chill.json), [ten in the Amazon and Atlantic forests from Velho Airão to Los Alerces](heritage-88-selva.json), [ten in the Central American and Caribbean forests from Chirripó to Michoacán](heritage-89-liana.json), [ten in the forests of East Asia and Oceania from Yakushima to Ubirr](heritage-91-mossy.json), [twelve of the steppes, mountains and forests of inner Asia from the Shaman Rock to Sakhalvasho](heritage-92-windy.json), [nine of the cold north and of North American forests and swamps from Putorana to Chesser Island](heritage-93-northern.json), [eight in southern Germany](heritage-94-south-germany.json), [eleven in Austria and Switzerland](heritage-95-alps.json), [ten in Bohemia and Moravia](heritage-96-moravia.json), [nine in Poland](heritage-97-poland.json), [eleven in and round the Carpathians](heritage-98-carpathians.json), [twelve in Hungary, Romania and Slovenia](heritage-99-pannonia.json), [ten in Bulgaria, Greece and Cyprus](heritage-9a-byzantium.json), [nine round the Adriatic and on Malta](heritage-9b-adriatic.json), [nine in Russia](heritage-9c-russia.json), [nine from the White Sea to the Black Sea](heritage-9d-north.json), [ten round the Baltic and in Greenland](heritage-9e-baltic.json), [nine in Sweden](heritage-9f-sweden.json), [twelve in Norway, Finland and Iceland](heritage-9g-nordic.json), [nine of British and Irish cathedrals, houses, rocks and islands from Canterbury to St Kilda](heritage-9h-albion.json), [nine of Welsh, English and Scottish works and mills from Conwy to Hill Top](heritage-9i-mills.json), [ten of northern Italian towns, villas and factories from Modena to Ivrea](heritage-9j-portico.json), [eleven of central Italian hill towns, villas and hills of wine from San Gimignano to Refrontolo](heritage-9k-chianti.json), [eight of southern Italian palaces, temples and caves from Caserta to Alberobello](heritage-9l-mezzo.json), [twelve of Castile, the Way of St James and the north of Spain from El Escorial to Taüll](heritage-9m-castile.json), [twelve of southern and eastern Spanish towers, palaces and tombs from Seville to Almadén](heritage-9n-olive.json), [eight of Spanish and Gibraltarian caves, painted rocks and island towns from Altamira to Mallorca](heritage-9o-cueva.json), [eleven of Portuguese monasteries, castles and vineyards from Batalha to Pico](heritage-9p-azulejo.json), [ten of cliffs, rocks and bogs from the Giant's Causeway to Forsinard](heritage-9q-klint.json), [eleven of peaks, falls and caves from the Jungfraujoch to Lapland](heritage-9r-scree.json), [eleven of old woods, dunes and wetlands of Europe from Rothwald to Mount Fisht](heritage-9s-fern.json), [eleven in Kenya on the Tentative List](heritage-9t-rift.json), [twelve in Kenya and Egypt on the Tentative List](heritage-9u-stelae.json), [twelve in Egypt on the Tentative List](heritage-9v-gulfs.json), [eleven more in Egypt on the Tentative List](heritage-9w-pylons.json), [twelve in Egypt, Ethiopia and Nigeria on the Tentative List](heritage-9x-lofty.json), [twelve in Nigeria, South Africa and Tanzania on the Tentative List](heritage-9y-callers.json), [ten in Tanzania and Morocco on the Tentative List](heritage-9z-stopovers.json), [ten in Morocco and Algeria on the Tentative List](heritage-9za-oases.json), [twelve in Algeria and Tunisia on the Tentative List](heritage-9zb-mirages.json), [eleven in Tunisia and two in Madagascar on the Tentative List](heritage-9zc-mesas.json), [eleven in Madagascar and Uganda on the Tentative List](heritage-9zd-echoes.json), [eleven in Uganda, Zimbabwe and Senegal on the Tentative List](heritage-9ze-ramparts.json), [twelve in Senegal, Ghana and Mali on the Tentative List](heritage-9zf-mudworks.json), [eleven in Mali and Mauritania on the Tentative List](heritage-9zg-griots.json), [twelve in Mauritania and Niger on the Tentative List](heritage-9zh-saltroad.json), [twelve in Niger and Burkina Faso on the Tentative List](heritage-9zi-mares.json), [twelve in Burkina Faso, Benin and Cameroon on the Tentative List](heritage-9zj-parley.json), [twelve in Cameroon on the Tentative List](heritage-9zk-tazunu.json), [twelve in Cameroon, Chad and Sudan on the Tentative List](heritage-9zl-deffufa.json), [eleven in Sudan and Angola on the Tentative List](heritage-9zm-deriba.json), [twelve in Angola, DR Congo and Gabon on the Tentative List](heritage-9zn-bangombe.json), [twelve in Gabon, Namibia and Botswana on the Tentative List](heritage-9zo-linyanti.json), [twelve in Zambia on the Tentative List](heritage-9zp-barotse.json), [twelve in Zambia, Botswana, Mozambique and Malawi on the Tentative List](heritage-9zq-lekhubu.json), [seven in the Comoros on the Tentative List](heritage-9zr-ylang.json), [thirteen in Cabo Verde, Congo, Eswatini and Eritrea on the Tentative List](heritage-9zs-lume.json), [thirteen in Guinea, Togo and Djibouti on the Tentative List](heritage-9zu-assal.json), [eleven in Djibouti, Sierra Leone, Lesotho, Mauritius and Burundi on the Tentative List](heritage-9zv-abbe.json), [twelve in Burundi, Somalia and South Sudan on the Tentative List](heritage-9zw-gishora.json), [thirteen in the Central African Republic, Liberia and South Sudan on the Tentative List](heritage-9zx-bouar.json), [eleven in Libya, Seychelles and Guinea on the Tentative List](heritage-9zxa-granary.json), [fourteen in Saudi Arabia on the Tentative List](heritage-9zy-hejaz.json), [ten in Iraq on the Tentative List](heritage-9zz-rafidain.json), [thirteen in Jordan on the Tentative List](heritage-9zza-decapolis.json), [ten in Lebanon and Syria on the Tentative List](heritage-9zzb-phoenicia.json), [nine in Syria and Israel on the Tentative List](heritage-9zzc-outpost.json), [ten in Israel and Jerusalem on the Tentative List](heritage-9zzd-sycamore.json), [eleven in Yemen and by Jerusalem on the Tentative List](heritage-9zze-qamariya.json), [twelve in Yemen on the Tentative List](heritage-9zzf-wahidi.json), [twelve more in Yemen on the Tentative List](heritage-9zzg-arwa.json), [twelve in Yemen, Oman and Iran on the Tentative List](heritage-9zzh-magan.json), [ten in Iran on the Tentative List](heritage-9zzi-simurgh.json), [eleven more in Iran on the Tentative List](heritage-9zzj-zagros.json), [eleven more in Iran on the Tentative List](heritage-9zzk-alborz.json), [nine more in Iran on the Tentative List](heritage-9zzl-kavir.json), [twelve more in Iran and Turkey on the Tentative List](heritage-9zzm-taurus.json), [eleven more in Turkey on the Tentative List](heritage-9zzn-anadolu.json), [ten more in Turkey on the Tentative List](heritage-9zzo-beylik.json), [twelve more in Turkey on the Tentative List](heritage-9zzp-esnaf.json), [nine more in Turkey on the Tentative List](heritage-9zzq-kilim.json), [eleven more in Turkey on the Tentative List](heritage-9zzr-zeytin.json), [nine more in Turkey on the Tentative List](heritage-9zzs-tandir.json), [ten in the United Arab Emirates on the Tentative List](heritage-9zzt-barjeel.json), [five in Sharjah and one in Hatta, six in Bahrain and three in Palestine on the Tentative List](heritage-9zzu-dilmun.json)) come last for the same reason. Each square spans 10 km × 10 km. Three in the Comoros (Karthala, Dzialandzé and the Livingstone bats) span 11.2 km. Its `models` field lists the catalog IDs used to choose the centre. Nearby sites share squares, and older surveys own overlapping footprints. Every catalog anchor on land has a full 1 km buffer inside at least one survey, including sites of former structures, except some oilfields. The two Carthage anchors fall in the travel surveys.

The geometry check counts building volume centres and mapped streets within 1 km. It excludes tunnels, conjectural lines, paths and tracks from the street count. All 592 city models and 553 stadiums have both layers. Of 544 other landmarks, 533 have both. The eleven exceptions reflect the source geometry and the same size threshold used elsewhere.

| Sites | Evidence within 1 km |
| --- | --- |
| Stonehenge and Pueblo Bonito | One and four mapped footprints respectively, all smaller than 36 m². Both have streets. |
| Oesterdam | Streets but no Overture building footprint. |
| Petra’s Treasury, Kizhi Pogost, Paro Taktsang, Nongriat’s living root bridge and Lützerath | Buildings and paths or tracks. |
| Pink and White Terraces | Paths along Lake Rotomahana. The nearest mapped buildings are more than 1.8 km from the former springs. |
| Garzweiler II | Buildings and no mapped transport line at the mine anchor. |

Run [the building tests](../../../tools/bakers/test_metro_buildings.py) and [the street tests](../../../tools/bakers/test_modern_roads.py) against the pinned packs to repeat the checks. The tests read the landmark and stadium catalogs directly and verify coverage through the same spatial indexes used by the game.

## Travel surveys

[Travel windows](travel.json) add 128 destination squares plus separate surveys for Tunis and Carthage. Each lists visitor locations as name, latitude and longitude. The tests require a 1 km margin around each point. Most windows span 10 km × 10 km. Cozumel spans 14 km × 14 km to include both San Miguel and [Isla Pasión](https://snieg.inegi.org.mx/Documentos/IIN/Acuerdo_14_III_2022/catal_insular_terri_mexicano.pdf#page=186). The [Macao Beach](https://mapcarta.com/es/19340350) point lies west of its survey centre. Islands and beaches can have little mapped geometry even inside a survey.

The Tunis window includes the medina and Bardo. The Carthage window includes Byrsa, the Punic ports, the Antonine Baths and Sidi Bou Said. These buildings are present-day only. The [historic city](../../landmarks/README.md#carthage) uses separate dated geometry.

The six [natural site surveys](natural.json) each span 10 km × 10 km. They cover Semuc Champey, Millpu, Huanglong, Pamukkale, Sastavci at Plitvice and the former Pink and White Terraces at Lake Rotomahana. The Semuc Champey window includes its pools, viewpoint and visitor entrance. The [pool model](../../landmarks/README.md#semuc-champey) supplies the limestone terraces.

## Neighbourhood surveys

The 11 [neighbourhood surveys](neighbourhoods.json) fill gaps inside US metros that already have surveyed-city and district coverage. Each spans 10 km × 10 km and lists the sites it must reach, with the same 1 km margin as the travel surveys. New York gains the Bronx Zoo (with the Botanical Garden, Pelham Bay Park and Co-op City) and Coney Island (with Brighton Beach, Sheepshead Bay and Flatbush). The others cover Midway in Chicago, Galveston, Beverly Hills and Venice Beach in Los Angeles, downtown Fort Worth with the Stockyards, Coral Gables and Fort Lauderdale, Buckhead in Atlanta and Old Town Alexandria. Each centre was placed to add the most land outside existing squares. They come last in the bake order, so buildings already in an earlier window stay there and the existing packs are unchanged.

## City gap surveys

The 31 [city gap surveys](city-gaps.json) cover well-known places that fell outside the existing squares in 18 surveyed cities outside the US. Each spans 10 km × 10 km and lists the places it must reach, with a 1 km margin. They add Makati, BGC, Ortigas and the Mall of Asia in Manila, HITEC City, Golconda Fort and Hussain Sagar in Hyderabad, Gurgaon and Noida near Delhi, Powai and Haji Ali in Mumbai, Koregaon Park in Pune, Koramangala, Whitefield and Electronic City in Bengaluru, and Kalighat, Dakshineswar, Belur Math and New Town in Kolkata. Others reach the Jeddah Corniche and its Formula One circuit, Lekki, Ikoyi and Ikeja in Lagos, VDNKh, Ostankino, Kolomenskoye and Tsaritsyno in Moscow, Barra da Tijuca in Rio, El Poblado and Comuna 13 in Medellín, Castelão and Praia do Futuro in Fortaleza, Tlaquepaque and Zapopan near Guadalajara, San Pedro Garza García near Monterrey, Clifton in Karachi, Tajrish and Darband in Tehran, and Robben Island and Muizenberg near Cape Town. They come after the neighbourhood surveys in the bake order.

## Arctic cities

The four [Arctic surveys](arctic.json) cover the cities beyond the polar circle, whose windows are lit in the [polar night](../../../ARCHITECTURE.md): Murmansk (15 km × 15 km), Norilsk (10 km × 10 km) with its northern district Talnakh (6 km × 6 km), and Tromsø (12 km × 12 km). They hold 7,949, 2,976, 1,032 and 19,260 buildings, with their sheds. They come after the six mines in every bake.

## Escalator towns

The three [escalator towns](escalator-towns.json) are hill towns with many [outdoor escalators](../../escalators/README.md): Barcelona north of the older squares, with Santa Coloma and Badalona, then Santander, and Eibar with Ermua and Elgoibar. Tony asked for their streets on 2026-12-28. They follow the city gap surveys' rules and come after the Arctic cities in the bake order (building packs 4499–4506, 60,567 buildings, drawn as 99,650 boxes).

## Metro downtowns

The 56 [metro downtown surveys](metro-downtowns.json) cover downtowns of large metropolitan areas that no earlier window reached, each 10 km × 10 km. They came from two lists of 200 and 124 metros, checked against every window on 2026-12-28. China has 23 (Ningbo, Changsha, Fuzhou, Foshan, Yantai, Changzhou, Wenzhou, Kunming, Changchun, Shaoxing, Nanchang, Luoyang, Jinan, Nantong, Tangshan, Xuzhou, Harbin, Yangzhou, Yancheng, Shijiazhuang, Anshan and the two Taizhous, in Jiangsu and Zhejiang) and the United States 20 (Milwaukee, Norfolk, Virginia Beach, Hartford, Richmond, Providence, Bridgeport, Stamford, Memphis, Louisville, Albany, Grand Rapids, Rochester, Riverside, San Bernardino, Sacramento, Raleigh, Oklahoma City, Omaha and Des Moines). The others are Cork, Mannheim and Heidelberg, Lille, Utrecht, Luxembourg, Bucharest, Beirut, Tripoli, Sharjah, Bhopal, Tijuana and Adelaide. A square's centre lies up to 2.5 km from the downtown it must reach, to take in the most built-up ground that no other window has. Riyadh, Surabaya and Bengaluru, which were partly surveyed, have [windows of their own](#riyadh-surabaya-and-bengaluru).

They hold 3,018,573 buildings in packs 4507–4724 (26.8 MB). How good the heights are depends on the country. Most are recorded in the United States (56–99% a window), Tijuana (89%), Adelaide (77%), Heidelberg (66%) and Mannheim (58%). Bhopal's come from Google's map. In China (0–11%, Changchun 29%), Beirut, Sharjah, Tripoli and Bucharest nearly all are the raster's neighbourhood mean.

## Brownsville and East New York

The square round [Betsy Head Pool](heritage-44-pools.json) fills the gap between the surveys of downtown Brooklyn, Coney Island, Queens and Kennedy Airport: Brownsville, East New York, Canarsie and Howard Beach. It holds 108,381 buildings in packs 4725–4731 (0.86 MB), nearly all with recorded heights. It comes after the metro downtowns in every bake.

## Riyadh, Surabaya and Bengaluru

Earlier windows reached only 58%, 64% and 66% of the 6 km square round these three downtowns. [One more window each](metro-downtowns-2.json) covers all of it. Each centre lies up to 2 km north, south, east or west of the downtown, to take in the most built-up ground that no other window has. They hold 381,526 buildings in packs 4732–4756 (3.26 MB): 27,676 in Riyadh, 213,838 in Surabaya and 140,012 in Bengaluru. Google's map gives nearly all the heights of Surabaya and Bengaluru. Riyadh's nearly all are the raster's neighbourhood mean, because Google's map doesn't cover it.

## Military bases

[Six squares](heritage-45-bases.json) cover the ground round bases that no other window reaches. They hold 62,591 buildings in packs 4757–4764 (0.58 MB): 24,646 round the Saalburg, 5,303 round Jiayuguan, 23,853 round Charleston's harbour with Fort Sumter, 4,135 round Fort Knox, 257 at Groom Lake (Area 51) and 4,397 round Bovington. They come last in every bake.

## Irish castles

[Four squares](heritage-46-ireland.json) cover the ground round Bunratty, Blarney, Trim and the Rock of Cashel. They hold 26,611 buildings in packs 4765–4768 (0.22 MB): 2,256 round Bunratty, 11,726 round Blarney, whose square reaches Cork's northern suburbs, 7,352 round Trim and 5,277 round Cashel. Their playgrounds, pitches, cemeteries and building uses were added to the tables without a new bake of the other windows. The shopping streets were not, so the game guesses those.

## West Edmonton

[One square](heritage-47-edmonton.json) covers the ground round West Edmonton Mall, which lies outside the squares of Edmonton's downtown. It holds 51,308 buildings in packs 4769–4772. Its playgrounds, pitches and cemeteries were added to the tables as the Irish castles' were, without its parking lots. Its churches and other building uses are not in the table yet.

## LaSalle and Kahnawake

[One square](heritage-48-montreal.json) covers the ground round the Honoré-Mercier and Saint-Laurent bridges, which lie south-west of Montreal's own squares. It holds 26,529 buildings in packs 4773–4774, and was added as West Edmonton's was, without its parking lots. Its churches and other building uses are not in the table yet either.

## Belgium

[Eight squares](heritage-49-belgium.json) cover the ground round Bruges, Tournai, Ghent, the boat lift at Houdeng-Goegnies (`la-louviere`), the Grand-Hornu, the flint mines of Spiennes, the colony of Wortel and the Stoclet Palace (`woluwe`, on the edge of an older square). They hold 408,348 buildings in packs 4775–4803 (3.5 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses, churches and schools included, were added to the tables without a new bake of the other windows. The shopping streets, courts and pools were not, so the game guesses those. The middle of Brussels and Antwerp lie in older squares.

## Netherlands

[Five squares](heritage-50-netherlands.json) cover the ground round the mills of Kinderdijk, the south of the Beemster, Schokland, Fort Pampus (`muiden`) and Franeker. They hold 78,327 buildings in packs 4804–4810 (0.6 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's. The Van Nelle Factory, the Rietveld Schröder House, the Wouda Pumping Station and the Bock of Luxembourg lie in older squares.

## Rhineland

[Eleven squares](heritage-51-rhineland.json) cover the ground round the cathedrals of Aachen and Speyer, the synagogue of Worms, Lorsch, Braubach, Brühl, Maulbronn, the Reichenau, Darmstadt with the Messel Pit, Baden-Baden and the Hohle Fels (`schelklingen`). They hold 206,838 buildings in packs 4811–4828 (1.8 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Northern Germany

[Nine squares](heritage-52-north-germany.json) cover the ground round the old towns and buildings of Lübeck, Stralsund, Hildesheim, Schwerin, Hedeby, Corvey, Quedlinburg, Goslar with the Rammelsberg, and Alfeld. They hold 187,839 buildings in packs 4829–4842 (1.6 MB). Bremen and the Chilehaus in Hamburg stand in squares that were there before. Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Eastern Germany

[Twelve squares](heritage-53-elbe.json) cover the ground round Sanssouci at Potsdam, the Horseshoe Estate in Berlin, Weimar, Dessau, Wittenberg, Eisenach with the Wartburg, Naumburg, Erfurt, Wörlitz, Bad Muskau, Annaberg with the Frohnau mill, and Herrnhut. They hold 244,439 buildings in packs 4843–4863 (2.2 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Colonial Mexico

[Nine squares](heritage-67-mexico.json) cover the ground round Guanajuato, Morelia, Zacatecas, Querétaro, Campeche, Tlacotalpan, San Miguel de Allende, Jalpan and Huejotzingo. Puebla's cathedral stands in the square round the Estadio Cuauhtémoc. They hold 379,087 buildings in packs 4864–4891 (3.3 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Cuba and the Spanish Caribbean

[Ten squares](heritage-68-antilles.json) cover the ground round Manaca Iznaga, the Morro of Santiago de Cuba, Cienfuegos, Camagüey, La Isabelica, Viñales, Santo Domingo, San Juan, Portobelo and San Lorenzo. They hold 192,874 buildings in packs 4892–4910 (1.6 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## The British and Dutch Caribbean

[Eight squares](heritage-69-islands.json) cover the ground round Bridgetown, Brimstone Hill, Port Royal, St George's, Willemstad, Paramaribo, Jodensavanne and Coro. Nelson's Dockyard already had one. They hold 219,027 buildings in packs 4911–4928 (1.9 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Andean colonial cities

[Eight squares](heritage-70-andes.json) cover the ground round Cuenca, Sucre, Mompox, Salento, Valparaíso, Castro, Sewell and Humberstone. Quito and Arequipa already had one. They hold 248,973 buildings in packs 4929–4949 (2.2 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Brazil's towns

[Ten squares](heritage-71-brazil.json) cover the ground round Ouro Preto, Salvador's old town, Congonhas, São Luís, Diamantina, Goiás, São Cristóvão, Rio's old harbour, Manaus and the Sítio Burle Marx. Olinda and Pampulha already had one. They hold 170,131 buildings in packs 4950–4963 (1.5 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## The Jesuit missions and the River Plate

[Eight squares](heritage-72-plata.json) cover the ground round São Miguel das Missões, Trinidad in Paraguay, Concepción in Bolivia, Córdoba, Colonia del Sacramento, Fray Bentos, Atlántida and Paraty. The ESMA museum in Buenos Aires already had one. They hold 224,704 buildings in packs 4964–4981 (1.9 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## North America's built places

[Eleven squares](heritage-73-north.json) cover the ground round Québec, Lunenburg, L'Anse aux Meadows, Red Bay, Grand-Pré, SGang Gwaay, Head-Smashed-In, Dawson City, Writing-on-Stone, San Antonio's missions and Mound City. They hold 69,498 buildings in packs 4982–4993 (0.6 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Pacific and Australian places

[Ten squares](heritage-74-pacific.json) cover the ground round Nan Madol, Taputapuātea, Levuka, Eretoka, Kuk Swamp, Puamau, Port Arthur in Tasmania, Budj Bim, Murujuga and Bikini Atoll. They hold 5,282 buildings in packs 4994–5003 (0.05 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Waterfalls, canyons and ice

[Nine squares](heritage-75-falls.json) cover the ground round Victoria Falls, the Iguazú Falls, Auyán-tepui, Yosemite Valley, Katoomba, Perito Moreno, Ilulissat, Soufrière in Saint Lucia and Peruaçu. They hold 16,341 buildings in packs 5004–5012 (0.1 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Rocks, cliffs and caves

[Twelve squares](heritage-76-caves.json) cover the ground round Uluru, Purnululu, the Lena Pillars, the Puerto Princesa river, Mulu, Seongsan, Bemaraha, Talampaya, Rabbitkettle, Rocky Harbour, Carlsbad Caverns and Mammoth Cave. They hold 4,348 buildings in packs 5013–5024 (0.04 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## China's mountains

[Nine squares](heritage-77-china.json) cover the ground round Wulingyuan, Huangshan, Jianglangshan, Shilin, Sanqingshan, Wuyishan, Lushan, Jiuzhaigou and Fanjingshan. They hold 25,607 buildings in packs 5025–5033 (0.2 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Mountains and glaciers

[Eight squares](heritage-78-mountains.json) cover the ground round Tengboche, Lake Louise, Waterton, Hemkund, Yuksom, Kinabalu, the Rwenzori and Milford Sound. They hold 5,413 buildings in packs 5034–5041 (0.05 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Deserts and sand

[Eleven squares](heritage-79-deserts.json) cover the ground round the Lut, Deadvlei, the Lençóis Maranhenses, Badain Jaran, 'Uruq Bani Ma'arid, the Ténéré, Ounianga Serir, Wadi Al-Hitan, the Pinacate, Altyn-Emel and K'gari's beach. They hold 223 buildings in packs 5042–5049 (0.01 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Fossil beds

[Ten squares](heritage-80-fossils.json) cover the ground round Dinosaur Provincial Park, Miguasha, Joggins, Cape Race, Vauréal Falls, Riversleigh, Mungo, Maotianshan, Venterskroon and the Makhonjwa mountains. They hold 9,898 buildings in packs 5050–5058 (0.09 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Savannas and lakes of Africa

[Ten squares](heritage-81-savannas.json) cover the ground round Moru in the Serengeti, Beho Beho, Badingilo, Central Island in Lake Turkana, Lake Bogoria, Koumbala, Pendjari, the Comoé research station, Simenti and Djoudj. They hold 302 buildings in packs 5059–5067 (0.01 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Forests of the Congo and Guinea

[Twelve squares](heritage-82-congo.json) cover the ground round Salonga, Epulu, Gangala-na-Bodio, Tshivanga, Odzala, Bouamir, Dzanga, Lopé, Kongou, Taï, Mount Nimba and Tiwai. They hold 15,267 buildings in packs 5068–5079 (0.1 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Southern and eastern African wilds

[Eight squares](heritage-83-bushveld.json) cover the ground round the Okavango, Mana Pools, Kosi Bay, Cape Maclear, Mulanje, Buhoma, Nyungwe and Ranomafana. They hold 9,218 buildings in packs 5080–5086 (0.08 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Reefs and islands of the west

[Twelve squares](heritage-84-corals.json) cover the ground round Half Moon Caye, Muyil, Flamingo, Midway, Isla Rasa, San Ignacio, San Benedicto, Darwin Island, Wafer Bay, Malpelo, Coiba and Fernando de Noronha. They hold 2,093 buildings in packs 5087–5096 (0.02 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Reefs and islands of the east

[Twelve squares](heritage-85-atolls.json) cover the ground round Low Isles, Vlamingh Head, Hamelin Pool, Amédée, Jellyfish Lake, Lake Tegano, Kanton, Tubbataha, Aldabra, the Vallée de Mai, Sanganeb and Firmihin. They hold 5,050 buildings in packs 5097–5107 (0.05 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Coasts and wetlands

[Eight squares](heritage-86-tides.json) cover the ground round Iouik, Poilão, Shekhertek, Netidhopani, Tiaozini, Beolgyo, Ichkeul and Fadhloun. They hold 33,103 buildings in packs 5108–5115 (0.3 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Cold and lonely islands

[Ten squares](heritage-87-chill.json) cover the ground round Atlas Cove, Lusitania Bay, Camp Cove, Port-Jeanne-d'Arc, Gough, Ball's Pyramid, Henderson, Ushakovskoye, Puerto Pirámides and the Five Lakes. They hold 503 buildings in packs 5116–5122 (0.01 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Amazon and Atlantic forest

[Ten squares](heritage-88-selva.json) cover the ground round Velho Airão, the Voltzberg, Chiribiquete, Arcoíris, the Pantanal park, Emas, Barra Velha, Superagüi, Puerto Sagrario and the Casa del Árbol. They hold 8,952 buildings in packs 5123–5128 (0.08 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Central American and Caribbean forest

[Ten squares](heritage-89-liana.json) cover the ground round the Crestones, La Casona, the Río Plátano, Cana, Tilupo, Taco Bay, Cabo Cruz, the Boiling Lake, Nanny Town and El Rosario. They hold 10,691 buildings in packs 5129–5138 (0.09 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Forests of East Asia and Oceania

[Ten squares](heritage-91-mossy.json) cover the ground round the Jōmon Sugi, Kinsakubaru, Minamijima, the Anmon falls, Wuyipeng, Dalongtan, Lamington, the Barron Falls, Dove Lake and Ubirr. They hold 6,063 buildings in packs 5139–5148 (0.06 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Asian steppe, mountains and Caspian forest

[Twelve squares](heritage-92-windy.json) cover the ground round the Shaman Rock, Ukok, Tsugeer Els, the Torey lakes, Korgalzhyn, Bayanbulak, the Aksu canyon, the Usoi dam, Tigrovaya Balka, the antelope bridge of Hoh Xil, Golestan and Sakhalvasho. They hold 8,421 buildings in packs 5149–5155 (0.07 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## The cold north and North American forests

[Nine squares](heritage-93-northern.json) cover the ground round Putorana, Blagodatnoye, the Margerie Glacier, the biggest beaver dam, Artery Lake, the Tall Trees Grove, the Hall of Mosses, Cades Cove and Chesser Island. They hold 420 buildings in packs 5156–5161 (0.01 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Southern Germany

[Eight squares](heritage-94-south-germany.json) cover the ground round the Residence at Würzburg, Bamberg, Regensburg, Bayreuth, the Wieskirche, Augsburg, the Hercules at Kassel, and Völklingen. They hold 261,144 buildings in packs 5162–5181 (2.3 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Austria and Switzerland

[Eleven squares](heritage-95-alps.json) cover the ground round Hohensalzburg, Graz, Melk, the Kalte Rinne viaduct on the Semmering, Berne, St Gall, Bellinzona, Müstair, La Chaux-de-Fonds, the Lavaux vineyards, and Unteruhldingen on Lake Constance. They hold 162,081 buildings in packs 5182–5199 (1.5 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Bohemia and Moravia

[Ten squares](heritage-96-moravia.json) cover the ground round Český Krumlov, Telč, Zelená hora, Olomouc, Kroměříž, Holašovice, Litomyšl, Třebíč, Lednice and Žatec. They hold 84,662 buildings in packs 5200–5210 (0.7 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Poland's World Heritage towns

[Nine squares](heritage-97-poland.json) cover the ground round Toruń, Zamość, eastern Wrocław, Świdnica, Kalwaria Zebrzydowska, Birkenau, Tarnowskie Góry, Krzemionki and Gdynia. They hold 178,320 buildings in packs 5211–5226 (1.6 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## The Carpathians

[Eleven squares](heritage-98-carpathians.json) cover the ground round Dębno, Drohobych, Hronsek, Șurdești, Bardejov, Spiš Castle, Banská Štiavnica, Vlkolínec, Lviv, Chernivtsi and Kladruby nad Labem. They hold 158,830 buildings in packs 5227–5242 (1.4 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Hungary, Romania and Slovenia

[Twelve squares](heritage-99-pannonia.json) cover the ground round Hollókő, Pannonhalma, Hercegkút, Fertőd, Hortobágy, Biertan, Sighișoara, Voroneț, Hurezi, Târgu Jiu, Roșia Montană and Ljubljana. They hold 110,177 buildings in packs 5243–5257 (0.9 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Bulgaria, Greece and Cyprus

[Ten squares](heritage-9a-byzantium.json) cover the ground round Rila, Boyana, Ivanovo, Nessebar, Simonopetra on Mount Athos, Meteora, Mystras, Hosios Loukas, Patmos and Asinou. They hold 44,215 buildings in packs 5258–5268 (0.4 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## The Adriatic and Malta

[Nine squares](heritage-9b-adriatic.json) cover the ground round Trogir, Šibenik, Poreč, Stari Grad on Hvar, Corfu, the Plakida Bridge in Zagori, Paola with Ħal Saflieni, Xagħra on Gozo and San Marino. They hold 101,655 buildings in packs 5269–5279 (0.9 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Russia's old capitals

[Nine squares](heritage-9c-russia.json) cover the ground round Novgorod, the church on the Nerl, Sergiev Posad, Yaroslavl, Kazan, Sviyazhsk, the Mirozhsky Monastery in Pskov, Bolgar and the Engelhardt Observatory. Kolomenskoye, Novodevichy and Kyiv already lay in older ones. They hold 141,772 buildings in packs 5280–5293 (1.3 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## From the White Sea to the Black Sea

[Nine squares](heritage-9d-north.json) cover the ground round the Solovetsky Monastery, Ferapontovo, Porzhensky Pogost in Kenozero, Besov Nos on Lake Onega, the Shulgan-Tash Cave, Mir, Nesvizh, Odesa and Tartu. They hold 72,198 buildings in packs 5294–5305 (0.6 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Round the Baltic and in Greenland

[Ten squares](heritage-9e-baltic.json) cover the ground round Kuldīga, Kaunas, Kernavė, Roskilde, Kronborg, Jelling, Trelleborg, the Eremitage in Dyrehaven, Hvalsey and Aasivissuit. They hold 114,194 buildings in packs 5306–5317 (1.0 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## In Sweden

[Nine squares](heritage-9f-sweden.json) cover the ground round Drottningholm, Visby, Karlskrona, Engelsberg, Gammelstad, Grimeton, Erik-Anders, Birka and Eketorp. They hold 51,804 buildings in packs 5318–5326 (0.5 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## In Norway, Finland and Iceland

[Twelve squares](heritage-9g-nordic.json) cover the ground round Bergen, Urnes, Røros, Vemork, Alta, Vega, Rauma, Petäjävesi, Verla, Sammallahdenmäki, Paimio and Þingvellir. They hold 65,692 buildings in packs 5327–5339 (0.6 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## English cathedrals, houses and islands of Britain and Ireland

[Nine squares](heritage-9h-albion.json) cover the ground round Canterbury, Durham, Fountains, Blenheim, Bath, Jodrell Bank, Brodgar, Skellig and St Kilda. Kew and Edinburgh had squares already. They hold 119,243 buildings in packs 5340–5352 (1.0 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Works and mills of Wales, England and Scotland

[Nine squares](heritage-9i-mills.json) cover the ground round Conwy, Pontcysyllte, the Iron Bridge, Blaenavon, Botallack, Saltaire, Cromford, New Lanark and Hill Top. They hold 121,614 buildings in packs 5353–5364 (1.1 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Towns, villas and factories of northern Italy

[Ten squares](heritage-9j-portico.json) cover the ground round Modena, Bologna, Genoa, Ferrara, Mantua, Vicenza, Stupinigi, Padua, Crespi d'Adda and Ivrea. Milan had squares already. They hold 169,420 buildings in packs 5365–5382 (1.5 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Hill towns, villas and theatres of central Italy

[Eleven squares](heritage-9k-chianti.json) cover the ground round San Gimignano, Pienza, Assisi, Urbino, Poggio a Caiano, Monte Castello di Vibio, Varallo, Grinzane, Tivoli, Vernazza and Refrontolo. The chapel of Vitaleta stands in the square of Pienza. They hold 74,296 buildings in packs 5383–5394 (0.7 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Palaces, temples and caves of southern Italy

[Eight squares](heritage-9l-mezzo.json) cover the ground round Caserta, Noto, Amalfi, Paestum, Palermo, Matera, Castel del Monte and Alberobello. They hold 102,596 buildings in packs 5395–5404 (0.9 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Castile, the Way of St James and the north of Spain

[Twelve squares](heritage-9m-castile.json) cover the ground round El Escorial, Burgos, Salamanca, Cuenca, Alcalá, Aranjuez, Santiago, Puente la Reina, Naranco, A Coruña, San Millán and Taüll. They hold 161,504 buildings in packs 5405–5421 (1.4 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Towers, palaces and tombs of southern and eastern Spain

[Twelve squares](heritage-9n-olive.json) cover the ground round Seville, Teruel, Cáceres, Valencia, Medina Azahara, Poblet, Guadalupe, Úbeda, Antequera, Menorca, Elche and Almadén. They hold 109,101 buildings in packs 5422–5434 (0.9 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Caves, painted rocks and island towns of Spain and Gibraltar

[Eight squares](heritage-9o-cueva.json) cover the ground round Altamira, Atapuerca, El Cogul, Risco Caído, Gibraltar, La Laguna, Ibiza and Banyalbufar. They hold 67,626 buildings in packs 5435–5443 (0.6 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Monasteries, castles and vineyards of Portugal

[Eleven squares](heritage-9p-azulejo.json) cover the ground round Batalha, Tomar, Alcobaça, Mafra, Braga, Évora, Guimarães, Elvas, Peso da Régua, Angra and Pico. They hold 150,119 buildings in packs 5444–5458 (1.3 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Cliffs, rocks and bogs from Ireland to Corsica

[Ten squares](heritage-9q-klint.json) cover the ground round the Giant's Causeway, Durdle Door, Stevns Klint, Møns Klint, Piana, Meride, Fur, Geiranger, Skuleberget and Forsinard. They hold 31,933 buildings in packs 5459–5469 (0.3 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Peaks, falls and caves from the Jungfrau to Lapland

[Eleven squares](heritage-9r-scree.json) cover the ground round the Jungfraujoch, Lavaredo, Gavarnie, Elm, Manpupuner, Škocjan, Aggtelek, Vjetrenica, the Vena del Gesso, Madriu and Laponia. They hold 13,899 buildings in packs 5470–5480 (0.1 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Old woods, dunes and wetlands of Europe

[Eleven squares](heritage-9s-fern.json) cover the ground round Rothwald, Białowieża, Nida, Pirin, Madeira, La Gomera, the Wadden Sea, Sulina, Srebarna, Doñana and Mount Fisht. They hold 15,896 buildings in packs 5481–5491 (0.1 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Forests, rivers and caves of Kenya

[Eleven squares](heritage-9t-rift.json) cover the ground round The Tana Delta, Amboseli, the Shimba Hills, Ngangao, Hell's Gate, Kakamega Forest, Panga ya Saidi, Tot, the Mara, the Ura and Mfangano. They hold 41,687 buildings in packs 5492–5502 (0.4 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Lakes and temples of Kenya and Egypt

[Twelve squares](heritage-9u-stelae.json) cover the ground round Lake Paradise, Mount Kulal, Treetops, Olorgesailie, Kalokol, Kakapel, Siwa, Qasr Qarun, Serabit el-Khadim, Dahshur, Pelusium and Dendera. They hold 71,440 buildings in packs 5503–5514 (0.6 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Castles, tombs and birds of the deserts of Egypt

[Twelve squares](heritage-9v-gulfs.json) cover the ground round El-Gindi, Pharaoh's Island, Nuweiba, El Tor, Wadi Feiran, Sikait, Dahab, Beni Hasan, Al-Qasr, Ras Mohammed, Widan el-Faras and Zaranik. They hold 28,301 buildings in packs 5515–5526 (0.2 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Temples, monasteries and deserts of Egypt

[Eleven squares](heritage-9w-pylons.json) cover the ground round Gilf Kebir, Regenfeld, An-Nakhl, Saint Anthony's, Saint Bishoi's, Abydos, Edfu, Kom Ombo, Tuna el-Gebel, Roda, Fayoum and Rosetta. They hold 146,175 buildings in packs 5527–5543 (1.3 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Cliffs, churches and creeks of Egypt, Ethiopia and Nigeria

[Twelve squares](heritage-9x-lofty.json) cover the ground round Dababiya, Helwan, Kharga, Dirre Sheikh Hussein, Sof Omar, Hawzen, Yeha, Zege, Benin City, Kwiambana, Bodo and Idanre. They hold 212,236 buildings in packs 5544–5564 (1.9 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Caves, walls and apes of Nigeria, Tanzania and South Africa

[Twelve squares](heritage-9y-callers.json) cover the ground round Arochukwu, Ogbunike, Alok, Sanya, Kano, Surame, Emakhosini, Inanda, Lake Chad, Gombe, Okwangwo and Kwano. They hold 295,228 buildings in packs 5565–5591 (2.6 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Woods, mosques and ruins of Tanzania and Morocco

[Ten squares](heritage-9z-stopovers.json) cover the ground round Jozani, Amani, Bagamoyo, Tendaguru, Taza, Tinmal, Larache, El Gour, Taforalt and Akchour. They hold 55,303 buildings in packs 5592–5602 (0.5 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Oases, towers and tombs of Morocco and Algeria

[Ten squares](heritage-9za-oases.json) cover the ground round Jbel Imzi, Khnifiss, Cabo Blanco, Figuig, Tighmert, Aghem n'Draa, Souk Ahras, Boussemghoun, the Medracen and Ghoufi. They hold 21,440 buildings in packs 5603–5612 (0.2 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Mountains, gardens and a salt lake of Algeria and Tunisia

[Twelve squares](heritage-9zb-mirages.json) cover the ground round Garet el Djenoun, Nedroma, Lake Tonga, Tikjda, Tebessa, Taghit, the ghouts of El Oued, El Feija, Bou Hedma, the Chott el Djerid, Gabes and Kbor Klib. They hold 110,103 buildings in packs 5613–5627 (1.0 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Temples, walls and hills of Tunisia, and two in Madagascar

[Eleven squares](heritage-9zc-mesas.json) cover the ground round Zaghouan, Chemtou, Ksar Ghilane, Sfax, Jebel Tebaga, El Kef, Jugurtha's Table, Ksar Ouled Soltane, El Mekta, Sbeitla, Mantasoa and Ambodifotatra. They hold 105,783 buildings in packs 5628–5641 (0.9 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Islands, caves, ditches and salt of Madagascar and Uganda

[Eleven squares](heritage-9zd-echoes.json) cover the ground round Nosy Lonjo, Nosy Iranja, Anjanaharibe-Sud, Ampanihy, Antananarivo, Bigo, Ntusi, Kibiro, Nyero, Kitum Cave and Mgahinga. They hold 169,203 buildings in packs 5642–5660 (1.5 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Walls, cliffs and roofs of Uganda, Zimbabwe and Senegal

[Eleven squares](heritage-9ze-ramparts.json) cover the ground round Palabek, Naletale, Ziwa, Chilojo, Mavhuradonha, Mount Binga, Saint-Louis, Carabane, Sarpan, Podor, Enampore and Cekeen. They hold 19,028 buildings in packs 5661–5671 (0.2 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Mud mosques and a pink lake of Senegal, Ghana and Mali

[Twelve squares](heritage-9zf-mudworks.json) cover the ground round Lake Retba, Rufisque, Mole, Tenzug, Navrongo, Larabanga, Kakum, the Baoulé, Es-Souk, Hamdullahi, Médine and Niono. They hold 119,328 buildings in packs 5672–5686 (1.0 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Mosques, churches, forts and lakes of Mali and Mauritania

[Eleven squares](heritage-9zg-griots.json) cover the ground round Mopti, Sikasso, Bafing Makana, Lac Magui, Banzena, Lake Débo, Bamako, Mandiakuy, Kangaba, Gao and Azougui. They hold 121,750 buildings in packs 5687–5703 (1.0 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Gold towns, palaces and salt pans of Mauritania and Niger

[Twelve squares](heritage-9zh-saltroad.json) cover the ground round Kumbi Saleh, Tegdaoust, Zinder, Dosso, Yaama, Bilma, Djado, Bura, Lougou, Kouré, Termit and Gadabedji. They hold 71,341 buildings in packs 5704–5718 (0.6 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Ponds, tombs and a dinosaur of Niger and Burkina Faso

[Twelve squares](heritage-9zi-mares.json) cover the ground round Tamazalak, Ounsolo, N'Guigmi, Ayorou, the Mékrou, Tagalagal, Tiguidi, Madarounfa, Bourzanga, Pobé-Mengao, Dramandougou and the Mare aux Hippopotames. They hold 16,534 buildings in packs 5719–5729 (0.1 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Mosques and villages of Burkina Faso, Benin and Cameroon

[Twelve squares](heritage-9zj-parley.json) cover the ground round Ouagadougou, Ouahabou, Barani, Porto-Novo, Ouidah, Koumi, Taneka-Beri, Agongointo, the Aguégués, Nki, Bouba Njida and Ebodjé. They hold 334,432 buildings in packs 5730–5758 (2.8 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Palaces, stones and wild places of Cameroon

[Twelve squares](heritage-9zk-tazunu.json) cover the ground round Bafut, Bandjoun, Goulfey, Rey Bouba, Bidzar, Djohong, Saa, Njock, Waza, the Lobé, Shum Laka and Darak. They hold 83,873 buildings in packs 5759–5773 (0.7 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Jersey City and Bayonne

[One 14 km × 14 km square](jersey-city.json) fills the gap over West Jersey City (Journal Square, West Side and Greenville) and Bayonne, between the existing Newark and Manhattan/Brooklyn windows. It holds 26,115 buildings in packs 5774–5775 (0.2 MB), fitted against street packs 10799–10800.

## Ruins, mines and wild places of Cameroon, Chad and Sudan

[Twelve squares](heritage-9zl-deffufa.json) cover the ground round Suakin, Kerma, Old Dongola, Ouara, Begon, Télé-Nugar, the Djourab, Korup, Bimbia, Zakouma, Bol and Wadi Howar. They hold 41,738 buildings in packs 5776–5787 (0.4 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Temples, forts and wild places of Sudan, and Muxima

[Eleven squares](heritage-9zm-deriba.json) cover the ground round Soleb, Dokki Gel, Sai, Banganarti, Al Khandaq, Gala Abou Ahmed, Deriba, Jebel al-Dair, Jakdul, Dinder, Al Radom and Muxima. They hold 15,318 buildings in packs 5788–5796 (0.1 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Caves, old rocks and forests of Angola, DR Congo and Gabon

[Twelve squares](heritage-9zn-bangombe.json) cover the ground round Tchitundu-Hulu, Cuito Cuanavale, Moulendé, Dimba, Matupi, Lastoursville, Bangombé, the Batéké plateau, Upemba, Lomami, Moukalaba-Doudou and Birougou. They hold 17,980 buildings in packs 5797–5805 (0.2 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Beaches, deserts and waterholes of Gabon, Namibia and Botswana

[Twelve squares](heritage-9zo-linyanti.json) cover the ground round Loango, Mercury Island, the Brandberg, the Fish River Canyon, the Welwitschia Plains, the Succulent Karoo, Etosha, Deception Valley, the Linyanti, Nyae Nyae, Toutswemogala and Gcwihaba. They hold 452 buildings in packs 5806–5815 (0.01 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Rivers, swamps and old places of Zambia

[Twelve squares](heritage-9zp-barotse.json) cover the ground round Kalambo, Lealui, Chirundu, Ing'ombe Ilede, Mwela, the source of the Zambezi, Bangweulu, the Kafue Flats, Kasanka, the Lower Zambezi, Mutinondo and the Dag Hammarskjöld Memorial. They hold 30,984 buildings in packs 5816–5827 (0.3 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Bones, forts and hills from Zambia to the sea

[Twelve squares](heritage-9zq-lekhubu.json) cover the ground round The Luangwa, Sitwe, Kubu Island, Moremi Gorge, Manyikeni, Chibuene, Ibo, Chinhamapere, the Nyika, Nkhotakota, Malape and Lake Chilwa. They hold 45,005 buildings in packs 5828–5839 (0.4 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Craters, perfume and turtles in the Comoros

[Seven squares](heritage-9zr-ylang.json) cover the ground round Lac Salé, Karthala, Dzialandzé, Boundouni, Livingstone's bats, the ylang-ylang still, Nyumbadju, Mbaé Trambwé, Itsamia, the Mohéli islets, the coelacanth and Simamboini. They hold 27,135 buildings in packs 5840–5846 (0.2 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Salt, red earth and squares from Cabo Verde to Eritrea

[Thirteen squares](heritage-9zs-lume.json) cover the ground round Pedra de Lume, Ngwenya, Cova, Chã das Caldeiras, Nova Sintra, Praia, São Filipe, Tarrafal, Loango, Conkouati, Raso, Mbé and Qohaito. They hold 41,506 buildings in packs 5847–5859 (0.4 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## A salt lake, a stone lady and a vine bridge from Guinea to Djibouti

[Thirteen squares](heritage-9zu-assal.json) cover the ground round Mount Loura, Bossou, Badiar, Glidji, Nok, Bassar, Fazao, Randa, Abourma, Djibouti, Lake Assal, Moucha and Ras Siyyan. They hold 66,755 buildings in packs 5860–5874 (0.6 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Stone chimneys, a night mountain and the first of the Nile

[Eleven squares](heritage-9zv-abbe.json) cover the ground round the Day forest, Assamo, Djalelo, Lake Abbe, River Number Two, Fourah Bay with the King's Yard, Bunce Island, Thaba Bosiu, the Black River Gorges, the Rusizi and Gasumo. They hold 58,078 buildings in packs 5875–5886 (0.5 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## The royal drums, a lake of floating islands and an old lighthouse

[Twelve squares](heritage-9zw-gishora.json) cover the ground round Gishora, Mpotsa, the Livingstone and Stanley Rock, Deim Zubeir, Nyakazu, Karera, the Kibira, the Ruvubu, Rwihinda, Bushbushle, Hobyo and Mogadishu's old lighthouse. They hold 72,308 buildings in packs 5887–5899 (0.6 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## A train that stopped, a shoebill swamp and a tree made of guns

[Thirteen squares](heritage-9zx-bouar.json) cover the ground round Bouar, Lengo, Pendere-Sengue, Ndele, Zinga, Bangui's cathedral, Providence Island, the Mbaere, an Aka camp, the Gola, the Sudd, the Mbi Falls and Nimba's Blue Lake. They hold 223,464 buildings in packs 5900–5923 (1.9 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Tombs, a round granary and a king's hut from Libya to Guinea

[Eleven squares](heritage-9zxa-granary.json) cover the ground round Ghirza, the Haua Fteah, Qasr al-Haj, Awjila, Venn's Town, Silhouette, Farenya, Baro, Niani, Fougoumba and the Bassari hills. They hold 23,115 buildings in packs 5924–5934 (0.2 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## A white hill, a well full of camels and a star made of walls

[Fourteen squares](heritage-9zy-hejaz.json) cover the ground round Zee Ain, Rijal Almaa, Kherfi, Al-Azlam, Al-Muazzam, Al-Buwayr, Al-Jumaymah, Tayma, Samallaqi, Dammam's Well Seven, Khaybar, Farasan, Wadi al-Disah and Haql. They hold 42,252 buildings in packs 5935–5949 (0.4 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## A minaret that leans, a mountain made of mats and a hill made of towns

[Ten squares](heritage-9zz-rafidain.json) cover the ground round Ukhaidir, Wasit, Baghdad's Qishla, Nippur, Aqar Quf, Bestansur, Al-Kifl, Mosul, Lalish, Wadi al-Salam, Amedi and Kirkuk. They hold 193,211 buildings in packs 5950–5968 (1.6 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## An egg made of columns, a fort for horses and a desert you can read

[Thirteen squares](heritage-9zza-decapolis.json) cover the ground round Jerash, Gadara, Pella, Abila, Mushatta, Al Qastal, Qasr Bshir, Shobak, Lot's Cave, Dana, Mujib, Azraq and the black desert. They hold 58,802 buildings in packs 5969–5980 (0.5 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## A wheel that groans, a library made of mud and a castle in the sea

[Ten squares](heritage-9zzb-phoenicia.json) cover the ground round Batroun, Sidon, Anfeh, Nahr el-Kalb, Hama, Eshmun, Menjez, Mount Hermon, Tripoli, Ugarit and Ebla. They hold 108,759 buildings in packs 5981–5992 (1.0 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## A street that never ends, the first arch and a picture of four loaves

[Nine squares](heritage-9zzc-outpost.json) cover the ground round Dura-Europos, Raqqa, Tel Dan, Qasr al-Hayr al-Sharqi, Apamea, Maaloula, Arwad, Tartus, Bar'am, Capernaum and Tabgha. They hold 57,507 buildings in packs 5993–6002 (0.5 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## A harbour that sank, a village like a wheel and a hill made of pencils

[Ten squares](heritage-9zzd-sycamore.json) cover the ground round Khirbat al-Minya, Ramla, Mount Zion, Belvoir, Caesarea, Bet She'an, Nahalal, the Hula, Mount Arbel, Makhtesh Ramon, Har Karkom and Timna. They hold 55,457 buildings in packs 6003–6013 (0.5 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## A town upstairs, a village on a rock and trees that drink the fog

[Eleven squares](heritage-9zze-qamariya.json) cover the ground round Lifta, Ein Kerem, Thula, Al-Hajjarah, Jabal Bura, Hawf, Ma'in, the Amiriya, Zafar, Kawkaban, Jabal Iraf and Haid al-Jazil. They hold 43,948 buildings in packs 6014–6024 (0.4 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## A palace made of icing, a lake in a volcano and a house with three sides

[Twelve squares](heritage-9zzf-wahidi.json) cover the ground round Al-Qarrah, Tarim, Mukalla, Seiyun, Bayt Baws, Shabwa, Timna, the salt pans and tanks of Aden, Habban, Al-Hawtah and Shuran. They hold 152,783 buildings in packs 6025–6042 (1.3 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## A house that's mostly rock, a bridge between two mountains and the home of coffee

[Twelve squares](heritage-9zzg-arwa.json) cover the ground round Qana, Jiblah, Bayt al-Faqih, Hudaydah, Shaharah, Sharma, Wadi Hadramawt, Taizz, Mokha, Saada, the House of the Rock and Baraqish. They hold 163,799 buildings in packs 6043–6060 (1.4 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## A mountain cut into stairs, a cave with a lake in it and windmills lying on their side

[Twelve squares](heritage-9zzh-magan.json) cover the ground round Yemen's terraces, Rustaq, al-Hazm, Hallaniyat, Bar al Hakman, Jabal Samhan, Daymaniyat, Ras al Jinz, Salut, Babak's castle, Ali Sadr and Nashtifan. They hold 14,126 buildings in packs 6061–6071 (0.1 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## A gold dome, a blue mosque and a lake that went away

[Ten squares](heritage-9zzi-simurgh.json) cover the ground round Bastam, Ribat-i Sharaf, Lar, Tabriz's Blue Mosque, Imam Reza's shrine, the Risbaf mill, Kangavar, Chahar Qapi, Konar Sandal, Damavand, Hamoun and Harra. They hold 145,338 buildings in packs 6072–6087 (1.2 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Kings in a cliff, a house for Hercules and a mountain made of salt

[Eleven squares](heritage-9zzj-zagros.json) cover the ground round Ganjali Khan, Agha Bozorg, Omar Khayyam's tomb, Tepe Sialk, Naqsh-e Rostam, Karaftu, Istakhr, Kuh-e Khwaja, Khabr, the Valley of Stars, Sabalan and Jashak. They hold 42,287 buildings in packs 6088–6098 (0.3 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## A red snake, a village with streets on its roofs and half a bridge

[Eleven squares](heritage-9zzk-alborz.json) cover the ground round the Gorgan Wall, Izadkhast, Narin Castle, the Tarikhaneh, Masuleh, Abyaneh, the Borujerdi House, Ramsar's Marble Palace, Taq-e Bostan, Pol-e Dokhtar, Kul-e Farah and Siraf. They hold 28,728 buildings in packs 6099–6110 (0.2 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## A tree that's four thousand, a tower in slices and three hundred and sixty-six wells

[Nine squares](heritage-9zzl-kavir.json) cover the ground round Karim Khan's Arg, Ferdowsi's tomb, Zuzan, Vank, the Azadi Tower, the University of Tehran, Vali-e Asr Street, Laft, Kong, Touran, Chega Sofla and the Cypress of Abarkuh. They hold 108,811 buildings in packs 6111–6124 (0.9 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## A hotel for camels, a town that went for a swim and houses like beehives

[Twelve squares](heritage-9zzm-taurus.json) cover the ground round Sheikh Jam's shrine, Fin Garden, Karain Cave, Alahan, the Red Tower, Termessos, Harran, Ishak Pasha Palace, Simena, Mevlana's tomb, Mardin and Sultan Han. They hold 118,944 buildings in packs 6125–6138 (1.0 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## A monastery on a cliff, Father Christmas's house and a fountain up a mountain

[Eleven squares](heritage-9zzn-anadolu.json) cover the ground round Sumela, St Nicholas's church, Myra, Tarsus, the cave church in Antioch, Sagalassos, Perge, Aizanoi, Zeugma, Ahlat, Haji Bektash's house and Birgi. They hold 116,171 buildings in packs 6139–6153 (1.0 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Three hundred lions who aren't finished, a pink lake and a stork on a pillar

[Ten squares](heritage-9zzo-beylik.json) cover the ground round Nigde's mosque, Mamure, Becin, Odunpazari, Erzurum's madrasa, Hecatomnus's tomb, Laodicea, Anazarbus, Kultepe, Yesemek, Kaunos and Lake Tuz. They hold 140,415 buildings in packs 6154–6167 (1.2 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## A princess with a snake, a tomb with its own sunbeam and seven men having a nap

[Twelve squares](heritage-9zzp-esnaf.json) cover the ground round Korykos, Akdamar, the Canakkale memorial, Eflatun Pinar, the Titus Tunnel, Iznik, Nusaybin, Ahi Evran's lodge, Eshab-i Kehf, Tillo, Mudurnu and Stratonikeia. They hold 83,900 buildings in packs 6168–6181 (0.7 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Kings in holes, a very long bridge and a hospital with a band

[Nine squares](heritage-9zzq-kilim.json) cover the ground round Amasya, the Midas Monument, Van, Bodrum, Uzunkopru, Malabadi, Aspendos, Kibyra, Yildiz, Edirne, Nuruosmaniye and the Kizilirmak Delta. They hold 74,534 buildings in packs 6182–6191 (0.6 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## A castle made with milk, a leaning minaret and a ceiling full of onions

[Eleven squares](heritage-9zzr-zeytin.json) cover the ground round Antalya, Ankara, Ivriz, Assos, Ayvalik, Harput, Niksar, Gaziantep, Basilica Therma, Justinian's Bridge, Priene and Ballica Cave. They hold 243,268 buildings in packs 6192–6213 (2.1 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## A castle with a club downstairs, a house with a hat on and a forest made of sticks

[Nine squares](heritage-9zzs-tandir.json) cover the ground round Koramaz, Zerzevan, Karatepe, Beypazari, Izmir, Mor Gabriel, Kemaliye, Ankara's Second Parliament, METU and Guvercinada. They hold 87,415 buildings in packs 6214–6224 (0.7 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Towers that catch the wind, and a lot of old stones in the sand

[Ten squares](heritage-9zzt-barjeel.json) cover the ground round Umm an-Nar, Shimal, Ed-Dur, Wadi Al Helo, Sir Bu Nair, the Sabkha, Jazirat al-Hamra, Dibba Al-Hisn, Al Bidya and Julfar. They hold 62,334 buildings in packs 6225–6236 (0.5 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## A door without a wall, a well with a god in, and a lot of people under lumps

[Five squares](heritage-9zzu-dilmun.json) cover the ground round Khatm al-Melaha, Jabal Al Yamh, the Hawar Islands, Awali and Anthedon. They hold 78,933 buildings in packs 6237–6245 (0.7 MB). Their playgrounds, parking lots, pitches, schoolyards, cemeteries and building uses were added to the tables in the same way as Belgium's.

## Geometry and heights

The bake selects the largest polygon of each parent footprint with an area of at least 36 m². It joins [building parts](https://docs.overturemaps.org/schema/reference/buildings/building_part/) to that parent by Overture ID. Parts must intersect the parent and have a plausible top above their base. Each polygon down to 0.1 m² can supply a separate volume, including a narrow mast. A reported parent height takes precedence if the parts provide only floor counts or describe a lower annex.

The default approximation uses an area-preserving rectangle aligned to the polygon's minimum rotated envelope. The centre uses the polygon centroid or an interior point for concave shapes and courtyards. This approximation loses irregular edges and can introduce gaps or overlaps. A part's height is its top above grade. Its base comes from its minimum height or floor. Floors use 3.6 m per storey, calibrated for estimated sections when a measured section in the same building has as many or more storeys. If ground-level parts cover less than 85% of the parent, a low podium fills the footprint. If every part is raised, the podium reaches the lowest mapped base.

The bake produces 972,202 part volumes plus inferred podiums across the 2,314 pinned windows (67,481,585 buildings). Buildings without usable parts use the parent height, floor count, national or regional height dataset (PLATEAU, 3DBAG, IGN BD TOPO or CNBH-10m), Google's map, local raster estimate or default in that order. The bake rejects heights outside (0, 900] m. The [data credits](../../README.md#present-day-metro-buildings) describe the inputs and licence.

| Height source | Volumes |
| --- | ---: |
| Reported parent height | 13,830,965 |
| Parent floor count | 3,222,057 |
| MLIT Project PLATEAU LOD1 (`plateau_lod1`) | 1,996,805 |
| Netherlands 3DBAG v20250903 (`bag3d_2025`) | 620,305 |
| France IGN BD TOPO v3.4 (`ign_bdtopo`) | 990,220 |
| China CNBH-10m v1 (`cnbh_10m`) | 2,741,380 |
| Google's 2023 map over the footprint (`open_buildings_2023`) | 28,112,676 |
| 2018 GHS-BUILT-H cell mean (`ghsl_2018`) | 15,920,292 |
| 12 m fallback (`default`) | 147,982 |
| Reported part height (`part_height`) | 380,987 |
| Part floor count (`part_floors`) | 591,215 |
| Inferred podium (`podium`) | 64,448 |
| **Total** | **68,619,332** |

The game streams these volumes only at Present. Taller parts can replace lower mapped skyline roofs. Dated OHM buildings and named landmarks retain priority. The CN Tower and SkyDome have dedicated models, so the bake omits both Overture IDs. Placement checks for terrain, water and other reservations can reduce the visible count.

### National and regional heights

Four ODbL-compatible national and regional datasets fill height gaps ahead of Google's 2023 map and GHS-BUILT-H R2023A across the 1,984 baseline windows (`ghsl_2018` fell from 20,459,484 to 14,362,667 in those windows, −29.8%, and from 22,017,109 to 15,920,292 across all 2,314 pinned windows):

| Provider | Source and licence | Windows | Volumes | GHSL in those windows |
| --- | --- | ---: | ---: | --- |
| [`heights_plateau.py`](../../../tools/bakers/heights_plateau.py) | MLIT Project PLATEAU LOD1 (`plateau_lod1`, CC BY 4.0) | 35 | 1,996,805 | 2,509,877 → 513,073 (−79.6%) |
| [`heights_3dbag.py`](../../../tools/bakers/heights_3dbag.py) | 3DBAG v20250903, TU Delft & 3DGI (`bag3d_2025`, CC BY 4.0) | 32 | 620,305 | 701,674 → 81,813 (−88.3%) |
| [`heights_ign.py`](../../../tools/bakers/heights_ign.py) | IGN BD TOPO v3.4, 2025-03-15 (`ign_bdtopo`, Etalab Licence Ouverte 2.0) | 60 | 990,220 | 1,232,611 → 242,956 (−80.3%) |
| [`heights_cnbh.py`](../../../tools/bakers/heights_cnbh.py) | CNBH-10m v1, Wu et al. 2023, ESSD, Zenodo 7923866 (`cnbh_10m`, CC BY 4.0) | 142 | 2,741,380 | 2,871,591 → 381,178 (−86.7%) |

Checked against Overture's recorded heights on four pilot windows, median absolute error dropped from 8.17 m to 0.00 m on `tokyo-1` (MAE 9.66 → 0.47 m, 92.6% matched), from 2.82 m to 0.60 m on `district-amsterdam` (MAE 3.70 → 1.00 m, 98.2% matched), from 6.39 m to 2.77 m on `paris-1` (MAE 8.65 → 4.53 m, 83.0% matched; 40+ m 60.52 → 3.03 m), and from 31.14 m to 16.31 m on `shanghai-1` (MAE 61.92 → 54.59 m, 96.1% matched; 12–20 m 18.97 → 4.52 m). On border windows reaching both China and southern Asia, `cnbh_10m` outranks `open_buildings_2023`, shifting 251,062 volumes from Google's map.

Polygon matching in `heights_plateau.py`, `heights_3dbag.py` and `heights_ign.py` repairs invalid rings with `make_valid` and retries intersection areas on a 0.01 m grid if GEOS reports a topology error. To patch covered windows in place without renumbering packs, pass `--patch --national` (optionally filtered with `--providers`, `--windows` and `--skip-done`) to `bake_metro_buildings.py`.

### Google's heights

Google's [Open Buildings 2.5D Temporal map](https://sites.research.google/gr/open-buildings/temporal) ([Sirko et al. 2023](https://arxiv.org/abs/2310.11622), CC BY 4.0 or ODbL 1.0) gives a height and a building presence for 2023 across Africa, southern Asia and Latin America. It reaches 795 of the 2,314 windows. [The reader](../../../tools/bakers/open_buildings.py) takes its 2 m overview over each footprint, weighting each pixel's height by its presence, because mapped outlines can stand a few metres off the imagery.

We checked it on 604,521 buildings with a recorded height or floor count, in 100 of the windows on 2026-12-22. Taking at most 3,000 buildings from each window, the typical (median) miss falls from 5.5 m with the raster to 2.3 m with these rules. It falls in 78 of the 80 windows with at least 100 such buildings.

| Recorded height | Buildings | Recorded | Raster | Google's map |
| --- | ---: | ---: | ---: | ---: |
| Up to 5 m | 38,802 | 3.6 m | 9.3 m | 4.8 m |
| 5–12 m | 56,638 | 7.2 m | 12.2 m | 7.1 m |
| 12–20 m | 21,504 | 14.4 m | 14.6 m | 11.3 m |
| 20–40 m | 13,741 | 28.0 m | 17.1 m | 21.5 m |
| Over 40 m | 7,814 | 57.6 m | 20.2 m | 51.1 m |

The heights are medians. Mid-rise blocks of 12–20 m are the one band where the raster did better.

Three rules handle what the map cannot tell:

- An estimate is at least one storey (3.6 m). Under 2 m, the map saw no building. A footprint below 250 m² is then one storey, as nearly all such buildings with a recorded height are. A larger one is usually newer than the map and falls back to the raster.
- An estimate is at most four times the footprint's narrow side, or three times where that side is under 8 m. The map blurs towers over their low neighbours, which would otherwise stand as needles.
- The map stops at 100 m. Taller towers need a recorded height.

Outside those national datasets and Google's map, unrecorded buildings keep the raster's neighbourhood mean.

## Large footprints beside streets

The [fitter](../../../tools/bakers/metro_wings.py) checks single building rectangles of at least 2,500 m² against [modern streets](../../roads/modern/). It uses the same flat-ended strips and widths as the game. Paths, bridges and tunnels leave the ground open. Surveyed parts, podiums and dedicated models keep their existing geometry. Two reviewed Victoria Basin sites retain their 31 hand-checked wings.

The bake tries a new fit when the rectangle covers at least 0.5 m² of street outside the actual footprint. It leaves the original record alone if the street itself takes up more than 5% of the source area. It fits up to 12 rectangular wings inside the remaining polygon, preserving holes. Each wing inherits the original height and source. The packed sections must cover at least 60% of the original area, remain inside its outline and clear the streets after rounding. Narrow projections may be omitted.

Across the 1,182 windows, the audit records 303,166 eligible rectangles and 112,317 street conflicts. The bake replaces 85,163 conflicting rectangles with 398,159 wings. The other 27,154 keep their original placement checks. These are geometry counts. Water, named models and overlapping surveys still affect what appears on screen.

## Reproduce

Run from the repository root with a writable cache outside the checkout. Start with the [pinned modern packs](../../modern/) for the streets and piers. If you have already rebuilt streets locally, keep those packs and skip the modern fetch. Fetching again would overwrite them. The survey bundle test also checks the OpenHistoricalMap polygon shards.

```sh
python3 packaging/fetch_modern.py crates/timefly/assets
python3 packaging/fetch_historical.py crates/timefly/assets --with-inputs
uv run --script tools/bakers/bake_metro_buildings.py /tmp/timefly-metro-cache --jobs 3
python3 packaging/check_survey_bundles.py crates/timefly/assets --remote-osm
python3 packaging/fetch_modern.py crates/timefly/assets --write-pins
(cd tools/bake && uv run --locked pytest -q ../../tools/bakers/test_metro_buildings.py ../../tools/bakers/test_modern_roads.py ../../packaging/test_survey_bundles.py)
```

Follow the [modern publication steps](../../modern/README.md#updating-the-data) to ship the new packs.

The cache stores compressed source windows keyed by route, bounds and data releases. A full rebuild downloads only intersecting Parquet row groups and raster windows. Use `--discard-inputs` to release each window’s inputs after processing on a small disk. The tests decode every shipped frame and check every surveyed city, district centre and outer kilometre on both district axes.

## Bundle format

The [index](index.json) lists one envelope per numbered [pack](../../modern/). All values use little-endian byte order. A TMB2 pack starts with the four ASCII magic bytes, a u32 frame count (1–32) and one u32 byte length per frame. Each frame has four signed i32 coordinates (west, south, east, north in 10⁻⁷ degrees), then two f64 years (inclusive start, exclusive end). Bounds include each rectangle's reach.

[`windows.bin`](windows.bin) lists the survey's windows themselves, four such coordinates each, for what must know where the survey ends. Run `python3 tools/bakers/bake_survey_windows.py` after adding or changing a window. A test fails until then.

After that 32-byte header, a Zstandard stream holds up to 512 spatially sorted records. Each logical record has i32 longitude and latitude (10⁻⁷ degrees), u16 half-length and half-width (decimetres), u16 bearing clockwise from true north along the long axis (tenths of a degree modulo 180°), u16 top and u16 base (decimetres). The high bit of the base marks a part or inferred podium. Coordinates are absolute in the first row and differences thereafter. The stream groups all first bytes together, then all second bytes and so on through byte 18. Each frame decodes independently.

## Playgrounds

[playgrounds.bin](https://github.com/adsouza/time-fly-data/blob/main/tables/buildings/modern/playgrounds.bin) holds 94,331 mapped playgrounds inside the windows above. They come from the OpenStreetMap `leisure=playground` areas that the Overture `2026-11-18.0` base theme carries as land use of class `playground`. The map data is © [OpenStreetMap](https://www.openstreetmap.org/copyright) contributors, available under [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/). Each area becomes one rectangle. The bake takes its minimum rotated rectangle and shrinks it until 90% lies inside the area. Where even half its size doesn't fit, as over a ring round a building, it takes the largest rectangle one of the area's quarters holds. It drops areas under 60 m² or narrower than 5 m and caps each half at 60 m. Only areas whose centres fall inside a window are kept, and point-only playgrounds are left out. The game draws them at the Present stop, where it streams these windows' buildings. [The bake script](../../../tools/bakers/bake_metro_playgrounds.py) documents the file layout.

[grounds.bin](https://github.com/adsouza/time-fly-data/blob/main/tables/buildings/modern/grounds.bin) holds 358,540 rectangles of mapped parking lots, sports pitches and schoolyards inside the same windows. They come from the Overture `2026-11-18.0` base theme: infrastructure of class `parking` (OpenStreetMap `amenity=parking` areas) and land use of class `pitch` and `schoolyard`. The map data is © [OpenStreetMap](https://www.openstreetmap.org/copyright) contributors, available under [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/). Each area becomes up to three rectangles, so an L-shaped lot is two. The bake fits the area's minimum rotated rectangle and shrinks it until 90% lies inside, then fits the largest piece left while it holds a fifth of the area. A piece whose rectangle's middle lies outside it is cut into quarters first, at most twice an area, and an area mapped twice counts once. It drops lots under 1,000 m² (about forty cars), pitches under 500 m² (a single tennis court) and schoolyards under 300 m². Of 963,816 areas in the windows before the metro downtowns, that leaves 151,127 parking lot, 121,153 pitch and 889 schoolyard rectangles before the two steps below. The game paints them at the Present stop as asphalt, mown turf with a white line, and concrete. [The bake script](../../../tools/bakers/bake_metro_grounds.py) documents the file layout.

### New York's sprinklers

[spray_showers.bin](spray_showers.bin) holds 1,099 places in New York where a playground has a sprinkler, 8 KB. They come from the 1,137 [spray showers](https://data.cityofnewyork.us/d/ckaz-6gaa) that NYC Parks lists on [NYC Open Data](https://opendata.cityofnewyork.us), read on 2026-12-28. The game puts one in each mapped playground at the Present stop that has a shower inside it or within 12 m. The [bake](../../../tools/bakers/bake_spray_showers.py) documents the file layout.

## Shopping streets

[shop_streets.bin](https://github.com/adsouza/time-fly-data/blob/main/tables/buildings/modern/shop_streets.bin) lists the sides of the surveyed cities' streets that have shops: 885,967 runs, 47,854 km in all, 4.4 MB. Outside Manhattan they come from the 4.9 million shops, restaurants, cafés, bars and banks of the Overture `2026-11-18.0` places theme that stand within 45 m of a street in the [street packs](../../roads/modern/README.md). The bake puts each on the nearest street, on the side it stands. A side counts as lined where enough shops are near, and runs that go straight on join. Its [docstring](../../../tools/bakers/bake_shop_streets.py) gives the method and the file's format.

- **Terms:** the places are from the [Overture Maps Foundation](https://docs.overturemaps.org/attribution/) under [CDLA Permissive 2.0](https://cdla.dev/permissive-2-0/), with Foursquare's (© 2024 Foursquare Labs, Inc.) under [Apache 2.0](https://www.apache.org/licenses/LICENSE-2.0) and AllThePlaces' under CC0. The streets are © [OpenStreetMap](https://www.openstreetmap.org/copyright) contributors, so the table is available under [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/).
- **How well it does:** held against Manhattan's own records, the method finds 64% of the length with shops, and 41% of what it finds is in them.
- **Where it is thin:** Overture knows 11.7 shops for every 1,000 people in Paris and 1.3 in Cairo. Of the 7,970 squares of 0.1° with surveyed streets, 3,434 count as well known: the nearest city has at least 3.5 shops for every 1,000 people ([GHSL](../../culture/cities/ghsl_people.json)), and shops line at least 0.6% of the street sides in and round the square. In the others, as in China, India, Egypt, Iran and Nigeria, the game also guesses from the width of a street on the walls the table leaves bare. It guesses everywhere before the 1974 stop.

The game puts shops on the walls beside these runs, and on no other wall in a well-known square. Today's shops stand for those of 1974 and 1991 too.

### Manhattan

[manhattan_shops.bin](manhattan_shops.bin) lists the sides of Manhattan's streets that have shops: 9,341 runs, 268 km in all, 75 KB. They come from three tables of [NYC Open Data](https://opendata.cityofnewyork.us), read on 2026-12-27: the 26,510 storefronts that owners [registered for 2025](https://data.cityofnewyork.us/d/92iy-9c3n) (Local Law 157 of 2019), the 16,071 tax lots with retail floor area in [PLUTO](https://data.cityofnewyork.us/d/64uk-42ks), and the [street centrelines](https://data.cityofnewyork.us/d/inkn-q76z). The [bake](../../../tools/bakers/bake_manhattan_shops.py) lays each lot's front along the street its address names and joins the fronts that touch. A registered shop on another street than its lot's address, as round a corner, gets 10 m. Its docstring gives the file's format.

These runs take the place of Overture's in the world table. The city's present shopping streets date from its zoning of 1961; which of today's shops stood in 1974 isn't recorded, so the runs are the same at each stop. Registered but vacant shops count, as their fronts are still there.

## Cemeteries and parks

[cemeteries.bin](https://github.com/adsouza/time-fly-data/blob/main/tables/buildings/modern/cemeteries.bin) holds 32,601 rectangles covering about 15,500 mapped cemeteries inside the same windows. [building_uses.bin](https://github.com/adsouza/time-fly-data/blob/main/tables/buildings/modern/building_uses.bin) names 742,240 surveyed buildings and parts that stand in a cemetery, a park, a hospital's or a school's grounds, or are mapped places of worship, emergency stations or municipal water towers: 66,492 tombs, 80,901 park buildings, 132,747 hospital buildings (576 of them with a helicopter pad on the roof), 59,676 churches, 20,107 mosques, 11,211 temples, 1,467 synagogues, 2,789 fire stations, 654 police stations, 2,073 municipal water towers, 24,831 parts of the 3,521 churches that are mapped in parts, and 338,716 school buildings (107,370 of them a school's main building). The cemeteries, parks and hospitals come from the Overture `2026-11-18.0` base theme's land use of class `cemetery`, `grave_yard`, `park` and `hospital` (OpenStreetMap `landuse=cemetery`, `amenity=grave_yard`, `leisure=park` and `amenity=hospital`), and its infrastructure of class `helipad` and `heliport` for the pads. The places of worship, fire/police stations and water towers are added by [the civic bake script](../../../tools/bakers/bake_metro_civic.py) from Overture's `buildings/building` (`church`, `cathedral`, `chapel`, `mosque`, `temple`, `shrine`, `synagogue`, `fire_station`, and generic `subtype=religious` disambiguated by nearby worship POIs or region), `places/place` (`police_station`, `fire_station`, and worship categories with confidence ≥ 0.7), and `base/infrastructure` (`water_tower`). The schools are added by [the school bake script](../../../tools/bakers/bake_metro_schools.py) from the same release's land use of class `school` (OpenStreetMap `amenity=school`) and buildings of class `school` (`building=school`). The parts of churches are added by [the church bake script](../../../tools/bakers/bake_metro_church_parts.py) from the same release's `buildings/building` and `buildings/building_part`, each as walls, a gabled hall, a tower, a spire or a dome by its mapped `roof:shape`. Where none is mapped, a thin part is a spire, a wide one on the ground has a gable, and any other a flat top: those gables are guesses, and so is the stone that every church's parts are drawn in. The map data is © [OpenStreetMap](https://www.openstreetmap.org/copyright) contributors, available under [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/).

The surveys carry no building use, and most small footprints have no mapped height, so a cemetery's mausoleums took their neighbourhood's GHS-BUILT-H mean and drew as blocks of flats. Each cemetery of at least 600 m² becomes up to eight rectangles, fitted as the grounds are, each half up to 650 m. A piece that no rectangle fits, such as the ring a large cemetery's first rectangle leaves, is cut in four and its quarters fitted instead. The game paints them at the 1929, 1950, 1991 and Present stops as lawn in rows of headstones (the maps carry no founding year; at the past stops only the ground and its trees, not the tombs), and keeps 60% of their land's trees whatever the land's clearing. A building row whose centre lies in a cemetery is a tomb up to 300 m² and a park building above that, such as a chapel or a gatehouse. In a park of at least 2 ha, a footprint up to 2,000 m² is a park building. A "park" whose buildings cover more than 4% of it is a built-up quarter mapped as one, and its buildings keep their look. Tombs draw as temple-front mausoleums of pale stone, 2.5–6 m tall. Park buildings draw as plain pavilions under a hipped roof, 4–9 m tall. A building in a hospital's grounds keeps its shape and height in a pale render; where a mapped helipad lies inside a hospital building's footprint, a pad stands on its roof. A row in both a cemetery and a hospital's grounds is a tomb, and one in both a hospital's grounds and a park is a hospital building. A building of at least 120 m² in a school's grounds, or one mapped as a school outside any, keeps its shape and height, with its country's walls and a broad bank of windows to each classroom; the bulkiest of each school has the entrance. The maps don't say how a school looks, so the windows and the entrance are the game's guess. Every other use but a park building's wins over a school's. Each row is found by its centre exactly as its pack holds it, so a re-baked pack needs a re-baked table. [The bake script](../../../tools/bakers/bake_metro_cemeteries.py) documents both layouts.

Parking lots in city centres are plazas instead of asphalt (about 68,000 rectangles of kind 6 in [grounds.bin](https://github.com/adsouza/time-fly-data/blob/main/tables/buildings/modern/grounds.bin)). Tony ruled on 2026-12-18 that the game should not depict infrastructure dedicated to private cars, keeping what the suburbs have but using plazas over parking lots in city cores. On 2026-12-22 the rule was widened to small centres such as Kitchener's. A lot is in a city centre when the surveyed buildings within 250 m of its centre hold a floor area ratio of at least 2 (their volume over 3.2 m a storey, divided by the circle's area), or of at least 0.4 within 1 km of the point OpenStreetMap gives a city or 500 m of a town's. Measured places: downtown Houston 12.1, the Galleria 4.4, Midtown Manhattan 17.4, the City of London 10.0, central Paris 3.2, Shinjuku 3.1, downtown Kitchener 2.3, uptown Waterloo 0.8, a mall north of Waterloo 0.5, and the unsurveyed suburbs 0. Lots in centres go down to 500 m², fitted with up to four rectangles, as grass shows where one is missing. The game paves a plaza with stone slabs in a warm grey and a few planting beds, stands trees in planters with benches beside them, and puts a fountain in the middle of a large one. [The plaza script](../../../tools/bakers/bake_metro_plazas.py) rewrites the table after the grounds bake.

10,185 of the pitches in [grounds.bin](https://github.com/adsouza/time-fly-data/blob/main/tables/buildings/modern/grounds.bin) are ball fields (kinds 7–10): those OpenStreetMap tags as baseball or softball. The kind names the corner of the rectangle home plate stands in, read from the field's shape: the outfield fence cuts off the corner opposite home. For the 956 mapped as a square or as the infield alone, home is the corner whose batter looks nearest east-north-east, as the rules of baseball recommend. The game paints the infield's clay, the grass square inside the base paths, the foul lines, the bases and the mound, to the rules' measures: 90 feet between bases on a field at least 70 m across, 60 feet on a smaller one. [The ball field script](../../../tools/bakers/bake_metro_ballfields.py) rewrites the table after the grounds bake.

59,015 of the pitches in [grounds.bin](https://github.com/adsouza/time-fly-data/blob/main/tables/buildings/modern/grounds.bin) are soccer fields and 1,736 are cricket grounds (kinds 11 and 12), by OpenStreetMap's `sport` tag. The game paints each sport's lines, turned and sized to the mapped outline. A soccer field of at least 90 by 45 m has the full measures of the Laws of the Game, a smaller one has them scaled down, and one too small for penalty areas has futsal's. A cricket ground is the oval in its rectangle, with its boundary, its creases and, on the largest, the inner ring. Hardly any ground has its pitch mapped too, so the game lays the pitch from north to south through the middle, as the rules of play advise. 402 of the cricket grounds are pitches mapped alone. Soccer fields are kept from 250 m², smaller than the other pitches. A pitch tagged with several sports keeps its basketball courts or ball field if it has them. The 43,016 plain rectangles left are other sports' pitches and those with no tag. [The field script](../../../tools/bakers/bake_metro_fields.py) rewrites the table after the ball field and court bakes.

[courts.bin](https://github.com/adsouza/time-fly-data/blob/main/tables/buildings/modern/courts.bin) holds the tennis, basketball and handball courts inside the same windows: 75,166 blocks of courts side by side, from 105,694 pitches OpenStreetMap tags as `tennis`, `basketball`, `american_handball` or `handball` (land use of class `pitch` in the Overture `2026-11-18.0` base theme, © [OpenStreetMap](https://www.openstreetmap.org/copyright) contributors, [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/)). They hold 66,718 tennis courts, 46,088 basketball courts and 7,726 half courts, 2,274 one-wall handball courts and 966 of team handball. A pitch is one court or a grid of them, whichever comes nearest the game's own size. Courts indoors, on a roof or under cover are left out. The colours follow the mapped surface where there is one; elsewhere they are the country's custom for clay, or drawn by lot for each place. The bake takes these pitches' lawns out of grounds.bin (34,405 rectangles). At the Present stop the game paints each court with its lines and stands nets, hoops and handball walls on it. A tennis court has a fence round it, and the others where the map says so. [The bake script](../../../tools/bakers/bake_metro_courts.py) documents the file layout and the rules, and runs after the grounds bake.

### Public pools

[pools.bin](pools.bin) holds the open-air public swimming pools in the same windows: 3,919 pools and 820 paddling pools, 67 KB. They come from the 281,178 `leisure=swimming_pool` areas of the Overture `2026-11-18.0` base theme. The map data is © [OpenStreetMap](https://www.openstreetmap.org/copyright) contributors, available under [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/). Nearly all mapped pools lie behind houses. The bake keeps those that the map opens to the public and those in parks, sports grounds and water parks. Away from homes, hotels and schools it also keeps pools of 300 m² that are mapped for swimming, and any of 500 m². It leaves out pools that are private, indoors, on roofs or out of use, and those of the modelled landmarks. Each is a rectangle in a deck 2.5 m wide, so a pool of another shape becomes the largest rectangle about its middle that fits. Two cautions: many public pools carry no tag that says so, so some are missing, and some large unmarked ones may be private. The table has the courts' layout. The game draws the pools at the Present stop. [The bake script](../../../tools/bakers/bake_metro_pools.py) documents the rules.
