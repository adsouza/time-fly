//! The era's climate per lattice node, and the owner's table that turns it into runoff and lake
//! evaporation (rivers and lakes design §4.1, "Input").
//!
//! - Up to [`CLIMATE_MAX_KA`]: Beyer et al. 2020 (BIO1 and BIO12 on a 1° grid, baked by Task 1),
//!   bilinear in space and linear in age ([`BeyerClimate`], [`climate_bracket`]).
//! - Beyond it, or where Beyer has no value: the deep biome zonal rule, each biome mapped to a
//!   typical climate by the table ([`ZonalClimate`]).
//!
//! The table lives in `data/hydrology/climate_table.json`; the shell parses it into a
//! [`ClimateTable`] (`biome_climate` is keyed by the [`BiomeClass`] names in [`BIOME_ORDER`]).

use std::sync::Arc;

use super::params::CLIMATE_MAX_KA;
use crate::deep_time::YearsBp;
use crate::formats::{Grid, GridKind};
use crate::geo::{RenderDir, geo_to_latlon, render_to_geo};
use crate::surface::bracket;
use crate::worldgen::biome::{BiomeClass, zonal_biome};

/// Seconds in a Julian year: converts mm/yr over an area to m³/s.
pub const SECONDS_PER_YEAR: f64 = 365.25 * 86_400.0;

/// The rows of [`ClimateTable::biome_climate`], in [`BiomeClass`] discriminant order. The JSON
/// table keys them by these variants' names.
pub const BIOME_ORDER: [BiomeClass; 12] = [
    BiomeClass::TropicalRainforest,
    BiomeClass::MonsoonSavanna,
    BiomeClass::HotDesert,
    BiomeClass::ColdDesert,
    BiomeClass::Steppe,
    BiomeClass::Mediterranean,
    BiomeClass::TemperateBroadleaf,
    BiomeClass::TemperateRainforest,
    BiomeClass::Boreal,
    BiomeClass::Tundra,
    BiomeClass::IceCap,
    BiomeClass::Alpine,
];

/// Annual precipitation and mean temperature. Defined beside the biome rules that classify it,
/// so that `worldgen::biome` does not depend on this module.
pub use crate::worldgen::biome::Climate;

/// The owner's tuning table. Breakpoint lists are `(°C, mm/yr)`, ascending in temperature,
/// linear between breakpoints and clamped at the ends.
#[derive(Clone, Debug, PartialEq)]
pub struct ClimateTable {
    /// Potential evapotranspiration of land.
    pub pet_mm: Vec<(f32, f32)>,
    /// Evaporation from an open water surface.
    pub lake_evaporation_mm: Vec<(f32, f32)>,
    /// Maximum annually wetted floodplain width as a multiple of channel width.
    pub floodplain_width_channels: f32,
    /// The Turc-Pike exponent `n`.
    pub turc_pike_n: f32,
    /// Calibrated exponent for year-round warm tropical land.
    pub tropical_turc_pike_n: f32,
    /// Maximum annual meltwater runoff from ice, mm/yr.
    pub ice_melt_runoff_mm: f32,
    /// A typical climate per biome, indexed by `BiomeClass as usize` ([`BIOME_ORDER`]).
    pub biome_climate: [Climate; 12],
}

/// Piecewise linear through `points`, clamped at the ends. 0 for an empty table; NaN for NaN.
fn piecewise(points: &[(f32, f32)], x: f32) -> f64 {
    let (Some(&(x0, y0)), Some(&(x1, y1))) = (points.first(), points.last()) else {
        return 0.0;
    };
    let x = f64::from(x);
    if x.is_nan() {
        return f64::NAN;
    }
    if x <= f64::from(x0) {
        return f64::from(y0);
    }
    if x >= f64::from(x1) {
        return f64::from(y1);
    }
    let k = points.partition_point(|&(px, _)| f64::from(px) <= x);
    let ((ax, ay), (bx, by)) = (points[k - 1], points[k]);
    let (ax, ay, bx, by) = (f64::from(ax), f64::from(ay), f64::from(bx), f64::from(by));
    ay + (by - ay) * (x - ax) / (bx - ax)
}

impl ClimateTable {
    /// Potential evapotranspiration (mm/yr) at `temp_c`.
    pub fn pet_at(&self, temp_c: f32) -> f64 {
        piecewise(&self.pet_mm, temp_c)
    }

    /// Open-water evaporation (mm/yr) at `temp_c`.
    pub fn lake_evaporation_at(&self, temp_c: f32) -> f64 {
        piecewise(&self.lake_evaporation_mm, temp_c)
    }

    /// Turc-Pike runoff (mm/yr): `P − P / (1 + (P/PET)^n)^(1/n)`, or `P` when PET is 0.
    /// Negative precipitation counts as none.
    pub fn runoff_mm(&self, c: Climate) -> f32 {
        self.runoff_with_exponent(c, f64::from(self.turc_pike_n))
    }

    /// Approximate summer melt from mean annual temperature. Allow seasonal thaw
    /// below freezing, tapering to zero in cold interiors at −10 °C. The endpoints
    /// are modeling assumptions, not a calibrated seasonal mass balance.
    pub fn ice_runoff_mm(&self, temp_c: f32) -> f32 {
        self.ice_melt_runoff_mm * ((temp_c + 10.0) / 10.0).clamp(0.0, 1.0)
    }

    /// Annual land runoff for the era's climate and geographic latitude. The
    /// tropical calibration reaches full strength at 25 °C within 10° of the
    /// equator and tapers to the base curve at 10 °C or at the tropics' edge.
    pub fn land_runoff_mm(&self, c: Climate, latitude_deg: f64) -> f32 {
        let heat = ((f64::from(c.temp_c) - 10.0) / 15.0).clamp(0.0, 1.0);
        let tropical = ((23.44 - latitude_deg.abs()) / (23.44 - 10.0)).clamp(0.0, 1.0);
        let base = f64::from(self.turc_pike_n);
        let n = base + (f64::from(self.tropical_turc_pike_n) - base) * heat * tropical;
        self.runoff_with_exponent(c, n)
    }

