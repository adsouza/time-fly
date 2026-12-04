//! Generated kit textures (M5 plan D7, owner ruling O16): every settlement material's tiling
//! texture is made in code from its parameters, with no image files.
//!
//! - **Surfaces** ([`Surface`]): weathered baked brick in 1:2:4 proportions laid in English
//!   bond in mud mortar, mud plaster with cracks, whitewash, bundled reed, thatch, timber
//!   planks, coursed stone, hide and fired roof tile (pan and cover).
//! - **Layers.** Each surface is a colour layer (`Rgba8UnormSrgb`) and a normal-and-roughness
//!   layer (`Rgba8Unorm`: the tangent-space normal's x and y in red and green, z in blue, the
//!   roughness in alpha) of [`KIT_TEXTURE_PX`]², with a full mip chain, packed into two texture
//!   arrays, one layer per surface in [`Surface::ALL`] order ([`kit_texture_arrays`]).
//! - **Seamless.** Every pattern is periodic over the texture: the noise is value noise on a
//!   lattice that wraps ([`periodic_noise`]), and the courses, stalks and planks divide the side.
//! - **Colour.** A generator returns a shade (a per-channel multiplier around 1); the colour is
//!   the surface's palette entry ([`Surface::palette`]) times the shade over its mean, so the
//!   texture's mean colour is the palette's (up to clamping) and a kit's tint multiplies both.
//! - **Scale.** One texture spans [`KIT_TEXTURE_M`] of wall, so a brick course is 7.5 cm, as the
//!   Harappan standard brick (7 × 14 × 28 cm) with its joint.
//! - **Pure.** A surface's texture is a pure function of the surface (no clock, no thread), so
//!   every run makes the same bytes.

use bevy::image::Image;
use bevy::render::render_resource::TextureFormat;

use crate::textures::{
    TEXTURE_PX, Texel, colour_mip, fbm, hash3, mean_shade, mip_chain, mip_levels, normal_mip,
    normal_rough_layer, periodic_noise, smooth, texels, texture_array, unit, worley,
};

/// A kit texture's side (texels).
pub const KIT_TEXTURE_PX: u32 = TEXTURE_PX;
/// The wall one texture spans (m, each way).
pub const KIT_TEXTURE_M: f32 = 1.2;
/// All kit textures together, mips included, stay within this many bytes (plan: 6 MB).
pub const KIT_TEXTURE_BUDGET_BYTES: usize = 6 * 1024 * 1024;

/// Brick courses per texture: a course (brick and joint) is a unit, a header two, a stretcher
/// four (the 1:2:4 brick).
pub const BRICK_COURSES: u32 = 16;
/// A brick course's height (texels).
pub const BRICK_COURSE_PX: u32 = KIT_TEXTURE_PX / BRICK_COURSES;
/// A header's length along the wall (texels): the brick's width.
pub const BRICK_HEADER_PX: u32 = 2 * BRICK_COURSE_PX;
/// A stretcher's length along the wall (texels): the brick's length.
pub const BRICK_STRETCHER_PX: u32 = 4 * BRICK_COURSE_PX;
/// A mortar joint's thickness (share of a course).
const BRICK_JOINT: f32 = 0.14;

/// A settlement material's surface (`kits.json` names them).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Surface {
    BakedBrick,
    MudPlaster,
    Whitewash,
    Reed,
    Thatch,
    Timber,
    Stone,
    Hide,
    RoofTile,
}

impl Surface {
    /// Every surface, in layer order (`ALL[i].layer() == i`).
    pub const ALL: [Surface; 9] = [
        Surface::BakedBrick,
        Surface::MudPlaster,
        Surface::Whitewash,
        Surface::Reed,
        Surface::Thatch,
        Surface::Timber,
        Surface::Stone,
        Surface::Hide,
        Surface::RoofTile,
    ];

    /// Its layer in the texture arrays.
    pub fn layer(self) -> u32 {
        self as u32
    }

