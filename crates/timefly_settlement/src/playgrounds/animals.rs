//! The animals to climb on in New York's playgrounds
//! ([`timefly_core::settlement::city::play_statues`]): each kind carved once out of a solid
//! ([`timefly_geom::sculpt`]) as the painted concrete ones are cast, thick in the leg and smooth
//! enough to sit on, and stood where the playground's equipment leaves the most room.

use std::sync::OnceLock;

use super::{Colour, PlacedPlayground};
use crate::prelude::*;
use bevy_asset::RenderAssetUsages;
use bevy_mesh::{Indices, Mesh, PrimitiveTopology};
use timefly_core::settlement::city::play_statues::Animal;
use timefly_core::settlement::sites::seed_unit_at;
use timefly_geom::Builder;
use timefly_geom::sculpt::{carve, egg, limb, melt, quick_surface};

// The paints of the parks department's concrete, each a little worn.
const GREY: Colour = [142, 144, 142];
const DARK_GREY: Colour = [92, 96, 100];
const GREEN_GREY: Colour = [84, 104, 92];
const BLUE_GREY: Colour = [108, 132, 148];
const SEA_BLUE: Colour = [62, 112, 158];
const TERRACOTTA: Colour = [178, 98, 66];
const TAN: Colour = [186, 152, 108];
const PINK_BROWN: Colour = [174, 128, 112];
const BROWN: Colour = [118, 82, 58];
const LEAF: Colour = [76, 134, 74];
const WHITE: Colour = [214, 212, 204];
const BRONZE: Colour = [96, 82, 58];

/// How far (m) a figure's feet reach into the ground, for its slope.
const FOOTING_M: f32 = 0.2;
/// The room (m) left between an animal and the equipment round it.
const ROOM_M: f32 = 0.6;
/// The spots tried for an animal are this far apart (m).
const SPOT_M: f32 = 0.5;
/// How far off (m) the surface the air is asked for, to darken a figure's hollows.
const HOLLOW_M: f32 = 0.14;

/// One kind of animal, facing `+x`, its feet at `y` = 0.
struct Figure {
    /// The distance to its skin from a point on its own right half (`z` ≥ 0).
    shape: fn(Vec3) -> f32,
    /// Where its eye is, and how large (m).
    eye: (Vec3, f32),
    /// The box it stands in, and the cells it is carved in (m).
    lo: Vec3,
    hi: Vec3,
    cell: f32,
    paints: &'static [Colour],
}

