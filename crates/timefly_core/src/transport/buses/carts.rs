//! The carts, wagons and carriages of the towns before the motor car, drawn by horses, mules and
//! oxen: which each part of the world had, and when. They drive wherever streets are drawn
//! ([`super::laid`]).
//!
//! Sources: Wikipedia's pages on the hansom cab (1834; in New York from 1869, gone by the early
//! 1920s), the Conestoga wagon (about 1717 to 1850), the Costa Rican oxcart (painted since 1903),
//! the tonga, the ekka and the araba; the Henry Ford's "Horse-Drawn Vehicles in the City";
//! R. Bulliet's "The Camel and the Wheel" for the lands that gave up the wheel for the camel
//! until the 1800s; and Gilbey's "Early Carriages and Roads" (hackney coaches from 1625, stage
//! coaches from the 1650s). Where these give no date it is a guess near them, as are most sizes.
use super::kinds::{Build, Kind, Mix};
use crate::deep_time::CalendarYear;

/// A make of cart, wagon or carriage.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Cart {
    /// A plain box on two wheels behind one horse.
    FarmCart,
    /// Four wheels and sides like ladders, behind a pair.
    FarmWagon,
    /// A closed coach on straps, behind four horses.
    Stagecoach,
    /// A brewer's: a flat bed with barrels.
    Dray,
    /// Two wheels, with the driver up behind the roof.
    Hansom,
    /// A closed carriage for hire on four wheels: a growler, a fiacre, a droshky.
    Cab,
    /// A public carriage without seats on its roof.
    Omnibus,
    /// A tradesman's covered van.
    DeliveryVan,
    /// Pennsylvania's: a blue box that rises at both ends, under white canvas.
    Conestoga,
    /// South Asia's: a bed of bamboo between two big wheels, behind a pair of zebu.
    BullockCart,
    /// Two wheels without spokes, behind a pair of oxen.
    SolidCart,
    /// Costa Rica's, with a star painted on each wheel.
    PaintedCart,
    /// A light cart with seats back to back under a canopy.
    Tonga,
    /// North China's, with a hood of blue cloth, behind a mule.
    PekingCart,
    /// Kyoto's and Edo's long bed for goods, behind one ox.
    OxDray,
    /// Turkey's, behind a pair of oxen.
    Araba,
    /// Central Asia's, on wheels taller than a man.
    HighCart,
    /// The Cape's long wagon under a tilt, behind three yoke of oxen.
    CapeWagon,
}

/// What draws a cart.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Beast {
    Horse,
    Mule,
    Ox,
    /// The humped cattle of South Asia.
    Zebu,
}

/// The animals before a cart.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Team {
    pub beast: Beast,
    /// How many stand side by side, and how many such rows there are.
    pub abreast: u8,
    pub rows: u8,
}

/// From one row of a team to the next (m), from an animal's middle to its nose, and from a
/// four-wheeler's front axle to the noses of the row next to it.
pub const ROW_M: f64 = 2.9;
pub const NOSE_M: f64 = 1.32;
pub const HITCHED_M: f64 = 3.5;

/// How the drivers of a land dress.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Garb {
    /// A belted tunic and a hood.
    Tunic,
    /// A long coat, breeches and a three-cornered hat.
    Tricorn,
    /// A dark coat and a top hat.
    Topper,
    /// A jacket and a flat cap.
    Cap,
    /// A white cloth round the waist, as on the seals of the Indus.
    Wrap,
    /// A long white shirt and a turban.
    Kurta,
    /// A long blue gown and a round black cap.
    Gown,
    /// A short indigo coat and a cone of straw.
    Kasa,
    /// A robe and a turban.
    Turban,
    /// A waistcoat, wide trousers and a red fez.
    Fez,
    /// White cotton and a wide straw hat.
    Straw,
    /// A brown coat and a wide felt hat.
    Slouch,
}

impl Cart {
    pub const ALL: [Cart; 18] = [
        Cart::FarmCart,
        Cart::FarmWagon,
        Cart::Stagecoach,
        Cart::Dray,
        Cart::Hansom,
        Cart::Cab,
        Cart::Omnibus,
        Cart::DeliveryVan,
        Cart::Conestoga,
        Cart::BullockCart,
        Cart::SolidCart,
        Cart::PaintedCart,
        Cart::Tonga,
        Cart::PekingCart,
        Cart::OxDray,
        Cart::Araba,
        Cart::HighCart,
        Cart::CapeWagon,
    ];

