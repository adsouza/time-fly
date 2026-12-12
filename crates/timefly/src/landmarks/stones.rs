//! Stonehenge (landmark plan Task 12, rank 5): the earthwork, the sarsen circle and its
//! lintels, the five trilithons, the bluestones and the outliers, each stone standing, fallen or
//! gone by the stage (`stone_circle`).
//!
//! Model space as [`super::models`]: `+x` along the solstice axis to the north-east (the entry's
//! yaw), `+z` clockwise from it seen from above. Stones are numbered as Petrie's plan: the sarsen
//! uprights 1–30 clockwise from the axis (1 and 30 flank the entrance, 4 stands due east), their
//! lintels 101–130 (lintel `100 + k` on uprights `k` and `k + 1`), the trilithons' uprights
//! 51–60 clockwise round the horseshoe with lintels 152, 154, 156, 158 and 160.

use bevy::prelude::*;
use serde_json::{Map, Value};

use super::models::{Collider, Lod, Model, jitter, num, text};
use crate::geometry::Builder;

/// The sarsens' grey, lichen-flecked.
const SARSEN: [u8; 3] = [150, 146, 134];
/// The bluestones: dolerite and rhyolite, darker and cooler.
const BLUESTONE: [u8; 3] = [104, 108, 112];
/// The bank's turf: the downland's own dull grass (the renders' grass reads about 78, 85, 42
/// under the sun; a lit bank face reads brighter, so the base sits a shade under it).
const TURF: [u8; 3] = [86, 94, 67];
/// How far the bank's foot stands above the model's base (m), and how far its skirt reaches
/// below it, so that it doesn't sink where the ground under it is not quite level.
const BANK_LIFT_M: f32 = 0.25;
const SKIRT_M: f32 = 1.0;
/// A collider whose top rises past this (m) stands; a lying stone keeps clear of it.
const STANDS_ABOVE_M: f32 = 1.3;
/// How far (m) a fallen stone may be moved from where it fell to lie clear of the others, and
/// the radius inside which lying stones keep clear of each other (the bank's colliders lie
/// outside it).
const LIE_SEARCH_M: f32 = 6.0;
const LYING_WITHIN_M: f32 = 40.0;

/// The sarsen circle's radius (m) to the stones' centres: about 33 m across their outer faces
/// (30 m inside), uprights 1.1 m thick.
const SARSEN_RADIUS_M: f32 = 15.6;
/// An outer upright: tangential width, radial thickness and height above ground (m).
const UPRIGHT_M: Vec3 = Vec3::new(2.1, 4.1, 1.1);
/// A lintel's radial width and thickness (m); its length spans two uprights' centres.
const LINTEL_M: Vec2 = Vec2::new(1.0, 0.8);
/// The earthwork: the ditch's outer radius, the ditch's and the bank's widths (m).
const DITCH_OUTER_M: f32 = 55.0;
const DITCH_WIDTH_M: f32 = 6.0;
const BANK_WIDTH_M: f32 = 6.0;
/// The bluestone circle's radius and the bluestone horseshoe's (m).
const BLUE_CIRCLE_M: f32 = 11.5;
const BLUE_HORSESHOE_M: f32 = 4.6;
/// The Heel Stone's distance along the axis (m), height above ground and lean towards the
/// circle (degrees).
const HEEL_M: f32 = 78.86;
const HEEL_HEIGHT_M: f32 = 4.7;
const HEEL_LEAN_DEG: f32 = 27.0;

/// The trilithons round the horseshoe: their uprights' numbers, the bearing of their middle
/// clockwise from the axis (degrees) and their uprights' height (m), rising to the Great
/// Trilithon at the south-west.
const TRILITHONS: [(u32, f32, f32); 5] = [
    (51, 62.0, 6.0),
    (53, 112.0, 6.5),
    (55, 180.0, 7.3),
    (57, 248.0, 6.5),
    (59, 298.0, 6.0),
];
/// The horseshoe's radius to the trilithons' middles (m), centred this far along the axis.
const HORSESHOE_RADIUS_M: f32 = 6.2;
const HORSESHOE_CENTRE_M: f32 = -0.6;

