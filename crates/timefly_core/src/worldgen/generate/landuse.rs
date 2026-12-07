//! The land-use field (M5 plan, Task 9): per texel, `[cropland, pasture, built, clearing]`
//! ([`encode_landuse`]), from HYDE's steps at the region's snapshot age
//! ([`values`](crate::landuse::values)).
//!
//! - Each texel reads the land use at its own direction (the era frame taken as today's
//!   geography, as the culture lookups do; HYDE's ages are all Holocene), so the field is a
//!   function of the direction and the age: overlapping regions agree to their interpolation.
//! - Where nothing is known (HYDE gives no value there, the steps the age reads aren't loaded, or
//!   the age is older than HYDE) the texel holds [`LANDUSE_NONE`] and the region stays natural.
//! - The pass runs in row strips ([`LandUsePass::step`]) for the web's time box; with nothing
//!   loaded for the age it writes [`LANDUSE_NONE`] everywhere in one step.

use super::Field;
use crate::deep_time::YearsBp;
use crate::geo::render_to_geo;
use crate::landuse::{LandUseSteps, values};
use crate::region::frame::FrameBasis;
use crate::region::grid::{LANDUSE_NONE, RegionSpec, encode_landuse_share, local_of};

/// The land-use pass over one field, in row strips. The result does not depend on the strip
/// sizes.
#[derive(Clone, Debug)]
pub struct LandUsePass {
    basis: FrameBasis,
    age: YearsBp,
    /// The next row to write.
    row: u32,
    /// Whether the steps the age reads are loaded; otherwise one step writes nothing known.
    ready: bool,
}

impl LandUsePass {
    /// A pass for a field of the region `spec` (its frame and snapshot age), reading `steps`.
    pub fn new(spec: &RegionSpec, steps: &LandUseSteps) -> LandUsePass {
        LandUsePass {
            basis: spec.frame().basis(),
            age: spec.snapshot,
            row: 0,
            ready: steps.ready(spec.snapshot),
        }
    }

    /// Writes up to `max_rows` more rows (all of them when nothing is known); true once done.
    pub fn step(&mut self, field: &mut Field, steps: &LandUseSteps, max_rows: u32) -> bool {
        let res = field.res;
        if !self.ready {
            field.landuse.fill(LANDUSE_NONE);
            self.row = res;
            return true;
        }
        let end = self.row.saturating_add(max_rows.max(1)).min(res);
        for row in self.row..end {
            for col in 0..res {
                let (x, z) = local_of(res, field.size_m, row, col);
                let geo = render_to_geo(self.basis.local_to_dir(x, z));
                field.landuse[(row * res + col) as usize] =
                    encode_landuse(&values(steps, geo, self.age));
            }
        }
        self.row = end;
        self.row >= res
    }
}

/// The whole pass over `field` at once.
pub fn landuse_pass(field: &mut Field, spec: &RegionSpec, steps: &LandUseSteps) {
    let mut pass = LandUsePass::new(spec, steps);
    while !pass.step(field, steps, u32::MAX) {}
}

/// A land-use texel's bytes for a sample: each share and the clearing scaled to 254, 255 where
/// unknown ([`encode_landuse_share`]).
pub fn encode_landuse(s: &crate::landuse::LandUseSample) -> [u8; 4] {
    [
        encode_landuse_share(s.cropland),
        encode_landuse_share(s.pasture),
        encode_landuse_share(s.built),
        encode_landuse_share(crate::landuse::clearing(s)),
    ]
}

#[cfg(test)]
mod tests;
