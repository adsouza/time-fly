//! *Spinosaurus*, in metres and facing +X: a long low body on short hind legs, a sail on its back, a
//! deep tail like a paddle, and the jaws of a fisher with a fish in them now and then.

use super::*;
use limbs::{Girth, Leg, Limb};
use timefly_core::fauna::ancient::Ancient;

pub const SPINOSAUR: usize = Ancient::Spinosaur as usize;

/// The rings from the tail's tip to the snout's.
const BODY: [[f32; 4]; 21] = [
    [-7.1, 1.66, 0.03, 0.02],
    [-6., 1.7, 0.12, 0.05],
    [-4.8, 1.77, 0.2, 0.1],
    [-3.6, 1.87, 0.28, 0.17],
    [-2.4, 1.96, 0.39, 0.28],
    [-1.4, 2.03, 0.51, 0.41],
    [-0.4, 2.06, 0.64, 0.52],
    [0.6, 2.02, 0.73, 0.59],
    [1.5, 1.99, 0.73, 0.58],
    [2.25, 2.06, 0.6, 0.46],
    [2.8, 2.23, 0.43, 0.32],
    [3.25, 2.47, 0.33, 0.24],
    [3.7, 2.71, 0.28, 0.2],
    [4.1, 2.85, 0.265, 0.195],
    [4.35, 2.87, 0.285, 0.215],
    [4.7, 2.83, 0.265, 0.185],
    [5.15, 2.73, 0.19, 0.125],
    [5.65, 2.62, 0.14, 0.092],
    // The rosette at the snout's end.
    [5.98, 2.56, 0.145, 0.108],
    [6.22, 2.51, 0.125, 0.1],
    [6.36, 2.48, 0.07, 0.06],
];
/// The rings the tail and the head turn about.
const TURNS: [usize; 2] = [5, 13];
const LEG: Limb = Limb {
    hip: Vec3::new(-0.05, 1.86, 0.36),
    knee: Vec3::new(0.5, 1.22, 0.5),
    ankle: Vec3::new(-0.24, 0.66, 0.45),
    ball: Vec3::new(0.12, 0., 0.45),
};
/// The hinge of its jaws.
const HINGE: Vec3 = Vec3::new(4.42, 2.64, 0.);

/// A leg on `side`: short and stout, on long flat toes.
fn leg(side: f32) -> Leg {
    let at = |p: Vec3| p * Vec3::new(1., 1., side);
    let limb = Limb {
        hip: at(LEG.hip),
        knee: at(LEG.knee),
        ankle: at(LEG.ankle),
        ball: at(LEG.ball),
    };
    let mut leg = Leg::new(
        limb,
        Girth {
            hip: 0.44,
            knee: 0.25,
            ankle: 0.14,
        },
    );
    let pad = limb.ball + Vec3::Y * 0.1;
    taper(&mut leg.foot, limb.ankle, pad, 0.14, 0.12);
    oval(&mut leg.foot, pad, Vec3::new(0.18, 0.1, 0.16));
    for (long, out) in [(0.44, -0.24), (0.55, 0.), (0.44, 0.24)] {
        let toe = pad + Vec3::new(long, -0.045, out);
        taper(&mut leg.foot, pad, toe, 0.095, 0.05);
        let claw = toe + Vec3::new(0.16, -0.04, 0.2 * out);
        taper(&mut leg.claws, toe, claw, 0.042, 0.008);
    }
    leg
}

/// An arm on `side`, long for its kin's, with a great hooked claw on the thumb.
fn arm(side: f32, skin: &mut Builder, dark: &mut Builder) {
    let at = |x, y, z: f32| Vec3::new(x, y, z * side);
    let (shoulder, elbow, wrist) = (
        at(2.2, 1.78, 0.44),
        at(1.92, 1.22, 0.6),
        at(2.36, 0.88, 0.52),
    );
    oval(skin, shoulder, Vec3::new(0.27, 0.3, 0.17));
    taper(skin, shoulder, elbow, 0.17, 0.115);
    taper(skin, elbow, wrist, 0.12, 0.075);
    for (reach, out, hook) in [(0.15, -0.12, 0.3), (0.26, 0., 0.2), (0.24, 0.09, 0.17)] {
        let knuckle = wrist + at(reach, -0.1, out);
        taper(skin, wrist, knuckle, 0.06, 0.04);
        let mid = knuckle + at(0.55 * hook, -0.25 * hook, 0.);
        taper(dark, knuckle, mid, 0.042, 0.03);
        taper(
            dark,
            mid,
            mid + at(0.1 * hook, -0.6 * hook, 0.),
            0.03,
            0.004,
        );
    }
}

/// How high (m) the sail stands over the back at `x`, and the tail's fin.
fn sail(x: f32) -> f32 {
    // Steep before the shoulders, highest behind the middle, down to the hips.
    let t = ((x + 1.25) / (2.95 + 1.25)).clamp(0., 1.);
    1.72 * (1. - (2. * t - 1.).abs().powf(3.2)).max(0.).powf(0.75)
        * (1. - 0.12 * (9. * t).sin().abs())
}

