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
//! - **Fields gather round villages.** HYDE spreads a cell's cropland evenly, so a thin share
//!   (5% round Şanlıurfa in 3400 BCE) was painted as lone plots kilometres from anyone (the
//!   owner's bug shot, 2026-12-08). Farmers lived in villages and walked out to their fields, so
//!   each texel's cropland is weighted by `exp(−(d / GATHER_REACH_M)²)`, `d` the distance to the
//!   nearest settlement lattice cell its land use could keep a site in
//!   ([`keep_bound`](crate::settlement::sites::keep_bound): the cells the villages and hamlets
//!   are drawn from), and divided by that weight's expected value where such cells fall at the
//!   texel's own rate, `ρπR² / (1 + ρπR²)`, so the share over a wide area still follows HYDE.
//!   Thick farmland (cells everywhere) is left almost as it was. The anchors are a function of
//!   the direction and the age, so overlapping regions agree. A field whose texels are coarser
//!   than the reach (the apron) is left as HYDE has it. Pasture is grazed far out and stays
//!   spread; the clearing moves with the cropland.

use std::collections::HashMap;

use super::Field;
use crate::deep_time::YearsBp;
use crate::geo::render_to_geo;
use crate::landuse::{LandUseSample, LandUseSteps, values};
use crate::region::frame::FrameBasis;
use crate::region::grid::{LANDUSE_NONE, RegionSpec, encode_landuse_share, local_of};
use crate::settlement::params::SITE_CELL_M;
use crate::settlement::sites::{STREAM_KEEP, keep_bound, site_salt};
use crate::spatial::{TileRect, lattice_cells_seeded, seed_unit};

/// How far (m) a village's fields reach: the weight falls to 1/e here (Uruk-period villagers
/// farmed within a kilometre or two of home).
pub const GATHER_REACH_M: f64 = 1_200.0;
/// Anchors further than this many reaches count as none (the weight is under 0.002 there).
const GATHER_SEARCH_REACHES: f64 = 2.5;
/// The anchors are found in bands of rows this deep (m), each once.
const GATHER_BAND_M: f64 = 6_000.0;
/// The most the weight raises a texel's cropland, so a lone anchor in near-empty land doesn't
/// paint its texel solid.
const GATHER_MAX_GAIN: f32 = 12.0;

/// The anchors of a field's rows: the settlement lattice cells whose land use could keep a site,
/// in bands [`GATHER_BAND_M`] deep along `z`, each sorted by `x`.
#[derive(Clone, Debug, Default)]
struct Gather {
    bands: HashMap<i64, Vec<[f64; 2]>>,
}

impl Gather {
    /// Band `k`'s anchors, found on first use: the cells in it (and across the field's width,
    /// plus the search reach) that pass their keep test against [`keep_bound`].
    fn band(
        &mut self,
        k: i64,
        basis: &FrameBasis,
        half_width_m: f64,
        steps: &LandUseSteps,
        age: YearsBp,
    ) -> &[[f64; 2]] {
        self.bands.entry(k).or_insert_with(|| {
            let reach = GATHER_REACH_M * GATHER_SEARCH_REACHES;
            let x0 = -half_width_m - reach;
            let width = 2.0 * (half_width_m + reach);
            let mut found = Vec::new();
            // Square tiles across the band (lattice_cells takes squares).
            let n = (width / GATHER_BAND_M).ceil() as i64;
            for i in 0..n {
                let tile = TileRect {
                    min_m: [x0 + i as f64 * GATHER_BAND_M, k as f64 * GATHER_BAND_M],
                    size_m: GATHER_BAND_M,
                };
                let bound = tile_bound(basis, tile, steps, age);
                if bound <= 0.0 {
                    continue;
                }
                let pick = move |seed| seed_unit(seed, STREAM_KEEP) < bound;
                for cell in lattice_cells_seeded(basis, tile, SITE_CELL_M, site_salt(), pick) {
                    let lu = values(steps, render_to_geo(cell.dir), age);
                    if !lu.cropland.is_some_and(|c| c > 0.0) {
                        continue;
                    }
                    let area_km2 = cell.area_m2(SITE_CELL_M) / 1e6;
                    if seed_unit(cell.seed, STREAM_KEEP) < keep_bound(&lu, true, area_km2)
                        && let Some((x, z)) = basis.dir_to_local(cell.dir)
                    {
                        found.push([x, z]);
                    }
                }
            }
            found.sort_by(|a, b| a[0].total_cmp(&b[0]));
            found
        })
    }

    /// The distance (m) from local `(x, z)` to the nearest anchor within the search reach.
    fn nearest_m(
        &mut self,
        x: f64,
        z: f64,
        basis: &FrameBasis,
        half_width_m: f64,
        steps: &LandUseSteps,
        age: YearsBp,
    ) -> Option<f64> {
        let reach = GATHER_REACH_M * GATHER_SEARCH_REACHES;
        let (k0, k1) = (
            ((z - reach) / GATHER_BAND_M).floor() as i64,
            ((z + reach) / GATHER_BAND_M).floor() as i64,
        );
        // The band holding `z` first, then outward, each skipped once it lies further than the
        // nearest anchor found (where anchors are thick, one or two bands decide it).
        let home = (z / GATHER_BAND_M).floor() as i64;
        let span = (k1 - home).max(home - k0);
        let order = (0..=2 * span)
            .map(|i| home + if i % 2 == 0 { i / 2 } else { -(i + 1) / 2 })
            .filter(|k| (k0..=k1).contains(k));
        let mut best = reach;
        let mut found = false;
        for k in order {
            let (lo, hi) = (k as f64 * GATHER_BAND_M, (k + 1) as f64 * GATHER_BAND_M);
            if (lo - z).max(z - hi) >= best {
                continue;
            }
            let band = self.band(k, basis, half_width_m, steps, age);
            let from = band.partition_point(|a| a[0] < x - best);
            for a in &band[from..] {
                if a[0] > x + best {
                    break;
                }
                let d = (a[0] - x).hypot(a[1] - z);
                if d <= best {
                    best = d;
                    found = true;
                }
            }
        }
        found.then_some(best)
    }