/// The outer uprights standing in the ruin (the plan of today, before the falls of 1797 and
/// 1900): 17 of 30, the north-east arc whole.
const RUIN_UPRIGHTS: [u32; 17] = [1, 2, 3, 4, 5, 6, 7, 10, 11, 16, 21, 22, 23, 27, 28, 29, 30];
/// The outer uprights lying where they fell; the rest are gone or stumps under the turf.
const RUIN_FALLEN_UPRIGHTS: [u32; 8] = [8, 9, 12, 14, 15, 19, 25, 26];
/// The lintels still on their uprights in the ruin.
const RUIN_LINTELS: [u32; 7] = [130, 101, 102, 104, 106, 122, 127];
/// Lintels lying beside the circle in the ruin.
const RUIN_FALLEN_LINTELS: [u32; 3] = [107, 112, 120];
/// The trilithon stones down in the ruin: 55 (in two pieces) with its lintel 156 across the
/// Altar Stone, and 59 (in three) with 160.
const RUIN_FALLEN_TRILITHON: [u32; 4] = [55, 156, 59, 160];

/// The standing stones are placed before the fallen ones, which keep clear of them.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pass {
    Standing,
    Lying,
}

/// Which stones a stage shows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stones {
    None,
    Complete,
    Ruined,
}

/// The Stonehenge generator: `bank_height_m`, `stones` (`none`, `complete` or `ruined`) and
/// `fallen` (the numbers of stones down beyond the ruin's own, as after 1797 and 1900).
pub fn stone_circle(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let bank = num(params, "bank_height_m")?;
    let stones = match text(params, "stones")? {
        "none" => Stones::None,
        "complete" => Stones::Complete,
        "ruined" => Stones::Ruined,
        _ => return None,
    };
    let fallen: Vec<u32> = params
        .get("fallen")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_u64)
                .map(|n| n as u32)
                .collect()
        })
        .unwrap_or_default();
    let mut m = Model::default();
    earthwork(&mut m, bank, lod);
    if stones == Stones::None {
        return Some(m);
    }
    let up = |n: u32| match stones {
        Stones::Complete => true,
        _ => !fallen.contains(&n),
    };
    // Every standing stone first, then the fallen ones, each laid where it clears the
    // standing stones ([`lie`]).
    for pass in [Pass::Standing, Pass::Lying] {
        // Place the individually surveyed stones before choosing seats for schematic falls.
        outliers(&mut m, pass, stones);
        sarsen_circle(&mut m, pass, stones, &up, &fallen, lod);
        trilithons(&mut m, pass, stones, &up, lod);
        if lod != Lod::Far {
            bluestones(&mut m, pass, stones, lod);
        }
    }
    Some(m)
}

/// A unit vector `deg` degrees clockwise from the axis, in the ground plane.
fn bearing(deg: f32) -> Vec3 {
    let (s, c) = deg.to_radians().sin_cos();
    Vec3::new(c, 0.0, s)
}

/// A stone: a block `size` (width along `x`, height along `y`, thickness along `z`) standing
/// from `base` and turned by `rot`, its top `taper` of its foot, closed, wound outward.
fn block(b: &mut Builder, base: Vec3, rot: Quat, size: Vec3, taper: f32) {
    let h = Vec2::new(size.x, size.z) / 2.0;
    let corner = |x: f32, y: f32, z: f32| {
        let s = if y > 0.0 { taper } else { 1.0 };
        base + rot * Vec3::new(x * h.x * s, y.max(0.0) * size.y, z * h.y * s)
    };
    let p: Vec<Vec3> = [
        (-1., -1., -1.),
        (1., -1., -1.),
        (1., 1., -1.),
        (-1., 1., -1.),
        (-1., -1., 1.),
        (1., -1., 1.),
        (1., 1., 1.),
        (-1., 1., 1.),
    ]
    .iter()
    .map(|&(x, y, z)| corner(x, y, z))
    .collect();
    b.add(
        &p,
        &[
            [0, 2, 1],
            [0, 3, 2],
            [4, 5, 6],
            [4, 6, 7],
            [0, 1, 5],
            [0, 5, 4],
            [3, 7, 6],
            [3, 6, 2],
            [0, 4, 7],
            [0, 7, 3],
            [1, 2, 6],
            [1, 6, 5],
        ],
    );
}

/// A stone's shade: one of four of `colour`, so the stones share a few materials.
fn shade(colour: [u8; 3], n: u32) -> [u8; 3] {
    jitter(colour, n % 4, 8)
}

