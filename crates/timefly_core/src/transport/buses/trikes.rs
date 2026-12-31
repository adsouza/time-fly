//! Three-wheelers for hire: the auto rickshaws of South Asia, the tuk-tuks of Thailand and their
//! kin from Manila to Lima, and which land had which, since when.
//!
//! Sources: Wikipedia's pages on the auto rickshaw (Sri Lanka's from about 1979; Dhaka's old ones
//! banned in January 2003, and green ones on natural gas since; Delhi's told in July 1998 to burn
//! gas, and green and yellow since; Jakarta's orange ones banned since 2017, and blue ones on gas
//! since; Dar es Salaam's after 2010; Guatemala's from 2005; the Philippines' motorcycles with a
//! sidecar after the Second World War; Nepal's ban of the early 2000s) and on the motorcycle taxi;
//! Business Standard (2016: Bajaj's first Indian auto rickshaw, 1959); The Nation, Thailand
//! (motor samlors in the 1950s, and the attempt to end them in 1965); the Forum Vies Mobiles
//! (mototaxis in Peru's provinces from the 1960s, and in Lima from the end of the 1980s); the
//! Nigerian Tribune (Lagos, under its governor of 1996 to 1999); Scoop Empire (Egypt's of the late
//! 2000s, black and yellow). Where these give no year or colour it is a guess near them, as are
//! the sizes.
use super::carts::Cart;
use super::kinds::{Build, Kind, Mix};
use crate::deep_time::CalendarYear;

/// A make of three-wheeler.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Trike {
    /// India's: a scooter's front wheel under a round nose, and a canvas hood.
    Auto,
    /// Thailand's: open all round, with a bench under a roof on rails.
    TukTuk,
    /// Cambodia's: a motorcycle that pulls a roofed carriage.
    Remork,
    /// The Philippines': a motorcycle in a shell with its sidecar.
    Tricycle,
    /// Peru's: a motorcycle's front, and a bench over two wheels under a hood.
    Mototaxi,
}

/// How the three-wheelers of a place are painted.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Hue {
    /// Black, with a yellow hood.
    BlackYellow,
    /// Green, with a yellow hood.
    GreenYellow,
    Yellow,
    Green,
    Orange,
    Blue,
    BlueWhite,
    /// Each as its owner likes.
    Any,
}

impl Trike {
    pub const ALL: [Trike; 5] = [
        Trike::Auto,
        Trike::TukTuk,
        Trike::Remork,
        Trike::Tricycle,
        Trike::Mototaxi,
    ];

    pub(super) const fn build(self) -> Build {
        let (length_m, front_m, wheelbase_m, cruise) = match self {
            Trike::Auto => (2.64, 0.3, 2.0, [7.0, 10.5]),
            Trike::TukTuk => (2.95, 0.35, 2.05, [8.0, 12.0]),
            Trike::Remork => (4.3, 0.35, 3.1, [6.0, 8.5]),
            Trike::Tricycle => (2.15, 0.32, 1.4, [6.0, 9.0]),
            Trike::Mototaxi => (2.75, 0.33, 1.95, [7.0, 10.5]),
        };
        Build {
            length_m,
            front_m,
            wheelbase_m,
            cruise,
            hailed_m: Some(500.0),
            on_call: 0.0,
            serves_stops: false,
            nimble: true,
        }
    }
}

const fn k(trike: Trike, hue: Hue, share: f64) -> (Kind, f64) {
    (Kind::Trike(trike, hue), share)
}

const fn tonga(share: f64) -> (Kind, f64) {
    (Kind::Cart(Cart::Tonga), share)
}

/// The three-wheelers until each year, and nothing after the last.
type Ages = &'static [(i32, Mix)];

const NONE: Mix = &[];
const NOW: i32 = i32::MAX;

const BLACK_AND_YELLOW: Mix = &[k(Trike::Auto, Hue::BlackYellow, 1.0)];
const GREEN_AND_YELLOW: Mix = &[k(Trike::Auto, Hue::GreenYellow, 1.0)];
const YELLOW: Mix = &[k(Trike::Auto, Hue::Yellow, 1.0)];
const OF_ALL_COLOURS: Mix = &[k(Trike::Auto, Hue::Any, 1.0)];

