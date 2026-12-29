//! Large hawks and eagles, including the white-headed North American bird.
use super::{Part, PerchedAnimal};
use bevy::prelude::*;
use timefly_core::vegetation::{kinds::PlantKind, place::Plant};
use timefly_landmarks::geometry::{Builder, oval, profile, shaded_mesh_in, taper};
pub(super) const HEAD: Vec3 = Vec3::new(0.076, 0.61, 0.);
const GOLD: [u8; 3] = [242, 166, 36];
const DARK: [u8; 3] = [31, 24, 22];
const CREAM: [u8; 3] = [245, 237, 212];

/// One tree in this many has a perch for one.
pub(in crate::wildlife) const ONE_IN: u32 = 83;

pub(in crate::wildlife) fn eligible(p: &Plant) -> bool {
    use PlantKind::*;
    p.height_m >= 10.
        && p.seed.is_multiple_of(ONE_IN)
        && matches!(
            p.kind,
            BroadleafTree
                | VineTree
                | ButtressTree
                | ConiferTree
                | Larch
                | Acacia
                | Baobab
                | Eucalyptus
                | Mangrove
        )
}

pub(super) fn model() -> [(Mesh, Part); 9] {
    let mut body = Builder::default();
    let mut tail = Builder::default();
    let mut feet = Builder::default();
    let mut claws = Builder::default();
    // Upright breast and a rounded neck that stays inside the turning head.
    profile(
        &mut body,
        &[
            [-0.32, 0.21, 0.045, 0.073],
            [-0.21, 0.29, 0.162, 0.126],
            [-0.10, 0.34, 0.206, 0.156],
            [0.025, 0.365, 0.237, 0.173],
            [0.13, 0.394, 0.194, 0.139],
            [0.20, 0.394, 0.12, 0.083],
            [0.224, 0.406, 0.045, 0.027],
        ],
        0.,
    );
    oval(&mut body, HEAD - Vec3::Y * 0.065, Vec3::splat(0.123));
    for i in -2..=2 {
        let z = i as f32;
        profile(
            &mut tail,
            &[
                [-0.53 + z.abs() * 0.02, 0.018, 0.017, 0.029],
                [-0.45, 0.079, 0.027, 0.032],
                [-0.23, 0.24, 0.039, 0.023],
            ],
            z * 0.046,
        );
    }
    let mut hood = Builder::default();
    let mut bill = Builder::default();
    let mut eyes = Builder::default();
    oval(
        &mut hood,
        HEAD + Vec3::new(0.014, 0.028, 0.),
        Vec3::new(0.156, 0.146, 0.141),
    );
    for side in [-1., 1.] {
        let at = |x, y, z: f32| Vec3::new(x, y, side * z);
        oval(
            &mut body,
            at(-0.025, 0.195, 0.086),
            Vec3::new(0.088, 0.117, 0.072),
        );
        let ankle = at(0., 0.024, 0.088);
        taper(&mut feet, at(-0.037, 0.137, 0.089), ankle, 0.035, 0.021);
        for toe in [-1., 0., 1.] {
            let end = at(0.069 - 0.012 * toe * toe, -0.016, 0.088 + 0.038 * toe);
            taper(&mut feet, ankle, end, 0.018, 0.012);
            taper(&mut claws, end, end + at(-0.012, -0.053, 0.), 0.013, 0.002);
        }
        taper(&mut feet, ankle, at(-0.057, -0.04, 0.085), 0.018, 0.009);
        let eye = HEAD + at(0.102, 0.037, 0.099);
        oval(&mut bill, eye, Vec3::splat(0.027));
        oval(&mut eyes, eye + at(0.009, 0., 0.014), Vec3::splat(0.016));
        taper(
            &mut hood,
            eye + at(-0.061, 0.037, 0.019),
            eye + at(0.034, 0.012, -0.029),
            0.024,
            0.014,
        );
    }
    // Deep bill with a hooked tip, all in the same moving mesh as the eyes and brow.
    profile(
        &mut bill,
        &[
            [0.181, 0.612, 0.055, 0.081],
            [0.246, 0.609, 0.047, 0.06],
            [0.292, 0.593, 0.031, 0.035],
            [0.308, 0.561, 0.024, 0.019],
        ],
        0.,
    );
    taper(
        &mut bill,
        Vec3::new(0.303, 0.566, 0.),
        Vec3::new(0.284, 0.506, 0.),
        0.023,
        0.003,
    );
    let shade = |layers: &[_]| shaded_mesh_in(layers, 0.79);
    [
        (
            shade(&[(body, [124, 71, 39]), (feet, GOLD), (claws, DARK)]),
            Part::Body,
        ),
        // The North American bald eagle alone has a white head and tail.
        (
            shade(&[(tail.clone(), CREAM)]),
            Part::BodyFor(PerchedAnimal::BaldEagle),
        ),
        (
            shade(&[(tail, [86, 58, 44])]),
            Part::BodyFor(PerchedAnimal::Raptor),
        ),
        (
            shade(&[
                (hood.clone(), CREAM),
                (bill.clone(), GOLD),
                (eyes.clone(), DARK),
            ]),
            Part::HeadFor(PerchedAnimal::BaldEagle),
        ),
        (
            shade(&[(hood, [159, 102, 54]), (bill, GOLD), (eyes, DARK)]),
            Part::HeadFor(PerchedAnimal::Raptor),
        ),
        Wing::Inner(-1.).model(),
        Wing::Outer(-1.).model(),
        Wing::Inner(1.).model(),
        Wing::Outer(1.).model(),
    ]
}