/// The turn about the vertical that takes `+x` to the ground-plane direction `dir`.
fn yaw_to(dir: Vec3) -> Quat {
    Quat::from_rotation_y((-dir.z).atan2(dir.x))
}

/// A small, steady wobble from a stone's number: `[-1, 1]`.
fn wobble(n: u32, salt: u32) -> f32 {
    let h = (n.wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B)).rotate_left(11);
    (h % 2001) as f32 / 1000.0 - 1.0
}

/// A stone standing upright at `at`, its face turned to `facing` (a ground-plane direction its
/// width runs across), with a slight irregular tilt.
fn stand(m: &mut Model, colour: [u8; 3], n: u32, at: Vec3, facing: Vec3, size: Vec3, lod: Lod) {
    let yaw = yaw_to(facing);
    let tilt = if lod == Lod::Full {
        Quat::from_rotation_z(0.03 * wobble(n, 1)) * Quat::from_rotation_x(0.03 * wobble(n, 2))
    } else {
        Quat::IDENTITY
    };
    let size = size * Vec3::new(1.0 + 0.07 * wobble(n, 3), 1.0, 1.0 + 0.08 * wobble(n, 4));
    let taper = if lod == Lod::Far { 1.0 } else { 0.86 };
    block(m.part(shade(colour, n)), at, yaw * tilt, size, taper);
    m.collide(
        at + Vec3::Y * size.y / 2.0,
        Vec3::new(size.x.max(size.z), size.y, size.x.max(size.z)),
    );
}

/// A stone lying on the ground at `at`, its length along `along`: moved up to LIE_SEARCH_M and
/// turned a little until it clears every stone placed so far; failing that, every standing
/// one, resting on top of the fallen stones it crosses; left out only where nothing within
/// reach clears the standing stones.
fn lie(m: &mut Model, colour: [u8; 3], n: u32, at: Vec3, along: Vec3, size: Vec3) {
    // Lying on its broad face: its height runs along the ground, its thickness up.
    let along = (along * Vec3::new(1.0, 0.0, 1.0)).normalize();
    let side = along.cross(Vec3::Y);
    let base_rot = Quat::from_rotation_y(0.2 * wobble(n, 5))
        * Quat::from_mat3(&Mat3::from_cols(side, along, Vec3::Y));
    // Anything that rises past a lying stone's top: uprights, lintels on them, the Heel Stone;
    // and the stones already lying inside the earthwork.
    let (standing, lying): (Vec<Collider>, Vec<Collider>) = m
        .colliders
        .iter()
        .copied()
        .filter(|c| {
            c.centre.y + c.half.y > STANDS_ABOVE_M || c.centre.xz().length() < LYING_WITHIN_M
        })
        .partition(|c| c.centre.y + c.half.y > STANDS_ABOVE_M);
    // The points along and across the stone at `at`, turned `rot`.
    let samples = |at: Vec3, rot: Quat| {
        let (length_dir, width_dir) = (rot * Vec3::Y, rot * Vec3::X);
        (0..=8).flat_map(move |i| {
            (-1..=1).map(move |j| {
                at + length_dir * size.y * (i as f32 / 8.0 - 0.5)
                    + width_dir * size.x * 0.5 * j as f32
            })
        })
    };
    let hits = |p: Vec3, c: &Collider, share: f32| {
        let d = (p - c.centre).abs();
        d.x <= c.half.x * share + 0.15 && d.z <= c.half.z * share + 0.15
    };
    let clear = |at: Vec3, rot: Quat, against: &[Collider]| {
        samples(at, rot).all(|p| against.iter().all(|c| !hits(p, c, 1.0)))
    };
    // Nearest first: rings out to LIE_SEARCH_M, each tried at the fall's own bearing and turned a
    // little either way, or square across.
    let turns = [0.0, 0.5, -0.5, std::f32::consts::FRAC_PI_2];
    let spots: Vec<(Vec3, Quat)> = (0..=8)
        .flat_map(|ring| {
            let r = LIE_SEARCH_M * ring as f32 / 8.0;
            let count = if ring == 0 { 1 } else { 12 };
            (0..count).map(move |k| {
                let a = k as f32 / count as f32 * std::f32::consts::TAU;
                at + Vec3::new(a.cos(), 0.0, a.sin()) * r
            })
        })
        .flat_map(|p| {
            turns
                .iter()
                .map(move |&t| (p, Quat::from_rotation_y(t) * base_rot))
        })
        .collect();
    // Clear of every stone if it can (the lying ones' boxes whole, loose as they are where a
    // stone lies askew); else clear of the standing ones, resting on the fallen ones it crosses,
    // as the Great Trilithon's pieces lie on each other and on the Altar Stone.
    let Some(&(at, rot)) = spots
        .iter()
        .find(|&&(p, r)| clear(p, r, &standing) && clear(p, r, &lying))
        .or_else(|| spots.iter().find(|&&(p, r)| clear(p, r, &standing)))
    else {
        return;
    };
    let rest = samples(at, rot)
        .flat_map(|p| lying.iter().filter(move |c| hits(p, c, 0.75)))
        .map(|c| c.centre.y + c.half.y)
        .fold(0.0, f32::max);
    fallen_stone(m, shade(colour, n), at + Vec3::Y * rest, rot, size);
}

