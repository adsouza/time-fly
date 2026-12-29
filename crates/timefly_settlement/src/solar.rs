//! What stands on a solar farm ([`timefly_core::settlement::solar`]): rows of panels, troughs of
//! mirrors, and mirrors on posts round a tower.
//!
//! The rows are the ones that the terrain's paint draws ([`Rows`]), taken a square at a time
//! ([`runs`], [`mirrors`]). A square's rows of one kind are in a frame of their own: +X runs along
//! them, +Y is up, and the frame is turned by [`Stand::yaw`] about the square's middle.
use crate::farm_machines::{Colour, Parts};
use crate::prelude::*;
use crate::wind_models::turned;
use bevy_asset::RenderAssetUsages;
use bevy_math::DVec3;
use bevy_mesh::{Indices, Mesh, PrimitiveTopology};
use std::f32::consts::TAU;
use timefly_core::region::land_cover::Survey;
use timefly_core::settlement::solar::{BLOCK_M, Kind, ROAD_M, Rows, in_road};

/// A row stands or not by lengths of this (m).
const SLOT_M: f64 = 10.0;
/// A straight piece of a row is at most this long (m), and is off the ground's shape by at most
/// this (m).
const PIECE_M: f64 = 60.0;
const BENT_M: f32 = 0.15;
/// One picture of the panels goes this far along a row (m).
const PICTURE_M: f32 = 4.2;
/// Up to this much of the picture is the panels' face, and past [`BACK_FROM`] their back.
pub const FACE_TO: f32 = 0.75;
pub const BACK_FROM: f32 = 0.8;
/// How far the trackers and troughs turn at most (radians).
const MOST_TURNED: f32 = 0.8;
/// A trough's mouth, and its mirror's focal length (m).
const MOUTH_M: f32 = 5.76;
const FOCUS_M: f32 = 1.71;
/// Mirrors shine at a tower no further than this (m).
const SHINES_M: f64 = 2_500.0;

const STEEL: Colour = [150, 154, 158];
const CABIN: Colour = [214, 216, 212];
const CONCRETE: Colour = [178, 174, 166];
const PIPE: Colour = [206, 206, 200];

/// The solar fields that come into a square.
pub struct Fields(Vec<([Vec2; 3], Rows, f32)>);

/// A square of the region.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Square {
    pub middle: DVec2,
    pub side: f64,
}

impl Square {
    fn holds(&self, p: DVec2) -> bool {
        let off = p - self.middle;
        let half = self.side / 2.;
        off.cmpge(DVec2::splat(-half)).all() && off.cmplt(DVec2::splat(half)).all()
    }
}

impl Fields {
    pub fn new(survey: &Survey, square: Square) -> Fields {
        let reach = DVec2::splat(square.side / 2. + SLOT_M);
        let [lo, hi] = [square.middle - reach, square.middle + reach].map(|v| v.as_vec2());
        Fields(survey.solar_fields(lo, hi))
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The rows at `p`: those that the paint shows.
    pub(crate) fn at(&self, p: DVec2) -> Option<Rows> {
        let p = p.as_vec2();
        let mut best: Option<(Rows, f32)> = None;
        for ([a, b, c], rows, rank) in &self.0 {
            let side = |a: Vec2, b: Vec2| (b - a).perp_dot(p - a);
            let [u, v, w] = [side(*a, *b), side(*b, *c), side(*c, *a)];
            let inside = u.min(v).min(w) >= 0. || u.max(v).max(w) <= 0.;
            if inside && best.is_none_or(|(_, r)| *rank < r) {
                best = Some((*rows, *rank));
            }
        }
        best.map(|(rows, _)| rows)
    }

    /// The different rows in them.
    fn kinds(&self) -> Vec<Rows> {
        let mut out: Vec<Rows> = Vec::new();
        for (_, rows, _) in &self.0 {
            if !out.contains(rows) {
                out.push(*rows);
            }
        }
        out
    }
}

/// Along the rows, and across them.
fn axes(rows: Rows) -> [DVec2; 2] {
    let along = DVec2::from_angle(f64::from(rows.axis_deg).to_radians());
    [along, along.perp()]
}

/// A length of one row without a gap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Run {
    pub row: i64,
    /// From where to where along it (m), from the region's origin.
    pub from: f64,
    pub to: f64,
}

/// The rows of panels or troughs whose lengths have their middles in `square`.
pub fn runs(fields: &Fields, square: Square) -> Vec<(Rows, Vec<Run>)> {
    let kinds = fields.kinds().into_iter();
    let kinds = kinds.filter(|rows| rows.kind != Kind::Mirrors);
    kinds
        .map(|rows| (rows, runs_of(fields, square, rows)))
        .filter(|(_, runs)| !runs.is_empty())
        .collect()
}

