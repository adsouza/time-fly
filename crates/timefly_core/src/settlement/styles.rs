//! Which layout [`Style`] a culture builds in (the styles the owner approved on 2026-12-03).
//!
//! Each civilization in the shipped chronology that the archaeology ties to a style names it
//! here; the rest, and places no civilization covers, fall to [`Style::Plain`], which the
//! coverage tests refuse for any listed city. Camps take their own shapes whatever the culture.
//! The references:
//!
//! - **Packed:** Jericho's and Tell Qaramel's clustered houses; Çatalhöyük's houses entered from
//!   the roof, wall to wall (Hodder 2006); the Kura–Araxes villages of clustered houses; the
//!   Minoan towns' agglutinated blocks (Gournia); the Greek villages after the Mycenaeans,
//!   stone houses packed along lanes (Zagora on Andros, Emporio on Chios); the Ancestral
//!   Puebloan room blocks and the later pueblos after 1300 (Cordell & McBrinn 2012).
//! - **Longhouses:** the Linear Pottery houses, 20–40 m long and parallel (Bickle & Whittle
//!   2013); Bell Beaker, Hallstatt and La Tène farmsteads; Frankish and Viking halls; the
//!   Haida and Makah plank houses in rows along the beach; the Iroquoian, Lenape and Powhatan
//!   bark longhouses and the Guaraní longhouses (Snow 1994; [`super::contact`]).
//! - **Ring:** Trypillia's concentric rings round an empty centre (Müller et al. 2016); the
//!   Central Cattle Pattern of Bantu, Schroda and Toutswe homesteads (Huffman 2001); Valdivia,
//!   Saladoid and Marajoara villages round a plaza; Mutapa's Zimbabwe-tradition homesteads
//!   (Beach 1980); Yangshao's Banpo and Jiangzhai round a
//!   central open space; Poverty Point's concentric ridges; Yayoi's ditched ring villages.
//! - **Tell:** the mud-brick towns of Mesopotamia, the Levant, Anatolia and Iran, built over
//!   their own ruins along crooked lanes round a temple or citadel (Ur, Nippur, Hattusa); the
//!   Egyptian and Nubian towns; the Indus towns before the planned grids (Kot Diji); the Gulf,
//!   Arabian, Ethiopian and Saharan towns; Jenne-jeno and the Sahel towns; the Persian and
//!   Central Asian towns, the early Islamic towns and the Swahili stone towns, the Mauryan and
//!   Gupta towns; the Sahel's later towns of Mali, Songhai, the Bamana, Bornu and the Hausa
//!   (Timbuktu, Kano), and Makuria's and the Funj's Nubian towns. Medinas and the Islamic town
//!   come later with their own style.
//! - **Hippodamian:** the planned Greek towns, Miletus rebuilt on Hippodamus's plan after 479
//!   BCE, Priene and Olynthus (Hoepfner & Schwandner 1994); Carthage's grid on the Byrsa slope;
//!   the Etruscan grid at Marzabotto.
//! - **Castrum:** the Roman camp town, two main streets (cardo and decumanus) crossing at the
//!   forum in square blocks (Timgad, Silchester, Aosta).
//! - **Wards:** the walled ward (fang/li) cities, square to the compass with the palace to the
//!   north (Erlitou's walled palace, Zhou ritual plans, Han and Tang Chang'an), with Gyeongju
//!   and Angkor Thom laid the same way; the walled cities of the Yuan, Ming, Qing and Republican
//!   China (Dadu and Beijing; Steinhardt 1990), Heian-kyō, Goryeo's Gaegyeong and Joseon's
//!   Hanyang.
//! - **Plaza:** the Mesoamerican centres, a plaza with a temple pyramid and house lots round it
//!   (La Venta, Monte Albán, Tikal, Teotihuacan, Tula); the Andean platform mounds and sunken
//!   plazas from Caral to Chavín, Moche, Tiwanaku and Chan Chan; the Adena, Hopewell and
//!   Mississippian mounds round a plaza (Cahokia), and the Hohokam platform mounds; the
//!   Postclassic Maya (Mayapán) and the Aztecs (Tenochtitlan).
//! - **Medieval:** the street villages (Strassendorf) and green villages (Angerdorf) of
//!   medieval Europe, and the planned market towns of burgage plots, long and narrow, on their
//!   streets, a market place and church off the main street (Beresford 1967; Slater 1981).
//!   All of Europe after Rome fell ([`REGION_ERA_STYLES`]).
//! - **Colonial:** the grid on the compass round a central square of the Spanish colonial towns
//!   (the Laws of the Indies, 1573), the American township grid towns round a courthouse
//!   square (and the Thirteen Colonies' towns before them), and the Australian survey towns:
//!   lots with detached gabled houses set back from wide streets.
//! - **Modern:** the industrial and modern city's dense blocks, three to six storeys wall to
//!   wall along the streets (Haussmann's Paris, Cerdà's Barcelona, the Manhattan grid), in
//!   market towns and towns.
//! - **Medina:** the Islamic town of courtyard houses on narrow lanes and cul-de-sacs round the
//!   congregational mosque (Bianca 2000; Hakim 1986): the Muslims' Arabia, the Swahili stone
//!   towns, and the lands of the conquests after them ([`REGION_ERA_STYLES`]); Al-Andalus
//!   (Córdoba, Seville) and the Delhi Sultanate's and the Mughals' towns (Shahjahanabad's
//!   mohallas).
//! - **Spheres:** the Diquís villages of southern Costa Rica, round houses round a plaza with
//!   stone spheres of up to 2.57 m set in lines across it, as at Finca 6 and Palmar Sur
//!   (Lothrop 1963; Quilter & Hoopes 2003). Gran Coclé's villages round their plazas (El Caño,
//!   Sitio Conte: Cooke 2005) are rings without the spheres.
//! - **Terraces:** the Tairona towns of the Sierra Nevada de Santa Marta, round houses on
//!   terraces walled in stone along the slopes, joined by stone paths and stairs (Ciudad
//!   Perdida, Pueblito: Reichel-Dolmatoff 1951; Oyuela-Caycedo 1986).
//! - **Malagasy:** gabled houses on their own plots along lanes, in the highlands all turned
//!   north–south with the door to the west (Kus & Raharijaona 2000; Acquier 1997), all of
//!   Madagascar's sites ([`REGION_ERA_STYLES`], [`super::madagascar`]).
//! - **Temple towns:** the Cholas' and Vijayanagara's towns round their temple, rings of car
//!   streets lined with row houses round its court and the axial streets out from its gates
//!   (Madurai, Srirangam, Kanchipuram; Michell 1993; [`super::temple_town`]).

use super::{Style, Tier};
use crate::culture::{Chronology, RegionId, Regions, culture_at};
use crate::deep_time::{YearCe, YearsBp};
use crate::geo::{GeoDir, geo_to_latlon, latlon_to_geo};
use std::cell::RefCell;
use std::collections::HashMap;

