//! What stands on the mapped courts ([`timefly_core::settlement::city::courts`]): the core lays
//! each block of courts, the paint its surface and lines, and this the rest, to each game's
//! rules.
//!
//! - **Tennis**: a net a court, 3 feet high at its middle and 3 feet 6 inches at its posts, and a
//!   chain-link fence round the block with a gap for its gate. No fence stands where the next
//!   block or a mapped building is.
//! - **Basketball**: a backboard on a steel pole behind each end line, its orange rim 10 feet up
//!   and a net on it. A half court has one.
//! - **One-wall handball**: a concrete wall 16 feet high across the block, at its start or, with
//!   courts on both sides, across its middle.
//! - **Team handball**: two goals.
//!
//! Basketball and handball courts have a fence only where the map says so. A public pool is laid
//! as a block of one court, and [`crate::pools`] models it.
//!
//! In a block's own frame its courts' length runs along x and the origin is at its middle, on the
//! ground there. Each piece stands on the ground under it, sampled when the tile is placed
//! ([`PlacedCourts`]). The shell builds a block's pieces only near the camera ([`SPAWN_M`]).

use bevy_math::{DVec3, FloatExt};
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::settlement::city::courts::{Courts, Layout};
use timefly_core::settlement::layout::OrientedRect;
use timefly_geom::Builder;

use crate::playgrounds::{Colour, SINK_M, at};
use crate::prelude::*;

/// Within how far (m) of the camera a block's pieces are built, past how far they are dropped,
/// and how far off they draw.
pub const SPAWN_M: f64 = 700.0;
pub const KEEP_M: f64 = 800.0;
pub const SEEN_M: f32 = 650.0;
/// The most blocks built in a frame.
pub const BUILT_PER_FRAME: usize = 4;

/// The ground is sampled at most this far (m) apart.
const SAMPLE_M: f64 = 12.0;
/// A fence's height, and its posts' distance apart at most (m).
const FENCE_M: f32 = 3.0;
const PANEL_M: f64 = 3.0;
/// How far (m) outside a fence its block's neighbours are looked for.
const NEIGHBOUR_M: f64 = 1.0;
/// Which of its longest side's panels a fence leaves out for its gate, as a share of them.
const GATE_AT: f64 = 0.3;

/// The width (m) of ground the mesh's texture covers, and how many of its openings that is.
pub const MESH_REPEAT_M: f32 = 0.44;
pub const MESH_CELLS: usize = 8;

pub(crate) const GREEN_STEEL: Colour = [44, 62, 50];
pub(crate) const STEEL: Colour = [148, 152, 150];
const WHITE: Colour = [226, 226, 220];
const RIM: Colour = [214, 84, 28];
const CONCRETE: Colour = [178, 174, 165];
const NET: Colour = [30, 33, 31];

/// A block of courts that stands: its rectangle (region-local) and courts, the ground (m) under a
/// grid of `cols` by rows of points over it, row-major from its `-x`, `-z` corner, and its fence's
/// runs, each from one point to the next in the block's frame.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct PlacedCourts {
    pub rect: OrientedRect,
    pub courts: Courts,
    cols: u16,
    ground: Vec<f32>,
    fence: Vec<[Vec2; 2]>,
}

/// Part of a block's model in one colour: solid pieces, or sheets of netting.
pub struct Part {
    pub colour: Colour,
    pub solid: Builder,
    pub mesh: Netting,
}

/// Sheets of netting or chain link: four corners a sheet, and their places on the texture.
#[derive(Default)]
pub struct Netting {
    pub corners: Vec<[Vec3; 4]>,
    pub uv: Vec<[Vec2; 4]>,
}

