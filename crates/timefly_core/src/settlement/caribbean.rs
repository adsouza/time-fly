//! The Caribbean and Brazil (the owner's ruling, 2026-12-16: fix every region whose towns fell
//! back to the default grid of Harappan courtyard blocks). The Antilles, Brazil's coast and
//! Amazonia had no style rule, so from 1500 their every site, Havana's, Kingston's, Salvador's
//! and Rio's to the present, was a grid of courtyard blocks in the Mediterranean stone family;
//! the Taíno's and the Tupi's villages before were grids too, and Nassau lay in no region.
//!
//! Now:
//!
//! - **Villages round a plaza** ([`Style::Ring`](super::Style::Ring), the regions' default)
//!   before the colonies: the Taíno *yucayeque* round its *batey*, the Tupi and the Amazon's
//!   peoples' villages of great houses round their plaza (Rouse 1992; Heckenberger 2005). The
//!   Amazon's villages keep them where no colony reached ([`settled_from`]).
//! - **Colonial towns and villages** ([`Style::Colonial`](super::Style::Colonial)): lots round
//!   the plaza or praça and its church, the Antilles from 1510, the Lesser Antilles from 1630,
//!   Brazil's coast from 1540, and the mainland where and when colonists settled. Spanish and
//!   Portuguese towns build in whitewashed stone and brick under tile ([`STONE_FAMILY`]);
//!   the British, French and Dutch islands' and the Guianas' towns, Haiti's, and every
//!   island's villages build in [`TIMBER_FAMILY`]: the timber house under shingles, the
//!   thatched *bohío* and *kay*, more under corrugated iron each decade from 1880 and in
//!   concrete block from 1960 ([`mix`]; Berthelot & Gaumé 1982; Edwards 1980).
//! - [`super::styles::REGION_ERA_STYLES`] dates the modern and present-day towns, the Greater
//!   Antilles' and Brazil's coast's first.

use super::layout::{
    Building, FORM_COURTYARD_HOUSE, FORM_SHELTER, Layout, MATERIAL_BAKED_BRICK, MATERIAL_MONUMENT,
    MATERIAL_MUD_BRICK, MATERIAL_REED,
};
use super::sites::seed_unit_at;
use super::{Site, SiteOrigin, Style, Tier};
use crate::deep_time::YearsBp;
use crate::geo::{GeoDir, geo_to_latlon, render_to_geo};

/// The coverage table's family for the Antilles, Brazil and Amazonia from 1500.
pub const STONE_FAMILY: &str = "mediterranean-stone";
/// The islands' timber houses, thatched cottages, iron roofs and concrete block.
pub const TIMBER_FAMILY: &str = "caribbean-timber";
/// The forest peoples' great houses of poles and palm thatch.
pub const FOREST_FAMILY: &str = "lowland-longhouse";
/// The islands' peoples' round houses of poles and thatch.
pub const ISLAND_FAMILY: &str = "tropical-lowlands";

/// From 1880 (game years before present): corrugated iron on the islands' roofs.
pub const IRON_FROM: YearsBp = YearsBp(146.0);
/// From 1960: houses of concrete block under flat roofs.
pub const CONCRETE_FROM: YearsBp = YearsBp(66.0);

/// Whether (`lat`, `lon`) in degrees lies in the Caribbean and Brazil this module covers.
fn in_area(lat: f64, lon: f64) -> bool {
    (-26.0..=27.5).contains(&lat) && (-85.5..=-34.0).contains(&lon) && !(lat < 16.0 && lon < -81.0)
}

/// Whether (`lat`, `lon`) in degrees lies on the Caribbean's islands, not the mainland.
pub fn on_islands(lat: f64, lon: f64) -> bool {
    (10.0..=27.5).contains(&lat)
        && (-85.5..=-59.4).contains(&lon)
        && !(lat < 11.5 && lon < -62.0)
        && !(lat < 16.0 && lon < -81.0)
}

/// Whether (`lat`, `lon`) in degrees lies where towns were built of timber: Jamaica, Haiti,
/// the Bahamas and the Turks and Caicos, the Lesser Antilles, Trinidad and Tobago, and the
/// Guianas.
pub fn timber_towns(lat: f64, lon: f64) -> bool {
    let within = |la: (f64, f64), lo: (f64, f64)| {
        (la.0..=la.1).contains(&lat) && (lo.0..=lo.1).contains(&lon)
    };
    within((17.6, 18.6), (-78.5, -76.1))
        || within((17.9, 20.2), (-74.6, -71.7))
        || within((23.5, 27.3), (-80.0, -74.0))
        || within((20.9, 23.5), (-74.0, -71.0))
        || within((11.9, 18.7), (-65.2, -59.4))
        || within((10.0, 11.4), (-61.95, -60.5))
        || within((1.5, 8.6), (-61.5, -51.5))
}

