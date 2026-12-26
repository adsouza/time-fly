//! A seahorse: upright in rings of bone, with a horse's head, a crown, and a tail that winds round
//! what it holds on to ([`SEAHORSE_HOLD`]).

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use timefly_core::fauna::swimmers::SEAHORSE_HOLD;
use timefly_geom::{Builder, oval, taper};

use super::animal_models::{Limb, Model, add, bump, eye, fin, painted, smooth};

/// How many colourings it comes in.
pub(super) const COATS: usize = 4;
/// The rings of its trunk and of its tail down to the hold.
const RINGS: f32 = 30.0;
/// Slices of its body along each ring, and corners round it.
const SLICES: usize = 3;
const SIDES: usize = 12;
/// How often its tail winds round, and how far (in its lengths) from the middle of what it holds.
const WINDS: f32 = 1.6;
const WIND_R: f32 = 0.045;

/// Its back's line from the neck to where the tail starts to wind, in its lengths, with its half
/// depth and half breadth there.
const SPINE: [[f32; 4]; 9] = [
    [0.012, 0.335, 0.046, 0.036],
    [-0.030, 0.275, 0.048, 0.040],
    [-0.040, 0.205, 0.062, 0.048],
    [-0.022, 0.120, 0.085, 0.058],
    [-0.012, 0.030, 0.092, 0.060],
    [-0.030, -0.060, 0.066, 0.048],
    [-0.055, -0.145, 0.036, 0.032],
    [-0.062, -0.230, 0.027, 0.025],
    [-0.040, -0.305, 0.021, 0.020],
];

/// Through `p` at `t`, 0 to 1, smoothly.
fn along(p: &[[f32; 4]], t: f32) -> Vec4 {
    let last = p.len() - 1;
    let x = t.clamp(0.0, 1.0) * last as f32;
    let k = (x as usize).min(last - 1);
    let at = |j: usize| Vec4::from(p[j.min(last)]);
    let (a, b, c, d) = (at(k.saturating_sub(1)), at(k), at(k + 1), at(k + 2));
    let f = x - k as f32;
    let bend = (c - a) * f + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f;
    b + 0.5 * (bend + (3.0 * b - a - 3.0 * c + d) * f * f * f)
}

/// The middle of its body, from the neck (0) over the start of the winding (`WOUND_FROM`) to the
/// tip of its tail (1), and its half depth and breadth.
fn body_at(t: f32) -> (Vec3, Vec2) {
    let hold = SEAHORSE_HOLD.as_vec2();
    let coil = |w: f32| {
        // Round the upright stem it holds, down as it goes.
        let turn = PI + TAU * WINDS * w;
        let (s, c) = turn.sin_cos();
        let out = WIND_R * (1.0 - 0.15 * w);
        Vec3::new(hold.x + out * c, hold.y + 0.05 - 0.09 * w, out * s)
    };
    if t < WOUND_FROM {
        let s = along(&SPINE, t / WOUND_FROM);
        return (Vec3::new(s.x, s.y, 0.0), Vec2::new(s.z, s.w));
    }
    let w = (t - WOUND_FROM) / (1.0 - WOUND_FROM);
    let [x, y, deep, _] = SPINE[SPINE.len() - 1];
    // From the end of the spine into the winding.
    let from = Vec3::new(x, y, 0.0) + Vec3::new(0.02, -0.075, 0.0) * w * 4.0;
    let at = from.lerp(coil(w), smooth(0.0, 0.22, w));
    (at, Vec2::splat(deep + (0.007 - deep) * w.sqrt()))
}

const WOUND_FROM: f32 = 0.70;

