//! An octopus on the bed: a soft bag of a body behind two raised eyes, and eight arms that curl and
//! uncurl round it, set with suckers underneath.

use std::f32::consts::{PI, TAU};

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use timefly_geom::Builder;

use super::animal_models::{Limb, Model, add, b_bubble, eye, painted, smooth};

/// How many colourings it comes in: it takes on those of the ground.
pub(super) const COATS: usize = 4;
const ARMS: usize = 8;

/// The skin, its blotches, and the pale side of its arms.
fn coat_of(coat: usize) -> [Vec3; 3] {
    let c = |r, g, b| Vec3::new(r, g, b);
    match coat % COATS {
        0 => [
            c(0.42, 0.15, 0.07),
            c(0.21, 0.065, 0.035),
            c(0.68, 0.48, 0.38),
        ],
        1 => [
            c(0.43, 0.33, 0.19),
            c(0.21, 0.145, 0.08),
            c(0.66, 0.58, 0.45),
        ],
        2 => [
            c(0.25, 0.20, 0.15),
            c(0.11, 0.085, 0.065),
            c(0.56, 0.48, 0.40),
        ],
        _ => [
            c(0.50, 0.24, 0.10),
            c(0.68, 0.47, 0.28),
            c(0.72, 0.56, 0.44),
        ],
    }
}

/// Skin at `p` (in its lengths): blotches of two sizes with pale flecks between.
fn mottled([skin, blotch, pale]: [Vec3; 3], p: Vec3) -> Vec3 {
    let big = (17.0 * p.x + 3.0).sin() * (19.0 * p.z + 9.0 * p.y).sin();
    let small = (61.0 * p.x + 13.0 * p.y).sin() * (57.0 * p.z).sin() * (49.0 * p.y + 1.0).cos();
    skin.lerp(blotch, 0.8 * smooth(0.0, 0.6, big + 0.5 * small))
        .lerp(pale, 0.55 * smooth(0.35, 0.8, small - 0.4 * big))
}

/// One arm from its root at the origin out along `+x` over the bed: its middle and its radius at
/// `t`, 0 the root and 1 the tip. `own` (0 to 1) sets how it lies.
fn arm_at(t: f32, own: f32) -> (Vec3, f32) {
    // It bends to one side, more and more toward the tip, which curls right round.
    let hand = if (own * 7.0).fract() < 0.5 { 1.0 } else { -1.0 };
    // The line of the arm, summed along its bend.
    let steps = (t * 48.0).ceil().max(1.0) as usize;
    let mut at = Vec3::ZERO;
    for k in 0..steps {
        let u = t * (k as f32 + 0.5) / steps as f32;
        let b = hand * (0.5 + 0.8 * own) * u + hand * 3.6 * smooth(0.5, 1.0, u).powi(2);
        at += Vec3::new(b.cos(), 0.0, b.sin()) * (0.56 * t / steps as f32);
    }
    let radius = 0.034 * (1.0 - t).powf(0.8) + 0.0035;
    // Down from the body to the bed, and up again a little in a loop.
    let high = 0.055 * (1.0 - smooth(0.0, 0.3, t))
        + 0.040 * own * (PI * ((t - 0.35) / 0.4).clamp(0.0, 1.0)).sin();
    at.y = high + 0.9 * radius;
    (at, radius)
}

/// The arm numbered `k`, as [`arm_at`] lays it.
fn arm(k: usize, long: f32, coat: [Vec3; 3]) -> Mesh {
    /// How far (m a length) the water moves the tip.
    const GIVE: f32 = 0.035;
    let own = (k as f32 * 0.618).fract();
    let (rows, sides) = (24, 8);
    let mut b = Builder::default();
    let at = |t: f32| arm_at(t, own);
    b.sheet(rows, sides, |around, t| {
        let (middle, r) = at(t);
        let way = (at((t + 0.01).min(1.0)).0 - at((t - 0.01).max(0.0)).0).normalize();
        let side = way.cross(Vec3::Y).normalize();
        let up = side.cross(way);
        let (s, c) = (TAU * around).sin_cos();
        // A web joins the arms at their roots.
        let web = 1.0 + 0.7 * smooth(0.2, 0.0, t) * s.abs();
        (middle + r * (up * c + side * s * web)) * long
    });
    // Suckers in two rows underneath, seen where the arm lifts.
    let mut cups = Builder::default();
    for j in 0..14 {
        let t = 0.10 + 0.8 * j as f32 / 14.0;
        let (middle, r) = at(t);
        let way = (at(t + 0.01).0 - at(t - 0.01).0).normalize();
        let side = way.cross(Vec3::Y).normalize() * if j % 2 == 0 { 1.0 } else { -1.0 };
        let on = middle + r * (0.80 * side - 0.66 * Vec3::Y);
        b_bubble(&mut cups, on * long, 0.36 * r * long);
    }
    let turn = Quat::from_rotation_y(-TAU * k as f32 / ARMS as f32);
    let mut mesh = painted(&b, |p, n| {
        let own = mottled(coat, turn * (p / long) * 1.3);
        own.lerp(coat[2], 0.75 * smooth(-0.25, -0.75, n.y))
    });
    add(&mut mesh, &painted(&cups, |_, _| coat[2]));
    let give: Vec<f32> = match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(points)) => {
            let far = |p: &[f32; 3]| (Vec3::from(*p).length() / (0.5 * long)).min(1.0);
            points
                .iter()
                .map(|p| GIVE * long * far(p).powi(2))
                .collect()
        }
        _ => Vec::new(),
    };
    if let Some(VertexAttributeValues::Float32x4(colours)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
    {
        for (colour, give) in colours.iter_mut().zip(give) {
            colour[3] = 1.0 - give;
        }
    }
    mesh
}

