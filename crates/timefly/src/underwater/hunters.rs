//! The swordfish and the hammerhead shark: long lean hunters of the open water, their tails on a
//! joint that beats from side to side.

use std::f32::consts::TAU;

use bevy::prelude::*;
use timefly_geom::{Builder, oval};

use super::animal_models::{Limb, Model, add, along, bump, eye, fin, painted, shaded, smooth};

/// A long body on a smooth curve through its sections ([`along`]), in its lengths from the snout.
struct Hull {
    sections: &'static [[f32; 4]],
    /// Where the part that beats starts.
    joint: f32,
    long: f32,
}

impl Hull {
    /// The point at `t` from the snout and `y` and `z` from the middle, in lengths, as metres.
    fn at(&self, t: f32, y: f32, z: f32) -> Vec3 {
        Vec3::new(0.5 - t, y, z) * self.long
    }

    /// The skin at `t` from the snout, `turn` (radians) round from the top toward `+z`, `off` times
    /// as far out.
    fn skin(&self, t: f32, turn: f32, off: f32) -> Vec3 {
        let [y, high, broad] = along(self.sections, t);
        let (s, c) = turn.sin_cos();
        self.at(t, y + off * high * c, off * broad * s)
    }

    /// The skin between two places along it, `slim` as wide as it is.
    fn trunk(&self, [from, to]: [f32; 2], slices: usize, slim: f32) -> Builder {
        let mut b = Builder::default();
        b.sheet(slices, 16, |around, k| {
            self.skin(from + (to - from) * k, -TAU * around, slim)
        });
        b
    }

    /// The part behind the joint with its `fins`, as a limb that swings `reach` (radians).
    fn tail(&self, reach: f32, paint: impl Fn(Vec3, Vec3) -> Vec3, fins: &Builder) -> (Mesh, Limb) {
        let joint = self.at(self.joint, 0.0, 0.0);
        let end = self.sections[self.sections.len() - 1][0];
        let mut tail = painted(&self.trunk([self.joint, end], 14, 0.985), &paint);
        add(&mut tail, &painted(fins, &paint));
        let limb = Limb {
            joint,
            axis: Vec3::Y,
            reach,
            rest: 0.0,
            lag: 0.0,
        };
        (tail.translated_by(-joint), limb)
    }

    /// A blade over the outline `points` (its root first), each at `t` from the snout, `y` up and
    /// `z` to the side, with `thick` at its middle.
    fn blade(&self, b: &mut Builder, points: &[[f32; 3]], thick: Vec3) {
        let points: Vec<_> = points.iter().map(|[t, y, z]| self.at(*t, *y, *z)).collect();
        fin(b, &points, thick * self.long);
    }

    /// The same blade on both sides.
    fn pair(&self, b: &mut Builder, points: &[[f32; 3]], thick: Vec3) {
        self.blade(b, points, thick);
        let other: Vec<_> = points.iter().map(|[t, y, z]| [*t, *y, -z]).collect();
        self.blade(b, &other, -thick);
    }

    /// A dark slit on both sides of the skin at `t`, from `from` to `to` round from the top.
    fn slits(&self, b: &mut Builder, t: f32, [from, to]: [f32; 2]) {
        const PARTS: usize = 4;
        for side in [1.0f32, -1.0] {
            let edge = |k: usize, back: f32| {
                let k = k as f32 / PARTS as f32;
                let wide = 0.0022 * bump(2.0 * k - 1.0).sqrt();
                let lean = 0.010 * k * (1.0 - k);
                self.skin(
                    t + lean + back * wide,
                    side * (from + (to - from) * k),
                    1.012,
                )
            };
            for k in 0..PARTS {
                let quad = [
                    edge(k, -1.0),
                    edge(k, 1.0),
                    edge(k + 1, 1.0),
                    edge(k + 1, -1.0),
                ];
                let tris = if side > 0.0 {
                    [[0, 2, 1], [0, 3, 2]]
                } else {
                    [[0, 1, 2], [0, 2, 3]]
                };
                b.add(&quad, &tris);
            }
        }
    }
}

const SWORDFISH: [[f32; 4]; 13] = [
    [0.0, 0.004, 0.0006, 0.0012],
    [0.03, 0.004, 0.0026, 0.0075],
    [0.19, 0.003, 0.0058, 0.0125],
    [0.262, 0.002, 0.013, 0.017],
    [0.305, 0.0, 0.031, 0.026],
    [0.355, 0.0, 0.052, 0.039],
    [0.430, 0.0, 0.069, 0.050],
    [0.520, 0.0, 0.070, 0.051],
    [0.620, 0.0, 0.058, 0.044],
    [0.720, 0.0, 0.038, 0.029],
    [0.800, 0.0, 0.021, 0.019],
    // The keel on either side of the root of its tail.
    [0.858, 0.0, 0.011, 0.021],
    [0.890, 0.0, 0.009, 0.008],
];

