//! Rooms cut out of a solid mass: a rock-cut temple or church, or thick mud walls. The rooms are
//! boxes and what is left between them is the walls, piers and lintels, so a hall with pillars is
//! only the aisles run both ways through the rock. Also the pointed arches such walls open with.

use crate::prelude::*;

use super::interiors::{arch_rise, arch_section, wall};
use super::models::Model;
use super::ornament::Facets;
use super::parts::face;

/// A block of rock and the boxes cut out of it.
pub(super) struct Cutting<'a> {
    pub lo: Vec3,
    pub hi: Vec3,
    /// Each room's low and high corner; where two overlap they open into each other, and where
    /// one reaches the block's side it opens through it.
    pub rooms: &'a [[Vec3; 2]],
    /// Heights at which the paint may change along a wall.
    pub courses: &'a [f32],
    /// The colour of the block's own sides, when it stands free.
    pub skin: Option<[u8; 3]>,
}

/// The block cut into cells along its rooms' planes.
struct Cells {
    lines: [Vec<f32>; 3],
    open: Vec<bool>,
}

impl Cells {
    fn of(cut: &Cutting) -> Self {
        let lines = [0, 1, 2].map(|a| {
            let mut at = vec![cut.lo[a], cut.hi[a]];
            at.extend(cut.rooms.iter().flat_map(|r| [r[0][a], r[1][a]]));
            if a == 1 {
                at.extend(cut.courses);
            }
            at.retain(|v| (cut.lo[a]..=cut.hi[a]).contains(v));
            at.sort_by(f32::total_cmp);
            at.dedup_by(|p, q| (*p - *q).abs() < 1e-3);
            at
        });
        let mut cells = Self {
            lines,
            open: Vec::new(),
        };
        let [nx, ny, nz] = cells.size();
        for i in 0..nx * ny * nz {
            let c = cells.centre([i % nx, i / nx % ny, i / (nx * ny)]);
            cells.open.push(
                cut.rooms
                    .iter()
                    .any(|[lo, hi]| c.cmpgt(*lo).all() && c.cmplt(*hi).all()),
            );
        }
        cells
    }

    fn size(&self) -> [usize; 3] {
        [0, 1, 2].map(|a| self.lines[a].len() - 1)
    }

    fn index(&self, [x, y, z]: [usize; 3]) -> usize {
        let [nx, ny, _] = self.size();
        x + nx * (y + ny * z)
    }

    fn corners(&self, lo: [usize; 3], hi: [usize; 3]) -> [Vec3; 2] {
        let at = |c: [usize; 3]| Vec3::from_array([0, 1, 2].map(|a| self.lines[a][c[a]]));
        [at(lo), at(hi)]
    }

    fn centre(&self, c: [usize; 3]) -> Vec3 {
        let [lo, hi] = self.corners(c, c.map(|k| k + 1));
        0.5 * (lo + hi)
    }

    /// Whether a room is open one cell from `c` along `axis`; `None` outside the block.
    fn beyond(&self, c: [usize; 3], axis: usize, up: bool) -> Option<bool> {
        let mut n = c;
        n[axis] = if up {
            c[axis] + 1
        } else {
            c[axis].checked_sub(1)?
        };
        (n[axis] < self.size()[axis]).then(|| self.open[self.index(n)])
    }

    /// The solid cells as few boxes.
    fn boxes(&self) -> Vec<[Vec3; 2]> {
        let n = self.size();
        let mut left: Vec<bool> = self.open.iter().map(|o| !o).collect();
        let mut out = Vec::new();
        for i in 0..left.len() {
            if !left[i] {
                continue;
            }
            let lo = [i % n[0], i / n[0] % n[1], i / (n[0] * n[1])];
            let mut hi = lo.map(|k| k + 1);
            for axis in [0, 2, 1] {
                while hi[axis] < n[axis] {
                    let (mut from, mut to) = (lo, hi);
                    (from[axis], to[axis]) = (hi[axis], hi[axis] + 1);
                    if !span(from, to).all(|c| left[self.index(c)]) {
                        break;
                    }
                    hi[axis] += 1;
                }
            }
            for c in span(lo, hi) {
                left[self.index(c)] = false;
            }
            out.push(self.corners(lo, hi));
        }
        out
    }
}

/// Every cell from `lo` up to `hi`.
fn span(lo: [usize; 3], hi: [usize; 3]) -> impl Iterator<Item = [usize; 3]> {
    (lo[2]..hi[2])
        .flat_map(move |z| (lo[1]..hi[1]).flat_map(move |y| (lo[0]..hi[0]).map(move |x| [x, y, z])))
}

