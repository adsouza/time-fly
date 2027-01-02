//! What the presentation features share (architecture review 3, F5): the render layers, the
//! cameras and suns, the region's light and air, the globe's readiness, the shade floor, the
//! shared noise shader and fonts, the plants' view, ranges and tag, the obstacles the fly
//! collides with, the settlement tile grid, the geyser clearings, and whether a message has the
//! keyboard.
//!
//! A feature (terrain, plants, settlements, ships, wildlife, the cloud, the globe…) imports
//! what it shares from here rather than from another feature, so no two features import each
//! other. Nothing here imports a feature; the architecture check fails on either.

mod ads;
mod atmosphere;
pub mod drawn_once;
mod edges;
pub mod fonts;
mod geyser;
mod message_focus;
mod model_lod;
pub mod obstacles;
pub mod peck;
mod plant_ranges;
mod plant_view;
mod prints;
pub mod stream;
pub mod tail;
mod towns;

pub use ads::AdSheet;
pub use atmosphere::*;
pub use drawn_once::DrawnOncePlugin;
pub use edges::{EdgesPlugin, edges, offscreen_edges, webgl_single_sample_edges};
pub use geyser::GeyserClearings;
pub use message_focus::CopyableMessage;
pub use message_focus::MessageFocus;
pub use model_lod::*;
pub use plant_ranges::*;
pub use plant_view::*;
pub use prints::PrintedPage;
pub use towns::*;

use bevy::asset::{RenderAssetUsages, uuid_handle};
use bevy::camera::Exposure;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

/// The render layer of the terrain, the region camera and the region's sun (the globe uses
/// layers 0–3).
pub const TERRAIN_LAYER: usize = 4;

/// The render layer the dragonfly draws on; the region and globe cameras both see it.
pub const FLY_LAYER: usize = 6;

/// The render layer the cloud draws on; the region and globe cameras both see it.
pub const CLOUD_LAYER: usize = 7;

/// The render layer that the insides of homes draw on besides the terrain's, for the camera that
/// draws what a looking glass shows: the room and the dragonfly, and nothing of the town.
pub const HOME_LAYER: usize = 10;

/// The render layer that the subway's cars and the tunnel round the one the fly rides draw on
/// besides the terrain's: all the region camera sees in the dark between two stations
/// ([`Underground::dark`](crate::application::view::Underground::dark)).
pub const TUNNEL_LAYER: usize = 11;

/// Schlick's reflectance at normal incidence for water.
pub const WATER_F0: f32 = 0.02;

/// Whether LODs switch without a dithered crossfade (WebGL2 build).
pub use timefly_materials::SUDDEN_LODS;

/// Direction toward the region's sun: west-south-west, about 26° up, so relief reads across a
/// north-facing view *(call)*.
pub const REGION_SUN_DIRECTION: Vec3 = Vec3::new(-0.72, 0.42, 0.52);

/// The sun's illuminance (lux).
pub const REGION_SUN_LUX: f32 = 7_000.0;

/// The sun's colour: a warm, art-directed afternoon light (spec §9).
pub const REGION_SUN_COLOR: Color = Color::srgb(1.0, 0.93, 0.80);

/// The region camera's exposure (EV100): Bevy's default, pinned so the terrain's light ramp
/// knows what a sunlit surface measures.
pub const REGION_EV100: f32 = Exposure::EV100_BLENDER;

/// The region camera's ambient light (cd/m²): enough to read shadowed slopes. Its colour is
/// the sky's zenith (the sky plugin sets it per era and biome).
pub const REGION_AMBIENT: f32 = 200.0;

/// What a surface facing the region's sun receives after exposure (the diffuse term's
/// `illuminance × exposure / π`): the unit the terrain's light ramp measures in.
pub fn full_sun_illumination() -> f32 {
    REGION_SUN_LUX
        * Exposure {
            ev100: REGION_EV100,
        }
        .exposure()
        / core::f32::consts::PI
}

pub use crate::application::view::RegionCamera;

/// The region's directional light (shadow-casting, on [`TERRAIN_LAYER`]). The globe's own sun
/// is a different entity, with [`GlobeSun`].
#[derive(Component, Copy, Clone, Debug, Default)]
pub struct TerrainSun;

