//! Faces painted corner by corner, for the station's models, and the tiles of its walls.

use bevy_asset::RenderAssetUsages;
use bevy_math::{Vec2, Vec3};
use bevy_mesh::{Indices, Mesh, PrimitiveTopology};

/// One repeat of the wall tiles (m): a tile's length, and two courses of it high.
pub(super) const TILE_M: f32 = 0.152;
/// One repeat of the herringbone (m), four tiles' breadths.
pub(super) const WEAVE_M: f32 = 0.6;
/// One repeat of the mezzanine and platform floor slabs (m): two 0.8 m concrete/terrazzo squares.
pub(super) const FLOOR_M: f32 = 1.6;

/// A linear colour.
pub(super) type Colour = [f32; 3];

/// An sRGB colour as `0xRRGGBB`, made linear.
pub(super) fn rgb(hex: u32) -> Colour {
    [16, 8, 0].map(|shift| {
        let c = ((hex >> shift) & 0xff) as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    })
}

pub(super) fn dim(c: Colour, by: f32) -> Colour {
    c.map(|v| v * by)
}

/// Coloured faces.
#[derive(Default)]
pub(super) struct Paint {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colours: Vec<[f32; 4]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl Paint {
    /// A flat convex face seen from the side `towards` points to, with a colour and a place on
    /// the tiles for each corner.
    pub fn face(&mut self, corners: &[(Vec3, Colour, Vec2)], towards: Vec3) {
        let [a, b, c] = [0, 1, 2].map(|i| corners[i].0);
        let mut normal = (b - a).cross(c - a);
        if normal.length_squared() < 1e-12 && corners.len() > 3 {
            normal = (c - a).cross(corners[3].0 - a);
        }
        let normal = normal.normalize_or(towards);
        let flip = normal.dot(towards) < 0.0;
        let facing = if flip { -normal } else { normal };
        let base = self.positions.len() as u32;
        for (p, colour, uv) in corners {
            self.positions.push(p.to_array());
            self.normals.push(facing.to_array());
            self.colours.push([colour[0], colour[1], colour[2], 1.0]);
            self.uvs.push(uv.to_array());
        }
        for i in 2..corners.len() as u32 {
            let (p, q) = if flip { (i, i - 1) } else { (i - 1, i) };
            self.indices.extend([base, base + p, base + q]);
        }
    }

    pub fn quad(&mut self, corners: [Vec3; 4], colour: Colour, towards: Vec3) {
        self.face(&corners.map(|p| (p, colour, Vec2::ZERO)), towards);
    }

    /// An upright tiled band from `a` to `b` between the heights `low` and `high`, `from` metres
    /// along its wall.
    pub fn band(
        &mut self,
        (a, b): (Vec2, Vec2),
        (low, high): (f32, f32),
        colours: [Colour; 2],
        from: f32,
        towards: Vec2,
    ) {
        let (u0, u1) = (from / TILE_M, (from + a.distance(b)) / TILE_M);
        let at = |p: Vec2, y: f32, u: f32, c: Colour| {
            (Vec3::new(p.x, y, p.y), c, Vec2::new(u, -y / TILE_M))
        };
        self.face(
            &[
                at(a, low, u0, colours[0]),
                at(b, low, u1, colours[0]),
                at(b, high, u1, colours[1]),
                at(a, high, u0, colours[1]),
            ],
            Vec3::new(towards.x, 0.0, towards.y),
        );
    }

    /// A box with `along` its first side; `half` its half sizes along that, up, and across.
    pub fn block(&mut self, centre: Vec3, along: Vec3, half: Vec3, colour: Colour, faces: Faces) {
        let across = along.cross(Vec3::Y).normalize_or(Vec3::Z);
        let up = across.cross(along).normalize();
        let axes = [along.normalize() * half.x, up * half.y, across * half.z];
        for (i, light) in [(0, 0.86), (1, 1.0), (2, 0.93)] {
            let (n, p, q) = (axes[i], axes[(i + 1) % 3], axes[(i + 2) % 3]);
            for side in [1.0, -1.0] {
                let bottom = i == 1 && side < 0.0;
                if (bottom && !faces.bottom) || (i == 0 && !faces.ends) {
                    continue;
                }
                let c = centre + n * side;
                let light = if bottom { 0.7 } else { light };
                self.quad(
                    [c - p - q, c + p - q, c + p + q, c - p + q],
                    dim(colour, light),
                    n * side,
                );
            }
        }
    }

