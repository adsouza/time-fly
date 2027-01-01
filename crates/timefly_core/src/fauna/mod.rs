//! Land fauna: which animal turns up at a place and date. The tables of where and when each
//! animal lived are in `data/ecology/animals.json` ([`ranges`]); the code here decides how
//! often each turns up. The shell (`wildlife`) draws, places and animates them; marine
//! wildlife is [`crate::maritime::wildlife`], and the small animals a nymph meets under the water
//! are [`swimmers`].
//!
//! The stops split three ways: the Palaeozoic and dinosaur stops ([`ancient`]), fossil
//! Cenozoic assemblages from 50 Ma ([`cenozoic`]) and living animals in the last 21,000 years
//! ([`modern`]).

pub mod ancient;
pub mod basking;
pub mod cenozoic;
pub mod colonies;
pub mod ducks;
pub mod great_herds;
pub mod haulouts;
pub mod hippos;
pub mod kinds;
pub mod modern;
pub mod monkeys;
pub mod paddocks;
pub mod phylacine;
pub mod ranges;
pub mod sightings;
pub mod swimmers;

use crate::deep_time::{LAST_GLACIAL_MAXIMUM, YearsBp};
use crate::ranges::any;
use crate::region::biome::BiomeClass;
use crate::vegetation::continent::Continent;
use modern::Animal;

/// The animals of the recent stops (the last glacial on): bamboo, island and shore fauna.
pub const RECENT_MAX_YEARS: f64 = LAST_GLACIAL_MAXIMUM.0;
/// Fossil and living mammals from here on; dinosaurs and the Palaeozoic before.
pub const CENOZOIC_MAX_YEARS: f64 = 50e6;

/// Whether `age` has land animals at all: the Cenozoic stops, the Mesozoic from the latest
/// Triassic to the end of the Cretaceous, and the two Palaeozoic stops.
pub fn has_land_fauna(age: YearsBp) -> bool {
    let years = age.0;
    (0.0..=CENOZOIC_MAX_YEARS).contains(&years)
        || (66e6..=201e6).contains(&years)
        || matches!(years, 250e6 | 300e6)
}

/// Whether `age` is a Cenozoic stop (fossil and living mammals, 50 Ma on): settlements and
/// their fields can stand there, so animals keep off cleared ground.
pub fn is_cenozoic(age: YearsBp) -> bool {
    age.0 <= CENOZOIC_MAX_YEARS
}

/// Whether a plant `height_m` tall can anchor an encounter at `age`. The Cenozoic and the
/// Palaeozoic stops (250 Ma on) take any plant; the Mesozoic stops take only the cycads and
/// tree ferns of browsing height (1.15–3.5 m), so dinosaurs stand among what they ate.
pub fn anchors_encounter(age: YearsBp, height_m: f32) -> bool {
    is_cenozoic(age) || age.0 >= 250e6 || (1.15..=3.5).contains(&height_m)
}

/// Whether, with no low plant in a tile, a living animal's encounter may anchor on a tree
/// instead (and caravans and mangrove fauna appear): the recent stops only.
pub fn anchors_on_trees(age: YearsBp) -> bool {
    age.is_recent()
}

/// A land animal an encounter shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Creature {
    Ancient(ancient::Ancient),
    Fossil(cenozoic::Species),
    Living(Animal),
}

/// What turns up at a plant: maybe an animal, and whether a bamboo grove grows beside it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Encounter {
    pub creature: Option<Creature>,
    pub bamboo: bool,
}

/// Where an encounter is chosen: the plant's place, ground and seed.
#[derive(Clone, Copy, Debug)]
pub struct Site {
    pub age: YearsBp,
    pub continent: Continent,
    pub lat: f64,
    pub lon: f64,
    pub biome: BiomeClass,
    pub elevation_m: f64,
    pub seed: u32,
}