/// Until each city's own colours; a few tongas were left.
const INDIA: Ages = &[
    (1958, NONE),
    (1980, &[k(Trike::Auto, Hue::BlackYellow, 0.75), tonga(0.25)]),
    (1998, BLACK_AND_YELLOW),
];
/// The colours of India's cities now: the nearest of these (latitude and longitude) decides.
const INDIA_NOW: [([f64; 2], Mix); 11] = [
    ([28.61, 77.21], GREEN_AND_YELLOW), // Delhi
    ([26.85, 80.95], GREEN_AND_YELLOW), // Lucknow
    ([23.02, 72.57], GREEN_AND_YELLOW), // Ahmedabad
    ([22.57, 88.36], GREEN_AND_YELLOW), // Kolkata
    ([12.97, 77.59], GREEN_AND_YELLOW), // Bengaluru
    ([19.08, 72.88], BLACK_AND_YELLOW), // Mumbai
    ([18.52, 73.86], BLACK_AND_YELLOW), // Pune
    ([21.15, 79.09], BLACK_AND_YELLOW), // Nagpur
    ([9.97, 76.28], BLACK_AND_YELLOW),  // Kochi
    ([13.08, 80.27], YELLOW),           // Chennai
    ([17.39, 78.49], YELLOW),           // Hyderabad
];
const PAKISTAN: Ages = &[
    (1959, NONE),
    (1980, &[k(Trike::Auto, Hue::Any, 0.6), tonga(0.4)]),
    (2004, &[k(Trike::Auto, Hue::Any, 0.85), tonga(0.15)]),
    // Motorcycles with a bench behind, the qingqis, and rickshaws on natural gas.
    (
        NOW,
        &[
            k(Trike::Auto, Hue::Green, 0.55),
            k(Trike::Mototaxi, Hue::Any, 0.4),
            tonga(0.05),
        ],
    ),
];
const BANGLADESH: Ages = &[
    (1964, NONE),
    (2002, BLACK_AND_YELLOW),
    (NOW, &[k(Trike::Auto, Hue::Green, 1.0)]),
];
const NEPAL: Ages = &[(1979, NONE), (1999, BLACK_AND_YELLOW)];
const SRI_LANKA: Ages = &[(1978, NONE), (NOW, OF_ALL_COLOURS)];
const AFGHANISTAN: Ages = &[(2004, NONE), (NOW, OF_ALL_COLOURS)];
const IRAQ: Ages = &[(2011, NONE), (NOW, OF_ALL_COLOURS)];
const THAILAND: Ages = &[(1959, NONE), (NOW, &[k(Trike::TukTuk, Hue::Any, 1.0)])];
const CAMBODIA: Ages = &[
    (1999, NONE),
    (
        NOW,
        &[
            k(Trike::Remork, Hue::Any, 0.55),
            k(Trike::Auto, Hue::Any, 0.45),
        ],
    ),
];
const JAKARTA: Ages = &[
    (1974, NONE),
    (2016, &[k(Trike::Auto, Hue::Orange, 1.0)]),
    (NOW, &[k(Trike::Auto, Hue::Blue, 1.0)]),
];
const PHILIPPINES: Ages = &[(1954, NONE), (NOW, &[k(Trike::Tricycle, Hue::Any, 1.0)])];
const EGYPT: Ages = &[(2005, NONE), (NOW, BLACK_AND_YELLOW)];
const NIGERIA: Ages = &[(1996, NONE), (NOW, YELLOW)];
const ETHIOPIA: Ages = &[(2004, NONE), (NOW, &[k(Trike::Auto, Hue::BlueWhite, 1.0)])];
const EAST_AFRICA: Ages = &[(2009, NONE), (NOW, OF_ALL_COLOURS)];
const LIMA: Ages = &[(1987, NONE), (NOW, &[k(Trike::Mototaxi, Hue::Any, 1.0)])];
const PERU: Ages = &[(1969, NONE), (NOW, &[k(Trike::Mototaxi, Hue::Any, 1.0)])];
const CENTRAL_AMERICA: Ages = &[(2004, NONE), (NOW, OF_ALL_COLOURS)];

/// The first year in which any land had three-wheelers.
pub const FIRST: CalendarYear = CalendarYear(PHILIPPINES[0].0 + 1);

/// Those of `country`, as the city table names it, about its city `city`.
fn ages(city: &str, country: &str) -> Ages {
    match country {
        // The table files it under India, where it lay when its people were counted.
        "India" if city == "Dhaka" => BANGLADESH,
        "India" => INDIA,
        "Pakistan" => PAKISTAN,
        "Bangladesh" => BANGLADESH,
        "Nepal" => NEPAL,
        "Sri Lanka" => SRI_LANKA,
        "Afghanistan" => AFGHANISTAN,
        "Iraq" => IRAQ,
        "Thailand" => THAILAND,
        "Cambodia" => CAMBODIA,
        "Philippines" => PHILIPPINES,
        // Jakarta alone took to them.
        "Indonesia" if matches!(city, "Jakarta" | "Jatinegara") => JAKARTA,
        "Egypt" => EGYPT,
        "Nigeria" => NIGERIA,
        // The capital keeps them off its main roads.
        "Ethiopia" if city != "Addis Ababa" => ETHIOPIA,
        "Kenya" | "Mozambique" | "Sudan" | "Tanzania" => EAST_AFRICA,
        "Peru" if city == "Lima" => LIMA,
        "Peru" => PERU,
        "El Salvador" | "Guatemala" | "Honduras" | "Nicaragua" => CENTRAL_AMERICA,
        // The hills of Quito and Cuenca have none.
        "Ecuador" if city == "Guayaquil" => CENTRAL_AMERICA,
        _ => &[],
    }
}