    fn runoff_with_exponent(&self, c: Climate, n: f64) -> f32 {
        let p = f64::from(c.precip_mm).max(0.0);
        if p == 0.0 {
            return 0.0;
        }
        let pet = self.pet_at(c.temp_c);
        if pet <= 0.0 {
            return p as f32;
        }
        let actual = p / (1.0 + (p / pet).powf(n)).powf(1.0 / n);
        (p - actual).max(0.0) as f32
    }

    /// Net evaporation from a lake surface (mm/yr): `max(0, E(T) − P)`.
    pub fn net_evaporation_mm(&self, c: Climate) -> f32 {
        (self.lake_evaporation_at(c.temp_c) - f64::from(c.precip_mm)).max(0.0) as f32
    }

    /// Net evaporation on a flowing reach. The dryness index is the fraction of
    /// potential evapotranspiration unmet by local precipitation.
    fn channel_net_evaporation_mm(&self, c: Climate) -> f32 {
        self.channel_water_deficit_mm(c).max(0.0)
    }

    /// Net open-water demand before clamping. Rain surplus on flooded land
    /// offsets the runoff that land would otherwise have contributed.
    pub(super) fn channel_water_deficit_mm(&self, c: Climate) -> f32 {
        let rain = f64::from(c.precip_mm);
        let pet = self.pet_at(c.temp_c);
        let dryness = if pet > 0.0 {
            (1.0 - rain / pet).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let gross = self.lake_evaporation_at(c.temp_c)
            * (1.0 + super::params::CHANNEL_ARIDITY_GAIN * dryness);
        (gross - rain) as f32
    }

    /// Evaporation from the channel and its inundated floodplain (m³/s).
    /// The floodplain tapers with gradient and rainfall. The combined surface
    /// cannot occupy more than the catchment cell.
    pub fn reach_loss_m3s(
        &self,
        c: Climate,
        q: f32,
        length_m: f64,
        fall_m: f64,
        area_m2: f64,
    ) -> f32 {
        use super::params::{FLOODPLAIN_MAX_SLOPE, FLOODPLAIN_RAIN_MM};
        if f64::from(q) < super::params::RIVER_MIN_DISCHARGE_M3S || length_m <= 0.0 {
            return 0.0;
        }
        let width = f64::from(super::hydraulic_geometry(q).0);
        let [dry, wet] = FLOODPLAIN_RAIN_MM;
        let rain = ((f64::from(c.precip_mm) - dry) / (wet - dry)).clamp(0.0, 1.0);
        let flat = (1.0 - fall_m.abs() / (length_m * FLOODPLAIN_MAX_SLOPE)).clamp(0.0, 1.0);
        let area =
            (width * length_m * (1.0 + f64::from(self.floodplain_width_channels) * rain * flat))
                .min(area_m2);
        (area * f64::from(self.channel_net_evaporation_mm(c)) * 1e-3 / SECONDS_PER_YEAR) as f32
    }

    /// The table's typical climate for `biome`.
    pub fn biome(&self, biome: BiomeClass) -> Climate {
        self.biome_climate[biome as usize]
    }
}

/// The climate at a lattice node.
pub trait ClimateSource: Sync {
    /// The climate at `dir` (era frame), for a node at `elevation_m` (relative to the era's sea
    /// level) and `coast_km` from the ocean. `coast_km` is 0 unless [`needs_coast_km`] is true.
    ///
    /// [`needs_coast_km`]: ClimateSource::needs_coast_km
    fn climate(&self, dir: RenderDir, elevation_m: f32, coast_km: f32) -> Climate;

    /// Whether the pass must compute each node's distance to the coast first.
    fn needs_coast_km(&self) -> bool {
        false
    }

    /// Today's climate at `dir` from the same source, where it has one: what the past eras'
    /// closed basins are anchored to (today's lake map against today's climate, see
    /// [`super::lakes`]). `None` by default, and then no basin is anchored.
    fn today(&self, _dir: RenderDir, _elevation_m: f32, _coast_km: f32) -> Option<Climate> {
        None
    }

    /// Whether [`ClimateSource::today`] gives a climate.
    fn has_today(&self) -> bool {
        false
    }
}

/// The deep zonal rule ([`zonal_biome`]) mapped through the table's biome rows.
#[derive(Copy, Clone, Debug)]
pub struct ZonalClimate<'a> {
    pub table: &'a ClimateTable,
    /// The sea-level anomaly the era's heights carry, for the snowline.
    pub sea_level_anomaly_m: f64,
}

impl ClimateSource for ZonalClimate<'_> {
    fn climate(&self, dir: RenderDir, elevation_m: f32, coast_km: f32) -> Climate {
        let paleolat = dir.0.normalize().y.clamp(-1.0, 1.0).asin().to_degrees();
        let biome = zonal_biome(
            paleolat,
            f64::from(elevation_m),
            f64::from(coast_km),
            self.sea_level_anomaly_m,
        );
        self.table.biome(biome)
    }

    fn needs_coast_km(&self) -> bool {
        true
    }
}

/// Rows and columns of a baked climate grid (Task 1): 1°, row 0 at 89.5° N, column 0 at
/// 179.5° W; channel 0 BIO1 (°C), channel 1 BIO12 (mm/yr); NaN where Beyer has no land value.
pub const CLIMATE_GRID_ROWS: u32 = 180;
pub const CLIMATE_GRID_COLS: u32 = 360;

