//! Fire hydrants along the streets (Tony, 2026-12-31: "Add fire hydrants to streets at close
//! range").
//!
//! The street data the game carries records no hydrants, so the city or the country and the year
//! say what stands there ([`Hydrants`]): the design ([`HydrantDesign`]), its paint and how much of
//! a city has them above the ground. Where they lie under a lid in the pavement, as in Britain,
//! Russia, Spain, Paris and most of Japan, there is nothing to see and so none here.
//!
//! From sources: Philadelphia's from the first years of the 1800s, an iron standpipe in a wooden
//! case of many sides, and the dry-barrel hydrant that has changed little since the 1850s
//! (Invention & Technology, "The Fire Hydrant"); New York's first in 1808 (Atlas Obscura), black
//! today under an aluminium bonnet (Typology City); San Francisco's white ones, whose tops tell of
//! the high-pressure mains since 1913 (Western Neighborhoods Project); Chicago's red ones, their
//! top flange painted by the size of the main (DNAinfo, 2017); Toronto's yellow ones with tops
//! painted by the flow (University of Toronto); the American standard of yellow or red barrels and
//! those tops (NFPA 291); Sapporo's yellow ones, above the ground for the snow (Ameblo,
//! "札幌市の黄色い消火栓"); Singapore's pillars since the 1920s (SCDF); Paris's 55 pillars beside
//! 11,099 under lids (Ville de Paris); and which countries keep theirs under lids (Wikipedia, "Fire
//! hydrant"). Los Angeles's, Boston's, Philadelphia's and Baltimore's paint is as people who live
//! there tell it. The other countries, paints, dates and shares are general knowledge, set to the
//! decade.

use crate::deep_time::YearCe;
use crate::geo::GeoDir;
use crate::settlement::city::sign_language::nearest_city_km;

/// The year (CE) from which a city has hydrants that stand above the ground.
pub const HYDRANTS_FROM_CE: YearCe = YearCe(1803.0);
/// How far (km) from its middle a city's own look reaches, over the country's.
const CITY_KM: f64 = 50.0;
/// How many of today's stood there while they were still wooden cases.
const CASED_SHARE: f64 = 0.3;

/// A hydrant's design.
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum HydrantDesign {
    /// An iron standpipe in an eight-sided wooden case, its nozzle through the front.
    Cased,
    /// A stout iron barrel under a domed bonnet, a nozzle on each side and a big one in front
    /// (North America's).
    Barrel,
    /// A slimmer, taller column under a cap, with two nozzles turned to the front (Europe's and
    /// Asia's).
    Pillar,
}

impl HydrantDesign {
    pub const ALL: [Self; 3] = [Self::Cased, Self::Barrel, Self::Pillar];
}

/// The paint of a hydrant, or of its top.
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum HydrantPaint {
    /// Bare boards.
    Timber,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    White,
    Silver,
    Black,
}

impl HydrantPaint {
    pub const ALL: [Self; 9] = [
        Self::Timber,
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::White,
        Self::Silver,
        Self::Black,
    ];

    pub fn colour(self) -> [u8; 3] {
        match self {
            Self::Timber => [124, 98, 70],
            Self::Red => [190, 34, 32],
            Self::Orange => [224, 104, 32],
            Self::Yellow => [240, 190, 34],
            Self::Green => [38, 112, 66],
            Self::Blue => [38, 88, 160],
            Self::White => [230, 230, 224],
            Self::Silver => [184, 188, 190],
            Self::Black => [36, 36, 38],
        }
    }
}

/// The hydrants of a place's streets.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Hydrants {
    pub design: HydrantDesign,
    pub body: HydrantPaint,
    /// The paints of the tops, each as common as it is often listed.
    pub tops: &'static [HydrantPaint],
    /// How much (0 to 1) of a city has a hydrant above the ground wherever one is due.
    pub share: f64,
}

