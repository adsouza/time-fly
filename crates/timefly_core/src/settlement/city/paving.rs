//! What old cities pave their pavements and their stone streets with (Tony, 2026-12-28:
//! "Sidewalks are all drab concrete. Let's use textures to add more interesting patterns (e.g.
//! herringbone) in old cities and the old parts of new cities. Can we also add cobblestone
//! streets to old cities?").
//!
//! - **By custom.** Each country, and a few cities of their own, has one way of paving
//!   ([`Custom`]): the pavement ([`Walk`]) and the streets the map or the year says are stone
//!   ([`Stone`]).
//! - **By age.** Before [`CONCRETE_FROM_CE`] every kerbed pavement of a city is laid in its
//!   custom. From then on only the ground the city had built by its custom's last year
//!   ([`Custom::kept_ce`]) keeps it: the whole of an old city, and the old middle of a new one.
//!   How far that ground reached is an estimate from its people at the time, at
//!   [`PEOPLE_PER_HA`]. Ground razed and laid out afresh since has concrete.
//!
//! Sources: [York stone](https://en.wikipedia.org/wiki/Yorkstone) in Britain;
//! [bluestone](https://en.wikipedia.org/wiki/Bluestone) in New York;
//! [brick pavements](https://en.wikipedia.org/wiki/Brick_sidewalk) from Boston to Savannah;
//! [Portuguese pavement](https://en.wikipedia.org/wiki/Portuguese_pavement), first laid in Lisbon
//! in 1842 and in Rio de Janeiro from 1905;
//! [the *panot*](https://en.wikipedia.org/wiki/Panot) of Barcelona, chosen by the city in 1906;
//! [sampietrini](https://en.wikipedia.org/wiki/Sampietrini) in Rome; small-stone paving in arcs
//! ([*Kleinpflaster*](https://de.wikipedia.org/wiki/Pflastersteinbelag)) in central Europe;
//! [clinker bricks](https://en.wikipedia.org/wiki/Clinker_brick) in the Netherlands. The rest is
//! Claude's reading of what those countries' old towns have.

use crate::deep_time::YearCe;
use crate::geo::{EARTH_RADIUS_KM, GeoDir, geo_to_latlon};
use crate::settlement::recorded::RecordedCity;

const EARTH_RADIUS_M: f64 = EARTH_RADIUS_KM * 1_000.0;

/// The first year whose new pavements are concrete: American cities laid it from about 1890, most
/// others between the wars.
pub const CONCRETE_FROM_CE: YearCe = YearCe(1910.0);
/// How crowded the cities of the nineteenth century were, their yards and squares counted.
pub const PEOPLE_PER_HA: f64 = 150.0;
/// The smallest old middle (m from its centre), and the largest.
const OLD_M: std::ops::Range<f64> = 350.0..12_000.0;
/// How far (m) past a region's reach a city may lie and still set its paving.
const CITY_REACH_M: f64 = 40_000.0;
/// From this width (m) an avenue of a young city has concrete pavements, relaid since.
const RELAID_AVENUE_M: f64 = 11.0;

/// What a pavement is laid with.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum Walk {
    #[default]
    Concrete,
    /// Buff sandstone slabs.
    YorkStone,
    /// Blue-grey sandstone slabs.
    Bluestone,
    /// Grey granite slabs.
    Granite,
    /// Pale limestone slabs.
    Limestone,
    /// Dark basalt slabs.
    Basalt,
    /// Red bricks in herringbone.
    RedHerringbone,
    /// Red bricks in basketweave.
    RedBasketweave,
    /// Brown clinkers in basketweave.
    BrownBasketweave,
    /// Grey bricks in herringbone.
    GreyHerringbone,
    /// Small granite cubes in arcs.
    Mosaic,
    /// Barcelona's flower tiles.
    Panot,
    /// White limestone cubes with black waves.
    Calcada,
}

/// What a street of stone is laid with.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum Stone {
    /// Round river stones.
    Cobbles,
    /// Squared granite in courses.
    #[default]
    Setts,
    /// Granite cubes in arcs.
    Fans,
    /// Rome's dark basalt cubes in arcs.
    Sampietrini,
    /// Red bricks in herringbone.
    Klinkers,
    /// Large slabs.
    Slabs,
}

