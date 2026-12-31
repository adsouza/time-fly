//! What a longship carries besides a hull, a sail and oars: the dragon carved at the head of the
//! stem, its tail curling over the stern, and the crew's shields hung along the rails.
//!
//! - **The dragon** ([`dragon`]): a neck that goes on up from the stem, a mane of curls down its
//!   back, and a head with open jaws; the sternpost ends in the tail, wound in a spiral. The
//!   Oseberg ship's posts end in a serpent's head and tail, the Ladby ship's stem had a mane of
//!   iron curls, and the sagas' great ships carry a head and a tail. The head reaches a little
//!   past the stem.
//! - **The shields** ([`shield`]): the Gokstad ship's thirty-two a side, two to an oar, yellow
//!   and black by turns, each lapping the next, with iron bosses.
//!
//! Axes as in [`super::meshes`]: `+x` toward the prow, `+y` up, `+z` to starboard.

use crate::prelude::*;
use timefly_core::maritime::Hull;

use super::kits::{HullForm, Shields};
use super::meshes::{OARED_SHARE, half_beam_share, sheer_m, side_at};
use super::timber::Part;

/// Corners round a carved limb.
const LIMB_SIDES: usize = 8;
/// Corners round a shield, and round its boss.
const SHIELD_SIDES: usize = 8;
const BOSS_SIDES: usize = 4;
/// How far a shield's middle stands proud of its rim (m), and its boss of that.
const SHIELD_DISH_M: f32 = 0.05;
const BOSS_M: f32 = 0.09;
/// How far below the rail a shield's middle hangs (m), and how far off the planks.
const HUNG_M: f32 = 0.12;
const OFF_M: f32 = 0.07;
/// How far each shield is turned to lap the next one aft (radians).
const LAP: f32 = 0.12;

/// A slice across a carved limb: its middle, and its half-height and half-width.
#[derive(Copy, Clone)]
struct Slice {
    at: Vec2,
    half: Vec2,
}

const fn slice(x: f32, y: f32, half_high: f32, half_wide: f32) -> Slice {
    Slice {
        at: Vec2::new(x, y),
        half: Vec2::new(half_high, half_wide),
    }
}

/// A limb through `slices` in the plane of the keel, each cut square across the limb's run and
/// placed by `place`, its grain running along it.
fn limb(part: &mut Part, slices: &[Slice], place: impl Fn(Vec3) -> Vec3) {
    let last = slices.len() - 1;
    let (mut points, mut on_grain) = (Vec::new(), Vec::new());
    let mut along = 0.0;
    for (k, s) in slices.iter().enumerate() {
        let run = slices[(k + 1).min(last)].at - slices[k.saturating_sub(1)].at;
        let up = run.normalize_or(Vec2::X).perp();
        along += s.at.distance(slices[k.saturating_sub(1)].at);
        for side in 0..=LIMB_SIDES {
            let turn = std::f32::consts::TAU * side as f32 / LIMB_SIDES as f32;
            let p = s.at + up * (s.half.x * turn.cos());
            points.push(place(p.extend(s.half.y * turn.sin())));
            on_grain.push(Vec2::new(along, turn * s.half.element_sum() / 2.0));
        }
    }
    let ring = LIMB_SIDES + 1;
    let mut tris = Vec::new();
    for k in 0..last {
        for side in 0..LIMB_SIDES {
            let (a, b) = (k * ring + side, (k + 1) * ring + side);
            tris.extend([[a, a + 1, b + 1], [a, b + 1, b]]);
        }
    }
    for side in 1..LIMB_SIDES - 1 {
        tris.push([0, side + 1, side]);
        let end = last * ring;
        tris.push([end, end + side, end + side + 1]);
    }
    let laid: Vec<_> = tris.iter().map(|t| t.map(|i| on_grain[i])).collect();
    part.add(&points, &tris, &laid);
}

/// A thorn from a three-cornered foot to `tip`: a tooth, an ear or a curl of the mane.
fn thorn(part: &mut Part, foot: [Vec3; 3], tip: Vec3) {
    let [a, b, c] = foot;
    part.boarded(&[a, b, c, tip], &[[0, 1, 3], [1, 2, 3], [2, 0, 3]]);
}

/// A bead: an eye.
fn bead(part: &mut Part, at: Vec3, radius: f32) {
    let axes = [Vec3::X, Vec3::Y, -Vec3::X, -Vec3::Y, Vec3::Z, -Vec3::Z];
    let points = axes.map(|a| at + a * radius);
    let tris: Vec<[usize; 3]> = (0..4)
        .flat_map(|k| [[k, (k + 1) % 4, 4], [(k + 1) % 4, k, 5]])
        .collect();
    part.boarded(&points, &tris);
}

/// The neck above the tip of the stem (at the origin).
const NECK: [Slice; 7] = [
    slice(-0.3, -0.42, 0.2, 0.1),
    slice(0.0, -0.02, 0.21, 0.12),
    slice(0.2, 0.4, 0.2, 0.13),
    slice(0.27, 0.8, 0.18, 0.13),
    slice(0.2, 1.16, 0.16, 0.12),
    slice(0.1, 1.46, 0.15, 0.12),
    slice(0.12, 1.68, 0.14, 0.12),
];
/// Where the head sits on the neck, its nose a little down.
const HEAD_AT: Vec2 = Vec2::new(0.08, 1.72);
const HEAD_PITCH: f32 = -0.14;
/// The skull and the upper jaw, from the nape to the curled lip.
const SKULL: [Slice; 7] = [
    slice(-0.16, -0.02, 0.08, 0.07),
    slice(0.0, 0.0, 0.18, 0.14),
    slice(0.2, 0.03, 0.19, 0.16),
    slice(0.4, 0.03, 0.13, 0.13),
    slice(0.66, 0.02, 0.085, 0.1),
    slice(0.88, 0.05, 0.09, 0.1),
    slice(1.02, 0.14, 0.04, 0.05),
];
/// The lower jaw, dropped open.
const JAW: [Slice; 4] = [
    slice(0.08, -0.12, 0.08, 0.11),
    slice(0.34, -0.22, 0.06, 0.1),
    slice(0.64, -0.33, 0.045, 0.08),
    slice(0.84, -0.33, 0.02, 0.04),
];

