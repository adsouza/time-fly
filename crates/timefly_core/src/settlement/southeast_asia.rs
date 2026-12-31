//! Southeast Asia's villages and towns (the owner's ruling, 2026-12-16: fix every region whose
//! towns fell back to the default grid of Harappan courtyard blocks; Southeast Asia's did at
//! every date to the present, in the stilt family's timber under tile).
//!
//! The region built no courtyard blocks. Its houses stood each on its own plot among gardens
//! and fruit trees, in rows along the rivers, canals and shore (Waterson 1990; Reid 1988; Oliver
//! 1997):
//!
//! - **On piles** ([`Zone::Piles`]): Burma, Siam, Laos, Cambodia, the Malay peninsula, Sumatra,
//!   Borneo, Sulawesi and the Philippines. Houses of planks or woven bamboo raised on posts
//!   under steep thatch of nipa or sago palm or grass, the better ones under tile; the towns
//!   were the same houses closer together, round the palace and the temples or mosques
//!   (Ayutthaya, Pegu, Malacca, Brunei's water village).
//! - **On the ground** ([`Zone::Ground`]) from [`GROUND_FROM`]: the Kinh of Vietnam's deltas and
//!   coast, their houses of wattle and daub or brick under thatch or tile in fenced gardens; and
//!   Java, Madura, Bali and Lombok, whose houses of timber and bamboo (the *joglo*, the
//!   *limasan*) stand on the ground under steep tile or thatch. Before then these lands built on
//!   piles too: the Dong Son drums' houses and those of Borobudur's reliefs are raised.
//!
//! From [`SHOPHOUSE_FROM`] the towns' centres filled with shophouses: two storeys of plastered
//! brick under tile, wall to wall along the street, the shop below and the family above, built
//! by the Chinese merchants of the Straits, Bangkok, Saigon, Batavia and Manila (Knapp 2010).
//! Corrugated iron came onto the houses from [`IRON_FROM`]; the towns turn modern and then
//! present-day at the dates of [`super::styles::REGION_ERA_STYLES`].
//!
//! Every site in Southeast Asia that neither a style rule nor its culture lays out otherwise
//! (the Khmer's walled wards) lays out in [`Style::Kampong`](super::Style::Kampong); [`mix`]
//! then gives each house its way of building and a town its shophouses.

use super::layout::{
    Building, FORM_HOUSE, FORM_SHELTER, Layout, MATERIAL_BAKED_BRICK, MATERIAL_MUD_BRICK,
    MATERIAL_REED,
};
use super::sites::seed_unit_at;
use super::{Site, SiteOrigin, Tier};
use crate::deep_time::YearsBp;
use crate::geo::{GeoDir, geo_to_latlon, render_to_geo};

/// The family the coverage table names for Southeast Asia: houses on piles.
pub const PILES_FAMILY: &str = "asian-stilts";
/// Vietnam's and Java's houses on the ground, before [`SHOPHOUSE_FROM`].
pub const GROUND_FAMILY: &str = "southeast-asian-ground";
/// From [`SHOPHOUSE_FROM`]: houses on piles, shophouses in the towns.
pub const TOWN_FAMILY: &str = "southeast-asian-town";
/// From [`SHOPHOUSE_FROM`]: houses on the ground, shophouses in the towns.
pub const GROUND_TOWN_FAMILY: &str = "southeast-asian-town-ground";

/// From 1300 (game years before present): Majapahit's houses on brick footings at Trowulan and
/// Dai Viet's under the Tran stand on the ground; before, the [`Zone::Ground`] lands build on
/// piles like the rest.
pub const GROUND_FROM: YearsBp = YearsBp(726.0);
/// From 1010 CE (Lý Thái Tổ founding Thăng Long): the Red River Delta builds brick-and-timber
/// houses on the ground rather than on piles.
pub const RED_RIVER_GROUND_FROM: YearsBp = YearsBp(1016.0);
/// From 1850: the shophouse towns of the Straits Settlements,
/// Bangkok after the Bowring Treaty (1855), Saigon and Batavia.
pub const SHOPHOUSE_FROM: YearsBp = YearsBp(176.0);
/// From 1900: corrugated iron on the houses.
pub const IRON_FROM: YearsBp = YearsBp(126.0);
/// The share of a town's houses, nearest its centre, that are shophouses.
pub const SHOPHOUSE_SHARE: f64 = 0.45;

