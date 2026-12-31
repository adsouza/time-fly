//! The trees along a city's streets, each in a low railing (Tony, 2026-12-28: "spaced out nicely
//! from each other, with little railings around them", and "Don't restrict trees only to the
//! present").
//!
//! **When and where.** From [`COMMON_FROM_CE`] cities everywhere plant their kerbed streets, few at
//! first and then more ([`COMMON`]): Haussmann's Paris went from 50,000 street trees to 95,000,
//! Washington planted 60,000 in the late 1800s, Melbourne began in the 1870s, and Yokohama's
//! Bashamichi had its willows and pines in 1867. Before that only some had them ([`EARLY`]):
//!
//! - **Chang'an**: officials were told in 763 and 766 to plant its twenty-five main streets, and in
//!   788 to do it with pagoda trees, not elms (Tudelft, IPHS 7626).
//! - **Kaifeng**: peach, plum, pear and apricot along the Imperial Street's canals until 1127
//!   (Meng Yuanlao; Nottingham repository 794882).
//! - **Beijing**: Kublai's capital had them two paces apart on both sides of its public roads
//!   (Arboriculture & Urban Forestry 18:3).
//! - **The Low Countries**: limes along Antwerp's canals in the 1400s and Utrecht's from 1659;
//!   Evelyn found Amsterdam's Keizersgracht lined in 1641 (Woudstra, White Rose 185090).
//! - **Isfahan**: rows of planes down the Chahar Bagh from the early 1600s.
//! - **Paris**: the Grands Boulevards, planted from 1670 (paris.fr). **Berlin**: Unter den Linden.
//! - **New York**: Kalm (published 1750) saw trees "in the chief streets", and Burnaby in 1759 a
//!   row before most houses on Broadway (National Humanities Center). **Charleston**: allowed by
//!   its street law of 1750, each in "a little wooden box" against the horses (Charleston County
//!   Public Library). **Philadelphia** and then other American cities after the Revolution.
//!
//! **Which kinds** ([`StreetTrees::kind`]): broadleaved trees nearly everywhere (planes, limes,
//! elms); ginkgos too in East Asia since about 1900, and flowering cherries in Japan, where they
//! also line the canals, and South Korea (cherries have been Japan's second street tree since at
//! least 1987, after the ginkgo: NILIM Technical Note 1050); palms on the coasts and in the deserts of the
//! warm lands; eucalypts in Australia; and jacarandas in the cities they are known for
//! ([`JACARANDAS`]): Pretoria from 1906 (theheritageportal.co.za), Buenos Aires under Carlos Thays
//! (matadornetwork.com/es), Mexico City under Pascual Ortiz Rubio (mexiconewsdaily.com), southern
//! California from Kate Sessions's nursery (laist.com). The shares, and the other cities' years, are
//! Claude's own.
//!
//! **How they are kept** ([`Guard`]): in timber before iron was cheap, in low iron railings after.
//! New York's rules today ask for at least 18 inches of height and a foot from the kerb
//! (nycstreetdesign.info).

use crate::deep_time::YearCe;
use crate::geo::GeoDir;
use crate::region::biome::BiomeClass;
use crate::settlement::city::sign_language::nearest_city;

/// The year (CE) from which cities everywhere plant trees along their streets.
pub const COMMON_FROM_CE: YearCe = YearCe(1850.0);
/// The share of a city's wide streets, and of its side streets, with trees in the years from
/// [`COMMON_FROM_CE`] on, and evenly between them.
const COMMON: [(YearCe, [f64; 2]); 4] = [
    (COMMON_FROM_CE, [0.45, 0.10]),
    (YearCe(1900.0), [0.65, 0.30]),
    (YearCe(1950.0), [0.75, 0.40]),
    (YearCe(2000.0), [0.90, 0.60]),
];
/// The year from which East Asia's streets have ginkgos among their trees.
const GINKGOS_FROM_CE: YearCe = YearCe(1900.0);
/// The year from which Japan's streets and canals have flowering cherries among their trees, and
/// South Korea's streets.
const CHERRIES_FROM_CE: YearCe = YearCe(1890.0);
const KOREAN_CHERRIES_FROM_CE: YearCe = YearCe(1960.0);
/// The cities known for their jacarandas, the year from which their streets have them, and the share
/// of the street trees they are.
const JACARANDAS: [(&str, YearCe, f64); 8] = [
    ("Pretoria", YearCe(1906.0), 0.75),
    ("Johannesburg", YearCe(1910.0), 0.3),
    ("Buenos Aires", YearCe(1895.0), 0.25),
    ("Mexico City", YearCe(1932.0), 0.35),
    ("Brisbane", YearCe(1900.0), 0.3),
    ("Sydney", YearCe(1900.0), 0.15),
    ("Los Angeles", YearCe(1920.0), 0.25),
    ("San Diego", YearCe(1900.0), 0.25),
];
/// The year from which a street tree's railing is iron.
const IRON_FROM_CE: YearCe = COMMON_FROM_CE;

