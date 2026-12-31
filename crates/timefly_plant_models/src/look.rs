//! What a plant's vertices tell its shader, and that shader's own steps in Rust: the parts and the
//! leaf colours that a mesh codes in its vertices ([`PlantPart`], [`plant_vertex_colour`]), and how
//! `plants.wesl` sways, fades and shades them. The meshes are built with these, the engine's plant
//! material fills the shader's uniform from them, and its tests hold the shader to them.

use bevy_asset::RenderAssetUsages;
use bevy_mesh::{Indices, MeshVertexAttribute, PrimitiveTopology};

use crate::prelude::*;

/// What every plant mesh carries, and nothing else. `plants.wesl` gives each its location
/// (`timefly_materials`' `PLANT_VERTEX_ATTRIBUTES`).
pub const MESH_ATTRIBUTES: [MeshVertexAttribute; 4] = [
    Mesh::ATTRIBUTE_POSITION,
    Mesh::ATTRIBUTE_NORMAL,
    Mesh::ATTRIBUTE_UV_0,
    Mesh::ATTRIBUTE_COLOR,
];

/// The sway's periods (s); the seed picks one. Each divides the 3,600 s `globals.time` wrap.
pub const SWAY_PERIODS_S: [f32; 3] = [2.4, 3.6, 4.8];
/// The sway's amplitude at weight 1, a share of the plant's height.
pub const SWAY_AMPLITUDE: f32 = 0.03;
/// Mixed into the seed before the sway's hash, so its period, phase and axis are not the
/// colour jitter's bits. A `plants.wesl` constant.
pub const SWAY_SALT: u32 = 0x5A17_0B1D;

/// Foliage is gone at or nearer than the first distance (m) from the camera and whole from the
/// second.
pub const FOLIAGE_FADE_M: [f32; 2] = [0.3, 1.5];
/// A leaf card is about this share of its plant's height across (`plants.wesl`'s
/// `LEAF_CARD_SHARE`).
pub const LEAF_CARD_SHARE: f32 = 0.3;
/// A leaf card bigger than this (m) fades out near the camera over a band scaled by its size
/// over this ([`card_near_band`]; `plants.wesl`'s `CARD_FADE_M`).
pub const CARD_FADE_M: f32 = 1.0;
/// Foliage within the first distance (m) of the line from the camera toward the fly is gone,
/// and whole from the second (ruling R7-1, [`view_capsule_fade`]): the chase sits up to about
/// 10 m behind the fly low down, and leaves on that line would hide it.
pub const VIEW_CAPSULE_M: [f32; 2] = [0.6, 0.9];
/// The view capsule ends this far (m) short of the fly, so leaves right round it stay *(builder
/// tunes; ruling R7-1 said about 0.3 m)*: at 0.3 m, the scripted skim through boreal spruce
/// showed the 8 cm fly hidden behind the skirt it was flying through in about a third of the
/// frames near a trunk; 0.15 m clears the fly's own length and collision radius.
pub const VIEW_CAPSULE_SHORT_M: f32 = 0.15;

/// Bark, rock and grass are this much of their colour at their base...
pub const BASE_SHADE: f32 = 0.6;
/// ...rising to all of it by this share of the plant's height.
pub const BASE_SHADE_HEIGHT: f32 = 0.15;

/// Foliage coverage is dithered over this many samples (the region camera's MSAA, as the foam
/// collars' `COLLAR_SAMPLES`). A `plants.wesl` constant.
pub const PLANT_SAMPLES: u32 = 4;