/// Limbs from one joint to the next, each joint a point and a thickness.
fn chain(p: Vec3, joints: &[(Vec3, f32)], soft: f32) -> f32 {
    joints
        .windows(2)
        .map(|j| limb(p, j[0].0, j[1].0, [j[0].1, j[1].1]))
        .reduce(|a, b| melt(a, b, soft))
        .unwrap_or(f32::MAX)
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A joint of a chain in the middle plane.
fn mid(x: f32, y: f32, r: f32) -> (Vec3, f32) {
    (v(x, y, 0.0), r)
}

/// A thick leg from `top` down into the ground.
fn leg(p: Vec3, top: Vec3, foot: Vec2, [ra, rb]: [f32; 2]) -> f32 {
    limb(p, top, v(foot.x, -FOOTING_M, foot.y), [ra, rb])
}

/// `p` turned about `at` in the middle plane, so that what is built level there leans up by
/// `angle`.
fn leaned(p: Vec3, at: Vec3, angle: f32) -> Vec3 {
    at + Quat::from_rotation_z(-angle) * (p - at)
}

fn elephant(p: Vec3) -> f32 {
    let body = egg(p, v(-0.12, 0.66, 0.0), v(0.74, 0.44, 0.42));
    let head = egg(p, v(0.62, 0.92, 0.0), v(0.32, 0.34, 0.28));
    let trunk = chain(
        p,
        &[
            mid(0.82, 0.86, 0.15),
            mid(1.02, 0.52, 0.12),
            mid(1.08, 0.2, 0.09),
            mid(1.26, 0.13, 0.08),
        ],
        0.06,
    );
    let mut d = melt(body, head, 0.2);
    for (x, foot) in [(0.32, 0.34), (-0.56, -0.6)] {
        d = melt(
            d,
            leg(p, v(x, 0.5, 0.22), Vec2::new(foot, 0.25), [0.19, 0.18]),
            0.1,
        );
    }
    d = melt(d, trunk, 0.1);
    d = melt(
        d,
        limb(p, v(0.8, 0.72, 0.13), v(1.02, 0.66, 0.17), [0.05, 0.035]),
        0.03,
    );
    let tail = limb(p, v(-0.82, 0.74, 0.0), v(-0.92, 0.36, 0.0), [0.05, 0.035]);
    d = melt(d, tail, 0.05);
    // The ears stand off the head, ribbed like fans.
    let q = Quat::from_rotation_y(0.55) * (p - v(0.5, 0.94, 0.27));
    let ribs = 0.012 * (26.0 * q.y.atan2(q.z + 0.12)).sin();
    let ear = egg(q, v(0.0, -0.04, 0.2), v(0.075, 0.4, 0.27)) - ribs;
    melt(d, ear, 0.05)
}

fn camel(p: Vec3) -> f32 {
    let mut d = egg(p, v(-0.05, 0.4, 0.0), v(0.82, 0.36, 0.34));
    for x in [-0.36, 0.22] {
        d = melt(d, egg(p, v(x, 0.84, 0.0), v(0.21, 0.3, 0.2)), 0.16);
    }
    let neck = chain(
        p,
        &[
            mid(0.62, 0.5, 0.2),
            mid(0.98, 0.62, 0.15),
            mid(1.06, 1.12, 0.11),
        ],
        0.12,
    );
    let head = limb(p, v(1.05, 1.2, 0.0), v(1.36, 1.12, 0.0), [0.13, 0.09]);
    d = melt(d, melt(neck, head, 0.08), 0.12);
    // Kneeling, its legs folded under it.
    for (a, b) in [(0.62, 0.16), (-0.2, -0.72)] {
        let shin = limb(p, v(a, 0.06, 0.28), v(b, 0.06, 0.32), [0.15, 0.13]);
        d = melt(d, shin, 0.12);
    }
    d = melt(d, egg(p, v(-0.05, 0.0, 0.0), v(0.74, 0.22, 0.34)), 0.12);
    let ear = limb(p, v(0.98, 1.3, 0.08), v(0.93, 1.41, 0.11), [0.04, 0.025]);
    d = melt(d, ear, 0.03);
    let tail = limb(p, v(-0.84, 0.5, 0.0), v(-0.95, 0.16, 0.0), [0.05, 0.04]);
    melt(d, tail, 0.05)
}

/// A hippopotamus but for its head.
fn hippo_body(p: Vec3) -> f32 {
    let mut d = egg(p, v(-0.18, 0.56, 0.0), v(0.86, 0.44, 0.46));
    for (x, foot) in [(0.3, 0.34), (-0.7, -0.72)] {
        d = melt(
            d,
            leg(p, v(x, 0.4, 0.25), Vec2::new(foot, 0.27), [0.19, 0.17]),
            0.1,
        );
    }
    let tail = limb(p, v(-1.0, 0.66, 0.0), v(-1.08, 0.4, 0.0), [0.06, 0.04]);
    melt(d, tail, 0.05)
}

fn hippo(p: Vec3) -> f32 {
    let head = limb(p, v(0.5, 0.68, 0.0), v(0.86, 0.6, 0.0), [0.3, 0.22]);
    let snout = egg(p, v(1.05, 0.5, 0.0), v(0.25, 0.22, 0.29));
    let mut d = melt(hippo_body(p), melt(head, snout, 0.14), 0.14);
    d = melt(d, egg(p, v(1.16, 0.7, 0.12), Vec3::splat(0.06)), 0.05);
    d = melt(d, egg(p, v(0.72, 0.88, 0.17), Vec3::splat(0.08)), 0.05);
    let ear = limb(p, v(0.5, 0.94, 0.2), v(0.46, 1.04, 0.24), [0.05, 0.04]);
    d = melt(d, ear, 0.03);
    // Its mouth, a groove round the snout.
    carve(d, egg(p, v(1.18, 0.42, 0.0), v(0.36, 0.018, 0.36)), 0.03)
}

fn hippo_yawning(p: Vec3) -> f32 {
    let neck = v(0.52, 0.66, 0.0);
    let up = leaned(p, neck, 0.85);
    let down = leaned(p, neck, -0.12);
    let jaw = |q: Vec3, wide: f32| egg(q, neck + v(0.42, 0.0, 0.0), v(0.5, 0.2, wide));
    let mut d = melt(jaw(up, 0.32), jaw(down, 0.31), 0.06);
    d = melt(
        d,
        limb(p, v(0.42, 0.68, 0.0), v(0.58, 0.74, 0.0), [0.32, 0.27]),
        0.12,
    );
    d = melt(hippo_body(p), d, 0.14);
    // Hollow between its jaws: a seat with a tongue.
    let gape = leaned(p, neck, 0.36);
    d = carve(
        d,
        egg(gape, neck + v(0.56, 0.0, 0.0), v(0.42, 0.17, 0.25)),
        0.06,
    );
    for (q, side) in [(down, 1.0), (up, -1.0)] {
        let root = neck + v(0.76, 0.1 * side, 0.17);
        let tusk = limb(q, root, root + v(0.02, 0.2 * side, 0.0), [0.055, 0.035]);
        d = melt(d, tusk, 0.03);
    }
    d = melt(
        d,
        egg(up, neck + v(0.2, 0.2, 0.18), Vec3::splat(0.075)),
        0.05,
    );
    d = melt(
        d,
        egg(up, neck + v(0.82, 0.13, 0.12), Vec3::splat(0.06)),
        0.05,
    );
    let ear = limb(p, v(0.38, 0.96, 0.2), v(0.33, 1.08, 0.25), [0.05, 0.04]);
    melt(d, ear, 0.03)
}

fn dolphin(p: Vec3) -> f32 {
    // Arched on its belly, its head and its tail in the air.
    let mut d = chain(
        p,
        &[
            mid(-0.98, 0.92, 0.07),
            mid(-0.66, 0.52, 0.16),
            mid(-0.2, 0.38, 0.28),
            mid(0.3, 0.46, 0.29),
            mid(0.72, 0.8, 0.2),
        ],
        0.2,
    );
    let beak = limb(p, v(0.8, 0.86, 0.0), v(1.0, 0.98, 0.0), [0.12, 0.06]);
    d = melt(d, beak, 0.07);
    let flat = |q: Vec3, at: Vec3| at + (q - at) * v(1.0, 1.0, 2.2);
    let root = v(-0.02, 0.62, 0.0);
    let fin = limb(flat(p, root), root, v(-0.26, 0.98, 0.0), [0.17, 0.05]) / 2.2;
    d = melt(d, fin, 0.06);
    // The flukes lie flat across the tail.
    let tail = v(-0.98, 0.94, 0.0);
    let q = leaned(p, tail, 2.3);
    let q = tail + (q - tail) * v(1.0, 2.2, 1.0);
    let fluke = limb(q, tail, tail + v(0.2, 0.0, 0.34), [0.13, 0.04]) / 2.2;
    d = melt(d, fluke, 0.05);
    let flipper = limb(p, v(0.34, 0.42, 0.24), v(0.14, 0.18, 0.52), [0.1, 0.045]);
    d = melt(d, flipper, 0.05);
    let plinth = egg(p, v(-0.02, -0.05, 0.0), v(0.72, 0.22, 0.42));
    melt(d, plinth, 0.1)
}

fn frog(p: Vec3) -> f32 {
    let body = egg(
        leaned(p, v(0.0, 0.42, 0.0), 0.45),
        v(-0.05, 0.42, 0.0),
        v(0.62, 0.34, 0.44),
    );
    let head = egg(p, v(0.42, 0.74, 0.0), v(0.36, 0.25, 0.4));
    let mut d = melt(body, head, 0.14);
    // Its mouth runs all the way round.
    d = carve(d, egg(p, v(0.62, 0.7, 0.0), v(0.44, 0.02, 0.5)), 0.03);
    d = melt(d, egg(p, v(0.36, 0.98, 0.24), Vec3::splat(0.14)), 0.05);
    d = melt(d, egg(p, v(-0.36, 0.26, 0.42), v(0.4, 0.26, 0.19)), 0.07);
    d = melt(d, egg(p, v(-0.06, 0.0, 0.56), v(0.36, 0.1, 0.17)), 0.05);
    let arm = limb(p, v(0.42, 0.52, 0.32), v(0.52, 0.08, 0.42), [0.13, 0.1]);
    d = melt(d, arm, 0.06);
    d = melt(d, egg(p, v(0.62, 0.0, 0.44), v(0.2, 0.09, 0.16)), 0.05);
    let seat = egg(p, v(-0.05, -0.06, 0.0), v(0.66, 0.16, 0.5));
    melt(d, seat, 0.06)
}

fn aardvark(p: Vec3) -> f32 {
    // Its back arched and its long head down to the ground.
    let mut d = chain(
        p,
        &[
            mid(-1.12, 0.08, 0.07),
            mid(-0.72, 0.52, 0.19),
            mid(-0.22, 0.76, 0.32),
            mid(0.28, 0.66, 0.27),
            mid(0.68, 0.42, 0.17),
            mid(1.14, 0.08, 0.075),
        ],
        0.18,
    );
    for (x, y, foot) in [(-0.5, 0.52, -0.52), (0.24, 0.52, 0.26)] {
        let post = leg(p, v(x, y, 0.18), Vec2::new(foot, 0.22), [0.17, 0.14]);
        // Rings round its feet.
        let rings = 0.012 * (55.0 * p.y).sin().max(0.0) * f32::from(p.y < 0.3);
        d = melt(d, post - rings, 0.08);
    }
    let ear = limb(p, v(0.74, 0.46, 0.08), v(0.76, 0.86, 0.19), [0.075, 0.05]);
    melt(d, ear, 0.04)
}

fn bear(p: Vec3) -> f32 {
    // Sitting up, its paws on its knees.
    let mut d = egg(p, v(-0.05, 0.5, 0.0), v(0.42, 0.56, 0.42));
    d = melt(d, egg(p, v(0.08, 1.2, 0.0), v(0.28, 0.27, 0.29)), 0.12);
    let muzzle = limb(p, v(0.24, 1.14, 0.0), v(0.4, 1.1, 0.0), [0.14, 0.09]);
    d = melt(d, muzzle, 0.05);
    d = melt(d, egg(p, v(0.03, 1.44, 0.21), v(0.06, 0.1, 0.1)), 0.03);
    let thigh = limb(p, v(0.02, 0.18, 0.28), v(0.52, 0.12, 0.34), [0.21, 0.16]);
    d = melt(d, thigh, 0.07);
    d = melt(d, egg(p, v(0.66, 0.2, 0.35), v(0.1, 0.2, 0.14)), 0.05);
    let arm = chain(
        p,
        &[
            (v(0.06, 0.88, 0.32), 0.15),
            (v(0.26, 0.6, 0.42), 0.13),
            (v(0.46, 0.42, 0.3), 0.11),
        ],
        0.06,
    );
    d = melt(d, arm, 0.05);
    let seat = egg(p, v(0.05, -0.05, 0.0), v(0.52, 0.16, 0.44));
    melt(d, seat, 0.06)
}

fn turtle(p: Vec3) -> f32 {
    let dome = egg(p, v(0.0, 0.16, 0.0), v(0.7, 0.46, 0.58));
    // Plates cut in its shell.
    let cut = [(p.x.abs() - 0.22).abs(), (p.z.abs() - 0.24).abs()]
        .into_iter()
        .fold(f32::MAX, f32::min);
    let shell = dome + 0.022 * (1.0 - cut / 0.035).max(0.0);
    let rim = egg(p, v(0.0, 0.15, 0.0), v(0.78, 0.1, 0.66));
    let mut d = melt(shell, rim, 0.05);
    let head = chain(p, &[mid(0.6, 0.2, 0.14), mid(0.92, 0.36, 0.16)], 0.05);
    d = melt(d, head, 0.05);
    for (x, out) in [(0.44, 0.62), (-0.46, -0.66)] {
        let foot = limb(p, v(x, 0.12, 0.42), v(out, 0.0, 0.7), [0.15, 0.12]);
        d = melt(d, foot, 0.05);
    }
    let tail = limb(p, v(-0.7, 0.12, 0.0), v(-0.92, 0.04, 0.0), [0.08, 0.04]);
    d = melt(d, tail, 0.04);
    melt(d, egg(p, v(0.0, -0.04, 0.0), v(0.64, 0.17, 0.52)), 0.05)
}

fn seal(p: Vec3) -> f32 {
    let mut d = chain(
        p,
        &[
            mid(-0.98, 0.1, 0.09),
            mid(-0.5, 0.22, 0.22),
            mid(0.04, 0.34, 0.33),
            mid(0.36, 0.72, 0.24),
            mid(0.5, 1.06, 0.18),
        ],
        0.2,
    );
    let muzzle = limb(p, v(0.6, 1.08, 0.0), v(0.74, 1.12, 0.0), [0.11, 0.075]);
    d = melt(d, muzzle, 0.06);
    let flipper = limb(p, v(0.22, 0.4, 0.26), v(0.42, 0.03, 0.54), [0.12, 0.08]);
    d = melt(d, flipper, 0.06);
    let foot = limb(p, v(-0.96, 0.08, 0.04), v(-1.22, 0.06, 0.22), [0.08, 0.06]);
    d = melt(d, foot, 0.05);
    melt(d, egg(p, v(-0.1, -0.05, 0.0), v(0.62, 0.18, 0.34)), 0.06)
}

fn whale(p: Vec3) -> f32 {
    let mut d = egg(p, v(0.35, 0.5, 0.0), v(1.5, 0.62, 0.6));
    let tail = chain(
        p,
        &[
            mid(-0.6, 0.46, 0.4),
            mid(-1.4, 0.5, 0.2),
            mid(-1.95, 0.86, 0.1),
        ],
        0.25,
    );
    d = melt(d, tail, 0.25);
    let root = v(-1.95, 0.88, 0.0);
    let q = leaned(p, root, 2.6);
    let q = root + (q - root) * v(1.0, 2.0, 1.0);
    let fluke = limb(q, root, root + v(0.2, 0.0, 0.62), [0.2, 0.07]) / 2.0;
    d = melt(d, fluke, 0.07);
    let fin = limb(p, v(-0.55, 0.88, 0.0), v(-0.8, 1.12, 0.0), [0.1, 0.05]);
    d = melt(d, fin, 0.07);
    // The long mouth, and the pleats of its throat under it.
    d = carve(d, egg(p, v(1.45, 0.52, 0.0), v(0.75, 0.022, 0.9)), 0.04);
    if p.y < 0.45 && p.x > 0.2 {
        d += 0.012 * (1.0 + (42.0 * (p.z / (0.5 + p.y))).sin()) * ((0.45 - p.y) / 0.1).min(1.0);
    }
    let flipper = limb(p, v(0.42, 0.3, 0.5), v(0.0, 0.1, 0.92), [0.13, 0.07]);
    d = melt(d, flipper, 0.07);
    d = melt(d, egg(p, v(0.92, 0.7, 0.51), Vec3::splat(0.07)), 0.04);
    melt(d, egg(p, v(0.3, -0.05, 0.0), v(1.1, 0.2, 0.42)), 0.08)
}

fn horse(p: Vec3) -> f32 {
    let mut d = chain(p, &[mid(-0.48, 0.84, 0.27), mid(0.36, 0.86, 0.26)], 0.1);
    let neck = chain(p, &[mid(0.46, 0.96, 0.21), mid(0.78, 1.42, 0.13)], 0.1);
    let head = limb(p, v(0.8, 1.46, 0.0), v(1.08, 1.16, 0.0), [0.13, 0.085]);
    d = melt(d, melt(neck, head, 0.06), 0.12);
    // Its mane, a ridge along the neck.
    let mane = limb(p, v(0.38, 1.14, 0.0), v(0.7, 1.58, 0.0), [0.07, 0.06]);
    d = melt(d, mane, 0.04);
    let ear = limb(p, v(0.74, 1.56, 0.07), v(0.75, 1.68, 0.09), [0.045, 0.02]);
    d = melt(d, ear, 0.03);
    for (x, foot) in [(0.4, 0.44), (-0.58, -0.6)] {
        let post = leg(p, v(x, 0.72, 0.16), Vec2::new(foot, 0.17), [0.14, 0.095]);
        d = melt(d, post, 0.09);
    }
    let tail = chain(
        p,
        &[
            mid(-0.72, 0.98, 0.08),
            mid(-0.9, 0.78, 0.09),
            mid(-0.9, 0.4, 0.06),
        ],
        0.05,
    );
    melt(d, tail, 0.05)
}

fn owl(p: Vec3) -> f32 {
    let mut d = egg(p, v(0.0, 0.5, 0.0), v(0.34, 0.54, 0.38));
    d = melt(d, egg(p, v(0.03, 1.06, 0.0), v(0.3, 0.27, 0.35)), 0.09);
    let tuft = limb(p, v(0.04, 1.24, 0.22), v(0.02, 1.44, 0.29), [0.08, 0.03]);
    d = melt(d, tuft, 0.04);
    // Round discs about its eyes, the beak between.
    d = carve(d, egg(p, v(0.36, 1.1, 0.14), v(0.1, 0.12, 0.12)), 0.03);
    d = melt(d, egg(p, v(0.27, 1.1, 0.14), Vec3::splat(0.06)), 0.01);
    let beak = limb(p, v(0.32, 1.06, 0.0), v(0.38, 0.94, 0.0), [0.055, 0.025]);
    d = melt(d, beak, 0.02);
    let wing = egg(p, v(-0.06, 0.55, 0.34), v(0.25, 0.46, 0.11));
    d = melt(d, wing, 0.03);
    d = melt(d, egg(p, v(0.26, 0.04, 0.16), v(0.16, 0.08, 0.1)), 0.04);
    melt(d, egg(p, v(0.0, -0.06, 0.0), v(0.36, 0.16, 0.36)), 0.05)
}

fn triceratops(p: Vec3) -> f32 {
    let mut d = egg(p, v(-0.35, 1.0, 0.0), v(1.15, 0.62, 0.6));
    let tail = chain(p, &[mid(-1.2, 0.98, 0.36), mid(-2.25, 0.45, 0.09)], 0.2);
    d = melt(d, tail, 0.25);
    let head = limb(p, v(0.85, 1.0, 0.0), v(1.55, 0.72, 0.0), [0.36, 0.17]);
    d = melt(d, head, 0.18);
    let beak = limb(p, v(1.6, 0.72, 0.0), v(1.74, 0.54, 0.0), [0.13, 0.06]);
    d = melt(d, beak, 0.06);
    // The frill, a scalloped shield leaning back from its neck.
    let q = leaned(p, v(0.78, 1.25, 0.0), 0.5);
    let scallop = 0.035 * (11.0 * (q.y - 1.25).atan2(q.z)).sin();
    let frill = egg(q, v(0.78, 1.42, 0.0), v(0.13, 0.62, 0.72)) - scallop;
    d = melt(d, frill, 0.08);
    let brow = limb(p, v(1.05, 1.24, 0.2), v(1.72, 1.6, 0.3), [0.11, 0.035]);
    d = melt(d, brow, 0.05);
    let nose = limb(p, v(1.5, 0.86, 0.0), v(1.66, 1.12, 0.0), [0.09, 0.035]);
    d = melt(d, nose, 0.04);
    for (x, foot, r) in [(0.35, 0.42, 0.22), (-0.95, -0.98, 0.28)] {
        let post = leg(p, v(x, 0.8, 0.36), Vec2::new(foot, 0.42), [r, 0.2]);
        d = melt(d, post, 0.14);
    }
    d
}

fn hadrosaur(p: Vec3) -> f32 {
    // Up on its hind legs, its tail stretched out behind.
    let mut d = chain(
        p,
        &[
            mid(-2.2, 0.62, 0.08),
            mid(-1.2, 0.9, 0.26),
            mid(-0.35, 1.15, 0.46),
            mid(0.35, 1.5, 0.34),
            mid(0.8, 1.98, 0.18),
            mid(1.0, 2.3, 0.15),
        ],
        0.3,
    );
    let head = limb(p, v(1.02, 2.36, 0.0), v(1.42, 2.24, 0.0), [0.17, 0.1]);
    d = melt(d, head, 0.08);
    let bill = egg(p, v(1.5, 2.2, 0.0), v(0.16, 0.06, 0.15));
    d = melt(d, bill, 0.05);
    let crest = limb(p, v(0.98, 2.46, 0.0), v(0.62, 2.72, 0.0), [0.1, 0.05]);
    d = melt(d, crest, 0.06);
    let hind = chain(
        p,
        &[
            (v(-0.4, 1.0, 0.3), 0.32),
            (v(-0.15, 0.55, 0.38), 0.2),
            (v(-0.38, 0.1, 0.38), 0.14),
        ],
        0.12,
    );
    d = melt(d, hind, 0.12);
    let foot = egg(p, v(-0.22, 0.0, 0.38), v(0.34, 0.14, 0.2));
    d = melt(d, foot, 0.08);
    let arm = chain(
        p,
        &[
            (v(0.45, 1.4, 0.26), 0.13),
            (v(0.66, 1.08, 0.3), 0.09),
            (v(0.92, 1.0, 0.26), 0.07),
        ],
        0.06,
    );
    melt(d, arm, 0.07)
}

fn figure(animal: Animal) -> Figure {
    let small = |shape, eye, lo: Vec3, hi: Vec3, paints| Figure {
        shape,
        eye,
        lo,
        hi,
        cell: 0.042,
        paints,
    };
    match animal {
        Animal::Elephant => small(
            elephant,
            (v(0.86, 1.0, 0.2), 0.05),
            v(-1.05, -0.25, -0.8),
            v(1.4, 1.45, 0.8),
            &[GREEN_GREY, GREY, BLUE_GREY],
        ),
        Animal::Camel => small(
            camel,
            (v(1.14, 1.23, 0.12), 0.035),
            v(-1.05, -0.27, -0.55),
            v(1.5, 1.5, 0.55),
            &[TERRACOTTA, TAN],
        ),
        Animal::Hippo => small(
            hippo,
            (v(0.77, 0.91, 0.23), 0.035),
            v(-1.2, -0.27, -0.55),
            v(1.4, 1.15, 0.55),
            &[DARK_GREY, GREY],
        ),
        Animal::HippoYawning => small(
            hippo_yawning,
            (v(0.5, 0.98, 0.24), 0.035),
            v(-1.2, -0.27, -0.55),
            v(1.5, 1.6, 0.55),
            &[DARK_GREY, GREY],
        ),
        Animal::Dolphin => small(
            dolphin,
            (v(0.82, 0.92, 0.14), 0.035),
            v(-1.35, -0.3, -0.65),
            v(1.2, 1.35, 0.65),
            &[SEA_BLUE, GREY],
        ),
        Animal::Frog => small(
            frog,
            (v(0.45, 1.01, 0.33), 0.055),
            v(-0.95, -0.25, -0.8),
            v(1.0, 1.25, 0.8),
            &[BLUE_GREY, LEAF],
        ),
        Animal::Aardvark => small(
            aardvark,
            (v(0.86, 0.36, 0.13), 0.035),
            v(-1.3, -0.35, -0.5),
            v(1.35, 1.2, 0.5),
            &[PINK_BROWN, TAN],
        ),
        Animal::Bear => small(
            bear,
            (v(0.28, 1.25, 0.13), 0.035),
            v(-0.65, -0.25, -0.65),
            v(0.9, 1.65, 0.65),
            &[BROWN, BRONZE],
        ),
        Animal::Turtle => small(
            turtle,
            (v(0.98, 0.43, 0.12), 0.035),
            v(-1.05, -0.25, -0.95),
            v(1.2, 0.75, 0.95),
            &[LEAF, GREEN_GREY],
        ),
        Animal::Seal => small(
            seal,
            (v(0.6, 1.15, 0.13), 0.04),
            v(-1.4, -0.27, -0.75),
            v(0.95, 1.4, 0.75),
            &[DARK_GREY, BLUE_GREY],
        ),
        Animal::Whale => Figure {
            shape: whale,
            eye: (v(0.93, 0.71, 0.56), 0.06),
            lo: v(-2.35, -0.3, -1.15),
            hi: v(2.0, 1.5, 1.15),
            cell: 0.055,
            paints: &[WHITE],
        },
        Animal::Horse => small(
            horse,
            (v(0.87, 1.46, 0.11), 0.035),
            v(-1.1, -0.3, -0.4),
            v(1.25, 1.8, 0.4),
            &[BROWN, GREY],
        ),
        Animal::Owl => small(
            owl,
            (v(0.33, 1.1, 0.14), 0.045),
            v(-0.5, -0.27, -0.6),
            v(0.55, 1.55, 0.6),
            &[TAN, GREY],
        ),
        Animal::Triceratops => Figure {
            shape: triceratops,
            eye: (v(1.2, 1.08, 0.27), 0.055),
            lo: v(-2.45, -0.45, -0.95),
            hi: v(1.95, 2.25, 0.95),
            cell: 0.06,
            paints: &[GREEN_GREY],
        },
        Animal::Hadrosaur => Figure {
            shape: hadrosaur,
            eye: (v(1.12, 2.43, 0.15), 0.045),
            lo: v(-2.4, -0.25, -0.8),
            hi: v(1.8, 2.9, 0.8),
            cell: 0.06,
            paints: &[TAN],
        },
    }
}

/// How far (m) an animal reaches from the middle of its length, and where that is along `x`.
fn reach(animal: Animal) -> (f32, f32) {
    let f = figure(animal);
    (
        (0.5 * (f.hi.x - f.lo.x)).max(f.hi.z),
        0.5 * (f.lo.x + f.hi.x),
    )
}

/// A carved animal: its points, their normals and how light each is, and its triangles.
struct Carved {
    points: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    tones: Vec<[f32; 4]>,
    triangles: Vec<u32>,
}

fn carved(animal: Animal) -> &'static Carved {
    const N: usize = Animal::ALL.len();
    static CARVED: [OnceLock<Carved>; N] = [const { OnceLock::new() }; N];
    CARVED[animal as usize].get_or_init(|| {
        let f = figure(animal);
        // Cut level under the ground, within its box.
        let foot = f.lo.y + 1.5 * f.cell;
        let shape = |p: Vec3| (f.shape)(v(p.x, p.y, p.z.abs())).max(foot - p.y);
        let skin = quick_surface(shape, f.lo, f.hi, f.cell);
        let h = 0.3 * f.cell;
        // The eye sits on the skin, at the carved point nearest the one its figure names.
        let half = |p: Vec3| v(p.x, p.y, p.z.abs());
        let far = |p: &Vec3| half(*p).distance_squared(f.eye.0);
        let nearest = skin.points.iter().min_by(|a, b| far(a).total_cmp(&far(b)));
        let eye = nearest.map_or(f.eye.0, |p| half(*p));
        let mut out = Carved {
            points: Vec::with_capacity(skin.points.len()),
            normals: Vec::with_capacity(skin.points.len()),
            tones: Vec::with_capacity(skin.points.len()),
            triangles: skin.triangles.iter().flatten().map(|&i| i as u32).collect(),
        };
        for p in skin.points {
            let slope = |axis: Vec3| shape(p + axis * h) - shape(p - axis * h);
            let n = v(slope(Vec3::X), slope(Vec3::Y), slope(Vec3::Z)).normalize_or(Vec3::Y);
            // Dark where the air is close, as grime gathers there, and in the eyes.
            let open = (shape(p + n * HOLLOW_M) / HOLLOW_M).clamp(0.0, 1.0);
            let off = half(p).distance(eye) / f.eye.1;
            let tone = (0.55 + 0.45 * open) * (1.6 * off - 0.9).clamp(0.05, 1.0);
            out.points.push(p.to_array());
            out.normals.push(n.to_array());
            out.tones.push([tone, tone, tone, 1.0]);
        }
        out
    })
}