fn fin(x: f32) -> f32 {
    let t = ((x + 7.05) / (7.05 - 1.35)).clamp(0., 1.);
    0.62 * (std::f32::consts::PI * t).sin().max(0.).powf(0.55)
}

/// The back's ridge at `x`, or the underside's.
fn edge(x: f32, up: f32) -> Vec3 {
    let i = BODY.partition_point(|r| r[0] < x).clamp(1, BODY.len() - 1);
    let [a, b] = [BODY[i - 1], BODY[i]];
    let t = ((x - a[0]) / (b[0] - a[0])).clamp(0., 1.);
    let [y, h] = [1, 2].map(|k| a[k] + t * (b[k] - a[k]));
    Vec3::new(x, y + up * 0.92 * h, 0.)
}

/// A sheet of skin on spines from `from` to `to`, `high` over the body's edge, `up` or down.
fn web(b: &mut Builder, [from, to]: [f32; 2], up: f32, high: impl Fn(f32) -> f32) {
    const SPINES: usize = 26;
    let rows: Vec<[Vec3; 4]> = (0..=SPINES)
        .map(|i| {
            let x = from + (to - from) * i as f32 / SPINES as f32;
            let foot = edge(x, up);
            let top = foot + Vec3::Y * up * (high(x) + 0.02);
            let half = Vec3::Z * if i % 2 == 0 { 0.055 } else { 0.03 };
            [
                foot + half,
                foot - half,
                top + 0.35 * half,
                top - 0.35 * half,
            ]
        })
        .collect();
    for pair in rows.windows(2) {
        let [a, c] = [pair[0], pair[1]];
        let points = [a[0], c[0], a[2], c[2], a[1], c[1], a[3], c[3]];
        let mut faces = vec![
            [0, 1, 3],
            [0, 3, 2],
            [5, 4, 6],
            [5, 6, 7],
            [2, 3, 7],
            [2, 7, 6],
            [0, 2, 6],
            [0, 6, 4],
            [1, 5, 7],
            [1, 7, 3],
        ];
        if up < 0. {
            faces.iter_mut().for_each(|f| f.swap(1, 2));
        }
        b.add(&points, &faces);
    }
}

/// The dark streaks up the sail, on both its sides.
fn streaks(b: &mut Builder) {
    for i in 0..9 {
        let x = -0.75 + 0.38 * i as f32;
        let foot = edge(x, 1.);
        let top = foot + Vec3::Y * 0.88 * sail(x);
        for side in [-1., 1.] {
            let out = |p: Vec3, w: f32| p + Vec3::Z * side * w;
            b.prism(out(foot, 0.03), out(foot.lerp(top, 0.6), 0.022), 0.035);
            b.prism(out(foot.lerp(top, 0.6), 0.022), out(top, 0.008), 0.024);
        }
    }
}

/// The fish it holds across its jaws, about `at`.
fn catch(at: Vec3) -> Builder {
    let mut b = Builder::default();
    let on = |x: f32, y: f32, z: f32| at + Vec3::new(x, y, z);
    oval(&mut b, at, Vec3::new(0.095, 0.15, 0.46));
    taper(
        &mut b,
        on(0., 0., -0.36),
        on(0., -0.05, -0.62),
        0.085,
        0.035,
    );
    for up in [-1., 1.] {
        taper(
            &mut b,
            on(0., -0.05, -0.6),
            on(0., up * 0.2 - 0.07, -0.82),
            0.035,
            0.01,
        );
    }
    taper(&mut b, on(0., 0.13, 0.05), on(0., 0.22, -0.1), 0.05, 0.01);
    b
}