    /// Its name in `kits.json`.
    pub fn name(self) -> &'static str {
        match self {
            Surface::BakedBrick => "baked_brick",
            Surface::MudPlaster => "mud_plaster",
            Surface::Whitewash => "whitewash",
            Surface::Reed => "reed",
            Surface::Thatch => "thatch",
            Surface::Timber => "timber",
            Surface::Stone => "stone",
            Surface::Hide => "hide",
            Surface::RoofTile => "roof_tile",
        }
    }

    /// The surface named `name` in `kits.json`.
    pub fn from_name(name: &str) -> Option<Surface> {
        Surface::ALL.into_iter().find(|s| s.name() == name)
    }

    /// Its mean colour (sRGB bytes): the texture's mean, and the colour the block and far tiers
    /// draw it with, so the switch at the full-mesh range keeps the colour.
    pub fn palette(self) -> [u8; 3] {
        match self {
            Surface::BakedBrick => [150, 102, 78],
            Surface::MudPlaster => [176, 148, 112],
            Surface::Whitewash => [224, 219, 204],
            Surface::Reed => [172, 154, 100],
            Surface::Thatch => [158, 132, 84],
            Surface::Timber => [124, 90, 60],
            Surface::Stone => [150, 141, 126],
            Surface::Hide => [148, 114, 84],
            Surface::RoofTile => [164, 94, 66],
        }
    }

    /// How bumpy its normal layer is (the height field's slope scale).
    fn relief(self) -> f32 {
        match self {
            Surface::BakedBrick | Surface::Stone => 3.0,
            Surface::Reed | Surface::Thatch | Surface::RoofTile => 2.5,
            Surface::Timber => 1.5,
            Surface::MudPlaster | Surface::Hide => 1.2,
            Surface::Whitewash => 0.6,
        }
    }
}

/// A surface's mip-0 layers: colour (sRGB) and normal-and-roughness bytes, row-major,
/// [`KIT_TEXTURE_PX`]² texels each.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurfaceTexture {
    pub colour: Vec<[u8; 4]>,
    pub normal_rough: Vec<[u8; 4]>,
}

/// The distance (in course units) from a point `along` a course of bricks `pitch` long, shifted
/// by `offset`, to the nearest joint, and the brick's index along the course (wrapping at
/// `courses`).
fn brick_cell(along: f32, pitch: f32, offset: f32, courses: f32) -> (f32, u32) {
    let shifted = (along - offset).rem_euclid(courses);
    let index = (shifted / pitch).floor();
    let within = shifted - index * pitch;
    (within.min(pitch - within), index as u32)
}

/// Baked brick in English bond, as the Harappan walls stand: header courses (two units a brick)
/// between stretcher courses (four), the stretchers' joints falling near the headers' middles
/// but laid by hand, each course shifted a little and wavering, in mud mortar, darker than the
/// brick and worn back from its face. The bricks range from underfired buff through red to
/// overfired purple-brown, their arrises worn round and chipped, the faces dusted with silt.
fn baked_brick(u: f32, v: f32) -> Texel {
    let n = BRICK_COURSES as f32;
    // The courses waver by up to a twentieth of a course along the wall.
    let y = v * n + 0.05 * (2.0 * periodic_noise(u, v, 6, 1, 14) - 1.0);
    let x = u * n;
    let fy = y - y.floor();
    let course = y.floor().rem_euclid(n);
    let header = (course as u32).is_multiple_of(2);
    let lay = 0.35 * (2.0 * unit(hash3(course as u32, 0, 17)) - 1.0);
    let (pitch, offset) = if header { (2.0, lay) } else { (4.0, 1.0 + lay) };
    let (dx, index) = brick_cell(x, pitch, offset, n);
    // Worn, chipped arrises: the edge distance eaten by fine noise.
    let chip = 0.035 * fbm(u, v, 64, 64, 2, 15);
    let edge = dx.min(fy.min(1.0 - fy)) - chip;
    let brick = smooth(((edge - BRICK_JOINT * 0.35) / (BRICK_JOINT * 0.3)).clamp(0.0, 1.0));
    let id = hash3(index, course as u32, 11);
    // The firing: 0 underfired buff, 1 overfired; most bricks a middling red.
    let fire = unit(id);
    let tone = 0.82 + 0.26 * unit(hash3(id, 5, 18));
    let hue = if fire < 0.16 {
        // Buff: yellower, lighter.
        [1.08, 1.09, 1.05]
    } else if fire > 0.95 {
        // Overfired: darker, purple-brown.
        [0.84, 0.74, 0.74]
    } else {
        [1.0, 0.95, 0.92]
    };
    let grain = 0.88 + 0.24 * fbm(u, v, 32, 32, 3, 12);
    let worn = 0.86 + 0.14 * smooth((edge / 0.25).clamp(0.0, 1.0));
    // Silt dusting the faces, lighter and yellower, in drifts.
    let dust = smooth(((fbm(u, v, 4, 4, 3, 16) - 0.45) / 0.35).clamp(0.0, 1.0)) * 0.35;
    let red = tone * grain * worn;
    let brick_shade = [0, 1, 2].map(|k| {
        let b = red * hue[k];
        b + (b.max(0.9) * [1.12, 1.08, 0.98][k] - b) * dust
    });
    // Mud mortar, set back and in shadow: a dull grey-brown below the brick's tone.
    let mortar = 0.62 + 0.14 * fbm(u, v, 64, 64, 2, 13);
    let mortar_shade = [0.86 * mortar, 0.9 * mortar, 0.92 * mortar];
    let mix = |a: f32, b: f32| b + (a - b) * brick;
    Texel {
        shade: [
            mix(brick_shade[0], mortar_shade[0]),
            mix(brick_shade[1], mortar_shade[1]),
            mix(brick_shade[2], mortar_shade[2]),
        ],
        height: 0.1 + 0.8 * brick + 0.1 * grain,
        rough: 0.97 - 0.1 * brick,
    }
}