/// The game age from which colonists' villages stood on the mainland at (`lat`, `lon`) in
/// degrees, the region's [`Style::Ring`] villages becoming [`Style::Colonial`] ones; `None`
/// for the Amazon's forest, whose peoples keep their villages:
///
/// - the Caribbean coast and the llanos of Venezuela and Colombia, and Trinidad: from 1600;
/// - the Guianas' coast: from 1700;
/// - Brazil's settled south and centre (Minas Gerais, Goiás, São Paulo's interior, south of
///   14° S, or of 10° S east of 48° W, so not the upper Xingu): from 1750.
pub fn settled_from(lat: f64, lon: f64) -> Option<f64> {
    let year = |y: i32| YearsBp::of_year(y).0;
    if lat >= 7.0 && lon <= -60.0 {
        Some(year(1600))
    } else if lat >= 5.0 && (-60.0..=-51.5).contains(&lon) {
        Some(year(1700))
    } else if (lat <= -14.0 && lon >= -56.0) || (lat <= -10.0 && lon >= -48.0) {
        Some(year(1750))
    } else {
        None
    }
}

/// The style of a site whose region's default is `style`, at (`lat`, `lon`) and `age`: a
/// colonial village where colonists had settled the mainland ([`settled_from`]).
pub fn style_for(style: Style, lat: f64, lon: f64, age: YearsBp) -> Style {
    match settled_from(lat, lon) {
        Some(from) if style == Style::Ring && age.0 <= from => Style::Colonial,
        _ => style,
    }
}

/// The family of a site whose coverage row gives `row`, at `geo`, in `style`, a town if
/// `town`: the peoples' own houses round their plaza, the islands' timber, or the colonial
/// stone.
pub fn family_for(row: &'static str, geo: GeoDir, style: Style, town: bool) -> &'static str {
    let (lat, lon) = geo_to_latlon(geo);
    if row != STONE_FAMILY || !in_area(lat, lon) {
        return row;
    }
    let islands = on_islands(lat, lon);
    if style == Style::Ring {
        if islands {
            ISLAND_FAMILY
        } else {
            FOREST_FAMILY
        }
    } else if (islands && !town) || timber_towns(lat, lon) {
        TIMBER_FAMILY
    } else {
        STONE_FAMILY
    }
}

/// The shares of a [`TIMBER_FAMILY`] site's houses under thatch, under iron and of concrete.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Shares {
    pub thatch: f64,
    pub iron: f64,
    pub concrete: f64,
}

impl Shares {
    /// The shares at `age` for a town if `town`, else a village.
    pub fn at(town: bool, age: YearsBp) -> Self {
        let t = ((IRON_FROM.0 - age.0) / IRON_FROM.0).clamp(0.0, 1.0);
        let c = ((CONCRETE_FROM.0 - age.0) / CONCRETE_FROM.0).clamp(0.0, 1.0);
        if town {
            Self {
                thatch: 0.0,
                iron: 0.6 * t,
                concrete: 0.25 * c,
            }
        } else {
            Self {
                thatch: 0.6 - 0.5 * t,
                iron: 0.5 * t,
                concrete: 0.3 * c,
            }
        }
    }
}

const STREAM_HOUSE: u32 = 85;
/// The golden ratio's fractional part.
const GOLDEN: f64 = 0.618_033_988_749_894_9;

/// Builds the houses ([`FORM_SHELTER`] of [`MATERIAL_MUD_BRICK`], the timber house under
/// shingles) of a site that builds with [`TIMBER_FAMILY`] by [`Shares`]: some under iron
/// ([`MATERIAL_BAKED_BRICK`]), some of concrete block ([`FORM_COURTYARD_HOUSE`] of
/// [`MATERIAL_MONUMENT`]), some under thatch ([`MATERIAL_REED`]).
pub fn mix(site: &Site, age: YearsBp, out: &mut Layout) {
    if matches!(site.origin, SiteOrigin::Skyline(_)) || site.tier == Tier::Camp {
        return;
    }
    let geo = render_to_geo(site.centre);
    if super::coverage::family_at(geo, age, site.tier, site.style) != TIMBER_FAMILY {
        return;
    }
    let shares = Shares::at(site.tier >= Tier::MarketTown, age);
    let start = seed_unit_at(site.seed, STREAM_HOUSE, 0);
    for (k, b) in out.buildings.iter_mut().enumerate() {
        let roll = (start + k as f64 * GOLDEN).fract();
        house(b, roll, shares);
    }
}

