//! Wall meshes for line landmarks (landmark plan Task 10): a [`Piece`] of the Great Wall swept
//! along its course over the drawn ground, in the look its era and age give it.
//!
//! Mesh space is region-local metres less an origin (`+x` east, `+y` up, `+z` south), so a
//! piece's entity sits at its origin with no turn. The wall's top follows the ground, as the real
//! wall climbs and drops along its ridges; its base is sunk below the lowest ground across it.
//!
//! - **Masonry** (the Ming wall in the hills): a battered body 7 m high, 6.5 m wide at the foot
//!   and 5.5 m at the walkway, a crenellated parapet on the outer side (the northern, or a city
//!   wall's side away from its town) and a low one on the inner; towers every
//!   [`TOWER_SPACING_M`]. Hollow towers (arched windows and doorways onto the walkway, a
//!   crenellated roof) once [`Look::towers`]; solid platforms with
//!   steps up from the walkway before. Worn: parapets and tower merlons broken in places. Ruin:
//!   a ragged line 2–5 m high with breaches, tower stumps.
//! - **Earth** (rammed earth): a steep trapezoid 6 m high, rounded and lowered as it wears.
//! - **Trench**: a bank with its ditch on the outer side, a dark slope from the crest down to
//!   the ground beyond.

use crate::prelude::*;
use bevy_math::{DVec2, DVec3};
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::landmarks::lines::{Build, Condition, Piece};

use super::models::{Lod, Model};

/// Metres between towers along a masonry section (Jinshanling: 67 towers in 10.5 km).
pub const TOWER_SPACING_M: f64 = 160.0;
/// Half a Chinese city wall's foot (m): Beijing's Inner City wall was 15–20 m thick at the
/// foot, 12–15 m at the top.
const RAMPART_BASE_HALF_M: f64 = 7.5;
/// Half a city wall's bastion (m), the solid *mamian* jutting from the wall every
/// [`TOWER_SPACING_M`] or so.
const BASTION_HALF_M: f64 = 10.0;

/// How far below the lowest ground across the wall its base is sunk (m).
const SINK_M: f64 = 1.5;
/// Far tier fins sink deeper, under the coarser terrain LODs' relief.
const FAR_SINK_M: f64 = 4.0;

/// A wall's cross-section in a look.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Profile {
    /// The body's height over the ground at the course (m).
    pub height: f64,
    /// Half its width at the foot and at the top (m).
    pub base_half: f64,
    pub top_half: f64,
    /// The outer parapet's height (m), crenellated where `merlons`.
    pub outer: f64,
    pub merlons: bool,
    /// The inner parapet's height (m).
    pub inner: f64,
    /// The share of parapet runs still standing (worn walls lose some).
    pub parapet_share: f64,
    /// Whether the height wanders and breaks (a ruin).
    pub ragged: bool,
    pub body: [u8; 3],
    pub top: [u8; 3],
}

/// Fired brick and dressed stone, as kept.
const BRICK: [u8; 3] = [150, 144, 134];
/// Freshly restored brick, paler.
const RESTORED: [u8; 3] = [168, 162, 151];
/// Weathered, lichened brick.
const WEATHERED: [u8; 3] = [138, 132, 121];
/// Rubble of a fallen wall.
const RUBBLE: [u8; 3] = [126, 119, 107];
/// The walkway's paving.
const PAVING: [u8; 3] = [116, 111, 103];
/// Rammed loess.
const LOESS: [u8; 3] = [182, 156, 114];
/// Eroded loess, greyer.
const LOESS_WORN: [u8; 3] = [170, 148, 112];
/// A town wall's stone: as kept, freshly restored, weathered, fallen, and its walkway. The
/// walkway is the wall's own stone, so that the wall doesn't read as a dark road from the air.
struct Stone {
    kept: [u8; 3],
    restored: [u8; 3],
    weathered: [u8; 3],
    rubble: [u8; 3],
    walk: [u8; 3],
}
/// The Great Wall's grey brick.
const GREY: Stone = Stone {
    kept: BRICK,
    restored: RESTORED,
    weathered: WEATHERED,
    rubble: RUBBLE,
    walk: PAVING,
};
/// Limestone and buff sandstone.
const PALE: Stone = Stone {
    kept: [212, 196, 164],
    restored: [220, 206, 176],
    weathered: [200, 183, 150],
    rubble: [178, 163, 135],
    walk: [192, 177, 148],
};
/// Red sandstone.
const RED: Stone = Stone {
    kept: [216, 134, 102],
    restored: [222, 142, 110],
    weathered: [206, 130, 100],
    rubble: [178, 120, 96],
    walk: [204, 138, 110],
};
/// A ditch's damp floor.
const DITCH: [u8; 3] = [96, 84, 66];
/// Window and door openings.
const OPENING: [u8; 3] = [38, 34, 32];