    pub const fn team(self) -> Team {
        let (beast, abreast, rows) = match self {
            Cart::Stagecoach | Cart::Conestoga => (Beast::Horse, 2, 2),
            Cart::FarmWagon | Cart::Dray | Cart::Omnibus => (Beast::Horse, 2, 1),
            Cart::BullockCart => (Beast::Zebu, 2, 1),
            Cart::SolidCart | Cart::PaintedCart | Cart::Araba => (Beast::Ox, 2, 1),
            Cart::OxDray => (Beast::Ox, 1, 1),
            Cart::CapeWagon => (Beast::Ox, 2, 3),
            Cart::PekingCart => (Beast::Mule, 1, 1),
            Cart::FarmCart
            | Cart::Hansom
            | Cart::Cab
            | Cart::DeliveryVan
            | Cart::Tonga
            | Cart::HighCart => (Beast::Horse, 1, 1),
        };
        Team {
            beast,
            abreast,
            rows,
        }
    }

    /// Whether it has two wheels only: its shafts or pole then keep it level, and it turns about
    /// the middle of its animals.
    pub const fn two_wheeled(self) -> bool {
        !matches!(
            self,
            Cart::FarmWagon
                | Cart::Stagecoach
                | Cart::Dray
                | Cart::Cab
                | Cart::Omnibus
                | Cart::DeliveryVan
                | Cart::Conestoga
                | Cart::CapeWagon
        )
    }

    pub(super) const fn build(self) -> Build {
        // Between its axles, or from the middle of its animals to its only one; behind that; and
        // the speeds it goes at.
        let (wheelbase_m, behind_m, cruise) = match self {
            Cart::FarmCart => (2.6, 1.3, [1.2, 1.8]),
            Cart::FarmWagon => (2.2, 0.8, [1.3, 1.8]),
            Cart::Stagecoach => (2.1, 0.9, [2.6, 3.8]),
            Cart::Dray => (2.4, 0.9, [1.3, 1.8]),
            Cart::Hansom => (2.35, 1.1, [3.0, 3.9]),
            Cart::Cab => (1.75, 0.65, [2.6, 3.6]),
            Cart::Omnibus => (2.0, 1.1, [2.2, 3.0]),
            Cart::DeliveryVan => (1.75, 0.75, [2.2, 3.2]),
            Cart::Conestoga => (2.6, 1.5, [1.2, 1.6]),
            Cart::BullockCart => (2.7, 1.5, [0.9, 1.2]),
            Cart::SolidCart | Cart::PaintedCart => (2.6, 1.3, [0.8, 1.1]),
            Cart::Tonga => (2.3, 0.9, [2.4, 3.4]),
            Cart::PekingCart => (2.4, 1.2, [1.5, 2.2]),
            Cart::OxDray => (2.6, 1.8, [0.8, 1.1]),
            Cart::Araba => (2.7, 1.4, [0.8, 1.1]),
            Cart::HighCart => (2.7, 1.6, [1.3, 1.8]),
            Cart::CapeWagon => (2.6, 1.0, [0.8, 1.1]),
        };
        let team = self.team();
        let front_m = if self.two_wheeled() {
            NOSE_M
        } else {
            HITCHED_M + ROW_M * (team.rows - 1) as f64
        };
        Build {
            length_m: front_m + wheelbase_m + behind_m,
            front_m,
            wheelbase_m,
            cruise,
            hailed_m: match self {
                Cart::Hansom | Cart::Cab | Cart::Tonga | Cart::Omnibus => Some(700.0),
                _ => None,
            },
            on_call: 0.0,
            serves_stops: false,
            nimble: false,
        }
    }
}

const fn k(cart: Cart, share: f64) -> (Kind, f64) {
    (Kind::Cart(cart), share)
}

/// The kinds of cart until each year, and nothing after the last.
type Ages = &'static [(i32, Mix)];

const NONE: Mix = &[];

