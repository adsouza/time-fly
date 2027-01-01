//! What type of thing a landmark is, in fourteen plain groups for the player's tally.
//!
//! The table's `category` is free text from many sources (68 spellings: "fort", "fortress",
//! "Historic fortresses"), and some of its categories mix types ("Ancient and medieval
//! monuments" holds castles, temples and aqueducts). [`LandmarkType::of`] folds them: an entry
//! listed in [`EXCEPTIONS`] has its own type, any other takes its category's.

use super::table::Entry;

/// A landmark's type, in the order the tally lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LandmarkType {
    Ancient,
    Worship,
    Fort,
    Art,
    Tower,
    Engineering,
    Transport,
    Museum,
    Stage,
    Sport,
    Park,
    Building,
    Trade,
    Nature,
}

use LandmarkType::*;

impl LandmarkType {
    pub const ALL: [LandmarkType; 14] = [
        Ancient,
        Worship,
        Fort,
        Art,
        Tower,
        Engineering,
        Transport,
        Museum,
        Stage,
        Sport,
        Park,
        Building,
        Trade,
        Nature,
    ];

    /// The group's heading.
    pub fn name(self) -> &'static str {
        match self {
            Ancient => "Ancient sites and ruins",
            Worship => "Places of worship",
            Fort => "Castles, forts and palaces",
            Art => "Public art",
            Tower => "Towers and skyscrapers",
            Engineering => "Engineering marvels",
            Transport => "Stations and transport",
            Museum => "Museums, libraries and universities",
            Stage => "Theatres and entertainment",
            Sport => "Stadiums and sports",
            Park => "Parks, plazas and districts",
            Building => "Historic and civic buildings",
            Trade => "Hotels, shops and restaurants",
            Nature => "Natural wonders",
        }
    }

    pub fn of(entry: &Entry) -> LandmarkType {
        EXCEPTIONS
            .iter()
            .find(|(_, ids)| ids.contains(&entry.id.as_str()))
            .map_or_else(|| of_category(&entry.category), |(kind, _)| *kind)
    }
}

/// The type a category's entries take, whatever its capitals. An unknown category falls to
/// [`Building`], so a new spelling never stops the table loading.
fn of_category(category: &str) -> LandmarkType {
    match category.to_lowercase().as_str() {
        "ancient"
        | "ancient sites"
        | "ancient and medieval monuments"
        | "earthworks and geoglyphs"
        | "funerary"
        | "pyramid"
        | "ruin" => Ancient,
        "religious sites"
        | "religious"
        | "religious buildings"
        | "religious and monumental architecture"
        | "temple"
        | "mosque"
        | "church"
        | "historic churches" => Worship,
        "palaces, forts & castles"
        | "forts and palaces"
        | "historic fortresses"
        | "fortress"
        | "fort"
        | "fortification"
        | "fortifications"
        | "castle"
        | "castles"
        | "palace"
        | "palaces"
        | "palaces and royal courts"
        | "gate" => Fort,
        "towers & skyscrapers"
        | "skyscraper"
        | "tower"
        | "communications tower"
        | "modern structures" => Tower,
        "bridge"
        | "bridges"
        | "bridges and engineering"
        | "canal"
        | "canals, dams and reclaimed land"
        | "dam"
        | "engineering"
        | "engineering landmarks"
        | "engineering works"
        | "industrial heritage"
        | "lighthouses"
        | "water" => Engineering,
        "stations & transport" | "station" | "train station" => Transport,
        "museum"
        | "museums & galleries"
        | "education, science & libraries"
        | "university"
        | "architecture" => Museum,
        "performance & entertainment" => Stage,
        "sports & racing" => Sport,
        "park"
        | "parks & attractions"
        | "theme park"
        | "plaza"
        | "streets, squares & districts"
        | "landscapes and city plans" => Park,
        "building"
        | "historic buildings"
        | "civic"
        | "government & civic"
        | "offices & campuses"
        | "houses & apartments"
        | "conventions & exhibitions"
        | "other architecture"
        | "architecture and archaeological sites" => Building,
        "hotels, dining & retail" => Trade,
        "natural wonders" | "natural landmarks" | "wild landmarks" | "nature" => Nature,
        "monuments & public art"
        | "monument"
        | "monuments"
        | "monuments & memorials"
        | "memorials"
        | "fountains"
        | "art"
        | "statue"
        | "colossal statues"
        | "rock art" => Art,
        _ => Building,
    }
}