/// The three-wheelers on the streets of the towns about a place in `year`, with the last carts
/// among them: `city` is the nearest of the city table, and `country` the one it lies in today.
/// None where there were none.
pub fn trikes_near((city, country): (&str, &str), [lat, lon]: [f64; 2], year: CalendarYear) -> Mix {
    let ages = ages(city, country);
    let then = ages.iter().find(|(last, _)| year <= CalendarYear(*last));
    if let Some((_, mix)) = then {
        return mix;
    }
    if country != "India" {
        return NONE;
    }
    let far = |[a, b]: [f64; 2]| (a - lat).hypot((b - lon) * lat.to_radians().cos());
    let near = INDIA_NOW
        .iter()
        .min_by(|a, b| far(a.0).total_cmp(&far(b.0)));
    near.map_or(NONE, |(_, mix)| mix)
}

/// The most of them about the eye at once.
pub fn most(year: CalendarYear) -> usize {
    match year.0 {
        ..1980 => 9,
        1980..2000 => 14,
        _ => 20,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::latlon_to_geo;
    use crate::settlement::city::sign_language::nearest_city;
    use crate::settlement::recorded::shipped_cities;

    fn mix(lat: f64, lon: f64, year: i32) -> Mix {
        let year = CalendarYear(year);
        let near = nearest_city(latlon_to_geo(lat, lon), year.into());
        near.map_or(NONE, |near| trikes_near(near, [lat, lon], year))
    }

    #[test]
    fn each_land_has_its_own_three_wheelers_in_their_time() {
        use Hue::*;
        use Trike::*;
        for ((lat, lon), year, first) in [
            ((28.61, 77.21), 1950, None),
            ((28.61, 77.21), 1974, Some((Auto, BlackYellow))),
            ((28.61, 77.21), 2026, Some((Auto, GreenYellow))),
            ((19.08, 72.88), 2026, Some((Auto, BlackYellow))),
            ((13.08, 80.27), 2026, Some((Auto, Yellow))),
            ((31.55, 74.34), 1991, Some((Auto, Any))),
            ((23.76, 90.39), 1991, Some((Auto, BlackYellow))),
            ((23.76, 90.39), 2026, Some((Auto, Green))),
            ((6.93, 79.86), 1974, None),
            ((6.93, 79.86), 1991, Some((Auto, Any))),
            ((27.71, 85.32), 2026, None),
            ((13.75, 100.5), 1950, None),
            ((13.75, 100.5), 1974, Some((TukTuk, Any))),
            ((11.56, 104.92), 2026, Some((Remork, Any))),
            ((-6.2, 106.82), 1974, None),
            ((-6.2, 106.82), 1991, Some((Auto, Orange))),
            ((-6.2, 106.82), 2026, Some((Auto, Blue))),
            ((-7.25, 112.75), 2026, None), // Surabaya
            ((14.6, 120.98), 1974, Some((Tricycle, Any))),
            ((30.05, 31.25), 1991, None),
            ((30.05, 31.25), 2026, Some((Auto, BlackYellow))),
            ((6.5, 3.35), 2026, Some((Auto, Yellow))),
            ((-12.05, -77.04), 1974, None),
            ((-12.05, -77.04), 1991, Some((Mototaxi, Any))),
            ((48.86, 2.35), 2026, None),
            ((40.75, -73.98), 2026, None),
            ((35.68, 139.77), 2026, None),
        ] {
            let found = mix(lat, lon, year).first().map(|m| match m.0 {
                Kind::Trike(trike, hue) => (trike, hue),
                other => panic!("{other:?} has not three wheels"),
            });
            assert_eq!(found, first, "{lat}, {lon} in {year}");
            assert!(first.is_none() || CalendarYear(year) >= FIRST);
        }
    }

    #[test]
    fn every_mix_is_whole_and_every_make_drives_somewhere() {
        let mut named = std::collections::BTreeSet::new();
        for city in shipped_cities() {
            let at = [city.lat_deg, city.lon_deg];
            for year in [1974, 1991, CalendarYear::PRESENT.0] {
                let near = (city.name.as_str(), city.country.as_str());
                let mix = trikes_near(near, at, CalendarYear(year));
                let whole: f64 = mix.iter().map(|m| m.1).sum();
                assert!(mix.is_empty() || (whole - 1.0).abs() < 1e-9, "{mix:?}");
                named.extend(mix.iter().filter_map(|m| match m.0 {
                    Kind::Trike(trike, hue) => Some((trike, hue)),
                    _ => None,
                }));
            }
        }
        for trike in Trike::ALL {
            assert!(named.iter().any(|n| n.0 == trike), "{trike:?}");
        }
        for hue in [Hue::Orange, Hue::Blue, Hue::BlueWhite, Hue::Green] {
            assert!(named.contains(&(Trike::Auto, hue)), "{hue:?}");
        }
    }
}
