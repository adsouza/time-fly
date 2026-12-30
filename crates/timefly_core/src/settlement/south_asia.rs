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

use super::layout::{
    Building, FORM_COURTYARD_HOUSE, FORM_HOUSE, FORM_SHELTER, Layout, MATERIAL_BAKED_BRICK,
    MATERIAL_MONUMENT, MATERIAL_MUD_BRICK, MATERIAL_REED,
};
use super::sites::seed_unit_at;
use super::{Site, SiteOrigin, Tier};
use crate::deep_time::YearsBp;
use crate::geo::{GeoDir, geo_to_latlon, render_to_geo};

/// The kit family South Asia's villages and towns build with from [`RAJ_FROM`] in the arid
/// north-west ([`Zone::Arid`]), where the kutcha house keeps its flat mud roof.
pub const FAMILY: &str = "south-asian-brick";
/// The same from [`RAJ_FROM`] wherever the rains thatch the kutcha house ([`Zone::wet`]): its
/// mud walls go under a thatched gable, as they did before the Raj, so a Bengal or Kerala
/// village doesn't swap its thatch for flat roofs in 1858.
pub const WET_FAMILY: &str = "south-asian-brick-wet";
/// The family South Asia's villages and towns build with from [`VILLAGES_FROM`] to
/// [`RAJ_FROM`].
pub const VILLAGE_FAMILY: &str = "south-asian-village";
/// The family the coverage table names for South Asia (the Indus rows).
pub const BEFORE: &str = "indus";
/// From about 1300 BCE (game years before present), after the last Harappan towns, with the plan of
/// `styles::REGION_DEFAULT_STYLES`: until 2026-12-28 the kit stayed Harappan to 1000 BCE, and
/// towns from Sindh to Assam and Ceylon were courtyard houses of it. The villages of the
/// Mahajanapadas, the Mauryas, the Guptas, the Cholas, the Sultanates and the Mughals. Thatch
/// over mud on the Ganga plain is as old as its first farmers, and fired roof tiles are common
/// at its early historic towns from the third century BCE (Allchin 1995; Erdosy 1988).
pub const VILLAGES_FROM: YearsBp = YearsBp(3_300.0);
/// From 1858 (game years before present): Crown rule, the railways and the PWD.
pub const RAJ_FROM: YearsBp = YearsBp(168.0);
/// From 1960 the shares after independence ([`Shares::LATER`]).
pub const LATER_FROM: YearsBp = YearsBp(66.0);

/// The share of a site's houses built each way (the rest kutcha, mud under a flat roof).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Shares {
    /// Under a tiled gable: brick under the Raj, mud under country tile before.
    pub tile: f64,
    /// Brick under lime plaster, a flat roof terrace.
    pub plastered: f64,
    /// The family's reed material on a gable: corrugated iron under the Raj, thatch before.
    pub reed: f64,
}

impl Shares {
    /// A village or hamlet under the Raj: most houses still kutcha.
    pub const RAJ_VILLAGE: Shares = Shares {
        tile: 0.22,
        plastered: 0.06,
        reed: 0.12,
    };
    /// A town under the Raj: brick and lime round the bazaar.
    pub const RAJ_TOWN: Shares = Shares {
        tile: 0.2,
        plastered: 0.35,
        reed: 0.1,
    };
    /// A village from 1960: pucca houses of brick and concrete the most.
    pub const LATER_VILLAGE: Shares = Shares {
        tile: 0.2,
        plastered: 0.35,
        reed: 0.15,
    };
    /// A town from 1960.
    pub const LATER_TOWN: Shares = Shares {
        tile: 0.2,
        plastered: 0.55,
        reed: 0.1,
    };

    /// A village before the Raj, by the rains: most of the arid north-west's houses mud under
    /// flat roofs, most of the rest's mud under thatch.
    pub const fn village(zone: Zone) -> Shares {
        match zone {
            Zone::Arid => Shares {
                tile: 0.0,
                plastered: 0.04,
                reed: 0.1,
            },
            Zone::Plains => Shares {
                tile: 0.15,
                plastered: 0.05,
                reed: 0.55,
            },
            Zone::East => Shares {
                tile: 0.05,
                plastered: 0.05,
                reed: 0.9,
            },
            Zone::WestCoast => Shares {
                tile: 0.35,
                plastered: 0.05,
                reed: 0.6,
            },
        }
    }