/// Mud plaster over mud brick: mottled, with faint drying cracks in patches.
fn mud_plaster(u: f32, v: f32) -> Texel {
    let mottle = fbm(u, v, 4, 4, 4, 21);
    let cells = worley(u, v, 8, 22);
    let (f1, f2) = (cells.f1, cells.f2);
    let partial = fbm(u, v, 8, 8, 2, 23);
    // Hairline cracks, faint and in patches, over a gentle mottle: anything stronger repeats
    // every texture (1.2 m) and reads from a street's distance, or on a flat roof seen from
    // above, as a woven mat or a diamond lattice, not plaster (Mac renders of Ur and Thebes,
    // 2026-12-04).
    let crack = (1.0 - ((f2 - f1) / 0.03).clamp(0.0, 1.0))
        * smooth(((partial - 0.5) / 0.2).clamp(0.0, 1.0));
    let shade = (0.9 + 0.2 * mottle) * (1.0 - 0.15 * crack);
    Texel {
        shade: [shade * 1.02, shade, shade * 0.97],
        height: 0.55 + 0.15 * mottle - 0.15 * crack,
        rough: 0.92,
    }
}

/// Whitewash: near-white, with faint vertical brush strokes and soiling toward patches.
fn whitewash(u: f32, v: f32) -> Texel {
    let strokes = periodic_noise(u, v, 48, 6, 31);
    let soil = fbm(u, v, 4, 4, 3, 32);
    let shade = 0.96 + 0.06 * strokes - 0.08 * smooth(((soil - 0.55) / 0.3).clamp(0.0, 1.0));
    Texel::grey(shade, 0.5 + 0.2 * strokes, 0.82)
}

/// Bundled reed: vertical stalks, each a rounded strip of its own tone, bound by cord every
/// quarter of the texture.
fn reed(u: f32, v: f32) -> Texel {
    const STALKS: f32 = 48.0;
    let x = u * STALKS;
    let k = x.floor();
    let across = 2.0 * (x - k) - 1.0;
    let round = (1.0 - across * across).max(0.0).sqrt();
    let tone = 0.8 + 0.35 * unit(hash3(k.rem_euclid(STALKS) as u32, 0, 41));
    let streak = 0.92 + 0.16 * periodic_noise(u, v, 96, 4, 42);
    let band = (v * 4.0).fract();
    let cord = smooth((1.0 - (band - 0.5).abs() / 0.04).clamp(0.0, 1.0));
    let stalk = (0.6 + 0.45 * round) * tone * streak;
    let shade = stalk * (1.0 - cord) + 0.62 * cord;
    Texel {
        shade: [shade, shade, shade * 0.92],
        height: 0.2 + 0.6 * round + 0.2 * cord,
        rough: 0.78 + 0.15 * cord,
    }
}

/// Thatch: fine straw strands running down the roof, in overlapping courses whose lower edges
/// shade the course below.
fn thatch(u: f32, v: f32) -> Texel {
    let strands = periodic_noise(u, v, 128, 8, 51);
    let coarse = fbm(u, v, 16, 4, 3, 52);
    let course = (v * 6.0).fract();
    let lip = smooth(((course - 0.75) / 0.25).clamp(0.0, 1.0));
    let shade = (0.75 + 0.45 * strands) * (0.85 + 0.3 * coarse) * (1.0 - 0.3 * lip);
    Texel {
        shade: [shade, shade * 0.98, shade * 0.9],
        height: 0.3 + 0.4 * strands + 0.3 * (1.0 - lip),
        rough: 0.96,
    }
}

