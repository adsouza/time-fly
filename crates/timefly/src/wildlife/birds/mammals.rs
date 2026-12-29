//! Tree mammals, with a fixed grip on the fork and a separate head mesh.
use super::{Part, PerchedAnimal, Spot, Style};
use PerchedAnimal::*;
use bevy::prelude::*;
use timefly_core::vegetation::{kinds::PlantKind, place::Plant};
use timefly_landmarks::geometry::{Builder, oval, shaded_mesh_in, taper};

pub(super) const SPECIES: [PerchedAnimal; 4] =
    [CommonMarmoset, Koala, RingTailedLemur, ThreeToedSloth];

pub(super) fn eligible(p: &Plant) -> bool {
    p.seed.is_multiple_of(29)
        && p.height_m >= 5.
        && SPECIES.into_iter().any(|species| host(species, p.kind))
}

fn host(species: PerchedAnimal, kind: PlantKind) -> bool {
    use PlantKind::*;
    match species {
        Koala => kind == Eucalyptus,
        RingTailedLemur => matches!(kind, BroadleafTree | Acacia | Baobab),
        CommonMarmoset | ThreeToedSloth => {
            matches!(kind, BroadleafTree | VineTree | ButtressTree)
        }
        _ => false,
    }
}

pub(super) fn choose(p: &Plant, spot: Spot) -> Option<PerchedAnimal> {
    // Alternate priority where the two Brazilian ranges overlap.
    let mut candidates = SPECIES;
    if p.seed & 1 != 0 {
        candidates.reverse();
    }
    candidates
        .into_iter()
        .find(|s| host(*s, p.kind) && s.occurs(spot))
}

// The sloth hangs to one side of the supporting stem, looking out from below the fork.
pub(super) fn pose(species: PerchedAnimal) -> (Vec3, Style, f32) {
    match species {
        CommonMarmoset => (Vec3::new(0.038, 0.164, 0.), Style::Arboreal, 1.75),
        Koala => (Vec3::new(0.057, 0.442, 0.), Style::Arboreal, 0.64),
        RingTailedLemur => (Vec3::new(0.070, 0.332, 0.), Style::Arboreal, 1.22),
        ThreeToedSloth => (Vec3::new(0.136, -0.284, -0.60), Style::Sloth, 0.36),
        _ => unreachable!("tree mammal"),
    }
}

type Colour = [u8; 3];
const IVORY: Colour = [239, 230, 205];
const BLACK: Colour = [32, 26, 25];
const CHARCOAL: Colour = [65, 58, 55];
const BARK: Colour = [96, 79, 62];

/// Group coloured details into a single draw for each half of the animal.
#[derive(Default)]
struct Fur(Vec<(Builder, Colour)>);
impl Fur {
    fn layer(&mut self, colour: Colour) -> &mut Builder {
        let i = self
            .0
            .iter()
            .position(|(_, c)| *c == colour)
            .unwrap_or_else(|| {
                self.0.push((Builder::default(), colour));
                self.0.len() - 1
            });
        &mut self.0[i].0
    }
    fn blob(&mut self, colour: Colour, at: Vec3, radii: Vec3) {
        oval(self.layer(colour), at, radii);
    }
    fn limb(&mut self, colour: Colour, a: Vec3, b: Vec3, r: f32, tip: f32) {
        taper(self.layer(colour), a, b, r, tip);
    }
    fn eye(&mut self, at: Vec3, r: f32, iris: Colour) {
        self.blob(iris, at, Vec3::splat(r));
        self.blob(BLACK, at + Vec3::X * r * 0.55, Vec3::splat(r * 0.66));
        self.blob(
            IVORY,
            at + Vec3::new(1.12, 0.32, -0.18) * r,
            Vec3::splat(r * 0.16),
        );
    }
}