    /// Drops the bands wholly before local `z` less the search reach (the pass moves down the
    /// rows, so they are not read again).
    fn forget_before(&mut self, z: f64) {
        let reach = GATHER_REACH_M * GATHER_SEARCH_REACHES;
        let k = ((z - reach) / GATHER_BAND_M).floor() as i64;
        self.bands.retain(|&b, _| b >= k);
    }
}

/// A bound on [`keep_bound`] over the cells of `tile`, from the land use at its centre and
/// corners, so most cells are turned away on their keep draw alone. A farming cell's site is a
/// village or larger (the farming density floor is past the village threshold), so its chance
/// is at most its density over a village's people, or its outlying hamlet's area of cropland;
/// no cell is larger than a face-centre cell. HYDE's 5′ cells (9 km) vary little across the 6 km tile,
/// and the bound takes half again for what the five samples miss.
fn tile_bound(basis: &FrameBasis, tile: TileRect, steps: &LandUseSteps, age: YearsBp) -> f64 {
    use crate::settlement::params::{FALLBACK_FARMING_DENSITY, MAX_SITE_P, PEOPLE_PER_SITE};
    let [x0, z0] = tile.min_m;
    let s = tile.size_m;
    let (mut density, mut crop) = (0.0f32, 0.0f32);
    for (u, v) in [(0.5, 0.5), (0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        let lu = values(
            steps,
            render_to_geo(basis.local_to_dir(x0 + u * s, z0 + v * s)),
            age,
        );
        if let Some(c) = lu.cropland.filter(|&c| c > 0.0) {
            crop = crop.max(c);
            density = density.max(
                lu.density_per_km2
                    .unwrap_or(0.0)
                    .max(FALLBACK_FARMING_DENSITY),
            );
        }
    }
    if crop <= 0.0 {
        return 0.0;
    }
    let area_km2 = SITE_CELL_M * SITE_CELL_M / 1e6;
    let village = f64::from(density) * area_km2 / f64::from(PEOPLE_PER_SITE[2]);
    let rural = area_km2 * f64::from(crop.min(1.0));
    (1.5 * village.max(rural)).min(MAX_SITE_P)
}

/// `lu` with its cropland gathered toward the nearest anchor `nearest_m` away (module docs), and
/// its clearing following it.
pub fn gathered(lu: &LandUseSample, nearest_m: Option<f64>, area_km2: f64) -> LandUseSample {
    let Some(crop) = lu.cropland.filter(|&c| c > 0.0) else {
        return *lu;
    };
    // The anchors' rate (per m²) where this texel's land use holds.
    let rho = keep_bound(lu, true, area_km2) / (area_km2 * 1e6);
    let cover = rho * std::f64::consts::PI * GATHER_REACH_M * GATHER_REACH_M;
    if cover <= 0.0 {
        return *lu;
    }
    let weight = nearest_m.map_or(0.0, |d| (-(d / GATHER_REACH_M).powi(2)).exp());
    let gain = (weight * (1.0 + cover) / cover) as f32;
    LandUseSample {
        cropland: Some((crop * gain.min(GATHER_MAX_GAIN)).min(1.0)),
        ..*lu
    }
}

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
    /// The anchors the cropland gathers round (module docs), found as the rows need them.
    gather: Gather,
}

impl LandUsePass {
    /// A pass for a field of the region `spec` (its frame and snapshot age), reading `steps`.
    pub fn new(spec: &RegionSpec, steps: &LandUseSteps) -> LandUsePass {
        LandUsePass {
            basis: spec.frame().basis(),
            age: spec.snapshot,
            row: 0,
            ready: steps.ready(spec.snapshot),
            gather: Gather::default(),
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
        let spacing = field.size_m / f64::from(res.max(2) - 1);
        let gather = spacing <= GATHER_REACH_M;
        let half = field.size_m / 2.0;
        let area_km2 = SITE_CELL_M * SITE_CELL_M / 1e6;
        for row in self.row..end {
            for col in 0..res {
                let (x, z) = local_of(res, field.size_m, row, col);
                let geo = render_to_geo(self.basis.local_to_dir(x, z));
                let mut lu = values(steps, geo, self.age);
                if gather && lu.cropland.is_some_and(|c| c > 0.0) {
                    let nearest = self
                        .gather
                        .nearest_m(x, z, &self.basis, half, steps, self.age);
                    lu = gathered(&lu, nearest, area_km2);
                }
                field.landuse[(row * res + col) as usize] = encode_landuse(&lu);
            }
            if gather {
                self.gather
                    .forget_before(local_of(res, field.size_m, row, 0).1);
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
