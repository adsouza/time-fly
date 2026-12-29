//! The model of the raccoons in the dumpsters
//! ([`timefly_core::settlement::city::dumpsters`]): a body for each [`Stance`] and one head that
//! turns on them all, each one mesh with its colours in the vertices. A raccoon faces +X with its
//! feet at the origin.
//!
//! Sizes: the head and body are 0.4 to 0.7 m long and the ringed tail 0.2 to 0.4 m (Wikipedia,
//! "Raccoon"). This one's are 0.6 m and 0.32 m.

use bevy_math::prelude::*;
use bevy_mesh::Mesh;
use timefly_geom::{Builder, oval, profile, shaded_mesh_in, taper};

use crate::sweep::sweep;

type Rgb = [u8; 3];

const FUR: Rgb = [116, 111, 105];
const BACK: Rgb = [82, 78, 75];
const BLACK: Rgb = [26, 24, 24];
const WHITE: Rgb = [222, 217, 206];
const TAIL_PALE: Rgb = [146, 138, 126];
const EYE_RING: Rgb = [84, 60, 42];
const GLINT: Rgb = [240, 240, 236];
const CRUST: Rgb = [206, 158, 88];

/// How a raccoon holds itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stance {
    /// On all fours.
    Fours,
    /// Upright, its forepaws on a rim [`RIM`] from its feet.
    AtRim,
    /// Upright, a crust in its paws.
    Eating,
}

impl Stance {
    pub const ALL: [Self; 3] = [Self::Fours, Self::AtRim, Self::Eating];

    /// Where the head turns on the neck.
    pub fn neck(self) -> Vec3 {
        match self {
            Self::Fours => Vec3::new(0.17, 0.235, 0.),
            Self::AtRim => Vec3::new(0.075, 0.415, 0.),
            Self::Eating => Vec3::new(0.045, 0.42, 0.),
        }
    }
}

/// The top of the rim that [`Stance::AtRim`] holds on to.
pub const RIM: Vec3 = Vec3::new(0.17, 0.32, 0.);
/// Its length without the tail (m).
pub const LENGTH_M: f32 = 0.6;
const TALL_M: f32 = 0.36;

