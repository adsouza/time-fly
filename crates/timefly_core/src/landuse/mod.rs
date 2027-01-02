//! Land use at a place and an age (M5 plan, D6; Task 8): HYDE's population density, cropland,
//! grazing and built-up shares from the baked steps, and whether people lived there at all from
//! the [`Arrival`] table.
//!
//! - **The grids** (`timefly-bake landuse`): lat-lon `u8` grids of four channels (density as
//!   `round(log10(1 + inhabitants/km²) × scale)`, then the cropland, grazing and built-up shares
//!   as `round(share × 254)`), 255 meaning unknown (no HYDE value, or no land).
//! - **In a step:** the cell under the point decides whether a channel is known; if it is, the
//!   value is bilinear over the four nearest cell centres, leaving out unknown ones.
//! - **Between steps:** linear in age between the two steps bracketing it. A channel unknown in
//!   either is unknown. Younger than the youngest step, the youngest stands; older than the oldest
//!   (HYDE starts at 10,000 BCE), only presence is known.
//! - **Built-up before [`BUILT_HELD_UNTIL_CE`]:** the smaller of the two steps, not the blend. The
//!   shipped steps go 1600 → 1800 → 1850 → 1900 → 1950, and a city that grew in between (Boston:
//!   0.05 → 0.29 → 0.97 from 1800 to 1900) would read built for 20 km round long before it was.
//!   Before that year the recorded cities' footprints draw the cities themselves
//!   (`settlement::footprint`).
//! - **Not loaded:** the shell loads only the steps it needs. A step it hasn't (or couldn't) load
//!   reads as unknown, so a region there stays natural.
//! - **Presence** (`inhabited`) always comes from the arrival table, at every age.

pub mod arrival;
pub mod crops;
pub mod crops_grid;
pub mod frontier;
pub mod orchards;
pub mod parcels;
pub mod recorded;
pub mod scarce;

#[cfg(test)]
mod tests;

use std::sync::Arc;

pub use arrival::{Arrival, ArrivalError, Landmass};

use crate::deep_time::{YearCe, YearsBp};
use crate::formats::{DType, Grid, GridKind};
use crate::geo::{GeoDir, geo_to_latlon};

/// The byte meaning "unknown" in a land-use grid.
pub use crate::region::grid::LANDUSE_UNKNOWN;
/// A share byte's full scale (the grid's encoding, shared with the baked steps).
pub use crate::region::grid::SHARE_SCALE;
/// The bake's density scale (`density_scale` in the manifest).
pub const DEFAULT_DENSITY_SCALE: f32 = 40.0;
/// The channels, in order.
pub const CHANNEL_DENSITY: u8 = 0;
pub const CHANNEL_CROPLAND: u8 = 1;
pub const CHANNEL_PASTURE: u8 = 2;
pub const CHANNEL_BUILT: u8 = 3;
/// Before this year (CE) the built-up share between two steps is the smaller of them (module
/// notes); the recorded cities' footprints are laid until the same year.
pub const BUILT_HELD_UNTIL_CE: YearCe = YearCe(1960.0);

/// Land use at one place and age. `None` means unknown, never zero.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct LandUseSample {
    pub density_per_km2: Option<f32>,
    pub cropland: Option<f32>,
    pub pasture: Option<f32>,
    pub built: Option<f32>,
    pub inhabited: Option<bool>,
}

/// The share of land cleared: cropland, pasture and built-up together, at most 1; unknown if any
/// of them is.
pub fn clearing(s: &LandUseSample) -> Option<f32> {
    Some((s.cropland? + s.pasture? + s.built?).min(1.0))
}

/// Whether `grid` has a land-use grid's shape: lat-lon, `u8`, four channels, twice as wide as
/// high, and its data the right length.
pub fn is_landuse_grid(grid: &Grid) -> bool {
    grid.kind == GridKind::LatLon
        && grid.dtype == DType::U8
        && grid.channels == 4
        && grid.width == 2 * grid.height
        && grid.data.len() == (grid.width as usize) * (grid.height as usize) * 4
}

