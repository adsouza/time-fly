//! The steppe, Russia and Siberia (the owner's ruling, 2026-12-16: fix every region whose towns
//! fell back to the default grid of Harappan courtyard blocks). The steppe region runs from the
//! Don to Manchuria and north over the Volga, the Urals and southern Siberia; with no style rule
//! and no culture style its every site, Kazan's and Novosibirsk's to the present, was a grid of
//! courtyard blocks in the yurt family, and the taiga's Russian towns one in the timber family.
//!
//! Now the herders' sites are camps of yurts in a ring ([`Style::Ring`](super::Style::Ring)),
//! and where and from when Russians, Ukrainians and the peoples of the Volga built villages of
//! houses ([`settled_from`]) the sites are street villages and wooden towns
//! ([`Style::Medieval`](super::Style::Medieval)) of one of two families:
//!
//! - **The log house** ([`IZBA_FAMILY`]): the *izba* of round logs under a gable of thatch or
//!   planks, gable end to the street; from 1900 more under iron (Opolovnikov 1989; Blumenfeld
//!   & Lyall in Oliver 1997). The forest zone from the Baltic to the Pacific.
//! - **The whitewashed house** ([`KHATA_FAMILY`]): the *khata* of wattle and daub or adobe,
//!   whitewashed, under thatch; from 1900 more under iron. Ukraine, the Don, the lower Volga
//!   and, from 1900, the settled villages of the Kazakh steppe.
//!
//! Towns of the steppe turn modern and then present-day at the dates of
//! [`super::styles::REGION_ERA_STYLES`]. Mongolia's herders keep their yurts.

use super::model::seed_unit_at;
use super::model::{
    Building, FORM_COURTYARD_HOUSE, FORM_SHELTER, Layout, MATERIAL_BAKED_BRICK, MATERIAL_MONUMENT,
    MATERIAL_MUD_BRICK, MATERIAL_REED,
};
use super::{Site, SiteOrigin, Tier};
use crate::deep_time::YearsBp;
use crate::geo::render_to_geo;

pub use super::families::steppe::{
    CONCRETE_FROM, IRON_FROM, IZBA_FAMILY, KHATA_FAMILY, TIMBER_FAMILY, YURT_FAMILY, Zone,
    family_for, settled_from, style_for,
};

/// The share of a site's plain houses built each way.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Shares {
    /// Under planks or shingles rather than thatch ([`MATERIAL_MUD_BRICK`]).
    pub planks: f64,
    /// Under iron ([`MATERIAL_BAKED_BRICK`]).
    pub iron: f64,
    /// Concrete or brick under a flat roof.
    pub concrete: f64,
}

impl Shares {
    /// The shares for a site of `tier` in `zone` at `age`.
    pub fn at(zone: Zone, tier: Tier, age: YearsBp) -> Shares {
        let town = tier >= Tier::MarketTown;
        let t = ((IRON_FROM.0 - age.0) / IRON_FROM.0).clamp(0.0, 1.0);
        let iron = match (age <= IRON_FROM, town) {
            (false, _) => 0.0,
            (true, false) => 0.15 + 0.55 * t,
            (true, true) => 0.4 + 0.45 * t,
        };
        let planks = match (zone, town) {
            (Zone::Izba, false) => 0.25,
            _ => 0.0,
        } * (1.0 - t);
        let concrete = match (age <= CONCRETE_FROM, town) {
            (false, _) => 0.0,
            (true, false) => 0.03,
            (true, true) => 0.08,
        };
        Shares {
            planks,
            iron,
            concrete,
        }
    }
}

const STREAM_HOUSE: u32 = 79;
/// The golden ratio's fractional part.
const GOLDEN: f64 = 0.618_033_988_749_894_9;

/// Gives each plain house of a site that builds with the log or the whitewashed family its
/// way of building by [`Shares::at`]: the street village's and the wooden town's houses
/// ([`FORM_SHELTER`]) under thatch, planks or iron, or concrete. Landmarks are left alone.
pub fn mix(site: &Site, age: YearsBp, out: &mut Layout) {
    if matches!(site.origin, SiteOrigin::Skyline(_)) || site.tier == Tier::Camp {
        return;
    }
    let geo = render_to_geo(site.centre);
    let family = super::coverage::family_at(geo, age, site.tier, site.style);
    let zone = match family {
        IZBA_FAMILY => Zone::Izba,
        KHATA_FAMILY => Zone::Khata,
        _ => return,
    };
    let shares = Shares::at(zone, site.tier, age);
    let start = seed_unit_at(site.seed, STREAM_HOUSE, 0);
    for (k, b) in out.buildings.iter_mut().enumerate() {
        let roll = (start + k as f64 * GOLDEN).fract();
        house(b, roll, shares);
    }
}