/// Timber: six vertical planks with flowing grain and dark gaps between them.
fn timber(u: f32, v: f32) -> Texel {
    const PLANKS: f32 = 6.0;
    let x = u * PLANKS;
    let k = x.floor();
    let within = x - k;
    let warp = fbm(u, v, 6, 2, 3, 61);
    let plank = k.rem_euclid(PLANKS) as u32;
    let phase = unit(hash3(plank, 0, 62));
    let rings = ((within * 7.0 + warp * 3.0 + phase * 7.0 + v * 2.0).fract() - 0.5).abs() * 2.0;
    let gap = 1.0 - smooth((within.min(1.0 - within) / 0.03).clamp(0.0, 1.0));
    let tone = 0.85 + 0.3 * unit(hash3(plank, 1, 63));
    let shade = tone * (0.82 + 0.25 * rings) * (1.0 - 0.6 * gap);
    Texel {
        shade: [shade, shade * 0.97, shade * 0.93],
        height: 0.7 - 0.6 * gap + 0.1 * rings,
        rough: 0.72 + 0.2 * gap,
    }
}

/// Coursed stone: eight courses of blocks of uneven length, each its own tone, in mortar.
fn stone(u: f32, v: f32) -> Texel {
    const COURSES: f32 = 8.0;
    let y = v * COURSES;
    let fy = y - y.floor();
    let course = y.floor().rem_euclid(COURSES);
    // Two blocks per two units along, the joint between each pair moved by up to half a unit.
    let x = u * COURSES + unit(hash3(course as u32, 0, 71)) * COURSES;
    let pair = (x / 2.0).floor();
    let wrapped = |p: f32| (p.rem_euclid(COURSES / 2.0)) as u32;
    let joint = 2.0 * pair + 0.5 + unit(hash3(wrapped(pair), course as u32, 72));
    let (left, right) = (2.0 * pair, 2.0 * pair + 2.0);
    let dx = (x - left).min(right - x).min((x - joint).abs());
    let edge = dx.min(fy.min(1.0 - fy));
    let block = smooth(((edge - 0.05) / 0.06).clamp(0.0, 1.0));
    let id = hash3(wrapped(pair) * 2 + u32::from(x > joint), course as u32, 73);
    let tone = 0.85 + 0.3 * unit(id);
    let face = 0.88 + 0.24 * fbm(u, v, 16, 16, 3, 74);
    let shade = block * tone * face + (1.0 - block) * 1.1;
    Texel {
        shade: [shade, shade, shade * 0.98],
        height: 0.2 + 0.6 * block + 0.2 * face,
        rough: 0.9,
    }
}

/// Hide: smooth leather with fine wrinkles and a stitched seam across the middle.
fn hide(u: f32, v: f32) -> Texel {
    let broad = fbm(u, v, 4, 4, 3, 81);
    let wrinkle = periodic_noise(u, v, 64, 32, 82);
    let seam = 1.0 - smooth(((v - 0.5).abs() / 0.012).clamp(0.0, 1.0));
    let stitch = seam * f32::from(u8::from((u * 32.0).fract() < 0.5));
    let shade = (0.85 + 0.3 * broad) * (0.95 + 0.1 * wrinkle) * (1.0 - 0.35 * stitch);
    Texel {
        shade: [shade, shade * 0.97, shade * 0.93],
        height: 0.5 + 0.25 * broad + 0.1 * wrinkle - 0.3 * seam,
        rough: 0.68,
    }
}

/// Tile channels across the texture (each a flat pan and a round cover), and tile rows down
/// it: covers 20 cm apart and rows 40 cm deep, the Roman tegula and imbrex, the Greek and
/// Chinese pan-and-cover roof.
pub const TILE_CHANNELS: u32 = 6;
pub const TILE_ROWS: u32 = 3;