/// The hue jitter (± radians about the grey axis) and value jitter (± share) of an instance.
pub const PLANT_HUE_JITTER_RAD: f32 = 0.12;
pub const PLANT_VALUE_JITTER: f32 = 0.12;
/// Bark's colour (linear): one dark grey-brown in every biome and era. A `plants.wesl`
/// constant.
pub const PLANT_BARK_LINEAR: [f32; 3] = [0.11, 0.08, 0.055];
/// *Prototaxites*' colour (linear): a warm cream. A `plants.wesl` constant.
pub const PLANT_CAP_LINEAR: [f32; 3] = [0.62, 0.5, 0.36];
/// A leaf vertex's colour alpha (`plants.wesl` reads it as `round`, which only bark's own
/// uses): [`LEAF_CANOPY`] takes the biome's canopy colour, [`LEAF_LARCH`] (below one half)
/// the material's `PLANT_LARCH_LINEAR`.
pub const LEAF_CANOPY: f32 = 1.0;
pub const LEAF_LARCH: f32 = 0.0;
/// [`PLANT_BRACT_LINEAR`]'s and [`PLANT_CHERRY_LINEAR`]'s: `own_leaf` in `plants.wesl` takes the
/// nearest sixteenth.
pub const LEAF_BRACT: f32 = 0.25;
pub const LEAF_CHERRY: f32 = 0.375;
/// [`PLANT_JACARANDA_LINEAR`]'s.
pub const LEAF_JACARANDA: f32 = 0.125;
/// [`PLANT_GROVE_LINEAR`]'s.
pub const LEAF_GROVE: f32 = 0.0625;
/// The dark, glossy leaves of oranges, mangoes and their like (linear). A `plants.wesl` constant.
pub const PLANT_GROVE_LINEAR: [f32; 3] = [0.03, 0.105, 0.018];
/// [`PLANT_ORCHARD_LINEAR`]'s.
pub const LEAF_ORCHARD: f32 = 0.46875;
/// The leaves of tended fruit trees, watered through the dry months (linear). A `plants.wesl`
/// constant.
pub const PLANT_ORCHARD_LINEAR: [f32; 3] = [0.075, 0.15, 0.03];
/// [`PLANT_PERSIMMON_LINEAR`]'s.
pub const LEAF_PERSIMMON: f32 = 0.4375;
/// A persimmon's last leaves in autumn (linear). A `plants.wesl` constant.
pub const PLANT_PERSIMMON_LINEAR: [f32; 3] = [0.42, 0.13, 0.025];
/// A jacaranda's flowers (linear): violet blue. A `plants.wesl` constant.
pub const PLANT_JACARANDA_LINEAR: [f32; 3] = [0.3, 0.16, 0.68];
/// A bougainvillea's magenta bracts (linear), which clump as leaves do. A `plants.wesl` constant.
pub const PLANT_BRACT_LINEAR: [f32; 3] = [0.6, 0.035, 0.24];
/// Cherry blossom (linear): white just turning pink. A `plants.wesl` constant.
pub const PLANT_CHERRY_LINEAR: [f32; 3] = [0.9, 0.46, 0.59];

/// The Earth's radius (m) for the curvature drop, as the terrain's and the scatter's.
/// A plant mesh's parts: `COLOR.r × 255` (`plants.wesl`'s `PART_*`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlantPart {
    Bark = 0,
    Leaf = 1,
    Grass = 2,
    Cap = 3,
    Rock = 4,
    Frond = 5,
    /// A moss cushion: solid, coloured as grass, and given the moss detail near the camera.
    Moss = 6,
    /// Row crops carry linear RGB in UV and colour alpha.
    Crop = 7,
    /// Mushrooms and the petals and stems of flowers: solid, carrying linear RGB as the crops do.
    Painted = 8,
}

impl PlantPart {
    pub const ALL: [PlantPart; 9] = [
        PlantPart::Bark,
        PlantPart::Leaf,
        PlantPart::Grass,
        PlantPart::Cap,
        PlantPart::Rock,
        PlantPart::Frond,
        PlantPart::Moss,
        PlantPart::Crop,
        PlantPart::Painted,
    ];

    /// Leaves, fronds and grass: alpha-masked, and dithered out near the camera.
    pub fn is_foliage(self) -> bool {
        matches!(
            self,
            PlantPart::Leaf | PlantPart::Frond | PlantPart::Grass | PlantPart::Crop
        )
    }

    /// Bark, rock, grass and moss: darkened toward their base ([`base_shade`]).
    pub fn darkens_at_base(self) -> bool {
        matches!(
            self,
            PlantPart::Bark | PlantPart::Rock | PlantPart::Grass | PlantPart::Moss
        )
    }
}

/// A plant vertex's `COLOR`: `part / 255`, the sway weight, 1 on a leaf card, and 1 (on bark
/// from a tube, the mesh builder sets the stem's circumference there instead).
pub fn plant_vertex_colour(part: PlantPart, sway_weight: f32, card: bool) -> [f32; 4] {
    [
        f32::from(part as u8) / 255.0,
        sway_weight,
        if card { 1.0 } else { 0.0 },
        1.0,
    ]
}

