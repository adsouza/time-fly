//! The jointed legs of the four-legged animals, living and of the Ice Ages, by how their kind is
//! built: a cat's on its toes, a bear's on its soles, a deer's or an ox's on their hooves and an
//! elephant's upright as pillars, a camel's long over two-toed cushions. [`crate::limbs`] moves them.

use crate::limbs::{Girth, Leg, Limb};
use bevy_math::Vec3;
use timefly_geom::{oval, taper};

/// How a kind's legs are built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Make {
    /// On its toes, the elbows and knees well bent: a cat.
    Toes,
    /// On the flat of its feet: a bear.
    Soles,
    /// Long shins over hooves: a deer, an ox, a giraffe.
    Hooves,
    /// The same over two broad toes on a soft cushion: a camel.
    Cushions,
    /// Straight under the body, on broad pads: an elephant, a rhinoceros.
    Pillars,
}

/// Where the legs of an animal stand (model m).
#[derive(Clone, Copy, Debug)]
pub struct Stand {
    pub make: Make,
    /// How far ahead of its middle, and how high, its shoulders and its hips turn.
    pub shoulder: [f32; 2],
    pub hip: [f32; 2],
    /// How far to either side they turn, and its feet stand.
    pub wide: f32,
    pub astride: f32,
    /// How thick a shin is.
    pub thick: f32,
}

/// The joints of a leg and how it is fleshed out, over the height of its hip.
struct Shape {
    /// The knee (or elbow), the ankle (or hock, or wrist) and the ball of the foot: how far ahead
    /// of the hip, and how high.
    knee: [f32; 2],
    ankle: [f32; 2],
    ball: f32,
    /// How thick it is at the hip, the knee and the ankle, over a shin.
    girth: [f32; 3],
    /// The muscle over its top: how far ahead of the hip and how high its middle is and how long
    /// and tall it is, over the height of the hip, and how broad, over a shin.
    muscle: [f32; 5],
}

const fn shape(make: Make, fore: bool) -> Shape {
    use Make::*;
    match (make, fore) {
        (Toes, true) => Shape {
            knee: [-0.11, 0.56],
            ankle: [-0.02, 0.15],
            ball: 0.06,
            girth: [1.5, 1.12, 0.86],
            muscle: [0.01, 0.84, 0.19, 0.28, 1.45],
        },
        (Toes, false) => Shape {
            knee: [0.15, 0.57],
            ankle: [-0.15, 0.27],
            ball: 0.,
            girth: [1.9, 1.2, 0.78],
            muscle: [0.02, 0.83, 0.25, 0.31, 1.6],
        },
        (Soles, true) => Shape {
            knee: [-0.09, 0.53],
            ankle: [-0.01, 0.13],
            ball: 0.07,
            girth: [1.55, 1.15, 0.95],
            muscle: [0., 0.8, 0.24, 0.32, 1.45],
        },
        (Soles, false) => Shape {
            knee: [0.12, 0.5],
            ankle: [-0.09, 0.13],
            ball: 0.07,
            girth: [1.75, 1.2, 0.92],
            muscle: [0., 0.8, 0.28, 0.33, 1.55],
        },
        (Hooves, true) => Shape {
            knee: [0.03, 0.42],
            ankle: [0., 0.13],
            ball: 0.035,
            girth: [2.1, 1.05, 0.78],
            muscle: [0.02, 0.87, 0.12, 0.2, 2.],
        },
        (Hooves, false) => Shape {
            knee: [-0.1, 0.46],
            ankle: [-0.035, 0.135],
            ball: 0.02,
            girth: [2.4, 1.08, 0.78],
            muscle: [0.02, 0.87, 0.17, 0.2, 2.2],
        },
        (Cushions, true) => Shape {
            knee: [0.02, 0.43],
            ankle: [0., 0.11],
            ball: 0.035,
            girth: [1.95, 1.12, 0.84],
            muscle: [0.01, 0.84, 0.16, 0.26, 1.75],
        },
        (Cushions, false) => Shape {
            knee: [-0.09, 0.46],
            ankle: [-0.03, 0.115],
            ball: 0.02,
            girth: [2.1, 1.15, 0.84],
            muscle: [0.03, 0.85, 0.2, 0.26, 1.85],
        },
        (Pillars, true) => Shape {
            knee: [0.022, 0.4],
            ankle: [-0.01, 0.13],
            ball: 0.05,
            girth: [1.4, 1., 0.92],
            muscle: [0., 0.86, 0.2, 0.3, 1.3],
        },
        (Pillars, false) => Shape {
            knee: [0.035, 0.47],
            ankle: [-0.03, 0.13],
            ball: 0.035,
            girth: [1.5, 1.04, 0.92],
            muscle: [0., 0.84, 0.24, 0.32, 1.35],
        },
    }
}

