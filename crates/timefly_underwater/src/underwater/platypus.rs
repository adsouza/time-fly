//! A platypus: a flat furry body with a duck's bill of grey leather and a beaver's tail. It rows
//! with its wide webbed forefeet, one and then the other, and steers with the hind ones. Its eyes
//! are shut under the water; the bill finds the way.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use timefly_geom::{Builder, oval};

use super::animal_models::{Limb, Model, add, along, b_bubble, bump, painted, smooth};

/// Its fur from under the bill (0.1) to the root of the tail: how far along from the bill's tip,
/// its middle's height, and its half height and breadth, in its lengths.
const FUR: [[f32; 4]; 10] = [
    [0.105, 0.004, 0.0004, 0.0006],
    [0.115, 0.004, 0.024, 0.036],
    [0.150, 0.006, 0.036, 0.046],
    [0.200, 0.006, 0.046, 0.057],
    [0.270, 0.002, 0.056, 0.076],
    [0.370, 0.0, 0.067, 0.097],
    [0.500, 0.0, 0.070, 0.106],
    [0.620, 0.0, 0.060, 0.094],
    [0.715, 0.002, 0.040, 0.064],
    [0.770, 0.004, 0.024, 0.045],
];
/// Its bill, from the tip: as [`FUR`].
const BILL: [[f32; 4]; 6] = [
    [0.0, -0.004, 0.0004, 0.0006],
    [0.006, -0.004, 0.008, 0.030],
    [0.030, -0.003, 0.011, 0.047],
    [0.070, 0.0, 0.013, 0.045],
    [0.105, 0.003, 0.019, 0.037],
    [0.130, 0.005, 0.021, 0.036],
];
/// Where the tail bends, from its middle, and its length behind there.
const JOINT: f32 = -0.24;
const TAIL: f32 = 0.26;

const BROWN: Vec3 = Vec3::new(0.105, 0.060, 0.034);
const PALE: Vec3 = Vec3::new(0.34, 0.245, 0.165);
const LEATHER: Vec3 = Vec3::new(0.075, 0.080, 0.092);

/// Its fur at `q` (in its lengths) where it faces `n`: dense and brown, silvery tan below.
fn fur(q: Vec3, n: Vec3) -> Vec3 {
    let tufts = (170.0 * q.x + 3.0 * (90.0 * q.z).sin()).sin() * (140.0 * q.z + 60.0 * q.x).cos();
    BROWN.lerp(PALE, smooth(0.15, -0.6, n.y)) * (1.0 + 0.13 * tufts)
}

/// A tube through `sections`, `around` it and `k` of the way back.
fn hull(sections: &[[f32; 4]], around: f32, k: f32) -> Vec3 {
    let [from, to] = [sections[0][0], sections[sections.len() - 1][0]];
    let t = from + (to - from) * k;
    let [y, high, broad] = along(sections, t);
    let (s, c) = (TAU * around).sin_cos();
    Vec3::new(0.5 - t, y + high.max(0.0) * c, -broad.max(0.0) * s)
}

/// A webbed foot that reaches `reach` out to its `side` from its joint, `wide` across at its end,
/// swept `back`, with the claws at its edge.
fn foot(long: f32, side: f32, [reach, wide, back]: [f32; 3]) -> Mesh {
    let mut web = Builder::default();
    web.sheet(11, 10, |around, k| {
        let (s, c) = (-side * TAU * around).sin_cos();
        // A short arm, and the web that opens from it like a fan.
        let round = (1.0 - ((k - 0.82) / 0.18).max(0.0).powi(2)).max(0.0).sqrt();
        let half = (0.22 + 0.28 * smooth(0.25, 0.8, k)) * wide * round;
        let thick = (0.012 * (1.0 - smooth(0.1, 0.55, k)) + 0.0025) * round;
        // The toes' ends stand a little farther out than the web between them.
        let toes = 0.05 * reach * (5.0 * PI * c).cos() * smooth(0.7, 1.0, k);
        Vec3::new(
            half * c - back * k * k,
            thick * s,
            side * (reach * k + toes),
        ) * long
    });
    painted(&web, |p, n| {
        let q = p / long;
        let out = (q.z * side / reach).clamp(0.0, 1.0);
        let toe = bump((((q.x + back * out * out) / wide * 5.0).rem_euclid(1.0) - 0.5) / 0.28);
        let web = LEATHER.lerp(Vec3::new(0.16, 0.135, 0.12), 0.7 * toe);
        fur(q, n).lerp(web, smooth(0.2, 0.45, out))
    })
}

