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

fn prune_removed(
    commands: &mut Commands,
    live: &HashSet<Entity>,
    spawned: &mut HashMap<Entity, Vec<Entity>>,
) {
    spawned.retain(|landmark, pools| {
        if live.contains(landmark) {
            return true;
        }
        for pool in pools.drain(..) {
            commands.entity(pool).despawn();
        }
        false
    });
}

fn park_instances(park_trees: &ParkTrees) -> Vec<ScatterInstance> {
    park_trees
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
        .collect()
}

struct PoolSpec {
    tier: PlantTier,
    lod: PlantLod,
    surface: PlantSurface,
    scale: f32,
}

fn spawn_surface_pool(
    commands: &mut Commands,
    park_trees: &ParkTrees,
    assets: &PlantAssets,
    instances: &[ScatterInstance],
    material: Handle<PlantMaterial>,
    spec: PoolSpec,
) -> Option<Entity> {
    let key = PoolKey {
        kind: PlantKind::BroadleafTree,
        lod: spec.lod,
        surface: spec.surface,
    };
    let (handles, present) = assets.pool_meshes(&key)?;
    let shown: Vec<ScatterInstance> = instances
        .iter()
        .copied()
        .filter(|i| present[i.shape(PLANT_VARIANTS)])
        .collect();
    if shown.is_empty() {
        return None;
    }
    let range = park_tree_range_scaled(spec.tier, spec.lod, spec.scale);
    Some(
        commands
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
                    lod: spec.lod,
                    max_end_m: Some(PARK_TREE_RANGE_M),
                },
                Transform::default(),
                Visibility::Inherited,
            ))
            .id(),
    )
}

fn spawn_park_pools(
    commands: &mut Commands,
    park_trees: &ParkTrees,
    assets: &PlantAssets,
    materials: &[Handle<PlantMaterial>; 2],
    tier: PlantTier,
    scale: f32,
) -> Vec<Entity> {
    let instances = park_instances(park_trees);
    let mut entities = Vec::new();
    for &lod in plant_lods(PlantKind::BroadleafTree) {
        for (surface, material) in [
            (PlantSurface::Solid, &materials[0]),
            (PlantSurface::Foliage, &materials[1]),
        ] {
            let spec = PoolSpec {
                tier,
                lod,
                surface,
                scale,
            };
            if let Some(e) = spawn_surface_pool(
                commands,
                park_trees,
                assets,
                &instances,
                material.clone(),
                spec,
            ) {
                entities.push(e);
            }
        }
    }
    entities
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
    prune_removed(&mut commands, &live, &mut spawned);
    let Some(assets) = assets else {
        return;
    };
    let mats = park_materials(&assets, &mut materials, &mut cached_materials);
    for (landmark, park_trees) in parks.iter() {
        if spawned.contains_key(&landmark) {
            continue;
        }
        let entities = spawn_park_pools(
            &mut commands,
            park_trees,
            &assets,
            &mats,
            settings.tier,
            scale,
        );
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

    #[test]
    fn sync_spawns_and_despawns_park_tree_pools() {
        use crate::landmarks::ParkTreeInstance;
        use crate::plants::tiles::tests::plant_app;
        use crate::region::GenMode;
        use std::time::Duration;

        let mut app = plant_app(GenMode::Budgeted {
            budget: Duration::from_millis(4),
        });
        install(&mut app);
        app.update();

        let count_pools = |app: &mut App| {
            app.world_mut()
                .query::<&PlantPoolLod>()
                .iter(app.world())
                .filter(|p| p.max_end_m == Some(PARK_TREE_RANGE_M))
                .count()
        };

        let landmark = app
            .world_mut()
            .spawn(ParkTrees {
                anchor: bevy::math::DVec3::ZERO,
                instances: (0..8)
                    .map(|seed| ParkTreeInstance {
                        offset_m: Vec3::ZERO,
                        height_m: 12.0,
                        seed,
                    })
                    .collect(),
            })
            .id();

        app.update();
        let spawned_count = count_pools(&mut app);
        assert!(spawned_count > 0, "expected park tree pools to be spawned");

        app.update();
        assert_eq!(count_pools(&mut app), spawned_count);

        app.world_mut().entity_mut(landmark).despawn();
        app.update();
        assert_eq!(count_pools(&mut app), 0);
    }
}
