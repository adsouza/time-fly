//! South Asia's villages and towns from 1000 BCE (owner's bug shot, 2026-12-10: a Sindh village
//! in 1929 drawn as a Harappan one, every house a flat-roofed block of mud; and the owner's
//! question, 2026-12-10: did the Mauryas', Guptas' and Cholas' villages differ by region?).
//!
//! From [`VILLAGES_FROM`] to [`RAJ_FROM`] the coverage table's Indus rows build with the
//! [`VILLAGE_FAMILY`] family: the village stays mostly kutcha, its walls of mud, but its roof
//! follows the rains ([`Zone`]). In the arid north-west (Sindh, the Punjab, Rajasthan) a flat
//! roof of beams, reed and mud; on the Ganga plain and the peninsula mostly thatch over mud
//! walls, the better houses under hand-made country tile (khaprail); in Bengal and the east
//! thatch and bamboo; on the wet west coast steep tile or thatch. A few houses in a village, and
//! a town's better houses round the bazaar, are pucca: baked brick under lime plaster, a flat
//! roof terrace (Oliver 1997; Cooper & Dawson 1998; Asher 1992).
//!
//! Under the Crown (from 1858) the railways, canals and the Public Works Department spread the
//! clamp kiln and its burnt brick, Mangalore pattern tile (made at Mangalore from 1865) and
//! imported corrugated iron across the plains. The village stayed mostly kutcha, mud under a flat
//! roof in the north-west, but its better houses, the school, the post office and the railway
//! quarters were pucca: brick under tile, or brick under lime plaster (King 1984; Kerr 1995;
//! Oliver 1997). So from [`RAJ_FROM`] the coverage table's Indus rows build with the
//! [`FAMILY`] family ([`super::coverage::family_at`]), and [`mix`] gives each house its
//! material and form by a share that grows after independence:
//!
//! - **Kutcha:** the mud house under its flat roof ([`MATERIAL_MUD_BRICK`], the layout's own);
//!   where the rains thatch it ([`Zone::wet`]) the [`WET_FAMILY`]'s mud walls under a thatched
//!   gable ([`MATERIAL_MUD_BRICK`] on [`FORM_SHELTER`]).
//! - **Brick and tile:** a gabled house of red brick under tile ([`MATERIAL_BAKED_BRICK`] on
//!   [`FORM_SHELTER`], which the family draws as a gabled house).
//! - **Plastered:** brick under limewash, a flat roof terrace ([`MATERIAL_MONUMENT`]); a town's
//!   courtyard houses and havelis, and after independence the painted concrete houses.
//! - **Iron:** a limewashed house or shed under corrugated iron ([`MATERIAL_REED`] on
//!   [`FORM_SHELTER`]).
//!
//! Before 1858 the same four ways of building stand for the [`VILLAGE_FAMILY`]'s: kutcha mud
//! under a flat roof; mud under country tile ([`MATERIAL_BAKED_BRICK`] on [`FORM_SHELTER`],
//! which that family draws as a thatched house's steep gable); plastered brick; and mud under
//! thatch ([`MATERIAL_REED`] on [`FORM_SHELTER`]).

use super::model::seed_unit_at;
use super::model::{
    Building, FORM_COURTYARD_HOUSE, FORM_HOUSE, FORM_SHELTER, Layout, MATERIAL_BAKED_BRICK,
    MATERIAL_MONUMENT, MATERIAL_MUD_BRICK, MATERIAL_REED,
};
use super::{Site, SiteOrigin, Tier};
use crate::deep_time::YearsBp;
use crate::geo::{geo_to_latlon, render_to_geo};

pub use super::families::south_asia::{
    BEFORE, FAMILY, LATER_FROM, RAJ_FROM, Shares, VILLAGE_FAMILY, VILLAGES_FROM, WET_FAMILY, Zone,
    family_for,
};
use super::families::south_asia::{GOLDEN, SILVER, STREAM_COURT, STREAM_HOUSE};