/// Europe but for Britain, back to when the padded collar let a horse draw a load.
const EUROPE: Ages = &[
    (899, NONE),
    (1639, &[k(Cart::FarmCart, 0.7), k(Cart::FarmWagon, 0.3)]),
    (
        1839,
        &[
            k(Cart::FarmWagon, 0.35),
            k(Cart::FarmCart, 0.3),
            k(Cart::Stagecoach, 0.2),
            k(Cart::Cab, 0.15),
        ],
    ),
    (
        1914,
        &[
            k(Cart::Cab, 0.4),
            k(Cart::Dray, 0.25),
            k(Cart::Omnibus, 0.15),
            k(Cart::DeliveryVan, 0.2),
        ],
    ),
    (1938, &[k(Cart::DeliveryVan, 0.5), k(Cart::Dray, 0.5)]),
];
/// Poland, Romania and their neighbours, whose farmers drove to town for longer.
const EASTERN_EUROPE: Ages = &[
    (899, NONE),
    (1839, &[k(Cart::FarmCart, 0.5), k(Cart::FarmWagon, 0.5)]),
    (
        1914,
        &[
            k(Cart::Cab, 0.45),
            k(Cart::FarmWagon, 0.35),
            k(Cart::FarmCart, 0.2),
        ],
    ),
    (1960, &[k(Cart::FarmWagon, 0.6), k(Cart::Cab, 0.4)]),
];
const BRITAIN: Ages = &[
    (899, NONE),
    (1639, &[k(Cart::FarmCart, 0.7), k(Cart::FarmWagon, 0.3)]),
    (
        1839,
        &[
            k(Cart::FarmWagon, 0.3),
            k(Cart::FarmCart, 0.25),
            k(Cart::Stagecoach, 0.25),
            k(Cart::Cab, 0.2),
        ],
    ),
    (
        1914,
        &[
            k(Cart::Hansom, 0.4),
            k(Cart::Cab, 0.2),
            k(Cart::Dray, 0.2),
            k(Cart::DeliveryVan, 0.2),
        ],
    ),
    (1938, &[k(Cart::DeliveryVan, 0.6), k(Cart::Dray, 0.4)]),
];
const NORTH_AMERICA: Ages = &[
    (1629, NONE),
    (1759, &[k(Cart::FarmCart, 0.6), k(Cart::FarmWagon, 0.4)]),
    (
        1829,
        &[
            k(Cart::FarmWagon, 0.45),
            k(Cart::FarmCart, 0.35),
            k(Cart::Stagecoach, 0.2),
        ],
    ),
    (
        1879,
        &[
            k(Cart::Omnibus, 0.3),
            k(Cart::Dray, 0.3),
            k(Cart::DeliveryVan, 0.25),
            k(Cart::Cab, 0.15),
        ],
    ),
    (
        1914,
        &[
            k(Cart::DeliveryVan, 0.45),
            k(Cart::Dray, 0.35),
            k(Cart::Cab, 0.2),
        ],
    ),
    (1938, &[k(Cart::DeliveryVan, 1.0)]),
];
const PHILADELPHIA: Ages = &[
    (1716, NONE),
    (1759, &[k(Cart::Conestoga, 0.5), k(Cart::FarmCart, 0.5)]),
    (
        1829,
        &[
            k(Cart::Conestoga, 0.45),
            k(Cart::FarmCart, 0.35),
            k(Cart::Stagecoach, 0.2),
        ],
    ),
];
const NEW_YORK: Ages = &[
    (1868, NONE),
    (
        1914,
        &[
            k(Cart::Hansom, 0.3),
            k(Cart::DeliveryVan, 0.35),
            k(Cart::Dray, 0.35),
        ],
    ),
];
const SOUTH_ASIA: Ages = &[
    // The clay toy carts of the Indus towns have wheels without spokes.
    (-3001, NONE),
    (-1500, &[k(Cart::SolidCart, 1.0)]),
    (1839, &[k(Cart::BullockCart, 1.0)]),
    (1914, &[k(Cart::BullockCart, 0.6), k(Cart::Tonga, 0.4)]),
    (1960, &[k(Cart::Tonga, 0.55), k(Cart::BullockCart, 0.45)]),
    (1980, &[k(Cart::Tonga, 1.0)]),
];
/// Pakistan's old towns keep a few tongas.
const PAKISTAN: Ages = &[(1960, NONE), (i32::MAX, &[k(Cart::Tonga, 1.0)])];
const NORTH_CHINA: Ages = &[
    (1399, NONE),
    (1938, &[k(Cart::PekingCart, 0.7), k(Cart::FarmCart, 0.3)]),
];
/// Carts were kept to the capitals: the ox drivers of Kyoto, and those called from there to
/// build Edo in the 1630s.
const KYOTO: Ages = &[(793, NONE), (1868, &[k(Cart::OxDray, 1.0)])];
const EDO: Ages = &[(1633, NONE), (1868, &[k(Cart::OxDray, 1.0)])];
const JAPAN: Ages = &[
    (1868, NONE),
    (
        1914,
        &[
            k(Cart::OxDray, 0.4),
            k(Cart::FarmCart, 0.35),
            k(Cart::Cab, 0.25),
        ],
    ),
    (1955, &[k(Cart::FarmCart, 0.6), k(Cart::OxDray, 0.4)]),
];
const TURKEY: Ages = &[
    (1299, NONE),
    (1839, &[k(Cart::Araba, 1.0)]),
    (1938, &[k(Cart::Araba, 0.45), k(Cart::Cab, 0.55)]),
    (1955, &[k(Cart::Cab, 0.5), k(Cart::FarmCart, 0.5)]),
];
const CENTRAL_ASIA: Ages = &[
    (899, NONE),
    (1914, &[k(Cart::HighCart, 1.0)]),
    (1938, &[k(Cart::HighCart, 0.7), k(Cart::Cab, 0.3)]),
];
/// The camel did the work of the wheel until the 1800s.
const ARAB_LANDS: Ages = &[
    (1839, NONE),
    (1955, &[k(Cart::Cab, 0.5), k(Cart::FarmCart, 0.5)]),
];
const LATIN_AMERICA: Ages = &[
    (1549, NONE),
    (1839, &[k(Cart::SolidCart, 0.85), k(Cart::Stagecoach, 0.15)]),
    (
        1914,
        &[
            k(Cart::SolidCart, 0.35),
            k(Cart::Cab, 0.35),
            k(Cart::FarmCart, 0.3),
        ],
    ),
    (1938, &[k(Cart::DeliveryVan, 0.5), k(Cart::FarmCart, 0.5)]),
];
const COSTA_RICA: Ages = &[
    (1549, NONE),
    (1902, &[k(Cart::SolidCart, 1.0)]),
    (1980, &[k(Cart::PaintedCart, 1.0)]),
];
const CAPE: Ages = &[
    (1651, NONE),
    (1839, &[k(Cart::CapeWagon, 0.6), k(Cart::FarmCart, 0.4)]),
    (
        1914,
        &[
            k(Cart::CapeWagon, 0.4),
            k(Cart::FarmCart, 0.3),
            k(Cart::Cab, 0.3),
        ],
    ),
    (1938, &[k(Cart::DeliveryVan, 1.0)]),
];
const AUSTRALIA: Ages = &[
    (1787, NONE),
    (1839, &[k(Cart::FarmCart, 0.6), k(Cart::FarmWagon, 0.4)]),
    (
        1914,
        &[
            k(Cart::Hansom, 0.35),
            k(Cart::Dray, 0.35),
            k(Cart::DeliveryVan, 0.3),
        ],
    ),
    (1938, &[k(Cart::DeliveryVan, 1.0)]),
];

