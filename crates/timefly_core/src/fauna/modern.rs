//! Animals of recent snapshots (the last 21,000 years). Their native ranges, which subdivide the
//! game's broad biomes, are in `data/ecology/animals.json` ([`super::ranges`]).
use super::ranges;
use crate::deep_time::YearsBp;
use crate::ranges::any;
use crate::{region::biome::BiomeClass, vegetation::continent::Continent};
use Animal::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Deserialize)]
pub enum Animal {
    Dragon,
    Panda,
    Elephant,
    Giraffe,
    Rhino,
    Zebra,
    Moose,
    Roo,
    Tapir,
    Peacock,
    Grizzly,
    Polar,
    Penguin,
    Gorilla,
    Orangutan,
    Walrus,
    Tiger,
    Lion,
    Leopard,
    Tortoise,
    LandIguana,
    MarineIguana,
    Turtle,
    Armadillo,
    Ostrich,
    Llama,
    Dodo,
    Python,
    Boa,
    GiantAnteater,
    SnowLeopard,
    Emu,
    IcelandicHorse,
    GilaMonster,
    SunBear,
    Perentie,
    Tegu,
}
pub const ALL: &[Animal] = &[
    Dragon,
    Panda,
    Elephant,
    Giraffe,
    Rhino,
    Zebra,
    Moose,
    Roo,
    Tapir,
    Peacock,
    Grizzly,
    Polar,
    Penguin,
    Gorilla,
    Orangutan,
    Walrus,
    Tiger,
    Lion,
    Leopard,
    Tortoise,
    LandIguana,
    MarineIguana,
    Turtle,
    Armadillo,
    Ostrich,
    Llama,
    Dodo,
    Python,
    Boa,
    GiantAnteater,
    SnowLeopard,
    Emu,
    IcelandicHorse,
    GilaMonster,
    SunBear,
    Perentie,
    Tegu,
];

/// A living animal on land at `age`, or `None`; `seed` rolls the encounter, the pick among the
/// animals the table allows there, and the sparse animals' extra roll.
pub fn choose(
    age: YearsBp,
    c: Continent,
    lat: f64,
    lon: f64,
    b: BiomeClass,
    elevation: f64,
    seed: u32,
) -> Option<Animal> {
    if age.0 < 0. || seed % 10 >= 3 {
        return None;
    }
    let spot = ranges::Spot {
        age,
        continent: c,
        lat,
        lon,
        biome: b,
        elevation,
    };
    let mut choices = Vec::new();
    for rule in ranges::RANGES.modern.iter().filter(|r| r.holds(spot)) {
        for &animal in &rule.animals {
            if !choices.contains(&animal) {
                choices.push(animal);
            }
        }
    }
    let pick = choices
        .get((seed as usize / 10) % choices.len().max(1))
        .copied()?;
    (!pick.sparse() || sparse_roll(seed)).then_some(pick)
}

/// Predators and the biggest animals turn up a third as often as the
/// grazers around them, and so do Gila monsters, which spend most of their lives underground.
pub fn sparse_roll(seed: u32) -> bool {
    (seed / 1000).is_multiple_of(3)
}

impl Animal {
    pub fn sparse(self) -> bool {
        matches!(
            self,
            Tiger
                | Lion
                | Leopard
                | SnowLeopard
                | Grizzly
                | SunBear
                | Polar
                | Python
                | Boa
                | GiantAnteater
                | Dragon
                | Gorilla
                | Orangutan
                | Panda
                | Rhino
                | IcelandicHorse
                | GilaMonster
                | Perentie
        )
    }

    /// Whether it lives in herds that roam wide country: a herd is met only where it is marked
    /// from the air ([`super::sightings`]), never by chance in every few tiles.
    pub fn roams_in_herds(self) -> bool {
        self == IcelandicHorse
    }
}

pub fn coastal(age: YearsBp, lat: f64, lon: f64, seed: u32) -> Option<Animal> {
    if age.0 < 0. || seed % 10 >= 3 {
        return None;
    }
    let t = &*ranges::RANGES;
    if any(&t.penguin, age, lat, lon) {
        return Some(Penguin);
    }
    if age.0 > super::RECENT_MAX_YEARS {
        return None;
    }
    if any(&t.polar_bear, age, lat, lon) {
        if any(&t.walrus, age, lat, lon) && seed & 16 != 0 {
            return Some(Walrus);
        }
        return sparse_roll(seed).then_some(Polar);
    }
    None
}

