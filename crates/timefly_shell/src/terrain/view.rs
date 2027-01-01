//! The region view: the [`RegionCamera`] and the region's sun, and the switch between them and
//! the globe camera.
//!
//! The region lives in its own world units (1 unit = 1 m around the region centre, design
//! §3) and its own render layer ([`TERRAIN_LAYER`]), so the globe (1 unit = 1 km, layers 0–3)
//! never shows in it. While the terrain scene exists and [`TerrainSettings::visible`] is on, the
//! region camera is active and draws the UI, and the globe camera is inactive (which also stops
//! the globe's offscreen bridge cameras).
//!
//! The camera spawns at Task 7's debug view, [`CAMERA_START_ALTITUDE_M`] above the ground at
//! the region centre, looking north and pitched down [`DEBUG_PITCH_DEG`] (the fly camera's start
//! pose). From then on `crate::fly_camera` moves it; the terrain follows whatever moves the
//! `RegionCamera`'s `Transform`.

use bevy::camera::Exposure;
use bevy::camera::visibility::RenderLayers;
use bevy::core_pipeline::prepass::DepthPrepass;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::cascade::Cascade;
use bevy::light::cluster::ClusterConfig;
use bevy::light::{CascadeShadowConfig, CascadeShadowConfigBuilder, Cascades};
use bevy::prelude::*;
use timefly_core::flight::altitudes::REGION_CLOUD_BASE_M;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::blended_surface_m;

use super::events::RegionViewSwitched;
use super::{TerrainScene, TerrainSettings};
use crate::application::dive::DiveState;
use crate::application::flight::CAMERA_START_ALTITUDE_M;
use crate::application::flight::FlyEye;
use crate::scene::CLOUD_LAYER;
use crate::scene::FLY_LAYER;
use crate::scene::GlobeCamera;
use crate::scene::{
    REGION_AMBIENT, REGION_EV100, REGION_SUN_COLOR, REGION_SUN_DIRECTION, REGION_SUN_LUX,
    RegionCamera, TerrainSun, edges,
};
use crate::scene::{TERRAIN_LAYER, TUNNEL_LAYER};

/// The debug camera's downward pitch.
pub const DEBUG_PITCH_DEG: f32 = 20.0;
pub use crate::application::view::{REGION_FOV_DEG, REGION_NEAR_M};

/// Far plane (m) up to [`M2_CEILING_M`], used for culling only: beyond the apron's corner seen
/// from its centre. Higher up, [`view_ranges`] pushes it out.
pub const REGION_FAR_M: f32 = 2_000_000.0;
/// Shadow cascades cover the nearest 60 km (M2's ceiling) up to [`M2_CEILING_M`]; higher up,
/// [`view_ranges`] stretches them.
pub const SHADOW_DISTANCE_M: f32 = 60_000.0;
/// The first cascade's far bound.
pub const FIRST_CASCADE_M: f32 = 2_500.0;
/// Shadow cascades.
pub const SHADOW_CASCADES: usize = 4;
/// At least how far (shadow-map texels) off a surface its shadow is looked up: Bevy's normal
/// bias, 1.8 texels across a texel's diagonal.
pub const SHADOW_LIFT_TEXELS: f32 = 3.0;
/// M2's ceiling: at or below this fly height [`view_ranges`] gives M2's render ranges exactly.
pub const M2_CEILING_M: f32 = 60_000.0;
/// M2's fog end (m): from the camera, where the clearest M2 fog (`fog_visibility_m`'s 460 km)
/// reaches [`FOG_COMPLETE`]. M2's fog is exponential-squared from the eye, so its start is 0.
pub const FOG_END_M: f32 = 665_000.0;
/// The fog fraction that counts as fully fogged: the terrain's own colour keeps under half an
/// 8-bit step.
pub const FOG_COMPLETE: f32 = 0.998;
/// The fog's start at the cloud base (`REGION_CLOUD_BASE_M`) *(call)*: just past the ground under
/// the fly (378 km from the chase camera), so the region below reads clearly from up there.
pub const FOG_START_AT_BASE_M: f32 = 380_000.0;
/// The fog's end at the cloud base *(call)*: inside the nearest the apron's edge comes into view
/// (about 1,160 km; `the_apron_edge_is_never_visible`).
pub const FOG_END_AT_BASE_M: f32 = 1_100_000.0;
/// The far plane grows by this many metres per metre the fly climbs above [`M2_CEILING_M`]
/// *(call)*, so it holds the apron's far corner from every chase camera.
pub const FAR_PER_M: f32 = 1.0;
/// Above [`M2_CEILING_M`] the shadow cascades stretch out to the fog's end over this much
/// climb *(call)*, so their edge sinks into full fog instead of cutting across the view.
pub const SHADOW_STRETCH_M: f32 = 60_000.0;