/// `animal`'s mesh, facing `+x` with its feet at the origin's height, each point's colour how
/// much of the paint's light it gives back.
pub fn animal_mesh(animal: Animal) -> Mesh {
    let c = carved(animal);
    let uv = vec![[0.0f32; 2]; c.points.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, c.points.clone())
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, c.normals.clone())
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, c.tones.clone())
    .with_inserted_indices(Indices::U32(c.triangles.clone()))
}

/// An animal in its place, in its playground's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Standing {
    pub animal: Animal,
    pub paint: Colour,
    pub transform: Transform,
}

/// The rectangles on the ground that things stand on or over.
struct Taken(Vec<(Vec2, Vec2)>);

impl Taken {
    /// Every triangle of the playground's `parts`, and the way in through each gate.
    fn by(parts: &[(Colour, Builder)], pad: Vec2) -> Taken {
        let mut boxes: Vec<_> = parts
            .iter()
            .flat_map(|(_, b)| b.faces())
            .map(|t| {
                let t = t.map(|p| Vec2::new(p.x, p.z));
                (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]))
            })
            .collect();
        let gate = if pad.x >= pad.y {
            Vec2::Y * pad.y
        } else {
            Vec2::X * pad.x
        };
        boxes.extend([gate, -gate].map(|g| (g - 1.0, g + 1.0)));
        Taken(boxes)
    }

    /// How far (m) the nearest thing is from `p`.
    fn room(&self, p: Vec2) -> f32 {
        let off = |(lo, hi): &(Vec2, Vec2)| (*lo - p).max(p - *hi).max(Vec2::ZERO).length();
        self.0.iter().map(off).fold(f32::MAX, f32::min)
    }
}