/// A country's or a city's way of paving.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Custom {
    pub walk: Walk,
    pub stone: Stone,
    /// The last year whose new streets were paved so.
    pub kept_ce: YearCe,
    /// Whether its avenues have been relaid in concrete.
    pub relaid: bool,
}

const fn old(walk: Walk, stone: Stone) -> Custom {
    Custom {
        walk,
        stone,
        kept_ce: YearCe(1900.0),
        relaid: false,
    }
}

const fn young(walk: Walk, stone: Stone) -> Custom {
    Custom {
        walk,
        stone,
        kept_ce: YearCe(1870.0),
        relaid: true,
    }
}

/// A custom still followed until the middle of the twentieth century.
const fn lasting(walk: Walk, stone: Stone) -> Custom {
    Custom {
        kept_ce: YearCe(1950.0),
        ..old(walk, stone)
    }
}

impl Custom {
    /// The custom of the city `name` in `country` (`data/culture/cities/cities.json`) in calendar
    /// `year`.
    pub fn of(name: &str, country: &str, year: YearCe) -> Custom {
        Self::of_city(name, country, year).unwrap_or_else(|| Self::of_country(country, year))
    }

    /// The custom of a city that has its own.
    fn of_city(name: &str, country: &str, year: YearCe) -> Option<Custom> {
        use Stone::*;
        use Walk::*;
        let american = country == "United States of America";
        Some(match name {
            "Barcelona" if year >= YearCe(1906.0) => lasting(Panot, Setts),
            "Rome" => old(Basalt, Sampietrini),
            "Macao" if year >= YearCe(1900.0) => lasting(Calcada, Setts),
            "New York" | "Albany" if american => young(Bluestone, Setts),
            "Boston" | "Salem" | "Charleston" | "Savannah" | "New Orleans" | "Portland"
            | "Providence" | "Alexandria" | "Washington D.C."
                if american =>
            {
                young(RedHerringbone, Cobbles)
            }
            // Copacabana's waves of 1970, too, on the beach the city had grown out to.
            "Rio de Janeiro" if year >= YearCe(1905.0) => Custom {
                kept_ce: YearCe(1970.0),
                ..lasting(Calcada, Setts)
            },
            "Hong Kong" | "Singapore" => young(Granite, Setts),
            _ => return None,
        })
    }

    fn of_country(country: &str, year: YearCe) -> Custom {
        use Stone::*;
        use Walk::*;
        match country {
            "United Kingdom" | "Britain" | "Wales" | "Ireland" => old(YorkStone, Setts),
            "United States of America" | "Canada" => young(RedBasketweave, Setts),
            "Australia" | "New Zealand" | "South Africa" => young(Bluestone, Setts),
            "Portugal" if year >= YearCe(1842.0) => lasting(Calcada, Setts),
            "Brazil" | "Angola" | "Mozambique" if year >= YearCe(1905.0) => lasting(Calcada, Setts),
            "Portugal" | "Brazil" | "Angola" | "Mozambique" => old(Limestone, Cobbles),
            "Netherlands" => lasting(BrownBasketweave, Klinkers),
            "Germany" | "Austria" | "Czech Republic" | "Slovakia" | "Poland" | "Hungary"
            | "Switzerland" | "Lithuania" | "Latvia" | "Estonia" | "Slovenia" | "Croatia" => {
                lasting(Mosaic, Fans)
            }
            "Denmark" | "Sweden" | "Norway" | "Finland" => old(Granite, Setts),
            "Italy" => old(Basalt, Slabs),
            "France" | "Belgium" => old(Granite, Fans),
            "Spain" => old(Granite, Setts),
            "Russian Federation" | "Ukraine" | "Belarus" | "Kazakhstan" | "Georgia" | "Armenia" => {
                old(Limestone, Setts)
            }
            "China" | "Taiwan" | "Republic of Korea" | "Vietnam" => old(GreyHerringbone, Slabs),
            "Japan" => old(Granite, Slabs),
            "India" | "Pakistan" | "Bangladesh" | "Nepal" => old(RedHerringbone, Klinkers),
            "Romania"
            | "Bulgaria"
            | "Serbia"
            | "Greece"
            | "Turkey"
            | "Albania"
            | "Bosnia and Herzegovina"
            | "North Macedonia" => old(Limestone, Cobbles),
            "Israel" | "Palestine" | "Lebanon" | "Syria" | "Jordan" | "Egypt" | "Morocco"
            | "Tunisia" | "Algeria" | "Libya" | "Yemen" | "Iraq" | "Iran" | "Malta" => {
                old(Limestone, Slabs)
            }
            "Mexico" | "Guatemala" | "Peru" | "Bolivia" | "Ecuador" | "Colombia" | "Cuba"
            | "Venezuela" | "Chile" | "Argentina" | "Uruguay" | "Paraguay" | "Panama"
            | "Nicaragua" | "Honduras" | "El Salvador" | "Dominican Republic" | "Puerto Rico"
            | "Philippines" => old(Basalt, Cobbles),
            _ => old(Limestone, Setts),
        }
    }
}

