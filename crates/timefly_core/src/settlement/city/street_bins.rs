//! Litter and recycling bins at street corners (Tony, 2026-12-28: "garbage/recycling bins at
//! street corners").
//!
//! The street data the game carries records no bins, so the country and the year say how many
//! corners have one, which design ([`Bin`]) it is and whether a second one for recycling stands
//! beside it ([`StreetBins`]).
//!
//! From sources: New York's wire baskets and the lidded ones that replace them from 2023 (City of
//! New York), Paris's clear bags on a hoop since the attacks of 1995, and Japan's bins taken off
//! its streets after those of the same year. The other dates, the countries' colours and how many
//! corners have one are general knowledge, set to the decade.

use crate::deep_time::YearCe;
use crate::geo::{EARTH_RADIUS_KM, GeoDir, latlon_to_geo};
use crate::settlement::city::sign_language::sign_place;

/// The year (CE) from which litter bins stand at the corners of the cities that led.
pub const BINS_FROM_CE: YearCe = YearCe(1900.0);
/// The year from which most other cities have them too.
const EVERYWHERE_FROM_CE: YearCe = YearCe(1955.0);
/// The years of the newer designs.
const STEEL_FROM_CE: YearCe = YearCe(1950.0);
const WIRE_FROM_CE: YearCe = YearCe(1930.0);
/// The attacks of 1995: Paris put clear bags in its bins' place, Japan took most of its away.
const ATTACKS_CE: YearCe = YearCe(1995.0);
const LIDDED_BASKETS_FROM_CE: YearCe = YearCe(2024.0);

/// A litter bin's design.
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum Bin {
    /// Upright iron slats round a bucket, wider at the top.
    Slatted,
    /// An open basket of wire mesh with a bag in it.
    Wire,
    /// A round basket on a foot under a sloping lid (New York's "Better Bin").
    Lidded,
    /// A stout drum, open at the top.
    Drum,
    /// A steel box with a hood and an opening on its face, on a post.
    Hooded,
    /// A clear bag hung from a hoop.
    Bag,
}

impl Bin {
    pub const ALL: [Self; 6] = [
        Self::Slatted,
        Self::Wire,
        Self::Lidded,
        Self::Drum,
        Self::Hooded,
        Self::Bag,
    ];
}

/// The paint of a bin, or of the lid of one for recycling.
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum BinPaint {
    Black,
    DarkGreen,
    Green,
    Grey,
    Orange,
    Red,
    Blue,
    Yellow,
}

impl BinPaint {
    pub const ALL: [Self; 8] = [
        Self::Black,
        Self::DarkGreen,
        Self::Green,
        Self::Grey,
        Self::Orange,
        Self::Red,
        Self::Blue,
        Self::Yellow,
    ];

    pub fn colour(self) -> [u8; 3] {
        match self {
            Self::Black => [40, 42, 44],
            Self::DarkGreen => [34, 66, 48],
            Self::Green => [58, 120, 66],
            Self::Grey => [128, 132, 134],
            Self::Orange => [226, 112, 34],
            Self::Red => [184, 40, 38],
            Self::Blue => [36, 92, 164],
            Self::Yellow => [232, 188, 44],
        }
    }
}

/// The bins of a place's streets.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct StreetBins {
    pub bin: Bin,
    pub paint: BinPaint,
    /// The paint of the recycling bin beside it, where there is one.
    pub recycling: Option<BinPaint>,
    /// How likely (0 to 1) a corner has bins, and how likely those have one for recycling.
    pub corners: f64,
    pub paired: f64,
}

