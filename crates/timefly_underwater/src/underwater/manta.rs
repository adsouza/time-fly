//! A manta ray: a flat diamond on two great wings, with a scoop on either side of its wide mouth
//! and a thin tail. The shader beats its wings ([`flap`]).

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use timefly_geom::{Builder, taper};

use super::animal_models::{Model, add, bump, eye, fin, painted, smooth};
use super::submerged::Flap;

/// Two colourings: with pale shoulders and belly, and nearly black all over.
pub(super) const COATS: usize = 2;

/// Its length from its scoops to the tip of its tail over the length of a wing.
const LONG: f32 = 1.45;

/// How the wings of one `long` m beat.
pub(super) fn flap(long: f32) -> Flap {
    let wing_m = long / LONG;
    Flap {
        tip_m: 0.36 * wing_m,
        wing_m,
        lag: 1.0,
        beats_per_s: 0.28,
    }
}

/// The front and the back edge (x) at `out` along a wing, 0 the middle and 1 the tip, and the half
/// thickness there, in wings.
fn wing(out: f32) -> [f32; 3] {
    const EDGES: [[f32; 4]; 9] = [
        [0.0, 0.440, -0.440, 0.125],
        [0.10, 0.440, -0.430, 0.122],
        [0.17, 0.415, -0.400, 0.110],
        [0.26, 0.345, -0.335, 0.086],
        [0.42, 0.235, -0.250, 0.052],
        [0.60, 0.105, -0.210, 0.030],
        [0.78, -0.040, -0.205, 0.016],
        [0.92, -0.165, -0.230, 0.008],
        [1.0, -0.255, -0.268, 0.003],
    ];
    let k = EDGES.windows(2).position(|w| out <= w[1][0]).unwrap_or(7);
    let (a, b) = (EDGES[k], EDGES[k + 1]);
    let f = ((out - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
    std::array::from_fn(|j| a[j + 1] * (1.0 - f) + b[j + 1] * f)
}

/// The belly's depth over the back's height.
const BELLY: f32 = 0.72;

/// How thick it is from the front edge (1) to the back edge (-1): blunt in front, sharp behind.
fn plump(along: f32) -> f32 {
    let along = along.clamp(-1.0, 1.0);
    let edge = (1.0 - along * along).sqrt().powf(0.8);
    edge * (0.35 + 0.65 * (0.5 + 0.5 * along).sqrt())
}

/// A mark on its belly over the outline `points` (x and z, in wings), just off the skin.
fn mark(b: &mut Builder, points: &[Vec2], w: f32) {
    let on = |p: Vec2| {
        let [front, back, thick] = wing(p.y.abs());
        let along = (2.0 * p.x - front - back) / (front - back);
        Vec3::new(p.x, -BELLY * thick * plump(along) - 0.004, p.y) * w
    };
    let middle = points.iter().copied().sum::<Vec2>() / points.len() as f32;
    let mut all = vec![on(middle)];
    all.extend(points.iter().map(|p| on(*p)));
    let n = points.len();
    let tris: Vec<[usize; 3]> = (0..n).map(|k| [0, 1 + k, 1 + (k + 1) % n]).collect();
    b.add(&all, &tris);
}

/// The model `long` m from its scoops to the tip of its tail.
pub(super) fn manta(coat: usize, long: f32) -> Model {
    let w = long / LONG;
    let (rows, sides) = (48, 20);
    let mut disc = Builder::default();
    disc.sheet(rows, sides, |around, k| {
        // More slices near the middle, where it is thick.
        let s = 2.0 * k - 1.0;
        let out = s.abs().powf(1.15);
        let [front, back, thick] = wing(out);
        let (sin, cos) = (TAU * around).sin_cos();
        let x = 0.5 * (front + back) + 0.5 * (front - back) * cos;
        let y = if sin > 0.0 {
            thick * plump(cos)
        } else {
            -BELLY * thick * plump(cos)
        };
        Vec3::new(x, y, out * s.signum()) * w
    });
    let dark = Vec3::new(0.035, 0.040, 0.052);
    let grey = Vec3::new(0.10, 0.11, 0.13);
    let white = Vec3::new(0.78, 0.79, 0.78);
    let black = coat % COATS == 1;
    let paint = |p: Vec3, n: Vec3| {
        let q = p / w;
        let z = q.z.abs();
        if n.y > 0.0 || (n.y > -0.25 && q.x > 0.30) {
            // Pale shoulders with a dark T between them, and pale wing tips.
            let shoulder = bump((q.x - 0.215 + 0.25 * z) / 0.085) * smooth(0.05, 0.10, z);
            let shoulder = shoulder * smooth(0.46, 0.30, z);
            let share = if black { 0.06 } else { 0.85 };
            return dark
                .lerp(grey, 0.5 * smooth(0.5, 0.95, z))
                .lerp(white, share * shoulder);
        }
        // Below: dark along the back edge and at the tips.
        let [_, back, _] = wing(z.min(1.0));
        let rim = smooth(0.09, 0.02, q.x - back).max(smooth(0.62, 0.95, z)) * smooth(0.2, 0.35, z);
        let belly = if black {
            // A white blaze is left on its throat.
            dark.lerp(
                white,
                0.9 * smooth(0.20, 0.10, q.xz().distance(Vec2::new(0.03, 0.0))),
            )
        } else {
            white
        };
        belly.lerp(grey, 0.8 * rim)
    };
    let mut body = painted(&disc, paint);

    // Five gill slits a side, and spots of its own.
    let mut marks = Builder::default();
    for side in [1.0f32, -1.0] {
        for k in 0..5 {
            let k = k as f32;
            let (x, from, to) = (0.235 - 0.066 * k, 0.085, 0.215 - 0.018 * k);
            let slit = [
                [0.0, from],
                [0.010, 0.5 * (from + to)],
                [0.022, to],
                [-0.004, 0.5 * (from + to)],
            ];
            let mut slit = slit.map(|[dx, z]| Vec2::new(x + dx, side * z));
            if side < 0.0 {
                slit.reverse();
            }
            mark(&mut marks, &slit, w);
        }
    }
    let spots = [
        [0.02, 0.04, 0.026],
        [-0.07, -0.11, 0.020],
        [-0.15, 0.06, 0.030],
        [-0.19, 0.19, 0.022],
        [-0.23, -0.04, 0.018],
        [-0.13, -0.23, 0.024],
        [-0.09, 0.02, 0.014],
    ];
    for [x, z, r] in spots.into_iter().filter(|_| !black) {
        let round: [Vec2; 9] = std::array::from_fn(|k| {
            let way = Vec2::from_angle(TAU * k as f32 / 9.0);
            Vec2::new(x, z) + r * way * (1.0 + 0.25 * (2.3 * k as f32 + 40.0 * x).sin())
        });
        mark(&mut marks, &round, w);
    }
    let ink = if black { grey * 1.4 } else { dark };
    add(&mut body, &painted(&marks, |_, _| ink));

    // The mouth: a wide dark slot across the front between the scoops.
    let mut mouth = Builder::default();
    mouth.sheet(4, 14, |around, k| {
        let (s, c) = (TAU * around).sin_cos();
        let z = 0.125 * (2.0 * k - 1.0);
        let size = 1.0 - 0.75 * (2.0 * k - 1.0).abs().powi(4);
        Vec3::new(0.424 + 0.036 * size * c, -0.010 + 0.036 * size * s, -z) * w
    });
    add(&mut body, &painted(&mouth, |_, _| dark * 0.3));

    // The scoops: broad flat fins that stand on edge beside the mouth and reach forward and down.
    let mut scoops = Builder::default();
    for side in [1.0f32, -1.0] {
        scoops.sheet(7, 8, |around, k| {
            let (s, c) = (side * TAU * around).sin_cos();
            let x = 0.34 + 0.27 * k;
            let bend = 0.13 + 0.035 * (PI * k).sin() - 0.03 * k;
            let tall = 0.058 * (1.0 - 0.55 * k * k) * if k > 0.95 { 0.45 } else { 1.0 };
            let thin = 0.020 * (1.0 - 0.6 * k);
            Vec3::new(x, -0.012 - 0.045 * k * k + tall * c, side * bend - thin * s) * w
        });
        // Its rounded end.
        let tip = Vec3::new(0.605, -0.057, 0.10 * side) * w;
        timefly_geom::oval(&mut scoops, tip, Vec3::new(0.022, 0.026, 0.009) * w);
    }
    add(
        &mut body,
        &painted(&scoops, |p, _| {
            let outer = smooth(0.12, 0.15, p.z.abs() / w);
            let within = if black { dark } else { white * 0.8 };
            within.lerp(dark, outer.max(0.25))
        }),
    );

    // The tail, a small fin at its root, and the eyes on the sides of the head.
    let mut tail = Builder::default();
    let end = 0.63 - LONG;
    taper(
        &mut tail,
        Vec3::new(-0.36, 0.01, 0.0) * w,
        Vec3::new(-0.52, 0.004, 0.0) * w,
        0.034 * w,
        0.013 * w,
    );
    taper(
        &mut tail,
        Vec3::new(-0.52, 0.004, 0.0) * w,
        Vec3::new(end, -0.02, 0.0) * w,
        0.013 * w,
        0.003 * w,
    );
    let keel = [
        [-0.37, 0.02],
        [-0.47, 0.012],
        [-0.50, 0.062],
        [-0.46, 0.070],
    ];
    let keel = keel.map(|[x, y]| Vec3::new(x, y, 0.0) * w);
    fin(&mut tail, &keel, Vec3::Z * 0.006 * w);
    add(&mut body, &painted(&tail, |_, _| dark));
    for side in [-1.0f32, 1.0] {
        // On the shoulder of the head, outside the scoop.
        let (out, along) = (0.215, 0.90);
        let [front, back, thick] = wing(out);
        let x = 0.5 * (front + back) + 0.5 * (front - back) * along;
        let on = Vec3::new(x, thick * plump(along), out * side) * w;
        let out = Vec3::new(0.62, 0.62, 0.5 * side).normalize();
        add(
            &mut body,
            &eye(on, out, 0.019 * w, Vec3::new(0.32, 0.33, 0.34)),
        );
    }
    Model {
        body,
        limbs: Vec::new(),
    }
}