/// How Southeast Asia's houses stood. Bounded art directions, not borders.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Zone {
    /// Raised on piles: the mainland but Vietnam's lowlands, and the islands but Java's.
    Piles,
    /// On the ground: the Kinh lowlands of Vietnam; Java, Madura, Bali and Lombok.
    Ground,
}

impl Zone {
    /// The zone at (`lat`, `lon`) in degrees.
    pub fn at(lat: f64, lon: f64) -> Zone {
        let patch = |south: f64, north: f64, west: f64, east: f64| {
            (south..=north).contains(&lat) && (west..=east).contains(&lon)
        };
        // The Red River delta and the north-central coast, the central coast east of the
        // Annamite crest, and the Mekong delta; Java to Lombok.
        if patch(18.0, 22.0, 105.2, 108.0)
            || patch(15.5, 18.0, 105.8, 108.8)
            || patch(11.0, 15.5, 108.2, 109.6)
            || patch(8.5, 11.0, 104.8, 107.3)
            || patch(-9.0, -5.8, 105.1, 116.8)
        {
            Zone::Ground
        } else {
            Zone::Piles
        }
    }
}

/// Whether (`lat`, `lon`) lies in Southeast Asia (not Taiwan, whose rows share the piles
/// family).
fn in_southeast_asia(lat: f64, lon: f64) -> bool {
    (-11.0..=29.0).contains(&lat) && (92.0..=141.0).contains(&lon) && !(lat > 21.8 && lon > 119.8)
}

/// The family the coverage row `row` gives a site at `geo` and `age`: for the piles family in
/// Southeast Asia the [`Zone`]'s family, the town families from [`SHOPHOUSE_FROM`]; else the
/// row's.
pub fn family_for(row: &'static str, geo: GeoDir, age: YearsBp) -> &'static str {
    if row != PILES_FAMILY {
        return row;
    }
    let (lat, lon) = geo_to_latlon(geo);
    if !in_southeast_asia(lat, lon) {
        return row;
    }
    let red_river_delta = (20.0..=22.0).contains(&lat) && (105.0..=107.0).contains(&lon);
    let zone = if age <= GROUND_FROM || (red_river_delta && age <= RED_RIVER_GROUND_FROM) {
        Zone::at(lat, lon)
    } else {
        Zone::Piles
    };
    match (zone, age <= SHOPHOUSE_FROM) {
        (Zone::Piles, false) => PILES_FAMILY,
        (Zone::Ground, false) => GROUND_FAMILY,
        (Zone::Piles, true) => TOWN_FAMILY,
        (Zone::Ground, true) => GROUND_TOWN_FAMILY,
    }
}

/// The share of a site's plain houses built each way.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Shares {
    /// Before [`SHOPHOUSE_FROM`], the better house of planks under tile.
    pub better: f64,
    /// Under corrugated iron (from [`IRON_FROM`]).
    pub iron: f64,
    /// A small hut or granary under thatch.
    pub hut: f64,
}

impl Shares {
    /// The shares for a site of `tier` at `age`.
    pub fn at(tier: Tier, age: YearsBp) -> Shares {
        let town = tier >= Tier::MarketTown;
        let shophouses = age <= SHOPHOUSE_FROM;
        let iron = match (age <= IRON_FROM, town) {
            (false, _) => 0.0,
            (true, false) => 0.25,
            (true, true) => 0.4,
        };
        Shares {
            better: match (shophouses, town) {
                (true, _) => 0.0,
                (false, false) => 0.1,
                (false, true) => 0.3,
            },
            iron,
            hut: if town { 0.03 } else { 0.1 },
        }
    }
}

const STREAM_HOUSE: u32 = 71;
/// The golden ratio's fractional part.
const GOLDEN: f64 = 0.618_033_988_749_894_9;
/// A hut's footprint against its plot's house, and its height (m).
const HUT_SCALE: f64 = 0.6;
const HUT_HEIGHT_M: f32 = 3.0;
/// A shophouse's frontage fills its plot (a town plot of `kampong_grid` is 12 m along the
/// street), its depth and its height (m).
const SHOPHOUSE_HALF_FRONT_M: f64 = 6.0;
const SHOPHOUSE_HALF_DEPTH_M: f64 = 6.5;
const SHOPHOUSE_HEIGHT_M: [f32; 2] = [7.0, 9.5];

