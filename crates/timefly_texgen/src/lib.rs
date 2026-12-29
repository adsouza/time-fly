//! Textures generated in code (M5 plan D7, owner ruling O16): the shared generator, and the
//! natural surfaces' detail textures (Task 12a). The shell's `textures` module packs the layers
//! into GPU texture arrays; the settlement kit's surfaces are in `timefly_settlement::textures`.
//!
//! - **The generator.** Value noise on a lattice that wraps ([`periodic_noise`], [`fbm`]),
//!   cellular noise that wraps ([`worley`]), integer hashes, normals from a height field and mip
//!   chains. A texture is a pure function of its surface (no clock, no thread), so every run
//!   makes the same bytes, and every pattern is periodic over the texture, so it tiles
//!   seamlessly.
//! - **Natural surfaces** ([`Natural`]): soil, sand, rock faces, gravel, grass and moss for the
//!   terrain; rock for the boulders; bark and leaf detail for the plants. Each is a detail layer
//!   and a normal-and-roughness layer of [`TEXTURE_PX`]², with mips.
//! - **Detail, not colour.** The palettes stay the colour source (biome and era): a detail
//!   texel's red, green and blue hold the factor (halved, so 0.5 is 1) that multiplies the
//!   palette colour, with a mean of 1 over the texture, so the palette entry tints it and each
//!   biome and era keeps its look; its alpha is the height. [`Natural::palette`] is the colour
//!   each surface was drawn for, the factor times which is the surface's look in tests and docs.
//! - **Ship's timber** ([`wood`]): planks, lapped strakes and bare grain for the wooden boats.
//! - **A crocodile's skin** ([`scales`]): its scutes, flank scales and belly plates.
//! - **Budget.** Every generated texture, the kit's included, fits [`GENERATED_TEXTURE_BUDGET_BYTES`]
//!   (32 MB) with mips.

pub mod logos;
pub mod people;
pub mod scales;
pub mod wood;

/// A generated texture's side (texels).
pub const TEXTURE_PX: u32 = 256;
/// The texel count of one mip-0 generated layer (`TEXTURE_PX²`).
pub const LAYER_TEXELS: usize = (TEXTURE_PX * TEXTURE_PX) as usize;
/// A boxed mip-0 RGBA8 layer of exactly [`TEXTURE_PX`]² texels.
pub type Layer = Box<[[u8; 4]; LAYER_TEXELS]>;
/// Every generated texture together (the kit's, the natural surfaces', the ships' timber, the
/// crocodiles' skin, the homes' surfaces and the people's), mips included, stays within this many
/// bytes. The plan's 12 MB rose to 15 for the timber, 16 for the skin, 25 for the homes, whose 8 MB
/// are made one by one, each for the first home that has it, 31 for the old streets' paving and 32
/// for the people: the owner allows the cap to grow as needed.
pub const GENERATED_TEXTURE_BUDGET_BYTES: usize = 32 * 1024 * 1024;

/// Converts a row-major vector of texels into a fixed-size [`Layer`].
pub fn layer_from_vec(pixels: Vec<[u8; 4]>) -> Layer {
    let len = pixels.len();
    pixels.into_boxed_slice().try_into().unwrap_or_else(|_| {
        panic!("expected {LAYER_TEXELS} texels ({TEXTURE_PX}x{TEXTURE_PX}), got {len}")
    })
}

/// Builds a [`Layer`] by calling `pixel(x, y)` for every texel in row-major order.
pub fn rgba_layer(mut pixel: impl FnMut(u32, u32) -> [u8; 4]) -> Layer {
    let mut pixels = Vec::with_capacity(LAYER_TEXELS);
    for y in 0..TEXTURE_PX {
        for x in 0..TEXTURE_PX {
            pixels.push(pixel(x, y));
        }
    }
    layer_from_vec(pixels)
}

/// A 32-bit hash of three words (PCG's output permutation over a mix).
pub fn hash3(x: u32, y: u32, z: u32) -> u32 {
    let mut v = x
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(y.wrapping_mul(0x85EB_CA77))
        .wrapping_add(z.wrapping_mul(0xC2B2_AE3D));
    v = v.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let word = ((v >> ((v >> 28) + 4)) ^ v).wrapping_mul(277_803_737);
    (word >> 22) ^ word
}

/// A hash as a value in [0, 1).
pub fn unit(h: u32) -> f32 {
    (h >> 8) as f32 / 16_777_216.0
}

/// The smoothstep polynomial on [0, 1].
pub fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// `smooth` of `(x - a) / (b - a)`, clamped.
pub fn ramp(a: f32, b: f32, x: f32) -> f32 {
    smooth(((x - a) / (b - a)).clamp(0.0, 1.0))
}