impl Netting {
    /// A sheet with `corners` in order round it, whose texture runs `along` its first side (m from
    /// the sheet's start) and up its height. Chain link hangs on its corner (`diamond`).
    pub(crate) fn sheet(&mut self, corners: [Vec3; 4], along: [f32; 2], diamond: bool) {
        let height = [
            corners[0].distance(corners[3]),
            corners[1].distance(corners[2]),
        ];
        let place = |u: f32, v: f32| {
            let p = Vec2::new(u, v) / MESH_REPEAT_M;
            if diamond {
                Vec2::new(p.x + p.y, p.y - p.x) * std::f32::consts::FRAC_1_SQRT_2
            } else {
                p
            }
        };
        self.corners.push(corners);
        self.uv.push([
            place(along[0], 0.0),
            place(along[1], 0.0),
            place(along[1], height[1]),
            place(along[0], height[0]),
        ]);
    }
}

impl PlacedCourts {
    /// `courts` over `rect` (region-local) on the ground `ground_at(x, z)` gives, where
    /// `taken(x, z)` says whether another block or a building is.
    pub fn new(
        rect: OrientedRect,
        courts: Courts,
        ground_at: impl Fn(f64, f64) -> f32,
        taken: impl Fn(f64, f64) -> bool,
    ) -> PlacedCourts {
        // A pool's ground is its deck's: the pit under its water isn't what it stands on.
        let pool = courts.layout.water_m().is_some();
        let [cols, rows] = rect.half.map(|h| {
            if pool {
                2
            } else {
                (2.0 * h / SAMPLE_M).ceil() as usize + 1
            }
        });
        let across = |k: usize, n: usize, half: f64| (2.0 * k as f64 / (n - 1) as f64 - 1.0) * half;
        let ground = (0..rows * cols)
            .map(|k| {
                let p = [
                    across(k % cols, cols, rect.half[0]),
                    across(k / cols, rows, rect.half[1]),
                ];
                let [x, z] = at(&rect, p);
                ground_at(x, z)
            })
            .collect();
        let fence = if courts.has_fence() {
            fence_runs(rect.half, |p| {
                let [x, z] = at(&rect, p);
                taken(x, z)
            })
        } else {
            Vec::new()
        };
        PlacedCourts {
            rect,
            courts,
            cols: cols as u16,
            ground,
            fence,
        }
    }

    /// How long (m) its fence is.
    #[cfg(test)]
    pub(crate) fn fence_m(&self) -> f32 {
        self.fence.iter().map(|[a, b]| a.distance(*b)).sum()
    }

    /// The ground (m) at block-local `p`, bilinear between the samples.
    fn ground_at(&self, p: Vec2) -> f32 {
        let cols = usize::from(self.cols);
        let rows = self.ground.len() / cols;
        let cell = |p: f32, half: f64, n: usize| {
            let t = (p / half as f32 * 0.5 + 0.5).clamp(0.0, 1.0) * (n - 1) as f32;
            let i = (t as usize).min(n - 2);
            (i, t - i as f32)
        };
        let (i, u) = cell(p.x, self.rect.half[0], cols);
        let (j, v) = cell(p.y, self.rect.half[1], rows);
        let row = |j: usize| self.ground[j * cols + i].lerp(self.ground[j * cols + i + 1], u);
        row(j).lerp(row(j + 1), v)
    }

    /// Block-local `p`, `y` m above the ground there, from the model's origin.
    pub(crate) fn point(&self, p: Vec2, y: f32) -> Vec3 {
        Vec3::new(p.x, self.ground_at(p) - self.ground_at(Vec2::ZERO) + y, p.y)
    }

    /// The model's transform in its tile anchored at `anchor`.
    pub fn transform(&self, anchor: DVec2) -> Transform {
        Transform {
            translation: Vec3::new(
                (self.rect.centre[0] - anchor.x) as f32,
                self.ground_at(Vec2::ZERO),
                (self.rect.centre[1] - anchor.y) as f32,
            ),
            rotation: Quat::from_rotation_y(self.rect.yaw as f32),
            scale: Vec3::ONE,
        }
    }

