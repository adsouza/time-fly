//! Rare animals marked from the air, from the earliest land fauna to today.
//!
//! Wildlife exists only within a few hundred metres of the camera, so from flying height a rare
//! animal is impossible to find. The region instead looks ahead: on a lattice of [`CELL_M`]
//! cells out to [`REACH_M`] around the camera, each cell rolls once ([`sought`] or [`land_at`]) for the rare
//! animal its place allows; the shell checks the ground in the cell, marks the spot with dots and
//! puts the animal there when the camera comes close.

use super::modern::Animal;
use super::ranges::RANGES;
use super::{
    Camel, Creature, Site, ancient::Ancient, camel_range, cenozoic::Species, encounter,
    has_land_fauna, turtle_nesting,
};
use crate::deep_time::YearsBp;
use crate::geo::{geo_to_latlon, render_to_geo};
use crate::ranges::any;
use crate::region::biome::BiomeClass;
use crate::region::grid::RegionGrid;
use crate::terrain::blended_height_m;
use crate::vegetation::{continent::Continent, lattice::seed_unit, place::survey_habitat};

/// The lattice's cell (m): one rare animal at most in each.
pub const CELL_M: f64 = 750.0;
/// How far from the camera the cells are looked at (m).
pub const REACH_M: f64 = 12_000.0;

/// A rare animal worth marking from the air.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sight {
    /// A living animal, including those at the fossil and dinosaur stops.
    Land(Creature),
    /// Polar bears and walruses on Arctic shores, sea turtles on their nesting beaches.
    Shore(Animal),
    /// A camel caravan on the dunes.
    Caravan(Camel),
    /// A scorpion on the dunes, found only by landing beside it.
    Scorpion,
}

/// Use the local survey's ordinary roll, ranges and plate-aware continent. Modern species
/// have a scarcity flag. Older stops have few species per biome, so sample only a fraction
/// of their encounters to avoid blanketing a plain with hundreds of marks.
pub fn land_at(grid: &RegionGrid, x: f64, z: f64, seed: u32) -> Option<Creature> {
    let age = grid.spec.snapshot;
    if !has_land_fauna(age) {
        return None;
    }
    let dir = grid.spec.frame().local_to_dir(x, z);
    let (biome, continent, snowy) = survey_habitat(grid, x, z, dir, seed)?;
    if biome == BiomeClass::IceCap {
        return None;
    }
    let (lat, lon) = geo_to_latlon(render_to_geo(dir));
    let creature = encounter(Site {
        age,
        continent,
        lat,
        lon,
        biome,
        elevation_m: f64::from(blended_height_m(grid, x, z)),
        seed,
    })
    .creature?;
    // The ice byte includes snow above the local snowline, even on rocky slopes.
    // Only snow leopards can use those sites. Ice caps are excluded above.
    if snowy && creature != Creature::Living(Animal::SnowLeopard) {
        return None;
    }
    // Hot deserts were too bare for the older stops' animals.
    if biome == BiomeClass::HotDesert && !matches!(creature, Creature::Living(_)) {
        return None;
    }
    marked(creature, seed).then_some(creature)
}

/// Whether a cell about `x`, `z` looks for a spinosaur by its water, given its `roll`: half of
/// those where they lived ([`super::ancient::spinosaurs_fish`]).
pub fn spinosaur_at(grid: &RegionGrid, x: f64, z: f64, roll: u32) -> bool {
    let age = grid.spec.snapshot;
    let dir = grid.spec.frame().local_to_dir(x, z);
    let (lat, _) = geo_to_latlon(render_to_geo(dir));
    // The latitude and the time first: they are the cheapest to look up.
    super::ancient::spinosaurs_fish(age, Continent::Africa, lat)
        && seed_unit(roll, 3) < 0.5
        && survey_habitat(grid, x, z, dir, roll)
            .is_some_and(|(_, continent, _)| continent == Continent::Africa)
}

fn marked(creature: Creature, seed: u32) -> bool {
    use Species::*;
    match creature {
        Creature::Living(a) => a.sparse(),
        Creature::Ancient(Ancient::Bones)
        | Creature::Fossil(MammothBones | HornedBones | BirdBones | CatBones) => false,
        // A hunt is worth the flight: half of them show.
        Creature::Ancient(a) if a.hunts() => seed_unit(seed, 8) < 0.5,
        // A herd stands only where it is marked, and is many animals.
        Creature::Ancient(a) if a.roams_in_herds() => seed_unit(seed, 8) < 0.25,
        Creature::Fossil(_) | Creature::Ancient(_) => seed_unit(seed, 8) < 0.125,
    }
}