/// Gives each plain house of a lattice or documented site, or a recorded city's district, that
/// builds with one of Southeast Asia's families its way of building by [`Shares::at`], and from
/// [`SHOPHOUSE_FROM`] turns the [`SHOPHOUSE_SHARE`] of a town's houses nearest its centre into
/// shophouses wall to wall along the street. Landmarks are left alone.
pub fn mix(site: &Site, age: YearsBp, out: &mut Layout) {
    if matches!(site.origin, SiteOrigin::Skyline(_)) || site.tier == Tier::Camp {
        return;
    }
    let geo = render_to_geo(site.centre);
    let family = super::coverage::family_at(geo, age, site.tier, site.style);
    let (lat, lon) = geo_to_latlon(geo);
    let ours = [GROUND_FAMILY, TOWN_FAMILY, GROUND_TOWN_FAMILY].contains(&family)
        || (family == PILES_FAMILY && in_southeast_asia(lat, lon));
    if !ours {
        return;
    }
    if site.tier >= Tier::MarketTown && age <= SHOPHOUSE_FROM {
        shophouses(out, site.seed);
    }
    let shares = Shares::at(site.tier, age);
    let start = seed_unit_at(site.seed, STREAM_HOUSE, 0);
    for (k, b) in out.buildings.iter_mut().enumerate() {
        let roll = (start + k as f64 * GOLDEN).fract();
        house(b, roll, shares);
    }
}

/// Turns the [`SHOPHOUSE_SHARE`] of `out`'s plain houses nearest the centre into shophouses:
/// [`MATERIAL_BAKED_BRICK`] on [`FORM_SHELTER`], which the town families draw as a gabled house
/// of plastered brick under tile, its frontage the plot's.
fn shophouses(out: &mut Layout, seed: u32) {
    let mut plain: Vec<(f64, usize)> = out
        .buildings
        .iter()
        .enumerate()
        .filter(|(_, b)| b.form == FORM_HOUSE && b.material == MATERIAL_MUD_BRICK)
        .map(|(k, b)| (b.footprint.centre[0].hypot(b.footprint.centre[1]), k))
        .collect();
    plain.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let n = (plain.len() as f64 * SHOPHOUSE_SHARE).round() as usize;
    for &(_, k) in &plain[..n] {
        let b = &mut out.buildings[k];
        b.form = FORM_SHELTER;
        b.material = MATERIAL_BAKED_BRICK;
        b.footprint.half = [
            SHOPHOUSE_HALF_FRONT_M,
            b.footprint.half[1].max(SHOPHOUSE_HALF_DEPTH_M),
        ];
        let [lo, hi] = SHOPHOUSE_HEIGHT_M;
        b.height_m = lo + (hi - lo) * seed_unit_at(seed, STREAM_HOUSE, 1 + k as u64) as f32;
    }
}

