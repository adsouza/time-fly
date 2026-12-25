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
fn leave_the_prepass(mut materials: ResMut<ErasedRenderAssets<PreparedMaterial>>) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plants::PlantMaterial;
    use bevy::material::MaterialProperties;

    #[test]
    fn only_standard_materials_leave_the_prepass() {
        let mut world = World::new();
        world.init_resource::<ErasedRenderAssets<PreparedMaterial>>();
        let mut schedule = Schedule::default();
        schedule.add_systems(leave_the_prepass);
        let prepared = || PreparedMaterial {
            binding: default(),
            properties: Arc::new(MaterialProperties {
                prepass_enabled: true,
                shadows_enabled: true,
                ..default()
            }),
        };
        let bird = AssetId::<StandardMaterial>::Uuid {
            uuid: AssetId::<StandardMaterial>::DEFAULT_UUID,
        };
        let tree = AssetId::<PlantMaterial>::Uuid {
            uuid: AssetId::<PlantMaterial>::DEFAULT_UUID,
        };
        let mut boat = Assets::<StandardMaterial>::default();
        let boat = boat.add(StandardMaterial::default()).id();
        // The boat's material is made in a later frame than the others.
        for new in [&[bird.untyped(), tree.untyped()][..], &[boat.untyped()]] {
            for &id in new {
                world
                    .resource_mut::<ErasedRenderAssets<PreparedMaterial>>()
                    .insert(id, prepared());
            }
            schedule.run(&mut world);
        }
        let materials = world.resource::<ErasedRenderAssets<PreparedMaterial>>();
        for (id, prepass) in [
            (bird.untyped(), false),
            (boat.untyped(), false),
            (tree.untyped(), true),
        ] {
            let properties = &materials.get(id).unwrap().properties;
            assert_eq!(properties.prepass_enabled, prepass);
            assert!(properties.shadows_enabled, "it still casts its shadow");
        }
    }
}
