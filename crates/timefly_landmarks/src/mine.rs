//! A mine: halls and tunnels hollowed out of the rock. Each [`Hall`] is a box whose floor and
//! roof may slope along `x`; from one list of them come the rock's face (a carved surface,
//! [`super::sculpt`], so that halls run into each other with no seams to match), the walls the fly
//! bounces off, and the rooms that hold it over their floors
//! ([`timefly_core::flight::underground`]).

use std::ops::Range;

use bevy_math::DVec3;

use timefly_core::flight::underground::Room;

use crate::prelude::*;

use super::models::Model;
use super::sculpt::{egg, surface};

/// How thick (m) the boxes behind a hall's faces are.
const THICK_M: f32 = 1.0;
/// The most (m) the hewn rock stands back from a hall's plan. It never stands forward of it,
/// where the fly is stopped.
const HEWN_M: f32 = 0.35;
/// The size (m) of the carved surface's cells, and of the slabs along `x` it is carved in.
const CELL_M: f32 = 1.0;
const SLAB_M: f32 = 16.0;
/// The longest (m) boxes over a sloping roof, and the most each lies under the one before.
const STEP_M: f32 = 5.5;
const DROP_M: f32 = 0.7;
/// An end wall lower than this (m) is left out: the step between two boxes of a sloping roof,
/// which the lower box's own side closes.
const SLIVER_M: f32 = DROP_M + 0.05;

/// How a hall is roofed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Roof {
    Flat,
    /// A round room with a dome, springing at this height (m) over its floor.
    Dome(f32),
    /// Flat, over a floor of still water that shows it upside down. What a mirror shows is a hall
    /// of the same shape under the floor.
    Mirrored,
}

/// One hall: a box from `lo` to `hi`, its floor at `lo.y` and its roof at `hi.y` where `x` is
/// `lo.x`, both falling `fall` metres for each metre along `x`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Hall {
    pub lo: Vec3,
    pub hi: Vec3,
    pub fall: f32,
    pub roof: Roof,
}

impl Hall {
    /// A level hall over `x` by `z`, its floor at `floor` and `height` high.
    pub const fn level(x: [f32; 2], z: [f32; 2], floor: f32, height: f32) -> Self {
        Self {
            lo: Vec3::new(x[0], floor, z[0]),
            hi: Vec3::new(x[1], floor + height, z[1]),
            fall: 0.0,
            roof: Roof::Flat,
        }
    }

    fn height(&self) -> f32 {
        self.hi.y - self.lo.y
    }

    /// The floor's height (m) at `x`.
    pub fn floor(&self, x: f32) -> f32 {
        self.lo.y - self.fall * (x - self.lo.x)
    }

    /// The hall's middle in the ground plane.
    fn centre(&self) -> Vec2 {
        0.5 * (self.lo.xz() + self.hi.xz())
    }

    /// What a mirror on the floor shows at `p`, or `p`.
    fn unmirrored(&self, p: Vec3) -> Vec3 {
        let floor = self.floor(p.x);
        if self.roof == Roof::Mirrored && p.y < floor {
            return p.with_y(2.0 * floor - p.y);
        }
        p
    }

    /// The distance (m) of `p` out of the hall: below 0 inside it.
    fn distance(&self, p: Vec3) -> f32 {
        let up = self.unmirrored(p).y - self.floor(p.x);
        if let Roof::Dome(spring) = self.roof {
            let flat = p.xz() - self.centre();
            let r = 0.5 * (self.hi.x - self.lo.x);
            let radii = Vec3::new(r, self.height() - spring, r);
            return if up > spring {
                egg(Vec3::new(flat.x, up - spring, flat.y), Vec3::ZERO, radii)
            } else {
                (flat.length() - r).max(-up)
            };
        }
        let past = |lo: f32, hi: f32, v: f32| (lo - v).max(v - hi);
        let y = if self.roof == Roof::Mirrored {
            up - self.height()
        } else {
            past(0.0, self.height(), up)
        };
        let d = Vec3::new(
            past(self.lo.x, self.hi.x, p.x),
            y,
            past(self.lo.z, self.hi.z, p.z),
        );
        d.max(Vec3::ZERO).length() + d.max_element().min(0.0)
    }

    fn room(&self) -> Room {
        let z = f64::from(self.centre().y);
        let end = |x: f32| DVec3::new(f64::from(x), f64::from(self.floor(x)), z);
        Room {
            ends: [end(self.lo.x), end(self.hi.x)],
            half_width_m: 0.5 * f64::from(self.hi.z - self.lo.z),
            height_m: f64::from(self.height()),
        }
    }

