//! The model of a monitor that lives by water: two metres of lizard, more than half of it a tail
//! flattened from side to side, which it swims with. A water monitor's back is a dark brown with
//! rows of yellow spots across it, its belly pale, and dark and pale rings alternate down its
//! tail. A Nile monitor is olive, with rows of greenish yellow rings, and has dark bars across a
//! yellow belly
//! ([Animal Diversity Web](https://animaldiversity.org/accounts/Varanus_niloticus/)). They are
//! drawn, walk and swim with the sea animals ([`super::aquatic`]).

use super::aquatic::FOOT_OUT_M;
use bevy::color::Mix;
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};
use timefly_core::ease::smoothstep_f32;
use timefly_core::maritime::wildlife::Animal;
use timefly_core::shore_walk::WalkPose;
use timefly_landmarks::geometry::{Builder, loft_between, oval, section_through, taper, textured};
use timefly_texgen::scales::FLANK;

/// Its profile from the tail's tip to the nose, as [`super::aquatic::sections`].
pub(super) const SECTIONS: [[f32; 4]; 18] = [
    [-1.40, -0.066, 0.005, 0.003],
    [-1.10, -0.050, 0.020, 0.008],
    [-0.80, -0.030, 0.034, 0.014],
    [-0.55, -0.012, 0.046, 0.024],
    [-0.36, -0.004, 0.055, 0.043],
    [-0.24, 0.000, 0.066, 0.076],
    [-0.06, 0.000, 0.083, 0.112],
    [0.10, 0.002, 0.081, 0.106],
    [0.21, 0.012, 0.064, 0.076],
    [0.30, 0.032, 0.046, 0.050],
    [0.39, 0.056, 0.040, 0.043],
    [0.45, 0.068, 0.040, 0.049],
    [0.50, 0.069, 0.038, 0.047],
    [0.55, 0.063, 0.028, 0.034],
    [0.59, 0.058, 0.022, 0.025],
    [0.615, 0.056, 0.017, 0.020],
    [0.628, 0.055, 0.009, 0.012],
    [0.632, 0.055, 0.002, 0.003],
];

/// Where its tail bends (x, m).
pub(super) const JOINTS: [f32; 3] = [-0.32, -0.66, -1.0];

/// Where its legs join it, as a crocodile's.
pub(super) const LEG_ROOTS: [Vec3; 4] = [
    Vec3::new(0.20, -0.008, 0.052),
    Vec3::new(0.20, -0.008, -0.052),
    Vec3::new(-0.21, -0.008, 0.052),
    Vec3::new(-0.21, -0.008, -0.052),
];
/// How far (m) under its middle the ground it lies on is.
const GROUND_M: f32 = -0.085;

/// Where its tongue comes out.
pub(super) const TONGUE_ROOT: Vec3 = Vec3::new(0.618, 0.047, 0.);
const TONGUE_M: f32 = 0.085;

const EYE: Vec3 = Vec3::new(0.512, 0.083, 0.041);
const EYE_M: f32 = 0.0085;

/// Rings along the body and down the tail (m apart), and the points round each: close enough for
/// the pattern, which lies in the corners' colours.
const STEP_M: [f32; 2] = [0.011, 0.018];
const COLS: [usize; 2] = [32, 14];

/// The piece from one x to another, with the overlap that closes a joint as it bends.
fn piece(ends: [f32; 2], step: f32, cols: usize) -> Builder {
    let mut b = Builder::default();
    loft_between(&mut b, &SECTIONS, ends, step, cols);
    b
}

fn overlap(joint: f32) -> f32 {
    let [_, _, h, w] = section_through(&SECTIONS, joint);
    0.6 * h.max(w)
}

fn trunk() -> Builder {
    let nose = SECTIONS[SECTIONS.len() - 1][0];
    let joint = JOINTS[0];
    let mut b = piece([joint - overlap(joint), nose], STEP_M[0], COLS[0]);
    for side in [-1., 1.] {
        oval(
            &mut b,
            EYE * Vec3::new(1., 1., side),
            Vec3::new(EYE_M, EYE_M, 0.6 * EYE_M),
        );
    }
    b
}

