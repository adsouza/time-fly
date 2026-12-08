//! Wall meshes for line landmarks (landmark plan Task 10): a [`Piece`] of the Great Wall swept
//! along its course over the drawn ground, in the look its era and age give it.
//!
//! Mesh space is region-local metres less an origin (`+x` east, `+y` up, `+z` south), so a
//! piece's entity sits at its origin with no turn. The wall's top follows the ground, as the real
//! wall climbs and drops along its ridges; its base is sunk below the lowest ground across it.
//!
//! - **Masonry** (the Ming wall in the hills): a battered body 7 m high, 6.5 m wide at the foot
//!   and 5.5 m at the walkway, a crenellated parapet on the outer (northern) side and a low one
//!   on the inner; towers every [`TOWER_SPACING_M`]. Hollow towers (two storeys, windows, a
//!   crenellated roof) once [`Look::towers`]; solid platforms before. Worn: parapets broken in
//!   places, towers unroofed. Ruin: a ragged line 2–5 m high with breaches, tower stumps.
//! - **Earth** (rammed earth): a steep trapezoid 6 m high, rounded and lowered as it wears.
//! - **Trench**: a bank with the dark strip of its ditch on the outer side.

use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::landmarks::lines::{Build, Condition, Piece};

use super::models::{Lod, Model};

/// Metres between towers along a masonry section (Jinshanling: 67 towers in 10.5 km).
pub const TOWER_SPACING_M: f64 = 160.0;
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
        (Build::Masonry, Condition::Standing) => masonry(7.0, 1.8, true, 1.0, 1.0, false, BRICK),
        (Build::Masonry, Condition::Restored) => masonry(7.0, 1.8, true, 1.0, 1.0, false, RESTORED),
        (Build::Masonry, Condition::Worn) => masonry(6.4, 1.2, false, 0.8, 0.6, false, WEATHERED),
        (Build::Masonry, Condition::Ruin) => Profile {
            top: RUBBLE,
            ..masonry(4.0, 0.0, false, 0.0, 0.0, true, RUBBLE)
        },
        (Build::Earth, Condition::Standing | Condition::Restored) => earth(6.0, 3.0, 1.5, LOESS),
        (Build::Earth, Condition::Worn) => earth(4.0, 3.5, 0.8, LOESS_WORN),
        (Build::Earth, Condition::Ruin) => earth(1.6, 3.5, 0.6, LOESS_WORN),
        (Build::Trench, Condition::Ruin) => earth(0.9, 4.0, 1.2, LOESS_WORN),
        (Build::Trench, _) => earth(2.4, 5.0, 1.5, LOESS),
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
    /// Unit normal to the course: its `perp`, so faces wind the same way on every course.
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
/// out on: the one pointing more north (`-z`), as the wall faced the steppe.
fn outer_sign(points: &[DVec2]) -> f64 {
    let d = *points.last().expect("pieces have points") - points[0];
    if d.perp().y <= 0.0 { 1.0 } else { -1.0 }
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
            let prev = course[i.saturating_sub(1)].0;
            let next = course[(i + 1).min(k - 1)].0;
            let t = (next - prev).normalize_or(DVec2::X);
            let n = t.perp();
            let g = ground(p);
            let lo = g
                .min(ground(p + n * prof.base_half))
                .min(ground(p - n * prof.base_half));
            let along = piece.start_m + along;
            let factor = if prof.ragged {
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

/// A square tower of half-size `half` and `height` over `base`, centred on `p`, its sides along
/// `t` and `n`; with windows and a crenellated roof where `hollow` and `full`.
#[allow(clippy::too_many_arguments)]
fn tower(
    p: DVec2,
    t: DVec2,
    base: f64,
    height: f64,
    half: f64,
    hollow: bool,
    full: bool,
    colour: [u8; 3],
    origin: DVec3,
    model: &mut Model,
) {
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
        // Three arched windows a face on the upper storey: dark recesses just proud of it.
        let b = model.part(OPENING);
        let (y0, y1) = (top - 3.4, top - 1.8);
        for k in 0..4 {
            let (u0, v0) = ring[k];
            let (u1, v1) = ring[(k + 1) % 4];
            let out = DVec2::new(u0 + u1, v0 + v1).normalize() * 0.04;
            for w in [-1.0, 0.0, 1.0] {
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
        // Merlons round the roof.
        let b = model.part(colour);
        for k in 0..4 {
            let (u0, v0) = ring[k];
            let (u1, v1) = ring[(k + 1) % 4];
            for m in 0..4 {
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
}

/// The towers of a masonry piece: `(along, position, direction)` at every multiple of
/// [`TOWER_SPACING_M`] along its section that falls in the piece.
fn tower_sites(s: &[Sample]) -> Vec<(f64, DVec2, DVec2, f64, f64)> {
    let mut out = Vec::new();
    for w in s.windows(2) {
        let (a, b) = (w[0], w[1]);
        let k0 = (a.along / TOWER_SPACING_M).ceil();
        let at_m = k0 * TOWER_SPACING_M;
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
    let side = outer_sign(&piece.points);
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
    if lod != Lod::Far {
        *model.part(prof.top) = top_b;
        if piece.build == Build::Masonry {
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
            // The ditch: a dark strip 6 m wide just outside the bank's foot.
            let b = model.part(DITCH);
            for w in s.windows(2) {
                let strip = |x: &Sample, off: f64| {
                    let q = x.p + x.n * side * off;
                    at(q, ground(q) + 0.12, origin)
                };
                let (a, c) = (&w[0], &w[1]);
                let (o0, o1) = (prof.base_half + 0.5, prof.base_half + 6.5);
                quad(
                    b,
                    orient(
                        [strip(a, o1), strip(c, o1), strip(c, o0), strip(a, o0)],
                        side,
                    ),
                );
            }
        }
    }
    let mut boxes = Vec::new();
    if piece.build == Build::Masonry {
        for (along, p, t, g, base) in tower_sites(&s) {
            let (hollow, half, height) = match piece.look.condition {
                _ if !piece.look.towers => (false, 4.0, prof.height + 2.0),
                Condition::Standing | Condition::Restored => (true, 5.0, prof.height + 5.0),
                Condition::Worn => (true, 5.0, prof.height + 3.4),
                Condition::Ruin => (false, 4.5, 3.0 + 5.0 * hash01(along as u64 ^ 0x70)),
            };
            let height = height + (g - base);
            tower(
                p,
                t,
                base,
                height,
                half,
                hollow && piece.look.condition != Condition::Ruin,
                lod == Lod::Full && piece.look.condition != Condition::Worn,
                prof.body,
                origin,
                &mut model,
            );
            boxes.push(Obstacle::OrientedBox {
                centre_m: DVec3::new(p.x, base + height / 2.0, p.y),
                half_m: Vec3::new(half as f32, (height / 2.0) as f32, half as f32),
                yaw: -(t.y.atan2(t.x)) as f32,
            });
        }
    }
    if lod != Lod::Far {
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
    }
    (model, boxes)
}

#[cfg(test)]
#[path = "walls_tests.rs"]
mod tests;
