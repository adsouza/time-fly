//! A mine: halls and tunnels hollowed out of the rock. Each [`Hall`] is a box whose floor and
//! roof may slope along `x`; from one list of them come the rock's face (a carved surface,
//! [`super::sculpt`], so that halls run into each other with no seams to match), the walls the fly
//! bounces off, and the rooms that hold it over their floors
//! ([`timefly_core::flight::underground`]).

use std::collections::HashSet;
use std::ops::Range;

use bevy_math::DVec3;

use timefly_core::flight::underground::Room;

use crate::prelude::*;

use super::geometry::Builder;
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
/// A slab with a hall this high and wide (m) in it is carved in cells twice the size.
const GREAT_M: f32 = 30.0;
/// The tallest (m) boxes that stand in for a dome or for leaning walls.
const BAND_M: f32 = 4.0;
/// The widest (m) half opening of a tunnel into the foot of a round room.
const OPENING_M: f32 = 3.5;
/// The longest (m) boxes over a sloping roof, and the most each lies under the one before.
const STEP_M: f32 = 5.5;
const DROP_M: f32 = 0.7;
/// An end wall lower than this (m) is left out: the step between two boxes of a sloping roof,
/// which the lower box's own side closes.
const SLIVER_M: f32 = DROP_M + 0.05;

/// A bed that passes this near a corner of the rock's face ends there.
const TOUCH: f32 = 1e-3;

