//! What the fly and its chase camera collide with low down (M4 design §5.5, plan Task 11):
//! trunks and boulders, as simple shapes in region-local f64 metres.
//!
//! - A **trunk** is an upright [`Obstacle::Capsule`] from its base up its height. Its contact
//!   pushes out horizontally only (the brief's "horizontal for capsules"), so it is treated as
//!   the upright cylinder of its radius over its height: a sphere whose centre lies within the
//!   trunk's height and nearer its axis than the two radii is inside. Above the trunk's top is
//!   the crown, which has no collider.
//! - A **boulder** is an [`Obstacle::Sphere`].
//!
//! [`Obstacle::contact`] gives the push-out of a sphere (the fly's, [`Obstacle::contact`]'s
//! `radius_m`); [`sweep_share`] the first touch of a sphere moving along a segment (the chase
//! camera's spring arm); [`clear_height_m`] how high a sphere must rise to be clear of them all
//! (placement after a change).

use bevy_math::{DVec3, Vec3Swizzles};

/// An obstacle: a trunk or a boulder (module docs).
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Obstacle {
    /// A trunk standing on `base_m`, `height_m` tall and `radius_m` round.
    Capsule {
        base_m: DVec3,
        height_m: f32,
        radius_m: f32,
    },
    /// A boulder.
    Sphere { centre_m: DVec3, radius_m: f32 },
}

/// A sphere's overlap with an obstacle: the unit direction that pushes it out (horizontal for a
/// trunk) and how far (m).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Contact {
    pub normal: DVec3,
    pub depth_m: f64,
}

/// A push-out lands this far (m) past touching, so f64 rounding never leaves the sphere a hair
/// inside.
pub const CONTACT_SLOP_M: f64 = 1e-6;

impl Obstacle {
    /// Its horizontal position (m).
    pub fn xz(&self) -> bevy_math::DVec2 {
        match *self {
            Obstacle::Capsule { base_m, .. } => base_m.xz(),
            Obstacle::Sphere { centre_m, .. } => centre_m.xz(),
        }
    }

    /// The height of its top (m).
    pub fn top_m(&self) -> f64 {
        match *self {
            Obstacle::Capsule {
                base_m, height_m, ..
            } => base_m.y + f64::from(height_m),
            Obstacle::Sphere { centre_m, radius_m } => centre_m.y + f64::from(radius_m),
        }
    }

    /// Whether a sphere of `radius_m` at `p` overlaps it (by more than [`CONTACT_SLOP_M`]).
    pub fn holds(&self, p: DVec3, radius_m: f64) -> bool {
        self.contact(p, radius_m)
            .is_some_and(|c| c.depth_m > CONTACT_SLOP_M)
    }

    /// The push-out of a sphere of `radius_m` at `p`, or `None` when it is clear (touching
    /// counts as clear). A sphere exactly on a trunk's axis or a boulder's centre is pushed
    /// along `+x` (a trunk) or `+y` (a boulder).
    pub fn contact(&self, p: DVec3, radius_m: f64) -> Option<Contact> {
        match *self {
            Obstacle::Capsule {
                base_m,
                height_m,
                radius_m: r,
            } => {
                if p.y < base_m.y || p.y > base_m.y + f64::from(height_m) {
                    return None;
                }
                let d = DVec3::new(p.x - base_m.x, 0.0, p.z - base_m.z);
                let reach = f64::from(r) + radius_m;
                let dist = d.length();
                (dist < reach).then(|| Contact {
                    normal: d.try_normalize().unwrap_or(DVec3::X),
                    depth_m: reach - dist,
                })
            }
            Obstacle::Sphere {
                centre_m,
                radius_m: r,
            } => {
                let d = p - centre_m;
                let reach = f64::from(r) + radius_m;
                let dist = d.length();
                (dist < reach).then(|| Contact {
                    normal: d.try_normalize().unwrap_or(DVec3::Y),
                    depth_m: reach - dist,
                })
            }
        }
    }