    /// Its level boxes, end to end along `x`: one, unless it slopes.
    fn steps(&self) -> Vec<Hall> {
        if self.fall == 0.0 {
            return vec![*self];
        }
        let length = self.hi.x - self.lo.x;
        let drop = (self.fall * length).abs();
        let n = (length / STEP_M).max(drop / DROP_M).ceil() as usize;
        let at = |i: usize| self.lo.x + length * i as f32 / n as f32;
        (0..n)
            .map(|i| {
                let mid = 0.5 * (at(i) + at(i + 1));
                let foot = self.floor(mid);
                let mut step = *self;
                step.fall = 0.0;
                step.lo = Vec3::new(at(i), foot, self.lo.z);
                step.hi = Vec3::new(at(i + 1), foot + self.height(), self.hi.z);
                step
            })
            .collect()
    }
}

/// Smooth noise over space, -1 to 1, from a lattice of hashed values `1 / f` apart.
pub(super) fn noise(p: Vec3) -> f32 {
    let cell = p.floor();
    let t = p - cell;
    let t = t * t * (3.0 - 2.0 * t);
    let at = |dx: i32, dy: i32, dz: i32| {
        let c = cell.as_ivec3() + IVec3::new(dx, dy, dz);
        let mut h = (c.x as u32).wrapping_mul(0x8DA6_B343)
            ^ (c.y as u32).wrapping_mul(0xD816_3841)
            ^ (c.z as u32).wrapping_mul(0xCB1A_B31F);
        h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
        h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
        ((h ^ (h >> 15)) & 0xFFFF) as f32 / 32_767.5 - 1.0
    };
    let along_x = |dy, dz| at(0, dy, dz) + (at(1, dy, dz) - at(0, dy, dz)) * t.x;
    let along_y = |dz| along_x(0, dz) + (along_x(1, dz) - along_x(0, dz)) * t.y;
    along_y(0) + (along_y(1) - along_y(0)) * t.z
}

/// The mine's halls, and the open air before its mouth where the fly goes in: level with the
/// ground, and never behind a wall.
pub(super) struct Mine {
    pub halls: Vec<Hall>,
    pub porch: Hall,
}

impl Mine {
    /// How far (m) `p` lies inside the rock: below 0 in the rock, above it in a hall. The faces
    /// are hewn, but for the floors.
    fn rock(near: &[&Hall], p: Vec3) -> f32 {
        let hall = near
            .iter()
            .min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)));
        let Some(hall) = hall else {
            return -f32::INFINITY;
        };
        let p = hall.unmirrored(p);
        let up = p.y - hall.floor(p.x);
        let rough = ((up - 0.2) / 1.0).clamp(0.0, 1.0);
        let hewn = 0.5 + 0.3 * noise(p * 0.31) + 0.2 * noise(p * 0.93);
        HEWN_M * rough * hewn.clamp(0.0, 1.0) - hall.distance(p)
    }

    /// The faces of the rock from `from_x` on (a whole number), in pieces: `tone` picks the colour
    /// at a point from the way its triangle faces. A triangle is cut where its beds meet.
    pub fn carve(&self, m: &mut Model, from_x: f32, tone: impl Fn(Vec3, Vec3) -> [u8; 3]) {
        let end = self.halls.iter().map(|h| h.hi.x).fold(from_x, f32::max) + 2.0;
        let slabs = ((end - from_x) / SLAB_M).ceil() as usize;
        let mut faces: Vec<([u8; 3], Vec<[Vec3; 3]>)> = Vec::new();
        for i in 0..slabs {
            // One cell over its own cells at each end, where it meets its neighbours'.
            let x0 = from_x + SLAB_M * i as f32 - CELL_M;
            let x1 = x0 + SLAB_M + CELL_M;
            let near: Vec<&Hall> = self
                .halls
                .iter()
                .filter(|h| h.lo.x < x1 + 3.0 && h.hi.x > x0 - 3.0)
                .collect();
            for z in clusters(&near) {
                let near: Vec<&Hall> = near
                    .iter()
                    .copied()
                    .filter(|h| h.lo.z >= z.start && h.hi.z <= z.end)
                    .collect();
                let [low, high] = heights(&near, [x0, x1]);
                let lo = Vec3::new(x0, low, z.start).floor() - Vec3::new(0.0, 2.0, 2.0);
                let hi = Vec3::new(x1, high, z.end).ceil() + Vec3::new(0.0, 2.0, 2.0);
                let skin = surface(|p| Self::rock(&near, p), lo, hi, CELL_M);
                for t in &skin.triangles {
                    let tri = t.map(|k| skin.points[k]);
                    let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
                    if n.length_squared() < 1e-8 {
                        continue;
                    }
                    let n = n.normalize();
                    for (colour, tri) in beds(tri, |p| tone(p, n)) {
                        match faces.iter_mut().find(|(c, _)| *c == colour) {
                            Some((_, all)) => all.push(tri),
                            None => faces.push((colour, vec![tri])),
                        }
                    }
                }
            }
        }
        for (colour, all) in faces {
            let part = m.smooth_part(colour);
            for tri in all {
                part.add(&tri, &[[0, 1, 2]]);
            }
        }
    }

    /// The boxes behind the faces, open where one hall runs into another, and the rooms.
    pub fn collide(&self, m: &mut Model) {
        let steps: Vec<Hall> = self.halls.iter().flat_map(Hall::steps).collect();
        for (i, hall) in steps.iter().enumerate() {
            let others = steps
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .map(|(_, h)| h)
                .chain([&self.porch]);
            for axis in 0..3 {
                for (up, plane) in [(false, hall.lo[axis]), (true, hall.hi[axis])] {
                    // The rooms hold the fly over their floors.
                    if axis == 1 && !up {
                        continue;
                    }
                    let face = Face {
                        axis,
                        plane,
                        up,
                        rect: flat(axis, hall),
                    };
                    face.collide(m, others.clone());
                }
            }
            if let Roof::Dome(spring) = hall.roof {
                round_off(m, hall, spring);
            }
        }
        m.rooms
            .extend(self.halls.iter().chain([&self.porch]).map(Hall::room));
    }
}

