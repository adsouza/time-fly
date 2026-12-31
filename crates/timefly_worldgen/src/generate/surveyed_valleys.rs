//! Local measured ground around geysers, Neuschwanstein and four reservoir walls. The global terrain
//! smooths away both the Jugend ridge and the dam valleys. A reservoir can also acquire a
//! different level in the continental lake fit, so its coarse water spills past the wall.
//! Fit the valley and its surveyed water together before laying down the analytic channels.
use bevy_math::DVec2;
use serde::Deserialize;
use std::sync::LazyLock;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::hydrology::lakemap::reservoir_shores;
use timefly_core::region::biome::BiomeClass;
use timefly_core::region::grid::{ECOLOGY_WATER_FADE, NO_WATER_DROP_M, RIVER_NONE, RegionGrid};
use timefly_core::region::ground_feature::GroundFeature;

mod crossings;
const METRES_PER_DEGREE: f64 = 111_195.;

struct Survey {
    centre: [f64; 2],
    step_m: f64,
    samples: &'static [u8],
    /// Entry in the shipped reservoir table. Its fill year dates the modern valley.
    reservoir: Option<u32>,
}

const SURVEYS: [Survey; 5] = [
    Survey {
        centre: [47.55756, 10.74951],
        step_m: 50.,
        samples: include_bytes!("../../../../data/landmarks/sites/jugend-heights.bin"),
        reservoir: None,
    },
    Survey {
        centre: [34.08849, 72.70088],
        step_m: 110.,
        samples: include_bytes!("../../../../data/landmarks/sites/tarbela-valley.bin"),
        reservoir: Some(311),
    },
    Survey {
        centre: [11.21474, 35.09322],
        step_m: 105.,
        samples: include_bytes!("../../../../data/landmarks/sites/renaissance-dam-valley.bin"),
        reservoir: Some(40398),
    },
    Survey {
        centre: [47.95615, -118.9809],
        step_m: 90.,
        samples: include_bytes!("../../../../data/landmarks/sites/coulee-valley.bin"),
        reservoir: Some(105),
    },
    Survey {
        centre: [-16.52157, 28.76225],
        step_m: 80.,
        samples: include_bytes!("../../../../data/landmarks/sites/kariba-valley.bin"),
        reservoir: Some(63),
    },
];

#[derive(Deserialize)]
struct ShoreBands {
    gdw_id: u32,
    tailwater_m: f32,
    bands: Vec<Band>,
}

#[derive(Deserialize)]
struct Band {
    upper: bool,
    half_width_m: f32,
    line: Vec<[f64; 2]>,
}

static SHORE_BANDS: LazyLock<Vec<ShoreBands>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/hydrology/dam-shore-bands.json"
    ))
    .expect("the surveyed dam shore bands decode")
});

/// Within one field cell of a dam, interpolating the high lake tap onto its low dry neighbour
/// puts water through the downstream wall. Offset contours on each side of the mapped shore
/// keep the two surfaces apart at the bank, between terrain samples. They share the CPU and
/// GPU gorge-water lookup; a river centreline still wins at its own channel.
fn shore_records(
    id: u32,
    level: f32,
    centre: DVec2,
    east: DVec2,
    north: DVec2,
) -> Vec<GroundFeature> {
    let Some(site) = SHORE_BANDS.iter().find(|b| b.gdw_id == id) else {
        return vec![];
    };
    let project = |[e, n]: [f64; 2]| (centre + east * e + north * n).as_vec2().to_array();
    let mut records = Vec::new();
    for band in &site.bands {
        let h = if band.upper { level } else { site.tailwater_m };
        for edge in band.line.windows(2) {
            records.push(GroundFeature::gorge_water(
                project(edge[0]),
                project(edge[1]),
                [h, h],
                band.half_width_m,
            ));
        }
    }
    records
}

impl Survey {
    fn side(&self) -> usize {
        (self.samples.len() / 2).isqrt()
    }

