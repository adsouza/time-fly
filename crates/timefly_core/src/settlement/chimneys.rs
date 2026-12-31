//! Which houses of the cold lands have a chimney, by country and year, and how many of those
//! smoke.
//!
//! - **Before chimneys** smoke left by a hole in the roof or a hatch in the wall. The stack
//!   reached ordinary houses in western Europe between about 1500 and 1750, in Norway and Sweden a
//!   century later, and in Finland's countryside only in the nineteenth century and the early
//!   twentieth, most of its log houses having been smoke houses until then (Savolainen, *Lessons
//!   from the Arctic Vernacular*, e-flux Architecture 2024). Russia's "black" izbas went the same
//!   way over two centuries.
//! - **Today** a house keeps one for its wood stove: 84% of Norway's detached houses and farms had
//!   a stove for solid fuel in 2009 (Statistics Norway, table of heating equipment), and 86% of
//!   Finland's houses and cottages have a fireplace (Aalto University, 2024). The other countries'
//!   shares are estimates.
//! - **Blocks of flats** in the cold lands are on district heating, and have none.

use super::Climate;
use super::city::nearest_city_km;
use super::sites::seed_unit_at;
use super::world_parts::{WorldPart, of_country};
use crate::deep_time::YearCe;
use crate::geo::{GeoDir, geo_to_latlon};
use crate::region::biome::BiomeClass;

/// The broadest house (m² of footprint) and the highest (m) that has one stack over its stove:
/// past these it is flats, a hall or works.
pub const HOUSE_M2: f64 = 260.0;
pub const HOUSE_TOP_M: f32 = 13.5;

/// Temperate lands count as cold from here poleward: not at all at the first latitude (degrees),
/// as much as any at the second.
const TEMPERATE_LAT: [f64; 2] = [45.0, 52.0];

/// From this year on flats and houses were built with heating of other kinds, and from the second
/// the country's share is today's.
const CENTRAL_HEATING_CE: [YearCe; 2] = [YearCe(1950.0), YearCe(1990.0)];

const STREAM_HAS: u32 = 120;
const STREAM_LIT: u32 = 121;

/// When a country's houses got chimneys, and what they have today.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Custom {
    /// The first of its ordinary houses had one in the first year, and almost all by the second.
    spread_ce: [YearCe; 2],
    /// The share of its houses (0 to 1) that have one today.
    today: f64,
}

/// `country`'s, by its name in the table of cities; `None` where houses were never warmed so.
fn custom(country: &str) -> Option<Custom> {
    let of = |from, to, today| {
        Some(Custom {
            spread_ce: [YearCe(from), YearCe(to)],
            today,
        })
    };
    match country {
        "Norway" => of(1600.0, 1860.0, 0.84),
        "Sweden" => of(1600.0, 1860.0, 0.7),
        "Finland" => of(1750.0, 1920.0, 0.86),
        "Denmark" => of(1550.0, 1850.0, 0.4),
        // Hot springs warm its homes.
        "Iceland" => of(1750.0, 1920.0, 0.15),
        "Russian Federation" | "Ukraine" | "Belarus" | "Estonia" | "Latvia" | "Lithuania"
        | "Kazakhstan" | "Kyrgyzstan" => of(1700.0, 1930.0, 0.9),
        "Canada" | "United States of America" => of(1600.0, 1720.0, 0.55),
        "Greenland" => of(1880.0, 1950.0, 0.4),
        "Argentina" | "Chile" | "New Zealand" => of(1700.0, 1880.0, 0.6),
        _ => match of_country(country)? {
            WorldPart::NorthernEurope => of(1500.0, 1750.0, 0.55),
            WorldPart::EasternEurope => of(1550.0, 1880.0, 0.75),
            _ => None,
        },
    }
}

fn smoothstep([from, to]: [f64; 2], x: f64) -> f64 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How far a change that spread between two years had come by `year` (0 to 1).
fn spread([from, to]: [YearCe; 2], year: YearCe) -> f64 {
    smoothstep([from.0, to.0], year.0)
}

/// How the houses round a place are warmed in a year.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Winters {
    lat: f64,
    year: YearCe,
    country: &'static str,
    custom: Option<Custom>,
}

/// The countries whose homes today keep a wood stove in the living room.
const NORDIC: [&str; 6] = [
    "Norway",
    "Sweden",
    "Finland",
    "Denmark",
    "Iceland",
    "Greenland",
];

/// Where the sun stays down in midwinter: the polar circles (degrees).
pub const POLAR_CIRCLE_LAT: f64 = 66.56;