/// Costa Rica's bounds, most of whose towns the city table leaves out: west, south, east, north.
const COSTA_RICA_AT: [f64; 4] = [-85.9, 8.2, -82.6, 11.1];
/// The country that the Conestoga wagons drove through.
const PENNSYLVANIA_AT: [f64; 4] = [-79.5, 38.8, -74.4, 41.3];
const NEW_YORK_AT: [f64; 4] = [-74.3, 40.5, -73.7, 41.0];
/// China north of the rivers and paddies, where one went by cart and not by boat.
const NORTH_OF: f64 = 33.5;

fn within([west, south, east, north]: [f64; 4], lat: f64, lon: f64) -> bool {
    (west..east).contains(&lon) && (south..north).contains(&lat)
}

fn at(ages: Ages, year: CalendarYear) -> Mix {
    let then = ages.iter().find(|(last, _)| year <= CalendarYear(*last));
    then.map_or(NONE, |(_, mix)| mix)
}

/// A part of the world whose carts were alike.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Land {
    Britain,
    Europe,
    EasternEurope,
    NorthAmerica,
    SouthAsia,
    Pakistan,
    China,
    Japan,
    /// The Ottomans' old lands north of the Arabs', and the Caucasus.
    Turkey,
    CentralAsia,
    /// With Iran.
    Arabs,
    LatinAmerica,
    Cape,
    Australia,
}

