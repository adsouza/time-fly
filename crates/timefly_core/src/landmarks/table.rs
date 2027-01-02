//! The landmark table (`data/landmarks/landmarks.json`, plan D1): one entry per landmark, each
//! with dated stages and the sources behind them. Compiled in and parsed once; a malformed table
//! fails its test, never a player's session (spec §19, compiled-in tables).

use crate::deep_time::CalendarYear;
use crate::landmarks::params::Params;
use crate::table_read::ReadError;
use serde::Deserialize;
use std::collections::HashSet;
use std::sync::LazyLock;

/// The highest rank in the catalog (scope doc §2.3): 127, plus the four the owner added on
/// 2026-12-09 (Central Park 17, Agra Fort 38, St Paul's Cathedral 44, the Red Fort 64) and the
/// three on 2026-12-10 (Castel dell'Ovo 132, Prague Castle 133, the Brandenburg Gate 134).
/// The six American archaeological sites in #440 occupy ranks 135–140, followed by Jericho’s tower.
/// Peter and Paul Cathedral and its surrounding fortress on the Neva occupy ranks 142–143.
/// The Guggenheim museums in Manhattan and Abu Dhabi occupy ranks 144–145.
/// The world architecture series starts at 146.
/// Parks, passenger stations, mosques and temples start at 210.
/// The Registan, Ta Prohm, Bayon and Konark occupy ranks 274–277.
/// University campuses start at 278.
/// Theme parks start at 294.
/// City landmarks start at 302.
/// The Punic quarter and Antonine Baths of Carthage occupy ranks 926–927.
/// Semuc Champey is rank 928.
/// Terraced waters occupy 929–934, including both lost Rotomahana terraces.
/// Historic Suzhou sites occupy 935–940.
/// Historic Yazd monuments and badgirs occupy 941–947.
/// Historic Cairo monuments occupy 948–957.
/// Historic Mexico City monuments occupy 958–965.
/// Historic Istanbul monuments and Bosphorus/Golden Horn crossings occupy 966–981.
/// Historic Alexandria monuments occupy 982–987 and Historic Damascus monuments 988–993.
/// Historic Lima monuments occupy 994–1001.
/// Historic Delhi monuments and Yamuna crossings occupy 1002–1018.
/// Historic Beijing monuments occupy 1019–1027.
/// Historic Hanoi monuments occupy 1028–1037.
/// Historic Xi'an monuments occupy 1038–1047.
/// Historic Ur monuments occupy 1048–1050.
/// Historic Uruk monuments occupy 1051–1053.
/// Historic Babylon monuments occupy 1054–1058.
/// Historic Nineveh monuments occupy 1059–1062.
/// Historic Hattusa monuments occupy 1063–1067.
/// Historic Thebes monuments occupy 1068–1073.
/// Historic Zhengzhou Shang City monuments occupy 1074.
/// Historic Linzi monuments occupy 1075–1076.
/// Historic Mari monuments occupy 1077–1078.
/// Historic Amarna (Akhetaten) monuments occupy 1079–1082.
/// Caral monuments occupy 1083–1085.
/// Knossos monuments occupy 1086–1088.
/// Mycenae monuments occupy 1089–1092.
/// Historic Nimrud (Kalhu) monuments occupy 1093–1094.
/// Khorsabad (Dur-Sharrukin) monuments occupy 1095–1096.
/// Çatalhöyük monuments occupy 1097–1098.
/// Historic city ensembles (#825) begin at 1099.
/// The medieval stops' monuments occupy 1145–1150: Bibi-Khanym, Gur-e-Amir and the
/// Mustansiriya 1145–1147, then Djinguereber, Kilwa's Great Mosque and Mayapán 1148–1150.
/// The Vessel, a later addition to New York's sites, takes 1151.
/// Prehistoric rock art occupies 1152–1177, and the Sistine Chapel takes 1178.
/// The University of Waterloo, a later campus on five sites, takes 1179, and Osaka Castle and
/// Edo Castle take 1180–1181.
/// Pisa's Campo dei Miracoli takes 1182.
/// Brasília Cathedral takes 1184.
/// Isfahan's great square and the Sheikh Lotfollah Mosque on it take 1185–1186.
/// The salt mines, which the fly can enter, take 1183 (Zipaquirá) and 1187 (Wieliczka).
/// The Sedlec Ossuary takes 1188.
/// The mines after the first two take 1189 (Khewra), 1190 (Turda), 1191 (Hallstatt), 1192 (the Old
/// Timers Mine) and 1193 (St Elijah's church, dug by miners).
/// The yogini temples at Hirapur, Ranipur-Jharial and Bhedaghat take 1194–1196.
/// The World Heritage groups follow: Greek sanctuaries 1197–1214, ancient Anatolia 1215–1235,
/// the Persian empires 1236–1249,
/// Syria, Iraq and Lebanon 1250–1265, the Holy Land
/// 1266–1277, Jordan, Sinai and nearby 1278–1288,
/// North Africa and Sudan 1289–1298.
/// The Blue Lagoon and the power plant beside it, on four sites, take 1299.
/// Roman and Etruscan Italy: 1300–1310.
/// The Romans in the west and the Balkans: 1311–1324.
/// The Maya and Central America: 1325–1336.
/// Mexico: 1337–1346.
/// The Andes before the Inca: 1347–1357.
/// The Indus and Gujarat: 1358–1369.
/// Buddhist India and Nepal: 1370–1379.
/// Hindu temples of India, and Goa: 1380–1391.
/// Rajasthan, Assam and India's hill railways: 1392–1401.
/// Sri Lanka and Sri Ksetra: 1402–1412.
/// the Khmer and Cham temples: 1413–1422.
/// Siam and Vietnam: 1423–1432.
/// Island Southeast Asia: 1433–1444.
/// Forests of South and Southeast Asia: 1445–1454.
/// Cave temples and holy mountains of China: 1455–1466.
/// Palaces and tombs of China: 1467–1474.
/// Old towns of southern China: 1475–1485.
/// Korean palaces and forts: 1486–1497.
/// Northern Korea and Mongolia: 1498–1504.
/// Japan's shrines and temples: 1505–1513.
/// modern and rural Japan: 1514–1520.
/// Islamic Iran: 1521–1533.
/// The Silk Road's oases: 1534–1546.
/// Old Arabia: 1547–1557.
/// The Gulf and Oman: 1558–1569.
/// Towns of the Maghreb: 1570–1581.
/// The Intrepid Museum: 1582.
/// Ottoman towns and the Balkans: 1583–1593, and 2001.
/// the Caucasus: 1594–1605.
/// West Africa's earth builders: 1606–1616.
/// West Africa's coast and rivers: 1617–1627.
/// Ethiopia and the Horn: 1628–1637.
/// East Africa and the Indian Ocean: 1638–1647.
/// Southern Africa: 1648–1659.
/// Southern Africa: 1648–1659.
/// French cathedrals and abbeys: 1660–1669.
/// French towns and palaces: 1670–1680.
/// Parks round a boating lake: 2098 and 2099. Lumphini Park in Bangkok: 2110.
/// French forts and memorials: 1681–1688.
/// New York churches: 1689–1693.
/// Baltimore: 2040–2059.
/// Six more kinds of mine: 2070–2075.
/// Gantry Plaza in New York: 2094–2096.
/// New York's playgrounds, 2100 (the Pier 26 sturgeons) to 2102 (River Run).
/// Military bases: 2120–2133 (Buhen, the Saalburg, Jiayuguan, the Venetian Arsenal's three parts,
/// Fort Sumter, the Selimiye Barracks, Fort Knox, Pearl Harbor's memorial and battleship, two parts of Area 51,
/// Bovington's Tank Museum).
/// Ireland: 2170–2174 (Bunratty and its folk park, Blarney, Trim, the Rock of Cashel).
/// Belvedere Castle in Central Park: 2220. The park's other sights: 2221–2242.
/// Montreal's bridges: 2250–2257.
/// Belgium: 1694–1705.
/// The Netherlands and Luxembourg: 1706–1714.
/// The Rhineland: 1715–1726.
/// Northern Germany: 1727–1737.
/// Central and eastern Germany: 1738–1749.
/// Colonial Mexico: 1892–1901.
/// Cuba and the Spanish Caribbean: 1902–1911.
/// The British and Dutch Caribbean: 1912–1920.
/// Andean colonial cities: 1921–1930.
/// Brazil's towns: 1931–1942.
/// The Jesuit missions and the River Plate: 1943–1951.
/// North America's built places: 1952–1962.
/// Pacific and Australian places: 1963–1972.
/// Waterfalls, canyons and ice: 1973–1983.
/// Rocks, cliffs and caves: 1984–1995.
/// China's mountains: 2002–2010.
/// Mountains and glaciers: 2011–2018.
/// Deserts and sand: 2019–2029.
/// Fossil beds: 2030–2039.
/// Savannas and lakes of Africa: 2261–2270.
/// Forests of the Congo and Guinea: 2271–2282.
/// Southern and eastern African wilds: 2283–2290.
/// Reefs and islands of the west: 2291–2302.
/// Reefs and islands of the east: 2303–2314.
/// Coasts and wetlands: 2315–2322.
/// Cold and lonely islands: 2323–2332.
/// Amazon and Atlantic forest: 2333–2342.
/// Central American and Caribbean forest: 2343–2352.
/// Forests of East Asia and Oceania: 2363–2372.
/// Asian steppe, mountains and Caspian forest: 2373–2384.
/// The cold north and North American forests: 2385–2393.
/// Southern Germany: 1750–1757.
/// Austria and Switzerland: 1758–1769.
/// Bohemia and Moravia: 1770–1781.
/// Poland's World Heritage towns: 1782–1792.
/// The Carpathians: 1793–1803.
/// Hungary, Romania and Slovenia: 1804–1815.
/// Bulgaria, Greece and Cyprus: 1816–1826.
/// The Adriatic and Malta: 1827–1836.
/// Russia's old capitals: 1837–1848.
/// From the White Sea to the Black Sea: 1849–1857.
/// Round the Baltic and in Greenland: 1858–1869.
/// In Sweden: 1870–1879.
/// In Norway, Finland and Iceland: 1880–1891.
/// Archaic hominin caves: 2394–2397.
/// English cathedrals, houses and islands of Britain and Ireland: 2353–2356 and 2398–2404.
/// Works and mills of Wales, England and Scotland: 2405–2413.
/// Towns, villas and factories of northern Italy: 2414–2425.
/// Hill towns, villas and theatres of central Italy: 2426–2437.
/// Palaces, temples and caves of southern Italy: 2438–2445.
/// Castile, the Way of St James and the north of Spain: 2446–2457.
/// Towers, palaces and tombs of southern and eastern Spain: 2458–2469.
/// Caves, painted rocks and island towns of Spain: 2470–2473 and 2475–2477.
/// Monasteries, castles and vineyards of Portugal: 2478–2488.
/// Cliffs, rocks and bogs from Ireland to Corsica: 2489–2498.
/// Peaks, falls and caves from the Jungfrau to Lapland: 2499–2509.
/// Old woods, dunes and wetlands of Europe: 2510–2520.
/// Forests, rivers and caves of Kenya: 2521–2531.
/// Lakes and temples of Kenya and Egypt: 2532–2544.
/// Castles, tombs and birds of the deserts of Egypt: 2545–2556.
/// Temples, monasteries and deserts of Egypt: 2557–2568.
/// Cliffs, churches and creeks of Egypt, Ethiopia and Nigeria: 2569–2580.
/// Caves, walls and apes of Nigeria, Tanzania and South Africa: 2581–2592.
/// Woods, mosques and ruins of Tanzania and Morocco: 2593–2603.
/// Oases, towers and tombs of Morocco and Algeria: 2604–2615.
/// Mountains, gardens and a salt lake of Algeria and Tunisia: 2616–2627.
/// Temples, walls and hills of Tunisia, and two in Madagascar: 2628–2639.
/// Islands, caves, ditches and salt of Madagascar and Uganda: 2640–2650.
/// Walls, cliffs and roofs of Uganda, Zimbabwe and Senegal: 2651–2662.
/// Mud mosques and a pink lake of Senegal, Ghana and Mali: 2663–2674.
/// Mosques, churches, forts and lakes of Mali and Mauritania: 2675–2685.
/// Gold towns, palaces and salt pans of Mauritania and Niger: 2686–2697.
/// Ponds, tombs and a dinosaur of Niger and Burkina Faso: 2698–2709.
/// Mosques and villages of Burkina Faso, Benin and Cameroon: 2710–2721.
/// Palaces, stones and wild places of Cameroon: 2722–2733.
/// Ruins, mines and wild places of Cameroon, Chad and Sudan: 2734–2745.
/// Temples, forts and wild places of Sudan, and Muxima: 2746–2757.
/// Caves, old rocks and forests of Angola, DR Congo and Gabon: 2758–2769.
/// Beaches, deserts and waterholes of Gabon, Namibia and Botswana: 2770–2781.
/// Rivers, swamps and old places of Zambia: 2782–2793.
/// Bones, forts and hills from Zambia to the sea: 2794–2805.
/// Craters, perfume and turtles in the Comoros: 2806–2817.
/// Salt, red earth and squares from Cabo Verde to Eritrea: 2818–2830.
/// A salt lake, a stone lady and a vine bridge from Guinea to Djibouti: 2844–2856.
/// Stone chimneys, a night mountain and the first of the Nile: 2857–2868.
/// The royal drums, a lake of floating islands and an old lighthouse: 2869–2880.
/// A train that stopped, a shoebill swamp and a tree made of guns: 2881–2893.
/// Tombs, a round granary and a king's hut from Libya to Guinea: 2831–2843.
/// A white hill, a well full of camels and a star made of walls: 2894–2907.
/// A minaret that leans, a mountain made of mats and a hill made of towns: 2908–2919.
/// An egg made of columns, a fort for horses and a desert you can read: 2920–2932.
/// A wheel that groans, a library made of mud and a castle in the sea: 2933–2943.
/// A street that never ends, the first arch and a picture of four loaves: 2944–2954.
/// A harbour that sank, a village like a wheel and a hill made of pencils: 2955–2966.
/// A town upstairs, a village on a rock and trees that drink the fog: 2967–2978.
/// A palace made of icing, a lake in a volcano and a house with three sides: 2979–2990.
/// A house that's mostly rock, a bridge between two mountains and the home of coffee: 2991–3002.
/// A mountain cut into stairs, a cave with a lake in it and windmills lying on their side: 3003–3014.
/// A gold dome, a blue mosque and a lake that went away: 3015–3026.
/// Kings in a cliff, a house for Hercules and a mountain made of salt: 3027–3038.
/// A red snake, a village with streets on its roofs and half a bridge: 3039–3050.
/// A tree that's four thousand, a tower in slices and three hundred and sixty-six wells: 3051–3062.
/// A hotel for camels, a town that went for a swim and houses like beehives: 3063–3074.
/// A monastery on a cliff, Father Christmas's house and a fountain up a mountain: 3075–3086.
/// Three hundred lions who aren't finished, a pink lake and a stork on a pillar: 3087–3098.
/// A princess with a snake, a tomb with its own sunbeam and seven men having a nap: 3099–3110.
/// Kings in holes, a very long bridge and a hospital with a band: 3111–3122.
/// A castle made with milk, a leaning minaret and a ceiling full of onions: 3123–3134.
/// A castle with a club downstairs, a house with a hat on and a forest made of sticks: 3135–3144.
/// Towers that catch the wind, and a lot of old stones in the sand: 3145–3156.
/// A door without a wall, a well with a god in, and a lot of people under lumps: 3157–3168.
pub const MAX_RANK: u32 = 4000;
/// The rank of a generic entry, below the catalog's (a generic stadium, a strip of narrow land).
pub const GENERIC_RANK: u32 = 0;
/// Whether a rank gets the detailed close-up (ruling L1): P1 as ruled, widened by the owner on
/// 2026-12-08 to P2 through the Arc de Triomphe (83) and P3 through Notre-Dame (103). The
/// 2026-12-09 additions kept the lines on the same landmarks.
pub fn detailed_rank(rank: u32) -> bool {
    matches!(rank, 1..=83 | 96..=103)
}

