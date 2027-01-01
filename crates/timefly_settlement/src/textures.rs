//! Generated kit textures (M5 plan D7, owner ruling O16): every settlement material's tiling
//! texture is made in code from its parameters, with no image files.
//!
//! - **Surfaces** ([`Surface`]): weathered baked brick in 1:2:4 proportions laid in English
//!   bond in mud mortar, mud plaster with cracks, whitewash, bundled reed, thatch, timber
//!   planks, coursed stone, hide and fired roof tile (pan and cover); and for roads and
//!   bridges, asphalt (stone chips in tar) and painted steel (riveted plates); and for old
//!   streets and pavements, brick, cobbles, setts, slabs and tiles in their patterns
//!   ([`crate::paving`]).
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

use timefly_texgen::{
    Layer, TEXTURE_PX, Texel, colour_mip, fbm, hash3, layer_from_vec, mean_shade, mip_chain,
    mip_levels, normal_mip, normal_rough_layer, periodic_noise, smooth, texels, unit, worley,
};

/// A kit texture's side (texels).
pub const KIT_TEXTURE_PX: u32 = TEXTURE_PX;
/// The wall one texture spans (m, each way).
pub const KIT_TEXTURE_M: f32 = 1.2;
/// All kit textures together, mips included, stay within this many bytes (14 MB: the plan's
/// 6, the roads' and bridges' surfaces of 2026-12-27, and the old streets' paving of the day
/// after).
pub const KIT_TEXTURE_BUDGET_BYTES: usize = 14 * 1024 * 1024;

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
    /// Stone chips rolled into tar: a paved road.
    Asphalt,
    /// Riveted steel plates under coats of paint: a bridge's towers and girders.
    PaintedSteel,
    /// Paving bricks in herringbone: old pavements of New England, India and China, and Dutch streets.
    Herringbone,
    /// Paving bricks in pairs, turned about: a brick pavement.
    Basketweave,
    /// Round river stones set in sand: a street of before the 19th century.
    Cobbles,
    /// Squared granite blocks in courses across the street.
    Setts,
    /// Small stone cubes in arcs: the pavements of central Europe and Rome's streets.
    Fans,
    /// Large sawn or split slabs: York stone, bluestone, basalt.
    Flags,
    /// Barcelona's cement tiles, a flower pressed in each.
    Panot,
    /// Portugal's small limestone cubes, with waves of black ones.
    Calcada,
}

impl Surface {
    /// Every surface, in layer order (`ALL[i].layer() == i`).
    pub const ALL: [Surface; 19] = [
        Surface::BakedBrick,
        Surface::MudPlaster,
        Surface::Whitewash,
        Surface::Reed,
        Surface::Thatch,
        Surface::Timber,
        Surface::Stone,
        Surface::Hide,
        Surface::RoofTile,
        Surface::Asphalt,
        Surface::PaintedSteel,
        Surface::Herringbone,
        Surface::Basketweave,
        Surface::Cobbles,
        Surface::Setts,
        Surface::Fans,
        Surface::Flags,
        Surface::Panot,
        Surface::Calcada,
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
            Surface::Asphalt => "asphalt",
            Surface::PaintedSteel => "painted_steel",
            Surface::Herringbone => "herringbone",
            Surface::Basketweave => "basketweave",
            Surface::Cobbles => "cobbles",
            Surface::Setts => "setts",
            Surface::Fans => "fans",
            Surface::Flags => "flags",
            Surface::Panot => "panot",
            Surface::Calcada => "calcada",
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
            Surface::Asphalt => [96, 96, 95],
            Surface::PaintedSteel => [176, 176, 174],
            Surface::Herringbone => [148, 92, 74],
            Surface::Basketweave => [142, 96, 78],
            Surface::Cobbles => [134, 128, 117],
            Surface::Setts => [126, 124, 120],
            Surface::Fans => [142, 139, 133],
            Surface::Flags => [158, 152, 139],
            Surface::Panot => [166, 161, 150],
            Surface::Calcada => [182, 177, 166],
        }
    }

    /// How bumpy its normal layer is (the height field's slope scale).
    fn relief(self) -> f32 {
        match self {
            Surface::BakedBrick | Surface::Stone => 3.0,
            Surface::Cobbles => 3.0,
            Surface::Setts | Surface::Herringbone | Surface::Basketweave | Surface::Fans => 2.2,
            Surface::Flags | Surface::Panot | Surface::Calcada => 1.6,
            Surface::Reed | Surface::Thatch | Surface::RoofTile | Surface::Asphalt => 2.5,
            Surface::Timber => 1.5,
            Surface::MudPlaster | Surface::Hide | Surface::PaintedSteel => 1.2,
            Surface::Whitewash => 0.6,
        }
    }
}