fn runs_of(fields: &Fields, square: Square, rows: Rows) -> Vec<Run> {
    let [along, across] = axes(rows);
    let [u, v] = [along, across].map(|a| a.dot(square.middle));
    let reach = square.side / 2. * std::f64::consts::SQRT_2;
    let pitch = rows.pitch_m();
    let mut out: Vec<Run> = Vec::new();
    for row in ((v - reach) / pitch).floor() as i64..=((v + reach) / pitch) as i64 {
        let middle = across * rows.middle_m(row);
        // The lengths of a block start from its road's far side.
        let slot = |k: i64| {
            let per = ((BLOCK_M - ROAD_M) / SLOT_M) as i64;
            k.div_euclid(per) as f64 * BLOCK_M + ROAD_M + k.rem_euclid(per) as f64 * SLOT_M
        };
        let shares = (BLOCK_M - ROAD_M) / SLOT_M / BLOCK_M;
        let first = ((u - reach) * shares).floor() as i64 - 1;
        let last = ((u + reach) * shares).ceil() as i64 + 1;
        for from in (first..=last).map(slot) {
            let at = |s: f64| middle + along * (from + s);
            let stands = square.holds(at(SLOT_M / 2.))
                && [0.5, SLOT_M - 0.5]
                    .iter()
                    .all(|s| fields.at(at(*s)) == Some(rows));
            if !stands {
                continue;
            }
            let to = from + SLOT_M;
            match out.last_mut() {
                Some(run) if run.row == row && (run.to - from).abs() < 0.01 => run.to = to,
                _ => out.push(Run { row, from, to }),
            }
        }
    }
    out
}

/// How the rows of a square stand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    pub rows: Rows,
    pub middle: DVec2,
    /// How far they lean toward +Z (radians).
    pub lean: f32,
}

impl Stand {
    /// On the hemisphere of latitude `lat`, with the sun toward `sun`.
    pub fn new(rows: Rows, middle: DVec2, lat: f64, sun: Vec3) -> Stand {
        let across = axes(rows)[1].as_vec2();
        let lean = match rows.kind {
            // Toward the equator. The region's +z is south.
            Kind::Fixed => {
                let tilt = (0.75 * lat.abs() as f32).clamp(10., 32.).to_radians();
                let side = across.y * lat.signum() as f32;
                if side < -1e-3 { -tilt } else { tilt }
            }
            _ => {
                let side = across.dot(Vec2::new(sun.x, sun.z));
                side.atan2(sun.y).clamp(-MOST_TURNED, MOST_TURNED)
            }
        };
        Stand { rows, middle, lean }
    }

    pub fn yaw(&self) -> f32 {
        -f32::from(self.rows.axis_deg).to_radians()
    }

    fn own(&self, along: f64, across: f64) -> Vec2 {
        let [x, z] = axes(self.rows);
        Vec2::new(
            (along - x.dot(self.middle)) as f32,
            (across - z.dot(self.middle)) as f32,
        )
    }

    /// Half how wide a row is over its slope (m), and its middle's height over the ground.
    pub(crate) fn face(&self) -> (f32, f32) {
        match self.rows.kind {
            Kind::Fixed => {
                let half = 0.5 * self.rows.width_m() as f32 / self.lean.cos();
                (half, 0.7 + half * self.lean.sin().abs())
            }
            Kind::Tracked => (1.2, 1.55),
            Kind::Troughs => (0.5 * MOUTH_M, 3.1),
            Kind::Mirrors => (0., 0.),
        }
    }
}

/// A straight piece of a row, by its ends in the square's own frame, on the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub ends: [Vec3; 2],
    /// Whether it floats.
    pub afloat: bool,
}

/// The pieces of `runs` over a ground of a `height` (m, and whether it is water) at each place.
/// Heights are counted from `base`.
pub fn pieces(
    stand: &Stand,
    runs: &[Run],
    base: f32,
    height: impl Fn(DVec2) -> (f32, bool),
) -> Vec<Piece> {
    let [along, across] = axes(stand.rows);
    let mut out = Vec::new();
    for run in runs {
        let v = stand.rows.middle_m(run.row);
        let count = ((run.to - run.from) / SLOT_M).round() as usize;
        let points: Vec<(Vec3, bool)> = (0..=count)
            .map(|k| {
                let u = run.from + k as f64 * SLOT_M;
                let (y, afloat) = height(along * u + across * v);
                let own = stand.own(u, v);
                (Vec3::new(own.x, y - base, own.y), afloat)
            })
            .collect();
        let mut from = 0;
        while from < count {
            let straight = |to: usize| {
                let [(a, _), (b, _)] = [points[from], points[to]];
                (from + 1..to).all(|k| {
                    let share = (k - from) as f32 / (to - from) as f32;
                    (points[k].0.y - a.y.lerp(b.y, share)).abs() < BENT_M
                })
            };
            let most = (from + (PIECE_M / SLOT_M) as usize).min(count);
            let to = (from + 1..=most)
                .rev()
                .find(|to| straight(*to))
                .unwrap_or(from + 1);
            out.push(Piece {
                ends: [points[from].0, points[to].0],
                afloat: points[from].1 && points[to].1,
            });
            from = to;
        }
    }
    out
}