/// The entries whose category names the wrong type, or no one type.
const EXCEPTIONS: &[(LandmarkType, &[&str])] = &[
    (
        Ancient,
        &[
            "carnac-menec",
            "caesareum-alexandria",
            "istanbul-hippodrome",
            "kom-el-dikka-alexandria",
            "newgrange",
            "pharos-qaitbay",
            "qin-mausoleum",
            "royal-library-alexandria",
            "sacsayhuaman",
            "terracotta-warriors-museum",
        ],
    ),
    (
        Worship,
        &[
            "al-qarawiyyin",
            "bab-al-futuh-al-hakim",
            "baluarte-chapel",
            "borobudur",
            "cusco-cathedral",
            "dome-of-the-rock",
            "great-mosque-djenne",
            "harmandir-sahib",
            "delhi-gurudwara-bangla-sahib",
            "delhi-qutb-minar",
            "hwangnyongsa",
            "beihai-white-dagoba",
            "jaisalmer-jain",
            "kaaba-early",
            "kamakura-daibutsu",
            "kremlin-dormition",
            "lalibela-giyorgis",
            "mecca",
            "mont-saint-michel",
            "nara-daibutsu",
            "notre-dame-paris",
            "nyatapola",
            "pantheon-rome",
            "prambanan",
            "saint-louis-cathedral",
            "san-estevan",
            "shwedagon",
            "st-elijah-coober-pedy",
            "sultan-ahmed-mosque",
            "temple-of-heaven",
            "uqba-mosque",
            "wat-xieng-thong",
        ],
    ),
    (
        Fort,
        &[
            "agra-fort",
            "alhambra-vela",
            "azem-palace-damascus",
            "bourtange",
            "chateau-de-chambord",
            "citadel-of-damascus",
            "delhi-firoz-shah-kotla",
            "delhi-rashtrapati-bhavan",
            "edo-castle",
            "fifty-five-windows",
            "forbidden-city",
            "hadrians-wall",
            "haw-kham",
            "himeji",
            "istanbul-anadolu-hisari",
            "istanbul-dolmabahce-palace",
            "istanbul-rumeli-hisari",
            "istanbul-topkapi-palace",
            "jaisalmer-raj-mahal",
            "lamu-fort",
            "neuschwanstein",
            "osaka-castle",
            "palacio-nacional",
            "palmanova",
            "panmen-gate",
            "potala",
            "ras-el-tin-palace",
            "red-fort",
            "sao-sebastiao",
            "tiananmen-gate",
            "versailles",
            "versailles-grand-trianon",
            "versailles-petit-trianon",
            "westminster",
            "zanzibar-old-fort",
            "zhengyangmen",
        ],
    ),
    (
        Art,
        &["arc-de-triomphe", "brandenburg-gate", "gateway-arch"],
    ),
    (
        Tower,
        &[
            "beijing-drum-and-bell-towers",
            "burj-khalifa",
            "cctv-headquarters",
            "chrysler-building",
            "cn-tower",
            "istanbul-camlica-tower",
            "istanbul-galata-tower",
            "istanbul-maidens-tower",
            "marina-bay-sands",
            "petronas-towers",
            "pingyao-market-tower",
            "taipei-101",
            "tokyo-skytree",
            "tokyo-tower",
        ],
    ),
    (
        Engineering,
        &[
            "bingham-canyon",
            "cerro-rico-mine",
            "garzweiler-i",
            "garzweiler-ii",
            "hallstatt-salt-mine",
            "khewra-salt-mine",
            "llechwedd-slate-mine",
            "mir-mine",
            "naica-mine",
            "old-timers-mine",
            "turda-salt-mine",
            "wieliczka-salt-mine",
            "aghlabid-basins",
            "chua-cau",
            "istanbul-valens-aqueduct",
            "pont-du-gard",
            "segovia-aqueduct",
        ],
    ),
    (Transport, &["kansai", "twa-flight-center"]),
    (
        Museum,
        &[
            "cheomseongdae",
            "delhi-jantar-mantar",
            "newyorkcity-9-11-memorial-museum",
            "philadelphia-liberty-bell-center",
        ],
    ),
    (
        Stage,
        &[
            "elbphilharmonie",
            "hanoi-opera-house",
            "palacio-de-bellas-artes",
            "sydney-opera-house",
        ],
    ),
    (
        Park,
        &[
            "delhi-connaught-place",
            "delhi-hauz-khas",
            "delhi-lodhi-gardens",
            "hoan-kiem-turtle-tower",
            "london-eye",
            "national-mall",
            "rome-spanish-steps",
            "versailles-bassin-de-latone",
            "versailles-bosquets",
            "versailles-canal",
            "versailles-orangerie",
            "versailles-piece-d-eau-des-suisses",
            "versailles-transverse-canal",
        ],
    ),
    (
        Building,
        &[
            "acoma-rows",
            "baghdad",
            "casa-mila",
            "chouara",
            "dhaka-parliament",
            "djenne-market",
            "fallingwater",
            "ghadames-roofs",
            "gur-e-amir",
            "habitat-67",
            "ho-chi-minh-mausoleum",
            "melbourne-shrine-of-remembrance",
            "ming-tombs-changling",
            "paris-pantheon",
            "sydney-anzac-memorial",
            "taj-mahal",
            "taos-north",
            "taos-south",
            "washingtondc-thomas-jefferson-memorial",
        ],
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::landmarks::table::shipped;

    #[test]
    fn every_exception_names_a_landmark_and_changes_its_type_once() {
        for (kind, ids) in EXCEPTIONS {
            for id in *ids {
                let entry = shipped().entries.iter().find(|e| e.id == *id);
                let entry = entry.unwrap_or_else(|| panic!("{id} is no landmark"));
                assert_ne!(
                    of_category(&entry.category),
                    *kind,
                    "{id} needs no exception"
                );
                let listed = EXCEPTIONS.iter().filter(|(_, l)| l.contains(id)).count();
                assert_eq!(listed, 1, "{id} is listed twice");
            }
        }
    }

    #[test]
    fn every_type_has_landmarks_and_few_categories_are_unknown() {
        let wholes = || shipped().entries.iter().filter(|e| e.part_of.is_none());
        for kind in LandmarkType::ALL {
            let n = wholes().filter(|e| LandmarkType::of(e) == kind).count();
            println!("{:4} {}", n, kind.name());
            assert!(n >= 5, "{kind:?} has {n}");
        }
        // New categories fall to the buildings; the known ones that belong there are few.
        let known = [
            "building",
            "historic buildings",
            "civic",
            "government & civic",
            "offices & campuses",
            "houses & apartments",
            "conventions & exhibitions",
            "other architecture",
            "architecture and archaeological sites",
            "monuments and civic buildings",
        ];
        let unknown = wholes()
            .filter(|e| of_category(&e.category) == Building)
            .filter(|e| !known.contains(&e.category.to_lowercase().as_str()))
            .count();
        assert!(
            unknown * 20 < wholes().count(),
            "{unknown} unsorted landmarks"
        );
    }
}
