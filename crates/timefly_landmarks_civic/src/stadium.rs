//! Stadium models. The stage carries the venue ID from `timefly_core::landmarks::stadiums`.
//! `plans` holds the individual sections, `modern` builds the modern grounds and this module
//! builds the ancient seats, arcades and ruins. Unkeyed models retain their era defaults.
//!
//! Every style is a band of seats rising from an arena's front wall to an outer wall: a closed
//! loop round an oval (amphitheatre) or a rounded rectangle (the modern styles), or an open
//! horseshoe down a circus's long sides and round its far end. The band rises in steps close up
//! and as one slope further off; the outer wall is arcaded (Roman), banded (the bowl) or clad
//! (the canopy and the dome). A ruin keeps a broken outer wall and grassed-over seats.
//!
//! Model space as every landmark's ([`super::models`]): `+x` along the footprint's length,
//! `+z` across, `+y` up from the base.

mod fields;
mod modern;
mod plans;
mod roofs;

use crate::prelude::*;
use timefly_core::landmarks::params::modern::{Stadium as StadiumParams, StadiumState};
pub use timefly_landmarks_kit::stadium::{BallField, Infield};

use super::models::{GROUND_TOP_M, Lod, Model, jitter};
use crate::geometry::Builder;

/// Travertine, the amphitheatres' and circuses' facing stone.
const STONE: [u8; 3] = [206, 192, 162];
/// The worn seat stone.
const SEAT_STONE: [u8; 3] = [184, 170, 142];
/// The shadow in an arch, a gate or a concourse opening.
const VOID: [u8; 3] = [64, 58, 52];
/// An arena's sand.
const SAND: [u8; 3] = [204, 178, 128];
/// Grass over a ruin's seats and floor.
const RUIN_GRASS: [u8; 3] = [118, 128, 84];
/// Exposed rubble core in a ruin.
const RUBBLE: [u8; 3] = [160, 146, 118];
/// Poured concrete (the bowl's terraces and walls).
const CONCRETE: [u8; 3] = [178, 176, 170];
/// A terrace's riser, in its own shade.
const RISER: [u8; 3] = [140, 138, 134];
/// A modern stadium's cladding.
const CLADDING: [u8; 3] = [156, 164, 172];
/// A roof's top (white membrane or sheeting).
const ROOF: [u8; 3] = [232, 232, 228];
/// A roof's underside.
const ROOF_UNDER: [u8; 3] = [176, 176, 174];
/// Floodlight towers and roof trusses.
const STEEL: [u8; 3] = [120, 124, 128];
/// The pitch, in two mown stripes.
const GRASS: [[u8; 3]; 2] = [[86, 138, 60], [98, 152, 68]];
/// The pitch's stripes' height (m): over the infield, itself over the arena floor at
/// [`GROUND_TOP_M`].
const PITCH_TOP_M: f32 = GROUND_TOP_M + 0.15;
/// A running track.
const TRACK: [u8; 3] = [168, 72, 56];
/// The seat colours a modern stadium picks one of, by its seed.
const SEATS: [[u8; 3]; 6] = [
    [176, 40, 40],
    [40, 70, 150],
    [200, 200, 198],
    [40, 120, 70],
    [214, 170, 40],
    [120, 44, 110],
];

/// The era styles the table names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    Amphitheatre,
    Circus,
    Bowl,
    Canopy,
    Dome,
}

/// One style's proportions, from the footprint's width `w` (m).
struct Shape {
    /// The outer wall's height (m).
    height: f32,
    /// The arena's half sizes as shares of the outer half sizes.
    arena: Vec2,
    /// The front wall's height (m): where the seats start.
    front: f32,
    /// The outline's squareness: 2 an ellipse, higher a rounded rectangle.
    power: f32,
    /// The outer wall's thickness (m).
    wall: f32,
}

impl Style {
    fn of(name: &str) -> Option<Style> {
        Some(match name {
            "amphitheatre" => Style::Amphitheatre,
            "circus" => Style::Circus,
            "bowl" => Style::Bowl,
            "canopy" => Style::Canopy,
            "dome" => Style::Dome,
            _ => return None,
        })
    }

    fn roman(self) -> bool {
        matches!(self, Style::Amphitheatre | Style::Circus)
    }

    /// The Colosseum stands 48 m on 156 m across and Arles 21 m on 107 m; a 1930s bowl about
    /// 20 m on 190 m; a stadium of the 2000s about 40 m to its roof on 200 m.
    fn shape(self, w: f32) -> Shape {
        match self {
            Style::Amphitheatre => Shape {
                height: (0.24 * w).clamp(10.0, 48.0),
                arena: Vec2::new(0.46, 0.36),
                front: 4.0,
                power: 2.0,
                wall: 3.0,
            },
            Style::Circus => Shape {
                height: (0.2 * w).clamp(6.0, 28.0),
                arena: Vec2::new(1.0, 0.66),
                front: 3.0,
                power: 2.0,
                wall: 2.5,
            },
            Style::Bowl => Shape {
                height: (0.12 * w).clamp(10.0, 32.0),
                arena: Vec2::new(0.72, 0.5),
                front: 2.0,
                power: 2.6,
                wall: 2.0,
            },
            Style::Canopy | Style::Dome => Shape {
                height: (0.19 * w).clamp(16.0, 48.0),
                arena: Vec2::new(0.56, 0.46),
                front: 2.5,
                power: 4.0,
                wall: 2.0,
            },
        }
    }
}

/// A point of the superellipse of half sizes `half` and squareness `power` at angle `t`.
fn outline(t: f32, half: Vec2, power: f32) -> Vec2 {
    let e = 2.0 / power;
    let (s, c) = t.sin_cos();
    Vec2::new(
        half.x * c.signum() * c.abs().powf(e),
        half.y * s.signum() * s.abs().powf(e),
    )
}