pub(super) fn model(species: PerchedAnimal) -> [(Mesh, Part); 2] {
    let mut body = Fur::default();
    let mut head = Fur::default();
    let centre = pose(species).0;
    match species {
        Koala => koala(&mut body, &mut head, centre),
        ThreeToedSloth => sloth(&mut body, &mut head, centre),
        CommonMarmoset | RingTailedLemur => {
            primate(&mut body, &mut head, centre, species == CommonMarmoset)
        }
        _ => unreachable!("tree mammal"),
    }
    // Use the same shading height for both halves of the animal.
    let height = centre.y.max(0.1) * 1.3;
    [
        (shaded_mesh_in(&body.0, height), Part::BodyFor(species)),
        (shaded_mesh_in(&head.0, height), Part::HeadFor(species)),
    ]
}

fn primate(body: &mut Fur, head: &mut Fur, centre: Vec3, small: bool) {
    let coat = if small {
        [146, 122, 96]
    } else {
        [151, 147, 143]
    };
    let trim = if small { [177, 161, 140] } else { IVORY };
    let size = if small { 0.49 } else { 1. };
    let v = |x, y, z| Vec3::new(x, y, z) * size;
    body.blob(coat, v(-0.029, 0.163, 0.), v(0.099, 0.157, 0.091));
    body.blob(trim, v(0.034, 0.185, 0.), v(0.065, 0.119, 0.078));
    // Alternating bands run continuously down the tail as it curls past the fork.
    let tail = |t: f32| {
        v(
            -0.08 - 0.20 * (3.7 * t).sin() - 0.11 * t,
            0.115 - 0.52 * t,
            -0.11 * t,
        )
    };
    for i in 0..26 {
        let t = i as f32 / 26.;
        let colour = if i % 2 == 0 { trim } else { BLACK };
        let r = (0.031 - 0.01 * t) * size;
        body.limb(colour, tail(t), tail(t + 1. / 26.), r, r);
    }
    body.blob(BLACK, tail(1.), Vec3::splat(0.021 * size));
    if small {
        for y in [0.13, 0.16, 0.19, 0.22] {
            body.blob(CHARCOAL, v(-0.10, y, 0.), v(0.03, 0.007, 0.075));
        }
    }
    head.blob(
        if small { CHARCOAL } else { IVORY },
        centre,
        v(0.083, 0.082, 0.083),
    );
    for s in [-1., 1.] {
        let z = 0.071 * s;
        body.blob(coat, v(-0.015, 0.082, z), v(0.085, 0.076, 0.043));
        body.blob(trim, v(0.018, 0.017, z), v(0.052, 0.021, 0.024));
        body.limb(
            coat,
            v(0.014, 0.255, z),
            v(0.066, 0.14, z * 1.36),
            0.033 * size,
            0.024 * size,
        );
        body.blob(coat, v(0.066, 0.145, z * 1.36), Vec3::splat(0.027 * size));
        body.limb(
            trim,
            v(0.066, 0.15, z * 1.36),
            v(0.006, 0.016, z * 1.74),
            0.026 * size,
            0.015 * size,
        );
        body.blob(CHARCOAL, v(0.013, 0.006, z * 1.74), v(0.027, 0.013, 0.018));
        if small {
            // Common marmosets have white ear fans and a white forehead blaze.
            for i in -2..=2 {
                let a = i as f32 * 0.38;
                head.limb(
                    IVORY,
                    centre + v(0., 0., s * 0.061),
                    centre + v(-0.013, 0.092 * a.sin(), s * (0.072 + 0.065 * a.cos())),
                    0.028 * size,
                    0.008 * size,
                );
            }
        } else {
            head.limb(
                IVORY,
                centre + v(-0.012, 0.036, s * 0.058),
                centre + v(-0.026, 0.1, s * 0.08),
                0.035,
                0.01,
            );
            head.blob(
                [160, 111, 100],
                centre + v(0.004, 0.064, s * 0.071),
                v(0.012, 0.021, 0.016),
            );
        }
        let eye = centre + v(0.065, 0.012, s * 0.038);
        head.blob(BLACK, eye, v(0.019, 0.032, 0.028));
        head.eye(
            eye + v(0.013, 0., 0.),
            0.017 * size,
            if small { [157, 89, 42] } else { [250, 156, 29] },
        );
    }
    if small {
        head.blob(IVORY, centre + v(0.062, 0.051, 0.), v(0.009, 0.021, 0.021));
        head.blob(
            [198, 153, 126],
            centre + v(0.075, -0.023, 0.),
            v(0.023, 0.024, 0.040),
        );
        head.blob(BLACK, centre + v(0.094, -0.014, 0.), v(0.008, 0.009, 0.015));
    } else {
        head.blob(IVORY, centre + v(0.083, -0.032, 0.), v(0.055, 0.036, 0.041));
        head.blob(BLACK, centre + v(0.12, -0.027, 0.), v(0.03, 0.025, 0.032));
    }
}

