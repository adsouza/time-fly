//! The playgrounds' equipment ([`timefly_core::settlement::city::playgrounds`]): the core lays each
//! park, the paint its lawn and play area, and this stands the swings, slides, climbing frames,
//! seesaws and the rest on the play area, by its era:
//!
//! - **Timber** (1929): A-frame swings of posts and a beam, plank seats on ropes; a slide of
//!   planks off a platform with a ladder; a jungle gym of poles; a seesaw on a trestle; a sand
//!   pit boxed in boards; a picket fence; benches.
//! - **Painted** (1991, the Present): swings of steel tube painted in a primary colour, rubber
//!   seats on chains; a play tower with a deck, a peaked plastic roof, railing panels, a moulded
//!   slide and a ladder; a roundabout; spring riders; a climbing dome of bars; a seesaw; a
//!   painted railing; benches.
//!
//! The pieces stand in the play area's cells (its quarters at the generated sizes; a mapped play
//! area holds one to eight, by its size), which the seed deals out and turns, each on the ground
//! under it (sampled when the tile is placed, [`PlacedPlayground`]); their posts reach [`SINK_M`]
//! under it. Benches stand on the lawn and trees in its corners where it is wide enough.
//!
//! A playground's parts are built only while the camera is within [`SPAWN_M`] of it, one
//! mesh per colour under one entity, and dropped past [`KEEP_M`]: a city of today holds
//! thousands of them, and they are a few metres tall.

use std::collections::{HashMap, HashSet};

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::math::DVec2;
use bevy::prelude::*;

use super::tiles::SettlementTiles;
use crate::scene::PlantView;
use crate::scene::TERRAIN_LAYER;
pub use timefly_settlement::playgrounds::*;

/// The playgrounds built near the camera: each one's entity, by its tile's entity and its index
/// in the tile, and the materials, by colour.
#[derive(Default)]
pub(super) struct Drawn {
    built: HashMap<(Entity, usize), Entity>,
    materials: HashMap<Colour, Handle<StandardMaterial>>,
}

/// Builds the playgrounds within [`SPAWN_M`] of the camera (at most [`BUILT_PER_FRAME`] a
/// frame, nearest first) and drops those past [`KEEP_M`] (module docs).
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
    let camera = DVec2::new(view.camera_local_m.x, view.camera_local_m.z);
    let mut wanted = HashSet::new();
    let mut queue = Vec::new();
    for (key, tile) in tiles.shown.iter() {
        let r = key.rect();
        let anchor = DVec2::new(r.min_m[0], r.min_m[1]);
        for (i, p) in tile.layout.playgrounds.iter().enumerate() {
            let d = DVec2::from(p.play.park.centre).distance(camera);
            let id = (tile.entity, i);
            if drawn.built.contains_key(&id) {
                if d <= KEEP_M {
                    wanted.insert(id);
                }
            } else if d <= SPAWN_M {
                queue.push((d, id, anchor, p));
            }
        }
    }
    drawn.built.retain(|id, entity| {
        let keep = wanted.contains(id);
        if !keep {
            commands.entity(*entity).try_despawn();
        }
        keep
    });
    queue.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, id, anchor, p) in queue.into_iter().take(BUILT_PER_FRAME) {
        let parent = commands
            .spawn((p.transform(anchor), Visibility::Inherited, ChildOf(id.0)))
            .id();
        for (colour, builder) in model(p) {
            let material = drawn
                .materials
                .entry(colour)
                .or_insert_with(|| materials.add(crate::landmarks::material(colour)))
                .clone();
            commands.spawn((
                Mesh3d(meshes.add(builder.mesh())),
                MeshMaterial3d(material),
                Transform::default(),
                RenderLayers::layer(TERRAIN_LAYER),
                VisibilityRange {
                    start_margin: 0.0..0.0,
                    end_margin: FADE_M,
                    use_aabb: false,
                },
                ChildOf(parent),
            ));
        }
        drawn.built.insert(id, parent);
    }
}