// Bare coastal tiles have no shrubs. Probe for actual sea water nearby.

#[cfg(test)]
mod tests {
    use super::*;
    use BiomeClass::*;
    use Continent::*;
    fn seen(age: f64, c: Continent, lat: f64, lon: f64, b: BiomeClass) -> Vec<Animal> {
        let mut all: Vec<_> = (0..300)
            .filter_map(|s| choose(YearsBp(age), c, lat, lon, b, 200., s))
            .collect();
        all.dedup();
        all.sort_by_key(|a| *a as usize);
        all.dedup();
        all
    }

    #[test]
    fn giant_anteaters_stay_in_recent_american_lowlands() {
        for (lat, lon, biome) in [
            (15., -84., TropicalRainforest),
            (-3., -60., TropicalRainforest),
            (-17., -57., MonsoonSavanna),
            (-25., -61., Steppe),
        ] {
            for age in [0., 21000.] {
                assert!(seen(age, Americas, lat, lon, biome).contains(&GiantAnteater));
            }
            assert!(!seen(21001., Americas, lat, lon, biome).contains(&GiantAnteater));
            assert!(!(0..300).any(|seed| choose(
                YearsBp(0.),
                Americas,
                lat,
                lon,
                biome,
                2400.,
                seed
            ) == Some(GiantAnteater)));
        }
        for (lat, lon, biome) in [
            (17., -90., TropicalRainforest),
            (-40., -65., Steppe),
            (-17., -57., Alpine),
        ] {
            assert!(!seen(0., Americas, lat, lon, biome).contains(&GiantAnteater));
        }
    }

    #[test]
    fn gila_monsters_keep_to_the_deserts_of_the_american_southwest() {
        let there = |age: f64, lat: f64, lon: f64, biome, height: f64| {
            (0..9_000).any(|seed| {
                choose(YearsBp(age), Americas, lat, lon, biome, height, seed) == Some(GilaMonster)
            })
        };
        for (place, lat, lon, biome, height) in [
            ("Tucson", 32.2, -110.9, HotDesert, 750.),
            ("Phoenix", 33.4, -112.1, HotDesert, 340.),
            ("St George", 37.1, -113.6, Steppe, 850.),
            ("Red Rock Canyon", 36.1, -115.4, ColdDesert, 1100.),
            ("Hermosillo", 29.1, -110.9, HotDesert, 250.),
            ("Los Mochis", 25.9, -108.9, MonsoonSavanna, 60.),
            (
                "Gila Cliff Dwellings' lowlands",
                32.8,
                -108.6,
                Steppe,
                1400.,
            ),
        ] {
            for age in [0., 21_000.] {
                assert!(there(age, lat, lon, biome, height), "{place} at {age}");
            }
            assert!(!there(21_001., lat, lon, biome, height), "{place}");
            assert!(!there(0., lat, lon, biome, 1_900.), "over {place}");
            assert!(!there(0., lat, lon, IceCap, height), "{place}");
        }
        for (place, lat, lon) in [
            ("Baja California", 28., -113.5),
            ("Los Angeles", 34., -118.2),
            ("El Paso", 31.8, -106.4),
            ("Flagstaff", 35.2, -111.7),
            ("Grand Canyon", 36.1, -112.1),
            ("Mexico City", 19.4, -99.1),
        ] {
            assert!(!there(0., lat, lon, HotDesert, 500.), "{place}");
        }
    }

