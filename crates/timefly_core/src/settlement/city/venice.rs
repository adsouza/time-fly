//! Venice as its survey is drawn: a city on foot, of plastered houses under tile.
//!
//! The present-day survey tells neither how a street is walked nor what a house is built of, so
//! Venice was drawn as any modern town: asphalt streets with raised pavements, bridges for lorries
//! and red brick office blocks (Tony's canal shot, 2026-12-23).

use crate::deep_time::YearCe;
use crate::settlement::layout::{MATERIAL_BAKED_BRICK, MATERIAL_MUD_BRICK};
use crate::settlement::styles::place_style;
use crate::settlement::{MaterialId, Style};

/// The kit its surveyed houses build with (`data/culture/kits.json`): plaster over brick, painted
/// red or a pale ochre, under low roofs of tile.
pub const FAMILY: &str = "venetian-plaster";

/// Whether `(lat, lon)` lies in a city of canals in calendar `year` ([`Style::Lagoon`]): its
/// streets are footways paved with stone from wall to wall, and boats carry what wheels do
/// elsewhere.
pub fn on_foot(lat: f64, lon: f64, year: YearCe) -> bool {
    place_style(lat, lon, year) == Some(Style::Lagoon)
}

/// The plaster of the surveyed house at `(lat, lon)`: about two in five red
/// ([`MATERIAL_BAKED_BRICK`]), the others pale ([`MATERIAL_MUD_BRICK`]). It goes by the house's
/// place, so every region draws it the same.
pub fn plaster(lat: f64, lon: f64) -> MaterialId {
    let e6 = |v: f64| (v * 1e6).round() as i64 as u32;
    let mixed = (e6(lat).wrapping_mul(0x9E37_79B1) ^ e6(lon)).wrapping_mul(0x85EB_CA6B);
    if (mixed >> 16) % 5 < 2 {
        MATERIAL_BAKED_BRICK
    } else {
        MATERIAL_MUD_BRICK
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_canal_city_goes_on_foot() {
        let now = YearCe::PRESENT;
        for (name, lat, lon) in [
            ("San Marco", 45.4341, 12.3384),
            ("Cannaregio", 45.4440, 12.3270),
            ("the Giudecca", 45.4260, 12.3270),
        ] {
            assert!(on_foot(lat, lon, now), "{name}");
        }
        for (name, lat, lon) in [
            ("Mestre", 45.4900, 12.2420),
            ("the Lido", 45.4170, 12.3720),
            ("Amsterdam", 52.3730, 4.8930),
        ] {
            assert!(!on_foot(lat, lon, now), "{name}");
        }
        assert!(!on_foot(45.4341, 12.3384, YearCe(700.)));
    }

    #[test]
    fn both_plasters_stand_in_every_quarter() {
        let red = (0..1_000)
            .filter(|k| {
                let k = f64::from(*k);
                let (lat, lon) = (45.43 + k * 1.3e-5, 12.32 + (k * 0.37).fract() * 0.02);
                plaster(lat, lon) == MATERIAL_BAKED_BRICK
            })
            .count();
        assert!((300..500).contains(&red), "{red}");
    }
}