/// The cultures with a style of their own, by their chronology names. Only the Indus cities name
/// [`Style::Grid`]: a culture left out has no rule here, and the region's own applies.
pub const CULTURE_STYLES: &[(&str, Style)] = &[
    ("Harappa", Style::Grid),
    ("Jericho", Style::Packed),
    ("Tell Qaramel", Style::Packed),
    ("Göbekli Tepe", Style::Packed),
    ("Çatalhöyük", Style::Packed),
    ("Kura–Araxes", Style::Packed),
    ("Minoans", Style::Packed),
    ("Greek dark age", Style::Packed),
    ("Ancestral Puebloans", Style::Packed),
    ("Linear Pottery", Style::Longhouses),
    ("Bell Beaker", Style::Longhouses),
    ("Celts (Hallstatt)", Style::Longhouses),
    ("La Tène", Style::Longhouses),
    ("Franks", Style::Longhouses),
    ("Carolingians", Style::Longhouses),
    ("Vikings", Style::Longhouses),
    ("Haida", Style::Longhouses),
    ("Makah", Style::Longhouses),
    ("Cucuteni–Trypillia", Style::Ring),
    ("Bantu farmers", Style::Ring),
    ("Schroda", Style::Ring),
    ("Toutswe", Style::Ring),
    ("Valdivia", Style::Ring),
    ("Saladoid", Style::Ring),
    ("Marajoara", Style::Ring),
    ("Yangshao", Style::Ring),
    ("Poverty Point", Style::Ring),
    ("Yayoi", Style::Ring),
    ("Gran Coclé", Style::Ring),
    ("Diquís", Style::Spheres),
    ("Tairona", Style::Terraces),
    ("Ubaid", Style::Tell),
    ("Uruk", Style::Tell),
    ("Sumer", Style::Tell),
    ("Akkadians", Style::Tell),
    ("Assyrians", Style::Tell),
    ("Babylonians", Style::Tell),
    ("Neo-Babylonians", Style::Tell),
    ("Elamites", Style::Tell),
    ("Elam", Style::Tell),
    ("Susa", Style::Tell),
    ("Hurrians", Style::Tell),
    ("Mitanni", Style::Tell),
    ("Canaanites", Style::Tell),
    ("Israel", Style::Tell),
    ("Phoenicians", Style::Tell),
    ("Hattians", Style::Tell),
    ("Hittites", Style::Tell),
    ("Phrygians", Style::Tell),
    ("Urartu", Style::Tell),
    ("Old Kingdom", Style::Tell),
    ("Middle Kingdom", Style::Tell),
    ("New Kingdom", Style::Tell),
    ("Kot Diji", Style::Tell),
    ("Hakra Wares", Style::Tell),
    ("Dilmun", Style::Tell),
    ("Magan", Style::Tell),
    ("Oxus civilization", Style::Tell),
    ("Mycenaeans", Style::Tell),
    ("Saba", Style::Tell),
    ("Nabataeans", Style::Tell),
    ("D'mt", Style::Tell),
    ("Aksum", Style::Tell),
    ("Kerma & Punt", Style::Tell),
    ("Meroë", Style::Tell),
    ("Djenné-Djenno", Style::Tell),
    ("Ghana empire", Style::Tell),
    ("Kanem empire", Style::Tell),
    ("Garamantes", Style::Tell),
    ("Sogdians", Style::Tell),
    ("Kushans", Style::Tell),
    ("Medes", Style::Tell),
    ("Achaemenids", Style::Tell),
    ("Parthians", Style::Tell),
    ("Sassanids", Style::Tell),
    ("Muslims", Style::Medina),
    ("Swahili towns", Style::Medina),
    ("Maurya", Style::Tell),
    ("Gupta", Style::Tell),
    ("Greek classical", Style::Hippodamian),
    ("Carthage", Style::Hippodamian),
    ("Etruscans", Style::Hippodamian),
    ("Roman kingdom", Style::Castrum),
    ("Roman Republic", Style::Castrum),
    ("Roman Empire", Style::Castrum),
    ("Longshan", Style::Wards),
    ("Erlitou", Style::Wards),
    ("Xia", Style::Wards),
    ("Shang", Style::Wards),
    ("Zhou", Style::Wards),
    ("Qin", Style::Wards),
    ("Han", Style::Wards),
    ("Sui", Style::Wards),
    ("Tang", Style::Wards),
    ("Song", Style::Wards),
    ("Three Kingdoms of Korea", Style::Wards),
    ("Khmer Empire", Style::Wards),
    ("Caral", Style::Plaza),
    ("Olmecs", Style::Plaza),
    ("Mayans", Style::Plaza),
    ("Zapotecs", Style::Plaza),
    ("Chavín", Style::Plaza),
    ("Paracas", Style::Plaza),
    ("Nazca", Style::Plaza),
    ("Moche", Style::Plaza),
    ("Teotihuacáns", Style::Plaza),
    ("Wari", Style::Plaza),
    ("Tiwanaku", Style::Plaza),
    ("Sicán", Style::Plaza),
    ("Manteños Guancavilcas", Style::Plaza),
    ("Chimú", Style::Plaza),
    ("Inca", Style::Plaza),
    ("Toltecs", Style::Plaza),
    ("Adena", Style::Plaza),
    ("Hopewell", Style::Plaza),
    ("Hohokam", Style::Plaza),
    ("Mississippian", Style::Plaza),
    // The later centuries (2026-12-09).
    ("Mali empire", Style::Tell),
    ("Songhai empire", Style::Tell),
    ("Bamana empire", Style::Tell),
    ("Bornu", Style::Tell),
    ("Hausa kingdoms", Style::Tell),
    ("Makuria", Style::Tell),
    ("Funj sultanate", Style::Tell),
    ("Mutapa", Style::Ring),
    ("Cholas", Style::TempleTown),
    ("Vijayanagara", Style::TempleTown),
    ("Delhi sultanate", Style::Medina),
    ("Mughals", Style::Medina),
    ("Company Raj", Style::Medina),
    ("Roman Africa", Style::Castrum),
    ("Vandals", Style::Castrum),
    ("Byzantine Africa", Style::Castrum),
    ("Roman Cyrenaica", Style::Hippodamian),
    ("Byzantine Cyrenaica", Style::Hippodamian),
    ("Greek Cyrenaica", Style::Hippodamian),
    ("Greek Sicily", Style::Hippodamian),
    ("Corcyra", Style::Hippodamian),
    ("Bosporan Kingdom", Style::Hippodamian),
    ("Lelang Commandery", Style::Wards),
    ("Shu", Style::Wards),
    ("Yuan", Style::Wards),
    ("Ming", Style::Wards),
    ("Qing", Style::Wards),
    ("Republic of China", Style::Wards),
    ("Heian", Style::Wards),
    ("Goryeo", Style::Wards),
    ("Joseon", Style::Wards),
    ("Al-Andalus", Style::Medina),
    ("Almohads", Style::Medina),
    ("Emirate of Granada", Style::Medina),
    // The 1200, 1350 and 1450 CE stops' cultures (2026-12-21) where no region rule speaks:
    // the Islamic dynasties' medinas, Castile's and Aragon's medieval towns, Great Zimbabwe's
    // enclosures and the Jin's walled wards.
    ("Ayyubids", Style::Medina),
    ("Abbasids", Style::Medina),
    ("Ilkhanate", Style::Medina),
    ("Jalayirids", Style::Medina),
    ("Qara Qoyunlu", Style::Medina),
    ("Khwarazmians", Style::Medina),
    ("Timurids", Style::Medina),
    ("Eldiguzids", Style::Medina),
    ("Chobanids", Style::Medina),
    ("Ghurids", Style::Medina),
    ("Kartids", Style::Medina),
    ("Bahmani sultanate", Style::Medina),
    ("Bengal sultanate", Style::Medina),
    ("Marinids", Style::Medina),
    ("Hafsids", Style::Medina),
    ("Zayyanids", Style::Medina),
    ("Kingdom of Castile", Style::Medieval),
    ("Crown of Castile", Style::Medieval),
    ("Crown of Aragon", Style::Medieval),
    ("Kingdom of Valencia", Style::Medieval),
    ("Kingdom of Zimbabwe", Style::Ring),
    ("Jin dynasty", Style::Wards),
    // The 1600 and 1655 CE stops' cultures (2026-12-22) where no region rule speaks: South Asia's
    // sultanates, ports and courts, the Tamil temple towns, southern Afghanistan's medinas, the
    // Sahel's mud-brick towns and the Zimbabwe plateau's enclosures.
    ("Bijapur sultanate", Style::Medina),
    ("Bijapur Carnatic", Style::Medina),
    ("Ahmadnagar sultanate", Style::Medina),
    ("Golconda sultanate", Style::Medina),
    ("Golconda Carnatic", Style::TempleTown),
    ("Carnatic sultanate", Style::TempleTown),
    ("Madurai Nayaks", Style::TempleTown),
    ("Thanjavur Nayaks", Style::TempleTown),
    ("Thanjavur Marathas", Style::TempleTown),
    ("Kingdom of Cochin", Style::Medina),
    ("Zamorins of Calicut", Style::Medina),
    ("Venad", Style::Medina),
    ("Travancore", Style::Medina),
    ("Ahom kingdom", Style::Medina),
    ("Bengal Presidency", Style::Medina),
    ("Eastern Gangas", Style::TempleTown),
    ("Gajapatis", Style::TempleTown),
    ("Gujarat sultanate", Style::Medina),
    ("Malwa sultanate", Style::Medina),
    ("Rajput kingdoms", Style::Medina),
    ("Portuguese Goa", Style::Medina),
    ("Portuguese Bombay", Style::Medina),
    ("British Bombay", Style::Medina),
    ("Mughal Kandahar", Style::Medina),
    ("Safavids", Style::Medina),
    ("Safavid Kandahar", Style::Medina),
    ("Durrani empire", Style::Medina),
    ("Emirate of Afghanistan", Style::Medina),
    ("Pashalik of Timbuktu", Style::Tell),
    ("Aïr sultanate", Style::Tell),
    ("Darfur sultanate", Style::Tell),
    ("Butua", Style::Ring),
    ("Siraya", Style::Kampong),
    ("Rozvi empire", Style::Ring),
    // The 1728 CE stop's cultures (2026-12-22) where no region rule speaks.
    ("Asaf Jahis", Style::Medina),
    ("Awadh", Style::Medina),
    ("Nawabs of Bengal", Style::Medina),
    ("Keladi Nayaks", Style::TempleTown),
    ("Manipur", Style::Medina),
    ("Kingdom of Kutch", Style::Medina),
    ("French Pondicherry", Style::Medina),
    ("Danish Tranquebar", Style::TempleTown),
    ("Hotaks", Style::Medina),
    ("Abdalis", Style::Medina),
    ("Futa Jallon", Style::Tell),
    ("Pueblo peoples", Style::Packed),
    ("Thirteen Colonies", Style::Colonial),
    // Cape Town, Stellenbosch and Graaff-Reinet: gabled Cape Dutch houses on lots along
    // grid streets round the church (Fransen & Cook 1980).
    ("Cape Colony", Style::Colonial),
    ("Postclassic Maya", Style::Plaza),
    ("Aztecs", Style::Plaza),
    ("Nahua towns", Style::Plaza),
    ("Highland Maya", Style::Plaza),
    ("Totonacs", Style::Plaza),
    ("Purépecha kingdom", Style::Plaza),
    ("Mixtec lordships", Style::Plaza),
    ("Caddo", Style::Plaza),
    ("Wendat", Style::Stockade),
    ("Virginia Algonquians", Style::Longhouses),
    ("Coast Salish", Style::Longhouses),
    ("Guaraní", Style::Longhouses),
    ("Kalinago", Style::Ring),
    ("Muisca", Style::Ring),
    ("Upper Xingu villages", Style::Ring),
    ("Plains peoples", Style::Ring),
];