    #[test]
    fn perenties_and_tegus_keep_to_their_own_continents() {
        let there = |animal, age: f64, continent, (lat, lon), biome, height: f64| {
            (0..9_000).any(|seed| {
                choose(YearsBp(age), continent, lat, lon, biome, height, seed) == Some(animal)
            })
        };
        for (place, at, biome) in [
            ("Exmouth", (-22.2, 114.), HotDesert),
            ("Newman", (-23.4, 119.7), HotDesert),
            ("Alice Springs", (-23.7, 133.9), ColdDesert),
            ("Uluru", (-25.3, 131.), HotDesert),
            ("Birdsville", (-25.9, 139.4), HotDesert),
            ("Longreach's west", (-23., 142.), Steppe),
        ] {
            for age in [0., 21_000.] {
                assert!(there(Perentie, age, Australia, at, biome, 300.), "{place}");
            }
            assert!(!there(Perentie, 21_001., Australia, at, biome, 300.));
        }
        for (place, at) in [
            ("Perth", (-31.9, 116.)),
            ("Adelaide", (-34.9, 138.6)),
            ("Darwin", (-12.5, 131.)),
            ("Brisbane", (-27.5, 153.)),
        ] {
            assert!(!there(Perentie, 0., Australia, at, Steppe, 50.), "{place}");
        }
        for (place, at, biome) in [
            ("Buenos Aires", (-34.8, -58.5), TemperateBroadleaf),
            ("Montevideo's hills", (-34., -55.5), Steppe),
            ("Córdoba", (-31.4, -63.), Steppe),
            ("Asunción", (-25.3, -57.), MonsoonSavanna),
            ("São Paulo's west", (-22.5, -49.), MonsoonSavanna),
            ("the Chapada Diamantina", (-12.6, -41.4), MonsoonSavanna),
        ] {
            assert!(there(Tegu, 0., Americas, at, biome, 400.), "{place}");
            assert!(!there(Tegu, 0., Americas, at, biome, 1_300.), "{place}");
        }
        for (place, at) in [
            ("Manaus", (-3.1, -60.)),
            ("Miami", (25.8, -80.4)),
            ("Patagonia", (-43., -68.)),
            ("La Paz", (-16.5, -68.)),
        ] {
            assert!(!there(Tegu, 0., Americas, at, Steppe, 50.), "{place}");
        }
    }

    #[test]
    fn sun_bears_live_in_the_lowland_forests_of_southeast_asia() {
        let there = |age: f64, lat: f64, lon: f64, biome, height: f64| {
            (0..9_000).any(|seed| {
                choose(YearsBp(age), Eurasia, lat, lon, biome, height, seed) == Some(SunBear)
            })
        };
        for (place, lat, lon) in [
            ("Danum Valley, Borneo", 4.96, 117.7),
            ("Kerinci, Sumatra", -1.7, 101.3),
            ("Taman Negara", 4.5, 102.4),
            ("Khao Yai", 14.4, 101.4),
            ("the Cardamom Mountains", 12., 103.2),
            ("Namdapha, India", 27.4, 96.4),
        ] {
            for age in [0., 21_000.] {
                assert!(there(age, lat, lon, TropicalRainforest, 300.), "{place}");
            }
            assert!(!there(21_001., lat, lon, TropicalRainforest, 300.));
            assert!(!there(0., lat, lon, TropicalRainforest, 2_200.));
            assert!(!there(0., lat, lon, Alpine, 300.), "{place}");
        }
        for (place, lat, lon) in [
            ("Java", -6.8, 107.),
            ("Sulawesi", -1.5, 120.8),
            ("Palawan", 9.8, 118.7),
            ("Sri Lanka", 7.3, 80.6),
            ("Hainan", 19., 109.6),
        ] {
            assert!(!there(0., lat, lon, TropicalRainforest, 300.), "{place}");
        }
    }

    #[test]
    fn snow_leopards_keep_to_open_himalayan_highlands() {
        let present = |age, lat, lon, biome, height| {
            (0..100).any(|seed| {
                choose(YearsBp(age), Eurasia, lat, lon, biome, height, seed) == Some(SnowLeopard)
            })
        };
        for (lat, lon, biome) in [
            (34., 77.5, ColdDesert),
            (30.5, 79.6, Steppe),
            (28.7, 84., Alpine),
            (27.9, 89.5, Tundra),
        ] {
            assert!(present(0., lat, lon, biome, 4200.));
        }
        assert!(!present(0., 28., 86.9, Alpine, 2999.));
        assert!(!present(0., 28., 86.9, Alpine, 5501.));
        assert!(!present(0., 28., 86.9, IceCap, 4600.));
        assert!(!present(0., 28., 86.9, TropicalRainforest, 3200.));
        assert!(!present(0., 46., 10., Alpine, 3600.));
        assert!(!present(0., 34., 86.9, Steppe, 4200.));
        assert!(!present(100_000., 28., 86.9, Alpine, 4200.));
    }