/// Where an early planting stood.
enum Place {
    City(&'static str),
    Country(&'static str),
}

/// Trees along the streets before they were common.
struct Early {
    place: Place,
    /// The years they stood, as far as [`COMMON`] doesn't take over.
    years: [f64; 2],
    /// The share of the wide streets and of the side streets that had them.
    share: [f64; 2],
}

const fn early(place: Place, from: f64, until: f64, share: [f64; 2]) -> Early {
    Early {
        place,
        years: [from, until],
        share,
    }
}

/// The names are those of `data/culture/cities/cities.json`.
const EARLY: &[Early] = &[
    early(Place::City("Xian"), 740.0, 904.0, [1.0, 0.0]),
    early(Place::City("Kaifeng"), 960.0, 1127.0, [0.6, 0.0]),
    early(Place::City("Beijing"), 1267.0, f64::INFINITY, [0.9, 0.1]),
    early(Place::City("Antwerp"), 1400.0, f64::INFINITY, [0.5, 0.2]),
    early(
        Place::Country("Netherlands"),
        1600.0,
        f64::INFINITY,
        [0.8, 0.5],
    ),
    early(Place::City("Esfahan"), 1602.0, f64::INFINITY, [0.8, 0.0]),
    early(Place::City("Paris"), 1670.0, f64::INFINITY, [0.6, 0.0]),
    early(Place::City("Berlin"), 1680.0, f64::INFINITY, [0.5, 0.0]),
    early(Place::City("New York"), 1740.0, f64::INFINITY, [0.7, 0.1]),
    early(Place::City("Charleston"), 1750.0, f64::INFINITY, [0.5, 0.2]),
    early(
        Place::Country("United States of America"),
        1783.0,
        f64::INFINITY,
        [0.4, 0.15],
    ),
];

/// The low railing round a street tree.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Guard {
    /// Rails on short posts, of wood.
    Timber,
    /// A row of iron hoops.
    Hoops,
    /// Upright iron bars under a rail.
    Pickets,
    /// Two iron rails between posts with round heads.
    Rails,
}

impl Guard {
    pub const ALL: [Self; 4] = [Self::Timber, Self::Hoops, Self::Pickets, Self::Rails];

    /// The railing of a neighbourhood in `year`, by its `dice` in 0..1.
    pub fn of(year: YearCe, dice: f64) -> Self {
        if year < IRON_FROM_CE {
            Self::Timber
        } else if dice < 0.45 {
            Self::Hoops
        } else if dice < 0.75 {
            Self::Pickets
        } else {
            Self::Rails
        }
    }
}

/// What is planted along a street.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum StreetTreeKind {
    /// A plane, lime, elm or the like.
    Broadleaf,
    Ginkgo,
    Palm,
    Eucalyptus,
    /// In blossom.
    Cherry,
    /// In flower.
    Jacaranda,
}

/// How a place plants its streets.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct StreetTrees {
    /// The share (0..1) of its wide streets, and of its side streets, that have trees.
    pub share: [f64; 2],
    /// Whether they line its canals too, and with what where that isn't one of the streets' kinds.
    pub quays: bool,
    quay_kind: Option<StreetTreeKind>,
    /// The share (0..1) of its trees that are jacarandas.
    jacarandas: f64,
    /// The kinds, each with its share of the streets.
    kinds: &'static [(StreetTreeKind, f64)],
}

impl StreetTrees {
    /// The kind of tree along a street, by its `dice` in 0..1.
    pub fn kind(&self, dice: f64) -> StreetTreeKind {
        if dice < self.jacarandas {
            return StreetTreeKind::Jacaranda;
        }
        let mut left = (dice - self.jacarandas) / (1.0 - self.jacarandas);
        for &(kind, share) in self.kinds {
            left -= share;
            if left < 0.0 {
                return kind;
            }
        }
        self.kinds[0].0
    }

    /// The kind along a canal's quay, by its `dice` in 0..1.
    pub fn quay_kind(&self, dice: f64) -> StreetTreeKind {
        self.quay_kind.unwrap_or_else(|| self.kind(dice))
    }
}

/// Whether any place has trees along its streets in `year`.
pub fn any_in(year: YearCe) -> bool {
    year >= COMMON_FROM_CE || EARLY.iter().any(|e| in_years(e, year))
}

fn in_years(e: &Early, year: YearCe) -> bool {
    year >= YearCe(e.years[0]) && year <= YearCe(e.years[1])
}