/// When towns where the style rules make modern take [`Style::Metro`] (years before present):
/// 1970, when towers and car suburbs had spread from North America to most of the world's
/// towns (Jackson 1985; Gottmann 1961).
pub const METRO_FROM: YearsBp = YearsBp(56.0);

/// Regions whose later eras build in one style, whatever culture the chronology gives (it
/// leaves most of these spans closed, or open under an ancient name): from the age given
/// (years before present) onward, a site in the region takes the style, or only a market
/// town or town where the rule says so. The smallest containing region with a rule for the
/// age and tier wins, and the first such rule in the table, latest first:
///
/// - **Metro** towns from 1970: low blocks of shops and flats at the centre, suburbs round
///   them, wherever towns were modern by then; a recorded city's towers are its own
///   ([`super::city`]).
/// - **Modern** towns of dense blocks: Europe and the North American east and river valleys from
///   1850 (brick row houses filled Boston, New York, Philadelphia, Baltimore and the river
///   towns by then; Jackson 1985), the North American West, Australia and New Zealand from
///   1880, and elsewhere as each region's towns were rebuilt (the owner, 2026-12-17: the 1950
///   stop asked for a year per region, not one switch): the Soviet lands, the Southern Cone and
///   Southern Africa from 1935 (the five-year plans' towns; the interwar industry of Buenos
///   Aires, Santiago and the Rand), Anatolia and Persia from 1940 (the republican and Pahlavi
///   town plans of the 1930s), Mexico, Central America and the Andes from 1945 (import-
///   substituting industry), Japan from 1955 (the housing corporation's first concrete flats:
///   the burned cities were first rebuilt in timber), the Near East, the Maghreb and the
///   Caribbean from 1955, China, Korea, India and Southeast Asia from 1960
///   (the first plans' blocks and post-independence building), Arabia, Africa south of the
///   Sahara and the Pacific islands from 1965 (oil-era and independence-era towns).
/// - **Colonial** grids round a square: the Spanish Americas from 1521 (the Laws of the Indies
///   codified their plan), Panama from 1519, the Río de la Plata from Asunción (1537) and the
///   Sierra Nevada de Santa Marta from the Tairona's conquest (about 1600),
///   Australia from 1788, New Zealand from 1840, North America from the Land Ordinance's survey (1785).
/// - **Medieval** Europe from Rome's fall (476 CE).
/// - **Medinas** from the Islamic conquests: Arabia 632, the Levant 636, Mesopotamia 637,
///   Egypt 641, Persia 651, Kairouan 670, Transoxiana 712, Anatolia after Manzikert 1071, and
///   Al-Andalus from 711 until Seville fell (1248), medieval after that, but Granada's medina
///   to 1492 ([`PLACE_STYLES`]).
/// - **Wards** in China from the Song (960) until the modern blocks: Yuan Dadu, Ming and Qing
///   Beijing, Xi'an and the provincial capitals kept the walled, compass-square plan with the
///   palace or yamen to the north (the Yuan, Ming and Qing rows are wards too).
/// - **Malagasy** in Madagascar at every date, its towns too: the island never built courtyard
///   blocks or the modern blocks' terraces, and its towns are still mostly brick and timber
///   houses on their own plots (the owner's ruling, 2026-12-16; [`super::madagascar`]).
pub const REGION_ERA_STYLES: &[(&str, YearsBp, bool, Style)] = &[
    ("al-andalus", METRO_FROM, true, Style::Metro),
    ("frangistan", METRO_FROM, true, Style::Metro),
    ("italy", METRO_FROM, true, Style::Metro),
    ("north-america", METRO_FROM, true, Style::Metro),
    ("mississippi", METRO_FROM, true, Style::Metro),
    ("ohio-valley", METRO_FROM, true, Style::Metro),
    ("southwest-us", METRO_FROM, true, Style::Metro),
    ("pacific-northwest", METRO_FROM, true, Style::Metro),
    ("australia", METRO_FROM, true, Style::Metro),
    ("new-zealand", METRO_FROM, true, Style::Metro),
    ("hawaii", METRO_FROM, true, Style::Metro),
    ("oceania", METRO_FROM, true, Style::Metro),
    ("greater-antilles", METRO_FROM, true, Style::Metro),
    ("lesser-antilles", METRO_FROM, true, Style::Metro),
    ("brazil-coast", METRO_FROM, true, Style::Metro),
    ("amazonia-and-caribbean", METRO_FROM, true, Style::Metro),
    ("mesoamerica", METRO_FROM, true, Style::Metro),
    ("central-mexico", METRO_FROM, true, Style::Metro),
    ("andes", METRO_FROM, true, Style::Metro),
    ("arabia", METRO_FROM, true, Style::Metro),
    ("levant", METRO_FROM, true, Style::Metro),
    ("mesopotamia", METRO_FROM, true, Style::Metro),
    ("upper-mesopotamia", METRO_FROM, true, Style::Metro),
    ("egypt", METRO_FROM, true, Style::Metro),
    ("persia", METRO_FROM, true, Style::Metro),
    ("maghreb", METRO_FROM, true, Style::Metro),
    ("central-asia", METRO_FROM, true, Style::Metro),
    ("anatolia", METRO_FROM, true, Style::Metro),
    ("china", METRO_FROM, true, Style::Metro),
    ("taiwan", METRO_FROM, true, Style::Metro),
    ("japan-and-korea", METRO_FROM, true, Style::Metro),
    ("korea", METRO_FROM, true, Style::Metro),
    ("east-africa", METRO_FROM, true, Style::Metro),
    ("swahili-coast", METRO_FROM, true, Style::Metro),
    ("southern-africa", METRO_FROM, true, Style::Metro),
    ("south-africa", METRO_FROM, true, Style::Metro),
    ("natal", METRO_FROM, true, Style::Metro),
    ("zimbabwe", METRO_FROM, true, Style::Metro),
    ("zambia", METRO_FROM, true, Style::Metro),
    ("lourenco-marques", METRO_FROM, true, Style::Metro),
    ("great-lakes", METRO_FROM, true, Style::Metro),
    ("ethiopian-highlands", METRO_FROM, true, Style::Metro),
    ("central-africa", METRO_FROM, true, Style::Metro),
    ("west-africa", METRO_FROM, true, Style::Metro),
    ("sahel", METRO_FROM, true, Style::Metro),
    ("western-sahel", METRO_FROM, true, Style::Metro),
    ("nilo-saharan", METRO_FROM, true, Style::Metro),
    ("steppes", METRO_FROM, true, Style::Metro),
    ("southern-cone", METRO_FROM, true, Style::Metro),
    ("isthmus", METRO_FROM, true, Style::Metro),
    ("sierra-nevada", METRO_FROM, true, Style::Metro),
    ("northern-eurasia", METRO_FROM, true, Style::Metro),
    ("arctic", METRO_FROM, true, Style::Metro),
    ("india", METRO_FROM, true, Style::Metro),
    ("southeast-asia", METRO_FROM, true, Style::Metro),
    ("al-andalus", YearsBp(176.0), true, Style::Modern),
    ("frangistan", YearsBp(176.0), true, Style::Modern),
    // Italy's ports lie past Frangistan's simplified shore, on Italy's own (Livorno, Syracuse).
    ("italy", YearsBp(176.0), true, Style::Modern),
    ("north-america", YearsBp(176.0), true, Style::Modern),
    ("mississippi", YearsBp(176.0), true, Style::Modern),
    ("ohio-valley", YearsBp(176.0), true, Style::Modern),
    ("southwest-us", YearsBp(146.0), true, Style::Modern),
    ("pacific-northwest", YearsBp(146.0), true, Style::Modern),
    ("australia", YearsBp(146.0), true, Style::Modern),
    ("new-zealand", YearsBp(146.0), true, Style::Modern),
    // Honolulu's towns modern from 1920, the other islands' from 1965.
    ("hawaii", YearsBp(106.0), true, Style::Modern),
    ("oceania", YearsBp(61.0), true, Style::Modern),
    // Havana's, Rio's and São Paulo's towns modern from 1920, the rest from 1955.
    ("greater-antilles", YearsBp(106.0), true, Style::Modern),
    ("brazil-coast", YearsBp(106.0), true, Style::Modern),
    ("lesser-antilles", YearsBp(71.0), true, Style::Modern),
    ("amazonia-and-caribbean", YearsBp(71.0), true, Style::Modern),
    ("mesoamerica", YearsBp(81.0), true, Style::Modern),
    ("central-mexico", YearsBp(81.0), true, Style::Modern),
    ("andes", YearsBp(81.0), true, Style::Modern),
    ("arabia", YearsBp(61.0), true, Style::Modern),
    ("levant", YearsBp(71.0), true, Style::Modern),
    ("mesopotamia", YearsBp(71.0), true, Style::Modern),
    ("upper-mesopotamia", YearsBp(71.0), true, Style::Modern),
    ("egypt", YearsBp(71.0), true, Style::Modern),
    ("persia", YearsBp(86.0), true, Style::Modern),
    ("maghreb", YearsBp(71.0), true, Style::Modern),
    ("central-asia", YearsBp(91.0), true, Style::Modern),
    ("anatolia", YearsBp(86.0), true, Style::Modern),
    ("china", YearsBp(66.0), true, Style::Modern),
    ("taiwan", YearsBp(66.0), true, Style::Modern),
    ("japan-and-korea", YearsBp(71.0), true, Style::Modern),
    ("korea", YearsBp(66.0), true, Style::Modern),
    ("east-africa", YearsBp(61.0), true, Style::Modern),
    ("swahili-coast", YearsBp(61.0), true, Style::Modern),
    ("southern-africa", YearsBp(91.0), true, Style::Modern),
    // The colonists' own towns were brick streets on a grid before the rest of the region's:
    // Johannesburg, Harare and Lusaka from the Union and the Rhodesias, Durban from the colony.
    ("south-africa", YearsBp(116.0), true, Style::Modern),
    ("natal", YearsBp(116.0), true, Style::Modern),
    ("natal", YearsBp(183.0), true, Style::Colonial),
    ("zimbabwe", YearsBp(103.0), true, Style::Modern),
    ("zambia", YearsBp(102.0), true, Style::Modern),
    ("lourenco-marques", YearsBp(131.0), true, Style::Modern),
    ("great-lakes", YearsBp(61.0), true, Style::Modern),
    ("ethiopian-highlands", YearsBp(61.0), true, Style::Modern),
    ("central-africa", YearsBp(61.0), true, Style::Modern),
    ("west-africa", YearsBp(61.0), true, Style::Modern),
    ("sahel", YearsBp(61.0), true, Style::Modern),
    ("western-sahel", YearsBp(61.0), true, Style::Modern),
    ("nilo-saharan", YearsBp(61.0), true, Style::Modern),
    ("steppes", YearsBp(91.0), true, Style::Modern),
    ("southern-cone", YearsBp(91.0), true, Style::Modern),
    ("isthmus", YearsBp(81.0), true, Style::Modern),
    ("sierra-nevada", YearsBp(81.0), true, Style::Modern),
    ("northern-eurasia", YearsBp(91.0), true, Style::Modern),
    ("arctic", YearsBp(76.0), true, Style::Modern),
    ("india", YearsBp(66.0), true, Style::Modern),
    ("southeast-asia", YearsBp(66.0), true, Style::Modern),
    ("north-america", YearsBp(241.0), false, Style::Colonial),
    ("mississippi", YearsBp(241.0), false, Style::Colonial),
    ("ohio-valley", YearsBp(241.0), false, Style::Colonial),
    ("southwest-us", YearsBp(241.0), false, Style::Colonial),
    ("pacific-northwest", YearsBp(241.0), false, Style::Colonial),
    ("australia", YearsBp(238.0), false, Style::Colonial),
    ("new-zealand", YearsBp(186.0), false, Style::Colonial),
    // The islands' colonial ports: Honolulu from 1850, the others from 1880 (`super::pacific`).
    ("hawaii", YearsBp(176.0), true, Style::Colonial),
    ("oceania", YearsBp(146.0), true, Style::Colonial),
    // The Antilles from 1510, Brazil's coast from 1540, the Lesser Antilles from 1630, the
    // mainland's towns from 1616 (Belém); its villages as `super::caribbean::style_for`.
    ("greater-antilles", YearsBp(516.0), false, Style::Colonial),
    ("brazil-coast", YearsBp(486.0), false, Style::Colonial),
    ("lesser-antilles", YearsBp(396.0), false, Style::Colonial),
    (
        "amazonia-and-caribbean",
        YearsBp(410.0),
        true,
        Style::Colonial,
    ),
    ("mesoamerica", YearsBp(505.0), false, Style::Colonial),
    ("central-mexico", YearsBp(505.0), false, Style::Colonial),
    ("andes", YearsBp(493.0), false, Style::Colonial),
    ("isthmus", YearsBp(507.0), false, Style::Colonial),
    ("sierra-nevada", YearsBp(426.0), false, Style::Colonial),
    ("southern-cone", YearsBp(489.0), false, Style::Colonial),
    ("al-andalus", YearsBp(778.0), false, Style::Medieval),
    ("al-andalus", YearsBp(1315.0), false, Style::Medina),
    ("frangistan", YearsBp(1550.0), false, Style::Medieval),
    ("italy", YearsBp(1550.0), false, Style::Medieval),
    ("arabia", YearsBp(1394.0), false, Style::Medina),
    ("levant", YearsBp(1390.0), false, Style::Medina),
    ("mesopotamia", YearsBp(1389.0), false, Style::Medina),
    ("upper-mesopotamia", YearsBp(1389.0), false, Style::Medina),
    ("egypt", YearsBp(1385.0), false, Style::Medina),
    ("persia", YearsBp(1375.0), false, Style::Medina),
    ("maghreb", YearsBp(1356.0), false, Style::Medina),
    ("central-asia", YearsBp(1314.0), false, Style::Medina),
    ("anatolia", YearsBp(955.0), false, Style::Medina),
    ("china", YearsBp(1066.0), false, Style::Wards),
    ("madagascar", YearsBp(f64::INFINITY), false, Style::Malagasy),
];

