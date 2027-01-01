//! How light and dark the people of a place were at a date (Tony, 2026-12-30: "prior to that
//! people in most of the world would have had similar skin tones, especially before the Atlantic
//! slave trade, although the Mediterranean and South asia would have had a mix even a few
//! thousand years ago").
//!
//! - From [`FROM_ALL_OVER`] on a place's people are as mixed as they are today.
//! - Before that most peoples keep within a narrow band of their own. More than one people share
//!   the lands that conquest, settlement and the slave trade brought them to: the Americas from
//!   1492, the Cape from 1652, Australia from 1788 and New Zealand from 1840. The Mediterranean's
//!   shores, the Middle East and South Asia are mixed as far back as there are towns.
//! - Before 3000 BCE it goes by the latitude and what ancient DNA tells. Nearly all of Europe's
//!   foragers were dark, its first farmers less so, and most of its people were pale only from
//!   about 1000 BCE (Perretti et al. 2025, *Inference of human pigmentation from ancient DNA by
//!   genotype likelihoods*). East Asia's lightened apart from Europe's (*A genetic mechanism for
//!   convergent skin lightening*, Molecular Biology and Evolution 33, 2016); its date here is a
//!   guess.
//!
//! The shares of peoples are rough, and so are the bands.

use super::world_parts::{WorldPart, world_part};
use crate::deep_time::{YearCe, YearsBp};
use crate::geo::{GeoDir, geo_to_latlon};

/// A people: their lightest and darkest skin, in percent of the way from the palest to the
/// darkest there is, and how many of a place's they are, by weight.
pub type People = ([u8; 2], u8);

/// The peoples of a place; those of no weight are left out.
pub type Peoples = [People; 3];

/// The year from which towns have people from all over.
pub const FROM_ALL_OVER: YearCe = YearCe(1965.0);

const NOBODY: People = ([0, 100], 0);

const fn one(band: [u8; 2]) -> Peoples {
    [(band, 100), NOBODY, NOBODY]
}

const fn two(a: People, b: People) -> Peoples {
    [a, b, NOBODY]
}

/// Europe's settlers overseas, and the Africans they enslaved and their children.
const SETTLERS: [u8; 2] = [0, 26];
const ENSLAVED: [u8; 2] = [62, 100];

/// The peoples about `geo` at `age`.
pub fn peoples_at(geo: GeoDir, age: YearsBp) -> Peoples {
    let at = geo_to_latlon(geo).into();
    peoples(world_part(geo, age), at, age.date())
}

/// The peoples of a `[lat, lon]` in `part` of the world in `year`.
pub fn peoples(part: WorldPart, at: [f64; 2], year: YearCe) -> Peoples {
    match part {
        // Those who winter there now are from all over.
        WorldPart::Ice => one([0, 100]),
        WorldPart::Beasts | WorldPart::FirstPeople => one(first(at, year)),
        _ if year >= FROM_ALL_OVER => one(today(part)),
        _ => shared(part, at, year).unwrap_or_else(|| settled(part, at, year)),
    }
}

/// Everyone of `part` today.
fn today(part: WorldPart) -> [u8; 2] {
    use WorldPart as P;
    match part {
        P::WestAfrica => [65, 100],
        P::SouthernAfrica => [60, 100],
        P::MiddleEast => [15, 60],
        P::Steppe => [5, 40],
        P::NorthIndia => [30, 75],
        P::Bengal => [40, 85],
        P::SouthIndia => [50, 95],
        P::Himalaya => [15, 55],
        P::China => [0, 40],
        P::JapanKorea => [0, 35],
        P::SoutheastAsia => [15, 60],
        P::IslandSoutheastAsia => [20, 65],
        P::EasternEurope => [0, 30],
        P::Mediterranean => [5, 50],
        P::Inuit => [15, 45],
        P::NorthAmericaFirst | P::MesoamericaFirst | P::AndesFirst | P::LowlandsFirst => [25, 60],
        P::CentralAmerica | P::Andes => [10, 70],
        P::Plains => [0, 55],
        P::Pacific => [40, 80],
        P::NorthernEurope
        | P::Australia
        | P::NorthAmerica
        | P::Brazil
        | P::Caribbean
        | P::Ice
        | P::FirstPeople
        | P::Beasts => [0, 100],
    }
}