/// The oldest calendar year a stage may start in: widened to 315 ka so Paleolithic hominin caves
/// (Denisova, Liang Bua, Carmel, Shanidar, Gorham's, Kaldar) stand in their inhabited eras.
pub const OLDEST_YEAR: CalendarYear = match CalendarYear::from_chronology(-315000) {
    Some(year) => year,
    None => unreachable!(),
};

/// What happened to a landmark at the start of a stage.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Begun,
    Built,
    Altered,
    Ruined,
    Destroyed,
    Moved,
    /// No visible structure or remains survive at this footprint.
    Gone,
    Restored,
}

impl State {
    pub fn has_footprint(self) -> bool {
        !matches!(self, Self::Moved | Self::Gone)
    }
}

/// How sure the shape is: traced from a survey or plan, or made from published sizes (B2).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Surveyed,
    Schematic,
}

/// The ground a landmark's footprint takes (plan D4).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GroundKind {
    /// Flattened to one height and feathered into the land over the shoulder.
    Pad,
    /// Left as drawn: the model stands at `height_m` above sea level, where it meets the
    /// water or the land only at its own feet (a bridge on its river, its approaches running
    /// down to the streets).
    Fixed,
    /// Left as drawn, like `Fixed`, for a bridge over an inland river: the model stands on the
    /// river as the region draws it under the deck, since the drawn level and the surveyed one
    /// can differ by several metres.
    River,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Ground {
    pub kind: GroundKind,
    /// The feather band (m) outside the footprint over which the grade blends into the land.
    pub shoulder_m: f64,
    /// The pad's height (m above modern sea level), where a survey gives it; otherwise the
    /// ground under the footprint decides.
    pub height_m: Option<f64>,
    /// Excavate this far below the local grade, measured before placing the building.
    /// Used by rock-hewn courtyards. A surveyed floor already includes the cut.
    #[serde(default)]
    pub cut_m: f64,
    /// Whether retaining walls hold the pad's edge (a garden terrace): its shoulder stays at
    /// `shoulder_m` rather than widening to meet the land at a gentle grade, so a lower terrace
    /// graded after a higher one cuts only the higher one's edge, under its walls.
    #[serde(default)]
    pub walled: bool,
    /// Whether the cleared ground is mown lawn (a campus), painted as a garden suburb's lots
    /// are. Otherwise it keeps the land's own ground, grassed only where it took a wood or a
    /// field away: in a town, whose built share grows neither, that is bare soil.
    #[serde(default)]
    pub lawn: bool,
    /// Whether the cleared ground is paved like the city round it: a desert city's hotels stood
    /// on bare sand.
    #[serde(default)]
    pub paved: bool,
    /// The year from which the landmark stands at the shore, as `kind` and `height_m` say. In a
    /// stage that starts before it the sea was lower and far off (a cave in what is now a sea
    /// cliff): the landmark then stands on a pad at the height of its own ground.
    #[serde(default, with = "crate::deep_time::chronology_year::option")]
    pub inland_until: Option<CalendarYear>,
    /// How far (m) its underground halls run beyond the footprint (a mine's): the landmark
    /// captions at least that far out, so it keeps its name all the way down.
    #[serde(default)]
    pub halls_m: f64,
}