/// Gives each house of a lattice or documented site that builds with [`FAMILY`] its material
/// and form by [`Shares::at`], or with [`VILLAGE_FAMILY`] by the [`Zone`]'s shares: a
/// [`FORM_HOUSE`] may go under tile, plastered or under the reed material (iron, or thatch
/// before the Raj); a town keeps [`Zone::courts`] of its [`FORM_COURTYARD_HOUSE`]s, plastered
/// or mud, and builds the rest as its other houses. Temples, platforms, the regional designs and
/// a city's fabric are left alone.
pub fn mix(site: &Site, age: YearsBp, out: &mut Layout) {
    if !matches!(
        site.origin,
        SiteOrigin::Lattice(_) | SiteOrigin::Documented(_)
    ) || site.tier == Tier::Camp
        || site.city
    {
        return;
    }
    let geo = render_to_geo(site.centre);
    let family = super::coverage::family_at(geo, age, site.tier, site.style);
    let (lat, lon) = geo_to_latlon(geo);
    let zone = Zone::at(lat, lon);
    let shares = match family {
        FAMILY | WET_FAMILY => Shares::at(site.tier, age),
        VILLAGE_FAMILY => {
            if site.tier >= Tier::MarketTown {
                Shares::town(zone)
            } else {
                Shares::village(zone)
            }
        }
        _ => return,
    };
    // A golden-ratio sequence from a random start: every share holds in a small village too,
    // and the ways of building never fall in a regular pattern along the lane.
    let start = seed_unit_at(site.seed, STREAM_HOUSE, 0);
    let first_court = seed_unit_at(site.seed, STREAM_COURT, 0);
    // A great mosque or a palace keeps its court.
    let landmarks = super::layout::landmarks_first(site);
    for (k, b) in out.buildings.iter_mut().enumerate() {
        let court = k < landmarks || (first_court + k as f64 * SILVER).fract() < zone.courts();
        if b.form == FORM_COURTYARD_HOUSE && b.material != MATERIAL_MONUMENT && !court {
            b.form = FORM_HOUSE;
        }
        let roll = (start + k as f64 * GOLDEN).fract();
        house(b, roll, shares, family == WET_FAMILY);
    }
}