/// Builds the plain house `b` the way `roll` (in 0..1) falls among `s`.
fn house(b: &mut Building, roll: f64, s: Shares) {
    if b.form != FORM_SHELTER || ![MATERIAL_REED, MATERIAL_MUD_BRICK].contains(&b.material) {
        return;
    }
    if roll < s.iron {
        b.material = MATERIAL_BAKED_BRICK;
    } else if roll < s.iron + s.concrete {
        b.form = FORM_COURTYARD_HOUSE;
        b.material = MATERIAL_MONUMENT;
    } else if roll < s.iron + s.concrete + s.planks {
        b.material = MATERIAL_MUD_BRICK;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::latlon_to_geo;
    use crate::settlement::Style;
    use crate::settlement::families::steppe::settled;

    #[test]
    fn houses_were_built_where_and_when_people_settled() {
        let at = |lat, lon, year| settled(lat, lon, YearsBp::of_year(year));
        // Moscow, Tver, Kazan, Perm: log villages from the Rus'.
        for (lat, lon) in [(55.75, 37.6), (56.86, 35.9), (55.8, 49.1), (58.0, 56.25)] {
            assert_eq!(at(lat, lon, 1026), Some(Zone::Izba), "{lat},{lon}");
            assert_eq!(at(lat, lon, 1), None, "{lat},{lon}");
        }
        // Kyiv and Poltava: whitewashed houses from the Rus'.
        assert_eq!(at(50.45, 30.5, 1026), Some(Zone::Khata));
        assert_eq!(at(49.6, 34.55, 1026), Some(Zone::Khata));
        // Volgograd: the steppe's herders until the Cossacks.
        assert_eq!(at(48.7, 44.5, 1526), None);
        assert_eq!(at(48.7, 44.5, 1776), Some(Zone::Khata));
        // Orenburg from 1750; Omsk, Novosibirsk and Irkutsk from 1650.
        assert_eq!(at(51.77, 55.1, 1526), None);
        assert_eq!(at(51.77, 55.1, 1776), Some(Zone::Khata));
        for (lat, lon) in [(54.98, 73.37), (55.0, 82.9), (52.3, 104.3), (62.0, 129.7)] {
            assert_eq!(at(lat, lon, 1526), None, "{lat},{lon}");
            assert_eq!(at(lat, lon, 1776), Some(Zone::Izba), "{lat},{lon}");
        }
        // Astana: yurts until 1900. Almaty was a Russian fort town of 1854 among them;
        // Ulaanbaatar's yurts stood always.
        assert_eq!(at(51.17, 71.4, 1857), None);
        assert_eq!(at(51.17, 71.4, 1929), Some(Zone::Khata));
        assert_eq!(at(43.25, 76.9, 1776), None);
        assert_eq!(at(43.25, 76.9, 1929), Some(Zone::Khata));
        assert_eq!(at(43.9, 77.6, 1929), None);
        assert_eq!(at(47.9, 106.9, 2026), None);
        // Not Warsaw, not the Caucasus.
        assert_eq!(at(52.23, 21.0, 2026), None);
        assert_eq!(at(43.0, 44.7, 2026), None);
    }

    #[test]
    fn the_rows_families_turn_to_the_zones() {
        let novosibirsk = latlon_to_geo(55.0, 82.9);
        let age = YearsBp::of_year;
        assert_eq!(family_for(YURT_FAMILY, novosibirsk, age(1526)), YURT_FAMILY);
        assert_eq!(family_for(YURT_FAMILY, novosibirsk, age(1929)), IZBA_FAMILY);
        let kyiv = latlon_to_geo(50.45, 30.5);
        assert_eq!(family_for(TIMBER_FAMILY, kyiv, age(1857)), KHATA_FAMILY);
        let paris = latlon_to_geo(48.85, 2.35);
        assert_eq!(family_for(TIMBER_FAMILY, paris, age(1857)), TIMBER_FAMILY);
        assert_eq!(family_for("camps", novosibirsk, age(1929)), "camps");
        assert_eq!(
            style_for(Style::Ring, 55.0, 82.9, age(1929)),
            Style::Medieval
        );
        assert_eq!(style_for(Style::Ring, 47.9, 106.9, age(1929)), Style::Ring);
        // Pre-1650 Siberia and Arctic tundra (> 64 N) stay northern-arctic instead of timber.
        for (lat, lon, year) in [
            (62.0, 74.0, 1526), // Khanty
            (59.0, 90.0, 1526), // Selkup
            (68.0, 75.0, 1776), // Nenets (Yamal)
            (72.0, 90.0, 1929), // Nganasan (Taymyr)
        ] {
            assert_eq!(
                family_for(TIMBER_FAMILY, latlon_to_geo(lat, lon), age(year)),
                "northern-arctic",
                "{lat},{lon} {year}"
            );
        }
        assert_eq!(
            family_for(TIMBER_FAMILY, latlon_to_geo(62.0, 129.7), age(1776)),
            IZBA_FAMILY
        );
        // Southern Hemisphere timber fallback (Australia, New Zealand) never becomes northern-arctic.
        assert_eq!(
            family_for(TIMBER_FAMILY, latlon_to_geo(-33.87, 151.21), age(1857)),
            TIMBER_FAMILY
        );
    }

    #[test]
    fn iron_comes_onto_the_roofs_from_1900() {
        for zone in [Zone::Izba, Zone::Khata] {
            for tier in [Tier::Hamlet, Tier::Village, Tier::Town] {
                for year in [1026, 1526, 1857, 1929, 1991, 2026] {
                    let s = Shares::at(zone, tier, YearsBp::of_year(year));
                    assert!(
                        s.planks + s.iron + s.concrete < 1.0,
                        "{zone:?} {tier:?} {year}"
                    );
                    assert_eq!(s.iron > 0.0, year >= 1900, "{zone:?} {tier:?} {year}");
                    assert_eq!(s.concrete > 0.0, year >= 1960, "{zone:?} {tier:?} {year}");
                }
            }
        }
    }
}