    /// Each court's middle in the block's frame.
    pub(crate) fn cells(&self) -> impl Iterator<Item = Vec2> + '_ {
        let [along, across] = self.courts.count.map(usize::from);
        let cell = self.courts.cell_m(self.rect.half);
        (0..along * across).map(move |k| {
            let [i, j] = [k / across, k % across].map(|k| k as f64 + 0.5);
            Vec2::new(
                (i * cell[0] - self.rect.half[0]) as f32,
                (j * cell[1] - self.rect.half[1]) as f32,
            )
        })
    }

    /// A handball block's wall in its frame: its middle at the ground (`y` from the model's
    /// origin) and its size, or `None` of other courts.
    fn wall(&self) -> Option<(Vec3, Vec3)> {
        let front = match self.courts.layout {
            Layout::Handball => {
                (self.courts.start_m(self.rect.half) - self.rect.half[0]) as f32 - 0.5 * WALL_M.x
            }
            Layout::HandballPair => 0.0,
            _ => return None,
        };
        let scale = self.courts.scale(self.rect.half) as f32;
        let size = Vec3::new(WALL_M.x, WALL_M.y * scale, 2.0 * self.rect.half[1] as f32);
        Some((self.point(Vec2::new(front, 0.0), 0.0), size))
    }
}

/// A one-wall court's wall: its thickness and height (m).
const WALL_M: Vec2 = Vec2::new(0.3, 4.88);

/// The runs of fence round a block of `half` extents, but for its gate and where `taken(p)` says
/// something stands just outside.
fn fence_runs(half: [f64; 2], taken: impl Fn([f64; 2]) -> bool) -> Vec<[Vec2; 2]> {
    let [a, b] = half;
    let corners = [[-a, -b], [a, -b], [a, b], [-a, b]].map(DVec2::from);
    let gated = usize::from(b > a);
    let mut runs: Vec<[Vec2; 2]> = Vec::new();
    for side in 0..4 {
        let (from, to) = (corners[side], corners[(side + 1) % 4]);
        let n = (from.distance(to) / PANEL_M).ceil();
        let out = (to - from).normalize().perp() * -NEIGHBOUR_M;
        let gate = (n * GATE_AT).floor();
        let mut open = true;
        for k in 0..n as usize {
            let k = k as f64;
            let [start, end] = [k, k + 1.0].map(|k| from.lerp(to, k / n));
            let here = (side == gated && k == gate) || taken(((start + end) / 2.0 + out).into());
            if !here {
                match runs.last_mut() {
                    Some(run) if !open => run[1] = end.as_vec2(),
                    _ => runs.push([start.as_vec2(), end.as_vec2()]),
                }
            }
            open = here;
        }
    }
    runs
}

/// The parts of a block's model by colour.
#[derive(Default)]
pub(crate) struct Parts(pub Vec<Part>);

impl Parts {
    pub fn of(&mut self, colour: Colour) -> &mut Part {
        let k = self.0.iter().position(|p| p.colour == colour);
        let k = k.unwrap_or_else(|| {
            self.0.push(Part {
                colour,
                solid: Builder::default(),
                mesh: Netting::default(),
            });
            self.0.len() - 1
        });
        &mut self.0[k]
    }
}

