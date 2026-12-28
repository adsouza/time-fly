//! Bales, stooks and haycocks, all of a field's in one mesh, and the row of straw a combine
//! leaves behind it. The straw's texture ([`straw_texel`]) runs along the texture's `u`.
use crate::prelude::*;
use bevy_asset::RenderAssetUsages;
use bevy_mesh::{Mesh, PrimitiveTopology};
use std::f32::consts::TAU;
use timefly_core::settlement::farm_work::Left;
use timefly_geom::vertex_colour;
use timefly_texgen::{Texel, fbm, hash3, unit};

type Colour = [u8; 3];

const STRAW: Colour = [214, 184, 112];
const HAY: Colour = [168, 160, 94];
const CORN: Colour = [186, 160, 108];
const TWINE: Colour = [196, 118, 60];
/// The plastic about silage bales, by the field.
const PLASTIC: [Colour; 4] = [
    [196, 210, 180],
    [226, 228, 224],
    [38, 40, 40],
    [178, 200, 160],
];
/// How much ground (m) the texture covers.
const TEXTURE_M: f32 = 0.9;

/// How dark the straw is and how it stands out at `(u, v)`: thin stalks, most along `u`.
pub fn straw_texel(u: f32, v: f32) -> Texel {
    let sway = fbm(u, v, 3, 3, 2, 41) * 0.05;
    let v = (v + sway).rem_euclid(1.);
    let fine = fbm(u, v, 6, 96, 2, 7);
    let coarse = fbm(u, v, 4, 24, 2, 19);
    // A stalk here and there lies across the others.
    let across = fbm((u + v * 0.6).rem_euclid(1.), v, 48, 6, 1, 23);
    let shade = 0.5 + 0.5 * fine + 0.25 * (coarse - 0.5) + 0.2 * (across - 0.5);
    Texel::grey(shade.clamp(0.25, 1.), fine, 0.95)
}

/// Triangles with their own normals, texture places and colours.
#[derive(Default)]
struct Heap {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    colours: Vec<[f32; 4]>,
}

/// A corner: its place, its normal and its place on the texture (m).
type Corner = (Vec3, Vec3, Vec2);

impl Heap {
    /// A face of four corners, counterclockwise from outside.
    fn quad(&mut self, corners: [Corner; 4], colour: Colour, shade: f32) {
        let [r, g, b, _] = vertex_colour(colour);
        let colour = [r * shade, g * shade, b * shade, 1.];
        for k in [0, 1, 2, 0, 2, 3] {
            let (at, normal, uv) = corners[k];
            self.positions.push(at.to_array());
            self.normals.push(normal.to_array());
            self.uv.push((uv / TEXTURE_M).to_array());
            self.colours.push(colour);
        }
    }

    /// A box of `size` standing on the ground of `place`, its straw along its length.
    fn slab(&mut self, place: Transform, size: Vec3, colour: Colour, shade: f32) {
        let half = size / 2.;
        let shift = Vec2::new(place.translation.x, place.translation.z);
        for (out, right) in [
            (Vec3::X, Vec3::NEG_Z),
            (Vec3::NEG_X, Vec3::Z),
            (Vec3::Y, Vec3::X),
            (Vec3::Z, Vec3::X),
            (Vec3::NEG_Z, Vec3::NEG_X),
        ] {
            let up = out.cross(right);
            let corners = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(a, b)| {
                let at = (out + right * a + up * b) * half + Vec3::Y * half.y;
                let uv = Vec2::new(at.dot(right), at.dot(up)) + shift;
                (place.transform_point(at), place.rotation * out, uv)
            });
            self.quad(corners, colour, shade);
        }
    }

    /// A body turned about `place`'s y axis through `rings` of (height, radius, shade), each a
    /// little out of round by its `seed`. The straw runs round it, or `up` it.
    fn turned(
        &mut self,
        place: Transform,
        rings: &[(f32, f32, f32)],
        colour: Colour,
        [sides, up]: [usize; 2],
        rough: f32,
        seed: u32,
    ) {
        let bump = |ring: usize, k: usize| {
            let h = hash3(seed, ring as u32, (k % sides) as u32);
            1. + (unit(h) - 0.5) * 2. * rough
        };
        let widest = rings.iter().fold(0f32, |w, r| w.max(r.1));
        for (i, pair) in rings.windows(2).enumerate() {
            let [(h0, r0, shade), (h1, r1, _)] = [pair[0], pair[1]];
            let slope = Vec2::new(h1 - h0, r0 - r1).normalize_or_zero();
            let corner = |ring: usize, h: f32, r: f32, k: usize| {
                let angle = TAU * k as f32 / sides as f32;
                let (s, c) = angle.sin_cos();
                let out = Vec3::new(c, 0., s);
                let at = out * r * bump(ring, k) + Vec3::Y * h;
                let normal = (out * slope.x + Vec3::Y * slope.y).normalize_or(Vec3::Y);
                // On an end, the straw lies in rings too.
                let round = angle * widest;
                let way = h + (r0 - r) + unit(seed);
                let uv = if up == 1 {
                    Vec2::new(way, round)
                } else {
                    Vec2::new(round, way)
                };
                (place.transform_point(at), place.rotation * normal, uv)
            };
            for k in 0..sides {
                let corners = [
                    corner(i, h0, r0, k + 1),
                    corner(i, h0, r0, k),
                    corner(i + 1, h1, r1, k),
                    corner(i + 1, h1, r1, k + 1),
                ];
                self.quad(corners, colour, shade);
            }
        }
    }

    fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colours)
    }
}