/// Four-cornered faces with their normals and their places in a picture.
#[derive(Default)]
struct Faces {
    at: Vec<Vec3>,
    normals: Vec<Vec3>,
    uvs: Vec<Vec2>,
    indices: Vec<u32>,
}

impl Faces {
    /// Corners against the clock as seen from ahead, with the normals there.
    fn quad(&mut self, at: [Vec3; 4], normals: [Vec3; 4], uvs: [Vec2; 4]) {
        let base = self.at.len() as u32;
        self.at.extend(at);
        self.normals.extend(normals);
        self.uvs.extend(uvs);
        self.indices
            .extend([0, 1, 2, 0, 2, 3].map(|k: u32| base + k));
    }

    /// The same from ahead and from behind, where the picture is `back`.
    fn sheet(&mut self, at: [Vec3; 4], normals: [Vec3; 4], uvs: [Vec2; 4], back: [Vec2; 4]) {
        self.quad(at, normals, uvs);
        let turned = |k: usize| [0, 3, 2, 1][k];
        self.quad(
            std::array::from_fn(|k| at[turned(k)]),
            std::array::from_fn(|k| -normals[turned(k)]),
            std::array::from_fn(|k| back[turned(k)]),
        );
    }

    fn mesh(self) -> Mesh {
        let list = PrimitiveTopology::TriangleList;
        Mesh::new(list, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.at)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
            .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// The panels, or the troughs' mirrors, of these pieces.
pub fn faces_mesh(stand: &Stand, pieces: &[Piece]) -> Mesh {
    let mut out = Faces::default();
    let (half, up) = stand.face();
    let lean = Quat::from_rotation_x(stand.lean);
    // From its edge at -Z over to the one at +Z: where, and which way it looks.
    let outline: Vec<(Vec3, Vec3)> = if stand.rows.kind == Kind::Troughs {
        const CUTS: usize = 6;
        let point = |k: usize| {
            let z = half * (2. * k as f32 / CUTS as f32 - 1.);
            let normal = Vec3::new(0., 1., -z / (2. * FOCUS_M)).normalize();
            (Vec3::new(0., z * z / (4. * FOCUS_M) - 0.5, z), normal)
        };
        (0..=CUTS).map(point).collect()
    } else {
        vec![(Vec3::Z * -half, Vec3::Y), (Vec3::Z * half, Vec3::Y)]
    };
    let steps = (outline.len() - 1) as f32;
    for piece in pieces {
        let up = if piece.afloat { up - 0.3 } else { up };
        let [a, b] = piece.ends.map(|e| e + Vec3::Y * up);
        let along = [a.x, b.x].map(|x| x / PICTURE_M);
        for (k, pair) in outline.windows(2).enumerate() {
            let [(p, n), (q, m)] = [pair[0], pair[1]].map(|(p, n)| (lean * p, lean * n));
            let [low, high] = [k, k + 1].map(|k| k as f32 / steps);
            let place = |from: f32, to: f32| {
                let [v, w] = [low, high].map(|s| from + s * (to - from));
                [
                    Vec2::new(along[0], v),
                    Vec2::new(along[0], w),
                    Vec2::new(along[1], w),
                    Vec2::new(along[1], v),
                ]
            };
            out.sheet(
                [a + p, a + q, b + q, b + p],
                [n, m, m, n],
                place(0., FACE_TO),
                place(BACK_FROM + 0.05, 0.95),
            );
        }
    }
    out.mesh()
}

/// Whether a cabin stands at the start of this run, by the road.
fn has_cabin(rows: Rows, run: &Run) -> bool {
    const EVERY: i64 = 24;
    let block = (run.from / BLOCK_M).floor() as i64;
    rows.kind != Kind::Troughs
        && run.row.rem_euclid(EVERY) == (block * 7).rem_euclid(EVERY)
        && in_road(run.from - 0.5)
}

/// What the rows stand on, and the cabins by the roads. `None` where all of them float.
pub fn frames_mesh(stand: &Stand, runs: &[Run], pieces: &[Piece]) -> Option<Mesh> {
    let mut parts = Parts::default();
    let (half, up) = stand.face();
    let lean = Quat::from_rotation_x(stand.lean);
    let steel = parts.of(STEEL);
    for piece in pieces.iter().filter(|p| !p.afloat) {
        let [a, b] = piece.ends;
        let way = b - a;
        let bar = |b: &mut timefly_geom::Builder, off: Vec3, size: f32| {
            let turn = Quat::from_rotation_arc(Vec3::X, way.normalize());
            let middle = a + way / 2. + off;
            b.cuboid(middle, Vec3::new(way.length(), size, size), turn);
        };
        let mut post = |at: Vec3, off: Vec3, size: f32| {
            let foot = at + Vec3::new(0., -0.6, off.z);
            let height = off.y + 0.6;
            steel.cuboid(
                foot + Vec3::Y * height / 2.,
                Vec3::new(size, height, size),
                Quat::IDENTITY,
            );
        };
        let axle = Vec3::Y * up;
        let every = match stand.rows.kind {
            Kind::Troughs => 10.,
            _ => 5.,
        };
        let count = (way.x / every).round() as usize;
        for k in 0..count {
            let at = a + way * ((k as f32 + 0.5) / count as f32);
            match stand.rows.kind {
                Kind::Fixed => {
                    for z in [-0.6 * half, 0.6 * half] {
                        post(at, axle + lean * Vec3::new(0., -0.1, z), 0.09);
                    }
                }
                Kind::Troughs => post(at, axle - Vec3::Y * 1.05, 0.3),
                _ => post(at, axle - Vec3::Y * 0.1, 0.13),
            }
        }
        match stand.rows.kind {
            Kind::Fixed => {
                for z in [-0.6 * half, 0.6 * half] {
                    bar(steel, axle + lean * Vec3::new(0., -0.07, z), 0.08);
                }
            }
            Kind::Troughs => {
                bar(steel, axle + lean * (Vec3::Y * -0.75), 0.45);
                bar(steel, axle + lean * (Vec3::Y * (FOCUS_M - 0.5)), 0.12);
            }
            _ => bar(steel, axle - Vec3::Y * 0.09, 0.13),
        }
    }
    let ground = |x: f32, z: f32| {
        let near = |p: &&Piece| (p.ends[0].x - x).abs() < 0.1 && (p.ends[0].z - z).abs() < 0.1;
        pieces.iter().find(near).filter(|p| !p.afloat)
    };
    for run in runs.iter().filter(|run| has_cabin(stand.rows, run)) {
        let own = stand.own(run.from, stand.rows.middle_m(run.row));
        if let Some(piece) = ground(own.x, own.y) {
            let foot = piece.ends[0];
            let at = [foot.x - 1.9, foot.y + 1.2, foot.z];
            parts.block(CABIN, at, [2.4, 3.0, 6.1]);
        }
    }
    let empty = pieces.iter().all(|p| p.afloat);
    (!empty).then(|| parts.mesh())
}

/// Boxes about the solid parts of the rows: middles and half sizes.
pub fn solid(stand: &Stand, runs: &[Run], pieces: &[Piece]) -> Vec<(Vec3, Vec3)> {
    const LONG_M: f32 = 12.0;
    const CUTS: usize = 3;
    let mut out = Vec::new();
    let (half, up) = stand.face();
    for piece in pieces {
        let [a, b] = piece.ends;
        let count = ((b - a).x / LONG_M).ceil().max(1.);
        let size = (b - a) / count / 2.;
        for k in 0..count as usize {
            let at = a + (b - a) * ((k as f32 + 0.5) / count) + Vec3::Y * up;
            // Steps up the slope, close under the face.
            for c in 0..CUTS {
                let step = half / CUTS as f32;
                let z = (2 * c + 1) as f32 * step - half;
                let centre = at + Quat::from_rotation_x(stand.lean) * Vec3::Z * z;
                let own = Vec3::new(
                    size.x,
                    step * stand.lean.sin().abs() + size.y.abs() + 0.04,
                    step * stand.lean.cos(),
                );
                out.push((centre, own));
            }
        }
    }
    for run in runs.iter().filter(|run| has_cabin(stand.rows, run)) {
        let own = stand.own(run.from, stand.rows.middle_m(run.row));
        let foot = pieces.iter().map(|p| p.ends[0]);
        let near = |p: &Vec3| (p.x - own.x).abs() < 0.1 && (p.z - own.y).abs() < 0.1;
        if let Some(foot) = foot.into_iter().find(near) {
            let centre = foot + Vec3::new(-1.9, 1.2, 0.);
            out.push((centre, Vec3::new(1.2, 1.5, 3.05)));
        }
    }
    out
}

/// A tower that mirrors shine at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tower {
    pub at: DVec2,
    pub height: f32,
}

impl Tower {
    /// The side (m) of the mirrors about it.
    fn mirror_m(self) -> f32 {
        match self.height {
            110.0.. => 10.0,
            70.0.. => 6.6,
            _ => 4.4,
        }
    }