/// The region view's distances for one fly height ([`view_ranges`]).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ViewRanges {
    /// The camera's far plane (m), for culling.
    pub far_m: f32,
    /// The shadow cascades' maximum distance (m).
    pub shadow_m: f32,
    /// The distance (m) at which the fog starts: nearer ground is unfogged.
    pub fog_start_m: f32,
    /// The distance (m) at which every era's fog is complete ([`FOG_COMPLETE`]).
    pub fog_end_m: f32,
}

impl ViewRanges {
    /// The factor on the distance past [`ViewRanges::fog_start_m`] that the fog reads, so the
    /// era's M2 fog completes at [`ViewRanges::fog_end_m`]: 1 at M2's heights.
    pub fn fog_scale(&self) -> f32 {
        FOG_END_M / (self.fog_end_m - self.fog_start_m).max(1.0)
    }

    /// The first shadow cascade's far bound: [`FIRST_CASCADE_M`], scaled with the shadow
    /// distance so the cascades keep M2's proportions.
    pub fn first_cascade_m(&self) -> f32 {
        FIRST_CASCADE_M * (self.shadow_m / SHADOW_DISTANCE_M)
    }
}

/// The region view's ranges for a fly `height_m` above sea level. Pure; M2's values exactly
/// at or below [`M2_CEILING_M`]. Higher up:
///
/// - **Fog.** Its start and end move linearly with the height, from M2's (0 and [`FOG_END_M`])
///   at [`M2_CEILING_M`] to [`FOG_START_AT_BASE_M`] and [`FOG_END_AT_BASE_M`] at the cloud base:
///   the near ground clears (seen from high up, it lies under thin air), and the fog still
///   completes before the apron's edge comes into view.
/// - **Shadows** stretch from [`SHADOW_DISTANCE_M`] to the fog's end over [`SHADOW_STRETCH_M`].
/// - **Far plane:** [`REGION_FAR_M`] plus [`FAR_PER_M`] of the climb.
pub fn view_ranges(height_m: f32) -> ViewRanges {
    let above = (height_m - M2_CEILING_M).max(0.0);
    let base = REGION_CLOUD_BASE_M as f32 - M2_CEILING_M;
    let up = above / base;
    let fog_start_m = FOG_START_AT_BASE_M * up;
    let fog_end_m = FOG_END_M + (FOG_END_AT_BASE_M - FOG_END_M) * up;
    let t = (above / SHADOW_STRETCH_M).clamp(0.0, 1.0);
    let stretch = t * t * (3.0 - 2.0 * t);
    ViewRanges {
        far_m: REGION_FAR_M + above * FAR_PER_M,
        shadow_m: SHADOW_DISTANCE_M + (fog_end_m - SHADOW_DISTANCE_M) * stretch,
        fog_start_m,
        fog_end_m,
    }
}

/// The ranges for the fly's current height (M2's without a fly).
pub fn fly_view_ranges(fly: Option<&crate::application::flight::FlySpot>) -> ViewRanges {
    view_ranges(fly.map_or(0.0, |f| f.pos_m.y as f32))
}

/// The sun's cascades for `ranges`: [`SHADOW_CASCADES`] from
/// [`ViewRanges::first_cascade_m`] out to [`ViewRanges::shadow_m`].
///
/// Bevy draws only one with WebGL2: twice as far as the first here, for shadows a little coarser and
/// none far off.
pub fn region_cascades(ranges: &ViewRanges) -> CascadeShadowConfig {
    if cfg!(all(feature = "webgl", target_arch = "wasm32")) {
        return CascadeShadowConfigBuilder {
            num_cascades: 1,
            maximum_distance: 2.0 * ranges.first_cascade_m(),
            ..default()
        }
        .build();
    }
    CascadeShadowConfigBuilder {
        num_cascades: SHADOW_CASCADES,
        first_cascade_far_bound: ranges.first_cascade_m(),
        maximum_distance: ranges.shadow_m,
        ..default()
    }
    .build()
}