    /// A round bar from `a` to `b`.
    pub fn bar(&mut self, a: Vec3, b: Vec3, radii: [f32; 2], sides: usize, colour: Colour) {
        let dir = (b - a).normalize();
        let p = dir.any_orthonormal_vector();
        let q = dir.cross(p);
        let ring = |i: usize| {
            let (s, c) = (i as f32 / sides as f32 * std::f32::consts::TAU).sin_cos();
            p * c + q * s
        };
        for i in 0..sides {
            let (n, m) = (ring(i), ring(i + 1));
            self.quad(
                [
                    a + n * radii[0],
                    b + n * radii[1],
                    b + m * radii[1],
                    a + m * radii[0],
                ],
                colour,
                n + m,
            );
        }
    }

    /// A ball, its upper half `top` and its lower `bottom`.
    pub fn ball(&mut self, centre: Vec3, radius: f32, top: Colour, bottom: Colour) {
        const ROWS: usize = 10;
        const SIDES: usize = 14;
        let at = |row: usize, side: usize| {
            let (sp, cp) = (row as f32 / ROWS as f32 * std::f32::consts::PI).sin_cos();
            let (st, ct) = (side as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
            Vec3::new(sp * ct, cp, sp * st)
        };
        let base = self.positions.len() as u32;
        // The two halves meet in a line, so the middle row is there twice.
        for row in (0..=ROWS / 2).chain(ROWS / 2..=ROWS) {
            let upper =
                self.positions.len() as u32 - base < (ROWS as u32 / 2 + 1) * (SIDES as u32 + 1);
            for side in 0..=SIDES {
                let n = at(row, side);
                let c = if upper { top } else { bottom };
                self.positions.push((centre + n * radius).to_array());
                self.normals.push(n.to_array());
                self.colours.push([c[0], c[1], c[2], 1.0]);
                self.uvs.push([0.0; 2]);
            }
        }
        let row = SIDES as u32 + 1;
        for r in (0..=ROWS as u32).filter(|r| *r != ROWS as u32 / 2) {
            for s in 0..SIDES as u32 {
                let a = base + r * row + s;
                self.indices
                    .extend([a, a + 1, a + row, a + 1, a + row + 1, a + row]);
            }
        }
    }

    /// Moves the faces turned away from `sun` to `other`, dimmed `by`: no light falls on them but
    /// what the street and the walls throw back, which the scene has none of.
    pub fn part_from_sun(&mut self, sun: Vec3, by: f32, other: &mut Self) {
        let whole = std::mem::take(self);
        let shaded = |i: u32| Vec3::from(whole.normals[i as usize]).dot(sun) <= 0.0;
        let mut places = vec![u32::MAX; whole.positions.len()];
        for corners in whole.indices.as_chunks::<3>().0 {
            let (to, light) = if shaded(corners[0]) {
                (&mut *other, by)
            } else {
                (&mut *self, 1.0)
            };
            for &corner in corners {
                let i = corner as usize;
                if places[i] == u32::MAX {
                    places[i] = to.positions.len() as u32;
                    let [r, g, b, a] = whole.colours[i];
                    to.positions.push(whole.positions[i]);
                    to.normals.push(whole.normals[i]);
                    to.colours.push([r * light, g * light, b * light, a]);
                    to.uvs.push(whole.uvs[i]);
                }
                to.indices.push(places[i]);
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.positions.is_empty()
    }

    pub fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colours)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// Which of a block's faces show besides its sides and its top.
#[derive(Clone, Copy)]
pub(super) struct Faces {
    pub ends: bool,
    pub bottom: bool,
}

pub(super) const ALL: Faces = Faces {
    ends: true,
    bottom: true,
};
pub(super) const STANDING: Faces = Faces {
    ends: true,
    bottom: false,
};

/// The wall tiles' picture, one repeat of it with its smaller copies after it: two courses of
/// glazed tiles in running bond, as sRGB with an alpha of 255. Its side in pixels, and how many
/// sizes there are.
pub fn tile_texture() -> (u32, u32, Vec<u8>) {
    const SIDE: usize = 64;
    let texel = |x: usize, y: usize| -> f32 {
        let (row, v) = (y / (SIDE / 2), y % (SIDE / 2));
        let u = (x + row * SIDE / 2) % SIDE;
        let grout = u < 2 || v < 2;
        if grout {
            return 0.62;
        }
        // A bevel: light from above on its upper edge, shade on its lower.
        let bevel = if v < 5 {
            0.03
        } else if v >= SIDE / 2 - 3 {
            -0.07
        } else {
            0.0
        };
        0.965 + bevel
    };
    with_smaller(SIDE, texel)
}

/// The vaults' tiles, one repeat of them as [`tile_texture`]'s: tiles twice as long as broad, laid
/// in turn along and across.
pub fn herringbone_texture() -> (u32, u32, Vec<u8>) {
    const SIDE: usize = 128;
    const BROAD: usize = SIDE / 4;
    with_smaller(SIDE, |x, y| {
        let (i, j) = (x / BROAD, y / BROAD);
        let (u, v) = (x % BROAD, y % BROAD);
        // Which half of a tile along or across this square is, by its diagonal.
        let (long, short) = match (i + 4 - j) % 4 {
            0 => (u, v),
            1 => (u + BROAD, v),
            2 => (v + BROAD, u),
            _ => (v, u),
        };
        let edge = |at: usize, of: usize| at < 2 || at + 1 >= of;
        if edge(long, 2 * BROAD) || edge(short, BROAD) {
            return 0.55;
        }
        // No two tiles came out of the kiln alike.
        let tile = match (i + 4 - j) % 4 {
            1 => ((i + 3) % 4, j),
            3 => (i, (j + 1) % 4),
            _ => (i, j),
        };
        0.86 + 0.13 * ((tile.0 * 5 + tile.1 * 3) % 7) as f32 / 6.0
    })
}

/// The mezzanine and platform floors' picture: a 2×2 grid of concrete/terrazzo slabs with
/// expansion joints, subtle per-slab tone variation, and fine mineral speckle.
pub fn floor_texture() -> (u32, u32, Vec<u8>) {
    const SIDE: usize = 128;
    const HALF: usize = SIDE / 2;
    let hash = |x: usize, y: usize| -> f32 {
        let mut h = (x as u32)
            .wrapping_mul(374_761_393)
            .wrapping_add((y as u32).wrapping_mul(668_265_263));
        h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
        ((h ^ (h >> 16)) & 0xff) as f32 / 255.0 - 0.5
    };
    with_smaller(SIDE, |x, y| {
        let (u, v) = (x % HALF, y % HALF);
        if u < 2 || v < 2 {
            return 0.76;
        }
        let (sx, sy) = (x / HALF, y / HALF);
        let slab = 0.94 + 0.05 * ((sx * 3 + sy * 5) % 4) as f32 / 3.0;
        let grain = 0.05 * hash(x, y) + 0.05 * hash(x / 2, y / 2);
        (slab + grain).clamp(0.7, 1.0)
    })
}

/// A square picture from its texels' brightness, with its smaller copies after it.
fn with_smaller(side: usize, texel: impl Fn(usize, usize) -> f32) -> (u32, u32, Vec<u8>) {
    let full = side as u32;
    let mut level: Vec<f32> = (0..side * side)
        .map(|i| texel(i % side, i / side))
        .collect();
    let mut data = Vec::new();
    let mut side = side;
    let mut levels = 0;
    loop {
        for v in &level {
            let b = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            data.extend([b, b, b, 255]);
        }
        levels += 1;
        if side == 1 {
            return (full, levels, data);
        }
        let half = side / 2;
        level = (0..half * half)
            .map(|i| {
                let (x, y) = (2 * (i % half), 2 * (i / half));
                [(0, 0), (1, 0), (0, 1), (1, 1)]
                    .iter()
                    .map(|(dx, dy)| level[(y + dy) * side + x + dx])
                    .sum::<f32>()
                    / 4.0
            })
            .collect();
        side = half;
    }
}