/// The triangle, cut in three where one corner lies in another bed than the other two. One whose
/// corners lie in three beds takes the colour of the middle of its longest side.
fn beds(tri: [Vec3; 3], tone: impl Fn(Vec3) -> [u8; 3]) -> Vec<([u8; 3], [Vec3; 3])> {
    let tones = tri.map(&tone);
    let Some(odd) = (0..3).find(|&i| tones[(i + 1) % 3] == tones[(i + 2) % 3]) else {
        return vec![(tone(longest_side(&tri)), tri)];
    };
    let [a, b, c] = [0, 1, 2].map(|k| tri[(odd + k) % 3]);
    let (own, rest) = (tones[odd], tones[(odd + 1) % 3]);
    if own == rest {
        return vec![(own, tri)];
    }
    let (ab, ac) = (seam(a, b, own, &tone), seam(a, c, own, &tone));
    vec![(own, [a, ab, ac]), (rest, [ab, b, c]), (rest, [ab, c, ac])]
}

/// Where the bed of colour `own` at `a` ends on the way to `b`.
fn seam(a: Vec3, b: Vec3, own: [u8; 3], tone: impl Fn(Vec3) -> [u8; 3]) -> Vec3 {
    let (mut near, mut far) = (0.0, 1.0);
    for _ in 0..6 {
        let mid = 0.5 * (near + far);
        if tone(a.lerp(b, mid)) == own {
            near = mid;
        } else {
            far = mid;
        }
    }
    a.lerp(b, 0.5 * (near + far))
}

/// The middle of a triangle's longest side, which the two halves of a cell share.
fn longest_side(tri: &[Vec3; 3]) -> Vec3 {
    let side = |k: usize| (tri[k], tri[(k + 1) % 3]);
    let long = |(a, b): (Vec3, Vec3)| a.distance_squared(b);
    let (a, b) = (0..3)
        .map(side)
        .max_by(|s, t| long(*s).total_cmp(&long(*t)))
        .expect("three sides");
    0.5 * (a + b)
}

/// The stretches of `z` that hold `halls` with rock between them.
fn clusters(halls: &[&Hall]) -> Vec<Range<f32>> {
    let mut spans: Vec<_> = halls.iter().map(|h| h.lo.z..h.hi.z).collect();
    spans.sort_by(|a, b| a.start.total_cmp(&b.start));
    let mut out: Vec<Range<f32>> = Vec::new();
    for s in spans {
        match out.last_mut() {
            Some(last) if s.start <= last.end + 5.0 => last.end = last.end.max(s.end),
            _ => out.push(s),
        }
    }
    out
}

/// The lowest floor and highest roof (m) of `halls` over `x`, a mirror's depth among the floors.
fn heights(halls: &[&Hall], x: [f32; 2]) -> [f32; 2] {
    let (mut low, mut high) = (f32::INFINITY, f32::NEG_INFINITY);
    for h in halls {
        for x in x.map(|x| x.clamp(h.lo.x, h.hi.x)) {
            let floor = h.floor(x);
            let depth = if h.roof == Roof::Mirrored {
                h.height()
            } else {
                0.0
            };
            low = low.min(floor - depth);
            high = high.max(floor + h.height());
        }
    }
    [low, high]
}