/// The body in `stance`, with its legs and tail.
pub fn body(stance: Stance) -> Mesh {
    let part = Builder::default;
    let (mut fur, mut back, mut feet) = (part(), part(), part());
    let (mut rings, mut tail, mut crust) = (part(), part(), part());
    let both = [-1., 1.];
    match stance {
        Stance::Fours => {
            // Its back is highest over the hips.
            profile(
                &mut fur,
                &[
                    [-0.285, 0.185, 0.03, 0.035],
                    [-0.245, 0.195, 0.082, 0.078],
                    [-0.16, 0.2, 0.118, 0.108],
                    [-0.05, 0.198, 0.122, 0.112],
                    [0.06, 0.196, 0.104, 0.096],
                    [0.14, 0.208, 0.082, 0.078],
                    [0.2, 0.226, 0.056, 0.058],
                ],
                0.,
            );
            profile(
                &mut back,
                &[
                    [-0.26, 0.225, 0.05, 0.05],
                    [-0.16, 0.24, 0.086, 0.082],
                    [-0.04, 0.238, 0.088, 0.084],
                    [0.08, 0.236, 0.07, 0.066],
                    [0.16, 0.246, 0.045, 0.046],
                ],
                0.,
            );
            for side in both {
                let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, side * z);
                taper(
                    &mut fur,
                    at(-0.17, 0.17, 0.07),
                    at(-0.2, 0.08, 0.085),
                    0.066,
                    0.036,
                );
                taper(
                    &mut fur,
                    at(-0.2, 0.09, 0.085),
                    at(-0.175, 0.02, 0.085),
                    0.034,
                    0.024,
                );
                taper(
                    &mut fur,
                    at(0.1, 0.17, 0.06),
                    at(0.12, 0.03, 0.07),
                    0.05,
                    0.022,
                );
                paw(&mut feet, at(-0.16, 0.016, 0.085), Vec3::X, 0.052);
                paw(&mut feet, at(0.13, 0.014, 0.07), Vec3::X, 0.044);
            }
            ringed_tail(
                &mut tail,
                &mut rings,
                [[-0.26, 0.2], [-0.36, 0.17], [-0.47, 0.105], [-0.6, 0.075]],
            );
        }
        Stance::AtRim | Stance::Eating => {
            let lean = if stance == Stance::AtRim { 0.05 } else { 0.01 };
            let at = |x: f32, y: f32| Vec3::new(x, y, 0.);
            oval(&mut fur, at(-0.03, 0.12), Vec3::new(0.13, 0.13, 0.12));
            taper(&mut fur, at(-0.02, 0.12), at(lean, 0.33), 0.115, 0.088);
            oval(&mut fur, at(lean, 0.34), Vec3::new(0.084, 0.09, 0.09));
            taper(
                &mut fur,
                at(lean, 0.34),
                stance.neck() + Vec3::Y * 0.02,
                0.078,
                0.056,
            );
            taper(
                &mut back,
                at(-0.05, 0.13),
                at(lean - 0.03, 0.34),
                0.106,
                0.08,
            );
            for side in both {
                let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, side * z);
                let shoulder = at(lean + 0.02, 0.345, 0.062);
                if stance == Stance::AtRim {
                    let wrist = at(RIM.x - 0.02, RIM.y + 0.02, 0.08);
                    taper(&mut fur, shoulder, wrist, 0.042, 0.021);
                    let over = Vec3::new(1., -0.45, 0.);
                    paw(&mut feet, at(RIM.x, RIM.y + 0.016, 0.08), over, 0.042);
                } else {
                    let elbow = at(0.1, 0.25, 0.085);
                    let wrist = at(0.155, 0.335, 0.04);
                    taper(&mut fur, shoulder, elbow, 0.042, 0.03);
                    taper(&mut fur, elbow, wrist, 0.03, 0.02);
                    let up = Vec3::new(0.7, 0.6, 0.);
                    paw(&mut feet, at(0.16, 0.345, 0.034), up, 0.036);
                }
            }
            if stance == Stance::Eating {
                let lies = Quat::from_euler(EulerRot::YXZ, 0.3, 0.2, 0.5);
                let size = Vec3::new(0.05, 0.03, 0.12);
                crust.cuboid(Vec3::new(0.19, 0.37, 0.), size, lies);
            }
            ringed_tail(
                &mut tail,
                &mut rings,
                [[-0.12, 0.13], [-0.22, 0.17], [-0.33, 0.15], [-0.46, 0.135]],
            );
        }
    }
    shaded_mesh_in(
        &[
            (fur, FUR),
            (back, BACK),
            (feet, BLACK),
            (tail, TAIL_PALE),
            (rings, BLACK),
            (crust, CRUST),
        ],
        TALL_M,
    )
}

/// A paw at `at` with its long fingers toward `way`.
fn paw(b: &mut Builder, at: Vec3, way: Vec3, long_m: f32) {
    oval(b, at, Vec3::new(long_m * 0.5, long_m * 0.3, long_m * 0.42));
    let way = way.normalize();
    for spread in [-0.75, -0.25, 0.25, 0.75] {
        let root = at + Vec3::Z * spread * long_m * 0.4;
        let tip = at + (way + Vec3::Z * spread * 0.55) * long_m;
        taper(b, root, tip, long_m * 0.13, long_m * 0.07);
    }
}

/// A bushy tail bent by four points (x, y) in the middle plane: pale with black rings and tip.
fn ringed_tail(pale: &mut Builder, dark: &mut Builder, through: [[f32; 2]; 4]) {
    const BANDS: usize = 11;
    // The curve from the first to the last that bends toward the two between.
    let bend = |t: f32| {
        let [mut p, mut q, mut r, s] = through.map(Vec2::from);
        (p, q, r) = (p.lerp(q, t), q.lerp(r, t), r.lerp(s, t));
        (p, q) = (p.lerp(q, t), q.lerp(r, t));
        p.lerp(q, t)
    };
    let at = |t: f32| {
        let p = bend(t);
        let radius = 0.03 + 0.025 * (std::f32::consts::PI * t.powf(0.8)).sin();
        [p.x, p.y, radius, radius]
    };
    for band in 0..BANDS {
        let t = |k: f32| ((band as f32 + k) / BANDS as f32).min(1.);
        let mut rings = [0., 0.5, 1.03].map(t).map(at);
        if band + 1 == BANDS {
            rings[2] = {
                let [x, y, ..] = rings[2];
                [x, y, 0.012, 0.012]
            };
        }
        // The rings start past the root and the tip is black.
        let into = if band % 2 == 0 && band > 0 {
            &mut *dark
        } else {
            &mut *pale
        };
        sweep(into, &rings, 0.);
    }
}