fn fallen_stone(m: &mut Model, colour: [u8; 3], at: Vec3, rot: Quat, size: Vec3) {
    let (length_dir, width_dir) = (rot * Vec3::Y, rot * Vec3::X);
    let base = at - length_dir * size.y / 2.0 + Vec3::Y * size.z / 2.0;
    block(m.part(colour), base, rot, size, 0.9);
    // The box round the stone as it lies.
    let reach = length_dir.abs() * size.y + width_dir.abs() * size.x;
    m.collide(
        at + Vec3::Y * size.z / 2.0,
        Vec3::new(reach.x, size.z, reach.z),
    );
}

/// The bank round the site, dug about 3000 BCE: a low turf ring, open on the axis. The ditch
/// outside it is not drawn: a flat band can't follow ground the coarse grid leaves sloping
/// across the site (it showed on the low side only), so it waits for a ground paint.
fn earthwork(m: &mut Model, bank: f32, lod: Lod) {
    let segments = match lod {
        Lod::Full => 96,
        Lod::Mid => 48,
        Lod::Far => 24,
    };
    let inner = DITCH_OUTER_M - DITCH_WIDTH_M - BANK_WIDTH_M;
    let crest = inner + BANK_WIDTH_M / 2.0;
    let ring = |r: f32, y: f32, k: usize| {
        let a = k as f32 / segments as f32 * std::f32::consts::TAU;
        Vec3::new(r * a.cos(), y, r * a.sin())
    };
    // The entrance gap on the axis, about 10 m wide.
    let gap = |k: usize| {
        let a = (k as f32 + 0.5) / segments as f32 * std::f32::consts::TAU;
        let a = if a > std::f32::consts::PI {
            a - std::f32::consts::TAU
        } else {
            a
        };
        a.abs() < 5.0 / DITCH_OUTER_M
    };
    let b = m.smooth_part(TURF);
    let (foot, top, below) = (BANK_LIFT_M, BANK_LIFT_M + bank, -SKIRT_M);
    let outer = inner + BANK_WIDTH_M;
    for k in (0..segments).filter(|&k| !gap(k)) {
        let j = k + 1;
        // Inner slope up to the crest, outer slope down: two quads facing up and out, and a
        // skirt below each foot facing in and out, open beneath.
        let [s0, s1] = [ring(inner, below, k), ring(inner, below, j)];
        let [a0, a1] = [ring(inner, foot, k), ring(inner, foot, j)];
        let [c0, c1] = [ring(crest, top, k), ring(crest, top, j)];
        let [o0, o1] = [ring(outer, foot, k), ring(outer, foot, j)];
        let [t0, t1] = [ring(outer, below, k), ring(outer, below, j)];
        b.add(&[s0, s1, a1, a0], &[[0, 1, 2], [0, 2, 3]]);
        b.add(&[a0, a1, c1, c0], &[[0, 1, 2], [0, 2, 3]]);
        b.add(&[c0, c1, o1, o0], &[[0, 1, 2], [0, 2, 3]]);
        b.add(&[o0, o1, t1, t0], &[[0, 1, 2], [0, 2, 3]]);
    }
    for k in (0..12).filter(|&k| !gap(k * segments / 12)) {
        let at = ring(crest, BANK_LIFT_M + bank / 2.0, k * segments / 12);
        m.collide(at, Vec3::new(BANK_WIDTH_M, bank.max(0.2), BANK_WIDTH_M));
    }
}