/// Value noise in [0, 1] at texture coordinates `(u, v)` (each in [0, 1), wrapping) on a lattice
/// of `px` × `py` cells over the texture, so it tiles.
pub fn periodic_noise(u: f32, v: f32, px: u32, py: u32, seed: u32) -> f32 {
    let (x, y) = (u.rem_euclid(1.0) * px as f32, v.rem_euclid(1.0) * py as f32);
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (smooth(x - x0), smooth(y - y0));
    let (i0, j0) = (x0 as u32 % px, y0 as u32 % py);
    let (i1, j1) = ((i0 + 1) % px, (j0 + 1) % py);
    let at = |i, j| unit(hash3(i, j, seed));
    let a = at(i0, j0) + (at(i1, j0) - at(i0, j0)) * fx;
    let b = at(i0, j1) + (at(i1, j1) - at(i0, j1)) * fx;
    a + (b - a) * fy
}

/// Fractal [`periodic_noise`]: `octaves` octaves from `px` × `py` cells, each twice as fine and
/// half as strong, in [0, 1].
pub fn fbm(u: f32, v: f32, px: u32, py: u32, octaves: u32, seed: u32) -> f32 {
    let (mut sum, mut weight, mut total) = (0.0, 1.0, 0.0);
    for o in 0..octaves {
        sum += weight * periodic_noise(u, v, px << o, py << o, seed.wrapping_add(o * 101));
        total += weight;
        weight *= 0.5;
    }
    sum / total
}

/// Cellular noise: jittered points on a `cells` × `cells` lattice that wraps.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Cells {
    /// The distance (in cells) to the nearest point.
    pub f1: f32,
    /// The distance to the second-nearest point.
    pub f2: f32,
    /// The nearest point's cell hash (the same for every texel of that cell, across the wrap).
    pub id: u32,
}

/// [`Cells`] at `(u, v)`.
pub fn worley(u: f32, v: f32, cells: u32, seed: u32) -> Cells {
    let (x, y) = (
        u.rem_euclid(1.0) * cells as f32,
        v.rem_euclid(1.0) * cells as f32,
    );
    let (cx, cy) = (x.floor() as i32, y.floor() as i32);
    let mut out = Cells {
        f1: f32::MAX,
        f2: f32::MAX,
        id: 0,
    };
    for j in -1..=1 {
        for i in -1..=1 {
            let (gx, gy) = (cx + i, cy + j);
            let (wx, wy) = (
                gx.rem_euclid(cells as i32) as u32,
                gy.rem_euclid(cells as i32) as u32,
            );
            let h = hash3(wx, wy, seed);
            let px = gx as f32 + 0.15 + 0.7 * unit(h);
            let py = gy as f32 + 0.15 + 0.7 * unit(h.rotate_right(7));
            let d = (px - x).hypot(py - y);
            if d < out.f1 {
                out.f2 = out.f1;
                out.f1 = d;
                out.id = h;
            } else if d < out.f2 {
                out.f2 = d;
            }
        }
    }
    out
}

/// One generated texel: the shade (a multiplier of the palette colour, per channel), the height
/// (0 to 1, for the normals) and the roughness.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Texel {
    pub shade: [f32; 3],
    pub height: f32,
    pub rough: f32,
}

impl Texel {
    pub fn grey(shade: f32, height: f32, rough: f32) -> Texel {
        Texel {
            shade: [shade; 3],
            height,
            rough,
        }
    }
}

/// A surface's texels over the texture, row-major, at texel centres.
pub fn texels(texel: impl Fn(f32, f32) -> Texel) -> Vec<Texel> {
    let n = TEXTURE_PX as usize;
    (0..n * n)
        .map(|i| {
            let (col, row) = (i % n, i / n);
            texel((col as f32 + 0.5) / n as f32, (row as f32 + 0.5) / n as f32)
        })
        .collect()
}

/// The mean shade of `texels`, per channel.
pub fn mean_shade(texels: &[Texel]) -> [f32; 3] {
    let mut mean = [0.0f64; 3];
    for t in texels {
        for (m, s) in mean.iter_mut().zip(t.shade) {
            *m += f64::from(s);
        }
    }
    mean.map(|m| (m / texels.len() as f64) as f32)
}