/// A surface's mip-0 layers: colour (sRGB) and normal-and-roughness bytes, row-major,
/// [`KIT_TEXTURE_PX`]² texels each.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurfaceTexture {
    pub colour: Layer,
    pub normal_rough: Layer,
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

/// Stones across an asphalt texture: chips of 2 to 4 cm at the roads' 1.6 m repeat.
const CHIPS: u32 = 48;

/// Asphalt: stone chips of many greys in the dark tar that holds them, most still coated in it
/// and a few worn bare, gritty all over and worn paler in patches.
fn asphalt(u: f32, v: f32) -> Texel {
    // The chips lie as they were rolled, not in the lattice's rows.
    let stir = |seed| 0.03 * (periodic_noise(u, v, 24, 24, seed) - 0.5);
    let cells = worley(u + stir(101), v + stir(102), CHIPS, 103);
    let size = 0.3 + 0.22 * unit(cells.id.rotate_right(21));
    let chip = 1.0 - smooth(((cells.f1 - size + 0.16) / 0.22).clamp(0.0, 1.0));
    let kind = unit(cells.id.rotate_right(13));
    // Mostly tarred over, some bare grey, a few pale chips of quartz or limestone.
    let stone = if kind > 0.95 {
        1.9
    } else {
        0.8 + 0.75 * kind * kind
    };
    let grit = 0.78 + 0.44 * periodic_noise(u, v, 128, 128, 104);
    let worn = fbm(u, v, 6, 6, 4, 105);
    let shade = (0.62 + (stone - 0.62) * chip) * grit * (0.88 + 0.24 * worn);
    Texel {
        shade: [shade, shade, shade * 0.99],
        height: 0.2 + 0.5 * chip + 0.3 * grit,
        rough: 0.55 + 0.4 * chip,
    }
}

/// A painted steel texture's plates each way, and the rivets along a plate's edge.
const PLATES: f32 = 2.0;
const RIVETS: f32 = 8.0;

/// Painted steel: plates lapped and riveted along their edges, under brushed coats of paint that
/// have weathered in patches and streaked a little down the face.
fn painted_steel(u: f32, v: f32) -> Texel {
    let y = v * PLATES;
    let (row, fy) = (y.floor().rem_euclid(PLATES), y - y.floor());
    // Each course of plates breaks joint with the one below it.
    let x = u * PLATES + 0.5 * row;
    let fx = x - x.floor();
    let column = x.floor().rem_euclid(PLATES);
    let (dx, dy) = (fx.min(1.0 - fx), fy.min(1.0 - fy));
    let seam = 1.0 - smooth((dx.min(dy) / 0.014).clamp(0.0, 1.0));
    // A line of rivets just inside every edge: the distance to the nearest, in plates.
    let near = |along: f32, off: f32| {
        let pitch = ((along * RIVETS).fract() - 0.5).abs() / RIVETS;
        pitch.hypot(off - 0.05)
    };
    let rivet = 1.0 - smooth(((near(fx, dy).min(near(fy, dx)) - 0.008) / 0.014).clamp(0.0, 1.0));
    let tone = 0.98 + 0.04 * unit(hash3(column as u32, row as u32, 111));
    let weathered = fbm(u, v, 5, 5, 4, 112);
    let streak = periodic_noise(u, v, 48, 3, 113);
    let coat = periodic_noise(u, v, 96, 96, 114);
    // Faint: a stronger stain repeats up a tower's height as a woven pattern from far off.
    let shade = tone
        * (0.93 + 0.14 * weathered)
        * (0.94 + 0.12 * streak)
        * (0.95 + 0.1 * coat)
        * (1.0 - 0.22 * seam)
        * (1.0 + 0.07 * rivet);
    Texel {
        shade: [shade, shade, shade],
        height: 0.4 + 0.3 * rivet - 0.25 * seam + 0.12 * coat + 0.15 * weathered,
        rough: 0.35 + 0.3 * weathered + 0.2 * seam,
    }
}