fn koala(body: &mut Fur, head: &mut Fur, c: Vec3) {
    let grey = [140, 139, 139];
    let v = Vec3::new;
    // The seated koala hugs the upward tine between its forepaws.
    body.limb(BARK, v(0., -0.05, 0.), v(0.194, 0.32, 0.), 0.054, 0.029);
    body.blob(grey, v(-0.048, 0.196, 0.), v(0.152, 0.216, 0.145));
    body.blob(IVORY, v(0.036, 0.224, 0.), v(0.088, 0.163, 0.120));
    head.blob(grey, c, v(0.139, 0.139, 0.165));
    for s in [-1., 1.] {
        let z = 0.108 * s;
        body.blob(grey, v(-0.02, 0.095, z), v(0.124, 0.098, 0.073));
        body.blob(grey, v(0.01, 0.292, z), v(0.065, 0.076, 0.063));
        body.blob(grey, v(0.108, 0.175, z), Vec3::splat(0.048));
        body.limb(grey, v(0., 0.305, z), v(0.108, 0.175, z), 0.061, 0.046);
        body.limb(
            grey,
            v(0.108, 0.175, z),
            v(0.163, 0.218, s * 0.034),
            0.047,
            0.04,
        );
        body.blob(CHARCOAL, v(0.17, 0.22, s * 0.033), v(0.039, 0.034, 0.029));
        body.blob(CHARCOAL, v(0.084, 0.034, z), v(0.048, 0.035, 0.039));
        let ear = c + v(-0.047, 0.085, s * 0.153);
        head.blob(grey, ear, v(0.06, 0.094, 0.083));
        head.blob(IVORY, ear + v(0.037, 0., 0.), v(0.035, 0.068, 0.062));
        for i in -3..=3 {
            let a = i as f32 * 0.43;
            let d = v(0., a.sin(), s * a.cos());
            head.limb(IVORY, ear + d * 0.049, ear + d * 0.101, 0.024, 0.003);
        }
        head.eye(c + v(0.112, 0.018, s * 0.084), 0.017, CHARCOAL);
    }
    head.blob(IVORY, c + v(0.096, -0.057, 0.), v(0.051, 0.057, 0.081));
    head.blob(BLACK, c + v(0.14, -0.011, 0.), v(0.042, 0.07, 0.046));
}