/// Norway's border with its neighbours from Østerdalen to the Barents Sea, roughly: longitudes from
/// west to east with their latitudes (degrees).
const NORWAY_LAT: [[f64; 2]; 13] = [
    [11.5, 62.0],
    [12.2, 63.5],
    [14.0, 64.5],
    [14.6, 65.8],
    [16.2, 67.2],
    [18.1, 68.5],
    [20.5, 69.06],
    [22.3, 68.7],
    [25.6, 68.9],
    [26.0, 69.7],
    [27.9, 70.08],
    [28.9, 69.05],
    [30.9, 69.6],
];

/// How far north of its border at `lon` Norway lies, if it has one there.
fn norway_from(lon: f64) -> Option<f64> {
    let span = NORWAY_LAT.windows(2).find(|w| lon < w[1][0])?;
    let t = ((lon - span[0][0]) / (span[1][0] - span[0][0])).max(0.0);
    Some(span[0][1] + t * (span[1][1] - span[0][1]))
}

/// The country at a place (degrees north and east) in the north of Europe or its islands, where
/// the table of cities has few or none.
fn northern_country(lat: f64, lon: f64) -> Option<&'static str> {
    Some(match (lat, lon) {
        (63.0..67.0, -25.0..-13.0) => "Iceland",
        (59.0.., -58.0..-13.0) | (75.0.., -73.0..-13.0) => "Greenland",
        (74.0.., 8.0..36.0) | (57.9..62.0, 4.0..11.0) => "Norway",
        (62.0..74.0, 4.0..31.0) if norway_from(lon).is_some_and(|from| lat > from) => "Norway",
        (62.0..65.5, 11.5..20.5) | (65.5..69.1, 14.0..23.8) => "Sweden",
        (61.0..70.1, 20.5..29.5) => "Finland",
        _ => return None,
    })
}

/// The country round `geo` as it is today, whose way its people built in every year.
fn country_at(geo: GeoDir) -> &'static str {
    let (lat, lon) = geo_to_latlon(geo);
    let city = || nearest_city_km(geo, YearCe(2025.0)).map_or("", |(_, country, _)| country);
    northern_country(lat, lon).unwrap_or_else(city)
}

impl Winters {
    pub fn at(geo: GeoDir, year: YearCe) -> Winters {
        let (lat, _) = geo_to_latlon(geo);
        let country = country_at(geo);
        Winters {
            lat,
            year,
            country,
            custom: custom(country),
        }
    }

    /// Whether homes here keep a wood stove as the Nordic lands' do: theirs, and within the
    /// polar circles any house's.
    pub fn nordic(&self) -> bool {
        NORDIC.contains(&self.country) || self.lat.abs() >= POLAR_CIRCLE_LAT
    }

    /// The share (0 to 1) of ordinary houses with a chimney where the climate is `climate`.
    pub fn share(&self, climate: Climate) -> f64 {
        let Some(custom) = self.custom else {
            return 0.0;
        };
        let cold = match climate {
            Climate::Cold => 1.0,
            Climate::Temperate => smoothstep(TEMPERATE_LAT, self.lat.abs()),
            Climate::Warm => 0.0,
        };
        let taken_up = spread(custom.spread_ce, self.year);
        let kept = 1.0 - (1.0 - custom.today) * spread(CENTRAL_HEATING_CE, self.year);
        cold * taken_up * kept
    }

    /// Whether the house of `seed` has one.
    pub fn has(&self, climate: Climate, seed: u32) -> bool {
        let share = self.share(climate);
        share > 0.0 && seed_unit_at(seed, STREAM_HAS, 0) < share
    }

    /// When the chimney of the house of `seed` smokes, in `biome`.
    pub fn smoke(&self, biome: Option<BiomeClass>, seed: u32) -> Smoke {
        use BiomeClass::*;
        // Food was cooked over the same fire until gas and electricity came.
        let stoves = 1.0 - spread(CENTRAL_HEATING_CE, self.year);
        let (cooks, warms) = (0.05 + 0.25 * stoves, 0.5 + 0.4 * stoves);
        let by_day = match biome {
            Some(IceCap | Tundra | Alpine) => warms,
            Some(Boreal) => (cooks + warms) / 2.0,
            _ => cooks,
        };
        match seed_unit_at(seed, STREAM_LIT, 0) {
            roll if roll < by_day => Smoke::Always,
            roll if roll < warms => Smoke::InWinter,
            _ => Smoke::Never,
        }
    }
}

/// When a chimney smokes.
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Smoke {
    Never,
    /// Through the polar night, the only winter the game shows.
    InWinter,
    Always,
}

