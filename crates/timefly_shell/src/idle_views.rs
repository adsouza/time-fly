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
//!
//! **In the browser** a dropped texture is only rubbish, which the page's garbage collector finds
//! when it next looks. Safari doesn't tell the collector how large a texture is, so it may not look
//! for minutes, while each new render scale makes another set of view textures and each region its
//! own ground pages. The owner's iPad ran out of memory that way (#1201). There
//! [`ReplacedTexturesPlugin`] destroys what was drawn into and is no longer kept by anything.

use bevy::core_pipeline::prepass::ViewPrepassTextures;
use bevy::ecs::query::QueryData;
use bevy::pbr::ViewShadowBindings;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::camera::ExtractedCamera;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{Texture, TextureId, TextureUsages};
use bevy::render::texture::GpuImage;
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

/// Destroys view textures and drawn-into images once they have been replaced, where dropping them
/// doesn't. WebGL's go at once: `wgpu` deletes them itself there, as it does natively.
pub struct ReplacedTexturesPlugin;

impl Plugin for ReplacedTexturesPlugin {
    #[tracing::instrument(name = "ReplacedTexturesPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        if !cfg!(all(target_arch = "wasm32", not(feature = "webgl"))) {
            return;
        }
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app.add_systems(
                Render,
                destroy_replaced_textures.in_set(RenderSystems::Cleanup),
            );
        }
    }
}

/// The frames a texture goes unseen before it is destroyed. Bevy's texture cache hands one out
/// again for three.
const UNSEEN_FRAMES: u32 = 8;

/// The things seen in the last frames, each with the frames since.
#[derive(Debug)]
struct Seen<K, T>(HashMap<K, (T, u32)>);

impl<K, T> Default for Seen<K, T> {
    fn default() -> Self {
        Seen(HashMap::default())
    }
}

impl<K: Eq + core::hash::Hash, T> Seen<K, T> {
    /// A frame that sees `now`. What has gone unseen for [`UNSEEN_FRAMES`] is given to `lost`.
    fn frame(&mut self, now: impl Iterator<Item = (K, T)>, mut lost: impl FnMut(T)) {
        for (_, unseen) in self.0.values_mut() {
            *unseen += 1;
        }
        self.0.extend(now.map(|(key, thing)| (key, (thing, 0))));
        for (_, (thing, _)) in self.0.extract_if(|_, (_, n)| *n >= UNSEEN_FRAMES) {
            lost(thing);
        }
    }
}

/// The components of a view that hold textures of its own.
#[derive(QueryData)]
struct OwnTextures {
    target: Option<&'static ViewTarget>,
    depth: Option<&'static ViewDepthStencilTexture>,
    prepass: Option<&'static ViewPrepassTextures>,
    shadows: Option<&'static ViewShadowBindings>,
}

impl OwnTexturesItem<'_, '_> {
    fn textures(&self) -> impl Iterator<Item = &Texture> {
        let target = self.target.into_iter().flat_map(|target| {
            [target.main_texture(), target.main_texture_other()]
                .into_iter()
                .chain(target.sampled_main_texture())
        });
        let depth = self.depth.map(|depth| &depth.attachment.texture.texture);
        let prepass = self.prepass.and_then(|prepass| prepass.depth.as_ref());
        let shadows = self.shadows.into_iter().flat_map(|shadows| {
            [
                &shadows.directional_light_depth_texture,
                &shadows.point_light_depth_texture,
            ]
        });
        target
            .chain(depth)
            .chain(prepass.map(|depth| &depth.texture.texture))
            .chain(shadows)
    }
}

/// Destroys each view's textures and each drawn-into image some frames after the last one that
/// kept it. An image that is only read may still be bound by a material after its asset is gone.
fn destroy_replaced_textures(
    views: Query<OwnTextures>,
    images: Res<RenderAssets<GpuImage>>,
    mut seen: Local<Seen<TextureId, Texture>>,
) {
    let drawn_into = images.iter().map(|(_, image)| image).filter(|image| {
        image
            .texture_descriptor
            .usage
            .contains(TextureUsages::RENDER_ATTACHMENT)
    });
    let views: Vec<_> = views.iter().collect();
    let now = views
        .iter()
        .flat_map(|view| view.textures())
        .chain(drawn_into.map(|image| &image.texture));
    seen.frame(now.map(|t| (t.id(), t.clone())), |texture| {
        texture.destroy();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thing_is_lost_once_after_it_went_unseen_for_some_frames() {
        let mut seen = Seen::default();
        let mut lost = Vec::new();
        let kept = || [(1, "kept")].into_iter();
        seen.frame(kept().chain([(2, "old")]), |t| lost.push((0, t)));
        for frame in 1..UNSEEN_FRAMES {
            seen.frame(kept(), |t| lost.push((frame, t)));
        }
        assert!(lost.is_empty(), "{lost:?}");
        for frame in 0..20 {
            seen.frame(kept(), |t| lost.push((frame, t)));
        }
        assert_eq!(lost, [(0, "old")]);
    }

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