/// Direction toward the globe's sun in the render frame.
pub const SUN_DIRECTION: Vec3 = Vec3::new(0.55, 0.32, 0.77);

pub use crate::application::view::GlobeCamera;

/// Marks the globe's sun. The region has its own ([`TerrainSun`]), which
/// must not steer the globe materials' sun direction.
#[derive(Component)]
pub struct GlobeSun;

pub use crate::application::view::GlobeRenderStatus;

/// The least light a boulder's face shows, as a share of full sun: the terrain light ramp's
/// shade band, so a face turned from the sun reads as the terrain's shade, never black.
pub const BOULDER_SHADE_FLOOR: f32 = 0.16;

/// A larch's soft summer needles (linear): a fresh yellow-green, well lighter than the dark
/// blue-green of the evergreen taiga's canopy. The plants' leaves
/// (`plants::material::PLANT_LARCH_LINEAR`) and the terrain's paint of a larch forest
/// (`terrain::material::LARCH_LINEAR`) both take it, so a larch forest's paint matches its trees.
pub const LARCH_NEEDLES_LINEAR: [f32; 3] = [0.125, 0.23, 0.055];

/// The light a boat's face shows with no sun on it: its colour times the shade floor that the
/// boulders, plants and settlements keep (exposure applied, so the emissive's alpha is 0 and
/// Bevy doesn't scale it by the exposure again). Without it the hull's and cabin's faces turned
/// from the sun drew near-black (the boat renders of 2026-12-04).
pub fn shade_floor_emissive(colour: Color) -> LinearRgba {
    let floor = BOULDER_SHADE_FLOOR * full_sun_illumination();
    let c = colour.to_linear();
    LinearRgba::new(c.red * floor, c.green * floor, c.blue * floor, 0.0)
}

/// The alpha mode of an opaque `StandardMaterial` drawn with a fading
/// [`VisibilityRange`](bevy::camera::visibility::VisibilityRange). Bevy leaves pixels out of a
/// fading mesh, but an opaque material's depth prepass runs no fragment shader and writes the depth
/// of all of them, so the ground behind the gaps is never drawn and the region camera's clear
/// colour shows: elephants on the plains stood out as sky-blue cut-outs (render 2026-12-23). A mask
/// that every pixel passes makes the prepass leave out the same pixels. The region camera's prepass
/// no longer draws these materials at all ([`DrawnOncePlugin`]), so this only guards against its
/// doing so again.
pub const FADES: AlphaMode = AlphaMode::Mask(0.0);

/// `noise.wesl`: the shared lattice noise (Task 2), imported as `package::noise`.
pub const NOISE_SHADER: Handle<Shader> = uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e14");

/// Adds the shared noise module (`noise.wesl`), which the terrain, the sea and the cloud import.
/// Idempotent: each plugin that imports it calls this, so plugin order does not matter.
pub fn add_noise_shader(shaders: &mut Assets<Shader>) {
    let noise = Shader::from_wesl(
        include_str!("../../../timefly/assets/shaders/noise.wesl"),
        "embedded://timefly/noise.wesl",
    );
    let _ = shaders.insert(NOISE_SHADER.id(), noise);
}

/// The WESL module a lit material reads the camera's daylight from (`package::daylight`).
pub const DAYLIGHT_SHADER: Handle<Shader> = uuid_handle!("b3a4e0d2-5a0c-4a52-9f0e-7c61d2a85e37");

/// Adds the shared daylight module (`daylight.wesl`), which every material with a shade floor
/// imports. Idempotent, like [`add_noise_shader`].
pub fn add_daylight_shader(shaders: &mut Assets<Shader>) {
    // It imports the shared noise.
    add_noise_shader(shaders);
    let daylight = Shader::from_wesl(
        include_str!("../../../timefly/assets/shaders/daylight.wesl"),
        "embedded://timefly/daylight.wesl",
    );
    let _ = shaders.insert(DAYLIGHT_SHADER.id(), daylight);
}

/// `shop_glass.wesl`, a module for import: what is seen through a shop's window.
pub const SHOP_GLASS_SHADER: Handle<Shader> = uuid_handle!("5d1f3b8a-90c7-4e62-b4a1-7c2e6f0d9b35");

