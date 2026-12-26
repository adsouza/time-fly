//! Buddhas as tall as houses, carved from the solid: seated cross-legged, seated with both feet on
//! the ground, and standing. Each is a shape one unit high that looks along `+z`, its foot at the
//! origin.
use super::*;
use crate::sculpt::{carve, egg, limb, melt};

/// How a figure holds itself.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Pose {
    /// Cross-legged, his hands in his lap.
    Crossed,
    /// On a throne with both feet down, as the Buddha to come sits.
    Feet,
    /// Standing in a long robe.
    Standing,
    /// Standing with one arm raised and his feet apart, a guard.
    Guard,
}

/// The colours of a figure's skin, robe, hair and the folds of the robe.
#[derive(Clone, Copy)]
pub(super) struct Paint {
    pub skin: Colour,
    pub robe: Colour,
    pub hair: Colour,
    pub fold: Colour,
}

impl Paint {
    pub(super) fn stone(c: Colour) -> Self {
        let dark = c.map(|v| (0.86 * v as f32) as u8);
        Paint {
            skin: c,
            robe: c,
            hair: dark,
            fold: dark,
        }
    }
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// The head: its middle at `c`, `r` half its height. A fly can see the ears from anywhere.
fn head(p: Vec3, c: Vec3, r: f32) -> f32 {
    let q = v(p.x.abs(), p.y, p.z) - c;
    let mut d = egg(q, Vec3::ZERO, v(0.78, 1., 0.84) * r);
    // The bump of wisdom, the brow, the nose, the lips and the chin.
    d = melt(
        d,
        egg(q, v(0., 1., -0.1) * r, v(0.42, 0.36, 0.42) * r),
        0.25 * r,
    );
    d = melt(
        d,
        egg(q, v(0., 0.18, 0.72) * r, v(0.5, 0.1, 0.14) * r),
        0.1 * r,
    );
    d = melt(
        d,
        egg(q, v(0., -0.08, 0.84) * r, v(0.12, 0.26, 0.16) * r),
        0.08 * r,
    );
    d = melt(
        d,
        egg(q, v(0., -0.42, 0.76) * r, v(0.24, 0.07, 0.12) * r),
        0.05 * r,
    );
    d = melt(
        d,
        egg(q, v(0., -0.72, 0.58) * r, v(0.3, 0.2, 0.22) * r),
        0.12 * r,
    );
    // Eyes half shut.
    d = carve(
        d,
        egg(q, v(0.3, -0.02, 0.86) * r, v(0.2, 0.07, 0.12) * r),
        0.06 * r,
    );
    d.min(egg(q, v(0.84, -0.25, -0.04) * r, v(0.1, 0.52, 0.18) * r))
}

/// Ridges of cloth that hang in loops from the shoulders.
fn folds(p: Vec3, by: f32) -> f32 {
    0.6 * by * (78. * (p.y + 0.9 * p.x * p.x)).sin().max(-0.2)
}

/// How far `p` is from the figure, below 0 inside it.
pub(super) fn figure(pose: Pose, p: Vec3) -> f32 {
    let q = v(p.x.abs(), p.y, p.z);
    match pose {
        Pose::Crossed => {
            let mut d = egg(q, v(0., 0.42, -0.02), v(0.235, 0.33, 0.165));
            d = melt(
                d,
                limb(q, v(0., 0.63, -0.02), v(0.235, 0.6, -0.02), [0.1, 0.085]),
                0.1,
            );
            d = melt(
                d,
                limb(q, v(0.28, 0.58, -0.02), v(0.34, 0.3, 0.06), [0.082, 0.07]),
                0.05,
            );
            d = melt(
                d,
                limb(q, v(0.34, 0.3, 0.06), v(0.05, 0.215, 0.26), [0.068, 0.05]),
                0.04,
            );
            // Knees wide, shins across, and the cloth between them.
            d = melt(
                d,
                limb(q, v(0.12, 0.1, 0.04), v(0.42, 0.095, 0.14), [0.13, 0.095]),
                0.05,
            );
            d = melt(
                d,
                limb(q, v(0.42, 0.09, 0.15), v(0., 0.09, 0.3), [0.088, 0.075]),
                0.05,
            );
            d = melt(
                d,
                limb(q, v(0., 0.7, 0.), v(0., 0.76, 0.), [0.075, 0.07]),
                0.04,
            );
            d += folds(p, 0.006) * eased(0.74, 0.66, p.y);
            d.min(head(p, v(0., 0.865, 0.025), 0.107))
        }
        Pose::Feet => {
            let mut d = egg(q, v(0., 0.56, -0.02), v(0.17, 0.24, 0.125));
            d = melt(
                d,
                limb(q, v(0., 0.72, -0.02), v(0.165, 0.7, -0.02), [0.075, 0.062]),
                0.07,
            );
            d = melt(
                d,
                limb(q, v(0.2, 0.68, -0.02), v(0.235, 0.48, 0.06), [0.06, 0.05]),
                0.04,
            );
            d = melt(
                d,
                limb(q, v(0.235, 0.48, 0.06), v(0.16, 0.42, 0.24), [0.048, 0.036]),
                0.03,
            );
            // Thighs forward, shins down, feet on a lotus.
            d = melt(
                d,
                limb(q, v(0.09, 0.36, 0.), v(0.13, 0.355, 0.27), [0.1, 0.082]),
                0.05,
            );
            d = melt(
                d,
                limb(q, v(0.13, 0.34, 0.28), v(0.105, 0.05, 0.25), [0.078, 0.055]),
                0.03,
            );
            d = melt(
                d,
                limb(
                    q,
                    v(0.105, 0.03, 0.25),
                    v(0.115, 0.022, 0.36),
                    [0.035, 0.026],
                ),
                0.02,
            );
            // The robe's hem hangs between the shins.
            d = melt(d, egg(q, v(0., 0.22, 0.2), v(0.15, 0.17, 0.07)), 0.05);
            d = melt(
                d,
                limb(q, v(0., 0.77, 0.), v(0., 0.82, 0.), [0.05, 0.047]),
                0.03,
            );
            d += folds(p, 0.004) * eased(0.82, 0.74, p.y);
            d.min(head(p, v(0., 0.9, 0.018), 0.077))
        }
        Pose::Standing => {
            let mut d = limb(q, v(0., 0.1, 0.), v(0., 0.55, 0.), [0.105, 0.1]);
            d = melt(d, egg(q, v(0., 0.66, -0.005), v(0.115, 0.17, 0.082)), 0.06);
            d = melt(
                d,
                limb(q, v(0., 0.775, 0.), v(0.105, 0.765, 0.), [0.055, 0.045]),
                0.05,
            );
            d = melt(
                d,
                limb(q, v(0.13, 0.75, 0.), v(0.155, 0.6, 0.01), [0.042, 0.036]),
                0.03,
            );
            d = melt(
                d,
                limb(q, v(0.155, 0.6, 0.01), v(0.04, 0.64, 0.11), [0.034, 0.026]),
                0.02,
            );
            d = melt(d, egg(q, v(0.05, 0.02, 0.06), v(0.05, 0.03, 0.09)), 0.03);
            d = melt(
                d,
                limb(q, v(0., 0.82, 0.), v(0., 0.86, 0.), [0.034, 0.032]),
                0.02,
            );
            d += folds(p, 0.003) * eased(0.84, 0.78, p.y);
            d.max(-p.y).min(head(p, v(0., 0.925, 0.01), 0.058))
        }
        Pose::Guard => {
            let mut d = egg(q, v(0., 0.64, -0.005), v(0.14, 0.18, 0.09));
            d = melt(
                d,
                limb(q, v(0.06, 0.5, 0.), v(0.12, 0.04, 0.02), [0.09, 0.055]),
                0.05,
            );
            d = melt(d, egg(q, v(0.13, 0.02, 0.07), v(0.055, 0.03, 0.1)), 0.03);
            d = melt(
                d,
                limb(q, v(0., 0.78, 0.), v(0.14, 0.77, 0.), [0.06, 0.055]),
                0.05,
            );
            let (elbow, hand) = if p.x > 0. {
                (v(0.27, 0.8, 0.04), v(0.24, 0.98, 0.09))
            } else {
                (v(0.25, 0.62, 0.02), v(0.13, 0.52, 0.07))
            };
            d = melt(d, limb(q, v(0.15, 0.76, 0.), elbow, [0.05, 0.042]), 0.03);
            d = melt(d, limb(q, elbow, hand, [0.04, 0.034]), 0.02);
            // The belt, and a skirt that flies out.
            d = melt(d, egg(q, v(0., 0.47, 0.), v(0.14, 0.08, 0.1)), 0.04);
            d.max(-p.y).min(head(p, v(0., 0.925, 0.015), 0.064))
        }
    }
}

/// The part of a figure that is skin, hair or robe.
fn part(pose: Pose, paint: Paint, p: Vec3, n: Vec3) -> Colour {
    let (neck, hair) = match pose {
        Pose::Crossed => (0.735, 0.93),
        Pose::Feet => (0.8, 0.945),
        _ => (0.845, 0.955),
    };
    let front = p.z > 0.;
    if p.y > neck {
        let r = 1. - neck;
        return if p.y > hair || (p.z < -0.05 * r && p.y > neck + 0.4 * r) {
            paint.hair
        } else {
            paint.skin
        };
    }
    // Bare: the chest between the robe's edges, and the hands.
    let chest = front && p.y > neck - 0.17 && p.x.abs() < 0.9 * (p.y - neck + 0.17);
    let hands = pose == Pose::Crossed && p.z > 0.2 && p.y > 0.16 && p.x.abs() < 0.11;
    let feet = pose != Pose::Crossed && p.y < 0.05 && p.z > 0.05;
    if chest || hands || feet {
        paint.skin
    } else if n.y < -0.12 {
        paint.fold
    } else {
        paint.robe
    }
}

impl Site<'_> {
    /// A carved figure `h` high with its foot at `at`, looking along `way`, in `fine` cells from
    /// head to foot at each distance.
    pub(super) fn carved_figure(
        &mut self,
        pose: Pose,
        paint: Paint,
        at: Vec3,
        way: Vec2,
        h: f32,
        fine: [usize; 3],
    ) {
        let cell = h / self.steps(fine[0], fine[1], fine[2]) as f32;
        let half = match pose {
            Pose::Crossed => v(0.55, 1.02, 0.44),
            Pose::Feet => v(0.34, 1.02, 0.44),
            Pose::Standing => v(0.24, 1.02, 0.2),
            Pose::Guard => v(0.36, 1.04, 0.24),
        };
        // A shape of real size, so that a cell is a cell.
        let shape = |p: Vec3| figure(pose, p / h) * h;
        // Its front is `+z`: turned so, `+x` would be `way`.
        let yaw = way.to_angle() - 0.5 * PI;
        self.placed(at.xz(), yaw, |s| {
            let lo = v(-half.x, 0., -half.z) * h - Vec3::Y * cell;
            let skin = |p: Vec3, n: Vec3| part(pose, paint, p / h, n);
            let before = s.m.colliders.len();
            s.sculpted(shape, [lo, half * h], cell, skin);
            s.m.colliders.truncate(before);
            // Boxes to bump into, a tenth of its height each way.
            let step = 0.1 * h;
            let n = (half / 0.1).ceil().as_ivec3();
            for i in -n.x..n.x {
                for k in -n.z..n.z {
                    let p = |j: i32| (v(i as f32, j as f32, k as f32) + 0.5) * step;
                    let mut j = 0;
                    while j < n.y {
                        let from = j;
                        while j < n.y && shape(p(j)) < 0. {
                            j += 1;
                        }
                        if j > from {
                            let mid = 0.5 * (p(from) + p(j - 1));
                            let size = v(step, (j - from) as f32 * step, step);
                            s.m.collide(mid, size);
                        }
                        j += 1;
                    }
                }
            }
            s.m.raise(at.y);
        });
    }
}
