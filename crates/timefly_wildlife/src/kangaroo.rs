//! A kangaroo, facing +X: it stands on its long hind feet and props itself on its tail, stoops
//! to graze with its forepaws on the ground, and hops ([`crate::roam`]).

use super::*;
use limbs::{Girth, Leg, Limb};
use roam::Neck;

/// The joints its neck and head turn about, and how far each turns down with its mouth at the
/// grass once the body has stooped.
pub const NECK: Neck = Neck {
    root: Vec3::new(0.27, 1.5, 0.),
    poll: Vec3::new(0.44, 1.84, 0.),
    down: [0.9, -0.35],
};
/// Where the arms turn, and the tail.
const SHOULDER: Vec3 = Vec3::new(0.24, 1.34, 0.);
const RUMP: Vec3 = Vec3::new(-0.4, 0.84, 0.);
const COAT: [u8; 3] = [177, 112, 69];
const PALE: [u8; 3] = [214, 178, 138];
const DARK: [u8; 3] = [45, 34, 30];

/// A leg of the pair, `side` +1 or -1.
fn limb(side: f32) -> Limb {
    let at = |x, y, z: f32| Vec3::new(x, y, side * z);
    Limb {
        hip: at(-0.22, 0.86, 0.17),
        knee: at(0.17, 0.62, 0.27),
        ankle: at(-0.35, 0.13, 0.22),
        ball: at(0.13, 0., 0.22),
    }
}

/// The body leans back from the hips to the shoulders, much the heavier behind.
fn trunk() -> Builder {
    let mut b = Builder::default();
    let spine = [
        (Vec3::new(-0.4, 0.8, 0.), 0.17),
        (Vec3::new(-0.3, 0.84, 0.), 0.25),
        (Vec3::new(-0.18, 0.92, 0.), 0.305),
        (Vec3::new(-0.05, 1.04, 0.), 0.325),
        (Vec3::new(0.06, 1.16, 0.), 0.295),
        (Vec3::new(0.16, 1.29, 0.), 0.24),
        (Vec3::new(0.24, 1.42, 0.), 0.19),
        (Vec3::new(0.28, 1.5, 0.), 0.16),
    ];
    tube(&mut b, &spine, 1.);
    b
}

/// The paler chest and belly.
fn belly() -> Builder {
    let mut b = Builder::default();
    let under = [
        (Vec3::new(0.05, 0.92, 0.), 0.23),
        (Vec3::new(0.17, 1.1, 0.), 0.225),
        (Vec3::new(0.27, 1.3, 0.), 0.165),
        (Vec3::new(0.33, 1.44, 0.), 0.1),
    ];
    tube(&mut b, &under, 1.);
    b
}

fn tail() -> Builder {
    let mut b = Builder::default();
    let bones = [
        (RUMP, 0.19),
        (Vec3::new(-0.66, 0.55, 0.), 0.145),
        (Vec3::new(-0.94, 0.28, 0.), 0.11),
        (Vec3::new(-1.24, 0.11, 0.), 0.085),
        (Vec3::new(-1.55, 0.062, 0.), 0.06),
        (Vec3::new(-1.85, 0.045, 0.), 0.04),
    ];
    tube(&mut b, &bones, 1.);
    b
}

/// A point of the head, from the poll.
fn face(x: f32, y: f32, z: f32) -> Vec3 {
    NECK.poll + Vec3::new(x, y, z)
}

fn skull() -> Builder {
    let mut b = Builder::default();
    oval(&mut b, face(0.05, 0.02, 0.), Vec3::new(0.17, 0.13, 0.115));
    let snout = [
        (face(0.1, 0.01, 0.), 0.112),
        (face(0.25, -0.045, 0.), 0.075),
        (face(0.35, -0.075, 0.), 0.06),
    ];
    tube(&mut b, &snout, 1.);
    b
}

/// The upper arm, the forearm and the paw of both arms, held before the chest, and their claws.
fn arms() -> [Builder; 2] {
    let [mut arms, mut claws] = [Builder::default(), Builder::default()];
    for side in [-1., 1.] {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, side * z);
        let bones = [
            (at(0.24, 1.34, 0.15), 0.08),
            (at(0.27, 1.08, 0.2), 0.055),
            (at(0.5, 0.94, 0.15), 0.036),
        ];
        tube(&mut arms, &bones, 1.);
        oval(
            &mut claws,
            at(0.54, 0.905, 0.145),
            Vec3::new(0.055, 0.04, 0.042),
        );
        for toe in [-0.022, 0., 0.022] {
            let root = at(0.57, 0.895, 0.145 + toe);
            taper(
                &mut claws,
                root,
                root + Vec3::new(0.05, -0.045, 0.),
                0.011,
                0.003,
            );
        }
    }
    [arms, claws]
}