fn sloth(body: &mut Fur, head: &mut Fur, c: Vec3) {
    let v = Vec3::new;
    let coat = [145, 135, 105];
    let umber = [83, 60, 47];
    // Extend the crossbar beyond the stem. All four hooked feet wrap over it.
    body.limb(BARK, v(0., -0.05, -0.24), v(0., -0.05, -0.98), 0.052, 0.037);
    body.blob(coat, v(-0.045, -0.338, -0.60), v(0.20, 0.138, 0.147));
    body.blob(umber, v(0.085, -0.338, -0.60), v(0.108, 0.089, 0.110));
    for s in [-1., 1.] {
        for front in [false, true] {
            let (x, z) = if front { (0.082, 0.20) } else { (-0.16, 0.105) };
            let elbow = v(x * 1.55, -0.181, -0.60 + s * z);
            let grip = v(x.signum() * 0.043, -0.047, elbow.z);
            body.limb(coat, v(x, -0.33, -0.6 + s * 0.083), elbow, 0.063, 0.041);
            body.blob(coat, elbow, Vec3::splat(0.044));
            body.limb(coat, elbow, grip, 0.042, 0.028);
            body.blob(coat, grip, Vec3::splat(0.029));
            for toe in -1..=1 {
                let dz = Vec3::Z * toe as f32 * 0.014;
                let hook = v(grip.x * 0.44, 0.005, grip.z) + dz;
                body.limb(IVORY, grip + dz, hook, 0.009, 0.007);
                body.limb(
                    IVORY,
                    hook,
                    v(-grip.x * 0.48, -0.003, grip.z) + dz,
                    0.007,
                    0.003,
                );
            }
        }
    }
    head.blob(coat, c, v(0.096, 0.103, 0.108));
    head.blob([230, 201, 154], c + v(0.05, 0., 0.), v(0.064, 0.083, 0.094));
    for s in [-1., 1.] {
        let eye = c + v(0.102, 0.011, s * 0.042);
        head.blob(umber, eye - v(0.007, 0., 0.), v(0.017, 0.023, 0.025));
        head.limb(
            umber,
            eye - v(0.012, 0., 0.),
            c + v(0.043, -0.019, s * 0.091),
            0.02,
            0.009,
        );
        head.eye(eye + Vec3::X * 0.005, 0.013, CHARCOAL);
        head.limb(
            umber,
            c + v(0.106, -0.039, 0.),
            c + v(0.094, -0.029, s * 0.046),
            0.003,
            0.002,
        );
    }
    head.blob(BLACK, c + v(0.111, -0.009, 0.), v(0.016, 0.012, 0.021));
}

#[cfg(test)]
mod tests {
    use super::super::{Perch, RenderOrigin, Response, Seat};
    use super::*;

    #[test]
    fn koalas_need_eucalyptus_and_sloths_need_forest_trees() {
        use PlantKind::*;
        assert!(host(Koala, Eucalyptus));
        assert!(!host(Koala, BroadleafTree));
        assert!(host(ThreeToedSloth, VineTree));
        assert!(!host(ThreeToedSloth, Acacia));
        for species in SPECIES {
            assert!(!host(species, Palm));
        }
    }

    #[test]
    fn tree_mammals_watch_the_fly_without_moving_their_grip() {
        let origin = RenderOrigin::default();
        for species in SPECIES {
            let perch = Perch {
                root: default(),
                yaw: 1.23,
                seed: 29,
                sway: 0.,
                seat: Seat::Crown {
                    rise: 2.,
                    width: 1.,
                    species,
                },
            };
            let mut response = Response::default();
            let idle = perch.pose(&origin, Vec3::X * 20., 0., 0.05, &mut response);
            let pivot = pose(species).0;
            let joint = idle.body.transform_point(pivot);
            for z in [-3., 3.] {
                let camera = joint + idle.body.rotation * Vec3::new(2., -2., z);
                for _ in 0..50 {
                    perch.pose(&origin, camera, 0., 0.05, &mut response);
                }
                let near = perch.pose(&origin, camera, 0., 0.05, &mut response);
                assert_eq!(near.body, idle.body);
                assert!(near.head.transform_point(pivot).distance(joint) < 1e-5);
                assert!(
                    (near.head.rotation * Vec3::X).dot((camera - joint).normalize()) > 0.99,
                    "{species:?}"
                );
            }
            for _ in 0..60 {
                perch.pose(&origin, Vec3::X * 20., 0., 0.05, &mut response);
            }
            assert_eq!(response.weight, 0.);
        }
    }
}