/// Paving bricks across a texture of [`Surface::Herringbone`] or [`Surface::Basketweave`], each two
/// units long: 10 by 20 cm at the pavements' 1.6 m repeat.
const PAVER_UNITS: f32 = 16.0;

/// A paving brick whose nearest edge is `edge` units off, with its own `id`: its firing, its worn
/// arrises and the sand in its joints.
fn paver(u: f32, v: f32, edge: f32, id: u32) -> Texel {
    let edge = edge - 0.03 * fbm(u, v, 64, 64, 2, 121);
    let brick = smooth(((edge - 0.035) / 0.05).clamp(0.0, 1.0));
    let fire = unit(id);
    let hue = if fire < 0.12 {
        [1.12, 1.14, 1.08]
    } else if fire > 0.9 {
        [0.78, 0.74, 0.78]
    } else {
        [1.0, 0.98, 0.96]
    };
    let tone = 0.84 + 0.3 * unit(id.rotate_right(11));
    let grain = 0.88 + 0.24 * fbm(u, v, 48, 48, 3, 122);
    // Trodden dirt, broad and faint, so that the repeat doesn't show.
    let dirt = 0.93 + 0.14 * fbm(u, v, 3, 3, 3, 123);
    let worn = 0.86 + 0.14 * smooth((edge / 0.2).clamp(0.0, 1.0));
    let sand = 0.62 + 0.2 * periodic_noise(u, v, 128, 128, 124);
    let shade = [0, 1, 2].map(|k| {
        let face = tone * hue[k] * grain * worn;
        let joint = sand * [0.86, 1.0, 1.04][k];
        (joint + (face - joint) * brick) * dirt
    });
    Texel {
        shade,
        height: 0.15 + 0.7 * brick + 0.15 * grain,
        rough: 0.95 - 0.12 * brick,
    }
}

/// Bricks laid square to one another in zigzags, each end against its neighbour's side.
fn herringbone(u: f32, v: f32) -> Texel {
    let (x, y) = (u * PAVER_UNITS, v * PAVER_UNITS);
    let (i, j) = (x.floor(), y.floor());
    let (fx, fy) = (x - i, y - j);
    // Along each row of units the bricks repeat every four: one lying, then two standing halves.
    let (dx, dy, ci, cj, lying) = match (i - j).rem_euclid(4.0) as u32 {
        0 => (fx, fy.min(1.0 - fy), i, j, 0),
        1 => (1.0 - fx, fy.min(1.0 - fy), i - 1.0, j, 0),
        2 => (fx.min(1.0 - fx), 1.0 - fy, i, j - 1.0, 1),
        _ => (fx.min(1.0 - fx), fy, i, j, 1),
    };
    let wrap = |c: f32| c.rem_euclid(PAVER_UNITS) as u32;
    let id = hash3(wrap(ci), wrap(cj), 125 + lying);
    paver(u, v, dx.min(dy), id)
}

