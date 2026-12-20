//! Real `BroadleafTree` scatter pools for `Lod::Full` park landmarks.
//!
//! Landmarks publish [`ParkTrees`] components on their full-LOD entities; this module owns the
//! plant assets and spawns/despawns the matching scatter pools so presentation dependencies flow
//! only from `plants` to `landmarks` (matching [`crate::landmarks::PaddySurface`]).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use bevy::prelude::*;
use timefly_core::region::biome::{BiomeClass, VegetationEra};
use timefly_core::vegetation::kinds::{PlantKind, SizeClass};

use super::material::PlantMaterial;
use super::meshes::{PLANT_VARIANTS, plant_lods};
use super::thinning::thin_look;
use super::tiles::{PLANT_POOL_CHUNK, PlantAssets, PlantPoolLod, PoolKey, sync_plant_lod_ranges};
use super::{PlantSettings, PlantSurface};
use crate::landmarks::ParkTrees;
use crate::render_origin::RenderOriginSystems;
use crate::scatter::{ScatterAnchor, ScatterInstance, ScatterKind, ScatterPool, ScatterSet};
use crate::scene::{
    ModelLodScale, NO_CAP_M, PLANT_FADE_SHARE, PlantLod, PlantTier, PlantTileSystems, ScatterRange,
    full_mesh_range_scaled_m, mid_mesh_range_scaled_m, plant_range_scaled, plant_tag,
};

/// Draw range (m) for park tree low LODs so `Lod::Full` keeps the entire 4.1 km park wooded
/// until the landmark swaps to `Lod::Mid`.
const PARK_TREE_RANGE_M: f32 = 3_500.0;

pub(super) fn install(app: &mut App) {
    app.add_systems(
        PostUpdate,
        sync.after(PlantTileSystems)
            .before(sync_plant_lod_ranges)
            .before(RenderOriginSystems),
    );
}

fn park_tree_range_scaled(tier: PlantTier, lod: PlantLod, lod_scale: f32) -> ScatterRange {
    if lod == PlantLod::Low {
        let full = full_mesh_range_scaled_m(SizeClass::Tree, lod_scale).unwrap_or(150.0);
        let start = mid_mesh_range_scaled_m(tier, SizeClass::Tree, lod_scale).unwrap_or(full);
        ScatterRange::Dithered {
            start_m: start,
            end_m: PARK_TREE_RANGE_M,
            margin_m: PLANT_FADE_SHARE * full,
        }
    } else {
        plant_range_scaled(tier, SizeClass::Tree, lod, lod_scale)
    }
}

#[cfg(test)]
fn park_tree_range(tier: PlantTier, lod: PlantLod) -> ScatterRange {
    park_tree_range_scaled(tier, lod, 1.0)
}