    /// The middle of what they heat, over the tower's foot (m).
    pub fn lit_m(self) -> f32 {
        0.9 * self.height
    }
}

/// A flat mirror on a post.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mirror {
    pub at: DVec2,
    pub side: f32,
    /// The tower it shines at.
    pub tower: Option<Tower>,
}

/// The mirrors on posts in `square`: in rings about the nearest of the `towers`, each in the gap
/// of two of the ring before it.
pub fn mirrors(fields: &Fields, square: Square, towers: &[Tower]) -> Vec<Mirror> {
    let stands =
        |p: DVec2| square.holds(p) && fields.at(p).is_some_and(|rows| rows.kind == Kind::Mirrors);
    if !fields.kinds().iter().any(|r| r.kind == Kind::Mirrors) {
        return Vec::new();
    }
    let nearest = |p: DVec2| {
        let far = |t: &&Tower| t.at.distance(p);
        towers.iter().min_by(|a, b| far(a).total_cmp(&far(b)))
    };
    let reach = square.side / 2. * std::f64::consts::SQRT_2;
    let mut out = Vec::new();
    let mut close = false;
    for tower in towers {
        let way = square.middle - tower.at;
        let far = way.length();
        if far > SHINES_M + reach {
            continue;
        }
        close = true;
        let side = tower.mirror_m();
        let gap = f64::from(1.9 * side);
        let half_turn = if far > reach {
            (reach / far).asin()
        } else {
            std::f64::consts::PI
        };
        let mut r = f64::from(0.55 * tower.height);
        let mut ring = 0u32;
        while r < (far + reach).min(SHINES_M) {
            if r > far - reach {
                let count = (std::f64::consts::TAU * r / gap).floor();
                let step = std::f64::consts::TAU / count;
                let shift = f64::from(ring % 2) * 0.5;
                let middle = way.to_angle();
                let first = ((middle - half_turn) / step).floor() as i64;
                let last = ((middle + half_turn) / step).ceil() as i64;
                let whole = (last - first).min(count as i64);
                let ring = (first..first + whole)
                    .map(|k| tower.at + DVec2::from_angle((k as f64 + shift) * step) * r);
                out.extend(
                    ring.filter(|p| stands(*p) && nearest(*p) == Some(tower))
                        .map(|at| Mirror {
                            at,
                            side,
                            tower: Some(*tower),
                        }),
                );
            }
            r += 1.45 * f64::from(side) + 0.012 * r;
            ring += 1;
        }
    }
    if !close {
        // A field whose tower isn't known, or isn't built yet.
        const GAP_M: f64 = 15.0;
        let [lo, hi] = [-1., 1.].map(|s| {
            let edge = (square.middle + s * square.side / 2.) / GAP_M;
            edge.floor().as_i64vec2()
        });
        let grid = (lo.y..=hi.y).flat_map(|j| (lo.x..=hi.x).map(move |i| (i, j)));
        let spots = grid.map(|(i, j)| {
            let shift = (j.rem_euclid(2) as f64) * 0.5;
            DVec2::new(i as f64 + shift, j as f64 + 0.5) * GAP_M
        });
        out.extend(spots.filter(|p| stands(*p)).map(|at| Mirror {
            at,
            side: 8.,
            tower: None,
        }));
    }
    out
}

