//! Japan's villages and towns from 1500 (the owner's ruling, 2026-12-16: fix every region whose
//! towns fell back to the default grid of Harappan courtyard blocks; Japan's did from the
//! Muromachi to the Empire, Edo, Kyoto and Osaka included, in the Chinese family's timber).
//!
//! Japan's towns were *machi*: rows of *machiya*, the merchant's and craftsman's timber town
//! house, two storeys under grey tile, wall to wall along the street on lots deep and narrow
//! (the "eel's bed"), round the daimyo's castle in the castle towns (Nishiyama 1997; Coaldrake
//! 1996). Its villages were farmhouses, *minka*, each on its own plot among the rice fields,
//! under a steep hipped roof of thick thatch, the better ones under tile (Itoh 1980). Both lay
//! out in [`Style::Machi`](super::Style::Machi) and build with [`FAMILY`]; [`mix`] dates their
//! roofs:
//!
//! - town houses under boards and shingles until the shogunate pressed tile on the towns after
//!   the fires of the 1720s ([`TOWN_TILE_FROM`]), then nearly all under tile;
//! - farmhouses under thatch, more under tile each century, most by 1970.
//!
//! Towns are modern from 1950 and present-day from 1970 ([`super::styles::REGION_ERA_STYLES`]).

use super::layout::{
    Building, FORM_HOUSE, FORM_SHELTER, Layout, MATERIAL_BAKED_BRICK, MATERIAL_MUD_BRICK,
    MATERIAL_REED,
};
use super::sites::seed_unit_at;
use super::{Site, SiteOrigin, Tier};
use crate::deep_time::YearsBp;
use crate::geo::render_to_geo;

/// The coverage table's family for Japan from 1500.
pub const FAMILY: &str = "japanese-timber";
/// From 1720 (game years before present): tile on nearly every town house.
pub const TOWN_TILE_FROM: YearsBp = YearsBp(306.0);

/// The share of a site's houses under tile ([`MATERIAL_BAKED_BRICK`]): a town's at `age`,
/// else a village's.
pub fn tile_share(town: bool, age: YearsBp) -> f64 {
    let year = age.date();
    if town {
        if age <= TOWN_TILE_FROM { 0.92 } else { 0.4 }
    } else {
        // 10% in 1500, rising to 85% by 1970, and no further.
        (0.1 + 0.75 * ((year.0 - 1500.0) / 470.0)).clamp(0.1, 0.85)
    }
}

const STREAM_HOUSE: u32 = 81;
/// The golden ratio's fractional part.
const GOLDEN: f64 = 0.618_033_988_749_894_9;

/// Gives each house of a site that builds with [`FAMILY`] its roof: a town house
/// ([`FORM_SHELTER`]) under tile or under boards ([`MATERIAL_REED`]), a farmhouse
/// ([`FORM_HOUSE`]) under thatch or under tile, by [`tile_share`]. Landmarks are left alone.
pub fn mix(site: &Site, age: YearsBp, out: &mut Layout) {
    if matches!(site.origin, SiteOrigin::Skyline(_)) || site.tier == Tier::Camp {
        return;
    }
    if !builds_houses(site, age) {
        return;
    }
    let tile = tile_share(site.tier >= Tier::MarketTown, age);
    let start = seed_unit_at(site.seed, STREAM_HOUSE, 0);
    for (k, b) in out.buildings.iter_mut().enumerate() {
        let roll = (start + k as f64 * GOLDEN).fract();
        roof(b, roll < tile);
    }
}

/// Whether the site's houses at `age` are [`FAMILY`]'s (from 1500), roofed by [`mix`]: then
/// they are not all drawn as the one [`Minka`](super::architecture::Design::Minka) design, as
/// they still are before (`architecture::japan`).
pub fn builds_houses(site: &Site, age: YearsBp) -> bool {
    let geo = render_to_geo(site.centre);
    super::coverage::family_at(geo, age, site.tier, site.style) == FAMILY
}

/// Roofs the house `b` in tile, or else in its plainer way: boards on a town house, thatch on
/// a farmhouse.
fn roof(b: &mut Building, tile: bool) {
    let plain = if b.form == FORM_SHELTER && b.material == MATERIAL_BAKED_BRICK {
        MATERIAL_REED
    } else if b.form == FORM_HOUSE && b.material == MATERIAL_MUD_BRICK {
        MATERIAL_MUD_BRICK
    } else {
        return;
    };
    b.material = if tile { MATERIAL_BAKED_BRICK } else { plain };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_spreads_over_towns_then_villages() {
        let town = |y| tile_share(true, YearsBp::of_year(y));
        let village = |y| tile_share(false, YearsBp::of_year(y));
        assert!(town(1526) < 0.5 && town(1776) > 0.9);
        assert!(village(1526) < 0.15);
        assert!(village(1526) < village(1776) && village(1776) < village(1929));
        assert!(village(1991) > 0.8 && village(2026) <= 0.85);
    }

    #[test]
    fn roofs_change_only_houses() {
        let b = |form, material| Building {
            footprint: super::super::layout::OrientedRect {
                centre: [0.0, 0.0],
                half: [3.0, 3.0],
                yaw: 0.0,
            },
            height_m: 5.0,
            form,
            material,
        };
        let mut machiya = b(FORM_SHELTER, MATERIAL_BAKED_BRICK);
        roof(&mut machiya, false);
        assert_eq!(machiya.material, MATERIAL_REED);
        let mut minka = b(FORM_HOUSE, MATERIAL_MUD_BRICK);
        roof(&mut minka, true);
        assert_eq!(minka.material, MATERIAL_BAKED_BRICK);
        let mut temple = b(super::super::layout::FORM_STEPPED, MATERIAL_BAKED_BRICK);
        roof(&mut temple, false);
        assert_eq!(temple.material, MATERIAL_BAKED_BRICK);
    }
}