/// Upright `k` of the outer circle: its bearing clockwise from the axis.
fn upright_bearing(k: u32) -> f32 {
    (k as f32 - 0.5) * 12.0
}

fn sarsen_circle(
    m: &mut Model,
    pass: Pass,
    stones: Stones,
    up: &impl Fn(u32) -> bool,
    fallen: &[u32],
    lod: Lod,
) {
    let complete = stones == Stones::Complete;
    // Stone 11 is the circle's half-size upright.
    let size = |k: u32| {
        if k == 11 {
            UPRIGHT_M * Vec3::new(0.55, 0.62, 0.8)
        } else {
            UPRIGHT_M
        }
    };
    let standing = |k: u32| (complete || RUIN_UPRIGHTS.contains(&k)) && up(k);
    for k in 1..=30 {
        let dir = bearing(upright_bearing(k));
        let at = dir * SARSEN_RADIUS_M;
        let across = Vec3::new(-dir.z, 0.0, dir.x);
        if standing(k) {
            if pass == Pass::Standing {
                stand(m, SARSEN, k, at, across, size(k), lod);
            }
        } else if !complete
            && (RUIN_FALLEN_UPRIGHTS.contains(&k)
                || (RUIN_UPRIGHTS.contains(&k) && fallen.contains(&k)))
        {
            // Fallen outward, as most did.
            let out = dir * (size(k).y / 2.0 + 0.6);
            if pass == Pass::Lying {
                lie(
                    m,
                    SARSEN,
                    k,
                    at + out,
                    dir + across * 0.15 * wobble(k, 6),
                    size(k),
                );
            }
        }
    }
    for k in 1..=30u32 {
        let n = 100 + k;
        let next = k % 30 + 1;
        let on = if complete {
            true
        } else {
            RUIN_LINTELS.contains(&n) && up(n) && standing(k) && standing(next)
        };
        let [a, b] = [k, next].map(|i| bearing(upright_bearing(i)) * SARSEN_RADIUS_M);
        let mid = (a + b) / 2.0;
        if on {
            let along = b - a;
            let top = size(k).y.min(size(next).y);
            let rot = yaw_to(along);
            let length = along.length() + 0.9;
            if pass == Pass::Standing {
                m.part(shade(SARSEN, n)).cuboid(
                    mid + Vec3::Y * (top + LINTEL_M.y / 2.0),
                    Vec3::new(length, LINTEL_M.y, LINTEL_M.x),
                    rot,
                );
                m.collide(
                    mid + Vec3::Y * (top + LINTEL_M.y / 2.0),
                    Vec3::new(length, LINTEL_M.y, length),
                );
            }
        } else if !complete
            && lod != Lod::Far
            && (RUIN_FALLEN_LINTELS.contains(&n)
                || (RUIN_LINTELS.contains(&n) && fallen.contains(&n)))
        {
            let dir = mid.normalize();
            let at = mid * (1.0 + 2.5 / SARSEN_RADIUS_M);
            let along = Vec3::new(-dir.z, 0.0, dir.x);
            if pass == Pass::Lying {
                lie(
                    m,
                    SARSEN,
                    n,
                    at,
                    along,
                    Vec3::new(LINTEL_M.x, 3.2, LINTEL_M.y),
                );
            }
        }
    }
}

