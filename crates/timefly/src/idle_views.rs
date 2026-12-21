//! Idle cameras give back their screen-sized textures.
//!
//! When a camera switches off (`Camera::is_active = false`), Bevy 0.20's `extract_cameras`
//! removes only its `ExtractedCamera`/`ExtractedView` from the render world. The view textures
//! made for it stay on the render entity: the main colour pair and the 4x MSAA colour
//! (`ViewTarget`), the 4x depth (`ViewDepthStencilTexture`), the prepass depth
//! (`ViewPrepassTextures`) and the sun's shadow maps (`ViewShadowBindings`). Each holds a
//! `CachedTexture`, so the `TextureCache` never sees them go unused.
//!
//! The game switches cameras off all the time: the two globe bridge cameras after the dive
//! handoff, the globe camera inside a region, the region camera back on the globe. At a 4K
//! window each of them kept about 300-450 MB of GPU memory; with three or four idle the game sat
//! near 3.3 GB on the Mac (2026-12-14).
//!
//! Each frame this drops those components from every render-world view whose camera was not
//! extracted. The texture cache then frees the textures after its usual few unused frames. A
//! camera that switches back on gets fresh ones from the same prepare systems that made the
//! first ones.

use bevy::core_pipeline::prepass::ViewPrepassTextures;
use bevy::pbr::ViewShadowBindings;
use bevy::prelude::*;
use bevy::render::camera::ExtractedCamera;
use bevy::render::view::{ViewDepthStencilTexture, ViewTarget, prepare_view_targets};
use bevy::render::{Render, RenderApp, RenderSystems};

/// The per-view components that hold screen-sized (or shadow-map) textures.
type ViewTextures = (
    ViewTarget,
    ViewDepthStencilTexture,
    ViewPrepassTextures,
    ViewShadowBindings,
);

pub struct IdleViewTexturesPlugin;

impl Plugin for IdleViewTexturesPlugin {
    #[tracing::instrument(name = "IdleViewTexturesPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app.add_systems(
            Render,
            free_idle_view_textures::<ExtractedCamera, ViewTarget, ViewTextures>
                .in_set(RenderSystems::PrepareViews)
                .before(prepare_view_targets),
        );
    }
}

/// Removes `B` from every view that still has `Marker` (a texture it was given while active)
/// but no `Active` (`ExtractedCamera`) this frame, i.e. whose camera is switched off.
fn free_idle_view_textures<Active: Component, Marker: Component, B: Bundle>(
    mut commands: Commands,
    idle: Query<Entity, (With<Marker>, Without<Active>)>,
) {
    for entity in &idle {
        commands.entity(entity).try_remove::<B>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Component)]
    struct FakeCamera;

    #[derive(Component)]
    struct FakeTarget;

    #[derive(Component)]
    struct FakeDepth;

    #[test]
    fn only_views_without_an_extracted_camera_lose_their_textures() {
        let mut world = World::new();
        let active = world.spawn((FakeCamera, FakeTarget, FakeDepth)).id();
        let idle = world.spawn((FakeTarget, FakeDepth)).id();
        let mut schedule = Schedule::default();
        schedule.add_systems(
            free_idle_view_textures::<FakeCamera, FakeTarget, (FakeTarget, FakeDepth)>,
        );
        schedule.run(&mut world);

        assert!(world.entity(active).contains::<FakeTarget>());
        assert!(world.entity(active).contains::<FakeDepth>());
        assert!(!world.entity(idle).contains::<FakeTarget>());
        assert!(!world.entity(idle).contains::<FakeDepth>());
    }
}