/// The rare animal a cell centred at `lat`, `lon` looks for at `age`, given its `roll`, if any:
/// half the Arctic cells a polar bear (or, where walruses haul out, half of those a walrus
/// group), half the nesting coast's cells a turtle, a third of the camel lands' cells a caravan,
/// and an eighth of all other cells a scorpion. The ground decides whether it is there.
pub fn sought(age: YearsBp, lat: f64, lon: f64, roll: u32) -> Option<Sight> {
    if !age.is_recent() {
        return None;
    }
    let t = &*RANGES;
    let one_in = |n: u32, shift: u32| (roll >> shift).is_multiple_of(n);
    if any(&t.polar_bear, age, lat, lon) {
        return one_in(2, 0).then(|| {
            if any(&t.walrus, age, lat, lon) && roll & 16 != 0 {
                Sight::Shore(Animal::Walrus)
            } else {
                Sight::Shore(Animal::Polar)
            }
        });
    }
    if turtle_nesting(lat, lon) && one_in(2, 0) {
        return Some(Sight::Shore(Animal::Turtle));
    }
    if let Some(camel) = camel_range(age, lat, lon)
        && one_in(3, 0)
    {
        return Some(Sight::Caravan(camel));
    }
    one_in(8, 8).then_some(Sight::Scorpion)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hash(r: u32) -> u32 {
        let mut x = r.wrapping_mul(0x9e37_79b9) ^ 0x85eb_ca6b;
        x ^= x >> 16;
        x = x.wrapping_mul(0x7feb_352d);
        x ^= x >> 15;
        x.wrapping_mul(0x846c_a68b) ^ (x >> 16)
    }

    #[test]
    fn only_scarce_modern_animals_and_live_prehistoric_encounters_are_marked() {
        for &a in super::super::modern::ALL {
            assert_eq!(marked(Creature::Living(a), 0), a.sparse());
        }
        for &s in super::super::cenozoic::ALL {
            let bones = matches!(
                s,
                Species::MammothBones
                    | Species::HornedBones
                    | Species::BirdBones
                    | Species::CatBones
            );
            assert_eq!(
                (0..256).any(|seed| marked(Creature::Fossil(s), seed)),
                !bones,
                "{s:?}"
            );
        }
        for a in [
            Ancient::Browser,
            Ancient::Sleeper,
            Ancient::Plated,
            Ancient::Horned,
            Ancient::Tyrannosaur,
            Ancient::Ankylosaur,
            Ancient::Iguanodont,
            Ancient::Edmontosaur,
            Ancient::Torvosaur,
            Ancient::Bones,
        ] {
            let count = (0..2048)
                .filter(|&seed| marked(Creature::Ancient(a), seed))
                .count();
            if a == Ancient::Bones {
                assert_eq!(count, 0);
            } else if a.hunts() || a.roams_in_herds() {
                assert!((900..1150).contains(&count), "{a:?} {count}");
            } else {
                assert!((160..360).contains(&count), "{a:?} {count}");
            }
        }
    }

    fn share(lat: f64, lon: f64, want: Sight) -> f64 {
        let hits = (0..4000u32)
            .filter(|&r| sought(YearsBp(0.), lat, lon, hash(r)) == Some(want))
            .count();
        hits as f64 / 4000.
    }

    #[test]
    fn each_place_looks_for_its_own_rare_animal() {
        // Svalbard: polar bears and walruses; no scorpions on the ice.
        assert!(share(78.2, 15.6, Sight::Shore(Animal::Polar)) > 0.2);
        assert!(share(78.2, 15.6, Sight::Shore(Animal::Walrus)) > 0.1);
        assert_eq!(share(78.2, 15.6, Sight::Scorpion), 0.);
        // The Sahara's dromedaries, the Gobi's Bactrians.
        assert!(share(24., 10., Sight::Caravan(Camel::Dromedary)) > 0.25);
        assert!(share(43., 103., Sight::Caravan(Camel::Bactrian)) > 0.25);
        // Scorpions anywhere else, an eighth of the cells, before the sand is checked.
        let s = share(24., 10., Sight::Scorpion);
        assert!((0.05..0.12).contains(&s), "{s}");
        // Nothing before the recent past.
        assert_eq!(sought(YearsBp(30_000.), 78.2, 15.6, 0), None);
    }
}