fn trilithons(m: &mut Model, pass: Pass, stones: Stones, up: &impl Fn(u32) -> bool, lod: Lod) {
    let complete = stones == Stones::Complete;
    let centre = Vec3::X * HORSESHOE_CENTRE_M;
    let gap = 0.35;
    let upright = Vec2::new(2.2, 1.3);
    for (first, deg, height) in TRILITHONS {
        let dir = bearing(deg);
        let mid = centre + dir * HORSESHOE_RADIUS_M;
        let across = Vec3::new(-dir.z, 0.0, dir.x);
        let lintel = 100 + first + 1;
        let mut standing = [false; 2];
        for (i, n) in [first, first + 1].into_iter().enumerate() {
            let side = if i == 0 { -1.0 } else { 1.0 };
            let at = mid + across * side * (upright.x + gap) / 2.0;
            let down = !complete && (RUIN_FALLEN_TRILITHON.contains(&n) || !up(n));
            if !down {
                standing[i] = true;
                if pass == Pass::Standing {
                    stand(
                        m,
                        SARSEN,
                        n,
                        at,
                        across,
                        Vec3::new(upright.x, height, upright.y),
                        lod,
                    );
                }
            } else {
                // Fallen inward across the horseshoe, broken where the record says so.
                let pieces = match n {
                    55 => 2,
                    59 => 3,
                    _ => 1,
                };
                let inward = -dir;
                let length = height / pieces as f32;
                for p in 0..pieces {
                    let at = at + inward * (length * (p as f32 + 0.5) + 0.8 * p as f32 + 0.6);
                    if pass == Pass::Lying {
                        lie(
                            m,
                            SARSEN,
                            n * 10 + p,
                            at,
                            inward + across * 0.2 * wobble(n, p),
                            Vec3::new(upright.x, length, upright.y),
                        );
                    }
                }
            }
        }
        let lintel_up = complete || (!RUIN_FALLEN_TRILITHON.contains(&lintel) && up(lintel));
        let span = 2.0 * upright.x + gap + 0.4;
        if lintel_up && standing == [true, true] {
            let rot = yaw_to(across);
            if pass == Pass::Standing {
                m.part(shade(SARSEN, lintel)).cuboid(
                    mid + Vec3::Y * (height + 0.55),
                    Vec3::new(span, 1.1, 1.0),
                    rot,
                );
                m.collide(mid + Vec3::Y * (height + 0.55), Vec3::new(span, 1.1, span));
            }
        } else if !complete && lod != Lod::Far && pass == Pass::Lying {
            lie(
                m,
                SARSEN,
                lintel,
                mid - dir * (height + 1.5),
                across + dir * 0.3,
                Vec3::new(1.1, span, 1.0),
            );
        }
    }
}

/// The bluestones: a circle of about 60 between the sarsen circle and the horseshoe, and a
/// horseshoe of 19 inside the trilithons. In the ruin six of the circle stand and about a dozen
/// lie, and 14 of the horseshoe remain (the record names no single stone of them: a steady
/// hash picks which).
fn bluestones(m: &mut Model, pass: Pass, stones: Stones, lod: Lod) {
    let complete = stones == Stones::Complete;
    let size = Vec3::new(1.1, 2.0, 0.8);
    for i in 0..60u32 {
        let n = 1000 + i;
        let deg = (i as f32 + 0.5) * 6.0;
        // The entrance stays open on the axis.
        if !(8.0..=352.0).contains(&deg) {
            continue;
        }
        let dir = bearing(deg);
        let at = dir * BLUE_CIRCLE_M;
        let across = Vec3::new(-dir.z, 0.0, dir.x);
        let pick = (wobble(n, 7) + 1.0) / 2.0;
        if complete || pick < 0.1 {
            if pass == Pass::Standing {
                stand(m, BLUESTONE, n, at, across, size, lod);
            }
        } else if pick < 0.3 && pass == Pass::Lying {
            lie(
                m,
                BLUESTONE,
                n,
                at + dir * 0.8,
                dir + across * 0.3 * wobble(n, 8),
                size,
            );
        }
    }
    for i in 0..19u32 {
        let n = 2000 + i;
        // Round the horseshoe's closed end, from bearing 60 to 300.
        let deg = 60.0 + 240.0 * i as f32 / 18.0;
        let dir = bearing(deg);
        let at = Vec3::X * HORSESHOE_CENTRE_M + dir * BLUE_HORSESHOE_M;
        let across = Vec3::new(-dir.z, 0.0, dir.x);
        // Rising to the south-west, as the trilithons do.
        let height = 1.8 + 0.6 * (1.0 - (deg - 180.0).abs() / 120.0);
        let keep = complete || (wobble(n, 9) + 1.0) / 2.0 < 0.74;
        if keep && pass == Pass::Standing {
            stand(
                m,
                BLUESTONE,
                n,
                at,
                across,
                Vec3::new(0.7, height, 0.6),
                lod,
            );
        }
    }
}

