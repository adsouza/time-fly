//! Find a reachable waterline inside a single encounter tile. The animal
//! stands on the dry side and only its articulated mouth or trunk dips in.
use super::*;
use modern::Animal::{self, Elephant, Zebra};
use timefly_core::terrain::{WaterSample, blended_water};

pub(super) const TRUNK: Vec3 = Vec3::new(2.068, 2.36, 0.);
pub(super) const NECK: Vec3 = Vec3::new(0.576, 1.1, 0.);
pub(super) const BASE: usize = modern::BASE + modern::ALL.len();

pub(super) struct Site {
    pub at: DVec3,
    pub yaw: f32,
    pub angle: f32,
    pub model: usize,
}

struct Drinker {
    pivot: Vec3,
    reach: f32,
    // Half-length and half-width of the stance, followed by foot radius.
    stance: [f64; 3],
    model: usize,
}
impl Drinker {
    fn new(animal: Animal) -> Self {
        match animal {
            Elephant => Self {
                pivot: TRUNK,
                reach: 3.45,
                stance: [1.19, 0.68, 0.37],
                model: BASE,
            },
            Zebra => Self {
                pivot: NECK,
                reach: 1.64,
                stance: [0.669, 0.264, 0.11],
                model: BASE + 1,
            },
            _ => unreachable!(),
        }
    }
    // Rotation at which the bottom of the muzzle just breaks the surface.
    fn dip(&self, drop: f32) -> Option<(f32, f64)> {
        let arm = Vec3::X * self.reach - self.pivot;
        let target = -self.pivot.y - drop - 0.012;
        let angle = (target / arm.length()).asin() - arm.y.atan2(arm.x);
        if !angle.is_finite() || angle.abs() > 0.19 {
            return None;
        }
        let tip = self.pivot + Quat::from_rotation_z(angle) * arm;
        Some((angle, f64::from(tip.x)))
    }
}

fn wet(w: WaterSample) -> bool {
    w.ribbon_m >= 0. && w.thickness_m > 0.
}
fn freshwater(w: WaterSample) -> bool {
    // The sea is the zero-height standing plane. Exclude its tidal margin.
    wet(w) && w.level_m > 0.5
}

