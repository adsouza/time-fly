//! Eighteen-wheelers with shipping containers, on the highways the game draws.
//!
//! There is no table of routes. The settlement tiles hand over the highways they draw as
//! [`Stretch`]es, each in its traffic's own direction, and [`highways::Network`] joins them.
//! The trucks ([`drive`]) take whichever way on leads out of sight, so a truck never comes to
//! the end of the drawn road in front of the fly.
//!
//! Some highways ban trucks (New York's parkways, whose bridges are too low). Those the map
//! marks so are left out ([`banned`], `data/trucks/bans.bin`, baked by
//! `tools/bakers/bake_truck_bans.py`).

pub mod drive;
pub mod highways;
pub mod liveries;

pub use highways::{Network, Stretch, strung};

/// The ways (OpenStreetMap ids) that trucks may not use, in rising order: each the step from the
/// one before as a little-endian base-128 number.
const BANS: &[u8] = include_bytes!("../../../../data/trucks/bans.bin");

/// Whether trucks are banned from the street pack row `row`, a way's id with a digit after it.
pub fn banned(row: u64) -> bool {
    static WAYS: std::sync::LazyLock<Vec<u64>> = std::sync::LazyLock::new(|| ways(BANS));
    row % 10 == 2 && WAYS.binary_search(&(row / 10)).is_ok()
}

fn ways(table: &[u8]) -> Vec<u64> {
    let (mut found, mut way, mut step, mut shift) = (Vec::new(), 0, 0, 0);
    for byte in table {
        step |= u64::from(byte & 127) << shift;
        shift += 7;
        if byte & 128 == 0 {
            way += step;
            found.push(way);
            (step, shift) = (0, 0);
        }
    }
    found
}

/// What pulls the trailer.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Tractor {
    /// A long hood before the cab, and a bunk behind it: North America's and Australia's.
    Conventional,
    /// A flat-fronted cab over the engine, as nearly everywhere else.
    CabOver,
}

/// How trucks look and drive in a country.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Manners {
    pub tractor: Tractor,
    /// Whether they keep to the left.
    pub left: bool,
    /// The speeds (m/s) they cruise at.
    pub cruise: [f64; 2],
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_of_steps_gives_back_its_ways() {
        assert_eq!(ways(&[5, 0x80, 1, 0xFF, 0x7F]), [5, 133, 133 + 16_383]);
        assert!(ways(&[]).is_empty());
    }
}