/// The land that today's `country`, as the city table names it, belongs to. `None` where there
/// were hardly any carts.
fn land(country: &str) -> Option<Land> {
    Some(match country {
        "United Kingdom" | "Britain" | "Wales" | "Ireland" => Land::Britain,
        "Austria" | "Belgium" | "Czech Republic" | "Denmark" | "Finland" | "France" | "Germany"
        | "Italy" | "Malta" | "Netherlands" | "Norway" | "Portugal" | "Slovenia" | "Spain"
        | "Sweden" | "Switzerland" => Land::Europe,
        "Belarus"
        | "Crimea"
        | "Croatia"
        | "Estonia"
        | "Hungary"
        | "Latvia"
        | "Lithuania"
        | "Poland"
        | "Republic of Moldova"
        | "Romania"
        | "Russian Federation"
        | "Serbia"
        | "Slovakia"
        | "Ukraine" => Land::EasternEurope,
        "United States of America" | "Canada" => Land::NorthAmerica,
        "India" | "Bangladesh" | "Sri Lanka" | "Myanmar" => Land::SouthAsia,
        "Pakistan" => Land::Pakistan,
        "China" => Land::China,
        "Japan" => Land::Japan,
        "Turkey"
        | "Armenia"
        | "Azerbaijan"
        | "Georgia"
        | "Bulgaria"
        | "Greece"
        | "Albania"
        | "Bosnia and Herzegovina"
        | "North Macedonia"
        | "Cyprus" => Land::Turkey,
        "Kazakhstan" | "Kyrgyzstan" | "Tajikistan" | "Turkmenistan" | "Uzbekistan" => {
            Land::CentralAsia
        }
        "Algeria" | "Algiers" | "Egypt" | "Iran" | "Iraq" | "Israel" | "Jordan" | "Lebanon"
        | "Libya" | "Morocco" | "Palestine" | "Syria" | "Syria/Turkey" | "Tunisia"
        | "Turkey/Syria" => Land::Arabs,
        "Argentina" | "Belize" | "Bolivia" | "Brazil" | "Chile" | "Colombia" | "Cuba"
        | "Dominican Republic" | "Ecuador" | "El Salvador" | "Guatemala" | "Haiti" | "Honduras"
        | "Mexico" | "Nicaragua" | "Panama" | "Paraguay" | "Peru" | "Puerto Rico" | "Uraguay"
        | "Uruguay" | "Venezuela" => Land::LatinAmerica,
        "South Africa" => Land::Cape,
        "Australia" | "New Zealand" => Land::Australia,
        _ => return None,
    })
}

impl Land {
    /// The ages of its carts about a place whose nearest city is `city`: the first that has any
    /// in a year decides.
    fn ages(self, city: &str, lat: f64, lon: f64) -> [Ages; 2] {
        let all = |ages| [ages; 2];
        match self {
            Land::Britain => all(BRITAIN),
            Land::Europe => all(EUROPE),
            Land::EasternEurope => all(EASTERN_EUROPE),
            Land::NorthAmerica if within(NEW_YORK_AT, lat, lon) => [NEW_YORK, NORTH_AMERICA],
            Land::NorthAmerica if within(PENNSYLVANIA_AT, lat, lon) => {
                [PHILADELPHIA, NORTH_AMERICA]
            }
            Land::NorthAmerica => all(NORTH_AMERICA),
            Land::SouthAsia => all(SOUTH_ASIA),
            Land::Pakistan => [PAKISTAN, SOUTH_ASIA],
            Land::China if lat > NORTH_OF => all(NORTH_CHINA),
            Land::China => all(&[]),
            Land::Japan => match city {
                "Kyoto" => [KYOTO, JAPAN],
                "Tokyo" | "Edo" => [EDO, JAPAN],
                _ => all(JAPAN),
            },
            Land::Turkey => all(TURKEY),
            Land::CentralAsia => all(CENTRAL_ASIA),
            Land::Arabs => all(ARAB_LANDS),
            Land::LatinAmerica => all(LATIN_AMERICA),
            Land::Cape => all(CAPE),
            Land::Australia => all(AUSTRALIA),
        }
    }