/// Adds the module of what is seen through shop windows, which the shops' rooms and the people in
/// them import. Idempotent, like [`add_noise_shader`].
pub fn add_shop_glass_shader(shaders: &mut Assets<Shader>) {
    let glass = Shader::from_wesl(
        include_str!("../../../timefly/assets/shaders/shop_glass.wesl"),
        "embedded://timefly/shop_glass.wesl",
    );
    let _ = shaders.insert(SHOP_GLASS_SHADER.id(), glass);
}

/// What is drawn only while the camera is under water: the parts of ships and walls that the
/// water hides from above. Spawn it hidden; `crate::underwater` shows it.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct UnderwaterOnly;

/// `growth.wesl`, a module for import: what grows on walls and hulls under water.
pub const GROWTH_SHADER: Handle<Shader> = uuid_handle!("b3a4e0d2-5a0c-4a52-9f0e-7c61d2a85e38");

/// Adds the shared growth module (`growth.wesl`). Idempotent, like [`add_noise_shader`].
pub fn add_growth_shader(shaders: &mut Assets<Shader>) {
    add_daylight_shader(shaders);
    let growth = Shader::from_wesl(
        include_str!("../../../timefly/assets/shaders/growth.wesl"),
        "embedded://timefly/growth.wesl",
    );
    let _ = shaders.insert(GROWTH_SHADER.id(), growth);
}

/// A full-screen triangle in clip space, for the bridge composite.
pub fn fullscreen_triangle() -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![[-1.0f32, -1.0, 0.0], [3.0, -1.0, 0.0], [-1.0, 3.0, 0.0]],
    )
    .with_inserted_indices(Indices::U32(vec![0, 1, 2]))
}

/// Ensures at most one deferred region-only asset generator runs per frame once the globe is
/// interactive, avoiding both startup blocking and single-frame hitches.
#[derive(Resource, Default)]
pub struct RegionAssetTurn {
    last_frame: Option<u32>,
}

/// Returns `true` when deferred region-only startup assets are allowed to run: the globe is
/// already interactive, or a region view is active.
pub fn region_assets_due(
    status: Option<Res<GlobeRenderStatus>>,
    view: Option<Res<PlantView>>,
) -> bool {
    view.is_some() || status.is_some_and(|s| matches!(*s, GlobeRenderStatus::Interactive { .. }))
}

/// Claims the current frame for one deferred region-only asset generator. Returns `false` if
/// another generator has already claimed this frame. `Startup` (frame 0) is never throttled so
/// headless tests run every loader immediately.
pub fn claim_region_asset_turn(turn: Option<&mut RegionAssetTurn>, frame: Option<u32>) -> bool {
    let (Some(turn), Some(frame)) = (turn, frame) else {
        return true;
    };
    if frame == 0 {
        return true;
    }
    if turn.last_frame == Some(frame) {
        return false;
    }
    turn.last_frame = Some(frame);
    true
}

/// Logs elapsed time and (on wasm32) linear memory after a deferred region-asset load step.
pub fn log_region_asset_load(name: &'static str, ms: f64) {
    #[cfg(target_arch = "wasm32")]
    {
        let (js_heap, linear) = crate::diagnostics::memory::web_memory();
        let wasm_mib = linear.map(|b| (b as f64 / (1024.0 * 1024.0) * 10.0).round() / 10.0);
        let js_mib = js_heap.map(|b| (b as f64 / (1024.0 * 1024.0) * 10.0).round() / 10.0);
        tracing::info!(
            asset = name,
            ms = (ms * 10.0).round() / 10.0,
            wasm_memory_mib = ?wasm_mib,
            js_heap_mib = ?js_mib,
            "region asset load complete"
        );
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        tracing::info!(
            asset = name,
            ms = (ms * 10.0).round() / 10.0,
            "region asset load complete"
        );
    }
}

/// Monotonic timer for logging deferred region-asset load steps.
pub struct AssetLoadTimer {
    started: bevy::platform::time::Instant,
}

impl AssetLoadTimer {
    pub fn start() -> Self {
        Self {
            started: bevy::platform::time::Instant::now(),
        }
    }

    pub fn finish(self, name: &'static str) {
        log_region_asset_load(name, self.started.elapsed().as_secs_f64() * 1000.0);
    }
}