/// The model about `long` m across its arms, its foot at the origin.
pub(super) fn octopus(coat: usize, long: f32) -> Model {
    let coat = coat_of(coat);
    // From the head, between the arms, back to the tip of its bag, which leans up and behind:
    // the middle, and the half height and breadth.
    const BAG: [[f32; 4]; 10] = [
        [0.105, 0.050, 0.012, 0.016],
        [0.090, 0.066, 0.046, 0.056],
        [0.050, 0.090, 0.066, 0.074],
        [0.010, 0.112, 0.066, 0.070],
        [-0.030, 0.128, 0.060, 0.066],
        [-0.085, 0.146, 0.078, 0.088],
        [-0.150, 0.156, 0.090, 0.102],
        [-0.215, 0.154, 0.080, 0.090],
        [-0.265, 0.144, 0.050, 0.056],
        [-0.288, 0.138, 0.010, 0.012],
    ];
    let mut bag = Builder::default();
    let (rows, sides) = (27, 18);
    bag.sheet(rows, sides, |around, k| {
        let x = k * (BAG.len() - 1) as f32;
        let i = (x as usize).min(BAG.len() - 2);
        let f = smooth(0.0, 1.0, x - i as f32) * 0.5 + 0.5 * (x - i as f32);
        let s = Vec4::from(BAG[i]).lerp(Vec4::from(BAG[i + 1]), f);
        let (sin, cos) = (TAU * around).sin_cos();
        // Warts stand up on its back.
        let wart = (41.0 * s.x).sin() * (5.0 * TAU * around).cos();
        let swell = 1.0 + 0.055 * smooth(0.35, 0.9, wart) * smooth(-0.2, 0.4, cos);
        Vec3::new(s.x, s.y + swell * s.z * cos, -swell * s.w * sin) * long
    });
    let mut body = painted(&bag, |p, n| {
        mottled(coat, p / long).lerp(coat[2], 0.45 * smooth(-0.4, -0.9, n.y))
    });
    // The eyes stand up on two mounds, each with its slit of a pupil in a gold ring.
    let mut mounds = Builder::default();
    for side in [-1.0f32, 1.0] {
        let on = Vec3::new(0.028, 0.158, 0.046 * side) * long;
        timefly_geom::oval(&mut mounds, on, Vec3::new(0.036, 0.034, 0.028) * long);
    }
    // The siphon beside its neck.
    let siphon = Vec3::new(-0.01, 0.085, 0.066) * long;
    let mouth = siphon + Vec3::new(0.050, -0.006, 0.030) * long;
    timefly_geom::taper(&mut mounds, siphon, mouth, 0.022 * long, 0.014 * long);
    add(&mut body, &painted(&mounds, |p, _| mottled(coat, p / long)));
    for side in [-1.0f32, 1.0] {
        let out = Vec3::new(0.30, 0.22, side).normalize();
        let on =
            Vec3::new(0.028, 0.158, 0.046 * side) + out * Vec3::new(0.036, 0.034, 0.028) * 0.93;
        add(
            &mut body,
            &eye(on * long, out, 0.0165 * long, Vec3::new(0.62, 0.44, 0.12)),
        );
    }
    let limbs = (0..ARMS).map(|k| {
        let turn = TAU * (k as f32 + 0.5) / ARMS as f32;
        let (s, c) = turn.sin_cos();
        let limb = Limb {
            joint: Vec3::new(0.030 + 0.050 * c, 0.0, -0.050 * s) * long,
            axis: Vec3::Y,
            reach: 0.13,
            rest: turn,
            lag: 2.4 * k as f32,
        };
        (arm(k, long, coat), limb)
    });
    Model {
        limbs: limbs.collect(),
        body,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_arms_lie_on_the_bed_and_run_out_to_curled_tips() {
        for k in 0..ARMS {
            let own = (k as f32 * 0.618).fract();
            for j in 0..=50 {
                let (at, r) = arm_at(j as f32 / 50.0, own);
                assert!(at.y - r > -0.005, "arm {k}: {at}");
                assert!(at.length() < 0.6, "arm {k}: {at}");
            }
            let out = |t: f32| arm_at(t, own).0.length();
            assert!(out(0.7) > 0.3, "arm {k}: {}", out(0.7));
            // The tip has turned back on itself.
            let way = |t: f32| arm_at(t, own).0 - arm_at(t - 0.02, own).0;
            assert!(way(1.0).dot(way(0.4)) < 0.0, "arm {k}");
        }
    }
}
