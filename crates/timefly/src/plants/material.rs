//! The plants' material (M4 design §5.3): `plants.wesl` over Bevy's `StandardMaterial` PBR path,
//! drawn by instanced scatter pools ([`crate::scatter::ScatterPool<PlantMaterial>`]).
//!
//! - **Vertex layout** ([`PLANT_VERTEX_ATTRIBUTES`]): `POSITION@0, NORMAL@1, UV_0@2, COLOR@5`,
//!   specialised as the dragonfly's material is. A plant mesh stands on its base (the origin),
//!   its height normalised to 1 (instances scale by their height). `COLOR.r × 255` is the part
//!   ([`PlantPart`]), `COLOR.g` the sway weight, `COLOR.b` 1 on leaf cards, whose `UV_0` spans
//!   the card ([`plant_vertex_colour`]).
//! - **The tag** ([`plant_tag`]): `biome << 27 | era << 24 | seed & 0xFF_FFFF`. The shader
//!   colours each part from the terrain palette at `(biome × 3 + kind, era)`: canopy for leaves,
//!   fronds and grass, rock for rock; bark and mushroom caps have fixed colours
//!   ([`PLANT_BARK_LINEAR`], [`PLANT_CAP_LINEAR`]). The seed jitters hue and value, and picks
//!   the sway's period, phase and axis.
//! - **Sway** ([`sway_offset`]): `weight² × amplitude × sin(TAU × t / period + phase)` along a
//!   horizontal axis, in the mesh's own units (shares of the plant's height), with periods
//!   [`SWAY_PERIODS_S`], each dividing the 3,600 s `globals.time` wrap.
//! - **Surfaces** ([`PlantSurface`]): opaque for trunks; alpha-masked for leaves and cards, their
//!   coverage written as a dithered `@builtin(sample_mask)` over [`PLANT_SAMPLES`] samples, as
//!   the foam collars do. Foliage within [`FOLIAGE_FADE_M`] of the camera dithers out
//!   ([`foliage_fade`]), so the fly never flies into a screen of leaves; and foliage near the
//!   line from the camera toward the fly dithers out too ([`view_capsule_fade`], ruling R7-1),
//!   so the chase never looks at the fly through leaves. Every plant material reads the fly's
//!   place from one buffer ([`PLANT_VIEW_BUFFER`]), written as it moves ([`update_plant_view`]).
//! - **The depth prepass** (M4 Task 13c): the region camera runs Bevy's depth prepass, and the
//!   plants are the only thing drawn in it. Both surfaces write the depth of exactly the samples
//!   they draw ([`plant_samples`]); then the terrain and the rest behind the canopy fail the main
//!   pass's depth test unshaded, and the plants' main pass shades at depth `Equal`, only the
//!   nearest layer ([`specialize_plant_pipeline`]). A camera without a depth prepass applies the coverage mask
//!   in its main pass.
//! - **LOD crossfade**: a pool with a dithered [`crate::scene::ScatterRange`] compiles with
//!   Bevy's `VISIBILITY_RANGE_DITHER`, and the shader applies Bevy's own dither
//!   (`visibility_range_dither`), as `StandardMaterial`'s fragment does.
//! - **Grounding**: bark, rock and grass darken toward their base ([`base_shade`]).
//! - Curvature drop and fog as `scatter.wesl` has them, in render space; the shade floored as
//!   the terrain floors it.

use bevy::asset::{RenderAssetUsages, uuid_handle};
use bevy::mesh::{Indices, MeshVertexAttribute, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
    MaterialPlugin,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, CompareFunction, FragmentState, RenderPipelineDescriptor, ShaderType,
    SpecializedMeshPipelineError,
};
use bevy::render::storage::{ShaderBuffer, ShaderBufferData};
use bevy::shader::ShaderDefVal;
use bevy::shader::ShaderRef;

use crate::gpu_table::{Table, table};
use crate::plants::crowds::{PLANT_CROWD_DEF, crowd_layout};
use crate::plants::tiles::SUDDEN_LODS;
use crate::scatter::add_scatter_pool_systems;
use crate::scene::full_sun_illumination;

/// `plants.wesl`: the plants' vertex and fragment shaders.
pub const PLANT_SHADER: Handle<Shader> = uuid_handle!("f83b5589-c4cb-44c8-94bf-744313ee1ef2");

/// The view capsule every plant material reads (`plant_view` in `plants.wesl`): one
/// [`plant_view_look`]. The fly's place changes every frame, and a changed material has all its
/// entities specialised and queued again, so it lives in this buffer beside the look.
pub const PLANT_VIEW_BUFFER: Handle<ShaderBuffer> =
    uuid_handle!("5d0a3f0e-6c1b-4d0b-9f57-2b7c4e8a9b16");

/// The plants' vertex attributes and their shader locations (`plants.wesl`'s `Vertex`). A
/// plant mesh has exactly these: any other attribute would change its pipeline key.
pub const PLANT_VERTEX_ATTRIBUTES: [(MeshVertexAttribute, u32); 4] = [
    (Mesh::ATTRIBUTE_POSITION, 0),
    (Mesh::ATTRIBUTE_NORMAL, 1),
    (Mesh::ATTRIBUTE_UV_0, 2),
    (Mesh::ATTRIBUTE_COLOR, 5),
];