/// How much larger the dragon is than the sizes here, so that it reads from the air.
const SCALE: f32 = 1.2;

/// The dragon on a hull whose stem and sternpost end at `stem` and `stern`: the carving into
/// `wood`, and its eyes and teeth into `trim`.
pub fn dragon(wood: &mut Part, trim: &mut Part, [stem, stern]: [Vec3; 2]) {
    limb(wood, &NECK, |p| stem + p * SCALE);
    // The mane: curls down the back of the neck.
    for pair in NECK[1..].windows(2) {
        let [low, high] = [pair[0], pair[1]];
        let back = (high.at - low.at).normalize().perp();
        let edge = |s: Slice| s.at + back * (s.half.x * 0.9);
        let (foot, top) = (edge(low), edge(low).lerp(edge(high), 0.8));
        let tip = top + back * 0.24 + (high.at - low.at) * 0.15;
        thorn(
            wood,
            [
                stem + foot.extend(-0.05) * SCALE,
                stem + foot.extend(0.05) * SCALE,
                stem + top.extend(0.0) * SCALE,
            ],
            stem + tip.extend(0.0) * SCALE,
        );
    }
    let pitch = Quat::from_rotation_z(HEAD_PITCH);
    let head = |p: Vec3| stem + (HEAD_AT.extend(0.0) + pitch * p) * SCALE;
    limb(wood, &SKULL, head);
    limb(wood, &JAW, head);
    for side in [-1.0, 1.0] {
        let on = |x: f32, y: f32, z: f32| head(Vec3::new(x, y, side * z));
        // Ears laid back.
        thorn(
            wood,
            [
                on(0.12, 0.17, 0.04),
                on(-0.04, 0.12, 0.06),
                on(0.06, 0.08, 0.15),
            ],
            on(-0.34, 0.34, 0.14),
        );
        bead(trim, on(0.32, 0.1, 0.135), 0.05);
        for (x, up, down) in [
            (0.5, -0.07, -0.24),
            (0.66, -0.055, -0.29),
            (0.82, -0.03, -0.31),
        ] {
            let tooth = |y: f32, tip: f32| {
                (
                    [
                        on(x - 0.035, y, 0.07),
                        on(x + 0.035, y, 0.07),
                        on(x, y, 0.03),
                    ],
                    on(x, tip, 0.06),
                )
            };
            let (foot, tip) = tooth(up, up - 0.1);
            thorn(trim, foot, tip);
            let (foot, tip) = tooth(down, down + 0.1);
            thorn(trim, foot, tip);
        }
    }
    // The tail: up from the sternpost and round in a spiral, inboard.
    let mut tail = vec![slice(0.3, -0.42, 0.18, 0.09), slice(0.0, -0.02, 0.18, 0.1)];
    const TURNS: usize = 12;
    let middle = Vec2::new(0.33, 0.6);
    for k in 0..=TURNS {
        let t = k as f32 / TURNS as f32;
        let (s, c) = (-0.35 + 8.6 * t).sin_cos();
        let radius = 0.56 - 0.46 * t;
        let half = 0.17 - 0.12 * t;
        tail.push(slice(
            middle.x - radius * c,
            middle.y + radius * s,
            half,
            0.1 - 0.04 * t,
        ));
    }
    limb(wood, &tail, |p| stern + p * SCALE);
}

/// Shield `k` of a side's `shields.per_side`, aft to fore, on `side` (−1 port, 1 starboard) of
/// `h`: its face into `face` and its boss into `boss`.
pub fn shield(
    face: &mut Part,
    boss: &mut Part,
    (h, form): (&Hull, &HullForm),
    shields: &Shields,
    (k, side): (u32, f32),
) {
    let u = OARED_SHARE * (2.0 * (k as f32 + 0.5) / shields.per_side as f32 - 1.0);
    let (rail, down) = side_at(h, form, u, side);
    let fore = |v: f32| {
        Vec3::new(
            v * h.length_m as f32 / 2.0,
            sheer_m(form, v),
            side * h.beam_m as f32 / 2.0 * half_beam_share(form, v),
        )
    };
    let fore = (fore(u + 0.01) - fore(u - 0.01)).normalize();
    let out = (down.cross(fore) * side).normalize();
    let turn = Quat::from_axis_angle(down, LAP * side);
    let (fore, out) = (turn * fore, turn * out);
    let middle = rail + down * HUNG_M + out * (OFF_M + SHIELD_DISH_M);
    let disc = |part: &mut Part, at: Vec3, radius: f32, dish: f32, sides: usize| {
        let mut points = vec![at];
        points.extend((0..sides).map(|i| {
            let (s, c) = (std::f32::consts::TAU * (i as f32 + 0.5) / sides as f32).sin_cos();
            at - out * dish + (fore * c + down * s) * radius
        }));
        let tris: Vec<_> = (0..sides)
            .map(|i| [0, 1 + i, 1 + (i + 1) % sides])
            .collect();
        part.boarded(&points, &tris);
    };
    disc(face, middle, shields.radius_m, SHIELD_DISH_M, SHIELD_SIDES);
    disc(boss, middle + out * BOSS_M, 0.1, BOSS_M, BOSS_SIDES);
}
