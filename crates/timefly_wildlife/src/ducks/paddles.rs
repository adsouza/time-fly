//! The feet of a duck that swims: two legs under the hull that push back in turn, the webs spread
//! wide, and come forward again with the toes folded together.

use std::f32::consts::TAU;

use bevy_math::prelude::*;
use bevy_transform::components::Transform;
use timefly_geom::{Builder, taper};

/// Where the legs come out under the hull, on a mallard afloat.
pub(super) const HIPS: [Vec3; 2] = [
    Vec3::new(-0.03, -0.05, 0.043),
    Vec3::new(-0.03, -0.05, -0.043),
];
/// How long (m) a leg shows, from the hull to the ankle, and a foot, from the ankle to the toes.
pub(super) const SHANK_M: f32 = 0.055;
const FOOT_M: f32 = 0.07;
/// The share of a stroke that pushes.
const PUSH: f32 = 0.45;

/// A leg hanging down from its hip.
pub(super) fn shank() -> Builder {
    let mut b = Builder::default();
    taper(
        &mut b,
        Vec3::Y * 0.02,
        Vec3::NEG_Y * SHANK_M,
        0.0095,
        0.0065,
    );
    b
}

/// The three toes of a foot that points down from its ankle, and the web between them.
pub(super) fn foot() -> [Builder; 2] {
    let (mut toes, mut web) = (Builder::default(), Builder::default());
    let toe = |k: f32, long: f32| {
        Vec3::new(
            0.0,
            -FOOT_M * long * (1.0 - 0.1 * k.abs()),
            0.036 * k * long,
        )
    };
    for k in [-1.0f32, 0.0, 1.0] {
        taper(&mut toes, Vec3::ZERO, toe(k, 1.0), 0.0058, 0.0026);
    }
    // Its edge is drawn in a little between the toes.
    let edge = [
        toe(-1.0, 0.95),
        toe(-0.5, 0.86),
        toe(0.0, 0.95),
        toe(0.5, 0.86),
        toe(1.0, 0.95),
    ];
    for thick in [0.0012, -0.0012] {
        for pair in edge.windows(2) {
            let off = Vec3::X * thick;
            let face = if thick > 0.0 { [0, 2, 1] } else { [0, 1, 2] };
            web.add(&[off, pair[0] + off, pair[1] + off], &[face]);
        }
    }
    [toes, web]
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How a leg is at a moment of its stroke. Its angles are radians forward from straight down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    pub shank: f32,
    pub foot: f32,
    /// How wide the web is: 1 spread, less with its toes together.
    pub spread: f32,
}

impl Stroke {
    /// The leg `part` (0 to 1) through a stroke made `hard`: 1 is all it has, 0 lets it trail.
    pub fn at(part: f32, hard: f32) -> Self {
        let part = part.rem_euclid(1.0);
        let (shank, foot, spread) = if part < PUSH {
            // The web stands across the water and is pushed back through it.
            let back = ease(part / PUSH);
            (0.65 - 1.45 * back, 0.45 - 0.95 * back, 1.0)
        } else {
            // The foot trails, folded, behind the leg that comes forward.
            let on = (part - PUSH) / (1.0 - PUSH);
            let trails = (on * TAU / 2.0).sin();
            let folded = ease(on / 0.2) * (1.0 - ease((on - 0.8) / 0.2));
            (
                -0.8 + 1.45 * ease(on),
                -0.5 + 0.95 * ease(on) - 1.25 * trails,
                1.0 - 0.68 * folded,
            )
        };
        let mix = |lazy: f32, full: f32| lazy + (full - lazy) * hard.clamp(0.0, 1.0);
        Self {
            shank: mix(-0.35, shank),
            foot: mix(-1.0, foot),
            spread: mix(0.55, spread),
        }
    }

    /// Where the shank and the foot of the leg at `hip` are on a `body` drawn at a scale of its
    /// own, `size` times a mallard's.
    pub fn place(self, body: Transform, hip: Vec3, size: f32) -> [Transform; 2] {
        let turned = Quat::from_rotation_z(self.shank);
        let ankle = hip + turned * Vec3::NEG_Y * SHANK_M * size;
        [
            body * Transform::from_translation(hip).with_rotation(turned),
            body * Transform::from_translation(ankle)
                .with_rotation(Quat::from_rotation_z(self.foot))
                .with_scale(Vec3::new(1.0, 1.0, self.spread)),
        ]
    }
}

/// How many strokes a second a duck `length_m` long makes with each foot when it goes at
/// `speed_mps`, and how hard. Even one that stays where it is treads the water now and then; a
/// small one has to paddle faster to keep up.
pub fn paddling(length_m: f32, speed_mps: f32) -> (f32, f32) {
    let quick = (super::LONG_M / length_m).sqrt();
    let going = (speed_mps / 0.3).clamp(0.0, 1.0);
    ((0.7 + 2.1 * going) * quick, 0.4 + 0.6 * going)
}