/// A rectangle `[a0, a1, b0, b1]` in the two axes across `axis`.
type Rect = [f32; 4];

/// The two axes across `axis`.
const fn across(axis: usize) -> [usize; 2] {
    match axis {
        0 => [1, 2],
        1 => [0, 2],
        _ => [0, 1],
    }
}

/// `hall` seen along `axis`.
fn flat(axis: usize, hall: &Hall) -> Rect {
    let [a, b] = across(axis);
    [hall.lo[a], hall.hi[a], hall.lo[b], hall.hi[b]]
}

/// One side of a hall.
struct Face {
    axis: usize,
    plane: f32,
    /// Whether the rock lies toward the axis's higher end.
    up: bool,
    rect: Rect,
}

impl Face {
    /// The boxes behind it, but where one of `others` crosses it.
    fn collide<'a>(&self, m: &mut Model, others: impl Iterator<Item = &'a Hall>) {
        let axis = self.axis;
        let through = others.filter(|h| {
            let (near, far) = if self.up {
                (self.plane - h.lo[axis], h.hi[axis] - self.plane)
            } else {
                (h.hi[axis] - self.plane, self.plane - h.lo[axis])
            };
            near > -0.01 && far > 0.01
        });
        let mut left = vec![self.rect];
        for hole in through.map(|h| flat(axis, h)) {
            left = left.into_iter().flat_map(|r| cut(r, hole)).collect();
        }
        let out = if self.up { THICK_M } else { -THICK_M };
        let [a, b] = across(axis);
        for [a0, a1, b0, b1] in left {
            if axis == 0 && a1 - a0 < SLIVER_M {
                continue;
            }
            let mut centre = Vec3::ZERO;
            let mut size = Vec3::ZERO;
            (centre[axis], size[axis]) = (self.plane + 0.5 * out, THICK_M);
            (centre[a], size[a]) = (0.5 * (a0 + a1), a1 - a0);
            (centre[b], size[b]) = (0.5 * (b0 + b1), b1 - b0);
            m.collide(centre, size);
        }
    }
}

/// What is left of `r` with `hole` cut out of it.
fn cut(r: Rect, hole: Rect) -> Vec<Rect> {
    let [a0, a1, b0, b1] = r;
    let (h0, h1) = (hole[0].max(a0), hole[1].min(a1));
    let (k0, k1) = (hole[2].max(b0), hole[3].min(b1));
    if h1 - h0 < 0.01 || k1 - k0 < 0.01 {
        return vec![r];
    }
    [
        [a0, a1, b0, k0],
        [a0, a1, k1, b1],
        [a0, h0, k0, k1],
        [h1, a1, k0, k1],
    ]
    .into_iter()
    .filter(|p| p[1] - p[0] > 0.01 && p[3] - p[2] > 0.01)
    .collect()
}

/// The corners of a domed hall's box, and the rock between its dome and the box's roof. Below the
/// dome's spring only the corners are closed: tunnels come in between them.
fn round_off(m: &mut Model, hall: &Hall, spring: f32) {
    let c = hall.centre();
    let r = 0.5 * (hall.hi.x - hall.lo.x);
    let floor = hall.lo.y;
    let mut ring = |y: [f32; 2], r: f32, sides: usize, half: f32| {
        for k in 0..sides {
            let turn = std::f32::consts::TAU * (k as f32 + 0.5) / sides as f32;
            let at = c + Vec2::from_angle(turn) * (r + 0.5 * THICK_M);
            m.colliders.push(super::models::Collider {
                yaw: -turn,
                centre: Vec3::new(at.x, floor + 0.5 * (y[0] + y[1]), at.y),
                half: Vec3::new(0.5 * THICK_M, 0.5 * (y[1] - y[0]), half),
            });
        }
    };
    ring([0.0, spring], r, 4, 0.11 * r);
    let rise = hall.height() - spring;
    const RINGS: usize = 4;
    for i in 0..RINGS {
        let [t0, t1] = [i, i + 1].map(|i| i as f32 / RINGS as f32);
        let mid = 0.5 * (t0 + t1);
        let r = r * (1.0 - mid * mid).sqrt();
        ring(
            [spring + rise * t0, spring + rise * t1],
            r,
            8,
            (r + THICK_M) * (std::f32::consts::PI / 8.0).tan(),
        );
    }
}