/// A block's model (module docs), in its frame.
pub fn model(p: &PlacedCourts) -> Vec<Part> {
    let mut parts = Parts::default();
    let scale = p.courts.scale(p.rect.half) as f32;
    let [length, width] = p.courts.layout.standard_m().map(|m| m as f32 * scale);
    let cell = p.courts.cell_m(p.rect.half).map(|m| m as f32);
    for middle in p.cells() {
        match p.courts.layout {
            Layout::Tennis => {
                let reach = (0.5 * width + 0.91).min(0.5 * cell[1] - 0.2);
                net(&mut parts, p, middle, reach);
            }
            Layout::Basketball => {
                let spare = 0.5 * (cell[0] - length);
                for way in [1.0, -1.0] {
                    let end = middle - Vec2::new(way * 0.5 * length, 0.0);
                    hoop(&mut parts, p, end, way, spare);
                }
            }
            Layout::HalfCourt => {
                let spare = p.courts.start_m(p.rect.half) as f32;
                let end = middle - Vec2::new(0.5 * cell[0] - spare, 0.0);
                hoop(&mut parts, p, end, 1.0, spare);
            }
            Layout::TeamHandball => {
                for way in [1.0, -1.0] {
                    goal(
                        &mut parts,
                        p,
                        middle - Vec2::new(way * 0.5 * length, 0.0),
                        way,
                    );
                }
            }
            Layout::Pool | Layout::PaddlingPool => crate::pools::build(&mut parts, p),
            Layout::Handball | Layout::HandballPair => {}
        }
    }
    if let Some((foot, size)) = p.wall() {
        parts.of(CONCRETE).solid.cuboid(
            foot + Vec3::Y * 0.5 * (size.y - SINK_M),
            size + Vec3::Y * SINK_M,
            Quat::IDENTITY,
        );
    }
    fence(&mut parts, p);
    parts.0
}

/// A tennis net across the court whose middle is `middle`, its posts `reach` m to each side.
fn net(parts: &mut Parts, p: &PlacedCourts, middle: Vec2, reach: f32) {
    const STEPS: usize = 6;
    let at = |k: usize, y: f32| {
        let t = 2.0 * k as f32 / STEPS as f32 - 1.0;
        let top = 0.914 + 0.156 * t * t;
        p.point(middle + Vec2::new(0.0, t * reach), y * top)
    };
    for k in 0..STEPS {
        let along = [k, k + 1].map(|k| 2.0 * reach * k as f32 / STEPS as f32);
        let corners = [at(k, 0.03), at(k + 1, 0.03), at(k + 1, 1.0), at(k, 1.0)];
        parts.of(NET).mesh.sheet(corners, along, false);
        parts
            .of(WHITE)
            .solid
            .prism(at(k, 1.0), at(k + 1, 1.0), 0.035);
    }
    for k in [0, STEPS] {
        let (foot, top) = (at(k, 0.0) - Vec3::Y * SINK_M, at(k, 1.03));
        parts.of(GREEN_STEEL).solid.prism(foot, top, 0.05);
    }
    // The strap that holds the net down at its middle.
    let strap = at(STEPS / 2, 0.5);
    let size = Vec3::new(0.02, 0.9, 0.05);
    parts.of(WHITE).solid.cuboid(strap, size, Quat::IDENTITY);
}

