//! A building's own mesh with holes through its walls where its windows stand open. What is left
//! keeps every vertex attribute, so it draws with the same material as the whole one and nothing
//! about it changes but the holes.

use bevy_math::{Vec2, Vec3};
use bevy_mesh::{Indices, Mesh, PrimitiveTopology, VertexAttributeValues};
use timefly_settlement::kits::Facade;
use timefly_settlement::meshes::{HEAD_CODE, Openings, Part};

use crate::facade::{Pane, Rect, Wall};

/// Whether a corner of this colour is a mapped building's wall's (`SurveyWalls`).
fn surveyed(colour: [f32; 4]) -> bool {
    colour[1] < 0.0
}

fn is_wall(colour: [f32; 4]) -> bool {
    surveyed(colour) || (colour[0] * 255.0).round() as u8 == Part::Wall as u8
}

/// Which way a wall of a rectangular building faces, in the building's own axes.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Side {
    Back,
    Right,
    Front,
    Left,
}

impl Side {
    pub const ALL: [Side; 4] = [Side::Back, Side::Right, Side::Front, Side::Left];

    pub fn normal(self) -> Vec3 {
        match self {
            Side::Back => Vec3::NEG_Z,
            Side::Right => Vec3::X,
            Side::Front => Vec3::Z,
            Side::Left => Vec3::NEG_X,
        }
    }

    /// The side a wall facing `normal` is on, unless it leans over or stands askew.
    fn of(normal: Vec3) -> Option<Side> {
        Side::ALL.into_iter().find(|s| s.normal().dot(normal) > 0.8)
    }

    /// The point `across` (along the wall, as [`Rect`]s are) and `up` on the wall `out` metres
    /// from the building's middle.
    pub fn at(self, across: f32, up: f32, out: f32) -> Vec3 {
        let n = self.normal() * out;
        match self {
            Side::Back | Side::Front => Vec3::new(across, up, n.z),
            Side::Left | Side::Right => Vec3::new(n.x, up, across),
        }
    }

    /// Where `p` is: across, up, and out from the middle.
    pub fn place(self, p: Vec3) -> (Vec2, f32) {
        let across = match self {
            Side::Back | Side::Front => p.x,
            Side::Left | Side::Right => p.z,
        };
        (Vec2::new(across, p.y), p.dot(self.normal()))
    }
}

/// A flat stretch of a building's wall, in metres.
#[derive(Clone, Debug)]
pub struct Face {
    pub side: Side,
    /// How far out from the building's middle it stands at its nearest.
    pub out: f32,
    /// Its corners, across and up.
    pub outline: Vec<Vec2>,
    pub wall: Wall,
    /// Where along its side its windows are counted from, and which way (1 or -1): a mapped
    /// building's walls each have their own middle (`SurveyWalls`).
    pub from: f32,
    pub way: f32,
}

impl Face {
    /// Whether `r` lies on it, all but a hair.
    pub fn holds(&self, r: &Rect) -> bool {
        let r = r.grown(-0.02);
        let n = self.outline.len();
        let sign = (0..n)
            .map(|i| self.outline[i].perp_dot(self.outline[(i + 1) % n]))
            .sum::<f32>()
            .signum();
        [
            r.lo,
            Vec2::new(r.hi.x, r.lo.y),
            r.hi,
            Vec2::new(r.lo.x, r.hi.y),
        ]
        .into_iter()
        .all(|p| {
            (0..n).all(|i| {
                let (a, b) = (self.outline[i], self.outline[(i + 1) % n]);
                (b - a).perp_dot(p - a) * sign >= -1e-4
            })
        })
    }

    /// The doors and windows painted on it that lie on it whole.
    pub fn panes(&self) -> Vec<Pane> {
        let mut panes = self.wall.panes();
        for p in &mut panes {
            let ends = [p.rect.lo.x, p.rect.hi.x].map(|x| self.from + self.way * x);
            p.rect.lo.x = ends[0].min(ends[1]);
            p.rect.hi.x = ends[0].max(ends[1]);
        }
        panes.retain(|p| self.holds(&p.rect));
        panes
    }
}

/// A corner of a triangle with all it carries.
#[derive(Copy, Clone, Debug)]
struct Corner {
    at: Vec3,
    normal: Vec3,
    uv: Vec2,
    colour: [f32; 4],
}

impl Corner {
    fn between(&self, to: &Corner, t: f32) -> Corner {
        Corner {
            at: self.at.lerp(to.at, t),
            normal: self.normal,
            uv: self.uv.lerp(to.uv, t),
            colour: self.colour,
        }
    }
}

