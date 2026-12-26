//! Standard materials are drawn once, not twice.
//!
//! The region camera's depth prepass is for the plants, and every material of ours but theirs opts
//! out of it. Bevy's own [`StandardMaterial`] can't, so birds, farm animals, boats and props were
//! drawn there and then again in colour, where only what is no farther than the depth already there
//! shows. In Safari on an iPad whole animals came and went from frame to frame (2026-12-25), while
//! the wild animals, whose coats opt out, stood steady.

use core::any::TypeId;
use std::sync::Arc;

use bevy::asset::UntypedAssetId;
use bevy::pbr::{MeshMaterial3d, PreparedMaterial};
use bevy::prelude::*;
use bevy::render::erased_render_asset::{ErasedRenderAssets, prepare_erased_assets};
use bevy::render::{Render, RenderApp, RenderSystems};

/// Takes Bevy's [`StandardMaterial`]s out of the depth prepass.
pub struct DrawnOncePlugin;

impl Plugin for DrawnOncePlugin {
    #[tracing::instrument(name = "DrawnOncePlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        // Before the prepass looks for what to draw, in the same frame.
        render_app.add_systems(
            Render,
            leave_the_prepass
                .in_set(RenderSystems::PrepareAssets)
                .after(prepare_erased_assets::<MeshMaterial3d<StandardMaterial>>),
        );
    }
}

/// Whether the material `id` names is one of Bevy's own.
fn is_standard(id: UntypedAssetId) -> bool {
    id.type_id() == TypeId::of::<StandardMaterial>()
}

/// Opts the standard materials prepared this frame out of the prepass.
pub fn leave_the_prepass(mut materials: ResMut<ErasedRenderAssets<PreparedMaterial>>) {
    if !materials.is_changed() {
        return;
    }
    for (_, material) in materials.iter_mut().filter(|(id, _)| is_standard(*id)) {
        // Nothing else holds the properties of a material just prepared.
        if material.properties.prepass_enabled
            && let Some(properties) = Arc::get_mut(&mut material.properties)
        {
            properties.prepass_enabled = false;
        }
    }
}