/// How a hall is roofed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Roof {
    Flat,
    /// A round room with a dome, springing at this height (m) over its floor.
    Dome(f32),
    /// As [`Roof::Dome`], over a floor of still water.
    Bell(f32),
    /// Side walls that lean in over the floor, to this half width (m) at the roof.
    Leaning(f32),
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

    /// Whether still water lies on the floor.
    pub fn mirrored(&self) -> bool {
        matches!(self.roof, Roof::Mirrored | Roof::Bell(_))
    }

    /// Where a round room's dome springs (m over its floor).
    pub fn spring(&self) -> Option<f32> {
        match self.roof {
            Roof::Dome(spring) | Roof::Bell(spring) => Some(spring),
            _ => None,
        }
    }

    /// What a mirror on the floor shows at `p`, or `p`.
    fn unmirrored(&self, p: Vec3) -> Vec3 {
        let floor = self.floor(p.x);
        if self.mirrored() && p.y < floor {
            return p.with_y(2.0 * floor - p.y);
        }
        p
    }

    /// The size (m) of the cells its walls ask for.
    fn cell(&self) -> f32 {
        let great = self.height().min(self.hi.z - self.lo.z) >= GREAT_M;
        if great { 2.0 * CELL_M } else { CELL_M }
    }

    /// The distance (m) of `p` out of the hall: below 0 inside it.
    fn distance(&self, p: Vec3) -> f32 {
        let up = self.unmirrored(p).y - self.floor(p.x);
        if let Some(spring) = self.spring() {
            let flat = p.xz() - self.centre();
            let r = 0.5 * (self.hi.x - self.lo.x);
            let radii = Vec3::new(r, self.height() - spring, r);
            return if up > spring {
                egg(Vec3::new(flat.x, up - spring, flat.y), Vec3::ZERO, radii)
            } else if self.mirrored() {
                flat.length() - r
            } else {
                (flat.length() - r).max(-up)
            };
        }
        let past = |lo: f32, hi: f32, v: f32| (lo - v).max(v - hi);
        let y = if self.mirrored() {
            up - self.height()
        } else {
            past(0.0, self.height(), up)
        };
        let half = 0.5 * (self.hi.z - self.lo.z);
        let z = if let Roof::Leaning(top) = self.roof {
            // The distance to a leaning wall is measured square to it.
            let lean = (half - top) / self.height();
            let out = (p.z - self.centre().y).abs() - (half - lean * up.clamp(0.0, self.height()));
            out / (1.0 + lean * lean).sqrt()
        } else {
            past(self.lo.z, self.hi.z, p.z)
        };
        let d = Vec3::new(past(self.lo.x, self.hi.x, p.x), y, z);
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

    /// The height (m over its floor) and the half width of the boxes that stand in for a dome or
    /// for leaning walls, from the lowest to the narrowest. Each stands on the floor within the
    /// ones before, and none reaches into the rock.
    fn bands(&self) -> Vec<[f32; 2]> {
        let count = |rise: f32| (rise / BAND_M).ceil().max(4.0) as usize;
        let half = 0.5 * (self.hi.z - self.lo.z);
        if let Some(spring) = self.spring() {
            let rise = self.height() - spring;
            let n = count(rise);
            let turn = |i: usize| std::f32::consts::FRAC_PI_2 * i as f32 / n as f32;
            // The crown is left to the last box's roof.
            return std::iter::once([spring, half])
                .chain((1..n).map(|i| [spring + rise * turn(i).sin(), half * turn(i).cos()]))
                .collect();
        }
        if let Roof::Leaning(top) = self.roof {
            let n = count(self.height());
            return (1..=n)
                .map(|i| i as f32 / n as f32)
                .map(|t| [self.height() * t, half + (top - half) * t])
                .collect();
        }
        Vec::new()
    }

    /// The boxes that a round or leaning hall is made of, or the hall itself.
    fn boxes(&self) -> Vec<Hall> {
        let bands = self.bands();
        if bands.is_empty() {
            return vec![*self];
        }
        let c = self.centre();
        let round = self.spring().is_some();
        bands
            .into_iter()
            .map(|[height, half]| {
                let mut b = *self;
                b.roof = Roof::Flat;
                b.hi.y = self.lo.y + height;
                (b.lo.z, b.hi.z) = (c.y - half, c.y + half);
                if round {
                    (b.lo.x, b.hi.x) = (c.x - half, c.x + half);
                }
                b
            })
            .collect()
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

/// What a stretch of the rock's face looks like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Tone {
    /// One colour: a floor, a cut face.
    Plain([u8; 3]),
    /// Beds of these colours, one above the other in the order of [`Paint::ends`].
    Beds([[u8; 3]; 4]),
}

/// How the rock's face is coloured.
pub(super) struct Paint<T, B> {
    /// The look of the rock at a point, from the way it faces.
    pub tone: T,
    /// The value at a point that says which bed it lies in, and where the first three end.
    pub bed: B,
    pub ends: [f32; 3],
    /// The level (m) of still water, under which the rock is its own picture.
    pub water: Option<f32>,
}

impl<T, B: Fn(Vec3) -> f32> Paint<T, B> {
    /// Where beds end along a side, from its first corner on.
    fn ends_along(&self, side: [Vec3; 2]) -> Vec<Vec3> {
        let [a, b] = side.map(|p| (p, (self.bed)(p)));
        let mut mid: Vec<Vec3> = self
            .ends
            .into_iter()
            .filter(|&end| (a.1 - end) * (b.1 - end) < 0.0)
            .filter(|&end| (a.1 - end).abs() >= TOUCH && (b.1 - end).abs() >= TOUCH)
            .map(|end| crossing([a, b], end))
            .collect();
        if a.1 > b.1 {
            mid.reverse();
        }
        mid
    }
}

/// The mine's halls, and the open air before its mouth where the fly goes in: level with the
/// ground, and never behind a wall. A shaft is a hall whose head stands in the porch, under
/// which it opens: there is no rock to carve over `sky`.
pub(super) struct Mine {
    pub halls: Vec<Hall>,
    pub porch: Hall,
    /// The height (m) of the open ground over a shaft; infinite for a mine without one.
    pub sky: f32,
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

    /// The faces of the rock from `from_x` on (a whole number), cut where its beds meet.
    pub fn carve(
        &self,
        m: &mut Model,
        from_x: f32,
        paint: &Paint<impl Fn(Vec3, Vec3) -> Tone, impl Fn(Vec3) -> f32>,
    ) {
        let end = self.halls.iter().map(|h| h.hi.x).fold(from_x, f32::max) + 2.0;
        let slabs = ((end - from_x) / SLAB_M).ceil() as usize;
        let mut faces: Vec<([u8; 3], Vec<Vec<Vec3>>)> = Vec::new();
        let near = |[x0, x1]: [f32; 2]| -> Vec<&Hall> {
            self.halls
                .iter()
                .filter(|h| h.lo.x < x1 + 3.0 && h.hi.x > x0 - 3.0)
                .collect()
        };
        let slab = |i: usize| {
            let x0 = from_x + SLAB_M * i as f32;
            [x0, x0 + SLAB_M]
        };
        let cells: Vec<f32> = (0..slabs)
            .map(|i| {
                near(slab(i))
                    .iter()
                    .map(|h| h.cell())
                    .fold(CELL_M, f32::max)
            })
            .collect();
        for i in 0..slabs {
            let cell = cells[i];
            // Great cells lap over their neighbours' small ones, as their corners don't meet.
            let lap = |k: Option<usize>| match k.and_then(|k| cells.get(k)) {
                Some(&other) if other < cell => cell,
                _ => 0.0,
            };
            let [x0, x1] = slab(i);
            // One cell over its own cells at the near end, where it meets its neighbour's.
            let x0 = x0 - cell - lap(i.checked_sub(1));
            let x1 = x1 + lap(Some(i + 1));
            let near = near([x0, x1]);
            for z in clusters(&near) {
                let near: Vec<&Hall> = near
                    .iter()
                    .copied()
                    .filter(|h| h.lo.z >= z.start && h.hi.z <= z.end)
                    .collect();
                let [low, high] = heights(&near, [x0, x1]);
                // On one lattice for all the slabs of a size.
                let on = |v: f32| cell * v.div_euclid(cell);
                let lo = Vec3::new(x0, on(low) - 2.0 * cell, on(z.start) - 2.0 * cell);
                let hi = Vec3::new(x1, on(high) + 3.0 * cell, on(z.end) + 3.0 * cell);
                let skin = surface(|p| Self::rock(&near, p), lo, hi, cell);
                let mut drawn = Vec::new();
                let mut bedded = HashSet::new();
                for t in &skin.triangles {
                    let tri = t.map(|k| skin.points[k]);
                    let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
                    let open = tri.iter().any(|p| p.y > self.sky);
                    if n.length_squared() < 1e-8 || open {
                        continue;
                    }
                    let n = n.normalize();
                    let sides = [0, 1, 2].map(|k| {
                        let (a, b) = (t[k], t[(k + 1) % 3]);
                        [a.min(b), a.max(b)]
                    });
                    if let Tone::Beds(_) = (paint.tone)(longest_side(&tri), n) {
                        bedded.extend(sides);
                    }
                    drawn.push((tri, n, sides));
                }
                for (tri, n, sides) in drawn {
                    let beside = sides.map(|s| bedded.contains(&s));
                    for (colour, ring) in pieces(tri, n, beside, paint) {
                        match faces.iter_mut().find(|(c, _)| *c == colour) {
                            Some((_, all)) => all.push(ring),
                            None => faces.push((colour, vec![ring])),
                        }
                    }
                }
            }
        }
        for (colour, all) in faces {
            let part = m.smooth_part(colour);
            for ring in all {
                fan(part, &ring);
            }
        }
    }

    /// The boxes behind the faces, open where one hall runs into another, and the rooms.
    pub fn collide(&self, m: &mut Model) {
        let boxes: Vec<Hall> = self.halls.iter().flat_map(Hall::boxes).collect();
        let steps: Vec<Hall> = boxes.iter().flat_map(Hall::steps).collect();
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
        }
        for hall in self.halls.iter().filter(|h| h.spring().is_some()) {
            round_off(m, hall);
        }
        m.rooms
            .extend(boxes.iter().chain([&self.porch]).map(Hall::room));
    }
}