/// The lands that people of more than one continent shared before [`FROM_ALL_OVER`].
fn shared(part: WorldPart, [lat, lon]: [f64; 2], YearCe(year): YearCe) -> Option<Peoples> {
    use WorldPart as P;
    Some(match part {
        P::NorthAmerica if lat < 38.0 && lon > -100.0 => {
            [(SETTLERS, 64), (ENSLAVED, 33), ([28, 55], 3)]
        }
        P::NorthAmerica if lat < 45.0 => [(SETTLERS, 90), (ENSLAVED, 7), ([28, 55], 3)],
        P::NorthAmerica => [(SETTLERS, 91), (ENSLAVED, 1), ([28, 55], 8)],
        P::CentralAmerica => [([28, 60], 78), ([4, 30], 15), (ENSLAVED, 7)],
        P::Caribbean => [(ENSLAVED, 72), ([4, 30], 18), ([34, 66], 10)],
        P::Brazil => [([4, 34], 38), (ENSLAVED, 34), ([32, 64], 28)],
        P::Andes => [([32, 60], 76), ([4, 30], 18), (ENSLAVED, 6)],
        P::Plains => [([4, 32], 70), ([28, 56], 24), (ENSLAVED, 6)],
        P::SouthernAfrica if lat < -22.0 && lon < 36.0 && year >= 1652.0 => {
            [([62, 96], 78), (SETTLERS, 16), ([34, 64], 6)]
        }
        P::Australia if year >= 1788.0 => two((SETTLERS, 95), ([66, 94], 5)),
        P::Pacific if lat < -33.0 && lon > 160.0 && year >= 1840.0 => {
            two((SETTLERS, 85), ([38, 62], 15))
        }
        // From the Nile and over the desert, by Carthage's, Rome's and the caliphs' roads.
        P::Mediterranean => two(([8, 42], 90), ([48, 92], 10)),
        P::MiddleEast if lat < 24.0 && (24.0..38.0).contains(&lon) => {
            two(([62, 96], 82), ([24, 58], 18))
        }
        P::MiddleEast => two(([16, 54], 86), ([58, 94], 14)),
        _ => return None,
    })
}

/// The people of a land mostly of one people.
fn settled(part: WorldPart, [lat, lon]: [f64; 2], YearCe(year): YearCe) -> Peoples {
    use WorldPart as P;
    let south = lat < -22.0 && lon < 36.0;
    one(match part {
        // The Cape's first herders and hunters.
        P::SouthernAfrica if south && year < 300.0 => [42, 66],
        // From over the ocean as much as from Africa.
        P::SouthernAfrica if lon > 43.0 && lat < -11.0 => [44, 90],
        P::China if lat < 30.0 => [12, 36],
        P::NorthernEurope | P::EasternEurope if year < -1000.0 => [10, 52],
        // Melanesia's, and the open ocean's.
        P::Pacific if (128.0..=180.0).contains(&lon) && (-24.0..0.0).contains(&lat) => [66, 98],
        P::Pacific => [38, 66],
        _ => usual(part),
    })
}

/// The people of most of `part` before [`FROM_ALL_OVER`].
fn usual(part: WorldPart) -> [u8; 2] {
    use WorldPart as P;
    match part {
        P::WestAfrica => [74, 100],
        P::SouthernAfrica => [66, 98],
        P::Steppe => [10, 36],
        P::NorthIndia => [30, 78],
        P::Bengal => [42, 84],
        P::SouthIndia => [52, 96],
        P::Himalaya => [20, 48],
        P::China | P::JapanKorea => [4, 28],
        P::SoutheastAsia => [22, 50],
        P::IslandSoutheastAsia => [30, 58],
        P::NorthernEurope => [0, 22],
        P::EasternEurope => [0, 24],
        P::Inuit => [24, 46],
        P::NorthAmericaFirst => [28, 54],
        P::MesoamericaFirst | P::AndesFirst => [32, 60],
        P::LowlandsFirst => [34, 62],
        P::Australia => [66, 94],
        _ => today(part),
    }
}

