//! Draws batched onshore oilfield pads ([`timefly_settlement::oilfields`]) streamed per tile.

use std::collections::{HashMap, HashSet};

use bevy::camera::visibility::RenderLayers;
use bevy::math::DVec2;
use bevy::prelude::*;
use timefly_settlement::oilfields::{
    BUILT_PER_FRAME, Colour, FLARE_ORANGE, KEEP_M, PlacedOilPad, SPAWN_M, model,
};

use super::tiles::{SettlementTileKey, SettlementTiles, ShownTile};
use crate::scene::{PlantView, TERRAIN_LAYER};

#[derive(Default)]
pub(super) struct Drawn {
    built: HashMap<Entity, Entity>,
    materials: HashMap<Colour, Handle<StandardMaterial>>,
}

/// Builds batched oilfield meshes for tiles within [`SPAWN_M`] of the camera and drops past
/// [`KEEP_M`].
pub(super) fn draw(
    mut commands: Commands,
    tiles: Res<SettlementTiles>,
    view: Option<Res<PlantView>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut drawn: Local<Drawn>,
) {
    let Some(view) = view else {
        return;
    };
    let eye = DVec2::new(view.camera_local_m.x, view.camera_local_m.z);
    let mut wanted = HashSet::new();
    let mut queue: Vec<(f64, Entity, DVec2, &[PlacedOilPad])> = Vec::new();
    for (key, tile) in tiles.shown() {
        sort_tile(key, tile, eye, &drawn.built, &mut wanted, &mut queue);
    }
    drawn.built.retain(|id, entity| {
        let keep = wanted.contains(id);
        if !keep {
            commands.entity(*entity).try_despawn();
        }
        keep
    });
    queue.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, tile_entity, tile_origin, pads) in queue.into_iter().take(BUILT_PER_FRAME) {
        let parent = build(
            &mut commands,
            tile_entity,
            tile_origin,
            pads,
            &mut meshes,
            &mut materials,
            &mut drawn.materials,
        );
        drawn.built.insert(tile_entity, parent);
    }
}

fn sort_tile<'a>(
    key: &SettlementTileKey,
    tile: &'a ShownTile,
    eye: DVec2,
    built: &HashMap<Entity, Entity>,
    wanted: &mut HashSet<Entity>,
    queue: &mut Vec<(f64, Entity, DVec2, &'a [PlacedOilPad])>,
) {
    if tile.layout.oil_pads.is_empty() {
        return;
    }
    let dist = key.distance_m(eye);
    if built.contains_key(&tile.entity) {
        if dist <= KEEP_M {
            wanted.insert(tile.entity);
        }
    } else if dist <= SPAWN_M {
        let origin = DVec2::from(key.rect().min_m);
        queue.push((dist, tile.entity, origin, &tile.layout.oil_pads));
    }
}

fn pad_material(colour: Colour) -> StandardMaterial {
    if colour == FLARE_ORANGE {
        StandardMaterial {
            base_color: Color::srgb_u8(colour[0], colour[1], colour[2]),
            emissive: LinearRgba::new(14.0, 5.2, 0.9, 1.0),
            unlit: true,
            ..default()
        }
    } else {
        StandardMaterial {
            base_color: Color::srgb_u8(colour[0], colour[1], colour[2]),
            perceptual_roughness: 0.88,
            ..default()
        }
    }
}

fn build(
    commands: &mut Commands,
    tile_entity: Entity,
    tile_origin: DVec2,
    pads: &[PlacedOilPad],
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    cache: &mut HashMap<Colour, Handle<StandardMaterial>>,
) -> Entity {
    let parent = commands
        .spawn((
            Transform::default(),
            Visibility::default(),
            RenderLayers::layer(TERRAIN_LAYER),
            ChildOf(tile_entity),
        ))
        .id();
    for (colour, mesh) in model(pads, tile_origin) {
        let mat = cache
            .entry(colour)
            .or_insert_with(|| materials.add(pad_material(colour)))
            .clone();
        commands.spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(mat),
            RenderLayers::layer(TERRAIN_LAYER),
            ChildOf(parent),
        ));
    }
    parent
}