/// A mirror on its ground: its middle, and which way it faces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Posed {
    pub at: Vec3,
    pub facing: Vec3,
    pub side: f32,
}

impl Mirror {
    /// Relative to `origin`, on ground `y` m high, so that the light from `sun` goes to its
    /// tower's top. `foot` is the height of the tower's foot.
    pub fn posed(&self, origin: DVec3, y: f32, foot: f32, sun: Vec3) -> Posed {
        let up = 0.5 * self.side + 0.9;
        let own = DVec3::new(self.at.x, f64::from(y + up), self.at.y);
        let facing = match self.tower {
            Some(t) => {
                let lit = DVec3::new(t.at.x, f64::from(foot + t.lit_m()), t.at.y);
                ((lit - own).as_vec3().normalize() + sun.normalize()).normalize_or(Vec3::Y)
            }
            None => Vec3::Y,
        };
        Posed {
            at: (own - origin).as_vec3(),
            facing,
            side: self.side,
        }
    }
}

impl Posed {
    fn turn(&self) -> Quat {
        // Level along its own X.
        let level = Vec3::Y.cross(self.facing).normalize_or(Vec3::X);
        Quat::from_mat3(&Mat3::from_cols(
            level,
            self.facing,
            level.cross(self.facing),
        ))
    }
}

/// The mirrors' glass, and their backs.
pub fn mirrors_mesh(posed: &[Posed]) -> Mesh {
    let mut out = Faces::default();
    for p in posed {
        let turn = p.turn();
        let half = 0.5 * p.side;
        let corners = [(-1., -1.), (-1., 1.), (1., 1.), (1., -1.)];
        let at = corners.map(|(x, z)| p.at + turn * Vec3::new(x * half, 0., z * half));
        let uvs = corners.map(|(x, z)| Vec2::new(0.5 + 0.5 * x, 0.5 + 0.5 * z) * FACE_TO);
        let back = corners.map(|(x, _)| Vec2::new(0.5 + 0.5 * x, 0.5 * (BACK_FROM + 1.)));
        out.sheet(at, [p.facing; 4], uvs, back);
    }
    out.mesh()
}