/// Fired roof tile: channels of flat pans along `v` (down the slope, on a roof whose ridge
/// runs along `u`) between rounded covers, each row overlapping the one below with a shadowed
/// lip, every tile's firing a little different.
fn roof_tile(u: f32, v: f32) -> Texel {
    let x = u * TILE_CHANNELS as f32;
    let y = v * TILE_ROWS as f32;
    let (channel, fx) = (x.floor(), x - x.floor());
    let (row, fy) = (y.floor(), y - y.floor());
    // The cover over the joint between pans, a half round 0.35 of the channel wide.
    let off = (fx - 0.5).abs() / 0.175;
    let cover = if off < 1.0 {
        (1.0 - off * off).sqrt()
    } else {
        0.0
    };
    // Each row's lower lip casts a short shadow on the row below.
    let lip = smooth((fy / 0.08).clamp(0.0, 1.0));
    let id = hash3(
        (channel as u32) % TILE_CHANNELS,
        (row as u32) % TILE_ROWS,
        91,
    );
    let tone = 0.86 + 0.28 * unit(id);
    let grime = 0.9 + 0.2 * fbm(u, v, 8, 8, 3, 92);
    let lit = if cover > 0.0 {
        0.92 + 0.2 * cover
    } else {
        0.95
    };
    let shade = tone * grime * lit * (0.7 + 0.3 * lip);
    Texel {
        shade: [shade, shade * 0.97, shade * 0.95],
        height: 0.25 + 0.5 * cover + 0.25 * lip,
        rough: 0.8,
    }
}

fn texel(surface: Surface, u: f32, v: f32) -> Texel {
    match surface {
        Surface::BakedBrick => baked_brick(u, v),
        Surface::MudPlaster => mud_plaster(u, v),
        Surface::Whitewash => whitewash(u, v),
        Surface::Reed => reed(u, v),
        Surface::Thatch => thatch(u, v),
        Surface::Timber => timber(u, v),
        Surface::Stone => stone(u, v),
        Surface::Hide => hide(u, v),
        Surface::RoofTile => roof_tile(u, v),
    }
}

/// A surface's mip-0 layers.
pub fn surface_texture(surface: Surface) -> SurfaceTexture {
    let all = texels(|u, v| texel(surface, u, v));
    let mean = mean_shade(&all);
    let palette = surface.palette();
    let colour = all
        .iter()
        .map(|t| {
            let c = |k: usize| {
                (f32::from(palette[k]) * t.shade[k] / mean[k])
                    .round()
                    .clamp(0.0, 255.0) as u8
            };
            [c(0), c(1), c(2), 255]
        })
        .collect();
    SurfaceTexture {
        colour,
        normal_rough: normal_rough_layer(&all, surface.relief()),
    }
}

/// Mip levels of a [`KIT_TEXTURE_PX`] texture.
pub fn kit_mip_levels() -> u32 {
    mip_levels()
}