    /// A market town or town before the Raj: brick and lime round the bazaar.
    pub const fn town(zone: Zone) -> Shares {
        match zone {
            Zone::Arid => Shares {
                tile: 0.0,
                plastered: 0.35,
                reed: 0.05,
            },
            Zone::Plains => Shares {
                tile: 0.2,
                plastered: 0.3,
                reed: 0.3,
            },
            Zone::East => Shares {
                tile: 0.1,
                plastered: 0.25,
                reed: 0.65,
            },
            Zone::WestCoast => Shares {
                tile: 0.45,
                plastered: 0.15,
                reed: 0.4,
            },
        }
    }

    /// The shares for a site of `tier` under the Raj or after, at `age`.
    pub fn at(tier: Tier, age: YearsBp) -> Shares {
        let town = tier >= Tier::MarketTown;
        match (age <= LATER_FROM, town) {
            (false, false) => Shares::RAJ_VILLAGE,
            (false, true) => Shares::RAJ_TOWN,
            (true, false) => Shares::LATER_VILLAGE,
            (true, true) => Shares::LATER_TOWN,
        }
    }
}

/// How the rains shape South Asia's roofs before the Raj. These are bounded art directions by
/// the monsoon's reach, not borders.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Zone {
    /// The arid north-west (Sindh, Balochistan, the Punjab, Rajasthan, Kutch): flat roofs of
    /// beams, reed and mud.
    Arid,
    /// The Ganga plain, central India, the Deccan and the Tamil country: thatch over mud, the
    /// better houses under country tile.
    Plains,
    /// Bengal, Assam and the east: thatch over mud and bamboo.
    East,
    /// The wet coast west of the Ghats (Konkan, Goa, Kanara, Malabar): steep tile or thatch.
    WestCoast,
}

impl Zone {
    /// Whether its kutcha houses are thatched (all but the arid north-west).
    pub fn wet(self) -> bool {
        self != Zone::Arid
    }

    /// The share of a small town's lots built round a court. The haveli stood along the bazaars
    /// of the dry north-west; elsewhere the court was a landlord's or a Brahmin's, and the
    /// town lived under thatch and tile (its lots were nearly all courts until 2026-12-28).
    pub fn courts(self) -> f64 {
        if self.wet() { 0.12 } else { 0.35 }
    }

    /// The zone at (`lat`, `lon`) in degrees.
    pub fn at(lat: f64, lon: f64) -> Zone {
        let patch = |south: f64, north: f64, west: f64, east: f64| {
            (south..=north).contains(&lat) && (west..=east).contains(&lon)
        };
        // West of the Ghats' crest, which nears the sea northward.
        if patch(6.0, 10.0, 70.0, 77.2)
            || patch(10.0, 12.5, 70.0, 76.0)
            || patch(12.5, 15.0, 70.0, 75.0)
            || patch(15.0, 17.0, 70.0, 74.0)
            || patch(17.0, 21.0, 70.0, 73.4)
        {
            return Zone::WestCoast;
        }
        if patch(23.5, 32.5, 55.0, 76.5) || patch(22.6, 24.8, 55.0, 71.3) {
            return Zone::Arid;
        }
        if patch(20.0, 30.0, 86.0, 98.0) {
            return Zone::East;
        }
        Zone::Plains
    }
}

const STREAM_HOUSE: u32 = 61;
const STREAM_COURT: u32 = 62;
/// The golden ratio's fractional part.
const GOLDEN: f64 = 0.618_033_988_749_894_9;
/// The step of a second even sequence, which never keeps time with [`GOLDEN`]'s: √2's
/// fractional part.
const SILVER: f64 = std::f64::consts::SQRT_2 - 1.0;

/// The family the coverage row `row` gives a site at `geo` and `age`: for the Indus rows
/// [`VILLAGE_FAMILY`] from [`VILLAGES_FROM`] and from [`RAJ_FROM`] [`FAMILY`] (or
/// [`WET_FAMILY`] where the [`Zone`] is wet), else the row's.
pub fn family_for(row: &'static str, geo: GeoDir, age: YearsBp) -> &'static str {
    if row != BEFORE {
        row
    } else if age <= RAJ_FROM {
        let (lat, lon) = geo_to_latlon(geo);
        if Zone::at(lat, lon).wet() {
            WET_FAMILY
        } else {
            FAMILY
        }
    } else if age <= VILLAGES_FROM {
        VILLAGE_FAMILY
    } else {
        row
    }
}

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