    /// The first share `t` in `[0, 1]` of the segment `from → to` at which a sphere of
    /// `radius_m` moving along it touches this obstacle, or `None` if it never does (or starts
    /// inside it).
    pub fn sweep(&self, from: DVec3, to: DVec3, radius_m: f64) -> Option<f64> {
        if self.holds(from, radius_m) {
            return None;
        }
        let d = to - from;
        match *self {
            Obstacle::Capsule {
                base_m,
                height_m,
                radius_m: r,
            } => {
                let (lo, hi) = (base_m.y, base_m.y + f64::from(height_m));
                let reach = f64::from(r) + radius_m;
                let o = DVec3::new(from.x - base_m.x, 0.0, from.z - base_m.z);
                let dh = DVec3::new(d.x, 0.0, d.z);
                let within = |t: f64| {
                    let p = o + dh * t;
                    p.length_squared() <= reach * reach + 1e-12
                };
                let mut best: Option<f64> = None;
                // The side, where the height is within the trunk's.
                if let Some(t) = first_root(dh.length_squared(), 2.0 * o.dot(dh), {
                    o.length_squared() - reach * reach
                }) {
                    let y = from.y + d.y * t;
                    if (lo..=hi).contains(&y) {
                        best = Some(t);
                    }
                }
                // The top and the foot, where the horizontal distance is within the reach.
                if d.y != 0.0 {
                    for face in [lo, hi] {
                        let t = (face - from.y) / d.y;
                        if (0.0..=1.0).contains(&t) && within(t) {
                            best = Some(best.map_or(t, |b: f64| b.min(t)));
                        }
                    }
                }
                best
            }
            Obstacle::Sphere {
                centre_m,
                radius_m: r,
            } => {
                let reach = f64::from(r) + radius_m;
                let o = from - centre_m;
                first_root(d.length_squared(), 2.0 * o.dot(d), {
                    o.length_squared() - reach * reach
                })
            }
        }
    }
}

/// The smaller root of `a t² + b t + c = 0` within `[0, 1]`, when the quadratic starts
/// positive (outside) and the segment enters.
fn first_root(a: f64, b: f64, c: f64) -> Option<f64> {
    if a <= 0.0 || c < 0.0 {
        return None;
    }
    let disc = b * b - 4.0 * a * c;
    if disc < 0.0 {
        return None;
    }
    let t = (-b - disc.sqrt()) / (2.0 * a);
    (0.0..=1.0).contains(&t).then_some(t)
}

/// The share of the segment `from → to` a sphere of `radius_m` can move along before it first
/// touches any of `obstacles` (1 when it never does). Obstacles holding `from` are passed over.
pub fn sweep_share(from: DVec3, to: DVec3, radius_m: f64, obstacles: &[Obstacle]) -> f64 {
    obstacles
        .iter()
        .filter_map(|o| o.sweep(from, to, radius_m))
        .fold(1.0, f64::min)
}

