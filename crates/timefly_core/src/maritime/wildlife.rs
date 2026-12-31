//! Sparse surface encounters. Candidates are fixed to the globe, independent of
//! the camera, the region centre and the number of frames since entering flight.
use crate::deep_time::YearsBp;
use crate::geo::{geo_to_latlon, render_to_geo};
use crate::hydrology::EraHydrology;
use crate::region::grid::RegionGrid;
use crate::shore_walk::{CROCODILIAN, Gait, ShoreWalk, WATER_MONITOR, WalkPose};
use crate::spatial::{TileRect, blended_byte, lattice_cells_salted, seed_unit};
use crate::terrain::{LodSettings, blended_water};
use bevy_math::DVec2;
use std::f64::consts::TAU;

mod crocodilians;
mod monitors;
mod tidal;

const CELL: f64 = 560.;
const SALT: u32 = 0x0cea_71fe;
pub const RANGE: f64 = 1400.;
pub const CAP: usize = 12;
const CLEARANCE: f64 = 48.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Animal {
    Alligator,
    Crocodile,
    /// A lizard as long as a man, of tropical Asia's waters and Bangkok's parks.
    WaterMonitor,
    /// Its African cousin.
    NileMonitor,
    Shark,
    Megalodon,
    Basilosaurus,
    /// A long-necked reptile that flew through the water on four flippers.
    Plesiosaur,
    /// A sea lizard as long as a bus, at the end of the Cretaceous.
    Mosasaur,
    Whale,
    Dolphin,
    Boto,
    SouthAsianDolphin,
}

/// Nothing this module knows swam at the surface before (years BP): the latest Triassic stop.
const OLDEST: f64 = 201e6;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Encounter {
    pub animal: Animal,
    /// Zero for a solitary animal or the leader of a pod.
    pub member: u8,
    pub centre: DVec2,
    pub seed: u32,
    /// How high (m) the bank it lives on is over the ground of the region's grid, which a park's
    /// lakes are finer than ([`crate::landmarks::pools`]).
    pub raised_m: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub position: DVec2,
    pub heading: DVec2,
    pub surface: f64,
    pub height: f64,
    pub pitch: f64,
    /// Normalised age of the breath or splash.
    pub spray: Option<f64>,
    pub foam: f64,
    /// How it walks, for an animal with legs that is on its way ([`Encounter::walk`]).
    pub walk: Option<WalkPose>,
}