/// The four legs of an animal that stands as `stand` says.
pub fn four(stand: &Stand) -> Vec<Leg> {
    [-1., 1.]
        .into_iter()
        .flat_map(|side| [true, false].map(|fore| leg(stand, side, fore)))
        .collect()
}

/// The joints of the leg on one `side` of an animal that stands as `stand` says, and its foot
/// from the ankle down.
pub fn footed(stand: &Stand, side: f32, fore: bool) -> Leg {
    let shape = shape(stand.make, fore);
    let at = place(stand, side, fore);
    let limb = Limb {
        hip: at([0., 1.]),
        knee: at(shape.knee),
        ankle: at(shape.ankle),
        ball: at([shape.ball, 0.]),
    };
    let mut leg = Leg::bare(limb);
    foot(stand, &limb, &mut leg);
    leg
}

/// Where a point of a leg lies, given how far ahead of the hip and how high it is over the height
/// of the hip.
fn place(stand: &Stand, side: f32, fore: bool) -> impl Fn([f32; 2]) -> Vec3 {
    let [x, tall] = if fore { stand.shoulder } else { stand.hip };
    let (wide, astride) = (stand.wide, stand.astride);
    // From the hip out to the foot, so that the leg hangs a little outward or in.
    move |[ahead, up]| {
        let out = astride + (wide - astride) * up;
        Vec3::new(x + ahead * tall, up * tall, side * out)
    }
}

fn foot(stand: &Stand, limb: &Limb, leg: &mut Leg) {
    match stand.make {
        Make::Toes => paw(leg, limb, stand.thick),
        Make::Soles => sole(leg, limb, stand.thick),
        Make::Hooves => hoof(leg, limb, stand.thick),
        Make::Cushions => cushion(leg, limb, stand.thick),
        Make::Pillars => pad(leg, limb, stand.thick),
    }
}

fn leg(stand: &Stand, side: f32, fore: bool) -> Leg {
    let shape = shape(stand.make, fore);
    let [_, tall] = if fore { stand.shoulder } else { stand.hip };
    let at = place(stand, side, fore);
    let limb = Limb {
        hip: at([0., 1.]),
        knee: at(shape.knee),
        ankle: at(shape.ankle),
        ball: at([shape.ball, 0.]),
    };
    let r = stand.thick;
    let [hip, knee, ankle] = shape.girth.map(|g| g * r);
    let mut leg = Leg::new(limb, Girth { hip, knee, ankle });
    let [ahead, up, long, high, broad] = shape.muscle;
    oval(
        &mut leg.thigh,
        at([ahead, up]),
        Vec3::new(long * tall, high * tall, broad * r),
    );
    foot(stand, &limb, &mut leg);
    leg
}

/// The foot from the ankle to the toes, and a round paw flat on the ground.
fn paw(leg: &mut Leg, limb: &Limb, r: f32) {
    let pad = limb.ball + Vec3::Y * 0.52 * r;
    taper(&mut leg.foot, limb.ankle, pad, 0.82 * r, 0.72 * r);
    oval(
        &mut leg.toes,
        pad + Vec3::X * 0.3 * r,
        Vec3::new(1.25, 0.58, 1.) * r,
    );
}