/// The cross-section of `build` in `condition`.
pub fn profile(build: Build, condition: Condition) -> Profile {
    let masonry = |height, outer, merlons, inner, share, ragged, body| Profile {
        height,
        base_half: 3.25,
        top_half: 2.75,
        outer,
        merlons,
        inner,
        parapet_share: share,
        ragged,
        body,
        top: PAVING,
    };
    let earth = |height, base_half, top_half, body| Profile {
        height,
        base_half,
        top_half,
        outer: 0.0,
        merlons: false,
        inner: 0.0,
        parapet_share: 0.0,
        ragged: false,
        body,
        top: body,
    };
    match (build, condition) {
        (Build::RomanCurtain | Build::RomanBuried, state) => {
            let ruined = state == Condition::Ruin;
            Profile {
                base_half: 1.55,
                top_half: 1.13,
                top: [94, 91, 79],
                ..masonry(
                    if ruined { 1.65 } else { 4.4 },
                    if ruined { 0. } else { 0.9 },
                    false,
                    0.,
                    1.,
                    ruined,
                    [107, 104, 91],
                )
            }
        }
        (Build::Masonry | Build::PaleStone | Build::RedStone, condition) => {
            let stone = match build {
                Build::PaleStone => PALE,
                Build::RedStone => RED,
                _ => GREY,
            };
            let wall = match condition {
                Condition::Standing => masonry(7.0, 1.8, true, 1.0, 1.0, false, stone.kept),
                Condition::Restored => masonry(7.0, 1.8, true, 1.0, 1.0, false, stone.restored),
                Condition::Worn => masonry(6.4, 1.2, false, 0.8, 0.6, false, stone.weathered),
                Condition::Ruin => masonry(4.0, 0.0, false, 0.0, 0.0, true, stone.rubble),
            };
            Profile {
                top: match condition {
                    Condition::Ruin => stone.rubble,
                    _ => stone.walk,
                },
                ..wall
            }
        }
        (Build::Earth, Condition::Standing | Condition::Restored) => earth(6.0, 3.0, 1.5, LOESS),
        (Build::Earth, Condition::Worn) => earth(4.0, 3.5, 0.8, LOESS_WORN),
        (Build::Earth, Condition::Ruin) => earth(1.6, 3.5, 0.6, LOESS_WORN),
        (Build::Trench, Condition::Ruin) => earth(0.9, 4.0, 1.2, LOESS_WORN),
        (Build::Trench, _) => earth(2.4, 5.0, 1.5, LOESS),
        (Build::Rampart, condition) => {
            let (height, outer, merlons, share, body) = match condition {
                Condition::Standing | Condition::Restored => (12.0, 1.8, true, 1.0, BRICK),
                Condition::Worn => (11.0, 1.2, false, 0.6, WEATHERED),
                Condition::Ruin => (6.0, 0.0, false, 0.0, LOESS_WORN),
            };
            Profile {
                height,
                base_half: RAMPART_BASE_HALF_M,
                top_half: 6.0,
                outer,
                merlons,
                inner: if outer > 0.0 { 1.0 } else { 0.0 },
                parapet_share: share,
                ragged: condition == Condition::Ruin,
                body,
                top: if condition == Condition::Ruin {
                    body
                } else {
                    PAVING
                },
            }
        }
    }
}

/// A repeatable hash of an integer, in `[0, 1)`.
fn hash01(seed: u64) -> f64 {
    let mut h = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= h >> 31;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 29;
    (h >> 11) as f64 / (1u64 << 53) as f64
}

/// Smooth value noise along the wall, in `[0, 1)`, at `along` metres with feature size `scale`.
fn noise(along: f64, scale: f64, seed: u64) -> f64 {
    let u = along / scale;
    let i = u.floor();
    let f = u - i;
    let s = f * f * (3.0 - 2.0 * f);
    let a = hash01(seed ^ (i as i64 as u64));
    let b = hash01(seed ^ ((i as i64 + 1) as u64));
    a + (b - a) * s
}

/// A ruin's height factor at `along` m: a wandering 0.5–1.2 of the profile, dropping to rubble
/// in breaches about one 60 m stretch in seven.
fn ragged_factor(along: f64, section: usize) -> f64 {
    let seed = section as u64 * 0x1_0000_0001;
    let breach = hash01(seed ^ 0x00B4_EAC4 ^ (along / 60.0).floor() as i64 as u64) < 1.0 / 7.0;
    if breach {
        0.15
    } else {
        0.5 + 0.7 * noise(along, 37.0, seed)
    }
}