/// A city's old ground.
#[derive(Clone, Debug)]
struct OldGround {
    centre: GeoDir,
    /// Its radius over the ground (radians).
    reach: f64,
    custom: Custom,
}

/// The paving of a region's cities at one date.
#[derive(Clone, Debug)]
pub struct Paving {
    year: YearCe,
    cities: Vec<OldGround>,
}

/// The radius (m) of the ground that `people` had built on.
fn old_reach_m(people: f64) -> f64 {
    (people / PEOPLE_PER_HA * 1e4 / std::f64::consts::PI)
        .sqrt()
        .clamp(OLD_M.start, OLD_M.end)
}

impl Paving {
    /// The paving in calendar `year` of the `cities` within `reach_m` of `centre` and a little
    /// beyond.
    pub fn near(cities: &[RecordedCity], centre: GeoDir, reach_m: f64, year: YearCe) -> Paving {
        let within = ((reach_m + CITY_REACH_M) / EARTH_RADIUS_M).cos();
        let cities = cities
            .iter()
            .filter(|c| c.centre.0.dot(centre.0) >= within)
            .filter_map(|c| {
                let custom = Custom::of(&c.name, &c.country, year);
                let at = custom.kept_ce.min(year);
                let reach = old_reach_m(c.likely_people_in(at)?) / EARTH_RADIUS_M;
                Some(OldGround {
                    centre: c.centre,
                    reach,
                    custom,
                })
            })
            .collect();
        Paving { year, cities }
    }