/// Everything that lies on a field: a [`Left`] of straw, or of `hay`, at each place (its +X
/// along its length, its origin on the ground), with a number for its looks.
pub fn pile(left: Left, hay: bool, places: &[(Transform, u32)], field: u32) -> Mesh {
    let mut heap = Heap::default();
    let colour = match left {
        Left::Shock => CORN,
        Left::Wrapped => PLASTIC[field as usize % PLASTIC.len()],
        _ if hay => HAY,
        _ => STRAW,
    };
    for (place, seed) in places {
        let shade = 0.9 + 0.2 * unit(hash3(*seed, field, 5));
        let seed = hash3(*seed, field, 9);
        match left {
            Left::Round | Left::Wrapped => round(&mut heap, *place, left, colour, shade, seed),
            Left::Small | Left::Big => square(&mut heap, *place, left, colour, shade),
            Left::Stook => stook(&mut heap, *place, colour, shade, seed),
            Left::Shock => shock(&mut heap, *place, colour, shade, seed),
            Left::Haycock => cock(&mut heap, *place, colour, shade, seed),
        }
    }
    heap.mesh()
}

/// A round bale on its side: the roll shows in rings on its ends.
fn round(heap: &mut Heap, place: Transform, left: Left, colour: Colour, shade: f32, seed: u32) {
    let size = left.size();
    let (r, half) = (size.y / 2., size.x / 2.);
    // Its own weight flattens it a little, so it sinks in.
    let lie = Transform::from_translation(Vec3::Y * r * 0.95)
        .with_rotation(Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2));
    let place = place * lie;
    if left == Left::Wrapped {
        let rings = [
            (-half, 0., 1.),
            (-half, r * 0.82, 1.),
            (-half * 0.86, r, 0.97),
            (0., r * 1.01, 1.),
            (half * 0.86, r, 1.),
            (half, r * 0.82, 1.),
            (half, 0., 1.),
        ]
        .map(|(h, r, s)| (h, r, s * shade));
        heap.turned(place, &rings, colour, [18, 0], 0.012, seed);
        return;
    }
    const ROLL: usize = 6;
    let mut rings = Vec::new();
    let ring = |k: usize| k as f32 / ROLL as f32 * r;
    let tint = |k: usize| shade * if k.is_multiple_of(2) { 0.94 } else { 0.76 };
    for k in 0..=ROLL {
        rings.push((-half, ring(k), tint(k)));
    }
    let last = rings.len() - 1;
    rings[last].2 = shade;
    rings.push((0., r * 1.015, shade * 0.96));
    for k in (0..=ROLL).rev() {
        rings.push((half, ring(k), tint(k)));
    }
    heap.turned(place, &rings, colour, [18, 0], 0.018, seed);
}

/// A square bale tied with twine along its length.
fn square(heap: &mut Heap, place: Transform, left: Left, colour: Colour, shade: f32) {
    let size = left.size();
    heap.slab(place, size, colour, shade);
    let (n, thick) = if left == Left::Big {
        (5, 0.014)
    } else {
        (2, 0.009)
    };
    for k in 0..n {
        let z = ((k as f32 + 0.5) / n as f32 - 0.5) * size.z * if n == 2 { 1.1 } else { 1. };
        let at = place * Transform::from_xyz(0., -0.002, z);
        heap.slab(
            at,
            Vec3::new(size.x + 0.01, size.y + 0.008, thick),
            TWINE,
            shade,
        );
    }
}

