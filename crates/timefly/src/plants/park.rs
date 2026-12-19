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

use super::meshes::{PLANT_VARIANTS, plant_lods};
use super::tiles::{PLANT_POOL_CHUNK, PlantAssets, PoolKey};
use super::{PlantSettings, PlantSurface};
use crate::landmarks::ParkTrees;
use crate::render_origin::RenderOriginSystems;
use crate::scatter::{ScatterAnchor, ScatterInstance, ScatterKind, ScatterPool, ScatterSet};
use crate::scene::{PlantTileSystems, plant_range, plant_tag};

pub(super) fn install(app: &mut App) {
    app.add_systems(
        PostUpdate,
        sync.after(PlantTileSystems).before(RenderOriginSystems),
    );
}

fn sync(
    mut commands: Commands,
    parks: Query<(Entity, &ParkTrees)>,
    assets: Option<Res<PlantAssets>>,
    settings: Res<PlantSettings>,
    mut spawned: Local<HashMap<Entity, Vec<Entity>>>,
) {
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
                let range = plant_range(settings.tier, SizeClass::Tree, lod);
                let material = assets.material(SizeClass::Tree, surface).clone();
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
                            .with_chunk(PLANT_POOL_CHUNK),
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