/// A swordfish `long` m from the tip of its sword to its tail.
pub(super) fn swordfish(long: f32) -> Model {
    let hull = Hull {
        sections: &SWORDFISH,
        joint: 0.73,
        long,
    };
    let dark = Vec3::new(0.030, 0.034, 0.048);
    let bronze = Vec3::new(0.155, 0.125, 0.105);
    let pale = Vec3::new(0.50, 0.49, 0.47);
    let paint = |_: Vec3, n: Vec3| {
        let back = dark.lerp(bronze, smooth(0.75, 0.05, n.y));
        shaded(back, pale, n)
    };
    let mut body = painted(&hull.trunk([0.0, 0.775], 40, 1.0), |p, n| {
        // The sword is dark all round.
        let t = 0.5 - p.x / long;
        paint(p, n).lerp(dark * 1.3, 0.8 * smooth(0.275, 0.235, t))
    });
    let mut fins = Builder::default();
    let thin = Vec3::Z * 0.006;
    // The tall sickle on its back, and the long ones low on its sides.
    hull.blade(
        &mut fins,
        &[
            [0.355, 0.046, 0.0],
            [0.392, 0.115, 0.0],
            [0.452, 0.198, 0.0],
            [0.436, 0.120, 0.0],
            [0.450, 0.064, 0.0],
        ],
        thin,
    );
    hull.pair(
        &mut fins,
        &[
            [0.375, -0.040, 0.030],
            [0.402, -0.046, 0.030],
            [0.470, -0.105, 0.070],
            [0.530, -0.150, 0.098],
            [0.440, -0.100, 0.070],
        ],
        Vec3::new(0.0, 0.004, 0.004),
    );
    hull.blade(
        &mut fins,
        &[
            [0.650, -0.048, 0.0],
            [0.690, -0.040, 0.0],
            [0.705, -0.062, 0.0],
            [0.722, -0.108, 0.0],
            [0.675, -0.080, 0.0],
        ],
        thin,
    );
    add(&mut body, &painted(&fins, |_, _| dark * 1.25));
    // Its short lower jaw, and the line of its mouth.
    let mut jaw = Builder::default();
    timefly_geom::taper(
        &mut jaw,
        hull.at(0.335, -0.021, 0.0),
        hull.at(0.252, -0.017, 0.0),
        0.015 * long,
        0.003 * long,
    );
    add(&mut body, &painted(&jaw, |_, n| shaded(bronze, pale, n)));
    let mut marks = Builder::default();
    hull.slits(&mut marks, 0.385, [1.15, 2.35]);
    add(&mut body, &painted(&marks, |_, _| dark * 0.4));
    // Its great blue eyes.
    for side in [-1.0f32, 1.0] {
        let on = hull.skin(0.318, 1.42 * side, 0.99);
        let out = Vec3::new(0.30, 0.10, side).normalize();
        let iris = Vec3::new(0.05, 0.13, 0.24);
        add(&mut body, &eye(on, out, 0.0135 * long, iris));
    }
    let mut back = Builder::default();
    for up in [1.0f32, -1.0] {
        let lobe = [
            [0.868, 0.0, 0.0],
            [0.892, 0.052, 0.0],
            [0.940, 0.118, 0.0],
            [1.0, 0.172, 0.0],
            [0.952, 0.090, 0.0],
            [0.922, 0.0, 0.0],
        ];
        hull.blade(&mut back, &lobe.map(|[t, y, z]| [t, up * y, z]), thin);
        // The little fins before it.
        let small = [
            [0.795, 0.018, 0.0],
            [0.818, 0.014, 0.0],
            [0.836, 0.036, 0.0],
        ];
        hull.blade(
            &mut back,
            &small.map(|[t, y, z]| [t, up * y, z]),
            thin * 0.6,
        );
    }
    let tail = |p: Vec3, n: Vec3| {
        let t = 0.5 - p.x / long;
        paint(p, n).lerp(dark * 1.4, smooth(0.84, 0.89, t))
    };
    let tail = hull.tail(0.30, tail, &back);
    Model {
        body,
        limbs: vec![tail],
    }
}

const HAMMERHEAD: [[f32; 4]; 11] = [
    [0.020, 0.0, 0.010, 0.030],
    [0.050, 0.0, 0.027, 0.044],
    [0.100, 0.0, 0.045, 0.049],
    [0.170, 0.003, 0.063, 0.057],
    [0.260, 0.006, 0.079, 0.066],
    [0.360, 0.006, 0.083, 0.068],
    [0.480, 0.004, 0.072, 0.058],
    [0.600, 0.003, 0.050, 0.040],
    [0.700, 0.004, 0.031, 0.024],
    [0.770, 0.008, 0.020, 0.014],
    [0.830, 0.016, 0.013, 0.007],
];
/// From the middle of its head to an eye, in its lengths.
const HAMMER: f32 = 0.138;

