//! Find a reachable waterline inside a single encounter tile. The animal
//! stands on the dry side and only its articulated mouth or trunk dips in.
use super::*;
use modern::Animal::{self, Elephant, Zebra};
use timefly_core::terrain::{WaterSample, blended_water};

pub const TRUNK: Vec3 = Vec3::new(2.068, 2.36, 0.);
pub const NECK: Vec3 = horses::NECK.root;
pub const BASE: usize = modern::BASE + modern::ALL.len();

pub struct Site {
    pub at: DVec3,
    pub yaw: f32,
    /// How far (rad) it leans down the bank it stands on.
    pub lean: f32,
    /// How far (rad) its neck or trunk turns from the model's own dip.
    pub angle: f32,
    pub model: usize,
}

/// The steepest bank (rad) an animal goes down to drink: a river's own
/// ([`timefly_core::terrain::river_bank::BANK_SLOPE`]) and a little more.
const MAX_LEAN: f32 = 0.23;
/// How far (m) a foot may stand off the plane of the four.
const FOOT_SLACK_M: f32 = 0.085;

struct Drinker {
    pivot: Vec3,
    reach: f32,
    /// How far (m) past the waterline its mouth comes down.
    past: f64,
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
                past: 0.85,
                stance: [1.19, 0.68, 0.37],
                model: BASE,
            },
            Zebra => Self {
                pivot: NECK,
                reach: zebras::DRINKS_AT_M,
                past: 0.3,
                stance: [0.52, horses::ASTRIDE as f64, 0.06],
                model: BASE + 1,
            },
            _ => unreachable!(),
        }
    }
    // Rotation at which the bottom of the muzzle just breaks the surface, of an animal
    // leaning down its bank.
    fn dip(&self, drop: f32, lean: f32) -> Option<(f32, f64)> {
        let arm = Vec3::X * self.reach - self.pivot;
        let pivot = Quat::from_rotation_z(-lean) * self.pivot;
        let target = -pivot.y - drop - 0.012;
        let turn = (target / arm.length()).asin() - arm.y.atan2(arm.x);
        let angle = turn + lean;
        if !angle.is_finite() || angle.abs() > 0.19 {
            return None;
        }
        let tip = pivot + Quat::from_rotation_z(turn) * arm;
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

pub fn find(
    view: &Land<'_>,
    animal: Animal,
    centre: DVec2,
    trees: &[(DVec2, f64)],
    cleared: impl Fn(f64, f64) -> bool,
) -> Option<Site> {
    let drinker = Drinker::new(animal);
    let water = |p: DVec2| blended_water(view.grid, p.x, p.y);
    let ground = |p: DVec2| drawn_ground_m(view.grid, view.settings, p.x, p.y, 0);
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
                let pos = land - axis * (f64::from(drinker.reach) - drinker.past);
                if dry(pos).is_none() {
                    continue;
                }
                if cleared(pos.x, pos.y)
                    || clearance(pos, axis, modern::BASE + animal as usize, trees) < 1.6
                {
                    continue;
                }
                // The plane its feet stand on: its height at `pos` and its fall a metre.
                let pair = |x: f64| {
                    let mid = pos + axis * x;
                    (ground(mid - axis.perp() * width) + ground(mid + axis.perp() * width)) * 0.5
                };
                let (rear, front) = (pair(-length), pair(length));
                let h = (rear + front) * 0.5;
                let fall = (rear - front) / (2. * length) as f32;
                let lean = fall.atan();
                if !(-0.05..=MAX_LEAN).contains(&lean) {
                    continue;
                }
                let feet_ok = [-length, length].into_iter().all(|x| {
                    [-width, width].into_iter().all(|z| {
                        let foot = pos + axis * x + axis.perp() * z;
                        [-radius, 0., radius].into_iter().all(|r| {
                            let plane = h - fall * (x + r) as f32;
                            dry(foot + axis * r).is_some_and(|y| (y - plane).abs() < FOOT_SLACK_M)
                        })
                    })
                });
                if !feet_ok {
                    continue;
                }
                let level = water(waterward).level_m;
                let Some((angle, reach)) = drinker.dip(h - level, lean) else {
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
                    lean,
                    angle,
                    model: drinker.model,
                });
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::bank;
    #[test]
    fn drinking_reaches_water_from_dry_feet() {
        for river in [false, true] {
            let v = bank(120., 0.025, river);
            for animal in [Elephant, Zebra] {
                let site =
                    find(&v.land(), animal, DVec2::ZERO, &[], |_, _| false).expect("gentle bank");
                let d = Drinker::new(animal);
                let tip =
                    d.pivot + Quat::from_rotation_z(site.angle) * (Vec3::X * d.reach - d.pivot);
                let stands = Quat::from_rotation_y(site.yaw) * Quat::from_rotation_z(-site.lean);
                let world = site.at + (stands * tip).as_dvec3();
                // Its feet stand on the bank it leans down.
                for x in [-d.stance[0], d.stance[0]] {
                    let foot = site.at + (stands * Vec3::X * x as f32).as_dvec3();
                    let ground = drawn_ground_m(&v.grid, &v.settings, foot.x, foot.z, 0);
                    assert!((foot.y - f64::from(ground)).abs() < 0.1);
                }
                assert_eq!(river, site.lean > 0.05, "{}", site.lean);
                let w = blended_water(&v.grid, world.x, world.z);
                assert!(freshwater(w));
                assert!((world.y - f64::from(w.level_m)).abs() < 0.02);
                assert!(site.at.x + d.stance[0] + d.stance[2] < 0.);
                assert!(find(&v.land(), animal, DVec2::ZERO, &[], |_, _| true).is_none());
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
            assert!(find(&v.land(), Elephant, DVec2::ZERO, &[], |_, _| false).is_none());
        }
    }
}