/// The normal-and-roughness layer of `texels`: the tangent-space normal of the height field
/// (its slope scaled by `relief`, wrapping neighbours) in red, green and blue, the roughness in
/// alpha.
pub fn normal_rough_layer(texels: &[Texel], relief: f32) -> Layer {
    let n = TEXTURE_PX as usize;
    let height = |col: usize, row: usize| texels[(row % n) * n + (col % n)].height;
    let pixels = (0..n * n)
        .map(|i| {
            let (col, row) = (i % n, i / n);
            let dx = height(col + 1, row) - height(col + n - 1, row);
            let dy = height(col, row + 1) - height(col, row + n - 1);
            let (x, y, z) = (-dx * relief, -dy * relief, 1.0);
            let len = (x * x + y * y + z * z).sqrt();
            let b = |c: f32| ((c / len * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8;
            let r = (texels[i].rough * 255.0).round().clamp(0.0, 255.0) as u8;
            [b(x), b(y), b(z), r]
        })
        .collect();
    layer_from_vec(pixels)
}

fn srgb_to_linear(c: u8) -> f32 {
    let s = f32::from(c) / 255.0;
    if s <= 0.04045 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

/// Linear light `l` as an sRGB byte.
pub fn linear_to_srgb(l: f32) -> u8 {
    let s = if l <= 0.003_130_8 {
        l * 12.92
    } else {
        1.055 * l.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0).round().clamp(0.0, 255.0) as u8
}

/// The 2 × 2 texels of `level` (side `side`) under texel `i` of the next level.
fn quad(level: &[[u8; 4]], side: usize, i: usize) -> [[u8; 4]; 4] {
    let half = side / 2;
    let (col, row) = (2 * (i % half), 2 * (i / half));
    [
        level[row * side + col],
        level[row * side + col + 1],
        level[(row + 1) * side + col],
        level[(row + 1) * side + col + 1],
    ]
}

/// The next mip of an sRGB colour layer: each texel the mean of its 2 × 2 in linear light.
pub fn colour_mip(level: &[[u8; 4]], side: usize) -> Vec<[u8; 4]> {
    let half = side / 2;
    (0..half * half)
        .map(|i| {
            let px = quad(level, side, i);
            let mut out = [0u8; 4];
            for (k, o) in out.iter_mut().enumerate().take(3) {
                *o = linear_to_srgb(px.iter().map(|p| srgb_to_linear(p[k])).sum::<f32>() / 4.0);
            }
            out[3] = 255;
            out
        })
        .collect()
}

/// The next mip of a linear layer: each channel the mean of its 2 × 2.
pub fn linear_mip(level: &[[u8; 4]], side: usize) -> Vec<[u8; 4]> {
    let half = side / 2;
    (0..half * half)
        .map(|i| {
            let px = quad(level, side, i);
            let mut out = [0u8; 4];
            for (k, o) in out.iter_mut().enumerate() {
                let sum: u32 = px.iter().map(|p| u32::from(p[k])).sum();
                *o = ((sum + 2) / 4) as u8;
            }
            out
        })
        .collect()
}

/// The next mip of a normal-and-roughness layer: the normals averaged and renormalised, the
/// roughness averaged.
pub fn normal_mip(level: &[[u8; 4]], side: usize) -> Vec<[u8; 4]> {
    let half = side / 2;
    (0..half * half)
        .map(|i| {
            let px = quad(level, side, i);
            let mut n = [0.0f32; 3];
            let mut rough = 0.0;
            for p in px {
                for k in 0..3 {
                    n[k] += f32::from(p[k]) / 255.0 * 2.0 - 1.0;
                }
                rough += f32::from(p[3]);
            }
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
            let b = |c: f32| ((c / len * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8;
            [b(n[0]), b(n[1]), b(n[2]), (rough / 4.0).round() as u8]
        })
        .collect()
}

/// One mip step: a level's texels and side to the next level's texels.
pub type MipStep = fn(&[[u8; 4]], usize) -> Vec<[u8; 4]>;

/// A [`TEXTURE_PX`] layer and its mips, down to 1 × 1, in mip order.
pub fn mip_chain(level0: &[[u8; 4]; LAYER_TEXELS], next: MipStep) -> Vec<Vec<[u8; 4]>> {
    let mut levels = vec![level0.to_vec()];
    let mut side = TEXTURE_PX as usize;
    while side > 1 {
        let down = next(levels.last().expect("a level"), side);
        levels.push(down);
        side /= 2;
    }
    levels
}

/// Mip levels of a [`TEXTURE_PX`] texture.
pub fn mip_levels() -> u32 {
    TEXTURE_PX.ilog2() + 1
}

/// The bytes of one layer with every mip.
pub fn layer_bytes() -> usize {
    (0..mip_levels())
        .map(|m| ((TEXTURE_PX >> m) * (TEXTURE_PX >> m) * 4) as usize)
        .sum()
}

// ---------------------------------------------------------------------------------------------
// Natural surfaces (Task 12a)

/// A natural surface's detail texture.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Natural {
    Soil,
    Sand,
    RockFace,
    Gravel,
    Grass,
    Moss,
    BoulderRock,
    Bark,
    Leaf,
}

impl Natural {
    /// Every surface, in layer order (`ALL[i].detail_layer() == 2 × i`).
    pub const ALL: [Natural; 9] = [
        Natural::Soil,
        Natural::Sand,
        Natural::RockFace,
        Natural::Gravel,
        Natural::Grass,
        Natural::Moss,
        Natural::BoulderRock,
        Natural::Bark,
        Natural::Leaf,
    ];

    /// Its detail layer in [`natural_texture_array`] (`NATURAL_*` in the shaders is this).
    pub fn detail_layer(self) -> u32 {
        2 * self as u32
    }

    /// Its name in the shaders' layer constants (`NATURAL_SOIL` ...).
    pub fn shader_name(self) -> &'static str {
        match self {
            Natural::Soil => "NATURAL_SOIL",
            Natural::Sand => "NATURAL_SAND",
            Natural::RockFace => "NATURAL_ROCK_FACE",
            Natural::Gravel => "NATURAL_GRAVEL",
            Natural::Grass => "NATURAL_GRASS",
            Natural::Moss => "NATURAL_MOSS",
            Natural::BoulderRock => "NATURAL_BOULDER_ROCK",
            Natural::Bark => "NATURAL_BARK",
            Natural::Leaf => "NATURAL_LEAF",
        }
    }

    /// The colour (sRGB) the surface was drawn for: its look where the palette gives this colour.
    /// In the game the palette entry under it (biome, era) takes its place.
    pub fn palette(self) -> [u8; 3] {
        match self {
            Natural::Soil => [128, 102, 76],
            Natural::Sand => [206, 182, 140],
            Natural::RockFace => [132, 124, 114],
            Natural::Gravel => [146, 136, 120],
            Natural::Grass => [104, 128, 64],
            Natural::Moss => [84, 110, 52],
            Natural::BoulderRock => [128, 122, 112],
            Natural::Bark => [74, 58, 44],
            Natural::Leaf => [76, 112, 48],
        }
    }

    /// How bumpy its normal layer is (the height field's slope scale).
    fn relief(self) -> f32 {
        match self {
            Natural::RockFace | Natural::BoulderRock => 3.0,
            Natural::Gravel => 3.5,
            Natural::Bark => 4.0,
            Natural::Soil | Natural::Moss => 1.6,
            Natural::Grass => 2.0,
            Natural::Sand => 1.0,
            Natural::Leaf => 0.8,
        }
    }

    /// The generated texel at `(u, v)`.
    pub fn texel(self, u: f32, v: f32) -> Texel {
        match self {
            Natural::Soil => soil(u, v),
            Natural::Sand => sand(u, v),
            Natural::RockFace => rock_face(u, v),
            Natural::Gravel => gravel(u, v),
            Natural::Grass => grass(u, v),
            Natural::Moss => moss(u, v),
            Natural::BoulderRock => boulder_rock(u, v),
            Natural::Bark => bark(u, v),
            Natural::Leaf => leaf(u, v),
        }
    }
}

/// Bare soil: clods and crumbs, small dark pores and a few pale grains.
fn soil(u: f32, v: f32) -> Texel {
    let clods = fbm(u, v, 6, 6, 4, 201);
    let crumbs = periodic_noise(u, v, 96, 96, 202);
    let c = worley(u, v, 24, 203);
    let pore = 1.0 - ramp(0.0, 0.12, c.f1);
    let grain = f32::from(u8::from(unit(c.id) < 0.12)) * (1.0 - ramp(0.05, 0.18, c.f1));
    let shade = (0.8 + 0.4 * clods) * (0.93 + 0.14 * crumbs) * (1.0 - 0.3 * pore) + 0.25 * grain;
    Texel {
        shade: [shade * 1.02, shade, shade * 0.97],
        height: 0.3 + 0.5 * clods + 0.15 * crumbs - 0.25 * pore,
        rough: 0.96,
    }
}

/// Sand: fine grain over low wind ripples.
fn sand(u: f32, v: f32) -> Texel {
    let warp = fbm(u, v, 4, 4, 3, 211);
    let phase = (v * 6.0 + u * 2.0 + 0.6 * warp) * std::f32::consts::TAU;
    let ripple = 0.5 + 0.5 * phase.sin();
    let grain = periodic_noise(u, v, 192, 192, 212);
    let coarse = periodic_noise(u, v, 48, 48, 213);
    let shade = (0.94 + 0.08 * ripple) * (0.92 + 0.12 * grain) * (0.96 + 0.08 * coarse);
    Texel {
        shade: [shade, shade, shade * 0.98],
        height: 0.4 * ripple + 0.3 * grain + 0.2 * coarse,
        rough: 0.9,
    }
}

/// A rock face: bedding layers, fractures wandering across them (cell edges seen through a warp,
/// broken in places), grain and weathered patches.
fn rock_face(u: f32, v: f32) -> Texel {
    let warp_u = 0.12 * (fbm(u, v, 4, 4, 3, 225) - 0.5);
    let warp_v = 0.12 * (fbm(u, v, 4, 4, 3, 226) - 0.5);
    let c = worley(u + warp_u, v + warp_v, 4, 221);
    let open = ramp(0.5, 0.62, fbm(u, v, 6, 6, 2, 227));
    let crack = (1.0 - ramp(0.0, 0.04, c.f2 - c.f1)) * open;
    let layer =
        0.5 + 0.5 * ((v * 7.0 + 0.8 * fbm(u, v, 3, 3, 3, 228)) * std::f32::consts::TAU).sin();
    let block = 0.92 + 0.16 * unit(c.id);
    let face = fbm(u, v, 8, 8, 4, 222);
    let weather = ramp(0.55, 0.8, fbm(u, v, 3, 3, 3, 223));
    let speck = periodic_noise(u, v, 128, 128, 224);
    let shade = block
        * (0.8 + 0.32 * face)
        * (0.9 + 0.2 * layer)
        * (0.95 + 0.1 * speck)
        * (1.0 - 0.5 * crack)
        * (1.0 + 0.15 * weather);
    Texel {
        shade: [shade, shade * 0.99, shade * 0.97],
        height: 0.25 + 0.4 * face + 0.15 * layer - 0.45 * crack,
        rough: 0.85 + 0.1 * crack,
    }
}

/// Gravel (desert pavement): small rounded pebbles of their own tones lying apart on gritty
/// ground, not a packed mosaic.
fn gravel(u: f32, v: f32) -> Texel {
    let c = worley(u, v, 32, 231);
    let present = f32::from(u8::from(unit(c.id) < 0.6));
    let size = 0.22 + 0.18 * unit(c.id.rotate_right(5));
    let stone = present * (1.0 - ramp(0.6 * size, size, c.f1));
    let dome = (1.0 - c.f1 / size).clamp(0.0, 1.0);
    let tone = 0.8 + 0.45 * unit(c.id.rotate_right(13));
    let grit = periodic_noise(u, v, 192, 192, 232);
    let ground = 0.9 + 0.12 * fbm(u, v, 8, 8, 3, 233) + 0.06 * grit;
    let shadow = 1.0 - 0.12 * present * ramp(size, 1.3 * size, c.f1) * (1.0 - stone);
    let shade = (stone * tone * (0.95 + 0.1 * grit) + (1.0 - stone) * ground) * shadow;
    let warm = 0.97 + 0.06 * unit(c.id.rotate_right(11));
    Texel {
        shade: [shade * warm, shade, shade * (2.0 - warm)],
        height: 0.3 * ground + stone * (0.4 + 0.4 * dome),
        rough: 0.9 - 0.12 * stone,
    }
}

/// Grass seen from above: tufts of blades, lighter tips and darker gaps.
fn grass(u: f32, v: f32) -> Texel {
    let tufts = fbm(u, v, 8, 8, 3, 241);
    let blades = periodic_noise(u, v, 192, 32, 242);
    let across = periodic_noise(u, v, 32, 192, 243);
    let blade = blades.max(across);
    let gap = 1.0 - ramp(0.3, 0.6, tufts + 0.3 * blade);
    let dry = ramp(0.6, 0.85, fbm(u, v, 4, 4, 2, 244));
    let shade = (0.78 + 0.4 * blade) * (1.0 - 0.35 * gap);
    Texel {
        shade: [
            shade * (1.0 + 0.12 * dry),
            shade,
            shade * (0.95 - 0.05 * dry),
        ],
        height: 0.2 + 0.5 * blade * (1.0 - gap) + 0.3 * tufts,
        rough: 0.88,
    }
}

/// Moss and leaf litter on a forest floor: soft cushions and dark hollows.
fn moss(u: f32, v: f32) -> Texel {
    let cushions = fbm(u, v, 6, 6, 4, 251);
    let fine = periodic_noise(u, v, 128, 128, 252);
    let hollow = 1.0 - ramp(0.35, 0.55, cushions);
    let litter = worley(u, v, 10, 253);
    let leaf = f32::from(u8::from(unit(litter.id) < 0.3)) * ramp(0.0, 0.15, litter.f2 - litter.f1);
    let shade = (0.85 + 0.3 * cushions) * (0.92 + 0.16 * fine) * (1.0 - 0.3 * hollow);
    Texel {
        shade: [
            shade * (1.0 + 0.25 * leaf),
            shade * (1.0 - 0.05 * leaf),
            shade * (1.0 - 0.1 * leaf),
        ],
        height: 0.3 + 0.5 * cushions + 0.15 * fine,
        rough: 0.97,
    }
}

/// A boulder's rock: weathered mottling, grain and pits, fine cracks broken in places, and
/// ragged pale lichen crusts, strong enough to read across a rock a few metres off.
fn boulder_rock(u: f32, v: f32) -> Texel {
    let mottle = fbm(u, v, 3, 3, 3, 265);
    let grain = fbm(u, v, 8, 8, 4, 261);
    let warp_u = 0.1 * (fbm(u, v, 4, 4, 2, 267) - 0.5);
    let warp_v = 0.1 * (fbm(u, v, 4, 4, 2, 268) - 0.5);
    let c = worley(u + warp_u, v + warp_v, 5, 262);
    let open = ramp(0.52, 0.62, fbm(u, v, 5, 5, 2, 269));
    let crack = (1.0 - ramp(0.0, 0.03, c.f2 - c.f1)) * open;
    let pits = worley(u, v, 32, 263);
    let pit = 1.0 - ramp(0.0, 0.2, pits.f1);
    let crust = fbm(u, v, 6, 6, 4, 264);
    let lichen = ramp(0.6, 0.66, crust);
    let rock =
        (0.72 + 0.5 * mottle) * (0.8 + 0.4 * grain) * (1.0 - 0.55 * crack) * (1.0 - 0.3 * pit);
    let shade = rock * (1.0 - lichen) + lichen * (1.2 + 0.4 * (crust - 0.6));
    Texel {
        shade: [
            shade * (1.0 + 0.08 * lichen),
            shade * (1.0 + 0.06 * lichen),
            shade * (1.0 - 0.12 * lichen),
        ],
        height: 0.3 + 0.4 * grain + 0.2 * mottle - 0.4 * crack - 0.25 * pit + 0.1 * lichen,
        rough: 0.88 - 0.05 * lichen,
    }
}

/// Bark: vertical ridges and furrows (u across the trunk, v up it) broken by plates.
fn bark(u: f32, v: f32) -> Texel {
    let warp = fbm(u, v, 4, 8, 3, 271);
    let ridges = (std::f32::consts::PI * (u * 12.0 + 0.5 * warp)).sin().abs();
    let breaks = periodic_noise(u, v, 12, 6, 272);
    let ridge = ramp(0.25, 0.75, ridges) * (0.7 + 0.3 * breaks);
    let grain = periodic_noise(u, v, 96, 24, 273);
    let shade = (0.65 + 0.5 * ridge) * (0.92 + 0.16 * grain);
    Texel {
        shade: [shade, shade * 0.97, shade * 0.94],
        height: 0.2 + 0.7 * ridge + 0.1 * grain,
        rough: 0.92,
    }
}

/// A leaf: a midrib along v with paired veins, and faint mottling.
fn leaf(u: f32, v: f32) -> Texel {
    let across = (u.rem_euclid(1.0) - 0.5).abs();
    let rib = 1.0 - ramp(0.0, 0.02, across);
    let vein_phase = (v * 8.0 + across * 3.0).fract();
    let vein = 1.0 - ramp(0.0, 0.06, vein_phase.min(1.0 - vein_phase));
    let mottle = fbm(u, v, 4, 4, 3, 281);
    let shade = (0.9 + 0.2 * mottle) * (1.0 + 0.18 * vein.max(rib));
    Texel {
        shade: [shade * 1.02, shade, shade * 0.92],
        height: 0.5 + 0.2 * mottle + 0.25 * vein.max(rib),
        rough: 0.6,
    }
}

/// The detail factor's encoding: a texel's red, green and blue are the factor halved.
pub const DETAIL_SCALE: f32 = 2.0;

/// A natural surface's mip-0 layers: detail (the factor over the texture's mean, halved, and
/// the height) and normal-and-roughness, row-major, [`TEXTURE_PX`]² texels each.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NaturalTexture {
    pub detail: Layer,
    pub normal_rough: Layer,
}

/// The mip-0 layers of a surface laid over a paint: a boat's wood or an animal's scales.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaintTexture {
    /// The factor over the texture's mean, halved ([`DETAIL_SCALE`]), in linear light; opaque.
    pub shade: Layer,
    pub normal_rough: Layer,
}

/// The surface `texel` draws, its heights scaled by `relief`.
pub fn paint_texture(texel: impl Fn(f32, f32) -> Texel, relief: f32) -> PaintTexture {
    let all = texels(texel);
    let mean = mean_shade(&all);
    let byte = |factor: f32| (factor / DETAIL_SCALE * 255.0).round().clamp(0.0, 255.0) as u8;
    let shade = all
        .iter()
        .map(|t| {
            let [r, g, b] = [0, 1, 2].map(|k| byte(t.shade[k] / mean[k]));
            [r, g, b, 255]
        })
        .collect();
    PaintTexture {
        shade: layer_from_vec(shade),
        normal_rough: normal_rough_layer(&all, relief),
    }
}

/// The factor `detail` encodes (per channel).
pub fn decode_detail(texel: [u8; 4]) -> [f32; 3] {
    [0, 1, 2].map(|k| f32::from(texel[k]) / 255.0 * DETAIL_SCALE)
}

/// A natural surface's mip-0 layers.
pub fn natural_texture(surface: Natural) -> NaturalTexture {
    let all = texels(|u, v| surface.texel(u, v));
    let mean = mean_shade(&all);
    let detail = all
        .iter()
        .map(|t| {
            let c = |k: usize| {
                (t.shade[k] / mean[k] / DETAIL_SCALE * 255.0)
                    .round()
                    .clamp(0.0, 255.0) as u8
            };
            let h = (t.height.clamp(0.0, 1.0) * 255.0).round() as u8;
            [c(0), c(1), c(2), h]
        })
        .collect();
    NaturalTexture {
        detail: layer_from_vec(detail),
        normal_rough: normal_rough_layer(&all, surface.relief()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const N: usize = TEXTURE_PX as usize;

    /// Opposite edges match: one texel past the last column (row) the generator gives the first
    /// column's (row's) texel again, so the edge is an ordinary neighbour step (the normals use
    /// wrapping neighbours, so they follow).
    #[test]
    fn every_natural_texture_tiles_seamlessly() {
        let n = N as f32;
        let close = |a: Texel, b: Texel| {
            a.shade
                .iter()
                .zip(b.shade)
                .all(|(x, y)| (x - y).abs() < 1e-3)
                && (a.height - b.height).abs() < 1e-3
                && (a.rough - b.rough).abs() < 1e-3
        };
        for s in Natural::ALL {
            for k in 0..N {
                let w = (k as f32 + 0.5) / n;
                let (first, past) = (0.5 / n, (n + 0.5) / n);
                assert!(close(s.texel(first, w), s.texel(past, w)), "{s:?} row {k}");
                assert!(
                    close(s.texel(w, first), s.texel(w, past)),
                    "{s:?} column {k}"
                );
            }
        }
    }

    /// The factor's mean is 1, so the palette entry times the texture has the palette's mean:
    /// within 3 per channel (rounding and clamping) for the colour each surface was drawn for.
    /// And each has detail, not a flat fill.
    #[test]
    fn each_mean_matches_its_palette_entry() {
        for s in Natural::ALL {
            let t = natural_texture(s);
            for k in 0..3 {
                let palette = f64::from(s.palette()[k]);
                let mean = t
                    .detail
                    .iter()
                    .map(|d| palette * f64::from(decode_detail(*d)[k]))
                    .sum::<f64>()
                    / t.detail.len() as f64;
                assert!(
                    (mean - palette).abs() < 3.0,
                    "{s:?} {k}: {mean} vs {palette}"
                );
            }
            let red: Vec<u8> = t.detail.iter().map(|d| d[0]).collect();
            let spread = red.iter().max().unwrap() - red.iter().min().unwrap();
            assert!(spread > 20, "{s:?}: {spread}");
            // Nothing clipped at the encoding's top (a factor of 2).
            let clipped = t.detail.iter().filter(|d| d[..3].contains(&255)).count();
            assert!(clipped * 1000 < t.detail.len(), "{s:?}: {clipped} clipped");
        }
    }

    /// Writes each natural surface as it looks over the colour it was drawn for (the detail
    /// factor times [`Natural::palette`]) and its normals, as binary PPM files, into
    /// `TIMEFLY_TEXTURE_SHEET_DIR`: a contact sheet for review (`docs/testing/m5/textures.md`).
    #[test]
    #[ignore = "writes files: set TIMEFLY_TEXTURE_SHEET_DIR"]
    fn write_natural_texture_sheet() {
        let dir = std::env::var("TIMEFLY_TEXTURE_SHEET_DIR").expect("TIMEFLY_TEXTURE_SHEET_DIR");
        for s in Natural::ALL {
            let t = natural_texture(s);
            let palette = s.palette();
            let colour: Vec<u8> = t
                .detail
                .iter()
                .flat_map(|d| {
                    let f = decode_detail(*d);
                    [0, 1, 2]
                        .map(|k| (f32::from(palette[k]) * f[k]).round().clamp(0.0, 255.0) as u8)
                })
                .collect();
            let normal: Vec<u8> = t
                .normal_rough
                .iter()
                .flat_map(|n| [n[0], n[1], n[2]])
                .collect();
            for (kind, bytes) in [("colour", colour), ("normal", normal)] {
                let mut file = format!("P6\n{N} {N}\n255\n").into_bytes();
                file.extend(bytes);
                let name = format!("{dir}/{}-{kind}.ppm", s.shader_name().to_lowercase());
                std::fs::write(name, file).unwrap();
            }
        }
    }

    #[test]
    fn mips_average_their_quads() {
        let level = vec![
            [0, 10, 255, 1],
            [2, 10, 255, 2],
            [4, 10, 0, 3],
            [6, 10, 0, 4],
        ];
        assert_eq!(linear_mip(&level, 2), vec![[3, 10, 128, 3]]);
        let flat = vec![[128, 128, 255, 200]; 4];
        assert_eq!(normal_mip(&flat, 2)[0][3], 200);
    }

    #[test]
    fn natural_shader_names_are_distinct_and_prefixed() {
        let mut seen = std::collections::HashSet::new();
        for kind in Natural::ALL {
            let name = kind.shader_name();
            assert!(name.starts_with("NATURAL_"), "{kind:?}: {name}");
            assert!(seen.insert(name), "duplicate {name}");
        }
        assert_eq!(seen.len(), Natural::ALL.len());
        assert_eq!(Natural::Soil.shader_name(), "NATURAL_SOIL");
        assert_eq!(Natural::RockFace.shader_name(), "NATURAL_ROCK_FACE");
        assert_eq!(Natural::BoulderRock.shader_name(), "NATURAL_BOULDER_ROCK");
        assert_eq!(Natural::Leaf.shader_name(), "NATURAL_LEAF");
    }

    #[test]
    fn cells_keep_their_id_across_the_wrap() {
        let n = 64.0;
        for k in 0..64 {
            let w = (k as f32 + 0.5) / n;
            assert_eq!(
                worley(0.5 / n, w, 7, 9).id,
                worley(1.0 + 0.5 / n, w, 7, 9).id
            );
        }
    }

    mod properties {
        use super::*;
        use proptest::prelude::*;

        proptest! {
            #[test]
            fn periodic_noise_and_fbm_wrap_and_stay_in_unit_interval(
                u in -10.0f32..10.0,
                v in -10.0f32..10.0,
                ku in -5i32..5,
                kv in -5i32..5,
                px in 1u32..=16,
                py in 1u32..=16,
                octaves in 1u32..=4,
                seed in any::<u32>(),
            ) {
                let n0 = periodic_noise(u, v, px, py, seed);
                let n1 = periodic_noise(u + ku as f32, v + kv as f32, px, py, seed);
                prop_assert!((0.0..=1.0).contains(&n0) && (0.0..=1.0).contains(&n1));
                prop_assert!((n0 - n1).abs() <= 1e-4, "{n0} vs {n1} at ({u},{v}) + ({ku},{kv})");

                let f0 = fbm(u, v, px, py, octaves, seed);
                let f1 = fbm(u + ku as f32, v + kv as f32, px, py, octaves, seed);
                prop_assert!((0.0..=1.0).contains(&f0) && (0.0..=1.0).contains(&f1));
                prop_assert!((f0 - f1).abs() <= 1e-4, "{f0} vs {f1} at ({u},{v}) + ({ku},{kv})");
            }

            #[test]
            fn worley_wraps_and_orders_distances(
                u in -5.0f32..5.0,
                v in -5.0f32..5.0,
                ku in -3i32..3,
                kv in -3i32..3,
                cells in 2u32..=16,
                seed in any::<u32>(),
            ) {
                let c0 = worley(u, v, cells, seed);
                let c1 = worley(u + ku as f32, v + kv as f32, cells, seed);
                prop_assert!(c0.f1 >= 0.0 && c0.f1 <= c0.f2);
                prop_assert!(c1.f1 >= 0.0 && c1.f1 <= c1.f2);
                prop_assert!((c0.f1 - c1.f1).abs() <= 1e-3, "{c0:?} vs {c1:?}");
                prop_assert!((c0.f2 - c1.f2).abs() <= 1e-3, "{c0:?} vs {c1:?}");
            }

            #[test]
            fn ramp_is_monotone_and_clamped(
                a in -100.0f32..100.0,
                span in 0.01f32..100.0,
                x in -200.0f32..200.0,
                dx in 0.0f32..200.0,
            ) {
                let b = a + span;
                let rx = ramp(a, b, x);
                let ry = ramp(a, b, x + dx);
                prop_assert!((0.0..=1.0).contains(&rx) && (0.0..=1.0).contains(&ry));
                prop_assert!(rx <= ry, "{rx} > {ry} for [{a}, {b}] at {x}, {}", x + dx);
                prop_assert_eq!(ramp(a, b, a), 0.0);
                prop_assert_eq!(ramp(a, b, b), 1.0);
            }

            #[test]
            fn mip_helpers_preserve_size_and_channel_bounds(
                side in prop::sample::select(vec![2usize, 4, 8]),
                data in prop::collection::vec(any::<[u8; 4]>(), 64),
            ) {
                let level = &data[..side * side];
                let half = side / 2;
                let expected = half * half;
                let cm = colour_mip(level, side);
                let lm = linear_mip(level, side);
                let nm = normal_mip(level, side);
                prop_assert_eq!(cm.len(), expected);
                prop_assert_eq!(lm.len(), expected);
                prop_assert_eq!(nm.len(), expected);
                for (i, ((c, l), n)) in cm.iter().zip(&lm).zip(&nm).enumerate() {
                    let q = quad(level, side, i);
                    prop_assert_eq!(c[3], 255);
                    for k in 0..4 {
                        let lo = q.iter().map(|p| p[k]).min().unwrap();
                        let hi = q.iter().map(|p| p[k]).max().unwrap();
                        prop_assert!((lo..=hi).contains(&l[k]), "ch {k}: {} not in [{lo}, {hi}]", l[k]);
                    }
                    let rlo = q.iter().map(|p| p[3]).min().unwrap();
                    let rhi = q.iter().map(|p| p[3]).max().unwrap();
                    prop_assert!((rlo..=rhi).contains(&n[3]), "rough {} not in [{rlo}, {rhi}]", n[3]);
                }
            }
        }
    }
}