/// One sample across the wall.
#[derive(Clone, Copy, Debug)]
struct Sample {
    p: DVec2,
    /// Normal to the course: its `perp`, so faces wind the same way on every course; longer
    /// than a unit at a bend, so an offset along it is mitred.
    n: DVec2,
    along: f64,
    ground: f64,
    base: f64,
    top: f64,
}

/// The course resampled every `step` metres or less, keeping every bend.
fn resample(points: &[DVec2], step: f64) -> Vec<(DVec2, f64)> {
    let mut out = vec![(points[0], 0.0)];
    let mut along = 0.0;
    for w in points.windows(2) {
        let (a, b) = (w[0], w[1]);
        let len = a.distance(b);
        let n = (len / step).ceil().max(1.0) as usize;
        for k in 1..=n {
            out.push((
                a.lerp(b, k as f64 / n as f64),
                along + len * k as f64 / n as f64,
            ));
        }
        along += len;
    }
    out
}

/// The side of the course (+1 along the samples' `n`, −1 against it) a piece's parapet faces
/// out on: away from its section's [`Piece::inside`] point (a city wall's town), else the one
/// pointing more north (`-z`), as the Great Wall faced the steppe.
fn outer_sign(piece: &Piece) -> f64 {
    let points = &piece.points;
    let d = *points.last().expect("pieces have points") - points[0];
    let out = match piece.inside {
        Some(inside) => d.perp().dot((points[0] + d * 0.5) - inside),
        None => -d.perp().y,
    };
    if out >= 0.0 { 1.0 } else { -1.0 }
}

fn samples(
    piece: &Piece,
    prof: &Profile,
    step: f64,
    sink: f64,
    ground: &dyn Fn(DVec2) -> f64,
) -> Vec<Sample> {
    let course = resample(&piece.points, step);
    let k = course.len();
    (0..k)
        .map(|i| {
            let (p, along) = course[i];
            // The ends look past themselves to where the wall carries on, so a joint between
            // pieces (or sections) shares one mitred cross-section and leaves no gap.
            let prev = if i == 0 {
                piece.before.unwrap_or(p)
            } else {
                course[i - 1].0
            };
            let next = if i + 1 == k {
                piece.after.unwrap_or(p)
            } else {
                course[i + 1].0
            };
            // The bisector of the two legs, whatever their lengths, so both sides of a joint
            // agree on it; widened at a bend so the faces keep their width (at most twice).
            let (back, ahead) = (
                (p - prev).normalize_or_zero(),
                (next - p).normalize_or_zero(),
            );
            let t = (back + ahead).normalize_or(ahead.normalize_or(back.normalize_or(DVec2::X)));
            let leg = if ahead == DVec2::ZERO { back } else { ahead };
            let n = t.perp() / t.dot(leg).abs().max(0.5);
            let g = ground(p);
            let lo = g
                .min(ground(p + n * prof.base_half))
                .min(ground(p - n * prof.base_half));
            let along = piece.start_m + along;
            let factor = if piece.build == Build::RomanCurtain && prof.ragged {
                0.77 + 0.25 * noise(along, 11.0, piece.section as u64)
            } else if prof.ragged {
                ragged_factor(along, piece.section)
            } else {
                1.0
            };
            Sample {
                p,
                n,
                along,
                ground: g,
                base: lo - sink,
                top: g + prof.height * factor,
            }
        })
        .collect()
}

/// Mesh-space point: region-local `p` at height `y`, less the origin.
fn at(p: DVec2, y: f64, origin: DVec3) -> Vec3 {
    Vec3::new(
        (p.x - origin.x) as f32,
        (y - origin.y) as f32,
        (p.y - origin.z) as f32,
    )
}

/// A quad whose front faces the way `(b - a) × (d - a)` points.
fn quad(b: &mut crate::geometry::Builder, q: [Vec3; 4]) {
    b.add(&q, &[[0, 1, 2], [0, 2, 3]]);
}