/// The baked steps: every step's age (from the manifest) and the grids loaded so far.
#[derive(Clone, Debug, Default)]
pub struct LandUseSteps {
    /// Ascending (youngest first).
    ages: Vec<YearsBp>,
    grids: Vec<Option<Arc<Grid>>>,
    density_scale: f32,
}

impl LandUseSteps {
    /// Steps at `ages` (any order, no repeats), none loaded yet.
    pub fn new(ages: &[YearsBp], density_scale: f32) -> LandUseSteps {
        let mut ages = ages.to_vec();
        ages.sort_by(|a, b| a.0.total_cmp(&b.0));
        ages.dedup_by(|a, b| a.0 == b.0);
        LandUseSteps {
            grids: vec![None; ages.len()],
            ages,
            density_scale,
        }
    }

    /// Every step's age, youngest first.
    pub fn ages(&self) -> &[YearsBp] {
        &self.ages
    }

    /// Each step's grid, in [`ages`](Self::ages) order, shared.
    pub fn shared_grids(&self) -> &[Option<Arc<Grid>>] {
        &self.grids
    }

    /// The scale the steps' densities are read with.
    pub fn density_scale(&self) -> f32 {
        self.density_scale
    }

    /// Puts the grid for the step at `age` in place. Refused (returns false) if no step has that
    /// age or the grid doesn't pass [`is_landuse_grid`].
    pub fn insert(&mut self, age: YearsBp, grid: Arc<Grid>) -> bool {
        let Some(i) = self.ages.iter().position(|a| a.0 == age.0) else {
            return false;
        };
        if !is_landuse_grid(&grid) {
            return false;
        }
        self.grids[i] = Some(grid);
        true
    }

    /// Drops the grid for the step at `age`.
    pub fn remove(&mut self, age: YearsBp) {
        if let Some(i) = self.ages.iter().position(|a| a.0 == age.0) {
            self.grids[i] = None;
        }
    }

    /// Whether the step at `age` is loaded.
    pub fn loaded(&self, age: YearsBp) -> bool {
        self.ages
            .iter()
            .position(|a| a.0 == age.0)
            .is_some_and(|i| self.grids[i].is_some())
    }

    /// The steps `age` reads: `(younger, older, weight of the older)`; one step twice at a step,
    /// the youngest when younger than every step, `None` when older than the oldest.
    pub fn bracket(&self, age: YearsBp) -> Option<(usize, usize, f64)> {
        let last = self.ages.len().checked_sub(1)?;
        if age.0 > self.ages[last].0 {
            return None;
        }
        if age.0 <= self.ages[0].0 {
            return Some((0, 0, 0.0));
        }
        let older = self.ages.iter().position(|a| a.0 >= age.0)?;
        if self.ages[older].0 == age.0 {
            return Some((older, older, 0.0));
        }
        let younger = older - 1;
        let (y, o) = (self.ages[younger].0, self.ages[older].0);
        Some((younger, older, (age.0 - y) / (o - y)))
    }

    /// Whether every step `age` reads is loaded, so [`values`] can know anything there.
    pub fn ready(&self, age: YearsBp) -> bool {
        self.bracket(age)
            .is_some_and(|(y, o, _)| self.grids[y].is_some() && self.grids[o].is_some())
    }

    /// The ages of the steps `age` reads (one or two), for the shell to load.
    pub fn needed(&self, age: YearsBp) -> Vec<YearsBp> {
        match self.bracket(age) {
            Some((y, o, _)) if y == o => vec![self.ages[y]],
            Some((y, o, _)) => vec![self.ages[y], self.ages[o]],
            None => Vec::new(),
        }
    }

    fn decode(&self, channel: u8, value: f32) -> f32 {
        if channel == CHANNEL_DENSITY {
            10f32.powf(value / self.density_scale) - 1.0
        } else {
            (value / SHARE_SCALE).clamp(0.0, 1.0)
        }
    }
}