/// The playground's animals, each where the equipment, `parts`, and those before it leave room;
/// one with no room for it is left out.
pub fn animals(p: &PlacedPlayground, parts: &[(Colour, Builder)]) -> Vec<Standing> {
    if p.statues.is_empty() {
        return Vec::new();
    }
    let pad = p.play.pad().half.map(|h| h as f32);
    let pad = Vec2::from(pad);
    let mut taken = Taken::by(parts, pad);
    let unit = |stream: u32, k: usize| seed_unit_at(p.play.seed, stream, k as u64) as f32;
    let mut out = Vec::new();
    for (k, &animal) in p.statues.iter().enumerate() {
        let (half, middle) = reach(animal);
        let Some(at) = spot(&taken, pad, half, unit(90, k)) else {
            continue;
        };
        taken.0.push((at - half, at + half));
        let yaw = std::f32::consts::TAU * unit(91, k);
        let rotation = Quat::from_rotation_y(yaw);
        let ground = p.ground_at([f64::from(at.x), f64::from(at.y)]) - p.ground[4];
        let paints = figure(animal).paints;
        out.push(Standing {
            animal,
            paint: paints[(unit(92, k) * paints.len() as f32) as usize % paints.len()],
            transform: Transform {
                translation: v(at.x, ground, at.y) - rotation * (Vec3::X * middle),
                rotation,
                scale: Vec3::ONE,
            },
        });
    }
    out
}

