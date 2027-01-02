//! Boxes cut back to what is drawn. A model's generator gives a dome, a tapering tower or a cliff
//! a few plain boxes; where one rises over nothing drawn, the fly would stop in the open air
//! beside it. [`fit_colliders`] cuts such a box in halves and lowers each to the model under it.

use bevy_math::{Quat, Vec2, Vec3, Vec3Swizzles};

use super::models::{Collider, Model};

/// How far (m) a box may rise over the model below it: a slope in steps, a parapet.
pub(crate) const RISE_M: f32 = 3.0;
/// A box is cut in two until no more than this share of it rises further, or it is this small (m).
const LOOSE_SHARE: f32 = 0.12;
const SMALL_M: f32 = 4.0;
/// The most places along a box's side its top is compared at.
const PLACES: f32 = 64.0;
/// The grid the tops are read on: at most this many cells from the middle to the edge, and its
/// least and greatest cell (m).
const CELLS: f32 = 300.0;
const CELL_M: (f32, f32) = (0.5, 4.0);

/// A side (cells) of the squares the grid is kept in, only where something is drawn: a dam or a
/// causeway crosses kilometres of nothing.
const SQUARE: usize = 32;

/// The highest point over each cell of a square grid about the model's middle.
pub(crate) struct Tops {
    cell: f32,
    n: usize,
    /// How many squares a side, and each one's cells once something lies in it.
    across: usize,
    squares: Vec<Option<Box<[f32; SQUARE * SQUARE]>>>,
}

impl Tops {
    /// The drawn model within `half` m of its middle: every cell whose middle lies in a triangle,
    /// or that an edge crosses.
    pub(crate) fn drawn(m: &Model, cell: f32, half: f32) -> Self {
        let n = (2.0 * half / cell).ceil() as usize + 2;
        let across = n.div_ceil(SQUARE);
        let mut tops = Self {
            cell,
            n,
            across,
            squares: vec![None; across * across],
        };
        for triangle in m.triangles() {
            tops.raise(triangle);
        }
        tops
    }

    /// The highest point over the cell `x`, `z`.
    fn over(&self, x: usize, z: usize) -> f32 {
        self.squares[z / SQUARE * self.across + x / SQUARE]
            .as_ref()
            .map_or(f32::NEG_INFINITY, |s| s[z % SQUARE * SQUARE + x % SQUARE])
    }

    fn raise_to(&mut self, x: usize, z: usize, y: f32) {
        let square = self.squares[z / SQUARE * self.across + x / SQUARE]
            .get_or_insert_with(|| Box::new([f32::NEG_INFINITY; SQUARE * SQUARE]));
        let cell = &mut square[z % SQUARE * SQUARE + x % SQUARE];
        *cell = cell.max(y);
    }

    /// Cell coordinates of a place in the plan.
    fn at(&self, p: Vec2) -> Vec2 {
        p / self.cell + self.n as f32 / 2.0
    }

    fn lift(&mut self, p: Vec2, y: f32) {
        let (x, z) = (p.x.floor(), p.y.floor());
        let n = self.n as f32;
        if x >= 0.0 && z >= 0.0 && x < n && z < n {
            self.raise_to(x as usize, z as usize, y);
        }
    }

    fn raise(&mut self, t: [Vec3; 3]) {
        let p = t.map(|v| self.at(v.xz()));
        for i in 0..3 {
            let j = (i + 1) % 3;
            let steps = (p[j] - p[i]).abs().max_element().ceil().max(1.0);
            for k in 0..steps as u32 {
                let s = k as f32 / steps;
                self.lift(p[i].lerp(p[j], s), t[i].y + (t[j].y - t[i].y) * s);
            }
        }
        let twice = (p[1] - p[0]).perp_dot(p[2] - p[0]);
        if twice.abs() < 1.0 {
            return;
        }
        // The plane's height over the plan.
        let (a, b) = (p[1] - p[0], p[2] - p[0]);
        let (up_a, up_b) = (t[1].y - t[0].y, t[2].y - t[0].y);
        let slope = Vec2::new(up_a * b.y - up_b * a.y, up_b * a.x - up_a * b.x) / twice;
        let last = self.n as f32 - 1.0;
        let low = p[0].min(p[1]).min(p[2]).y.floor().max(0.0);
        let high = p[0].max(p[1]).max(p[2]).y.min(last).max(0.0);
        for row in low as usize..=high as usize {
            let z = row as f32 + 0.5;
            // Where the row's middle line crosses the triangle.
            let (mut from, mut to) = (f32::INFINITY, f32::NEG_INFINITY);
            for i in 0..3 {
                let (q, r) = (p[i], p[(i + 1) % 3]);
                if (q.y <= z) != (r.y <= z) {
                    let x = q.x + (r.x - q.x) * (z - q.y) / (r.y - q.y);
                    (from, to) = (from.min(x), to.max(x));
                }
            }
            let (first, end) = ((from - 0.5).ceil().max(0.0), (to - 0.5).floor().min(last));
            if first > end {
                continue;
            }
            for x in first as usize..=end as usize {
                let y = t[0].y + (Vec2::new(x as f32 + 0.5, z) - p[0]).dot(slope);
                self.raise_to(x, row, y);
            }
        }
    }

    /// The highest point within a cell of `p`, or `top` where that is as high.
    fn near(&self, p: Vec2, top: f32) -> f32 {
        let last = self.n as f32 - 1.0;
        let c = self.at(p).clamp(Vec2::ZERO, Vec2::splat(last));
        if self.over(c.x as usize, c.y as usize) >= top {
            return top;
        }
        self.within(p, 1.0).min(top)
    }