/// The mesh's triangles, and the first corner of each: a polygon's share it.
fn triangles(mesh: &Mesh) -> Vec<(u32, [Corner; 3])> {
    use VertexAttributeValues::{Float32x2, Float32x3, Float32x4};
    let (
        Some(Float32x3(at)),
        Some(Float32x3(normal)),
        Some(Float32x2(uv)),
        Some(Float32x4(colour)),
        Some(indices),
    ) = (
        mesh.attribute(Mesh::ATTRIBUTE_POSITION),
        mesh.attribute(Mesh::ATTRIBUTE_NORMAL),
        mesh.attribute(Mesh::ATTRIBUTE_UV_0),
        mesh.attribute(Mesh::ATTRIBUTE_COLOR),
        mesh.indices(),
    )
    else {
        return Vec::new();
    };
    let all: Vec<usize> = indices.iter().collect();
    let corner = |i: usize| Corner {
        at: Vec3::from(at[i]),
        normal: Vec3::from(normal[i]),
        uv: Vec2::from(uv[i]),
        colour: colour[i],
    };
    all.as_chunks::<3>()
        .0
        .iter()
        .map(|t| (t[0] as u32, t.map(corner)))
        .collect()
}

/// The triangles of a form's unit `mesh` drawn at `scale`.
pub fn surfaces(mesh: &Mesh, scale: Vec3) -> Vec<[Vec3; 3]> {
    let all = triangles(mesh).into_iter();
    all.map(|(_, t)| t.map(|c| c.at * scale)).collect()
}

/// The upright walls of a form's unit `mesh` drawn at `scale`, its building's seed and what
/// faces its walls being `seed` and `facade`.
pub fn faces(mesh: &Mesh, scale: Vec3, seed: u32, facade: Facade) -> Vec<Face> {
    let mut out: Vec<Face> = Vec::new();
    let mut last = None;
    for (first, t) in triangles(mesh) {
        let wall = is_wall(t[0].colour);
        let normal = (t[0].normal / scale).normalize();
        let Some(side) = Side::of(normal).filter(|_| wall && t[0].normal.y.abs() < 0.8) else {
            continue;
        };
        let place = |c: &Corner| side.place(c.at * scale);
        if last == Some(first) {
            // The next corner of a polygon's fan.
            if let Some(face) = out.last_mut() {
                let (p, o) = place(&t[2]);
                face.outline.push(p);
                face.out = face.out.min(o);
            }
            continue;
        }
        last = Some(first);
        let corners = t.each_ref().map(place);
        let (from, way) = if surveyed(t[0].colour) {
            // The first and the third corner stand over its two ends.
            let [a, c] = [corners[0].0.x, corners[2].0.x];
            ((a + c) / 2.0, (c - a).signum())
        } else {
            (0.0, 1.0)
        };
        out.push(Face {
            side,
            out: corners.iter().map(|c| c.1).fold(f32::INFINITY, f32::min),
            outline: corners.map(|c| c.0).to_vec(),
            wall: wall_of(&t[0], scale, seed & 0xFF_FFFF, facade),
            from,
            way,
        });
    }
    out
}

/// What the shader is told of the wall that `corner` is on.
fn wall_of(corner: &Corner, scale: Vec3, seed: u32, facade: Facade) -> Wall {
    let [_, g, b, a] = corner.colour;
    if surveyed(corner.colour) {
        // `survey` in the shader's vertex stage: flats' windows, or a town house's sashes.
        let code = if facade == Facade::Plain {
            Openings::SashFront
        } else {
            Openings::Flats
        };
        return Wall {
            code: code as u8,
            half: a,
            height: -g,
            head: -g,
            facade,
            seed,
        };
    }
    let code = (b * 255.0).round() as u8;
    // A front with balconies has its bays set out over the whole of it, whatever part this is.
    let a = if crate::facade::balconied(code) {
        0.5
    } else {
        a
    };
    Wall {
        code,
        half: a * scale[crate::facade::along(corner.normal)],
        height: scale.y,
        head: g.fract() / HEAD_CODE * scale.y,
        facade,
        seed,
    }
}

/// A hole through the walls of one side.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Hole {
    pub side: Side,
    pub rect: Rect,
    /// How far out from the building's middle (m) the walls it goes through stand.
    pub depth: [f32; 2],
}

/// The parts of the convex `face` where `far` is above and below `line`.
fn split(face: &[Corner], line: f32, far: impl Fn(&Corner) -> f32) -> [Vec<Corner>; 2] {
    let (mut over, mut under) = (Vec::new(), Vec::new());
    for (i, p) in face.iter().enumerate() {
        let q = &face[(i + 1) % face.len()];
        let (a, b) = (far(p) - line, far(q) - line);
        if a >= 0.0 {
            over.push(*p);
        }
        if a <= 0.0 {
            under.push(*p);
        }
        if a * b < 0.0 {
            let m = p.between(q, a / (a - b));
            over.push(m);
            under.push(m);
        }
    }
    [over, under]
}