/// The pieces of the triangle `tri` of the rock's face, which faces `n`, in their colours.
/// `beside` tells which of its sides (the one from each corner on) run beside a face in beds.
fn pieces(
    tri: [Vec3; 3],
    n: Vec3,
    beside: [bool; 3],
    paint: &Paint<impl Fn(Vec3, Vec3) -> Tone, impl Fn(Vec3) -> f32>,
) -> Vec<([u8; 3], Vec<Vec3>)> {
    let flat = |colour| {
        // Plain rock keeps its shape, but shares the corners of the beds that end on its sides.
        let mut ring = Vec::new();
        for k in 0..3 {
            let side = [tri[k], tri[(k + 1) % 3]];
            ring.push(side[0]);
            if beside[k] {
                ring.extend(paint.ends_along(side));
            }
        }
        vec![(colour, ring)]
    };
    if let Tone::Plain(colour) = (paint.tone)(longest_side(&tri), n) {
        return flat(colour);
    }
    let mut all = Vec::new();
    let dry = match paint.water {
        Some(level) => cut_at(&tri.map(|p| (p, p.y)), level).to_vec(),
        None => vec![tri.map(|p| (p, p.y)).to_vec()],
    };
    for part in dry.into_iter().filter(|part| part.len() > 2) {
        let middle = part.iter().map(|(p, _)| *p).sum::<Vec3>() / part.len() as f32;
        let mut rest: Vec<(Vec3, f32)> = part.iter().map(|&(p, _)| (p, (paint.bed)(p))).collect();
        let colours = match (paint.tone)(middle, n) {
            Tone::Beds(colours) => colours,
            Tone::Plain(colour) => [colour; 4],
        };
        for (k, colour) in colours.into_iter().enumerate() {
            let own = match paint.ends.get(k) {
                Some(&end) => {
                    let [under, over] = cut_at(&rest, end);
                    rest = over;
                    under
                }
                None => std::mem::take(&mut rest),
            };
            if own.len() > 2 {
                all.push((colour, own.into_iter().map(|(p, _)| p).collect()));
            }
        }
    }
    all
}

