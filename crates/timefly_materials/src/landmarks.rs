//! Landmark material types (`pond`, `falls`, `fountain`, `screen`, `surface`, `glass`, `lamps`, `eyes`) and
//! idempotent plugin registrations.

use bevy_app::App;
use bevy_asset::{Asset, Handle, uuid_handle};
use bevy_image::Image;
use bevy_material::AlphaMode;
use bevy_math::Vec4;
use bevy_mesh::MeshVertexBufferLayoutRef;
use bevy_pbr::{
    ExtendedMaterial, Material, MaterialExtension, MaterialPipeline, MaterialPipelineKey,
    MaterialPlugin, StandardMaterial,
};
use bevy_reflect::{Reflect, TypePath};
use bevy_render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy_shader::{Shader, ShaderRef};

/// Must equal `timefly_landmarks::doors::MAX_LAMPS` (verified by const assertion in `timefly`).
pub const MAX_LAMPS: usize = 56;

/// `pond_water.wesl`.
pub const POND_SHADER: Handle<Shader> = uuid_handle!("b7d1a2c6-3f58-4e0b-8c94-61f0a7e2d935");
/// `falling_water.wesl`.
pub const FALLS_SHADER: Handle<Shader> = uuid_handle!("8c2e5b14-90d7-4f3a-9a61-e2b7c40f5d93");
/// `fountain.wesl`.
pub const FOUNTAIN_SHADER: Handle<Shader> = uuid_handle!("d4b8f03a-1e67-4c2d-a95f-7c30e9b2186a");
/// `led_sphere.wesl`.
pub const SCREEN_SHADER: Handle<Shader> = uuid_handle!("2a7e94d1-5c0b-4f68-93ad-e80c1b6f27d4");
/// `landmark_surface.wesl`.
pub const SURFACE_SHADER: Handle<Shader> = uuid_handle!("3f9a1d7c-6e24-4b88-a5c2-7d0e9b3f41a2");
/// `glass.wesl`.
pub const GLASS_SHADER: Handle<Shader> = uuid_handle!("5d0c7b9e-2f41-4a86-b3e7-91c4a0d26f18");
/// `landmark_lamps.wesl`.
pub const LAMP_SHADER: Handle<Shader> = uuid_handle!("b7c1e2a4-58d3-4f0e-9a61-2e8d4c7f5b03");
/// `landmark_eyes.wesl`.
pub const EYE_SHADER: Handle<Shader> = uuid_handle!("e41f7a92-0c6b-4d35-8b1e-6a2f93d7c058");
/// `flag.wesl`.
pub const FLAG_SHADER: Handle<Shader> = uuid_handle!("9f3a7c12-4d8e-4b2a-91c6-3e5f8a0d2b47");

/// A landmark's lake.
pub type PondMaterial = ExtendedMaterial<StandardMaterial, PondExtension>;

/// `pond_water.wesl`'s `PondLook`.
#[derive(Clone, Copy, Debug, Default, ShaderType, Reflect, PartialEq)]
pub struct PondLook {
    /// x: ripple length (m); y: ripple speed (m/s); z: steepness.
    pub ripples: Vec4,
    /// rgb: sky reflection tint; w: shade floor emissive.
    pub sky: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct PondExtension {
    #[uniform(100)]
    pub look: PondLook,
}

impl MaterialExtension for PondExtension {
    fn fragment_shader() -> ShaderRef {
        POND_SHADER.into()
    }

    // The region camera's prepass is the plants'.
    fn enable_prepass() -> bool {
        false
    }
}

/// A landmark's falling water.
pub type FallsMaterial = ExtendedMaterial<StandardMaterial, FallsExtension>;

/// `falling_water.wesl`'s `FallsLook`.
#[derive(Clone, Copy, Debug, Default, ShaderType, Reflect, PartialEq)]
pub struct FallsLook {
    /// x, y: fall speeds; z: strand width (m); w: stretch.
    pub strands: Vec4,
    /// rgb: gap colour; w: shade floor emissive.
    pub gaps: Vec4,
    /// x: how readily the sheet tears (0 on a landmark's); y: relief (m); z: froth size (m);
    /// w: how far in its sides fray (m).
    pub splash: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct FallsExtension {
    #[uniform(100)]
    pub look: FallsLook,
}

impl MaterialExtension for FallsExtension {
    fn fragment_shader() -> ShaderRef {
        FALLS_SHADER.into()
    }