/// A footprint centred on the anchor: a rectangle `[length, width]` (m), its length along the
/// entry's yaw.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Footprint {
    pub rect: [f64; 2],
    /// The cleared ground `[length, width]` (m), centred on the footprint and on its axes: no
    /// plant, crop or house stands there and the terrain paints it as a clearing. Unset, the
    /// whole footprint is cleared. A landmark whose model fills only the middle of its
    /// footprint (Mount Rushmore's granite among its pines) keeps the land's own cover round it.
    #[serde(default)]
    pub clear_m: Option<[f64; 2]>,
    /// Cleared spots `[along, across, radius]` (m, from the footprint's centre on its axes) in
    /// place of a cleared rectangle: a field of monuments scattered over the land (Bagan's
    /// temples) clears the ground round each and keeps the land's own cover, fields and houses
    /// between them. Set, only the spots are cleared; `clear_m` still bounds the houses'
    /// clearing round the footprint.
    #[serde(default)]
    pub spots_m: Option<Vec<[f64; 3]>>,
    /// Whether a mapped building makes way only where its own outline comes onto the ground
    /// above. Unset, its north-south box is enough, and a landmark set askew to the compass
    /// loses its neighbours (the hall of 1843 beside St. John the Divine).
    #[serde(default)]
    pub by_outline: bool,
}

