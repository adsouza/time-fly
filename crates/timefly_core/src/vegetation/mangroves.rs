//! Where mangrove forests stand today: the share of the ground under mangroves, from
//! `data/vegetation/mangroves.bin` (`tools/bakers/bake_mangroves.py`: ESA WorldCover's mangrove
//! class, through Overture Maps' land cover, on 15″ cells in [`LEVELS`] steps).
//!
//! The generator reads [`cover`] at each texel of a Holocene region ([`texel_level`]) and keeps
//! it in the ecology field's byte 1 beside the continent
//! ([`ecology_mangrove`](crate::region::grid::ecology_mangrove)). From there the terrain paints a
//! closed, dark canopy over tidal mud and plant placement stands mangrove trees, so a delta's
//! forest reads from altitude as from the ground. The map is today's: the tidal coast has stood
//! where it is through the late Holocene, and mangroves cleared for shrimp ponds and rice in the
//! last decades are not drawn back for earlier stops. Stands people planted start in their year
//! ([`PLANTED`]).

use std::sync::OnceLock;

use crate::deep_time::{YearCe, YearsBp};
use crate::region::tiled::TiledMap;

/// The file's magic: "Time Fly mangroves", version 1.
const MAGIC: &[u8; 4] = b"TFM1";
/// A full cell's level (the bake's `LEVELS`).
pub const LEVELS: u8 = 15;
/// Mangroves are drawn from today's map back to this age (years): the Holocene, when the sea
/// rose to about today's level and the tidal coasts took their present places.
pub const MANGROVE_MAX_AGE_Y: f64 = 11_700.0;
/// The texel heights (m above the era's sea) mangroves stand on: tidal mud from a little under
/// the sea's level (a creek bank the drawn water may cover) to the highest spring tides with
/// the coarse relief's error, fading out over the top metres.
pub const MANGROVE_HEIGHT_M: (f64, f64, f64) = (-3.0, 6.0, 12.0);
/// The map's cover at which a stand starts and at which it closes ([`stand`]). A 15″ cell
/// averages forest with the creeks, flats and salt pans between its stands, so a half-covered
/// cell is closed forest cut by channels, not a thin wood; `terrain.wesl`'s MANGROVE_STAND
/// paints by the same curve.
pub const MANGROVE_STAND: (f32, f32) = (0.1, 0.5);

fn bytes() -> &'static [u8] {
    crate::packed::packed_bytes!("vegetation/mangroves.bin")
}

/// The levels, [`LEVELS`] a full cell.
fn map() -> &'static TiledMap {
    static MAP: OnceLock<TiledMap> = OnceLock::new();
    MAP.get_or_init(|| TiledMap::read("mangrove", bytes(), MAGIC, 8, 1))
}

/// Coasts whose mangroves people planted: `[south, west, north, east]` (degrees) and the year
/// from which the map's stands are drawn there. Red mangroves were set on Molokaʻi in 1902 to
/// hold its mudflats and round Oʻahu in 1922, spreading to the other islands since
/// (Allen 1998, *Mangroves as alien species: the case of Hawaii*, Global Ecology and
/// Biogeography Letters 7); a Pacific one was set on Moʻorea in 1930 and has spread through the
/// Society Islands.
const PLANTED: [([f64; 4], YearCe); 3] = [
    ([20.9, -157.4, 21.3, -156.6], YearCe(1902.0)),
    ([18.5, -160.6, 22.5, -154.5], YearCe(1922.0)),
    ([-18.5, -153.0, -15.5, -148.0], YearCe(1930.0)),
];

/// Whether today's stands at a place had been planted by `age`, or grew there by themselves.
fn arrived(age: YearsBp, lat: f64, lon: f64) -> bool {
    PLANTED
        .iter()
        .find(|([s, w, n, e], _)| (*s..=*n).contains(&lat) && (*w..=*e).contains(&lon))
        .is_none_or(|&(_, year)| age.date() >= year)
}

/// The share of the ground under mangroves today (0..1) at a latitude and longitude (degrees).
pub fn cover(lat: f64, lon: f64) -> f64 {
    let m = map();
    let sum: f64 = m
        .round(lat, lon)
        .iter()
        .map(|&(i, j, w)| w * f64::from(m.byte(0, i, j)))
        .sum();
    sum / f64::from(LEVELS)
}

/// The mangrove level (0..=[`LEVELS`]) a texel stores: today's [`cover`] at its present-day
/// position, on Holocene ground ([`MANGROVE_MAX_AGE_Y`]) of height `h_m` within
/// [`MANGROVE_HEIGHT_M`], 0 elsewhere.
pub fn texel_level(age: YearsBp, lat: f64, lon: f64, h_m: f64) -> u8 {
    let (low, full, high) = MANGROVE_HEIGHT_M;
    if age.0 > MANGROVE_MAX_AGE_Y
        || !(low..high).contains(&h_m)
        || lat.abs() > 40.0
        || !arrived(age, lat, lon)
    {
        return 0;
    }
    let t = ((h_m - full) / (high - full)).clamp(0.0, 1.0);
    let fade = 1.0 - t * t * (3.0 - 2.0 * t);
    (cover(lat, lon) * fade * f64::from(LEVELS)).round() as u8
}