/// How the place at `geo`, in `biome`, plants its streets in `year`; `None` where it doesn't.
pub fn street_trees(geo: GeoDir, year: YearCe, biome: BiomeClass) -> Option<StreetTrees> {
    let thriving = match biome {
        BiomeClass::IceCap | BiomeClass::Tundra => return None,
        BiomeClass::HotDesert | BiomeClass::ColdDesert | BiomeClass::Alpine => 0.6,
        BiomeClass::Boreal | BiomeClass::Steppe => 0.8,
        _ => 1.0,
    };
    let (city, country) = nearest_city(geo, year)?;
    let mut share = common(year).map(|s| s * thriving);
    for e in EARLY.iter().filter(|e| in_years(e, year)) {
        let here = match e.place {
            Place::City(name) => name == city,
            Place::Country(name) => name == country,
        };
        if here {
            share = std::array::from_fn(|i| share[i].max(e.share[i]));
        }
    }
    let cherries = country == "Japan" && year >= CHERRIES_FROM_CE;
    (share[0] > 0.0).then(|| StreetTrees {
        share,
        quays: cherries || matches!(country, "Netherlands" | "Belgium"),
        quay_kind: cherries.then_some(StreetTreeKind::Cherry),
        jacarandas: jacarandas(city, year),
        kinds: kinds(country, year, biome),
    })
}