/// Builds the plain house `b` the way `roll` (in 0..1) falls among `s`.
fn house(b: &mut Building, roll: f64, s: Shares) {
    if b.form != FORM_SHELTER || b.material != MATERIAL_MUD_BRICK {
        return;
    }
    if roll < s.iron {
        b.material = MATERIAL_BAKED_BRICK;
    } else if roll < s.iron + s.concrete {
        b.form = FORM_COURTYARD_HOUSE;
        b.material = MATERIAL_MONUMENT;
    } else if roll < s.iron + s.concrete + s.thatch {
        b.material = MATERIAL_REED;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::latlon_to_geo;

    fn age(year: i32) -> YearsBp {
        YearsBp::of_year(year)
    }

    #[test]
    fn families_follow_the_islands_and_the_colonies() {
        let f =
            |lat, lon, style, town| family_for(STONE_FAMILY, latlon_to_geo(lat, lon), style, town);
        // Havana's town in stone, Cuba's villages in timber and thatch.
        assert_eq!(f(23.13, -82.38, Style::Colonial, true), STONE_FAMILY);
        assert_eq!(f(22.4, -80.0, Style::Colonial, false), TIMBER_FAMILY);
        // Kingston, Bridgetown and Georgetown build in timber; Salvador in stone.
        assert_eq!(f(17.97, -76.79, Style::Colonial, true), TIMBER_FAMILY);
        assert_eq!(f(13.1, -59.62, Style::Colonial, true), TIMBER_FAMILY);
        assert_eq!(f(6.8, -58.16, Style::Colonial, true), TIMBER_FAMILY);
        assert_eq!(f(-12.97, -38.5, Style::Colonial, false), STONE_FAMILY);
        // Villages round a plaza: the Taíno's and the Amazon's.
        assert_eq!(f(18.5, -69.9, Style::Ring, false), ISLAND_FAMILY);
        assert_eq!(f(-11.0, -53.0, Style::Ring, false), FOREST_FAMILY);
        // Iberia's stone is left alone.
        assert_eq!(
            family_for(
                STONE_FAMILY,
                latlon_to_geo(37.4, -6.0),
                Style::Medieval,
                true
            ),
            STONE_FAMILY
        );
    }

    #[test]
    fn colonists_settled_the_coast_and_the_south_not_the_forest() {
        assert_eq!(
            style_for(Style::Ring, 10.5, -66.9, age(1776)),
            Style::Colonial
        );
        assert_eq!(style_for(Style::Ring, 10.5, -66.9, age(1526)), Style::Ring);
        assert_eq!(
            style_for(Style::Ring, -16.7, -49.3, age(1857)),
            Style::Colonial
        );
        assert_eq!(style_for(Style::Ring, -11.0, -53.0, age(2026)), Style::Ring);
        assert_eq!(style_for(Style::Ring, -3.1, -60.0, age(2026)), Style::Ring);
    }

    #[test]
    fn shares_move_from_thatch_to_iron_and_concrete() {
        let v1857 = Shares::at(false, age(1857));
        assert_eq!((v1857.iron, v1857.concrete), (0.0, 0.0));
        assert!(v1857.thatch > 0.5);
        let v2026 = Shares::at(false, age(2026));
        assert!(v2026.iron > 0.45 && v2026.concrete > 0.25 && v2026.thatch < 0.15);
        assert!(v2026.iron + v2026.concrete + v2026.thatch <= 1.0);
        let t1929 = Shares::at(true, age(1929));
        assert!(t1929.iron > 0.15 && t1929.concrete == 0.0 && t1929.thatch == 0.0);
    }

    /// The area takes in the islands and Brazil and leaves out Central America, Florida's north,
    /// the southern cone, the Andes' west and the open Atlantic.
    #[test]
    fn the_area_is_the_islands_and_brazil() {
        for (place, lat, lon) in [
            ("Havana", 23.13, -82.38),
            ("Cayman", 19.3, -81.4),
            ("Kingston", 17.97, -76.79),
            ("Cartagena", 10.4, -75.5),
            ("Salvador", -12.97, -38.5),
            ("Curitiba", -25.4, -49.3),
        ] {
            assert!(in_area(lat, lon), "{place}");
        }
        for (place, lat, lon) in [
            ("Managua", 12.1, -86.2),
            ("Granada", 11.9, -85.),
            ("San José", 9.9, -84.1),
            ("Orlando", 28.5, -81.4),
            ("Montevideo", -34.9, -56.2),
            ("Lisbon", 38.7, -9.1),
            ("Dakar", 14.7, -17.4),
        ] {
            assert!(!in_area(lat, lon), "{place}");
        }
    }
}
