//! Representative Early Triassic and late Carboniferous fauna. Dimensions
//! are in metres. The older stops do not share the dinosaur encounter table.
use super::*;
use limbs::{Girth, Leg, Limb};
use timefly_core::fauna::ancient::Ancient;

pub const LYSTRO: usize = Ancient::Lystrosaurus as usize;
pub const PROTERO: usize = Ancient::Proterosuchus as usize;
pub const PROCOLOPHONID: usize = Ancient::Procolophonid as usize;
pub const ARTHRO: usize = Ancient::Arthropleura as usize;
pub const MEGANEURA: usize = Ancient::Meganeura as usize;
pub const SAIL: usize = Ancient::Sail as usize;

// Tail, nose, half-width and acceptable difference in ground height.
pub fn footprint(kind: usize) -> (f32, f32, f32, f64) {
    match kind {
        LYSTRO => (-0.85, 1.04, 0.52, 0.05),
        PROTERO => (-1.85, 1.39, 0.54, 0.045),
        PROCOLOPHONID => (-0.24, 0.22, 0.15, 0.012),
        ARTHRO => (-1.22, 1.26, 0.38, 0.04),
        MEGANEURA => (-0.32, 0.15, 0.36, 0.02),
        SAIL => (-0.76, 0.48, 0.25, 0.022),
        _ => unreachable!(),
    }
}

type Model = Vec<(Painted, Motion)>;