    /// The city nearest to `dir`, by how far past its old ground that lies, and whether it is on
    /// it.
    fn city(&self, dir: GeoDir) -> Option<(&Custom, bool)> {
        crate::lookup::examined("paving", &self.cities)
            .map(|c| (c, c.centre.0.dot(dir.0).clamp(-1.0, 1.0).acos() - c.reach))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(c, past)| (&c.custom, past <= 0.0))
    }

    /// What the pavements at `dir` are laid with, along a street `width` m wide where that is known.
    pub fn walk(&self, dir: GeoDir, width: Option<f64>) -> Walk {
        let Some((custom, on_old_ground)) = self.city(dir) else {
            return Walk::Concrete;
        };
        if self.year < CONCRETE_FROM_CE {
            return custom.walk;
        }
        let (lat, lon) = geo_to_latlon(dir);
        let kept = on_old_ground
            && !(custom.relaid && width.is_some_and(|w| w >= RELAID_AVENUE_M))
            && !super::replanned::rebuilt_since(lat, lon, CONCRETE_FROM_CE, self.year);
        if kept { custom.walk } else { Walk::Concrete }
    }

    /// What a stone street at `dir` is laid with: its city's own stones on its old ground, and
    /// plain setts past it, but bricks out to the last of them where streets still are.
    pub fn stone(&self, dir: GeoDir) -> Stone {
        match self.city(dir) {
            Some((custom, on_old_ground))
                if on_old_ground
                    || self.year < CONCRETE_FROM_CE
                    || custom.stone == Stone::Klinkers =>
            {
                custom.stone
            }
            _ => Stone::Setts,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::latlon_to_geo;
    use crate::settlement::recorded::shipped_cities;

    fn at(lat: f64, lon: f64, year: f64) -> (GeoDir, Paving) {
        let dir = latlon_to_geo(lat, lon);
        (
            dir,
            Paving::near(shipped_cities(), dir, 20_000.0, YearCe(year)),
        )
    }

    fn walk(lat: f64, lon: f64, year: f64) -> Walk {
        let (dir, paving) = at(lat, lon, year);
        paving.walk(dir, Some(7.0))
    }

    fn stone(lat: f64, lon: f64) -> Stone {
        let (dir, paving) = at(lat, lon, 2026.0);
        paving.stone(dir)
    }

    #[test]
    fn old_cities_and_the_old_parts_of_new_ones_keep_their_paving() {
        for (place, lat, lon, laid) in [
            ("Bloomsbury", 51.5200, -0.1260, Walk::YorkStone),
            ("Greenwich Village", 40.7320, -74.0030, Walk::Bluestone),
            ("Beacon Hill", 42.3585, -71.0680, Walk::RedHerringbone),
            ("Society Hill", 39.9440, -75.1470, Walk::RedBasketweave),
            ("Prague's Old Town", 50.0870, 14.4210, Walk::Mosaic),
            ("the Eixample", 41.3930, 2.1640, Walk::Panot),
            ("Rossio", 38.7139, -9.1394, Walk::Calcada),
            ("Copacabana", -22.9710, -43.1830, Walk::Calcada),
            ("Trastevere", 41.8890, 12.4700, Walk::Basalt),
            ("the Jordaan", 52.3740, 4.8820, Walk::BrownBasketweave),
            ("Nanluoguxiang", 39.9370, 116.4030, Walk::GreyHerringbone),
            ("Old Delhi", 28.6506, 77.2300, Walk::RedHerringbone),
            // Laid out since: concrete.
            ("Forest Hills", 40.7190, -73.8440, Walk::Concrete),
            ("Las Vegas", 36.1147, -115.1728, Walk::Concrete),
            ("Croydon", 51.3720, -0.1000, Walk::Concrete),
            ("Rotterdam's centre", 51.9220, 4.4800, Walk::Concrete),
            ("Kaliningrad", 54.7100, 20.5100, Walk::Concrete),
            ("the open sea", 40.0, -40.0, Walk::Concrete),
        ] {
            assert_eq!(walk(lat, lon, 2026.0), laid, "{place}");
        }
        // Rotterdam before the bombs, and a city of 1900 out to its edge.
        assert_eq!(walk(51.9220, 4.4800, 1929.0), Walk::BrownBasketweave);
        assert_eq!(walk(40.7190, -73.8440, 1900.0), Walk::Bluestone);
        // Barcelona and Lisbon before their tiles and waves.
        assert_eq!(walk(41.3930, 2.1640, 1900.0), Walk::Granite);
        assert_eq!(walk(38.7139, -9.1394, 1820.0), Walk::Limestone);
    }

    #[test]
    fn a_young_citys_avenues_are_relaid() {
        let (dir, now) = at(40.7320, -74.0030, 2026.0);
        assert_eq!(now.walk(dir, Some(14.0)), Walk::Concrete);
        assert_eq!(now.walk(dir, None), Walk::Bluestone);
        let (dir, then) = at(40.7320, -74.0030, 1900.0);
        assert_eq!(then.walk(dir, Some(14.0)), Walk::Bluestone);
        let (dir, london) = at(51.5200, -0.1260, 2026.0);
        assert_eq!(london.walk(dir, Some(14.0)), Walk::YorkStone);
    }

    #[test]
    fn a_stone_street_is_laid_its_countrys_way() {
        assert_eq!(stone(41.8986, 12.4769), Stone::Sampietrini);
        assert_eq!(stone(52.3740, 4.8820), Stone::Klinkers);
        assert_eq!(stone(42.3585, -71.0680), Stone::Cobbles);
        assert_eq!(stone(40.7230, -74.0010), Stone::Setts);
        assert_eq!(stone(48.8860, 2.3400), Stone::Fans);
        assert_eq!(stone(45.4370, 12.3350), Stone::Slabs);
        assert_eq!(stone(40.0, -40.0), Stone::Setts);
        // Past the old towns: Berlin's Marzahn and Amsterdam's Bijlmer.
        assert_eq!(stone(52.5450, 13.5600), Stone::Setts);
        assert_eq!(stone(52.3180, 4.9550), Stone::Klinkers);
        // Alexandria in Egypt, not the one in Virginia.
        assert_eq!(walk(31.2000, 29.9000, 1900.0), Walk::Limestone);
    }

    #[test]
    fn a_larger_town_had_a_wider_old_middle() {
        assert_eq!(old_reach_m(0.0), OLD_M.start);
        assert_eq!(old_reach_m(1e9), OLD_M.end);
        assert!((old_reach_m(150_000.0) - 1784.0).abs() < 1.0);
    }
}