fn tail(k: usize) -> Builder {
    let front = JOINTS[k] + overlap(JOINTS[k]);
    let back = JOINTS
        .get(k + 1)
        .map_or(SECTIONS[0][0], |j| j - overlap(*j));
    piece([back, front], STEP_M[1], COLS[1])
}

/// The body ahead of its tail, and the whole tail, as [`super::aquatic::body_parts`].
pub(super) fn body_parts() -> [Builder; 2] {
    let mut whole = Builder::default();
    for k in 0..JOINTS.len() {
        whole.append_shifted(&tail(k), Vec3::ZERO);
    }
    [trunk(), whole]
}

/// Leg `k` about its root: the upper arm out and level, the forearm down to a foot flat on the
/// ground, with five long toes and their claws.
pub(super) fn leg(k: usize) -> Builder {
    let side = if k.is_multiple_of(2) { 1. } else { -1. };
    let hind = k >= 2;
    let at = |x, y, z: f32| Vec3::new(x, y, z * side);
    let ground = GROUND_M - LEG_ROOTS[k].y;
    let bulk = if hind { 1.2 } else { 1. };
    let elbow = at(if hind { 0.075 } else { -0.045 }, 0.002, 0.135);
    let wrist = at(
        if hind { -0.02 } else { 0.005 },
        ground + 0.022,
        FOOT_OUT_M - 0.02,
    );
    let mut b = Builder::default();
    tube(&mut b, Vec3::ZERO, elbow, [0.040 * bulk, 0.027 * bulk]);
    oval(&mut b, elbow, Vec3::splat(0.0275 * bulk));
    tube(&mut b, elbow, wrist, [0.026 * bulk, 0.015 * bulk]);
    oval(&mut b, wrist, Vec3::splat(0.0155 * bulk));
    let palm = at(wrist.x + 0.015, ground + 0.013, FOOT_OUT_M);
    oval(&mut b, palm, Vec3::new(0.032, 0.013, 0.024));
    for toe in -2..=2 {
        let (s, c) = (0.36 * toe as f32 + 0.35 * side).sin_cos();
        let long = 0.075 - 0.008 * (toe as f32 * side - 0.5).abs();
        let way = Vec3::new(c, 0., s);
        let knuckle = palm + way * 0.6 * long + Vec3::Y * 0.004;
        let tip = palm + way * long - Vec3::Y * 0.004;
        taper(&mut b, palm, knuckle, 0.0095, 0.0075);
        taper(&mut b, knuckle, tip, 0.0075, 0.005);
        taper(
            &mut b,
            tip,
            tip + way * 0.02 - Vec3::Y * 0.007,
            0.0042,
            0.0006,
        );
    }
    b
}

/// A straight limb, with rings enough for its pattern.
fn tube(b: &mut Builder, from: Vec3, to: Vec3, [r, s]: [f32; 2]) {
    let axis = (to - from).normalize();
    let u = axis.any_orthonormal_vector();
    let v = axis.cross(u);
    let rows = ((to - from).length() / 0.014).ceil() as usize;
    b.sheet(rows, 12, |around, along| {
        let (sin, cos) = (TAU * around).sin_cos();
        from.lerp(to, along) + (u * cos + v * sin) * (r + (s - r) * along)
    });
}

/// How a corner lies round the body: 0 on the ridge of the back to 1 in the middle of the belly,
/// and how far (m) down from the ridge that is.
fn round(p: Vec3) -> [f32; 2] {
    let [_, y, h, w] = section_through(&SECTIONS, p.x);
    let turn = (p.z.abs() / w).atan2((p.y - y) / h) / PI;
    [turn, turn * PI * 0.5 * (h + w)]
}

/// The colours of one kind and how they lie.
struct Paint {
    dark: Srgba,
    yellow: Srgba,
    pale: Srgba,
    head: Srgba,
    /// The rows of spots across its back: how far apart (m) those and the spots in them are, how
    /// big a spot is, and how much of its middle is dark.
    rows: [f32; 2],
    spot_m: f32,
    hollow: f32,
    /// How big (m) the spots on its legs are.
    leg_spot_m: f32,
    /// How far under its belly the dark bars of its flanks reach ([`round`]).
    bars_to: f32,
    /// How clear the stripe behind its eye and the bands across its snout are.
    mask: f32,
}