/// Regions whose sites, where neither a [`REGION_ERA_STYLES`] rule nor their culture names a
/// style, build in their own rather than the default [`Style::Grid`] (whose towns are the
/// Harappan town's courtyard blocks): Southeast Asia's houses each on its own plot among
/// gardens and fruit trees, along the rivers and canals (owner's ruling, 2026-12-16: fix every
/// region whose towns fell back to the courtyard grid; [`super::southeast_asia`]); Africa's
/// homesteads south of the Sahara ([`super::africa`]); the Nubian Nile's mud-brick houses
/// packed along lanes.
///
/// Each row is as [`REGION_ERA_STYLES`]'s: from an age onward, for every site or only market
/// towns and towns. The first row of the smallest region that speaks for the age wins. The dated
/// rows cover the spans the chronology leaves open or gives to a culture with no plan of its
/// own (review, 2026-12-22: 174 of the recorded cities of 1950 stood on the Harappan grid):
///
/// - **India** and Ceylon: mud-brick towns along lanes from about 1300 BCE, after the Harappans,
///   whose grid is their own, and bazaar towns of courtyard houses on narrow lanes from 1200 CE,
///   as the sultanates', the Mughals' and the later courts' ([`CULTURE_STYLES`]).
/// - **Taiwan:** the Austronesian villages (Bellwood 2017), then the Qing's walled towns and
///   the Han settlers' villages from 1683.
/// - **The Aegean:** Europe's rows, for the ports past Europe's simplified shore (Patras) and
///   Cyprus, planned towns before them and packed ones in the Bronze Age (Kition). Defaults,
///   not an era's rule: Smyrna's shore follows Anatolia.
/// - **North America:** the colonists' towns from Jamestown (1607) to the Land Ordinance
///   (Quebec, Philadelphia), and before them the Mississippi's and the Ohio's mound towns.
/// - **Mesoamerica and the Andes:** the plaza of their named cultures.
/// - **China:** walled wards before the Song too (Beijing, Chengdu).
/// - **Egypt, Mesopotamia, Persia, Arabia and Central Asia:** mud-brick towns until their
///   conquests' medinas; **the Levant and Anatolia** the same, but the towns the Seleucids and
///   Rome planned from 314 BCE (Antioch, Damascus, Ephesus; Hoepfner & Schwandner 1994), and
///   Anatolia's Byzantine towns as Europe's from 476 CE.
pub const REGION_DEFAULT_STYLES: &[(&str, YearsBp, bool, Style)] = &[
    (
        "southeast-asia",
        YearsBp(f64::INFINITY),
        false,
        Style::Kampong,
    ),
    (
        "west-africa",
        YearsBp(f64::INFINITY),
        false,
        Style::Homesteads,
    ),
    ("sahel", YearsBp(f64::INFINITY), false, Style::Homesteads),
    (
        "western-sahel",
        YearsBp(f64::INFINITY),
        false,
        Style::Homesteads,
    ),
    (
        "east-africa",
        YearsBp(f64::INFINITY),
        false,
        Style::Homesteads,
    ),
    (
        "swahili-coast",
        YearsBp(f64::INFINITY),
        false,
        Style::Homesteads,
    ),
    (
        "great-lakes",
        YearsBp(f64::INFINITY),
        false,
        Style::Homesteads,
    ),
    (
        "ethiopian-highlands",
        YearsBp(f64::INFINITY),
        false,
        Style::Homesteads,
    ),
    (
        "central-africa",
        YearsBp(f64::INFINITY),
        false,
        Style::Homesteads,
    ),
    (
        "southern-africa",
        YearsBp(f64::INFINITY),
        false,
        Style::Homesteads,
    ),
    ("nilo-saharan", YearsBp(f64::INFINITY), false, Style::Tell),
    ("steppes", YearsBp(f64::INFINITY), false, Style::Ring),
    (
        "northern-eurasia",
        YearsBp(f64::INFINITY),
        false,
        Style::Ring,
    ),
    (
        "japan-and-korea",
        YearsBp(f64::INFINITY),
        false,
        Style::Machi,
    ),
    // The Pacific's villages round their green, and Aotearoa's kāinga before the settlements.
    ("oceania", YearsBp(f64::INFINITY), false, Style::Ring),
    ("new-zealand", YearsBp(f64::INFINITY), false, Style::Ring),
    ("tonga", YearsBp(f64::INFINITY), false, Style::Ring),
    ("hawaii", YearsBp(f64::INFINITY), false, Style::Ring),
    // The Taíno's, the Tupi's and the Amazon's villages round their plaza; colonists'
    // villages on the mainland where they settled (`super::caribbean`).
    (
        "greater-antilles",
        YearsBp(f64::INFINITY),
        false,
        Style::Ring,
    ),
    (
        "lesser-antilles",
        YearsBp(f64::INFINITY),
        false,
        Style::Ring,
    ),
    ("brazil-coast", YearsBp(f64::INFINITY), false, Style::Ring),
    (
        "amazonia-and-caribbean",
        YearsBp(f64::INFINITY),
        false,
        Style::Ring,
    ),
    // Korea's towns and villages after the Joseon, as under it.
    ("korea", YearsBp(f64::INFINITY), false, Style::Wards),
    ("india", YearsBp(826.0), false, Style::Medina),
    ("india", YearsBp(3_300.0), false, Style::Tell),
    ("taiwan", YearsBp(343.0), false, Style::Wards),
    ("taiwan", YearsBp(f64::INFINITY), false, Style::Kampong),
    ("aegean", METRO_FROM, true, Style::Metro),
    ("aegean", YearsBp(176.0), true, Style::Modern),
    ("aegean", YearsBp(1550.0), false, Style::Medieval),
    ("aegean", YearsBp(2_340.0), true, Style::Hippodamian),
    ("aegean", YearsBp(f64::INFINITY), true, Style::Packed),
    ("north-america", YearsBp(419.0), true, Style::Colonial),
    ("mississippi", YearsBp(419.0), true, Style::Colonial),
    ("mississippi", YearsBp(f64::INFINITY), true, Style::Plaza),
    ("ohio-valley", YearsBp(419.0), true, Style::Colonial),
    ("ohio-valley", YearsBp(f64::INFINITY), true, Style::Plaza),
    ("mesoamerica", YearsBp(f64::INFINITY), true, Style::Plaza),
    ("andes", YearsBp(f64::INFINITY), true, Style::Plaza),
    ("china", YearsBp(f64::INFINITY), true, Style::Wards),
    ("egypt", YearsBp(f64::INFINITY), false, Style::Tell),
    ("mesopotamia", YearsBp(f64::INFINITY), false, Style::Tell),
    ("persia", YearsBp(f64::INFINITY), false, Style::Tell),
    ("arabia", YearsBp(f64::INFINITY), false, Style::Tell),
    ("central-asia", YearsBp(f64::INFINITY), false, Style::Tell),
    ("levant", YearsBp(2_340.0), true, Style::Hippodamian),
    ("levant", YearsBp(f64::INFINITY), false, Style::Tell),
    ("anatolia", YearsBp(1550.0), false, Style::Medieval),
    ("anatolia", YearsBp(2_340.0), true, Style::Hippodamian),
    ("anatolia", YearsBp(f64::INFINITY), false, Style::Tell),
];