/// What a country puts at its corners since [`STEEL_FROM_CE`]: the design and its paint, then the
/// first year of its recycling bins and theirs.
type Look = (&'static str, Bin, BinPaint, f64, BinPaint);

/// The countries that had bins in the first half of the century, most of them well kept since.
const EARLY: &[Look] = {
    use Bin::{Drum, Hooded, Wire};
    use BinPaint::{Black, Blue, DarkGreen, Green, Grey, Orange, Red, Yellow};
    &[
        ("Argentina", Hooded, Green, 2009.0, Yellow),
        ("Australia", Drum, DarkGreen, 1998.0, Yellow),
        ("Austria", Hooded, Orange, 1995.0, Red),
        ("Belgium", Hooded, Green, 2005.0, Blue),
        ("Britain", Hooded, Black, 2005.0, Blue),
        ("Canada", Drum, Grey, 1992.0, Blue),
        ("Czech Republic", Hooded, Green, 2005.0, Yellow),
        ("Denmark", Hooded, DarkGreen, 2008.0, Grey),
        ("Finland", Hooded, Grey, 2005.0, Green),
        ("France", Drum, DarkGreen, 2012.0, Yellow),
        ("Germany", Hooded, Orange, 1993.0, Yellow),
        ("Hungary", Hooded, Green, 2008.0, Yellow),
        ("Ireland", Hooded, Black, 2008.0, Green),
        ("Italy", Drum, Grey, 2010.0, Yellow),
        ("Japan", Wire, Grey, 1990.0, Blue),
        ("Netherlands", Hooded, DarkGreen, 2012.0, Orange),
        ("New Zealand", Drum, DarkGreen, 2006.0, Yellow),
        ("Norway", Hooded, Green, 2008.0, Blue),
        ("Poland", Drum, Grey, 2005.0, Yellow),
        ("Portugal", Hooded, Green, 2008.0, Yellow),
        ("Spain", Hooded, Green, 2005.0, Yellow),
        ("Sweden", Hooded, Green, 2005.0, Yellow),
        ("Switzerland", Hooded, Grey, 2000.0, Blue),
        ("United Kingdom", Hooded, Black, 2005.0, Blue),
        ("United States of America", Wire, DarkGreen, 2005.0, Blue),
        ("Wales", Hooded, Black, 2005.0, Blue),
    ]
};

/// The countries that came to theirs later and differ from [`ELSEWHERE`].
const LATER: &[Look] = {
    use Bin::{Drum, Hooded};
    use BinPaint::{Blue, DarkGreen, Green, Grey, Orange, Yellow};
    &[
        ("Brazil", Hooded, Orange, 2010.0, Green),
        ("Chile", Hooded, Green, 2012.0, Blue),
        ("China", Hooded, Grey, 2000.0, Blue),
        ("Israel", Drum, Green, 2010.0, Orange),
        ("Mexico", Drum, DarkGreen, 2008.0, Grey),
        ("Republic of Korea", Drum, Grey, 1995.0, Blue),
        ("Russian Federation", Drum, Grey, 2018.0, Orange),
        ("Singapore", Hooded, Green, 2007.0, Blue),
        ("Taiwan", Hooded, Green, 2000.0, Yellow),
        ("Turkey", Hooded, Grey, 2015.0, Blue),
    ]
};

const ELSEWHERE: Look = (
    "",
    Bin::Drum,
    BinPaint::Green,
    f64::INFINITY,
    BinPaint::Blue,
);

/// How many (0 to 1) of the corners of `country` have bins in `year`; `early`: it is one of
/// [`EARLY`]'s.
fn corners_with(country: &str, early: bool, year: YearCe) -> f64 {
    match country {
        "Japan" if year >= ATTACKS_CE => 0.03,
        // Household rubbish left in them went with most of the bins, once bags were charged for.
        "Republic of Korea" | "Taiwan" if year >= ATTACKS_CE => 0.12,
        _ if early && year < STEEL_FROM_CE => 0.3,
        _ if early => 0.6,
        "China" | "Singapore" if year >= YearCe(1990.0) => 0.6,
        _ => 0.25,
    }
}

/// Whether `geo` is in New York City or next to it.
fn in_new_york(geo: GeoDir) -> bool {
    let city = latlon_to_geo(40.72, -73.95);
    city.0.dot(geo.0) >= (30.0 / EARTH_RADIUS_KM).cos()
}

/// The litter and recycling bins at the corners of the place at `geo` in `year`; none before
/// their time.
pub fn street_bins(geo: GeoDir, year: YearCe) -> Option<StreetBins> {
    if year < BINS_FROM_CE {
        return None;
    }
    let country = sign_place(geo, year)?.country;
    let named = |looks: &'static [Look]| looks.iter().find(|l| l.0 == country);
    let first = named(EARLY);
    if first.is_none() && year < EVERYWHERE_FROM_CE {
        return None;
    }
    let &(_, usual, paint, recycling_from, recycling) =
        first.or_else(|| named(LATER)).unwrap_or(&ELSEWHERE);
    let bin = match country {
        "United States of America" if year >= LIDDED_BASKETS_FROM_CE && in_new_york(geo) => {
            Bin::Lidded
        }
        "France" if year >= ATTACKS_CE => Bin::Bag,
        _ if usual == Bin::Wire && year >= WIRE_FROM_CE => Bin::Wire,
        _ if year < STEEL_FROM_CE => Bin::Slatted,
        _ => usual,
    };
    let old = matches!(bin, Bin::Slatted);
    Some(StreetBins {
        bin,
        paint: if old { BinPaint::DarkGreen } else { paint },
        recycling: (year >= YearCe(recycling_from)).then_some(recycling),
        corners: corners_with(country, first.is_some(), year),
        paired: if year < YearCe(2010.0) { 0.35 } else { 0.6 },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEW_YORK: (f64, f64) = (40.75, -73.98);
    const CHICAGO: (f64, f64) = (41.88, -87.63);
    const PARIS: (f64, f64) = (48.86, 2.35);
    const LONDON: (f64, f64) = (51.51, -0.13);
    const TOKYO: (f64, f64) = (35.68, 139.69);
    const TORONTO: (f64, f64) = (43.65, -79.38);
    const LAGOS: (f64, f64) = (6.45, 3.39);

    fn bins((lat, lon): (f64, f64), year: f64) -> Option<StreetBins> {
        street_bins(latlon_to_geo(lat, lon), YearCe(year))
    }

    fn design(place: (f64, f64), year: f64) -> Bin {
        bins(place, year).expect("bins").bin
    }

    #[test]
    fn each_design_keeps_to_its_years_and_places() {
        assert_eq!(bins(NEW_YORK, 1857.0), None);
        assert_eq!(design(NEW_YORK, 1929.0), Bin::Slatted);
        assert_eq!(design(NEW_YORK, 1974.0), Bin::Wire);
        assert_eq!(design(NEW_YORK, 2026.0), Bin::Lidded);
        assert_eq!(design(CHICAGO, 2026.0), Bin::Wire);
        assert_eq!(design(LONDON, 1929.0), Bin::Slatted);
        assert_eq!(design(LONDON, 1974.0), Bin::Hooded);
        assert_eq!(design(PARIS, 1991.0), Bin::Drum);
        assert_eq!(design(PARIS, 2026.0), Bin::Bag);
    }

    #[test]
    fn some_cities_come_to_their_bins_late_and_some_lose_them() {
        assert_eq!(bins(LAGOS, 1929.0), None);
        assert_eq!(design(LAGOS, 1991.0), Bin::Drum);
        let corners = |place, year| bins(place, year).unwrap().corners;
        assert!(corners(TOKYO, 1991.0) > 10.0 * corners(TOKYO, 2026.0));
        assert!(corners(LAGOS, 2026.0) < corners(LONDON, 2026.0));
    }

    #[test]
    fn recycling_bins_come_in_their_own_paint() {
        let recycling = |place, year| bins(place, year).unwrap().recycling;
        assert_eq!(recycling(TORONTO, 1974.0), None);
        assert_eq!(recycling(TORONTO, 2026.0), Some(BinPaint::Blue));
        for look in EARLY.iter().chain(LATER) {
            assert_ne!(look.2, look.4, "{}: its two bins look the same", look.0);
        }
    }

    #[test]
    fn every_named_country_is_in_the_city_table() {
        let cities = crate::settlement::recorded::shipped_cities();
        for look in EARLY.iter().chain(LATER) {
            let known = cities.iter().any(|c| c.country == look.0);
            assert!(known, "{}", look.0);
        }
    }
}