/// Bricks laid in pairs, each pair turned across the ones beside it.
fn basketweave(u: f32, v: f32) -> Texel {
    let (x, y) = (u * PAVER_UNITS, v * PAVER_UNITS);
    let (i, j) = ((x / 2.0).floor(), (y / 2.0).floor());
    let (fx, fy) = (x - 2.0 * i, y - 2.0 * j);
    let across = ((i + j).rem_euclid(2.0)) as u32;
    let (along, over) = if across == 0 { (fx, fy) } else { (fy, fx) };
    let half = over.floor().min(1.0);
    let edge = along
        .min(2.0 - along)
        .min(over - half)
        .min(half + 1.0 - over);
    let wrap = |c: f32| c.rem_euclid(PAVER_UNITS / 2.0) as u32;
    paver(u, v, edge, hash3(wrap(i), wrap(j), 127 + half as u32))
}

/// Cobbles in a row across the texture, and rows down it: stones of 11 to 14 cm at the streets'
/// 1.6 m repeat.
const COBBLES: [u32; 2] = [12, 14];

/// The cobbles nearest to `(u, v)`: how far (stones) the nearest's middle lies, how far inside its
/// own share of the ground this is, and its id. They lie nested, each row moved half a stone, and a
/// little anyhow.
fn cobble(u: f32, v: f32) -> (f32, f32, u32) {
    let [across, rows] = COBBLES;
    let (x, y) = (u * across as f32, v * rows as f32);
    let (mut first, mut second, mut id) = (f32::MAX, f32::MAX, 0);
    let row = y.floor() as i32;
    for j in row - 1..=row + 1 {
        let shift = 0.5 * j.rem_euclid(2) as f32;
        let column = (x - shift).floor() as i32;
        for i in column - 1..=column + 1 {
            let wrapped = |c: i32, n: u32| c.rem_euclid(n as i32) as u32;
            let h = hash3(wrapped(i, across), wrapped(j, rows), 133);
            let px = i as f32 + shift + 0.5 + 0.34 * (unit(h) - 0.5);
            let py = j as f32 + 0.5 + 0.34 * (unit(h.rotate_right(7)) - 0.5);
            // Each stone claims a little more or less than its share.
            let d = (px - x).hypot(py - y) - 0.12 * (unit(h.rotate_right(14)) - 0.5);
            if d < first {
                (second, first, id) = (first, d, h);
            } else if d < second {
                second = d;
            }
        }
    }
    (first, 0.5 * (second - first), id)
}

/// River cobbles: round heads of many greys and browns, standing out of packed earth.
fn cobbles(u: f32, v: f32) -> Texel {
    let (from_middle, from_next, id) = cobble(u, v);
    // The corners between stones are the earth's.
    let inside = from_next.min(0.8 * (0.62 - from_middle));
    let stone = smooth(((inside - 0.025) / 0.09).clamp(0.0, 1.0));
    let dome = smooth((inside / 0.4).clamp(0.0, 1.0));
    let kind = unit(id.rotate_right(9));
    let hue = if kind < 0.3 {
        [1.05, 1.0, 0.92]
    } else if kind < 0.45 {
        [0.96, 0.99, 1.04]
    } else {
        [1.0, 1.0, 0.98]
    };
    let tone = 0.8 + 0.38 * unit(id.rotate_right(17));
    let grain = 0.9 + 0.2 * fbm(u, v, 40, 40, 3, 134);
    let earth = 0.48 + 0.18 * periodic_noise(u, v, 128, 128, 135);
    let shade = [0, 1, 2].map(|k| {
        let face = tone * hue[k] * grain * (0.74 + 0.32 * dome);
        let joint = earth * [1.04, 0.98, 0.86][k];
        joint + (face - joint) * stone
    });
    Texel {
        shade,
        height: 0.1 + stone * (0.35 + 0.5 * dome),
        rough: 0.95 - 0.25 * stone * dome,
    }
}

/// Courses of setts across the texture's `u`: each 10 cm deep at the streets' 1.6 m repeat.
const SETT_COURSES: f32 = 16.0;

