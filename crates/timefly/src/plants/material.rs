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
//!   ([`foliage_fade`]), so the fly never flies into a screen of leaves.
//! - **LOD crossfade**: a pool with a dithered [`crate::scatter::ScatterRange`] compiles with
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
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;
use timefly_core::worldgen::biome::{BiomeClass, VegetationEra};

use crate::scatter::add_scatter_pool_systems;
use crate::terrain::view::full_sun_illumination;

/// `plants.wesl`: the plants' vertex and fragment shaders.
pub const PLANT_SHADER: Handle<Shader> = uuid_handle!("f83b5589-c4cb-44c8-94bf-744313ee1ef2");

/// The plants' vertex attributes and their shader locations (`plants.wesl`'s `Vertex`). A
/// plant mesh has exactly these: any other attribute would change its pipeline key.
pub const PLANT_VERTEX_ATTRIBUTES: [(MeshVertexAttribute, u32); 4] = [
    (Mesh::ATTRIBUTE_POSITION, 0),
    (Mesh::ATTRIBUTE_NORMAL, 1),
    (Mesh::ATTRIBUTE_UV_0, 2),
    (Mesh::ATTRIBUTE_COLOR, 5),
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
pub const PLANT_SHADE_FLOOR: f32 = crate::boulders::BOULDER_SHADE_FLOOR;
/// Bark's colour (linear): one dark grey-brown in every biome and era. A `plants.wesl`
/// constant.
pub const PLANT_BARK_LINEAR: [f32; 3] = [0.11, 0.08, 0.055];
/// A mushroom cap's colour (linear): a warm cream. A `plants.wesl` constant.
pub const PLANT_CAP_LINEAR: [f32; 3] = [0.62, 0.5, 0.36];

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
}

impl PlantPart {
    pub const ALL: [PlantPart; 6] = [
        PlantPart::Bark,
        PlantPart::Leaf,
        PlantPart::Grass,
        PlantPart::Cap,
        PlantPart::Rock,
        PlantPart::Frond,
    ];

    /// Leaves, fronds and grass: alpha-masked, and dithered out near the camera.
    pub fn is_foliage(self) -> bool {
        matches!(self, PlantPart::Leaf | PlantPart::Frond | PlantPart::Grass)
    }

    /// Bark, rock and grass: darkened toward their base ([`base_shade`]).
    pub fn darkens_at_base(self) -> bool {
        matches!(self, PlantPart::Bark | PlantPart::Rock | PlantPart::Grass)
    }
}

/// A plant vertex's `COLOR`: `part / 255`, the sway weight, 1 on a leaf card, and 1.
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

/// A plant instance's [`MeshTag`](bevy::mesh::MeshTag): `biome << 27 | era << 24 | seed &
/// 0xFF_FFFF` (biome 4 bits, era 3 bits).
pub fn plant_tag(biome: BiomeClass, era: VegetationEra, seed: u32) -> u32 {
    (biome as u32) << 27 | (era as u32) << 24 | seed & 0xFF_FFFF
}

/// A tag's biome, era and seed (`None` for a biome or era code past the last).
pub fn plant_tag_parts(tag: u32) -> Option<(BiomeClass, VegetationEra, u32)> {
    let biome = *BiomeClass::ALL.get((tag >> 27) as usize)?;
    let era = *VegetationEra::ALL.get(((tag >> 24) & 7) as usize)?;
    Some((biome, era, tag & 0xFF_FFFF))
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
    /// `xy`: [`FOLIAGE_FADE_M`]; `zw`: unused.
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
    /// far end (0 for none); `w` unused.
    pub far: Vec4,
}

/// The plants' look: the same in every region (each instance's tag carries its biome and era).
pub fn plant_look() -> PlantLook {
    PlantLook {
        sway: Vec4::new(SWAY_AMPLITUDE, EARTH_RADIUS_M, 0.0, 0.0),
        fade: Vec4::new(FOLIAGE_FADE_M[0], FOLIAGE_FADE_M[1], 0.0, 0.0),
        light: Vec4::new(
            PLANT_SHADE_FLOOR * full_sun_illumination(),
            PLANT_HUE_JITTER_RAD,
            PLANT_VALUE_JITTER,
            0.0,
        ),
        thin: crate::plants::thinning::thin_look(0.0, crate::plants::thinning::NO_CAP_M),
        far: Vec4::new(0.0, 1.0, 0.0, 0.0),
    }
}