/// The two kit texture arrays (colour, normal-and-roughness), one layer per surface in
/// [`Surface::ALL`] order, each with every mip, repeating, filtered trilinearly.
pub fn kit_texture_arrays() -> (Image, Image) {
    let textures: Vec<SurfaceTexture> = Surface::ALL.into_iter().map(surface_texture).collect();
    let colour: Vec<_> = textures
        .iter()
        .map(|t| mip_chain(&t.colour, colour_mip))
        .collect();
    let normal: Vec<_> = textures
        .iter()
        .map(|t| mip_chain(&t.normal_rough, normal_mip))
        .collect();
    (
        texture_array(&colour, TextureFormat::Rgba8UnormSrgb),
        texture_array(&normal, TextureFormat::Rgba8Unorm),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const N: usize = KIT_TEXTURE_PX as usize;

    fn channel(layer: &[[u8; 4]], col: usize, row: usize, k: usize) -> f32 {
        f32::from(layer[row * N + col][k])
    }

    /// Opposite edges match: one texel past the last column (row) the generator gives the first
    /// column's (row's) texel again, so the edge between them is an ordinary neighbour step (the
    /// normals are taken with wrapping neighbours, so they follow).
    #[test]
    fn every_texture_tiles_seamlessly() {
        let n = N as f32;
        let close = |a: Texel, b: Texel| {
            a.shade
                .iter()
                .zip(b.shade)
                .all(|(x, y)| (x - y).abs() < 1e-3)
                && (a.height - b.height).abs() < 1e-3
                && (a.rough - b.rough).abs() < 1e-3
        };
        for s in Surface::ALL {
            for k in 0..N {
                let w = (k as f32 + 0.5) / n;
                let (first, past) = (0.5 / n, (n + 0.5) / n);
                assert!(
                    close(texel(s, first, w), texel(s, past, w)),
                    "{s:?} row {k}"
                );
                assert!(
                    close(texel(s, w, first), texel(s, w, past)),
                    "{s:?} column {k}"
                );
            }
        }
    }

    #[test]
    fn textures_are_byte_identical_across_runs() {
        for s in Surface::ALL {
            assert_eq!(surface_texture(s), surface_texture(s), "{s:?}");
        }
        let (a, b) = (kit_texture_arrays(), kit_texture_arrays());
        assert_eq!(a.0.data, b.0.data);
        assert_eq!(a.1.data, b.1.data);
    }

    /// Each texture's mean colour is its palette entry, within 3 per channel (clamping).
    #[test]
    fn each_mean_colour_matches_its_palette_entry() {
        for s in Surface::ALL {
            let t = surface_texture(s);
            for k in 0..3 {
                let mean =
                    t.colour.iter().map(|c| f64::from(c[k])).sum::<f64>() / t.colour.len() as f64;
                let want = f64::from(s.palette()[k]);
                assert!((mean - want).abs() < 3.0, "{s:?} {k}: {mean} vs {want}");
            }
            // A texture with detail, not a flat fill.
            let spread = t.colour.iter().map(|c| c[0]).max().unwrap()
                - t.colour.iter().map(|c| c[0]).min().unwrap();
            assert!(spread > 20, "{s:?}: {spread}");
        }
    }

    /// Both arrays, every layer and mip, fit the 6 MB budget.
    #[test]
    fn all_kit_textures_fit_the_budget_with_mips() {
        let (colour, normal) = kit_texture_arrays();
        assert_eq!(colour.texture_descriptor.mip_level_count, 9);
        let per_layer: usize = (0..kit_mip_levels()).map(|m| (N >> m) * (N >> m) * 4).sum();
        for image in [&colour, &normal] {
            let bytes = image.data.as_ref().unwrap().len();
            assert_eq!(bytes, per_layer * Surface::ALL.len());
        }
        let total = colour.data.unwrap().len() + normal.data.unwrap().len();
        assert!(total <= KIT_TEXTURE_BUDGET_BYTES, "{total}");
    }

    /// The brick's courses: a course, a header and a stretcher in 1:2:4, and the image's joints
    /// where the bond puts them (every course; every header along a header course, every
    /// stretcher along a stretcher course, the two staggered).
    #[test]
    fn the_brick_keeps_its_one_two_four_proportions() {
        assert_eq!(
            (
                BRICK_HEADER_PX / BRICK_COURSE_PX,
                BRICK_STRETCHER_PX / BRICK_COURSE_PX
            ),
            (2, 4)
        );
        // 7.5 cm courses: the 7 cm brick and its joint.
        assert!((KIT_TEXTURE_M / BRICK_COURSES as f32 - 0.075).abs() < 1e-6);
        let t = surface_texture(Surface::BakedBrick);
        let height = |col: usize, row: usize| channel(&t.normal_rough, col, row, 3);
        let _ = height;
        // Joints along a row: count runs of low relief (the mortar is rougher: alpha higher).
        let joints = |row: usize| {
            let rough: Vec<f32> = (0..N)
                .map(|c| channel(&t.normal_rough, c, row, 3))
                .collect();
            let cut = (rough.iter().cloned().fold(f32::MIN, f32::max)
                + rough.iter().cloned().fold(f32::MAX, f32::min))
                / 2.0;
            (0..N)
                .filter(|&c| rough[c] > cut && rough[(c + N - 1) % N] <= cut)
                .count()
        };
        let mid = |course: u32| (course * BRICK_COURSE_PX + BRICK_COURSE_PX / 2) as usize;
        // Course 0 is a header course, course 1 a stretcher course.
        assert_eq!(joints(mid(0)), N / BRICK_HEADER_PX as usize);
        assert_eq!(joints(mid(1)), N / BRICK_STRETCHER_PX as usize);
        // Every course boundary is a joint all along.
        for course in 0..BRICK_COURSES as usize {
            let row = course * BRICK_COURSE_PX as usize;
            let joint: f32 = (0..N).map(|c| channel(&t.normal_rough, c, row, 3)).sum();
            let middle: f32 = (0..N)
                .map(|c| channel(&t.normal_rough, c, row + BRICK_COURSE_PX as usize / 2, 3))
                .sum();
            assert!(joint > middle, "course {course}");
        }
    }

    #[test]
    fn surfaces_round_trip_their_names() {
        for (i, s) in Surface::ALL.into_iter().enumerate() {
            assert_eq!(s.layer() as usize, i);
            assert_eq!(Surface::from_name(s.name()), Some(s));
        }
        assert_eq!(Surface::from_name("glass"), None);
    }
}
