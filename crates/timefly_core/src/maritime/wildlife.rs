//! Sparse surface encounters. Candidates are fixed to the globe, independent of
//! the camera, the region centre and the number of frames since entering flight.
use crate::geo::{geo_to_latlon, render_to_geo};
use crate::hydrology::EraHydrology;
use crate::spatial::{TileRect, blended_byte, lattice_cells_salted, seed_unit};
use crate::terrain::blended_water;
use crate::worldgen::generate::RegionGrid;
use bevy_math::DVec2;
use std::f64::consts::TAU;

const CELL: f64 = 560.;
const SALT: u32 = 0x0cea_71fe;
pub const RANGE: f64 = 1400.;
pub const CAP: usize = 12;
const CLEARANCE: f64 = 48.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Animal {
    Shark,
    Whale,
    Dolphin,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Encounter {
    pub animal: Animal,
    pub centre: DVec2,
    pub seed: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub position: DVec2,
    pub heading: DVec2,
    pub height: f64,
    pub pitch: f64,
    /// Normalised age of the breath or splash.
    pub spray: Option<f64>,
    pub foam: f64,
}

// Conservative art windows for modern-looking silhouettes, not first fossil dates.
// Latitude and the ice field stand in for ocean temperature.
fn choose(age: f64, latitude: f64, depth: f64, roll: f64) -> Option<Animal> {
    let lat = latitude.abs();
    let mut choices = [Animal::Shark; 3];
    let mut n = 0;
    for (kind, allowed) in [
        (Animal::Shark, age <= 100e6 && lat <= 40. && depth >= 18.),
        (Animal::Whale, age <= 10e6 && lat <= 72. && depth >= 80.),
        (Animal::Dolphin, age <= 5e6 && lat <= 53. && depth >= 10.),
    ] {
        if allowed {
            choices[n] = kind;
            n += 1;
        }
    }
    (n > 0).then(|| choices[((roll * n as f64) as usize).min(n - 1)])
}

fn water(grid: &RegionGrid, p: DVec2) -> Option<f64> {
    let w = blended_water(grid, p.x, p.y);
    if w.level_m.abs() > 0.01
        || w.thickness_m < 10.
        || w.ribbon_m < (crate::hydrology::params::RIBBON_NONE_M / 2.) as f32
        || blended_byte(grid, p.x, p.y, |f, i| f.surface()[i][2]) > 0.01
    {
        return None;
    }
    Some(f64::from(w.thickness_m))
}

/// Keep an extra band beyond draw range for camera movement between scans.
pub fn nearby(grid: &RegionGrid, era: &EraHydrology, camera: DVec2) -> Vec<Encounter> {
    scan(grid, camera, |dir| {
        era.ocean_tap(dir) && era.lake_tap(dir).is_none()
    })
}

fn scan(
    grid: &RegionGrid,
    camera: DVec2,
    ocean: impl Fn(crate::geo::RenderDir) -> bool,
) -> Vec<Encounter> {
    let age = grid.spec.snapshot.0;
    if age > 100e6 {
        return Vec::new();
    }
    let basis = grid.spec.frame().basis();
    let radius = RANGE + 250.;
    let tile = TileRect {
        min_m: (camera - DVec2::splat(radius)).to_array(),
        size_m: 2. * radius,
    };
    let mut encounters = Vec::new();
    for cell in lattice_cells_salted(&basis, tile, CELL, SALT) {
        // Correct for the smaller projected cells near cube corners.
        if seed_unit(cell.seed, 2) > cell.area_m2(CELL) / 1_500_000. {
            continue;
        }
        let Some((x, z)) = basis.dir_to_local(cell.dir) else {
            continue;
        };
        let centre = DVec2::new(x, z);
        if centre.distance_squared(camera) > radius * radius
            || x.abs().max(z.abs()) + CLEARANCE > grid.inner.size_m / 2.
        {
            continue;
        }
        let Some(mut depth) = water(grid, centre) else {
            continue;
        };
        if !ocean(cell.dir) {
            continue;
        }
        // The entire swim loop, including the body length, fits inside this ring.
        for k in 0..8 {
            let (s, c) = (TAU * k as f64 / 8.).sin_cos();
            depth = depth.min(water(grid, centre + DVec2::new(c, s) * CLEARANCE).unwrap_or(0.));
        }
        let (latitude, _) = geo_to_latlon(render_to_geo(cell.dir));
        if let Some(animal) = choose(age, latitude, depth, seed_unit(cell.seed, 3)) {
            encounters.push(Encounter {
                animal,
                centre,
                seed: cell.seed,
            });
        }
    }
    encounters.sort_by(|a, b| {
        a.centre
            .distance_squared(camera)
            .total_cmp(&b.centre.distance_squared(camera))
    });
    encounters.truncate(CAP);
    encounters
}

impl Encounter {
    /// A level swim around a broad circle, with the same horizontal velocity
    /// through takeoff and re-entry. Pitch follows the tangent of the leap.
    pub fn pose(self, elapsed: f64) -> Pose {
        let (speed, period) = match self.animal {
            Animal::Shark => (1.6, 17.),
            Animal::Whale => (2.3, 24.),
            Animal::Dolphin => (6.5, 10.),
        };
        let t = (elapsed + period * seed_unit(self.seed, 4)).rem_euclid(period);
        let a = elapsed * speed / 31. + TAU * seed_unit(self.seed, 5);
        let (s, c) = a.sin_cos();
        let heading = DVec2::new(-s, c);
        let position = self.centre + DVec2::new(c, s) * 31.;
        let mut pose = Pose {
            position,
            heading,
            height: 0.,
            pitch: 0.,
            spray: None,
            foam: 0.,
        };
        match self.animal {
            Animal::Shark => {
                pose.height = 0.08 - 1.05 * (0.5 + 0.5 * (TAU * t / period).cos()).powi(3);
                pose.foam = ((pose.height + 0.38) * 2.).clamp(0., 1.);
            }
            Animal::Whale => {
                pose.height = -1.45 + 1.12 * (TAU * t / period).cos();
                let breath = (t + 0.6).rem_euclid(period);
                pose.spray = (breath < 2.8).then_some(breath / 2.8);
                pose.foam = ((pose.height + 1.) * 1.4).clamp(0., 1.);
            }
            Animal::Dolphin => {
                // Two successive leaps, then a longer dive.
                let dt = (t - 2.).abs() - 1.12;
                let local = if t < 2. { -dt } else { dt };
                pose.height = (1.55 - 4.905 * local * local).max(-3.);
                pose.pitch = (-9.81 * local).atan2(speed);
                let splash = local - 0.49;
                pose.spray = (0.0..0.45).contains(&splash).then_some(splash / 0.45);
                pose.foam = (1. - pose.height.abs() / 1.25).max(0.);
            }
        }
        pose
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wildlife_habitat_and_era_limits() {
        assert_eq!(choose(0., 0., 9., 0.), None);
        assert_eq!(choose(0., -73., 1000., 0.), None);
        assert_eq!(choose(0., 60., 120., 0.), Some(Animal::Whale));
        assert_eq!(choose(0., 12., 12., 0.), Some(Animal::Dolphin));
        assert_eq!(choose(66e6, 20., 300., 0.99), Some(Animal::Shark));
        assert_eq!(choose(150e6, 0., 500., 0.), None);
        assert_eq!(choose(0., 60., 60., 0.), None);
    }
    #[test]
    fn wildlife_motion_is_bounded_and_repeatable() {
        for animal in [Animal::Shark, Animal::Whale, Animal::Dolphin] {
            let e = Encounter {
                animal,
                centre: DVec2::new(231., 429.),
                seed: 589,
            };
            let mut spray = false;
            let mut peak = f64::NEG_INFINITY;
            let mut trough = f64::INFINITY;
            for i in 0..3000 {
                let t = i as f64 / 100.;
                let p = e.pose(t);
                assert_eq!(p.position, e.pose(t).position);
                assert!((p.position.distance(e.centre) - 31.).abs() < 1e-7);
                assert!(p.heading.is_normalized());
                assert!((0.0..=1.).contains(&p.foam));
                if let Some(age) = p.spray {
                    assert!((0.0..1.).contains(&age));
                    spray = true;
                }
                peak = peak.max(p.height);
                trough = trough.min(p.height);
            }
            assert_eq!(spray, animal != Animal::Shark);
            assert!(peak - trough > 0.9);
            if animal == Animal::Dolphin {
                assert!(peak > 1.5 && trough < -2.);
            }
        }
    }

    #[test]
    fn wildlife_requires_open_water() {
        use crate::deep_time::YearsBp;
        use crate::geo::{geo_to_render, latlon_to_geo};
        use crate::worldgen::generate::{Field, RegionSpec};
        use crate::worldgen::{APRON_SIZE_M, REGION_SIZE_M};
        let mut spec = RegionSpec::new(geo_to_render(latlon_to_geo(20., -158.)), YearsBp(0.), 7);
        spec.inner_res = 65;
        spec.apron_res = 65;
        let field = |width| {
            let mut f = Field::dry(65, width, vec![-300.; 65 * 65], vec![[0; 4]; 65 * 65]);
            f.water_level_m_mut().fill(0.);
            f
        };
        let mut grid = RegionGrid {
            spec,
            inner: field(REGION_SIZE_M),
            apron: field(APRON_SIZE_M),
            boulders: vec![],
        };
        let visible = |g: &RegionGrid| scan(g, DVec2::ZERO, |_| true);
        let initial = visible(&grid);
        assert!(!initial.is_empty() && initial.len() <= CAP);
        assert_eq!(initial, visible(&grid));
        assert!(scan(&grid, DVec2::ZERO, |_| false).is_empty());
        grid.inner.water_level_m_mut().fill(10.);
        assert!(visible(&grid).is_empty());
        grid.inner.water_level_m_mut().fill(0.);
        grid.inner.surface_mut().fill([0, 0, 255, 0]);
        assert!(visible(&grid).is_empty());
        grid.inner.surface_mut().fill([0; 4]);
        grid.inner.elevation_m_mut().fill(-3.);
        assert!(visible(&grid).is_empty());
        grid.inner.elevation_m_mut().fill(5.);
        assert!(visible(&grid).is_empty());
    }
}