const WATER: Paint = Paint {
    dark: Srgba::rgb(0.215, 0.185, 0.145),
    yellow: Srgba::rgb(0.80, 0.69, 0.38),
    pale: Srgba::rgb(0.80, 0.73, 0.52),
    head: Srgba::rgb(0.30, 0.27, 0.20),
    rows: [0.062, 0.046],
    spot_m: 0.0125,
    hollow: 0.,
    leg_spot_m: 0.0062,
    bars_to: 0.86,
    mask: 1.,
};

const NILE: Paint = Paint {
    dark: Srgba::rgb(0.215, 0.215, 0.165),
    yellow: Srgba::rgb(0.76, 0.72, 0.42),
    pale: Srgba::rgb(0.80, 0.76, 0.52),
    head: Srgba::rgb(0.34, 0.33, 0.25),
    rows: [0.066, 0.040],
    spot_m: 0.0145,
    hollow: 0.45,
    leg_spot_m: 0.0068,
    bars_to: 1.2,
    mask: 0.25,
};

impl Paint {
    fn of(animal: Animal) -> &'static Paint {
        if animal == Animal::NileMonitor {
            &NILE
        } else {
            &WATER
        }
    }
}

const BLACK: Srgba = Srgba::rgb(0.055, 0.048, 0.042);
const PINK: Srgba = Srgba::rgb(0.55, 0.36, 0.42);

/// A number from 0 to 1 for a pair of whole ones.
fn chance(a: i32, b: i32) -> f32 {
    let h = (a as u32).wrapping_mul(0x9e37_79b9) ^ (b as u32).wrapping_mul(0x85eb_ca6b);
    let h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    (h >> 12) as f32 / (1u32 << 20) as f32
}

/// How much of a yellow spot covers `(u, v)`: one near the middle of each cell of `size` (m),
/// every other row shifted by half, of the radius (m) `r`.
fn spots([u, v]: [f32; 2], size: [f32; 2], r: f32) -> f32 {
    let row = (u / size[0]).floor();
    let shift = 0.5 * (row as i32).rem_euclid(2) as f32;
    let file = (v / size[1] + shift).floor();
    let id = |k| chance(row as i32 * 7 + k, file as i32);
    let du = u - (row + 0.5 + 0.2 * (id(0) - 0.5)) * size[0];
    let dv = v - (file + 0.5 - shift + 0.2 * (id(1) - 0.5)) * size[1];
    let r = r * (0.75 + 0.5 * id(2));
    1. - smoothstep_f32(0.65 * r, 1.25 * r, du.hypot(dv))
}

/// The colour of its body and tail at `p`.
fn paint(coat: &Paint, p: Vec3) -> LinearRgba {
    let (dark, yellow, pale) = (coat.dark, coat.yellow, coat.pale);
    let side = Vec3::new(p.x, p.y, p.z.abs());
    if side.distance(EYE) < 1.4 * EYE_M && side.z > EYE.z - 0.002 {
        return BLACK.into();
    }
    let [turn, down] = round(p);
    let belly = smoothstep_f32(0.66, 0.80, turn);
    let colour = if p.x < JOINTS[0] + 0.06 {
        // Rings down the tail, the pale ones narrower.
        let ring = (0.5 + 0.5 * (TAU * p.x / 0.088).cos()).powi(3);
        let ring =
            smoothstep_f32(0.25, 0.6, ring) * (0.85 - 0.35 * smoothstep_f32(-0.9, -1.35, p.x));
        dark.mix(&yellow, ring).mix(&pale, 0.5 * belly)
    } else if p.x < 0.30 {
        let spot = |r| spots([p.x, down], coat.rows, r);
        let ring = spot(coat.spot_m) - 0.8 * spot(coat.hollow * coat.spot_m);
        let back = dark.mix(&yellow, 0.9 * ring);
        // Dark bars come down the flanks over the pale belly.
        let bar = smoothstep_f32(0.55, 0.8, 0.5 + 0.5 * (TAU * p.x / coat.rows[0]).cos())
            * (1. - smoothstep_f32(coat.bars_to - 0.08, coat.bars_to + 0.09, turn));
        back.mix(&pale, belly * (1. - 0.8 * bar))
    } else {
        face(coat, p, turn, down)
    };
    colour.into()
}