/// What the mirrors stand on.
pub fn posts_mesh(posed: &[Posed]) -> Mesh {
    let mut parts = Parts::default();
    let steel = parts.of(STEEL);
    for p in posed {
        let height = 0.5 * p.side + 1.5;
        let thick = 0.05 * p.side;
        let post = Vec3::new(thick, height, thick);
        // Behind the glass: two bars, the tube that carries them, and the post under it.
        let behind = |m: f32| p.at - p.facing * m;
        steel.cuboid(
            behind(0.25 + thick) - Vec3::Y * 0.5 * (height - thick),
            post,
            Quat::IDENTITY,
        );
        let turn = p.turn();
        let tube = Vec3::new(0.7 * p.side, thick, thick);
        steel.cuboid(behind(0.2 + 0.6 * thick), tube, turn);
        for across in [-0.28, 0.28] {
            let size = Vec3::new(0.12, 0.2, 0.94 * p.side);
            let off = turn * Vec3::X * across * p.side;
            steel.cuboid(behind(0.15) + off, size, turn);
        }
    }
    parts.mesh()
}

/// Boxes about the mirrors.
pub fn mirrors_solid(posed: &[Posed]) -> impl Iterator<Item = (Vec3, Vec3)> {
    posed.iter().flat_map(|p| {
        const CUTS: usize = 3;
        let axes = Mat3::from_quat(p.turn());
        let step = 0.5 * p.side / CUTS as f32;
        (0..CUTS).map(move |c| {
            let z = (2 * c + 1) as f32 * step - 0.5 * p.side;
            let half = axes.x_axis.abs() * 0.5 * p.side + axes.z_axis.abs() * step;
            (p.at + axes.z_axis * z, half + 0.05)
        })
    })
}

/// A tower: its shaft, and the part at its top that the mirrors light.
pub struct TowerModel {
    pub shaft: Mesh,
    pub lit: Mesh,
    /// Boxes about its solid parts: middles and half sizes.
    pub solid: Vec<(Vec3, Vec3)>,
}

pub fn tower_model(height: f32) -> TowerModel {
    const SIDES: usize = 24;
    let mut shaft = Parts::default();
    let h = height;
    let (foot, neck) = (0.046 * h, 0.034 * h);
    turned(
        shaft.of(CONCRETE),
        &[
            (-3., foot),
            (0., foot),
            (0.45 * h, 0.038 * h),
            (0.84 * h, neck),
            (0.84 * h, 0.),
        ],
        SIDES,
        Vec3::ZERO,
    );
    turned(
        shaft.of(CABIN),
        &[
            (0.965 * h, 0.),
            (0.965 * h, 0.034 * h),
            (0.985 * h, 0.034 * h),
            (h, 0.012 * h),
            (h, 0.),
        ],
        SIDES,
        Vec3::ZERO,
    );
    let mut lit = Parts::default();
    turned(
        lit.of([255, 250, 235]),
        &[
            (0.838 * h, 0.),
            (0.838 * h, 0.036 * h),
            (0.966 * h, 0.036 * h),
            (0.966 * h, 0.),
        ],
        SIDES,
        Vec3::ZERO,
    );
    // The hall with the turbine, and the tanks of hot salt.
    let hall = Vec3::new(0.16 * h, 0.05 * h, 0.09 * h);
    let at = Vec3::new(0.17 * h, 0.5 * hall.y - 1.5, 0.);
    shaft.block(CABIN, at.into(), (hall + Vec3::Y * 3.).into());
    let mut solid = vec![(at, (hall + Vec3::Y * 3.) / 2.)];
    if h > 100. {
        for z in [-0.14, 0.14] {
            let (r, tall) = (0.055 * h, 0.05 * h);
            let middle = Vec3::new(-0.06 * h, 0., z * h);
            turned(
                shaft.of(PIPE),
                &[(-3., r), (tall, r), (1.25 * tall, 0.)],
                SIDES,
                middle,
            );
            let half = Vec3::new(0.9 * r, 0.55 * tall, 0.9 * r);
            solid.push((middle + Vec3::Y * half.y, half));
        }
    }
    const STAGES: usize = 8;
    for k in 0..STAGES {
        let step = h / STAGES as f32;
        let wide = 0.94 * foot.lerp(neck, k as f32 / STAGES as f32);
        let middle = Vec3::Y * step * (k as f32 + 0.5);
        solid.push((middle, Vec3::new(wide, step / 2., wide)));
    }
    TowerModel {
        shaft: shaft.mesh(),
        lit: lit.mesh(),
        solid,
    }
}

/// The colour (linear) of the panels' picture at `u` along a row and `v` across it: the face up
/// to [`FACE_TO`], and the back.
pub fn panel_texel(u: f32, v: f32) -> [f32; 3] {
    const FRAME: [f32; 3] = [0.42, 0.44, 0.46];
    const LINE: [f32; 3] = [0.07, 0.085, 0.115];
    if v > 0.5 * (FACE_TO + BACK_FROM) {
        return [0.36, 0.37, 0.38];
    }
    // Two panels up the slope, four along it, of 6 by 12 cells.
    let [x, y] = [u * 4., v / FACE_TO * 2.];
    let [px, py] = [x.fract(), y.fract()];
    let edge = |p: f32| p.min(1. - p);
    if edge(px) < 0.018 || edge(py) < 0.012 {
        return FRAME;
    }
    let cell = edge((px * 6.).fract()).min(edge((py * 12.).fract()) * 0.9);
    if cell < 0.06 {
        return LINE;
    }
    // No two panels are of quite the same blue.
    let shade = 1. + 0.12 * (TAU * (0.37 * x.floor() + 0.61 * y.floor())).sin();
    [0.010, 0.017, 0.046].map(|c| c * shade)
}