    // The region camera's prepass is the plants'.
    fn enable_prepass() -> bool {
        false
    }
}

/// `fountain.wesl`'s `FountainLook`.
#[derive(Clone, Copy, Debug, Default, ShaderType, PartialEq)]
pub struct FountainLook {
    /// For each kind of nozzle, x: its reach (m); y: half width at the foot (m); z: widening
    /// (m/s); w: how long its water is seen, in times of its climb.
    pub oarsman: Vec4,
    pub mini: Vec4,
    pub super_: Vec4,
    pub extreme: Vec4,
    pub fan: Vec4,
    /// rgb: white water in the sun; w: a show and its rest (s).
    pub water: Vec4,
}

/// Dancing jets of water.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct FountainMaterial {
    #[uniform(0)]
    pub look: FountainLook,
}

impl Material for FountainMaterial {
    fn vertex_shader() -> ShaderRef {
        FOUNTAIN_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        FOUNTAIN_SHADER.into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // A ribbon turned to the viewer shows whichever side its water bends.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// The Sphere's skin of lights.
pub type ScreenMaterial = ExtendedMaterial<StandardMaterial, ScreenExtension>;

/// `led_sphere.wesl`'s `ScreenLook`.
#[derive(Clone, Copy, Debug, Default, ShaderType, Reflect, PartialEq)]
pub struct ScreenLook {
    /// x: a full-on puck's light; y: the ball's radius (m); z: puck spacing (m); w: the picture
    /// to hold, or below 0 for each in turn.
    pub pucks: Vec4,
    /// x: a picture's time (s); y: a change's time (s); z: tiles from pole to pole; w: unused.
    pub turns: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct ScreenExtension {
    #[uniform(100)]
    pub look: ScreenLook,
}

impl MaterialExtension for ScreenExtension {
    fn fragment_shader() -> ShaderRef {
        SCREEN_SHADER.into()
    }

    // The region camera's prepass is the plants'.
    fn enable_prepass() -> bool {
        false
    }
}

/// A textured landmark material.
pub type SurfaceMaterial = ExtendedMaterial<StandardMaterial, SurfaceExtension>;

/// `landmark_surface.wesl`'s `SurfaceLook`.
#[derive(Clone, Copy, Debug, Default, ShaderType, Reflect, PartialEq)]
pub struct SurfaceLook {
    /// rgb: linear tint multiplier; w: layer index.
    pub tint: Vec4,
    /// x: metres per repeat; y: relief strength; z: weathering amplitude; w: shade floor.
    pub params: Vec4,
    /// x: how much damp darkens the foot; for a road, y: metres per repeat of its broad wear (0
    /// for every other surface), z: the texture's mean (linear), w: the wear's strength.
    pub wear: Vec4,
    /// x: 1 where the texture runs with its street or pavement, whose mesh carries how far along
    /// and across it lies, and 0 where it lies by position; y: the layer a road's wear is read
    /// from; z, w: unused.
    pub laid: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct SurfaceExtension {
    #[texture(100, dimension = "2d_array")]
    #[sampler(101)]
    pub colour: Handle<Image>,
    #[texture(102, dimension = "2d_array")]
    #[sampler(103)]
    pub normal: Handle<Image>,
    #[uniform(104)]
    pub look: SurfaceLook,
}

impl MaterialExtension for SurfaceExtension {
    fn fragment_shader() -> ShaderRef {
        SURFACE_SHADER.into()
    }

    // The region camera's prepass is the plants'.
    fn enable_prepass() -> bool {
        false
    }
}

/// A landmark's glass.
pub type GlassMaterial = ExtendedMaterial<StandardMaterial, GlassExtension>;

/// `glass.wesl`'s `GlassLook`.
#[derive(Clone, Copy, Debug, Default, ShaderType, Reflect, PartialEq)]
pub struct GlassLook {
    /// rgb: mirrored sky tint (linear); w: glass f0.
    pub tint: Vec4,
    /// x: ambient; y: ground share; z: frame darken; w: stops the exposure falls at night.
    pub sky: Vec4,
    /// x: floor height (m); y: mullion width (m); z: spandrel share; w: mullion share.
    pub grid: Vec4,
    /// rgb: interior lamp glow; w: 0, or 1 for stained glass seen from inside, 2 from outside.
    pub glow: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct GlassExtension {
    #[uniform(100)]
    pub look: GlassLook,
}

impl MaterialExtension for GlassExtension {
    fn fragment_shader() -> ShaderRef {
        GLASS_SHADER.into()
    }

    // The region camera's prepass is the plants'.
    fn enable_prepass() -> bool {
        false
    }
}

/// A matte surface of a building with lamps.
pub type LampMaterial = ExtendedMaterial<StandardMaterial, LampExtension>;

/// `landmark_lamps.wesl`'s `Lamp`.
#[derive(Clone, Copy, Debug, Default, ShaderType, Reflect, PartialEq)]
pub struct LampUniform {
    /// xyz: where it hangs (m, model space); w: half-falloff distance (m).
    pub at: Vec4,
    /// xyz: room centre (m); w: sine of room yaw.
    pub room: Vec4,
    /// xyz: room half extents (m); w: cosine of room yaw.
    pub half: Vec4,
    /// rgb: light on a white surface facing it close by; w: unused.
    pub light: Vec4,
}

/// `landmark_lamps.wesl`'s `LampLook`.
#[derive(Clone, Copy, Debug, ShaderType, Reflect, PartialEq)]
pub struct LampLook {
    /// x: wrap; y: edge fade (m); z: stray share; w: lamp count.
    pub fall: Vec4,
    /// xyz: inward daylight decay vector (1/m); w: mouth offset.
    pub dusk: Vec4,
    pub lamps: [LampUniform; MAX_LAMPS],
}

impl Default for LampLook {
    fn default() -> Self {
        Self {
            fall: Vec4::ZERO,
            dusk: Vec4::ZERO,
            lamps: [LampUniform::default(); MAX_LAMPS],
        }
    }
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct LampExtension {
    #[uniform(100)]
    pub look: LampLook,
}

impl MaterialExtension for LampExtension {
    fn fragment_shader() -> ShaderRef {
        LAMP_SHADER.into()
    }

    // The region camera's prepass is the plants'.
    fn enable_prepass() -> bool {
        false
    }
}

/// `landmark_eyes.wesl`'s `EyeLook`.
#[derive(Clone, Copy, Debug, Default, ShaderType, PartialEq)]
pub struct EyeLook {
    /// Size and grow distance bounds.
    pub size: Vec4,
    /// x: bounce Hz; y: spectrum Hz; z: visibility; w: unused.
    pub pace: Vec4,
    /// As `size`, for the train over a subway stair.
    pub train: Vec4,
}

/// Material for the beckoning entrance/wreck/dive eyes and icons.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct EyeMaterial {
    #[uniform(0)]
    pub look: EyeLook,
}

impl Material for EyeMaterial {
    fn vertex_shader() -> ShaderRef {
        EYE_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        EYE_SHADER.into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// Registers the pond material plugin if not already added. Returns `true` if newly added.
pub fn register_pond_material(app: &mut App) -> bool {
    if app.is_plugin_added::<MaterialPlugin<PondMaterial>>() {
        return false;
    }
    app.add_plugins(MaterialPlugin::<PondMaterial>::default());
    true
}

/// Registers the falls material plugin if not already added. Returns `true` if newly added.
pub fn register_falls_material(app: &mut App) -> bool {
    if app.is_plugin_added::<MaterialPlugin<FallsMaterial>>() {
        return false;
    }
    app.add_plugins(MaterialPlugin::<FallsMaterial>::default());
    true
}

/// Registers the fountain material plugin if not already added. Returns `true` if newly added.
pub fn register_fountain_material(app: &mut App) -> bool {
    if app.is_plugin_added::<MaterialPlugin<FountainMaterial>>() {
        return false;
    }
    app.add_plugins(MaterialPlugin::<FountainMaterial>::default());
    true
}

/// Registers the screen material plugin if not already added. Returns `true` if newly added.
pub fn register_screen_material(app: &mut App) -> bool {
    if app.is_plugin_added::<MaterialPlugin<ScreenMaterial>>() {
        return false;
    }
    app.add_plugins(MaterialPlugin::<ScreenMaterial>::default());
    true
}

/// Registers the surface material plugin if not already added. Returns `true` if newly added.
pub fn register_surface_material(app: &mut App) -> bool {
    if app.is_plugin_added::<MaterialPlugin<SurfaceMaterial>>() {
        return false;
    }
    app.add_plugins(MaterialPlugin::<SurfaceMaterial>::default());
    true
}

/// Registers the glass material plugin if not already added. Returns `true` if newly added.
pub fn register_glass_material(app: &mut App) -> bool {
    if app.is_plugin_added::<MaterialPlugin<GlassMaterial>>() {
        return false;
    }
    app.add_plugins(MaterialPlugin::<GlassMaterial>::default());
    true
}

/// Registers the lamp material plugin if not already added. Returns `true` if newly added.
pub fn register_lamp_material(app: &mut App) -> bool {
    if app.is_plugin_added::<MaterialPlugin<LampMaterial>>() {
        return false;
    }
    app.add_plugins(MaterialPlugin::<LampMaterial>::default());
    true
}

/// Registers the eye material plugin if not already added. Returns `true` if newly added.
pub fn register_eye_material(app: &mut App) -> bool {
    if app.is_plugin_added::<MaterialPlugin<EyeMaterial>>() {
        return false;
    }
    app.add_plugins(MaterialPlugin::<EyeMaterial>::default());
    true
}

/// Waving flags on landmarks (`flag.wesl`).
pub type FlagMaterial = ExtendedMaterial<StandardMaterial, FlagExtension>;

/// `flag.wesl`'s `FlagLook`.
#[derive(Clone, Copy, Debug, Default, ShaderType, Reflect, PartialEq)]
pub struct FlagLook {
    /// x: shade floor; y: wave amplitude (share of span); z: wave speed (rad/s at 5 m); w: sag.
    pub cloth: Vec4,
    /// x: gust depth; y: trailing-edge flutter; z: weave tile (m); w: weave contrast.
    pub wind: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct FlagExtension {
    #[uniform(100)]
    pub look: FlagLook,
}

impl MaterialExtension for FlagExtension {
    fn vertex_shader() -> ShaderRef {
        FLAG_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        FLAG_SHADER.into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// Registers the flag material plugin if not already added. Returns `true` if newly added.
pub fn register_flag_material(app: &mut App) -> bool {
    if app.is_plugin_added::<MaterialPlugin<FlagMaterial>>() {
        return false;
    }
    app.add_plugins(MaterialPlugin::<FlagMaterial>::default());
    true
}