    #[test]
    fn big_cats_keep_their_historical_ranges() {
        let has = |v: Vec<Animal>, a| v.contains(&a);
        // South China tigers at 1929 but not today; Sumatra's tigers today.
        assert!(has(
            seen(97., Eurasia, 26., 113., TemperateBroadleaf),
            Tiger
        ));
        assert!(!has(
            seen(0., Eurasia, 26., 113., TemperateBroadleaf),
            Tiger
        ));
        assert!(has(seen(0., Eurasia, -1., 102., TropicalRainforest), Tiger));
        // Caspian tigers before 1970 only.
        assert!(has(seen(97., Eurasia, 40., 62., Steppe), Tiger));
        assert!(!has(seen(0., Eurasia, 40., 62., Steppe), Tiger));
        // Asiatic lions in Gir today, in Mesopotamia only before the 1940s.
        assert!(has(seen(0., Eurasia, 21.1, 70.8, MonsoonSavanna), Lion));
        assert!(has(seen(500., Eurasia, 33., 44., Steppe), Lion));
        assert!(!has(seen(0., Eurasia, 33., 44., Steppe), Lion));
        // Barbary lions before the 1920s.
        assert!(has(seen(500., Africa, 34., 3., Mediterranean), Lion));
        assert!(!has(seen(0., Africa, 34., 3., Mediterranean), Lion));
    }

    #[test]
    fn emus_roam_mainland_australia_and_historical_tasmania() {
        for (lat, lon, biome) in [
            (-27., 142., Steppe),
            (-18., 135., MonsoonSavanna),
            (-34., 116., Mediterranean),
            (-36., 148., TemperateBroadleaf),
        ] {
            for age in [0., 21000.] {
                assert!(
                    seen(age, Australia, lat, lon, biome).contains(&Emu),
                    "{age} {lat} {lon} {biome:?}"
                );
            }
            assert!(!seen(21001., Australia, lat, lon, biome).contains(&Emu));
        }
        assert!(!seen(0., Australia, -16., 145., TropicalRainforest).contains(&Emu));
        assert!(!seen(0., Australia, -25., 128., HotDesert).contains(&Emu));
        assert!(!seen(0., Americas, -27., 142., Steppe).contains(&Emu));
        assert!(!seen(0., Africa, -27., 142., Steppe).contains(&Emu));
        assert!(!seen(0., Australia, -42., 172., TemperateBroadleaf).contains(&Emu));

        let cutoff = YearsBp::of_year(1865).0;
        for age in [21000., 500., cutoff] {
            assert!(
                seen(age, Australia, -42., 146.5, TemperateBroadleaf).contains(&Emu),
                "{age}"
            );
        }
        for age in [YearsBp::of_year(1866).0, 0.] {
            assert!(
                !seen(age, Australia, -42., 146.5, TemperateBroadleaf).contains(&Emu),
                "{age}"
            );
        }
    }
    #[test]
    fn horses_roam_iceland_from_the_settlement_on() {
        let at = |year: i32, lat, lon, b, height| {
            let age = if year > 2025 {
                0.
            } else {
                YearsBp::of_year(year).0
            };
            (0..300).any(|s| {
                choose(YearsBp(age), Eurasia, lat, lon, b, height, s) == Some(IcelandicHorse)
            })
        };
        // Skagafjörður, the southern lowlands and the edge of the highlands.
        for (lat, lon, b, height) in [
            (65.6, -19.4, Tundra, 120.),
            (63.8, -20.4, TemperateBroadleaf, 60.),
            (64.0, -19.4, Tundra, 550.),
        ] {
            for year in [880, 1200, 1900, 2026] {
                assert!(at(year, lat, lon, b, height), "{year} {lat} {lon}");
            }
            assert!(!at(800, lat, lon, b, height), "before the Norse");
        }
        // Not on the bare high desert, the ice, Surtsey or over the sea.
        assert!(!at(2026, 64.8, -18.5, Tundra, 900.));
        assert!(!at(2026, 64.4, -16.8, IceCap, 500.));
        assert!(!at(2026, 63.3, -20.6, Tundra, 40.));
        assert!(!at(2026, 62.0, -6.8, Tundra, 100.));
    }
}