/// The lowest height at or above `p.y` at which a sphere of `radius_m` over `p`'s `(x, z)` is
/// clear of every obstacle: each obstacle it overlaps lifts it to just over its top, until none
/// does.
pub fn clear_height_m(p: DVec3, radius_m: f64, obstacles: &[Obstacle]) -> f64 {
    let mut y = p.y;
    // Each pass clears at least the highest overlapping obstacle, so this ends.
    for _ in 0..=obstacles.len() {
        let at = DVec3::new(p.x, y, p.z);
        let lift = obstacles
            .iter()
            .filter(|o| o.holds(at, radius_m))
            .map(|o| match *o {
                Obstacle::Capsule { .. } => o.top_m() + 2.0 * CONTACT_SLOP_M,
                Obstacle::Sphere {
                    centre_m,
                    radius_m: r,
                } => {
                    // Over the sphere where it stands: its height at that horizontal distance.
                    let reach = f64::from(r) + radius_m;
                    let h2 = (at.xz() - centre_m.xz()).length_squared();
                    centre_m.y + (reach * reach - h2).max(0.0).sqrt() + 2.0 * CONTACT_SLOP_M
                }
            })
            .fold(f64::NEG_INFINITY, f64::max);
        if !lift.is_finite() {
            return y;
        }
        y = y.max(lift);
    }
    y
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trunk() -> Obstacle {
        Obstacle::Capsule {
            base_m: DVec3::new(0.0, 100.0, 0.0),
            height_m: 10.0,
            radius_m: 0.3,
        }
    }

    fn rock() -> Obstacle {
        Obstacle::Sphere {
            centre_m: DVec3::new(5.0, 100.0, 0.0),
            radius_m: 1.0,
        }
    }

    #[test]
    fn a_trunk_pushes_out_horizontally_within_its_height() {
        let c = trunk()
            .contact(DVec3::new(0.3, 102.0, 0.0), 0.1)
            .expect("inside");
        assert_eq!(c.normal, DVec3::X);
        assert!((c.depth_m - 0.1).abs() < 1e-6);
        // Touching is clear; above the top (the crown) and below the base nothing.
        assert!(
            trunk()
                .contact(DVec3::new(0.401, 102.0, 0.0), 0.1)
                .is_none()
        );
        assert!(trunk().contact(DVec3::new(0.0, 110.5, 0.0), 0.1).is_none());
        assert!(trunk().contact(DVec3::new(0.0, 99.0, 0.0), 0.1).is_none());
        // On the axis: pushed along +x.
        let axis = trunk().contact(DVec3::new(0.0, 105.0, 0.0), 0.1).unwrap();
        assert_eq!(axis.normal, DVec3::X);
    }

    #[test]
    fn a_boulder_pushes_out_along_its_radius() {
        let c = rock().contact(DVec3::new(5.0, 101.0, 0.0), 0.1).unwrap();
        assert_eq!(c.normal, DVec3::Y);
        assert!((c.depth_m - 0.1).abs() < 1e-6);
        assert!(rock().contact(DVec3::new(5.0, 101.2, 0.0), 0.1).is_none());
    }

    #[test]
    fn a_sweep_stops_at_the_first_touch() {
        // Straight at the trunk along -x from 2 m out: touches at 2 − 0.35 = 1.65 m of 4.
        let from = DVec3::new(2.0, 105.0, 0.0);
        let to = DVec3::new(-2.0, 105.0, 0.0);
        let t = trunk().sweep(from, to, 0.05).unwrap();
        assert!((t - 1.65 / 4.0).abs() < 1e-6, "{t}");
        // Passing beside it misses.
        let beside = DVec3::new(2.0, 105.0, 0.5);
        assert!(
            trunk()
                .sweep(beside, DVec3::new(-2.0, 105.0, 0.5), 0.05)
                .is_none()
        );
        // Down onto its top.
        let t = trunk()
            .sweep(
                DVec3::new(0.1, 112.0, 0.0),
                DVec3::new(0.1, 108.0, 0.0),
                0.05,
            )
            .unwrap();
        assert!((t - 0.5).abs() < 1e-6, "{t}");
        // The boulder, head on from 3 m.
        let t = rock()
            .sweep(
                DVec3::new(8.0, 100.0, 0.0),
                DVec3::new(5.0, 100.0, 0.0),
                0.05,
            )
            .unwrap();
        assert!((t - (3.0 - 1.05) / 3.0).abs() < 1e-6, "{t}");
        assert_eq!(
            sweep_share(from, to, 0.05, &[rock(), trunk()]),
            trunk().sweep(from, to, 0.05).unwrap()
        );
        assert_eq!(
            sweep_share(beside, beside + DVec3::X, 0.05, &[trunk()]),
            1.0
        );
    }

    #[test]
    fn clear_height_lifts_over_every_obstacle_it_meets() {
        let p = DVec3::new(0.2, 101.0, 0.0);
        let y = clear_height_m(p, 0.1, &[trunk()]);
        assert!(y > 110.0 && y < 110.001, "{y}");
        assert!(!trunk().holds(DVec3::new(p.x, y, p.z), 0.1));
        // Already clear: unchanged.
        assert_eq!(
            clear_height_m(DVec3::new(3.0, 101.0, 0.0), 0.1, &[trunk()]),
            101.0
        );
        // A boulder on top of the trunk's height: lifted over both.
        let stacked = Obstacle::Sphere {
            centre_m: DVec3::new(0.2, 110.5, 0.0),
            radius_m: 0.5,
        };
        let y = clear_height_m(p, 0.1, &[trunk(), stacked]);
        assert!(y >= 111.1 - 1e-9, "{y}");
    }
}