// The squat tusked dicynodont, hooked-snouted archosauriform, small
// procolophonid and early edaphosaurid share a sprawling limb layout.
fn quadruped(kind: usize) -> Model {
    let (mut skin, mut accent) = (Builder::default(), Builder::default());
    let (rings, colour, hip, shoulder, h, w): (&[[f32; 4]], _, f32, f32, f32, f32) = match kind {
        LYSTRO => (
            &[
                [-0.85, 0.39, 0.03, 0.03],
                [-0.52, 0.52, 0.33, 0.33],
                [-0.06, 0.49, 0.4, 0.39],
                [0.4, 0.48, 0.32, 0.31],
                [0.61, 0.5, 0.26, 0.26],
                [0.78, 0.39, 0.26, 0.24],
                [0.98, 0.25, 0.14, 0.15],
            ],
            [164, 116, 75],
            -0.4,
            0.39,
            0.48,
            0.34,
        ),
        PROTERO => (
            &[
                [-1.85, 0.08, 0.012, 0.012],
                [-1., 0.17, 0.11, 0.11],
                [-0.48, 0.26, 0.21, 0.22],
                [0., 0.26, 0.23, 0.26],
                [0.46, 0.24, 0.17, 0.18],
                [0.68, 0.27, 0.12, 0.14],
                [0.86, 0.29, 0.16, 0.18],
                [1.2, 0.22, 0.094, 0.12],
                [1.31, 0.16, 0.105, 0.09],
                [1.38, 0.09, 0.055, 0.06],
            ],
            [94, 113, 71],
            -0.44,
            0.43,
            0.25,
            0.34,
        ),
        PROCOLOPHONID => (
            &[
                [-0.24, 0.026, 0.004, 0.004],
                [-0.09, 0.064, 0.046, 0.05],
                [0., 0.068, 0.061, 0.067],
                [0.1, 0.06, 0.04, 0.046],
                [0.14, 0.081, 0.063, 0.08],
                [0.215, 0.059, 0.027, 0.03],
            ],
            [187, 132, 67],
            -0.074,
            0.084,
            0.07,
            0.093,
        ),
        SAIL => (
            &[
                [-0.76, 0.045, 0.005, 0.005],
                [-0.38, 0.105, 0.065, 0.06],
                [-0.21, 0.15, 0.116, 0.11],
                [0.02, 0.15, 0.13, 0.14],
                [0.21, 0.14, 0.089, 0.09],
                [0.29, 0.15, 0.064, 0.067],
                [0.36, 0.16, 0.076, 0.08],
                [0.47, 0.13, 0.035, 0.04],
            ],
            [112, 129, 82],
            -0.18,
            0.18,
            0.15,
            0.174,
        ),
        _ => unreachable!(),
    };
    let mut head = Builder::default();
    let mut face = Builder::default();
    let neck = if kind == PROTERO { 5 } else { rings.len() - 3 };
    // The two with long tails sway them.
    let mut tail = Builder::default();
    let (root, pivot) = if matches!(kind, PROTERO | SAIL) {
        let [root, pivot] = split_body([&mut tail, &mut skin, &mut head], rings, [1, neck]);
        (Some(root), pivot)
    } else {
        (None, split_neck(&mut skin, &mut head, rings, neck))
    };
    let mut legs = Vec::new();
    let look = Motion::Head(pivot, Style::Grazer);
    for side in [-1., 1.] {
        let at = |x, y, z: f32| Vec3::new(x, y, z * side);
        for (x, bend) in [(hip, 1.), (shoulder, -1.)] {
            let limb = Limb {
                hip: at(x, h, w * 0.45),
                knee: at(x + bend * w * 0.41, h * 0.45, w * 1.14),
                ankle: at(x, h * 0.08, w * 1.24),
                ball: at(x, 0., w * 1.24),
            };
            let mut leg = Leg::new(
                limb,
                Girth {
                    hip: h * 0.35,
                    knee: h * 0.225,
                    ankle: h * 0.14,
                },
            );
            oval(
                &mut leg.claws,
                limb.ankle + Vec3::X * h * 0.1,
                Vec3::new(0.26, 0.15, 0.17) * h,
            );
            legs.push(leg);
        }
        let (eye, r) = match kind {
            LYSTRO => {
                taper(
                    &mut accent,
                    at(0.81, 0.34, 0.204),
                    at(0.89, 0.072, 0.21),
                    0.048,
                    0.009,
                );
                oval(
                    &mut face,
                    at(0.97, 0.222, 0.058),
                    Vec3::new(0.056, 0.099, 0.094),
                );
                (at(0.734, 0.534, 0.214), 0.039)
            }
            PROTERO => {
                face.prism(at(0.91, 0.22, 0.159), at(1.28, 0.15, 0.098), 0.011);
                for i in 0..6 {
                    let root = at(
                        0.96 + i as f32 * 0.05,
                        0.21 - i as f32 * 0.009,
                        0.153 - i as f32 * 0.009,
                    );
                    taper(&mut accent, root, root - Vec3::Y * 0.038, 0.012, 0.002);
                }
                (at(0.87, 0.34, 0.165), 0.026)
            }
            PROCOLOPHONID => {
                taper(
                    &mut accent,
                    at(0.134, 0.081, 0.065),
                    at(0.097, 0.092, 0.109),
                    0.021,
                    0.002,
                );
                (at(0.157, 0.106, 0.062), 0.014)
            }
            _ => (at(0.375, 0.18, 0.073), 0.012),
        };
        oval(&mut face, eye, Vec3::splat(r));
    }
    if kind == SAIL {
        // A thin, two-sided sail supported by tall neural spines.
        let mut prev = None;
        for i in 0..=10 {
            let t = i as f32 / 10.;
            let root = Vec3::new(-0.31 + t * 0.55, 0.165, 0.);
            let top = root + Vec3::Y * (0.075 + 0.32 * (t * std::f32::consts::PI).sin());
            accent.prism(root, top, 0.009);
            if let Some((a, b)) = prev {
                accent.add(
                    &[a, root, top, b],
                    &[[0, 1, 2], [0, 2, 3], [2, 1, 0], [3, 2, 0]],
                );
            }
            prev = Some((root, top));
        }
    }
    let trim = if kind == SAIL {
        [191, 81, 39]
    } else {
        [231, 210, 159]
    };
    let mut model = vec![
        (painted(head, colour), look),
        (painted(face, [47, 38, 31]), look),
        (painted(skin, colour), Motion::Breathe),
        (
            painted(accent, trim),
            if kind == SAIL { Motion::Breathe } else { look },
        ),
    ];
    if let Some(root) = root {
        model.push((painted(tail, colour), Motion::Sway(root)));
    }
    for leg in legs {
        leg.onto(&mut model, colour, [47, 38, 31]);
    }
    model
}