/// The swept body: outer face, top, inner face, from each sample to the next, and end caps.
fn body(
    s: &[Sample],
    base_half: f64,
    top_half: f64,
    origin: DVec3,
    body: &mut crate::geometry::Builder,
    top: &mut crate::geometry::Builder,
) {
    let corners = |x: &Sample| {
        [
            at(x.p + x.n * base_half, x.base, origin),
            at(x.p + x.n * top_half, x.top, origin),
            at(x.p - x.n * top_half, x.top, origin),
            at(x.p - x.n * base_half, x.base, origin),
        ]
    };
    for w in s.windows(2) {
        let (a, b) = (corners(&w[0]), corners(&w[1]));
        // Outer face (normal +n), the top, and the inner face (normal −n), each wound so its
        // front faces away from the wall's core.
        quad(body, [a[0], b[0], b[1], a[1]]);
        quad(top, [a[1], b[1], b[2], a[2]]);
        quad(body, [a[2], b[2], b[3], a[3]]);
    }
    if let (Some(first), Some(last)) = (s.first(), s.last()) {
        let c = corners(first);
        quad(body, [c[0], c[1], c[2], c[3]]);
        let c = corners(last);
        quad(body, [c[3], c[2], c[1], c[0]]);
    }
}

/// Faced sandstone either side of the curtain, following its slope and batter.
/// Each material is one mesh per full-detail piece. The rubble core supplies collision.
fn roman_facing(samples: &[Sample], profile: &Profile, origin: DVec3, model: &mut Model) {
    let mut stone: [crate::geometry::Builder; 4] = std::array::from_fn(|_| Default::default());
    for pair in samples.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let courses = ((a.top - a.ground).max(b.top - b.ground) / 0.36)
            .round()
            .max(1.) as usize;
        let length = a.p.distance(b.p);
        for row in 0..courses {
            let low = row as f64 / courses as f64;
            let high = (row + 1) as f64 / courses as f64;
            let mut left = 0.;
            let mut col = 0;
            while left < length - 0.04 {
                let seed = (a.along as u64).wrapping_mul(31) + row as u64 * 23 + col * 13;
                let span =
                    (0.52 + hash01(seed) * 0.38) * if row % 2 == 1 && col == 0 { 0.5 } else { 1.0 };
                let right = (left + span).min(length);
                for side in [-1., 1.] {
                    let point = |d: f64, h: f64| {
                        let t = d / length;
                        let ground = a.ground + (b.ground - a.ground) * t;
                        let top = a.top + (b.top - a.top) * t;
                        let base = a.base + (b.base - a.base) * t;
                        let y = ground + h * (top - ground);
                        let batter = ((y - base) / (top - base).max(0.01)).clamp(0., 1.);
                        let half = profile.base_half
                            + (profile.top_half - profile.base_half) * batter
                            + 0.016;
                        at(a.p.lerp(b.p, t) + a.n.lerp(b.n, t) * side * half, y, origin)
                    };
                    let mut q = [
                        point(left, low + 0.008),
                        point(right - 0.012, low + 0.008),
                        point(right - 0.012, high - 0.008),
                        point(left, high - 0.008),
                    ];
                    if side < 0. {
                        q.reverse();
                    }
                    quad(&mut stone[(seed % 4) as usize], q);
                }
                if row + 1 == courses {
                    // The exposed rubble core has several stones across its width.
                    // Keep thin joints and tilt each cap a little on the slope.
                    let cap = |along: f64, across: f64, rise: f64| {
                        let t = along / length;
                        at(
                            a.p.lerp(b.p, t) + a.n.lerp(b.n, t) * across,
                            a.top + (b.top - a.top) * t + rise,
                            origin,
                        )
                    };
                    for k in 0..5 {
                        let w = 2. * profile.top_half / 5.;
                        let lo = -profile.top_half + k as f64 * w + 0.012;
                        let hi = lo + w - 0.024;
                        let salt = seed ^ (k * 71) as u64;
                        let l = left + 0.01;
                        let r = right - 0.012;
                        let h = 0.022 + 0.045 * hash01(salt);
                        super::parts::face(
                            &mut stone[((salt >> 1) % 4) as usize],
                            &[
                                cap(l, lo, h + 0.01),
                                cap(r, lo, h),
                                cap(r, hi, 0.018),
                                cap(l, hi, h * 0.8),
                            ],
                            Vec3::Y,
                        );
                    }
                }
                left = right;
                col += 1;
            }
        }
    }
    for (mesh, colour) in stone.into_iter().zip([
        [118, 115, 100],
        [133, 128, 110],
        [143, 136, 117],
        [124, 122, 107],
    ]) {
        *model.part(colour) = mesh;
    }
}

