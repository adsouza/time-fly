//! The hunters of the dinosaur stops on their feet: one body, long-tailed and balanced over its
//! hips, with each kind's own skull, arms and colours. Facing +X, modelled at an allosaur's size
//! ([`scale`] has the others').

use super::*;
use limbs::{Girth, Leg, Limb};
use timefly_core::fauna::ancient::Ancient;

pub const TYRANNOSAUR: usize = Ancient::Tyrannosaur as usize;
pub const ALLOSAUR: usize = Ancient::Allosaur as usize;
pub const ABELISAUR: usize = Ancient::Abelisaur as usize;
pub const COELOPHYSOID: usize = Ancient::Coelophysoid as usize;
pub const TORVOSAUR: usize = Ancient::Torvosaur as usize;
pub const ALL: [usize; 5] = [TYRANNOSAUR, ALLOSAUR, ABELISAUR, COELOPHYSOID, TORVOSAUR];

/// What sets one kind apart.
struct Looks {
    /// The skull's length, depth and breadth, over the allosaur's.
    skull: Vec3,
    /// How stout the trunk and neck are.
    stout: f32,
    /// How thick the legs are, and how long.
    leg: f32,
    long: f32,
    /// The arm's length, and its fingers.
    arm: f32,
    fingers: usize,
    /// What it wears on its brow.
    brow: Brow,
    hide: [u8; 3],
    belly: [u8; 3],
    dark: [u8; 3],
}

enum Brow {
    Ridges,
    Horns,
    Crests,
}

fn looks(kind: usize) -> Looks {
    match kind {
        TYRANNOSAUR => Looks {
            skull: Vec3::new(1.12, 1.32, 1.42),
            stout: 1.14,
            leg: 1.12,
            long: 1.,
            arm: 0.5,
            fingers: 2,
            brow: Brow::Ridges,
            hide: [124, 98, 68],
            belly: [186, 160, 118],
            dark: [58, 42, 32],
        },
        ABELISAUR => Looks {
            skull: Vec3::new(0.78, 1.18, 1.2),
            stout: 1.,
            leg: 0.96,
            long: 1.,
            arm: 0.36,
            fingers: 2,
            brow: Brow::Horns,
            hide: [152, 74, 46],
            belly: [205, 160, 112],
            dark: [66, 34, 28],
        },
        COELOPHYSOID => Looks {
            skull: Vec3::new(1.02, 0.78, 0.84),
            stout: 0.76,
            leg: 0.76,
            long: 1.,
            arm: 1.05,
            fingers: 3,
            brow: Brow::Crests,
            hide: [142, 142, 78],
            belly: [208, 196, 140],
            dark: [64, 66, 40],
        },
        // Long and low in the skull and the leg, its forearms short and stout.
        TORVOSAUR => Looks {
            skull: Vec3::new(1.24, 1.02, 0.98),
            stout: 1.12,
            leg: 1.04,
            long: 0.86,
            arm: 0.8,
            fingers: 3,
            brow: Brow::Ridges,
            hide: [92, 78, 70],
            belly: [190, 158, 120],
            dark: [42, 34, 36],
        },
        _ => Looks {
            skull: Vec3::ONE,
            stout: 1.,
            leg: 1.,
            long: 1.,
            arm: 1.,
            fingers: 3,
            brow: Brow::Ridges,
            hide: [104, 112, 82],
            belly: [184, 172, 124],
            dark: [48, 54, 42],
        },
    }
}

/// The size of `kind` over the model's.
pub fn scale(kind: usize) -> f32 {
    match kind {
        TYRANNOSAUR => 1.4,
        ABELISAUR => 0.88,
        COELOPHYSOID => 0.62,
        // *T. gurneyi* was some 10 m long.
        TORVOSAUR => 1.22,
        _ => 1.05,
    }
}

/// The rings from the tail's tip to the back of the skull.
const SPINE: [[f32; 4]; 13] = [
    [-4.6, 1.8, 0.02, 0.02],
    [-3.7, 1.79, 0.09, 0.075],
    [-2.7, 1.83, 0.18, 0.15],
    [-1.75, 1.9, 0.29, 0.24],
    [-0.95, 1.95, 0.43, 0.34],
    [-0.3, 1.96, 0.57, 0.44],
    [0.35, 1.91, 0.62, 0.48],
    [0.9, 1.9, 0.57, 0.45],
    [1.3, 1.98, 0.46, 0.36],
    [1.6, 2.13, 0.36, 0.28],
    [1.84, 2.32, 0.31, 0.24],
    [2.04, 2.5, 0.3, 0.22],
    [2.22, 2.6, 0.29, 0.22],
];
/// The skull from there to the snout's tip, about [`SKULL_AT`].
const SKULL: [[f32; 4]; 7] = [
    [0., 0., 0.29, 0.22],
    [0.18, 0.04, 0.3, 0.24],
    [0.42, 0.03, 0.27, 0.21],
    [0.72, -0.01, 0.22, 0.155],
    [1., -0.05, 0.175, 0.13],
    [1.2, -0.09, 0.135, 0.11],
    [1.28, -0.12, 0.075, 0.075],
];
const SKULL_AT: Vec3 = Vec3::new(2.22, 2.6, 0.);
/// The rings the tail and the neck turn about.
const ROOT: usize = 4;
const NECK: usize = 9;
const LEG: Limb = Limb {
    hip: Vec3::new(0., 1.82, 0.3),
    knee: Vec3::new(0.46, 1.2, 0.4),
    ankle: Vec3::new(-0.2, 0.62, 0.37),
    ball: Vec3::new(0.1, 0., 0.37),
};