/// Builds `b` the way `roll` (in 0..1) falls among `shares`; a kutcha house goes under a
/// gable if `thatched` (the [`WET_FAMILY`]'s mud walls under thatch).
fn house(b: &mut Building, roll: f64, s: Shares, thatched: bool) {
    if b.material == MATERIAL_MONUMENT {
        return;
    }
    if b.form == FORM_COURTYARD_HOUSE {
        if roll < s.plastered + s.tile {
            b.material = MATERIAL_MONUMENT;
        }
        return;
    }
    if b.form != FORM_HOUSE {
        return;
    }
    let (form, material) = if roll < s.tile {
        (FORM_SHELTER, MATERIAL_BAKED_BRICK)
    } else if roll < s.tile + s.plastered {
        (FORM_HOUSE, MATERIAL_MONUMENT)
    } else if roll < s.tile + s.plastered + s.reed {
        (FORM_SHELTER, MATERIAL_REED)
    } else if thatched {
        (FORM_SHELTER, MATERIAL_MUD_BRICK)
    } else {
        (FORM_HOUSE, MATERIAL_MUD_BRICK)
    };
    b.form = form;
    b.material = material;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::GeoDir;
    use crate::geo::latlon_to_geo;

    fn sindh() -> GeoDir {
        latlon_to_geo(23.94, 68.22)
    }

    #[test]
    fn the_raj_family_keeps_thatch_where_the_rains_do() {
        let raj = YearsBp::of_year(1929);
        assert_eq!(
            family_for("indus", latlon_to_geo(23.94, 68.22), raj),
            FAMILY
        );
        for (lat, lon) in [(25.6, 85.1), (23.81, 90.41), (11.25, 75.78)] {
            assert_eq!(
                family_for("indus", latlon_to_geo(lat, lon), raj),
                WET_FAMILY,
                "{lat},{lon}"
            );
        }
        let mut b = Building {
            footprint: super::super::layout::OrientedRect {
                centre: [0.0, 0.0],
                half: [3.0, 3.0],
                yaw: 0.0,
            },
            height_m: 3.0,
            form: FORM_HOUSE,
            material: MATERIAL_MUD_BRICK,
        };
        house(&mut b, 0.99, Shares::RAJ_VILLAGE, true);
        assert_eq!((b.form, b.material), (FORM_SHELTER, MATERIAL_MUD_BRICK));
        b.form = FORM_HOUSE;
        house(&mut b, 0.99, Shares::RAJ_VILLAGE, false);
        assert_eq!((b.form, b.material), (FORM_HOUSE, MATERIAL_MUD_BRICK));
    }

    #[test]
    fn the_indus_rows_turn_to_villages_after_the_harappans_and_brick_from_1858() {
        assert_eq!(
            family_for("indus", sindh(), YearsBp::of_year(-1400)),
            "indus"
        );
        for year in [-1200, -1000, -320, 320, 1000] {
            assert_eq!(
                family_for("indus", sindh(), YearsBp::of_year(year)),
                VILLAGE_FAMILY,
                "{year}"
            );
        }
        assert_eq!(
            family_for("indus", sindh(), YearsBp::of_year(1857)),
            VILLAGE_FAMILY
        );
        assert_eq!(family_for("indus", sindh(), YearsBp::of_year(1858)), FAMILY);
        assert_eq!(family_for("indus", sindh(), YearsBp(0.0)), FAMILY);
        assert_eq!(
            family_for("indus", sindh(), YearsBp::of_year(-2500)),
            "indus"
        );
        assert_eq!(
            family_for("european-timber", sindh(), YearsBp(0.0)),
            "european-timber"
        );
    }

    #[test]
    fn the_shares_leave_most_of_a_raj_village_kutcha_and_grow_after() {
        let raj = Shares::at(Tier::Village, YearsBp::of_year(1929));
        assert_eq!(raj, Shares::RAJ_VILLAGE);
        let kutcha = |s: Shares| 1.0 - s.tile - s.plastered - s.reed;
        assert!(kutcha(raj) > 0.5);
        assert_eq!(
            Shares::at(Tier::Town, YearsBp::of_year(1929)),
            Shares::RAJ_TOWN
        );
        let later = Shares::at(Tier::Hamlet, YearsBp(0.0));
        assert_eq!(later, Shares::LATER_VILLAGE);
        assert!(kutcha(later) < kutcha(raj));
        assert!(kutcha(Shares::LATER_TOWN) < kutcha(Shares::RAJ_TOWN));
    }

    #[test]
    fn the_zones_follow_the_rains() {
        for (lat, lon, zone) in [
            (23.94, 68.22, Zone::Arid),      // the owner's Sindh village
            (31.55, 74.34, Zone::Arid),      // Lahore
            (26.92, 75.79, Zone::Arid),      // Jaipur
            (23.25, 69.67, Zone::Arid),      // Bhuj, Kutch
            (28.61, 77.21, Zone::Plains),    // Delhi
            (25.6, 85.1, Zone::Plains),      // Patna
            (18.52, 73.86, Zone::Plains),    // Pune, on the plateau
            (12.97, 77.59, Zone::Plains),    // Bangalore
            (13.08, 80.27, Zone::Plains),    // Madras
            (22.57, 88.36, Zone::East),      // Calcutta
            (23.81, 90.41, Zone::East),      // Dhaka
            (26.14, 91.74, Zone::East),      // Guwahati
            (19.08, 72.88, Zone::WestCoast), // Bombay
            (15.49, 73.83, Zone::WestCoast), // Goa
            (12.87, 74.84, Zone::WestCoast), // Mangalore
            (11.25, 75.78, Zone::WestCoast), // Calicut
            (8.52, 76.94, Zone::WestCoast),  // Trivandrum
        ] {
            assert_eq!(Zone::at(lat, lon), zone, "{lat},{lon}");
        }
    }

    #[test]
    fn before_the_raj_the_roofs_follow_the_rains() {
        let flat = |s: Shares| 1.0 - s.tile - s.plastered - s.reed;
        let zones = [Zone::Arid, Zone::Plains, Zone::East, Zone::WestCoast];
        for zone in zones {
            for s in [Shares::village(zone), Shares::town(zone)] {
                assert!(flat(s) > -1e-9, "{zone:?} {s:?}");
                assert!(s.plastered > 0.0, "{zone:?}");
            }
            // A town holds more pucca houses than a village.
            assert!(Shares::town(zone).plastered > Shares::village(zone).plastered);
        }
        assert!(flat(Shares::village(Zone::Arid)) > 0.75);
        assert!(Shares::village(Zone::Plains).reed > 0.5);
        assert!(Shares::village(Zone::East).reed > 0.8);
        assert!(Shares::village(Zone::WestCoast).tile > 0.3);
        assert!(flat(Shares::village(Zone::East)) < 1e-9);
    }
}