fn sole(leg: &mut Leg, limb: &Limb, r: f32) {
    let heel = Vec3::new(limb.ankle.x, 0.42 * r, limb.ankle.z);
    let pad = limb.ball + Vec3::Y * 0.45 * r;
    taper(&mut leg.foot, limb.ankle, pad, 0.94 * r, 0.66 * r);
    oval(&mut leg.foot, heel, Vec3::new(0.75, 0.42, 0.72) * r);
    let toes = pad + Vec3::X * 0.25 * r;
    oval(&mut leg.toes, toes, Vec3::new(1.1, 0.46, 1.) * r);
    for toe in [-0.6, -0.2, 0.2, 0.6] {
        let root = toes + Vec3::new(1. - 0.3 * f32::abs(toe), -0.05, toe) * r;
        let tip = root + Vec3::new(0.45, -0.32, 0.) * r;
        taper(&mut leg.claws, root, tip, 0.15 * r, 0.03 * r);
    }
}

/// The pastern, and a hoof cloven in two.
fn hoof(leg: &mut Leg, limb: &Limb, r: f32) {
    let top = limb.ball + Vec3::new(-0.12 * r, 1.05 * r, 0.);
    taper(&mut leg.foot, limb.ankle, top, 0.8 * r, 0.86 * r);
    oval(&mut leg.toes, top, Vec3::new(0.92, 0.4, 0.95) * r);
    for side in [-0.42, 0.42] {
        let toe = Vec3::Z * side * r;
        taper(
            &mut leg.claws,
            limb.ball + Vec3::X * 0.2 * r + toe,
            top + toe,
            0.72 * r,
            0.55 * r,
        );
    }
}

/// Two toes spread flat on one cushion, a nail at the end of each.
fn cushion(leg: &mut Leg, limb: &Limb, r: f32) {
    let top = limb.ball + Vec3::Y * 0.75 * r;
    taper(&mut leg.foot, limb.ankle, top, 0.8 * r, 0.75 * r);
    for side in [-0.62, 0.62] {
        let toe = limb.ball + Vec3::new(0.35, 0.5, side) * r;
        oval(&mut leg.toes, toe, Vec3::new(1.75, 0.55, 0.82) * r);
        let nail = toe + Vec3::new(1.5, 0.08, 0.) * r;
        oval(&mut leg.claws, nail, Vec3::new(0.4, 0.28, 0.4) * r);
    }
}

/// A round pad with nails round its front.
fn pad(leg: &mut Leg, limb: &Limb, r: f32) {
    let foot = Vec3::new(0.5 * (limb.ankle.x + limb.ball.x), 0., limb.ball.z);
    taper(&mut leg.foot, foot, limb.ankle, 1.08 * r, 0.92 * r);
    for toe in [-0.62, 0., 0.62] {
        let root = foot + Vec3::new(1. - 0.32 * f32::abs(toe), 0.2, toe) * r;
        oval(&mut leg.claws, root, Vec3::new(0.14, 0.2, 0.2) * r);
    }
}

/// How a big running bird's legs are built (model m), on the +z side.
#[derive(Clone, Copy, Debug)]
pub struct Shanks {
    /// The hip, the knee, the ankle, which bends backward halfway up, and where the toes meet.
    pub joints: [Vec3; 4],
    /// How thick it is at the hip, the knee, the ankle and just above the toes.
    pub girth: [f32; 4],
    /// How far ahead and aside each toe reaches.
    pub toes: &'static [[f32; 2]],
}

/// The two legs of a bird.
pub fn two(shanks: &Shanks) -> [Leg; 2] {
    [-1., 1.].map(|side| {
        let [hip, knee, ankle, ball] = shanks.joints.map(|p| p * Vec3::new(1., 1., side));
        let limb = Limb {
            hip,
            knee,
            ankle,
            ball,
        };
        let [r_hip, r_knee, r_ankle, r_foot] = shanks.girth;
        let girth = Girth {
            hip: r_hip,
            knee: r_knee,
            ankle: r_ankle,
        };
        let mut leg = Leg::new(limb, girth);
        let foot = ball + Vec3::Y * 1.1 * r_foot;
        taper(&mut leg.foot, ankle, foot, r_ankle, r_foot);
        oval(&mut leg.foot, foot, Vec3::splat(1.15 * r_foot));
        for &[long, aside] in shanks.toes {
            let tip = Vec3::new(ball.x + long, 0.35 * r_foot, ball.z + side * aside);
            taper(&mut leg.toes, foot, tip, 1.05 * r_foot, 0.35 * r_foot);
        }
        leg
    })
}