    fn half_m(&self) -> f64 {
        self.step_m * (self.side() / 2) as f64
    }

    /// Bilinear surface elevation and weight of 2021 permanent-water samples. Reservoir
    /// files encode a wet cell with the bitwise complement of its integer elevation.
    fn sample(&self, east: f64, north: f64) -> (f64, f64) {
        let side = self.side();
        let coord = |v: f64| ((v + self.half_m()) / self.step_m).clamp(0., (side - 1) as f64);
        let x = coord(east);
        let y = coord(north);
        let i = (x.floor() as usize).min(side - 2);
        let j = (y.floor() as usize).min(side - 2);
        let tx = x - i as f64;
        let ty = y - j as f64;
        let mut surface = 0.;
        let mut water = 0.;
        for (col, wx) in [(i, 1. - tx), (i + 1, tx)] {
            for (row, wy) in [(j, 1. - ty), (j + 1, ty)] {
                let p = (row * side + col) * 2;
                let h = i16::from_le_bytes([self.samples[p], self.samples[p + 1]]);
                let weight = wx * wy;
                surface += weight * f64::from(if h < 0 { !h } else { h });
                if h < 0 {
                    water += weight;
                }
            }
        }
        (surface, water)
    }

    fn fit(&self, grid: &mut RegionGrid, relief_only: bool) {
        let frame = grid.spec.frame();
        let local = |lat, lon| {
            frame
                .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
                .map(|(x, z)| DVec2::new(x, z))
        };
        let [lat, lon] = self.centre;
        let Some(centre) = local(lat, lon) else {
            return;
        };
        let half = grid.inner.size_m * 0.5;
        let reach = self.half_m() * std::f64::consts::SQRT_2;
        if centre.abs().max_element() > half + reach {
            return;
        }
        let lake = self.reservoir.and_then(|id| {
            timefly_core::hydrology::lakemap::shipped_reservoir_lakes()
                .lakes()
                .iter()
                .find(|l| l.gdw_id == id)
        });
        if lake.is_some_and(|l| grid.spec.snapshot.year() < l.fill_year) {
            return;
        }
        let Some(north) = local(lat + 0.001, lon).map(|n| (n - centre).normalize()) else {
            return;
        };
        let east = north.perp();
        let metres_lon = METRES_PER_DEGREE * lat.to_radians().cos();
        let f = &mut grid.inner;
        if let Some(lake) = lake {
            f.ground_features_mut().extend(shore_records(
                lake.gdw_id,
                lake.level_m,
                centre,
                east,
                north,
            ));
        }
        let n = f.res() as usize;
        let step = f.spacing_m();
        let ix = |x: f64| ((x + half) / step).floor().clamp(0., (n - 1) as f64) as usize;
        for row in ix(centre.y - reach)..=ix(centre.y + reach + step) {
            for col in ix(centre.x - reach)..=ix(centre.x + reach + step) {
                let v = DVec2::new(col as f64 * step - half, row as f64 * step - half) - centre;
                let (e, n_m) = (v.dot(east), v.dot(north));
                let edge = self.half_m() - e.abs().max(n_m.abs());
                if edge <= 0. {
                    continue;
                }
                let i = row * n + col;
                if BiomeClass::from_u8(f.surface()[i][0]) == Some(BiomeClass::IceCap) {
                    continue;
                }
                let old = f64::from(f.elevation_m()[i]);
                let old_water = f64::from(f.water_level_m()[i]);
                let t = (edge / (self.half_m() / 4.)).min(1.);
                let w = t * t * (3. - 2. * t);
                let (surface, wet) = self.sample(e, n_m);
                if relief_only {
                    // Geothermal surveys have no lake heights. Keep existing wet taps and
                    // channel masks, moving the dry tap with its ground.
                    if old_water < old {
                        let lift = (surface - old) * w;
                        f.elevation_m_mut()[i] = (old + lift) as f32;
                        f.water_level_m_mut()[i] = (old_water + lift) as f32;
                    }
                    continue;
                }
                let pool = lake.and_then(|l| {
                    reservoir_shores::shore_m(
                        lat + n_m / METRES_PER_DEGREE,
                        lon + e / metres_lon,
                        l.level_m,
                    )
                    .map(|(distance, _)| (f64::from(l.level_m), distance))
                });
                let (height, water) = valley_water(surface, wet, pool);
                f.elevation_m_mut()[i] = (old + (height - old) * w) as f32;
                f.water_level_m_mut()[i] = (old_water + (water - old_water) * w) as f32;
                if w > 0.5 {
                    // The level, valley and river mask move together. Lowering only the
                    // ground reveals the old dry-cell water underneath (Jugend ridge).
                    f.river_mut()[i] = RIVER_NONE;
                    if water > height {
                        f.ecology_mut()[i][ECOLOGY_WATER_FADE] = 0;
                    }
                }
            }
        }
    }
}

