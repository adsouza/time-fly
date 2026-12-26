//! How the globe's and the region's cameras smooth edges: with multisampling, but in the browsers
//! where that multiplies the ground's cost (`smoothsEdgesAfter` in web_startup.js) with a pass over
//! the finished picture (FXAA).

use bevy::prelude::*;

/// The pass that [`edges`] asks for.
pub struct EdgesPlugin;

#[cfg(not(target_arch = "wasm32"))]
impl Plugin for EdgesPlugin {
    #[tracing::instrument(name = "EdgesPlugin::build", level = "debug", skip_all)]
    fn build(&self, _app: &mut App) {}
}

/// What a camera draws its edges with. The region's pipeline warm-up needs the same as the region.
#[cfg(not(target_arch = "wasm32"))]
pub fn edges() -> impl Bundle {
    Msaa::default()
}

#[cfg(target_arch = "wasm32")]
impl Plugin for EdgesPlugin {
    #[tracing::instrument(name = "EdgesPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.add_plugins(bevy_anti_alias::fxaa::FxaaPlugin);
        info!("edges smoothed after drawing: {}", smooths_after());
    }
}

/// What a camera draws its edges with. The region's pipeline warm-up needs the same as the region.
#[cfg(target_arch = "wasm32")]
pub fn edges() -> impl Bundle {
    let after = smooths_after();
    // In WebGL the page takes the samples away, from the same pipelines.
    let msaa = if after && cfg!(feature = "webgpu") {
        Msaa::Off
    } else {
        Msaa::default()
    };
    let fxaa = bevy_anti_alias::fxaa::Fxaa {
        enabled: after,
        ..default()
    };
    (msaa, fxaa)
}

#[cfg(target_arch = "wasm32")]
fn smooths_after() -> bool {
    crate::web_startup::smooths_edges_after(cfg!(feature = "webgl"))
}
