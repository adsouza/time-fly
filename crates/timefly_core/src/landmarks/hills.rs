//! Surveyed city hills (owner question 2026-12-11: "Does Montreal feature a hill in the center
//! of the city to represent the eponymous Mont Royal?"): hills too narrow for the terrain's
//! source grid, raised back into the ground.
//!
//! - **Why.** A region's ground comes from ETOPO 2022 at one arc-minute (about 1.85 km), each
//!   node the mean of the four cells round it. A hill a few kilometres across loses most of its
//!   height to that averaging: Mount Royal (233 m) drew as a smooth 125 m swell 1 km off its
//!   summit, Sugarloaf (396 m) as a 30 m rise, Montjuïc (184 m) as 40 m. A survey of 41
//!   well-known city hills against Copernicus GLO-30 (2026-12-11) found most lost 50–90 % of
//!   their relief.
//! - **The table** (`data/landmarks/hills.json`): per hill its anchor, its summit's cited height
//!   and knobs in the landmark relief's form ([`super::table::Relief`]): `[east, north, top,
//!   radius]`, metres from the anchor. They are fitted offline to the GLO-30 surface (its 3 × 3
//!   median then mean, capped at the cited summit, so buildings and trees don't count), greedily
//!   from the highest unfitted ground, each radius chosen to bring the ETOPO ground nearest the
//!   survey (overshoot costing 2.5 times a shortfall), until no hill ground stands 12 m above the
//!   fitted one. A summit the DSM shaves (radar on steep rock) keeps one narrow knob at its cited
//!   height where the survey peaks.
//! - **The rule.** In a region drawn from today's terrain (ages to [`HILLS_MAX_YEARS`]), each
//!   hill whose anchor lies in the inner field and is not under an ice cap adds its knobs to the
//!   ground ([`crate::region::ground_feature::GroundFeature::knob`]), as a landmark's relief does
//!   ([`crate::works::grade::relief_knobs`]): only ever raising the ground, keeping each knob's
//!   inner half off the drawn water. The city footprints are laid after them, so a hill's slopes
//!   cost the growth as the real ones do.
//! - Massifs whose ridges and valleys round knobs can't follow (Victoria Peak, Table Mountain's
//!   Lion's Head, Penang Hill, the Uetliberg, the Kahlenberg, Mount Coot-tha, Corcovado's own
//!   peak, which Christ the Redeemer's site holds) are not in the table.

use serde::Deserialize;
use std::sync::LazyLock;

use super::table::{MAX_RELIEF_KNOBS, RELIEF_RADIUS_M, RELIEF_REACH_M};
use crate::table_read::{Fault, ReadError};

/// Hills are drawn in regions this young (years before present): the ICE-6G eras, whose ground
/// is today's terrain moved by the ice and the sea. Older eras draw the PaleoDEMs, which carry
/// no such detail.
pub const HILLS_MAX_YEARS: f64 = 26_000.0;

/// One surveyed hill.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Hill {
    pub id: String,
    pub name: String,
    pub city: String,
    /// `[lat, lon]` (degrees): where the knobs' east and north are measured from.
    pub anchor: [f64; 2],
    /// The summit's cited height (m above sea level): no knob stands higher.
    pub summit_m: f64,
    /// `[east, north, top, radius]` (m), as [`super::table::Relief::knobs_m`].
    pub knobs_m: Vec<[f64; 4]>,
    pub sources: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Table {
    pub version: u32,
    pub why: String,
    pub hills: Vec<Hill>,
}

impl Table {
    pub fn parse(text: &str) -> Result<Table, ReadError> {
        let t: Table = serde_json::from_str(text)?;
        if t.version != 1 {
            return Err(Fault::Version {
                found: t.version,
                expected: 1,
            }
            .into());
        }
        let mut ids = std::collections::HashSet::new();
        for h in &t.hills {
            let bad = |what: &'static str| Err(Fault::rule(what).at(format_args!("hill {}", h.id)));
            if !ids.insert(h.id.as_str()) {
                return Err(Fault::Duplicate.at(format_args!("hill {}", h.id)));
            }
            let [lat, lon] = h.anchor;
            if !((-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon)) {
                return bad("the anchor is off the globe");
            }
            if h.knobs_m.is_empty() || h.knobs_m.len() > MAX_RELIEF_KNOBS {
                return bad("must hold 1 to 160 knobs");
            }
            if h.sources.iter().all(|s| s.trim().is_empty()) {
                return bad("cites no source");
            }
            let [lo, hi] = RELIEF_RADIUS_M;
            if !h.knobs_m.iter().all(|&[east, north, top, radius]| {
                east.hypot(north) <= RELIEF_REACH_M
                    && top.is_finite()
                    && top <= h.summit_m + 0.5
                    && (lo..=hi).contains(&radius)
            }) {
                return bad(
                    "a knob lies too far, stands over the summit, or its radius is out of range",
                );
            }
        }
        Ok(t)
    }
}

static SHIPPED: LazyLock<Table> = LazyLock::new(|| {
    Table::parse(include_str!("../../../../data/landmarks/hills.json"))
        .expect("the shipped hills table validates")
});

/// The shipped hills, parsed once. Its tests guarantee it parses.
pub fn shipped() -> &'static Table {
    &SHIPPED
}

#[cfg(test)]
#[path = "hills_tests.rs"]
mod tests;