impl Footprint {
    /// The cleared ground's `[length, width]` (m): [`Footprint::clear_m`], else the rectangle.
    pub fn cleared(&self) -> [f64; 2] {
        self.clear_m.unwrap_or(self.rect)
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(try_from = "RawStage")]
pub struct Stage {
    /// The calendar year it starts (written as the chronology: negative BCE, no year zero).
    pub from: CalendarYear,
    pub state: State,
    /// The shell's generator for this stage and its parameters (plan B4), cited in `sources`.
    pub params: Params,
    /// Surveyed cleared spots for this stage, replacing the footprint's clearing where the
    /// occupied ground changes (Bourtange's village after the fort was dismantled).
    pub spots_m: Option<Vec<[f64; 3]>>,
    /// The caption's stage phrase (ruling L3), after the name.
    pub caption: String,
    /// The structure's highest point above its ground (m), given where it stands much taller
    /// than its footprint is wide: a tower captions from farther out (plan D7).
    pub top_m: Option<f64>,
    /// Where steam rises all day, in metres along and across the footprint from its centre (a
    /// geothermal power plant's separators and coolers).
    pub steam_m: Vec<[f64; 2]>,
    pub sources: Vec<String>,
}

/// A stage as the table writes it: the model's name and its parameters side by side.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawStage {
    #[serde(with = "crate::deep_time::chronology_year")]
    from: CalendarYear,
    state: State,
    model: String,
    params: serde_json::Map<String, serde_json::Value>,
    #[serde(default)]
    spots_m: Option<Vec<[f64; 3]>>,
    caption: String,
    #[serde(default)]
    top_m: Option<f64>,
    #[serde(default)]
    steam_m: Vec<[f64; 2]>,
    sources: Vec<String>,
}