/// Granite setts: courses running across the street, broken joints, worn round at the edges.
fn setts(u: f32, v: f32) -> Texel {
    let x = u * SETT_COURSES + 0.10 * (periodic_noise(u, v, 4, 8, 141) - 0.5);
    let course = x.floor();
    let fx = x - course;
    let c = course.rem_euclid(SETT_COURSES) as u32;
    // Nine stones along each course of 1.6 m, their joints moved a little by hand.
    const LONG: f32 = 9.0;
    let y = v * LONG + 0.5 * course.rem_euclid(2.0) + 0.3 * unit(hash3(c, 0, 142));
    let joint = |k: f32| k + 0.22 * (unit(hash3(k.rem_euclid(LONG) as u32, c, 143)) - 0.5);
    let near = y.round();
    let k = if y >= joint(near) { near } else { near - 1.0 };
    let id = hash3(k.rem_euclid(LONG) as u32, c, 144);
    let dy = (y - joint(k)).min(joint(k + 1.0) - y) * (SETT_COURSES / LONG);
    let edge = fx.min(1.0 - fx).min(dy) - 0.05 * fbm(u, v, 48, 48, 2, 145);
    let stone = smooth(((edge - 0.03) / 0.09).clamp(0.0, 1.0));
    let dome = smooth((edge / 0.42).clamp(0.0, 1.0));
    let tone = 0.78 + 0.42 * unit(id);
    let warm = 0.06 * (unit(id.rotate_right(13)) - 0.5);
    let grain = 0.86 + 0.28 * fbm(u, v, 64, 64, 3, 146);
    let shade = [1.0 + warm, 1.0, 1.0 - warm].map(|hue| {
        let face = tone * hue * grain * (0.82 + 0.22 * dome);
        0.5 + (face - 0.5) * stone
    });
    Texel {
        shade,
        height: 0.1 + stone * (0.45 + 0.4 * dome),
        rough: 0.93 - 0.2 * dome,
    }
}

/// Stone cubes along one arc of [`Surface::Fans`], and arcs up the texture: cubes of 8 cm at the
/// 1.6 m repeat.
const FAN_CUBES: f32 = 20.0;
/// How far (textures) an arc rises over its ends.
const FAN_RISE: f32 = 0.19;

/// Small cubes laid in segments of arcs, one over the other, as central Europe paves its
/// pavements and Rome its streets.
fn fans(u: f32, v: f32) -> Texel {
    let across = 2.0 * u.rem_euclid(1.0) - 1.0;
    let arc = v + FAN_RISE * across * across;
    let y = arc * FAN_CUBES;
    let row = y.floor();
    let fy = y - row;
    let r = row.rem_euclid(FAN_CUBES) as u32;
    // Rows break joint; the cubes shrink a little toward an arc's steep ends.
    let bent = across * (1.0 - 0.10 * across * across) / 0.90;
    let x = (bent + 1.0) * 0.5 * FAN_CUBES + 0.5 * (r % 2) as f32;
    let jog = 0.12 * (unit(hash3(r, 1, 151)) - 0.5);
    let k = (x + jog).floor();
    let fx = x + jog - k;
    let id = hash3(k.rem_euclid(FAN_CUBES) as u32, r, 152);
    let seam = (1.0 - across.abs()) * 0.5 * FAN_CUBES;
    let edge = fx.min(1.0 - fx).min(fy.min(1.0 - fy)).min(seam + 0.02);
    let edge = edge - 0.05 * fbm(u, v, 64, 64, 2, 153);
    let stone = smooth(((edge - 0.05) / 0.12).clamp(0.0, 1.0));
    let tone = 0.78 + 0.4 * unit(id);
    let warm = 0.08 * (unit(id.rotate_right(13)) - 0.5);
    let grain = 0.9 + 0.2 * fbm(u, v, 64, 64, 2, 154);
    let shade = [1.0 + warm, 1.0, 1.0 - warm].map(|hue| {
        let face = tone * hue * grain;
        0.5 + (face - 0.5) * stone
    });
    Texel {
        shade,
        height: 0.2 + 0.65 * stone,
        rough: 0.92 - 0.15 * stone,
    }
}