/// Its colours: the skin, the ridges of its rings, and the bars across its back.
fn coat_of(coat: usize) -> [Vec3; 3] {
    let c = |r, g, b| Vec3::new(r, g, b);
    match coat % COATS {
        0 => [
            c(0.66, 0.43, 0.05),
            c(0.80, 0.62, 0.20),
            c(0.42, 0.22, 0.03),
        ],
        1 => [
            c(0.56, 0.17, 0.05),
            c(0.74, 0.36, 0.16),
            c(0.30, 0.07, 0.03),
        ],
        2 => [
            c(0.23, 0.15, 0.07),
            c(0.44, 0.34, 0.19),
            c(0.09, 0.055, 0.03),
        ],
        _ => [
            c(0.58, 0.51, 0.37),
            c(0.76, 0.70, 0.56),
            c(0.27, 0.17, 0.09),
        ],
    }
}

/// The model `long` m from its crown to its tail.
pub(super) fn seahorse(coat: usize, long: f32) -> Model {
    let [skin, ridge, bar] = coat_of(coat);
    let rows = RINGS as usize * SLICES;
    // The middle, the ways across it, and its half depth and breadth at each slice. The frame is
    // carried along, so the tail doesn't twist where it starts to wind.
    let mut frames = Vec::with_capacity(rows + 1);
    let mut side = Vec3::Z;
    for k in 0..=rows {
        let t = k as f32 / rows as f32;
        let (at, half) = body_at(t);
        let step = 0.25 / rows as f32;
        let way = (body_at((t + step).min(1.0)).0 - body_at((t - step).max(0.0)).0).normalize();
        side = side.reject_from(way).normalize();
        let end = if k == 0 || k == rows { 0.02 } else { 1.0 };
        frames.push((at, side.cross(way), side, half * end));
    }
    let ring = |t: f32| (TAU * RINGS * t).cos();
    let mut trunk = Builder::default();
    trunk.sheet(rows, SIDES, |around, t| {
        let (at, front, side, half) = frames[(t * rows as f32).round() as usize];
        let (s, c) = (TAU * around).sin_cos();
        // Bony rings, with a knob where each crosses one of its ridges.
        let knob = (4.0 * TAU * around).cos().max(0.0);
        let swell = 1.0 + (0.045 + 0.09 * knob) * ring(t).max(0.0);
        (at + swell * (front * half.x * c + side * half.y * s)) * long
    });
    let paint = |p: Vec3, n: Vec3| {
        let q = p / long;
        // Its bars show on its back, and its rings by the slice they stand on.
        let near = (0..=rows).min_by(|a, b| {
            let away = |k: &usize| frames[*k].0.distance_squared(q);
            away(a).total_cmp(&away(b))
        });
        let t = near.unwrap_or(0) as f32 / rows as f32;
        let bars = smooth(0.25, 0.8, (TAU * 5.5 * t + 0.6).sin()) * smooth(0.5, -0.4, n.x);
        let own = skin.lerp(bar, 0.95 * bars);
        let speck = smooth(
            0.90,
            0.99,
            (190.0 * q.y).sin() * (170.0 * q.z + 60.0 * q.x).cos(),
        );
        own.lerp(ridge, 0.6 * smooth(0.3, 1.0, ring(t)))
            .lerp(ridge * 1.15, 0.5 * speck)
            * (1.0 - 0.4 * smooth(-0.4, -1.0, ring(t)))
    };
    let mut body = painted(&trunk, paint);

    // The head, bowed a little: a cheek, a long snout with a flared mouth, and a crown.
    let mut head = Builder::default();
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * long;
    oval(&mut head, at(0.045, 0.365, 0.0), at(0.082, 0.056, 0.043));
    taper(
        &mut head,
        at(0.085, 0.355, 0.0),
        at(0.225, 0.305, 0.0),
        0.030 * long,
        0.017 * long,
    );
    taper(
        &mut head,
        at(0.218, 0.307, 0.0),
        at(0.246, 0.298, 0.0),
        0.017 * long,
        0.024 * long,
    );
    taper(
        &mut head,
        at(0.015, 0.395, 0.0),
        at(0.004, 0.445, 0.0),
        0.028 * long,
        0.017 * long,
    );
    for k in 0..5 {
        let (s, c) = (TAU * k as f32 / 5.0).sin_cos();
        let root = at(0.004 + 0.010 * c, 0.438, 0.010 * s);
        let tip = at(0.004 + 0.030 * c, 0.480, 0.028 * s);
        taper(&mut head, root, tip, 0.009 * long, 0.003 * long);
    }
    // A spine over each eye.
    for side in [-1.0f32, 1.0] {
        let tip = at(0.066, 0.436, 0.040 * side);
        taper(
            &mut head,
            at(0.066, 0.400, 0.026 * side),
            tip,
            0.010 * long,
            0.003 * long,
        );
    }
    let face = |p: Vec3, n: Vec3| {
        let q = p / long;
        let bands = 0.55 * bump((q.x - 0.135) / 0.016) + 0.55 * bump((q.x - 0.185) / 0.014);
        let crown = smooth(0.41, 0.47, q.y);
        skin.lerp(bar, bands).lerp(ridge, 0.7 * crown) * (0.88 + 0.12 * n.y)
    };
    add(&mut body, &painted(&head, face));
    for side in [-1.0f32, 1.0] {
        let out = Vec3::new(0.18, 0.12, side).normalize();
        let on = at(0.072, 0.377, 0.0385 * side);
        add(
            &mut body,
            &eye(on, out, 0.019 * long, Vec3::new(0.62, 0.50, 0.16)),
        );
    }

    let clear = skin.lerp(ridge, 0.6);
    // The fin on its back drives it: a fan that ripples.
    let mut back = Builder::default();
    let thin = Vec3::Z * 0.004 * long;
    let edge = (0..=6).map(|k| {
        let a = PI * (k as f32 / 6.0 - 0.5);
        at(-0.035 - 0.075 * a.cos(), 0.058 * a.sin(), 0.0)
    });
    fin(&mut back, &edge.collect::<Vec<_>>(), thin);
    let rays = |p: Vec3| 0.8 + 0.2 * (240.0 * p.y / long).sin();
    let mut limbs = vec![(
        painted(&back, |p, _| clear * rays(p)),
        Limb {
            joint: at(-0.062, -0.005, 0.0),
            axis: Vec3::Y,
            reach: 0.30,
            rest: 0.0,
            lag: 0.0,
        },
    )];
    // A small one behind each cheek steers it.
    for side in [1.0f32, -1.0] {
        let mut ear = Builder::default();
        let edge = (0..=5).map(|k| {
            let a = PI * (k as f32 / 5.0 - 0.5);
            at(-0.050 * a.cos(), 0.034 * a.sin(), 0.014 * side * a.cos())
        });
        fin(&mut ear, &edge.collect::<Vec<_>>(), thin);
        limbs.push((
            painted(&ear, |p, _| clear * rays(p)),
            Limb {
                joint: at(-0.012, 0.322, 0.040 * side),
                axis: Vec3::Y,
                reach: 0.35,
                rest: 0.35 * side,
                lag: 1.1,
            },
        ));
    }
    Model { body, limbs }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_tail_winds_round_what_it_holds() {
        let hold = SEAHORSE_HOLD.as_vec2();
        let mut turned = 0.0;
        let mut last: Option<Vec2> = None;
        for k in 0..=200 {
            let t = 0.8 + 0.2 * k as f32 / 200.0;
            let (at, half) = body_at(t);
            let off = Vec2::new(at.x - hold.x, at.z);
            // Clear of the stem, and close about it.
            assert!(
                (0.02..0.06).contains(&(off.length() - half.x)),
                "{t}: {off}"
            );
            assert!((at.y - hold.y).abs() < 0.07, "{t}: {at}");
            turned += last.map_or(0.0, |l| l.angle_to(off));
            last = Some(off);
        }
        assert!(turned.abs() > TAU, "{turned}");
    }

    #[test]
    fn its_body_runs_on_without_a_break() {
        for k in 0..1000 {
            let t = k as f32 / 1000.0;
            let (a, b) = (body_at(t), body_at(t + 0.001));
            assert!(a.0.distance(b.0) < 0.006, "{t}: {} {}", a.0, b.0);
            assert!(a.1.distance(b.1) < 0.008, "{t}");
        }
    }
}