    /// How its drivers dress in `year`.
    fn garb(self, year: CalendarYear) -> Garb {
        let CalendarYear(year) = year;
        match self {
            Land::SouthAsia | Land::Pakistan if year <= -1500 => Garb::Wrap,
            Land::SouthAsia | Land::Pakistan => Garb::Kurta,
            Land::China => Garb::Gown,
            Land::Japan if year <= 1914 => Garb::Kasa,
            // The sultan took to the fez in 1828, and the republic forbade it in 1925.
            Land::Turkey if year <= 1828 => Garb::Turban,
            Land::Turkey if year <= 1925 => Garb::Fez,
            Land::CentralAsia => Garb::Turban,
            Land::Arabs => Garb::Fez,
            Land::LatinAmerica => Garb::Straw,
            Land::Cape | Land::Australia if year <= 1914 => Garb::Slouch,
            _ => match year {
                ..1660 => Garb::Tunic,
                1660..1800 => Garb::Tricorn,
                1800..1906 => Garb::Topper,
                _ => Garb::Cap,
            },
        }
    }
}

/// How the drivers of `country`, as the city table names it, dress in `year`.
pub fn garb_in(country: &str, year: CalendarYear) -> Garb {
    land(country).unwrap_or(Land::Europe).garb(year)
}

/// The most carts about the eye at once: the streets were fullest in the 1800s, and emptied as
/// the motor car came.
pub fn most(year: CalendarYear) -> usize {
    match year.0 {
        ..1800 => 10,
        1800..1915 => 18,
        1915..1940 => 8,
        1940..1965 => 5,
        _ => 2,
    }
}

/// The first year in which any land had carts.
pub const FIRST: CalendarYear = CalendarYear(SOUTH_ASIA[0].0 + 1);