impl TryFrom<RawStage> for Stage {
    type Error = ReadError;

    fn try_from(raw: RawStage) -> Result<Stage, ReadError> {
        Ok(Stage {
            from: raw.from,
            state: raw.state,
            params: Params::parse(&raw.model, raw.params)?,
            spots_m: raw.spots_m,
            caption: raw.caption,
            top_m: raw.top_m,
            steam_m: raw.steam_m,
            sources: raw.sources,
        })
    }
}

impl Stage {
    /// The model's name, as the table writes it.
    pub fn model(&self) -> &'static str {
        self.params.model()
    }

    /// Half-length, half-width and surveyed depth of an open-pit stage, in metres.
    pub fn pit_m(&self) -> Option<[f64; 3]> {
        match &self.params {
            Params::OpenPit(p) => Some(p.pit_m.map(f64::from)),
            _ => None,
        }
    }

    /// Whether an open pit's walls fall in one sweep, with no benches.
    pub fn sheer_pit(&self) -> bool {
        matches!(&self.params, Params::OpenPit(p) if p.sheer.is_some())
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: String,
    /// Standalone destination outside a city, marked from the globe down to the site.
    #[serde(default)]
    pub outside_city: bool,
    /// A castle, a fort or a citadel, marked with a little castle in place of the star: over its
    /// region wherever it stands, and on the globe too if it is `outside_city`.
    #[serde(default)]
    pub castle: bool,
    pub rank: u32,
    /// The scene group it is built with (plan B12).
    pub group: String,
    pub name: String,
    pub category: String,
    /// `[lat, lon]` degrees of the footprint's centre.
    pub anchor: [f64; 2],
    /// The footprint's length axis, degrees clockwise from north.
    pub yaw_deg: f64,
    pub footprint: Footprint,
    pub ground: Ground,
    /// The detail tier by rank (ruling L1, widened 2026-12-08): 1 for the detailed ranks
    /// ([`detailed_rank`]), 2 for the rest.
    pub tier: u8,
    pub kind: Kind,
    /// In date order.
    pub stages: Vec<Stage>,
    /// The landmark whose scene this structure belongs to (Giza's queens' pyramids to Khufu's):
    /// drawn as its own entry, captioned only as part of that one.
    #[serde(default)]
    pub part_of: Option<String>,
    /// Open ground round the scene that carries no field, painted canopy or house (the Giza
    /// plateau).
    #[serde(default)]
    pub precinct: Option<Precinct>,
    /// Ground where the modern survey's building outlines are dug-out walls and floors.
    #[serde(default)]
    pub ruins: Option<Ruins>,
    /// Surveyed rock round the scene that the terrain's grid smooths away (Mount Rushmore's
    /// neighbouring granite knobs): drawn into the ground itself, at every stage and before
    /// the first.
    #[serde(default)]
    pub relief: Option<Relief>,
}

