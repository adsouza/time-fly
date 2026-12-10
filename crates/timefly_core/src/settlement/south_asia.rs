//! South Asia's villages and towns from 1858 (owner's bug shot, 2026-12-10: a Sindh village in
//! 1929 drawn as a Harappan one, every house a flat-roofed block of mud).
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
//! - **Kutcha:** the mud house under its flat roof ([`MATERIAL_MUD_BRICK`], the layout's own).
//! - **Brick and tile:** a gabled house of red brick under tile ([`MATERIAL_BAKED_BRICK`] on
//!   [`FORM_SHELTER`], which the family draws as a gabled house).
//! - **Plastered:** brick under limewash, a flat roof terrace ([`MATERIAL_MONUMENT`]); a town's
//!   courtyard houses and havelis, and after independence the painted concrete houses.
//! - **Iron:** a limewashed house or shed under corrugated iron ([`MATERIAL_REED`] on
//!   [`FORM_SHELTER`]).

use super::layout::{
    Building, FORM_COURTYARD_HOUSE, FORM_HOUSE, FORM_SHELTER, Layout, MATERIAL_BAKED_BRICK,
    MATERIAL_MONUMENT, MATERIAL_MUD_BRICK, MATERIAL_REED,
};
use super::sites::seed_unit_at;
use super::{Site, SiteOrigin, Tier};
use crate::deep_time::YearsBp;
use crate::geo::render_to_geo;

/// The kit family South Asia's villages and towns build with from [`RAJ_FROM`].
pub const FAMILY: &str = "south-asian-brick";
/// The family the coverage table names for South Asia before then (the Indus rows).
pub const BEFORE: &str = "indus";
/// From 1858 (game years before present): Crown rule, the railways and the PWD.
pub const RAJ_FROM: f64 = 168.0;
/// From 1960 the shares after independence ([`Shares::LATER`]).
pub const LATER_FROM: f64 = 66.0;

/// The share of a site's houses built each way (the rest kutcha).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Shares {
    pub brick_tile: f64,
    pub plastered: f64,
    pub iron: f64,
}

impl Shares {
    /// A village or hamlet under the Raj: most houses still kutcha.
    pub const RAJ_VILLAGE: Shares = Shares {
        brick_tile: 0.22,
        plastered: 0.06,
        iron: 0.12,
    };
    /// A town under the Raj: brick and lime round the bazaar.
    pub const RAJ_TOWN: Shares = Shares {
        brick_tile: 0.2,
        plastered: 0.35,
        iron: 0.1,
    };
    /// A village from 1960: pucca houses of brick and concrete the most.
    pub const LATER_VILLAGE: Shares = Shares {
        brick_tile: 0.2,
        plastered: 0.35,
        iron: 0.15,
    };
    /// A town from 1960.
    pub const LATER_TOWN: Shares = Shares {
        brick_tile: 0.2,
        plastered: 0.55,
        iron: 0.1,
    };

    /// The shares for a site of `tier` at `age`.
    pub fn at(tier: Tier, age: YearsBp) -> Shares {
        let town = tier >= Tier::MarketTown;
        match (age.0 <= LATER_FROM, town) {
            (false, false) => Shares::RAJ_VILLAGE,
            (false, true) => Shares::RAJ_TOWN,
            (true, false) => Shares::LATER_VILLAGE,
            (true, true) => Shares::LATER_TOWN,
        }
    }
}

const STREAM_HOUSE: u32 = 61;
/// The golden ratio's fractional part.
const GOLDEN: f64 = 0.618_033_988_749_894_9;

/// The family the coverage row `row` gives a site at `age`: [`FAMILY`] for the Indus rows from
/// [`RAJ_FROM`], else the row's.
pub fn family_for(row: &'static str, age: YearsBp) -> &'static str {
    if row == BEFORE && age.0 <= RAJ_FROM {
        FAMILY
    } else {
        row
    }
}

/// Gives each house of a lattice or documented site that builds with [`FAMILY`] its material
/// and form by [`Shares::at`]: a [`FORM_HOUSE`] may become brick and tile, plastered or iron;
/// a town's [`FORM_COURTYARD_HOUSE`] plastered or kept mud. Temples, platforms, the regional
/// designs and a city's fabric are left alone.
pub fn mix(site: &Site, age: YearsBp, out: &mut Layout) {
    if !matches!(
        site.origin,
        SiteOrigin::Lattice(_) | SiteOrigin::Documented(_)
    ) || site.tier == Tier::Camp
        || site.city
    {
        return;
    }
    let family = super::coverage::family_at(render_to_geo(site.centre), age, site.tier, site.style);
    if family != FAMILY {
        return;
    }
    let shares = Shares::at(site.tier, age);
    // A golden-ratio sequence from a random start: every share holds in a small village too,
    // and the ways of building never fall in a regular pattern along the lane.
    let start = seed_unit_at(site.seed, STREAM_HOUSE, 0);
    for (k, b) in out.buildings.iter_mut().enumerate() {
        let roll = (start + k as f64 * GOLDEN).fract();
        house(b, roll, shares);
    }
}

/// Builds `b` the way `roll` (in 0..1) falls among `shares`.
fn house(b: &mut Building, roll: f64, s: Shares) {
    if b.material == MATERIAL_MONUMENT {
        return;
    }
    if b.form == FORM_COURTYARD_HOUSE {
        if roll < s.plastered + s.brick_tile {
            b.material = MATERIAL_MONUMENT;
        }
        return;
    }
    if b.form != FORM_HOUSE {
        return;
    }
    let (form, material) = if roll < s.brick_tile {
        (FORM_SHELTER, MATERIAL_BAKED_BRICK)
    } else if roll < s.brick_tile + s.plastered {
        (FORM_HOUSE, MATERIAL_MONUMENT)
    } else if roll < s.brick_tile + s.plastered + s.iron {
        (FORM_SHELTER, MATERIAL_REED)
    } else {
        (FORM_HOUSE, MATERIAL_MUD_BRICK)
    };
    b.form = form;
    b.material = material;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_indus_rows_turn_to_brick_from_1858() {
        assert_eq!(family_for("indus", YearsBp::of_year(1857)), "indus");
        assert_eq!(family_for("indus", YearsBp::of_year(1858)), FAMILY);
        assert_eq!(family_for("indus", YearsBp(0.0)), FAMILY);
        assert_eq!(family_for("indus", YearsBp::of_year(-2500)), "indus");
        assert_eq!(
            family_for("european-timber", YearsBp(0.0)),
            "european-timber"
        );
    }

    #[test]
    fn the_shares_leave_most_of_a_raj_village_kutcha_and_grow_after() {
        let raj = Shares::at(Tier::Village, YearsBp::of_year(1929));
        assert_eq!(raj, Shares::RAJ_VILLAGE);
        let kutcha = |s: Shares| 1.0 - s.brick_tile - s.plastered - s.iron;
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
}