/// The region camera's far plane (m) while the nymph is under water it sees `sight_m` through:
/// past the last thing the murk lets show, so what stands beyond is not drawn at all.
pub fn under_far_m(sight_m: f64) -> f32 {
    (4.0 * sight_m) as f32
}

/// Sets the region camera's far plane and the region sun's cascades from the fly's height
/// ([`view_ranges`]; [`under_far_m`] below the water), touching each only when it changes. The fog's start and scale ride in
/// the terrain's buffer (`update_patches`).
pub(super) fn apply_view_ranges(
    fly: FlyEye,
    dive: Option<Res<DiveState>>,
    mut cameras: Query<&mut Projection, With<RegionCamera>>,
    mut suns: Query<&mut CascadeShadowConfig, With<TerrainSun>>,
    mut cached: Local<Option<(f32, CascadeShadowConfig)>>,
) {
    let fly = fly.spot();
    let ranges = fly_view_ranges(fly.as_ref());
    let water = dive.and_then(|d| d.view());
    let far_m = water.map_or(ranges.far_m, |w| under_far_m(w.murk.sight_m));
    for mut projection in &mut cameras {
        let stale = matches!(&*projection, Projection::Perspective(p) if p.far != far_m);
        if stale && let Projection::Perspective(p) = &mut *projection {
            p.far = far_m;
        }
    }
    if suns.is_empty() {
        return;
    }
    if cached
        .as_ref()
        .is_none_or(|(distance, _)| *distance != ranges.shadow_m)
    {
        *cached = Some((ranges.shadow_m, region_cascades(&ranges)));
    }
    let (_, cascades) = cached.as_ref().unwrap();
    for mut config in &mut suns {
        if config.bounds != cascades.bounds {
            *config = cascades.clone();
        }
    }
}

/// Moves `cascade`'s near plane `by_m` toward the light, keeping its far plane.
pub fn deepen_cascade(cascade: &mut Cascade, by_m: f32) {
    // Reverse z, orthographic: the depth runs from 0 at the far plane to 1 at the near one, so
    // more depth before the near plane scales it all.
    let depth_m = cascade.clip_from_cascade.z_axis.z.recip();
    let share = Mat4::from_scale(Vec3::new(1.0, 1.0, depth_m / (depth_m + by_m)));
    cascade.clip_from_cascade = share * cascade.clip_from_cascade;
    cascade.clip_from_world = share * cascade.clip_from_world;
}

/// Lets the region sun's shadows reach the ground right by the camera. Bevy starts a cascade at
/// the sunniest corner of the view, but looks a surface up from [`SHADOW_LIFT_TEXELS`] off it,
/// metres here; seen down-sun, what lies near the camera is then looked up before the cascade's
/// start, and drawn in full sun wherever it stands (the walls of a cave).
pub(super) fn deepen_cascades(mut suns: Query<&mut Cascades, With<TerrainSun>>) {
    for mut cascades in &mut suns {
        for cascade in cascades.cascades.values_mut().flatten() {
            let by_m = cascade.texel_size * SHADOW_LIFT_TEXELS;
            deepen_cascade(cascade, by_m);
        }
    }
}

/// Clear colour behind the terrain; the sky dome covers it.
pub const REGION_SKY: Color = Color::srgb(0.55, 0.68, 0.82);
/// Camera order: above the globe camera's, though only one of them is active at a time.
pub const REGION_CAMERA_ORDER: isize = 1;

/// The debug camera over a grid: [`CAMERA_START_ALTITUDE_M`] above the drawn surface (the ground
/// or the water) at the centre, looking north (−z), pitched down [`DEBUG_PITCH_DEG`].
pub fn debug_camera_transform(grid: &RegionGrid) -> Transform {
    let ground = blended_surface_m(grid, 0.0, 0.0);
    Transform::from_xyz(0.0, ground + CAMERA_START_ALTITUDE_M, 0.0)
        .with_rotation(Quat::from_rotation_x(-DEBUG_PITCH_DEG.to_radians()))
}