/// The plants' material.
pub type PlantMaterial = ExtendedMaterial<StandardMaterial, PlantExtension>;

/// The plants' extension of `StandardMaterial`: the terrain palette and the look.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct PlantExtension {
    /// `palette_image()` (`Rgba8UnormSrgb`, read with `textureLoad`).
    #[texture(100, sample_type = "float", filterable = false)]
    pub palette: Handle<Image>,
    #[uniform(101)]
    pub look: PlantLook,
}

impl MaterialExtension for PlantExtension {
    fn vertex_shader() -> ShaderRef {
        PLANT_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        PLANT_SHADER.into()
    }
    // Small and many, as the scatter's: no shadows cast and no prepass (the region camera has
    // none, and Bevy's prepass shader would not read the plants' vertex layout).
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let attributes = PLANT_VERTEX_ATTRIBUTES.map(|(a, at)| a.at_shader_location(at));
        descriptor.vertex.buffers = vec![layout.0.get_layout(&attributes)?];
        Ok(())
    }
}

/// Which pipeline a plant pool draws with.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum PlantSurface {
    /// Opaque: trunks, stems, caps and rock.
    Solid,
    /// Alpha-masked and double-sided: leaves, fronds, grass and leaf cards, their coverage a
    /// dithered sample mask.
    Foliage,
}

/// A plant material over `palette` for `surface` (shared with the pipeline warm-up,
/// `crate::terrain::warmup`, so its pipeline keys match).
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
    fn build(&self, app: &mut App) {
        let shader = Shader::from_wesl(
            include_str!("../../assets/shaders/plants.wesl"),
            "embedded://timefly/plants.wesl",
        );
        let _ = app
            .world_mut()
            .resource_mut::<Assets<Shader>>()
            .insert(PLANT_SHADER.id(), shader);
        app.add_plugins(MaterialPlugin::<PlantMaterial>::default());
        add_plant_material_systems(app);
    }
}

/// The systems without the render plugin and shader, for headless tests.
pub fn add_plant_material_systems(app: &mut App) {
    add_scatter_pool_systems::<PlantMaterial>(app);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::{TIME_WRAP_S, assert_divides_wrap, wesl_struct_fields};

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
        assert!(PLANTS_WESL.contains("smoothstep(look.fade.x, look.fade.y, distance)"));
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
            [PlantPart::Bark, PlantPart::Grass, PlantPart::Rock]
        );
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
        for (name, c) in [("BARK", PLANT_BARK_LINEAR), ("CAP", PLANT_CAP_LINEAR)] {
            let line = format!(
                "const {name}_LINEAR: vec3<f32> = vec3<f32>({:?}, {:?}, {:?});",
                c[0], c[1], c[2]
            );
            assert!(PLANTS_WESL.contains(&line), "{line}");
        }
        // The shade floor applies after the lighting, to the jittered and darkened colour.
        assert!(
            PLANTS_WESL
                .contains("color = vec4<f32>(max(color.rgb, albedo * look.light.x), color.a);")
        );
        // The vertex stage reads the layout the material specialises.
        for (attribute, at) in PLANT_VERTEX_ATTRIBUTES {
            let _ = attribute;
            assert!(PLANTS_WESL.contains(&format!("@location({at})")), "{at}");
        }
        assert!(PLANTS_WESL.contains("@location(5) color: vec4<f32>,"));
        assert!(PLANTS_WESL.contains("@location(2) uv: vec2<f32>,"));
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
        // The card mesh has exactly the plants' vertex layout.
        let mesh = plant_card_mesh();
        let ids: Vec<_> = mesh.attributes().map(|(a, _)| a.id).collect();
        let want: Vec<_> = PLANT_VERTEX_ATTRIBUTES.iter().map(|(a, _)| a.id).collect();
        assert_eq!(ids, want);
    }
}
