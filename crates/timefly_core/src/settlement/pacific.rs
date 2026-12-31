//! The Pacific islands and Aotearoa (the owner's ruling, 2026-12-16: fix every region whose
//! towns fell back to the default grid of Harappan courtyard blocks). Oceania had no style rule
//! and no culture style, so its every site, Suva's, Port Moresby's and Papeete's to the present,
//! was a grid of courtyard blocks; Honolulu, Apia, Port Vila and the atolls lay in no region at
//! all (their islands were too small for the simplified outline) and built foragers' camps.
//!
//! Now:
//!
//! - **Villages round a green** ([`Style::Ring`](super::Style::Ring), the region default): the
//!   houses set round the open ground at the village's heart, the Samoan *malae*, the Fijian
//!   *rara*, the Māori *marae* (Kirch 2000; Oliver 1997). Each is a house of a pole frame and
//!   mats under a steep thatch on the ground, one of them the chief's or meeting house of carved
//!   posts and planks; on New Guinea's and Island Melanesia's shores and swamps half stand on
//!   stilts ([`mix`]).
//! - **From 1900 the villages' own family** ([`VILLAGE_FAMILY`]): more houses each decade of
//!   sawn timber under corrugated iron, and a whitewashed church in the larger villages
//!   (Mornement & Holloway 2007).
//! - **Colonial towns** of weatherboard houses with verandas under iron
//!   ([`COLONIAL_FAMILY`], [`Style::Colonial`](super::Style::Colonial)): Honolulu from 1850,
//!   the other islands' ports from 1880 (Papeete 1842, Levuka and Suva 1882, Port Moresby 1884);
//!   modern and present-day from the dates of [`super::styles::REGION_ERA_STYLES`].
//! - **Aotearoa before the settlements** (1840): the Māori *kāinga* round their marae, in the
//!   islands' family, not the European timber family the coverage table falls back to.

use super::layout::{
    Building, FORM_HOUSE, FORM_SHELTER, Layout, MATERIAL_BAKED_BRICK, MATERIAL_MONUMENT,
    MATERIAL_MUD_BRICK, MATERIAL_REED,
};
use super::sites::seed_unit_at;
use super::{Site, SiteOrigin, Style, Tier};
use crate::deep_time::YearsBp;
use crate::geo::{GeoDir, geo_to_latlon, render_to_geo};

/// The coverage table's family for Oceania: pole-and-mat houses under thatch.
pub const ISLANDS_FAMILY: &str = "pacific-islands";
/// The family the coverage table falls back to in New Zealand from 1500.
pub const TIMBER_FAMILY: &str = "european-timber";
/// The villages' family from [`IRON_FROM`]: thatch, timber under iron, a church.
pub const VILLAGE_FAMILY: &str = "pacific-villages";
/// The colonial towns' family: weatherboard houses with verandas under iron.
pub const COLONIAL_FAMILY: &str = "pacific-colonial";

/// From 1900 (game years before present): corrugated iron on the villages' houses.
pub const IRON_FROM: YearsBp = YearsBp(126.0);
/// Before 1840 (game years before present): Aotearoa's sites are Māori kāinga.
pub const AOTEAROA_SETTLEMENTS_FROM: YearsBp = YearsBp(186.0);