/// The carts on the streets of the towns about a place in `year`: `city` is the nearest of the
/// city table, and `country` the one it lies in today. None where there were none.
pub fn carts_near((city, country): (&str, &str), [lat, lon]: [f64; 2], year: CalendarYear) -> Mix {
    let ages = if within(COSTA_RICA_AT, lat, lon) {
        [COSTA_RICA; 2]
    } else {
        land(country).map_or([&[] as Ages; 2], |l| l.ages(city, lat, lon))
    };
    let mixes = ages.map(|a| at(a, year));
    mixes.into_iter().find(|m| !m.is_empty()).unwrap_or(NONE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::latlon_to_geo;
    use crate::settlement::city::sign_language::nearest_city;
    use crate::settlement::recorded::shipped_cities;

    fn top(lat: f64, lon: f64, year: i32) -> Option<Cart> {
        let year = CalendarYear(year);
        let near = nearest_city(latlon_to_geo(lat, lon), year.into())?;
        let mix = carts_near(near, [lat, lon], year);
        let top = mix.iter().max_by(|a, b| a.1.total_cmp(&b.1))?;
        match top.0 {
            Kind::Cart(cart) => Some(cart),
            other => panic!("{other:?} is no cart"),
        }
    }

    #[test]
    fn each_land_has_its_own_carts_in_their_time() {
        use Cart::*;
        for ((lat, lon), year, cart) in [
            ((53.48, -2.24), 1900, Some(Hansom)),
            ((48.86, 2.35), 1350, Some(FarmCart)),
            ((48.86, 2.35), 1857, Some(Cab)),
            ((48.86, 2.35), 1974, None),
            ((39.95, -75.16), 1776, Some(Conestoga)),
            ((42.36, -71.06), 1776, Some(FarmWagon)),
            ((40.71, -74.0), 1600, None),
            ((28.65, 77.23), 1655, Some(BullockCart)),
            ((27.33, 68.14), -2500, Some(SolidCart)),
            ((31.58, 74.31), 2026, Some(Tonga)),
            ((28.65, 77.23), 2026, None),
            ((39.91, 116.39), 1900, Some(PekingCart)),
            ((23.13, 113.26), 1900, None),
            ((35.01, 135.77), 1776, Some(OxDray)),
            ((35.68, 139.77), 1600, None),
            ((34.69, 135.5), 1776, None),
            ((41.01, 28.96), 1728, Some(Araba)),
            ((39.65, 66.97), 1820, Some(HighCart)),
            ((30.05, 31.25), 1776, None),
            ((30.05, 31.25), 1900, Some(FarmCart)),
            ((9.93, -84.08), 1929, Some(PaintedCart)),
            ((19.43, -99.13), 1450, None),
            ((19.43, -99.13), 1728, Some(SolidCart)),
            ((-33.92, 18.42), 1776, Some(CapeWagon)),
            ((6.45, 3.39), 1900, None),
        ] {
            assert_eq!(top(lat, lon, year), cart, "{lat}, {lon} in {year}");
            assert!(cart.is_none() || CalendarYear(year) >= FIRST);
        }
    }

    #[test]
    fn drivers_dress_as_their_land_did() {
        for (country, year, garb) in [
            ("United Kingdom", 1350, Garb::Tunic),
            ("France", 1776, Garb::Tricorn),
            ("United States of America", 1857, Garb::Topper),
            ("Germany", 1929, Garb::Cap),
            ("India", -2500, Garb::Wrap),
            ("Pakistan", 2026, Garb::Kurta),
            ("China", 1900, Garb::Gown),
            ("Japan", 1776, Garb::Kasa),
            ("Turkey", 1728, Garb::Turban),
            ("Turkey", 1900, Garb::Fez),
            ("Uzbekistan", 1820, Garb::Turban),
            ("Egypt", 1900, Garb::Fez),
            ("Mexico", 1857, Garb::Straw),
            ("South Africa", 1776, Garb::Slouch),
        ] {
            assert_eq!(
                garb_in(country, CalendarYear(year)),
                garb,
                "{country} in {year}"
            );
        }
    }

    /// A country spelt otherwise in the city table would lose its carts without a word.
    #[test]
    fn every_country_named_here_is_in_the_city_table() {
        let known = |country: &str| shipped_cities().iter().any(|c| c.country == country);
        for country in [
            "United Kingdom",
            "Czech Republic",
            "Russian Federation",
            "Republic of Moldova",
            "United States of America",
            "Turkmenistan",
            "Bosnia and Herzegovina",
            "South Africa",
            "Syria/Turkey",
        ] {
            assert!(known(country), "{country}");
        }
        let with = shipped_cities()
            .iter()
            .filter(|c| land(&c.country).is_some());
        assert!(with.count() * 10 > shipped_cities().len() * 7);
    }

    #[test]
    fn the_ages_follow_one_another_and_name_each_cart_once() {
        let mut named = std::collections::BTreeSet::new();
        for ages in [
            EUROPE,
            EASTERN_EUROPE,
            BRITAIN,
            NORTH_AMERICA,
            PHILADELPHIA,
            NEW_YORK,
            SOUTH_ASIA,
            PAKISTAN,
            NORTH_CHINA,
            KYOTO,
            EDO,
            JAPAN,
            TURKEY,
            CENTRAL_ASIA,
            ARAB_LANDS,
            LATIN_AMERICA,
            COSTA_RICA,
            CAPE,
            AUSTRALIA,
        ] {
            assert!(ages.windows(2).all(|a| a[0].0 < a[1].0));
            for (_, mix) in ages {
                named.extend(mix.iter().map(|m| m.0));
                let whole: f64 = mix.iter().map(|m| m.1).sum();
                assert!(mix.is_empty() || (whole - 1.0).abs() < 1e-9, "{mix:?}");
            }
        }
        assert_eq!(named.len(), Cart::ALL.len());
    }
}
