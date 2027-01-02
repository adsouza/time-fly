//! What people are painted with: a surface, whose texture the shell lays on, in a colour.
use std::collections::HashMap;

use bevy_asset::RenderAssetUsages;
use bevy_color::prelude::*;
use bevy_math::prelude::*;
use bevy_mesh::{Indices, Mesh, PrimitiveTopology, VertexAttributeValues};

use timefly_geom::Builder;

pub type Rgb = [u8; 3];

/// What a part is made of. Each but the first has a texture, as `timefly_texgen::people` draws it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Surface {
    /// Eyes, buttons, spectacles: smooth.
    #[default]
    Plain,
    /// Pores and a faint mottle.
    Skin,
    /// Hair in long strands, which run along the texture's `v`.
    Strands,
    /// Hair in loose ringlets.
    Curls,
    /// Hair in tight coils.
    Coils,
    /// Clothes, and straw.
    Weave,
    /// Clothes with a logo on them, laid on by hand.
    Logo(Logo),
}

/// What is printed on a shirt (`timefly_texgen::logos`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Logo {
    TimeFly,
    /// The game that the cargo ships' line is from.
    TijaraTides,
    MegawattMogul,
}

impl Surface {
    /// The surface as the mesh carries it to the shader: 0 for none, then the texture's layer
    /// plus 1.
    pub fn code(self) -> f32 {
        match self {
            Surface::Plain => 0.0,
            Surface::Skin => 1.0,
            Surface::Strands => 2.0,
            Surface::Curls => 3.0,
            Surface::Coils => 4.0,
            Surface::Weave => 5.0,
            Surface::Logo(Logo::TimeFly) => 6.0,
            Surface::Logo(Logo::TijaraTides) => 7.0,
            Surface::Logo(Logo::MegawattMogul) => 8.0,
        }
    }

    /// How far (m) one repeat of its texture reaches where nothing else lays it on.
    fn repeat_m(self) -> f32 {
        match self {
            Surface::Skin => 0.08,
            Surface::Weave => 0.1,
            _ => 0.16,
        }
    }
}

/// A part of someone: its paint, its shape, and where each corner lies on its texture if it was
/// laid on by hand.
struct Layer {
    paint: (Surface, Rgb),
    shape: Builder,
    uv: Option<Vec<Vec2>>,
}

/// Someone's parts as they are built up, by paint.
#[derive(Default)]
pub struct Layers {
    parts: Vec<Layer>,
    coarse: bool,
}

impl Layers {
    /// For someone far off, drawn with half as many rings and sides.
    pub fn far() -> Self {
        Layers {
            coarse: true,
            ..Default::default()
        }
    }

    pub fn is_far(&self) -> bool {
        self.coarse
    }

    /// The rings and sides of a round part: these, or half of them on someone far off.
    pub fn grid(&self, full: [usize; 2]) -> [usize; 2] {
        if self.coarse {
            [full[0].div_ceil(2).max(3), full[1].div_ceil(2).max(5)]
        } else {
            full
        }
    }

    /// The shape in clothes of `colour`, to add to.
    pub fn of(&mut self, colour: Rgb) -> &mut Builder {
        self.on(Surface::Weave, colour)
    }

    pub fn on(&mut self, surface: Surface, colour: Rgb) -> &mut Builder {
        let paint = (surface, colour);
        let k = self
            .parts
            .iter()
            .position(|l| l.paint == paint && l.uv.is_none());
        let k = k.unwrap_or_else(|| {
            self.parts.push(Layer {
                paint,
                shape: Builder::default(),
                uv: None,
            });
            self.parts.len() - 1
        });
        &mut self.parts[k].shape
    }

    /// A sheet with its texture laid on by hand: `at` has the place and the texture's at `across`
    /// (0 to 1, to the right as seen from outside) and `down`. Where it has no breadth it is left
    /// out.
    pub fn combed(
        &mut self,
        paint: (Surface, Rgb),
        [rows, cols]: [usize; 2],
        at: impl Fn(f32, usize) -> (Vec3, Vec2),
    ) {
        let (mut shape, mut uv) = (Builder::default(), Vec::new());
        let grid: Vec<Vec<(Vec3, Vec2)>> = (0..=rows)
            .map(|r| (0..=cols).map(|c| at(c as f32 / cols as f32, r)).collect())
            .collect();
        for (r, c) in (0..rows).flat_map(|r| (0..cols).map(move |c| (r, c))) {
            let [a, b] = [grid[r][c], grid[r][c + 1]];
            let [d, e] = [grid[r + 1][c], grid[r + 1][c + 1]];
            for t in [[a, b, e], [a, e, d]] {
                let p = t.map(|k| k.0);
                if (p[1] - p[0]).cross(p[2] - p[0]).length() > 1e-7 {
                    shape.add(&p, &[[0, 1, 2]]);
                    uv.extend(t.map(|k| k.1));
                }
            }
        }
        self.parts.push(Layer {
            paint,
            shape,
            uv: Some(uv),
        });
    }