/// A hind leg: a heavy thigh, a long shin, and a foot half as long as the shin again that ends
/// in one great toe.
fn leg(side: f32) -> Leg {
    let limb = limb(side);
    let girth = Girth {
        hip: 0.19,
        knee: 0.1,
        ankle: 0.05,
    };
    let mut leg = Leg::new(limb, girth);
    let thigh = limb.hip.lerp(limb.knee, 0.35);
    oval(&mut leg.thigh, thigh, Vec3::new(0.27, 0.24, 0.13));
    let calf = limb.knee.lerp(limb.ankle, 0.26);
    oval(&mut leg.shin, calf, Vec3::new(0.15, 0.11, 0.085));
    let heel = limb.ankle + Vec3::new(-0.02, -0.055, 0.);
    let ball = limb.ball + Vec3::Y * 0.045;
    oval(&mut leg.foot, heel, Vec3::new(0.065, 0.07, 0.05));
    taper(&mut leg.foot, heel, ball, 0.052, 0.045);
    oval(&mut leg.toes, ball, Vec3::new(0.08, 0.045, 0.058));
    let toe = ball + Vec3::new(0.16, -0.012, 0.);
    taper(&mut leg.toes, ball, toe, 0.043, 0.03);
    taper(
        &mut leg.claws,
        toe,
        toe + Vec3::new(0.09, -0.02, 0.),
        0.026,
        0.005,
    );
    leg
}

pub fn model() -> Model {
    let mut neck = Builder::default();
    let throat = [
        (NECK.root - Vec3::new(0.02, 0.05, 0.), 0.172),
        (NECK.root.lerp(NECK.poll, 0.4), 0.13),
        (NECK.poll, 0.1),
    ];
    tube(&mut neck, &throat, 1.);
    let mut ears = Builder::default();
    let mut dark = Builder::default();
    let mut eyes = Builder::default();
    oval(
        &mut dark,
        face(0.4, -0.068, 0.),
        Vec3::new(0.03, 0.032, 0.04),
    );
    for side in [-1., 1.] {
        let at = |x, y, z: f32| face(x, y, side * z);
        let tip = [
            (at(-0.02, 0.1, 0.06), 0.03),
            (at(-0.04, 0.2, 0.09), 0.048),
            (at(-0.05, 0.33, 0.12), 0.012),
        ];
        tube(&mut ears, &tip, 1.);
        oval(&mut eyes, at(0.12, 0.045, 0.088), Vec3::splat(0.026));
    }
    let head = Motion::Head(NECK.root, Style::Grazer);
    let [arms, claws] = arms();
    let mut model = vec![
        (painted(trunk(), COAT), Motion::Still),
        (painted(belly(), PALE), Motion::Still),
        (painted(tail(), COAT), Motion::Sway(RUMP)),
        (painted(neck, COAT), Motion::Neck),
        (painted(skull(), COAT), head),
        (painted(dark, DARK), head),
        (painted(eyes, DARK), Motion::Blink(face(0., 0.045, 0.).y)),
        (painted(ears, COAT), Motion::Ear(face(-0.02, 0.1, 0.))),
        (painted(arms, COAT), Motion::Forelimbs(SHOULDER)),
        (painted(claws, DARK), Motion::Forelimbs(SHOULDER)),
    ];
    for side in [-1., 1.] {
        leg(side).onto(&mut model, COAT, DARK);
    }
    skinned(model, coat::Skin::Fur)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_mesh::VertexAttributeValues;
    use limbs::Bone;

    fn points(only: impl Fn(&Motion) -> bool) -> Vec<Vec3> {
        let model = model();
        let parts = model.iter().filter(|(_, motion)| only(motion));
        parts
            .flat_map(
                |(Painted(mesh, ..), _)| match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
                    Some(VertexAttributeValues::Float32x3(p)) => p.clone(),
                    _ => unreachable!(),
                },
            )
            .map(Vec3::from)
            .collect()
    }

    #[test]
    fn it_stands_on_its_feet_and_its_tail() {
        for part in [
            points(|m| matches!(m, Motion::Leg(..))),
            points(|m| matches!(m, Motion::Sway(_))),
        ] {
            let low = part.iter().map(|p| p.y).fold(f32::MAX, f32::min);
            assert!(low.abs() < 0.02, "{low}");
        }
        assert_eq!(limbs::limbs(model().iter().map(|(_, m)| *m)).len(), 2);
    }

    #[test]
    fn its_legs_join_the_body() {
        for side in [-1., 1.] {
            let limb = limb(side);
            let part =
                |bone| points(move |m| matches!(m, Motion::Leg(l, b) if *l == limb && *b == bone));
            for (joint, bones) in [
                (limb.knee, [Bone::Thigh, Bone::Shin]),
                (limb.ankle, [Bone::Shin, Bone::Foot]),
            ] {
                for bone in bones {
                    let near = part(bone)
                        .iter()
                        .map(|p| p.distance(joint))
                        .fold(9., f32::min);
                    assert!(near < 0.13, "{bone:?} {near}");
                }
            }
        }
    }
}