fn arthropleura() -> Model {
    let (mut armour, mut legs) = (Builder::default(), Builder::default());
    for i in 0..22 {
        let x = i as f32 * 0.108 - 1.14;
        let w = 0.29 - 0.102 * x * x;
        profile(
            &mut armour,
            &[
                [x - 0.072, 0.12, 0.048, w * 0.81],
                [x, 0.14, 0.078, w],
                [x + 0.062, 0.12, 0.051, w * 0.91],
            ],
            0.,
        );
        for side in [-1., 1.] {
            let knee = Vec3::new(x, 0.082, w * side);
            legs.prism(Vec3::new(x, 0.1, 0.), knee, 0.024);
            legs.prism(knee, knee + Vec3::new(-0.048, -0.097, side * 0.052), 0.016);
        }
    }
    oval(
        &mut legs,
        Vec3::new(1.16, 0.1, 0.),
        Vec3::new(0.094, 0.069, 0.126),
    );
    vec![
        (painted(armour, [148, 72, 37]), Motion::Still),
        (painted(legs, [57, 37, 25]), Motion::Still),
    ]
}

fn meganeura() -> Model {
    let (mut body, mut wings, mut eyes) =
        (Builder::default(), Builder::default(), Builder::default());
    taper(
        &mut body,
        Vec3::new(0.04, 0.082, 0.),
        Vec3::new(-0.31, 0.106, 0.),
        0.018,
        0.007,
    );
    oval(
        &mut body,
        Vec3::new(0.055, 0.086, 0.),
        Vec3::new(0.061, 0.033, 0.032),
    );
    for side in [-1., 1.] {
        oval(
            &mut eyes,
            Vec3::new(0.114, 0.09, side * 0.017),
            Vec3::splat(0.023),
        );
        for x in [0.024, 0.054, 0.084] {
            body.prism(
                Vec3::new(x, 0.08, 0.),
                Vec3::new(x - 0.023, 0., side * 0.049),
                0.004,
            );
        }
        for (x, sweep) in [(0.032, -0.11), (0.075, 0.015)] {
            let root = Vec3::new(x, 0.105, 0.);
            let tip = root + Vec3::new(sweep, 0.018, side * 0.35);
            let mid = root.lerp(tip, 0.56);
            wings.add(
                &[root, mid - Vec3::X * 0.047, tip, mid + Vec3::X * 0.027],
                &[[0, 1, 2], [0, 2, 3], [0, 2, 1], [0, 3, 2]],
            );
            body.prism(root, tip, 0.0025);
        }
    }
    vec![
        (painted(body, [35, 93, 92]), Motion::Still),
        (painted(wings, [154, 189, 180]), Motion::Still),
        (painted(eyes, [194, 113, 27]), Motion::Still),
    ]
}

pub fn model(index: usize) -> Model {
    use coat::Skin::{Hide, Scales};
    match index {
        // Lystrosaurus, a stem mammal, had bare, leathery skin.
        0 => skinned_all(quadruped(LYSTRO), Hide),
        1 => skinned_all(quadruped(PROTERO), Scales),
        2 => skinned_all(quadruped(PROCOLOPHONID), Scales),
        3 => arthropleura(),
        4 => meganeura(),
        5 => skinned_all(quadruped(SAIL), Scales),
        _ => panic!("early model index out of range: {index}"),
    }
}

pub fn models() -> [Model; 6] {
    std::array::from_fn(model)
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::{deep_time::YearsBp, fauna::ancient};
    #[test]
    fn ancient_stops_have_disjoint_faunas() {
        for (age, expected) in [
            (250e6, vec![LYSTRO, PROTERO, PROCOLOPHONID]),
            (300e6, vec![ARTHRO, MEGANEURA, SAIL]),
        ] {
            let mut kinds: Vec<_> = (0..10)
                .filter_map(|s| {
                    ancient::encounter(s, YearsBp(age), ancient::Realm::South).map(|a| a as usize)
                })
                .collect();
            kinds.dedup();
            assert_eq!(kinds, expected);
        }
        for (i, parts) in models().into_iter().enumerate() {
            let (rear, front, width, _) = footprint(LYSTRO + i);
            for (Painted(mesh, ..), _) in parts {
                let positions = mesh
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .unwrap()
                    .as_float3()
                    .unwrap();
                assert!(!positions.is_empty());
                assert!(
                    positions.iter().all(|&[x, y, z]| x >= rear
                        && x <= front
                        && y.is_finite()
                        && z.abs() <= width),
                    "model {i}"
                );
            }
        }
    }
}