/// Each half is built out along the local span (±Z), with +X the leading edge.
/// The wrist travels with the shoulder, so both panels meet throughout the stroke.
#[derive(Clone, Copy)]
pub(super) enum Wing {
    Inner(f32),
    Outer(f32),
}

const WRIST: f32 = 0.28;

impl Wing {
    pub(super) fn pose(self, body: Transform, spread: f32) -> Transform {
        let (Self::Inner(side) | Self::Outer(side)) = self;
        let shoulder = Vec3::new(-0.155, 0.368, side * 0.124);
        let inner = Quat::from_rotation_y(side * (1.36 - 0.76 * spread))
            * Quat::from_rotation_x(-side * (0.41 + 0.19 * spread))
            * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2 * (1. - spread));
        let (joint, rotation) = match self {
            Self::Inner(_) => (shoulder, inner),
            Self::Outer(_) => {
                let wrist = shoulder + inner * (Vec3::Z * side * WRIST);
                let outer = Quat::from_rotation_y(side * (-1.56 + 1.34 * spread))
                    * Quat::from_rotation_x(side * (0.51 - 0.73 * spread))
                    * Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2 * (1. - spread));
                (wrist, outer)
            }
        };
        let mut panel = Transform::from_translation(joint).with_rotation(rotation);
        if matches!(self, Self::Outer(_)) {
            // The primaries overlap more tightly as they tuck against the tail.
            panel.scale.x = 0.64 + 0.36 * spread;
        }
        body * panel
    }

    fn model(self) -> (Mesh, Part) {
        let mut mantle = Builder::default();
        let mut feathers = Builder::default();
        let mut bars = Builder::default();
        match self {
            Self::Inner(side) => {
                oval(
                    &mut mantle,
                    Vec3::new(-0.014, 0., side * 0.12),
                    Vec3::new(0.145, 0.076, 0.217),
                );
                for i in 0..5 {
                    let z = side * i as f32 * 0.054;
                    oval(
                        &mut bars,
                        Vec3::new(-0.062, 0.044, z),
                        Vec3::new(0.101, 0.026, 0.042),
                    );
                }
            }
            Self::Outer(side) => {
                oval(
                    &mut mantle,
                    Vec3::new(0., 0., side * 0.137),
                    Vec3::new(0.132, 0.063, 0.244),
                );
                // Overlapping, flattened primaries separate into fingers toward the tips.
                for i in 0..8 {
                    let u = i as f32 / 7.;
                    let mut feather = Builder::default();
                    let length = 0.67 - 0.2 * (u - 0.76).powi(2);
                    profile(
                        &mut feather,
                        &[
                            [0.09, 0., 0.022, 0.021],
                            [0.32, 0., 0.021, 0.045],
                            [length - 0.085, 0.013, 0.012, 0.025],
                            [length, 0.028, 0.006, 0.009],
                        ],
                        0.,
                    );
                    let turn = Quat::from_rotation_y(
                        side * (-std::f32::consts::FRAC_PI_2 + (u - 0.55) * 0.35),
                    );
                    feathers.append_with(&feather, |p| {
                        turn * p + Vec3::new((u - 0.5) * 0.16, 0.015 * u, 0.)
                    });
                    oval(
                        &mut bars,
                        Vec3::new((u - 0.5) * 0.17, 0.04, side * 0.19),
                        Vec3::new(0.025, 0.021, 0.141 - 0.04 * u),
                    );
                }
            }
        }
        let mesh = shaded_mesh_in(
            &[
                (mantle, [82, 48, 32]),
                (feathers, [47, 36, 34]),
                (bars, [125, 79, 46]),
            ],
            0.79,
        );
        (mesh, Part::Wing(self))
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Perch, Seat};
    use super::*;
    use crate::{render_origin::RenderOrigin, wildlife::attention::Response};

    #[test]
    fn raptor_scans_then_tracks_a_low_pass_without_moving_its_feet() {
        let perch = Perch {
            root: Vec3::new(3., 14., -4.).as_dvec3(),
            yaw: 1.1,
            seed: 83,
            sway: 1.8,
            seat: Seat::Crown {
                rise: 2.,
                width: 1.,
                species: PerchedAnimal::Raptor,
            },
        };
        let origin = RenderOrigin::default();
        let mut response = Response::default();
        let idle = perch.pose(&origin, Vec3::splat(100.), 0., 0.1, &mut response);
        let other = perch.pose(&origin, Vec3::splat(100.), 4.6, 0.1, &mut response);
        assert!(idle.head.rotation.angle_between(other.head.rotation) > 0.4);
        for side in [-1., 1.] {
            let target = Vec3::new(3., -9., 8. * side);
            let camera = idle.body.transform_point(HEAD + target);
            for _ in 0..60 {
                perch.pose(&origin, camera, 0., 1. / 60., &mut response);
            }
            let pose = perch.pose(&origin, camera, 0., 1. / 60., &mut response);
            assert_eq!(pose.body, idle.body);
            assert_eq!(pose.branch, idle.branch);
            let neck = pose.body.transform_point(HEAD);
            assert!(pose.head.transform_point(HEAD).distance(neck) < 1e-5);
            assert!((pose.head.rotation * Vec3::X).dot((camera - neck).normalize()) > 0.99);
        }
    }

    #[test]
    fn raptor_spreads_once_after_turning_and_rearms_on_a_later_visit() {
        let perch = Perch {
            root: Default::default(),
            yaw: 0.,
            seed: 83,
            sway: 0.,
            seat: Seat::Crown {
                rise: 2.,
                width: 1.,
                species: PerchedAnimal::Raptor,
            },
        };
        let mut response = Response::default();
        let origin = RenderOrigin::default();
        let mut step = |target| perch.pose(&origin, target, 0., 1. / 60., &mut response);
        let close = Vec3::new(1., 0., 8.);
        let far = Vec3::Z * 32.;
        for _ in 0..60 {
            assert_eq!(step(far).spread, 0.);
        }
        for _ in 0..30 {
            assert_eq!(step(close).spread, 0.);
        }
        assert!((step(close).head.rotation * Vec3::X).z > 0.96);
        let mut opens = 0;
        let mut prev = 0.;
        let mut peak = 0_f32;
        for frame in 0..900 {
            // Briefly crossing the range boundary mid-stroke must not interrupt or restart it.
            let pose = step(if (42..46).contains(&frame) {
                far
            } else {
                close
            });
            if pose.spread > 0. && prev == 0. {
                opens += 1;
            }
            assert!((pose.spread - prev).abs() < 0.06);
            prev = pose.spread;
            peak = peak.max(pose.spread);
            for side in [-1., 1.] {
                let inner = Wing::Inner(side).pose(pose.body, pose.spread);
                let outer = Wing::Outer(side).pose(pose.body, pose.spread);
                assert!(
                    inner
                        .transform_point(Vec3::Z * side * WRIST)
                        .distance(outer.translation)
                        < 1e-5
                );
                let reach = outer.transform_point(Vec3::Z * side * 0.67).z * side;
                if pose.spread == 1. {
                    assert!(reach > 0.93);
                }
                if pose.spread == 0. {
                    assert!(reach < 0.21);
                }
            }
        }
        assert_eq!((opens, peak, prev), (1, 1., 0.));
        for _ in 0..200 {
            step(far);
        }
        for _ in 0..70 {
            step(close);
        }
        assert_eq!(step(close).spread, 1.);
    }
}