/// A spot in the play area with room for a figure reaching `half` metres round it: one of those
/// with [`ROOM_M`] to spare, by `pick` (0 to 1).
fn spot(taken: &Taken, pad: Vec2, half: f32, pick: f32) -> Option<Vec2> {
    let n = ((pad - half) / SPOT_M).floor();
    if n.min_element() < 0.0 {
        return None;
    }
    let (nx, nz) = (n.x as i32, n.y as i32);
    let free: Vec<Vec2> = (-nx..=nx)
        .flat_map(|i| (-nz..=nz).map(move |j| Vec2::new(i as f32, j as f32) * SPOT_M))
        .filter(|&at| taken.room(at) >= half + ROOM_M)
        .collect();
    free.get((pick * free.len() as f32) as usize).copied()
}

#[cfg(test)]
mod tests {
    use super::super::{model, tests::play_area};
    use super::*;

    /// Every animal is a closed skin that fits its box and reaches into the ground, with its eyes
    /// painted on.
    #[test]
    fn each_animal_is_carved_whole() {
        for animal in Animal::ALL {
            let f = figure(animal);
            let c = carved(animal);
            for p in &c.points {
                let p = Vec3::from(*p);
                assert!(
                    p.cmpgt(f.lo).all() && p.cmplt(f.hi).all(),
                    "{animal:?}: {p}"
                );
            }
            let mut edges = std::collections::HashSet::new();
            for t in c.triangles.as_chunks::<3>().0 {
                for (i, j) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                    edges.insert((i, j));
                }
            }
            assert!(
                edges.iter().all(|&(i, j)| edges.contains(&(j, i))),
                "{animal:?} has a hole"
            );
            assert!(
                (2_000..20_000).contains(&(c.triangles.len() / 3)),
                "{animal:?}: {}",
                c.triangles.len() / 3
            );
            let foot = c.points.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
            assert!(foot < -0.1, "{animal:?} stands at {foot}");
            assert!(c.tones.iter().any(|t| t[0] < 0.2), "{animal:?} has no eyes");
            assert!(!f.paints.is_empty());
        }
    }

    /// The animals stand in the play area, clear of the equipment and one another.
    #[test]
    fn animals_stand_clear_of_the_equipment() {
        for seed in 0..40 {
            let p = play_area([14.0, 9.0], seed).with(vec![Animal::Elephant, Animal::Frog], None);
            let parts = model(&p);
            let standing = animals(&p, &parts);
            assert!(!standing.is_empty(), "{seed}");
            let taken = Taken::by(&parts, Vec2::new(14.0, 9.0));
            let middles: Vec<_> = standing
                .iter()
                .map(|s| {
                    let (half, middle) = reach(s.animal);
                    let at = s.transform.transform_point(Vec3::X * middle);
                    assert!(taken.room(at.xz()) >= half + ROOM_M - 0.01, "{seed}: {s:?}");
                    assert!(at.x.abs() + half <= 14.0 && at.z.abs() + half <= 9.0);
                    (at.xz(), half)
                })
                .collect();
            if let [(a, ra), (b, rb)] = middles[..] {
                assert!(a.distance(b) >= ra + rb, "{seed}");
            }
        }
        // One with no room for a whale has none.
        let small = play_area([4.0, 2.5], 3).with(vec![Animal::Whale], None);
        assert!(animals(&small, &model(&small)).is_empty());
    }

    /// Most of the city's mapped playgrounds have room for the animals they are given.
    #[test]
    fn most_mapped_playgrounds_have_room_for_theirs() {
        use timefly_core::geo::latlon_to_geo;
        use timefly_core::settlement::city::mapped_playgrounds::shipped;
        use timefly_core::settlement::city::play_statues::{in_the_city, statues};
        let (mut asked, mut stand) = (0, 0);
        for m in shipped() {
            let geo = latlon_to_geo(m.lat, m.lon);
            if !in_the_city(geo) || m.seed() % 4 != 0 {
                continue;
            }
            let lawn = timefly_core::settlement::city::mapped_playgrounds::lawn_m(m.half);
            let given = statues(geo, timefly_core::deep_time::YearCe(2026.0), m.seed());
            let p = play_area([m.half[0] - lawn, m.half[1] - lawn], m.seed()).with(given, None);
            asked += 1;
            stand += usize::from(!animals(&p, &model(&p)).is_empty());
        }
        assert!(asked > 100, "{asked}");
        assert!(stand * 100 >= asked * 65, "{stand} of {asked}");
    }
}