impl Cutting<'_> {
    /// Cut the rooms: their walls, floors and ceilings in the colours `paint` gives for a place
    /// on them and the way it faces, and boxes for the rock left standing.
    pub(super) fn carve(&self, m: &mut Model, paint: &dyn Fn(Vec3, Vec3) -> [u8; 3]) {
        let cells = Cells::of(self);
        let mut facets = Facets::default();
        for axis in 0..3 {
            for up in [false, true] {
                self.sides(&mut facets, &cells, axis, up, paint);
            }
        }
        facets.draw(m);
        for [lo, hi] in cells.boxes() {
            m.collide(0.5 * (lo + hi), hi - lo);
        }
    }

    /// The rock's faces that look up or down `axis`, those of one colour in a row as one.
    fn sides(
        &self,
        facets: &mut Facets,
        cells: &Cells,
        axis: usize,
        up: bool,
        paint: &dyn Fn(Vec3, Vec3) -> [u8; 3],
    ) {
        let out = Vec3::AXES[axis] * if up { 1.0 } else { -1.0 };
        // Rows run across the face: along `x`, or `z` on a face that looks along `x`.
        let row = if axis == 0 { 2 } else { 0 };
        let n = cells.size();
        let colour = |c: [usize; 3]| {
            if cells.open[cells.index(c)] {
                return None;
            }
            match cells.beyond(c, axis, up) {
                Some(true) => {
                    let [lo, hi] = cells.corners(c, c.map(|k| k + 1));
                    Some(paint(0.5 * (lo + hi) + 0.5 * (hi - lo) * out, out))
                }
                Some(false) => None,
                None => self.skin,
            }
        };
        let mut ends = n;
        ends[row] = 1;
        for start in span([0; 3], ends) {
            let mut k = 0;
            while k < n[row] {
                let cell = |k: usize| {
                    let mut c = start;
                    c[row] = k;
                    c
                };
                let from = k;
                let c = colour(cell(k));
                while k < n[row] && colour(cell(k)) == c {
                    k += 1;
                }
                let Some(c) = c else { continue };
                let [lo, hi] = cells.corners(cell(from), cell(k - 1).map(|v| v + 1));
                facets.push(c, side(lo, hi, axis, up).to_vec(), out);
            }
        }
    }
}

/// The side of the box from `lo` to `hi` that looks up or down `axis`.
fn side(lo: Vec3, hi: Vec3, axis: usize, up: bool) -> [Vec3; 4] {
    let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
    [(lo, lo), (hi, lo), (hi, hi), (lo, hi)].map(|(p, q)| {
        let mut at = Vec3::ZERO;
        at[axis] = if up { hi[axis] } else { lo[axis] };
        at[u] = p[u];
        at[v] = q[v];
        at
    })
}

/// How a wall's arches are drawn: the wall's faces, the arch's underside, how sharply it is
/// pointed ([`arch_section`]) and in how many courses.
#[derive(Clone, Copy)]
pub(super) struct Arches {
    pub wall: [u8; 3],
    pub under: [u8; 3],
    pub point: f32,
    pub segs: usize,
}

impl Arches {
    /// How high the arch over an opening `[u0, u1, spring]` reaches.
    pub(super) fn crown(&self, [u0, u1, spring]: [f32; 3]) -> f32 {
        spring + arch_rise(0.5 * (u1 - u0), self.point)
    }

    /// A [`wall`] whose openings `[u0, u1, spring]` are arched over their springing.
    pub(super) fn wall(
        &self,
        m: &mut Model,
        on_x: bool,
        along: [f32; 2],
        across: [f32; 2],
        y: [f32; 2],
        openings: &[[f32; 3]],
    ) {
        let tall: Vec<[f32; 3]> = openings
            .iter()
            .map(|&o| [o[0], o[1], self.crown(o)])
            .collect();
        wall(m, self.wall, on_x, along, across, y, &tall);
        for &o in openings {
            self.fill(m, on_x, o, across);
        }
    }