    /// Everything as one mesh: its colours are the vertices', and `UV_1.x` has each part's
    /// [`Surface::code`].
    pub fn mesh(&self) -> Mesh {
        let mut out = Welded::default();
        for layer in self.parts.iter().filter(|l| !l.shape.is_empty()) {
            layer.weld(&mut out);
        }
        out.mesh()
    }

    /// Everything in it turned and moved by `f`, which mustn't mirror it.
    pub fn append_with(&mut self, other: &Layers, f: impl Fn(Vec3) -> Vec3) {
        for layer in &other.parts {
            if layer.uv.is_none() {
                self.on(layer.paint.0, layer.paint.1)
                    .append_with(&layer.shape, &f);
                continue;
            }
            let mut shape = Builder::default();
            shape.append_with(&layer.shape, &f);
            self.parts.push(Layer {
                paint: layer.paint,
                shape,
                uv: layer.uv.clone(),
            });
        }
    }
}

impl Layer {
    fn weld(&self, out: &mut Welded) {
        let (surface, [r, g, b]) = self.paint;
        let colour = Color::srgb_u8(r, g, b).to_linear().to_f32_array();
        let mesh = self.shape.smooth_mesh();
        let read = |attribute| match mesh.attribute(attribute) {
            Some(VertexAttributeValues::Float32x3(v)) => v.clone(),
            _ => Vec::new(),
        };
        let at = read(Mesh::ATTRIBUTE_POSITION);
        let normals = read(Mesh::ATTRIBUTE_NORMAL);
        let each = 1.0 / surface.repeat_m();
        let (corners, _) = at.as_chunks::<3>();
        for (k, corner) in corners.iter().enumerate() {
            let p = corner.map(Vec3::from);
            let flat = (p[1] - p[0]).cross(p[2] - p[0]).abs();
            for i in 0..3 {
                let uv = match &self.uv {
                    Some(uv) => uv[3 * k + i],
                    None => each * laid_flat(p[i], flat),
                };
                out.corner(corner[i], normals[3 * k + i], uv, surface.code(), colour);
            }
        }
    }
}

/// Where `p` is on a texture laid on it from the side that its face looks to, whose normal is
/// `flat` without its signs.
fn laid_flat(p: Vec3, flat: Vec3) -> Vec2 {
    if flat.y >= flat.x && flat.y >= flat.z {
        p.xz()
    } else if flat.x >= flat.z {
        p.zy()
    } else {
        p.xy()
    }
}

/// A mesh whose alike corners are one.
#[derive(Default)]
struct Welded {
    known: HashMap<[i32; 12], u32>,
    index: Vec<u32>,
    at: Vec<[f32; 3]>,
    normal: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    surface: Vec<[f32; 2]>,
    colour: Vec<[f32; 4]>,
}

impl Welded {
    fn corner(&mut self, at: [f32; 3], n: [f32; 3], uv: Vec2, surface: f32, colour: [f32; 4]) {
        let round = |v: f32, scale: f32| (v * scale).round() as i32;
        let ([x, y, z], [a, b, c]) = (at.map(|v| round(v, 2e4)), n.map(|v| round(v, 500.0)));
        let [r, g, bl, _] = colour.map(|v| round(v, 1e5));
        let [u, v] = uv.to_array().map(|v| round(v, 2e3));
        let key = [x, y, z, a, b, c, u, v, round(surface, 1.0), r, g, bl];
        let next = self.at.len() as u32;
        let k = *self.known.entry(key).or_insert(next);
        if k == next {
            self.at.push(at);
            self.normal.push(n);
            self.uv.push(uv.to_array());
            self.surface.push([surface, 0.0]);
            self.colour.push(colour);
        }
        self.index.push(k);
    }

    fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normal)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.surface)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colour)
        .with_inserted_indices(Indices::U32(self.index))
    }
}

/// `a` turned a `share` of the way to `b`.
pub fn mix(a: Rgb, b: Rgb, share: f32) -> Rgb {
    [0, 1, 2].map(|k| {
        let (a, b) = (f32::from(a[k]), f32::from(b[k]));
        (a + (b - a) * share).round() as u8
    })
}