/// The same of the mirrors' picture: a sky, paler toward the ground, in facets, and a back.
pub fn mirror_texel(u: f32, v: f32) -> [f32; 3] {
    const HIGH: Vec3 = Vec3::new(0.13, 0.20, 0.32);
    const LOW: Vec3 = Vec3::new(0.33, 0.37, 0.41);
    const GAP: [f32; 3] = [0.05, 0.055, 0.06];
    if v > 0.5 * (FACE_TO + BACK_FROM) {
        return [0.36, 0.37, 0.38];
    }
    let edge = |p: f32| p.fract().min(1. - p.fract());
    if edge(u * 4.) < 0.022 || edge(v / FACE_TO * 4.) < 0.022 {
        return GAP;
    }
    HIGH.lerp(LOW, (v / FACE_TO).powi(2)).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_mesh::VertexAttributeValues;

    const SUN: Vec3 = Vec3::new(-0.72, 0.42, 0.52);

    fn rows(kind: Kind, axis: u8) -> Rows {
        Rows::at(kind, axis, 37.)
    }

    /// A field from `lo` to `hi`.
    fn field(kind: Kind, axis: u8, lo: f32, hi: f32) -> Fields {
        let [a, b, c, d] = [(lo, lo), (hi, lo), (hi, hi), (lo, hi)].map(Vec2::from);
        let rows = rows(kind, axis);
        Fields(vec![([a, b, c], rows, -2.), ([a, c, d], rows, -2.)])
    }

    const SQUARE: Square = Square {
        middle: DVec2::new(128., 128.),
        side: 256.,
    };

    fn points(mesh: &Mesh) -> Vec<Vec3> {
        let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no points");
        };
        at.iter().map(|p| Vec3::from(*p)).collect()
    }

    #[test]
    fn rows_fill_their_field_but_for_the_roads() {
        for axis in [0, 30, 90, 179] {
            let fields = field(Kind::Fixed, axis, -500., 500.);
            let all = runs(&fields, SQUARE);
            let [(rows, runs)] = &all[..] else {
                panic!("{axis}: {}", all.len());
            };
            let long: f64 = runs.iter().map(|r| r.to - r.from).sum();
            let share = long * rows.pitch_m() / 256f64.powi(2);
            let whole = 1. - ROAD_M / BLOCK_M;
            assert!((share - whole).abs() < 0.06, "{axis}: {share}");
            for run in runs {
                assert!(
                    !in_road(run.from + 0.1) && !in_road(run.to - 0.1),
                    "{run:?}"
                );
            }
        }
        // Next to a field of its own, two squares share no row's length.
        let fields = field(Kind::Tracked, 90, -500., 500.);
        let [a, b] = [128., 384.].map(|x| {
            let square = Square {
                middle: DVec2::new(x, 128.),
                side: 256.,
            };
            runs(&fields, square)[0].1.clone()
        });
        let clash = |r: &Run| {
            b.iter()
                .any(|s| r.row == s.row && r.from < s.to - 0.1 && s.from < r.to - 0.1)
        };
        assert!(!a.iter().any(clash));
    }

    #[test]
    fn a_row_stays_in_its_field() {
        let fields = field(Kind::Fixed, 20, 40., 170.);
        for (rows, runs) in runs(&fields, SQUARE) {
            let [along, across] = axes(rows);
            for run in runs {
                for u in [run.from + 1., run.to - 1.] {
                    let p = along * u + across * rows.middle_m(run.row);
                    assert!(p.min_element() > 39.9 && p.max_element() < 170.1, "{p}");
                }
            }
        }
    }

    #[test]
    fn panels_lean_to_the_sun_and_follow_the_ground() {
        // From east to west in the north and the south, and turning about north to south.
        let lean = |kind, axis, lat| Stand::new(rows(kind, axis), DVec2::ZERO, lat, SUN);
        let looks =
            |s: Stand| Quat::from_rotation_y(s.yaw()) * Quat::from_rotation_x(s.lean) * Vec3::Y;
        assert!(looks(lean(Kind::Fixed, 0, 40.)).z > 0.3);
        assert!(looks(lean(Kind::Fixed, 0, -40.)).z < -0.3);
        for kind in [Kind::Tracked, Kind::Troughs] {
            // The sun is in the west.
            assert!(looks(lean(kind, 90, 20.)).x < -0.3);
        }
        let stand = lean(Kind::Fixed, 0, 40.);
        let fields = field(Kind::Fixed, 0, -500., 500.);
        let runs = &runs(&fields, SQUARE)[0].1;
        let slope = |p: DVec2| (0.05 * p.x as f32, false);
        let level = pieces(&stand, runs, 0., slope);
        let long = level.iter().map(|p| p.ends[1].x - p.ends[0].x);
        assert!(long.fold(0., f32::max) > 50.);
        for piece in &level {
            for end in piece.ends {
                assert!((end.y - 0.05 * end.x).abs() < 1e-2);
            }
        }
        let bumpy = |p: DVec2| ((p.x as f32 / 9.).sin(), false);
        assert!(pieces(&stand, runs, 0., bumpy).len() > 2 * level.len());
        let faces = points(&faces_mesh(&stand, &level));
        let low = faces.iter().map(|p| p.y - 0.05 * p.x);
        let (low, high) = low.fold((9f32, 0f32), |(l, h), y| (l.min(y), h.max(y)));
        assert!(
            (0.6..0.8).contains(&low) && (2.0..3.2).contains(&high),
            "{low} {high}"
        );
    }

    #[test]
    fn faces_are_wound_the_way_they_look() {
        let stand = Stand::new(rows(Kind::Troughs, 90), DVec2::ZERO, 37., SUN);
        let piece = Piece {
            ends: [Vec3::ZERO, Vec3::X * 10.],
            afloat: false,
        };
        let posed = Posed {
            at: Vec3::Y * 6.,
            facing: Vec3::new(0.3, 0.8, 0.2).normalize(),
            side: 10.,
        };
        for mesh in [faces_mesh(&stand, &[piece]), mirrors_mesh(&[posed])] {
            let at = points(&mesh);
            let Some(VertexAttributeValues::Float32x3(normals)) =
                mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
            else {
                panic!("no normals");
            };
            let corners: Vec<usize> = mesh.indices().unwrap().iter().collect();
            for t in corners.as_chunks::<3>().0 {
                let [a, b, c] = t.map(|k| at[k]);
                let own = (b - a).cross(c - a);
                assert!(own.dot(normals[t[0]].into()) > 0., "{t:?}");
            }
        }
    }

    #[test]
    fn mirrors_send_the_sun_to_their_tower() {
        let tower = Tower {
            at: DVec2::new(-300., 100.),
            height: 140.,
        };
        let fields = field(Kind::Mirrors, 0, -900., 900.);
        let all = mirrors(&fields, SQUARE, &[tower]);
        // As much of the ground as the paint has.
        let share = all.len() as f64 * 100. / 256f64.powi(2);
        assert!((0.25..0.45).contains(&share), "{share}");
        for m in &all {
            assert!(SQUARE.holds(m.at));
            let posed = m.posed(DVec3::ZERO, 5., 2., SUN);
            let sun = SUN.normalize();
            let away = 2. * sun.dot(posed.facing) * posed.facing - sun;
            let lit = Vec3::new(-300., 2. + tower.lit_m(), 100.);
            assert!(away.angle_between(lit - posed.at) < 0.01);
        }
        for (k, a) in all.iter().enumerate() {
            let near = |b: &Mirror| a.at.distance(b.at) < 9.;
            assert!(!all[k + 1..].iter().any(near));
        }
        assert!(mirrors_solid(&[all[0].posed(DVec3::ZERO, 0., 0., SUN)]).count() == 3);
        // Without a tower they lie flat.
        let flat = mirrors(&fields, SQUARE, &[]);
        assert!(flat.len() > 150 && flat.iter().all(|m| m.tower.is_none()));
        assert!(mirrors(&field(Kind::Fixed, 0, -9., 900.), SQUARE, &[tower]).is_empty());
    }

    #[test]
    fn a_tower_is_as_high_as_it_is_said() {
        for height in [54., 140., 247.] {
            let model = tower_model(height);
            let top = |mesh: &Mesh| points(mesh).iter().map(|p| p.y).fold(0., f32::max);
            assert!((top(&model.shaft) - height).abs() < 0.1);
            assert!(top(&model.lit) < height);
            let boxes = model.solid.iter().map(|(at, half)| at.y + half.y);
            assert!((boxes.fold(0., f32::max) - height).abs() < 0.1);
        }
    }

    #[test]
    fn the_panels_picture_has_a_dark_face_and_a_pale_back() {
        let mean = |from: f32, to: f32| {
            let spots = (0..4_096).map(|k| ((k % 64) as f32 / 64., (k / 64) as f32 / 64.));
            let blue = spots.map(|(u, v)| panel_texel(u, from + v * (to - from))[2]);
            blue.sum::<f32>() / 4_096.
        };
        assert!(
            (0.04..0.1).contains(&mean(0., FACE_TO)),
            "{}",
            mean(0., FACE_TO)
        );
        assert!(mean(BACK_FROM, 1.) > 0.3);
        // A mirror shows more of the sky.
        assert!(mirror_texel(0.1, 0.1)[2] > 0.2 && mirror_texel(0.1, 0.9)[2] > 0.3);
    }
}