impl Smoke {
    /// Whether it does at `night`, from 0 (day) to 1 (the depth of the polar night).
    pub fn rises(self, night: f32) -> bool {
        match self {
            Smoke::Never => false,
            Smoke::InWinter => night > 0.25,
            Smoke::Always => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::latlon_to_geo;
    use crate::settlement::recorded::shipped_cities;

    fn share(lat: f64, lon: f64, year: f64, climate: Climate) -> f64 {
        Winters::at(latlon_to_geo(lat, lon), YearCe(year)).share(climate)
    }

    const TROMSO: (f64, f64) = (69.65, 18.96);
    const ROVANIEMI: (f64, f64) = (66.50, 25.73);

    #[test]
    fn chimneys_come_with_the_centuries() {
        let of = |(lat, lon), year| share(lat, lon, year, Climate::Cold);
        assert_eq!(of(TROMSO, 1526.0), 0.0);
        assert!(of(TROMSO, 1857.0) > 0.95);
        assert!((of(TROMSO, 2026.0) - 0.84).abs() < 1e-9);
        // Finland's smoke houses lasted longer.
        assert!(of(ROVANIEMI, 1776.0) < 0.1);
        assert!((0.5..0.8).contains(&of(ROVANIEMI, 1857.0)));
        assert_eq!(of(ROVANIEMI, 1929.0), 1.0);
    }

    #[test]
    fn the_far_north_is_told_apart() {
        for (country, places) in [
            (
                "Norway",
                &[
                    TROMSO,
                    (69.73, 30.05),
                    (69.0, 23.04),
                    (59.9, 10.7),
                    (78.22, 15.65),
                ][..],
            ),
            ("Sweden", &[(67.86, 20.23), (65.58, 22.15), (59.33, 18.07)]),
            ("Finland", &[ROVANIEMI, (68.66, 27.54), (60.17, 24.94)]),
            ("Russian Federation", &[(68.97, 33.09), (69.35, 88.2)]),
            ("Iceland", &[(64.15, -21.94)]),
            ("Greenland", &[(69.22, -51.1)]),
            ("Estonia", &[(59.44, 24.75)]),
        ] {
            for &(lat, lon) in places {
                assert_eq!(country_at(latlon_to_geo(lat, lon)), country, "{lat}, {lon}");
            }
        }
    }

    #[test]
    fn only_cold_lands_whose_houses_had_stacks_get_them() {
        // Rome and Lagos are warm; the Mongols' gers and China's kangs have none here.
        assert_eq!(share(41.9, 12.5, 1929.0, Climate::Temperate), 0.0);
        assert_eq!(share(6.5, 3.4, 1929.0, Climate::Warm), 0.0);
        assert_eq!(share(47.9, 106.9, 1929.0, Climate::Cold), 0.0);
        // The temperate north has them, less and less southward.
        let london = share(51.5, -0.1, 1929.0, Climate::Temperate);
        let vienna = share(48.2, 16.4, 1929.0, Climate::Temperate);
        assert!(london > 0.95 && vienna > 0.1 && vienna < london);
    }

    #[test]
    fn every_named_country_is_in_the_city_table() {
        let known = |name: &str| shipped_cities().iter().any(|c| c.country == name);
        for name in [
            "Norway",
            "Sweden",
            "Finland",
            "Denmark",
            "Russian Federation",
            "Ukraine",
            "Canada",
            "United States of America",
            "Chile",
            "Argentina",
            "New Zealand",
        ] {
            assert!(known(name), "{name}");
        }
    }

    #[test]
    fn the_nordic_lands_and_the_polar_circle_keep_stoves() {
        let nordic = |lat, lon| Winters::at(latlon_to_geo(lat, lon), YearCe(2026.0)).nordic();
        assert!(nordic(TROMSO.0, TROMSO.1) && nordic(59.9, 10.7) && nordic(60.2, 24.9));
        assert!(nordic(68.97, 33.09), "Murmansk is within the circle");
        assert!(!nordic(55.75, 37.6) && !nordic(43.7, -79.4));
    }

    #[test]
    fn smoke_rises_in_the_polar_night_from_most() {
        let share = |year: f64, night: f32, biome| {
            let at = Winters::at(latlon_to_geo(TROMSO.0, TROMSO.1), YearCe(year));
            let rises = |s: &u32| at.smoke(Some(biome), *s).rises(night);
            (0..2000).filter(rises).count() as f64 / 2000.0
        };
        use BiomeClass::*;
        assert!((share(1857.0, 1.0, Boreal) - 0.9).abs() < 0.03);
        assert!((share(2026.0, 1.0, Boreal) - 0.5).abs() < 0.04);
        assert!(share(2026.0, 0.0, TemperateBroadleaf) < 0.08);
        assert!(share(1857.0, 0.0, Boreal) < share(1857.0, 1.0, Boreal));
        assert_eq!(share(1857.0, 0.0, Tundra), share(1857.0, 1.0, Tundra));
    }
}