fn park_materials(
    assets: &PlantAssets,
    materials: &mut Assets<PlantMaterial>,
    cached: &mut Option<[Handle<PlantMaterial>; 2]>,
) -> [Handle<PlantMaterial>; 2] {
    if let Some(handles) = cached {
        return handles.clone();
    }
    let mut make = |surface: PlantSurface| {
        let base = assets.material(SizeClass::Tree, surface);
        let Some(mut cloned) = materials.get(base).cloned() else {
            return base.clone();
        };
        // Park trees are curated landmark placements, not 400/ha rainforests: disable
        // distance thinning so aerial views over Central Park keep their canopy intact.
        cloned.extension.look.thin = thin_look(0.0, NO_CAP_M);
        materials.add(cloned)
    };
    let pair = [make(PlantSurface::Solid), make(PlantSurface::Foliage)];
    *cached = Some(pair.clone());
    pair
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn sync(
    mut commands: Commands,
    parks: Query<(Entity, &ParkTrees)>,
    assets: Option<Res<PlantAssets>>,
    mut materials: ResMut<Assets<PlantMaterial>>,
    settings: Res<PlantSettings>,
    lod_scale: Option<Res<ModelLodScale>>,
    mut spawned: Local<HashMap<Entity, Vec<Entity>>>,
    mut cached_materials: Local<Option<[Handle<PlantMaterial>; 2]>>,
) {
    let scale = lod_scale.as_deref().map_or(1.0, ModelLodScale::scale);
    let live: HashSet<Entity> = parks.iter().map(|(e, _)| e).collect();
    spawned.retain(|landmark, pools| {
        if live.contains(landmark) {
            return true;
        }
        for pool in pools.drain(..) {
            commands.entity(pool).despawn();
        }
        false
    });
    let Some(assets) = assets else {
        return;
    };
    let [solid_mat, foliage_mat] = park_materials(&assets, &mut materials, &mut cached_materials);
    for (landmark, park_trees) in parks.iter() {
        if spawned.contains_key(&landmark) {
            continue;
        }
        let instances: Vec<ScatterInstance> = park_trees
            .instances
            .iter()
            .map(|t| {
                let yaw = ((t.seed.wrapping_mul(0x9E37_79B9) >> 8) as f32 / 16_777_216.0)
                    * std::f32::consts::TAU;
                ScatterInstance {
                    translation: t.offset_m,
                    scale: t.height_m,
                    yaw,
                    tag: plant_tag(
                        BiomeClass::TemperateBroadleaf,
                        VegetationEra::Modern,
                        t.seed,
                    ),
                }
            })
            .collect();
        let mut entities = Vec::new();
        for &lod in plant_lods(PlantKind::BroadleafTree) {
            for surface in [PlantSurface::Solid, PlantSurface::Foliage] {
                let key = PoolKey {
                    kind: PlantKind::BroadleafTree,
                    lod,
                    surface,
                };
                let Some((handles, present)) = assets.pool_meshes(&key) else {
                    continue;
                };
                let shown: Vec<ScatterInstance> = instances
                    .iter()
                    .copied()
                    .filter(|i| present[i.shape(PLANT_VARIANTS)])
                    .collect();
                if shown.is_empty() {
                    continue;
                }
                let range = park_tree_range_scaled(settings.tier, lod, scale);
                let material = match surface {
                    PlantSurface::Solid => solid_mat.clone(),
                    PlantSurface::Foliage => foliage_mat.clone(),
                };
                let e = commands
                    .spawn((
                        Name::new("Park broadleaf tree pool"),
                        ScatterSet {
                            kind: ScatterKind::Plants,
                            instances: Arc::from(shown),
                        },
                        ScatterAnchor {
                            local_m: park_trees.anchor,
                        },
                        ScatterPool::new(handles.to_vec(), material, range)
                            .with_chunk(PLANT_POOL_CHUNK)
                            .with_update_limit(1 << 20),
                        PlantPoolLod {
                            class: SizeClass::Tree,
                            lod,
                            max_end_m: Some(PARK_TREE_RANGE_M),
                        },
                        Transform::default(),
                        Visibility::Inherited,
                    ))
                    .id();
                entities.push(e);
            }
        }
        spawned.insert(landmark, entities);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn park_tree_low_lod_covers_full_park_length() {
        for tier in [PlantTier::Native, PlantTier::Web] {
            match park_tree_range(tier, PlantLod::Low) {
                ScatterRange::Dithered { end_m, .. } => assert_eq!(end_m, PARK_TREE_RANGE_M),
                other => panic!("expected dithered range, got {other:?}"),
            }
            match park_tree_range_scaled(tier, PlantLod::Low, 0.30) {
                ScatterRange::Dithered { start_m, end_m, .. } => {
                    assert_eq!(end_m, PARK_TREE_RANGE_M);
                    assert!(start_m < mid_mesh_range_scaled_m(tier, SizeClass::Tree, 1.0).unwrap());
                }
                other => panic!("expected dithered range, got {other:?}"),
            }
        }
    }
}