    /// The two shoulders between an arch and the head of the square opening it is set in.
    pub(super) fn fill(&self, m: &mut Model, on_x: bool, o: [f32; 3], across: [f32; 2]) {
        let [u0, u1, spring] = o;
        let (mid, top) = (0.5 * (u0 + u1), self.crown(o));
        let at = |u: f32, y: f32, w: f32| {
            if on_x {
                Vec3::new(u, y, w)
            } else {
                Vec3::new(w, y, u)
            }
        };
        let way = at(0.0, 0.0, 1.0);
        let curve = arch_section(0.5 * (u1 - u0), self.point, self.segs);
        for pair in curve.windows(2) {
            let [p, q] = [pair[0], pair[1]].map(|p| Vec2::new(mid + p.x, spring + p.y));
            for (w, out) in [(across[0], -way), (across[1], way)] {
                let quad = [
                    at(p.x, p.y, w),
                    at(q.x, q.y, w),
                    at(q.x, top, w),
                    at(p.x, top, w),
                ];
                face(m.part(self.wall), &quad, out);
            }
            let under = [
                at(p.x, p.y, across[0]),
                at(q.x, q.y, across[0]),
                at(q.x, q.y, across[1]),
                at(p.x, p.y, across[1]),
            ];
            face(m.part(self.under), &under, Vec3::NEG_Y);
            let foot = 0.5 * (p.y + q.y);
            if top - foot > 0.05 {
                let (lo, hi) = (at(p.x, foot, across[0]), at(q.x, top, across[1]));
                m.collide(0.5 * (lo + hi), (hi - lo).abs());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interiors::probe::{blocked, hits, volume};

    const PAINT: [u8; 3] = [9, 8, 7];

    fn v(x: f32, y: f32, z: f32) -> Vec3 {
        Vec3::new(x, y, z)
    }

    /// A hall with one pillar in it and a door through the block's front.
    fn hall() -> Model {
        let mut m = Model::default();
        Cutting {
            lo: v(-10.0, 0.0, -10.0),
            hi: v(10.0, 10.0, 10.0),
            rooms: &[
                [v(-8.0, 1.0, -8.0), v(8.0, 8.0, -1.0)],
                [v(-8.0, 1.0, 1.0), v(8.0, 8.0, 8.0)],
                [v(-8.0, 1.0, -8.0), v(-1.0, 8.0, 8.0)],
                [v(1.0, 1.0, -8.0), v(8.0, 8.0, 8.0)],
                [v(3.0, 1.0, 7.0), v(6.0, 4.0, 12.0)],
            ],
            courses: &[2.0],
            skin: Some([1, 1, 1]),
        }
        .carve(&mut m, &|_, _| PAINT);
        m
    }

    #[test]
    fn a_cutting_leaves_its_pillars_standing_and_its_doors_open() {
        let m = hall();
        assert!(blocked(&m, v(4.5, 2.5, 15.0), v(4.5, 2.5, -7.5)).is_none());
        assert!(hits(&m.colliders, v(0.0, 4.0, 0.0), 0.1), "the pillar");
        assert!(blocked(&m, v(-5.0, 2.5, 15.0), v(-5.0, 2.5, 5.0)).is_some());
        assert!(hits(&m.colliders, v(0.0, 9.0, 0.0), 0.1), "the roof");
    }

    #[test]
    fn a_free_standing_cutting_is_a_closed_solid() {
        let rooms = 16.0 * 7.0 * 16.0 - 2.0 * 7.0 * 2.0 + 3.0 * 3.0 * 2.0;
        let solid = 20.0 * 10.0 * 20.0 - rooms;
        assert!((volume(&hall()) - solid).abs() < 1.0, "{}", volume(&hall()));
        let boxes: f32 = hall()
            .colliders
            .iter()
            .map(|c| 8.0 * c.half.element_product())
            .sum();
        assert!((boxes - solid).abs() < 1.0, "{boxes} vs {solid}");
    }

    #[test]
    fn an_arched_wall_is_closed_over_its_arches_and_clear_under_them() {
        let a = Arches {
            wall: PAINT,
            under: [1, 2, 3],
            point: 0.6,
            segs: 8,
        };
        let door = [4.0, 8.0, 3.0];
        for on_x in [true, false] {
            let mut m = Model::default();
            a.wall(&mut m, on_x, [0.0, 12.0], [-0.5, 0.5], [0.0, 9.0], &[door]);
            let at = |u: f32, y: f32, w: f32| if on_x { v(u, y, w) } else { v(w, y, u) };
            let through = |u, y| blocked(&m, at(u, y, -3.0), at(u, y, 3.0));
            assert!(through(6.0, a.crown(door) - 0.4).is_none());
            assert!(through(4.3, 2.5).is_none());
            assert!(through(4.2, a.crown(door) - 0.2).is_some());
            assert!(through(6.0, a.crown(door) + 0.3).is_some());
            // Every panel of the wall's two sides shows: 12 by 9 m less the opening, twice.
            let side: f32 = m
                .triangles()
                .filter(|t| {
                    t.iter()
                        .all(|p| (at(p.x, 0.0, p.z).z.abs() - 0.5).abs() < 1e-4)
                })
                .map(|[p, q, r]| {
                    let n = 0.5 * (q - p).cross(r - p);
                    let across = at(p.x, 0.0, p.z).z;
                    at(n.x, 0.0, n.z).z * across.signum()
                })
                .sum();
            let curve = arch_section(2.0, a.point, a.segs);
            let arch: f32 = curve
                .windows(2)
                .map(|w| (w[1].x - w[0].x) * 0.5 * (w[0].y + w[1].y))
                .sum();
            let open = 4.0 * 3.0 + arch;
            assert!((side - 2.0 * (108.0 - open)).abs() < 0.05, "{side}");
        }
    }
}