/// Courses of slabs across the texture's `u`: each 64 cm deep at the pavements' 3.2 m repeat.
const FLAG_COURSES: f32 = 5.0;

/// Large slabs in courses across the pavement, each of its own length and tone, riven and worn.
fn flags(u: f32, v: f32) -> Texel {
    const LONG: f32 = 4.0;
    let x = u * FLAG_COURSES;
    let course = x.floor();
    let fx = x - course;
    let c = course.rem_euclid(FLAG_COURSES) as u32;
    let y = v * LONG + unit(hash3(c, 0, 161));
    let joint = |k: f32| k + 0.5 * (unit(hash3(k.rem_euclid(LONG) as u32, c, 162)) - 0.5);
    let near = y.round();
    let k = if y >= joint(near) { near } else { near - 1.0 };
    let id = hash3(k.rem_euclid(LONG) as u32, c, 163);
    let dy = (y - joint(k)).min(joint(k + 1.0) - y) * (FLAG_COURSES / LONG);
    let edge = fx.min(1.0 - fx).min(dy) - 0.006 * fbm(u, v, 48, 48, 2, 164);
    let slab = smooth(((edge - 0.006) / 0.018).clamp(0.0, 1.0));
    let tone = 0.86 + 0.26 * unit(id);
    let warm = 0.09 * (unit(id.rotate_right(13)) - 0.5);
    let bed = fbm(u, v, 9, 14, 4, 165 + id % 7 * 11);
    let grain = 0.94 + 0.12 * periodic_noise(u, v, 128, 128, 166);
    let shade = [1.0 + warm, 1.0, 1.0 - warm].map(|hue| {
        let face = tone * hue * grain * (0.86 + 0.28 * bed);
        0.55 + (face - 0.55) * slab
    });
    Texel {
        shade,
        height: 0.2 + 0.5 * slab + 0.2 * bed,
        rough: 0.92 - 0.12 * slab,
    }
}

/// Tiles across a texture of [`Surface::Panot`]: 20 cm each at its 80 cm repeat.
const PANOTS: f32 = 4.0;

/// Barcelona's flower tile: four petals round an eye, pressed as grooves in grey cement.
fn panot(u: f32, v: f32) -> Texel {
    let (x, y) = (u * PANOTS, v * PANOTS);
    let (i, j) = (x.floor(), y.floor());
    let (px, py) = (x - i - 0.5, y - j - 0.5);
    let edge = 0.5 - px.abs().max(py.abs());
    let r = px.hypot(py);
    // The petals are four rounds on the tile's diagonals, cut off by the eye.
    let petal = (px.abs() - 0.185).hypot(py.abs() - 0.185) - 0.165;
    let groove = |d: f32| 1.0 - smooth((d.abs() / 0.024).clamp(0.0, 1.0));
    let eye = r - 0.095;
    let vein = if r > 0.1 && r < 0.3 {
        groove((px.abs() - py.abs()) * 0.7) * 0.7
    } else {
        0.0
    };
    let petals = if eye > 0.0 { groove(petal) } else { 0.0 };
    let cut = petals.max(groove(eye)).max(vein);
    let joint = 1.0 - smooth((edge / 0.022).clamp(0.0, 1.0));
    let wrap = |c: f32| c.rem_euclid(PANOTS) as u32;
    let tone = 0.92 + 0.16 * unit(hash3(wrap(i), wrap(j), 171));
    let worn = 0.9 + 0.2 * fbm(u, v, 6, 6, 4, 172);
    let grain = 0.95 + 0.1 * periodic_noise(u, v, 128, 128, 173);
    let shade = tone * worn * grain * (1.0 - 0.36 * cut) * (1.0 - 0.45 * joint);
    Texel {
        shade: [shade, shade, shade * 0.99],
        height: 0.8 - 0.45 * cut - 0.55 * joint,
        rough: 0.88,
    }
}

