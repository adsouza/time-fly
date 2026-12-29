//! Rainforest parrots. Folded wing colours and tail length distinguish the three silhouettes.
use super::{Part, PerchedAnimal};
use bevy::prelude::*;
use timefly_core::vegetation::{kinds::PlantKind, place::Plant};
use timefly_landmarks::geometry::{Builder, oval, profile, shaded_mesh_in, taper};

pub(super) const HEAD: Vec3 = Vec3::new(0.065, 0.365, 0.);

pub(super) fn eligible(p: &Plant) -> bool {
    p.seed.is_multiple_of(19)
        && p.height_m >= 8.
        && matches!(
            p.kind,
            PlantKind::BroadleafTree | PlantKind::VineTree | PlantKind::ButtressTree
        )
}

pub(super) fn model(species: PerchedAnimal) -> [(Mesh, Part); 2] {
    use PerchedAnimal::*;
    const RED: [u8; 3] = [222, 35, 32];
    const BLUE: [u8; 3] = [24, 84, 198];
    const BLACK: [u8; 3] = [28, 27, 34];
    const PALE: [u8; 3] = [247, 237, 210];
    // The eclectus is the green male. Greys have a short scarlet tail.
    let (plumage, band, flights, tail, cheek, bill, length) = match species {
        ScarletMacaw => (RED, [255, 196, 23], BLUE, RED, PALE, [241, 207, 161], 0.64),
        AfricanGrey => (
            [147, 151, 161],
            [110, 115, 128],
            [65, 71, 85],
            RED,
            PALE,
            BLACK,
            0.32,
        ),
        Eclectus => (
            [56, 177, 61],
            [29, 132, 64],
            BLUE,
            [37, 124, 60],
            [61, 165, 59],
            [255, 135, 23],
            0.37,
        ),
        _ => unreachable!("a parrot model"),
    };
    let mut body = Builder::default();
    let mut coverts = Builder::default();
    let mut tips = Builder::default();
    let mut train = Builder::default();
    let mut feet = Builder::default();
    let mut crown = Builder::default();
    let mut face = Builder::default();
    let mut beak = Builder::default();
    let mut dark = Builder::default();
    let mut iris = Builder::default();

    profile(
        &mut body,
        &[
            [-0.22, 0.117, 0.026, 0.041],
            [-0.115, 0.18, 0.104, 0.088],
            [-0.02, 0.214, 0.138, 0.118],
            [0.079, 0.225, 0.118, 0.098],
            [0.137, 0.232, 0.057, 0.048],
            [0.145, 0.24, 0.024, 0.018],
        ],
        0.,
    );
    oval(&mut body, HEAD - Vec3::Y * 0.058, Vec3::splat(0.086));
    for i in -2..=2 {
        let z = i as f32;
        let t = length * (1. - 0.12 * z.abs());
        profile(
            &mut train,
            &[
                [-t, 0.241 - t * 0.56, 0.006, 0.009],
                [-t + 0.05, 0.265 - t * 0.56, 0.013, 0.019],
                [-0.14, 0.164, 0.032, 0.023],
            ],
            z * 0.029,
        );
    }
    oval(&mut crown, HEAD, Vec3::new(0.106, 0.109, 0.099));
    for side in [-1., 1.] {
        let at = |x, y, z: f32| Vec3::new(x, y, z * side);
        let ankle = at(0., 0.019, 0.054);
        taper(&mut feet, at(-0.024, 0.119, 0.057), ankle, 0.021, 0.014);
        // Two toes wrap each way around the fork.
        for dir in [-1., 1.] {
            for toe in [-1., 1.] {
                let end = at(0.051 * dir, -0.019, 0.054 + toe * 0.018);
                taper(&mut feet, ankle, end, 0.011, 0.008);
                taper(
                    &mut feet,
                    end,
                    end + at(-dir * 0.008, -0.036, 0.),
                    0.008,
                    0.002,
                );
            }
        }
        profile(
            &mut tips,
            &[
                [-0.295, 0.092, 0.008, 0.01],
                [-0.198, 0.158, 0.045, 0.025],
                [-0.084, 0.218, 0.065, 0.035],
                [0.006, 0.233, 0.03, 0.019],
            ],
            side * 0.089,
        );
        oval(
            &mut coverts,
            at(-0.079, 0.221, 0.104),
            Vec3::new(0.113, 0.063, 0.039),
        );
        oval(
            &mut body,
            at(-0.015, 0.264, 0.102),
            Vec3::new(0.094, 0.064, 0.046),
        );
        oval(
            &mut face,
            HEAD + at(0.045, -0.005, 0.073),
            Vec3::new(0.061, 0.055, 0.026),
        );
        let eye = HEAD + at(0.052, 0.013, 0.095);
        oval(&mut iris, eye, Vec3::splat(0.017));
        oval(&mut dark, eye + at(0.004, 0., 0.008), Vec3::splat(0.011));
    }
    // Deep upper mandible curling down over a short dark lower jaw.
    profile(
        &mut beak,
        &[
            [0.132, 0.359, 0.052, 0.068],
            [0.177, 0.347, 0.057, 0.061],
            [0.21, 0.326, 0.041, 0.042],
            [0.225, 0.302, 0.023, 0.024],
        ],
        0.,
    );
    oval(
        &mut dark,
        Vec3::new(0.159, 0.298, 0.),
        Vec3::new(0.043, 0.032, 0.046),
    );
    taper(
        &mut dark,
        Vec3::new(0.217, 0.305, 0.),
        Vec3::new(0.199, 0.258, 0.),
        0.024,
        0.003,
    );
    let shade = |parts: &[_]| shaded_mesh_in(parts, 0.475);
    [
        (
            shade(&[
                (body, plumage),
                (coverts, band),
                (tips, flights),
                (train, tail),
                (feet, [72, 65, 69]),
            ]),
            Part::BodyFor(species),
        ),
        (
            shade(&[
                (crown, plumage),
                (face, cheek),
                (beak, bill),
                (iris, [249, 196, 79]),
                (dark, BLACK),
            ]),
            Part::HeadFor(species),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::super::{Perch, RenderOrigin, Response, Seat};
    use super::*;

    #[test]
    fn parrots_track_the_fly_about_their_own_neck() {
        for species in PerchedAnimal::PARROTS {
            let perch = Perch {
                root: default(),
                yaw: 0.6,
                seed: 19,
                sway: 0.,
                seat: Seat::Crown {
                    rise: 3.,
                    width: 2.,
                    species,
                },
            };
            let origin = RenderOrigin::default();
            let mut response = Response::default();
            let camera = Vec3::new(2., -3., 4.);
            for _ in 0..60 {
                perch.pose(&origin, camera, 0., 1. / 60., &mut response);
            }
            let pose = perch.pose(&origin, camera, 0., 1. / 60., &mut response);
            let joint = pose.body.transform_point(HEAD);
            assert!(pose.head.transform_point(HEAD).distance(joint) < 1e-5);
            assert!((pose.head.rotation * Vec3::X).dot((camera - joint).normalize()) > 0.96);
        }
    }
}