/// The [`REGION_DEFAULT_STYLES`] style of the first of `holding` that has one, at (`lat`,
/// `lon`) and `age`, for a town or not; a `native` area ([`super::contact`]) never takes the
/// colonists' plan: the steppe's and the taiga's camps become street villages and wooden
/// towns where and when houses were built there ([`super::steppe::style_for`]).
fn region_default(
    regions: &Regions,
    holding: &[RegionId],
    lat: f64,
    lon: f64,
    age: YearsBp,
    town: bool,
    native: bool,
) -> Option<Style> {
    holding.iter().find_map(|&r| {
        let id = &regions.get(r).id;
        REGION_DEFAULT_STYLES
            .iter()
            .find(|&&(rid, from, towns, s)| {
                rid == id && age <= from && (town || !towns) && !(native && s == Style::Colonial)
            })
            .map(|&(rid, .., s)| {
                if STEPPE_DEFAULTS.contains(&rid) {
                    super::steppe::style_for(s, lat, lon, age)
                } else if rid == "amazonia-and-caribbean" {
                    super::caribbean::style_for(s, lat, lon, age)
                } else {
                    s
                }
            })
    })
}

/// The regions whose default ([`REGION_DEFAULT_STYLES`]) yields to houses where they were
/// built ([`super::steppe`]).
const STEPPE_DEFAULTS: &[&str] = &["steppes", "northern-eurasia"];

/// The style of the culture named `name`, if it has a rule.
pub fn style_for_culture(name: &str) -> Option<Style> {
    CULTURE_STYLES
        .iter()
        .find(|(n, _)| *n == name)
        .map(|&(_, s)| s)
}