/// The neck and the head: speckled, a black stripe from the eye to the neck with a yellow one
/// under it, dark bands across a pale snout.
fn face(coat: &Paint, p: Vec3, turn: f32, down: f32) -> Srgba {
    let (dark, yellow, pale) = (coat.dark, coat.yellow, coat.pale);
    let speckle = spots([p.x, down], [0.022, 0.019], 0.0052);
    let top = dark.mix(&coat.head, smoothstep_f32(0.36, 0.46, p.x));
    let mut colour = top.mix(
        &yellow,
        0.75 * speckle * (1. - smoothstep_f32(0.47, 0.52, p.x)),
    );
    let along = smoothstep_f32(0.33, 0.38, p.x) * (1. - smoothstep_f32(0.505, 0.52, p.x));
    let stripe = |from: f32, to: f32| {
        let edge = 0.03;
        coat.mask
            * along
            * smoothstep_f32(from - edge, from + edge, turn)
            * (1. - smoothstep_f32(to - edge, to + edge, turn))
    };
    colour = colour
        .mix(&BLACK, stripe(0.36, 0.52))
        .mix(&yellow, 0.85 * stripe(0.52, 0.64));
    let lid = 1. - smoothstep_f32(0.012, 0.024, Vec3::new(p.x, p.y, p.z.abs()).distance(EYE));
    colour = colour.mix(&yellow, 0.7 * lid);
    let snout = smoothstep_f32(0.535, 0.555, p.x);
    let band = smoothstep_f32(0.45, 0.75, 0.5 + 0.5 * (TAU * (p.x - 0.571) / 0.034).cos());
    let nose = coat.head.mix(&pale, 0.6).mix(&dark, 0.9 * coat.mask * band);
    colour
        .mix(&nose, snout)
        .mix(&pale, smoothstep_f32(0.62, 0.72, turn))
}

/// The colour of leg `k` at `p` from its root: dark with small yellow spots, black claws.
fn paint_leg(coat: &Paint, k: usize, p: Vec3) -> LinearRgba {
    let out = p.z.abs();
    let foot = Vec2::new(p.x, out - FOOT_OUT_M).length();
    let speckle = spots([out, p.x + p.y], [0.025, 0.024], coat.leg_spot_m);
    let claw =
        smoothstep_f32(0.080, 0.088, foot) * f32::from(p.y + LEG_ROOTS[k].y < GROUND_M + 0.02);
    let fade = 1. - smoothstep_f32(FOOT_OUT_M - 0.03, FOOT_OUT_M, out);
    let colour = coat.dark.mix(&coat.yellow, 0.8 * speckle * fade);
    colour.mix(&BLACK, claw).into()
}

/// Its scales are the small ones of a crocodile's flanks, this many textures to the metre: about
/// half a centimetre across.
const SCALES_PER_M: f32 = 10.0;

/// `b` with its colours and its scales.
fn drawn(b: &Builder, colour: impl Fn(Vec3) -> LinearRgba, skin: impl Fn(Vec3) -> Vec2) -> Mesh {
    let mut mesh = b.smooth_mesh();
    let points: Vec<Vec3> = b.faces().flatten().collect();
    let colours: Vec<[f32; 4]> = points
        .iter()
        .map(|&p| {
            let c = colour(p);
            [c.red, c.green, c.blue, 1.]
        })
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    // To and fro within the band of small scales.
    let [from, to] = FLANK;
    let within = |v: f32| {
        let t = (v / (to - from)).rem_euclid(2.);
        from + (to - from) * t.min(2. - t)
    };
    let uv: Vec<Vec2> = points
        .iter()
        .map(|&p| {
            let at = skin(p) * SCALES_PER_M;
            Vec2::new(at.x, within(at.y))
        })
        .collect();
    textured(mesh, &uv)
}

fn along_body(p: Vec3) -> Vec2 {
    Vec2::new(p.x, round(p)[1])
}

pub(super) fn body(animal: Animal) -> Mesh {
    drawn(&trunk(), |p| paint(Paint::of(animal), p), along_body)
}