/// Rounded knobs raised into the ground round a landmark ([`crate::region::ground_feature::GroundFeature::knob`]):
/// each `[east, north, top, radius]`, metres east and north of the anchor, its summit's height
/// above sea level and the radius its flanks reach out to.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Relief {
    pub knobs_m: Vec<[f64; 4]>,
    pub sources: Vec<String>,
}

/// The most knobs one landmark's relief may hold: each is a record every terrain fragment
/// near it walks.
pub const MAX_RELIEF_KNOBS: usize = 160;
/// The narrowest and widest knob radius (m): under a few drawn cells a knob is a spike, and a
/// wider one is the terrain grid's own job.
pub const RELIEF_RADIUS_M: [f64; 2] = [20.0, 1500.0];
/// How far (m) from its anchor a knob may lie.
pub const RELIEF_REACH_M: f64 = 6000.0;

/// A rectangle of open ground, `[length, width]` (m) centred on `anchor` (`[lat, lon]`), its
/// length `yaw_deg` clockwise from north.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Precinct {
    pub anchor: [f64; 2],
    pub rect: [f64; 2],
    pub yaw_deg: f64,
    pub sources: Vec<String>,
    /// What the ground there is: cleared and open (the default), or left wild.
    #[serde(default)]
    pub ground: PrecinctGround,
}

/// A rectangle, placed as a [`Precinct`] is, where the modern survey maps the foundations of an
/// excavated site as buildings (the workshops and guest houses of Olympia): none of them is
/// raised, as each came out a brick house with a roof. Likewise a power plant's whole ground, whose
/// boiler houses and chimneys came out as offices round its model. Generated houses, fields and trees are the
/// precinct's business, so a town may still stand on the same ground at its own dates.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Ruins {
    pub anchor: [f64; 2],
    pub rect: [f64; 2],
    pub yaw_deg: f64,
    pub sources: Vec<String>,
}

/// A precinct's ground.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PrecinctGround {
    /// Open ground: no field, painted canopy, tree or house (the Giza plateau).
    #[default]
    Open,
    /// Wild ground: no field, pasture or house, and the land's own forest or scrub kept (the
    /// pine slopes round Mount Rushmore). The works grade clears its land use from the grid,
    /// so the paint and the plants read the same ground.
    Wild,
    /// A meadow: open ground as `Open` is, but round, the circle within the square `rect`, so a
    /// clearing in a forest shows no long straight edge or corner.
    Meadow,
}