impl Hydrants {
    /// The top's paint of the hydrant with the number `own` (0 to 1).
    pub fn top(&self, own: f64) -> HydrantPaint {
        let k = (own * self.tops.len() as f64) as usize;
        self.tops[k.min(self.tops.len() - 1)]
    }
}

/// What stands from a year on: the design, the body's paint and the tops'.
type Era = (YearCe, HydrantDesign, HydrantPaint, &'static [HydrantPaint]);

/// The tops painted by how much water comes, most of them for a good flow.
const BY_FLOW: &[HydrantPaint] = {
    use HydrantPaint::{Blue, Green, Orange, Red};
    &[Blue, Blue, Green, Green, Green, Orange, Red]
};
/// The year from which tops are painted by the flow.
const BY_FLOW_FROM_CE: YearCe = YearCe(1974.0);

/// The cities whose hydrants are not like their country's: the city and its country (as
/// `data/culture/cities/cities.json` names them), and the looks in the order they changed.
type City = (&'static str, &'static str, &'static [Era]);

const US: &str = "United States of America";

const CITIES: &[City] = {
    use HydrantDesign::{Barrel, Cased, Pillar};
    use HydrantPaint::{Black, Blue, Green, Orange, Red, Silver, Timber, White, Yellow};
    &[
        (
            "New York",
            US,
            &[
                (YearCe(1808.0), Cased, Timber, &[Timber]),
                (YearCe(1850.0), Barrel, Black, &[Black]),
                (YearCe(1920.0), Barrel, Black, &[Silver]),
            ],
        ),
        (
            "Philadelphia",
            US,
            &[
                (HYDRANTS_FROM_CE, Cased, Timber, &[Timber]),
                (YearCe(1850.0), Barrel, Red, &[Red]),
                (YearCe(1995.0), Barrel, Silver, &[Silver]),
            ],
        ),
        (
            "Boston",
            US,
            &[
                (YearCe(1850.0), Barrel, Black, &[Black]),
                (BY_FLOW_FROM_CE, Barrel, Black, BY_FLOW),
            ],
        ),
        (
            "Baltimore",
            US,
            &[(YearCe(1850.0), Barrel, Orange, &[Orange])],
        ),
        (
            "Chicago",
            US,
            &[
                (YearCe(1855.0), Barrel, Red, &[Red]),
                (
                    YearCe(1955.0),
                    Barrel,
                    Red,
                    &[Red, Red, Red, Yellow, Blue, White],
                ),
            ],
        ),
        (
            "Los Angeles",
            US,
            &[(YearCe(1880.0), Barrel, Yellow, &[Yellow])],
        ),
        (
            "San Francisco",
            US,
            &[
                (YearCe(1860.0), Barrel, White, &[White]),
                (
                    YearCe(1913.0),
                    Barrel,
                    White,
                    &[White, White, White, White, White, Blue, Red, Black, Green],
                ),
            ],
        ),
        (
            "Toronto",
            "Canada",
            &[
                (YearCe(1850.0), Barrel, Red, &[Red]),
                (YearCe(1998.0), Barrel, Yellow, BY_FLOW),
            ],
        ),
        (
            "Montreal",
            "Canada",
            &[(YearCe(1850.0), Barrel, Red, &[Red])],
        ),
        ("Quebec", "Canada", &[(YearCe(1850.0), Barrel, Red, &[Red])]),
        (
            "Sapporo",
            "Japan",
            &[(YearCe(1937.0), Pillar, Yellow, &[Yellow])],
        ),
        (
            "Hakodate",
            "Japan",
            &[(YearCe(1900.0), Pillar, Yellow, &[Yellow])],
        ),
    ]
};

/// The cities of countries in [`COUNTRIES`] whose own lie under lids.
const UNDER_LIDS: &[&str] = &["Paris"];

/// Countries with the same hydrants, how much of their cities has them above the ground, and the
/// looks in the order they changed. The rest have theirs under lids, or few.
type Country = (&'static [&'static str], f64, &'static [Era]);

const COUNTRIES: &[Country] = {
    use HydrantDesign::{Barrel, Pillar};
    use HydrantPaint::{Red, Silver, Yellow};
    &[
        // From 1950 on each city there has one of AMERICAN's paints instead.
        (&[US], 1.0, &[(YearCe(1850.0), Barrel, Red, &[Red, Silver])]),
        (
            &["Canada"],
            1.0,
            &[
                (YearCe(1850.0), Barrel, Red, &[Red]),
                (BY_FLOW_FROM_CE, Barrel, Yellow, BY_FLOW),
            ],
        ),
        (
            &["Puerto Rico"],
            0.8,
            &[(YearCe(1900.0), Barrel, Yellow, &[Yellow])],
        ),
        (
            &["Cuba", "Panama"],
            0.5,
            &[(YearCe(1905.0), Barrel, Red, &[Red])],
        ),
        (
            &["Philippines"],
            0.4,
            &[(YearCe(1910.0), Barrel, Red, &[Red])],
        ),
        (
            &["Chile", "Peru"],
            0.6,
            &[
                (YearCe(1920.0), Barrel, Red, &[Red]),
                (YearCe(1960.0), Barrel, Yellow, &[Yellow]),
            ],
        ),
        (
            &["Colombia", "Ecuador", "Venezuela"],
            0.5,
            &[(YearCe(1940.0), Barrel, Red, &[Red])],
        ),
        (
            &["Brazil", "Mexico"],
            0.2,
            &[(YearCe(1950.0), Barrel, Red, &[Red])],
        ),
        (&["France"], 0.4, &[(YearCe(1930.0), Pillar, Red, &[Red])]),
        (
            &["Austria", "Germany", "Italy"],
            0.2,
            &[(YearCe(1900.0), Pillar, Red, &[Red])],
        ),
        (
            &["Switzerland"],
            0.7,
            &[(YearCe(1890.0), Pillar, Red, &[Red])],
        ),
        (&["Portugal"], 0.4, &[(YearCe(1950.0), Pillar, Red, &[Red])]),
        (
            &[
                "Bosnia and Herzegovina",
                "Bulgaria",
                "Croatia",
                "Czech Republic",
                "Greece",
                "Hungary",
                "North Macedonia",
                "Poland",
                "Romania",
                "Serbia",
                "Slovakia",
                "Slovenia",
                "Turkey",
            ],
            0.3,
            &[(YearCe(1950.0), Pillar, Red, &[Red])],
        ),
        (
            &["Israel", "Kuwait", "Saudi Arabia"],
            0.5,
            &[(YearCe(1955.0), Pillar, Red, &[Red])],
        ),
        (&["China"], 0.6, &[(YearCe(1900.0), Pillar, Red, &[Red])]),
        (
            &["Republic of Korea"],
            0.5,
            &[(YearCe(1965.0), Pillar, Red, &[Red])],
        ),
        (&["Taiwan"], 0.4, &[(YearCe(1950.0), Pillar, Red, &[Red])]),
        (
            &["Singapore", "Malaysia"],
            0.7,
            &[(YearCe(1920.0), Pillar, Red, &[Red])],
        ),
        (
            &["Indonesia", "Thailand", "Vietnam"],
            0.4,
            &[(YearCe(1930.0), Pillar, Red, &[Red])],
        ),
    ]
};

/// The paints of the United States' other cities since [`AMERICAN_FROM_CE`], one to a city: a
/// body's, and its tops' before and since [`BY_FLOW_FROM_CE`].
const AMERICAN: [(HydrantPaint, [&[HydrantPaint]; 2]); 4] = {
    use HydrantPaint::{Blue, Red, Silver, White, Yellow};
    [
        (Yellow, [&[Yellow], BY_FLOW]),
        (Red, [&[Silver], &[Silver]]),
        (Red, [&[White], BY_FLOW]),
        (Silver, [&[Red], &[Blue]]),
    ]
};
const AMERICAN_FROM_CE: YearCe = YearCe(1950.0);

/// Which of [`AMERICAN`] `city` has: always the same.
fn american(city: &str, year: YearCe) -> (HydrantPaint, &'static [HydrantPaint]) {
    let sum = city
        .bytes()
        .fold(7u32, |sum, b| sum.wrapping_mul(31).wrapping_add(b.into()));
    let (body, tops) = AMERICAN[(sum >> 4) as usize % AMERICAN.len()];
    (body, tops[usize::from(year >= BY_FLOW_FROM_CE)])
}

/// The hydrants along the streets of the place at `geo` in `year`; none before their time, or
/// where they lie under the pavement.
pub fn hydrants(geo: GeoDir, year: YearCe) -> Option<Hydrants> {
    if year < HYDRANTS_FROM_CE {
        return None;
    }
    let (city, country, away_km) = nearest_city_km(geo, year)?;
    let near = away_km < CITY_KM;
    let own = CITIES
        .iter()
        .find(|c| near && c.0 == city && c.1 == country);
    if near && UNDER_LIDS.contains(&city) {
        return None;
    }
    let (share, eras) = match own {
        Some(own) => (1.0, own.2),
        None => {
            let shared = COUNTRIES.iter().find(|c| c.0.contains(&country))?;
            (shared.1, shared.2)
        }
    };
    let &(_, design, mut body, mut tops) = eras.iter().rev().find(|e| year >= e.0)?;
    let share = match design {
        HydrantDesign::Cased => share * CASED_SHARE,
        _ => share,
    };
    if own.is_none() && country == US && year >= AMERICAN_FROM_CE {
        (body, tops) = american(city, year);
    }
    Some(Hydrants {
        design,
        body,
        tops,
        share,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::latlon_to_geo;
    use HydrantDesign::*;
    use HydrantPaint::*;

    const NEW_YORK: (f64, f64) = (40.75, -73.98);
    const PHILADELPHIA: (f64, f64) = (39.95, -75.165);
    const LOS_ANGELES: (f64, f64) = (34.05, -118.25);
    const SAN_FRANCISCO: (f64, f64) = (37.78, -122.42);
    const CHICAGO: (f64, f64) = (41.88, -87.63);
    const TORONTO: (f64, f64) = (43.65, -79.38);
    const MONTREAL: (f64, f64) = (45.50, -73.57);
    const DENVER: (f64, f64) = (39.74, -104.99);
    const LONDON: (f64, f64) = (51.51, -0.13);
    const MOSCOW: (f64, f64) = (55.75, 37.62);
    const PARIS: (f64, f64) = (48.86, 2.35);
    const LYON: (f64, f64) = (45.76, 4.84);
    const TOKYO: (f64, f64) = (35.68, 139.69);
    const SAPPORO: (f64, f64) = (43.06, 141.35);
    const SHANGHAI: (f64, f64) = (31.23, 121.47);

    fn at((lat, lon): (f64, f64), year: f64) -> Option<Hydrants> {
        hydrants(latlon_to_geo(lat, lon), YearCe(year))
    }

    #[test]
    fn each_place_has_its_own_at_each_stop() {
        for (place, year, expected) in [
            (NEW_YORK, 1820.0, (Cased, Timber)),
            (NEW_YORK, 1857.0, (Barrel, Black)),
            (NEW_YORK, 2026.0, (Barrel, Black)),
            (PHILADELPHIA, 1820.0, (Cased, Timber)),
            (PHILADELPHIA, 1929.0, (Barrel, Red)),
            (LOS_ANGELES, 2026.0, (Barrel, Yellow)),
            (SAN_FRANCISCO, 1950.0, (Barrel, White)),
            (CHICAGO, 1991.0, (Barrel, Red)),
            (TORONTO, 1991.0, (Barrel, Red)),
            (TORONTO, 2026.0, (Barrel, Yellow)),
            (MONTREAL, 2026.0, (Barrel, Red)),
            (DENVER, 1929.0, (Barrel, Red)),
            (LYON, 1974.0, (Pillar, Red)),
            (SAPPORO, 2026.0, (Pillar, Yellow)),
            (SHANGHAI, 2026.0, (Pillar, Red)),
        ] {
            let h = at(place, year).unwrap_or_else(|| panic!("{place:?} in {year}"));
            assert_eq!((h.design, h.body), expected, "{place:?} in {year}");
        }
    }

    #[test]
    fn none_stand_before_their_time_or_where_they_lie_under_lids() {
        for (place, year) in [
            (NEW_YORK, 1776.0),
            (CHICAGO, 1820.0),
            (LYON, 1900.0),
            (LONDON, 2026.0),
            (MOSCOW, 2026.0),
            (PARIS, 2026.0),
            (TOKYO, 2026.0),
        ] {
            assert_eq!(at(place, year), None, "{place:?} in {year}");
        }
    }

    #[test]
    fn a_top_is_one_of_its_places() {
        let new_york = at(NEW_YORK, 2026.0).unwrap();
        assert_eq!(new_york.share, 1.0);
        assert_eq!(at(NEW_YORK, 1820.0).unwrap().share, CASED_SHARE);
        assert_eq!([0.0, 0.5, 1.0].map(|own| new_york.top(own)), [Silver; 3]);
        let toronto = at(TORONTO, 2026.0).unwrap();
        let tops: Vec<_> = (0..70).map(|k| toronto.top(f64::from(k) / 70.0)).collect();
        for top in [Blue, Green, Orange, Red] {
            assert!(tops.contains(&top), "{top:?}");
        }
    }

    #[test]
    fn american_cities_differ_and_keep_their_paint() {
        let cities = crate::settlement::recorded::shipped_cities();
        let american = cities.iter().filter(|c| c.country == US);
        let bodies: std::collections::BTreeSet<_> = american
            .map(|c| super::american(&c.name, YearCe(2026.0)).0)
            .collect();
        assert_eq!(
            bodies.into_iter().collect::<Vec<_>>(),
            [Red, Yellow, Silver]
        );
        let body = |year| at(DENVER, year).unwrap().body;
        assert_eq!(body(1950.0), body(2026.0));
    }

    #[test]
    fn the_tables_name_known_places_once_and_run_in_order() {
        let cities = crate::settlement::recorded::shipped_cities();
        for &(name, country, _) in CITIES {
            let known = |c: &&_| {
                let c: &crate::settlement::recorded::RecordedCity = c;
                c.name == name && c.country == country
            };
            assert!(cities.iter().find(known).is_some(), "{name}");
        }
        for name in UNDER_LIDS {
            assert!(cities.iter().any(|c| c.name == *name), "{name}");
        }
        let mut named: Vec<&str> = COUNTRIES.iter().flat_map(|c| c.0).copied().collect();
        for country in &named {
            assert!(cities.iter().any(|c| c.country == *country), "{country}");
        }
        named.sort_unstable();
        let all = named.len();
        named.dedup();
        assert_eq!(named.len(), all, "a country is in two rows");
        for share in COUNTRIES.iter().map(|c| c.1) {
            assert!(share > 0.0 && share <= 1.0);
        }
        let eras = CITIES.iter().map(|c| c.2);
        for eras in eras.chain(COUNTRIES.iter().map(|c| c.2)) {
            assert!(eras.windows(2).all(|w| w[0].0 < w[1].0));
            assert!(
                eras.iter()
                    .all(|e| e.0 >= HYDRANTS_FROM_CE && !e.3.is_empty())
            );
        }
    }
}