pub(super) fn link(animal: Animal, k: usize) -> Mesh {
    drawn(&tail(k), |p| paint(Paint::of(animal), p), along_body)
}

pub(super) fn leg_mesh(animal: Animal, k: usize) -> Mesh {
    let skin = |p: Vec3| Vec2::new(p.z, p.x + p.y);
    drawn(&leg(k), |p| paint_leg(Paint::of(animal), k, p), skin)
}

/// Its tongue about its root, stretched out: long, thin and deeply forked.
pub(super) fn tongue() -> Mesh {
    let mut b = Builder::default();
    let fork = Vec3::X * 0.55 * TONGUE_M;
    taper(&mut b, Vec3::ZERO, fork, 0.0036, 0.0026);
    for side in [-1., 1.] {
        let tip = Vec3::new(TONGUE_M, 0.002, 0.014 * side);
        taper(&mut b, fork, tip, 0.0022, 0.0005);
    }
    drawn(&b, |_| PINK.into(), |p| p.xz())
}

/// How far out its tongue is, 0 to 1, at time `t` (s) for the animal in pool slot `index`: out and
/// in again twice, every few seconds.
pub(super) fn flick(index: usize, t: f64) -> f32 {
    const EVERY_S: f64 = 4.3;
    const OUT_S: f64 = 0.45;
    let t = (t + 1.37 * index as f64).rem_euclid(EVERY_S);
    if t < 2. * OUT_S {
        (std::f64::consts::PI * t / OUT_S).sin().abs() as f32
    } else {
        0.
    }
}

pub(super) fn tongue_transform(index: usize, t: f64) -> Transform {
    let out = flick(index, t);
    // It waves up and down as it comes.
    let wave = 0.3 * (out - 0.5);
    Transform::from_translation(TONGUE_ROOT)
        .with_rotation(Quat::from_rotation_z(wave))
        .with_scale(Vec3::new(out.max(0.01), 1., 1.))
}

/// How far (radians) its tail turns at joint `k`: at rest it lies in a curve, swaying a little; a
/// wave runs down it as the animal walks and, much wider, as it swims.
pub(super) fn link_turn(k: usize, index: usize, t: f64, walk: &Option<WalkPose>) -> f32 {
    let (moving, wet) = walk.map_or((0., 0.), |w| (w.moving as f32, w.afloat as f32));
    let phase = (std::f64::consts::TAU * t / 1.6 + 1.7 * index as f64) as f32 - 1.1 * k as f32;
    let reach = 0.02 + 0.10 * moving * (1. - wet) + wet * (0.08 + 0.24 * moving);
    let side = if index.is_multiple_of(2) { 1. } else { -1. };
    let curl = 0.24 * side * (1. - moving).max(0.) * (1. - wet);
    curl + reach * phase.sin()
}