/// A backboard and its hoop over the end line whose middle is `end`, facing along x by `way`. The
/// pole stands behind the line, at most `spare` m.
fn hoop(parts: &mut Parts, p: &PlacedCourts, end: Vec2, way: f32, spare: f32) {
    const BOARD_IN_M: f32 = 1.2;
    const RIM_M: f32 = 0.23;
    const SIDES: usize = 10;
    let foot = end - Vec2::new(way * spare.clamp(0.1, 1.0), 0.0);
    let base = p.point(foot, 0.0);
    let at = |x: f32, y: f32, z: f32| Vec3::new(end.x + way * x, base.y + y, end.y + z);
    let board = at(BOARD_IN_M, 3.44, 0.0);
    let top = Vec3::new(base.x, base.y + 3.2, base.z);
    let steel = &mut parts.of(STEEL).solid;
    steel.prism(base - Vec3::Y * SINK_M, top, 0.09);
    steel.prism(top, board, 0.06);
    let brace = base + Vec3::Y * 2.3;
    steel.prism(brace, board - Vec3::Y * 0.3, 0.035);
    let size = Vec3::new(0.05, 1.07, 1.83);
    parts.of(WHITE).solid.cuboid(board, size, Quat::IDENTITY);
    let orange = &mut parts.of(RIM).solid;
    // The shooter's square, 24 inches by 18, over the rim.
    for (y, z, tall, wide) in [
        (3.05, 0.0, 0.05, 0.61),
        (3.51, 0.0, 0.05, 0.61),
        (3.28, 0.28, 0.46, 0.05),
        (3.28, -0.28, 0.46, 0.05),
    ] {
        let size = Vec3::new(0.02, tall, wide);
        orange.cuboid(at(BOARD_IN_M + 0.03, y, z), size, Quat::IDENTITY);
    }
    orange.prism(
        at(BOARD_IN_M, 3.05, 0.0),
        at(BOARD_IN_M + 0.15, 3.05, 0.0),
        0.04,
    );
    let ring = |k: usize, r: f32, y: f32| {
        let (s, c) = (k as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
        at(BOARD_IN_M + 0.15 + RIM_M + r * c, y, r * s)
    };
    for k in 0..SIDES {
        let rim = [k, k + 1].map(|k| ring(k, RIM_M, 3.05));
        orange.prism(rim[0], rim[1], 0.02);
    }
    for k in 0..SIDES {
        let [a, b] = [k, k + 1].map(|k| ring(k, RIM_M, 3.05));
        let [c, d] = [k + 1, k].map(|k| ring(k, 0.6 * RIM_M, 2.63));
        let along = [k, k + 1].map(|k| k as f32 * MESH_REPEAT_M * 0.25);
        parts.of(WHITE).mesh.sheet([a, b, c, d], along, true);
    }
}

/// A team handball goal on the end line whose middle is `end`, its mouth facing along x by `way`:
/// 3 m wide and 2 m high, its net a metre deep at the ground.
fn goal(parts: &mut Parts, p: &PlacedCourts, end: Vec2, way: f32) {
    let ground = p.point(end, 0.0);
    let at = |x: f32, y: f32, z: f32| ground + Vec3::new(-way * x, y, z);
    let solid = &mut parts.of(WHITE).solid;
    for z in [-1.54, 1.54] {
        solid.prism(at(0.0, -SINK_M, z), at(0.0, 2.04, z), 0.055);
        solid.prism(at(1.0, 0.02, z), at(0.0, 2.0, z), 0.025);
    }
    solid.prism(at(0.0, 2.04, -1.6), at(0.0, 2.04, 1.6), 0.055);
    let mesh = &mut parts.of(WHITE).mesh;
    let back = [
        at(1.0, 0.0, -1.54),
        at(1.0, 0.0, 1.54),
        at(0.0, 2.0, 1.54),
        at(0.0, 2.0, -1.54),
    ];
    mesh.sheet(back, [0.0, 3.08], false);
    for z in [-1.54, 1.54] {
        let side = [
            at(1.0, 0.0, z),
            at(0.0, 0.0, z),
            at(0.0, 2.0, z),
            at(0.0, 2.0, z),
        ];
        mesh.sheet(side, [0.0, 1.0], false);
    }
}

/// The block's fence: chain link between posts at most [`PANEL_M`] apart, under a top rail.
fn fence(parts: &mut Parts, p: &PlacedCourts) {
    let colour = if p.courts.layout == Layout::Tennis {
        GREEN_STEEL
    } else {
        STEEL
    };
    for &[from, to] in &p.fence {
        let long = from.distance(to);
        let n = (long / PANEL_M as f32 - 1e-3).ceil().max(1.0) as usize;
        let at = |k: usize, y: f32| p.point(from.lerp(to, k as f32 / n as f32), y);
        let part = parts.of(colour);
        for k in 0..=n {
            part.solid.prism(at(k, -SINK_M), at(k, FENCE_M), 0.035);
        }
        for k in 0..n {
            part.solid.prism(at(k, FENCE_M), at(k + 1, FENCE_M), 0.025);
            let corners = [
                at(k, 0.03),
                at(k + 1, 0.03),
                at(k + 1, FENCE_M),
                at(k, FENCE_M),
            ];
            let along = [k, k + 1].map(|k| k as f32 / n as f32 * long);
            part.mesh.sheet(corners, along, true);
        }
    }
}

/// What the fly bumps into: a handball court's wall, or a pool, down to its floor (region-local).
pub fn obstacles(p: &PlacedCourts) -> Option<Obstacle> {
    if p.courts.layout.water_m().is_some() {
        const DEEP_M: f32 = 1.0;
        let [x, z] = p.rect.centre;
        let top = f64::from(p.ground_at(Vec2::ZERO));
        return Some(Obstacle::OrientedBox {
            centre_m: DVec3::new(x, top - f64::from(DEEP_M), z),
            half_m: Vec3::new(p.rect.half[0] as f32, DEEP_M, p.rect.half[1] as f32),
            yaw: p.rect.yaw as f32,
        });
    }
    let (foot, size) = p.wall()?;
    let [x, z] = at(&p.rect, [f64::from(foot.x), f64::from(foot.z)]);
    let middle = p.ground_at(Vec2::ZERO) + foot.y + 0.5 * size.y;
    Some(Obstacle::OrientedBox {
        centre_m: DVec3::new(x, f64::from(middle), z),
        half_m: size / 2.0,
        yaw: p.rect.yaw as f32,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::settlement::city::courts::Look;

    fn block(layout: Layout, half: [f64; 2], count: [u8; 2]) -> (OrientedRect, Courts) {
        (
            OrientedRect {
                centre: [500.0, -300.0],
                half,
                yaw: 0.5,
            },
            Courts {
                layout,
                look: Look::Green,
                count,
                fenced: false,
            },
        )
    }

    fn level(layout: Layout, half: [f64; 2], count: [u8; 2]) -> PlacedCourts {
        let (rect, courts) = block(layout, half, count);
        PlacedCourts::new(rect, courts, |_, _| 12.0, |_, _| false)
    }

    /// The least and greatest corners of a model's part of `colour`, solid and sheets.
    fn bounds(parts: &[Part], colour: Colour) -> (Vec3, Vec3) {
        let part = parts.iter().find(|p| p.colour == colour).unwrap();
        part.solid
            .positions()
            .iter()
            .chain(part.mesh.corners.iter().flatten())
            .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), &p| {
                (lo.min(p), hi.max(p))
            })
    }

    /// Three tennis courts side by side have a net each, 3 feet high in the middle, and a fence
    /// round them all but for one gate.
    #[test]
    fn tennis_courts_have_nets_and_a_fence_with_a_gate() {
        let p = level(Layout::Tennis, [18.0, 25.5], [1, 3]);
        let parts = model(&p);
        let nets = &parts.iter().find(|p| p.colour == NET).unwrap().mesh;
        assert_eq!(nets.corners.len(), 3 * 6);
        let lowest_top = nets
            .corners
            .iter()
            .map(|c| c[2].y.min(c[3].y))
            .fold(f32::MAX, f32::min);
        assert!((lowest_top - 0.914).abs() < 1e-3, "{lowest_top}");
        assert!(nets.corners.iter().flatten().all(|c| c.x.abs() < 1e-3));
        let (round, fence) = (4.0 * (18.0 + 25.5), p.fence_m());
        assert!((round - 3.1..round - 2.5).contains(&fence), "{fence}");
        let (lo, hi) = bounds(&parts, GREEN_STEEL);
        assert!((hi.x - 18.0).abs() < 0.1 && (lo.z + 25.5).abs() < 0.1);
        assert!((hi.y - FENCE_M).abs() < 0.1 && (lo.y + SINK_M).abs() < 0.1);
    }

    /// No fence stands between a block and what is next to it.
    #[test]
    fn a_fence_leaves_out_the_side_against_a_neighbour() {
        let (rect, courts) = block(Layout::Tennis, [18.0, 8.5], [1, 1]);
        let (s, c) = rect.yaw.sin_cos();
        let beside = |x: f64, z: f64| {
            let d = [x - rect.centre[0], z - rect.centre[1]];
            d[0] * s + d[1] * c > 8.5
        };
        let p = PlacedCourts::new(rect, courts, |_, _| 0.0, beside);
        assert!(p.fence.iter().all(|[a, b]| a.y < 8.4 || b.y < 8.4));
        assert!((p.fence_m() - (106.0 - 36.0 - 3.0)).abs() < 0.5);
    }

    /// A basketball court has a hoop 10 feet up at each end, over the court, and no fence; half a
    /// court has the one at its start.
    #[test]
    fn hoops_hang_ten_feet_up_over_the_court() {
        for (layout, half, far) in [
            (Layout::Basketball, [15.0, 8.5], true),
            (Layout::HalfCourt, [7.0, 7.5], false),
        ] {
            let p = level(layout, half, [1, 1]);
            assert!(p.fence.is_empty());
            let parts = model(&p);
            let (lo, hi) = bounds(&parts, RIM);
            let start = p.courts.start_m(p.rect.half) as f32;
            let end = if far { -14.325 } else { start - 7.0 };
            assert!((lo.x - (end + 1.2)).abs() < 0.1, "{layout:?} {lo}");
            assert_eq!(hi.x > 10.0, far, "{layout:?} {hi}");
            assert!((lo.y - 3.03).abs() < 0.05, "{lo}");
            let (lo, hi) = bounds(&parts, STEEL);
            assert!(-lo.x <= p.rect.half[0] as f32 + 0.1 && hi.x <= -lo.x + 0.1);
        }
    }

    /// A one-wall court's wall stands across the block's start, and in the middle of a pair's,
    /// where the fly bumps into it.
    #[test]
    fn a_handball_wall_is_solid() {
        for (layout, half, at_x) in [
            (Layout::Handball, [6.5, 11.4], -5.97 - 0.15),
            (Layout::HandballPair, [13.0, 11.4], 0.0),
        ] {
            let p = level(layout, half, [1, 3]);
            let (lo, hi) = bounds(&model(&p), CONCRETE);
            assert!(((lo.x + hi.x) / 2.0 - at_x).abs() < 0.01, "{lo} {hi}");
            assert!((hi.y - 4.88).abs() < 1e-3 && (hi.z - 11.4).abs() < 1e-3);
            let Some(Obstacle::OrientedBox {
                centre_m, half_m, ..
            }) = obstacles(&p)
            else {
                panic!("a wall");
            };
            assert!((centre_m.y - 14.44).abs() < 1e-3);
            assert!((half_m.z - 11.4).abs() < 1e-3);
            let from = DVec2::new(centre_m.x - 500.0, centre_m.z + 300.0);
            assert!((from.length() - f64::from(at_x.abs())).abs() < 0.01);
        }
        assert!(obstacles(&level(Layout::Tennis, [18.0, 8.5], [1, 1])).is_none());
    }

    /// Goals stand on a handball court's end lines, 2 m high.
    #[test]
    fn team_handball_has_two_goals() {
        let (lo, hi) = bounds(
            &model(&level(Layout::TeamHandball, [21.5, 11.0], [1, 1])),
            WHITE,
        );
        assert!((hi.x - 21.0).abs() < 0.1 && (lo.x + 21.0).abs() < 0.1);
        assert!((hi.y - 2.1).abs() < 0.05);
    }

    /// Every piece follows sloping ground, from the ground at the block's middle.
    #[test]
    fn the_pieces_follow_the_ground() {
        let (rect, courts) = block(Layout::Tennis, [18.0, 25.5], [1, 3]);
        // A slope of 1 in 20 along the block's own z axis.
        let (s, c) = rect.yaw.sin_cos();
        let ground = |x: f64, z: f64| {
            (0.05 * ((x - rect.centre[0]) * s + (z - rect.centre[1]) * c)) as f32 + 40.0
        };
        let p = PlacedCourts::new(rect, courts, ground, |_, _| false);
        assert!((p.transform(DVec2::ZERO).translation.y - 40.0).abs() < 0.01);
        for part in model(&p) {
            for corner in part.mesh.corners.iter().flatten() {
                let above = corner.y - 0.05 * corner.z;
                assert!((0.0..FENCE_M + 0.01).contains(&above), "{corner}");
            }
        }
    }
}