/// [`COMMON`] in `year`: nothing before it.
fn common(year: YearCe) -> [f64; 2] {
    if year < COMMON_FROM_CE {
        return [0.0; 2];
    }
    let after = COMMON.iter().position(|&(from, _)| year < from);
    let Some(k) = after else {
        return COMMON[COMMON.len() - 1].1;
    };
    let ((from, a), (to, b)) = (COMMON[k - 1], COMMON[k]);
    let t = (year - from) / (to - from);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// The share of `city`'s street trees that are jacarandas in `year`.
fn jacarandas(city: &str, year: YearCe) -> f64 {
    let here = |&&(name, from, _): &&(&str, YearCe, f64)| name == city && year >= from;
    JACARANDAS
        .iter()
        .find(here)
        .map_or(0.0, |&(.., share)| share)
}

fn kinds(country: &str, year: YearCe, biome: BiomeClass) -> &'static [(StreetTreeKind, f64)] {
    use StreetTreeKind::{Broadleaf, Cherry, Eucalyptus, Ginkgo, Palm};
    let asia = matches!(
        country,
        "Japan" | "China" | "Republic of Korea" | "Dem. People's Republic of Korea"
    );
    let warm = matches!(
        biome,
        BiomeClass::HotDesert
            | BiomeClass::Mediterranean
            | BiomeClass::TropicalRainforest
            | BiomeClass::MonsoonSavanna
    );
    match country {
        "Australia" => &[(Broadleaf, 0.65), (Eucalyptus, 0.35)],
        "Japan" if !warm && year >= GINKGOS_FROM_CE => {
            &[(Broadleaf, 0.45), (Ginkgo, 0.3), (Cherry, 0.25)]
        }
        "Republic of Korea" if !warm && year >= KOREAN_CHERRIES_FROM_CE => {
            &[(Broadleaf, 0.45), (Ginkgo, 0.3), (Cherry, 0.25)]
        }
        _ if asia && !warm && year >= GINKGOS_FROM_CE => &[(Broadleaf, 0.65), (Ginkgo, 0.35)],
        // Avenues of palms came with the resorts and boulevards of the later 1800s.
        _ if year < COMMON_FROM_CE => &[(Broadleaf, 1.0)],
        _ if biome == BiomeClass::HotDesert => &[(Palm, 0.5), (Broadleaf, 0.5)],
        _ if warm => &[(Broadleaf, 0.75), (Palm, 0.25)],
        _ => &[(Broadleaf, 1.0)],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::latlon_to_geo;
    use BiomeClass::{HotDesert, Mediterranean, MonsoonSavanna, TemperateBroadleaf};

    fn at(lat: f64, lon: f64, year: f64, biome: BiomeClass) -> Option<StreetTrees> {
        street_trees(latlon_to_geo(lat, lon), YearCe(year), biome)
    }

    #[test]
    fn older_streets_have_trees_where_they_are_recorded() {
        let wide = |lat, lon, year| {
            at(lat, lon, year, TemperateBroadleaf).map_or(0.0, |t: StreetTrees| t.share[0])
        };
        for (place, lat, lon, year, before) in [
            ("Chang'an", 34.26, 108.94, 800.0, 600.0),
            ("Kaifeng", 34.80, 114.35, 1050.0, 900.0),
            ("Beijing", 39.91, 116.40, 1526.0, 1100.0),
            ("Amsterdam", 52.37, 4.90, 1650.0, 1526.0),
            ("Paris", 48.86, 2.35, 1776.0, 1526.0),
            ("Berlin", 52.52, 13.41, 1776.0, 1650.0),
            ("New York", 40.71, -74.01, 1776.0, 1700.0),
            ("Charleston", 32.78, -79.93, 1857.0, 1700.0),
        ] {
            assert!(wide(lat, lon, year) >= 0.4, "{place} in {year}");
            assert_eq!(wide(lat, lon, before), 0.0, "{place} in {before}");
            assert!(any_in(YearCe(year)));
        }
        let quays = |lat, lon| at(lat, lon, 1900.0, TemperateBroadleaf).is_some_and(|t| t.quays);
        assert!(quays(52.37, 4.90) && !quays(51.51, -0.13));
        // London had none to speak of before the Victorians.
        assert_eq!(wide(51.51, -0.13, 1776.0), 0.0);
        assert!(!any_in(YearCe(100.0)));
    }

    #[test]
    fn streets_are_planted_more_as_the_years_pass_and_the_wide_ones_first() {
        let share = |year| at(51.51, -0.13, year, TemperateBroadleaf).unwrap().share;
        let years = [1850.0, 1857.0, 1900.0, 1929.0, 1991.0, 2026.0];
        for pair in years.windows(2) {
            let (a, b) = (share(pair[0]), share(pair[1]));
            assert!(a[0] < b[0] && a[1] < b[1], "{pair:?}: {a:?} {b:?}");
        }
        assert!(years.iter().all(|&y| share(y)[0] > share(y)[1]));
        assert_eq!(share(2026.0), COMMON[3].1);
        assert!(at(69.65, 18.96, 2026.0, BiomeClass::Tundra).is_none());
    }

    #[test]
    fn each_place_has_its_own_kinds() {
        use StreetTreeKind::{Broadleaf, Cherry, Eucalyptus, Ginkgo, Jacaranda, Palm};
        let has = |t: &StreetTrees, kind| (0..100).any(|k| t.kind(f64::from(k) / 100.0) == kind);
        let london = at(51.51, -0.13, 2026.0, TemperateBroadleaf).unwrap();
        assert!([Ginkgo, Palm, Eucalyptus].iter().all(|&k| !has(&london, k)));
        for (lat, lon, biome, kind) in [
            (35.68, 139.76, TemperateBroadleaf, Ginkgo),
            (35.68, 139.76, TemperateBroadleaf, Cherry),
            (37.55, 126.99, TemperateBroadleaf, Cherry),
            (-37.81, 144.96, TemperateBroadleaf, Eucalyptus),
            (30.04, 31.24, HotDesert, Palm),
            (41.39, 2.17, Mediterranean, Palm),
            (-25.75, 28.19, MonsoonSavanna, Jacaranda),
            (-34.61, -58.38, TemperateBroadleaf, Jacaranda),
            (19.43, -99.13, MonsoonSavanna, Jacaranda),
            (34.05, -118.24, Mediterranean, Jacaranda),
        ] {
            let trees = at(lat, lon, 2026.0, biome).unwrap();
            assert!(has(&trees, kind) && has(&trees, Broadleaf), "{kind:?}");
        }
        let pretoria = at(-25.75, 28.19, 1900.0, MonsoonSavanna).unwrap();
        assert!(!has(&pretoria, Jacaranda) && !has(&london, Jacaranda));
        let tokyo = at(35.68, 139.76, 1880.0, TemperateBroadleaf).unwrap();
        assert!(!has(&tokyo, Ginkgo) && !has(&tokyo, Cherry) && !tokyo.quays);
        // Its canals are lined with cherries; Amsterdam's are not.
        let tokyo = at(35.68, 139.76, 1929.0, TemperateBroadleaf).unwrap();
        assert!(tokyo.quays && tokyo.quay_kind(0.0) == Cherry);
        let amsterdam = at(52.37, 4.90, 1929.0, TemperateBroadleaf).unwrap();
        assert_eq!(amsterdam.quay_kind(0.0), Broadleaf);
    }

    #[test]
    fn the_railings_are_timber_before_iron() {
        let all = |year| (0..20).map(move |k| Guard::of(YearCe(year), f64::from(k) / 20.0));
        assert!(all(1776.0).all(|g| g == Guard::Timber));
        for iron in [Guard::Hoops, Guard::Pickets, Guard::Rails] {
            assert!(all(1857.0).any(|g| g == iron), "{iron:?}");
        }
        assert!(all(1857.0).all(|g| g != Guard::Timber));
    }
}