/// The region camera's `Camera`: inactive until the view switches to it.
pub(super) fn region_camera() -> Camera {
    Camera {
        is_active: false,
        order: REGION_CAMERA_ORDER,
        clear_color: ClearColorConfig::Custom(REGION_SKY),
        ..default()
    }
}

/// Whether the region camera uses the plants' depth prepass. Disabled on default WebGL2
/// (single-sample edges) to avoid TBDR depth store/reload and double plant vertex work.
pub fn region_uses_depth_prepass() -> bool {
    !crate::scene::webgl_single_sample_edges()
}

/// Everything on the region camera but its `Camera`, marker and layers: what decides its
/// render pipelines' keys (with the window it draws to), so the pipeline warm-up
/// (`crate::warmup`) builds its camera from the same parts.
pub fn region_camera_parts(grid: &RegionGrid) -> impl Bundle {
    (
        Camera3d::default(),
        edges(),
        // No clustered lights in a region (one directional sun); on WebGPU Bevy 0.20 re-creates
        // the cluster buffers every frame and they are never destroyed (ruling R28).
        ClusterConfig::None,
        Projection::Perspective(PerspectiveProjection {
            fov: REGION_FOV_DEG.to_radians(),
            near: REGION_NEAR_M,
            far: REGION_FAR_M,
            near_clip_plane: Vec4::new(0.0, 0.0, -1.0, -REGION_NEAR_M),
            ..default()
        }),
        // A LUT-free tonemapper: the LUT ones need a feature this build may not carry.
        Tonemapping::AcesFitted,
        Exposure {
            ev100: REGION_EV100,
        },
        AmbientLight {
            color: REGION_SKY,
            brightness: REGION_AMBIENT,
            ..default()
        },
        debug_camera_transform(grid),
    )
}

/// Whether the region sun casts shadow maps. Disabled on mobile WebGL2 to avoid the 2D depth
/// shadow map, shadow render pass over dense cities, and mobile GLES shadow-shader overhead.
pub fn region_shadows_enabled() -> bool {
    !(cfg!(all(feature = "webgl", target_arch = "wasm32")) && crate::region::worker::on_mobile())
}

/// The region's directional light.
pub fn region_sun() -> DirectionalLight {
    DirectionalLight {
        illuminance: REGION_SUN_LUX,
        color: REGION_SUN_COLOR,
        shadow_maps_enabled: region_shadows_enabled(),
        ..default()
    }
}

/// The region's sun without its marker and layers (shared with the pipeline warm-up).
pub fn region_sun_parts() -> impl Bundle {
    (
        region_sun(),
        region_cascades(&view_ranges(0.0)),
        Transform::from_translation(REGION_SUN_DIRECTION.normalize())
            .looking_at(Vec3::ZERO, Vec3::Y),
    )
}

/// The region camera's layers: the terrain's, the dragonfly's and the transition cloud's.
pub fn region_view_layers() -> RenderLayers {
    RenderLayers::from_layers(&[TERRAIN_LAYER, FLY_LAYER, CLOUD_LAYER])
}

/// The region camera's layers under an opaque cloud: the dragonfly and the cloud itself,
/// stripping [`TERRAIN_LAYER`] so hidden terrain and water never draw behind the white-out.
pub fn region_covered_layers() -> RenderLayers {
    RenderLayers::from_layers(&[FLY_LAYER, CLOUD_LAYER])
}

/// The region camera's layers on a ride through the dark: the car, its tunnel and the dragonfly.
fn tunnel_layers() -> RenderLayers {
    RenderLayers::from_layers(&[TUNNEL_LAYER, FLY_LAYER, CLOUD_LAYER])
}

/// The region sun's layers: the terrain's only. Bevy lists a directional light in every view
/// whose layers meet its own and lights every mesh in that view with it, so the sun still
/// lights the dragonfly in the region's view, but stays out of the globe's (which also sees
/// [`FLY_LAYER`]), where the globe's sun alone lights the fly.
pub fn region_sun_layers() -> RenderLayers {
    RenderLayers::layer(TERRAIN_LAYER)
}

type RegionSunQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut RenderLayers, &'static mut DirectionalLight),
    (With<TerrainSun>, Without<RegionCamera>),
>;