fn area(face: &[Corner]) -> f32 {
    (2..face.len())
        .map(|i| (face[i - 1].at - face[0].at).cross(face[i].at - face[0].at))
        .sum::<Vec3>()
        .length()
        / 2.0
}

/// What is left of `face` (in the unit form) around `hole` through the building at `scale`.
fn around(face: Vec<Corner>, hole: &Hole, scale: Vec3) -> Vec<Vec<Corner>> {
    /// Slivers of the unit form smaller than this are dropped.
    const LEAST: f32 = 1e-9;
    let side = hole.side;
    // Walls that face the hole's way or its opposite; both skins of a wall are cut.
    let square = side
        .normal()
        .dot((face[0].normal / scale).normalize())
        .abs()
        > 0.8;
    let place = |c: &Corner| side.place(c.at * scale);
    let deep = |c: &Corner| {
        let out = place(c).1;
        out >= hole.depth[0] && out <= hole.depth[1]
    };
    if !square || !face.iter().any(deep) {
        return vec![face];
    }
    let mut rest = face;
    let mut kept = Vec::new();
    let (lo, hi) = (hole.rect.lo, hole.rect.hi);
    let across = |c: &Corner| place(c).0.x;
    let up = |c: &Corner| place(c).0.y;
    for (line, keep_over, axis) in [
        (lo.x, false, 0),
        (hi.x, true, 0),
        (lo.y, false, 1),
        (hi.y, true, 1),
    ] {
        let [over, under] = if axis == 0 {
            split(&rest, line, across)
        } else {
            split(&rest, line, up)
        };
        let (outside, inside) = if keep_over {
            (over, under)
        } else {
            (under, over)
        };
        if area(&outside) > LEAST {
            kept.push(outside);
        }
        rest = inside;
        if area(&rest) <= LEAST {
            break;
        }
    }
    kept
}

/// What is left of `face` (in the unit form) outside of the box `room` of the building at `scale`.
fn outside(face: Vec<Corner>, room: &[Vec3; 2], scale: Vec3) -> Vec<Vec<Corner>> {
    const LEAST: f32 = 1e-9;
    let mut rest = face.clone();
    let mut kept = Vec::new();
    for axis in 0..3 {
        let along = |c: &Corner| c.at[axis] * scale[axis];
        for (line, over_is_out) in [(room[0][axis], false), (room[1][axis], true)] {
            let [over, under] = split(&rest, line, along);
            let (out, within) = if over_is_out {
                (over, under)
            } else {
                (under, over)
            };
            if area(&out) > LEAST {
                kept.push(out);
            }
            rest = within;
            if area(&rest) <= LEAST {
                // None of it is in there: it stays in one piece.
                return vec![face];
            }
        }
    }
    kept
}

/// The form's unit `mesh` with `holes` through the walls of the building it draws at `scale`, and
/// without what it has in the boxes of `rooms`: the back of a gutter or of a block behind another,
/// or the foot of a chimney.
pub fn cut(mesh: &Mesh, scale: Vec3, holes: &[Hole], rooms: &[[Vec3; 2]]) -> Mesh {
    let mut corners: Vec<Corner> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    for (_, t) in triangles(mesh) {
        let wall = is_wall(t[0].colour);
        let mut pieces = vec![t.to_vec()];
        for hole in holes.iter().filter(|_| wall) {
            pieces = pieces
                .into_iter()
                .flat_map(|p| around(p, hole, scale))
                .collect();
        }
        for room in rooms {
            pieces = pieces
                .into_iter()
                .flat_map(|p| outside(p, room, scale))
                .collect();
        }
        for piece in pieces {
            let base = corners.len() as u32;
            corners.extend_from_slice(&piece);
            indices.extend((2..piece.len() as u32).flat_map(|k| [base, base + k - 1, base + k]));
        }
    }
    let all = |f: fn(&Corner) -> [f32; 3]| corners.iter().map(f).collect::<Vec<_>>();
    Mesh::new(PrimitiveTopology::TriangleList, mesh.asset_usage)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, all(|c| c.at.to_array()))
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, all(|c| c.normal.to_array()))
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_UV_0,
            corners.iter().map(|c| c.uv.to_array()).collect::<Vec<_>>(),
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_COLOR,
            corners.iter().map(|c| c.colour).collect::<Vec<_>>(),
        )
        .with_inserted_indices(Indices::U32(indices))
}