/// The head, about the point where it turns on the neck ([`Stance::neck`]).
pub fn head() -> Mesh {
    let part = Builder::default;
    let (mut fur, mut white, mut mask) = (part(), part(), part());
    let (mut iris, mut pupil, mut glint) = (part(), part(), part());
    let mid = |x: f32, y: f32| Vec3::new(x, y, 0.);
    oval(&mut fur, mid(0.075, 0.032), Vec3::new(0.078, 0.064, 0.074));
    taper(&mut fur, mid(-0.02, -0.01), mid(0.05, 0.025), 0.062, 0.062);
    // A short pointed muzzle, dark along the top.
    taper(
        &mut white,
        mid(0.115, 0.012),
        mid(0.193, -0.008),
        0.041,
        0.02,
    );
    taper(&mut mask, mid(0.105, 0.048), mid(0.188, 0.0), 0.017, 0.013);
    oval(
        &mut mask,
        mid(0.199, -0.002),
        Vec3::new(0.013, 0.011, 0.014),
    );
    for side in [-1., 1.] {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, side * z);
        // The mask runs from the nose round the eyes and down the cheeks, white above and below.
        oval(
            &mut mask,
            at(0.122, 0.034, 0.034),
            Vec3::new(0.034, 0.021, 0.031),
        );
        oval(
            &mut mask,
            at(0.088, 0.02, 0.06),
            Vec3::new(0.037, 0.024, 0.021),
        );
        oval(
            &mut white,
            at(0.112, 0.06, 0.037),
            Vec3::new(0.034, 0.013, 0.031),
        );
        oval(
            &mut white,
            at(0.075, 0.046, 0.066),
            Vec3::new(0.026, 0.014, 0.014),
        );
        oval(
            &mut white,
            at(0.105, -0.006, 0.043),
            Vec3::new(0.038, 0.017, 0.026),
        );
        // Round ears, edged white.
        oval(
            &mut white,
            at(0.036, 0.098, 0.056),
            Vec3::new(0.011, 0.032, 0.027),
        );
        oval(
            &mut fur,
            at(0.029, 0.093, 0.056),
            Vec3::new(0.013, 0.031, 0.024),
        );
        oval(
            &mut mask,
            at(0.045, 0.092, 0.056),
            Vec3::new(0.005, 0.02, 0.016),
        );
        let eye = at(0.143, 0.038, 0.034);
        oval(&mut iris, eye, Vec3::splat(0.0115));
        oval(
            &mut pupil,
            eye + at(0.0045, 0.0005, 0.002),
            Vec3::splat(0.0088),
        );
        oval(
            &mut glint,
            eye + at(0.0105, 0.006, 0.003),
            Vec3::splat(0.0032),
        );
    }
    shaded_mesh_in(
        &[
            (fur, FUR),
            (white, WHITE),
            (mask, BLACK),
            (iris, EYE_RING),
            (pupil, [10, 9, 9]),
            (glint, GLINT),
        ],
        TALL_M,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::bounds;

    #[test]
    fn a_raccoon_is_its_size_with_its_feet_on_the_ground() {
        let (lo, hi) = bounds(&body(Stance::Fours));
        assert!(lo.y.abs() < 0.02, "its feet are at {}", lo.y);
        let nose = Stance::Fours.neck().x + bounds(&head()).1.x;
        assert!((nose + 0.285 - LENGTH_M).abs() < 0.08);
        assert!((0.25..0.4).contains(&(-0.285 - lo.x)), "its tail");
        assert!(hi.z - lo.z < 0.3);
    }

    #[test]
    fn its_head_sits_on_every_neck_and_its_paws_on_the_rim() {
        for stance in Stance::ALL {
            let (lo, hi) = bounds(&body(stance));
            let neck = stance.neck();
            assert!(neck.cmpge(lo).all() && neck.cmple(hi).all(), "{stance:?}");
        }
        let (_, hi) = bounds(&body(Stance::AtRim));
        assert!(hi.x > RIM.x + 0.02, "its fingers reach over the rim");
        assert!(Stance::AtRim.neck().y > RIM.y);
    }
}
