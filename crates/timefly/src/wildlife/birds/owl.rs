//! African scops owl. The face, bill and ear tufts swivel together above the ruff.
use super::{Part, PerchedAnimal};
use bevy::prelude::*;
use timefly_core::vegetation::{kinds::PlantKind, place::Plant};
use timefly_landmarks::geometry::{Builder, oval, shaded_mesh_in, taper};

pub(super) const HEAD: Vec3 = Vec3::new(0.008, 0.163, 0.);

pub(super) fn eligible(p: &Plant) -> bool {
    p.seed.is_multiple_of(23)
        && p.height_m >= 4.
        && matches!(
            p.kind,
            PlantKind::Acacia | PlantKind::Baobab | PlantKind::BroadleafTree
        )
}

pub(super) fn model() -> [(Mesh, Part); 2] {
    const BARK: [u8; 3] = [123, 102, 84];
    const BUFF: [u8; 3] = [212, 191, 155];
    const UMBER: [u8; 3] = [68, 51, 42];
    const BLACK: [u8; 3] = [22, 19, 19];
    let v = Vec3::new;
    let mut mantle = Builder::default();
    let mut breast = Builder::default();
    let mut streaks = Builder::default();
    let mut toes = Builder::default();
    let mut crown = Builder::default();
    let mut mask = Builder::default();
    let mut discs = Builder::default();
    let mut gold = Builder::default();
    let mut dark = Builder::default();
    let mut light = Builder::default();

    oval(&mut mantle, v(-0.009, 0.085, 0.), v(0.053, 0.071, 0.051));
    oval(&mut breast, v(0.014, 0.084, 0.), v(0.038, 0.063, 0.044));
    for i in -2..=2 {
        let z = i as f32 * 0.009;
        taper(
            &mut streaks,
            v(-0.036, 0.073, z),
            v(-0.088, -0.016, z),
            0.014,
            0.005,
        );
        let x = 0.052 - 8. * z * z;
        for y in [0.060, 0.093] {
            let y = y + 0.004 * (i % 2) as f32;
            taper(
                &mut streaks,
                v(x, y + 0.011, z),
                v(x - 0.003, y - 0.011, z),
                0.0026,
                0.0005,
            );
        }
    }
    oval(&mut crown, HEAD, v(0.049, 0.048, 0.059));
    for s in [-1., 1.] {
        // Folded primaries, pale scapular spots and toes around the fork.
        oval(
            &mut mantle,
            v(-0.018, 0.087, s * 0.041),
            v(0.040, 0.052, 0.017),
        );
        for i in 0..3 {
            let d = i as f32 * 0.012;
            taper(
                &mut streaks,
                v(-d, 0.09, s * 0.051),
                v(-0.055 - d, 0.010 + d, s * 0.032),
                0.009,
                0.003,
            );
            oval(
                &mut breast,
                v(0.006 - d, 0.108 - d, s * (0.052 + 0.2 * d)),
                v(0.006, 0.004, 0.005),
            );
        }
        let z = s * 0.02;
        taper(&mut toes, v(0., 0.048, z), v(0., 0.004, z), 0.010, 0.005);
        for offset in [-0.005, 0.005] {
            taper(
                &mut toes,
                v(0., 0.004, z),
                v(0.029, -0.010, z + offset),
                0.005,
                0.002,
            );
        }
        taper(
            &mut toes,
            v(0., 0.004, z),
            v(-0.026, -0.009, z),
            0.005,
            0.002,
        );

        // The dark disc rims meet above the short, hooked bill.
        taper(
            &mut crown,
            HEAD + v(-0.006, 0.028, s * 0.033),
            HEAD + v(-0.014, 0.068, s * 0.049),
            0.017,
            0.002,
        );
        let eye = HEAD + v(0.035, 0., s * 0.023);
        oval(&mut mask, eye, v(0.015, 0.037, 0.030));
        oval(&mut discs, eye + Vec3::X * 0.004, v(0.013, 0.032, 0.026));
        oval(&mut dark, eye + Vec3::X * 0.014, v(0.007, 0.016, 0.016));
        oval(&mut gold, eye + Vec3::X * 0.018, v(0.005, 0.0135, 0.0135));
        oval(&mut dark, eye + Vec3::X * 0.021, v(0.004, 0.009, 0.009));
        oval(
            &mut light,
            eye + v(0.025, 0.004, -0.003),
            Vec3::splat(0.0022),
        );
        taper(
            &mut light,
            HEAD + v(0.052, 0.011, 0.),
            HEAD + v(0.033, 0.026, s * 0.039),
            0.0055,
            0.002,
        );
    }
    taper(
        &mut dark,
        HEAD + v(0.051, -0.004, 0.),
        HEAD + v(0.062, -0.022, 0.),
        0.009,
        0.004,
    );
    taper(
        &mut dark,
        HEAD + v(0.062, -0.022, 0.),
        HEAD + v(0.057, -0.031, 0.),
        0.004,
        0.0005,
    );
    let shade = |layers: &[_]| shaded_mesh_in(layers, 0.23);
    [
        (
            shade(&[
                (mantle, BARK),
                (breast, BUFF),
                (streaks, UMBER),
                (toes, [147, 124, 96]),
            ]),
            Part::BodyFor(PerchedAnimal::AfricanScopsOwl),
        ),
        (
            shade(&[
                (crown, BARK),
                (mask, UMBER),
                (discs, BUFF),
                (gold, [255, 192, 25]),
                (dark, BLACK),
                (light, [255, 244, 216]),
            ]),
            Part::HeadFor(PerchedAnimal::AfricanScopsOwl),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::super::{Perch, RenderOrigin, Response, Seat};
    use super::*;

    #[test]
    fn owl_looks_over_either_shoulder_then_resumes_scanning() {
        let perch = Perch {
            root: default(),
            yaw: 0.7,
            seed: 23,
            sway: 0.,
            seat: Seat::Crown {
                rise: 1.,
                width: 1.,
                species: PerchedAnimal::AfricanScopsOwl,
            },
        };
        let origin = RenderOrigin::default();
        let mut response = Response::default();
        let far = Vec3::X * 20.;
        let idle = perch.pose(&origin, far, 0., 0.05, &mut response);
        let joint = idle.body.transform_point(HEAD);
        for side in [1., -1.] {
            let camera = joint + idle.body.rotation * Vec3::new(-3., -1., side * 4.);
            let first = perch.pose(&origin, camera, 0., 0.05, &mut response);
            assert!(first.head.rotation.angle_between(idle.head.rotation) < 0.6);
            for _ in 0..24 {
                perch.pose(&origin, camera, 0., 0.05, &mut response);
            }
            let pose = perch.pose(&origin, camera, 0., 0.05, &mut response);
            assert_eq!(pose.body, idle.body);
            assert!(pose.head.transform_point(HEAD).distance(joint) < 1e-5);
            assert!((pose.head.rotation * Vec3::X).dot((camera - joint).normalize()) > 0.99);
            for _ in 0..60 {
                perch.pose(&origin, far, 0., 0.05, &mut response);
            }
            let relaxed = perch.pose(&origin, far, 0., 0.05, &mut response);
            assert_eq!(relaxed.head, idle.head);
        }
    }
}