/// `view_capsule.wesl`: the view capsule's fade ([`view_capsule_fade`]), imported as
/// `package::view_capsule`.
pub const VIEW_CAPSULE_SHADER: Handle<Shader> =
    uuid_handle!("f83b5589-c4cb-44c8-94bf-744313ee1ef3");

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
/// The least light a plant shows, as a share of full sun (the boulders' floor).
pub const PLANT_SHADE_FLOOR: f32 = crate::scene::BOULDER_SHADE_FLOOR;
/// Bark's colour (linear): one dark grey-brown in every biome and era. A `plants.wesl`
/// constant.
pub const PLANT_BARK_LINEAR: [f32; 3] = [0.11, 0.08, 0.055];
/// A mushroom cap's colour (linear): a warm cream. A `plants.wesl` constant.
pub const PLANT_CAP_LINEAR: [f32; 3] = [0.62, 0.5, 0.36];
/// A larch's soft summer needles (linear, [`crate::scene::LARCH_NEEDLES_LINEAR`]). A
/// `plants.wesl` constant.
pub const PLANT_LARCH_LINEAR: [f32; 3] = crate::scene::LARCH_NEEDLES_LINEAR;
/// A leaf vertex's colour alpha (`plants.wesl` reads it as `round`, which only bark's own
/// uses): [`LEAF_CANOPY`] takes the biome's canopy colour, [`LEAF_LARCH`] (below one half)
/// [`PLANT_LARCH_LINEAR`].
pub const LEAF_CANOPY: f32 = 1.0;
pub const LEAF_LARCH: f32 = 0.0;

/// The Earth's radius (m) for the curvature drop, as the terrain's and the scatter's.
const EARTH_RADIUS_M: f32 = (crate::globe::EARTH_RADIUS_KM * 1000.0) as f32;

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
}

impl PlantPart {
    pub const ALL: [PlantPart; 8] = [
        PlantPart::Bark,
        PlantPart::Leaf,
        PlantPart::Grass,
        PlantPart::Cap,
        PlantPart::Rock,
        PlantPart::Frond,
        PlantPart::Moss,
        PlantPart::Crop,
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

/// The plants' look uniform (`PlantLook` in `plants.wesl`).
#[derive(ShaderType, Copy, Clone, Debug, PartialEq, Reflect)]
pub struct PlantLook {
    /// `x`: the sway's amplitude at weight 1 ([`SWAY_AMPLITUDE`]); `y`: the Earth's radius (m)
    /// for the curvature drop; `zw`: unused.
    pub sway: Vec4,
    /// `xy`: [`FOLIAGE_FADE_M`]; `zw`: [`VIEW_CAPSULE_M`].
    pub fade: Vec4,
    /// `x`: the least light (exposure applied) a surface shows, as the terrain's light ramp
    /// floors its shade; `y`: the hue jitter (± radians); `z`: the value jitter (± share); `w`:
    /// unused.
    pub light: Vec4,
    /// The distance thinning and the cap (ruling R9-1,
    /// [`thin_look`](crate::plants::thinning::thin_look)): `x` the thinning start (m; 0 for
    /// none), `y` its band, `z` the cap distance (m), `w` the cap's band share.
    pub thin: Vec4,
    /// The far colour ([`far_look`](crate::plants::thinning::far_look)): `xy` the distances (m)
    /// over which albedo and normal blend toward the flat canopy colour, `z` the blend at the
    /// far end (0 for none); `w` is the outer range of batched canopy crowns, zero for individuals.
    pub far: Vec4,
}

/// The plants' look: the same in every region (each instance's tag carries its biome and era).
pub fn plant_look() -> PlantLook {
    PlantLook {
        sway: Vec4::new(SWAY_AMPLITUDE, EARTH_RADIUS_M, 0.0, 0.0),
        fade: Vec4::new(
            FOLIAGE_FADE_M[0],
            FOLIAGE_FADE_M[1],
            VIEW_CAPSULE_M[0],
            VIEW_CAPSULE_M[1],
        ),
        light: Vec4::new(
            PLANT_SHADE_FLOOR * full_sun_illumination(),
            PLANT_HUE_JITTER_RAD,
            PLANT_VALUE_JITTER,
            0.0,
        ),
        thin: crate::plants::thinning::thin_look(0.0, crate::scene::NO_CAP_M),
        far: Vec4::new(0.0, 1.0, 0.0, 0.0),
    }
}

/// The plants' material.
pub type PlantMaterial = ExtendedMaterial<StandardMaterial, PlantExtension>;

/// The plants' extension of `StandardMaterial`: the terrain palette, the look, and its surface.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
#[bind_group_data(PlantPipelineKey)]
pub struct PlantExtension {
    /// `palette_image()` (`Rgba8UnormSrgb`, read with `textureLoad`).
    #[texture(100, sample_type = "float", filterable = false)]
    pub palette: Handle<Image>,
    #[uniform(101)]
    pub look: PlantLook,
    /// The natural surfaces' generated textures ([`crate::textures::NATURAL_TEXTURES`]): bark
    /// and leaf detail.
    #[texture(102, dimension = "2d_array")]
    #[sampler(103)]
    pub natural: Handle<Image>,
    /// The view capsule ([`PLANT_VIEW_BUFFER`]).
    #[cfg_attr(not(feature = "webgl"), storage(104, read_only, visibility(fragment)))]
    #[cfg_attr(
        feature = "webgl",
        texture(104, sample_type = "u_int", visibility(fragment))
    )]
    pub view: Table,
    /// Its surface (not bound: the material's key, [`specialize_plant_pipeline`]).
    pub surface: PlantSurface,
    /// Whether it draws crowds ([`crate::plants::crowds`]; not bound either).
    pub crowd: bool,
}