/// The model `long` m from the end of its bill to the end of its tail.
pub(super) fn platypus(long: f32) -> Model {
    let mut trunk = Builder::default();
    trunk.sheet(26, 16, |around, k| hull(&FUR, around, k.powf(1.25)) * long);
    let mut body = painted(&trunk, |p, n| {
        let q = p / long;
        let t = 0.5 - q.x;
        // The furrow of the eye and the ear, shut, with a pale patch before it.
        let high = (q.y - 0.024) / 0.012;
        let furrow = bump((t - 0.178) / 0.026) * bump(high);
        let patch = bump((t - 0.158) / 0.013) * bump(high + 0.2);
        fur(q, n)
            .lerp(PALE * 1.5, 0.8 * patch)
            .lerp(Vec3::splat(0.012), 0.85 * furrow)
    });

    let mut bill = Builder::default();
    bill.sheet(14, 16, |around, k| hull(&BILL, around, k) * long);
    let leather = |p: Vec3, _: Vec3| {
        let q = p / long;
        // The mouth's line runs round the edge; below it the bill is paler.
        let below = smooth(0.0, -0.006, q.y + 0.004);
        let pores = (900.0 * q.x).sin() * (900.0 * q.z).sin();
        LEATHER.lerp(Vec3::new(0.27, 0.20, 0.18), 0.8 * below) * (1.0 + 0.12 * pores)
    };
    add(&mut body, &painted(&bill, leather));
    // The bill's shield, a flap of the same leather that lies back over the brow.
    let mut shield = Builder::default();
    oval(
        &mut shield,
        Vec3::new(0.383, 0.021, 0.0) * long,
        Vec3::new(0.022, 0.011, 0.043) * long,
    );
    add(
        &mut body,
        &painted(&shield, |_, n| LEATHER * (1.0 + 0.3 * n.y)),
    );
    let mut nostrils = Builder::default();
    for side in [-1.0f32, 1.0] {
        let at = Vec3::new(0.474, 0.0055, 0.008 * side) * long;
        b_bubble(&mut nostrils, at, 0.0032 * long);
    }
    add(&mut body, &painted(&nostrils, |_, _| Vec3::splat(0.012)));

    let mut limbs = Vec::new();
    // Its tail: flat and broad, coarser and darker than the body.
    let mut paddle = Builder::default();
    paddle.sheet(14, 14, |around, k| {
        let (s, c) = (TAU * around).sin_cos();
        let round = (1.0 - ((k - 0.7) / 0.3).max(0.0).powi(2)).max(0.0).sqrt();
        let [_, high, root] = along(&FUR, 0.5 - JOINT);
        let broad = (root + (0.064 - root) * smooth(0.0, 0.5, k)) * round;
        let high = (high + (0.012 - high) * smooth(0.0, 0.5, k)) * (1.0 - 0.4 * k) * round;
        Vec3::new(-TAIL * k, high * c, -broad * s) * long
    });
    let tail = Limb {
        joint: Vec3::new(JOINT, along(&FUR, 0.5 - JOINT)[0], 0.0) * long,
        axis: Vec3::Z,
        reach: 0.07,
        rest: 0.03,
        lag: 0.9,
    };
    let coarse = painted(&paddle, |p, n| 0.75 * fur(0.6 * p / long, n));
    limbs.push((coarse, tail));
    for side in [1.0f32, -1.0] {
        let first = side > 0.0;
        // It rows with one forefoot and then the other.
        let fore = Limb {
            joint: Vec3::new(0.225, -0.022, 0.066 * side) * long,
            axis: Vec3::Y * side,
            reach: 0.75,
            rest: 0.05,
            lag: if first { 0.0 } else { PI },
        };
        limbs.push((foot(long, side, [0.165, 0.155, 0.02]), fore));
        // The hind feet trail, and tilt to steer.
        let hind = Limb {
            joint: Vec3::new(-0.205, -0.012, 0.058 * side) * long,
            axis: Vec3::Y * side,
            reach: 0.12,
            rest: 0.75,
            lag: if first { 1.0 } else { 1.0 + PI },
        };
        limbs.push((foot(long, side, [0.115, 0.085, 0.03]), hind));
    }
    Model { body, limbs }
}

#[cfg(test)]
mod tests {
    use bevy::mesh::VertexAttributeValues;

    use super::*;

    fn points(mesh: &Mesh) -> Vec<Vec3> {
        let Some(VertexAttributeValues::Float32x3(points)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no points");
        };
        points.iter().copied().map(Vec3::from).collect()
    }

    #[test]
    fn it_is_flat_with_a_bill_ahead_and_a_tail_behind() {
        let Model { body, limbs } = platypus(1.0);
        let body = points(&body);
        let most = |f: fn(Vec3) -> f32| body.iter().copied().map(f).fold(f32::MIN, f32::max);
        assert!((most(|p| p.x) - 0.5).abs() < 0.01, "the bill's tip");
        assert!(most(|p| p.y) < 0.75 * most(|p| p.z), "wider than high");
        let (tail, joint) = &limbs[0];
        let back = points(tail).into_iter().map(|p| p.x + joint.joint.x);
        assert!((back.fold(0.0, f32::min) + 0.5).abs() < 0.01);
        assert_eq!(limbs.len(), 5, "a tail and four feet");
    }

    #[test]
    fn it_pulls_each_forefoot_back_as_the_other_comes_forward() {
        let limbs = platypus(1.0).limbs;
        let forward = |foot: usize, beat: f64| {
            let (mesh, limb) = &limbs[foot];
            let far = |p: &Vec3| p.z.abs();
            let points = points(mesh);
            let tip = points.iter().max_by(|a, b| far(a).total_cmp(&far(b)));
            limb.at(beat).transform_point(*tip.unwrap()).x - limb.joint.x
        };
        for (beat, one) in [(PI / 2.0, 1.0), (1.5 * PI, -1.0)] {
            let (left, right) = (forward(1, beat.into()), forward(3, beat.into()));
            assert!(left * one * right * one < 0.0, "{left} {right}");
            assert!((left - right).abs() > 0.15, "{left} {right}");
        }
    }
}