/// Strips [`TERRAIN_LAYER`] and disables region sun shadow maps while the transition cloud is
/// fully opaque, keeping the dragonfly in [`FLY_LAYER`] sunlit. In a tunnel between two stations
/// only the train and the tunnel are left.
pub(super) fn sync_region_cloud_cover(
    cloud: Option<Res<crate::application::view::CloudDensity>>,
    underground: Option<Res<crate::application::view::Underground>>,
    mut cameras: Query<&mut RenderLayers, (With<RegionCamera>, Without<TerrainSun>)>,
    mut suns: RegionSunQuery,
) {
    let covered = cloud.is_some_and(|c| c.0 >= crate::application::view::OPAQUE_FROM);
    let dark = underground.is_some_and(|u| u.dark);
    let cam_layers = if covered {
        region_covered_layers()
    } else if dark {
        tunnel_layers()
    } else {
        region_view_layers()
    };
    let sun_layers = if covered || dark {
        RenderLayers::layer(FLY_LAYER)
    } else {
        region_sun_layers()
    };
    for mut layers in &mut cameras {
        layers.set_if_neq(cam_layers.clone());
    }
    for (mut layers, mut light) in &mut suns {
        layers.set_if_neq(sun_layers.clone());
        let shadows = !covered && region_shadows_enabled();
        if light.shadow_maps_enabled != shadows {
            light.shadow_maps_enabled = shadows;
        }
    }
}

/// Spawns the region camera (inactive) and the region's sun; returns `(camera, sun)`.
pub(super) fn spawn_region_view(commands: &mut Commands, grid: &RegionGrid) -> (Entity, Entity) {
    let mut camera_commands = commands.spawn((
        Name::new("Region camera"),
        RegionCamera,
        region_camera(),
        region_camera_parts(grid),
        region_view_layers(),
    ));
    if region_uses_depth_prepass() {
        camera_commands.insert(DepthPrepass);
    }
    let camera = camera_commands.id();
    let sun = commands
        .spawn((
            Name::new("Region sun"),
            TerrainSun,
            region_sun_parts(),
            region_sun_layers(),
        ))
        .id();
    debug!(?camera, ?sun, "region camera and sun spawned");
    (camera, sun)
}

/// Whether the region camera should replace the globe camera.
pub fn region_view_wanted(scene_exists: bool, settings: &TerrainSettings) -> bool {
    scene_exists && settings.visible
}