/// What a plant material's pipelines depend on.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct PlantPipelineKey {
    pub surface: PlantSurface,
    pub crowd: bool,
}

impl From<&PlantExtension> for PlantPipelineKey {
    fn from(extension: &PlantExtension) -> Self {
        PlantPipelineKey {
            surface: extension.surface,
            crowd: extension.crowd,
        }
    }
}

/// `plants.wesl`'s shader def for the plants' main pass, after the depth prepass (M4 Task 13c).
pub const PLANT_PREPASSED_DEF: &str = "PLANT_PREPASSED";

impl MaterialExtension for PlantExtension {
    fn vertex_shader() -> ShaderRef {
        PLANT_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        PLANT_SHADER.into()
    }
    // The region camera's depth prepass draws the plants (M4 Task 13c), with their own shader.
    fn prepass_vertex_shader() -> ShaderRef {
        PLANT_SHADER.into()
    }
    fn prepass_fragment_shader() -> ShaderRef {
        PLANT_SHADER.into()
    }
    // Small and many, as the scatter's: no shadows cast.
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let attributes = PLANT_VERTEX_ATTRIBUTES.map(|(a, at)| a.at_shader_location(at));
        descriptor.vertex.buffers = vec![layout.0.get_layout(&attributes)?];
        if key.bind_group_data.crowd {
            descriptor.vertex.buffers.push(crowd_layout());
            // Bevy sets the crossfade's def for an entity with a visibility range, a crowd has none.
            let fades = (!SUDDEN_LODS).then_some("VISIBILITY_RANGE_DITHER");
            for def in fades.into_iter().chain([PLANT_CROWD_DEF]) {
                descriptor.vertex.shader_defs.push(def.into());
                if let Some(fragment) = descriptor.fragment.as_mut() {
                    fragment.shader_defs.push(def.into());
                }
            }
        }
        specialize_plant_pipeline(descriptor, key.bind_group_data.surface);
        Ok(())
    }
}

fn has_vertex_def(descriptor: &RenderPipelineDescriptor, wanted: &str) -> bool {
    descriptor
        .vertex
        .shader_defs
        .iter()
        .any(|def| matches!(def, ShaderDefVal::Bool(name, true) if name.as_ref() == wanted))
}

/// Depth-only draws write the samples covered by the plants. A view with that depth prepass
/// shades those samples at equal depth. Other views use the shader's single-pass coverage.
pub fn specialize_plant_pipeline(
    descriptor: &mut RenderPipelineDescriptor,
    _surface: PlantSurface,
) {
    // Bevy also sets PREPASS_PIPELINE for shadow maps. Plants opt out of shadow casting above.
    if has_vertex_def(descriptor, "PREPASS_PIPELINE") {
        if descriptor.fragment.is_none() {
            descriptor.fragment = Some(FragmentState {
                shader: PLANT_SHADER,
                shader_defs: descriptor.vertex.shader_defs.clone(),
                targets: Vec::new(),
                ..default()
            });
        }
        return;
    }
    if has_vertex_def(descriptor, "DEPTH_PREPASS") {
        if let Some(fragment) = descriptor.fragment.as_mut() {
            fragment
                .shader_defs
                .retain(|d| !matches!(d, ShaderDefVal::Bool(name, _) if name == "MAY_DISCARD"));
            fragment.shader_defs.push(PLANT_PREPASSED_DEF.into());
        }
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_write_enabled = Some(false);
            depth.depth_compare = Some(CompareFunction::Equal);
        }
    }
}

/// Which meshes and pipeline a plant pool draws with.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Reflect)]
pub enum PlantSurface {
    /// Opaque: trunks, stems, caps and rock.
    Solid,
    /// Alpha-masked and double-sided: leaves, fronds, grass and leaf cards, their coverage a
    /// dithered sample mask. Its main pass draws only where the region camera's depth prepass
    /// drew it (M4 Task 13c).
    Foliage,
}

/// A plant material over `palette` for `surface` (shared with the pipeline warm-up,
/// `crate::warmup`, so its pipeline keys match). The region camera uses a depth prepass.
/// Other cameras draw the coverage in their main pass.
pub fn plant_material(palette: &Handle<Image>, surface: PlantSurface) -> PlantMaterial {
    let mut base = StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.9,
        reflectance: 0.3,
        ..default()
    };
    if surface == PlantSurface::Foliage {
        base.alpha_mode = AlphaMode::Mask(0.5);
        base.perceptual_roughness = 0.8;
        base.double_sided = true;
        base.cull_mode = None;
    }
    PlantMaterial {
        base,
        extension: PlantExtension {
            palette: palette.clone(),
            look: plant_look(),
            natural: crate::textures::NATURAL_TEXTURES,
            view: table(&PLANT_VIEW_BUFFER),
            surface,
            crowd: false,
        },
    }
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

/// The plants' shader and material, and the systems that step their pools.
pub struct PlantMaterialPlugin;

impl Plugin for PlantMaterialPlugin {
    #[tracing::instrument(name = "PlantMaterialPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        let shader = Shader::from_wesl(
            include_str!("../../assets/shaders/plants.wesl"),
            "embedded://timefly/plants.wesl",
        );
        let capsule = Shader::from_wesl(
            include_str!("../../assets/shaders/view_capsule.wesl"),
            "embedded://timefly/view_capsule.wesl",
        );
        let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
        crate::scene::add_daylight_shader(&mut shaders);
        let _ = shaders.insert(VIEW_CAPSULE_SHADER.id(), capsule);
        let _ = shaders.insert(PLANT_SHADER.id(), shader);
        let mut buffers = app.world_mut().resource_mut::<Assets<ShaderBuffer>>();
        let _ = buffers.insert(PLANT_VIEW_BUFFER.id(), plant_view_buffer());
        crate::textures::add_natural_textures(app);
        app.add_plugins(MaterialPlugin::<PlantMaterial>::default());
        add_plant_material_systems(app);
    }
}

