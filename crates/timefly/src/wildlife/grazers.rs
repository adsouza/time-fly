//! Low browsers, in metres. Both face +X with their beaks at the feeding plant.
use super::*;

/// The dinosaur stops' models, by index in [`super::Models`]: the long-necked
/// browser (drawn at [`super::SAUROPOD_SCALE`]), a sleeping carnivore, a
/// fossil skeleton and the two low grazers.
pub(super) const BROWSER: usize = 0;
pub(super) const SLEEPER: usize = 1;
pub(super) const BONES: usize = 2;
pub(super) const HORNED: usize = 3;
pub(super) const PLATED: usize = 4;

/// `north_america` is crust of the Americas north of 20° in the era frame.
/// Big horned ceratopsids lived only there (Laramidia) at the end of the
/// Cretaceous. Sauropods of this size came after the earliest Jurassic.
pub(super) fn encounter(seed: u32, years: f64, north_america: bool) -> Option<usize> {
    match seed % 10 {
        0 | 1 if years < 195e6 => Some(BROWSER),
        2 => Some(SLEEPER),
        3 => Some(BONES),
        4 | 5 if (66e6..=68e6).contains(&years) && north_america => Some(HORNED),
        4 | 5 if (145e6..=155e6).contains(&years) => Some(PLATED),
        _ => None,
    }
}

fn legs(body: &mut Builder, dark: &mut Builder, front_height: f32) {
    for side in [-1., 1.] {
        for (x, h, bend) in [(-0.98, 1.72, 0.26), (1.03, front_height, -0.19)] {
            let hip = Vec3::new(x, h, side * 0.51);
            let knee = Vec3::new(x + bend, h * 0.54, side * 0.65);
            let ankle = Vec3::new(x + side * 0.13, 0.22, side * 0.61);
            oval(body, hip, Vec3::new(0.48, 0.64, 0.39));
            taper(body, hip, knee, 0.39, 0.235);
            oval(body, knee, Vec3::splat(0.25));
            taper(body, knee, ankle, 0.22, 0.17);
            oval(body, ankle - Vec3::Y * 0.09, Vec3::new(0.34, 0.28, 0.26));
            for z in [-0.12, 0., 0.12] {
                oval(
                    dark,
                    ankle + Vec3::new(0.26, -0.14, z),
                    Vec3::new(0.105, 0.09, 0.072),
                );
            }
        }
    }
}

pub(super) fn horned() -> Model {
    let (mut skin, mut dark, mut ivory, mut jaw) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let mut torso = Builder::default();
    let mut feet = Builder::default();
    let pivot = split_neck(
        &mut torso,
        &mut skin,
        &[
            [-3.7, 0.87, 0.034, 0.03],
            [-2.65, 1.36, 0.25, 0.24],
            [-1.75, 1.72, 0.62, 0.6],
            [-1., 1.76, 0.95, 0.92],
            [0., 1.64, 1., 0.97],
            [0.94, 1.61, 0.91, 0.86],
            [1.58, 1.54, 0.61, 0.6],
            [2.01, 1.4, 0.69, 0.64],
            [2.43, 1.24, 0.56, 0.53],
            [2.87, 1., 0.33, 0.32],
            [3.23, 0.89, 0.19, 0.24],
        ],
        6,
    );
    legs(&mut torso, &mut feet, 1.55);
    // A broad backwards-leaning frill, with a scalloped rim.
    for i in -8..=8 {
        let (s, c) = (i as f32 * 0.226).sin_cos();
        let rim = Vec3::new(1.83 - 0.49 * c, 1.62 + 1.26 * c, 1.12 * s);
        taper(&mut skin, Vec3::new(1.98, 1.54, 0.), rim, 0.26, 0.16);
        taper(
            &mut ivory,
            rim,
            rim + Vec3::new(-0.09, c * 0.24, s * 0.24),
            0.115,
            0.014,
        );
    }
    for side in [-1., 1.] {
        let at = |x, y, z: f32| Vec3::new(x, y, z * side);
        oval(&mut skin, at(2.23, 1.74, 0.41), Vec3::new(0.3, 0.23, 0.24));
        taper(
            &mut ivory,
            at(2.26, 1.78, 0.44),
            at(3.32, 2.25, 0.63),
            0.162,
            0.009,
        );
        oval(
            &mut dark,
            at(2.32, 1.48, 0.563),
            Vec3::new(0.094, 0.086, 0.052),
        );
        oval(&mut dark, at(3., 1.08, 0.28), Vec3::new(0.068, 0.045, 0.03));
    }
    taper(
        &mut ivory,
        Vec3::new(2.88, 1.23, 0.),
        Vec3::new(3.12, 1.74, 0.),
        0.145,
        0.008,
    );
    taper(
        &mut dark,
        Vec3::new(3.12, 0.93, 0.),
        Vec3::new(3.36, 0.65, 0.),
        0.218,
        0.062,
    );
    profile(
        &mut jaw,
        &[
            [2.35, 0.88, 0.17, 0.35],
            [2.77, 0.68, 0.14, 0.29],
            [3.21, 0.64, 0.076, 0.18],
        ],
        0.,
    );
    let look = Motion::Head(pivot, Style::Giant);
    vec![
        (painted(torso, [101, 132, 142]), Motion::Still),
        (painted(feet, [39, 43, 47]), Motion::Still),
        (painted(skin, [101, 132, 142]), look),
        (painted(dark, [39, 43, 47]), look),
        (painted(ivory, [230, 207, 156]), look),
        (
            painted(jaw, [166, 165, 137]),
            Motion::Chew(Vec3::new(2.35, 0.88, 0.)),
        ),
    ]
}