/// Its legs, tail and head in pieces of their own.
pub fn model() -> Model {
    let [mut tail, mut trunk, mut head] = std::array::from_fn(|_| Builder::default());
    let [mut fins, mut sails, mut lines, mut belly] = std::array::from_fn(|_| Builder::default());
    let [mut claws, mut face, mut eyes, mut teeth, mut jaw] =
        std::array::from_fn(|_| Builder::default());
    let [root, neck] = split_body([&mut tail, &mut trunk, &mut head], &BODY, TURNS);
    let mut under: Vec<_> = BODY[TURNS[0]..=TURNS[1]]
        .iter()
        .map(|&[x, y, h, w]| [x, y - 0.16 * h, 0.87 * h, 0.9 * w])
        .collect();
    // Its hind end is inside the hips.
    under[0][2] *= 0.6;
    under[0][3] *= 0.6;
    profile(&mut belly, &under, 0.);
    web(&mut sails, [-1.25, 2.95], 1., sail);
    web(&mut fins, [-7.05, -1.35], 1., fin);
    web(&mut fins, [-6.8, -2.6], -1., |x| {
        0.3 * (std::f32::consts::PI * (x + 6.8) / 4.2)
            .sin()
            .max(0.)
            .powf(0.6)
    });
    streaks(&mut lines);
    let mut legs = Vec::new();
    for side in [-1., 1.] {
        let hip = LEG.hip * Vec3::new(1., 1., side);
        oval(&mut trunk, hip, Vec3::new(0.52, 0.54, 0.28));
        legs.push(leg(side));
        arm(side, &mut trunk, &mut claws);
        let at = |x, y, z: f32| Vec3::new(x, y, z * side);
        oval(&mut head, at(4.72, 3.06, 0.13), Vec3::new(0.16, 0.05, 0.05));
        oval(
            &mut eyes,
            at(4.74, 2.97, 0.172),
            Vec3::new(0.055, 0.048, 0.03),
        );
        // Its nostril lies far back from the snout's end.
        oval(&mut face, at(5.3, 2.79, 0.1), Vec3::new(0.06, 0.025, 0.02));
        for i in 0..13 {
            let t = i as f32 / 12.;
            let x = 4.95 + 1.33 * t;
            let i = BODY.partition_point(|r| r[0] < x);
            let foot = edge(x, -1.);
            let wide = 0.8 * BODY[i.min(BODY.len() - 1)][3];
            let foot = Vec3::new(x, foot.y + 0.03, side * wide);
            // Straight cones, the longest in the rosette.
            let long = if t > 0.7 { 0.15 } else { 0.1 };
            taper(&mut teeth, foot, foot - Vec3::Y * long, 0.022, 0.003);
        }
    }
    // The low crest before the eyes.
    let crest = [[4.5, 3.1], [4.85, 3.09], [5.25, 2.87]].map(|[x, y]| Vec3::new(x, y, 0.));
    for pair in crest.windows(2) {
        head.prism(pair[0], pair[1], 0.045);
    }
    profile(
        &mut jaw,
        &[
            [4.4, 2.63, 0.12, 0.17],
            [4.7, 2.53, 0.12, 0.17],
            [5.15, 2.47, 0.085, 0.115],
            [5.65, 2.41, 0.065, 0.085],
            [5.98, 2.375, 0.07, 0.1],
            [6.2, 2.36, 0.05, 0.075],
        ],
        0.,
    );
    let turns = Motion::Head(neck, Style::Hunter);
    let (hide, dark) = ([98, 96, 82], [52, 50, 46]);
    let at = Vec3::new(5.98, 2.38, 0.);
    let mut model = vec![
        (painted(trunk, hide), Motion::Still),
        (painted(belly, [188, 178, 146]), Motion::Still),
        (painted(sails, [134, 88, 66]), Motion::Still),
        (painted(lines, [74, 44, 38]), Motion::Still),
        (painted(claws, dark), Motion::Still),
        (painted(head, hide), turns),
        (painted(face, dark), turns),
        (painted(eyes, [231, 178, 66]), turns),
        (painted(teeth, [234, 226, 200]), turns),
        (painted(jaw, [176, 166, 136]), Motion::Jaw(HINGE, 0.55)),
        (painted(tail, hide), Motion::Sway(root)),
        (painted(fins, [122, 80, 62]), Motion::Sway(root)),
    ];
    for leg in legs {
        leg.onto(&mut model, hide, dark);
    }
    let mut model = skinned_all(model, coat::Skin::Scales);
    // The fish shines as it is.
    model.push((painted(catch(at), [172, 182, 184]), Motion::Morsel(at)));
    model
}

/// Tail, nose, half-width (m) and the difference in ground height it stands on (m).
pub fn footprint() -> (f32, f32, f32, f64) {
    (-7.13, 6.44, 0.86, 0.2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stands_on_two_short_legs_under_a_tall_sail_within_its_footprint() {
        let (rear, front, half, _) = footprint();
        let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
        let model = model();
        for (Painted(mesh, ..), _) in model.iter().filter(|(_, m)| m.shows_at_rest()) {
            let points = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
            for &p in points.as_float3().unwrap() {
                (low, high) = (low.min(p.into()), high.max(p.into()));
            }
        }
        assert!(low.y.abs() < 0.03, "{low}");
        assert!(low.x >= rear && high.x <= front, "{low} {high}");
        assert!(low.z >= -half && high.z <= half, "{low} {high}");
        assert!(high.x - low.x > 13., "{low} {high}");
        // The sail's top is more than its own height over the back.
        assert!(high.y > edge(0.8, 1.).y + 1.6, "{high}");
        assert_eq!(limbs::limbs(model.iter().map(|(_, m)| *m)).len(), 2);
    }

    #[test]
    fn its_jaws_close_on_the_fish() {
        let grip = bitten::grip(&model()).unwrap();
        let at = model().iter().find_map(|(_, m)| match m {
            Motion::Morsel(at) => Some(*at),
            _ => None,
        });
        assert!(grip.distance(at.unwrap()) < 0.35, "{grip} {at:?}");
    }
}