/// The encounter anchored at a plant. The table depends on the stop: fossil and living animals
/// from 50 Ma, dinosaurs and the Palaeozoic stops before that.
pub fn encounter(s: Site) -> Encounter {
    if s.age.0 > CENOZOIC_MAX_YEARS {
        // The era frame's latitude splits the Americas' crust at the Cretaceous stops; the
        // Western Interior Seaway is not modelled.
        let realm = ancient::Realm::at(s.continent, s.lat);
        return Encounter {
            creature: ancient::encounter(s.seed, s.age, realm).map(Creature::Ancient),
            bamboo: false,
        };
    }
    let fossil = cenozoic::choose(s.age, s.continent, s.lat, s.lon, s.biome, s.seed);
    let living = modern::choose(
        s.age,
        s.continent,
        s.lat,
        s.lon,
        s.biome,
        s.elevation_m,
        s.seed.rotate_left(13),
    );
    let bamboo = living != Some(Animal::Panda)
        && s.seed.is_multiple_of(5)
        && bamboo_habitat(s.age, s.lat, s.lon, s.biome);
    Encounter {
        creature: fossil
            .map(Creature::Fossil)
            .or(living.map(Creature::Living)),
        bamboo,
    }
}

/// Whether bamboo understorey grows at `lat`, `lon` in `biome` at `age`.
pub fn bamboo_habitat(age: YearsBp, lat: f64, lon: f64, biome: BiomeClass) -> bool {
    use BiomeClass::*;
    age.is_recent()
        && matches!(
            biome,
            TemperateBroadleaf | TemperateRainforest | TropicalRainforest
        )
        && any(&ranges::RANGES.bamboo, age, lat, lon)
}

/// A camel of the desert caravans.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Camel {
    Dromedary,
    Bactrian,
}

/// The camel that crosses the sand at `lat`, `lon` at `age`, if any.
pub fn camel_range(age: YearsBp, lat: f64, lon: f64) -> Option<Camel> {
    let t = &*ranges::RANGES;
    if any(&t.bactrian_camel, age, lat, lon) {
        Some(Camel::Bactrian)
    } else if any(&t.dromedary, age, lat, lon) {
        Some(Camel::Dromedary)
    } else {
        None
    }
}

/// Run the shore and island survey when any of its dated birds can occur,
/// as well as at recent stops for the other shore animals.
pub fn survey_shores(age: YearsBp) -> bool {
    age.0 <= RECENT_MAX_YEARS
        || ranges::RANGES
            .dodo
            .iter()
            .chain(&ranges::RANGES.penguin)
            .any(|a| a.dated(age))
}

/// Whether the dodo lives at `lat`, `lon` at `age` (Mauritius, until it was gone).
pub fn dodo_range(age: YearsBp, lat: f64, lon: f64) -> bool {
    any(&ranges::RANGES.dodo, age, lat, lon)
}

/// Whether `lat`, `lon` is in the Galápagos (present-day boxes; the shell clips them to each
/// snapshot's shore).
pub fn galapagos(lat: f64, lon: f64) -> bool {
    any(&ranges::RANGES.galapagos, YearsBp(0.), lat, lon)
}

/// The Galápagos animal on ground `height_m` above the sea at `lat`, `lon`, `sea` when the spot
/// is on the shore: marine iguanas on the low shore, land iguanas below 350 m, giant tortoises
/// in the highlands; `seed` shares the overlap.
pub fn galapagos_animal(lat: f64, lon: f64, height_m: f32, sea: bool, seed: u32) -> Option<Animal> {
    let t = &*ranges::RANGES;
    if !galapagos(lat, lon) || height_m <= 0. {
        return None;
    }
    if sea && height_m < 14. {
        return Some(Animal::MarineIguana);
    }
    let tortoise = any(&t.galapagos_tortoise, YearsBp(0.), lat, lon);
    let iguana = any(&t.galapagos_land_iguana, YearsBp(0.), lat, lon);
    if iguana && height_m < 350. && (!tortoise || seed & 16 != 0) {
        Some(Animal::LandIguana)
    } else if tortoise && (3.0..=850.).contains(&height_m) {
        Some(Animal::Tortoise)
    } else {
        None
    }
}

