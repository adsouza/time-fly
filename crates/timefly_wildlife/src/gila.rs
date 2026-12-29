//! The Gila monster: half a metre of stout lizard, its fat tail a fifth of it, black from the
//! snout to the eyes and on its feet, and banded and blotched in pink and black everywhere else
//! ([Animal Diversity Web](https://animaldiversity.org/accounts/Heloderma_suspectum/)). Its beads
//! and their colours are painted in the shader ([`Skin::Beads`], [`Pattern::Gila`]).

use super::coat::{Coat, Pattern, Skin};
use super::*;
use Vec3 as V;
use timefly_geom::loft;

const PINK: [u8; 3] = [233, 141, 104];
const BLACK: [u8; 3] = [36, 31, 30];
const EYE: [u8; 3] = [16, 13, 12];
const TONGUE: [u8; 3] = [168, 62, 84];

/// Rings along the body, and the points round each.
const STEP_M: f32 = 0.009;
const COLS: usize = 18;

/// The body from the tail's tip to the neck, and the head: x, height, half height and half width.
const BODY: [[f32; 4]; 10] = [
    [-0.268, 0.011, 0.003, 0.003],
    [-0.258, 0.013, 0.010, 0.010],
    [-0.215, 0.019, 0.018, 0.019],
    [-0.165, 0.022, 0.020, 0.021],
    [-0.125, 0.024, 0.017, 0.019],
    [-0.080, 0.029, 0.021, 0.031],
    [-0.010, 0.032, 0.028, 0.044],
    [0.055, 0.032, 0.026, 0.040],
    [0.100, 0.033, 0.021, 0.028],
    [0.135, 0.036, 0.018, 0.024],
];
const HEAD: [[f32; 4]; 7] = [
    [0.112, 0.035, 0.014, 0.018],
    [0.128, 0.036, 0.020, 0.028],
    [0.152, 0.037, 0.022, 0.035],
    [0.178, 0.036, 0.019, 0.031],
    [0.205, 0.033, 0.014, 0.022],
    [0.224, 0.030, 0.009, 0.013],
    [0.233, 0.029, 0.002, 0.003],
];
/// Where the pink of the head ends and the black face begins.
const FACE_FROM: f32 = 0.168;
/// The joint the head turns about.
const NECK: V = V::new(0.118, 0.036, 0.);

/// How far it lies to one side at `x`: the tail curls round, and the body bends a little.
fn bend(p: V) -> V {
    let tail = (-0.1 - p.x).max(0.);
    p + V::Z * (0.014 * (p.x * 17.).sin() * (1. - (p.x / 0.1).clamp(0., 1.)) + 2.6 * tail * tail)
}

/// A leg: thick, bent out and back at the elbow, on a broad foot with five blunt toes.
fn leg(b: &mut Builder, front: bool, side: f32) {
    let at = |x: f32, y, z: f32| bend(V::new(x, y, 0.)) + V::Z * z * side;
    let (root, way) = if front { (0.068, 1.) } else { (-0.085, -1.) };
    let shoulder = at(root, 0.031, 0.022);
    let elbow = at(root - 0.012 * way, 0.030, 0.062);
    let wrist = at(root + 0.014, 0.010, 0.078);
    taper(b, shoulder, elbow, 0.0165, 0.0125);
    oval(b, elbow, V::splat(0.0128));
    taper(b, elbow, wrist, 0.0125, 0.0095);
    let palm = wrist + V::new(0.006, -0.004, 0.001 * side);
    oval(b, palm, V::new(0.013, 0.006, 0.011));
    for k in -2..=2 {
        let (s, c) = (0.42 * k as f32 + 0.2 * side).sin_cos();
        let tip = palm + V::new(0.026 * c, -0.003, 0.026 * s);
        taper(b, palm, tip, 0.0042, 0.0016);
    }
}