/// The systems without the render plugin and shader, for headless tests.
pub fn add_plant_material_systems(app: &mut App) {
    add_scatter_pool_systems::<PlantMaterial>(app);
    app.add_systems(
        Update,
        update_plant_view.after(crate::fly_camera::FlySystems::Apply),
    );
}

/// [`PLANT_VIEW_BUFFER`] with no fly to see.
pub fn plant_view_buffer() -> ShaderBuffer {
    ShaderBuffer::new(
        plant_view_look(None).to_array().to_vec(),
        bevy::asset::RenderAssetUsages::default(),
    )
}

/// The view capsule (ruling R7-1, [`view_capsule_fade`]) for `fly` (render space; `None` with
/// no fly to see): `xyz` its place, `w` [`VIEW_CAPSULE_SHORT_M`], or −1 with no fly.
pub fn plant_view_look(fly: Option<Vec3>) -> Vec4 {
    match fly {
        Some(f) => f.extend(VIEW_CAPSULE_SHORT_M),
        None => Vec4::new(0.0, 0.0, 0.0, -1.0),
    }
}

/// Writes the fly's drawn place into [`PLANT_VIEW_BUFFER`] (ruling R7-1), once it has moved:
/// the region's fly while the region camera draws, none otherwise.
fn update_plant_view(
    pose: Option<Res<crate::creature::FlyPose>>,
    scene: Option<Res<crate::terrain::TerrainScene>>,
    cameras: Query<&Camera>,
    buffers: Option<ResMut<Assets<ShaderBuffer>>>,
) {
    let Some(mut buffers) = buffers else { return };
    let shown = scene
        .and_then(|s| cameras.get(s.camera).ok().map(|c| c.is_active))
        .unwrap_or(false);
    let view = plant_view_look(pose.filter(|_| shown).map(|p| p.translation));
    let view = view.to_array();
    let bytes: &[u8] = bytemuck::cast_slice(&view);
    let stale = buffers.get(&PLANT_VIEW_BUFFER).is_some_and(
        |b| matches!(&b.data, ShaderBufferData::Initialized { data, .. } if data[..] != *bytes),
    );
    if stale
        && let Some(mut buffer) = buffers.get_mut(&PLANT_VIEW_BUFFER)
        && let ShaderBufferData::Initialized { data, .. } = &mut buffer.data
    {
        data.copy_from_slice(bytes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::{TIME_WRAP_S, assert_divides_wrap, wesl_struct_fields};
    use crate::scene::{plant_tag, plant_tag_parts};
    use timefly_core::region::biome::{BiomeClass, VegetationEra};

    const PLANTS_WESL: &str = include_str!("../../assets/shaders/plants.wesl");

    #[test]
    fn the_plant_tag_round_trips() {
        for biome in BiomeClass::ALL {
            for era in VegetationEra::ALL {
                for seed in [0u32, 1, 0x00AB_CDEF, 0x00FF_FFFF, 0xFFFF_FFFF, 0x1234_5678] {
                    let tag = plant_tag(biome, era, seed);
                    assert_eq!(
                        plant_tag_parts(tag),
                        Some((biome, era, seed & 0xFF_FFFF)),
                        "{biome:?} {era:?} {seed:#x}"
                    );
                    assert_eq!(tag >> 27, biome as u32);
                    assert_eq!((tag >> 24) & 7, era as u32);
                }
            }
        }
        // The highest codes fit their bits; codes past the last decode to nothing.
        assert!((BiomeClass::ALL.len() as u32) <= 16 && (VegetationEra::ALL.len() as u32) <= 8);
        assert_eq!(plant_tag_parts(15 << 27), None);
        assert_eq!(plant_tag_parts(7 << 24), None);
        // The shader reads it the same way, clamping to the last biome and era (so a new biome
        // or era fails here until the shader's clamp follows), and the shape (seed bits 12..23)
        // is the seed's.
        for line in [
            format!(
                "let biome = min(tag >> 27u, {}u);",
                BiomeClass::ALL.len() - 1
            ),
            format!(
                "let era = min((tag >> 24u) & 7u, {}u);",
                VegetationEra::ALL.len() - 1
            ),
            "let seed = tag & 0xFFFFFFu;".to_string(),
        ] {
            assert!(PLANTS_WESL.contains(&line), "{line}");
        }
        let i = crate::scatter::ScatterInstance {
            translation: Vec3::ZERO,
            scale: 1.0,
            yaw: 0.0,
            tag: plant_tag(BiomeClass::Alpine, VegetationEra::Modern, 0x00AB_CDEF),
        };
        assert_eq!(i.seed(), 0x00AB_CDEF);
    }

    #[test]
    fn sway_periods_divide_the_time_wrap() {
        assert_eq!(SWAY_PERIODS_S, [2.4, 3.6, 4.8]);
        for p in SWAY_PERIODS_S {
            assert_divides_wrap(p);
        }
        // The shader has the same periods, and every one is picked.
        assert!(PLANTS_WESL.contains("select(select(2.4, 3.6, k == 1u), 4.8, k == 2u)"));
        let used: std::collections::BTreeSet<u32> =
            (0..4_096u32).map(|s| pcg(s ^ SWAY_SALT) % 3).collect();
        assert_eq!(used.len(), 3);
        assert!(PLANTS_WESL.contains(&format!("const SWAY_SALT: u32 = {SWAY_SALT:#x}u;")));
        // Continuous across the wrap, and it does sway: weight² × amplitude at most, reached.
        let (mut most, amplitude) = (0.0f32, 0.5);
        for seed in 0..512u32 {
            let wrap = sway_offset(TIME_WRAP_S, seed, 1.0, amplitude);
            let zero = sway_offset(0.0, seed, 1.0, amplitude);
            assert!((wrap - zero).length() < 1e-3 * amplitude, "seed {seed}");
            for k in 0..64 {
                let t = k as f32 * 0.075;
                let o = sway_offset(t, seed, 1.0, amplitude);
                assert!(o.length() <= amplitude * (1.0 + 1e-5));
                most = most.max(o.length());
                // Weight² scales it; no weight, no sway (a trunk's base).
                let half = sway_offset(t, seed, 0.5, amplitude);
                assert!((half - o * 0.25).length() < 1e-6);
                assert_eq!(sway_offset(t, seed, 0.0, amplitude), Vec2::ZERO);
            }
        }
        assert!(most > 0.99 * amplitude, "{most}");
    }

    /// Ruling R7-1: at 6 m up the chase sits about 3 m back; foliage 2 m in front of the camera
    /// on the line to the fly dithers out, foliage off the line does not.
    #[test]
    fn foliage_between_the_camera_and_the_fly_dithers_out() {
        use crate::fly_camera::{FlyState, region_chase_pose};
        let fly = FlyState {
            pos_m: bevy::math::DVec3::new(0.0, 6.0, 0.0),
            ..default()
        };
        let pose = region_chase_pose(&fly, |_, _| 0.0);
        let (eye, f) = (pose.eye.as_vec3(), fly.pos_m.as_vec3());
        let back = (eye - f).length();
        assert!((3.0..=4.5).contains(&back), "the chase is {back} m back");
        let look = plant_look();
        let radius = look.fade.zw();
        let short = plant_view_look(Some(f)).w;
        let dir = (f - eye).normalize();
        let on = eye + dir * 2.0;
        assert_eq!(view_capsule_fade(on, eye, f, radius, short), 0.0);
        // A little off the line, still in the capsule.
        let side = dir.cross(Vec3::Y).normalize();
        assert_eq!(
            view_capsule_fade(on + side * 0.5, eye, f, radius, short),
            0.0
        );
        // Off it: whole.
        assert_eq!(
            view_capsule_fade(on + side * 1.0, eye, f, radius, short),
            1.0
        );
        assert_eq!(
            view_capsule_fade(on + Vec3::Y * 1.2, eye, f, radius, short),
            1.0
        );
        // Beside the fly (within the capsule's last 0.15 m), and past it: whole.
        assert_eq!(view_capsule_fade(f - dir * 0.1, eye, f, radius, short), 1.0);
        assert_eq!(view_capsule_fade(f + dir * 0.3, eye, f, radius, short), 1.0);
        // Between the radii, part shows, rising with the distance from the line.
        let mid = view_capsule_fade(on + side * 0.75, eye, f, radius, short);
        assert!(mid > 0.0 && mid < 1.0, "{mid}");
        // With no fly, nothing fades.
        let none = plant_view_look(None).w;
        assert_eq!(view_capsule_fade(on, eye, f, radius, none), 1.0);
        // The shader takes the line's fade into the foliage's coverage.
        assert!(PLANTS_WESL.contains("let coverage = shape * near * line * thin_fade;"));
        assert_eq!(look.fade.zw(), Vec2::from(VIEW_CAPSULE_M));
    }

    #[test]
    fn foliage_near_the_camera_dithers_out() {
        assert_eq!(FOLIAGE_FADE_M, [0.3, 1.5]);
        assert_eq!(foliage_fade(0.2), 0.0);
        let mid = foliage_fade(0.9);
        assert!(mid > 0.0 && mid < 1.0, "{mid}");
        assert_eq!(foliage_fade(2.0), 1.0);
        assert_eq!(foliage_fade(0.3), 0.0);
        assert_eq!(foliage_fade(1.5), 1.0);
        // Rising all the way.
        let mut last = 0.0;
        for k in 0..=120 {
            let f = foliage_fade(0.3 + k as f32 * 0.01);
            assert!(f >= last);
            last = f;
        }
        // The look carries the band, and the shader fades only foliage, in the masked pipeline.
        assert_eq!(plant_look().fade.xy(), Vec2::from(FOLIAGE_FADE_M));
        assert!(PLANTS_WESL.contains("let near = smoothstep(fade.x, fade.y, distance);"));
        assert!(PlantPart::Leaf.is_foliage() && PlantPart::Frond.is_foliage());
        assert!(PlantPart::Grass.is_foliage() && !PlantPart::Bark.is_foliage());
        assert!(!PlantPart::Cap.is_foliage() && !PlantPart::Rock.is_foliage());
        assert!(PLANTS_WESL.contains(&format!("const PLANT_SAMPLES: u32 = {PLANT_SAMPLES}u;")));
        assert_eq!(PLANT_SAMPLES, crate::boulders::COLLAR_SAMPLES);
    }

    #[test]
    fn plant_bases_are_darker_than_their_tops() {
        assert_eq!(base_shade(0.0), 0.6);
        for y in [0.15, 0.2, 0.5, 1.0] {
            assert_eq!(base_shade(y), 1.0, "{y}");
        }
        let mid = base_shade(0.075);
        assert!(mid > 0.6 && mid < 1.0, "{mid}");
        assert!(PLANTS_WESL.contains(&format!("const BASE_SHADE: f32 = {BASE_SHADE:?};")));
        assert!(PLANTS_WESL.contains(&format!(
            "const BASE_SHADE_HEIGHT: f32 = {BASE_SHADE_HEIGHT:?};"
        )));
        assert!(
            PLANTS_WESL.contains("mix(BASE_SHADE, 1.0, smoothstep(0.0, BASE_SHADE_HEIGHT, y))")
        );
        // Only bark, rock and grass.
        let darkened: Vec<_> = PlantPart::ALL
            .into_iter()
            .filter(|p| p.darkens_at_base())
            .collect();
        assert_eq!(
            darkened,
            [
                PlantPart::Bark,
                PlantPart::Grass,
                PlantPart::Rock,
                PlantPart::Moss
            ]
        );
    }

    /// A tall tree's leaf cards fade out over a band scaled to their size; small plants', other
    /// foliage's and the view capsule's bands stay; the shader mirrors it.
    #[test]
    fn big_leaf_cards_fade_out_further_from_the_camera() {
        let fade = plant_look().fade;
        // A shrub's cards and every non-card fragment keep the band.
        assert_eq!(card_near_band(fade, true, 3.0), fade);
        assert_eq!(card_near_band(fade, false, 40.0), fade);
        // A 35 m rainforest tree's 10.5 m cards: gone within about 3 m, whole from about 16 m.
        let big = card_near_band(fade, true, 35.0);
        assert!(
            (big.x - 0.3 * 10.5).abs() < 1e-4 && (big.y - 1.5 * 10.5).abs() < 1e-4,
            "{big}"
        );
        assert_eq!(big.zw(), fade.zw());
        // Never shrinking, growing with the tree.
        let mut last = 0.0;
        for h in [1.0, 5.0, 10.0, 20.0, 40.0, 60.0] {
            let b = card_near_band(fade, true, h);
            assert!(b.y >= last && b.y >= fade.y, "{h}: {b}");
            last = b.y;
        }
        assert!(PLANTS_WESL.contains(&format!(
            "const LEAF_CARD_SHARE: f32 = {LEAF_CARD_SHARE:?};"
        )));
        assert!(PLANTS_WESL.contains(&format!("const CARD_FADE_M: f32 = {CARD_FADE_M:?};")));
        assert!(
            PLANTS_WESL.contains("max(LEAF_CARD_SHARE * height / CARD_FADE_M, 1.0), card > 0.5)")
        );
        assert!(PLANTS_WESL.contains("card_near_band(look.fade, in.card, in.local.w)"));
    }

    /// The Rust uniform and its WESL mirror agree, and so do the part codes and fixed colours.
    #[test]
    fn plant_look_matches_its_wesl_mirror() {
        let names: Vec<String> = wesl_struct_fields(PLANTS_WESL, "PlantLook")
            .into_iter()
            .map(|(n, _)| n)
            .collect();
        assert_eq!(names, ["sway", "fade", "light", "thin", "far"]);
        for part in PlantPart::ALL {
            let name = format!("{part:?}").to_uppercase();
            let line = format!("const PART_{name}: u32 = {}u;", part as u8);
            assert!(PLANTS_WESL.contains(&line), "{line}");
            // Its vertex colour decodes back to it.
            for card in [false, true] {
                assert_eq!(
                    plant_part_of(plant_vertex_colour(part, 0.5, card)),
                    Some(part)
                );
            }
        }
        for (name, c) in [
            ("BARK", PLANT_BARK_LINEAR),
            ("CAP", PLANT_CAP_LINEAR),
            ("LARCH", PLANT_LARCH_LINEAR),
        ] {
            let line = format!(
                "const {name}_LINEAR: vec3<f32> = vec3<f32>({:?}, {:?}, {:?});",
                c[0], c[1], c[2]
            );
            assert!(PLANTS_WESL.contains(&line), "{line}");
        }
        // A leaf whose alpha codes the larch's needles takes their colour, near and far.
        const { assert!(LEAF_LARCH < 0.5 && LEAF_CANOPY > 0.5) };
        assert!(PLANTS_WESL.contains("let larch = in.part == PART_LEAF && in.round < 0.5;"));
        // The shade floor applies after the lighting, to the jittered and darkened colour.
        assert!(PLANTS_WESL.contains(
            "color = vec4<f32>(max(color.rgb, albedo * look.light.x * daylight_share()), color.a);"
        ));
        // The vertex stage reads the layout the material specialises.
        for (attribute, at) in PLANT_VERTEX_ATTRIBUTES {
            let _ = attribute;
            assert!(PLANTS_WESL.contains(&format!("@location({at})")), "{at}");
        }
        assert!(PLANTS_WESL.contains("@location(5) color: vec4<f32>,"));
        assert!(PLANTS_WESL.contains("@location(2) uv: vec2<f32>,"));
    }

    /// M4 Task 13c: `plant_samples` keeps what the single masked pass kept. A foliage fragment
    /// covers `floor(4 × coverage + dither)` samples: all four where it is whole, none within
    /// the near band or on the view line or thinned out, a dithered share between; any other
    /// part in a foliage mesh is all or none by the thinning dither.
    #[test]
    fn plant_samples_keep_the_single_pass_coverage() {
        let look = plant_look();
        let eye = Vec3::new(10.0, 5.0, -3.0);
        let away = eye + Vec3::new(0.0, 0.0, 20.0);
        let mask = |part, card, uv, thin, p, frag, capsule| {
            plant_samples(
                part,
                card,
                uv,
                0x00AB_CDEF,
                thin,
                p,
                eye,
                frag,
                look.fade,
                capsule,
            )
        };
        let none = plant_view_look(None);
        let centre = Vec2::splat(0.5);
        let mut counts = [0usize; 5];
        for k in 0..4_096 {
            let frag = Vec2::new((k % 64) as f32 + 0.5, (k / 64) as f32 + 0.5);
            let d = pixel_dither(frag);
            assert!((0.0..1.0).contains(&d), "{d}");
            // Whole: every sample, whatever the dither.
            assert_eq!(
                mask(PlantPart::Leaf, true, centre, 1.0, away, frag, none),
                0b1111
            );
            assert_eq!(
                mask(PlantPart::Grass, false, centre, 1.0, away, frag, none),
                0b1111
            );
            // Within the near band, outside the card's silhouette, thinned out, on the line to
            // the fly: none.
            let near = eye + Vec3::new(0.0, 0.0, 0.2);
            assert_eq!(
                mask(PlantPart::Frond, false, centre, 1.0, near, frag, none),
                0
            );
            assert_eq!(
                mask(PlantPart::Leaf, true, Vec2::ZERO, 1.0, away, frag, none),
                0
            );
            assert_eq!(
                mask(PlantPart::Leaf, true, centre, 0.0, away, frag, none),
                0
            );
            let fly = plant_view_look(Some(eye + Vec3::new(0.0, 0.0, 30.0)));
            assert_eq!(mask(PlantPart::Leaf, true, centre, 1.0, away, frag, fly), 0);
            // Thinned to 0.6: a prefix mask of floor(4 × 0.6 + d) samples, 2 or 3.
            let part_thinned = mask(PlantPart::Leaf, false, centre, 0.6, away, frag, none);
            let n = part_thinned.count_ones() as usize;
            assert_eq!(part_thinned, (1 << n) - 1);
            assert_eq!(n, (4.0 * 0.6f32 + d).floor() as usize);
            counts[n] += 1;
            // Bark in a foliage mesh: every sample while the dither is under its fade.
            let bark = mask(PlantPart::Bark, false, centre, 0.5, away, frag, none);
            assert_eq!(bark, if d < 0.5 { u32::MAX } else { 0 });
        }
        assert!(counts[2] > 1_000 && counts[3] > 1_000, "{counts:?}");
        // The shader computes the same, from the same look.
        for line in [
            "let coverage = shape * near * line * thin_fade;",
            "let n = u32(floor(coverage * f32(PLANT_SAMPLES) + dither));",
            "return (1u << min(n, 31u)) - 1u;",
            "return select(0u, 0xFFFFFFFFu, dither < thin_fade);",
            "return fract(52.982919 * fract(dot(xy, vec2<f32>(0.06711056, 0.00583715))));",
        ] {
            assert!(PLANTS_WESL.contains(line), "{line}");
        }
    }

    /// Check prepass, main and single-pass descriptors and the mask in each shader variant.
    #[test]
    fn foliage_shades_at_its_prepass_depth() {
        use bevy::render::render_resource::{
            ColorTargetState, ColorWrites, DepthStencilState, TextureFormat,
        };
        let depth_state = || DepthStencilState {
            format: TextureFormat::Depth32Float,
            depth_write_enabled: Some(true),
            depth_compare: Some(CompareFunction::GreaterEqual),
            stencil: default(),
            bias: default(),
        };
        let main = || RenderPipelineDescriptor {
            vertex: bevy::render::render_resource::VertexState {
                shader: PLANT_SHADER,
                shader_defs: vec!["MAY_DISCARD".into(), "VERTEX_UVS_A".into()],
                ..default()
            },
            fragment: Some(FragmentState {
                shader: PLANT_SHADER,
                shader_defs: vec!["MAY_DISCARD".into(), "VERTEX_UVS_A".into()],
                targets: vec![Some(ColorTargetState {
                    format: TextureFormat::Rgba16Float,
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
                ..default()
            }),
            depth_stencil: Some(depth_state()),
            ..default()
        };
        // Bevy's prepass descriptors: the foliage's with a fragment stage (it may discard), the
        // trunks' without.
        let prepass = |fragment: bool| {
            let defs: Vec<ShaderDefVal> = vec!["PREPASS_PIPELINE".into(), "VERTEX_UVS_A".into()];
            RenderPipelineDescriptor {
                vertex: bevy::render::render_resource::VertexState {
                    shader: PLANT_SHADER,
                    shader_defs: defs.clone(),
                    ..default()
                },
                fragment: fragment.then(|| FragmentState {
                    shader: PLANT_SHADER,
                    shader_defs: defs.clone(),
                    targets: Vec::new(),
                    ..default()
                }),
                depth_stencil: Some(depth_state()),
                ..default()
            }
        };
        let names = |defs: &[ShaderDefVal]| -> Vec<String> {
            defs.iter()
                .map(|v| match v {
                    ShaderDefVal::Bool(n, true) => n.to_string(),
                    other => format!("{other:?}"),
                })
                .collect()
        };
        let frag_defs =
            |d: &RenderPipelineDescriptor| names(&d.fragment.as_ref().unwrap().shader_defs);
        let assert_depth = |d: &RenderPipelineDescriptor, write: bool, compare| {
            let ds = d.depth_stencil.as_ref().unwrap();
            assert_eq!(
                (ds.depth_write_enabled, ds.depth_compare),
                (Some(write), Some(compare))
            );
        };

        for surface in [PlantSurface::Solid, PlantSurface::Foliage] {
            let mut single = main();
            specialize_plant_pipeline(&mut single, surface);
            assert_eq!(frag_defs(&single), frag_defs(&main()));
            assert_depth(&single, true, CompareFunction::GreaterEqual);
            let mut with_depth = main();
            with_depth.vertex.shader_defs.push("DEPTH_PREPASS".into());
            specialize_plant_pipeline(&mut with_depth, surface);
            let defs = frag_defs(&with_depth);
            assert!(defs.iter().any(|d| d == PLANT_PREPASSED_DEF));
            assert!(!defs.iter().any(|d| d == "MAY_DISCARD"));
            assert!(defs.iter().any(|d| d == "VERTEX_UVS_A"));
            assert_depth(&with_depth, false, CompareFunction::Equal);
        }

        // The prepass: Bevy's depth state; both surfaces with the plants' prepass fragment.
        for surface in [PlantSurface::Solid, PlantSurface::Foliage] {
            for has_fragment in [false, true] {
                let mut p = prepass(has_fragment);
                specialize_plant_pipeline(&mut p, surface);
                assert_depth(&p, true, CompareFunction::GreaterEqual);
                let fragment = p.fragment.as_ref().expect("a prepass fragment stage");
                assert_eq!(fragment.shader, PLANT_SHADER);
                assert!(fragment.targets.is_empty());
                assert_eq!(names(&fragment.shader_defs), names(&p.vertex.shader_defs));
                assert!(!names(&fragment.shader_defs).contains(&PLANT_PREPASSED_DEF.to_string()));
            }
        }

        // The shader: one invariant position for both passes; foliage's main pass neither
        // discards nor writes a sample mask (the struct's mask and every write of it compiled
        // out); the prepass keeps `plant_samples`'s samples after Bevy's LOD dither.
        assert!(PLANTS_WESL.contains("@builtin(position) @invariant position: vec4<f32>,"));
        let lines: Vec<&str> = PLANTS_WESL.lines().map(str::trim).collect();
        let mut masks = 0;
        for (i, line) in lines.iter().enumerate() {
            if line.contains("@builtin(sample_mask) mask: u32") || line.starts_with("out.mask = ") {
                masks += 1;
                let prepass = (0..i).rev().map(|k| lines[k]).find(|l| {
                    l.starts_with("@if(PREPASS_PIPELINE")
                        || l.starts_with("struct PlantPrepassOutput")
                        || l.starts_with("fn fragment")
                });
                let guarded = lines[i - 1] == "@if(!PLANT_PREPASSED && !TABLE_TEXTURES)";
                assert!(
                    guarded
                        || prepass.is_some_and(|l| l.contains("Prepass") || l.contains("PREPASS")),
                    "line {i}: {line}"
                );
            }
        }
        assert_eq!(
            masks, 4,
            "the two structs' masks and the two passes' writes"
        );
        assert!(PLANTS_WESL.contains("@if(VISIBILITY_RANGE_DITHER && !PLANT_PREPASSED)"));
        assert!(PLANTS_WESL.contains("@if(!PLANT_PREPASSED)\n    let mask = coverage_mask(in);"));
        assert!(!PLANTS_WESL.contains("MAY_DISCARD"));
        let (_, prepass_fragment) = PLANTS_WESL
            .split_once("@if(PREPASS_PIPELINE && !TABLE_TEXTURES)\n@fragment\nfn fragment(")
            .expect("the prepass fragment");
        let (prepass_fragment, _) = prepass_fragment.split_once("\n}\n").unwrap();
        for line in [
            "visibility_range_dither(in.position, in.visibility_range_dither);",
            "let mask = coverage_mask(in);",
            "if mask == 0u {",
            "out.mask = mask;",
        ] {
            assert!(prepass_fragment.contains(line), "{line}");
        }
        // Plants draw in the prepass, and cast no shadows.
        assert!(PlantExtension::enable_prepass());
        assert!(!PlantExtension::enable_shadows());
    }

    /// The materials: an opaque one for trunks, a masked double-sided one for foliage, both
    /// over the palette with the plants' look.
    #[test]
    fn plant_materials_are_opaque_or_masked() {
        let palette = Handle::default();
        let solid = plant_material(&palette, PlantSurface::Solid);
        let foliage = plant_material(&palette, PlantSurface::Foliage);
        assert_eq!(solid.base.alpha_mode, AlphaMode::Opaque);
        assert_eq!(foliage.base.alpha_mode, AlphaMode::Mask(0.5));
        assert!(foliage.base.double_sided && foliage.base.cull_mode.is_none());
        assert_eq!(solid.extension.look, plant_look());
        assert_eq!(foliage.extension.look, plant_look());
        // Each carries its surface as its pipeline key.
        let key = |material: &PlantMaterial| PlantPipelineKey::from(&material.extension);
        let entities = |surface| PlantPipelineKey {
            surface,
            crowd: false,
        };
        assert_eq!(key(&solid), entities(PlantSurface::Solid));
        assert_eq!(key(&foliage), entities(PlantSurface::Foliage));
        // The card mesh has exactly the plants' vertex layout.
        let mesh = plant_card_mesh();
        let ids: Vec<_> = mesh.attributes().map(|(a, _)| a.id).collect();
        let want: Vec<_> = PLANT_VERTEX_ATTRIBUTES.iter().map(|(a, _)| a.id).collect();
        assert_eq!(ids, want);
    }
}