/// Builds the plain house `b` the way `roll` falls among `s`: the better house
/// ([`MATERIAL_BAKED_BRICK`]), under iron ([`MATERIAL_REED`]), or a smaller hut on
/// [`FORM_SHELTER`] (the piles families draw it on piles too).
fn house(b: &mut Building, roll: f64, s: Shares) {
    if b.form != FORM_HOUSE || b.material != MATERIAL_MUD_BRICK {
        return;
    }
    if roll < s.better {
        b.material = MATERIAL_BAKED_BRICK;
    } else if roll < s.better + s.iron {
        b.material = MATERIAL_REED;
    } else if roll < s.better + s.iron + s.hut {
        b.form = FORM_SHELTER;
        b.footprint.half = b.footprint.half.map(|h| h * HUT_SCALE);
        b.height_m = b.height_m.min(HUT_HEIGHT_M);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::latlon_to_geo;

    #[test]
    fn the_zones_set_houses_on_piles_or_the_ground() {
        for (lat, lon, zone) in [
            (21.03, 105.85, Zone::Ground), // Hanoi
            (16.46, 107.59, Zone::Ground), // Hue
            (15.88, 108.33, Zone::Ground), // Hoi An
            (10.78, 106.70, Zone::Ground), // Saigon
            (-6.20, 106.85, Zone::Ground), // Batavia
            (-7.80, 110.36, Zone::Ground), // Yogyakarta
            (-8.65, 115.22, Zone::Ground), // Denpasar
            (13.75, 100.50, Zone::Piles),  // Bangkok
            (14.36, 100.57, Zone::Piles),  // Ayutthaya
            (16.87, 96.20, Zone::Piles),   // Rangoon
            (11.56, 104.92, Zone::Piles),  // Phnom Penh
            (19.89, 102.13, Zone::Piles),  // Luang Prabang
            (2.19, 102.25, Zone::Piles),   // Malacca
            (14.60, 120.98, Zone::Piles),  // Manila
            (-0.95, 100.35, Zone::Piles),  // Padang
            (4.89, 114.94, Zone::Piles),   // Brunei
        ] {
            assert_eq!(Zone::at(lat, lon), zone, "{lat},{lon}");
        }
    }

    #[test]
    fn the_towns_build_shophouses_from_1850() {
        let bangkok = latlon_to_geo(13.75, 100.5);
        let hanoi = latlon_to_geo(21.03, 105.85);
        let age = YearsBp::of_year;
        assert_eq!(family_for(PILES_FAMILY, bangkok, age(1776)), PILES_FAMILY);
        assert_eq!(family_for(PILES_FAMILY, bangkok, age(1857)), TOWN_FAMILY);
        assert_eq!(family_for(PILES_FAMILY, hanoi, age(1526)), GROUND_FAMILY);
        // Lý-era Thăng Long (from 1010 CE) builds on the ground; Dong Son stays on piles.
        assert_eq!(family_for(PILES_FAMILY, hanoi, age(1026)), GROUND_FAMILY);
        // The Dong Son's houses stood on piles.
        assert_eq!(family_for(PILES_FAMILY, hanoi, age(-500)), PILES_FAMILY);
        assert_eq!(
            family_for(PILES_FAMILY, hanoi, age(1929)),
            GROUND_TOWN_FAMILY
        );
        // Taiwan keeps the row's family.
        let taipei = latlon_to_geo(25.03, 121.56);
        assert_eq!(family_for(PILES_FAMILY, taipei, age(1929)), PILES_FAMILY);
        assert_eq!(family_for("camps", bangkok, age(1929)), "camps");
    }

    #[test]
    fn iron_comes_in_1900_and_the_better_houses_turn_to_shophouses() {
        for tier in [Tier::Hamlet, Tier::Village, Tier::MarketTown, Tier::Town] {
            for year in [500, 1526, 1776, 1857, 1929, 2026] {
                let s = Shares::at(tier, YearsBp::of_year(year));
                assert!(s.better + s.iron + s.hut < 1.0, "{tier:?} {year}");
                assert_eq!(s.iron > 0.0, year >= 1900, "{tier:?} {year}");
                assert_eq!(s.better > 0.0, year < 1850, "{tier:?} {year}");
            }
        }
    }

    #[test]
    fn a_town_centre_is_shophouses() {
        let plain = |x: f64| Building {
            footprint: super::super::layout::OrientedRect {
                centre: [x, 0.0],
                half: [3.0, 3.0],
                yaw: 0.0,
            },
            height_m: 5.0,
            form: FORM_HOUSE,
            material: MATERIAL_MUD_BRICK,
        };
        let mut out = Layout {
            buildings: (0..20).map(|k| plain(f64::from(k) * 12.0)).collect(),
            ..Layout::default()
        };
        shophouses(&mut out, 3);
        let shop = |b: &Building| b.form == FORM_SHELTER && b.material == MATERIAL_BAKED_BRICK;
        assert!(out.buildings[..9].iter().all(shop));
        assert!(!out.buildings[9..].iter().any(shop));
        for b in &out.buildings[..9] {
            assert_eq!(b.footprint.half[0], SHOPHOUSE_HALF_FRONT_M);
            assert!((7.0..=9.5).contains(&b.height_m));
        }
    }
}
