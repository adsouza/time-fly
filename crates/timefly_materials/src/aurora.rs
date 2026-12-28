//! The auroras' uniform and their shared shader module, for the globe's air and a region's sky.

use bevy_asset::{Handle, uuid_handle};
use bevy_math::Vec4;
use bevy_reflect::Reflect;
use bevy_render::render_resource::ShaderType;
use bevy_shader::Shader;

/// `aurora.wesl`, a module for import (`package::aurora`).
pub const AURORA_SHADER: Handle<Shader> = uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e61");

/// `Aurora` in `aurora.wesl`. The default draws none.
#[derive(ShaderType, Copy, Clone, Debug, Default, PartialEq, Reflect)]
pub struct AuroraParams {
    /// `xyz`: the magnetic axis, toward the north; `w`: the brightness, 0 for none.
    pub axis: Vec4,
    /// `xyz`: square to the axis, toward midnight; `w`: how far the ovals are moved that way.
    pub midnight: Vec4,
    /// Each arc's distance from the oval's centre (radians).
    pub arcs: Vec4,
    /// `x`: a sheet's half thickness; `y`: the size of its small folds (radians); `z`: how
    /// strongly it falls in rays; `w`: the longest step along the line of sight (Earth radii).
    pub form: Vec4,
}