/// A hammerhead `long` m from its brow to the tip of its tail.
pub(super) fn hammerhead(long: f32) -> Model {
    let hull = Hull {
        sections: &HAMMERHEAD,
        joint: 0.62,
        long,
    };
    let back = Vec3::new(0.150, 0.150, 0.130);
    let pale = Vec3::new(0.60, 0.60, 0.565);
    let paint = |_: Vec3, n: Vec3| shaded(back, pale, n);
    let mut body = painted(&hull.trunk([0.02, 0.67], 30, 1.0), paint);
    // The hammer: a flat wing whose front edge has a notch in the middle and one on either side.
    let mut hammer = Builder::default();
    hammer.sheet(36, 12, |around, k| {
        let out = 2.0 * k - 1.0;
        let far = out.abs();
        let notches = 0.013 * bump(out / 0.13) + 0.008 * bump((far - 0.60) / 0.13);
        let front = 0.040 * far * far + notches;
        let behind = 0.118 - 0.042 * smooth(0.10, 0.45, far);
        // It is round at its ends.
        let round = (1.0 - ((far - 0.90) / 0.10).max(0.0).powi(2))
            .max(0.0)
            .sqrt();
        let (s, c) = (TAU * around).sin_cos();
        let middle = 0.5 * (front + behind);
        let half = 0.5 * (behind - front) * round;
        let thick = (0.0215 - 0.0065 * far) * round;
        // Sharp behind, blunt in front.
        let blunt = 0.62 + 0.38 * c;
        hull.at(middle - half * c, thick * s * blunt, HAMMER * out)
    });
    add(&mut body, &painted(&hammer, paint));
    let mut mouth = Builder::default();
    oval(
        &mut mouth,
        hull.at(0.094, -0.036, 0.0),
        Vec3::new(0.013, 0.009, 0.026) * long,
    );
    for k in 0..5u8 {
        hull.slits(&mut mouth, 0.150 + 0.0155 * f32::from(k), [1.05, 1.95]);
    }
    add(&mut body, &painted(&mouth, |_, _| back * 0.25));
    for side in [-1.0f32, 1.0] {
        let on = hull.at(0.066, 0.0, side * 0.985 * HAMMER);
        let out = Vec3::new(0.22, 0.0, side).normalize();
        let iris = Vec3::new(0.36, 0.33, 0.22);
        add(&mut body, &eye(on, out, 0.0095 * long, iris));
    }
    let thin = Vec3::Z * 0.007;
    let mut fins = Builder::default();
    // The tall fin on its back.
    hull.blade(
        &mut fins,
        &[
            [0.285, 0.076, 0.0],
            [0.330, 0.150, 0.0],
            [0.385, 0.222, 0.0],
            [0.392, 0.150, 0.0],
            [0.412, 0.078, 0.0],
        ],
        thin,
    );
    hull.pair(
        &mut fins,
        &[
            [0.225, -0.040, 0.050],
            [0.300, -0.046, 0.052],
            [0.330, -0.062, 0.118],
            [0.362, -0.080, 0.190],
            [0.285, -0.064, 0.125],
        ],
        Vec3::Y * 0.007,
    );
    hull.pair(
        &mut fins,
        &[
            [0.535, -0.052, 0.024],
            [0.580, -0.046, 0.022],
            [0.600, -0.070, 0.052],
            [0.565, -0.070, 0.048],
        ],
        Vec3::Y * 0.004,
    );
    let tipped = |p: Vec3, n: Vec3| {
        // Dusky tips.
        let far = (p.y.abs().max(p.z.abs()) / long - 0.12) / 0.07;
        paint(p, n) * (1.0 - 0.45 * far.clamp(0.0, 1.0))
    };
    add(&mut body, &painted(&fins, tipped));
    let mut back_fins = Builder::default();
    for up in [1.0f32, -1.0] {
        let small = [
            [0.665, 0.036, 0.0],
            [0.700, 0.030, 0.0],
            [0.735, 0.044, 0.0],
            [0.705, 0.066, 0.0],
        ];
        let small = small.map(|[t, y, z]| [t, up * y + 0.004, z]);
        hull.blade(&mut back_fins, &small, thin * 0.6);
    }
    // The upper lobe of its tail is much the longer.
    hull.blade(
        &mut back_fins,
        &[
            [0.790, 0.020, 0.0],
            [0.850, 0.075, 0.0],
            [0.925, 0.142, 0.0],
            [1.0, 0.190, 0.0],
            [0.965, 0.118, 0.0],
            [0.905, 0.052, 0.0],
            [0.860, 0.012, 0.0],
        ],
        thin,
    );
    hull.blade(
        &mut back_fins,
        &[
            [0.795, 0.012, 0.0],
            [0.872, 0.022, 0.0],
            [0.868, -0.020, 0.0],
            [0.885, -0.078, 0.0],
            [0.830, -0.036, 0.0],
        ],
        thin,
    );
    let tail = hull.tail(0.34, paint, &back_fins);
    Model {
        body,
        limbs: vec![tail],
    }
}