/// The mapped reservoir outline owns the upper pool; WorldCover and the DEM supply lower
/// watercourses below the wall. A raised or lowered coarse pool never enters that lower valley.
fn valley_water(surface: f64, wet: f64, pool: Option<(f64, f64)>) -> (f64, f64) {
    if let Some((level, d)) = pool
        && d < 0.
    {
        // Establish a modest basin below the mapped water surface; GLO-30 can predate filling.
        return (surface.min(level - 1. - (-d * 0.06).min(25.)), level);
    }
    if wet >= 0.5 && pool.is_none_or(|(level, _)| surface < level - 12.) {
        return (surface - 3., surface);
    }
    // The water texture treats a level within 32 m below ground as a standing-water tap.
    // Keep actual land fully dry or the shader interpolates these land elevations into the lake.
    (surface, surface - NO_WATER_DROP_M)
}

pub(super) fn grade(grid: &mut RegionGrid) {
    if grid.spec.snapshot.0 <= timefly_core::region::fine_relief::FINE_RELIEF_MAX_YEARS {
        for survey in &SURVEYS {
            survey.fit(grid, false);
        }
        for basin in timefly_core::region::geyser::Basin::ALL {
            Survey {
                centre: basin.centre(),
                step_m: 100.,
                samples: basin.heights(),
                reservoir: None,
            }
            .fit(grid, true);
        }
        for (site, x, z) in timefly_core::region::geyser::sites(grid.spec) {
            if let Some((radius, rise)) = site.mound
                && let Some(h) = grid.inner.height_at(x, z)
            {
                grid.inner.ground_features_mut().push(GroundFeature::knob(
                    [x as f32, z as f32],
                    radius,
                    h + rise,
                ));
            }
        }
        crossings::grade(grid);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn survey_holds_the_castle_above_the_pollat() {
        let s = &SURVEYS[0];
        let castle = s.sample(0., 0.).0;
        assert!((castle - 966.).abs() < 5.);
        assert!(s.sample(150., -50.).0 < castle - 25.);
        assert!(s.sample(0., -700.).0 > castle);
        let (ridge, wet) = s.sample(0., 0.);
        let (ground, water) = valley_water(ridge, wet, None);
        assert_eq!(ground - water, NO_WATER_DROP_M);
    }

    #[test]
    fn basin_relief_preserves_water_and_dates_the_sinter_cone() {
        use timefly_core::deep_time::YearsBp;
        use timefly_core::region::grid::{Field, RegionSpec};
        let mut field = Field::dry(9, 800., vec![2100.; 81], vec![[0; 4]; 81]);
        field.water_level_m_mut()[39] = 2101.;
        let castle = &timefly_core::region::geyser::SITES[1];
        for year in [1800, 2026] {
            let mut grid = RegionGrid {
                spec: RegionSpec::new(
                    geo_to_render(latlon_to_geo(castle.lat, castle.lon)),
                    YearsBp::of_year(year),
                    2,
                ),
                inner: field.clone(),
                apron: field.clone(),
                boulders: Vec::new(),
            };
            grade(&mut grid);
            assert_eq!(grid.inner.water_level_m()[39], 2101.);
            assert_eq!(grid.inner.elevation_m()[39], 2100.);
            let h = grid.inner.elevation_m()[40];
            assert!((2200.0..2260.0).contains(&h));
            assert!(grid.inner.water_level_m()[40] < h - 50.);
            let top = grid
                .ground_features()
                .iter()
                .fold(h, |y, f| f.height(0., 0., y));
            assert_eq!(
                top - h,
                if timefly_core::deep_time::CalendarYear(year) >= castle.from_ce {
                    3.5
                } else {
                    0.
                }
            );
        }
    }

    #[test]
    fn lowering_the_jugend_ridge_keeps_dry_cells_above_their_water() {
        use timefly_core::deep_time::YearsBp;
        use timefly_core::region::grid::{Field, RegionSpec};
        let field = Field::dry(9, 800., vec![1100.; 81], vec![[0; 4]; 81]);
        let [lat, lon] = SURVEYS[0].centre;
        let mut grid = RegionGrid {
            spec: RegionSpec::new(
                geo_to_render(latlon_to_geo(lat, lon)),
                YearsBp::of_year(1991),
                2,
            ),
            inner: field.clone(),
            apron: field,
            boulders: Vec::new(),
        };
        grade(&mut grid);
        let h = grid.inner.elevation_m()[40];
        assert!((h - 966.).abs() < 5.);
        assert!(grid.inner.water_level_m()[40] < h - 50.);
    }

    #[test]
    fn shore_bands_separate_the_two_levels_at_the_wall_between_grid_samples() {
        for (id, upper, lower, bearing) in [
            (311, 467., 340., 49.),
            (40398, 640., 497.2, 109.),
            (105, 384., 293., 155.),
            (63, 483.5, 386., 225.),
        ] {
            let records = shore_records(id, upper, DVec2::ZERO, DVec2::X, DVec2::NEG_Y);
            let a = f32::to_radians(bearing);
            let water = |d: f32| {
                GroundFeature::gorge_water_at(&records, d * a.sin(), -d * a.cos()).map(|s| s.0)
            };
            assert_eq!(water(-100.), Some(lower), "downstream of {id}");
            assert_eq!(water(150.), Some(upper), "upstream of {id}");
        }
    }

    #[test]
    fn lower_indus_remains_below_the_measured_tarbela_banks() {
        let s = &SURVEYS[1];
        for (east, north) in [(-3910_f64, 0_f64), (-3765., 2563.), (-183., -4277.)] {
            assert!(s.half_m() - east.abs().max(north.abs()) > s.half_m() / 4.);
            let (h, wet) = s.sample(east, north);
            assert!(h > 405. && wet == 0.);
        }
        let (h, wet) = s.sample(-1974., -1728.);
        assert!((h - 340.).abs() < 1. && wet > 0.99);
    }

    #[test]
    fn high_reservoir_level_stops_at_the_measured_downstream_valley() {
        let s = &SURVEYS[1];
        let probe = |lat: f64, lon: f64| {
            let (height, wet) = s.sample(
                (lon - s.centre[1]) * METRES_PER_DEGREE * lat.to_radians().cos(),
                (lat - s.centre[0]) * METRES_PER_DEGREE,
            );
            let shore = reservoir_shores::shore_m(lat, lon, 467.).unwrap().0;
            valley_water(height, wet, Some((467., shore)))
        };
        let (bed, pool) = probe(34.09495, 72.69443);
        assert!(bed < pool && pool == 467.);
        let (toe, water) = probe(34.09121, 72.69068);
        assert!(toe < 400. && water < toe);
    }
}