impl Looks {
    /// How far its shorter legs let its body down (m).
    fn low(&self) -> f32 {
        LEG.hip.y * (1. - self.long)
    }

    /// Where its skull starts.
    fn skull_at(&self) -> Vec3 {
        SKULL_AT - Vec3::Y * self.low()
    }
}

fn mirrored(p: Vec3, side: f32) -> Vec3 {
    p * Vec3::new(1., 1., side)
}

/// The leg on `side`: a heavy drumstick, a long upright foot and three clawed toes.
fn leg(look: &Looks, side: f32) -> Leg {
    let at = |p: Vec3| mirrored(p * Vec3::new(1., look.long, 1.), side);
    let g = look.leg;
    let limb = Limb {
        hip: at(LEG.hip),
        knee: at(LEG.knee),
        ankle: at(LEG.ankle),
        ball: at(LEG.ball),
    };
    let mut leg = Leg::new(
        limb,
        Girth {
            hip: 0.41 * g,
            knee: 0.23 * g,
            ankle: 0.12 * g,
        },
    );
    let pad = limb.ball + Vec3::Y * 0.09;
    taper(&mut leg.foot, limb.ankle, pad, 0.12 * g, 0.1 * g);
    oval(&mut leg.foot, pad, Vec3::new(0.15 * g, 0.09, 0.13 * g));
    for (long, out) in [(0.34, -0.17), (0.42, 0.), (0.34, 0.17)] {
        let toe = pad + Vec3::new(long, -0.035, out);
        taper(&mut leg.foot, pad, toe, 0.085 * g, 0.05 * g);
        taper(
            &mut leg.claws,
            toe,
            toe + Vec3::new(0.14, -0.045, 0.22 * out),
            0.042 * g,
            0.006,
        );
    }
    leg
}

/// The arm on `side`, its hand's claws in `dark`.
fn arm(look: &Looks, side: f32, skin: &mut Builder, dark: &mut Builder) {
    let k = look.arm;
    let shoulder = mirrored(Vec3::new(1.2, 1.72 - look.low(), 0.31 * look.stout), side);
    let along = |x, y, z: f32| shoulder + Vec3::new(x, y, z * side) * k;
    let (elbow, wrist) = (along(-0.12, -0.33, 0.09), along(0.2, -0.5, 0.04));
    oval(skin, shoulder, Vec3::new(0.16, 0.17, 0.12));
    taper(skin, shoulder, elbow, 0.05 + 0.055 * k, 0.03 + 0.04 * k);
    taper(skin, elbow, wrist, 0.028 + 0.042 * k, 0.02 + 0.03 * k);
    for i in 0..look.fingers {
        let out = (i as f32 - 0.5 * (look.fingers - 1) as f32) * 0.07 * k;
        let knuckle = wrist + Vec3::new(0.13 * k, -0.06 * k, out);
        taper(skin, wrist, knuckle, 0.03 * k + 0.012, 0.02 * k + 0.006);
        let tip = knuckle + Vec3::new(0.08, -0.1, 0.) * k;
        taper(dark, knuckle, tip, 0.02 * k + 0.006, 0.003);
    }
}

/// `kind`'s model, its legs and tail in pieces of their own.
pub fn model(kind: usize) -> Model {
    bitten::with_morsel(skinned_all(bare(kind), coat::Skin::Scales))
}