    /// The highest point within `cells` of `p` along each side.
    pub(crate) fn within(&self, p: Vec2, cells: f32) -> f32 {
        let c = self.at(p).floor();
        let last = self.n as f32 - 1.0;
        let span =
            |v: f32| (v - cells).clamp(0.0, last) as usize..=(v + cells).clamp(0.0, last) as usize;
        span(c.y)
            .flat_map(|z| span(c.x).map(move |x| self.over(x, z)))
            .fold(f32::NEG_INFINITY, f32::max)
    }
}

/// How far (m) from the middle the boxes reach in the plan.
fn reach(colliders: &[Collider]) -> f32 {
    colliders
        .iter()
        .map(|c| c.centre.xz().abs().max_element() + c.half.xz().length())
        .fold(0.0, f32::max)
}

/// Cuts back each of the model's boxes that rises over nothing drawn (module docs). A mine keeps
/// its boxes: they are the rock behind its halls' walls, and the hill over them is the terrain's.
pub(crate) fn fit_colliders(m: &mut Model) {
    if !m.rooms.is_empty() {
        return;
    }
    let half = reach(&m.colliders);
    let cell = (half / CELLS).clamp(CELL_M.0, CELL_M.1);
    let tops = Tops::drawn(m, cell, half);
    m.colliders = std::mem::take(&mut m.colliders)
        .into_iter()
        .flat_map(|c| fitted(c, &tops))
        .collect();
}

#[cfg(test)]
pub(crate) fn fit_colliders_with_tops(m: &mut Model) -> Option<(Tops, f32, f32)> {
    if !m.rooms.is_empty() {
        return None;
    }
    let half = reach(&m.colliders);
    let cell = (half / CELLS).clamp(CELL_M.0, CELL_M.1);
    let tops = Tops::drawn(m, cell, half);
    m.colliders = std::mem::take(&mut m.colliders)
        .into_iter()
        .flat_map(|c| fitted(c, &tops))
        .collect();
    Some((tops, half, cell))
}

/// `c`, or the boxes that stand for it where the model lies lower.
fn fitted(c: Collider, tops: &Tops) -> Vec<Collider> {
    // A shell's pieces are cut to what is drawn already.
    if c.shell.is_some() {
        return vec![c];
    }
    let (top, bottom) = (c.centre.y + c.half.y, c.centre.y - c.half.y);
    let turn = Quat::from_rotation_y(c.yaw);
    let corner = Vec2::new(-c.half.x, -c.half.z);
    let places = (-2.0 * corner / tops.cell)
        .ceil()
        .clamp(Vec2::ONE, Vec2::splat(PLACES));
    let step = -2.0 * corner / places;
    let (nx, nz) = (places.x as usize, places.y as usize);
    let place = |x: f32, z: f32| (c.centre + turn * Vec3::new(x, 0.0, z)).xz();
    let first = place(corner.x + 0.5 * step.x, corner.y + 0.5 * step.y);
    let along = (turn * Vec3::X * step.x).xz();
    let across = (turn * Vec3::Z * step.y).xz();
    let under = Under {
        nx,
        y: (0..nz)
            .flat_map(|z| (0..nx).map(move |x| first + along * x as f32 + across * z as f32))
            .map(|p| tops.near(p, top))
            .collect(),
    };
    if under.y.iter().all(|y| *y >= top - RISE_M) {
        return vec![c];
    }
    let small = (Vec2::splat(SMALL_M.max(2.0 * tops.cell)) / step).max(Vec2::ONE);
    let mut out = Vec::new();
    let mut left = vec![([0, 0], [nx, nz])];
    while let Some((lo, hi)) = left.pop() {
        let (high, loose) = under.height([lo, hi]);
        if high <= bottom + 0.1 {
            continue;
        }
        // The longer side is cut, in metres.
        let size = Vec2::new((hi[0] - lo[0]) as f32, (hi[1] - lo[1]) as f32);
        let long = usize::from(size.y * step.y > size.x * step.x);
        if loose > LOOSE_SHARE && size[long] > small[long] && hi[long] - lo[long] > 1 {
            let mid = lo[long].midpoint(hi[long]);
            let (mut end, mut start) = (hi, lo);
            (end[long], start[long]) = (mid, mid);
            left.extend([(lo, end), (start, hi)]);
            continue;
        }
        let at = |v: [usize; 2]| corner + Vec2::new(v[0] as f32, v[1] as f32) * step;
        let (lo, hi) = (at(lo), at(hi));
        let mid = (lo + hi) / 2.0;
        let mut centre = c.centre + turn * Vec3::new(mid.x, 0.0, mid.y);
        centre.y = (bottom + high) / 2.0;
        out.push(Collider {
            shell: None,
            yaw: c.yaw,
            centre,
            half: Vec3::new(hi.x - lo.x, high - bottom, hi.y - lo.y) / 2.0,
        });
    }
    out
}

/// The drawn tops under a box, row by row in its own axes, none over the box's.
struct Under {
    nx: usize,
    y: Vec<f32>,
}

impl Under {
    /// The highest place within `lo..hi`, and the share of them further under it than
    /// [`RISE_M`].
    fn height(&self, [lo, hi]: [[usize; 2]; 2]) -> (f32, f32) {
        let rows = || (lo[1]..hi[1]).map(|z| &self.y[z * self.nx..][lo[0]..hi[0]]);
        let high = rows().flatten().copied().fold(f32::NEG_INFINITY, f32::max);
        let under = rows().flatten().filter(|y| **y < high - RISE_M).count();
        (
            high,
            under as f32 / ((hi[0] - lo[0]) * (hi[1] - lo[1])) as f32,
        )
    }
}

#[cfg(test)]
#[path = "fit_tests.rs"]
mod tests;