pub(super) fn find(
    view: &PlantView,
    animal: Animal,
    centre: DVec2,
    trees: &[(DVec2, f64)],
    cleared: impl Fn(f64, f64) -> bool,
) -> Option<Site> {
    let drinker = Drinker::new(animal);
    let water = |p: DVec2| blended_water(&view.grid, p.x, p.y);
    let ground = |p: DVec2| drawn_ground_m(&view.grid, &view.settings, p.x, p.y, 0);
    let [length, width, radius] = drinker.stance;
    let dry = |p: DVec2| {
        let w = water(p);
        let h = ground(p);
        (w.ribbon_m < 0. || h > w.level_m).then_some(h)
    };
    // Scan both axes for a wet/dry transition. Keep enough room for the
    // longest animal and nearby trees even at the edges of the 64 m tile.
    let mut samples = [[false; 9]; 9];
    for (j, row) in samples.iter_mut().enumerate() {
        for (i, cell) in row.iter_mut().enumerate() {
            let p = centre + DVec2::new(i as f64 - 4., j as f64 - 4.) * 6.;
            *cell = freshwater(water(p));
        }
    }
    for (j, row) in samples.iter().enumerate() {
        for (i, &inside) in row.iter().enumerate() {
            if !inside {
                continue;
            }
            let p = centre + DVec2::new(i as f64 - 4., j as f64 - 4.) * 6.;
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let Some(&other) = samples
                    .get((j as i32 + dz) as usize)
                    .and_then(|r| r.get((i as i32 + dx) as usize))
                else {
                    continue;
                };
                if other {
                    continue;
                }
                let axis = -DVec2::new(dx as f64, dz as f64);
                let mut land = p - axis * 6.;
                let mut waterward = p;
                for _ in 0..10 {
                    let mid = (land + waterward) * 0.5;
                    if wet(water(mid)) {
                        waterward = mid;
                    } else {
                        land = mid;
                    }
                }
                let pos = land
                    - axis
                        * (f64::from(drinker.reach) - if animal == Elephant { 0.85 } else { 0.39 });
                let Some(h) = dry(pos) else { continue };
                if cleared(pos.x, pos.y)
                    || clearance(pos, axis, modern::BASE + animal as usize, trees) < 1.6
                {
                    continue;
                }
                let feet_ok = [-length, length].into_iter().all(|x| {
                    [-width, width].into_iter().all(|z| {
                        let foot = pos + axis * x + axis.perp() * z;
                        [foot, foot + axis * radius, foot - axis * radius]
                            .into_iter()
                            .all(|q| dry(q).is_some_and(|y| (y - h).abs() < 0.085))
                    })
                });
                if !feet_ok {
                    continue;
                }
                let level = water(waterward).level_m;
                let Some((angle, reach)) = drinker.dip(h - level) else {
                    continue;
                };
                let tip = pos + axis * reach;
                let w = water(tip);
                if !freshwater(w) || w.level_m <= ground(tip) || (w.level_m - level).abs() > 0.025 {
                    continue;
                }
                return Some(Site {
                    at: DVec3::new(pos.x, h as f64, pos.y),
                    yaw: (-axis.y).atan2(axis.x) as f32,
                    angle,
                    model: drinker.model,
                });
            }
        }
    }
    None
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use timefly_core::{
        deep_time::YearsBp,
        geo::{geo_to_render, latlon_to_geo},
        terrain::LodSettings,
        worldgen::{
            APRON_SIZE_M, REGION_SIZE_M,
            generate::{Field, RegionGrid, RegionSpec},
            grid::encode_river,
        },
    };
    pub(in crate::plants::dinosaurs) fn bank(level: f32, slope: f32, river: bool) -> PlantView {
        let field = |size: f64| {
            let mut f = Field::dry(257, size, vec![level; 257 * 257], vec![[0; 4]; 257 * 257]);
            for col in 0..257 {
                let x = f.local_of(0, col).0 as f32;
                for row in 0..257 {
                    let i = (row * 257 + col) as usize;
                    f.elevation_m_mut()[i] = level - x * slope;
                    f.water_level_m_mut()[i] = level;
                    if river {
                        f.river_mut()[i] = encode_river(10. - (x - 10.).abs(), 0., 1., x - 10.);
                    }
                }
            }
            f
        };
        let spec = RegionSpec {
            inner_res: 257,
            apron_res: 257,
            ..RegionSpec::new(geo_to_render(latlon_to_geo(-19., 25.)), YearsBp(0.), 1)
        };
        PlantView {
            grid: std::sync::Arc::new(RegionGrid {
                spec,
                inner: field(REGION_SIZE_M),
                apron: field(APRON_SIZE_M),
                boulders: Vec::new(),
            }),
            settings: LodSettings::region(),
            camera_local_m: DVec3::ZERO,
            heading: DVec2::Y,
        }
    }
    #[test]
    fn drinking_reaches_water_from_dry_feet() {
        for river in [false, true] {
            let v = bank(120., 0.025, river);
            for animal in [Elephant, Zebra] {
                let site = find(&v, animal, DVec2::ZERO, &[], |_, _| false).expect("gentle bank");
                let d = Drinker::new(animal);
                let tip =
                    d.pivot + Quat::from_rotation_z(site.angle) * (Vec3::X * d.reach - d.pivot);
                let world = site.at + (Quat::from_rotation_y(site.yaw) * tip).as_dvec3();
                let w = blended_water(&v.grid, world.x, world.z);
                assert!(freshwater(w));
                assert!((world.y - f64::from(w.level_m)).abs() < 0.02);
                assert!(site.at.x + d.stance[0] + d.stance[2] < 0.);
                assert!(find(&v, animal, DVec2::ZERO, &[], |_, _| true).is_none());
            }
        }
    }
    #[test]
    fn drinking_avoids_sea_cliffs_and_dry_land() {
        for v in [
            bank(0., 0.02, false),
            bank(100., 0.4, false),
            bank(100., 0., false),
        ] {
            assert!(find(&v, Elephant, DVec2::ZERO, &[], |_, _| false).is_none());
        }
    }
}