/// Whether `grid` has the baked climate grid's shape.
pub fn is_climate_grid(grid: &Grid) -> bool {
    grid.kind == GridKind::LatLon
        && grid.height == CLIMATE_GRID_ROWS
        && grid.width == CLIMATE_GRID_COLS
        && grid.channels >= 2
        && grid.data.len()
            >= (grid.height as usize) * (grid.width as usize) * (grid.channels as usize) * 2
}

/// Beyer et al. 2020 between two baked ages: bilinear on the 1° grid, then linear in age. A tap
/// with no value (NaN) takes the zonal climate at the node instead, so a coast or an exposed
/// shelf blends smoothly into the fallback.
#[derive(Copy, Clone, Debug)]
pub struct BeyerClimate<'a> {
    /// `[younger, older]`.
    grids: [&'a Grid; 2],
    older_weight: f64,
    zonal: ZonalClimate<'a>,
    /// The 0 ka grid, for [`ClimateSource::today`].
    today: Option<&'a Grid>,
}

impl<'a> BeyerClimate<'a> {
    /// Panics unless both grids pass [`is_climate_grid`]: the shell checks them first and falls
    /// back to [`ZonalClimate`].
    pub fn new(grids: [&'a Grid; 2], older_weight: f64, zonal: ZonalClimate<'a>) -> Self {
        assert!(
            grids.iter().all(|g| is_climate_grid(g)),
            "not a baked climate grid"
        );
        Self {
            grids,
            older_weight,
            zonal,
            today: None,
        }
    }

    /// The same climate, with Beyer's 0 ka grid as today's. Panics unless it passes
    /// [`is_climate_grid`].
    pub fn with_today(self, today: &'a Grid) -> Self {
        assert!(is_climate_grid(today), "not a baked climate grid");
        Self {
            today: Some(today),
            ..self
        }
    }

    /// `(precipitation, temperature)` from one grid, bilinear; a tap with no value takes the
    /// zonal climate at the node.
    fn sample(&self, grid: &Grid, dir: RenderDir, elevation_m: f32, coast_km: f32) -> (f64, f64) {
        let (lat, lon) = geo_to_latlon(render_to_geo(dir));
        let mut zonal: Option<Climate> = None;
        let (mut p, mut t) = (0.0f64, 0.0f64);
        for (row, col, w) in climate_taps(lat, lon) {
            if w == 0.0 {
                continue;
            }
            let tc = grid.texel_f32(0, row, col, 0);
            let pm = grid.texel_f32(0, row, col, 1);
            let (tc, pm) = if tc.is_nan() || pm.is_nan() {
                let z =
                    *zonal.get_or_insert_with(|| self.zonal.climate(dir, elevation_m, coast_km));
                (z.temp_c, z.precip_mm)
            } else {
                (tc, pm)
            };
            t += w * f64::from(tc);
            p += w * f64::from(pm);
        }
        (p, t)
    }
}

/// The four 1° cells around a latitude and longitude, `(row, col, weight)`. Longitude wraps;
/// latitude clamps to the outermost rows.
fn climate_taps(lat_deg: f64, lon_deg: f64) -> [(u32, u32, f64); 4] {
    let last_row = f64::from(CLIMATE_GRID_ROWS - 1);
    let cols = f64::from(CLIMATE_GRID_COLS);
    let y = (89.5 - lat_deg).clamp(0.0, last_row);
    let r0 = y.floor().min(last_row - 1.0);
    let fy = y - r0;
    let mut x = (lon_deg + 179.5).rem_euclid(cols);
    if !(0.0..cols).contains(&x) {
        x = 0.0;
    }
    let c0 = x.floor();
    let fx = x - c0;
    let (r0, c0) = (r0 as u32, c0 as u32);
    let c1 = (c0 + 1) % CLIMATE_GRID_COLS;
    [
        (r0, c0, (1.0 - fy) * (1.0 - fx)),
        (r0, c1, (1.0 - fy) * fx),
        (r0 + 1, c0, fy * (1.0 - fx)),
        (r0 + 1, c1, fy * fx),
    ]
}

impl ClimateSource for BeyerClimate<'_> {
    fn climate(&self, dir: RenderDir, elevation_m: f32, coast_km: f32) -> Climate {
        let (mut p, mut t) = self.sample(self.grids[0], dir, elevation_m, coast_km);
        let w = self.older_weight;
        if w != 0.0 {
            let (po, to) = self.sample(self.grids[1], dir, elevation_m, coast_km);
            p += (po - p) * w;
            t += (to - t) * w;
        }
        Climate {
            precip_mm: p.max(0.0) as f32,
            temp_c: t as f32,
        }
    }

    fn today(&self, dir: RenderDir, elevation_m: f32, coast_km: f32) -> Option<Climate> {
        let grid = self.today?;
        let (p, t) = self.sample(grid, dir, elevation_m, coast_km);
        Some(Climate {
            precip_mm: p.max(0.0) as f32,
            temp_c: t as f32,
        })
    }

    fn has_today(&self) -> bool {
        self.today.is_some()
    }
}

/// The climate grids a region's biome reads (M4 Task 4): today's (0 ka) and the era's two baked
/// ages around it, with the older one's weight ([`climate_bracket`]).
#[derive(Clone, Debug)]
pub struct RegionClimate {
    pub today: Arc<Grid>,
    /// `[younger, older]`.
    pub bracket: [Arc<Grid>; 2],
    pub older_weight: f64,
}

