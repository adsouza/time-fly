//! UI material types (`TimeGlassMaterial`, `FaucetMaterial`) and plugin registrations.

use bevy_app::App;
use bevy_asset::{Asset, Handle, uuid_handle};
use bevy_image::Image;
use bevy_math::Vec4;
use bevy_reflect::TypePath;
use bevy_render::render_resource::{AsBindGroup, ShaderType};
use bevy_shader::{Shader, ShaderRef};
use bevy_ui_render::prelude::{UiMaterial, UiMaterialPlugin};

/// `time_glass.wesl`.
pub const TIME_GLASS_SHADER: Handle<Shader> = uuid_handle!("3c5d8f61-2a7e-4b19-9e0d-6f41c2b7a953");
/// `faucet.wesl`.
pub const FAUCET_SHADER: Handle<Shader> = uuid_handle!("b7f0a4d2-5c1e-4e83-8a96-2d9c60e7f314");

/// What `time_glass.wesl` draws.
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
pub struct TimeGlassParams {
    pub flow: Vec4,
    pub anomaly: Vec4,
    pub facing: Vec4,
}

/// The time glass's UI material.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct TimeGlassMaterial {
    #[uniform(0)]
    pub params: TimeGlassParams,
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    pub older: Handle<Image>,
    #[texture(3, dimension = "cube")]
    #[sampler(4)]
    pub newer: Handle<Image>,
}

impl UiMaterial for TimeGlassMaterial {
    fn fragment_shader() -> ShaderRef {
        TIME_GLASS_SHADER.into()
    }
}

/// What `faucet.wesl` draws.
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
pub struct FaucetParams {
    pub pour: Vec4,
    pub turn: Vec4,
}

/// The faucet's UI material.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct FaucetMaterial {
    #[uniform(0)]
    pub params: FaucetParams,
}

impl UiMaterial for FaucetMaterial {
    fn fragment_shader() -> ShaderRef {
        FAUCET_SHADER.into()
    }
}

/// Registers the time glass UI material plugin.
pub fn register_time_glass_material(app: &mut App) {
    app.add_plugins(UiMaterialPlugin::<TimeGlassMaterial>::default());
}

/// Registers the faucet UI material plugin.
pub fn register_faucet_material(app: &mut App) {
    app.add_plugins(UiMaterialPlugin::<FaucetMaterial>::default());
}