/// A parapet along the top's edge on side `sign` of `n`, `height` m high and 0.5 m thick,
/// broken into runs of about 9 m of which `share` stand; crenellated where `merlons`.
#[allow(clippy::too_many_arguments)]
fn parapet(
    s: &[Sample],
    top_half: f64,
    sign: f64,
    height: f64,
    merlons: bool,
    share: f64,
    section: usize,
    origin: DVec3,
    b: &mut crate::geometry::Builder,
) {
    if height <= 0.0 {
        return;
    }
    let thick = 0.5;
    let low = if merlons { height * 0.55 } else { height };
    for w in s.windows(2) {
        let (a, c) = (w[0], w[1]);
        let run = ((a.along + c.along) / 2.0 / 9.0).floor() as i64;
        if share < 1.0 && hash01(section as u64 ^ 0x9A7A ^ (run as u64)) >= share {
            continue;
        }
        let edge = |x: &Sample, off: f64, y: f64| at(x.p + x.n * sign * off, x.top + y, origin);
        let (o, i) = (top_half, top_half - thick);
        let wall = |y: f64| {
            [
                [
                    edge(&a, o, 0.0),
                    edge(&c, o, 0.0),
                    edge(&c, o, y),
                    edge(&a, o, y),
                ],
                [
                    edge(&a, i, y),
                    edge(&c, i, y),
                    edge(&c, i, 0.0),
                    edge(&a, i, 0.0),
                ],
                [
                    edge(&a, o, y),
                    edge(&c, o, y),
                    edge(&c, i, y),
                    edge(&a, i, y),
                ],
            ]
        };
        for q in wall(low) {
            quad(b, orient(q, sign));
        }
        if merlons {
            // Merlons 1.6 m wide every 2.4 m along the run.
            let len = a.p.distance(c.p);
            let mut t = (2.4 - a.along.rem_euclid(2.4)) % 2.4;
            while t + 1.6 <= len {
                let (u0, u1) = (t / len, (t + 1.6) / len);
                let lerp = |u: f64| Sample {
                    p: a.p.lerp(c.p, u),
                    top: a.top + (c.top - a.top) * u,
                    ..a
                };
                let (m0, m1) = (lerp(u0), lerp(u1));
                let block = |y0: f64, y1: f64| {
                    let e = |x: &Sample, off: f64, y: f64| {
                        at(x.p + x.n * sign * off, x.top + y, origin)
                    };
                    [
                        [e(&m0, o, y0), e(&m1, o, y0), e(&m1, o, y1), e(&m0, o, y1)],
                        [e(&m0, i, y1), e(&m1, i, y1), e(&m1, i, y0), e(&m0, i, y0)],
                        [e(&m0, o, y1), e(&m1, o, y1), e(&m1, i, y1), e(&m0, i, y1)],
                        [e(&m0, i, y0), e(&m0, o, y0), e(&m0, o, y1), e(&m0, i, y1)],
                        [e(&m1, o, y0), e(&m1, i, y0), e(&m1, i, y1), e(&m1, o, y1)],
                    ]
                };
                for q in block(low, height) {
                    quad(b, orient(q, sign));
                }
                t += 2.4;
            }
        }
    }
}

/// A quad written for the `+n` side (`sign` +1) turned to face the right way on the other.
fn orient(q: [Vec3; 4], sign: f64) -> [Vec3; 4] {
    if sign > 0.0 {
        q
    } else {
        [q[3], q[2], q[1], q[0]]
    }
}

/// How a tower is drawn, besides its footprint.
#[derive(Clone, Copy, Debug)]
struct TowerLook {
    /// Hollow (windows, doorways onto the walkway, a crenellated roof) or a solid platform
    /// (steps up from the walkway).
    hollow: bool,
    /// Openings, merlons and steps are drawn (the Full tier).
    full: bool,
    /// The walkway's height where it meets the tower (absolute, m).
    walk: f64,
    /// The share of roof merlons still standing (worn towers lose some).
    merlons: f64,
    seed: u64,
}