/// How closed the forest stands (0..1) where the map's cover is `share`: none below
/// [`MANGROVE_STAND`]'s first value, closed from its second, smooth between.
pub fn stand(share: f32) -> f32 {
    let (open, closed) = MANGROVE_STAND;
    let t = ((share - open) / (closed - open)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Places the world map shows under mangroves, and coasts and inland places it does not.
    #[test]
    fn the_map_holds_the_great_mangrove_forests() {
        // Points inside each forest (a creek between two islands holds none).
        for (place, lat, lon) in [
            ("the Sundarbans near Kotka", 21.852, 89.785),
            ("the Indus delta's north-west creeks", 24.615, 67.269),
            ("the Indus delta's south-east creeks", 23.927, 67.573),
            ("Florida's Ten Thousand Islands", 25.910, -81.569),
            ("the Niger delta near Bonny", 4.473, 7.140),
            ("Ca Mau", 8.731, 104.952),
        ] {
            assert!(cover(lat, lon) > 0.9, "{place}: {}", cover(lat, lon));
        }
        for (place, lat, lon) in [
            ("Karachi's city centre", 24.86, 67.01),
            ("the Thar desert", 26.0, 70.5),
            ("the Bay of Bengal", 18.0, 89.0),
            ("the Netherlands' Wadden coast", 53.3, 5.5),
        ] {
            assert_eq!(cover(lat, lon), 0.0, "{place}");
        }
    }

    /// Partial cover stands as closed forest; a trace of it grows none.
    #[test]
    fn half_covered_ground_stands_closed() {
        assert_eq!(stand(0.0), 0.0);
        assert_eq!(stand(MANGROVE_STAND.0), 0.0);
        assert_eq!(stand(MANGROVE_STAND.1), 1.0);
        assert_eq!(stand(1.0), 1.0);
        assert!(stand(0.3) > 0.4 && stand(0.3) < 0.6, "{}", stand(0.3));
        assert!(stand(0.2) < stand(0.25));
    }

    /// Hawaiʻi had no mangroves before 1902; today they line Molokaʻi's south shore and Pearl
    /// Harbor.
    #[test]
    fn planted_mangroves_start_in_their_year() {
        // The densest cell near each: the exact shore is the map's.
        let densest = |lat: f64, lon: f64| {
            (0..40 * 40)
                .map(|k| {
                    let at = |k: i32| (f64::from(k) - 20.0) / 240.0;
                    (lat + at(k / 40), lon + at(k % 40))
                })
                .max_by(|a, b| cover(a.0, a.1).total_cmp(&cover(b.0, b.1)))
                .unwrap()
        };
        for (place, lat, lon, planted) in [
            ("Molokaʻi", 21.09, -157.1, 1902),
            ("Pearl Harbor", 21.37, -157.96, 1922),
        ] {
            let (lat, lon) = densest(lat, lon);
            let level = |year| texel_level(YearsBp::of_year(year), lat, lon, 1.0);
            assert!(level(2026) > 0, "{place}");
            assert_eq!(level(planted), level(2026), "{place}");
            assert_eq!((level(planted - 1), level(1200)), (0, 0), "{place}");
        }
    }

    #[test]
    fn texels_take_mangroves_on_holocene_tidal_ground_only() {
        let (lat, lon) = (21.852, 89.785);
        assert_eq!(texel_level(YearsBp(0.0), lat, lon, 1.0), LEVELS);
        assert_eq!(texel_level(YearsBp(424.0), lat, lon, 1.0), LEVELS);
        assert_eq!(texel_level(YearsBp(20_000.0), lat, lon, 1.0), 0);
        assert_eq!(texel_level(YearsBp(0.0), lat, lon, 40.0), 0);
        assert_eq!(texel_level(YearsBp(0.0), lat, lon, -10.0), 0);
        assert!(
            texel_level(YearsBp(0.0), lat, lon, 9.0) < texel_level(YearsBp(0.0), lat, lon, 1.0)
        );
    }

    #[test]
    fn cells_read_across_tile_edges_and_the_antimeridian() {
        let m = map();
        // Every lookup off the map is 0, and longitudes wrap.
        assert_eq!(m.byte(0, 0, -1), 0);
        assert_eq!(m.byte(0, 0, 180 * m.per_deg as i64), 0);
        let n = m.per_deg as i64;
        assert_eq!(m.byte(0, -1, 90 * n), m.byte(0, 360 * n - 1, 90 * n));
    }
}