/// Cubes across a texture of [`Surface::Calcada`]: 5 cm each at its 3.2 m repeat.
const CALCADA_CUBES: u32 = 60;

/// Portuguese pavement: small broken cubes of white limestone, with a wave of black ones.
fn calcada(u: f32, v: f32) -> Texel {
    let cells = worley(u, v, CALCADA_CUBES, 181);
    let inside = 0.5 * (cells.f2 - cells.f1);
    let stone = smooth(((inside - 0.02) / 0.12).clamp(0.0, 1.0));
    // Two waves along the street, one band of them for each repeat across it.
    let ragged = 0.012 * (unit(cells.id) - 0.5);
    let middle = 0.38 + 0.075 * (2.0 * std::f32::consts::TAU * u).sin();
    let off = (v.rem_euclid(1.0) - middle + ragged).abs();
    let black = 1.0 - smooth(((off - 0.085) / 0.006).clamp(0.0, 1.0));
    let tone = 0.86 + 0.28 * unit(cells.id.rotate_right(11));
    let worn = 0.93 + 0.14 * fbm(u, v, 5, 5, 4, 182);
    let white = [1.02, 1.0, 0.95];
    let basalt = [0.24, 0.245, 0.26];
    let shade = [0, 1, 2].map(|k| {
        let face = (white[k] + (basalt[k] - white[k]) * black) * tone * worn;
        let joint = 0.52 * (1.0 - 0.6 * black);
        joint + (face - joint) * stone
    });
    Texel {
        shade,
        height: 0.3 + 0.5 * stone,
        rough: 0.8 - 0.15 * stone,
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
        Surface::Asphalt => asphalt(u, v),
        Surface::PaintedSteel => painted_steel(u, v),
        Surface::Herringbone => herringbone(u, v),
        Surface::Basketweave => basketweave(u, v),
        Surface::Cobbles => cobbles(u, v),
        Surface::Setts => setts(u, v),
        Surface::Fans => fans(u, v),
        Surface::Flags => flags(u, v),
        Surface::Panot => panot(u, v),
        Surface::Calcada => calcada(u, v),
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
        colour: layer_from_vec(colour),
        normal_rough: normal_rough_layer(&all, surface.relief()),
    }
}

/// Mip levels of a [`KIT_TEXTURE_PX`] texture.
pub fn kit_mip_levels() -> u32 {
    mip_levels()
}

/// The two kit textures' layers (colour, normal-and-roughness), one per surface in
/// [`Surface::ALL`] order, each with every mip: the shell packs them into texture arrays.
pub fn kit_texture_layers() -> [Vec<Vec<Vec<[u8; 4]>>>; 2] {
    let layers = Surface::ALL.into_iter().map(kit_surface_layers);
    let (colour, normal) = layers.map(|[colour, normal]| (colour, normal)).unzip();
    [colour, normal]
}

/// `surface`'s layer of each of the two ([`kit_texture_layers`]).
pub fn kit_surface_layers(surface: Surface) -> [Vec<Vec<[u8; 4]>>; 2] {
    let texture = surface_texture(surface);
    [
        mip_chain(&texture.colour, colour_mip),
        mip_chain(&texture.normal_rough, normal_mip),
    ]
}

fn srgb_to_linear(c: u8) -> f32 {
    let c = f32::from(c) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// The linear mean colour of `surface` under `tint`: its palette entry in linear light times
/// the tint, as the shader multiplies them.
pub fn mean_linear(surface: Surface, tint: [f32; 3]) -> bevy_math::Vec3 {
    let p = surface.palette();
    bevy_math::Vec3::new(
        srgb_to_linear(p[0]) * tint[0],
        srgb_to_linear(p[1]) * tint[1],
        srgb_to_linear(p[2]) * tint[2],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const N: usize = KIT_TEXTURE_PX as usize;

    fn channel(layer: &Layer, col: usize, row: usize, k: usize) -> f32 {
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
        assert_eq!(kit_texture_layers(), kit_texture_layers());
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