/// A square tower of half-size `half` and `height` over `base`, centred on `p`, its sides along
/// `t` and `n`, as `look` has it.
#[allow(clippy::too_many_arguments)]
fn tower(
    p: DVec2,
    t: DVec2,
    base: f64,
    height: f64,
    half: f64,
    look: TowerLook,
    colour: [u8; 3],
    origin: DVec3,
    model: &mut Model,
) {
    let TowerLook {
        hollow,
        full,
        walk,
        merlons,
        seed,
    } = look;
    let n = t.perp();
    let c = |u: f64, v: f64, y: f64| at(p + t * u + n * v, y, origin);
    let top = base + height;
    let ring = [(-half, -half), (half, -half), (half, half), (-half, half)];
    {
        let b = model.part(colour);
        for k in 0..4 {
            let (u0, v0) = ring[k];
            let (u1, v1) = ring[(k + 1) % 4];
            // Counter-clockwise round `t`×`n` seen from above faces out.
            quad(
                b,
                [
                    c(u1, v1, base),
                    c(u0, v0, base),
                    c(u0, v0, top),
                    c(u1, v1, top),
                ],
            );
        }
        quad(
            b,
            [
                c(-half, -half, top),
                c(-half, half, top),
                c(half, half, top),
                c(half, -half, top),
            ],
        );
    }
    if hollow && full {
        // Three arched windows a face (two beside a doorway): dark recesses just proud of it.
        let b = model.part(OPENING);
        // The storey is the walkway's own level, as in the Ming towers.
        let (y0, y1) = (walk + 1.0, (walk + 2.6).min(top - 0.4));
        for k in 0..4 {
            let (u0, v0) = ring[k];
            let (u1, v1) = ring[(k + 1) % 4];
            let out = DVec2::new(u0 + u1, v0 + v1).normalize() * 0.04;
            // Faces 1 and 3 (`±t`) take the doorway in the middle.
            let middle = k % 2 == 0;
            for w in [-1.0, 0.0, 1.0] {
                if w == 0.0 && !middle {
                    continue;
                }
                let mid = |s: f64| {
                    let f = 0.5 + w * 0.3 + s;
                    (u0 + (u1 - u0) * f + out.x, v0 + (v1 - v0) * f + out.y)
                };
                let ((a0, b0), (a1, b1)) = (mid(-0.04), mid(0.04));
                quad(
                    b,
                    [c(a1, b1, y0), c(a0, b0, y0), c(a0, b0, y1), c(a1, b1, y1)],
                );
            }
        }
        // An arched doorway onto the walkway in each face the walkway runs into (`±t`).
        for u in [half + 0.04, -half - 0.04] {
            let (y0, y1) = (walk, (walk + 2.2).min(top - 0.6));
            let arch = (y1 + 0.35).min(top - 0.3);
            let (v0, v1) = if u > 0.0 { (0.7, -0.7) } else { (-0.7, 0.7) };
            b.add(
                &[
                    c(u, v0, y0),
                    c(u, v1, y0),
                    c(u, v1, y1),
                    c(u, 0.0, arch),
                    c(u, v0, y1),
                ],
                &[[0, 1, 2], [0, 2, 3], [0, 3, 4]],
            );
        }
        // Merlons round the roof; a worn tower has lost some.
        let b = model.part(colour);
        for k in 0..4 {
            let (u0, v0) = ring[k];
            let (u1, v1) = ring[(k + 1) % 4];
            for m in 0..4 {
                if merlons < 1.0 && hash01(seed ^ (k * 4 + m) as u64) >= merlons {
                    continue;
                }
                let f0 = 0.05 + m as f64 * 0.25;
                let f1 = f0 + 0.14;
                let pt = |f: f64, inset: f64| {
                    let (u, v) = (u0 + (u1 - u0) * f, v0 + (v1 - v0) * f);
                    let s = (half - inset) / half;
                    (u * s, v * s)
                };
                let (o0, o1, i0, i1) = (pt(f0, 0.0), pt(f1, 0.0), pt(f0, 0.5), pt(f1, 0.5));
                let (ya, yb) = (top, top + 1.6);
                quad(
                    b,
                    [
                        c(o1.0, o1.1, ya),
                        c(o0.0, o0.1, ya),
                        c(o0.0, o0.1, yb),
                        c(o1.0, o1.1, yb),
                    ],
                );
                quad(
                    b,
                    [
                        c(i0.0, i0.1, ya),
                        c(i1.0, i1.1, ya),
                        c(i1.0, i1.1, yb),
                        c(i0.0, i0.1, yb),
                    ],
                );
                quad(
                    b,
                    [
                        c(o0.0, o0.1, yb),
                        c(i0.0, i0.1, yb),
                        c(i1.0, i1.1, yb),
                        c(o1.0, o1.1, yb),
                    ],
                );
            }
        }
    }
    if !hollow && full && top - walk > 0.6 {
        // Steps up from the walkway onto a solid platform, on both sides it runs into.
        let b = model.part(colour);
        let n_steps = ((top - walk) / 0.5).ceil() as usize;
        let rise = (top - walk) / n_steps as f64;
        for dir in [1.0, -1.0] {
            for i in 1..n_steps {
                let y = walk + rise * i as f64;
                let (u0, u1) = (half * dir, (half + 0.7 * (n_steps - i) as f64) * dir);
                let (v0, v1) = (-0.8 * dir, 0.8 * dir);
                // Tread, riser and the two sides, wound for the `+t` side and mirrored.
                quad(b, [c(u0, v0, y), c(u0, v1, y), c(u1, v1, y), c(u1, v0, y)]);
                quad(
                    b,
                    [c(u1, v0, walk), c(u1, v0, y), c(u1, v1, y), c(u1, v1, walk)],
                );
                quad(
                    b,
                    [c(u0, v0, walk), c(u0, v0, y), c(u1, v0, y), c(u1, v0, walk)],
                );
                quad(
                    b,
                    [c(u1, v1, walk), c(u1, v1, y), c(u0, v1, y), c(u0, v1, walk)],
                );
            }
        }
    }
}