impl RegionClimate {
    /// Today's and the era's climate at `dir` (geographic up to [`CLIMATE_MAX_KA`], when plates
    /// have not moved measurably): bilinear over the taps with a value, then linear in age.
    ///
    /// Where none of today's taps has a value (today's sea: an era's exposed shelf), today's
    /// climate is the mean of the nearest ring of today's land cells, up to
    /// [`TODAY_LAND_RING_CELLS`] cells out (ruling R4-2), so a shelf compares like the coast
    /// beside it. `None` past that ring, and for the era wherever the era's grid has no value
    /// (its sea). Under the era's sea, today's climate is not looked up at all (`None`):
    /// [`era_biome`](crate::worldgen::biome::era_biome) keeps today's biome there anyway. Unlike [`BeyerClimate`], no zonal fallback: a made-up climate would repaint
    /// coasts that the real grids do not.
    pub fn climates(&self, dir: RenderDir) -> (Option<Climate>, Option<Climate>) {
        let (lat, lon) = geo_to_latlon(render_to_geo(dir));
        let taps = climate_taps(lat, lon);
        let era = self.era_climate(&taps);
        // Under the era's sea the region keeps today's biome whatever today's climate is, so the
        // ring search (up to five rings over open ocean) runs only where the era has a value.
        let today = match era {
            Some(_) => {
                grid_climate(&self.today, &taps).or_else(|| nearest_land(&self.today, lat, lon))
            }
            None => None,
        };
        (today, era)
    }

    /// The era's climate over `taps`: the younger grid, blended linearly toward the older one.
    fn era_climate(&self, taps: &[(u32, u32, f64); 4]) -> Option<Climate> {
        let young = grid_climate(&self.bracket[0], taps);
        let w = self.older_weight;
        if w == 0.0 {
            return young;
        }
        match (young, grid_climate(&self.bracket[1], taps)) {
            (Some(y), Some(o)) => Some(Climate {
                precip_mm: (f64::from(y.precip_mm)
                    + (f64::from(o.precip_mm) - f64::from(y.precip_mm)) * w)
                    as f32,
                temp_c: (f64::from(y.temp_c) + (f64::from(o.temp_c) - f64::from(y.temp_c)) * w)
                    as f32,
            }),
            _ => None,
        }
    }
}

/// How far (in 1° cells) a texel over today's sea looks for today's land (ruling R4-2).
pub const TODAY_LAND_RING_CELLS: i32 = 5;

/// The mean climate of the first ring of cells with a value around the cell nearest `lat, lon`,
/// rings 1 to [`TODAY_LAND_RING_CELLS`] (a ring is the cells at that Chebyshev distance;
/// longitude wraps, rows past a pole are skipped). `None` if every ring is empty.
fn nearest_land(grid: &Grid, lat_deg: f64, lon_deg: f64) -> Option<Climate> {
    #[cfg(test)]
    tests::RING_SEARCHES.with(|n| n.set(n.get() + 1));
    let rows = CLIMATE_GRID_ROWS as i32;
    let cols = CLIMATE_GRID_COLS as i32;
    let r0 = (89.5 - lat_deg).round().clamp(0.0, f64::from(rows - 1)) as i32;
    let c0 = ((lon_deg + 179.5).round() as i32).rem_euclid(cols);
    for k in 1..=TODAY_LAND_RING_CELLS {
        let (mut t, mut p, mut n) = (0.0f64, 0.0f64, 0u32);
        for dr in -k..=k {
            let row = r0 + dr;
            if !(0..rows).contains(&row) {
                continue;
            }
            for dc in -k..=k {
                if dr.abs() != k && dc.abs() != k {
                    continue;
                }
                let col = (c0 + dc).rem_euclid(cols);
                let tc = grid.texel_f32(0, row as u32, col as u32, 0);
                let pm = grid.texel_f32(0, row as u32, col as u32, 1);
                if tc.is_nan() || pm.is_nan() {
                    continue;
                }
                t += f64::from(tc);
                p += f64::from(pm);
                n += 1;
            }
        }
        if n > 0 {
            let n = f64::from(n);
            return Some(Climate {
                precip_mm: (p / n).max(0.0) as f32,
                temp_c: (t / n) as f32,
            });
        }
    }
    None
}

/// A grid's climate over `taps`, renormalised over the taps with a value (`None` if none has).
fn grid_climate(grid: &Grid, taps: &[(u32, u32, f64); 4]) -> Option<Climate> {
    let (mut p, mut t, mut sum) = (0.0f64, 0.0f64, 0.0f64);
    for &(row, col, w) in taps {
        if w == 0.0 {
            continue;
        }
        let tc = grid.texel_f32(0, row, col, 0);
        let pm = grid.texel_f32(0, row, col, 1);
        if tc.is_nan() || pm.is_nan() {
            continue;
        }
        t += w * f64::from(tc);
        p += w * f64::from(pm);
        sum += w;
    }
    (sum > 0.0).then(|| Climate {
        precip_mm: (p / sum).max(0.0) as f32,
        temp_c: (t / sum) as f32,
    })
}