/// The cells (degrees of latitude and longitude) the style and kit family are read at: a site
/// takes its cell centre's, so every region agrees and the lookup is made once a cell and age.
/// About 1 km, so a coastal site reads the land it stands on: at 0.25° a cell's centre could
/// lie out at sea, where only a large region's outline reaches (Pompeii's villages read
/// Frangistan's row at 79 CE). A lookup takes about 1.5 µs.
pub const STYLE_CELL_DEG: f64 = 0.01;

/// Where no region's outline holds a site's cell centre (the outlines are simplified, so they
/// cut off some shores: Queens and Brooklyn fall outside North America's), the centre of the
/// coarser cell of this size holding it is read instead.
pub const STYLE_SHORE_CELL_DEG: f64 = 0.25;

/// A site's [`STYLE_CELL_DEG`] cell (the lookup's cache key) at `geo`.
pub(crate) fn style_cell(geo: GeoDir) -> (i32, i32) {
    let (lat, lon) = geo_to_latlon(geo);
    (
        (lat / STYLE_CELL_DEG).floor() as i32,
        (lon / STYLE_CELL_DEG).floor() as i32,
    )
}

/// Where neither of those is held, the nearest held point this far (degrees of latitude) from
/// the cell's centre is read: the bake simplifies the outlines by up to 0.15° (`SIMPLIFY_DEG` in
/// `tools/bake/timefly_bake/regions.py`), and the shore cell's centre can lie out at sea too.
/// Egypt's outline runs straight from Alexandria's bay to Port Said, so the Nile Delta's coast
/// (Rosetta, Idku, Burullus, about 15 km past it) was in no region, and its villages and towns
/// built the foragers' brush huts in 1929.
pub const STYLE_SHORE_REACH_DEG: f64 = 0.25;

/// The rings searched within [`STYLE_SHORE_REACH_DEG`], nearest first, and the bearings on each.
const SHORE_RINGS: usize = 5;
const SHORE_BEARINGS: usize = 16;

/// How far (degrees of latitude) a site no settled region reaches looks for the nearest one,
/// whose rules and coverage rows it then builds by: islands and gaps between the outlines
/// (Funen, Majorca, Gotland, Galveston, Kandahar, Grozny). Its culture is still read where it
/// stands.
pub const STYLE_NEAREST_REACH_DEG: f64 = 3.0;
/// The rings searched out to [`STYLE_NEAREST_REACH_DEG`], nearest first, and the bearings on
/// each.
const NEAREST_RINGS: usize = 12;
const NEAREST_BEARINGS: usize = 32;