// Conservative art windows for modern-looking silhouettes, not first fossil dates.
// Latitude and the ice field stand in for ocean temperature.
fn choose(YearsBp(age): YearsBp, latitude: f64, depth: f64, roll: f64) -> Option<Animal> {
    let lat = latitude.abs();
    let mut choices = [Animal::Shark; 5];
    let mut n = 0;
    for (kind, allowed) in [
        (
            Animal::Megalodon,
            (3.6e6..=20e6).contains(&age) && lat <= 40. && depth >= 50.,
        ),
        (
            Animal::Basilosaurus,
            (34e6..=40e6).contains(&age) && lat <= 35. && depth >= 40.,
        ),
        (
            Animal::Mosasaur,
            (66e6..=90e6).contains(&age) && lat <= 55. && depth >= 30.,
        ),
        (
            Animal::Plesiosaur,
            (66e6..=OLDEST).contains(&age) && lat <= 70. && depth >= 20.,
        ),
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

// Approximate lowland reaches (latitude, longitude). These corridors select
// geography only. The rendered channel decides where the animal can swim.
fn river_kind(YearsBp(age): YearsBp, lat: f64, lon: f64) -> Option<Animal> {
    if age > 12_000. {
        return None;
    }
    type Reach = (Animal, &'static [(f64, f64)]);
    let reaches: &[Reach] = &[
        (
            Animal::Boto,
            &[
                (-4.2, -70.),
                (-3.9, -64.7),
                (-3.2, -60.),
                (-2.4, -54.7),
                (-1.5, -51.),
            ],
        ),
        (
            Animal::Boto,
            &[(5.6, -67.6), (7.6, -66.2), (8.15, -63.55), (8.6, -62.)],
        ),
        (
            Animal::SouthAsianDolphin,
            &[
                (25.3, 83.),
                (25.65, 85.15),
                (25.25, 87.),
                (24.8, 87.95),
                (23.8, 89.75),
                (23.25, 90.65),
            ],
        ),
        (
            Animal::SouthAsianDolphin,
            &[(27.5, 95.), (26.2, 91.75), (26.1, 89.9), (23.8, 89.75)],
        ),
        (
            Animal::SouthAsianDolphin,
            &[
                (32.45, 71.4),
                (30.7, 70.8),
                (29., 70.5),
                (28.4, 69.7),
                (27.7, 68.85),
                (26., 68.4),
                (25.4, 68.3),
            ],
        ),
    ];
    let point = DVec2::new(lat, lon);
    reaches.iter().find_map(|(kind, line)| {
        line.windows(2)
            .any(|pair| {
                let start = DVec2::from(pair[0]);
                let delta = DVec2::from(pair[1]) - start;
                let offset = point - start;
                (offset - delta * (offset.dot(delta) / delta.length_squared()).clamp(0., 1.))
                    .length_squared()
                    < 0.45 * 0.45
            })
            .then_some(*kind)
    })
}

fn channel(grid: &RegionGrid, centre: DVec2) -> bool {
    use super::drawn::{DrawnWater, drawn_water_at};
    (0..=8).all(|i| {
        let (s, c) = (TAU * i as f64 / 8.).sin_cos();
        let p = if i == 8 {
            centre
        } else {
            centre + DVec2::new(c, s) * CLEARANCE
        };
        matches!(drawn_water_at(grid,p),DrawnWater::River{ribbon_m} if ribbon_m >= 5.)
            && blended_water(grid, p.x, p.y).thickness_m >= 2.
            && blended_byte(grid, p.x, p.y, |f, i| f.surface()[i][2]) <= 0.01
    })
}

/// Keep an extra band beyond draw range for camera movement between scans.
pub fn nearby(grid: &RegionGrid, era: &EraHydrology, camera: DVec2) -> Vec<Encounter> {
    scan(grid, camera, |dir| {
        era.ocean_tap(dir) && era.lake_tap(dir).is_none()
    })
}

/// How far around the camera sea animals are sought ahead, so they can be marked from the air
/// (m).
pub const SIGHT_REACH_M: f64 = 12_000.;

/// Every animal whose encounter centre lies in `tile` (its lower edges in, its upper out), each
/// pod member on its own: the animals [`nearby`] gives when the camera comes near them, sought
/// ahead of it in tiles so they can be marked from the air.
pub fn sighted(grid: &RegionGrid, era: &EraHydrology, tile: TileRect) -> Vec<Encounter> {
    let [x0, z0] = tile.min_m;
    let inside =
        |c: DVec2| (x0..x0 + tile.size_m).contains(&c.x) && (z0..z0 + tile.size_m).contains(&c.y);
    leaders(
        grid,
        tile,
        |dir| era.ocean_tap(dir) && era.lake_tap(dir).is_none(),
        inside,
    )
    .into_iter()
    .flat_map(|leader| (0..leader.group_size()).map(move |member| Encounter { member, ..leader }))
    .collect()
}

fn scan(
    grid: &RegionGrid,
    camera: DVec2,
    ocean: impl Fn(crate::geo::RenderDir) -> bool,
) -> Vec<Encounter> {
    let radius = RANGE + 250.;
    let tile = TileRect {
        min_m: (camera - DVec2::splat(radius)).to_array(),
        size_m: 2. * radius,
    };
    let mut encounters = leaders(grid, tile, ocean, |c| {
        c.distance_squared(camera) <= radius * radius
    });
    encounters.sort_by(|a, b| {
        a.centre
            .distance_squared(camera)
            .total_cmp(&b.centre.distance_squared(camera))
    });
    fill_pool(encounters)
}

/// Every pod's leader or lone animal in `tile` whose centre `keep` takes. The lowland river
/// ranges and the crocodilians' are gated at the tile's middle.
fn leaders(
    grid: &RegionGrid,
    tile: TileRect,
    ocean: impl Fn(crate::geo::RenderDir) -> bool,
    keep: impl Fn(DVec2) -> bool,
) -> Vec<Encounter> {
    let age = grid.spec.snapshot.0;
    if age > OLDEST {
        return Vec::new();
    }
    let basis = grid.spec.frame().basis();
    let mut encounters = Vec::new();
    // Pad the lattice query by one cell so jittered centres crossing a tile edge are still
    // discovered by the owning tile (exact ownership is enforced by `keep(centre)`).
    let padded = TileRect {
        min_m: [tile.min_m[0] - CELL, tile.min_m[1] - CELL],
        size_m: tile.size_m + 2.0 * CELL,
    };
    for cell in lattice_cells_salted(&basis, padded, CELL, SALT) {
        // Correct for the smaller projected cells near cube corners; keep open-ocean pods sparse.
        if seed_unit(cell.seed, 2) > cell.area_m2(CELL) / 3_000_000. {
            continue;
        }
        let Some((x, z)) = basis.dir_to_local(cell.dir) else {
            continue;
        };
        // Strongly jitter within the cell so pods never align on a visible ocean grid.
        let jx = (seed_unit(cell.seed, 4) - 0.5) * CELL * 0.84;
        let jz = (seed_unit(cell.seed, 5) - 0.5) * CELL * 0.84;
        let centre = DVec2::new(x + jx, z + jz);
        if !keep(centre) || centre.x.abs().max(centre.y.abs()) + CLEARANCE > grid.inner.size_m / 2.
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
        let (latitude, _) = geo_to_latlon(render_to_geo(basis.local_to_dir(centre.x, centre.y)));
        if let Some(animal) = choose(grid.spec.snapshot, latitude, depth, seed_unit(cell.seed, 3)) {
            encounters.push(Encounter {
                member: 0,
                animal,
                centre,
                seed: cell.seed,
                raised_m: 0.,
            });
        }
    }
    let mid = DVec2::from(tile.min_m) + tile.size_m / 2.;
    let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(mid.x, mid.y)));
    // Skip the denser lattice away from the two lowland ranges.
    if age <= 12_000.
        && ((-5.0..10.).contains(&lat) && (-71.0..-50.).contains(&lon)
            || (22.0..34.).contains(&lat) && (67.0..96.).contains(&lon))
    {
        for cell in lattice_cells_salted(&basis, tile, 280., SALT ^ 0x71de) {
            if seed_unit(cell.seed, 2) > cell.area_m2(280.) / 350_000. {
                continue;
            }
            let (lat, lon) = geo_to_latlon(render_to_geo(cell.dir));
            let Some(animal) = river_kind(grid.spec.snapshot, lat, lon) else {
                continue;
            };
            let Some((x, z)) = basis.dir_to_local(cell.dir) else {
                continue;
            };
            let centre = DVec2::new(x, z);
            if keep(centre)
                && x.abs().max(z.abs()) + CLEARANCE <= grid.inner.size_m / 2.
                && channel(grid, centre)
            {
                encounters.push(Encounter {
                    member: 0,
                    animal,
                    centre,
                    seed: cell.seed,
                    raised_m: 0.,
                });
            }
        }
    }
    crocodilians::scan(grid, tile, &ocean, &keep, &mut encounters);
    monitors::scan(grid, tile, &ocean, &keep, &mut encounters);
    tidal::scan(grid, tile, &ocean, &keep, &mut encounters);
    encounters
}

// Reserve complete groups in distance order. A smaller encounter farther
// away can use any slots that a larger pod would overflow.
fn fill_pool(leaders: Vec<Encounter>) -> Vec<Encounter> {
    let mut pool = Vec::with_capacity(CAP);
    for leader in leaders {
        let count = leader.group_size();
        if pool.len() + usize::from(count) <= CAP {
            pool.extend((0..count).map(|member| Encounter { member, ..leader }));
        }
        if pool.len() == CAP {
            break;
        }
    }
    pool
}

/// A dolphin's height (m) and climb (m/s) at `t` (s) of its `period`: two leaps, thrown as free
/// falls peaking 1.12 s either side of 2 s, a dip between them, and a dive after them that curves
/// down, runs level and curves up into the next pair. Its climb never jumps, so its body, which
/// lies along its way, never does (2026-12-23: it swam its dives snout down).
fn dolphin_track(t: f64, period: f64) -> (f64, f64) {
    const APART: f64 = 1.12;
    /// A leap is a free fall this long (s) either side of its peak: into the water and out of it.
    const FALL: f64 = 0.7;
    /// The dive's curve down, and up again (s).
    const CURVE: f64 = 1.6;
    let edge = 1.55 - 4.905 * FALL * FALL;
    let climb = 9.81 * FALL;
    // From the middle between the leaps, the shorter way round: the track is the same both ways.
    let from = (t - 2.).rem_euclid(period);
    let (from, way) = if from <= period / 2. {
        (from, 1.)
    } else {
        (period - from, -1.)
    };
    let after = from - APART - FALL;
    let (height, rise) = if from < APART - FALL {
        let half = APART - FALL;
        (
            edge - climb * (half * half - from * from) / (2. * half),
            climb * from / half,
        )
    } else if after < 0. {
        let leap = from - APART;
        (1.55 - 4.905 * leap * leap, -9.81 * leap)
    } else {
        let left = (1. - after / CURVE).max(0.);
        (
            edge - climb * CURVE / 3. * (1. - left.powi(3)),
            -climb * left * left,
        )
    };
    (height, way * rise)
}

/// How an animal that walks carries its body.
struct Carriage {
    gait: Gait,
    /// How high (m) its middle is over the ground it lies on, and how much farther it lifts itself to
    /// walk.
    belly_m: f64,
    lifted_m: f64,
}

impl Carriage {
    /// The pose of `e` on its walk ([`Encounter::walking_pose`]).
    fn walking(&self, e: Encounter, walk: &ShoreWalk, t: f64) -> Pose {
        // It has been resting a while, each its own.
        let w = walk.pose(t + 0.8 * self.gait.ashore_s * seed_unit(e.seed, 4));
        let slope = -(w.up.x * w.heading.x + w.up.z * w.heading.y);
        Pose {
            position: w.at,
            heading: w.heading,
            surface: w.feet_m,
            height: self.belly_m
                + self.lifted_m * w.moving * (1. - w.afloat)
                + 0.009 * w.afloat * (TAU * t / 6.).sin(),
            pitch: slope.atan2(w.up.y),
            spray: None,
            foam: 0.,
            walk: Some(w),
        }
    }
}

impl Encounter {
    fn group_size(self) -> u8 {
        match self.animal {
            Animal::Dolphin => 3 + (6. * seed_unit(self.seed, 6)) as u8,
            Animal::Boto | Animal::SouthAsianDolphin => 1 + (3. * seed_unit(self.seed, 6)) as u8,
            _ => 1,
        }
    }

    // Paired lanes behind the leader share its angular speed. Change the
    // jump clock separately so synchronising never moves a swimmer sideways.
    fn formation(self, clock: f64, period: f64) -> (f64, f64, f64) {
        if self.member == 0 {
            return (31., 0., 0.);
        }
        let ocean = self.animal == Animal::Dolphin;
        let row = f64::from(self.member.div_ceil(2));
        let side = if self.member.is_multiple_of(2) {
            1.
        } else {
            -1.
        };
        let jitter = seed_unit(self.seed, 7 + u32::from(self.member));
        let radius = 31. + side * (if ocean { 4. } else { 2.8 } + jitter);
        let lag = (row * 5.4 + jitter) / 31.;
        // Switch timing deep in the dive, two seconds before the next pair
        // of leaps. Once in four cycles the whole ocean pod breaches together.
        let cycle = ((clock + 2.) / period).floor();
        let delay = if !ocean {
            1.6 * f64::from(self.member) + jitter
        } else if cycle.rem_euclid(4.) == 0. {
            0.
        } else {
            0.18 * f64::from(self.member) + 0.09 * jitter
        };
        (radius, lag, delay)
    }

    /// How it goes between the bank and the water it lives by, for an animal that walks
    /// ([`Self::walk`]).
    pub fn gait(self) -> Option<Gait> {
        match self.animal {
            Animal::Alligator | Animal::Crocodile => Some(CROCODILIAN),
            Animal::WaterMonitor | Animal::NileMonitor => Some(WATER_MONITOR),
            _ => None,
        }
    }

    /// The walk of an alligator, a crocodile or a water monitor between the bank and the water it
    /// lives by, round what `clear` says no to; `None` for another animal, or where there is no way.
    pub fn walk(
        self,
        grid: &RegionGrid,
        settings: &LodSettings,
        clear: impl Fn(DVec2) -> bool,
    ) -> Option<ShoreWalk> {
        match self.animal {
            Animal::Alligator | Animal::Crocodile => {
                crocodilians::walk(grid, settings, self.centre, clear)
            }
            Animal::WaterMonitor | Animal::NileMonitor => {
                monitors::walk(self, grid, settings, clear)
            }
            _ => None,
        }
    }

    /// Where it is on its `walk`, `t` seconds after it was first seen, at rest where it lives.
    pub fn walking_pose(self, walk: &ShoreWalk, t: f64) -> Pose {
        let body = match self.animal {
            Animal::WaterMonitor | Animal::NileMonitor => &monitors::BODY,
            _ => &crocodilians::BODY,
        };
        body.walking(self, walk, t)
    }

    pub fn placed_pose(self, grid: &RegionGrid, elapsed: f64) -> Pose {
        let mut p = self.pose(elapsed);
        match self.animal {
            Animal::Alligator | Animal::Crocodile => crocodilians::place(grid, &mut p),
            Animal::WaterMonitor | Animal::NileMonitor => monitors::place(self, grid, &mut p),
            Animal::Boto | Animal::SouthAsianDolphin => {
                p.surface = blended_water(grid, p.position.x, p.position.y)
                    .level_m
                    .into()
            }
            _ => {}
        }
        p
    }

    /// How fast it swims (m/s), and how long one round of its breathing or leaping takes (s).
    fn pace(self) -> (f64, f64) {
        match self.animal {
            Animal::Alligator | Animal::Crocodile | Animal::WaterMonitor | Animal::NileMonitor => {
                (0., 6.)
            }
            Animal::Megalodon => (2.8, 21.),
            Animal::Basilosaurus => (2., 27.),
            Animal::Plesiosaur => (1.7, 46.),
            Animal::Mosasaur => (2.6, 38.),
            Animal::Shark => (1.6, 17.),
            Animal::Whale => (2.3, 24.),
            Animal::Boto | Animal::SouthAsianDolphin => (2.5, 9.),
            Animal::Dolphin => (6.5, 10.),
        }
    }

    /// Whether a whale starts a phrase of its song between two moments (s): once a dive, at the
    /// bottom of it, so that the phrase is over as it comes up to blow.
    pub fn sings(self, before: f64, now: f64) -> bool {
        let (_, period) = self.pace();
        let dives = |elapsed: f64| (elapsed / period + seed_unit(self.seed, 4) - 0.5).floor();
        self.animal == Animal::Whale && dives(now) > dives(before)
    }

    /// A level swim around a broad circle, with the same horizontal velocity
    /// through takeoff and re-entry. Pitch follows the tangent of the leap.
    pub fn pose(self, elapsed: f64) -> Pose {
        let (speed, period) = self.pace();
        let clock = elapsed + period * seed_unit(self.seed, 4);
        let (radius, lag, delay) = self.formation(clock, period);
        let t = (clock - delay).rem_euclid(period);
        let a = elapsed * speed / 31. + TAU * seed_unit(self.seed, 5) - lag;
        let speed = speed * radius / 31.;
        let (s, c) = a.sin_cos();
        let heading = DVec2::new(-s, c);
        let position = self.centre + DVec2::new(c, s) * radius;
        let mut pose = Pose {
            position,
            heading,
            surface: 0.,
            height: 0.,
            pitch: 0.,
            spray: None,
            foam: 0.,
            walk: None,
        };
        match self.animal {
            Animal::Alligator | Animal::Crocodile => {
                pose.position = self.centre;
                pose.height = -0.065 + 0.009 * (TAU * t / period).sin();
            }
            Animal::WaterMonitor | Animal::NileMonitor => {
                pose.position = self.centre;
                pose.height = monitors::BODY.belly_m;
            }
            Animal::Megalodon => {
                pose.height = -1.95 + 1.52 * (TAU * t / period).cos();
                pose.foam = ((pose.height + 1.55) * 0.8).clamp(0., 1.);
            }
            Animal::Basilosaurus => {
                let phase = TAU * t / period;
                pose.height = -1.34 + 1.22 * phase.cos();
                pose.pitch = -0.09 * phase.sin();
                pose.foam = ((pose.height + 0.76) * 1.5).clamp(0., 1.);
            }
            // Both breathe air: up to the surface, then down out of sight.
            Animal::Plesiosaur | Animal::Mosasaur => {
                let phase = TAU * t / period;
                let (up, down) = if self.animal == Animal::Mosasaur {
                    (-0.32, 7.)
                } else {
                    (-0.18, 6.)
                };
                let deep = 0.5 - 0.5 * phase.cos();
                pose.height = up - down * deep;
                let climb = -down * 0.5 * TAU / period * phase.sin();
                pose.pitch = climb.atan2(speed);
                pose.foam = ((pose.height + 1.) * 2.).clamp(0., 1.);
            }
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
            Animal::Boto | Animal::SouthAsianDolphin => {
                let phase = TAU * t / period;
                pose.height = -0.48 + 0.6 * phase.cos();
                pose.pitch = (-0.6 * TAU / period * phase.sin()).atan2(speed);
                pose.foam = ((pose.height + 0.25) * 2.).clamp(0., 1.);
            }
            Animal::Dolphin => {
                // Two successive leaps, then a longer dive.
                let dt = (t - 2.).abs() - 1.12;
                let local = if t < 2. { -dt } else { dt };
                let (height, climb) = dolphin_track(t, period);
                pose.height = height;
                pose.pitch = climb.atan2(speed);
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
        assert_eq!(
            choose(YearsBp(35e6), 20., 100., 0.),
            Some(Animal::Basilosaurus)
        );
        assert_eq!(choose(YearsBp(5e6), 20., 100., 0.), Some(Animal::Megalodon));
        assert_ne!(choose(YearsBp(3e6), 20., 100., 0.), Some(Animal::Megalodon));
        assert_ne!(
            choose(YearsBp(35e6), 20., 12., 0.),
            Some(Animal::Basilosaurus)
        );
        assert_eq!(choose(YearsBp(0.), 0., 9., 0.), None);
        assert_eq!(choose(YearsBp(0.), -73., 1000., 0.), None);
        assert_eq!(choose(YearsBp(0.), 60., 120., 0.), Some(Animal::Whale));
        assert_eq!(choose(YearsBp(0.), 12., 12., 0.), Some(Animal::Dolphin));
        assert_eq!(choose(YearsBp(66e6), 20., 300., 0.99), Some(Animal::Shark));
        let long_necks = Some(Animal::Plesiosaur);
        for ma in [100e6, 150e6, 200e6] {
            assert_eq!(choose(YearsBp(ma), 0., 500., 0.), long_necks);
        }
        assert_eq!(choose(YearsBp(66e6), 20., 300., 0.), Some(Animal::Mosasaur));
        assert_eq!(choose(YearsBp(66e6), 20., 300., 0.5), long_necks);
        assert_ne!(choose(YearsBp(66e6), 20., 20., 0.), Some(Animal::Mosasaur));
        assert_eq!(choose(YearsBp(150e6), 0., 15., 0.), None);
        assert_eq!(choose(YearsBp(250e6), 0., 500., 0.), None);
        assert_ne!(choose(YearsBp(50e6), 0., 500., 0.), long_necks);
        assert_eq!(choose(YearsBp(0.), 60., 60., 0.), None);
    }
    #[test]
    fn wildlife_motion_is_bounded_and_repeatable() {
        for animal in [
            Animal::Shark,
            Animal::Megalodon,
            Animal::Basilosaurus,
            Animal::Plesiosaur,
            Animal::Mosasaur,
            Animal::Whale,
            Animal::Dolphin,
            Animal::Boto,
            Animal::SouthAsianDolphin,
        ] {
            let e = Encounter {
                member: 0,
                animal,
                centre: DVec2::new(231., 429.),
                seed: 589,
                raised_m: 0.,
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
            assert_eq!(spray, matches!(animal, Animal::Whale | Animal::Dolphin));
            assert!(peak - trough > 0.9);
            if animal == Animal::Dolphin {
                assert!(peak > 1.5 && trough < -2.);
            }
        }
    }

    /// A whale starts one phrase each dive, down out of sight, and has 10 s for it before it blows.
    #[test]
    fn a_whale_sings_once_a_dive_before_it_comes_up() {
        for (animal, seed) in [
            (Animal::Whale, 589),
            (Animal::Whale, 7),
            (Animal::Dolphin, 589),
        ] {
            let e = Encounter {
                member: 0,
                animal,
                centre: DVec2::ZERO,
                seed,
                raised_m: 0.,
            };
            let at = |i: u32| f64::from(i) / 60.;
            let starts: Vec<f64> = (1..=60 * 240)
                .filter(|&i| e.sings(at(i - 1), at(i)))
                .map(at)
                .collect();
            if animal != Animal::Whale {
                assert!(starts.is_empty());
                continue;
            }
            assert_eq!(starts.len(), 10);
            for start in starts {
                assert!(e.pose(start).height < -2.5, "at {start}");
                assert!((0..100).all(|k| e.pose(start + 0.1 * f64::from(k)).spray.is_none()));
            }
        }
    }

    /// 2026-12-23: dolphins swam their dives standing on their snouts. Whatever leaps or dives
    /// steeply lies along its way, turns smoothly, and swims level at the bottom.
    #[test]
    fn divers_lie_along_their_way() {
        for animal in [
            Animal::Dolphin,
            Animal::Boto,
            Animal::SouthAsianDolphin,
            Animal::Plesiosaur,
            Animal::Mosasaur,
        ] {
            let e = Encounter {
                member: 0,
                animal,
                centre: DVec2::ZERO,
                seed: 589,
                raised_m: 0.,
            };
            let step = 0.001;
            let mut level = 0;
            for i in 0..50_000 {
                let t = f64::from(i) * step;
                let (a, p, b) = (e.pose(t - step), e.pose(t), e.pose(t + step));
                let along = b.position.distance(a.position);
                let way = (b.height - a.height).atan2(along);
                assert!(
                    (p.pitch - way).abs() < 0.02,
                    "{animal:?} at {t}: {p:?} {way}"
                );
                assert!((b.pitch - p.pitch).abs() < 0.02, "{animal:?} at {t}");
                if animal == Animal::Dolphin && p.height < -3. {
                    assert!(p.pitch.abs() < 0.6, "at {t}: {p:?}");
                    level += usize::from(p.pitch.abs() < 0.05);
                }
            }
            // About a third of a dolphin's time is a level swim.
            if animal == Animal::Dolphin {
                assert!(level > 15_000, "{level}");
            }
        }
    }

    #[test]
    fn wildlife_pods_stay_together_and_inside_clearance() {
        use Animal::*;
        for (animal, lo, hi) in [(Dolphin, 3, 8), (Boto, 1, 3), (SouthAsianDolphin, 1, 3)] {
            let mut sizes = std::collections::BTreeSet::new();
            for seed in 0..64 {
                let leader = Encounter {
                    animal,
                    centre: DVec2::ZERO,
                    seed,
                    member: 0,
                    raised_m: 0.,
                };
                let group = fill_pool(vec![leader]);
                sizes.insert(group.len());
                for t in [0., 7.3, 22.5, 91.] {
                    for (i, e) in group.iter().enumerate() {
                        let p = e.pose(t);
                        assert!(p.position.length() + 2. < CLEARANCE);
                        assert!(p.heading.dot(leader.pose(t).heading) > 0.7);
                        for other in &group[..i] {
                            assert!(p.position.distance(other.pose(t).position) > 3.5);
                        }
                    }
                }
            }
            assert_eq!(sizes, (lo..=hi).collect());
        }
    }

    #[test]
    fn wildlife_pod_timing_and_complete_groups() {
        let leader = Encounter {
            animal: Animal::Dolphin,
            centre: DVec2::ZERO,
            seed: 0,
            member: 0,
            raised_m: 0.,
        };
        let first = (0..200)
            .map(|seed| Encounter { seed, ..leader })
            .find(|e| e.group_size() == 8)
            .unwrap();
        let lone = Encounter {
            animal: Animal::Whale,
            ..leader
        };
        let pool = fill_pool(vec![first, first, lone]);
        assert_eq!(pool.len(), 9);
        assert_eq!(pool[8], lone);
        assert_eq!(pool, fill_pool(vec![first, lone]));
        let start = 40. - 10. * seed_unit(first.seed, 4);
        for peak in [0.88, 3.12] {
            for e in &pool[..8] {
                assert!((e.pose(start + peak).height - 1.55).abs() < 1e-8);
            }
            let heights: Vec<_> = pool[..8]
                .iter()
                .map(|e| e.pose(start + 10. + peak).height)
                .collect();
            assert!(heights[0] > 1.5 && heights[7] < 0.);
        }
        for e in &pool[..8] {
            let before = e.pose(start - 2. - 0.001);
            let after = e.pose(start - 2. + 0.001);
            assert!(before.position.distance(after.position) < 0.02);
            assert_eq!(before.height, after.height);
        }
    }

    #[test]
    fn wildlife_river_ranges_and_banks() {
        use crate::region::grid::encode_river;
        assert_eq!(river_kind(YearsBp(0.), 8.15, -63.55), Some(Animal::Boto));
        for (lat, lon) in [(25.65, 85.15), (24.4, 89.75), (27.7, 68.85)] {
            assert_eq!(
                river_kind(YearsBp(0.), lat, lon),
                Some(Animal::SouthAsianDolphin)
            );
        }
        assert_eq!(river_kind(YearsBp(0.), 30., 31.), None);
        assert_eq!(river_kind(YearsBp(20_000.), -3.2, -60.), None);
        let mut grid = test_grid(-3.2, -60.);
        let river = |g: &RegionGrid| scan(g, DVec2::ZERO, |_| false);
        grid.inner.water_level_m_mut().fill(35.);
        assert!(river(&grid).is_empty());
        grid.inner.river_mut().fill(encode_river(120., 0., 0., 0.));
        let found = river(&grid);
        assert!(!found.is_empty() && found.iter().all(|e| e.animal == Animal::Boto));
        grid.inner.elevation_m_mut().fill(34.);
        assert!(river(&grid).is_empty());
        grid.inner.elevation_m_mut().fill(30.);
        grid.inner.river_mut().fill(encode_river(1., 0., 0., 0.));
        assert!(river(&grid).is_empty());
    }

    fn wetland(lat: f64, lon: f64) -> RegionGrid {
        use crate::region::grid::Field;
        let mut grid = test_grid(lat, lon);
        // Alternating shallow pools and flat banks, 60 metres across.
        let heights = (0..401 * 401)
            .map(|i| if i % 401 % 12 < 6 { 9.4 } else { 10.2 })
            .collect();
        grid.inner = Field::dry(401, 4000., heights, vec![[0; 4]; 401 * 401]);
        grid.spec.inner_res = 401;
        grid.inner.water_level_m_mut().fill(10.);
        grid.apron = grid.inner.clone();
        grid
    }

    #[test]
    fn wildlife_crocodiles_require_a_shore_and_regional_salinity() {
        let mut coast = wetland(25.4, -80.5);
        let coastal = scan(&coast, DVec2::ZERO, |_| true);
        assert!(!coastal.is_empty());
        assert!(coastal.iter().all(|e| e.animal == Animal::Crocodile));
        let inland = wetland(-15., 25.);
        let fresh = scan(&inland, DVec2::ZERO, |_| false);
        // The Zambezi has both.
        for animal in [Animal::Crocodile, Animal::NileMonitor] {
            assert!(fresh.iter().any(|e| e.animal == animal), "{animal:?}");
        }
        let both = |a| matches!(a, Animal::Crocodile | Animal::NileMonitor);
        assert!(fresh.iter().all(|e| both(e.animal)));
        assert!(scan(&inland, DVec2::ZERO, |_| true).is_empty());
        coast.inner.elevation_m_mut().fill(9.4);
        coast.apron = coast.inner.clone();
        assert!(scan(&coast, DVec2::ZERO, |_| true).is_empty());
    }

    /// They leave the open coast's beaches alone.
    #[test]
    fn wildlife_american_alligators_live_in_brackish_marshes() {
        let marsh = wetland(29.7, -92.3);
        let seen = scan(&marsh, DVec2::ZERO, |_| true);
        assert!(!seen.is_empty());
        assert!(seen.iter().all(|e| e.animal == Animal::Alligator));
        assert_eq!(seen, scan(&marsh, DVec2::ZERO, |_| false));
        // The land's own edge, with the sea from it on to the end of the region.
        let mut coast = test_grid(29.7, -92.3);
        for field in [&mut coast.inner, &mut coast.apron] {
            let half = field.size_m as f32 / 2.;
            for row in 0..65 {
                for col in 0..65usize {
                    let x = (col as f32 / 64. * 2. - 1.) * half;
                    field.elevation_m_mut()[row * 65 + col] = (-0.02 * x).clamp(-300., 0.8);
                }
            }
        }
        assert!(
            scan(&coast, DVec2::ZERO, |_| false)
                .iter()
                .any(|e| e.animal == Animal::Alligator)
        );
        assert!(scan(&coast, DVec2::ZERO, |_| true).is_empty());
    }

    #[test]
    fn wildlife_yangtze_alligators_use_both_sides_of_freshwater_banks() {
        let mut grid = wetland(30., 114.);
        grid.spec.snapshot.0 = 129_000.;
        let seen = scan(&grid, DVec2::ZERO, |_| false);
        let mut wet = false;
        let mut dry = false;
        for e in &seen {
            assert_eq!(e.animal, Animal::Alligator);
            let p = e.placed_pose(&grid, 0.);
            let later = e.placed_pose(&grid, 2.);
            assert_eq!(p.position, later.position);
            assert_eq!(p.heading, later.heading);
            assert!(p.spray.is_none() && p.foam == 0.);
            if p.surface == 10. {
                wet = true;
                assert!(p.height < 0. && p.height != later.height);
            } else {
                dry = true;
                assert!(p.height > 0. && p.height == later.height);
            }
        }
        assert!(wet && dry);
        assert!(scan(&grid, DVec2::ZERO, |_| true).is_empty());
        grid.inner.surface_mut().fill([0, 0, 255, 0]);
        assert!(scan(&grid, DVec2::ZERO, |_| false).is_empty());
    }

    fn test_grid(lat: f64, lon: f64) -> RegionGrid {
        use crate::geo::{geo_to_render, latlon_to_geo};
        use crate::region::grid::{Field, RegionSpec};
        use crate::region::{APRON_SIZE_M, REGION_SIZE_M};
        let mut spec = RegionSpec::new(geo_to_render(latlon_to_geo(lat, lon)), YearsBp(0.), 7);
        spec.inner_res = 65;
        spec.apron_res = 65;
        let field = |width| {
            let mut f = Field::dry(65, width, vec![-300.; 65 * 65], vec![[0; 4]; 65 * 65]);
            f.water_level_m_mut().fill(0.);
            f
        };
        RegionGrid {
            spec,
            inner: field(REGION_SIZE_M),
            apron: field(APRON_SIZE_M),
            boulders: vec![],
        }
    }
    #[test]
    fn wildlife_requires_open_water() {
        let mut grid = test_grid(20., -158.);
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

    #[test]
    fn sighted_matches_nearby_and_jits_leaders() {
        let grid = test_grid(35., -70.);
        let tile_m = 2_000.;
        let mut seen_seeds = std::collections::HashSet::new();
        let mut tiled_all = Vec::new();
        for j in -2..2 {
            for i in -2..2 {
                let tile = TileRect {
                    min_m: [f64::from(i) * tile_m, f64::from(j) * tile_m],
                    size_m: tile_m,
                };
                let [x0, z0] = tile.min_m;
                let inside = |c: DVec2| {
                    (x0..x0 + tile.size_m).contains(&c.x) && (z0..z0 + tile.size_m).contains(&c.y)
                };
                for leader in leaders(&grid, tile, |_| true, inside) {
                    assert_eq!(leader.member, 0);
                    assert!(
                        seen_seeds.insert(leader.seed),
                        "duplicate leader across tiles: {leader:?}"
                    );
                    for member in 0..leader.group_size() {
                        tiled_all.push(Encounter { member, ..leader });
                    }
                }
            }
        }
        assert!(!tiled_all.is_empty());
        for camera in [
            DVec2::ZERO,
            DVec2::new(1_500., -1_500.),
            DVec2::new(-2_000., 1_500.),
        ] {
            for e in scan(&grid, camera, |_| true) {
                assert!(
                    tiled_all.contains(&e),
                    "{e:?} near {camera} missing from tiled union"
                );
            }
        }
    }

    /// A dolphin noses up as it leaves the water, over at the top and down as it falls: its pitch
    /// is the way it moves. It splashes as it comes down, and dives deeper after the second leap.
    #[test]
    fn a_dolphin_leaps_twice_along_its_own_arc() {
        let e = Encounter {
            member: 0,
            animal: Animal::Dolphin,
            centre: DVec2::ZERO,
            seed: 589,
            raised_m: 0.,
        };
        let h = 1e-4;
        let (mut tops, mut splashes, mut deepest) = (Vec::new(), 0, f64::INFINITY);
        let mut wet = true;
        for i in 0..10_000 {
            let t = f64::from(i) / 1000.;
            let (a, p, b) = (e.pose(t - h), e.pose(t), e.pose(t + h));
            deepest = deepest.min(p.height);
            let climb = (b.height - a.height) / (2. * h);
            let (up, down) = (p.height - a.height, b.height - p.height);
            if p.height > -2.9 && (up - down).abs() < 1e-6 {
                let run = p.position.distance(b.position) / h;
                assert!(
                    (p.pitch.tan() - climb / run).abs() < 1e-2,
                    "{t}: {}",
                    p.pitch
                );
            }
            if p.height > 1.549 && tops.last().is_none_or(|l| t - l > 0.5) {
                tops.push(t);
            }
            if let Some(s) = p.spray {
                assert!((0. ..=1.).contains(&s) && climb < 0., "{t}: {s}");
                splashes += usize::from(wet);
            }
            wet = p.spray.is_none();
            // Foam where it cuts the surface, none well above or below.
            assert!(
                (p.foam > 0.) == (p.height.abs() < 1.25),
                "{t}: {}",
                p.height
            );
            assert!(p.height.abs() > 1e-3 || p.foam > 0.99);
        }
        assert_eq!((tops.len(), splashes), (2, 2), "{tops:?}");
        // The leaps lie 2.24 s apart, whichever comes first in the ten seconds.
        let gap = tops[1] - tops[0];
        assert!(
            (gap - 2.24).abs() < 0.1 || (gap - 7.76).abs() < 0.1,
            "{gap}"
        );
        assert!((deepest + 4.52).abs() < 0.01, "{deepest}");
    }
}
