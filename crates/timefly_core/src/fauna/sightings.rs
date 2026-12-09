//! Rare animals marked from the air where the ground is all one colour (snow and ice, sand).
//!
//! Wildlife exists only within a few hundred metres of the camera, so from flying height a rare
//! animal is impossible to find. The region instead looks ahead: on a lattice of [`CELL_M`]
//! cells out to [`REACH_M`] around the camera, each cell rolls once ([`sought`]) for the rare
//! animal its place allows; the shell checks the ground in the cell, marks the spot with dots and
//! puts the animal there when the camera comes close.

use super::modern::Animal;
use super::ranges::RANGES;
use super::{Camel, RECENT_MAX_YEARS, camel_range, turtle_nesting};
use crate::deep_time::YearsBp;
use crate::ranges::any;

/// The lattice's cell (m): one rare animal at most in each.
pub const CELL_M: f64 = 750.0;
/// How far from the camera the cells are looked at (m).
pub const REACH_M: f64 = 12_000.0;

/// A rare animal worth marking from the air.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sight {
    /// Polar bears and walruses on Arctic shores, sea turtles on their nesting beaches.
    Shore(Animal),
    /// A camel caravan on the dunes.
    Caravan(Camel),
    /// A scorpion on the dunes, found only by landing beside it.
    Scorpion,
}

/// The rare animal a cell centred at `lat`, `lon` looks for at `age`, given its `roll`, if any:
/// half the Arctic cells a polar bear (or, where walruses haul out, half of those a walrus
/// group), half the nesting coast's cells a turtle, a third of the camel lands' cells a caravan,
/// and an eighth of all other cells a scorpion. The ground decides whether it is there.
pub fn sought(age: YearsBp, lat: f64, lon: f64, roll: u32) -> Option<Sight> {
    if !(0.0..=RECENT_MAX_YEARS).contains(&age.0) {
        return None;
    }
    let t = &*RANGES;
    let one_in = |n: u32, shift: u32| (roll >> shift).is_multiple_of(n);
    if any(&t.polar_bear, age.0, lat, lon) {
        return one_in(2, 0).then(|| {
            if any(&t.walrus, age.0, lat, lon) && roll & 16 != 0 {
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