/// A [`BUILDS_AS`] row: name, latitude and longitude ranges, the place (latitude, longitude)
/// whose regions it takes.
pub type BuildsAs = (&'static str, [f64; 2], [f64; 2], (f64, f64));

/// Islands no settled region's outline holds that build as another place than the nearest
/// shore, or lie farther than [`STYLE_NEAREST_REACH_DEG`] from any: the Canaries' Castilian
/// towns as Seville's, not the Maghreb's; the Balearics' as Valencia's; Cyprus's as Attica's;
/// Malta's as Sicily's; the Mascarenes' Creole plantation towns as the Lesser Antilles'
/// (Guadeloupe), not Madagascar's; the Maldives' as southern India's.
pub const BUILDS_AS: &[BuildsAs] = &[
    (
        "Canary Islands",
        [27.5, 29.5],
        [-18.3, -13.3],
        (37.4, -5.98),
    ),
    ("Balearics", [38.6, 40.2], [1.1, 4.4], (39.5, -0.6)),
    ("Cyprus", [34.5, 35.75], [32.2, 34.7], (38.05, 23.8)),
    ("Malta", [35.7, 36.2], [14.1, 14.7], (37.5, 14.3)),
    ("Mascarenes", [-21.5, -19.6], [55.1, 63.6], (16.2, -61.6)),
    ("Maldives", [-1.0, 7.5], [72.4, 74.0], (9.5, 77.2)),
    ("Tonga", [-22.5, -15.4], [-176.3, -173.6], (-13.6, -172.4)),
    (
        "Rapa Nui",
        [-27.3, -27.0],
        [-109.6, -109.1],
        (-17.6, -149.5),
    ),
];

/// The regions drawn for the later centuries' captions (2026-12-09): each lies inside a larger
/// region whose style rules and coverage rows its sites keep. Most have none of their own; a few
/// that also build their own way do (al-Andalus, the Greater Antilles, Brazil's coast, Hawaiʻi).
/// A cell that only one of them holds (a box drawn past a simplified shore) reads the larger
/// regions at the fallback points too ([`style_regions`]).
pub const CAPTION_REGIONS: &[&str] = &[
    "haida-gwaii",
    "cape-flattery",
    "colorado-plateau",
    "sonoran-desert",
    "maya-area",
    "oaxaca-valleys",
    "olmec-heartland",
    "ecuador-coast",
    "norte-chico",
    "ancash-highlands",
    "north-peru-coast",
    "lambayeque",
    "south-peru-coast",
    "central-peru-coast",
    "wari-highlands",
    "titicaca",
    "tawantinsuyu",
    "marajo",
    "eastern-arctic",
    "saladoid-islands",
    "nahua-towns",
    "totonac-coast",
    "maya-highlands",
    "muisca-highlands",
    "lake-patzcuaro",
    "mixteca-alta",
    "upper-xingu",
    "caddo-country",
    "huronia",
    "salish-sea",
    "santa-barbara-channel",
    "chesapeake-tidewater",
    "wampanoag-country",
    "lake-superior",
    "north-florida",
    "caloosahatchee",
    "parana",
    "southern-patagonia",
    "death-valley",
    "massachusetts-bay",
    "morocco",
    "bornu",
    "hausaland",
    "benin",
    "oyo",
    "ashanti",
    "buganda",
    "mutapa",
    "cape",
    "merina",
    "kongo",
    "luba",
    "south-india",
    "mysore",
    "maratha",
    "sri-lanka",
    "myanmar",
    "vietnam",
    "thailand",
    "laos",
    "philippines",
    "indonesia",
    "java",
    "mongolia",
    "kazakhstan",
    "balkans",
    "central-europe",
    "france",
    "england",
    "scotland",
    "great-britain",
    "hungary",
    "poland-lithuania",
    "al-andalus",
    "spain",
    "portugal",
    "sweden",
    "denmark-norway",
    "ireland",
    "netherlands",
    "rus",
    "plains",
    "lenapehoking",
    "iroquoia",
    "thirteen-colonies",
    "maya-lowlands",
    "mexico",
    "peru",
    "transoxiana",
    "greater-antilles",
    "cuba",
    "hispaniola",
    "western-hispaniola",
    "eastern-hispaniola",
    "jamaica",
    "puerto-rico",
    "brazil-coast",
    "tonga",
    "hawaii",
    // The 1200, 1350 and 1450 CE stops' caption regions (2026-12-21).
    "constantinople",
    "crusader-coast",
    "azerbaijan",
    "georgia",
    "khwarazm",
    "afghanistan",
    "herat",
    "iran-and-khorasan",
    "hindustan",
    "deccan",
    "bengal",
    "nepal",
    "north-china",
    "western-xia",
    "golden-horde",
    "lithuania",
    "kyiv",
    "novgorod",
    "bulgaria",
    "serbia",
    "denmark",
    "norway",
    "scandinavia",
    "almohad-al-andalus",
    "granada",
    "aragon",
    "valencia",
    "ifriqiya",
    "tlemcen",
    "zimbabwe",
    "kanem",
    "yorubaland",
    "cusco",
    "srivijaya",
    "malaya",
    "iraq",
    "castile",
    "crown-of-castile",
    "delhi-sultanate",
    "cambodia",
    // The 1600 and 1655 CE stops' caption regions (2026-12-22).
    "muscovy",
    "galicia",
    "dnieper-ukraine",
    "hetmanate",
    "commonwealth",
    "livonia",
    "estonia",
    "latvia",
    "ottoman-hungary",
    "transylvania",
    "wallachia",
    "moldavia",
    "switzerland",
    "southern-netherlands",
    "malta",
    "crete",
    "cyprus",
    "south-caucasus",
    "hormuz",
    "yemen",
    "oman",
    "kabul",
    "kandahar",
    "durrani-afghanistan",
    "balkh",
    "xinjiang",
    "altishahr",
    "dzungaria",
    "macau",
    "southwest-taiwan",
    "outer-mongolia",
    "champa",
    "panduranga",
    "cochinchina",
    "mekong-delta",
    "lan-na",
    "luang-prabang",
    "arakan",
    "lower-burma",
    "malacca",
    "johor",
    "aceh",
    "minangkabau-highlands",
    "banten",
    "batavia",
    "mataram",
    "central-java",
    "south-sulawesi",
    "north-moluccas",
    "banda-islands",
    "bali",
    "south-kalimantan",
    "brunei",
    "sulu",
    "maguindanao",
    "manila-bay",
    "bijapur",
    "tungabhadra",
    "ahmadnagar",
    "golconda",
    "chennai-coast",
    "tamil-country",
    "madurai",
    "thanjavur",
    "cochin",
    "calicut",
    "travancore",
    "assam",
    "odisha",
    "gujarat",
    "malwa",
    "rajputana",
    "goa",
    "bombay",
    "ceylon-lowlands",
    "ceylon-coasts",
    "jaffna",
    "maldives",
    "middle-niger",
    "air",
    "senegambia",
    "dahomey",
    "darfur",
    "harar",
    "ndongo",
    "luanda",
    "butua",
    "mozambique-island",
    "mauritius",
    "saint-kitts",
    "antigua",
    "martinique",
    "guadeloupe",
    "curacao",
    "new-granada",
    "venezuela",
    "rio-de-la-plata",
    "uruguay",
    "paraguay",
    "guarani-missions",
    "lower-amazon",
    "middle-amazon",
    "palmares",
    "guianas",
    "suriname",
    "french-guiana",
    "mariana-islands",
    "rapa-nui",
    // The 1728 CE stop's caption regions (2026-12-22).
    "belgrade",
    "oltenia",
    "banat",
    "croatia",
    "east-prussia",
    "pomerania",
    "corsica",
    "gibraltar",
    "menorca",
    "zaporizhzhia",
    "azov",
    "central-persia",
    "western-persia",
    "caspian-persia",
    "fergana",
    "satara",
    "awadh",
    "kanara",
    "manipur",
    "pondicherry",
    "tranquebar",
    "kutch",
    "champasak",
    "palembang",
    "terengganu",
    "riau",
    "east-timor",
    "kupang",
    "mombasa",
    "reunion",
    "accra",
    "lagos",
    "futa-jallon",
    "trinidad",
    "danish-west-indies",
    "central-brazil",
    "colonia",
    "montevideo",
    "bithynia",
    "seljuk-anatolia",
    "byzantine-anatolia",
    "trebizond",
    "cilicia",
    "karaman",
    "western-anatolia",
    "eretna",
    "ottoman-anatolia",
    "aq-qoyunlu",
    "erzurum",
    "lake-van",
    "diyar-bakr",
    "ottoman-east",
    "antioch",
    "edessa",
    "al-jazira",
    "arab-cilicia",
    "thrace",
    "zhetysu",
    "song-china",
    "yunnan",
    "liao",
    "qocho",
    "angkor",
    "viking-lands",
    "francia",
    "carolingian-europe",
    "east-francia",
    "arelat",
    "provence",
    "avignon",
    "geneva",
    "alsace",
    "lorraine",
    "metz",
    "franche-comte",
    "french-flanders",
    "liege",
    "hispania",
    "gallaecia",
    "leon-kingdom",
    "leon-city",
    "upper-march",
    "catalonia",
    "imperial-italy",
    "papal-lands",
    "venetian-lagoon",
    "southern-italy",
    "campania",
    "naples-duchy",
    "amalfi",
    "sicily",
    "eastern-sicily",
    "western-sicily",
    "corcyra",
    "bosporus",
    "first-bulgaria",
    "ottoman-danube",
    "athens-duchy",
    "silesia",
    "pomerelia",
    "smolensk",
    "tver",
    "crimea",
    "budjak",
    "israel",
    "phoenicia",
    "aram",
    "syria",
    "kuwait",
    "ani",
    "kura-araxes",
    "sistan",
    "khuzestan",
    "seleucid-iran",
    "afsharid-khorasan",
    "kushanshahr",
    "samanid-lands",
    "khorasan",
    "merv",
    "ghor",
    "tashkent",
    "khujand",
    "sri-lanka-north",
    "kashmir",
    "jammu-and-kashmir",
    "sindh",
    "punjab",
    "derajat",
    "bahawalpur",
    "diu",
    "bassein",
    "haidar-mysore",
    "tibet",
    "hong-kong",
    "weihai",
    "zhanjiang",
    "dalian",
    "blagoveshchensk",
    "outer-manchuria",
    "fezzan",
    "punic-africa",
    "oran",
    "bougie",
    "tripoli",
    "ceuta",
    "marrakesh",
    "soba",
    "transcaucasia",
    "mysore-state",
    "aurangabad",
    "gulbarga",
    "delhi",
    "chandernagore",
    "madras",
    "shu",
    "lelang",
    "gao",
    "flanders",
    "caffa",
    "trieste",
    "piedmont",
    "south-africa",
    "natal",
    "zambia",
    "lourenco-marques",
    "roman-africa",
    "cyrenaica",
    "khandesh",
    "alessandria",
];

/// Whether `region` is one of the [`CAPTION_REGIONS`].
pub fn caption_region(regions: &Regions, region: RegionId) -> bool {
    CAPTION_REGIONS.contains(&regions.get(region).id.as_str())
}

/// The point a site in `cell` reads its region at, and the regions holding it: the cell's
/// centre, or the centre of its [`STYLE_SHORE_CELL_DEG`] cell where no region holds that, or
/// the nearest held point within [`STYLE_SHORE_REACH_DEG`] where no region holds either. A
/// point held only by [`CAPTION_REGIONS`] counts as held for the culture, but the search goes
/// on for a larger region, whose regions follow them in the list (Queens's cells lie in
/// Lenapehoking's box and outside North America's simplified outline), as far as
/// [`nearest_settled`] goes. A [`BUILDS_AS`] island takes its other place's.
pub(crate) fn style_regions(regions: &Regions, cell: (i32, i32)) -> (GeoDir, Vec<RegionId>) {
    let (lat, lon) = (
        (f64::from(cell.0) + 0.5) * STYLE_CELL_DEG,
        (f64::from(cell.1) + 0.5) * STYLE_CELL_DEG,
    );
    let centre = latlon_to_geo(lat, lon);
    let shore = latlon_to_geo(
        ((lat / STYLE_SHORE_CELL_DEG).floor() + 0.5) * STYLE_SHORE_CELL_DEG,
        ((lon / STYLE_SHORE_CELL_DEG).floor() + 0.5) * STYLE_SHORE_CELL_DEG,
    );
    let squeeze = lat.to_radians().cos().max(0.1);
    let ring = (1..=SHORE_RINGS).flat_map(|ring| {
        let r = STYLE_SHORE_REACH_DEG * ring as f64 / SHORE_RINGS as f64;
        (0..SHORE_BEARINGS).map(move |k| {
            let (s, c) = (std::f64::consts::TAU * k as f64 / SHORE_BEARINGS as f64).sin_cos();
            latlon_to_geo(lat + r * c, lon + r * s / squeeze)
        })
    });
    let builds_as = BUILDS_AS
        .iter()
        .find(|(_, la, lo, _)| (la[0]..=la[1]).contains(&lat) && (lo[0]..=lo[1]).contains(&lon));
    if let Some(&(.., (as_lat, as_lon))) = builds_as {
        let mut found = regions.containing(centre);
        found.extend(settled_at(regions, latlon_to_geo(as_lat, as_lon)));
        return (centre, found);
    }
    let mut read_at = None;
    let mut found: Vec<RegionId> = Vec::new();
    for at in [centre, shore].into_iter().chain(ring) {
        let holding = regions.containing(at);
        if holding.is_empty() {
            continue;
        }
        read_at.get_or_insert(at);
        let settled = holding.iter().any(|&r| !caption_region(regions, r));
        for r in holding {
            if !found.contains(&r) {
                found.push(r);
            }
        }
        if settled {
            return (read_at.unwrap_or(shore), found);
        }
    }
    found.extend(nearest_settled(regions, lat, lon));
    (read_at.unwrap_or(shore), found)
}

/// The regions holding `at` that aren't [`CAPTION_REGIONS`].
fn settled_at(regions: &Regions, at: GeoDir) -> Vec<RegionId> {
    let mut held = regions.containing(at);
    held.retain(|&r| !caption_region(regions, r));
    held
}

/// The regions a site at (`lat`, `lon`) that no settled region holds builds by: those at the
/// nearest settled point within [`STYLE_NEAREST_REACH_DEG`].
fn nearest_settled(regions: &Regions, lat: f64, lon: f64) -> Vec<RegionId> {
    let squeeze = lat.to_radians().cos().max(0.1);
    (1..=NEAREST_RINGS)
        .flat_map(|ring| {
            let r = STYLE_NEAREST_REACH_DEG * ring as f64 / NEAREST_RINGS as f64;
            (0..NEAREST_BEARINGS).map(move |k| {
                let (s, c) = (std::f64::consts::TAU * k as f64 / NEAREST_BEARINGS as f64).sin_cos();
                latlon_to_geo((lat + r * c).clamp(-90.0, 90.0), lon + r * s / squeeze)
            })
        })
        .map(|at| settled_at(regions, at))
        .find(|held| !held.is_empty())
        .unwrap_or_default()
}

/// A [`PLACE_STYLES`] row: name, latitude and longitude ranges, `[from, until)` calendar years, style.
pub type PlaceStyle = (&'static str, [f64; 2], [f64; 2], [f64; 2], Style);

/// Places whose towns follow a plan of their own, whatever their region's: `(name, latitude
/// range, longitude range, [from, until) calendar years, style)`. Entries are ordered most
/// specific first so sub-district rules (Pera/Galata) override broader city rules.
/// - Venice's islands from the Rialto's founding as the doge's seat (811; Madden, T. F. 2012,
///   *Venice: A New History*): a lagoon city of canals, not the region's medieval or modern blocks
///   (renders 2026-12-09: straight rows over the islands at 1526).
/// - Pera and Galata north of the Golden Horn (1860–1940): European-style masonry apartment
///   districts before Anatolia's 1940 modern-town rule.
/// - Mundigak above Kandahar, a mud-brick mound town of the Helmand civilization inside the
///   Indus valley's outline (Casal 1961).
/// - Pretoria (1855) and Johannesburg (1886), the Transvaal's towns, until the Union of 1910.
/// - The Island of Mozambique, a Swahili port of coral stone, until the Portuguese.
/// - Amida (Diyarbakır) and Edessa from Rome's loss of Nisibis to the Arab conquest: the
///   fortress cities of the Persian frontier, walled round crossing main streets.
/// - Alexandria from its founding (331 BCE) to the conquest: Dinocrates' grid (McKenzie 2007).
/// - Byzantion (657 BCE–195 CE): Megarian Greek colony (Hippodamian plan instead of the default
///   courtyard grid).
/// - Constantinople (196–1452 CE): Severan Roman and Byzantine imperial capital (Castrum plan;
///   avoids coastal snapping into Anatolia's 1071 CE Manzikert medina switch).
/// - Nasrid Granada (1248–1491 CE): the emirate's towns (Granada, Málaga, Almería) kept the
///   medina after Castile took Seville and Al-Andalus's other towns turned medieval.
pub const PLACE_STYLES: &[PlaceStyle] = &[
    (
        "Venice",
        [45.420, 45.450],
        [12.300, 12.370],
        [811.0, f64::INFINITY],
        Style::Lagoon,
    ),
    (
        "Pera and Galata",
        [41.022, 41.055],
        [28.965, 29.005],
        [1860.0, 1940.0],
        Style::Modern,
    ),
    (
        "Mundigak",
        [31.8, 32.0],
        [65.4, 65.6],
        [-4000.0, -1500.0],
        Style::Tell,
    ),
    (
        "Pretoria and Johannesburg",
        [-26.35, -25.6],
        [27.85, 28.4],
        [1855.0, 1910.0],
        Style::Colonial,
    ),
    (
        "Island of Mozambique",
        [-15.1, -14.95],
        [40.65, 40.8],
        [1000.0, 1507.0],
        Style::Medina,
    ),
    (
        "Amida and Edessa",
        [37.0, 38.1],
        [38.6, 40.4],
        [363.0, 639.0],
        Style::Castrum,
    ),
    (
        "Alexandria",
        [31.17, 31.23],
        [29.85, 29.97],
        [-330.0, 641.0],
        Style::Hippodamian,
    ),
    (
        "Byzantion",
        [40.85, 41.25],
        [28.60, 29.35],
        [-656.0, 196.0],
        Style::Hippodamian,
    ),
    (
        "Constantinople",
        [40.85, 41.25],
        [28.60, 29.35],
        [196.0, 1453.0],
        Style::Castrum,
    ),
    (
        "Nasrid Granada",
        [36.0, 37.55],
        [-5.65, -1.6],
        [1248.0, 1492.0],
        Style::Medina,
    ),
    (
        "Shahjahanabad",
        [28.641, 28.670],
        [77.215, 77.250],
        [1648.0, 1960.0],
        Style::Medina,
    ),
    (
        "Lutyens' New Delhi",
        [28.580, 28.640],
        [77.180, 77.255],
        [1911.0, 1960.0],
        Style::Modern,
    ),
];

/// The [`PLACE_STYLES`] style holding `(lat, lon)` in calendar `year`, if any.
pub fn place_style(lat: f64, lon: f64, year: YearCe) -> Option<Style> {
    PLACE_STYLES
        .iter()
        .find(|&&(_, la, lo, [from, until], _)| {
            (la[0]..=la[1]).contains(&lat)
                && (lo[0]..=lo[1]).contains(&lon)
                && year >= YearCe(from)
                && year < YearCe(until)
        })
        .map(|&(.., s)| s)
}

/// The style of a site of `tier` at `geo` and `age`, read at the centre of `geo`'s
/// [`STYLE_CELL_DEG`] cell: a [`PLACE_STYLES`] plan where one holds; while a contact area's own people still build there
/// ([`super::contact`]) the area's style if it names one; else a [`REGION_ERA_STYLES`] rule's
/// if one holds, else that of the
/// culture of the smallest region with a covering span ([`culture_at`] in the shipped
/// chronology), else [`Style::Plain`].
pub fn style_at(geo: GeoDir, age: YearsBp, tier: Tier) -> Style {
    style_rule_at(geo, age, tier).unwrap_or(Style::Plain)
}

/// The style by the cell, the age's bits and whether it is a town.
type StyleCache = HashMap<(i32, i32, u64, bool), Option<Style>>;

/// [`style_at`]'s rule, or `None` where no table names a plan for the place and age: only empty
/// land and foragers' camps may read that, never a recorded city (`every_recorded_city_has_a_rule`).
pub fn style_rule_at(geo: GeoDir, age: YearsBp, tier: Tier) -> Option<Style> {
    thread_local! {
        static CACHE: RefCell<StyleCache> = RefCell::new(HashMap::new());
    }
    let town = matches!(tier, Tier::MarketTown | Tier::Town);
    let cell = style_cell(geo);
    let key = (cell.0, cell.1, age.0.to_bits(), town);
    if let Some(s) = CACHE.with(|c| c.borrow().get(&key).copied()) {
        return s;
    }
    let chron = Chronology::shipped();
    let regions = Regions::shipped();
    let (centre, holding) = style_regions(regions, cell);
    // Where the area's own people still build, its style or its culture's, never the
    // region's colonial grid (`super::contact`).
    let native = super::contact::native_area(geo, age);
    // Read at the cell's own centre: a lagoon city's cells lie off its region's simplified
    // coast, where the region is read at the nearest held point instead.
    let (lat, lon) = (
        (f64::from(cell.0) + 0.5) * STYLE_CELL_DEG,
        (f64::from(cell.1) + 0.5) * STYLE_CELL_DEG,
    );
    let place = place_style(lat, lon, age.date());
    let by_region = place.or_else(|| {
        native.map_or_else(
            || {
                holding.iter().find_map(|&r| {
                    let id = &regions.get(r).id;
                    REGION_ERA_STYLES
                        .iter()
                        .find(|&&(rid, from, towns, _)| {
                            rid == id && age <= from && (town || !towns)
                        })
                        .map(|&(_, _, _, s)| s)
                })
            },
            |a| a.style,
        )
    });
    let style = by_region
        .or_else(|| {
            culture_at(chron, regions, centre, age)
                .first()
                .and_then(|a| style_for_culture(&chron.get(a.civilization).name))
        })
        .or_else(|| region_default(regions, &holding, lat, lon, age, town, native.is_some()));
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() >= 4096 {
            c.clear();
        }
        c.insert(key, style);
    });
    style
}