/// The towers of a masonry piece: `(along, position, direction)` at every multiple of
/// [`TOWER_SPACING_M`] along its section that falls in the piece.
fn tower_sites(s: &[Sample], spacing: f64) -> Vec<(f64, DVec2, DVec2, f64, f64)> {
    let mut out = Vec::new();
    for w in s.windows(2) {
        let (a, b) = (w[0], w[1]);
        let k0 = (a.along / spacing).ceil();
        let at_m = k0 * spacing;
        if at_m >= a.along && at_m < b.along {
            let f = (at_m - a.along) / (b.along - a.along).max(1e-9);
            let p = a.p.lerp(b.p, f);
            let t = (b.p - a.p).normalize_or(DVec2::X);
            let ground = a.ground + (b.ground - a.ground) * f;
            let base = a.base.min(b.base);
            out.push((at_m, p, t, ground, base));
        }
    }
    out
}

/// How wide (m) a trench's ditch runs beyond its bank's foot.
const DITCH_M: f64 = 6.0;

/// A trench's ditch on side `sign`: a dark slope from the bank's crest down to the ground
/// [`DITCH_M`] past its foot, then a skirt to the bank's base. Laid over the ground rather than
/// on it, so the coarser ground drawn at range never covers it in patches; the far edge sits
/// higher over the ground at coarser `lod`s, where that ground strays further.
fn ditch(
    s: &[Sample],
    prof: &Profile,
    sign: f64,
    lod: Lod,
    origin: DVec3,
    ground: &dyn Fn(DVec2) -> f64,
    b: &mut crate::geometry::Builder,
) {
    let lift = match lod {
        Lod::Full => 0.05,
        Lod::Mid => 0.3,
        Lod::Far => 1.0,
    };
    let edge = |x: &Sample| {
        let crest = x.p + x.n * sign * prof.top_half;
        let out = x.p + x.n * sign * (prof.base_half + DITCH_M);
        let g = ground(out) + lift;
        (
            at(crest, x.top, origin),
            at(out, g, origin),
            at(out, x.base, origin),
        )
    };
    for w in s.windows(2) {
        let ((c0, o0, f0), (c1, o1, f1)) = (edge(&w[0]), edge(&w[1]));
        quad(b, orient([c0, c1, o1, o0], -sign));
        quad(b, orient([o0, o1, f1, f0], -sign));
    }
}

/// The model of `piece` at `lod`, in mesh space less `origin`, with the boxes the fly bounces
/// off (region frame, heights absolute). `ground` gives the drawn ground at a region-local point.
pub fn piece_model(
    piece: &Piece,
    lod: Lod,
    origin: DVec3,
    ground: &dyn Fn(DVec2) -> f64,
) -> (Model, Vec<Obstacle>) {
    let prof = profile(piece.build, piece.look.condition);
    let (step, sink) = match lod {
        Lod::Full => (4.0, SINK_M),
        Lod::Mid => (10.0, SINK_M),
        Lod::Far => (30.0, FAR_SINK_M),
    };
    let s = samples(piece, &prof, step, sink, ground);
    let side = outer_sign(piece);
    let mut model = Model::default();
    let mut body_b = crate::geometry::Builder::default();
    let mut top_b = crate::geometry::Builder::default();
    body(
        &s,
        prof.base_half,
        prof.top_half,
        origin,
        &mut body_b,
        &mut top_b,
    );
    *model.part(prof.body) = body_b;
    let roman = piece.look.era == timefly_core::landmarks::lines::Era::Roman;
    if roman && lod == Lod::Full {
        roman_facing(&s, &prof, origin, &mut model);
    }
    if lod != Lod::Far || roman {
        *model.part(prof.top) = top_b;
    }
    if lod != Lod::Far
        && matches!(
            piece.build,
            Build::Masonry
                | Build::PaleStone
                | Build::RedStone
                | Build::Rampart
                | Build::RomanCurtain
                | Build::RomanBuried
        )
    {
        let full = lod == Lod::Full;
        let mut par = crate::geometry::Builder::default();
        parapet(
            &s,
            prof.top_half,
            side,
            prof.outer,
            prof.merlons && full,
            prof.parapet_share,
            piece.section,
            origin,
            &mut par,
        );
        parapet(
            &s,
            prof.top_half,
            -side,
            prof.inner,
            false,
            prof.parapet_share,
            piece.section,
            origin,
            &mut par,
        );
        *model.part(prof.body) = par;
    }
    if piece.build == Build::Trench {
        ditch(&s, &prof, side, lod, origin, ground, model.part(DITCH));
    }
    let mut boxes = Vec::new();
    if matches!(
        piece.build,
        Build::Masonry
            | Build::PaleStone
            | Build::RedStone
            | Build::Rampart
            | Build::RomanCurtain
            | Build::RomanBuried
    ) {
        towers(piece, &prof, &s, lod, origin, &mut model, &mut boxes);
    }
    if lod != Lod::Far {
        boxes.extend(curtain_boxes(&s, &prof));
    }
    (model, boxes)
}