/// The part a vertex colour codes (`None` for an unknown code).
pub fn plant_part_of(colour: [f32; 4]) -> Option<PlantPart> {
    let code = (colour[0] * 255.0).round();
    PlantPart::ALL
        .into_iter()
        .find(|p| f32::from(*p as u8) == code)
}

/// PCG's output permutation, as `plants.wesl`'s `pcg`.
pub fn pcg(v: u32) -> u32 {
    let state = v.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let word = ((state >> ((state >> 28) + 4)) ^ state).wrapping_mul(277_803_737);
    (word >> 22) ^ word
}

/// The sway of a vertex at time `t_s` (s) on the plant of seed `seed`, its sway weight
/// `weight` and the amplitude `amplitude` (mesh units): `weight² × amplitude × sin(TAU ×
/// fract(t / period + phase))` along a horizontal axis, the period ([`SWAY_PERIODS_S`]), phase
/// (turns) and axis from a hash of the seed. Returns the (x, z) offset. `plants.wesl`'s
/// `sway_offset`.
pub fn sway_offset(t_s: f32, seed: u32, weight: f32, amplitude: f32) -> Vec2 {
    let h = pcg(seed ^ SWAY_SALT);
    let period = SWAY_PERIODS_S[(h % 3) as usize];
    let phase = ((h >> 8) & 255) as f32 / 256.0;
    let turn = std::f32::consts::TAU * ((h >> 16) & 255) as f32 / 256.0;
    let x = t_s / period + phase;
    // WGSL's fract: x − floor(x).
    let s = (std::f32::consts::TAU * (x - x.floor())).sin();
    Vec2::new(turn.cos(), turn.sin()) * (weight * weight * amplitude * s)
}

/// `smoothstep(e0, e1, x)` as WGSL computes it.
fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How much of foliage shows at `distance_m` from the camera: 0 within the first of
/// [`FOLIAGE_FADE_M`], 1 past the second, smooth between.
pub fn foliage_fade(distance_m: f32) -> f32 {
    smoothstep(FOLIAGE_FADE_M[0], FOLIAGE_FADE_M[1], distance_m)
}

/// The near fade band `fade` (`xy`: gone at or nearer than `x` m, whole from `y`; `zw` the
/// view capsule's, kept) for a fragment of a plant `height_m` tall, on a leaf card if `card`:
/// a card bigger than [`CARD_FADE_M`] ([`LEAF_CARD_SHARE`] of the height across) scales the
/// band by its size over [`CARD_FADE_M`], so a camera inside a tall tree's crown sees through
/// the cards round it instead of a screen of them. `plants.wesl`'s `card_near_band`.
pub fn card_near_band(fade: Vec4, card: bool, height_m: f32) -> Vec4 {
    let scale = if card {
        (LEAF_CARD_SHARE * height_m / CARD_FADE_M).max(1.0)
    } else {
        1.0
    };
    Vec4::new(fade.x * scale, fade.y * scale, fade.z, fade.w)
}

/// How much of foliage at `p` shows for the eye at `eye` chasing the fly at `fly` (one space),
/// with the look's capsule (`fade.zw` the radii, `view.w` how short of the fly it ends, negative
/// for none): `view_capsule.wesl`'s `view_capsule_fade`, step for step. Gone within the first
/// radius of the segment from the eye toward the fly, whole from the second; the segment stops
/// [`VIEW_CAPSULE_SHORT_M`] before the fly, cut flat (no round cap past it).
pub fn view_capsule_fade(p: Vec3, eye: Vec3, fly: Vec3, radius: Vec2, short_m: f32) -> f32 {
    let to_fly = fly - eye;
    let len = to_fly.length();
    let reach = len - short_m;
    if short_m < 0.0 || reach <= 0.0 {
        return 1.0;
    }
    let dir = to_fly / len;
    let t = (p - eye).dot(dir);
    if t > reach {
        return 1.0;
    }
    let d = (p - (eye + dir * t.max(0.0))).length();
    smoothstep(radius.x, radius.y, d)
}

/// Interleaved gradient noise at the pixel `xy` (fragment coordinates): a dither in [0, 1),
/// `plants.wesl`'s `pixel_dither`.
pub fn pixel_dither(xy: Vec2) -> f32 {
    let fract = |x: f32| x - x.floor();
    // 52.982918 is the f32 nearest the shader's 52.982919.
    fract(52.982_918 * fract(xy.dot(Vec2::new(0.067_110_56, 0.005_837_15))))
}