/// One channel of one grid at a latitude and longitude, as the stored byte scale (see the module
/// notes); `None` where unknown.
fn grid_value(grid: &Grid, channel: u8, lat_deg: f64, lon_deg: f64) -> Option<f32> {
    let (w, h) = (grid.width, grid.height);
    let cell = 180.0 / f64::from(h);
    let row_of = |lat: f64| ((90.0 - lat) / cell).floor().clamp(0.0, f64::from(h - 1)) as u32;
    let col_of = |x: f64| (x.floor().rem_euclid(f64::from(w))) as u32;
    let x = (lon_deg + 180.0) / cell;
    let own = grid.texel_u8(0, row_of(lat_deg), col_of(x), channel);
    if own == LANDUSE_UNKNOWN {
        return None;
    }
    // Bilinear over the four nearest centres.
    let y = ((90.0 - lat_deg) / cell - 0.5).clamp(0.0, f64::from(h - 1));
    let xc = x - 0.5;
    let (r0, c0) = (y.floor(), xc.floor());
    let (fy, fx) = (y - r0, xc - c0);
    let r1 = (r0 + 1.0).min(f64::from(h - 1));
    let (mut sum, mut weight) = (0.0f64, 0.0f64);
    for (r, wy) in [(r0, 1.0 - fy), (r1, fy)] {
        for (c, wx) in [(c0, 1.0 - fx), (c0 + 1.0, fx)] {
            let wgt = wy * wx;
            if wgt <= 0.0 {
                continue;
            }
            let v = grid.texel_u8(0, r as u32, col_of(c), channel);
            if v != LANDUSE_UNKNOWN {
                sum += wgt * f64::from(v);
                weight += wgt;
            }
        }
    }
    if weight > 0.0 {
        Some((sum / weight) as f32)
    } else {
        Some(f32::from(own))
    }
}

/// Land use at `geo` and `age` (see the module notes), with the few people HYDE leaves out
/// ([`scarce`]).
pub fn sample(steps: &LandUseSteps, arrival: &Arrival, geo: GeoDir, age: YearsBp) -> LandUseSample {
    let mut out = LandUseSample {
        inhabited: arrival.inhabited(geo, age),
        ..values(steps, geo, age)
    };
    scarce::apply(&mut out, geo_to_latlon(geo).0, age.date());
    out
}

/// HYDE's values at `geo` and `age` alone, without presence (`inhabited` is `None`), raised to
/// the [`recorded`] clearings, with no pasture past the [`frontier`]: what the region's
/// land-use field holds (`timefly_worldgen::generate::landuse::LandUsePass`).
pub fn values(steps: &LandUseSteps, geo: GeoDir, age: YearsBp) -> LandUseSample {
    let mut out = LandUseSample::default();
    let Some((y, o, w)) = steps.bracket(age) else {
        return out;
    };
    let (Some(gy), Some(go)) = (&steps.grids[y], &steps.grids[o]) else {
        return out;
    };
    let (lat, lon) = geo_to_latlon(geo);
    let held = age.date() < BUILT_HELD_UNTIL_CE;
    let read = |channel: u8| -> Option<f32> {
        let a = steps.decode(channel, grid_value(gy, channel, lat, lon)?);
        let b = steps.decode(channel, grid_value(go, channel, lat, lon)?);
        if channel == CHANNEL_BUILT && held {
            return Some(a.min(b));
        }
        Some(a + (b - a) * w as f32)
    };
    out.density_per_km2 = read(CHANNEL_DENSITY);
    out.cropland = read(CHANNEL_CROPLAND);
    out.pasture = read(CHANNEL_PASTURE);
    out.built = read(CHANNEL_BUILT);
    recorded::apply(&mut out, recorded::shipped(), lat, lon, age.date());
    frontier::apply(&mut out, frontier::shipped(), lat, lon, age.date());
    out
}

/// The surveyed land-use polygons (OpenHistoricalMap archive: a frame index, then the frames),
/// which region generation reads.
pub fn surveyed_polygons_bytes() -> &'static [u8] {
    crate::packed::packed_bytes!("landuse/ohm/polygons.bin")
}