// Diamond-shaped plates with a raised ridge on both faces.
fn plate(b: &mut Builder, base: Vec3, h: f32, side: f32) {
    let tip = base + Vec3::new(-0.16 * h, h, 0.16 * side * h);
    let mid = base.lerp(tip, 0.48);
    let points = [
        base - Vec3::Y * 0.14,
        mid + Vec3::X * 0.32 * h,
        tip,
        mid - Vec3::X * 0.32 * h,
        mid + Vec3::Z * 0.099 * h,
        mid - Vec3::Z * 0.099 * h,
    ];
    b.add(
        &points,
        &[
            [0, 1, 4],
            [1, 2, 4],
            [2, 3, 4],
            [3, 0, 4],
            [1, 0, 5],
            [2, 1, 5],
            [3, 2, 5],
            [0, 3, 5],
        ],
    );
}

pub(super) fn plated() -> Model {
    let (mut body, mut dark, mut plates, mut jaw) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let sections = [
        [-4.8, 1.22, 0.038, 0.04],
        [-3.8, 1.24, 0.15, 0.16],
        [-2.7, 1.52, 0.36, 0.35],
        [-1.85, 1.83, 0.66, 0.61],
        [-1.07, 1.94, 1., 0.86],
        [-0.44, 1.83, 1.08, 0.92],
        [0.38, 1.56, 0.94, 0.84],
        [1., 1.33, 0.71, 0.66],
        [1.57, 1.14, 0.4, 0.41],
        [2.16, 0.91, 0.245, 0.23],
        [2.53, 0.83, 0.28, 0.26],
        [2.96, 0.71, 0.145, 0.18],
    ];
    let mut skull = Builder::default();
    let mut face = Builder::default();
    let pivot = split_neck(&mut body, &mut skull, &sections, 9);
    legs(&mut body, &mut dark, 1.21);
    for (i, pair) in sections[1..10].windows(2).enumerate() {
        let [a, b] = [pair[0], pair[1]];
        for (t, side) in [(0., 1.), (0.5, -1.)] {
            let x = a[0] + t * (b[0] - a[0]);
            let y = a[1] + a[2] + t * (b[1] + b[2] - a[1] - a[2]);
            let h = 1.18 - 0.21 * (i as f32 + t - 3.6).abs();
            plate(&mut plates, Vec3::new(x, y - 0.07, side * 0.10), h, side);
        }
    }
    for side in [-1., 1.] {
        for x in [-4.34, -3.86] {
            taper(
                &mut dark,
                Vec3::new(x, 1.24, 0.),
                Vec3::new(x - 0.45, 1.66, side * 0.82),
                0.107,
                0.008,
            );
        }
        oval(
            &mut face,
            Vec3::new(2.58, 0.92, side * 0.23),
            Vec3::splat(0.056),
        );
    }
    oval(
        &mut face,
        Vec3::new(2.96, 0.69, 0.),
        Vec3::new(0.105, 0.107, 0.178),
    );
    profile(
        &mut jaw,
        &[
            [2.41, 0.65, 0.085, 0.17],
            [2.72, 0.56, 0.083, 0.16],
            [2.98, 0.55, 0.05, 0.12],
        ],
        0.,
    );
    let look = Motion::Head(pivot, Style::Grazer);
    vec![
        (painted(body, [143, 147, 85]), Motion::Still),
        (painted(dark, [60, 48, 37]), Motion::Still),
        (painted(plates, [192, 81, 43]), Motion::Still),
        (painted(skull, [143, 147, 85]), look),
        (painted(face, [60, 48, 37]), look),
        (
            painted(jaw, [200, 179, 123]),
            Motion::Chew(Vec3::new(2.41, 0.65, 0.)),
        ),
    ]
}