/// A leaf card's painted silhouette at `uv` (the card's [0, 1]²) on the plant of seed `seed`: 1
/// inside its soft lobed clump, 0 outside, `plants.wesl`'s `card_coverage`.
pub fn card_coverage(uv: Vec2, seed: u32) -> f32 {
    let p = uv * 2.0 - 1.0;
    let a = p.y.atan2(p.x);
    let turn = (seed & 255) as f32 / 256.0 * std::f32::consts::TAU;
    let lobes = 0.8 + 0.12 * (5.0 * a + turn).sin() + 0.06 * (9.0 * a + 2.3 * turn).sin();
    1.0 - smoothstep(0.7 * lobes, lobes, p.length())
}

/// How much of a foliage fragment shows before its dither: the card's silhouette on leaf cards
/// (`card`), times the fade near the camera over `fade.xy` (m from `eye`), the view capsule over
/// `fade.zw` toward the fly at `capsule.xyz` (`capsule.w` short of it; [`view_capsule_fade`]) and
/// the instance's thinning `thin_fade`. Part of [`plant_samples`].
#[allow(clippy::too_many_arguments)]
pub fn foliage_coverage(
    card: bool,
    uv: Vec2,
    seed: u32,
    thin_fade: f32,
    p: Vec3,
    eye: Vec3,
    fade: Vec4,
    capsule: Vec4,
) -> f32 {
    let shape = if card { card_coverage(uv, seed) } else { 1.0 };
    let near = smoothstep(fade.x, fade.y, (p - eye).length());
    let line = view_capsule_fade(p, eye, capsule.xyz(), fade.zw(), capsule.w);
    shape * near * line * thin_fade
}

/// The samples a plant fragment covers, after Bevy's LOD dither (bit `i` for sample `i`; 0 for
/// none), `plants.wesl`'s `plant_samples` step for step (M4 Task 13c): the region camera's depth
/// prepass writes depth to exactly these, and foliage's main pass, testing `Equal`, shades
/// exactly these. A foliage `part` covers `floor(4 × coverage + dither)` of the [`PLANT_SAMPLES`]
/// samples ([`foliage_coverage`], [`pixel_dither`] at the fragment `frag`); any other part every
/// sample while the dither is below `thin_fade`, else none.
#[allow(clippy::too_many_arguments)]
pub fn plant_samples(
    part: PlantPart,
    card: bool,
    uv: Vec2,
    seed: u32,
    thin_fade: f32,
    p: Vec3,
    eye: Vec3,
    frag: Vec2,
    fade: Vec4,
    capsule: Vec4,
) -> u32 {
    let dither = pixel_dither(frag);
    if !part.is_foliage() {
        return if dither < thin_fade { u32::MAX } else { 0 };
    }
    let coverage = foliage_coverage(card, uv, seed, thin_fade, p, eye, fade, capsule);
    let n = (coverage * PLANT_SAMPLES as f32 + dither).floor() as u32;
    (1u32 << n.min(31)) - 1
}

/// The share of its colour bark, rock or grass shows at mesh height `y` (0 at the base, 1 at
/// the top): `mix(BASE_SHADE, 1, smoothstep(0, BASE_SHADE_HEIGHT, y))`.
pub fn base_shade(y: f32) -> f32 {
    let t = smoothstep(0.0, BASE_SHADE_HEIGHT, y);
    BASE_SHADE + (1.0 - BASE_SHADE) * t
}

/// One leaf card in the plants' vertex layout: a unit quad standing on its base in the xy
/// plane, facing `+z`, swaying more toward its top. The pipeline warm-up draws it, so the
/// plants' pipelines compile before the first region (Task 8's meshes share its layout).
pub fn plant_card_mesh() -> Mesh {
    let positions = vec![
        [-0.5f32, 0.0, 0.0],
        [0.5, 0.0, 0.0],
        [0.5, 1.0, 0.0],
        [-0.5, 1.0, 0.0],
    ];
    let normals = vec![[0.0f32, 0.0, 1.0]; 4];
    let uvs = vec![[0.0f32, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    let colours: Vec<[f32; 4]> = positions
        .iter()
        .map(|p| plant_vertex_colour(PlantPart::Leaf, p[1], true))
        .collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3]))
}