/// The baked ages around `age` (`ages_ka` ascending): `(younger, older, older weight)`, clamped
/// at the ends, or `None` past [`CLIMATE_MAX_KA`] (or for a NaN age), where the zonal rule
/// applies.
pub fn climate_bracket(ages_ka: &[f64], age: YearsBp) -> Option<(usize, usize, f64)> {
    let ka = age.0 / 1000.0;
    if ages_ka.is_empty() || ka.is_nan() || ka > CLIMATE_MAX_KA {
        return None;
    }
    let b = bracket(ages_ka, ka);
    Some((b.younger, b.older, b.older_weight))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::formats::DType;
    use crate::worldgen::testkit::dir;
    use serde_json::Value;

    const TABLE: &str = include_str!("../../../../data/hydrology/climate_table.json");

    /// The shipped table, parsed the way the shell does.
    pub(crate) fn shipped_table() -> ClimateTable {
        let v: Value = serde_json::from_str(TABLE).unwrap();
        let points = |key: &str| -> Vec<(f32, f32)> {
            v[key]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| (p[0].as_f64().unwrap() as f32, p[1].as_f64().unwrap() as f32))
                .collect()
        };
        let biome_climate = BIOME_ORDER.map(|b| {
            let row = &v["biome_climate"][format!("{b:?}")];
            Climate {
                precip_mm: row[0].as_f64().unwrap() as f32,
                temp_c: row[1].as_f64().unwrap() as f32,
            }
        });
        ClimateTable {
            pet_mm: points("pet_mm"),
            lake_evaporation_mm: points("lake_evaporation_mm"),
            turc_pike_n: v["turc_pike_n"].as_f64().unwrap() as f32,
            tropical_turc_pike_n: v["tropical_turc_pike_n"].as_f64().unwrap() as f32,
            floodplain_width_channels: v["floodplain_width_channels"].as_f64().unwrap() as f32,
            ice_melt_runoff_mm: v["ice_melt_runoff_mm"].as_f64().unwrap() as f32,
            biome_climate,
        }
    }

    #[test]
    fn ice_runoff_tracks_temperature_and_respects_the_table_cap() {
        let mut table = shipped_table();
        for (temp, expected) in [(-30., 0.), (-10., 0.), (-5., 150.), (0., 300.), (5., 300.)] {
            assert_eq!(table.ice_runoff_mm(temp), expected);
        }
        table.ice_melt_runoff_mm = 80.;
        assert_eq!(table.ice_runoff_mm(-5.), 40.);
    }

    fn c(precip_mm: f32, temp_c: f32) -> Climate {
        Climate { precip_mm, temp_c }
    }

    #[test]
    fn floodplain_evaporation_is_limited_by_rain_slope_and_cell_area() {
        let t = shipped_table();
        let c = Climate {
            precip_mm: 1000.0,
            temp_c: 30.0,
        };
        // 400 m³/s gives a 100 m wide channel; dryness is 0.375, giving 1.40625 m/yr net evaporation.
        let channel = 100.0 * 10_000.0 * 1.40625 / SECONDS_PER_YEAR;
        let loss = |fall, area| f64::from(t.reach_loss_m3s(c, 400.0, 10_000.0, fall, area));
        assert!((loss(10.0, 100e6) - channel).abs() < 1e-6);
        assert!(
            (loss(0.0, 100e6) - channel * (1.0 + f64::from(t.floodplain_width_channels))).abs()
                < 1e-5
        );
        assert!((loss(0.0, 3e6) - 3.0 * channel).abs() < 1e-6);
    }

    #[test]
    fn tropical_land_runoff_is_symmetric_and_increases_with_rainfall() {
        let table = shipped_table();
        let wet = c(1350.0, 25.0); // At P = PET, the runoff fraction is 1 − 2^(-1/n).
        for (lat, exponent) in [(0.0, 6.0_f64), (10.0, 6.0), (16.72, 4.0), (23.44, 2.0)] {
            let expected = 1350.0 * (1.0 - 2.0_f64.powf(-1.0 / exponent));
            for signed_lat in [lat, -lat] {
                assert!(
                    (f64::from(table.land_runoff_mm(wet, signed_lat)) - expected).abs() < 0.001
                );
            }
        }
        assert_eq!(
            table.land_runoff_mm(c(300.0, 10.0), 0.0),
            table.runoff_mm(c(300.0, 10.0))
        );
        let mut previous = 0.0;
        for rain in (0..=2500).step_by(10) {
            let runoff = table.land_runoff_mm(c(rain as f32, 25.0), 0.0);
            assert!(runoff >= previous && runoff <= rain as f32);
            previous = runoff;
        }
    }

    #[test]
    fn channel_aridity_uses_the_unmet_fraction_of_pet() {
        let t = shipped_table();
        assert_eq!(t.channel_net_evaporation_mm(c(0.0, 30.0)), 2750.0);
        assert_eq!(t.channel_net_evaporation_mm(c(1600.0, 30.0)), 600.0);
        assert_eq!(t.channel_net_evaporation_mm(c(2500.0, 30.0)), 0.0);
        assert_eq!(t.channel_net_evaporation_mm(c(0.0, -20.0)), 50.0);
    }

    #[test]
    fn biome_order_is_the_discriminant_order() {
        for (k, b) in BIOME_ORDER.iter().enumerate() {
            assert_eq!(*b as usize, k);
        }
    }

    #[test]
    fn the_shipped_table_turns_climates_into_runoff() {
        let t = shipped_table();
        assert_eq!(t.turc_pike_n, 2.0);
        assert_eq!(t.ice_melt_runoff_mm, 300.0);
        assert_eq!(t.pet_mm.len(), 6);
        assert_eq!(t.biome(BiomeClass::HotDesert), c(60.0, 26.0));
        assert_eq!(t.biome(BiomeClass::Boreal), c(550.0, -2.0));
        let sahara = t.runoff_mm(c(30.0, 28.0));
        let amazon = t.runoff_mm(c(2300.0, 26.0));
        let indus = t.runoff_mm(c(1000.0, 5.0));
        println!("Sahara {sahara} mm, Amazon {amazon} mm, upper Indus {indus} mm");
        assert!((0.0..1.0).contains(&sahara), "{sahara}");
        assert!((1000.0..=1200.0).contains(&amazon), "{amazon}");
        assert!((450.0..=700.0).contains(&indus), "{indus}");
        for temp in [-30.0, -20.0, -3.5, 0.0, 12.7, 26.0, 35.0] {
            let mut last = -1.0f32;
            for p in 0..=6000 {
                let r = t.runoff_mm(c(p as f32, temp));
                assert!(r >= last, "{p} mm at {temp} C: {r} < {last}");
                assert!(r <= p as f32 + 1e-3);
                last = r;
            }
        }
        // Below -20 C PET is 0: everything runs off.
        assert_eq!(t.runoff_mm(c(200.0, -25.0)), 200.0);
        assert_eq!(t.runoff_mm(c(-5.0, 10.0)), 0.0);
        // Net evaporation: E(26) = 1,920 mm, clamped and never negative.
        assert!((t.net_evaporation_mm(c(60.0, 26.0)) - 1860.0).abs() < 1e-3);
        assert_eq!(t.net_evaporation_mm(c(2500.0, 26.0)), 0.0);
        assert_eq!(t.lake_evaporation_at(45.0), 2200.0);
        assert_eq!(t.lake_evaporation_at(-40.0), 50.0);
        assert!((t.pet_at(5.0) - 475.0).abs() < 1e-9);
        // A NaN temperature reads NaN from the table, and gives no runoff or evaporation
        // rather than a panic.
        assert!(t.pet_at(f32::NAN).is_nan());
        assert_eq!(t.runoff_mm(c(500.0, f32::NAN)), 0.0);
        assert_eq!(t.net_evaporation_mm(c(500.0, f32::NAN)), 0.0);
    }

    /// A climate grid filled by `f(row, col) -> (temp, precip)`.
    pub(crate) fn climate_grid(f: impl Fn(u32, u32) -> (f32, f32)) -> Grid {
        let mut data = Vec::new();
        for row in 0..CLIMATE_GRID_ROWS {
            for col in 0..CLIMATE_GRID_COLS {
                let (t, p) = f(row, col);
                data.extend_from_slice(&half::f16::from_f32(t).to_le_bytes());
                data.extend_from_slice(&half::f16::from_f32(p).to_le_bytes());
            }
        }
        Grid {
            kind: GridKind::LatLon,
            dtype: DType::F16,
            channels: 2,
            width: CLIMATE_GRID_COLS,
            height: CLIMATE_GRID_ROWS,
            data,
        }
    }

    #[test]
    fn climate_interpolates_between_baked_ages() {
        let ages = [
            0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 12.0, 21.0, 26.0, 110.0, 120.0,
        ];
        let (y, o, w) = climate_bracket(&ages, YearsBp(8_250.0)).unwrap();
        assert_eq!((ages[y], ages[o]), (8.0, 9.0));
        assert!((w - 0.25).abs() < 1e-12, "{w}");
        assert_eq!(climate_bracket(&ages, YearsBp(130_000.0)), None);
        assert_eq!(climate_bracket(&ages, YearsBp(f64::NAN)), None);
        assert_eq!(
            climate_bracket(&ages, YearsBp(120_000.0)),
            Some((15, 15, 0.0))
        );
        assert_eq!(climate_bracket(&ages, YearsBp(0.0)), Some((0, 0, 0.0)));
        assert_eq!(
            climate_bracket(&[0.0, 10.0], YearsBp(60_000.0)),
            Some((1, 1, 0.0))
        );

        // 8 ka: 10 C, 1,000 mm everywhere; 9 ka: 14 C, 2,000 mm. 8.25 ka blends 0.75 / 0.25.
        let table = shipped_table();
        let zonal = ZonalClimate {
            table: &table,
            sea_level_anomaly_m: 0.0,
        };
        let (young, old) = (
            climate_grid(|_, _| (10.0, 1000.0)),
            climate_grid(|_, _| (14.0, 2000.0)),
        );
        let beyer = BeyerClimate::new([&young, &old], w, zonal);
        let got = beyer.climate(dir(12.3, -71.9), 200.0, 0.0);
        assert!((got.precip_mm - 1250.0).abs() < 1e-3, "{got:?}");
        assert!((got.temp_c - 11.0).abs() < 1e-5, "{got:?}");

        // Today's climate: none until given, then the 0 ka grid's own, whatever the era's.
        let d = dir(12.3, -71.9);
        assert!(!beyer.has_today());
        assert_eq!(beyer.today(d, 200.0, 0.0), None);
        let now = climate_grid(|_, _| (25.0, 400.0));
        let beyer = beyer.with_today(&now);
        assert!(beyer.has_today());
        let today = beyer.today(d, 200.0, 0.0).unwrap();
        assert!((today.precip_mm - 400.0).abs() < 1e-3, "{today:?}");
        assert!((today.temp_c - 25.0).abs() < 1e-5, "{today:?}");
        assert_eq!(beyer.climate(d, 200.0, 0.0), got);
        // The zonal rule has no today.
        assert!(!zonal.has_today());
    }

    #[test]
    fn beyer_is_bilinear_and_falls_back_to_zonal_where_it_has_no_value() {
        let table = shipped_table();
        let zonal = ZonalClimate {
            table: &table,
            sea_level_anomaly_m: 0.0,
        };
        // Precipitation = 10 x column + row, temperature = row: bilinear reproduces both at any
        // point away from the wrap and the poles.
        let g = climate_grid(|r, col| (r as f32, (10 * col + r) as f32));
        let beyer = BeyerClimate::new([&g, &g], 0.0, zonal);
        let (lat, lon) = (12.3, -71.9);
        let got = beyer.climate(dir(lat, lon), 0.0, 0.0);
        let (y, x) = (89.5 - lat, lon + 179.5);
        assert!((f64::from(got.temp_c) - y).abs() < 0.05, "{got:?}");
        assert!(
            (f64::from(got.precip_mm) - (10.0 * x + y)).abs() < 0.5,
            "{got:?}"
        );
        // Across the date line, columns 359 and 0 blend.
        let g = climate_grid(|_, col| (0.0, if col == 0 { 100.0 } else { 0.0 }));
        let beyer = BeyerClimate::new([&g, &g], 0.0, zonal);
        let east = beyer.climate(dir(0.0, 180.0), 0.0, 0.0);
        assert!((east.precip_mm - 50.0).abs() < 1e-3, "{east:?}");

        // A NaN cell: each tap on it takes the zonal value at the node, by its weight.
        let at = (2.0, 10.0); // lat 2: TropicalRainforest within 1,500 km of the coast
        let (row, col) = ((89.5 - at.0) as u32, (at.1 + 179.5) as u32);
        let g = climate_grid(|r, cc| {
            if (r, cc) == (row, col) {
                (f32::NAN, f32::NAN)
            } else {
                (20.0, 100.0)
            }
        });
        let beyer = BeyerClimate::new([&g, &g], 0.0, zonal);
        let d = dir(at.0, at.1);
        let z = zonal.climate(d, 100.0, 50.0);
        assert_eq!(z, table.biome(BiomeClass::TropicalRainforest));
        let got = beyer.climate(d, 100.0, 50.0);
        let taps = climate_taps(at.0, at.1);
        let wn: f64 = taps
            .iter()
            .filter(|&&(r, cc, _)| (r, cc) == (row, col))
            .map(|t| t.2)
            .sum();
        assert!(wn > 0.2, "the hazard: the NaN cell carries weight {wn}");
        let want = 100.0 * (1.0 - wn) + f64::from(z.precip_mm) * wn;
        assert!(
            (f64::from(got.precip_mm) - want).abs() < 0.05,
            "{got:?} vs {want}"
        );
        assert!(got.precip_mm.is_finite() && got.temp_c.is_finite());
    }

    /// M4 Task 4: a region reads today's grid and the era's bracket as they are, bilinear over
    /// the taps that have a value, never the zonal rule; `None` where no tap has one.
    #[test]
    fn region_climate_reads_today_and_the_era_without_the_zonal_rule() {
        use std::sync::Arc;
        let today = climate_grid(|r, col| (r as f32, (10 * col + r) as f32));
        let young = climate_grid(|_, _| (0.0, 100.0));
        let old = climate_grid(|_, _| (10.0, 300.0));
        let rc = RegionClimate {
            today: Arc::new(today),
            bracket: [Arc::new(young), Arc::new(old)],
            older_weight: 0.25,
        };
        let (lat, lon) = (12.3, -71.9);
        let (t, e) = rc.climates(dir(lat, lon));
        let (t, e) = (t.unwrap(), e.unwrap());
        let (y, x) = (89.5 - lat, lon + 179.5);
        assert!((f64::from(t.temp_c) - y).abs() < 0.05, "{t:?}");
        assert!(
            (f64::from(t.precip_mm) - (10.0 * x + y)).abs() < 0.5,
            "{t:?}"
        );
        assert!(
            (e.temp_c - 2.5).abs() < 1e-5 && (e.precip_mm - 150.0).abs() < 1e-3,
            "{e:?}"
        );

        // A no-value cell: at its centre the climate is unknown; halfway to the next row, the
        // valid row alone.
        let (row, col) = (77u32, 108u32);
        let holed = |v: (f32, f32)| {
            climate_grid(move |r, cc| {
                if (r, cc) == (row, col) {
                    (f32::NAN, f32::NAN)
                } else if r == row + 1 {
                    v
                } else {
                    (99.0, 9_999.0)
                }
            })
        };
        let rc = RegionClimate {
            today: Arc::new(holed((5.0, 500.0))),
            bracket: [
                Arc::new(holed((-5.0, 200.0))),
                Arc::new(holed((-7.0, 100.0))),
            ],
            older_weight: 0.5,
        };
        let centre = (89.5 - f64::from(row), f64::from(col) - 179.5);
        // The era has no value there (its sea), so today's is not looked up either (fix round
        // 2): the biome stays today's whatever today's climate is.
        assert_eq!(rc.climates(dir(centre.0, centre.1)), (None, None));
        let (t, e) = rc.climates(dir(centre.0 - 0.5, centre.1));
        let (t, e) = (t.unwrap(), e.unwrap());
        assert!(
            (t.temp_c - 5.0).abs() < 1e-3 && (t.precip_mm - 500.0).abs() < 0.5,
            "{t:?}"
        );
        assert!(
            (e.temp_c + 6.0).abs() < 1e-3 && (e.precip_mm - 150.0).abs() < 0.5,
            "{e:?}"
        );
    }

    thread_local! {
        /// [`nearest_land`] calls on this thread (fix round 2).
        pub(super) static RING_SEARCHES: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    }

    /// db64a41's `climates`: today's ring search ran for every texel over today's sea.
    fn climates_eager(rc: &RegionClimate, dir: RenderDir) -> (Option<Climate>, Option<Climate>) {
        let (lat, lon) = geo_to_latlon(render_to_geo(dir));
        let taps = climate_taps(lat, lon);
        let today = grid_climate(&rc.today, &taps).or_else(|| nearest_land(&rc.today, lat, lon));
        let young = grid_climate(&rc.bracket[0], &taps);
        let w = rc.older_weight;
        let era = if w == 0.0 {
            young
        } else {
            match (young, grid_climate(&rc.bracket[1], &taps)) {
                (Some(y), Some(o)) => Some(Climate {
                    precip_mm: (f64::from(y.precip_mm)
                        + (f64::from(o.precip_mm) - f64::from(y.precip_mm)) * w)
                        as f32,
                    temp_c: (f64::from(y.temp_c) + (f64::from(o.temp_c) - f64::from(y.temp_c)) * w)
                        as f32,
                }),
                _ => None,
            }
        };
        (today, era)
    }

    /// Fix round 2: today's ring search runs only where the era has a climate (an era's sea
    /// keeps today's biome whatever today's climate is), and wherever the era has one the result
    /// is db64a41's.
    #[test]
    fn todays_land_is_searched_only_where_the_era_has_a_climate() {
        use std::sync::Arc;
        // Today: land west of 0° E only. The era: land north of the equator only (an exposed
        // shelf east of 0° E there, the era's sea south of it).
        let today = Arc::new(climate_grid(|_, c| {
            if c < 180 {
                (8.0, 700.0)
            } else {
                (f32::NAN, f32::NAN)
            }
        }));
        let era_grid = |t: f32| {
            Arc::new(climate_grid(move |r, _| {
                if r < 90 {
                    (t, 400.0)
                } else {
                    (f32::NAN, f32::NAN)
                }
            }))
        };
        let rc = RegionClimate {
            today,
            bracket: [era_grid(-4.0), era_grid(-6.0)],
            older_weight: 0.25,
        };
        let (mut shelf, mut sea, mut searched_sea) = (0, 0, 0);
        for lat in (-30..=30).step_by(3) {
            for lon in (-10..=12).map(|k| f64::from(k) * 0.7) {
                let d = dir(f64::from(lat) + 0.3, lon);
                let old = climates_eager(&rc, d);
                RING_SEARCHES.with(|n| n.set(0));
                let new = rc.climates(d);
                let searches = RING_SEARCHES.with(|n| n.get());
                if old.1.is_some() {
                    assert_eq!(new, old, "{lat} {lon}");
                    shelf += usize::from(old.0.is_some() && lon > 1.0);
                } else {
                    assert_eq!(new.1, None);
                    assert_eq!(searches, 0, "searched under the era's sea at {lat} {lon}");
                    sea += 1;
                    searched_sea += usize::from(old.0.is_some() && lon > 1.0);
                }
            }
        }
        // The hazard both ways: shelves that need the search, and sea where it used to run.
        assert!(
            shelf > 10 && sea > 10 && searched_sea > 10,
            "{shelf} {sea} {searched_sea}"
        );
    }

    /// Ruling R4-2: where today's four taps have no value (today's sea, an era's exposed shelf),
    /// today's climate is the mean of the nearest ring of today's land cells, up to
    /// [`TODAY_LAND_RING_CELLS`] cells out; beyond that it is unknown.
    #[test]
    fn todays_sea_reads_the_nearest_ring_of_land() {
        use std::sync::Arc;
        let (row, col) = (35u32, 183u32); // 54.5° N 3.5° E
        let centre = (89.5 - f64::from(row), f64::from(col) - 179.5);
        let sea_with = |land: Vec<((u32, u32), (f32, f32))>| {
            Arc::new(climate_grid(move |r, c| {
                land.iter()
                    .find(|(at, _)| *at == (r, c))
                    .map_or((f32::NAN, f32::NAN), |&(_, v)| v)
            }))
        };
        let era = Arc::new(climate_grid(|_, _| (-3.0, 400.0)));
        let today_at = |today: Arc<Grid>| {
            RegionClimate {
                today,
                bracket: [era.clone(), era.clone()],
                older_weight: 0.0,
            }
            .climates(dir(centre.0, centre.1))
        };
        // One land cell two cells east: its climate; a farther one is not read.
        let (t, e) = today_at(sea_with(vec![
            ((row, col + 2), (6.0, 700.0)),
            ((row, col - 3), (30.0, 50.0)),
        ]));
        assert_eq!(
            t,
            Some(Climate {
                precip_mm: 700.0,
                temp_c: 6.0
            })
        );
        assert_eq!(
            e,
            Some(Climate {
                precip_mm: 400.0,
                temp_c: -3.0
            })
        );
        // Two in the same ring: their mean (and across the date line too).
        let (t, _) = today_at(sea_with(vec![
            ((row + 2, col - 1), (4.0, 600.0)),
            ((row - 2, col + 2), (8.0, 800.0)),
        ]));
        assert_eq!(
            t,
            Some(Climate {
                precip_mm: 700.0,
                temp_c: 6.0
            })
        );
        let rc = RegionClimate {
            today: sea_with(vec![((row, 0), (5.0, 500.0))]),
            bracket: [era.clone(), era.clone()],
            older_weight: 0.0,
        };
        let (t, _) = rc.climates(dir(centre.0, 178.5)); // column 358, two west of column 0
        assert_eq!(
            t,
            Some(Climate {
                precip_mm: 500.0,
                temp_c: 5.0
            })
        );
        // Land 5 cells out is still read; 6 is too far.
        let (t, _) = today_at(sea_with(vec![((row - 5, col + 1), (5.0, 500.0))]));
        assert_eq!(
            t,
            Some(Climate {
                precip_mm: 500.0,
                temp_c: 5.0
            })
        );
        let (t, e) = today_at(sea_with(vec![((row + 6, col), (5.0, 500.0))]));
        assert_eq!(t, None);
        assert!(e.is_some());
    }

    #[test]
    fn zonal_climate_follows_the_biome_rule() {
        let table = shipped_table();
        let zonal = ZonalClimate {
            table: &table,
            sea_level_anomaly_m: 0.0,
        };
        assert!(zonal.needs_coast_km());
        // 20 degrees, 800 km inland: hot desert. Near the coast: monsoon savanna.
        assert_eq!(
            zonal.climate(dir(20.0, 40.0), 300.0, 800.0),
            table.biome(BiomeClass::HotDesert)
        );
        assert_eq!(
            zonal.climate(dir(-20.0, 40.0), 300.0, 100.0),
            table.biome(BiomeClass::MonsoonSavanna)
        );
        assert_eq!(
            zonal.climate(dir(80.0, 0.0), 6000.0, 100.0),
            table.biome(BiomeClass::IceCap)
        );
    }
}