/// The Heel Stone out on the axis, leaning in, and the Slaughter Stone at the earthwork's
/// entrance: raised with the sarsens, the Slaughter Stone lying in the ruin; and the Altar
/// Stone under the fallen Great Trilithon.
fn outliers(m: &mut Model, pass: Pass, stones: Stones) {
    let at = Vec3::new(HEEL_M, 0.0, -0.78);
    let lean = Quat::from_rotation_z(HEEL_LEAN_DEG.to_radians());
    if pass == Pass::Standing {
        block(
            m.part(shade(SARSEN, 96)),
            at,
            lean,
            Vec3::new(2.4, HEEL_HEIGHT_M / HEEL_LEAN_DEG.to_radians().cos(), 2.1),
            0.7,
        );
        m.collide(
            at + Vec3::Y * HEEL_HEIGHT_M / 2.0,
            Vec3::new(2.6, HEEL_HEIGHT_M, 2.6),
        );
    }
    let slaughter = Vec3::new(45.01, 0.0, -0.67);
    if stones == Stones::Complete {
        if pass == Pass::Standing {
            stand(
                m,
                SARSEN,
                95,
                slaughter,
                Vec3::Z,
                Vec3::new(2.1, 6.4, 0.8),
                Lod::Mid,
            );
        }
    } else if pass == Pass::Lying {
        // OSM ways 133262443 and 227236258 trace the exposed stones at their resting places.
        for (colour, id, centre, axis, size) in [
            (SARSEN, 95, slaughter, 0.99, Vec3::new(2.26, 6.13, 0.8)),
            (
                BLUESTONE,
                80,
                Vec3::new(-2.18, 0.0, -2.89),
                97.35,
                Vec3::new(0.81, 4.07, 0.5),
            ),
        ] {
            let along = bearing(axis);
            let rot = Quat::from_mat3(&Mat3::from_cols(along.cross(Vec3::Y), along, Vec3::Y));
            fallen_stone(m, shade(colour, id), centre, rot, size);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(stones: &str, fallen: &[u32]) -> Map<String, Value> {
        let mut p = Map::new();
        p.insert("bank_height_m".into(), 0.6.into());
        p.insert("stones".into(), stones.into());
        p.insert("fallen".into(), fallen.to_vec().into());
        p
    }

    /// How many standing stones' colliders reach above `y` metres.
    fn tall(m: &Model, y: f32) -> usize {
        m.colliders
            .iter()
            .filter(|c| c.centre.y + c.half.y > y)
            .count()
    }

    #[test]
    fn a_block_is_closed_and_wound_outward() {
        let mut b = Builder::default();
        block(
            &mut b,
            Vec3::ZERO,
            Quat::IDENTITY,
            Vec3::new(2.0, 4.0, 1.0),
            0.8,
        );
        let mut m = Model::default();
        m.part(SARSEN).append_shifted(&b, Vec3::ZERO);
        let volume: f32 = m.triangles().map(|[a, b, c]| a.dot(b.cross(c)) / 6.0).sum();
        // A frustum of rectangles 2 x 1 and 1.6 x 0.8, 4 m high.
        let expected = 4.0 / 3.0 * (2.0 + 1.28 + (2.0f32 * 1.28).sqrt());
        assert!((volume - expected).abs() < 1e-3, "{volume} {expected}");
    }

    #[test]
    fn the_complete_monument_stands_whole() {
        let m = stone_circle(&params("complete", &[]), Lod::Full).unwrap();
        // 30 uprights and 30 lintels reach past 4 m; ten trilithon uprights and five lintels,
        // the Heel Stone and the Slaughter Stone.
        assert!(tall(&m, 4.5) >= 30 + 5 + 10);
        let top = m.triangles().flatten().map(|p| p.y).fold(0.0, f32::max);
        // The Great Trilithon's lintel tops 7.3 m uprights.
        assert!((8.3..9.0).contains(&top), "{top}");
    }

    #[test]
    fn the_surveyed_outliers_keep_their_mapped_positions() {
        let m = stone_circle(&params("ruined", &[]), Lod::Full).unwrap();
        for p in [
            Vec2::new(78.86, -0.78),
            Vec2::new(45.01, -0.67),
            Vec2::new(-2.18, -2.89),
        ] {
            assert!(m.colliders.iter().any(|c| c.centre.xz().distance(p) < 0.01));
        }
    }

    #[test]
    fn the_ruin_keeps_seventeen_outer_uprights_and_three_trilithons() {
        let ruin = stone_circle(&params("ruined", &[]), Lod::Full).unwrap();
        let whole = stone_circle(&params("complete", &[]), Lod::Full).unwrap();
        // Colliders on the outer circle's radius above 3 m: the standing uprights and their
        // lintels.
        let on_circle = |m: &Model| {
            m.colliders
                .iter()
                .filter(|c| {
                    let r = Vec2::new(c.centre.x, c.centre.z).length();
                    (r - SARSEN_RADIUS_M).abs() < 1.0 && c.centre.y < 3.0 && c.half.y > 1.0
                })
                .count()
        };
        assert_eq!(on_circle(&whole), 30);
        assert_eq!(on_circle(&ruin), 17);
        // The 1797 fall takes a trilithon (57, 58 and 158) down; the 1958 re-erection stands it.
        let fell = stone_circle(&params("ruined", &[57, 58, 158]), Lod::Full).unwrap();
        assert!(tall(&fell, 7.0) < tall(&ruin, 7.0));
    }

    #[test]
    fn fallen_stones_lie_clear_of_standing_ones() {
        // Every fallen stone inside the earthwork lies somewhere: none is left out.
        for (fallen, down) in [
            (&[][..], 31),
            (&[57, 58, 158], 34),
            (&[57, 58, 158, 22, 122], 36),
        ] {
            let m = stone_circle(&params("ruined", fallen), Lod::Full).unwrap();
            let (standing, lying): (Vec<&Collider>, Vec<_>) = m
                .colliders
                .iter()
                .filter(|c| c.centre.distance(Vec3::ZERO) < HEEL_M + 5.0 && c.half.x < 5.0)
                // Lying: on the ground no higher than a lying stone's top, or resting on fallen
                // ones (a lintel up on its uprights starts far higher).
                .partition(|c| {
                    let (bottom, top) = (c.centre.y - c.half.y, c.centre.y + c.half.y);
                    !(top <= STANDS_ABOVE_M || (0.1..2.5).contains(&bottom))
                });
            let inside = |c: &&&Collider| c.centre.xz().length() < LYING_WITHIN_M;
            assert_eq!(lying.iter().filter(inside).count(), down, "{fallen:?}");
            for l in &lying {
                for s in &standing {
                    let d = (l.centre - s.centre).abs();
                    // A lying stone's collider is the box round it, loose where it lies askew:
                    // its centre stays well off every standing stone.
                    // A surveyed stone may lie directly below a lintel with clear air between.
                    let intersects = d.y < l.half.y + s.half.y - 0.01
                        && d.x < s.half.x + 0.5
                        && d.z < s.half.z + 0.5;
                    assert!(!intersects, "{fallen:?}: {l:?} lies through {s:?}");
                }
            }
        }
    }

    #[test]
    fn the_earthwork_alone_is_a_low_ring_open_on_the_axis() {
        let m = stone_circle(&params("none", &[]), Lod::Full).unwrap();
        let top = m.triangles().flatten().map(|p| p.y).fold(0.0, f32::max);
        assert!((top - (BANK_LIFT_M + 0.6)).abs() < 1e-4);
        // Nothing within 4 m either side of the axis where it crosses the bank.
        assert!(!m.triangles().flatten().any(|p| {
            p.z.abs() < 2.0 && p.x > DITCH_OUTER_M - DITCH_WIDTH_M - BANK_WIDTH_M - 1.0
        }));
        assert!(!m.colliders.is_empty());
        // Its faces turn up, and its skirts face away from the bank's crest.
        let crest = DITCH_OUTER_M - DITCH_WIDTH_M - BANK_WIDTH_M / 2.0;
        assert!(m.triangles().all(|[a, b, c]| {
            let n = (b - a).cross(c - a);
            let mid = (a + b + c) / 3.0;
            let out =
                Vec3::new(mid.x, 0.0, mid.z).normalize() * (mid.xz().length() - crest).signum();
            n.y > 0.0 || (n.y.abs() < 1e-4 && n.dot(out) > 0.0)
        }));
        // Every skirt reaches below the pad.
        let low = m.triangles().flatten().map(|p| p.y).fold(0.0, f32::min);
        assert!((low + SKIRT_M).abs() < 1e-4);
    }
}