/// Eight sheaves leaning on one another in pairs, ears up.
fn stook(heap: &mut Heap, place: Transform, colour: Colour, shade: f32, seed: u32) {
    let size = Left::Stook.size();
    for k in 0..8 {
        let side = if k % 2 == 0 { 1. } else { -1. };
        let roll = |salt| unit(hash3(seed, k, salt)) - 0.5;
        let x = ((k / 2) as f32 - 1.5) * size.x / 4.4 + roll(1) * 0.08;
        let foot = Vec3::new(x + roll(2) * 0.1, 0., side * size.z * 0.36);
        let top = Vec3::new(x + roll(3) * 0.1, size.y, side * 0.05);
        let way = top - foot;
        let sheaf = Transform::from_translation(foot)
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, way.normalize()));
        let long = way.length();
        let own = shade * (1. + roll(4) * 0.16);
        let rings = [
            (-0.03, 0.17, own * 0.82),
            (long * 0.55, 0.105, own * 0.6),
            (long * 0.6, 0.11, own),
            (long * 0.9, 0.19, own * 1.05),
            (long, 0.1, own * 1.05),
            (long * 1.02, 0., own),
        ];
        heap.turned(
            place * sheaf,
            &rings,
            colour,
            [8, 1],
            0.08,
            hash3(seed, k, 6),
        );
    }
}

/// Corn stalks stood on end about one another and tied under the tassels.
fn shock(heap: &mut Heap, place: Transform, colour: Colour, shade: f32, seed: u32) {
    let size = Left::Shock.size();
    let r = size.x / 2.;
    let rings = [
        (-0.05, r, shade * 0.8),
        (size.y * 0.36, r * 0.68, shade * 0.95),
        (size.y * 0.66, r * 0.34, shade * 0.6),
        (size.y * 0.69, r * 0.35, shade),
        (size.y * 0.92, r * 0.66, shade * 1.04),
        (size.y, r * 0.3, shade),
        (size.y * 0.98, 0., shade),
    ];
    heap.turned(place, &rings, colour, [14, 1], 0.14, seed);
}

/// A heap of hay with a rounded top.
fn cock(heap: &mut Heap, place: Transform, colour: Colour, shade: f32, seed: u32) {
    let size = Left::Haycock.size();
    let r = size.x / 2.;
    let rings = [
        (-0.08, r * 0.95, shade),
        (size.y * 0.25, r, shade),
        (size.y * 0.55, r * 0.8, shade),
        (size.y * 0.82, r * 0.46, shade),
        (size.y, 0., shade),
    ];
    heap.turned(place, &rings, colour, [12, 0], 0.07, seed);
}

/// The rows of straw behind a combine: a low ridge over the ground along each line of points,
/// `half` metres wide on either side.
pub fn windrows(lines: &[Vec<Vec3>], half: f32) -> Mesh {
    let mut heap = Heap::default();
    for (n, line) in lines.iter().enumerate() {
        // A row's own cross-section at each point: how far across, and how high.
        let section = |k: usize| {
            let at = line[k];
            let ahead = (line[(k + 1).min(line.len() - 1)] - line[k.saturating_sub(1)])
                .with_y(0.)
                .normalize_or(Vec3::X);
            let right = Vec3::new(-ahead.z, 0., ahead.x);
            let roll = |salt| unit(hash3(n as u32, k as u32, salt));
            let end = if k == 0 || k + 1 == line.len() {
                0.2
            } else {
                1.
            };
            let high = (0.16 + 0.12 * roll(1)) * end;
            let sway = (roll(2) - 0.5) * 0.3 * half;
            [
                (-1., -0.04),
                (-0.55, high * 0.75),
                (0.1, high),
                (0.6, high * 0.7),
                (1., -0.04),
            ]
            .map(|(a, y)| at + right * (a * half * (0.85 + 0.3 * roll(3)) + sway) + Vec3::Y * y)
        };
        for k in 1..line.len() {
            let (a, b) = (section(k - 1), section(k));
            for j in 0..4 {
                let face = [a[j], a[j + 1], b[j + 1], b[j]];
                let normal = (face[1] - face[0])
                    .cross(face[3] - face[0])
                    .normalize_or(Vec3::Y);
                let (normal, order) = if normal.y < 0. {
                    (-normal, [3, 2, 1, 0])
                } else {
                    (normal, [0, 1, 2, 3])
                };
                let corners = order.map(|i| {
                    let p = face[i];
                    (p, normal, Vec2::new(p.x + p.y, p.z))
                });
                heap.quad(
                    corners,
                    STRAW,
                    0.94 + 0.1 * unit(hash3(n as u32, k as u32, j as u32)),
                );
            }
        }
    }
    heap.mesh()
}