impl Entry {
    /// Mesa Verde has no conventional city footprint. Its occupied dwellings
    /// contribute a settlement dot instead of a standalone landmark star.
    pub fn inhabited_cliff_dwelling_at(&self, age: crate::deep_time::YearsBp) -> bool {
        matches!(self.id.as_str(), "cliff-palace" | "spruce-tree-house")
            && super::standing_at(self, age)
                .is_some_and(|s| matches!(s.state, State::Begun | State::Built))
    }

    /// The radius (m) of the circle round the anchor that holds the footprint and its shoulder.
    pub fn reach_m(&self) -> f64 {
        let [l, w] = self.footprint.rect;
        0.5 * l.hypot(w) + self.ground.shoulder_m
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Table {
    pub version: u32,
    pub entries: Vec<Entry>,
}

/// Why a table was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum TableError {
    Malformed(String),
    Entry(String, &'static str),
}

impl Table {
    /// Parses and validates a table (D1's rules).
    pub fn parse(text: &str) -> Result<Table, TableError> {
        let table: Table =
            serde_json::from_str(text).map_err(|e| TableError::Malformed(e.to_string()))?;
        table.validate(false)?;
        Ok(table)
    }

    /// Parses and validates a table of generic, unranked entries ([`GENERIC_RANK`], tier 2),
    /// drawn as landmarks are but never captioned: [`super::narrow_land`].
    pub fn parse_generic(text: &str) -> Result<Table, TableError> {
        let table: Table =
            serde_json::from_str(text).map_err(|e| TableError::Malformed(e.to_string()))?;
        table.validate(true)?;
        Ok(table)
    }

    fn validate(&self, generic: bool) -> Result<(), TableError> {
        let mut ids = HashSet::new();
        for e in &self.entries {
            let fresh = ids.insert(e.id.as_str());
            e.check(generic, fresh)
                .map_err(|why| TableError::Entry(e.id.clone(), why))?;
        }
        for e in &self.entries {
            let Some(whole) = &e.part_of else { continue };
            let bad = |why| Err(TableError::Entry(e.id.clone(), why));
            match self.entries.iter().find(|o| &o.id == whole) {
                None => return bad("part_of names no entry"),
                Some(o) if o.part_of.is_some() => return bad("part_of names a part"),
                Some(o) if o.rank != e.rank || o.group != e.group => {
                    return bad("part_of names an entry of another rank or group");
                }
                Some(_) => {}
            }
        }
        Ok(())
    }
}

/// Whether a latitude and longitude lie on the globe.
fn on_globe([lat, lon]: [f64; 2]) -> bool {
    lat.abs() <= 90.0 && lon.abs() <= 180.0
}

/// Whether a rectangle's sizes are finite and positive.
fn positive([l, w]: [f64; 2]) -> bool {
    l > 0.0 && w > 0.0 && l.is_finite() && w.is_finite()
}

/// Whether any source is cited.
fn cited(sources: &[String]) -> bool {
    !sources.iter().all(|src| src.trim().is_empty())
}

impl Entry {
    /// D1's rules for one entry (`fresh`: its id is not taken), in order; the first broken
    /// rule's reason.
    fn check(&self, generic: bool, fresh: bool) -> Result<(), &'static str> {
        if self.id.is_empty()
            || !self
                .id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            return Err("id must be lowercase letters, digits and hyphens");
        }
        if !fresh {
            return Err("duplicate id");
        }
        self.check_rank(generic)?;
        self.check_place()?;
        self.check_ground()?;
        if self.stages.is_empty() {
            return Err("no stages");
        }
        if let Some(r) = &self.ruins {
            r.check()?;
        }
        if let Some(p) = &self.precinct {
            p.check()?;
        }
        if let Some(r) = &self.relief {
            r.check()?;
        }
        check_stages(&self.stages)
    }