/// Fill a convex piece, some of whose corners may lie on one line: from a corner that lies on none
/// where there is one, else round its middle.
fn fan(part: &mut Builder, ring: &[Vec3]) {
    let n = ring.len();
    let bent = |i: usize| {
        let [a, b, c] = [i + n - 1, i, i + 1].map(|k| ring[k % n]);
        (b - a).normalize_or_zero().dot((c - b).normalize_or_zero()) < 0.9999
    };
    // Its next corner on either side must be true too, or a sliver would close on the line.
    let tip = (0..n).find(|&i| [i + n - 1, i, i + 1].into_iter().all(|k| bent(k % n)));
    match tip {
        Some(tip) => {
            let at = |k: usize| ring[(tip + k) % n];
            for k in 1..n - 1 {
                part.add(&[at(0), at(k), at(k + 1)], &[[0, 1, 2]]);
            }
        }
        None => {
            let middle = ring.iter().sum::<Vec3>() / n as f32;
            for (i, &a) in ring.iter().enumerate() {
                part.add(&[a, ring[(i + 1) % n], middle], &[[0, 1, 2]]);
            }
        }
    }
}

/// Cut a convex piece, whose corners each carry a value, where the value passes `at`: the part
/// under it and the part over it. A piece that only touches `at` stays whole.
pub(super) fn cut_at(ring: &[(Vec3, f32)], at: f32) -> [Vec<(Vec3, f32)>; 2] {
    let off = |v: f32| if (v - at).abs() < TOUCH { 0.0 } else { v - at };
    if ring.iter().all(|&(_, v)| off(v) >= 0.0) {
        return [Vec::new(), ring.to_vec()];
    }
    if ring.iter().all(|&(_, v)| off(v) <= 0.0) {
        return [ring.to_vec(), Vec::new()];
    }
    let mut parts = [Vec::new(), Vec::new()];
    for (i, &a) in ring.iter().enumerate() {
        let b = ring[(i + 1) % ring.len()];
        let (da, db) = (off(a.1), off(b.1));
        if da <= 0.0 {
            parts[0].push(a);
        }
        if da >= 0.0 {
            parts[1].push(a);
        }
        if da * db < 0.0 {
            let p = (crossing([a, b], at), at);
            parts[0].push(p);
            parts[1].push(p);
        }
    }
    parts
}

/// Where the value passes `at` between two corners: the same point from either side.
fn crossing([a, b]: [(Vec3, f32); 2], at: f32) -> Vec3 {
    let (a, b) = if a.1 < b.1 { (a, b) } else { (b, a) };
    a.0.lerp(b.0, (at - a.1) / (b.1 - a.1))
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
            let depth = if h.mirrored() { h.height() } else { 0.0 };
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

/// The corners of a round hall's boxes, each level's over the one below. At its foot, up to the
/// dome's spring, tunnels come in between them.
fn round_off(m: &mut Model, hall: &Hall) {
    let c = hall.centre();
    let mut foot = 0.0;
    for (i, [head, r]) in hall.bands().into_iter().enumerate() {
        let full = r * std::f32::consts::FRAC_PI_8.tan();
        let half = if i == 0 {
            (r - OPENING_M * std::f32::consts::SQRT_2).clamp(0.11 * r, full)
        } else {
            full
        };
        for k in 0..4 {
            let turn = std::f32::consts::FRAC_PI_2 * (k as f32 + 0.5);
            let at = c + Vec2::from_angle(turn) * (r + 0.5 * THICK_M);
            m.colliders.push(super::models::Collider {
                shell: None,
                yaw: -turn,
                centre: Vec3::new(at.x, hall.lo.y + 0.5 * (foot + head), at.y),
                half: Vec3::new(0.5 * THICK_M, 0.5 * (head - foot), half),
            });
        }
        foot = head;
    }
}

#[cfg(test)]
#[path = "mine_tests.rs"]
pub(super) mod probe;