/// Where the tail behind joint `k` is in the body's frame, turned about that joint and those ahead
/// of it.
pub(super) fn link_transform(k: usize, index: usize, t: f64, walk: &Option<WalkPose>) -> Transform {
    (0..=k).fold(Transform::IDENTITY, |ahead, j| {
        let [_, y, ..] = section_through(&SECTIONS, JOINTS[j]);
        let joint = Vec3::new(JOINTS[j], y, 0.);
        ahead
            * Transform::from_translation(joint)
            * Transform::from_rotation(Quat::from_rotation_y(link_turn(j, index, t, walk)))
            * Transform::from_translation(-joint)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::{DVec2, DVec3};

    fn walking(moving: f64, afloat: f64) -> Option<WalkPose> {
        Some(WalkPose {
            at: DVec2::ZERO,
            feet_m: 0.,
            heading: DVec2::X,
            up: DVec3::Y,
            afloat,
            walked_m: 0.,
            moving,
        })
    }

    #[test]
    fn it_is_two_metres_long_and_lies_on_its_belly_and_feet() {
        let [front, tail] = body_parts();
        let ends = |b: &Builder, of: fn(&Vec3) -> f32| {
            let of = b.positions().iter().map(of);
            of.fold([f32::MAX, f32::MIN], |[lo, hi], v| [lo.min(v), hi.max(v)])
        };
        let long = ends(&front, |p| p.x)[1] - ends(&tail, |p| p.x)[0];
        assert!((1.95..2.1).contains(&long), "{long}");
        assert!((ends(&front, |p| p.y)[0] - GROUND_M).abs() < 0.004);
        assert!(ends(&tail, |p| p.y)[0] >= GROUND_M);
        for (k, root) in LEG_ROOTS.into_iter().enumerate() {
            let low = ends(&leg(k), |p| p.y)[0] + root.y;
            assert!((low - GROUND_M).abs() < 0.012, "{k}: {low}");
        }
    }

    #[test]
    fn their_backs_are_dark_with_yellow_spots_and_their_bellies_pale() {
        for coat in [&WATER, &NILE] {
            spotted(coat);
        }
    }

    fn spotted(coat: &Paint) {
        let light = |c: LinearRgba| c.red + c.green + c.blue;
        let round = |x: f32, turn: f32| {
            let [_, y, h, w] = section_through(&SECTIONS, x);
            let (s, c) = (PI * turn).sin_cos();
            light(paint(coat, Vec3::new(x, y + h * c, w * s)))
        };
        let mean = |from: f32, to: f32, turns: [f32; 2]| {
            let n = 60;
            let at = |i: i32, n: i32, [a, b]: [f32; 2]| a + (b - a) * i as f32 / n as f32;
            let all = (0..n).flat_map(|i| (0..n).map(move |j| (i, j)));
            all.map(|(i, j)| round(at(i, n, [from, to]), at(j, n, turns)))
                .sum::<f32>()
                / (n * n) as f32
        };
        let back = mean(-0.2, 0.25, [0., 0.5]);
        let belly = mean(-0.2, 0.25, [0.85, 1.]);
        let dark = light(coat.dark.into());
        assert!(back > 1.3 * dark && back < 5. * dark, "{back} {dark}");
        // A Nile monitor's has bars across it.
        assert!(
            belly > if coat.bars_to > 1. { 1.5 } else { 2.5 } * back,
            "{belly} {back}"
        );
        // The tail's rings.
        let ridge: Vec<f32> = (0..90)
            .map(|i| round(-0.4 - 0.008 * i as f32, 0.2))
            .collect();
        let turns = ridge
            .windows(2)
            .filter(|w| (w[0] > 3. * dark) != (w[1] > 3. * dark));
        assert!((12..22).contains(&turns.count()));
    }

    /// The joints stay shut and a wave runs down the tail, wider as it swims than as it walks, and
    /// hardly at all at rest.
    #[test]
    fn a_wave_runs_down_its_tail_as_it_swims() {
        let swing = |walk: Option<WalkPose>| {
            let ends = (0..64).map(|i| {
                let t = 0.1 * f64::from(i);
                let tip = Vec3::new(SECTIONS[0][0], 0., 0.);
                link_transform(2, 0, t, &walk).transform_point(tip).z
            });
            let [lo, hi] = ends.fold([f32::MAX, f32::MIN], |[lo, hi], z| [lo.min(z), hi.max(z)]);
            hi - lo
        };
        let [rest, walk, swim] = [None, walking(1., 0.), walking(1., 1.)].map(swing);
        assert!(
            rest < 0.1 && walk > 1.5 * rest && swim > 2. * walk,
            "{rest} {walk} {swim}"
        );
        assert!(swim < 1.2, "{swim}");
        for (k, x) in JOINTS.into_iter().enumerate().skip(1) {
            let joint = Vec3::new(x, 0., 0.);
            for walk in [None, walking(1., 1.)] {
                let before = link_transform(k - 1, 3, 1.3, &walk).transform_point(joint);
                let behind = link_transform(k, 3, 1.3, &walk).transform_point(joint);
                assert!(before.distance(behind) < 1e-3, "{k}");
            }
        }
    }

    #[test]
    fn it_flicks_its_tongue_now_and_then() {
        let out: Vec<f32> = (0..430).map(|i| flick(0, 0.01 * f64::from(i))).collect();
        assert!(out.iter().any(|o| *o > 0.99));
        let shown = out.iter().filter(|o| **o > 0.).count();
        assert!((60..120).contains(&shown), "{shown}");
        assert_ne!(flick(0, 0.2), flick(1, 0.2));
    }
}