/// A quad, its winding chosen so its face looks along `towards`.
fn quad(b: &mut Builder, p: [Vec3; 4], towards: Vec3) {
    let n = (p[1] - p[0]).cross(p[2] - p[0]);
    if n.dot(towards) >= 0.0 {
        b.add(&p, &[[0, 1, 2], [0, 2, 3]]);
    } else {
        b.add(&p, &[[0, 2, 1], [0, 3, 2]]);
    }
}

/// A quad drawn on both sides (a roof seen from the stands and from the sky).
fn sheet(b: &mut Builder, p: [Vec3; 4]) {
    b.add(&p, &[[0, 1, 2], [0, 2, 3], [0, 2, 1], [0, 3, 2]]);
}

fn at(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

/// A unit noise in `[0, 1)` from a seed and an index.
fn unit(seed: u32, i: u32) -> f32 {
    let h = (seed ^ i.wrapping_mul(0x9E37_79B9))
        .wrapping_mul(0x85EB_CA6B)
        .rotate_left(15)
        .wrapping_mul(0xC2B2_AE35);
    (h >> 8) as f32 / (1u32 << 24) as f32
}

/// The seat band: pairs of (front, back) points along it, closed into a loop or open (a
/// circus's horseshoe).
struct Band {
    pairs: Vec<(Vec2, Vec2)>,
    closed: bool,
}

impl Band {
    fn spans(&self) -> usize {
        if self.closed {
            self.pairs.len()
        } else {
            self.pairs.len() - 1
        }
    }

    fn pair(&self, i: usize) -> ((Vec2, Vec2), (Vec2, Vec2)) {
        let n = self.pairs.len();
        (self.pairs[i % n], self.pairs[(i + 1) % n])
    }
}

/// How finely each tier divides the loop.
fn segments(lod: Lod) -> usize {
    match lod {
        Lod::Full => 64,
        Lod::Mid => 32,
        Lod::Far => 16,
    }
}

/// The stage uses `venue` for its plan, plus `style`, `length_m`, `width_m`, `state` (`standing` or `ruined`), and
/// `seed` for its seat colour and its ruin's breaks. Surveyed domes can specify their overall
/// `height_m` and fit the outline to the mapped area with the superellipse's `outline_power`.
/// SkyDome carries its roof closed.
pub fn stadium(params: &StadiumParams, lod: Lod) -> Option<Model> {
    let mut m = open_ground(params, lod)?;
    if let Some(roof) = super::skydome::Roof::of(params) {
        m.extend(roof.closed(lod));
    }
    Some(m)
}

/// [`stadium`], but SkyDome without the roof that opens over it ([`super::skydome`]).
pub fn open_ground(params: &StadiumParams, lod: Lod) -> Option<Model> {
    let style = Style::of(params.style.name())?;
    let length = params.length_m;
    let width = params.width_m;
    let ruined = params.state == StadiumState::Ruined;
    let seed = params.seed;
    let venue = params.venue.as_str();
    let half = Vec2::new(length, width) / 2.0;
    if !style.roman() && !ruined {
        if params.original {
            // Original grounds do not carry the present-day roof furniture.
            return Some(modern::build(
                "",
                plans::original(venue)?,
                half,
                params,
                lod,
            ));
        }
        if let Some(plan) = plans::modern(venue) {
            return Some(modern::build(venue, plan, half, params, lod));
        }
    }
    let mut shape = style.shape(width);
    let mut bays = segments(lod);
    if let Some((height, count, arena)) = plans::ancient(venue) {
        shape.height = height;
        shape.arena = Vec2::from_array(arena) / 100.0;
        bays = match lod {
            Lod::Full => count,
            Lod::Mid => count / 2,
            Lod::Far => count / 4,
        };
    }
    let mut dome_top = shape.height + 3.0 + 0.14 * width;
    if style == Style::Dome {
        shape.power = params.outline_power.unwrap_or(shape.power).clamp(2.0, 4.0);
        dome_top = params.height_m.unwrap_or(dome_top).max(shape.height + 3.0);
    }
    let mut m = Model::default();
    let band = match style {
        Style::Circus => circus_band(half, &shape, bays),
        _ => oval_band(half, &shape, bays),
    };
    // The wall's height at each pair: whole, or broken in a ruin (runs of fallen bays, the odd
    // stretch standing near full height, as at Arles and Pula).
    let heights: Vec<f32> = (0..band.pairs.len())
        .map(|i| {
            if !ruined {
                return shape.height;
            }
            let run = (i / 3) as u32;
            let base = 0.25 + 0.6 * unit(seed, run);
            let fine = 0.12 * unit(seed, 1000 + i as u32);
            shape.height * (base + fine).min(1.0)
        })
        .collect();
    let seat_top = |i: usize| (heights[i % heights.len()] - 1.5).max(shape.front + 0.5);
    floor(&mut m, style, &band, half, &shape, ruined, lod);
    front_wall(&mut m, style, &band, &shape, ruined);
    seats(&mut m, style, &band, &shape, seat_top, ruined, seed, lod);
    outer_wall(&mut m, style, &band, &shape, &heights, ruined, seed, lod);
    if !ruined {
        match style {
            Style::Bowl => {
                main_stand_roof(&mut m, &band, &shape, lod);
                floodlights(&mut m, half, &shape, lod);
            }
            Style::Canopy => ring_roof(&mut m, &band, &shape, lod),
            Style::Dome => dome(&mut m, half, &shape, dome_top, lod),
            Style::Circus => spina(&mut m, half, &shape, lod),
            Style::Amphitheatre => approaches(&mut m, venue, half, shape.height, lod),
        }
    } else if style == Style::Circus {
        // The spina's footing alone survives.
        let b = m.part(RUBBLE);
        b.cuboid(
            Vec3::new(-0.04 * length, 0.4, 0.0),
            Vec3::new(0.6 * length, 0.8, 0.05 * width),
            Quat::IDENTITY,
        );
    }
    colliders(&mut m, style, &band, &shape, &heights, half, dome_top);
    m.batch_flat_parts();
    Some(m)
}

/// External works beyond the seating ellipse. The towers mask arcade bays on each
/// flank of Pula. Pompeii's paired stairs follow the wall up to a shared landing.
fn approaches(m: &mut Model, venue: &str, half: Vec2, h: f32, lod: Lod) {
    match venue {
        "pula-arena" => {
            for x in [-1., 1.] {
                for z in [-1., 1.] {
                    let p = at(half * vec2(0.48 * x, 0.87 * z), h * 0.5);
                    let size = vec3(8., h, 9.);
                    m.part(STONE).cuboid(p, size, Quat::IDENTITY);
                    m.collide(p, size);
                    if lod != Lod::Far {
                        for level in [0.29, 0.63, 0.97] {
                            m.part(SEAT_STONE).cuboid(
                                p.with_y(h * level),
                                vec3(8.6, 0.8, 9.6),
                                Quat::IDENTITY,
                            );
                        }
                    }
                }
            }
        }
        "amphitheatre-of-pompeii" => {
            let steps = match lod {
                Lod::Full => 32,
                Lod::Mid => 12,
                Lod::Far => 5,
            };
            for z in [-1., 1.] {
                let landing = vec3(0., h * 0.5, z * (half.y + 2.));
                m.part(STONE)
                    .cuboid(landing, vec3(6., h, 6.), Quat::IDENTITY);
                m.collide(landing, vec3(6., h, 6.));
                for side in [-1., 1.] {
                    let width = half.x * 0.42 / steps as f32;
                    for k in 0..steps {
                        let x = 3. + width * (k as f32 + 0.5);
                        let y = h * (1. - k as f32 / steps as f32);
                        let edge = half.y * (1. - (x / half.x).powi(2)).sqrt();
                        let p = vec3(side * x, y * 0.5, z * (edge + 2.));
                        let size = vec3(width, y, 5.);
                        m.part(SEAT_STONE).cuboid(p, size, Quat::IDENTITY);
                        m.collide(p, size);
                    }
                }
            }
        }
        _ => {}
    }
}

/// The oval's band: the arena's outline in front, the outer wall's inner face behind.
fn oval_band(half: Vec2, shape: &Shape, n: usize) -> Band {
    let inner = half * shape.arena;
    let pairs = (0..n)
        .map(|k| {
            let t = std::f32::consts::TAU * k as f32 / n as f32;
            let o = outline(t, half, shape.power);
            let back = o - o.normalize_or_zero() * shape.wall;
            (outline(t, inner, shape.power), back)
        })
        .collect();
    Band {
        pairs,
        closed: true,
    }
}

/// The circus's horseshoe: down the `-z` side from the starting gates, round the rounded `+x`
/// end, back up the `+z` side.
fn circus_band(half: Vec2, shape: &Shape, bays: usize) -> Band {
    let gates = (0.06 * 2.0 * half.x).clamp(12.0, 30.0);
    let x0 = -half.x + gates;
    let x1 = half.x - half.y;
    let (arena_r, wall_r) = (half.y * shape.arena.y, half.y - shape.wall);
    let side = bays / 2;
    let turn = (bays / 4).max(4);
    let mut pairs = Vec::new();
    for k in 0..side {
        let x = x0 + (x1 - x0) * k as f32 / side as f32;
        pairs.push((Vec2::new(x, -arena_r), Vec2::new(x, -wall_r)));
    }
    for k in 0..=turn {
        let t = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * k as f32 / turn as f32;
        let d = Vec2::new(t.cos(), t.sin());
        pairs.push((
            Vec2::new(x1, 0.0) + d * arena_r,
            Vec2::new(x1, 0.0) + d * wall_r,
        ));
    }
    for k in (0..side).rev() {
        let x = x0 + (x1 - x0) * k as f32 / side as f32;
        pairs.push((Vec2::new(x, arena_r), Vec2::new(x, wall_r)));
    }
    Band {
        pairs,
        closed: false,
    }
}

/// The arena floor: sand (Roman), a pitch in mown stripes inside a running track (the bowl),
/// or a pitch alone; grass over a ruin's.
fn floor(
    m: &mut Model,
    style: Style,
    band: &Band,
    half: Vec2,
    shape: &Shape,
    ruined: bool,
    lod: Lod,
) {
    let base = match style {
        _ if ruined => RUIN_GRASS,
        Style::Amphitheatre | Style::Circus => SAND,
        Style::Bowl => TRACK,
        Style::Canopy | Style::Dome => GRASS[0],
    };
    // The front outline as a fan from the arena's middle (the circus: closed across its gates).
    let mut ring: Vec<Vec2> = band.pairs.iter().map(|p| p.0).collect();
    let centre = if band.closed {
        Vec2::ZERO
    } else {
        let x0 = ring[0].x;
        ring.push(Vec2::new(x0, 0.0));
        Vec2::new((x0 + ring[ring.len() / 2].x) / 2.0, 0.0)
    };
    fan(m.part(base), centre, &ring, GROUND_TOP_M);
    if ruined || style.roman() {
        return;
    }
    let inner = half * shape.arena;
    let pitch = Vec2::new((0.9 * inner.x).min(52.5), (0.85 * inner.y).min(34.0));
    if style == Style::Bowl {
        // The infield inside the track.
        let infield: Vec<Vec2> = (0..segments(lod))
            .map(|k| {
                let t = std::f32::consts::TAU * k as f32 / segments(lod) as f32;
                outline(t, inner - Vec2::splat(9.0), shape.power)
            })
            .collect();
        fan(m.part(GRASS[0]), Vec2::ZERO, &infield, GROUND_TOP_M + 0.07);
    }
    if lod == Lod::Far {
        return;
    }
    // Mown stripes across the pitch.
    let stripes = if lod == Lod::Full { 12 } else { 4 };
    for k in 0..stripes {
        let x0 = -pitch.x + 2.0 * pitch.x * k as f32 / stripes as f32;
        let x1 = -pitch.x + 2.0 * pitch.x * (k + 1) as f32 / stripes as f32;
        quad(
            m.part(GRASS[k % 2]),
            [
                Vec3::new(x0, PITCH_TOP_M, -pitch.y),
                Vec3::new(x1, PITCH_TOP_M, -pitch.y),
                Vec3::new(x1, PITCH_TOP_M, pitch.y),
                Vec3::new(x0, PITCH_TOP_M, pitch.y),
            ],
            Vec3::Y,
        );
    }
}

/// A flat fan at height `y` from `centre` round the closed `ring`, facing up.
fn fan(b: &mut Builder, centre: Vec2, ring: &[Vec2], y: f32) {
    for k in 0..ring.len() {
        let (p, q) = (ring[k], ring[(k + 1) % ring.len()]);
        let tri = [at(centre, y), at(p, y), at(q, y)];
        let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
        if n.y >= 0.0 {
            b.add(&tri, &[[0, 1, 2]]);
        } else {
            b.add(&tri, &[[0, 2, 1]]);
        }
    }
}

/// The arena's front wall (the podium), facing in.
fn front_wall(m: &mut Model, style: Style, band: &Band, shape: &Shape, ruined: bool) {
    let colour = match style {
        _ if ruined => RUBBLE,
        Style::Amphitheatre | Style::Circus => STONE,
        _ => CONCRETE,
    };
    let b = m.part(colour);
    let top = if ruined {
        shape.front * 0.6
    } else {
        shape.front
    };
    for i in 0..band.spans() {
        let ((p, pb), (q, qb)) = band.pair(i);
        let inwards = -((pb - p) + (qb - q));
        quad(
            b,
            [at(p, -1.0), at(q, -1.0), at(q, top), at(p, top)],
            at(inwards, 0.0),
        );
    }
}

/// The seats from the front wall's top to `seat_top(i)` at the back: steps close up, a slope
/// further off, grass over a ruin's.
#[allow(clippy::too_many_arguments)]
fn seats(
    m: &mut Model,
    style: Style,
    band: &Band,
    shape: &Shape,
    seat_top: impl Fn(usize) -> f32,
    ruined: bool,
    seed: u32,
    lod: Lod,
) {
    let (tread, riser) = match style {
        _ if ruined => (RUIN_GRASS, RUBBLE),
        Style::Amphitheatre | Style::Circus => (SEAT_STONE, jitter(SEAT_STONE, 7, 18)),
        Style::Bowl => (CONCRETE, RISER),
        Style::Canopy | Style::Dome => (SEATS[(seed % SEATS.len() as u32) as usize], RISER),
    };
    let steps = match lod {
        _ if ruined => 1,
        Lod::Full => ((shape.height - shape.front) / 2.5).clamp(4.0, 14.0) as usize,
        Lod::Mid => 3,
        Lod::Far => 1,
    };
    let front = if ruined {
        shape.front * 0.6
    } else {
        shape.front
    };
    for i in 0..band.spans() {
        let ((p, pb), (q, qb)) = band.pair(i);
        let (tp, tq) = (seat_top(i), seat_top(i + 1));
        let inwards = at(-((pb - p) + (qb - q)), 0.0);
        let lerp = |a: Vec2, b: Vec2, s: f32| a + (b - a) * s;
        for k in 0..steps {
            let (s0, s1) = (k as f32 / steps as f32, (k + 1) as f32 / steps as f32);
            let (a0, a1) = (lerp(p, pb, s0), lerp(p, pb, s1));
            let (b0, b1) = (lerp(q, qb, s0), lerp(q, qb, s1));
            let (ya0, ya1) = (front + (tp - front) * s0, front + (tp - front) * s1);
            let (yb0, yb1) = (front + (tq - front) * s0, front + (tq - front) * s1);
            if steps == 1 {
                // One slope from front to back.
                quad(
                    m.part(tread),
                    [at(a0, ya0), at(b0, yb0), at(b1, yb1), at(a1, ya1)],
                    Vec3::Y + inwards.normalize_or_zero(),
                );
                continue;
            }
            // The riser up from the step below, then the tread back to the next riser.
            quad(
                m.part(riser),
                [at(a0, ya0), at(b0, yb0), at(b0, yb1), at(a0, ya1)],
                inwards,
            );
            quad(
                m.part(tread),
                [at(a0, ya1), at(b0, yb1), at(b1, yb1), at(a1, ya1)],
                Vec3::Y,
            );
        }
    }
    // A horseshoe's open ends: the seats' cross-section at the starting gates.
    if !band.closed {
        for (i, (p, pb)) in [
            (0, band.pairs[0]),
            (band.pairs.len() - 1, band.pairs[band.pairs.len() - 1]),
        ] {
            let out = at(Vec2::new(-1.0, 0.0), 0.0);
            let top = seat_top(i);
            quad(
                m.part(STONE),
                [at(p, 0.0), at(pb, 0.0), at(pb, top), at(p, front)],
                out,
            );
        }
    }
}

/// The outer wall: a slab `shape.wall` thick round the band's back, `heights[i]` tall, arcaded
/// in storeys (Roman), banded with concourse openings (the bowl), or clad (canopy, dome).
#[allow(clippy::too_many_arguments)]
fn outer_wall(
    m: &mut Model,
    style: Style,
    band: &Band,
    shape: &Shape,
    heights: &[f32],
    ruined: bool,
    seed: u32,
    lod: Lod,
) {
    let face = match style {
        Style::Amphitheatre | Style::Circus => STONE,
        Style::Bowl => CONCRETE,
        Style::Canopy | Style::Dome => CLADDING,
    };
    let storeys = if style.roman() {
        ((shape.height / 12.0).round() as usize).clamp(1, 4)
    } else {
        1
    };
    for i in 0..band.spans() {
        let ((_, pb), (_, qb)) = band.pair(i);
        let (dp, dq) = (
            (pb - band.pair(i).0.0).normalize_or_zero(),
            (qb - band.pair(i).1.0).normalize_or_zero(),
        );
        let (po, qo) = (pb + dp * shape.wall, qb + dq * shape.wall);
        let h = heights[i].min(heights[(i + 1) % heights.len()]);
        let out = at(dp + dq, 0.0);
        // The wall's back (facing the seats) above them, its top and its ends where a ruin
        // steps down.
        let wall = if ruined { RUBBLE } else { face };
        quad(
            m.part(wall),
            [at(pb, 0.0), at(qb, 0.0), at(qb, h), at(pb, h)],
            -out,
        );
        quad(
            m.part(wall),
            [at(pb, h), at(qb, h), at(qo, h), at(po, h)],
            Vec3::Y,
        );
        if ruined {
            let tangent = at(qb - pb, 0.0);
            quad(
                m.part(RUBBLE),
                [at(pb, 0.0), at(po, 0.0), at(po, h), at(pb, h)],
                -tangent,
            );
            quad(
                m.part(RUBBLE),
                [at(qb, 0.0), at(qo, 0.0), at(qo, h), at(qb, h)],
                tangent,
            );
        }
        // The face.
        let roman_bays = style.roman() && lod != Lod::Far;
        if roman_bays {
            arcade(m, po, qo, h, shape.height / storeys as f32, out);
        } else if style == Style::Bowl && lod != Lod::Far {
            // Concrete below and above a band of concourse openings.
            let (lo, hi) = (0.35 * h, 0.55 * h);
            let b = m.part(face);
            quad(b, [at(po, -1.0), at(qo, -1.0), at(qo, lo), at(po, lo)], out);
            quad(b, [at(po, hi), at(qo, hi), at(qo, h), at(po, h)], out);
            quad(
                m.part(VOID),
                [at(po, lo), at(qo, lo), at(qo, hi), at(po, hi)],
                out,
            );
        } else {
            let colour = if style.roman() {
                face
            } else {
                jitter(face, seed.wrapping_add(i as u32 % 2), 6)
            };
            quad(
                m.part(colour),
                [at(po, -1.0), at(qo, -1.0), at(qo, h), at(po, h)],
                out,
            );
        }
    }
}

/// One bay of an arcaded wall from `p` to `q`, `h` tall, in storeys `storey` tall: piers and the
/// spandrel over each arch in stone, the arch's opening in shadow, set back a metre with its
/// jambs. A storey cut short by a ruin's break is plain wall.
fn arcade(m: &mut Model, p: Vec2, q: Vec2, h: f32, storey: f32, out: Vec3) {
    let back = Vec2::new(out.x, out.z).normalize_or_zero() * -1.0;
    let along = q - p;
    let (j0, j1) = (p + along * 0.18, p + along * 0.82);
    let mut y = -1.0;
    let mut first = true;
    while y < h - 1e-3 {
        let top = if first { storey } else { y + storey }.min(h);
        let arch_top = if first { 0.0 } else { y } + 0.54 * (top - if first { 0.0 } else { y });
        let whole = top - if first { 0.0 } else { y } > 0.9 * storey;
        let stone = m.part(STONE);
        if whole {
            // Piers either side, spandrel above.
            quad(stone, [at(p, y), at(j0, y), at(j0, top), at(p, top)], out);
            quad(stone, [at(j1, y), at(q, y), at(q, top), at(j1, top)], out);
            // The opening springs from the jambs. Each wedge has a recessed soffit
            // and a matching dark backing so the arch reads from oblique approaches.
            let rise = (0.5 * j0.distance(j1)).min(0.32 * storey);
            let curve = |k: usize| {
                let t = std::f32::consts::PI * k as f32 / 6.;
                at(j0.lerp(j1, 0.5 - 0.5 * t.cos()), arch_top + rise * t.sin())
            };
            let depth = at(back, 0.);
            for k in 0..6 {
                let (u, v) = (curve(k), curve(k + 1));
                quad(m.part(STONE), [u, v, v.with_y(top), u.with_y(top)], out);
                quad(m.part(SEAT_STONE), [u, v, v + depth, u + depth], -Vec3::Y);
                let c = at((j0 + j1) * 0.5, arch_top) + depth;
                let mut tri = [c, u + depth, v + depth];
                if (tri[1] - c).cross(tri[2] - c).dot(out) < 0. {
                    tri.swap(1, 2);
                }
                m.part(VOID).add(&tri, &[[0, 1, 2]]);
            }
            let (r0, r1) = (j0 + back, j1 + back);
            quad(
                m.part(VOID),
                [at(r0, y), at(r1, y), at(r1, arch_top), at(r0, arch_top)],
                out,
            );
            let jamb = m.part(jitter(STONE, 3, 20));
            let tangent = at(along, 0.0);
            quad(
                jamb,
                [at(j0, y), at(r0, y), at(r0, arch_top), at(j0, arch_top)],
                tangent,
            );
            quad(
                jamb,
                [at(j1, y), at(r1, y), at(r1, arch_top), at(j1, arch_top)],
                -tangent,
            );
            // The sill an upper arch stands on, closing its recess from above.
            if !first {
                quad(jamb, [at(j0, y), at(j1, y), at(r1, y), at(r0, y)], Vec3::Y);
            }
        } else {
            quad(stone, [at(p, y), at(q, y), at(q, top), at(p, top)], out);
        }
        y = top;
        first = false;
    }
}

/// The bowl's covered main stand: a cantilevered roof over the seats of the `-z` side.
fn main_stand_roof(m: &mut Model, band: &Band, shape: &Shape, lod: Lod) {
    let n = band.pairs.len();
    // The side round t = 270° (the -z long side), a sixth of the loop.
    let (from, to) = (n * 2 / 3 + n / 24, n - n / 24 - n / 12);
    for i in from..to {
        let ((p, pb), (q, qb)) = band.pair(i);
        let (pf, qf) = (pb + (p - pb) * 0.75, qb + (q - qb) * 0.75);
        let (y_back, y_front) = (shape.height + 4.0, shape.height + 2.5);
        sheet(
            m.part(ROOF_UNDER),
            [
                at(pb, y_back),
                at(qb, y_back),
                at(qf, y_front),
                at(pf, y_front),
            ],
        );
        if lod == Lod::Full && i % 4 == 0 {
            m.part(STEEL)
                .prism(at(pb, shape.height), at(pf, y_front), 0.4);
        }
    }
}

/// Four floodlight towers at the bowl's corners.
fn floodlights(m: &mut Model, half: Vec2, shape: &Shape, lod: Lod) {
    if lod == Lod::Far {
        return;
    }
    let top = shape.height + 24.0;
    for k in 0..4 {
        let t = std::f32::consts::FRAC_PI_4 + std::f32::consts::FRAC_PI_2 * k as f32;
        let p = outline(t, half, shape.power) * 1.04;
        let b = m.part(STEEL);
        b.prism(at(p, 0.0), at(p, top), 0.9);
        b.cuboid(
            at(p * 0.99, top + 2.0),
            Vec3::new(7.0, 4.0, 1.2),
            Quat::from_rotation_y(-p.y.atan2(p.x) + std::f32::consts::FRAC_PI_2),
        );
    }
}

/// A ring roof over the stands, open over the pitch.
fn ring_roof(m: &mut Model, band: &Band, shape: &Shape, lod: Lod) {
    for i in 0..band.spans() {
        let ((p, pb), (q, qb)) = band.pair(i);
        let (po, qo) = (
            pb + (pb - p).normalize_or_zero() * (shape.wall + 1.0),
            qb + (qb - q).normalize_or_zero() * (shape.wall + 1.0),
        );
        let (pf, qf) = (p + (pb - p) * 0.08, q + (qb - q) * 0.08);
        let (y_out, y_in) = (shape.height + 6.0, shape.height + 2.0);
        quad(
            m.part(ROOF),
            [at(po, y_out), at(qo, y_out), at(qf, y_in), at(pf, y_in)],
            Vec3::Y,
        );
        // The underside a little below, so the two faces never fight for the same depth.
        let under = |p: Vec2, y: f32| at(p, y - 0.3);
        quad(
            m.part(ROOF_UNDER),
            [
                under(po, y_out),
                under(qo, y_out),
                under(qf, y_in),
                under(pf, y_in),
            ],
            -Vec3::Y,
        );
        // The fascia round the opening.
        let inwards = at(-((pb - p) + (qb - q)), 0.0);
        quad(
            m.part(STEEL),
            [
                at(pf, y_in - 2.0),
                at(qf, y_in - 2.0),
                at(qf, y_in),
                at(pf, y_in),
            ],
            inwards,
        );
        if lod == Lod::Full && i % 4 == 0 {
            m.part(STEEL)
                .prism(at(pb, shape.height), at(pf, y_in - 1.0), 0.35);
        }
    }
}

/// A shallow dome over the whole.
fn dome(m: &mut Model, half: Vec2, shape: &Shape, top: f32, lod: Lod) {
    let n = segments(lod);
    let rings = match lod {
        Lod::Full => 6,
        Lod::Mid => 4,
        Lod::Far => 2,
    };
    let base = shape.height + 3.0;
    let rise = top - base;
    let point = |k: usize, r: usize| {
        let t = std::f32::consts::TAU * k as f32 / n as f32;
        let s = 1.0 - r as f32 / rings as f32;
        let y = base + rise * (1.0 - s * s).sqrt();
        at(outline(t, half * 1.005 * s, shape.power), y)
    };
    for k in 0..n {
        let colour = if k % 2 == 0 { ROOF } else { jitter(ROOF, 5, 8) };
        let b = m.part(colour);
        for r in 0..rings {
            let a = [
                point(k, r),
                point(k + 1, r),
                point(k + 1, r + 1),
                point(k, r + 1),
            ];
            if r + 1 == rings {
                let tri = [a[0], a[1], a[2]];
                let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
                if n.y >= 0.0 {
                    b.add(&tri, &[[0, 1, 2]]);
                } else {
                    b.add(&tri, &[[0, 2, 1]]);
                }
            } else {
                quad(
                    b,
                    a,
                    Vec3::Y + (a[0] - Vec3::new(0.0, base, 0.0)).with_y(0.0) * 0.01,
                );
            }
        }
    }
    // The ring beam under the dome's edge.
    let b = m.part(STEEL);
    for k in 0..n {
        let (p, q) = (point(k, 0), point(k + 1, 0));
        let out = (p + q).with_y(0.0);
        quad(
            b,
            [p.with_y(shape.height), q.with_y(shape.height), q, p],
            out,
        );
    }
}

/// The circus's spina down the middle of the track: a long low barrier, the turning posts
/// (metae) at its ends and an obelisk at its centre.
fn spina(m: &mut Model, half: Vec2, shape: &Shape, lod: Lod) {
    let len = 2.0 * half.x;
    let (x0, x1) = (-0.36 * len, 0.26 * len);
    let width = (0.06 * 2.0 * half.y).max(3.0);
    m.part(STONE).cuboid(
        Vec3::new((x0 + x1) / 2.0, 0.9, 0.0),
        Vec3::new(x1 - x0, 1.8, width),
        Quat::IDENTITY,
    );
    if lod == Lod::Far {
        return;
    }
    let b = m.part(jitter(STONE, 9, 16));
    for x in [x0, x1] {
        for dz in [-0.25, 0.0, 0.25] {
            b.prism(
                Vec3::new(x, 1.8, dz * width),
                Vec3::new(x, 1.8 + 0.35 * shape.height, dz * width),
                0.7,
            );
        }
    }
    // The obelisk.
    m.part([150, 110, 96]).prism(
        Vec3::new((x0 + x1) / 2.0, 1.8, 0.0),
        Vec3::new((x0 + x1) / 2.0, 1.8 + (0.04 * len).clamp(8.0, 24.0), 0.0),
        1.2,
    );
    // The starting gates across the near end.
    let gate_x = -half.x + (0.06 * len).clamp(12.0, 30.0) / 2.0;
    let gates = m.part(STONE);
    gates.cuboid(
        Vec3::new(gate_x, 0.25 * shape.height, 0.0),
        Vec3::new(
            (0.06 * len).clamp(12.0, 30.0),
            0.5 * shape.height,
            2.0 * half.y,
        ),
        Quat::IDENTITY,
    );
    let dark = m.part(VOID);
    let bays = 12;
    let face_x = -half.x + (0.06 * len).clamp(12.0, 30.0) + 0.05;
    for k in 0..bays {
        let z = -half.y * 0.66 + 1.32 * half.y * (k as f32 + 0.5) / bays as f32;
        dark.cuboid(
            Vec3::new(face_x, 0.15 * shape.height, z),
            Vec3::new(0.1, 0.3 * shape.height, 1.32 * half.y / bays as f32 * 0.6),
            Quat::IDENTITY,
        );
    }
}

/// Boxes round the band in a dozen stretches (each the box round its stretch of seats and
/// wall), and over the whole for a dome; the circus's spina and gates.
fn colliders(
    m: &mut Model,
    style: Style,
    band: &Band,
    shape: &Shape,
    heights: &[f32],
    half: Vec2,
    dome_top: f32,
) {
    let stretches = 12usize;
    let spans = band.spans();
    for s in 0..stretches {
        let (i0, i1) = (s * spans / stretches, (s + 1) * spans / stretches);
        if i1 <= i0 {
            continue;
        }
        let mut lo = Vec2::splat(f32::MAX);
        let mut hi = Vec2::splat(f32::MIN);
        let mut h: f32 = 0.0;
        for i in i0..=i1.min(band.pairs.len() - 1 + usize::from(band.closed)) {
            let (p, pb) = band.pairs[i % band.pairs.len()];
            let po = pb + (pb - p).normalize_or_zero() * shape.wall;
            for v in [p, po] {
                lo = lo.min(v);
                hi = hi.max(v);
            }
            h = h.max(heights[i % heights.len()]);
        }
        let size = hi - lo;
        let centre = (lo + hi) / 2.0;
        m.collide(
            Vec3::new(centre.x, h / 2.0, centre.y),
            Vec3::new(size.x, h, size.y),
        );
    }
    match style {
        Style::Dome => {
            m.collide(
                Vec3::new(0.0, dome_top / 2.0, 0.0),
                Vec3::new(2.0 * half.x, dome_top, 2.0 * half.y),
            );
        }
        Style::Circus => {
            let len = 2.0 * half.x;
            let (x0, x1) = (-0.36 * len, 0.26 * len);
            m.collide(
                Vec3::new((x0 + x1) / 2.0, 0.9, 0.0),
                Vec3::new(x1 - x0, 1.8, (0.06 * 2.0 * half.y).max(3.0)),
            );
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn params(style: &str, l: f64, w: f64, state: &str) -> StadiumParams {
        serde_json::from_value(
            json!({"style": style, "length_m": l, "width_m": w, "state": state, "seed": 7}),
        )
        .unwrap()
    }

    #[test]
    fn skydome_opens_beside_the_cn_tower_with_its_surveyed_roof() {
        use timefly_core::deep_time::YearsBp;
        use timefly_core::landmarks::{standing_at, table::shipped};

        let site = shipped()
            .entries
            .iter()
            .find(|e| e.id == "toronto-skydome")
            .unwrap();
        assert_eq!(site.part_of.as_deref(), Some("cn-tower"));
        assert!(standing_at(site, YearsBp::of_year(1988)).is_none());
        let stage = standing_at(site, YearsBp::of_year(1989)).unwrap();
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = match &stage.params {
                timefly_core::landmarks::params::Params::Stadium(p) => stadium(p, lod),
                other => panic!("unexpected params: {other:?}"),
            }
            .unwrap();
            let [length, width] = site.footprint.rect;
            for p in m.triangles().flatten() {
                assert!(
                    f64::from(p.x.abs()) <= length / 2. && f64::from(p.z.abs()) <= width / 2.,
                    "{lod:?} {p}"
                );
            }
            let top = m.triangles().flatten().map(|p| p.y).fold(0.0, f32::max);
            // The mapped outline rounds off the generic dome's 131 m corners.
            let radius = m
                .triangles()
                .flatten()
                .map(|p| p.x.hypot(p.z))
                .fold(0.0, f32::max);
            let hit = m
                .colliders
                .iter()
                .map(|c| c.centre.y + c.half.y)
                .fold(0.0, f32::max);
            assert!((top - 86.0).abs() < 0.01);
            assert!((hit - top).abs() < 0.01);
            assert!((119.5..122.0).contains(&radius), "{lod:?} {radius}");
        }
    }

    #[test]
    fn every_style_builds_at_every_tier_within_its_footprint() {
        for (style, l, w) in [
            ("amphitheatre", 189.0, 156.0),
            ("circus", 403.0, 97.0),
            ("bowl", 230.0, 190.0),
            ("canopy", 240.0, 200.0),
            ("dome", 250.0, 210.0),
        ] {
            for state in ["standing", "ruined"] {
                for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                    let m = stadium(&params(style, l, w, state), lod).expect(style);
                    let tris: Vec<_> = m.triangles().collect();
                    assert!(!tris.is_empty(), "{style} {state} {lod:?}");
                    // Floodlights and the roof's edge may lean a few metres out; nothing more.
                    for p in tris.iter().flatten() {
                        assert!(p.x.abs() <= l as f32 / 2.0 + 8.0, "{style} {p}");
                        assert!(p.z.abs() <= w as f32 / 2.0 + 8.0, "{style} {p}");
                        assert!(p.y >= -1.01 && p.y < 120.0, "{style} {p}");
                        assert!(p.is_finite());
                    }
                    assert!(!m.colliders.is_empty());
                }
            }
        }
    }

    #[test]
    fn closer_tiers_carry_more_detail() {
        let p = params("amphitheatre", 189.0, 156.0, "standing");
        let count = |lod| stadium(&p, lod).unwrap().triangles().count();
        assert!(count(Lod::Full) > count(Lod::Mid));
        assert!(count(Lod::Mid) > count(Lod::Far));
        // A stadium's whole model stays a small draw.
        assert!(count(Lod::Full) < 40_000, "{}", count(Lod::Full));
    }

    #[test]
    fn a_ruin_stands_lower_than_the_standing_wall() {
        let top = |state| {
            stadium(&params("amphitheatre", 132.0, 107.0, state), Lod::Mid)
                .unwrap()
                .triangles()
                .flatten()
                .map(|p| p.y)
                .fold(0.0f32, f32::max)
        };
        assert!(top("ruined") < top("standing"));
        // The Arles-sized wall stands about 25 m.
        assert!(
            (20.0..30.0).contains(&top("standing")),
            "{}",
            top("standing")
        );
    }

    #[test]
    fn unknown_styles_and_missing_sizes_do_not_parse() {
        let parses = |v: serde_json::Value| serde_json::from_value::<StadiumParams>(v).is_ok();
        assert!(!parses(json!({
            "style": "velodrome", "length_m": 200.0, "width_m": 100.0, "state": "standing"
        })));
        assert!(!parses(
            json!({"style": "bowl", "length_m": 200.0, "state": "standing"})
        ));
        assert!(parses(json!({
            "style": "bowl", "length_m": 200.0, "width_m": 160.0, "state": "standing"
        })));
    }

    #[test]
    fn every_catalog_ground_has_a_plan_and_builds_at_each_range() {
        use timefly_core::landmarks::stadiums;
        let rows = stadiums::parse(stadiums::shipped_text()).unwrap();
        for row in rows {
            let id = &row.id;
            let entry = stadiums::entry(&row);
            assert_eq!(
                crate::models::typed!(entry.stages[0].params, Stadium).venue,
                *id
            );
            assert_eq!(plans::original(id).is_some(), row.refit.is_some(), "{id}");
            assert_eq!(plans::ancient(id).is_some(), row.style.ancient(), "{id}");
            assert_ne!(plans::modern(id).is_some(), row.style.ancient(), "{id}");
            for stage in entry
                .stages
                .iter()
                .filter(|s| crate::models::typed!(s.params, Stadium).state != StadiumState::Gone)
            {
                let mut previous = usize::MAX;
                for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                    let m = match &stage.params {
                        timefly_core::landmarks::params::Params::Stadium(p) => stadium(p, lod),
                        other => panic!("unexpected params: {other:?}"),
                    }
                    .unwrap();
                    assert!(!m.colliders.is_empty(), "{id}");
                    assert!(
                        m.colliders.iter().all(|c| c.centre.is_finite()
                            && c.half.is_finite()
                            && c.half.min_element() > 0.),
                        "{id} {lod:?}"
                    );
                    let mut count = 0;
                    for tri in m.triangles() {
                        count += 1;
                        for p in tri {
                            assert!(
                                p.is_finite()
                                    && p.x.abs() <= row.rect[0] as f32 * 0.5 + 8.
                                    && p.z.abs() <= row.rect[1] as f32 * 0.5 + 8.
                                    && (-1.1..140.).contains(&p.y),
                                "{id} {lod:?} {p}"
                            );
                        }
                    }
                    assert!(
                        count > 0 && count < previous && count < 40_000,
                        "{id} {lod:?} {count}"
                    );
                    previous = count;
                }
            }
        }
    }

    #[test]
    fn open_fields_allow_a_vertical_approach_but_closed_roofs_block_it() {
        use timefly_core::landmarks::stadiums;
        let rows = stadiums::parse(stadiums::shipped_text()).unwrap();
        for (id, closed) in [
            ("wembley-stadium", false),
            ("beijing-national-stadium", false),
            ("wrigley-field", false),
            ("tokyo-dome", true),
            ("mercedes-benz-stadium", true),
        ] {
            let entry = stadiums::entry(rows.iter().find(|r| r.id == id).unwrap());
            for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                let model = stadium(
                    crate::models::typed!(entry.stages.last().unwrap().params, Stadium),
                    lod,
                )
                .unwrap();
                let blocked = model
                    .colliders
                    .iter()
                    .any(|c| c.centre.x.abs() <= c.half.x && c.centre.z.abs() <= c.half.z);
                assert_eq!(blocked, closed, "{id} {lod:?}");
                if id == "wembley-stadium" {
                    let peak = model.triangles().flatten().map(|p| p.y).fold(0., f32::max);
                    assert!((132.0..137.0).contains(&peak));
                }
            }
        }
    }
}