fn bare(kind: usize) -> Model {
    let look = looks(kind);
    let [mut tail, mut trunk, mut head] = std::array::from_fn(|_| Builder::default());
    let [mut bands, mut tail_bands, mut claws] = std::array::from_fn(|_| Builder::default());
    let [mut face, mut eyes, mut teeth, mut jaw, mut belly] =
        std::array::from_fn(|_| Builder::default());
    let stout = |[x, y, h, w]: [f32; 4]| {
        // The trunk and neck fill out; the tail keeps its line.
        let k = 1. + (look.stout - 1.) * ((x + 2.7) / 2.4).clamp(0., 1.);
        [x, y - look.low(), h * k, w * k]
    };
    let place = |p: Vec3| look.skull_at() + p * look.skull;
    let mut rings = SPINE.map(stout).to_vec();
    rings.pop();
    rings.extend(SKULL.map(|[x, y, h, w]| {
        let at = place(Vec3::new(x, y, 0.));
        [at.x, at.y, h * look.skull.y, w * look.skull.z]
    }));
    let [root, neck] = split_body([&mut tail, &mut trunk, &mut head], &rings, [ROOT, NECK]);
    bars(&mut tail_bands, &rings[1..=ROOT]);
    bars(&mut bands, &rings[ROOT..NECK]);
    // The paler underside, just under the trunk's rings.
    let under: Vec<_> = rings[ROOT..=NECK]
        .iter()
        .map(|&[x, y, h, w]| [x, y - 0.17 * h, 0.86 * h, 0.9 * w])
        .collect();
    profile(&mut belly, &under, 0.);
    let mut legs = Vec::new();
    for side in [-1., 1.] {
        let leg = leg(&look, side);
        let hip = mirrored(LEG.hip - Vec3::Y * look.low(), side);
        oval(
            &mut trunk,
            hip + Vec3::Y * 0.04,
            Vec3::new(0.47, 0.5, 0.25) * look.leg,
        );
        legs.push(leg);
        arm(&look, side, &mut trunk, &mut claws);
        let on = |x, y, z: f32| place(Vec3::new(x, y, z * side));
        // The eye under its brow, the nostril and the lip's line.
        oval(
            &mut eyes,
            on(0.36, 0.13, 0.205),
            Vec3::new(0.05, 0.045, 0.03),
        );
        oval(
            &mut face,
            on(1.18, -0.02, 0.09),
            Vec3::new(0.035, 0.022, 0.02),
        );
        face.prism(on(0.12, -0.17, 0.235), on(0.7, -0.17, 0.165), 0.014);
        face.prism(on(0.7, -0.17, 0.165), on(1.2, -0.18, 0.1), 0.014);
        for i in 0..8 {
            let t = i as f32 / 7.;
            let root = on(0.46 + 0.72 * t, -0.165 - 0.01 * t, 0.185 - 0.085 * t);
            let long = (0.115 - 0.03 * (2. * t - 0.8).abs()) * look.skull.y;
            taper(&mut teeth, root, root - Vec3::Y * long, 0.024, 0.003);
        }
        match look.brow {
            Brow::Ridges => {
                let ridge = Vec3::new(0.15, 0.055, 0.05);
                oval(&mut head, on(0.36, 0.23, 0.17), ridge * look.skull);
            }
            Brow::Horns => taper(
                &mut head,
                on(0.34, 0.2, 0.14),
                on(0.3, 0.52, 0.32),
                0.1,
                0.02,
            ),
            Brow::Crests => {
                let [a, b, c] = [on(0.3, 0.2, 0.09), on(0.55, 0.52, 0.16), on(1., 0.06, 0.07)];
                face.add(&[a, b, c], &[[0, 1, 2], [2, 1, 0]]);
            }
        }
    }
    let hinge = place(Vec3::new(0.1, -0.2, 0.));
    profile(
        &mut jaw,
        &[
            [0.04, -0.25, 0.11, 0.18],
            [0.3, -0.29, 0.105, 0.195],
            [0.72, -0.27, 0.08, 0.14],
            [1.08, -0.26, 0.06, 0.1],
            [1.2, -0.25, 0.035, 0.06],
        ]
        .map(|[x, y, h, w]| {
            let at = place(Vec3::new(x, y, 0.));
            [at.x, at.y, h * look.skull.y, w * look.skull.z]
        }),
        0.,
    );
    let turns = Motion::Head(neck, Style::Hunter);
    let mut model = vec![
        (painted(trunk, look.hide), Motion::Still),
        (painted(belly, look.belly), Motion::Still),
        (painted(bands, look.dark), Motion::Still),
        (painted(claws, look.dark), Motion::Still),
        (painted(head, look.hide), turns),
        (painted(face, look.dark), turns),
        (painted(eyes, [241, 178, 53]), turns),
        (painted(teeth, [234, 222, 190]), turns),
        (painted(jaw, look.belly), Motion::Jaw(hinge, 0.62)),
        (painted(tail, look.hide), Motion::Sway(root)),
        (painted(tail_bands, look.dark), Motion::Sway(root)),
    ];
    for leg in legs {
        leg.onto(&mut model, look.hide, look.dark);
    }
    model
}

/// Tail, nose, half-width (model m) and the difference in ground height it stands on (m).
pub fn footprint(kind: usize) -> (f32, f32, f32, f64) {
    let skull = looks(kind).skull.x;
    (
        -4.6,
        SKULL_AT.x + 1.32 * skull,
        0.76,
        0.14 * f64::from(scale(kind)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_stands_on_the_ground_within_its_footprint() {
        for kind in ALL {
            let model = model(kind);
            let (rear, front, half, _) = footprint(kind);
            let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
            for (Painted(mesh, ..), _) in &model {
                let points = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
                for &p in points.as_float3().unwrap() {
                    (low, high) = (low.min(p.into()), high.max(p.into()));
                }
            }
            assert!(low.y.abs() < 0.03, "{kind} {low}");
            assert!(
                low.x >= rear - 0.01 && high.x <= front + 0.01,
                "{kind} {high}"
            );
            assert!(low.z >= -half && high.z <= half, "{kind} {low} {high}");
            assert_eq!(limbs::limbs(model.iter().map(|(_, m)| *m)).len(), 2);
        }
    }
}