/// The people of a place before there were towns.
fn first([lat, lon]: [f64; 2], YearCe(year): YearCe) -> [u8; 2] {
    if (-170.0..-30.0).contains(&lon) {
        return [30, 58];
    }
    let africa = (-20.0..52.0).contains(&lon) && lat < if lon < 33.0 { 36.0 } else { 14.0 };
    if africa {
        return match lat {
            ..-22.0 => [42, 72],
            ..18.0 => [68, 100],
            _ => [46, 80],
        };
    }
    match (lat, lon) {
        // Australia, New Guinea and the islands about them.
        (..=0.0, 112.0..) => [68, 98],
        (_, ..62.0) if lat >= 36.0 => match year {
            ..-6500.0 => [50, 82],
            _ => [20, 62],
        },
        (_, ..62.0) if year < -8000.0 => [42, 74],
        (_, ..62.0) => [24, 62],
        (..34.0, ..92.0) => [54, 94],
        (..23.0, _) => [48, 80],
        _ if year < -28_000.0 => [44, 74],
        _ if year < -10_000.0 => [22, 50],
        _ => [12, 40],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::latlon_to_geo;

    fn at(lat: f64, lon: f64, year: i32) -> Peoples {
        peoples_at(latlon_to_geo(lat, lon), YearsBp::of_year(year))
    }

    /// From the lightest to the darkest of them all.
    fn reach(all: Peoples) -> u8 {
        let there = || all.iter().filter(|p| p.1 > 0);
        let dark = there().map(|p| p.0[1]).max().unwrap();
        dark - there().map(|p| p.0[0]).min().unwrap()
    }

    #[test]
    fn most_places_had_people_much_alike() {
        for (place, lat, lon) in [
            ("London", 51.5, -0.12),
            ("Kyoto", 35.0, 135.8),
            ("Beijing", 39.9, 116.4),
            ("Bamako", 12.6, -8.0),
            ("Moscow", 55.75, 37.6),
            ("Samarkand", 39.65, 66.96),
        ] {
            for year in [-500, 960, 1526, 1857, 1929] {
                assert!(reach(at(lat, lon, year)) <= 36, "{place} in {year}");
            }
        }
        // And all over the Americas until the ships came.
        for (lat, lon) in [(40.7, -74.0), (19.4, -99.1), (-13.5, -72.0), (-3.1, -60.0)] {
            for year in [-9_000, -500, 960, 1400] {
                assert!(reach(at(lat, lon, year)) <= 30, "{lat} {lon} in {year}");
            }
        }
    }

    #[test]
    fn some_were_mixed_long_ago() {
        for (place, lat, lon) in [
            ("Rome", 41.9, 12.5),
            ("Alexandria", 31.2, 29.9),
            ("Patna", 25.6, 85.1),
        ] {
            let ancient = reach(at(lat, lon, -500));
            assert!(ancient > 40, "{place}: {ancient}");
        }
        assert!(reach(at(23.1, -82.4, 1776)) > 80, "Havana");
        assert!(reach(at(32.8, -79.9, 1857)) > 80, "Charleston");
    }

    #[test]
    fn todays_cities_have_everyone() {
        for (lat, lon) in [(51.5, -0.12), (40.75, -74.0), (-33.9, 151.2)] {
            for year in [1974, 1991, 2026] {
                assert_eq!(at(lat, lon, year), one([0, 100]), "{lat} {lon} {year}");
            }
        }
    }

    #[test]
    fn europe_grew_pale_late() {
        let there = |year| at(48.9, 2.3, year)[0].0;
        let [foragers, farmers, bronze, rome] = [-19_000, -4_500, -2_000, 100].map(there);
        assert!(foragers[0] >= 50, "{foragers:?}");
        assert!(farmers[1] < foragers[1] && farmers[0] < foragers[0]);
        assert!(bronze[1] < farmers[1] && rome[1] < bronze[1]);
    }

    #[test]
    fn a_band_is_from_light_to_dark() {
        for lat in (-55..75).step_by(10) {
            for lon in (-175..180).step_by(15) {
                for year in [-298_000, -98_000, -19_000, -6_000, -1_000, 1000, 1857, 2026] {
                    let all = at(f64::from(lat), f64::from(lon), year);
                    let whole = all.iter().map(|p| u32::from(p.1)).sum::<u32>();
                    assert!(whole > 0, "{lat} {lon} {year}");
                    assert!(all.iter().all(|([a, b], _)| a < b && *b <= 100));
                }
            }
        }
    }

    #[test]
    fn erectus_camps_at_1ma_use_latitude_bands() {
        let africa = peoples_at(latlon_to_geo(-2.99, 35.35), YearsBp(1_000_000.0));
        let eurasia = peoples_at(latlon_to_geo(41.33, 44.20), YearsBp(1_000_000.0));
        assert_ne!(africa[0].0, [0, 100]);
        assert_ne!(eurasia[0].0, [0, 100]);
        assert!(africa[0].0[0] >= 60);
    }
}