/// The family of a site whose coverage row gives `row`, at `geo` and `age`, in `style`.
pub fn family_for(row: &'static str, geo: GeoDir, age: YearsBp, style: Style) -> &'static str {
    let (lat, lon) = geo_to_latlon(geo);
    let row = if row == TIMBER_FAMILY && in_aotearoa(lat, lon) && age > AOTEAROA_SETTLEMENTS_FROM {
        ISLANDS_FAMILY
    } else {
        row
    };
    if row != ISLANDS_FAMILY {
        row
    } else if style == Style::Colonial {
        COLONIAL_FAMILY
    } else if age <= IRON_FROM {
        VILLAGE_FAMILY
    } else {
        row
    }
}

/// Whether (`lat`, `lon`) in degrees lies in New Zealand.
fn in_aotearoa(lat: f64, lon: f64) -> bool {
    (-48.0..=-34.0).contains(&lat) && (165.0..=179.5).contains(&lon)
}

/// Whether (`lat`, `lon`) in degrees lies where houses stood on stilts over the shore and the
/// swamp: New Guinea and Island Melanesia (the Papuan Gulf, the Sepik, Manus, the Solomons).
pub fn on_stilts(lat: f64, lon: f64) -> bool {
    (-12.0..=0.0).contains(&lat) && (140.0..=163.0).contains(&lon)
}

/// The share of a village's houses under corrugated iron at `age`: none before 1900, then
/// rising to 70% by 2026.
pub fn iron_share(age: YearsBp) -> f64 {
    if age > IRON_FROM {
        return 0.0;
    }
    (0.1 + 0.6 * (IRON_FROM.0 - age.0) / IRON_FROM.0).clamp(0.0, 0.7)
}

/// The smallest village with a church ([`VILLAGE_FAMILY`]) or a meeting house (before).
const HALL_MIN_BUILDINGS: u32 = 12;
/// The share of houses on stilts where they stood so.
const STILT_SHARE: f64 = 0.5;

const STREAM_HOUSE: u32 = 83;
/// The golden ratio's fractional part.
const GOLDEN: f64 = 0.618_033_988_749_894_9;

/// Builds the houses of a site in the islands' families: each ring house
/// ([`FORM_SHELTER`] of [`MATERIAL_REED`]) on the ground under thatch ([`FORM_HOUSE`] of
/// [`MATERIAL_MUD_BRICK`]) or, in [`on_stilts`] country, half on stilts; from 1900 some under
/// iron ([`MATERIAL_BAKED_BRICK`] in [`VILLAGE_FAMILY`]). The first house of a large village
/// is its meeting house of carved timber ([`MATERIAL_BAKED_BRICK`] in [`ISLANDS_FAMILY`]) or,
/// from 1900, its church ([`MATERIAL_MONUMENT`]).
pub fn mix(site: &Site, age: YearsBp, out: &mut Layout) {
    if matches!(site.origin, SiteOrigin::Skyline(_)) || site.tier == Tier::Camp {
        return;
    }
    let geo = render_to_geo(site.centre);
    let family = super::coverage::family_at(geo, age, site.tier, site.style);
    if family != ISLANDS_FAMILY && family != VILLAGE_FAMILY {
        return;
    }
    let (lat, lon) = geo_to_latlon(geo);
    let stilts = if on_stilts(lat, lon) {
        STILT_SHARE
    } else {
        0.0
    };
    let iron = if family == VILLAGE_FAMILY {
        iron_share(age)
    } else {
        0.0
    };
    let hall = site.buildings >= HALL_MIN_BUILDINGS;
    let start = seed_unit_at(site.seed, STREAM_HOUSE, 0);
    let mut first = true;
    for (k, b) in out.buildings.iter_mut().enumerate() {
        if b.form != FORM_SHELTER || b.material != MATERIAL_REED {
            continue;
        }
        if std::mem::take(&mut first) && hall {
            b.form = FORM_HOUSE;
            b.material = if family == VILLAGE_FAMILY {
                MATERIAL_MONUMENT
            } else {
                MATERIAL_BAKED_BRICK
            };
            continue;
        }
        let roll = (start + k as f64 * GOLDEN).fract();
        house(b, roll, stilts, iron);
    }
}

/// Builds the ring house `b` the way `roll` (in 0..1) falls: on stilts below `stilts`, under
/// iron below `stilts + iron`, else under thatch on the ground.
fn house(b: &mut Building, roll: f64, stilts: f64, iron: f64) {
    if roll < stilts {
        return;
    }
    b.form = FORM_HOUSE;
    b.material = if roll < stilts + iron {
        MATERIAL_BAKED_BRICK
    } else {
        MATERIAL_MUD_BRICK
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::latlon_to_geo;

    fn age(year: i32) -> YearsBp {
        YearsBp::of_year(year)
    }

    #[test]
    fn families_follow_the_islands_dates_and_towns() {
        let suva = latlon_to_geo(-18.14, 178.44);
        let f = |row, year, style| family_for(row, suva, age(year), style);
        assert_eq!(f(ISLANDS_FAMILY, 1776, Style::Ring), ISLANDS_FAMILY);
        assert_eq!(f(ISLANDS_FAMILY, 1929, Style::Ring), VILLAGE_FAMILY);
        assert_eq!(f(ISLANDS_FAMILY, 1929, Style::Colonial), COLONIAL_FAMILY);
        assert_eq!(f("metro", 2026, Style::Metro), "metro");
        let rotorua = latlon_to_geo(-38.14, 176.25);
        assert_eq!(
            family_for(TIMBER_FAMILY, rotorua, age(1776), Style::Ring),
            ISLANDS_FAMILY
        );
        assert_eq!(
            family_for(TIMBER_FAMILY, rotorua, age(1857), Style::Colonial),
            TIMBER_FAMILY
        );
        // Europe's timber family elsewhere is left alone.
        let york = latlon_to_geo(53.96, -1.08);
        assert_eq!(
            family_for(TIMBER_FAMILY, york, age(1776), Style::Medieval),
            TIMBER_FAMILY
        );
    }

    #[test]
    fn iron_spreads_from_1900() {
        assert_eq!(iron_share(age(1857)), 0.0);
        assert!((iron_share(age(1900)) - 0.1).abs() < 1e-9);
        assert!(iron_share(age(1991)) > 0.4);
        assert!(iron_share(age(2026)) <= 0.7);
    }

    #[test]
    fn ring_houses_go_on_the_ground_on_stilts_or_under_iron() {
        let ring = || Building {
            footprint: super::super::layout::OrientedRect {
                centre: [0.0, 0.0],
                half: [5.0, 3.0],
                yaw: 0.0,
            },
            height_m: 4.0,
            form: FORM_SHELTER,
            material: MATERIAL_REED,
        };
        let mut b = ring();
        house(&mut b, 0.2, 0.5, 0.0);
        assert_eq!((b.form, b.material), (FORM_SHELTER, MATERIAL_REED));
        house(&mut b, 0.7, 0.0, 0.5);
        assert_eq!((b.form, b.material), (FORM_HOUSE, MATERIAL_MUD_BRICK));
        let mut b = ring();
        house(&mut b, 0.3, 0.0, 0.5);
        assert_eq!((b.form, b.material), (FORM_HOUSE, MATERIAL_BAKED_BRICK));
    }
}