/// The towers along a masonry or rampart piece (Roman turrets only between the milecastles
/// while the frontier is manned), with the boxes the fly bounces off.
fn towers(
    piece: &Piece,
    prof: &Profile,
    s: &[Sample],
    lod: Lod,
    origin: DVec3,
    model: &mut Model,
    boxes: &mut Vec<Obstacle>,
) {
    let roman = piece.look.era == timefly_core::landmarks::lines::Era::Roman;
    let spacing = if roman { 493. } else { TOWER_SPACING_M };
    for (along, p, t, g, base) in tower_sites(s, spacing) {
        // The milecastle occupies the mile boundary. Only reconstruct intermediate
        // turrets while the frontier is manned.
        if roman && (along < 1. || along > 1050. || piece.look.condition == Condition::Ruin) {
            continue;
        }
        let (hollow, half, height) = match piece.look.condition {
            _ if roman => (false, 2.7, 7.),
            _ if piece.build == Build::Rampart => (false, BASTION_HALF_M, prof.height + 1.0),
            _ if !piece.look.towers => (false, 4.0, prof.height + 2.0),
            Condition::Standing | Condition::Restored => (true, 5.0, prof.height + 5.0),
            Condition::Worn => (true, 5.0, prof.height + 3.4),
            Condition::Ruin => (false, 4.5, 3.0 + 5.0 * hash01(along as u64 ^ 0x70)),
        };
        let height = height + (g - base);
        let look = TowerLook {
            hollow: hollow && piece.look.condition != Condition::Ruin,
            full: lod == Lod::Full && piece.look.condition != Condition::Ruin,
            walk: g + prof.height,
            merlons: if piece.look.condition == Condition::Worn {
                0.6
            } else {
                1.0
            },
            seed: along as u64 ^ (piece.section as u64 * 0x9E37),
        };
        tower(p, t, base, height, half, look, prof.body, origin, model);
        boxes.push(Obstacle::OrientedBox {
            centre_m: DVec3::new(p.x, base + height / 2.0, p.y),
            half_m: Vec3::new(half as f32, (height / 2.0) as f32, half as f32),
            yaw: -(t.y.atan2(t.x)) as f32,
        });
    }
}

/// A box round each span of the curtain, up to the top of its outer parapet.
fn curtain_boxes(s: &[Sample], prof: &Profile) -> Vec<Obstacle> {
    let mut boxes = Vec::new();
    for w in s.windows(2) {
        let (a, b) = (w[0], w[1]);
        let d = b.p - a.p;
        let len = d.length();
        if len < 1e-6 {
            continue;
        }
        let lo = a.base.min(b.base);
        let hi = a.top.max(b.top)
            + if prof.outer > 0.0 { prof.outer } else { 0.0 } * prof.parapet_share.min(1.0);
        let mid = (a.p + b.p) / 2.0;
        boxes.push(Obstacle::OrientedBox {
            centre_m: DVec3::new(mid.x, (lo + hi) / 2.0, mid.y),
            half_m: Vec3::new(
                (len / 2.0) as f32,
                ((hi - lo) / 2.0) as f32,
                prof.base_half as f32,
            ),
            yaw: -(d.y.atan2(d.x)) as f32,
        });
    }
    boxes
}

#[cfg(test)]
#[path = "walls_tests.rs"]
mod tests;