/// Whether sea turtles nest on the beaches at `lat`, `lon`.
pub fn turtle_nesting(lat: f64, lon: f64) -> bool {
    any(&ranges::RANGES.sea_turtle_nesting, YearsBp(0.), lat, lon)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region::biome::BiomeClass::*;
    use crate::vegetation::continent::Continent::*;

    #[test]
    fn bamboo_grows_in_recent_east_asian_broadleaf() {
        assert!(bamboo_habitat(YearsBp(0.), 31., 104., TemperateBroadleaf));
        assert!(!bamboo_habitat(YearsBp(0.), 31., 104., HotDesert));
        assert!(!bamboo_habitat(YearsBp(0.), 31., -104., TemperateBroadleaf));
        assert!(!bamboo_habitat(YearsBp(1e6), 31., 104., TemperateBroadleaf));
    }

    #[test]
    fn land_fauna_keeps_to_its_stops() {
        for years in [0., 21e3, 50e6, 66e6, 150e6, 201e6, 250e6, 300e6] {
            assert!(has_land_fauna(YearsBp(years)), "{years}");
        }
        for years in [51e6, 65e6, 202e6, 251e6, 400e6] {
            assert!(!has_land_fauna(YearsBp(years)), "{years}");
        }
    }

    #[test]
    fn the_older_stops_draw_their_own_animals() {
        use ancient::Ancient::*;
        let site = |age: f64, seed| Site {
            age: YearsBp(age),
            continent: Americas,
            lat: 45.,
            lon: -105.,
            biome: TemperateBroadleaf,
            elevation_m: 300.,
            seed,
        };
        assert_eq!(
            encounter(site(67e6, 4)).creature,
            Some(Creature::Ancient(Horned))
        );
        assert_eq!(
            encounter(site(250e6, 0)).creature,
            Some(Creature::Ancient(Lystrosaurus))
        );
        assert_eq!(
            encounter(site(300e6, 4)).creature,
            Some(Creature::Ancient(Sail))
        );
        assert!(!encounter(site(67e6, 5)).bamboo);
    }

    #[test]
    fn dodos_only_on_mauritius_before_1700() {
        let cutoff = YearsBp::of_year(1700).0;
        for age in [0., cutoff - 1., cutoff, 1e6] {
            assert!(!dodo_range(YearsBp(age), -20.24, 57.55));
        }
        for age in [cutoff + 1., 500., 21000., 100000.] {
            assert!(dodo_range(YearsBp(age), -20.24, 57.55));
            assert!(!dodo_range(YearsBp(age), -21.13, 55.53)); // Réunion
            assert!(!dodo_range(YearsBp(age), -19.72, 63.42)); // Rodrigues
        }
    }
    #[test]
    fn island_and_mainland_boundaries() {
        assert_eq!(
            galapagos_animal(-0.37, -91.55, 120., false, 0),
            Some(Animal::LandIguana)
        );
        assert_eq!(
            galapagos_animal(-0.82, -89.44, 80., false, 16),
            Some(Animal::Tortoise)
        );
        assert_eq!(galapagos_animal(-0.63, -90.35, -1., true, 0), None);
        assert_eq!(galapagos_animal(-0.63, -80., 3., true, 0), None);
        assert!(!turtle_nesting(-0.63, -90.35));
        assert_eq!(
            modern::choose(
                YearsBp(0.),
                Americas,
                31.,
                -95.,
                TemperateBroadleaf,
                300.,
                0
            ),
            Some(Animal::Armadillo)
        );
        assert_eq!(
            modern::choose(
                YearsBp(500.),
                Americas,
                31.,
                -95.,
                TemperateBroadleaf,
                300.,
                0
            ),
            None
        );
        assert_eq!(
            modern::choose(YearsBp(0.), Africa, -24., 21., Steppe, 300., 0),
            Some(Animal::Ostrich)
        );
        assert_eq!(
            modern::choose(YearsBp(0.), Africa, -24., 21., TropicalRainforest, 300., 0),
            Some(Animal::Leopard)
        );
    }

    #[test]
    fn eligibility_splits_the_stops_at_the_named_cutoffs() {
        use crate::deep_time::LAST_GLACIAL_MAXIMUM;
        assert!(LAST_GLACIAL_MAXIMUM.is_recent() && !YearsBp(21_001.).is_recent());
        assert!(anchors_on_trees(YearsBp(0.)) && !anchors_on_trees(YearsBp(100e3)));
        assert!(is_cenozoic(YearsBp(50e6)) && !is_cenozoic(YearsBp(66e6)));
        // Any plant anchors an encounter in the Cenozoic and the Palaeozoic; only browsing
        // height in the Mesozoic.
        for age in [0., 5e6, 250e6, 300e6] {
            assert!(anchors_encounter(YearsBp(age), 0.4), "{age}");
        }
        for age in [66e6, 150e6, 201e6] {
            assert!(!anchors_encounter(YearsBp(age), 0.4), "{age}");
            assert!(anchors_encounter(YearsBp(age), 2.0), "{age}");
            assert!(!anchors_encounter(YearsBp(age), 4.0), "{age}");
        }
    }
}