    fn check_rank(&self, generic: bool) -> Result<(), &'static str> {
        if generic {
            if self.rank != GENERIC_RANK {
                return Err("a generic entry's rank must be 0");
            }
        } else if !(1..=MAX_RANK).contains(&self.rank) {
            return Err("rank outside the catalog");
        }
        if (self.outside_city || self.castle) && (generic || self.part_of.is_some()) {
            return Err("only independent catalog landmarks can have a navigation marker");
        }
        let expected_tier = if detailed_rank(self.rank) { 1 } else { 2 };
        if self.tier != expected_tier {
            return Err("tier must be 1 for ranks 1-83 and 96-103 and 2 otherwise (ruling L1)");
        }
        Ok(())
    }

    /// The anchor, footprint, cleared ground and cleared spots.
    fn check_place(&self) -> Result<(), &'static str> {
        if !on_globe(self.anchor) {
            return Err("anchor out of range");
        }
        let [l, w] = self.footprint.rect;
        if !positive([l, w]) {
            return Err("footprint must have positive sizes");
        }
        if let Some([cl, cw]) = self.footprint.clear_m
            && !(cl > 0.0 && cw > 0.0 && cl <= l && cw <= w)
        {
            return Err("cleared ground must be positive and within the footprint");
        }
        if self
            .footprint
            .spots_m
            .iter()
            .chain(self.stages.iter().filter_map(|s| s.spots_m.as_ref()))
            .any(|spots| {
                spots.is_empty()
                    || spots
                        .iter()
                        .any(|&[a, c, r]| !(r > 0.0 && a.abs() <= l / 2.0 && c.abs() <= w / 2.0))
            })
        {
            return Err("cleared spots must have a radius and lie within the footprint");
        }
        Ok(())
    }

    fn check_ground(&self) -> Result<(), &'static str> {
        let g = &self.ground;
        if !(0.0..=500.0).contains(&g.cut_m)
            || g.cut_m > 0.0 && (g.height_m.is_some() || g.kind != GroundKind::Pad)
        {
            return Err("a cut needs a local pad and a depth from 0 to 500 metres");
        }
        if !(g.shoulder_m >= 0.0 && g.shoulder_m.is_finite()) {
            return Err("shoulder must be finite and not negative");
        }
        if g.kind == GroundKind::Fixed && !g.height_m.is_some_and(f64::is_finite) {
            return Err("fixed ground needs its height");
        }
        Ok(())
    }
}

impl Precinct {
    fn check(&self) -> Result<(), &'static str> {
        if !on_globe(self.anchor) {
            return Err("precinct anchor out of range");
        }
        if !positive(self.rect) {
            return Err("precinct must have positive sizes");
        }
        if self.ground == PrecinctGround::Meadow && self.rect[0] != self.rect[1] {
            return Err("a meadow must be as wide as it is long");
        }
        if !cited(&self.sources) {
            return Err("the precinct cites no source");
        }
        Ok(())
    }
}

impl Ruins {
    fn check(&self) -> Result<(), &'static str> {
        if !on_globe(self.anchor) {
            return Err("ruins anchor out of range");
        }
        if !positive(self.rect) {
            return Err("ruins must have positive sizes");
        }
        if !cited(&self.sources) {
            return Err("the ruins cite no source");
        }
        Ok(())
    }
}

impl Relief {
    fn check(&self) -> Result<(), &'static str> {
        if self.knobs_m.is_empty() || self.knobs_m.len() > MAX_RELIEF_KNOBS {
            return Err("relief must hold 1 to 160 knobs");
        }
        if !cited(&self.sources) {
            return Err("the relief cites no source");
        }
        let [lo, hi] = RELIEF_RADIUS_M;
        if !self.knobs_m.iter().all(|&[east, north, top, radius]| {
            east.hypot(north) <= RELIEF_REACH_M
                && top.is_finite()
                && top.abs() < 9000.0
                && (lo..=hi).contains(&radius)
        }) {
            return Err("a relief knob lies too far, or its top or radius is out of range");
        }
        Ok(())
    }
}

/// The stages: dated in order within the game's span, each cited and captioned.
fn check_stages(stages: &[Stage]) -> Result<(), &'static str> {
    for (i, s) in stages.iter().enumerate() {
        if s.from < OLDEST_YEAR {
            return Err("a stage starts before 315 ka");
        }
        if s.from > CalendarYear::PRESENT {
            return Err("a stage starts after the present");
        }
        if i > 0 && s.from <= stages[i - 1].from {
            return Err("stages out of date order");
        }
        if !cited(&s.sources) {
            return Err("a stage cites no source");
        }
        if s.caption.is_empty() {
            return Err("a stage needs a caption");
        }
        if s.top_m.is_some_and(|t| !(t > 0.0 && t.is_finite())) {
            return Err("a stage's top must be positive");
        }
    }
    Ok(())
}

/// The shipped table's text.
pub fn shipped_text() -> &'static str {
    crate::packed::packed_text!("landmarks/landmarks.json")
}

static SHIPPED: LazyLock<Table> =
    LazyLock::new(|| Table::parse(shipped_text()).expect("the shipped landmark table validates"));

/// The shipped table, parsed once. Its tests guarantee it parses.
pub fn shipped() -> &'static Table {
    &SHIPPED
}