pub fn model() -> Model {
    let [
        mut body,
        mut limbs,
        mut nape,
        mut face,
        mut eyes,
        mut tongue,
    ] = std::array::from_fn(|_| Builder::default());
    let mut trunk = Builder::default();
    loft(&mut trunk, &BODY, STEP_M, COLS);
    body.append_with(&trunk, bend);
    for side in [-1., 1.] {
        leg(&mut limbs, true, side);
        leg(&mut limbs, false, side);
    }
    let cut = timefly_geom::section_through(&HEAD, FACE_FROM);
    let split = HEAD.iter().filter(|s| s[0] < FACE_FROM).count();
    let back: Vec<_> = HEAD[..split].iter().copied().chain([cut]).collect();
    let front: Vec<_> = [cut].into_iter().chain(HEAD[split..].to_vec()).collect();
    loft(&mut nape, &back, STEP_M, COLS);
    loft(&mut face, &front, STEP_M, COLS);
    for side in [-1., 1.] {
        oval(
            &mut eyes,
            V::new(0.185, 0.043, 0.0245 * side),
            V::splat(0.0042),
        );
        // The fork rests in the mouth and slides out with the turned head.
        taper(
            &mut tongue,
            V::new(0.140, 0.027, 0.),
            V::new(0.155, 0.026, 0.005 * side),
            0.0024,
            0.0008,
        );
    }
    taper(
        &mut tongue,
        V::new(0.116, 0.028, 0.),
        V::new(0.141, 0.027, 0.),
        0.0032,
        0.0026,
    );
    let look = Motion::Head(NECK, Style::Hunter);
    let beads = |b, colour, pattern, motion| {
        let Painted(mesh, colour, _) = painted(b, colour);
        let coat = Coat::new(pattern, 0.).with_skin(Skin::Beads);
        (Painted(mesh, colour, coat), motion)
    };
    vec![
        beads(body, PINK, Pattern::Gila, Motion::Still),
        beads(limbs, BLACK, Pattern::Plain, Motion::Still),
        beads(nape, PINK, Pattern::Gila, look),
        beads(face, BLACK, Pattern::Plain, look),
        (painted(eyes, EYE), look),
        (painted(tongue, TONGUE), Motion::Tongue),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(parts: &[&(Painted, Motion)]) -> (V, V) {
        parts
            .iter()
            .filter_map(|(Painted(mesh, ..), _)| {
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()
            })
            .flatten()
            .fold((V::MAX, V::MIN), |(lo, hi), &p| {
                (lo.min(p.into()), hi.max(p.into()))
            })
    }

    #[test]
    fn it_is_half_a_metre_long_and_lies_on_the_ground() {
        let model = model();
        let (lo, hi) = span(&model.iter().collect::<Vec<_>>());
        let long = hi.x - lo.x;
        assert!((0.45..0.56).contains(&long), "{long}");
        assert!(lo.y.abs() < 0.006, "{lo}");
        assert!(hi.y < 0.08, "{hi}");
        // Broader than it is high.
        assert!(hi.z - lo.z > 2. * hi.y, "{lo} {hi}");
    }

    #[test]
    fn its_face_and_feet_are_black_and_the_rest_is_blotched() {
        let model = model();
        let patterned = model.iter().filter(|(Painted(_, _, coat), _)| {
            assert!(coat.skin == Skin::Beads || coat.skin == Skin::Smooth);
            coat.pattern == Pattern::Gila
        });
        let (lo, hi) = span(&patterned.collect::<Vec<_>>());
        assert!(lo.x < -0.25 && (0.15..0.18).contains(&hi.x), "{lo} {hi}");
    }

    #[test]
    fn its_tongue_rests_in_its_mouth() {
        let model = model();
        let of = |tongue: bool| {
            let parts = model
                .iter()
                .filter(|(_, m)| matches!(m, Motion::Tongue) == tongue);
            span(&parts.collect::<Vec<_>>())
        };
        assert!(of(true).1.x < of(false).1.x - 0.05);
    }
}