/// Activates exactly one of the globe and region cameras, and gives it the UI.
#[expect(clippy::type_complexity, reason = "camera queries")]
pub(super) fn sync_region_view(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    settings: Res<TerrainSettings>,
    mut globe: Query<
        (Entity, &mut Camera, Has<IsDefaultUiCamera>),
        (With<GlobeCamera>, Without<RegionCamera>),
    >,
    mut region: Query<
        (Entity, &mut Camera, Has<IsDefaultUiCamera>),
        (With<RegionCamera>, Without<GlobeCamera>),
    >,
    scaled: Option<Res<super::render_scale::ScaledView>>,
) {
    let wanted = region_view_wanted(scene.is_some(), &settings) && !region.is_empty();
    // While the world draws scaled, the stretch camera carries the UI at the target's size
    // (`super::render_scale`), which hands it back when the scale returns to 1.0.
    let stretched = scaled.is_some_and(|s| s.is_stretched());
    let mut switch = |entity: Entity, camera: &mut Camera, has_ui: bool, active: bool, ui: bool| {
        if camera.is_active != active {
            camera.is_active = active;
        }
        if ui && !has_ui {
            commands.entity(entity).insert(IsDefaultUiCamera);
        } else if !ui && has_ui {
            commands.entity(entity).remove::<IsDefaultUiCamera>();
        }
    };
    let mut changed = false;
    for (entity, mut camera, has_ui) in &mut region {
        changed |= camera.is_active != wanted;
        switch(entity, &mut camera, has_ui, wanted, wanted && !stretched);
    }
    for (entity, mut camera, has_ui) in &mut globe {
        switch(entity, &mut camera, has_ui, !wanted, !wanted && !stretched);
    }
    if changed {
        commands.write_message(RegionViewSwitched {
            region_view: wanted,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn region_view_needs_a_scene_and_visibility() {
        let on = TerrainSettings::default();
        let off = TerrainSettings {
            visible: false,
            ..on
        };
        assert!(region_view_wanted(true, &on));
        assert!(!region_view_wanted(false, &on));
        assert!(!region_view_wanted(true, &off));
    }

    #[test]
    fn the_region_camera_sees_the_dragonfly_and_one_sun_lights_it_in_each_world() {
        let camera = region_view_layers();
        assert!(camera.intersects(&RenderLayers::layer(TERRAIN_LAYER)));
        assert!(camera.intersects(&RenderLayers::layer(FLY_LAYER)));
        assert!(camera.intersects(&RenderLayers::layer(CLOUD_LAYER)));
        // The region sun is in the region's view only; the globe's sun (default layer 0) in
        // the globe's only. The globe camera's layers, in every mode, include the fly's and the
        // cloud's.
        let sun = region_sun_layers();
        let globe_sun = RenderLayers::default();
        assert!(sun.intersects(&camera) && !globe_sun.intersects(&camera));
        use crate::globe::{COMPOSITE_LAYER, DEEP_LAYER, RECENT_LAYER, globe_view_layers};
        for layer in [RECENT_LAYER, DEEP_LAYER, COMPOSITE_LAYER] {
            let globe = globe_view_layers(layer);
            assert!(globe.intersects(&RenderLayers::layer(FLY_LAYER)), "{layer}");
            assert!(
                globe.intersects(&RenderLayers::layer(CLOUD_LAYER)),
                "{layer}"
            );
            assert!(globe_sun.intersects(&globe), "{layer}");
            assert!(!sun.intersects(&globe), "{layer}");
        }
    }

    #[test]
    fn a_ride_through_the_dark_shows_its_tunnel_alone() {
        use crate::application::view::Underground;
        let mut app = App::new();
        app.init_resource::<Underground>();
        app.add_systems(Update, sync_region_cloud_cover);
        let cam = app
            .world_mut()
            .spawn((RegionCamera, region_view_layers()))
            .id();
        let mut seen = |dark: bool| {
            app.world_mut().resource_mut::<Underground>().dark = dark;
            app.update();
            let layers = app.world().get::<RenderLayers>(cam).unwrap();
            [TUNNEL_LAYER, FLY_LAYER, TERRAIN_LAYER]
                .map(|l| layers.intersects(&RenderLayers::layer(l)))
        };
        assert_eq!(seen(true), [true, true, false]);
        assert_eq!(seen(false), [false, true, true]);
    }

    #[test]
    fn opaque_cloud_strips_terrain_layer_and_disables_shadows() {
        let mut app = App::new();
        app.insert_resource(crate::application::view::CloudDensity(0.0));
        app.add_systems(Update, sync_region_cloud_cover);
        let cam = app
            .world_mut()
            .spawn((RegionCamera, region_view_layers()))
            .id();
        let sun = app
            .world_mut()
            .spawn((TerrainSun, region_sun(), region_sun_layers()))
            .id();

        app.world_mut()
            .resource_mut::<crate::application::view::CloudDensity>()
            .0 = 1.0;
        app.update();
        let cam_layers = app.world().get::<RenderLayers>(cam).unwrap();
        assert!(!cam_layers.intersects(&RenderLayers::layer(TERRAIN_LAYER)));
        assert!(cam_layers.intersects(&RenderLayers::layer(FLY_LAYER)));
        assert!(cam_layers.intersects(&RenderLayers::layer(CLOUD_LAYER)));
        let sun_layers = app.world().get::<RenderLayers>(sun).unwrap();
        assert!(sun_layers.intersects(&RenderLayers::layer(FLY_LAYER)));
        assert!(!sun_layers.intersects(&RenderLayers::layer(TERRAIN_LAYER)));
        assert!(
            !app.world()
                .get::<DirectionalLight>(sun)
                .unwrap()
                .shadow_maps_enabled
        );

        app.world_mut()
            .resource_mut::<crate::application::view::CloudDensity>()
            .0 = 0.0;
        app.update();
        assert_eq!(
            app.world().get::<RenderLayers>(cam).unwrap(),
            &region_view_layers()
        );
        assert_eq!(
            app.world().get::<RenderLayers>(sun).unwrap(),
            &region_sun_layers()
        );
        assert!(
            app.world()
                .get::<DirectionalLight>(sun)
                .unwrap()
                .shadow_maps_enabled
        );
    }
}
